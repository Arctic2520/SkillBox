import {useState,useEffect,useRef} from "react";
import {invoke} from "@tauri-apps/api/core";
import {Check,Plus,RefreshCw,Monitor,Sunset,RotateCcw,Power,ExternalLink,Play,Pause,CloudMoon,ShieldCheck,Palette} from "lucide-react";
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
function Layer({scene,preview=false}:{scene:Scene;preview?:boolean}){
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
 const on=scene.motion&&active&&!matchMedia("(prefers-reduced-motion: reduce)").matches;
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
 {cx?<div className="box cx-info"><ShieldCheck/><h3>保留 Codex 官方外观</h3><p>从 Codex 设置的「外观」调整背景色、字体和半透明侧栏。SkillBox 仍会跟随当前对话。</p><p>第三方视频方案依赖额外的本机调试权限，可能需要重新登录。此处仅打开项目说明，不安装或启用调试。</p><button className="btn" onClick={()=>doIt("open")}><ExternalLink/>查看实验方案</button></div>:<>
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