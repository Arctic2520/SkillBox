// The app runs against a deterministic fake IPC bridge. No real user data or chats.
import { chromium } from "playwright-core";
import { createServer } from "vite";
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";

import { demo } from "./fixture.mjs";

const server = await createServer({
  server: { host: "127.0.0.1", port: 0 },
  logLevel: "error",
});
let browser;
const dir = process.env.SHOTS;
let page;
try {
  await server.listen();
  const url = server.resolvedUrls.local[0];
  browser = await chromium.launch({
    channel: process.env.BROWSER_CHANNEL || "chrome",
    headless: true,
  });
  page = await browser.newPage({
    viewport: { width: 1210, height: 815 },
    locale: "zh-CN",
  });
  const errors = [];
  page.setDefaultTimeout(5000);
  page.on("response", (r) => {
    if (r.status() >= 400) errors.push(r.url());
  });
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  let accept = true;
  page.on("dialog", (d) => (accept ? d.accept() : d.dismiss()));
  await page.addInitScript(demo);
  const loc = (s) => page.locator(s),
    txt = (s) => page.getByText(s, { exact: true }),
    nav = (s) => loc("aside button").filter({ hasText: s }).first().click();
  const last = (op) =>
    page.evaluate(
      (op) => window.invocations.filter((x) => x.op === op).at(-1),
      op,
    );
  const shot = async (name) => {
    if (!dir) return;
    await mkdir(dir, { recursive: true });
    await page.waitForTimeout(525);
    await page.screenshot({
      path: dir + "/" + name + ".png",
      animations: "disabled",
    });
  };
  const esc = () => page.keyboard.press("Escape");
  const fits = async (s) => {
    const dims = await loc(s)
      .first()
      .evaluate((el) => [el.scrollWidth, el.clientWidth]);
    assert(dims[0] <= dims[1] + 2, s + " overflows " + dims);
  };
  await page.goto(url);
  await loc("article").first().waitFor();
  await loc(".shortcut").first().waitFor();
  await page.mouse.move(2, 2);
  await shot("library");
  const status = loc(".controls select").nth(1);
  await status.selectOption({ label: "可插入" });
  assert.equal(await loc("article[data-direct=false]").count(), 0);
  await status.selectOption({ label: "全部状态" });
  await fits(".content");
  await loc(".target-key").click();
  await loc(".dest-rows button").nth(1).waitFor();
  await shot("targets");
  await loc(".dest-rows button").nth(1).click();
  assert((await loc(".target-key").innerText()).includes("整理调研记录"));
  await loc(".launcher").click();
  assert.equal((await last("launcher")).stamp, "talk-2");
  await page.keyboard.press("Control+k");
  const search = loc("header input");
  assert(await search.evaluate((el) => document.activeElement === el));
  await search.fill("简报");
  await search.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  assert.equal(
    await last("route"),
    undefined,
    "IME confirmation must not route",
  );
  await search.fill("cghc");
  assert.equal(await loc("article").count(), 1);
  await search.press("Enter");
  await page.waitForFunction(() =>
    window.invocations.some(
      (x) => x.op === "route" && x.id === "插件·editor/draft-audit",
    ),
  );
  assert.equal((await last("route")).stamp, "talk-2");
  assert.equal((await last("route")).command, "$draft-audit ");
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await page.waitForFunction(() =>
    document.querySelector(".target-key").innerText.includes("产品周报"),
  );
  await search.press("Enter");
  assert.equal((await last("route")).stamp, "talk-1");
  const beforeCopy = await page.evaluate(
    () => window.invocations.filter((x) => x.op === "route").length,
  );
  await search.press("Control+Enter");
  assert.equal((await last("copy")).value, "$draft-audit ");
  assert.equal(
    await page.evaluate(
      () => window.invocations.filter((x) => x.op === "route").length,
    ),
    beforeCopy,
  );
  await page.evaluate(() => {
    window.demoWindows.rev = "m2";
    window.demoWindows.selected = "talk-2";
  });
  await search.press("Enter");
  await loc(".route-result.fallback").waitFor();
  assert.equal((await last("route")).rev, "m1");
  assert.equal(
    await page.evaluate(
      () => window.invocations.filter((x) => x.op === "route").length,
    ),
    beforeCopy + 1,
    "never retry stale commands",
  );
  await loc(".rescue").click();
  assert.equal((await last("copy")).value, "$draft-audit ");
  await search.fill("Codex");
  await search.press("ArrowDown");
  assert.equal(
    await loc('article[data-match="true"]').getAttribute("id"),
    "match-1",
  );
  await search.press("ArrowUp");
  await esc();
  await search.fill("dupe-demo");
  await loc("article").first().click();
  await loc(".drawer").waitFor();
  assert.equal((await last("route")).id, "插件·editor/draft-audit");
  await esc();
  await esc();
  await loc('article [title="编辑资料"]').first().click();
  assert(
    await loc(".drawer").evaluate((el) => {
      const r = el.getBoundingClientRect();
      return el.contains(document.elementFromPoint(r.left + 130, r.top + 39));
    }),
    "drawer header must sit above the window picker",
  );
  await loc(".drawer input").first().fill("新简报");
  accept = false;
  await esc();
  await loc(".drawer").waitFor();
  accept = true;
  await txt("保存资料").click();
  await search.fill("新简报");
  assert.equal(await loc("article").count(), 1);
  console.log("✓ all-source search, conflict, edit & draft protection");
  await nav("重复检测");
  await loc('article [title="对比目录差异"]').first().click();
  await loc(".change-list").waitFor();
  await esc();
  await nav("技能组合");
  await loc(".combo-card").first().waitFor();
  await shot("bundles");
  await loc(".pair").first().click();
  await loc(".selected-list .row").first().getByTitle("下移").click();
  await loc(".dialog input").first().fill("新组合");
  await txt("保存组合").click();
  assert.equal((await last("bundles")).value.length, 3);
  await loc(".combo-card").last().getByText("插入当前对话").click();
  assert((await last("route")).bundle);
  await loc(".combo-card").last().getByTitle("删除组合").click();
  assert.equal((await last("bundles")).value.length, 2);
  await txt("新建组合").click();
  await loc(".dialog input").first().fill("手工组合");
  await loc(".picker button").first().click();
  await txt("保存组合").click();
  await nav("我的技能");
  await txt("添加技能").click();
  await loc(".dialog input").fill("https://github.com/example/skills");
  await txt("预览仓库内容").click();
  await txt("选择可见项").click();
  await shot("install");
  assert(await txt("安装所选 2 项").isDisabled());
  await loc(".review-list details").first().locator("summary").click();
  await txt("scripts/check.py").click();
  await txt("返回清单").click();
  await loc(".confirm-read input").check();
  await txt("安装所选 2 项").click();
  assert.deepEqual((await last("install_selected")).indices, [0, 1]);
  console.log("✓ bundle CRUD, pair recommendation, preview and consent");
  await nav("更新中心");
  await loc("article").first().click();
  await txt("检查差异").click();
  assert(await txt("确认替换").isDisabled());
  await loc(".change-list button").last().click();
  assert((await loc(".diff").innerText()).includes("print"));
  await loc(".confirm-read input").check();
  await txt("确认替换").click();
  assert((await last("apply")).reviewed);
  await nav("Skill 进化");
  await loc("article").first().click();
  await loc(".drawer textarea").first().fill("导出后检查图表编号。");
  await txt("离线追加规则").click();
  await loc(".diff").waitFor();
  await shot("evolution");
  await txt("确认并写入").click();
  assert((await last("save")).raw.includes("检查图表编号"));
  await loc("article").first().click();
  await loc(".tabs").getByText("版本").click();
  await loc(".form button.rank").click();
  await txt("回退到此版本").click();
  assert.equal((await last("restore")).local, "base");
  console.log("✓ staged update, version restore and evolution");
  await nav("我的技能");
  await page.setViewportSize({ width: 880, height: 610 });
  await page.getByTitle("列表", { exact: true }).click();
  await fits(".content");
  await fits(".list");
  await fits(".controls");
  await shot("compact");
  const bottom = await loc("aside .setting").evaluate(
    (el) => el.getBoundingClientRect().bottom,
  );
  assert(bottom <= 610, "settings must fit minimum window height");
  assert.equal(
    await loc("aside").evaluate((el) =>
      getComputedStyle(el).backdropFilter.includes("blur"),
    ),
    true,
  );
  await nav("设置");
  await page.setViewportSize({ width: 1210, height: 815 });
  await txt("浅海青").click();
  await page.waitForFunction(
    () => document.documentElement.dataset.palette === "lagoon",
  );
  await loc(".content").evaluate((e) => (e.scrollTop = 0));
  await shot("appearance");
  await loc("label")
    .filter({ hasText: "减少动态效果" })
    .locator("input")
    .check();
  await page.waitForFunction(
    () => document.documentElement.dataset.motion === "off",
  );
  assert.equal(
    await loc(".fluid-art").evaluate(
      (el) => getComputedStyle(el).animationName,
    ),
    "none",
  );
  await txt("简洁实色").click();
  await page.waitForFunction(
    () => document.documentElement.dataset.material === "solid",
  );
  assert(!(await loc(".atmosphere").isVisible()));
  await txt("液态玻璃").click();
  await txt("鸢尾蓝").click();
  await loc("label")
    .filter({ hasText: "减少动态效果" })
    .locator("input")
    .uncheck();
  await page.waitForFunction(
    () => document.documentElement.dataset.motion === "auto",
  );
  await page.emulateMedia({ reducedMotion: "reduce" });
  assert.equal(
    await loc(".fluid-art").evaluate(
      (el) => getComputedStyle(el).animationName,
    ),
    "none",
  );
  await page.emulateMedia({ reducedMotion: "no-preference" });
  console.log(
    "✓ glass material, solid mode, palette, motion and minimum window",
  );
  await nav("设置");
  await loc(".box select").first().selectOption("dark");
  await nav("使用统计");
  await page.setViewportSize({ width: 1210, height: 815 });
  await loc(".stats-box").waitFor();
  await page.mouse.move(2, 2);
  await shot("statistics");
  await loc('select[aria-label="使用依据"]').selectOption("mention");
  await loc('select[aria-label="统计周期"]').selectOption("7");
  assert.equal(await loc(".chart div").count(), 7);
  assert.equal(await loc(".metrics h1").nth(2).innerText(), "0");
  await nav("设置");
  await txt("清空缓存并暂停统计").click();
  await nav("使用统计");
  await txt("已暂停读取使用记录").waitFor();
  assert(await last("clear_usage"));
  console.log("✓ compact window, dark mode, filters and cache");
  await nav("动态壁纸");
  await loc(".scene-tile").nth(1).click();
  await loc(".wall-preview img").waitFor();
  await shot("studio");
  await loc(".adjust .primary").click();
  await loc(".shell-wall img").waitFor();
  assert.equal((await last("studio_apply")).value.key,"dawn");
  await loc(".adjust .plain").click();
  await loc(".shell-wall").waitFor({state:"detached"});
  await loc(".scene-tabs button").last().click();
  await loc(".cx-info").waitFor();
  await loc(".cx-workspace .scene-tile").first().click();
  await loc(".toast").evaluateAll(nodes => nodes.forEach(e => e.click()));
  await shot("codex");
  await loc(".cx-workspace .primary").click();
  assert.equal((await last("cx_standard")).value.key,"tidal");
  await loc(".cx-sources button").nth(1).click();
  await loc(".cx-sources input").fill("星海");
  await loc(".cx-workspace .scene-tile").filter({hasText:"星海"}).click();
  await loc(".cx-workspace .primary").click();
  assert.equal((await last("cx_standard")).value.key,"we-2");
  await loc(".cx-modebar button").last().click();
  await loc(".we-save").click();
  await loc(".cx-sources input").fill("");
  await page.evaluate(()=>{window.extraWallpapers=[{key:"we-3",kind:"场景",group:"创意工坊",label:"潮汐示例",preview:true}];window.dispatchEvent(new Event("focus"))});
  await loc(".cx-workspace .scene-tile").filter({hasText:"潮汐"}).waitFor();
  assert.match(await loc(".cx-workspace .scene-tile[aria-pressed=true]").innerText(),/星海/);
  accept=false;
  await loc(".cx-workspace .primary").click();
  assert.equal(await last("cx_immersive"),undefined);
  accept=true;
  await loc(".cx-workspace .primary").click();
  assert.equal((await last("cx_immersive")).consent,true);
  assert.equal((await last("cx_immersive")).value.key,"we-2");
  await loc(".cx-workspace .plain").click();
  await loc(".cx-workspace .scene-tile").filter({hasText:"潮汐"}).click();
  if(dir){
    await loc(".toast").evaluateAll(nodes=>nodes.forEach(e=>e.click()));
    await page.setViewportSize({width:1280,height:1050});
    await loc(".cx-preview img").waitFor();
    await loc(".cx-modebar").evaluate(e=>{for(let p=e.parentElement;p;p=p.parentElement)p.scrollTop=0});
    await shot("engine");
    await page.setViewportSize({width:1210,height:815});
  }
  await loc(".we-bar select").selectOption("5");
  await loc(".we-advanced summary").click();
  await loc(".we-advanced select").selectOption("18");
  await loc(".cx-workspace .primary").click();
  const activeScene=(await last("cx_immersive")).value;
  assert.equal(activeScene.key,"we-3");
  assert.equal(activeScene.fps,18);
  assert.deepEqual(activeScene.playlist,["we-2"]);
  await loc(".cx-workspace .plain").click();
  await page.evaluate(()=>{window.extraWallpapers=[];window.dispatchEvent(new Event("focus"))});
  await loc(".cx-workspace .scene-tile").filter({hasText:"潮汐"}).waitFor({state:"detached"});
  assert(await loc(".cx-workspace .primary").isDisabled());
  assert(await last("cx_stop"));
  console.log("✓ Codex standard, Engine, immersive consent and reset");
  await page.setViewportSize({ width: 614, height: 484 });
  await page.goto(url + "?quick");
  await loc(".quick section button").first().waitFor();
  await shot("quick");
  await loc(".quick input").dispatchEvent("keydown", {
    key: "Enter",
    isComposing: true,
  });
  assert.equal(await last("route"), undefined);
  await loc(".quick input").press("Control+2");
  assert.equal(await loc(".quick section button").count(), 2);
  await loc(".quick input").press("Control+4");
  assert.equal(await loc(".quick section button").count(), 2);
  await loc(".quick input").press("Control+1");
  await loc(".quick .dock").click();
  await loc(".quick.docked").waitFor();
  await page.setViewportSize({ width: 352, height: 404 });
  await fits(".quick");
  await fits(".palette-top");
  await shot("dock");
  await loc('[title="收成浮条"]').click();
  await page.setViewportSize({ width:212, height:56 });
  await loc('.mini-orbit button[title^="关闭"]').click();
  assert(await last("close"));
  await loc('.mini-orbit button[title="展开面板"]').click();
  await page.setViewportSize({ width:352, height:404 });
  await loc(".quick .target-key").click();
  const dropBounds = await loc(".destinations").boundingBox();
  assert(dropBounds.x >= 0 && dropBounds.x + dropBounds.width <= 410);
  await esc();
  await page.evaluate(() => {
    window.demoWindows = {
      ...window.demoWindows,
      items: [{ stamp: "new", title: "另一个窗口", slot: 2 }],
      rev: "d1/2",
      selected: "new",
    };
    window.dispatchEvent(new Event("focus"));
  });
  await page.waitForFunction(() =>
    document.querySelector(".target-key").innerText.includes("另一个窗口"),
  );
  await loc(".quick section button").first().click();
  assert.equal((await last("route")).stamp, "new");
  await loc(".receipt").waitFor();
  await loc(".quick .dock").click();
  await page.setViewportSize({ width: 614, height: 484 });
  await loc(".quick input").fill("周报");
  await loc(".quick input").press("Enter");
  assert.equal((await last("route")).bundle, "weekly");
  assert((await last("route")).quick);
  await loc(".quick input").fill("brief-builder");
  await loc(".quick input").press("Control+Enter");
  assert.equal((await last("copy")).insert, false);
  assert(
    !(await page.evaluate(() =>
      window.invocations.some((x) => x.op === "scan" || x.op === "usage"),
    )),
  );
  const routedCount = () =>
    page.evaluate(
      () => window.invocations.filter((x) => x.op === "route").length,
    );
  const total = await routedCount();
  await page.evaluate(() => {
    window.demoWindows = { rev: "z", items: [], reason: "没有目标" };
  });
  await loc(".target-key").click();
  await loc(".dest-tip").filter({ hasText: "没有目标" }).waitFor();
  await esc();
  await loc(".quick input").press("Enter");
  assert.equal(
    await routedCount(),
    total,
    "ambiguous chat must never receive input",
  );
  await page.evaluate(() => {
    window.demoWindows = { rev: "z", items: [], copyOnly: true };
  });
  await esc();
  await loc(".target-key").click();
  await page.waitForFunction(() =>
    document.querySelector(".target-key").innerText.includes("仅复制"),
  );
  await esc();
  await loc(".quick input").fill("field-notes");
  await loc(".quick input").press("Enter");
  assert.equal((await last("copy")).value, "$field-notes ");
  assert.equal(await routedCount(), total);
  assert.deepEqual(errors, []);
  console.log("✓ quick bundle, copy-only mode, no full scan");
} catch (e) {
  if (page) {
    console.error((await page.locator("body").innerText()).slice(-350));
    if (dir) await page.screenshot({ path: dir + "/failed.png" });
  }
  throw e;
} finally {
  await browser?.close();
  await server.close();
}
