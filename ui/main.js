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
invoke("master_fingerprint").then(fp => { byId("fp").textContent = fp; });
refresh();
