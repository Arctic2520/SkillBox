import { chromium } from "playwright-core";
import { execFileSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { mkdtemp, rm, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import assert from "node:assert/strict";

const temp = await mkdtemp(resolve(tmpdir(), "skillbox-demo-"));
const input = process.argv[2]
  ? resolve(process.argv[2])
  : resolve(temp, "demo.html");
let browser;
try {
  if (!process.argv[2])
    execFileSync(process.execPath, ["scripts/demo.mjs", input], {
      stdio: "inherit",
    });
  browser = await chromium.launch({
    channel: process.env.BROWSER_CHANNEL || "chrome",
    headless: true,
  });
  const page = await browser.newPage({
    viewport: { width: 1240, height: 825 },
    offline: true,
    locale: "zh-CN",
  });
  const errors = [];
  page.setDefaultTimeout(6000);
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  page.on("request", (r) => {
    if (/^https?:/.test(r.url())) errors.push(r.url());
  });
  const loc = (s) => page.locator(s);
  const inputBox = loc(".sim-chat textarea");
  const first = loc(".cards article").first();
  await page.goto(pathToFileURL(input).href);
  await first.waitFor();
  await first.click();
  await inputBox.waitFor();
  assert.equal(await inputBox.inputValue(), "$brief-builder ");
  await page.keyboard.insertText("请整理调研记录");
  assert.equal(await inputBox.inputValue(), "$brief-builder 请整理调研记录");
  await page.getByTitle("收起模拟草稿").click();
  await first.click();
  assert.equal(await inputBox.inputValue(), "$brief-builder 请整理调研记录");
  assert.equal(
    await inputBox.evaluate((el) => el.selectionStart),
    "$brief-builder 请整理调研记录".length,
  );
  await inputBox.fill("保留原稿 $brief-builder ");
  await first.click();
  assert.equal(await inputBox.inputValue(), "保留原稿 $brief-builder ");
  await page.getByTitle("切换模拟窗口").click();
  assert.equal(await inputBox.inputValue(), "");
  await loc(".shortcut").first().click();
  assert.match(await inputBox.inputValue(), /^\$brief-builder \$table-check /);
  await page.getByTitle("切换模拟窗口").click();
  assert.equal(await inputBox.inputValue(), "保留原稿 $brief-builder ");
  await loc(".launcher").click();
  await loc(".quick .dock").click();
  await loc(".quick.docked").waitFor();
  await loc(".quick input").fill("field-notes");
  await loc(".quick input").press("Enter");
  await page.waitForFunction(() =>
    document.querySelector(".sim-chat textarea").value.includes("$field-notes"),
  );
  assert.equal(
    await inputBox.inputValue(),
    "保留原稿 $brief-builder $field-notes ",
  );
  await loc(".quick input").fill("");
  if (process.env.SHOTS) {
    await mkdir(process.env.SHOTS, { recursive: true });
    await page.waitForTimeout(540);
    await page.screenshot({
      path: resolve(process.env.SHOTS, "simulation.png"),
      animations: "disabled",
    });
  }
  await loc('.quick [title*="关闭快捷面板"]').click();
  await page.getByTitle("收起模拟草稿").click();
  await loc("aside .setting").click();
  await page.getByText("暮光粉", { exact: true }).click();
  await page.waitForFunction(
    () => document.documentElement.dataset.palette === "sunset",
  );
  await loc("aside button").filter({hasText:"动态壁纸"}).first().click();
  await loc(".scene-tabs button").last().click();
  await loc(".cx-modebar button").last().click();
  await loc(".cx-sources button").nth(1).click();
  await loc(".cx-preview img").waitFor();
  const width=await loc(".cx-preview img").evaluate(async img=>{await img.decode();return img.naturalWidth});
  assert(width>0);
  await loc(".we-save").click();
  assert.equal(await loc(".we-save").getAttribute("aria-pressed"),"true");
  await loc(".we-advanced summary").click();
  assert.deepEqual(errors, []);
  console.log("✓ offline preview, separate drafts, dock, no HTTP requests");
} finally {
  await browser?.close();
  await rm(temp, { force: true, recursive: true });
}
