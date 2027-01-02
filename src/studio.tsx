import {useState,useEffect,useRef} from "react";
import {getCurrentWebviewWindow} from "@tauri-apps/api/webviewWindow";
import {invoke} from "@tauri-apps/api/core";
import {Star,ExternalLink,Check,Plus,RefreshCw,Monitor,Sunset,RotateCcw,Power,Play,Pause,CloudMoon,ShieldCheck,Palette} from "lucide-react";
import {rpc} from "./destinations";
import tidal from "../integrations/themes/tidal.svg?raw";
import dawn from "../integrations/themes/dawn.svg?raw";
import pine from "../integrations/themes/pine.svg?raw";
const sources:Record<string,string>={tidal,dawn,pine}
const presets=[{key:"tidal",label:"月潮"},{key:"dawn",label:"绯暮"},{key:"pine",label:"松岚"}]
const preset=(key:string,on:boolean)=>"data:image/svg+xml;charset=utf-8,"+encodeURIComponent(on?sources[key]:sources[key].replace("</style>","*{animation:none!important}</style>"))
type Scene={key:string;opacity:number;blur:number;motion:boolean}
const initial:Scene={key:"tidal",opacity:56,blur:0,motion:true}
const refresh=()=>window.dispatchEvent(new Event("wall-applied"));
const tabs=["SkillBox","Antigravity","DeepSeek","Codex"];
function Layer({scene,preview=false,playing}:{scene:Scene;preview?:boolean;playing?:boolean}){
 const [src,S]=useState(""),[error,E]=useState(false);
 const [active,A]=useState(document.hasFocus()&&!document.hidden);
 const video=useRef<HTMLVideoElement>(null);
 const key=scene.key,film=/\.(mp4|webm)$/.test(key);
 useEffect(()=>{
 const sync=()=>A(document.hasFocus()&&!document.hidden);
 for(const e of ["focus","blur","visibilitychange"])window.addEventListener(e,sync);
 return ()=>{for(const e of ["focus","blur","visibilitychange"])window.removeEventListener(e,sync)}
 },[]);
 useEffect(()=>{
 let closed=false,url="";S("");E(false);if(!key||sources[key])return;
 invoke<ArrayBuffer>("media",{key}).then(bytes=>{
 if(closed)return;
 const ext=key.split(".").pop()||"png";
 url=URL.createObjectURL(new Blob([bytes],{type:(film?"video/":"image/")+(ext==="jpg"?"jpeg":ext)}));S(url)
 }).catch(()=>{if(!closed)E(true)});
 return ()=>{closed=true;if(url)URL.revokeObjectURL(url)}
 },[key]);
 const on=scene.motion&&(playing??active)&&!matchMedia("(prefers-reduced-motion: reduce)").matches;
 useEffect(()=>{if(!video.current)return;if(on)video.current.play().catch(()=>{});else video.current.pause()},[on,src]);
 const link=sources[key]?preset(key,on):src;
 if(error)return preview?<div className="wall-error">无法播放，请重新选择兼容的素材</div>:null;
 if(!link)return null;
 return <div className="wall-surface" style={{opacity:scene.opacity/100,filter:"blur("+scene.blur+"px)"}}>{film?<video ref={video} src={link} muted loop playsInline preload="auto" onError={()=>E(true)}/>:<img alt="" src={link} onError={()=>E(true)}/>}</div>
}
export function Wall(){
 const [v,V]=useState<Scene|null>(null)
 useEffect(()=>{const load=()=>rpc("studio_active").then(v=>V(v?.key?v:null)).catch(()=>{});load();window.addEventListener("wall-applied",load);return()=>window.removeEventListener("wall-applied",load)},[])
 return v?<div className="shell-wall"><Layer scene={v}/></div>:null
}
type Props={notify:(x:string)=>void}
export function Startup({notify}:Props){
 const [on,O]=useState(false),[busy,B]=useState(false)
 useEffect(()=>{rpc("studio_read").then(s=>O(!!s?.startup)).catch(()=>{})},[])
 return <div className="box boot-box"><Power/><div><b>登录 Windows 后启动</b><p>静默进入托盘，恢复上次固定的面板。不会启动其他 AI 应用。</p></div><button role="switch" aria-checked={on} className="boot-switch" disabled={busy} onClick={async()=>{B(true);try{const r=await rpc("studio_startup",{value:!on});O(!!r.startup);notify(r.startup?"已开启登录自启":"已关闭登录自启")}catch(e){notify(String(e))}finally{B(false)}}}>{on?"已开启":"已关闭"}</button></div>
}
export function Studio({notify}:Props){
 const [host,H]=useState("SkillBox"),[data,D]=useState<any>({}),[busy,B]=useState(false),[scene,S]=useState<Scene>(initial);
 const apply=(p:Partial<Scene>)=>S(v=>({...v,...p}))
 const ag=host==="Antigravity",ds=host==="DeepSeek",cx=host==="Codex";
 const read=async(reset=false)=>{try{const s=await rpc("studio_read");D(s||{});if(reset&&s?.SkillBox?.key)S(s.SkillBox)}catch(e){notify(String(e))}}
 useEffect(()=>{read(true)},[])
 const gallery=[...presets,...(data.items||[])];
 const selected=gallery.find(x=>x.key===scene.key);
 const enabled=data[host]?.key;
 const unsupported=ag&&/\.(mp4|webm|gif)$/.test(scene.key);
 async function doIt(action:string,value?:any){
 if(busy)return;
 if(action==="plugin"&&!confirm(value?"添加 SkillBox 本地背景插件并备份 DeepSeek 桌面插件清单？请在保存工作后重启 DeepSeek。":"停用 SkillBox 背景插件？重启 DeepSeek 后生效。"))return;
 if(action==="apply"&&ag&&!value.key&&!confirm("将 SkillBox 自有主题移入备份目录？建议先在 Antigravity 中选回原来的预设。"))return;
 B(true);try{
 const r=await rpc("studio_"+action,{target:host,value});if(!r)return;
 if(action==="open")return;
 D(r);
 if(action==="import")apply({key:r.imported});
 if(action==="plugin")notify("配置已备份，重启 DeepSeek 后生效");
 if(action==="apply"){
 refresh();notify(!value.key?"已取消这款应用的 SkillBox 背景":ag?"主题已生成，请到 Antigravity 选择「SkillBox · 夜航」":ds?"已保存，请在 DeepSeek 中查看":"已应用到 SkillBox")
 }
 }catch(e){notify(String(e))}finally{B(false)}
 }
 const label=ag?"更新主题包":ds?"应用到 DeepSeek":"应用到 SkillBox";
 return <div className="studio"><div className="line"><h2>动态壁纸</h2><div className="grow"/><button className="btn" disabled={busy} onClick={()=>doIt("import")}><Plus/>导入本地素材</button></div>
 <div className="scene-tabs">{tabs.map(t=><button key={t} aria-pressed={host===t} disabled={busy} onClick={()=>{H(t);S(old=>data[t]?.key?data[t]:{...old,blur:t==="Antigravity"?0:old.blur})}}>{t}</button>)}</div>
 {cx?<CodexStudio {...{scene,apply,gallery,notify}}/>:<>
 <div className="studio-grid">
 <section className="wall-preview"><Layer scene={scene} preview/><div className="preview-meta"><span><Monitor/> {host} · 预览</span><button title={scene.motion?"暂停动画":"播放动画"} onClick={()=>apply({motion:!scene.motion})}>{scene.motion?<Pause/>:<Play/>}</button></div><div className="scene-caption"><small>LOCAL SCENES</small><strong>{selected?.label||"本地素材"}</strong></div></section>
 <div className="box adjust"><h3><Palette/>画面调节</h3>{(["opacity","blur"] as const).map(k=><label key={k}>{k==="opacity"?"背景强度":"高斯模糊"}<b>{ag&&k==="blur"?"由应用控制":scene[k]+(k==="opacity"?"%":" px")}</b><input aria-label={k} disabled={ag&&k==="blur"} type="range" min={k==="opacity"?5:0} max={k==="opacity"?95:24} value={scene[k]} onChange={e=>apply({[k]:Number(e.target.value)})}/></label>)}
 <div className="grow"/><button className="primary" disabled={busy||unsupported||(ds&&!data.dsh)} onClick={()=>doIt("apply",scene)}><Check/>{label}</button>
 <button className="plain" disabled={busy||(!enabled&&!(ag&&data.ag))} onClick={()=>doIt("apply",{key:""})}><RotateCcw/>恢复原背景</button></div>
 </div>
 <div className="scene-grid">{gallery.map((v,i)=><button key={v.key} className="scene-tile" aria-pressed={v.key===scene.key} onClick={()=>apply({key:v.key})}><div>{i<3?<img alt="" src={preset(v.key,false)}/>:<CloudMoon/>}{v.key===scene.key&&<Check/>}</div><span>{v.label}</span><small>{v.key===enabled?"使用中":i<3?"动态场景":"本地文件"}</small></button>)}</div>
 <div className="box scene-guide"><Sunset/><div><b>{ag?data.ag?"主题包已就绪":"安装为独立的官方格式主题":ds?data.online&&data.dsh?"背景插件已连接":data.dsh?"插件已登记，等待客户端连接":"连接 DeepSeek 桌面版":"本机素材库"}</b><p>{ag?unsupported?"请选择内置动画、PNG、JPG 或 WebP。":"在 Antigravity App 2.42+ 的设置 → 外观 → 预设中选择「SkillBox · 夜航」。初次添加可能需要重启。":ds?"先添加插件，保存工作并重启 DeepSeek。应用后由插件读取背景，清除背景可恢复其他外观插件。":"支持 PNG、JPG、WebP、GIF、MP4 和 WebM，最大 128 MB。视频静音循环，窗口失焦时暂停。素材保存在本机。"}</p></div>
 {ds&&<><button className="plain" title="检查插件" onClick={()=>read()}><RefreshCw/></button><button className="btn" disabled={busy} onClick={()=>doIt("plugin",!data.dsh)}>{data.dsh?"停用插件":"添加插件"}</button></>}</div>
 </>}
 <Startup notify={notify}/></div>
}

// A separate transparent, non-activating window. It can request only its current asset.
export function Decoration(){
 const [scene,setScene]=useState<Scene|null>(null);
 const [view,setView]=useState({visible:false,limit:.75});
 useEffect(()=>{
  const win=getCurrentWebviewWindow();
  let stale=false, changed=false, moved=false;
  const off=win.listen<Scene|null>("wall-scene",e=>{changed=true;setScene(e.payload)});
  const geo=win.listen<{visible:boolean;limit?:number}>("wall-view",e=>{moved=true;setView(v=>({...v,...e.payload}))});
  Promise.all([off,geo]).then(()=>rpc("wall_config")).then(v=>{
    if(stale)return;
    if(!changed)setScene(v.scene);
    if(!moved)setView({visible:v.visible, limit:v.limit});
  });
  return ()=>{stale=true;off.then(f=>f());geo.then(f=>f())}
 },[]);
 return <div className="cx-wall" style={{clipPath:"inset(0 0 "+(100-view.limit*100)+"% 0)"}}>
  {scene?.key&&!scene.key.startsWith("we-")&&<Layer scene={{...scene,opacity:scene.opacity*.25}} playing={view.visible}/>}
 </div>
}
type Project={rev?:string;size?:number;key:string;label:string;kind:string;group:string;preview:boolean}
function EnginePreview({row}:{row:Project}){
 const [url,U]=useState("");
 useEffect(()=>{
   U("");if(!row.preview)return;
   let gone=false,href="";
   invoke<ArrayBuffer>("media",{key:row.key}).then(bytes=>{
     if(gone)return;
     href=URL.createObjectURL(new Blob([bytes]));U(href)
   }).catch(()=>{});
   return ()=>{gone=true;if(href)URL.revokeObjectURL(href)}
 },[row.key,row.preview,row.rev])
 return url?<img alt="" src={url}/>:<CloudMoon/>
}
function CodexStudio({scene,apply,gallery,notify}:Props&{scene:Scene;apply:(p:Partial<Scene>)=>void;gallery:{key:string;label:string}[]}){
 const [mode,M]=useState("standard"), [engine,W]=useState(false), [assets,A]=useState<Project[]>([]);
 const [info,S]=useState<any>({}),[loading,L]=useState(false),[busy,B]=useState(false);
 const [query,Q]=useState(""),[selection,P]=useState(""),[error,E]=useState(""),[limit,N]=useState(12);
 const immersion=mode==="immersive";
 const stock=gallery.find(g=>g.key===scene.key);
 const row=assets.find(v=>v.key===selection);
 const [favorites,setFavorites]=useState<string[]>(()=>{
   try{const keys=JSON.parse(localStorage.getItem("cx-favorites")||"[]");return Array.isArray(keys)?keys:[]}catch{return []}
 });
 const [only,filterFav]=useState(false),[minutes,rotate]=useState(0),[syncError,warn]=useState(""),[synced,time]=useState("");
 const [tuning,tune]=useState({fps:12,power:true,glass:80,code:84,chat:20});
 const pending=useRef(false);
 const favorite=favorites.includes(selection);
 const queue=assets.filter(v=>favorites.includes(v.key)&&v.key!==selection).map(v=>v.key).slice(0,48);
 const stream=engine&&(row?.kind==="场景"||(row?.size||0)>128*1024*1024);
 const canBlur=!engine||immersion;
 function toggle(){
   const list=favorite?favorites.filter(x=>x!==selection):[...favorites,selection];
   setFavorites(list);try{localStorage.setItem("cx-favorites",JSON.stringify(list))}catch{notify("收藏仅本次有效")}
 }
 const rows=assets.filter(x=>(!only||favorites.includes(x.key))&&(x.label+" "+x.group+" "+x.kind).toLowerCase().includes(query.trim().toLowerCase()));
 async function load(refresh=false,prefer="",silent=false){
  if(pending.current)return;
  pending.current=true;
  if(!silent){L(true);E("")}
  try{
   const lib=await rpc("cx_library",{refresh,sync:!refresh});
   A(old=>JSON.stringify(old)===JSON.stringify(lib.rows)?old:lib.rows);
   P(old=>lib.rows.some((v:Project)=>v.key===(prefer||old))?(prefer||old):(!old&&!silent?lib.rows[0]?.key||"":""));
   warn(lib.rows.length?"":"没有兼容项目。请在创意工坊订阅并等待下载完成。");
   time(new Date().toLocaleTimeString("zh-CN",{hour12:false}));
  }catch(e){warn(String(e))}finally{pending.current=false;L(false)}
 }
 useEffect(()=>{
   if(!engine)return;
   const sync=()=>{if(!document.hidden)void load(false,"",true)};
   const timer=setInterval(sync,6500);
   window.addEventListener("focus",sync);document.addEventListener("visibilitychange",sync);
   return ()=>{clearInterval(timer);window.removeEventListener("focus",sync);document.removeEventListener("visibilitychange",sync)}
 },[engine]);
 useEffect(()=>{
  let gone=false;
  async function sync(initial=false){
    try{
     const d=await rpc("cx_info");if(!d||gone)return; S(d);
     if(initial&&d.scene?.key){
      if(d.scene.mode==="immersive")M("immersive");
      if(d.scene.fps)tune({fps:d.scene.fps,glass:d.scene.glass,code:d.scene.code,chat:d.scene.chat,power:d.scene.power});
      if(d.scene.key.startsWith("we-")){W(true);load(false,d.scene.key);rotate(d.scene.minutes||0);apply({opacity:d.scene.opacity,blur:d.scene.blur})}
      else apply(d.scene)
     }
    }catch(e){if(!gone)E(String(e))}
  }
  sync(true);const t=setInterval(()=>sync(),2400);
  return ()=>{gone=true;clearInterval(t)}
 },[]);
 async function submit(stop=false){
  if(busy)return;
  const confirmation=immersion?"请先保存工作并完全退出 Codex。匿名调试管道有访问已登录页面的能力，仅本次启用，不监听 TCP 端口。":"";
  const consent=engine?(immersion?"会读取选定的本机视频。引擎场景和超过 128 MB 的视频仅采集专用播放窗口，不录制桌面。":"使用 Wallpaper Engine 打开此项目的独立播放窗口。")+(minutes?"本次轮播还包括 "+queue.length+" 款收藏。":"")+"可能启动引擎，声音遵循引擎设置。":"";
  if(!stop&&(immersion||engine)&&!window.confirm(confirmation+consent+"继续吗？"))return;
  B(true);E("");
  try{
    const d=await rpc(stop?"cx_stop":"cx_"+mode,{value:{...scene,...tuning,...(engine?{key:selection,blur:canBlur?scene.blur:0,motion:true,playlist:queue,minutes}:{minutes:0})},consent:!stop&&immersion});
    S(d);notify(d.message||"已更新 Codex 背景")
  }catch(e){E(String(e))}finally{B(false)}
 }
 const isRunning=!!info.live||!!info.enabled;
 const name=engine?row?.label||"选择引擎场景":stock?.label||"本地素材";
 const selected=engine?selection:scene.key;
 return <div className="cx-info cx-workspace">
  <div className="cx-modebar">
   <button disabled={busy} aria-pressed={!immersion} onClick={()=>{M("standard");E("")}}><Monitor/><span><b>标准模式</b><small>原窗口跟随 · 无调试权限</small></span>{!immersion&&<Check/>}</button>
   <button disabled={busy} aria-pressed={immersion} onClick={()=>{M("immersive");E("")}}><Palette/><span><b>沉浸模式 · 实验</b><small>页面内分层 · 需单独启动</small></span>{immersion&&<Check/>}</button>
  </div>
  <div className="studio-grid">
   <section className="wall-preview cx-preview">
    {engine?(row&&<EnginePreview row={row}/>):<Layer scene={scene} preview/>}
    <div className="preview-meta"><span><Monitor/> {engine?(immersion?(stream?"场景传输 · 封面":"视频直读 · 封面"):"引擎封面"):"Codex · 效果示意"}</span>{!engine&&<button title={scene.motion?"暂停动画":"播放动画"} onClick={()=>apply({motion:!scene.motion})}>{scene.motion?<Pause/>:<Play/>}</button>}</div>
    <div className="cx-mock"><small>{immersion?"沉浸模式":"标准模式"}</small><strong>{name}</strong><div><Plus/>今天想完成什么？<span>↑</span></div></div>
   </section>
   <div className="box adjust"><h3><Palette/>画面调节</h3>
    <label>背景强度<b>{scene.opacity}%</b><input aria-label="背景强度" type="range" min={5} max={95} value={scene.opacity} onChange={e=>apply({opacity:Number(e.target.value)})}/></label>
    <label>高斯模糊<b>{!canBlur?"由引擎控制":scene.blur+" px"}</b><input aria-label="高斯模糊" type="range" min={0} max={24} disabled={!canBlur} value={!canBlur?0:scene.blur} onChange={e=>apply({blur:Number(e.target.value)})}/></label>
    <div className="grow"/><button className="primary" disabled={busy||!selected||(engine&&minutes>0&&!queue.length)||(immersion&&info.live)} onClick={()=>submit()}><Check/>{busy?"处理中…":immersion?"分层启动 Codex":engine?"应用引擎壁纸":"应用到 Codex"}</button>
    <button className="plain" disabled={busy||(!isRunning&&!info.scene?.key)} onClick={()=>submit(true)}><RotateCcw/>{info.live?"断开并移除背景":"恢复官方外观"}</button>
   </div>
  </div>
  <div className={"cx-status"+(error?" failed":"")} role="status"><span className={isRunning?"online":""}/>{error||info.message||"尚未应用 · 保留官方外观"}</div>
  {immersion&&<details className="we-advanced">
    <summary>磨砂与性能 <span>{engine?(stream?"场景传输 · "+tuning.fps+" FPS":"视频直读"):"本地媒体"}{tuning.power?" · 低电量暂停":""}</span></summary>
    <div>{(["glass","code","chat"] as const).map((k,i)=><label key={k}>{["输入框","代码块","消息气泡"][i]}底色 {tuning[k]}%<input type="range" min={0} max={100} value={tuning[k]} onChange={e=>tune({...tuning,[k]:+e.target.value})}/></label>)}
    <label>场景帧率<select value={tuning.fps} onChange={e=>tune({...tuning,fps:+e.target.value})}>{[6,12,18,24].map(f=><option key={f} value={f}>{f} FPS</option>)}</select></label>
    <label><input type="checkbox" checked={tuning.power} onChange={e=>tune({...tuning,power:e.target.checked})}/>低电量暂停</label></div>
    <p>底色取决于当前页面结构。帧率上限仅用于引擎窗口传输。启动后若要调整，请断开并重新启动。</p>
  </details>}
  <div className="line cx-sources"><button aria-pressed={!engine} onClick={()=>{W(false);E("")}}>本地场景</button>
   {<button aria-pressed={engine} onClick={()=>{W(true);load()}}>Wallpaper Engine{assets.length?" · "+assets.length:""}</button>}
   <div className="grow"/>
   {engine&&<><input placeholder="搜索名称、来源或类型" aria-label="搜索引擎壁纸" value={query} onChange={e=>{Q(e.target.value);N(12)}}/><button title="重新扫描素材" disabled={loading} onClick={()=>load(true)}><RefreshCw/></button></>}
  </div>
  {engine&&<div className="we-bar">
    <button className="we-save" disabled={!row} onClick={toggle} aria-pressed={favorite}><Star fill={favorite?"currentColor":"none"}/>{favorite?"已收藏":"收藏这款"}</button>
    <button aria-pressed={only} onClick={()=>{filterFav(!only);N(12)}}>只看收藏</button>
    <label>轮播<select aria-label="收藏轮播" value={minutes} onChange={e=>rotate(+e.target.value)}><option value={0}>关闭</option>{[5,15,30,60].map(v=><option value={v} key={v}>{v} 分钟</option>)}</select></label>
    <div className="grow"/>
    <span className="we-sync" title="本页每隔约 6 秒检查 Steam 本地下载，返回窗口时立即检查">{synced?"已同步 "+synced:"正在同步"}</span>
    <button className="we-store" onClick={()=>rpc("cx_workshop").catch(e=>E(String(e)))}>创意工坊<ExternalLink/></button>
   </div>}
  {engine&&syncError&&<div className="we-help">{syncError}</div>}
  {engine&&minutes>0&&<div className="we-help">{queue.length?"从当前背景开始，每 "+minutes+" 分钟切换到下一款已收藏的壁纸。本次列表共 "+(1+queue.length)+" 款，重新应用后更新。":"再收藏一款可用的引擎壁纸，或关闭轮播。"}</div>}
  {engine&&loading?<p>正在检查引擎签名和本机素材…</p>:<div className="scene-grid">
    {engine?rows.slice(0,limit).map(v=><button key={v.key} className="scene-tile" aria-pressed={selection===v.key} onClick={()=>P(v.key)}><div><EnginePreview row={v}/>{favorites.includes(v.key)&&<i className="we-star">★</i>}{selection===v.key&&<Check/>}</div><span title={v.label}>{v.label}</span><small>{info.scene?.key===v.key?"使用中":v.group+" · "+v.kind}</small></button>):
    gallery.map((v,i)=><button key={v.key} className="scene-tile" aria-pressed={scene.key===v.key} onClick={()=>apply({key:v.key})}><div>{i<3?<img alt="" src={preset(v.key,false)}/>:<CloudMoon/>}{scene.key===v.key&&<Check/>}</div><span>{v.label}</span><small>{info.scene?.key===v.key?"已选用":i<3?"动态场景":"本地文件"}</small></button>)}
   </div>}
  {engine&&rows.length>limit&&<button className="btn" onClick={()=>N(n=>n+12)}>显示更多</button>}
  {engine&&!loading&&!rows.length&&!error&&!syncError&&<p>没有找到匹配的本地项目。</p>}
  <div className="box scene-guide"><ShieldCheck/><div><b>{immersion?"仅本次授权，不监听网络调试端口":engine?"使用引擎的独立播放窗口":"跟随前台 Codex，避开输入区"}</b>
    <p>{immersion?"匿名调试管道具备访问页面的权限。先保存工作并从托盘退出 Codex，再点分层启动。引擎视频优先直读，场景与超过 128 MB 的视频使用独立窗口传输。切走时暂停传输。仅本次启动，客户端更新可能影响分层。":engine?"支持 Steam 版已安装的场景和视频。自动跳过网页和程序项目。登录后可重新启动引擎。恢复官方外观时仅关闭本工具的播放窗口。":"通过低强度透明层显示，文字区域自动减淡。切换应用即隐藏，登录可恢复。无需重启 Codex。效果以本机为准。"}</p>
  </div></div>
 </div>
}
