import { Terminal } from "./vendor/xterm.mjs";
import { FitAddon } from "./vendor/addon-fit.mjs";

const { invoke, Channel } = window.__TAURI__.core;
const byId = id => document.getElementById(id);
const statusEl = byId("status");
const terminal = new Terminal({
  fontFamily: "Consolas, 'Cascadia Mono', monospace",
  fontSize: 13,
  cursorBlink: true,
  scrollback: 5000,
});
const fit = new FitAddon();
terminal.loadAddon(fit);
terminal.open(byId("screen"));
let target = null;
let active = null;

function setStatus(text, cls = "") {
  statusEl.textContent = text;
  statusEl.className = cls;
}

function shape() {
  fit.fit();
  return { cols: terminal.cols, rows: terminal.rows };
}

async function stopSession() {
  const session = active;
  active = null;
  if (session) {
    await invoke("terminal_close", { ticket: session.ticket }).catch(() => {});
  }
}

async function start() {
  await stopSession();
  terminal.reset();
  if (!target?.id) {
    setStatus("Не выбран компьютер", "fail");
    return;
  }
  const { cols, rows } = shape();
  const ticket = crypto.randomUUID();
  const session = active = { ticket };
  const frames = new Channel();
  frames.onmessage = packet => {
    if (active !== session) return;
    const bytes = new Uint8Array(packet);
    if (bytes[0] === 1) {
      const code = new DataView(packet, 1, 4).getInt32(0, true);
      active = null;
      setStatus(`Сессия завершена, код ${code}`, code === 0 ? "ok" : "fail");
      return;
    }
    terminal.write(bytes.subarray(1));
  };
  setStatus("Подключение…");
  try {
    await invoke("terminal_open", {
      id: target.id,
      ticket,
      shell: byId("shell").value,
      cols,
      rows,
      frames,
    });
  } catch (e) {
    if (active === session) {
      active = null;
      setStatus(String(e), "fail");
      terminal.writeln(`\r\n[ошибка] ${e}`);
    }
  } finally {
    if (active === session) {
      active = null;
      setStatus("Поток завершён");
    }
  }
}

terminal.onData(data => {
  const session = active;
  if (!session) return;
  // 8k UTF-16 units per write stays under the agent's 64 KiB byte limit.
  for (let i = 0; i < data.length; i += 8192) {
    invoke("terminal_write", {
      ticket: session.ticket,
      data: data.slice(i, i + 8192),
    }).catch(e => setStatus(String(e), "fail"));
  }
});

terminal.onResize(({ cols, rows }) => {
  if (active) invoke("terminal_resize", { ticket: active.ticket, cols, rows }).catch(console.error);
});

new ResizeObserver(() => fit.fit()).observe(byId("screen"));
byId("restart").onclick = () => start();
byId("close").onclick = () => window.close();
byId("shell").onchange = () => start();
window.addEventListener("pagehide", () => { stopSession(); });

window.__teasupSetTarget = value => {
  target = value;
  const title = `Терминал: ${value?.name || value?.id || "?"}`;
  byId("title").textContent = title;
  document.title = `TeaSup — ${title}`;
  start();
};

if (window.__TEASUP_TERMINAL) window.__teasupSetTarget(window.__TEASUP_TERMINAL);
