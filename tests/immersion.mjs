// Offline mock page, never connects to a real desktop session.
import { chromium } from "playwright-core";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
const script = await readFile("src-tauri/src/immersion.js","utf8");
const scene = await readFile("integrations/themes/tidal.svg");
const browser = await chromium.launch({channel:process.env.BROWSER_CHANNEL||"chrome",headless:true});
try{
 const page=await browser.newPage();
 const calls=[];
 page.on("request",r=>{if(/^https?:/.test(r.url()))calls.push(r.url())});
 await page.setContent('<main class="thread-scroll-layout"><div class="thread-composer"><div class="ProseMirror" contenteditable="true">draft</div></div></main>');
 const state=await page.evaluate(async ({script,data})=>{
    // Inject a test origin into the lexical scope of the unchanged packaged script.
    const init=new Function("location","return "+script.slice(script.indexOf("(() => {")));
    const origin={protocol:"app:",host:"-"};
    if(init({protocol:"https:",host:"example.org"})!==false||!init(origin)) throw Error("origin");
    const service=globalThis.sbWall;
    service.add(data);
    service.show("image/svg+xml",55,8,true);
    const img=document.querySelector("#skillbox-scene-v21");
    await img.decode();
    const css=getComputedStyle(img);
    const ready=css.pointerEvents==="none"&&css.display==="block"&&css.opacity==="0.55"&&!!img.naturalWidth;
    document.querySelector(".thread-composer").className="settings";
    document.querySelector("main").className="settings";
    service.tick();
    const hidden=css.display==="none";
    service.remove();
    return {ready,hidden,clean:!img.isConnected&&!globalThis.sbWall&&!document.querySelector("style"),draft:document.querySelector(".ProseMirror").textContent};
 },{script,data:scene.toString("base64")});
 assert.deepEqual(state,{ready:true,hidden:true,clean:true,draft:"draft"});
 await page.setContent('<main class="thread-scroll-layout"><div class="ProseMirror" contenteditable="true">safe</div><pre>code</pre></main>');
 await page.evaluate(script=>{
    const init=new Function("location","return "+script.slice(script.indexOf("(() => {")));
    window.startScene=()=>init({protocol:"app:",host:"-"});
    window.startScene();
    const s=globalThis.sbWall;
    s.show("engine-scene",36,2,true,63,75,19);
    const c=document.createElement("canvas");c.width=80;c.height=48;
    const ctx=c.getContext("2d");ctx.fillStyle="red";ctx.fillRect(0,0,80,48);
    if(!s.frame(c.toDataURL("image/jpeg").split(",")[1]))throw Error("frame rejected");
 },script);
 await page.waitForFunction(()=>document.querySelector("#skillbox-scene-v21").width===80);
 assert.equal(await page.evaluate(()=>{
    const api=globalThis.sbWall,c=document.querySelector("#skillbox-scene-v21");
    const red=c.getContext("2d").getImageData(0,0,1,1).data[0]>225;
    api.tick(true);if(api.wantsFrame())throw Error("battery");
    api.tick(false);if(!api.wantsFrame())throw Error("resume");
    api.remove();return red&&!c.isConnected&&!document.querySelector("style");
 }),true);
 if(process.env.SKILLBOX_TEST_MP4){
   const bytes=await readFile(process.env.SKILLBOX_TEST_MP4);
   await page.evaluate(()=>window.startScene());
   for(let i=0;i<bytes.length;i+=192*1024)await page.evaluate(data=>window.sbWall.add(data),bytes.subarray(i,i+192*1024).toString("base64"));
   await page.evaluate(()=>window.sbWall.show("video/mp4",36,1,true));
   await page.waitForFunction(()=>document.querySelector("video")?.currentTime>0.15,null,{timeout:9000});
   assert.equal(await page.evaluate(()=>{const v=document.querySelector("video");window.sbWall.tick(true);const ok=v.paused&&v.muted;window.sbWall.remove();return ok&&!v.isConnected}),true);
   console.log("✓ Local MP4 playback, power pause and cleanup");
 }
 assert.deepEqual(calls,[]);
 console.log("✓ Offline layer, workspace guard, no draft changes, removal");
}finally{await browser.close()}
