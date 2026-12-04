const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const taskList = document.querySelector(".empty");
const newButton = document.querySelector(".primary");
const countNode = document.querySelector(".metric strong");
const speedNode = document.querySelectorAll(".metric strong")[1];
const statusNode = document.querySelector(".engine-pill");
let total = 0;
const tasks = new Map();

function safeName(value) {
  const name = (value || "download.bin").replace(/[\\/:*?"<>|\u0000-\u001f]/g, "_").trim();
  return name.slice(0, 160) || "download.bin";
}
function formatBytes(value) {
  if (!Number.isFinite(value) || value < 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let size = value, index = 0;
  while (size >= 1024 && index < units.length - 1) { size /= 1024; index++; }
  return size.toFixed(index === 0 ? 0 : 2) + " " + units[index];
}
function renderTask(id, filename, destination) {
  taskList.classList.remove("empty");
  taskList.classList.add("task-list");
  const row = document.createElement("div");
  row.className = "download-row";
  row.dataset.task = id;
  const heading = document.createElement("div");
  heading.className = "download-row-heading";
  const name = document.createElement("strong");
  name.textContent = filename;
  const state = document.createElement("span");
  state.textContent = "正在连接…";
  const path = document.createElement("small");
  path.textContent = destination;
  const track = document.createElement("div");
  track.className = "progress-track";
  const fill = document.createElement("div");
  fill.className = "progress-fill";
  track.append(fill);
  const detail = document.createElement("small");
  detail.textContent = "等待数据…";
  heading.append(name, state);
  row.append(heading, path, track, detail);
  taskList.append(row);
  return { row, state, fill, detail };
}
async function begin(item) {
  let url;
  try { url = new URL(item.url); } catch { statusNode.textContent = "下载链接无效"; return; }
  if (!["http:", "https:"].includes(url.protocol)) {
    statusNode.textContent = "仅支持 HTTP/HTTPS 直链";
    return;
  }
  const filename = safeName(item.title || url.pathname.split("/").pop() || "download.bin");
  const id = item.url + "::" + Date.now() + "::" + Math.random();
  try {
    const destination = await invoke("prepare_download_path", { filename });
    const view = renderTask(id, filename, destination);
    tasks.set(item.url, { ...view, destination, downloaded: 0, speed: 0, lastAt: performance.now(), lastBytes: 0 });
    await invoke("start_download", { url: item.url, destination, connections: 8 });
    total += 1;
    countNode.textContent = String(total);
    statusNode.textContent = "下载任务已启动";
  } catch (error) {
    statusNode.textContent = "无法启动下载：" + error;
  }
}

newButton.disabled = false;
newButton.addEventListener("click", async () => {
  const url = prompt("输入可直接访问的 HTTP/HTTPS 下载链接：");
  if (!url) return;
  await begin({ url, title: url });
});

const listenersReady = Promise.all([
  listen("browser-task", event => { void begin(event.payload); }),
  listen("download-progress", event => {
  const p = event.payload;
  const task = tasks.get(p.url);
  if (!task) return;
  const now = performance.now();
  const elapsed = Math.max((now - task.lastAt) / 1000, 0.001);
  task.speed = Math.max(0, (p.downloaded - task.lastBytes) / elapsed);
  task.downloaded = p.downloaded;
  task.lastBytes = p.downloaded;
  task.lastAt = now;
  const percent = p.total > 0 ? Math.min(100, p.downloaded / p.total * 100) : 0;
  task.fill.style.width = percent.toFixed(1) + "%";
  task.state.textContent = p.total > 0 ? percent.toFixed(1) + "%" : "正在下载";
  task.detail.textContent = formatBytes(p.downloaded) + (p.total > 0 ? " / " + formatBytes(p.total) : "") + " · " + formatBytes(task.speed) + "/s";
  const aggregate = [...tasks.values()].reduce((sum, item) => sum + (item.speed || 0), 0);
  speedNode.innerHTML = formatBytes(aggregate) + "<em>/s</em>";
  }),
  listen("download-finished", event => {
  const result = event.payload;
  const task = tasks.get(result.url);
  if (task) {
    task.state.textContent = result.ok ? "已完成" : "下载失败";
    task.state.style.color = result.ok ? "#22c55e" : "#f87171";
    if (result.ok) task.fill.style.width = "100%";
    task.detail.textContent = result.ok ? "保存位置：" + result.destination : (result.error || "未知错误");
    task.speed = 0;
  }
  const aggregate = [...tasks.values()].reduce((sum, item) => sum + (item.speed || 0), 0);
  speedNode.innerHTML = formatBytes(aggregate) + "<em>/s</em>";
  statusNode.textContent = result.ok ? "最近一次下载已完成" : "下载失败：" + result.error;
  })
]);
let drainingBrowserTasks = false;
async function drainBrowserTasks() {
  if (drainingBrowserTasks) return;
  drainingBrowserTasks = true;
  try {
    const pending = await invoke("drain_browser_tasks");
    for (const item of pending) void begin(item);
  } catch (error) {
    statusNode.textContent = "读取浏览器待处理任务失败：" + error;
  } finally {
    drainingBrowserTasks = false;
  }
}
listenersReady.then(async () => {
  await drainBrowserTasks();
  window.setInterval(() => { void drainBrowserTasks(); }, 1000);
});
statusNode.textContent = "HTTP 下载引擎已连接";
