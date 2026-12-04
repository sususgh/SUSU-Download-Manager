const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const list = document.querySelector("#task-list");
const statusPill = document.querySelector(".engine-pill");
const footerStatus = document.querySelector("#footer-status");
const tasks = new Map();

const themeButtons = [...document.querySelectorAll("[data-theme-choice]")];
function setTheme(theme) {
  const selected = theme === "tech" ? "tech" : "classic";
  document.body.dataset.theme = selected;
  themeButtons.forEach(button => {
    const active = button.dataset.themeChoice === selected;
    button.classList.toggle("active", active);
    button.setAttribute("aria-pressed", String(active));
  });
  try { localStorage.setItem("susu-dm-theme", selected); } catch { /* storage may be unavailable */ }
}
themeButtons.forEach(button => button.addEventListener("click", () => setTheme(button.dataset.themeChoice)));
let savedTheme = "classic";
try { savedTheme = localStorage.getItem("susu-dm-theme") || "classic"; } catch { /* use default */ }
setTheme(savedTheme);

let filter = "all";
let totalBytes = 0;
let activeCount = 0;
const fmt = bytes => {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let n = bytes, i = 0;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return n.toFixed(i ? 2 : 0) + " " + units[i];
};
function safeName(value) {
  const name = (value || "download.bin").replace(/[\\/:*?"<>|\u0000-\u001f]/g, "_").trim();
  return name.slice(0, 160) || "download.bin";
}
function fileIcon(name) {
  const ext = (name.split(".").pop() || "").toLowerCase();
  if (["mp4","mkv","mov","avi","webm"].includes(ext)) return "▶";
  if (["mp3","wav","flac","m4a","ogg"].includes(ext)) return "♫";
  if (["zip","7z","rar","tar","gz"].includes(ext)) return "▦";
  if (["exe","msi","dmg","deb","rpm"].includes(ext)) return "⚙";
  if (["pdf","doc","docx","txt","xlsx","pptx"].includes(ext)) return "▤";
  return "↓";
}
function renderTask(task) {
  const row = document.createElement("div");
  row.className = "download-row";
  row.dataset.url = task.url;
  const file = document.createElement("div");
  file.className = "file-cell";
  const icon = document.createElement("span");
  icon.className = "file-type-icon";
  icon.textContent = fileIcon(task.name);
  const title = document.createElement("div");
  title.className = "file-name";
  const name = document.createElement("strong");
  name.textContent = task.name;
  const source = document.createElement("small");
  source.textContent = task.url;
  title.append(name, source);
  file.append(icon, title);
  const size = document.createElement("span");
  size.className = "row-size";
  size.textContent = "获取中…";
  const progress = document.createElement("div");
  progress.className = "progress-cell";
  const track = document.createElement("div");
  track.className = "progress-track";
  const fill = document.createElement("div");
  fill.className = "progress-fill";
  track.append(fill);
  const label = document.createElement("small");
  label.className = "progress-label";
  label.textContent = "等待数据";
  progress.append(track, label);
  const speed = document.createElement("span");
  speed.className = "row-speed";
  speed.textContent = "—";
  const state = document.createElement("span");
  state.className = "row-status";
  state.textContent = "连接中";
  row.append(file, size, progress, speed, state);
  list.classList.remove("empty");
  list.classList.add("task-list");
  list.append(row);
  return { row, size, fill, label, speed, state };
}
function updateStats() {
  const all = [...tasks.values()];
  document.querySelector("#total-count").textContent = all.length;
  document.querySelector("#active-count").textContent = all.filter(t => t.status === "active").length;
  document.querySelector("#today-count").textContent = fmt(totalBytes);
  const speed = all.reduce((sum, t) => sum + (t.speed || 0), 0);
  document.querySelector("#speed-value").textContent = fmt(speed) + "/s";
  const allCategory = document.querySelector('[data-filter="all"] b');
  if (allCategory) allCategory.textContent = all.length;
}
function applyFilters() {
  const query = document.querySelector("#task-search").value.trim().toLowerCase();
  for (const task of tasks.values()) {
    const matchesText = !query || task.name.toLowerCase().includes(query) || task.url.toLowerCase().includes(query);
    const matchesFilter = filter === "all" ||
      (filter === "active" && task.status === "active") ||
      (filter === "complete" && task.status === "complete") ||
      (filter === "error" && task.status === "error") ||
      (filter === "paused" && task.status === "paused") ||
      (["document","video","music","archive","program"].includes(filter) && task.category === filter);
    task.view.row.hidden = !(matchesText && matchesFilter);
  }
}
function categoryFor(name) {
  const ext = (name.split(".").pop() || "").toLowerCase();
  if (["mp4","mkv","mov","avi","webm"].includes(ext)) return "video";
  if (["mp3","wav","flac","m4a","ogg"].includes(ext)) return "music";
  if (["zip","7z","rar","tar","gz"].includes(ext)) return "archive";
  if (["exe","msi","dmg","deb","rpm"].includes(ext)) return "program";
  if (["pdf","doc","docx","txt","xlsx","pptx"].includes(ext)) return "document";
  return "other";
}
async function begin(item) {
  let parsed;
  try { parsed = new URL(item.url); } catch { footerStatus.textContent = "下载链接无效"; return; }
  if (!["http:","https:"].includes(parsed.protocol)) {
    footerStatus.textContent = "仅支持 HTTP/HTTPS 直链";
    return;
  }
  if ([...tasks.values()].some(t => t.url === item.url && t.status === "active")) return;
  const name = safeName(item.title || decodeURIComponent(parsed.pathname.split("/").pop() || "download.bin"));
  try {
    const destination = await invoke("prepare_download_path", { filename: name });
    const task = { url: item.url, name, destination, status: "active", speed: 0, downloaded: 0, total: 0, lastAt: performance.now(), lastBytes: 0, category: categoryFor(name) };
    task.view = renderTask(task);
    tasks.set(item.url + "::" + Date.now(), task);
    await invoke("start_download", { url: item.url, destination, connections: 8 });
    footerStatus.textContent = "已加入下载：" + name;
    updateStats();
    applyFilters();
  } catch (error) {
    footerStatus.textContent = "启动下载失败：" + error;
  }
}
function askForDownload() {
  const url = window.prompt("请输入可直接访问的 HTTP 或 HTTPS 文件地址：");
  if (url && url.trim()) void begin({ url: url.trim(), title: url.trim() });
}
document.querySelectorAll(".add-download").forEach(button => button.addEventListener("click", askForDownload));
document.querySelectorAll(".category").forEach(button => button.addEventListener("click", () => {
  document.querySelectorAll(".category").forEach(item => item.classList.remove("active"));
  button.classList.add("active");
  filter = button.dataset.filter;
  const captions = {all:"所有下载任务",active:"正在下载",paused:"已暂停",complete:"已完成",error:"下载失败",document:"文档",video:"视频",music:"音乐",archive:"压缩文件",program:"程序"};
  document.querySelector("#list-caption").textContent = captions[filter] || "下载任务";
  document.querySelector("h1").textContent = button.textContent.trim();
  applyFilters();
}));
document.querySelector("#task-search").addEventListener("input", applyFilters);
document.querySelector("#sort-order").addEventListener("change", event => {
  const rows = [...list.querySelectorAll(".download-row")];
  if (event.target.value === "name") rows.sort((a,b) => a.querySelector(".file-name strong").textContent.localeCompare(b.querySelector(".file-name strong").textContent));
  else rows.reverse();
  rows.forEach(row => list.append(row));
});

const listenersReady = Promise.all([
  listen("browser-task", event => { void begin(event.payload); }),
  listen("download-progress", event => {
    const p = event.payload;
    const task = [...tasks.values()].find(t => t.url === p.url && t.status === "active");
    if (!task) return;
    const now = performance.now();
    const elapsed = Math.max((now - task.lastAt) / 1000, .001);
    task.speed = Math.max(0, (p.downloaded - task.lastBytes) / elapsed);
    task.downloaded = p.downloaded;
    task.total = p.total || 0;
    task.lastBytes = p.downloaded;
    task.lastAt = now;
    totalBytes = [...tasks.values()].reduce((sum, t) => sum + t.downloaded, 0);
    const percent = task.total > 0 ? Math.min(100, task.downloaded / task.total * 100) : 0;
    task.view.fill.style.width = percent.toFixed(1) + "%";
    task.view.label.textContent = task.total ? percent.toFixed(1) + "% · " + fmt(task.downloaded) + " / " + fmt(task.total) : fmt(task.downloaded);
    task.view.size.textContent = task.total ? fmt(task.total) : "未知";
    task.view.speed.textContent = fmt(task.speed) + "/s";
    updateStats();
  }),
  listen("download-finished", event => {
    const result = event.payload;
    const task = [...tasks.values()].find(t => t.url === result.url && t.status === "active");
    if (!task) return;
    task.speed = 0;
    task.status = result.ok ? "complete" : "error";
    task.view.state.textContent = result.ok ? "已完成" : "失败";
    task.view.state.style.color = result.ok ? "#32945a" : "#c54d4d";
    if (result.ok) {
      task.view.fill.style.width = "100%";
      task.view.label.textContent = "100% · 下载完成";
      task.view.speed.textContent = "—";
      footerStatus.textContent = "下载完成：" + task.name;
    } else {
      task.view.label.textContent = result.error || "下载失败";
      task.view.speed.textContent = "—";
      footerStatus.textContent = "下载失败：" + (result.error || "未知错误");
    }
    updateStats();
    applyFilters();
  })
]);
let draining = false;
async function drainBrowserTasks() {
  if (draining) return;
  draining = true;
  try {
    const pending = await invoke("drain_browser_tasks");
    for (const item of pending) void begin(item);
  } catch (error) {
    footerStatus.textContent = "读取浏览器任务失败：" + error;
  } finally { draining = false; }
}
listenersReady.then(async () => {
  await drainBrowserTasks();
  window.setInterval(() => { void drainBrowserTasks(); }, 1000);
  statusPill.innerHTML = "<i></i> 下载引擎已连接";
  footerStatus.textContent = "准备就绪";
});
updateStats();
