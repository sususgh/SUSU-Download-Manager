const list=document.getElementById("items"),status=document.getElementById("status");
let resources=[];
async function scan(){
  const [tab]=await chrome.tabs.query({active:true,currentWindow:true});
  if(!tab?.id){status.textContent="没有活动标签页";return;}
  try{
    const r=await chrome.tabs.sendMessage(tab.id,{type:"SUSU_SCAN_PAGE"});
    resources=r?.resources||[];list.replaceChildren();
    resources.forEach((item,index)=>{
      const row=document.createElement("div");row.className="item";
      const label=document.createElement("label");
      const check=document.createElement("input");check.type="checkbox";check.checked=true;check.dataset.index=index;
      const title=document.createElement("span");title.textContent=" "+item.kind+" · "+item.title;
      label.append(check,title);
      const url=document.createElement("div");url.className="url";url.textContent=item.url;
      row.append(label,url);list.append(row);
    });
    status.textContent="发现 "+resources.length+" 个资源";
  }catch{status.textContent="此页面受浏览器限制，无法扫描。";}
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
  status.textContent="已发送 "+count+" 个任务到 SUSU 下载器";
}
document.getElementById("scan").addEventListener("click",scan);
document.getElementById("send").addEventListener("click",send);
scan();