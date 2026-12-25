const { invoke, Channel } = window.__TAURI__.core;
const byId = id => document.getElementById(id);

function createCard(agent) {
  const { id, name, address, port, mac } = agent;
  const card = document.createElement("div");
  card.className = "agent";
  card.innerHTML = `<h3></h3><div class="muted addr"></div>
    <div class="muted identity"></div><div class="muted mac"></div>
    <div class="muted fingerprint"></div>
    <canvas hidden></canvas>
    <button class="ping">Ping</button>
    <button class="watch">Просмотр</button>
    <button class="control">Управление</button>
    <button class="terminal">Терминал</button>
    <button class="send-file">Отправить файл</button>
    <button class="wake">Включить</button>
    <span class="status muted"></span>
    <div class="video muted" role="status"></div>`;
  const find = selector => card.querySelector(selector);
  find("h3").textContent = name;
  find(".addr").textContent = address + ":" + port;
  find(".identity").textContent = "id: " + id;
  find(".mac").textContent = mac ? "MAC: " + mac : "MAC не задан";
  find(".fingerprint").textContent = "fp: " + (agent.fingerprint || "?");
  find(".ping").onclick = async () => {
    const status = find(".status");
    status.textContent = "…";
    try {
      const res = await invoke("ping_agent", { id, address, port });
      status.textContent = res.message;
      status.className = "status " + (res.ok ? "ok" : "fail");
    } catch (e) {
      status.textContent = String(e);
      status.className = "status fail";
    }
  };
  const wake = find(".wake");
  if (!mac) {
    wake.title = "Укажите MAC-адрес в настройках";
  }
  wake.onclick = async () => {
    const status = find(".status");
    const [res] = await invoke("wake_agents", { ids: [id] });
    status.textContent = res.status;
    status.className = "status " + (res.status.startsWith("Пакет") ? "ok" : "fail");
  };
  find(".control").onclick = () => {
    card.stopPreview();
    invoke("open_control", { id, name }).catch(e => {
      const status = find(".status");
      status.textContent = String(e);
      status.className = "status fail";
    });
  };
  find(".terminal").onclick = () => {
    card.stopPreview();
    invoke("open_terminal", { id, name }).catch(e => {
      const status = find(".status");
      status.textContent = String(e);
      status.className = "status fail";
    });
  };
  find(".send-file").onclick = () => {
    const dialog = byId("file-send");
    dialog.dataset.agentId = id;
    byId("file-agent").textContent = name;
    byId("file-status").textContent = "";
    dialog.showModal();
  };
  const button = find(".watch");
  const status = find(".video");
  const canvas = find("canvas");
  const ctx = canvas.getContext("2d");
  let active;
  card.stopPreview = () => {
    if (!active) return;
    const { ticket, decoder } = active;
    active = null;
    if (decoder?.state === "configured") decoder.close();
    canvas.hidden = true;
    canvas.width = 0;
    button.textContent = "Просмотр";
    status.textContent = "";
    invoke("stop_monitor", { ticket }).catch(console.error);
  };
  button.onclick = async () => {
    if (active) return card.stopPreview();
    const ticket = crypto.randomUUID();
    const session = active = { ticket };
    button.textContent = "Остановить";
    status.textContent = "Подключение…";
    function fail(error) {
      if (active !== session) return;
      card.stopPreview();
      status.textContent = String(error);
    }
    function draw(image, codec) {
      try {
        if (active !== session) return;
        const w = image.displayWidth || image.width;
        const h = image.displayHeight || image.height;
        if (canvas.width !== w || canvas.height !== h) {
          canvas.width = w;
          canvas.height = h;
        }
        ctx.drawImage(image, 0, 0);
        canvas.hidden = false;
        status.textContent = codec + " · " + w + " × " + h;
      } finally { image.close(); }
    }
    const frames = new Channel();
    frames.onmessage = async packet => {
      if (active !== session || session.busy) return;
      try {
        const data = new Uint8Array(packet, 8);
        if (data[0] === 255 && data[1] === 216) {
          session.busy = true;
          draw(await createImageBitmap(new Blob([data], { type: "image/jpeg" })), "JPEG");
        } else {
          if (!session.decoder) {
            if (!window.VideoDecoder) throw Error("WebCodecs недоступны");
            const i = data.findIndex((v, j) => j >= 3 && (v & 31) === 7 &&
              data[j-1] === 1 && data[j-2] === 0 && data[j-3] === 0);
            if (i < 0 || i + 3 >= data.length) throw Error("Нет SPS H.264");
            const codec = "avc1." + Array.from(data.slice(i+1, i+4),
              v => v.toString(16).padStart(2, "0")).join("");
            session.decoder = new VideoDecoder({ output: f => draw(f, "H.264"), error: fail });
            session.decoder.configure({ codec, optimizeForLatency: true });
          }
          if (session.decoder.decodeQueueSize < 2) {
            const timestamp = Number(new DataView(packet).getBigInt64(0, true));
            session.decoder.decode(new EncodedVideoChunk({ type: "key", timestamp, data }));
          }
        }
      } catch (e) { fail(e); }
      finally { session.busy = false; }
    };
    try { await invoke("monitor", { id, ticket, frames }); }
    catch (e) { fail(e); }
    finally { if (active === session) card.stopPreview(); }
  };
  return card;
}

async function refresh() {
  const list = await invoke("list_agents");
  const grid = byId("agents");
  for (const card of grid.children) card.stopPreview();
  grid.replaceChildren(...list.map(createCard));
}
byId("refresh").onclick = refresh;
byId("settings").onclick = () => invoke("open_settings");
byId("discover").onclick = async () => {
  await invoke("discover", { timeoutMs: 1500 });
  await refresh();
};

const execDialog = byId("exec");
const execStatus = byId("exec-status");
let execBusy = false;

function setExecStatus(text, cls = "muted") {
  execStatus.textContent = text;
  execStatus.className = cls;
}

byId("exec-open").onclick = async () => {
  const list = await invoke("list_agents");
  const box = byId("exec-agents");
  if (!list.length) {
    setExecStatus("Список ПК пуст — добавьте компьютеры в настройках", "fail");
  } else {
    setExecStatus("");
  }
  box.replaceChildren(...list.map(agent => {
    const label = document.createElement("label");
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.value = agent.id;
    cb.checked = true;
    label.append(cb, document.createTextNode(agent.name));
    return label;
  }));
  byId("exec-result").querySelector("tbody").replaceChildren();
  execDialog.showModal();
};

byId("exec-cancel").onclick = () => execDialog.close();
byId("exec-all").onclick = () => {
  const boxes = [...byId("exec-agents").querySelectorAll("input")];
  const selectAll = boxes.some(b => !b.checked);
  for (const b of boxes) b.checked = selectAll;
};

function renderExecRows(rows) {
  const tbody = byId("exec-result").querySelector("tbody");
  tbody.replaceChildren(...rows.map(row => {
    const tr = document.createElement("tr");
    tr.className = row.ok && row.exit_code === 0 && !row.timed_out ? "ok" : "fail";
    const name = document.createElement("td");
    name.textContent = row.name || row.id;
    const code = document.createElement("td");
    code.textContent = row.ok ? (row.timed_out ? "тайм-аут" : String(row.exit_code)) : "—";
    const out = document.createElement("td");
    out.className = "out";
    out.textContent = [row.message, row.stdout, row.stderr].filter(Boolean).join("\n");
    if (row.truncated) out.textContent += "\n[вывод обрезан]";
    tr.append(name, code, out);
    return tr;
  }));
}

byId("exec-run").onclick = async () => {
  if (execBusy) return;
  const ids = [...byId("exec-agents").querySelectorAll("input:checked")].map(b => b.value);
  const script = byId("exec-script").value;
  if (!ids.length) return setExecStatus("Выберите хотя бы один компьютер", "fail");
  if (!script.trim()) return setExecStatus("Введите команду", "fail");
  const timeout = Number(byId("exec-timeout").value) || 60;
  execBusy = true;
  byId("exec-run").disabled = true;
  const started = performance.now();
  setExecStatus(`Выполняется на ${ids.length} ПК…`);
  try {
    const rows = await invoke("exec_agents", { ids, shell: byId("exec-shell").value, script, timeout });
    renderExecRows(rows);
    const clean = rows.filter(r => r.ok && r.exit_code === 0 && !r.timed_out).length;
    setExecStatus(`Готово за ${Math.round((performance.now() - started) / 100) / 10} с: без ошибок ${clean} из ${rows.length}`);
  } catch (e) {
    setExecStatus(String(e), "fail");
  } finally {
    execBusy = false;
    byId("exec-run").disabled = false;
  }
};

const trafficDialog = byId("traffic");
const trafficStatus = byId("traffic-status");
let trafficBusy = false;
let trafficTimer;

function trafficSetStatus(text, cls = "muted") {
  trafficStatus.textContent = text;
  trafficStatus.className = cls;
}

function fmtBytes(n) {
  if (n < 1024) return n + " Б";
  const units = ["КБ", "МБ", "ГБ", "ТБ"];
  let v = n, i = -1;
  do { v /= 1024; i++; } while (v >= 1024 && i < units.length - 1);
  return (v >= 100 ? v.toFixed(0) : v.toFixed(1)) + " " + units[i];
}

function trafficTable(caption, headers) {
  const table = document.createElement("table");
  const cap = document.createElement("caption");
  cap.textContent = caption;
  const thead = document.createElement("thead");
  const htr = document.createElement("tr");
  for (const h of headers) {
    const th = document.createElement("th");
    th.textContent = h;
    htr.append(th);
  }
  thead.append(htr);
  const tbody = document.createElement("tbody");
  table.append(cap, thead, tbody);
  return { table, tbody };
}

function trafficCells(tr, values, numericFrom = 1) {
  values.forEach((value, i) => {
    const td = document.createElement("td");
    td.textContent = value;
    if (i >= numericFrom) td.className = "num";
    tr.append(td);
  });
}

function attachDomainButton(cell, agentId, site) {
  if (!site.domain) return;
  const btn = document.createElement("button");
  btn.type = "button";
  btn.textContent = "Заблокировать";
  btn.onclick = async () => {
    const unblock = btn.dataset.blocked === "1";
    btn.disabled = true;
    try {
      await invoke("network_domain", {
        id: agentId,
        action: unblock ? "unblock_domain" : "block_domain",
        domain: site.domain,
      });
      btn.dataset.blocked = unblock ? "0" : "1";
      btn.textContent = unblock ? "Заблокировать" : "Разблокировать";
      trafficSetStatus(`${unblock ? "Домен разблокирован" : "Домен заблокирован"}: ${site.domain}`);
    } catch (e) {
      trafficSetStatus(String(e), "fail");
    } finally {
      btn.disabled = false;
    }
  };
  cell.append(btn);
}

function renderTraffic(rows) {
  byId("traffic-result").replaceChildren(...rows.map(row => {
    const box = document.createElement("section");
    box.className = "traffic-agent";
    const title = document.createElement("h3");
    title.textContent = `${row.name || row.id} · ↓ ${fmtBytes(row.total_in)} ↑ ${fmtBytes(row.total_out)} · соединений ${row.connections}`;
    box.append(title);
    if (!row.ok) {
      const err = document.createElement("div");
      err.className = "fail";
      err.textContent = row.message;
      box.append(err);
      return box;
    }
    const apps = trafficTable("Приложения", ["Приложение", "Получено", "Отправлено", "Соединений"]);
    for (const a of row.apps) {
      const tr = document.createElement("tr");
      trafficCells(tr, [a.app, fmtBytes(a.bytes_in), fmtBytes(a.bytes_out), String(a.connections)]);
      apps.tbody.append(tr);
    }
    const sites = trafficTable("Сайты", ["Сайт", "IP", "Получено", "Отправлено", "Соединений", ""]);
    for (const site of row.sites) {
      const tr = document.createElement("tr");
      trafficCells(tr, [
        site.domain || "—",
        site.remote_ip,
        fmtBytes(site.bytes_in),
        fmtBytes(site.bytes_out),
        String(site.connections),
      ], 2);
      const actionCell = document.createElement("td");
      attachDomainButton(actionCell, row.id, site);
      tr.append(actionCell);
      sites.tbody.append(tr);
    }
    box.append(apps.table, sites.table);
    return box;
  }));
}

async function loadTraffic(clear) {
  const ids = [...byId("traffic-agents").querySelectorAll("input:checked")].map(b => b.value);
  if (!ids.length) {
    byId("traffic-result").replaceChildren();
    return trafficSetStatus("Выберите хотя бы один компьютер", "fail");
  }
  if (trafficBusy) return;
  trafficBusy = true;
  try {
    const rows = clear
      ? await invoke("traffic_clear", { ids })
      : await invoke("traffic_snapshot", { ids, topN: Number(byId("traffic-top").value) || 20 });
    renderTraffic(rows);
    const ok = rows.filter(r => r.ok).length;
    trafficSetStatus(
      `${clear ? "Счётчики очищены" : "Обновлено"}: ПК ${ok} из ${rows.length}`,
      ok === rows.length ? "muted" : "fail",
    );
  } catch (e) {
    trafficSetStatus(String(e), "fail");
  } finally {
    trafficBusy = false;
  }
}

function trafficAuto() {
  clearInterval(trafficTimer);
  trafficTimer = undefined;
  if (trafficDialog.open && byId("traffic-auto").checked) {
    trafficTimer = setInterval(() => loadTraffic(false), 2000);
  }
}

byId("traffic-open").onclick = async () => {
  const list = await invoke("list_agents");
  const box = byId("traffic-agents");
  box.replaceChildren(...list.map(agent => {
    const label = document.createElement("label");
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.value = agent.id;
    cb.checked = true;
    label.append(cb, document.createTextNode(agent.name));
    return label;
  }));
  byId("traffic-result").replaceChildren();
  trafficSetStatus(
    list.length ? "" : "Список ПК пуст — добавьте компьютеры в настройках",
    list.length ? "muted" : "fail",
  );
  trafficDialog.showModal();
  trafficAuto();
  if (list.length) loadTraffic(false);
};
byId("traffic-refresh").onclick = () => loadTraffic(false);
byId("traffic-clear").onclick = () => loadTraffic(true);
byId("traffic-close").onclick = () => trafficDialog.close();
byId("traffic-auto").onchange = trafficAuto;
trafficDialog.addEventListener("close", () => {
  clearInterval(trafficTimer);
  trafficTimer = undefined;
});
byId("traffic-all").onclick = () => {
  const boxes = [...byId("traffic-agents").querySelectorAll("input")];
  const selectAll = boxes.some(b => !b.checked);
  for (const b of boxes) b.checked = selectAll;
};

byId("file-close").onclick = () => byId("file-send").close();
byId("file-submit").onclick = async () => {
  const path = byId("file-source").value.trim();
  const status = byId("file-status");
  if (!path) { status.textContent = "Укажите путь к файлу"; return; }
  const button = byId("file-submit");
  button.disabled = true;
  status.textContent = "Отправка…";
  try {
    await invoke("distribute_file", { id: byId("file-send").dataset.agentId, path });
    status.textContent = "Файл отправлен";
  } catch (error) {
    status.textContent = "Не удалось отправить файл: " + String(error);
  } finally {
    button.disabled = false;
  }
};

invoke("master_fingerprint").then(fp => { byId("fp").textContent = fp; });
refresh();
