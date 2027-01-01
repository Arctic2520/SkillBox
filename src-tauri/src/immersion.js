// Fixed local decoration script for the verified top-level workspace.
// No message text, account state or input values are read.
(() => {
  const editor = '.ProseMirror[contenteditable=true]';
  const frame = '.thread-scroll-layout,.thread-scroll-container,.thread-composer,.thread-floating-content';
  if (window !== top || !['app://-', 'codex://-'].includes(location.protocol+'//'+location.host) ||
      !document.querySelector(editor)?.closest(frame) || !document.body) return false;
  globalThis.sbWall?.remove();
  let chunks = [], media, url, style, timer, motion, failed=false;
  const root = document.documentElement;
  const sync = () => {
    if (!media) return;
    root.toggleAttribute("data-skillbox-visible", !!document.querySelector(editor)?.closest(frame));
    if (media.tagName === "VIDEO") {
      if (document.hidden || !motion || !document.hasFocus() || matchMedia("(prefers-reduced-motion: reduce)").matches ||
          !root.hasAttribute("data-skillbox-visible")) media.pause();
      else media.play().catch(() => {});
    }
  };
  const events=["focus","blur","visibilitychange"];
  function remove(){
    clearTimeout(timer);
    for(const e of events) window.removeEventListener(e,sync,true);
    if(media?.tagName==="VIDEO") media.pause();
    media?.remove(); style?.remove();
    if(url) URL.revokeObjectURL(url);
    root.removeAttribute("data-skillbox-visible");
    chunks=[]; media=null; url=null;
    if(globalThis.sbWall?.remove===remove) delete globalThis.sbWall;
    return true;
  }
  const arm=()=>{ clearTimeout(timer); timer=setTimeout(remove,15000); };
  globalThis.sbWall={
    add(encoded){
      const raw=atob(encoded), part=new Uint8Array(raw.length);
      for(let i=0;i<part.length;i++) part[i]=raw.charCodeAt(i);
      chunks.push(part);arm();return true;
    },
    show(mime,strength,blur,animate){
      url=URL.createObjectURL(new Blob(chunks,{type:mime}));chunks=[];
      media=document.createElement(mime.startsWith("video/")?"video":"img");
      media.id="skillbox-scene-v21";media.inert=true;media.setAttribute("aria-hidden","true");
      media.onerror=()=>{if(globalThis.sbWall?.remove===remove){failed=true;media.remove();style.remove();URL.revokeObjectURL(url);url=null}};
      media.loop=true;media.muted=true;media.playsInline=true;media.src=url;motion=animate;
      style=document.createElement("style");
      style.textContent=`
        #skillbox-scene-v21{display:none!important;pointer-events:none!important}
        html[data-skillbox-visible] body{isolation:isolate}
        html[data-skillbox-visible] #skillbox-scene-v21{display:block!important;position:fixed!important;inset:0!important;width:100vw;height:100vh;object-fit:cover;z-index:-1;opacity:${strength/100};filter:blur(${blur}px);transform:scale(1.06)}
        html[data-skillbox-visible] :is(body>#root,body>#app,main,.thread-scroll-layout,.thread-scroll-container,.thread-floating-content,[class*="bg-token-main-surface"]):has(.ProseMirror,.thread-scroll-container),
        html[data-skillbox-visible] :is(.thread-scroll-container,.thread-scroll-layout,.thread-floating-content){background-color:transparent!important;background-image:none!important}
        html[data-skillbox-visible] :is(body>#root,body>#app) :is(div,section,article):has(.thread-scroll-container):not([role="dialog"]){background-color:transparent!important}
        html[data-skillbox-visible] :is(.thread-composer,pre){backdrop-filter:blur(18px);background-color:color-mix(in srgb,Canvas 80%,transparent)!important}
      `;
      document.head.append(style);document.body.prepend(media);
      for(const e of events)window.addEventListener(e,sync,true);
      sync();arm();return true;
    },
    tick(){if(failed){remove();return "unsupported"}if(!media?.isConnected||!style?.isConnected){remove();return false}sync();arm();return true},
    remove
  };
  arm();return true;
})()