const { invoke, Channel } = window.__TAURI__.core;
const byId = id => document.getElementById(id);
const screen = byId("screen");
const ctx = screen.getContext("2d");
const statusEl = byId("status");
const lockStateEl = byId("lock-state");
const KEYMAP = buildKeymap();
let active = null;
let targetId = null;

function buildKeymap() {
  const map = {};
  const add = (codes, scancode, extended = false) => {
    for (const code of codes) map[code] = [scancode, extended];
  };
  "KeyQ KeyW KeyE KeyR KeyT KeyY KeyU KeyI KeyO KeyP".split(" ").forEach((c, i) => add([c], 0x10 + i));
  "KeyA KeyS KeyD KeyF KeyG KeyH KeyJ KeyK KeyL".split(" ").forEach((c, i) => add([c], 0x1e + i));
  "KeyZ KeyX KeyC KeyV KeyB KeyN KeyM".split(" ").forEach((c, i) => add([c], 0x2c + i));
  "Digit1 Digit2 Digit3 Digit4 Digit5 Digit6 Digit7 Digit8 Digit9 Digit0".split(" ")
    .forEach((c, i) => add([c], 0x02 + i));
  add(["Minus"], 0x0c); add(["Equal"], 0x0d);
  add(["BracketLeft"], 0x1a); add(["BracketRight"], 0x1b); add(["Backslash"], 0x2b);
  add(["Semicolon"], 0x27); add(["Quote"], 0x28); add(["Backquote"], 0x29);
  add(["Comma"], 0x33); add(["Period"], 0x34); add(["Slash"], 0x35);
  add(["Enter"], 0x1c); add(["Escape"], 0x01); add(["Backspace"], 0x0e); add(["Tab"], 0x0f);
  add(["Space"], 0x39); add(["CapsLock"], 0x3a); add(["ScrollLock"], 0x46); add(["NumLock"], 0x45);
  "F1 F2 F3 F4 F5 F6 F7 F8 F9 F10".split(" ").forEach((c, i) => add([c], 0x3b + i));
  add(["F11"], 0x57); add(["F12"], 0x58);
  add(["ShiftLeft"], 0x2a); add(["ShiftRight"], 0x36);
  add(["ControlLeft"], 0x1d); add(["ControlRight"], 0x1d, true);
  add(["AltLeft"], 0x38); add(["AltRight"], 0x38, true);
  add(["MetaLeft"], 0x5b, true); add(["MetaRight"], 0x5c, true); add(["ContextMenu"], 0x5d, true);
  add(["ArrowUp"], 0x48, true); add(["ArrowDown"], 0x50, true);
  add(["ArrowLeft"], 0x4b, true); add(["ArrowRight"], 0x4d, true);
  add(["Insert"], 0x52, true); add(["Delete"], 0x53, true);
  add(["Home"], 0x47, true); add(["End"], 0x4f, true);
  add(["PageUp"], 0x49, true); add(["PageDown"], 0x51, true);
  add(["NumpadEnter"], 0x1c, true);
  "Numpad0 Numpad1 Numpad2 Numpad3 Numpad4 Numpad5 Numpad6 Numpad7 Numpad8 Numpad9".split(" ")
    .forEach((c, i) => add([c], [0x52, 0x4f, 0x50, 0x51, 0x4b, 0x4c, 0x4d, 0x47, 0x48, 0x49][i]));
  add(["NumpadMultiply"], 0x37); add(["NumpadAdd"], 0x4e);
  add(["NumpadSubtract"], 0x4a); add(["NumpadDecimal"], 0x53);
  add(["NumpadDivide"], 0x35, true);
  return map;
}

function setStatus(text, cls = "") {
  statusEl.textContent = text;
  statusEl.className = cls;
}

function sendInputFor(session, event) {
  return invoke("control_input", { ticket: session.ticket, event })
    .catch(e => { if (active === session) setStatus(String(e), "fail"); });
}

function releaseKeys(session) {
  for (const code of session.pressed) {
    const k = KEYMAP[code];
    if (k) sendInputFor(session, { kind: "key", scancode: k[0], extended: k[1], down: false });
  }
  session.pressed.clear();
}

function stopStream(showText = true) {
  const session = active;
  if (!session) return;
  releaseKeys(session);
  active = null;
  invoke("stop_control", { ticket: session.ticket }).catch(console.error);
  if (showText) setStatus("Остановлено");
}

function normalized(e) {
  const r = screen.getBoundingClientRect();
  const x = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
  const y = Math.min(1, Math.max(0, (e.clientY - r.top) / r.height));
  return { x: Math.round(x * 65535), y: Math.round(y * 65535) };
}

function queueMove(x, y) {
  const session = active;
  if (!session) return;
  session.move = { kind: "mouse_move", x, y };
  if (!session.moveBusy) flushMoves(session);
}

async function flushMoves(session) {
  session.moveBusy = true;
  while (active === session && session.move) {
    const event = session.move;
    session.move = null;
    await sendInputFor(session, event);
  }
  session.moveBusy = false;
}

screen.addEventListener("pointermove", e => {
  if (!active) return;
  const p = normalized(e);
  queueMove(p.x, p.y);
});
screen.addEventListener("pointerdown", e => {
  if (!active) return;
  e.preventDefault();
  screen.focus();
  screen.setPointerCapture?.(e.pointerId);
  const p = normalized(e);
  queueMove(p.x, p.y);
  const button = { 0: 1, 1: 3, 2: 2 }[e.button];
  if (button) sendInputFor(active, { kind: "mouse_button", button, down: true });
});
screen.addEventListener("pointerup", e => {
  if (!active) return;
  e.preventDefault();
  const button = { 0: 1, 1: 3, 2: 2 }[e.button];
  if (button) sendInputFor(active, { kind: "mouse_button", button, down: false });
});
screen.addEventListener("contextmenu", e => e.preventDefault());
screen.addEventListener("wheel", e => {
  if (!active) return;
  e.preventDefault();
  if (e.deltaY) sendInputFor(active, { kind: "wheel", delta: e.deltaY < 0 ? 120 : -120 });
}, { passive: false });

window.addEventListener("keydown", e => {
  const session = active;
  const k = KEYMAP[e.code];
  if (!session || !k) return;
  e.preventDefault();
  if (e.repeat) return;
  session.pressed.add(e.code);
  sendInputFor(session, { kind: "key", scancode: k[0], extended: k[1], down: true });
});
window.addEventListener("keyup", e => {
  const session = active;
  const k = KEYMAP[e.code];
  if (!session || !k) return;
  e.preventDefault();
  session.pressed.delete(e.code);
  sendInputFor(session, { kind: "key", scancode: k[0], extended: k[1], down: false });
});
window.addEventListener("blur", () => { if (active) releaseKeys(active); });
window.addEventListener("pagehide", () => stopStream(false));
byId("stop").onclick = () => stopStream(true);

function setLockState(text, cls = "") {
  lockStateEl.textContent = text;
  lockStateEl.className = cls;
}

function lockLabel(state) {
  if (state === "unlocked") return "Ввод не заблокирован";
  const pending = state.endsWith(":pending");
  const mode = state.replace("locked:", "").replace(":pending", "");
  const name = mode === "OPAQUE" ? "чёрный экран" : "без экрана";
  return pending ? `Блокировка (${name}) ожидает ученика` : `Ввод заблокирован (${name})`;
}

async function refreshLockState() {
  if (!targetId) return;
  try {
    const state = await invoke("input_lock_state", { id: targetId });
    setLockState(lockLabel(state), state === "unlocked" ? "" : "ok");
  } catch (e) {
    setLockState(String(e), "fail");
  }
}

async function lockInput(mode) {
  if (!targetId) return;
  setLockState("Применение…");
  try {
    const state = await invoke("input_lock", { id: targetId, mode });
    setLockState(lockLabel(state), "ok");
  } catch (e) {
    setLockState(String(e), "fail");
    refreshLockState();
  }
}

byId("lock-transparent").onclick = () => lockInput("TRANSPARENT");
byId("lock-opaque").onclick = () => lockInput("OPAQUE");
byId("unlock").onclick = () => lockInput(null);

function startStream(target) {
  stopStream(false);
  targetId = target?.id || null;
  refreshLockState();
  if (!target?.id) {
    setStatus("Не выбран компьютер", "fail");
    return;
  }
  const title = `Управление: ${target.name || target.id}`;
  byId("title").textContent = title;
  document.title = `TeaSup — ${title}`;
  const ticket = crypto.randomUUID();
  const session = active = {
    ticket, pressed: new Set(), move: null, moveBusy: false, busy: false,
  };
  setStatus("Подключение…");

  function fail(error) {
    if (active !== session) return;
    stopStream(false);
    setStatus(String(error), "fail");
  }

  const frames = new Channel();
  frames.onmessage = async packet => {
    if (active !== session || session.busy) return;
    session.busy = true;
    try {
      const data = new Uint8Array(packet, 8);
      if (data[0] !== 0xFF || data[1] !== 0xD8) throw Error("Ожидался JPEG-кадр");
      const image = await createImageBitmap(new Blob([data], { type: "image/jpeg" }));
      if (active !== session) { image.close(); return; }
      if (screen.width !== image.width || screen.height !== image.height) {
        screen.width = image.width;
        screen.height = image.height;
      }
      ctx.drawImage(image, 0, 0);
      image.close();
      setStatus(`JPEG · ${screen.width} × ${screen.height}`, "ok");
    } catch (e) {
      fail(e);
    } finally {
      session.busy = false;
    }
  };
  invoke("control", { id: target.id, ticket, frames })
    .catch(fail)
    .finally(() => {
      if (active === session) {
        active = null;
        setStatus("Поток завершён");
      }
    });
}

window.__teasupSetTarget = startStream;
if (window.__TEASUP_CONTROL) startStream(window.__TEASUP_CONTROL);
