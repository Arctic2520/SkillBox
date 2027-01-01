import { test } from "node:test";
import assert from "node:assert/strict";
import {
  Data,
  forClient,
  rank,
  match,
  routable,
  bundleEntry,
  paired,
  filterEvents,
} from "../src/library.ts";

const sample = (name, title, platform = "Codex") => ({
  id: platform + "/" + name,
  name,
  platform,
  desc: "检查材料",
  meta: { title },
});
const items = [
  sample("field-notes", "现场记录"),
  sample("brief-builder", "简报整理", "插件·office"),
  sample("field-notes", "日志", "Claude"),
];
const hit = (name, turn, agent = "Codex", kind = "mention") => [
  name,
  "2026-01-10T00:00:00Z",
  kind === "mention",
  "a",
  turn,
  agent,
  kind,
];
const events = [
  hit("field-notes", "1"),
  hit("brief-builder", "1"),
  hit("field-notes", "2"),
  hit("brief-builder", "2"),
  hit("field-notes", "3", "Claude", "tool"),
];
const bundle = {
  title: "整理笔记",
  task: "保留格式",
  id: "a",
  ids: ["插件·office/brief-builder", "Codex/field-notes"],
};
test("拼音、缩写、标签、多词和精确命中优先", () => {
  const [v, w] = Data(
    [
      { ...items[0], meta: { ...items[0].meta, tag: "会议" } },
      { ...items[1], raw: "some notes about field-notes" },
    ],
    events,
  );
  for (const query of [
    "xcjl",
    "xianchang",
    "现场 会议",
    "$field-NOTES",
    "记录",
  ])
    assert(match(v, query));
  assert(!match(v, "现场 交付"));
  assert(rank(v, "field-notes") > rank(w, "field-notes"));
});
test("隔离不同平台的同名技能，快速面板只依赖汇总", () => {
  const list = Data(items, events);
  assert.deepEqual(
    list.map((x) => x.count),
    [2, 2, 1],
  );
  assert(routable(list[0]));
  const quick = Data(items, [], { "Codex:field-notes": [4, events[0][1]] });
  assert.equal(quick[0].count, 4);
  assert.equal(quick[2].count, 0);
  assert.equal(quick[0].last, Date.parse(events[0][1]));
});
test("按轮次推荐组合，排除请求和跨轮配对", () => {
  const list = Data(items, events);
  assert.deepEqual(paired(list, events), [{ ids: bundle.ids, count: 2 }]);
  assert.deepEqual(paired(list, events.slice(0, 3)), []);
  assert.deepEqual(
    paired(list, [
      ...events.slice(0, 3),
      hit("brief-builder", "2", "Codex", "request"),
    ]),
    [],
  );
});
test("有重名或已停用的成员时提示修复，不悄悄删项", () => {
  const entry = bundleEntry(bundle, Data(items, events));
  assert.equal(entry.command, "$brief-builder $field-notes 保留格式 ");
  const disabled = Data([{ ...items[0], blocked: true }, items[1]], events);
  assert.deepEqual(bundleEntry(bundle, disabled).missing, [
    "Codex/field-notes",
  ]);
  const ambiguous = Data(
    [...items, sample("field-notes", "冲突", "Agents")],
    events,
  );
  assert(!routable(ambiguous[0]));
  assert.equal(paired(ambiguous, events).length, 0);
  assert.deepEqual(bundleEntry(bundle, ambiguous).missing, [
    "Codex/field-notes",
  ]);
});
test("周期、依据和来源独立过滤", () => {
  assert.equal(filterEvents(events, 0, "mention", "Codex").length, 4);
  assert.equal(filterEvents(events, 0, "tool", "Claude").length, 1);
  assert.equal(
    filterEvents(events, Date.parse("2026-01-11"), "all", "all").length,
    0,
  );
});

test("对话切换重算共享技能指令和同名冲突，保留来源隔离", () => {
  const list = [...items, sample("brief","简报","Agents"),sample("brief","简报","DeepSeek")];
  const cx=forClient(list,"Codex"), ag=forClient(list,"Antigravity"), ds=forClient(list,"DeepSeek");
  assert.equal(cx[3].command,"$brief ");
  assert.equal(ag[3].command,"/brief ");
  assert(routable(ag[3]) && !routable(ag[0]));
  assert(!routable(ds[3]) && !routable(ds[4]));
  assert(!routable(cx[4]) && routable(cx[3]));
});

test("DeepSeek 背景层仅注册本地状态和媒体，拒绝跨站与非预期请求", async () => {
  const { apply,serve }=await import("../integrations/dsh-skillbox/index.js");
  const endpoints=[];
  apply({effect:f=>f(),webServer:{register:spec=>endpoints.push(spec)}});
  assert.deepEqual(endpoints.map(x=>x.path),["/skillbox-wall/state","/skillbox-wall/media"]);
  const res={writeHead(code){assert.equal(code,404)},end(body){assert.equal(body,"")}};
  for(const [method,headers] of [["POST",{}],["GET",{}],["GET",{"x-skillbox":"wall-v2","sec-fetch-site":"cross-site"}]]){
    await serve({method,headers,url:endpoints[0].path},res);
  }
});
