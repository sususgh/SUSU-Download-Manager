const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const taskList = document.querySelector(".empty");
const newButton = document.querySelector(".primary");
const countNode = document.querySelector(".metric strong");
const speedNode = document.querySelectorAll(".metric strong")[1];
const statusNode = document.querySelector(".engine-pill");
let total = 0;

function safeName(value) {
  const name = (value || "download").replace(/[\\/:*?"<>|\u0000-\u001f]/g, "_").trim();
  return name.slice(0, 160) || "download";
}

async function begin(item) {
  let suggested;
  try {
    suggested = safeName(item.title || new URL(item.url).pathname.split("/").pop() || "download.bin");
  } catch {
    alert("下载链接无效。");
    return;
  }
  const destination = prompt("保存文件的完整路径：", suggested);
  if (!destination) return;
  try {
    await invoke("start_download", { url: item.url, destination, connections: 8 });
    total += 1;
    countNode.textContent = String(total);
    taskList.innerHTML = "";
    const row = document.createElement("div");
    row.className = "empty";
    row.textContent = "已提交下载任务：" + suggested + "（完成状态将在通知中显示）";
    taskList.appendChild(row);
  } catch (error) {
    alert("无法启动下载：" + error);
  }
}

newButton.disabled = false;
newButton.addEventListener("click", async () => {
  const url = prompt("输入可直接访问的 HTTP/HTTPS 下载链接：");
  if (!url) return;
  await begin({ url, title: url });
});

listen("browser-task", event => begin(event.payload));
listen("download-finished", event => {
  const result = event.payload;
  statusNode.textContent = result.ok ? "最近一次下载已完成" : "下载失败：" + result.error;
  statusNode.style.color = result.ok ? "#16a34a" : "#dc2626";
  if (result.ok) alert("下载完成：" + result.destination);
  else alert("下载失败：" + result.error);
});
statusNode.textContent = "HTTP 下载引擎已接入（基础版）";
speedNode.innerHTML = "— <em>MB/s</em>";
