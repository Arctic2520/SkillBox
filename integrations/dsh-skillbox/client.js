// This plugin owns a single decorative layer. It never reads chat content.
window.__ModuleLoader__.load({
 id:"dsh-skillbox",
 factory:()=>({inject:[],apply(ctx){
 ctx.effect(()=>{
 let active=true,last="",layer=null,style=null,url="",busy=false,motion=true;
 const reduced=matchMedia("(prefers-reduced-motion: reduce)");
 function reset(){layer?.remove();style?.remove();if(url)URL.revokeObjectURL(url);url="";layer=style=null}
 function sync(){
 if(!layer)return;
 const run=motion&&!reduced.matches&&document.hasFocus()&&!document.hidden;
 if(layer.nodeName==="VIDEO"){if(run)layer.play().catch(()=>{});else layer.pause()}
 }
 async function fetchLocal(kind){const r=await fetch("/skillbox-wall/"+kind,{headers:{"X-SkillBox":"wall-v2"},cache:"no-store"});if(!r.ok)throw Error();return r}
 async function refresh(){
 if(busy||!active)return;busy=true;
 try{
 const s=await (await fetchLocal("state")).json();
 const token=JSON.stringify(s);if(!active||token===last)return;
 if(!s.key){reset();last=token;return}
 const blob=await (await fetchLocal("media")).blob();
 if(!active)return;
 reset();motion=s.motion!==false;
 layer=document.createElement(blob.type.startsWith("video/")?"video":"img");
 layer.id="skillbox-wall";layer.setAttribute("aria-hidden","true");
 layer.style.cssText="position:fixed;inset:0;width:100vw;height:100vh;pointer-events:none;object-fit:cover;z-index:-1;transform:scale(1.055)";
 layer.style.filter="blur("+Math.min(24,Math.max(0,Number(s.blur)||0))+"px)";
 layer.style.opacity=String(Math.min(.95,Math.max(.05,Number(s.opacity)/100)));
 if(layer.nodeName==="VIDEO"){layer.muted=true;layer.loop=true;layer.playsInline=true}
 url=URL.createObjectURL(blob);layer.src=url;
 style=document.createElement("style");
 style.textContent="body{isolation:isolate}#dsw-appearance-bg{visibility:hidden!important}#root,#root [data-windows-titlebar],#root [data-windows-titlebar]::before,#root [class*='_frame'][data-windows-titlebar]{background:transparent!important}#root{--dsw-alias-bg-base:transparent!important;--dsw-specific-sidebar-fill:color-mix(in srgb, Canvas 75%, transparent)!important}";
 document.head.append(style);document.body.prepend(layer);
 last=token;sync();
 }catch{}finally{busy=false}
 }
 const timer=setInterval(refresh,2400);refresh();
 for(const e of ["focus","blur","visibilitychange"])window.addEventListener(e,sync,true);
 reduced.addEventListener("change",sync);
 return ()=>{active=false;clearInterval(timer);reset();for(const e of ["focus","blur","visibilitychange"])window.removeEventListener(e,sync,true);reduced.removeEventListener("change",sync)}
 })
 }})
})