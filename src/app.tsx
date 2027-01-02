import React, {
  useState as state,
  useEffect as effect,
  useRef as ref,
  useMemo,
} from "react";
import { createRoot } from "react-dom/client";
import {
  TargetPicker,
  useTargets,
  outcome,
  instruction,
  rpc,
} from "./destinations";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import {
  Data,forClient,
  match,
  rank,
  routable,
  bundleEntry,
  frequent,
  type Bundle,
} from "./library";
import { diffLines } from "diff";
import {
  MessageSquarePlus,
  CornerDownLeft,
  Moon,
  Sun,
  Waves,PanelsTopLeft,Minimize2,LocateFixed,Move,ChevronUp,
  LayoutGrid,
  Boxes,
  Star,
  Clock3,
  RefreshCw,
  ChartNoAxesColumn,
  Files,
  Dna,
  Settings,
  Plus,
  Search,
  ArrowDownWideNarrow,
  ArrowUpNarrowWide,
  List,
  Copy,
  FolderOpen,
  History,
  Pin,
  Check,
  X,
  ChevronRight,
  ArrowUpRight,
  FileText,
  GraduationCap,
  Presentation,
  FlaskConical,
  Feather,
  BookOpen,
  PenTool,
  Table2,
  Image,
  Globe,
  CodeXml,
  Shapes,
  PackageOpen,
  ShieldCheck,
  CloudDownload,
  Sparkles,
  Keyboard,
  Archive,
  Upload,
  Layers,
  Activity,
  CircleCheck,
  LoaderCircle,
  SquarePen,
  RotateCw,
  Save,
  Command,
  Library,
  FolderPlus,
  AlertCircle,
} from "lucide-react";
import logo from "../logo.svg";
import { Bundles, EditBundle, Stats, InstallReview } from "./views";
import "./style.css";
import "./features.css";
import { Atmosphere } from "./atmosphere";
import "./glass.css";
import "./interaction.css";
import {Studio,Wall,Startup,Decoration} from "./studio";
import "./v2.css";
const win = getCurrentWebviewWindow(),
  quick = win.label === "quick";

const icons = [
  Shapes,
  GraduationCap,
  FileText,
  Presentation,
  FlaskConical,
  Feather,
  BookOpen,
  PenTool,
  Table2,
  Image,
  Globe,
  CodeXml,
  Boxes,
  Layers,
  Library,
  Command,
];
const colors = [
  "#6255dc",
  "#2771db",
  "#028b78",
  "#df7833",
  "#b34888",
  "#8d55d8",
  "#387a9d",
  "#ce5060",
];
const nav: any[] = [
  ["我的技能", LayoutGrid],
  ["我的收藏", Star],
  ["最近使用", Clock3],
  ["全部来源", Layers],
  ["技能组合", Boxes],
  ["使用统计", ChartNoAxesColumn],
  ["更新中心", CloudDownload],
  ["Skill 进化", Dna],
  ["重复检测", Files],
  ["动态壁纸",PanelsTopLeft],
];
const sorts = [
  "调用次数",
  "最近使用",
  "安装时间",
  "更新时间",
  "名称拼音",
  "文件大小",
  "自定义",
];
const agents = ["Codex", "Antigravity","DeepSeek","Agents", "Claude", "Cursor"];
const availablePrefix=(v:any)=>["Claude","Cursor"].includes(v.platform)?"":instruction(v)[0];
const fmt = (n: number) =>
  n ? new Date(n).toLocaleDateString("zh-CN") : "暂无";
const size = (n: number) =>
  n > 1048576
    ? (n / 1048576).toFixed(1) + " MB"
    : Math.max(1, Math.round(n / 1024)) + " KB";
const age = (t: number) => {
  if (!t) return "暂无记录";
  let d = Math.floor((Date.now() - t) / 864e5);
  return d < 1 ? "24 小时内" : d < 30 ? d + " 天前" : fmt(t);
};
function suggest(s: string) {
  const patterns: [RegExp, string][] = [
    [
      /排版|字体|格式|样式|页边距|行距|模板/,
      "编辑前记录模板中的标题、正文和段落样式。导出后按原模板逐项核对。",
    ],
    [
      /遮挡|重叠|溢出|截断|空白页|分页/,
      "交付前逐页预览，检查文字溢出、元素遮挡和意外空白页，修复后复查。",
    ],
    [
      /参考文献|引用|文献来源|数据来源/,
      "核对正文中的引用与来源是否一一对应。无法核实的内容单独标明。",
    ],
    [/图表|图号|表号|图题|表题/, "检查图表编号、标题和正文引用是否一致。"],
    [
      /单位|精度|小数|有效数字/,
      "核对量纲与单位换算，计算过程保留精度，最后按要求统一有效数字。",
    ],
    [
      /原文件|覆盖|备份/,
      "编辑已有文件时先保留原件，默认使用新文件名保存结果。",
    ],
    [
      /简短|精简|太长|啰嗦|冗长/,
      "先给结论，再保留支撑结论的必要细节，删去重复解释。",
    ],
  ];
  return patterns
    .filter(([r, t]) => r.test(s) && !s.includes(t))
    .map((x) => x[1]);
}
function theme(s: any) {
  const root = document.documentElement.dataset;
  root.theme =
    s.theme && s.theme !== "auto"
      ? s.theme
      : matchMedia("(prefers-color-scheme: dark)").matches
        ? "dark"
        : "light";
  root.material = s.material === "solid" ? "solid" : "glass";
  root.palette = s.palette || "iris";
  root.motion = s.motion === false ? "off" : "auto";
}
function Glyph({ m }: { m: any }) {
  let I = icons[m.icon] || Shapes;
  return (
    <span
      className="glyph"
      style={{ "--c": colors[m.color] || colors[0] } as any}
    >
      <I size={23} />
    </span>
  );
}
function Diff({ old, next }: { old: string; next: string }) {
  let parts = useMemo(
    () =>
      diffLines(old, next, { timeout: 600 }) || [
        { added: true, value: next, removed: false },
      ],
    [old, next],
  );
  return (
    <pre className="diff">
      {parts.map((p, i) => (
        <span key={i} className={p.added ? "add" : p.removed ? "remove" : ""}>
          {p.value}
        </span>
      ))}
    </pre>
  );
}
function Changes({
  value,
  raw,
  restore = false,
}: {
  value: any;
  raw: string;
  restore?: boolean;
}) {
  const [pick, select] = state("");
  const items = (value.details || []).filter(
    (x: any) => !value.docOnly || x.path.toLowerCase() === "skill.md",
  );
  const chosen =
    items.find((x: any) => x.path === pick) ||
    items.find((x: any) => x.attention) ||
    items[0];
  const doc = chosen?.path?.toLowerCase() === "skill.md";
  const old = doc ? raw : chosen?.old,
    next = doc ? value.raw : chosen?.new;
  return (
    <>
      {value.docOnly && <p>Git 目录将只恢复 SKILL.md。</p>}
      {value.blocked && !restore && (
        <p className="danger">检测到疑似私密配置，已阻止更新。</p>
      )}
      {(value.alerts || []).map((s: string) => (
        <p key={s} className="risk">
          <AlertCircle size={14} />
          {s}
        </p>
      ))}
      {!!items.length ? (
        <>
          <p>
            共 {items.length}{" "}
            个文件有变化。点击文件名可查看内容，红色为移除，绿色为新增。
          </p>
          <div className="change-list">
            {items.map((v: any) => (
              <button
                className={chosen.path === v.path ? "selected" : ""}
                key={v.path}
                onClick={() => select(v.path)}
              >
                <span>{v.kind}</span>
                <b>{v.path}</b>
                {v.attention && <AlertCircle size={15} />}
              </button>
            ))}
          </div>
          <h4 className="filepath">{chosen.path}</h4>
          {typeof old === "string" && typeof next === "string" ? (
            <Diff old={old} next={next} />
          ) : (
            <div className="cmd-line">
              文件可能是二进制、敏感配置或超出预览上限，无法显示内容。
              <br />原 SHA-256　{chosen.before || "无"}
              <br />新 SHA-256　{chosen.after || "无"}
            </div>
          )}
        </>
      ) : (
        <p>文件内容一致。</p>
      )}
    </>
  );
}
export function Quick() {
  const [all, set] = state<any[]>([]),
    [q, Q] = state(""),
    [i, I] = state(0),
    [scope, Scope] = state("全部"),
    [hint, Hint] = state(""),
    [working, Working] = state(false),
    [loading, Loading] = state(true);
  const inp = ref<HTMLInputElement>(null),
    serial = ref(0),
    lock = ref(false);
  const target = useTargets(true);
  const docked = !!target.result.docked;
  const [done, Done] = state("");
  const clearDone = ref<ReturnType<typeof setTimeout> | undefined>(undefined);
  function acknowledge(text: string) {
    Done(text);
    clearTimeout(clearDone.current);
    clearDone.current = setTimeout(() => Done(""), 2900);
  }
  function load() {
    const request = ++serial.current;
    Q("");
    I(0);
    Scope("全部");
    set([]);
    Hint("");
    Done("");
    Working(false);
    Loading(true);
    inp.current?.focus();
    localStorage.removeItem("events");
    rpc("quick_list")
      .then((s) => {
        if (request !== serial.current) return;
        theme(s.settings);
        const items = Data(s.list, [], s.counts);
        const combos = (Array.isArray(s.bundles) ? s.bundles : [])
          .map((b: Bundle) => bundleEntry(b, items))
          .filter((b: any) => !b.missing.length);
        set([...combos, ...items].sort(frequent));
      })
      .catch((e) => Hint(String(e)))
      .finally(() => {
        if (request === serial.current) Loading(false);
      });
  }
  effect(() => {
    load();
    const u = win.listen("refresh", load);
    return () => {
      serial.current++;
      clearTimeout(clearDone.current);
      u.then((f) => f());
    };
  }, []);
  const host = target.host;
  const pool=useMemo(()=>{const candidates=forClient(all.filter(x=>!x.bundle),host);const valid=new Set(candidates.filter(routable).map(v=>v.id));return [...all.filter(x=>x.bundle && host==="Codex" && x.members.every((m:any)=>valid.has(m.id))),...candidates.filter(routable)].sort(frequent)},[all,host]);
  effect(()=>{I(0);Hint("");Done("");},[host,target.dest?.stamp]);
  const scopes = ["全部", "收藏", "最近", "组合"];
  const list = useMemo(
    () =>
      pool
        .filter(
          (x) =>
            (scope === "全部" ||
              (scope === "收藏"
                ? x.m.star
                : scope === "最近"
                  ? x.last
                  : x.bundle)) &&
            match(x, q),
        )
        .sort(
          (a, b) =>
            rank(b, q) - rank(a, q) ||
            (scope === "最近" ? b.last - a.last : frequent(a, b)),
        ),
    [pool, q, scope],
  );
  function reset(next: string) {
    Q(next);
    I(0);
    Hint("");
    inp.current?.focus();
  }
  function filter(s: string) {
    Scope(s);
    I(0);
    Hint("");
    inp.current?.focus();
  }
  const send = async (x: any, copy = false) => {
    if (!x || lock.current) return;
    lock.current = true;
    Working(true);
    Hint("");
    try {
      if (copy) {
        await rpc("copy", { value: instruction(x), insert: false });
        if (docked) acknowledge("已复制指令");
      } else {
        const r = await target.route(x);
        if (r.status === "fallback") Hint(outcome(r));
        else if (docked) acknowledge(outcome(r));
      }
    } catch (e) {
      Hint(String(e));
    } finally {
      Working(false);
      lock.current = false;
    }
  };
  effect(() => {
    document
      .querySelector(".quick section .chosen")
      ?.scrollIntoView({ block: "nearest" });
  }, [i, scope, q]);
  const mode=async (m:{mini?:boolean;free?:boolean})=>{await target.refresh(false,undefined,m);setTimeout(()=>inp.current?.focus(),30)};
  if(docked&&target.result.mini)return <div className="mini-orbit" onKeyDown={e=>{if(e.key==="Escape")rpc("close")}}>
    <button title="展开面板" onClick={()=>mode({mini:false})}><img src={logo}/><span><b>{host}</b><small>{target.dest?.title||"选择对话"}</small></span><ChevronUp/></button>
    <button title="关闭快捷面板 (Esc)" onClick={()=>rpc("close")}><X/></button>
  </div>
  return (
    <div
      data-host={host}
      className={"quick palette" + (docked ? " docked" : "")}
      onKeyDown={(e) => {
        if (e.nativeEvent.isComposing || e.keyCode === 229 || e.altKey) return;
        if (e.key === "Escape") {
          e.preventDefault();
          if (target.open) target.toggle(false);
          else rpc("close");
          return;
        }
        if (target.open || working) return;
        if (e.ctrlKey && /^[1-4]$/.test(e.key)) {
          e.preventDefault();
          filter(scopes[Number(e.key) - 1]);
          return;
        }
        if (e.target !== inp.current) {
          if (
            e.key === "Enter" &&
            e.ctrlKey &&
            (e.target as HTMLElement).closest("#quick-list")
          ) {
            e.preventDefault();
            if (!e.repeat) send(list[i], true);
          }
          return;
        }
        if (e.key === "Enter") {
          e.preventDefault();
          if (!e.repeat) send(list[i], e.ctrlKey);
        }
        if (e.key === "ArrowDown" || e.key === "ArrowUp") {
          e.preventDefault();
          I(
            Math.max(
              0,
              Math.min(list.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)),
            ),
          );
        }
      }}
    >
      <div className="palette-top">
        <div
          className="drag-handle"
          title="拖动面板"
          onMouseDown={(e) => {
            if (e.button === 0) {
              e.preventDefault();
              rpc("drag_panel").then(()=>{if(docked)target.refresh()}).catch((err) => Hint(String(err)));
            }
          }}
        >
          <img draggable={false} src={logo} alt="" />
          <b>{docked ? host : "快捷调用"}</b>
        </div>
        <div className="grow" />
        <TargetPicker target={target} quick />
        {docked&&<><button className="dismiss anchor-mode" title={target.result.free?"贴合输入框":"切换到自由定位"} onClick={()=>mode({free:!target.result.free})}>{target.result.free?<Move/>:<LocateFixed/>}</button>
        <button className="dismiss" title="收成浮条" onClick={()=>mode({mini:true})}><Minimize2/></button></>}
        <button
          className="dismiss dock"
          aria-pressed={docked}
          title={docked ? "取消固定" : "固定面板，切换对话时自动跟随"}
          disabled={working || target.pending}
          onClick={async () => {
            Hint("");
            Done("");
            await target.refresh(true, !docked);
            inp.current?.focus();
          }}
        >
          <Pin fill={docked ? "currentColor" : "none"} />
        </button>
        <button
          className="dismiss"
          title="关闭快捷面板 (Esc)"
          onClick={() => rpc("close")}
        >
          <X />
        </button>
      </div>
      <div className="row">
        <Search />
        <input
          ref={inp}
          value={q}
          autoFocus
          autoComplete="off"
          spellCheck={false}
          placeholder="搜索技能、组合、拼音或标签…"
          aria-label="搜索快捷技能"
          aria-controls="quick-list"
          role="combobox"
          aria-expanded="true"
          aria-activedescendant={list[i] ? "quick-item-" + i : undefined}
          onChange={(e) => reset(e.target.value)}
        />
        {q ? (
          <button
            className="dismiss"
            title="清空搜索"
            onClick={() => reset("")}
          >
            <X />
          </button>
        ) : (
          <kbd>Esc</kbd>
        )}
      </div>
      <div className="palette-tabs">
        {scopes.map((s, j) => (
          <button
            key={s}
            title={"Ctrl + " + (j + 1)}
            aria-pressed={s === scope}
            onClick={() => filter(s)}
          >
            {s}
          </button>
        ))}
        <div className="grow" />
        <small>{loading ? "正在加载" : list.length + " 项"}</small>
      </div>
      <section id="quick-list" role="listbox" aria-label="可用的技能和组合">
        {list.map((x, j) => (
          <button
            key={x.id}
            id={"quick-item-" + j}
            role="option"
            aria-selected={i === j}
            className={i === j ? "chosen" : ""}
            title={instruction(x)}
            onFocus={() => I(j)}
            onMouseMove={() => {
              if (!working && i !== j) I(j);
            }}
            onClick={(e) => send(x, e.ctrlKey)}
          >
            <Glyph m={x.m} />
            <span className="q-label">
              <b>
                {x.m.title}
                {x.m.star && <Star fill="currentColor" />}
              </b>
              <small>{x.m.desc || x.command || x.platform}</small>
            </span>
            <code>
              {x.bundle ? x.members.length + " 项组合" : instruction(x).trim()}
            </code>
            {i === j &&
              (target.result.copyOnly ? <Copy /> : <CornerDownLeft />)}
          </button>
        ))}
        {!list.length && !loading && (
          <div className="q-empty">
            <Search />
            <b>
              {q
                ? "没有找到匹配项"
                : scope === "收藏"
                  ? "点击技能卡片上的星标即可收藏"
                  : scope === "组合"
                    ? "去技能库保存常用组合"
                    : scope === "最近"
                      ? "暂无最近记录"
                      : "暂无可调用的技能"}
            </b>
            {(q || scope !== "全部") && (
              <button
                onClick={() => {
                  filter("全部");
                  reset("");
                }}
              >
                查看全部
              </button>
            )}
          </div>
        )}
      </section>
      <footer role="status">
        {hint ? (
          <>
            <AlertCircle />
            {hint}
          </>
        ) : working ? (
          <>
            <LoaderCircle className="spin" />
            正在核对窗口和草稿…
          </>
        ) : done ? (
          <>
            <CircleCheck />
            <span className="receipt" title={done}>
              {done}
            </span>
          </>
        ) : (
          <>
            <span>
              <kbd>↑</kbd>
              <kbd>↓</kbd> 选择
            </span>
            <span>
              <kbd>Enter</kbd>
              {target.result.copyOnly ? "复制" : "写入草稿"}
            </span>
            <span className="copy-hint">
              <kbd>Ctrl + Enter</kbd> 复制
            </span>
            <span className="grow" />
            <span className="safe">
              <ShieldCheck />
              不自动发送
            </span>
          </>
        )}
      </footer>
    </div>
  );
}
function App() {
  const target = useTargets();
  const [cursor, Cursor] = state(0);
  const [data, D] = state<any[]>([]),
    [events, E] = state<any[]>([]),
    [prefs, P] = state<any>({}),
    [hot, H] = state(false),
    [page, N] = state("我的技能"),
    [q, Q] = state(""),
    [platform, F] = state("全部平台"),
    [sort, S] = state(localStorage.sort || sorts[0]),
    [asc, A] = state(localStorage.asc === "1"),
    [view, V] = state(localStorage.view || "grid");
  const [x, X] = state<any>(null),
    [tab, T] = state(""),
    [toast, Z] = state(""),
    [busy, B] = state(""),
    [loading, L] = state(true),
    [info, Info] = state<any>({}),
    [inventoryInfo, InventoryInfo] = state<any>({}),
    [bundles, SetBundles] = state<Bundle[]>([]),
    [editing, Editing] = state<Bundle | null>(null),
    [review, Review] = state<any>(null),
    [comparison, Compare] = state<any>(null),
    [reviewed, Reviewed] = state(false),
    [modal, M] = state(""),
    [url, U] = state(""),
    [dest, G] = state("Codex"),
    [drop, J] = state(""),
    [key, K] = state(""),
    [drag, R] = state(""),
    [report, O] = state(""),
    [proposal, Y] = state<any>(null),
    [feedback, W] = state(""),
    [notes, Notes] = state<any[]>([]),
    [versions, Versions] = state<string[]>([]),
    [filter, FilterBy] = state("全部状态");
  const escape = ref<() => void>(() => {}),
    dropAllowed = ref(true);
  dropAllowed.current = !modal && !x && !busy;
  escape.current = () => {
    if (modal) closeModal();
    else if (x) closeDrawer();
    else if (q) Q("");
    else search.current?.blur();
  };
  const checkRef = ref<any>(null),
    timer = ref<any>(0),
    search = ref<HTMLInputElement>(null),
    lock = ref(false),
    started = ref(false);
  function msg(t: any) {
    Last(null);
    Z(String(t));
    clearTimeout(timer.current);
    timer.current = setTimeout(() => Z(""), 4800);
  }
  async function job(label: string, f: () => Promise<any>) {
    if (lock.current) return;
    lock.current = true;
    B(label);
    try {
      return await f();
    } catch (e) {
      msg(e);
    } finally {
      B("");
      lock.current = false;
    }
  }
  const [lastRoute, Last] = state<any>(null);
  function showRoute(r: any) {
    Z("");
    Last(r);
  }
  effect(() => {
    if (!lastRoute) return;
    const close = setTimeout(
      () => Last(null),
      lastRoute.status === "fallback" || lastRoute.status === "attempted"
        ? 14000
        : 5200,
    );
    return () => clearTimeout(close);
  }, [lastRoute]);
  effect(() => {
    const u = win.listen("routed", (e) => showRoute(e.payload));
    return () => {
      u.then((f) => f());
    };
  }, []);
  function toChat(v: any) {
    job("正在核对对话并写入草稿…", async () => {
      Last(null);
      Z("");
      const r = await target.route(v);
      showRoute({ ...r, command: instruction(v) });
    });
  }
  const list = useMemo(() => forClient(Data(data, events),target.host), [data, events,target.host]);
  const personal = list.filter((x) => agents.includes(x.platform)),
    bound = personal.filter((x) => x.source.url),
    dups = list.filter((x) => x.dup);
  const homeItems = useMemo(
    () =>
      list.filter(
        (v) =>
          agents.includes(v.platform) ||
          v.m.pin ||
          v.m.star ||
          (routable(v) && v.count > 0),
      ),
    [list],
  );
  const cats = Array.from(new Set(homeItems.map((x) => x.m.cat))).filter(
    Boolean,
  );
  async function scan() {
    const s = await rpc("scan");
    D(s.list);
    SetBundles(Array.isArray(s.bundles) ? s.bundles : []);
    InventoryInfo({ configWarning: s.configWarning, skipped: s.skipped });
    P(s.settings);
    H(s.hot);
    theme(s.settings);
    return s;
  }
  async function usage() {
    L(true);
    try {
      let u = await rpc("usage");
      E(u.events);
      Info({ files: u.files, cached: u.cached, failures: u.failures });
    } catch (e) {
      msg(e);
    } finally {
      L(false);
    }
  }
  effect(() => {
    localStorage.removeItem("events");
    scan()
      .then(() => usage())
      .catch(msg);
    let u = win.onDragDropEvent(({ payload: p }) => {
      if (
        p.type === "drop" &&
        p.paths.length &&
        dropAllowed.current &&
        !lock.current
      ) {
        if (p.paths.length > 1) {
          msg("请选择一个包含多个技能的目录或 ZIP");
          return;
        }
        J(p.paths[0]);
        M("添加技能");
      }
    });
    const key = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key === "k" && dropAllowed.current) {
        e.preventDefault();
        search.current?.focus();
      }
      if (e.key === "Escape" && !lock.current && !e.isComposing) {
        escape.current();
      }
    };
    window.addEventListener("keydown", key);
    return () => {
      u.then((f) => f());
      window.removeEventListener("keydown", key);
    };
  }, []);
  effect(() => {
    const refresh = setInterval(
      () => {
        if (!lock.current && !document.hidden) usage();
      },
      5 * 60 * 1000,
    );
    return () => clearInterval(refresh);
  }, []);
  async function pref(v: any) {
    let s = { ...prefs, ...v };
    const hot = await rpc("settings", { value: s }).catch((err) => {
      msg(err);
      return null;
    });
    if (hot === null) return false;
    P(s);
    theme(s);
    H(hot);
    return true;
  }
  function go(p: string) {
    Last(null);
    Cursor(0);
    Z("");
    N(p);
    Q("");
    F("全部平台");
    FilterBy("全部状态");
    O("");
    X(null);
  }
  function open(v: any, t = "资料") {
    Z("");
    X(structuredClone(v));
    T(t);
    Y(null);
    W("");
    Notes([]);
    Versions([]);
    Reviewed(false);
    if (t === "版本") rpc("versions", { id: v.id }).then(Versions).catch(msg);
  }
  const change = (k: string, v: any) => X({ ...x, m: { ...x.m, [k]: v } });
  async function meta(v: any, m: any, close = true) {
    await rpc("meta", { id: v.id, value: m });
    D((d) => d.map((z) => (z.id === v.id ? { ...z, meta: m } : z)));
    if (close) {
      X(null);
      msg("已保存个人资料");
    }
  }
  function fav(v: any, e: any) {
    e.stopPropagation();
    meta(v, { ...v.m, star: !v.m.star }, false).catch(msg);
  }
  async function act(op: string, a: any = {}, label = "已完成") {
    await rpc(op, { id: x?.id, ...a });
    X(null);
    await scan();
    msg(label);
  }
  function batch(auto: boolean, quiet = false) {
    const targets = bound.filter((s) => !s.ro && !s.source.locked);
    if (!targets.length) {
      if (!quiet) msg("没有可检查的来源，请先在技能详情里绑定 GitHub 地址");
      return;
    }
    job(auto ? "正在更新" : "检查更新", async () => {
      let out = [];
      for (let [i, v] of targets.entries()) {
        B(
          (auto ? "更新" : "检查") +
            " " +
            (i + 1) +
            " / " +
            targets.length +
            " · " +
            v.m.title,
        );
        try {
          let r = await rpc(auto ? "auto" : "check", { id: v.id });
          out.push(v.m.title + " · " + r.status);
        } catch (e) {
          out.push(v.m.title + " · " + e);
        }
      }
      O(out.join("\n"));
      await scan();
      if (!quiet) msg("检查完成，结果见更新中心");
    });
  }
  checkRef.current = batch;
  effect(() => {
    if (!list.length) return;
    if (!started.current) {
      started.current = true;
      if (prefs.start) batch(!!prefs.auto, true);
    }
    if (prefs.hours) {
      let t = setInterval(
        () => checkRef.current(!!prefs.auto, true),
        Number(prefs.hours) * 36e5,
      );
      return () => clearInterval(t);
    }
  }, [prefs.hours, prefs.auto, prefs.start, !!list.length]);
  const visible = useMemo(() => {
    let pool =
      page === "我的技能"
        ? q.trim() ||
          platform === "插件" ||
          platform === "系统" ||
          filter === "可插入"
          ? list
          : homeItems
        : page === "我的收藏"
          ? list.filter((v) => v.m.star)
          : page === "最近使用"
            ? list.filter((v) => v.last)
            : page === "重复检测"
              ? dups
              : page === "Skill 进化"
                ? personal.filter((v) => !v.ro)
                : page === "更新中心"
                  ? personal
                  : page.startsWith("#")
                    ? homeItems.filter((v) => v.m.cat === page.slice(1))
                    : list;
    let a = pool.filter(
      (v) =>
        match(v, q) &&
        (platform === "全部平台" ||
          v.platform === platform ||
          (platform === "插件" && v.platform.startsWith("插件"))) &&
        (filter === "全部状态" ||
          (filter === "可插入"
            ? routable(v)
            : filter === "已停用"
              ? v.off || v.blocked
              : filter === "需注意"
                ? v.ambiguous ||
                  v.error ||
                  v.warnings?.length ||
                  [
                    "已拦截",
                    "需核对",
                    "本地已改",
                    "需审查",
                    "检查失败",
                  ].includes(v.source.status)
                : filter === "可更新"
                  ? !v.source.locked && v.source.status === "可更新"
                  : filter === "已绑定"
                    ? v.source.url
                    : !v.off && !v.ro && !v.blocked && !v.error)),
    );
    const col = page === "最近使用" ? 1 : sorts.indexOf(sort);
    const order = (v: any) => {
      let n = (prefs.order || []).indexOf(v.id);
      return n < 0 ? 9999 : n;
    };
    return a.sort(
      (u, v) =>
        rank(v, q) - rank(u, q) ||
        Number(!!v.m.pin) - Number(!!u.m.pin) ||
        (page === "更新中心"
          ? Number(!!v.source.url) - Number(!!u.source.url)
          : 0) ||
        ([
          u.count - v.count,
          u.last - v.last,
          u.created - v.created,
          u.modified - v.modified,
          u.pinyin.localeCompare(v.pinyin),
          u.size - v.size,
          order(u) - order(v),
        ][col] || 0) * (page === "最近使用" ? -1 : asc ? 1 : -1) ||
        u.id.localeCompare(v.id),
    );
  }, [list, homeItems, page, q, platform, sort, asc, prefs.order, filter]);
  function reorder(to: string) {
    if (!drag || drag === to || sort !== sorts[6]) return;
    const ids = visible.map((v) => v.id);
    let n = ids.indexOf(to);
    ids.splice(ids.indexOf(drag), 1);
    ids.splice(n, 0, drag);
    if (!asc) ids.reverse();
    pref({
      order: [
        ...ids,
        ...(prefs.order || []).filter((id: string) => !ids.includes(id)),
      ],
    });
    R("");
  }
  function copy(v: any) {
    if (v.off || v.blocked || v.error) return msg("这项技能当前不可用");
    rpc("copy", { value: instruction(v), insert: false })
      .then(() => msg("已复制 " + instruction(v).trim() + "，可粘贴到输入框"))
      .catch(msg);
  }

  function install(kind: string) {
    const restoring = kind === "restore";
    if (
      restoring &&
      !confirm(
        "请仅选择本人可信的备份。将恢复缺失的技能、组合、只读项资料和排列顺序，跳过已有同名技能。",
      )
    )
      return;
    job(restoring ? "正在恢复" : "正在检查来源和候选文件", async () => {
      const result = await rpc(restoring ? "import" : "preview_install", {
        kind,
        url,
        platform: dest,
        path: kind === "drop" ? drop : "",
      });
      if (!result) return;
      if (restoring) {
        await scan();
        go("我的技能");
        O(result || "没有可恢复的项目");
        M("恢复结果");
      } else {
        Review(result);
        M("安装预览");
      }
    });
  }
  function commitInstall(indices: number[], reviewed: boolean) {
    job("正在安装所选技能", async () => {
      const r = await rpc("install_selected", {
        serial: review.serial,
        indices,
        reviewed,
      });
      Review(null);
      M("");
      J("");
      U("");
      await scan();
      go("我的技能");
      if (r.errors.length) {
        O(["成功安装 " + r.installed.length + " 项", ...r.errors].join("\n"));
        M("安装结果");
      } else msg("已安装 " + r.installed.length + " 项，未覆盖已有技能");
    });
  }
  function editBundle(b?: Bundle) {
    Editing(b || { title: "", id: crypto.randomUUID(), ids: [], task: "" });
    M(bundles.some((x) => x.id === b?.id) ? "编辑组合" : "新建组合");
  }
  function setBundles(next: Bundle[], note: string) {
    job("保存组合", async () => {
      await rpc("bundles", { value: next });
      SetBundles(next);
      M("");
      Editing(null);
      msg(note);
    });
  }
  function saveBundle(b: Bundle) {
    setBundles(
      bundles.some((x) => x.id === b.id)
        ? bundles.map((x) => (x.id === b.id ? b : x))
        : [...bundles, b],
      "组合已保存，可用 Alt + S 快速插入",
    );
  }
  function removeBundle(b: Bundle) {
    if (confirm("删除组合「" + b.title + "」？技能文件不受影响。"))
      setBundles(
        bundles.filter((x) => x.id !== b.id),
        "组合已删除",
      );
  }
  function closeModal() {
    if (lock.current) return;
    if (modal === "安装预览" && review) {
      rpc("cancel_install", { serial: review.serial }).catch(msg);
      Review(null);
    }
    if (
      editing &&
      document.querySelector('[data-unsaved="yes"]') &&
      !confirm("有尚未保存的组合，确定放弃吗？")
    )
      return;
    Editing(null);
    Compare(null);
    M("");
  }
  function canLeave() {
    if (!x) return true;
    const before = list.find((v) => v.id === x.id);
    const changed =
      tab === "资料"
        ? JSON.stringify(x.m) !== JSON.stringify(before?.m)
        : tab === "原文"
          ? proposal && proposal.raw !== x.raw
          : tab === "进化"
            ? feedback.trim() || proposal
            : tab === "更新" && x.dirty;
    return !changed || confirm("有未保存的内容，确定放弃修改吗？");
  }
  function closeDrawer() {
    if (!lock.current && canLeave()) X(null);
  }
  async function privacy(patch: any = {}) {
    if (lock.current) return;
    if (
      !Object.keys(patch).length &&
      !confirm(
        "清除 SkillBox 的本机统计缓存并暂停统计？原始会话文件不会被删除。",
      )
    )
      return;
    job("正在更新统计设置", async () => {
      const change = Object.keys(patch).length ? patch : { history: false };
      if (!(await pref(change))) return;
      localStorage.removeItem("events");
      E([]);
      Info({});
      Notes([]);
      await rpc("clear_usage");
      if (
        (change.history !== false && prefs.history !== false) ||
        change.history === true
      )
        await usage();
      msg(
        change.history === false
          ? "已清空使用记录缓存并暂停统计"
          : "已按新设置重新读取记录",
      );
    });
  }
  function model(summary = false) {
    if (!prefs.endpoint || !prefs.model) {
      msg("请先在设置里填写模型服务地址和模型名");
      return;
    }
    if (
      !confirm(
        "即将向 " +
          prefs.endpoint +
          " 发送当前 SKILL.md" +
          (summary ? "" : " 和反馈框里的内容") +
          "。请检查是否包含敏感信息。继续吗？",
      )
    )
      return;
    job("模型正在生成", async () => {
      let r = await rpc("ai", {
        summary,
        endpoint: prefs.endpoint,
        model: prefs.model,
        raw: x.raw,
        feedback: summary ? "" : feedback,
        key,
      });
      if (summary) change("desc", r);
      else Y({ raw: r, edit: true });
    });
  }
  function evolve() {
    let rules = [
      ...new Set(
        feedback
          .split(/\n/)
          .map((t) => t.trim().replace(/^[-*]\s*/, ""))
          .filter((t) => t && !x.raw.includes(t)),
      ),
    ];
    if (!rules.length) {
      msg("请填写尚未包含在原文中的具体要求");
      return;
    }
    const nl = x.raw.includes("\r\n") ? "\r\n" : "\n";
    const heading = "## 使用反馈与改进";
    const block = rules.map((t) => "- " + t).join(nl) + nl;
    let s = x.raw.includes(nl + heading + nl)
      ? x.raw.replace(nl + heading + nl, () => nl + heading + nl + block)
      : x.raw.trimEnd() + nl + nl + heading + nl + nl + block;
    Y({ raw: s, edit: true });
  }
  function saveRaw() {
    if (!proposal?.raw || proposal.raw === x.raw)
      return msg("没有可保存的变化");
    if (confirm("将备份当前技能并写入 SKILL.md。确认已检查全部修改？"))
      job("保存版本", () =>
        act(
          "save",
          { raw: proposal.raw, hash: x.hash, evolve: tab === "进化" },
          "已备份并保存",
        ),
      );
  }
  function checkOne() {
    job("下载并比较内容", async () => {
      const r = await rpc("check", { id: x.id });
      Reviewed(false);
      Y(r);
      await scan();
    });
  }
  const shortcuts = useMemo(() => {
    const c = bundles
      .map((b) => bundleEntry(b, list))
      .filter((x) => !x.missing.length)
      .slice(0, 2);
    const skills = list
      .filter((v) => routable(v) && (v.m.pin || v.m.star || v.count))
      .sort(frequent);
    return [...c, ...skills].slice(0, 4) as any[];
  }, [list, bundles]);
  const update = page === "更新中心",
    evolving = page === "Skill 进化",
    stat = page === "使用统计",
    settings = page === "设置",
    isList = view === "list" || update;
  const setTheme = (v: any) => pref({ theme: v });
  effect(() => {
    const mq = matchMedia("(prefers-color-scheme: dark)");
    const fn = () => theme(prefs);
    mq.addEventListener("change", fn);
    return () => mq.removeEventListener("change", fn);
  }, [prefs.theme, prefs.motion, prefs.palette, prefs.material]);
  effect(() => {
    if (proposal?.edit)
      document
        .querySelector(".form .diff")
        ?.scrollIntoView({ behavior: "smooth", block: "nearest" });
  }, [!!proposal]);
  const direct =
    !update && !evolving && page !== "重复检测" && prefs.clickToChat !== false;
  function compare(v: any, w: any) {
    job("正在核对两个目录", async () => {
      const result = await rpc("compare", { id: v.id, other: w.id });
      Compare({ ...result, left: v, right: w });
      M("对比两个目录");
    });
  }
  const selectedIndex = Math.min(cursor, Math.max(0, visible.length - 1));
  effect(() => {
    if (q.trim() && document.activeElement === search.current)
      document
        .getElementById("match-" + selectedIndex)
        ?.scrollIntoView({ block: "nearest" });
  }, [selectedIndex, q]);
  const action = (v: any) =>
    direct && routable(v)
      ? toChat(v)
      : open(v, update ? "更新" : evolving ? "进化" : "资料");
  const shared = (
    <>
      <div className="line">
        <h2>
          {page === "我的技能" && q.trim()
            ? "搜索结果"
            : page.replace(/^#/, "")}{" "}
          <em>{visible.length}</em>
        </h2>
        <div className="grow" />
        {!update && (
          <button
            className="btn"
            onClick={() => {
              go("更新中心");
              batch(false);
            }}
          >
            <RefreshCw />
            检查更新
          </button>
        )}
        {update ? (
          <>
            <button className="btn" onClick={() => batch(false)}>
              <RefreshCw />
              检查更新
            </button>
            <button className="primary" onClick={() => batch(true)}>
              <CloudDownload />
              一键更新
            </button>
          </>
        ) : (
          <button
            className="primary"
            onClick={() => {
              J("");
              M("添加技能");
            }}
          >
            <Plus />
            添加技能
          </button>
        )}
      </div>
      {update && (
        <div className="hint">
          <ShieldCheck />
          只自动应用来源已确认、本地未改动的低风险文件变更。脚本、依赖或异常提示须逐项核对。
          {report && <pre>{report}</pre>}
        </div>
      )}
      {evolving && (
        <div className="hint">
          <Dna />
          选择一项技能，从历史反馈整理改进规则。先看差异，再决定是否写入。
        </div>
      )}
      {page === "我的技能" && !q.trim() && (
        <div className="shortcuts">
          <div className="line">
            <h3>
              <Clock3 size={16} />
              常用入口
            </h3>
            <button className="link" onClick={() => go("技能组合")}>
              管理组合 <ChevronRight />
            </button>
          </div>
          <div className="shortcut-grid">
            {shortcuts.map((v, i) => (
              <button
                key={v.id}
                className={"shortcut " + (v.bundle ? "bundle-short" : "")}
                onClick={() =>
                  v.bundle
                    ? direct
                      ? toChat(v)
                      : editBundle(bundles.find((b) => b.id === v.bundle))
                    : action(v)
                }
                title={v.command || v.m.desc}
              >
                <Glyph
                  m={
                    v.bundle
                      ? { ...v.m, color: i % 2 ? 5 : 0, icon: i % 2 ? 12 : 13 }
                      : v.m
                  }
                />
                <div>
                  <b>{v.m.title}</b>
                  <small>
                    {v.bundle
                      ? v.members.length + " 项组合"
                      : v.count
                        ? v.count + " 次 · " + age(v.last)
                        : v.platform}
                  </small>
                </div>
                <ArrowUpRight />
              </button>
            ))}
            {!shortcuts.length && (
              <button className="shortcut" onClick={() => editBundle()}>
                <Plus />
                保存常用组合
              </button>
            )}
          </div>
        </div>
      )}
      {page === "我的技能" && q.trim() && (
        <div className="search-info">
          <Search size={15} />
          全部来源 · ↑ ↓ 选择 · Enter{" "}
          {direct && routable(visible[selectedIndex])
            ? "写入草稿"
            : "查看详情"}{" "}
          · Ctrl + Enter 复制 · Esc 清空
        </div>
      )}
      {(inventoryInfo.configWarning || inventoryInfo.skipped > 0) && (
        <div className="hint">
          <AlertCircle />
          {inventoryInfo.configWarning
            ? "无法读取 Codex 用户配置，请核对可用状态。"
            : ""}
          {inventoryInfo.skipped > 0
            ? "已跳过 " + inventoryInfo.skipped + " 个过大或无法读取的文件。"
            : ""}
        </div>
      )}
      {page === "重复检测" && (
        <div className="hint">
          <Files />
          按技能同名或 SKILL.md
          内容相同筛选。点击“对比”查看两个目录的文件差异，保留每份副本。
        </div>
      )}
      {page === "全部来源" && (
        <div className="hint">
          <Layers />
          系统与插件缓存仅供查看，缓存存在不代表已启用。插件按技能保留扫描到的最高版本。
        </div>
      )}
      <div className="controls">
        {!update && !evolving && page !== "重复检测" && (
          <div className={"chat-mode " + (direct ? "inserting" : "editing")}>
            <button
              aria-pressed={direct}
              title="点击技能时追加到 Codex 草稿，等待你自己发送"
              className={direct ? "chosen-mode" : ""}
              onClick={() => pref({ clickToChat: true })}
            >
              <MessageSquarePlus />
              点击插入
            </button>
            <button
              aria-pressed={!direct}
              title="点击技能时打开资料编辑器"
              className={!direct ? "chosen-mode" : ""}
              onClick={() => pref({ clickToChat: false })}
            >
              <SquarePen />
              点击编辑
            </button>
          </div>
        )}
        <select value={platform} onChange={(e) => F(e.target.value)}>
          {["全部平台", ...agents, "系统", "插件"].map((v) => (
            <option key={v}>{v}</option>
          ))}
        </select>
        <select value={filter} onChange={(e) => FilterBy(e.target.value)}>
          {[
            "全部状态",
            "可插入",
            "启用目录",
            "已停用",
            "已绑定",
            "可更新",
            "需注意",
          ].map((v) => (
            <option key={v}>{v}</option>
          ))}
        </select>
        <div className="grow" />
        {page !== "最近使用" && (
          <>
            <select
              title="排序依据"
              value={sort}
              onChange={(e) => {
                const v = e.target.value;
                S(v);
                localStorage.sort = v;
                A([sorts[4], sorts[6]].includes(v));
                localStorage.asc = Number([sorts[4], sorts[6]].includes(v));
              }}
            >
              {sorts.map((v) => (
                <option key={v}>{v}</option>
              ))}
            </select>
            <button
              className="plain"
              title="切换升降序"
              onClick={() => {
                A(!asc);
                localStorage.asc = Number(!asc);
              }}
            >
              {asc ? <ArrowUpNarrowWide /> : <ArrowDownWideNarrow />}
            </button>
          </>
        )}
        {!update && (
          <div className={"segment " + (isList ? "lines" : "tiles")}>
            {[LayoutGrid, List].map((I, i) => (
              <button
                key={i}
                title={i ? "列表" : "卡片"}
                className={isList === !!i ? "on" : ""}
                onClick={() => {
                  V(i ? "list" : "grid");
                  localStorage.view = i ? "list" : "grid";
                }}
              >
                <I />
              </button>
            ))}
          </div>
        )}
      </div>
      {sort === sorts[6] && <small>拖动卡片调整顺序，置顶项始终靠前。</small>}
      <section key={view} className={isList ? "list" : "cards"}>
        {visible.map((v, i) => (
          <article
            key={v.id}
            id={"match-" + i}
            data-match={!!q.trim() && i === selectedIndex}
            data-direct={direct && routable(v)}
            style={{ "--order": Math.min(i, 7) } as React.CSSProperties}
            tabIndex={0}
            onPointerDown={(e) => {
              if (sort === sorts[6] && e.button === 0) R(v.id);
            }}
            onPointerUp={() => {
              reorder(v.id);
              R("");
            }}
            onPointerCancel={() => R("")}
            onKeyDown={(e) => {
              if (
                e.key === "Enter" &&
                !e.nativeEvent.isComposing &&
                !e.repeat &&
                e.target === e.currentTarget
              ) {
                e.preventDefault();
                if (e.ctrlKey) copy(v);
                else action(v);
              }
            }}
            title={
              direct && routable(v) ? "插入当前 "+target.host+" 对话，不发送" : undefined
            }
            onClick={() => action(v)}
          >
            <div className="head">
              <Glyph m={v.m} />
              <div className="name">
                <b title={v.m.title}>{v.m.title}</b>
                <small title={v.name}>
                  {availablePrefix(v)}
                  {v.name}
                </small>
              </div>
              {v.m.pin && <Pin size={14} />}
              {direct && routable(v) && (
                <button
                  className="plain pencil"
                  title="编辑资料"
                  onClick={(e) => {
                    e.stopPropagation();
                    open(v);
                  }}
                >
                  <SquarePen />
                </button>
              )}
              <button
                className={"plain star " + (v.m.star ? "gold" : "")}
                onClick={(e) => fav(v, e)}
                title="收藏"
              >
                <Star fill={v.m.star ? "currentColor" : "none"} />
              </button>
            </div>
            {update ? (
              <div className="sourced">
                <b>
                  {v.source.locked
                    ? "版本已锁定"
                    : v.source.status ||
                      (v.source.url ? "待检查" : "未绑定来源")}
                </b>
                <small>{v.source.url || "点击绑定 GitHub 仓库"}</small>
              </div>
            ) : (
              <p title={v.m.desc}>{v.m.desc}</p>
            )}
            <div className="labels">
              <span>{v.platform}</span>
              {v.blocked ? (
                <span className="warn">配置禁用</span>
              ) : v.ambiguous ? (
                <span className="warn">同名冲突</span>
              ) : v.off ? (
                <span className="warn">已停用</span>
              ) : v.error ? (
                <span className="warn">格式异常</span>
              ) : v.ro ? (
                <span>只读</span>
              ) : !v.source.locked && v.source.status === "可更新" ? (
                <span className="accent">可更新</span>
              ) : (
                !isList && <span>{v.m.cat}</span>
              )}
              {!isList && v.m.tag && <span>{v.m.tag.split(/[,， ]/)[0]}</span>}
            </div>
            <footer>
              <Activity />
              {prefs.history === false ||
              v.platform === "Cursor" ||
              (v.platform === "Claude" && !prefs.claudeStats) ? (
                "未统计"
              ) : (
                <span
                  title={
                    "明确点名 " +
                    v.ev.filter((e: any) => e[2]).length +
                    " 次，其余为其他使用迹象。同名项共用计数。"
                  }
                >
                  <strong>{v.count}</strong> 次
                </span>
              )}
              <i />
              {sort === "文件大小"
                ? size(v.size)
                : sort === "安装时间"
                  ? fmt(v.created)
                  : sort === "更新时间"
                    ? fmt(v.modified)
                    : age(v.last)}
              <div className="grow" />
              {page === "重复检测" ? (
                <button
                  className="to-chat"
                  title="对比目录差异"
                  onClick={(e) => {
                    e.stopPropagation();
                    const w = list.find(
                      (z) =>
                        z.id !== v.id &&
                        (z.name.toLowerCase() === v.name.toLowerCase() ||
                          z.hash === v.hash),
                    );
                    if (w) compare(v, w);
                  }}
                >
                  <Files />
                  对比
                </button>
              ) : update || evolving ? (
                <ChevronRight />
              ) : (
                <>
                  <button
                    disabled={v.off || v.error || v.blocked}
                    className="plain"
                    title={"复制 " + instruction(v).trim()}
                    onClick={(e) => {
                      e.stopPropagation();
                      copy(v);
                    }}
                  >
                    <Copy />
                  </button>
                  {routable(v) && (
                    <button
                      className="to-chat"
                      title={"插入当前 "+target.host+" 对话"}
                      onClick={(e) => {
                        e.stopPropagation();
                        toChat(v);
                      }}
                    >
                      <MessageSquarePlus />
                      {!isList && "插入"}
                    </button>
                  )}
                </>
              )}
            </footer>
          </article>
        ))}
      </section>
      {!visible.length && (
        <div className="empty">
          <PackageOpen size={44} />
          <h3>
            {loading && !data.length
              ? "正在读取技能…"
              : q
                ? "没找到匹配的技能"
                : page === "我的收藏"
                  ? "点亮星标，收藏常用技能"
                  : "这里暂时没有技能"}
          </h3>
          <button className="btn" onClick={() => go("全部来源")}>
            浏览全部来源
          </button>
        </div>
      )}
    </>
  );
  return (
    <div className="shell">
      <aside inert={!!(x || modal)}>
        <div className="brand">
          <img src={logo} />
          SkillBox
        </div>
        {nav.map(([t, I], i) => (
          <React.Fragment key={t}>
            {i === 5 && <label>管理</label>}
            <button
              className={page === t ? "active" : ""}
              onClick={() => go(t)}
            >
              <I />
              {t}
              <span className="grow" />
              {[
                homeItems.length,
                list.filter((v) => v.m.star).length,
                null,
                list.length,
                bundles.length,
                null,
                bound.filter(
                  (v) => !v.source.locked && v.source.status === "可更新",
                ).length,
                null,
                dups.length,
              ][i] || ""}
            </button>
          </React.Fragment>
        ))}
        <label>分类</label>
        <section>
          {cats.map((c, i) => (
            <button
              key={c}
              className={page === "#" + c ? "active" : ""}
              onClick={() => go("#" + c)}
            >
              <i style={{ background: colors[i % 8] }} />
              {c}
            </button>
          ))}
        </section>
        <div className="grow" />
        <button
          className={"setting " + (settings ? "active" : "")}
          onClick={() => go("设置")}
        >
          <Settings />
          设置
          <span className="grow" />
          <small>v2.2</small>
        </button>
      </aside>
      <main inert={!!(x || modal)}>
        <header>
          <div className="search">
            <Search />
            <input
              ref={search}
              placeholder="搜索名称、拼音、标签或正文"
              aria-label="搜索技能"
              aria-activedescendant={
                q.trim() && visible.length
                  ? "match-" + selectedIndex
                  : undefined
              }
              onKeyDown={(e) => {
                if (
                  e.nativeEvent.isComposing ||
                  e.keyCode === 229 ||
                  !q.trim() ||
                  !visible.length ||
                  e.altKey
                )
                  return;
                if (e.key === "ArrowDown" || e.key === "ArrowUp") {
                  e.preventDefault();
                  Cursor(
                    Math.max(
                      0,
                      Math.min(
                        visible.length - 1,
                        selectedIndex + (e.key === "ArrowDown" ? 1 : -1),
                      ),
                    ),
                  );
                }
                if (e.key === "Enter") {
                  e.preventDefault();
                  if (e.repeat) return;
                  const item = visible[selectedIndex];
                  if (e.ctrlKey) {
                    if (!item.off && !item.blocked && !item.error) copy(item);
                    else msg("这项技能当前不可用");
                  } else action(item);
                }
              }}
              value={q}
              onChange={(e) => {
                Cursor(0);
                Last(null);
                if (settings || stat || page === "技能组合"||page==="动态壁纸") {
                  N("全部来源");
                  F("全部平台");
                  FilterBy("全部状态");
                }
                Q(e.target.value);
              }}
            />
            {q ? (
              <button className="plain" onClick={() => Q("")}>
                <XIcon />
              </button>
            ) : (
              <kbd>Ctrl K</kbd>
            )}
          </div>
          <div className="grow" />
          <TargetPicker target={target} />
          <button
            className="launcher"
            title="打开快捷面板"
            onClick={() =>
              rpc("launcher", {
                stamp: target.manual,
                rev: target.result.rev,
              }).catch(msg)
            }
          >
            <Keyboard />
            <span>快捷调用</span>
            {hot && <kbd>Alt S</kbd>}
          </button>
          <button
            className="plain theme-key"
            title="切换浅色或深色模式"
            onClick={() =>
              setTheme(
                document.documentElement.dataset.theme === "dark"
                  ? "light"
                  : "dark",
              )
            }
          >
            <Sun className="show-light" />
            <Moon className="show-dark" />
          </button>
          <button
            title="重新扫描技能和使用记录"
            className="plain"
            onClick={() =>
              job("正在刷新", async () => {
                await scan();
                await usage();
                msg("已刷新");
              })
            }
          >
            <RotateCw className={loading ? "spin" : ""} />
          </button>
        </header>
        <div
          className={"content " + (sort === sorts[6] ? "custom" : "")}
          key={page}
        >
          {page==="动态壁纸"?<Studio notify={msg}/>:page === "技能组合" ? (
            <Bundles
              bundles={bundles}
              items={list}
              events={events}
              Glyph={Glyph}
              edit={editBundle}
              remove={removeBundle}
              insert={toChat}
              copy={(command) =>
                rpc("copy", { value: command })
                  .then(() => msg("已复制组合"))
                  .catch(msg)
              }
            />
          ) : stat ? (
            <Stats
              items={list}
              events={events}
              info={info}
              prefs={prefs}
              open={open}
              go={go}
              Glyph={Glyph}
            />
          ) : settings ? (
            <>
              <h2>设置</h2><Startup notify={msg}/>
              <div className="box">
                <h3>外观与快捷操作</h3>
                <div className="material-options">
                  <button
                    className="glass-sample"
                    aria-pressed={prefs.material !== "solid"}
                    onClick={() => pref({ material: "glass" })}
                  >
                    <span className="sample-lens">
                      <Waves />
                    </span>
                    液态玻璃{prefs.material !== "solid" && <Check />}
                  </button>
                  <button
                    className="glass-sample opaque"
                    aria-pressed={prefs.material === "solid"}
                    onClick={() => pref({ material: "solid" })}
                  >
                    <span className="sample-lens">
                      <Layers />
                    </span>
                    简洁实色{prefs.material === "solid" && <Check />}
                  </button>
                </div>
                {prefs.material !== "solid" && (
                  <div className="line">
                    <span>玻璃色调</span>
                    <div className="palette-set">
                      {[
                        ["iris", "鸢尾蓝"],
                        ["lagoon", "浅海青"],
                        ["sunset", "暮光粉"],
                      ].map(([code, label]) => (
                        <button
                          key={code}
                          data-swatch={code}
                          aria-pressed={(prefs.palette || "iris") === code}
                          onClick={() => pref({ palette: code })}
                        >
                          <i />
                          {label}
                        </button>
                      ))}
                    </div>
                  </div>
                )}
                <label>
                  <input
                    type="checkbox"
                    checked={prefs.motion === false}
                    onChange={(e) => pref({ motion: !e.target.checked })}
                  />
                  减少动态效果
                  <small>
                    　关闭流光、悬停浮动和切页动画。遵循系统减少动态效果设置。
                  </small>
                </label>
                <div className="line">
                  外观
                  <div className="grow" />
                  <select
                    value={prefs.theme || "auto"}
                    onChange={(e) => setTheme(e.target.value)}
                  >
                    <option value="auto">跟随系统</option>
                    <option value="light">浅色</option>
                    <option value="dark">深色</option>
                  </select>
                </div>
                <div className="line call-settings">
                  <h3>对话与快捷调用</h3>
                  <button className="btn" onClick={() => M("快捷调用")}>
                    <Keyboard />
                    使用说明
                  </button>
                </div>
                <label>
                  <input
                    type="checkbox"
                    checked={prefs.mention !== false}
                    onChange={(e) => pref({ mention: e.target.checked })}
                  />
                  优先选中 Codex 原生技能
                </label>
                <p>
                  单项技能出现唯一匹配的候选时，用 Tab 选中。关闭后仅键入
                  $指令。组合始终使用文字指令，不自动发送。
                </p>
                <label>
                  <input
                    type="checkbox"
                    checked={prefs.hot !== false}
                    onChange={(e) => pref({ hot: e.target.checked })}
                  />
                  启用全局快捷键 Alt + S　
                  {prefs.hot !== false && !hot ? "注册失败，可能已被占用" : ""}
                </label>
                <label>
                  <input
                    type="checkbox"
                    checked={prefs.tray !== false}
                    onChange={(e) => pref({ tray: e.target.checked })}
                  />
                  关闭窗口时保留在系统托盘
                </label>
              </div>
              <div className="box">
                <h3>使用记录与隐私</h3>
                <label>
                  <input
                    type="checkbox"
                    checked={prefs.history !== false}
                    onChange={(e) => privacy({ history: e.target.checked })}
                  />
                  读取本机 Codex 日志，用于统计和组合建议
                </label>
                <label>
                  <input
                    type="checkbox"
                    disabled={prefs.history === false}
                    checked={prefs.history !== false && !!prefs.claudeStats}
                    onChange={(e) => privacy({ claudeStats: e.target.checked })}
                  />
                  同时统计 Claude Code 本地项目日志
                </label>
                <p>
                  只缓存名称、时间、证据类型和会话与轮次标识的摘要。关闭统计会清空这一缓存，原始会话文件不受影响。
                </p>
                <button className="btn" onClick={() => privacy()}>
                  清空缓存并暂停统计
                </button>
              </div>
              <div className="box">
                <h3>自动更新</h3>
                <label>
                  <input
                    type="checkbox"
                    checked={!!prefs.start}
                    onChange={(e) => pref({ start: e.target.checked })}
                  />
                  启动时检查更新
                </label>
                <div className="line">
                  运行期间定时检查
                  <div className="grow" />
                  <select
                    value={prefs.hours || 0}
                    onChange={(e) => pref({ hours: +e.target.value })}
                  >
                    {[0, 1, 6, 12, 24].map((n) => (
                      <option value={n} key={n}>
                        {n ? "每 " + n + " 小时" : "关闭"}
                      </option>
                    ))}
                  </select>
                </div>
                <label>
                  <input
                    type="checkbox"
                    checked={!!prefs.auto}
                    onChange={(e) => pref({ auto: e.target.checked })}
                  />
                  在启动或定时检查时自动安装可更新项目
                </label>
                <small>
                  只为信任的仓库开启。锁定版本、来源不明或有本地改动时会跳过。
                </small>
              </div>
              <div className="box">
                <h3>模型服务 · 可选</h3>
                <p>
                  支持 OpenAI 兼容的 Chat Completions
                  接口。密钥只保留在本次运行的内存中。仅在手动请求并确认后发送内容。
                </p>
                <label>
                  服务地址
                  <input
                    placeholder="https://…/v1"
                    value={prefs.endpoint || ""}
                    onChange={(e) => P({ ...prefs, endpoint: e.target.value })}
                  />
                </label>
                <label>
                  模型名称
                  <input
                    value={prefs.model || ""}
                    onChange={(e) => P({ ...prefs, model: e.target.value })}
                  />
                </label>
                <label>
                  API 密钥
                  <input
                    type="password"
                    autoComplete="off"
                    value={key}
                    onChange={(e) => K(e.target.value)}
                  />
                </label>
                <button
                  className="btn"
                  onClick={() =>
                    pref({}).then((ok) => ok && msg("已保存服务地址和模型名"))
                  }
                >
                  保存设置
                </button>
              </div>
              <div className="box">
                <h3>备份与迁移</h3>
                <p>
                  导出个人技能目录、显示资料、组合提示和排序。包含目录中的脚本及配置，请妥善保管。恢复时跳过同名技能，不迁移更新绑定、模型密钥与历史快照。
                </p>
                <div className="row">
                  <button
                    className="btn"
                    onClick={() =>
                      job("导出中", async () => {
                        let n = await rpc("export");
                        if (n !== null) msg("已导出 " + n + " 个技能");
                      })
                    }
                  >
                    <Archive />
                    导出 ZIP
                  </button>
                  <button className="btn" onClick={() => install("restore")}>
                    <Upload />
                    恢复备份
                  </button>
                  <button className="btn" onClick={() => rpc("open")}>
                    <FolderOpen />
                    数据目录
                  </button>
                </div>
              </div>
              <button className="btn" onClick={() => rpc("quit")}>
                退出 SkillBox
              </button>
            </>
          ) : (
            shared
          )}
        </div>
      </main>
      {x && (
        <div
          className="shade"
          inert={!!modal}
          onMouseDown={(e) => {
            if (e.target === e.currentTarget && !busy) closeDrawer();
          }}
        >
          <div className={"drawer " + (proposal ? "wide" : "")}>
            <div className="line">
              <Glyph m={x.m} />
              <div className="name">
                <b>{x.m.title}</b>
                <small>
                  {x.platform}　/　{x.name}
                </small>
              </div>
              <button
                className="plain"
                title="打开所在目录"
                onClick={() => rpc("open", { id: x.id }).catch(msg)}
              >
                <FolderOpen />
              </button>
              <button className="plain" onClick={closeDrawer}>
                <XIcon />
              </button>
            </div>
            <div className="tabs">
              {(x.ro
                ? ["资料", "原文"]
                : ["资料", "原文", "进化", "更新", "版本"]
              ).map((t) => (
                <button
                  key={t}
                  className={t === tab ? "current" : ""}
                  onClick={() => {
                    if (t !== tab && canLeave())
                      open(list.find((v) => v.id === x.id) || x, t);
                  }}
                >
                  {t}
                </button>
              ))}
            </div>
            <section className="form" key={tab}>
              {(x.error ||
                x.ambiguous ||
                x.blocked ||
                x.warnings?.length > 0) && (
                <div className="hint">
                  <AlertCircle />
                  <div>
                    {x.blocked && "Codex 用户配置中已停用。"}
                    {x.ambiguous && "当前有多个同名来源，已暂停自动插入。"}
                    {x.warnings?.join("。")}
                  </div>
                </div>
              )}
              {tab === "资料" ? (
                <>
                  <div className="row">
                    <label>
                      显示名称
                      <input
                        value={x.m.title}
                        onChange={(e) => change("title", e.target.value)}
                      />
                    </label>
                    <label>
                      分类
                      <input
                        list="cats"
                        placeholder="输入新分类"
                        value={x.m.cat}
                        onChange={(e) => change("cat", e.target.value)}
                      />
                      <datalist id="cats">
                        {cats.map((c) => (
                          <option key={c}>{c}</option>
                        ))}
                      </datalist>
                    </label>
                  </div>
                  <label>
                    <div className="line">
                      个人简介
                      <button className="text" onClick={() => model(true)}>
                        <Sparkles />
                        AI 生成
                      </button>
                    </div>
                    <textarea
                      rows={3}
                      value={x.m.desc}
                      onChange={(e) => change("desc", e.target.value)}
                    />
                  </label>
                  <label>图标与颜色</label>
                  <div className="icongrid">
                    {icons.map((I, i) => (
                      <button
                        key={i}
                        className={x.m.icon === i ? "selected" : ""}
                        onClick={() => change("icon", i)}
                      >
                        <I />
                      </button>
                    ))}
                  </div>
                  <div className="colors">
                    {colors.map((c, i) => (
                      <button
                        key={c}
                        style={{ background: c }}
                        onClick={() => change("color", i)}
                      >
                        {x.m.color === i && <Check />}
                      </button>
                    ))}
                  </div>
                  <label>
                    标签
                    <input
                      value={x.m.tag}
                      onChange={(e) => change("tag", e.target.value)}
                      placeholder="多个标签用空格或逗号分隔"
                    />
                  </label>
                  <label>
                    调用示例
                    <textarea
                      rows={2}
                      value={x.m.example}
                      onChange={(e) => change("example", e.target.value)}
                    />
                  </label>
                  <label>
                    个人备注
                    <textarea
                      value={x.m.note}
                      onChange={(e) => change("note", e.target.value)}
                    />
                  </label>
                  <div className="row">
                    <label>
                      <input
                        type="checkbox"
                        checked={!!x.m.pin}
                        onChange={(e) => change("pin", e.target.checked)}
                      />
                      置顶
                    </label>
                    <label>
                      <input
                        type="checkbox"
                        checked={!!x.m.star}
                        onChange={(e) => change("star", e.target.checked)}
                      />
                      收藏
                    </label>
                  </div>
                  <small className="path">
                    {x.path}
                    <br />
                    {size(x.size)}　创建于 {fmt(x.created)}　修改于{" "}
                    {fmt(x.modified)}
                  </small>
                </>
              ) : tab === "原文" ? (
                <>
                  <small>
                    {x.ro ? "只读预览" : "将编辑实际指令，保存前自动备份。"}
                  </small>
                  <textarea
                    className="raw"
                    readOnly={x.ro}
                    value={proposal?.raw ?? x.raw}
                    onChange={(e) => Y({ raw: e.target.value })}
                  />
                  {proposal && <Diff old={x.raw} next={proposal.raw} />}
                </>
              ) : tab === "进化" ? (
                <>
                  <h3>从反馈提炼使用规则</h3>
                  <p>
                    从相关会话中选取后续消息，删去临时信息，只保留以后也要遵循的具体要求。关联结果可能包含无关内容。
                  </p>
                  <button
                    className="btn"
                    onClick={() =>
                      job("本机筛选中", async () => {
                        if (
                          prefs.history === false ||
                          x.platform === "Cursor" ||
                          (x.platform === "Claude" && !prefs.claudeStats)
                        )
                          return msg("当前平台未开启历史统计，可手动输入反馈");
                        let u = await rpc("usage", {
                          target: x.name.toLowerCase(),
                          platform: x.platform,
                        });
                        Notes(u.notes);
                        if (!u.notes.length)
                          msg("未找到后续反馈，可以手动输入");
                      })
                    }
                  >
                    <History />
                    查找本机历史反馈
                  </button>
                  {notes.map(([t, n], i) => (
                    <button
                      className="note"
                      key={i}
                      onClick={() => {
                        W((feedback + "\n" + n).trim());
                        Y(null);
                      }}
                    >
                      <small>{fmt(+new Date(t))}　＋ 选入</small>
                      {n}
                    </button>
                  ))}
                  <label>
                    反馈与改进要求
                    <textarea
                      rows={5}
                      value={feedback}
                      onChange={(e) => {
                        W(e.target.value);
                        Y(null);
                      }}
                      placeholder="例如，每次导出报告前先核对图表编号和正文引用。每条要求写一行。"
                    />
                  </label>
                  {suggest(feedback).length > 0 && (
                    <div className="rules">
                      <small>可选改进建议 · 点选加入反馈框</small>
                      {suggest(feedback).map((t) => (
                        <button
                          key={t}
                          className="note"
                          onClick={() => {
                            W(feedback.trim() + "\n" + t);
                            Y(null);
                          }}
                        >
                          ＋ {t}
                        </button>
                      ))}
                    </div>
                  )}
                  <div className="row">
                    <button className="btn" onClick={evolve}>
                      <Dna />
                      离线追加规则
                    </button>
                    <button
                      className="btn"
                      disabled={!feedback.trim()}
                      onClick={() => model()}
                    >
                      <Sparkles />
                      模型优化全文
                    </button>
                  </div>
                  {proposal && (
                    <>
                      <label>
                        建议稿 · 可继续编辑
                        <textarea
                          className="raw short"
                          value={proposal.raw}
                          onChange={(e) => Y({ raw: e.target.value })}
                        />
                      </label>
                      <h3>修改预览</h3>
                      <Diff old={x.raw} next={proposal.raw} />
                    </>
                  )}
                </>
              ) : tab === "更新" ? (
                <>
                  <label>
                    GitHub 或 skills.sh 来源
                    <input
                      value={x.source.url || ""}
                      placeholder="https://github.com/作者/仓库/tree/main/技能目录"
                      onChange={(e) => {
                        X({
                          ...x,
                          source: {
                            url: e.target.value,
                            locked: x.source.locked,
                          },
                          dirty: true,
                        });
                        Y(null);
                      }}
                    />
                  </label>
                  <small>
                    支持公开仓库、tree 子目录和 skills.sh
                    技能链接。清空并保存即可解除绑定。请核对作者和目录，避免同名误配。
                  </small>
                  <label>
                    <input
                      type="checkbox"
                      checked={!!x.source.locked}
                      onChange={(e) => {
                        X({
                          ...x,
                          source: { ...x.source, locked: e.target.checked },
                          dirty: true,
                        });
                        Y(null);
                      }}
                    />
                    锁定版本
                  </label>
                  <div className="row">
                    <button
                      className="btn"
                      onClick={() =>
                        job("保存绑定", async () => {
                          let source = await rpc("bind", {
                            id: x.id,
                            url: x.source.url || "",
                            locked: !!x.source.locked,
                          });
                          await scan();
                          X({ ...x, source, dirty: false });
                          msg("绑定设置已保存");
                        })
                      }
                    >
                      保存绑定
                    </button>
                    <button
                      className="btn"
                      disabled={x.dirty || !x.source.url || x.source.locked}
                      onClick={checkOne}
                    >
                      检查差异
                    </button>
                  </div>
                  {proposal && (
                    <>
                      <h3>{proposal.status}</h3>
                      <Changes value={proposal} raw={x.raw} />
                      {proposal.review && !proposal.blocked && (
                        <label className="confirm-read">
                          <input
                            type="checkbox"
                            checked={reviewed}
                            onChange={(e) => Reviewed(e.target.checked)}
                          />
                          我已检查脚本、依赖等文件变化并信任其来源
                        </label>
                      )}
                    </>
                  )}
                </>
              ) : (
                <>
                  <p>
                    编辑、进化和更新前会保存完整快照。恢复时会再次备份当前版本。
                  </p>
                  <button
                    className="btn"
                    onClick={() =>
                      job("正在快照", async () => {
                        await rpc("backup", { id: x.id });
                        Versions(await rpc("versions", { id: x.id }));
                        msg("快照已创建");
                      })
                    }
                  >
                    <Archive />
                    创建快照
                  </button>
                  {versions.map((v) => (
                    <button
                      key={v}
                      className="rank"
                      onClick={() =>
                        job("读取快照", async () =>
                          Y({
                            version: v,
                            ...(await rpc("old", { id: x.id, version: v })),
                          }),
                        )
                      }
                    >
                      <History />
                      {new Date(+v.split("-")[0]).toLocaleString()}　
                      {v.split("-")[1]}
                      <div className="grow" />
                      <ChevronRight />
                    </button>
                  ))}
                  {proposal && (
                    <>
                      <h3>
                        即将恢复 ·{" "}
                        {new Date(
                          +proposal.version.split("-")[0],
                        ).toLocaleString()}
                      </h3>
                      <Changes value={proposal} raw={x.raw} restore />
                    </>
                  )}
                </>
              )}
            </section>
            <footer className="line">
              {tab === "资料" ? (
                <>
                  {!x.ro && (
                    <button
                      className="btn"
                      onClick={() => {
                        if (
                          confirm(
                            "将把技能移动到" +
                              (x.off
                                ? "启用目录"
                                : "同级 skillbox-disabled 目录") +
                              "。部分应用需要重新启动。确认继续？",
                          )
                        )
                          job("正在切换", () => act("toggle"));
                      }}
                    >
                      {x.off ? "启用" : "停用"}
                    </button>
                  )}
                  <div className="grow" />
                  <button
                    className="btn"
                    disabled={x.off || x.blocked || x.error}
                    onClick={() => copy(x)}
                  >
                    <Copy />
                    复制指令
                  </button>
                  {routable(x) && (
                    <button
                      className="btn"
                      title={"插入当前 "+target.host+" 对话"}
                      onClick={() => toChat(x)}
                    >
                      <MessageSquarePlus />
                      插入
                    </button>
                  )}
                  <button
                    className="primary"
                    disabled={!x.m.title.trim()}
                    onClick={() =>
                      job("保存中", () =>
                        meta(x, { ...x.m, cat: x.m.cat.trim() || "未分类" }),
                      )
                    }
                  >
                    保存资料
                  </button>
                </>
              ) : (
                <>
                  <button className="btn" onClick={closeDrawer}>
                    关闭
                  </button>
                  <span className="grow" />
                  {proposal &&
                    tab === "更新" &&
                    proposal.changes.length > 0 && (
                      <button
                        disabled={
                          proposal.blocked || (proposal.review && !reviewed)
                        }
                        className="primary"
                        onClick={() => {
                          if (
                            confirm(
                              "已核实来源和文件清单，备份并替换整个技能目录？",
                            )
                          )
                            job("更新中", () =>
                              act(
                                "apply",
                                {
                                  reviewed,
                                  local: proposal.local,
                                  remote: proposal.remote,
                                },
                                "更新完成",
                              ),
                            );
                        }}
                      >
                        确认替换
                      </button>
                    )}
                  {proposal && tab === "版本" && (
                    <button
                      className="primary"
                      onClick={() => {
                        if (
                          confirm(
                            proposal.docOnly
                              ? "此目录由 Git 管理，仅回退 SKILL.md？"
                              : "确认恢复此版本的整个目录？",
                          )
                        )
                          job("恢复中", () =>
                            act(
                              "restore",
                              {
                                version: proposal.version,
                                hash: x.hash,
                                local: proposal.local,
                                remote: proposal.remote,
                              },
                              "已恢复",
                            ),
                          );
                      }}
                    >
                      回退到此版本
                    </button>
                  )}
                  {!x.ro && ["原文", "进化"].includes(tab) && (
                    <button
                      className="primary"
                      disabled={!proposal}
                      onClick={saveRaw}
                    >
                      <Save />
                      确认并写入
                    </button>
                  )}
                </>
              )}
            </footer>
          </div>
        </div>
      )}
      {modal && (
        <div className="shade middle">
          <div
            role="dialog"
            aria-label={modal}
            key={modal}
            className={
              "dialog " + (editing || review || comparison ? "expanded" : "")
            }
          >
            <div className="line">
              <h3>{modal}</h3>
              <button className="plain" onClick={closeModal}>
                <XIcon />
              </button>
            </div>
            {comparison ? (
              <>
                <p>基准目录　{comparison.left.id}</p>
                <label>
                  对比对象
                  <select
                    value={comparison.right.id}
                    onChange={(e) =>
                      compare(
                        comparison.left,
                        list.find((v) => v.id === e.target.value),
                      )
                    }
                  >
                    {list
                      .filter(
                        (v) =>
                          v.id !== comparison.left.id &&
                          (v.name.toLowerCase() ===
                            comparison.left.name.toLowerCase() ||
                            v.hash === comparison.left.hash),
                      )
                      .map((v) => (
                        <option value={v.id} key={v.id}>
                          {v.id}
                        </option>
                      ))}
                  </select>
                </label>
                {comparison.same ? (
                  <div className="hint">
                    <CircleCheck />
                    两个目录的相对文件名与文件内容全部相同。
                  </div>
                ) : (
                  <Changes
                    key={comparison.right.id}
                    raw={comparison.oldRaw}
                    value={comparison}
                    restore
                  />
                )}
                <div className="line">
                  <button
                    className="btn"
                    onClick={() =>
                      rpc("open", { id: comparison.left.id }).catch(msg)
                    }
                  >
                    打开基准目录
                  </button>
                  <button
                    className="btn"
                    onClick={() =>
                      rpc("open", { id: comparison.right.id }).catch(msg)
                    }
                  >
                    打开对比目录
                  </button>
                </div>
              </>
            ) : editing ? (
              <EditBundle
                initial={editing}
                items={list}
                cancel={closeModal}
                save={saveBundle}
                Glyph={Glyph}
              />
            ) : modal === "安装预览" && review ? (
              <InstallReview
                data={review}
                cancel={closeModal}
                commit={commitInstall}
                load={(index, file) =>
                  rpc("preview_file", { serial: review.serial, index, file })
                }
              />
            ) : modal === "添加技能" ? (
              <>
                <label>
                  安装到
                  <select value={dest} onChange={(e) => G(e.target.value)}>
                    {agents.map((a) => (
                      <option key={a}>{a}</option>
                    ))}
                  </select>
                </label>
                <label>
                  从 GitHub 或 skills.sh 安装
                  <input
                    placeholder="https://github.com/作者/仓库/tree/main/目录"
                    value={url}
                    onChange={(e) => U(e.target.value)}
                  />
                </label>
                <button
                  className="primary"
                  disabled={!url}
                  onClick={() => install("github")}
                >
                  <CloudDownload />
                  预览仓库内容
                </button>
                <hr />
                <p>
                  支持多个技能，可将父目录或 ZIP
                  文件拖入窗口。先预览，勾选后才安装。
                </p>
                {drop && (
                  <button className="btn" onClick={() => install("drop")}>
                    导入 {drop.split("\\").pop()}
                  </button>
                )}
                <div className="row">
                  <button className="btn" onClick={() => install("folder")}>
                    <FolderPlus />
                    选择文件夹
                  </button>
                  <button className="btn" onClick={() => install("zip")}>
                    <Archive />
                    选择 ZIP
                  </button>
                </div>
              </>
            ) : ["恢复结果", "安装结果"].includes(modal) ? (
              <pre>{report}</pre>
            ) : (
              <>
                <p>
                  在聊天窗口按 Alt + S，搜索后点击技能或按
                  Enter。快捷面板会锁定该窗口。也可以直接切到技能库点卡片，顶部显示跟随的对话。
                </p>
                <p>
                  点快捷面板右上角的图钉后，面板常驻在一旁，切回 Codex
                  再选不同对话，面板会重新跟随。拖动左上角可以调整位置，按 Esc
                  收起。
                </p>
                <p>
                  保留原稿，在末尾键入指令。只有单项技能出现唯一匹配的候选时，才会尝试用
                  Tab 选中原生技能。由你补充任务并发送。
                </p>
                <p>
                  多个窗口时可以点击顶部的对话名称改选一次。没有可用对话时，可点复制或在快捷面板按
                  Ctrl + Enter。从其他应用唤起时仅复制，不会向该应用键入。
                </p>
              </>
            )}
          </div>
        </div>
      )}
      {toast && (
        <div className="toast" onClick={() => Z("")}>
          {toast}
        </div>
      )}
      {lastRoute && !toast && (
        <div className={"route-result " + lastRoute.status} role="status">
          {lastRoute.status === "fallback" ||
          lastRoute.status === "attempted" ? (
            <AlertCircle size={16} />
          ) : (
            <CircleCheck size={16} />
          )}
          <span title={outcome(lastRoute)}>{outcome(lastRoute)}</span>
          {lastRoute.status === "fallback" && lastRoute.command && (
            <button
              className="rescue"
              onClick={() =>
                rpc("copy", { value: lastRoute.command, insert: false })
                  .then(() => msg("已复制指令"))
                  .catch(msg)
              }
            >
              <Copy />
              复制指令
            </button>
          )}
          <button className="plain" title="关闭提示" onClick={() => Last(null)}>
            <XIcon />
          </button>
        </div>
      )}
      {busy.startsWith("正在核对对话") ? (
        <div className="route-result progress" role="status">
          <LoaderCircle className="spin" size={16} />
          {busy}
        </div>
      ) : (
        busy && (
          <div className="working">
            <div>
              <LoaderCircle className="spin" />
              {busy}
            </div>
          </div>
        )
      )}
    </div>
  );
}
function XIcon() {
  return <X />;
}
createRoot(document.getElementById("root")!).render(
  win.label==="wall"?<Decoration/>:<>
    {!quick&&<><Atmosphere /><Wall/></>}
    {quick ? <Quick /> : <App />}
  </>,
);
