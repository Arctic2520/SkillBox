// Single-file, offline UI demo. This build cannot talk to the desktop RPC.
import { build } from "vite";
import { writeFile, mkdir } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { demo } from "../tests/fixture.mjs";

function offline() {
  const bridge = window.__TAURI_INTERNALS__;
  const fake = bridge.invoke;
  const notice = document.getElementById("simulation");
  let timer;
  let docked = false;
  const notify = (detail) =>
    window.dispatchEvent(new CustomEvent("simulation", { detail }));

  function show(text) {
    notice.textContent = text;
    notice.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => (notice.hidden = true), 4300);
  }
  notice.onclick = () => {
    notice.hidden = true;
  };
  bridge.invoke = async (cmd, args) => {
    if (cmd !== "rpc") return 0;
    const { op, a } = args;
    if (op === "launcher") {
      notify({ panel: true, dock: false });
      docked = false;
      window.demoWindows.docked = false;
      if (a.stamp) {
        window.demoWindows.selected = a.stamp;
        window.dispatchEvent(new Event("focus"));
      }
      return true;
    }
    if (op === "close") {
      notify({ panel: false, dock: false });
      window.demoWindows.docked = false;
      docked = false;
      return true;
    }
    if (op === "drag_panel") return true;
    if (op === "dock") {
      docked = a.value;
      window.demoWindows.docked = docked;
      notify({ dock: docked });
      return structuredClone(window.demoWindows);
    }
    if (op === "route") {
      const target = window.demoWindows.items.find((v) => v.stamp === a.stamp);
      if (!target || a.rev !== window.demoWindows.rev)
        return { status: "fallback", reason: "模拟窗口已变化，请重试" };
      const command = a.command;
      const old =
        document.querySelector(".sim-chat span")?.textContent === target.title
          ? document.querySelector(".sim-chat textarea")?.value || ""
          : "";
      const exists = command
        .trim()
        .split(/\s+/)
        .every((x) => old.trim().split(/\s+/).includes(x));
      notify({ target, command, panel: docked });
      return {
        status: exists ? "exists" : "inserted",
        title: "模拟 · " + target.title,
      };
    }
    if (op === "copy") {
      if (!docked) notify({ panel: false });
      show("模拟复制　" + a.value);
      return true;
    }
    if (op === "quit") {
      show("关闭此标签页即可退出交互预览。");
      return true;
    }
    if (["open", "export", "import", "ai", "bind"].includes(op))
      throw "预览使用虚构数据，未连接桌面或网络。";
    const result = await fake(cmd, args);
    if (op === "scan") result.hot = false;
    return result;
  };
  const demoStore = {
    removeItem(k) {
      delete this[k];
    },
  };
  Object.defineProperty(window, "localStorage", { value: demoStore });
}
const result = await build({
  configFile: false,
  define: { "process.env.NODE_ENV": JSON.stringify("production") },
  logLevel: "error",
  build: {
    write: false,
    lib: {
      entry: "scripts/demo-view.tsx",
      name: "SkillBoxExample",
      formats: ["iife"],
    },
    cssCodeSplit: false,
    assetsInlineLimit: 100000,
  },
});
const chunks = (Array.isArray(result) ? result : [result]).flatMap(
  (x) => x.output,
);
const css = chunks
  .filter((x) => x.fileName.endsWith(".css"))
  .map((x) => x.source)
  .join("\n");
const js = chunks
  .filter((x) => x.type === "chunk")
  .map((x) => x.code)
  .join("\n");
if (!css || !js) throw new Error("Empty build");
const head =
  '<!doctype html><html lang="zh-CN" data-material="glass"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'unsafe-inline\'; script-src \'unsafe-inline\'; img-src data:"><title>SkillBox 1.3 · 离线交互预览</title><style>';
const body =
  'body{margin:0}aside .setting small{font-size:0}aside .setting small:after{content:"示例数据";font-size:11px}#simulation{position:fixed;z-index:100;left:50%;top:15px;transform:translateX(-50%);background:#232956;color:white;border-radius:20px;padding:10px 22px;box-shadow:0 5px 15px #0001;max-width:75vw;white-space:normal}#simulation[hidden]{display:none}body .shell{min-width:850px}body{overflow:auto}header .launcher kbd{font-size:0}header .launcher kbd:after{content:"预览";font-size:11px}body .brand{font-size:20px;gap:6px;padding-inline:4px}body .brand img{width:32px}body .brand:after{content:"预览";white-space:nowrap;font:11px sans-serif;padding:3px 4px;border-radius:10px;color:var(--accent);background:var(--card)}</style></head><body><div id="root"></div><button id="simulation" hidden></button><script>';
const payload =
  "(" + demo.toString() + ")();(" + offline.toString() + ")();\n" + js;
const output = resolve(process.argv[2] || "dist-demo/SkillBox.html");
await mkdir(dirname(output), { recursive: true });
await writeFile(
  output,
  head +
    css +
    body +
    payload.replace(/<\/script/gi, "<\\/script") +
    "</script></body></html>",
);
console.log("Offline example built successfully.");
