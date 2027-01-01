import { pinyin } from "pinyin-pro";
const presets: Record<string, [string, string, number, number, string]> = {
  documents: [
    "文档工作台",
    "文档处理",
    2,
    1,
    "创建、编辑与审阅文档，检查分页和版式。",
  ],
  spreadsheets: [
    "电子表格",
    "数据分析",
    8,
    2,
    "处理工作簿、公式、图表和数据。",
  ],
  presentations: ["演示文稿", "演示设计", 3, 3, "制作和编辑演示文稿与幻灯片。"],
  pdf: ["PDF 工具", "文档处理", 2, 7, "读取、创建和检查 PDF 文档。"],
  imagegen: ["图像创作", "图片设计", 9, 4, "根据描述生成图像或修改已有图片。"],
  "computer-use": [
    "电脑操作",
    "自动化",
    10,
    1,
    "操控应用和浏览器完成界面任务。",
  ],
  "skill-creator": [
    "创建技能",
    "开发工具",
    11,
    0,
    "创建或改进技能的说明与文件结构。",
  ],
  "skill-installer": [
    "安装技能",
    "开发工具",
    12,
    2,
    "从技能目录或 GitHub 安装技能。",
  ],
};
const py = (s: string, first = false) =>
  pinyin(s, {
    toneType: "none",
    pattern: first ? "first" : "pinyin",
    nonZh: "consecutive",
    separator: "",
  }).toLowerCase();

export type Bundle = { id: string; title: string; ids: string[]; task: string };
export type Evidence = [
  string,
  string,
  boolean,
  string,
  string,
  "Codex" | "Claude",
  "read" | "mention" | "request" | "tool",
];
export const available = (x: any) =>
  !!x &&
  !x.off &&
  !x.blocked &&
  !x.error &&
  !["Claude", "Cursor"].includes(x.platform);
export const routable = (x: any) => available(x) && !x.ambiguous && x.compatible !== false;
export function forClient(items:any[],host="Codex"){
 const slash=host==="Antigravity"||host==="DeepSeek";
 const enabled=(x:any)=>available(x)&&(x.platform==="Agents"||(slash?x.platform===host:!["Antigravity","DeepSeek"].includes(x.platform)));
 const names=new Map<string,number>();
 for(const x of items) if(enabled(x)) names.set(x.name.toLowerCase(),(names.get(x.name.toLowerCase())||0)+1);
 return items.map(x=>({...x,compatible:enabled(x),ambiguous:(names.get(x.name.toLowerCase())||0)>1, command: ((x.platform==="Agents"?slash:["Antigravity","DeepSeek"].includes(x.platform))?"/":"$")+x.name+" "}));
}
const aliases: [RegExp, string, string, number, number][] = [
  [/docx|word\b|document/i, "Word 文档", "文档处理", 2, 1],
  [/ppt|slides?|presentat/i, "PPT 演示", "演示设计", 3, 3],
  [/xlsx?|sheet|excel|csv/i, "Excel 表格", "数据分析", 8, 2],
  [/latex|texlive/i, "公式排版", "学术写作", 4, 6],
  [/academi|paper|research/i, "学术论文", "学术写作", 1, 0],
  [/lab.*report|report.*lab/i, "实验报告", "学术写作", 4, 2],
  [/textbook|book/i, "教材图书", "学术写作", 6, 6],
  [/writ|style|edit|prose/i, "写作润色", "写作", 5, 4],
  [/image|draw|design|visual/i, "绘图设计", "图片设计", 9, 4],
  [/code|debug|review|test/i, "代码开发", "开发工具", 11, 0],
  [/browse|web|fetch|search/i, "浏览检索", "自动化", 10, 1],
];
function describe(x: any, i: number) {
  const preset = Object.hasOwn(presets, x.name) ? presets[x.name] : null;
  const a = aliases.find(([r]) => r.test(x.name));
  const description = x.display?.desc || x.desc;
  const zh = /[\u4e00-\u9fa5]/.test(x.display?.title || "");
  const title =
    (zh ? x.display.title : preset?.[0]) || x.display?.title || x.name;
  return {
    title,
    cat: preset?.[1] || a?.[2] || "未分类",
    icon: preset?.[2] ?? a?.[3] ?? 0,
    color: preset?.[3] ?? a?.[4] ?? i % 8,
    desc:
      (/[\u4e00-\u9fa5]/.test(description) ? description : preset?.[4]) ||
      description ||
      "",
    tag: "",
    example: "",
    note: "",
    ...x.meta,
  };
}
export const eventKey = (r: Evidence) => r[5] + ":" + r[0];
const key = (x: any) =>
  (["Claude", "Cursor","Antigravity","DeepSeek"].includes(x.platform) ? x.platform : "Codex") +
  ":" +
  x.name.toLowerCase();
function index(hay: string, body: string, title: string) {
  const spaced = hay.toLowerCase(),
    phonetic = [py(hay, true), py(hay)].join(" ");
  return {
    pinyin: py(title),
    primary: spaced + " " + phonetic,
    hay: [spaced, phonetic, body.toLowerCase()].join(" "),
  };
}
export function Data(
  items: any[],
  events: Evidence[],
  counts: Record<string, [number, string]> = {},
) {
  const groups = new Map<string, Evidence[]>(),
    usable = new Map<string, number>();
  for (const e of events) {
    const k = eventKey(e);
    if (!groups.has(k)) groups.set(k, []);
    groups.get(k)!.push(e);
  }
  for (const x of items)
    if (available(x)) usable.set(key(x), (usable.get(key(x)) || 0) + 1);
  return items.map((x, i) => {
    const m = describe(x, i);
    const k = key(x),
      ev = groups.get(k) || [],
      summary = counts?.[k];
    const last = summary
      ? Date.parse(summary[1])
      : ev.reduce((d, e) => Math.max(d, Date.parse(e[1]) || 0), 0);
    const label = aliases.find(([r]) => r.test(x.name))?.[1];
    return {
      ...x,
      m,
      ev,
      eventKey: k,
      count: summary?.[0] ?? ev.length,
      last,
      ambiguous: (usable.get(k) || 0) > 1,
      ...index(
        [
          x.name,
          m.title,
          m.cat,
          m.tag,
          label,
          x.platform,
          x.display?.title,
        ].join(" "),
        [x.desc, m.desc, m.note, m.example, x.raw].join(" "),
        m.title,
      ),
      dup: items.some(
        (v) =>
          v.id !== x.id &&
          (v.name.toLowerCase() === x.name.toLowerCase() ||
            (v.hash && v.hash === x.hash)),
      ),
    };
  });
}
const tokens = (q: string) =>
  q.trim().toLowerCase().replace(/^[\/$]/, "").split(/\s+/).filter(Boolean);
export function rank(x: any, q: string) {
  let total = 0;
  for (const word of tokens(q)) {
    const name = x.name.toLowerCase(),
      title = x.m.title.toLowerCase();
    if (name === word || title === word) total += 200;
    else if (
      name.startsWith(word) ||
      title.startsWith(word) ||
      x.pinyin.startsWith(word)
    )
      total += 100;
    else if (x.primary.includes(word)) total += 65;
    else if (x.hay.includes(word)) total += 5;
    else return -1;
  }
  return total;
}
export const match = (x: any, q: string) => rank(x, q) >= 0;
export function frequent(a: any, b: any) {
  return (
    Number(!!b.m.pin) - Number(!!a.m.pin) ||
    Number(!!b.m.star) - Number(!!a.m.star) ||
    Number(!!b.bundle) - Number(!!a.bundle) ||
    b.count - a.count ||
    b.last - a.last ||
    a.pinyin.localeCompare(b.pinyin)
  );
}
export function bundleEntry(b: Bundle, items: any[]) {
  const members = b.ids.map((id) => items.find((v) => v.id === id));
  const missing = b.ids.filter((_, i) => !routable(members[i])||members[i]?.command?.startsWith("/"));
  const label = members
    .map((x, i) => (x ? "$" + x.name : "[" + b.ids[i] + "]"))
    .join(" ");
  const command = [label, b.task?.trim()].filter(Boolean).join(" ") + " ";
  const m = { title: b.title, icon: 13, color: 0, desc: b.task };
  return {
    m,
    bundle: b.id,
    id: "bundle:" + b.id,
    name: b.title,
    members,
    missing,
    command,
    count: 0,
    last: 0,
    platform: "组合",
    ...index(
      [b.title, "组合", label, ...members.map((v) => v?.m.title)].join(" "),
      command,
      b.title,
    ),
  };
}
export function paired(list: any[], events: Evidence[]) {
  const byKey = new Map<string, any>();
  for (const x of list) if (routable(x)) byKey.set(x.eventKey, x);
  const turns = new Map<string, Set<string>>();
  for (const e of events) {
    if (
      !e[4] ||
      e[5] !== "Codex" ||
      e[6] === "request" ||
      !byKey.has(eventKey(e))
    )
      continue;
    if (!turns.has(e[4])) turns.set(e[4], new Set());
    turns.get(e[4])!.add(eventKey(e));
  }
  const counts = new Map<string, { ids: string[]; count: number }>();
  for (const set of turns.values()) {
    const keys = Array.from(set).sort();
    if (keys.length > 8) continue;
    for (let i = 0; i < keys.length; ++i)
      for (let j = i + 1; j < keys.length; ++j) {
        const id = keys[i] + "|" + keys[j],
          row = counts.get(id) || {
            ids: [byKey.get(keys[i]).id, byKey.get(keys[j]).id],
            count: 0,
          };
        row.count++;
        counts.set(id, row);
      }
  }
  return Array.from(counts.values())
    .filter((r) => r.count >= 2)
    .sort((a, b) => b.count - a.count);
}
export function filterEvents(
  events: Evidence[],
  from: number,
  evidence: string,
  platform: string,
) {
  return events.filter(
    (e) =>
      (!from || Date.parse(e[1]) >= from) &&
      (platform === "all" || platform === e[5]) &&
      (evidence === "all" ||
        (evidence === "mention"
          ? e[2]
          : evidence === "inferred"
            ? !e[2]
            : e[6] === evidence)),
  );
}
