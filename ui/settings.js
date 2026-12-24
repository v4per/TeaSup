const { invoke } = window.__TAURI__.core;
const byId = id => document.getElementById(id);
let catalog = { entries: [], connection: {} };

function addRow(entry = {}) {
  const tr = document.createElement("tr");
  tr.dataset.id = entry.id || ("pc-" + crypto.randomUUID().slice(0, 8));
  tr.innerHTML = `<td><input class="name" value="" /></td>
    <td><input class="address" value="" placeholder="192.168.1.21 или PC-01" /></td>
    <td><input class="mac" value="" placeholder="02:1A:2B:3C:4D:5E" /></td>
    <td><button class="del" title="Удалить">×</button></td>`;
  tr.querySelector(".name").value = entry.name || "";
  tr.querySelector(".address").value = entry.address || "";
  tr.querySelector(".mac").value = entry.mac || "";
  tr.querySelector(".del").onclick = () => tr.remove();
  byId("rows").appendChild(tr);
}

function collectEntries() {
  const out = [];
  for (const tr of byId("rows").children) {
    out.push({
      id: tr.dataset.id,
      name: tr.querySelector(".name").value.trim(),
      address: tr.querySelector(".address").value.trim(),
      mac: tr.querySelector(".mac").value.trim() || null,
      port: 11100,
      fingerprint: "",
      trusted: false,
    });
  }
  return out;
}

function loadIfaces() {
  return invoke("list_interfaces").then(list => {
    const sel = byId("iface");
    const current = catalog.connection.wol_interface || "";
    sel.replaceChildren(new Option("Автоматически", ""));
    for (const i of list) {
      sel.appendChild(new Option(`${i.name} (${i.address} / ${i.broadcast})`, i.name));
    }
    sel.value = current;
  });
}

async function load() {
  catalog = await invoke("get_catalog");
  byId("rows").replaceChildren();
  for (const e of catalog.entries) addRow(e);
  const c = catalog.connection || {};
  byId("discovery").checked = c.discovery_enabled !== false;
  byId("timeout").value = c.connect_timeout_ms ?? 3000;
  await loadIfaces();
}

byId("add-row").onclick = () => addRow();
byId("reload-ifaces").onclick = loadIfaces;
document.querySelectorAll("nav button").forEach(b => {
  b.onclick = () => {
    document.querySelectorAll("nav button").forEach(x => x.classList.toggle("active", x === b));
    document.querySelectorAll("section").forEach(s => s.classList.toggle("active", s.id === b.dataset.tab));
  };
});

byId("save").onclick = async () => {
  const msg = byId("save-msg");
  const payload = {
    entries: collectEntries(),
    connection: {
      discovery_enabled: byId("discovery").checked,
      connect_timeout_ms: Number(byId("timeout").value) || 3000,
      wol_interface: byId("iface").value,
    },
  };
  try {
    await invoke("apply_catalog", { catalog: payload });
    msg.textContent = "Сохранено";
    msg.className = "ok";
  } catch (e) {
    msg.textContent = "Ошибка: " + e;
    msg.className = "err";
  }
};
byId("cancel").onclick = () => load();
load();
