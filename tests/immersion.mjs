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
 assert.deepEqual(calls,[]);
 console.log("✓ Offline layer, workspace guard, no draft changes, removal");
}finally{await browser.close()}
