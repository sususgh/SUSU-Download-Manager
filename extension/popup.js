const list=document.getElementById("items"),status=document.getElementById("status"),capture=document.getElementById("capture");
let resources=[];
const unique=items=>[...new Map(items.filter(x=>x?.url&&/^https?:\/\//i.test(x.url)).map(x=>[x.url,x])).values()];
function render(){
  list.replaceChildren();
  resources.forEach((item,index)=>{
    const row=document.createElement("div");row.className="item";
    const label=document.createElement("label");
    const check=document.createElement("input");check.type="checkbox";check.checked=true;check.dataset.index=index;
    const title=document.createElement("span");title.textContent=" "+(item.kind||"resource")+" · "+(item.title||item.url);
    label.append(check,title);
    const url=document.createElement("div");url.className="url";url.textContent=item.url;
    row.append(label,url);list.append(row);
  });
}
async function refreshCaptured(){
  const state=await chrome.runtime.sendMessage({type:"SUSU_GET_CAPTURED"});
  capture.checked=state?.enabled===true;
  resources=unique(state?.requests||[]);
  render();status.textContent="嗅探记录："+resources.length+" 条";
}
async function scan(){
  const [tab]=await chrome.tabs.query({active:true,currentWindow:true});
  if(!tab?.id){status.textContent="没有活动标签页";return;}
  try{
    const r=await chrome.tabs.sendMessage(tab.id,{type:"SUSU_SCAN_PAGE"});
    resources=unique([...(r?.resources||[]),...resources]);render();
    status.textContent="当前网页资源与网络嗅探记录共 "+resources.length+" 条";
  }catch{status.textContent="此页面受浏览器限制，无法扫描 DOM；仍可查看已捕获的网络记录。";}
}
async function send(){
  const selected=[...list.querySelectorAll("input:checked")].map(x=>resources[Number(x.dataset.index)]).filter(Boolean);
  if(!selected.length){status.textContent="请先选择资源";return;}
  let count=0;
  for(const item of selected){
    try{
      const r=await chrome.runtime.sendMessage({type:"SUSU_ENQUEUE",item});
      if(!r?.ok)throw new Error(r?.error||"桌面端未接受任务");
      count++;
    }catch(e){status.textContent="已发送 "+count+"/"+selected.length+"；"+e.message;return;}
  }
  status.textContent="已发送 "+count+" 个任务到 SUSU 桌面下载器";
}
capture.addEventListener("change",async()=>{await chrome.runtime.sendMessage({type:"SUSU_SET_CAPTURE",enabled:capture.checked});status.textContent=capture.checked?"已启用 HTTP/HTTPS URL 嗅探":"已暂停嗅探";});
document.getElementById("scan").addEventListener("click",scan);
document.getElementById("send").addEventListener("click",send);
document.getElementById("clear").addEventListener("click",async()=>{await chrome.runtime.sendMessage({type:"SUSU_CLEAR_CAPTURE"});resources=[];render();status.textContent="嗅探记录已清空";});
refreshCaptured();
