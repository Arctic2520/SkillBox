import React, { useState, useMemo } from "react";
import {
  ArrowUp,
  ArrowDown,
  Check,
  Copy,
  Trash2,
  Plus,
  SquarePen,
  X,
  ChevronRight,
  MessageSquarePlus,
  AlertCircle,
  Layers,
  Sparkles,
  CheckCheck,
  FileText,
} from "lucide-react";
import {
  bundleEntry,
  paired,
  routable,
  match,
  rank,
  frequent,
  filterEvents,
  eventKey,
  type Bundle,
  type Evidence,
} from "./library";

type Tile = React.ComponentType<{ m: any }>;
type BundlesProps = {
  items: any[];
  events: Evidence[];
  bundles: Bundle[];
  Glyph: Tile;
  edit: (b?: Bundle) => void;
  remove: (b: Bundle) => void;
  copy: (cmd: string) => void;
  insert: (entry: any) => void;
};
export function Bundles({
  items,
  events,
  bundles,
  Glyph,
  edit,
  remove,
  copy,
  insert,
}: BundlesProps) {
  const [q, Q] = useState("");
  const pairs = useMemo(
    () =>
      paired(items, events)
        .filter(
          (p) => !bundles.some((b) => p.ids.every((id) => b.ids.includes(id))),
        )
        .slice(0, 4),
    [items, events, bundles],
  );
  const entries = bundles
    .map((b) => ({ b, x: bundleEntry(b, items) }))
    .filter(({ x }) => match(x, q));
  return (
    <>
      <div className="line">
        <h2>
          技能组合 <em>{bundles.length}</em>
        </h2>
        <button className="primary" onClick={() => edit()}>
          <Plus />
          新建组合
        </button>
      </div>
      <p className="muted">
        将常用技能和一句任务提示一起放入草稿。顺序可调整，最后由你发送。
      </p>
      {bundles.length > 4 && (
        <input
          className="bundle-search"
          aria-label="搜索已存组合"
          placeholder="按组合、技能或提示查找"
          value={q}
          onChange={(e) => Q(e.target.value)}
        />
      )}
      {bundles.length === 0 ? (
        <div className="box first-combo">
          <span>
            <Layers size={29} />
          </span>
          <div>
            <h3>把重复输入的指令存下来</h3>
            <p>
              例如先整理材料，再复核版式。选好技能，写下每次都要交代的要求。
            </p>
            <button className="btn" onClick={() => edit()}>
              <Plus />
              创建第一个组合
            </button>
          </div>
        </div>
      ) : (
        <div className="bundle-grid">
          {entries.map(({ b, x }) => (
            <div className="box combo-card" key={b.id}>
              <div className="line">
                <h3>{b.title}</h3>
                <span className="grow" />
                <button
                  title="编辑组合"
                  className="plain"
                  onClick={() => edit(b)}
                >
                  <SquarePen />
                </button>
                <button
                  title="删除组合"
                  className="plain"
                  onClick={() => remove(b)}
                >
                  <Trash2 />
                </button>
              </div>
              <div className="pills">
                {x.members.map((s, i) => (
                  <span key={b.ids[i]} className={routable(s) ? "" : "broken"}>
                    {s ? <Glyph m={s.m} /> : <AlertCircle size={14} />}
                    {s?.m.title || b.ids[i]}
                  </span>
                ))}
              </div>
              {x.missing.length ? (
                <p className="danger">
                  有 {x.missing.length} 项已移除、停用或同名，请先编辑。
                </p>
              ) : (
                <p className="cmd-line">{x.command}</p>
              )}
              <div className="row">
                <button
                  className="btn"
                  disabled={!!x.missing.length}
                  onClick={() => copy(x.command)}
                >
                  <Copy />
                  复制
                </button>
                <button
                  className="primary"
                  disabled={!!x.missing.length}
                  onClick={() => insert(x)}
                >
                  <MessageSquarePlus />
                  插入当前对话
                </button>
              </div>
            </div>
          ))}
          {!entries.length && <p>没有找到组合</p>}
        </div>
      )}
      <div className="box">
        <div className="row">
          <Sparkles size={18} />
          <h3>经常一起使用</h3>
        </div>
        <p>
          只推荐在至少两轮对话中一起出现的技能。同轮按名称去重，排除只有读取请求的记录和一次涉及超过
          8 项的批量读取。
        </p>
        {pairs.length ? (
          pairs.map((r) => {
            const pair = r.ids.map((id) => items.find((v) => v.id === id));
            return (
              <button
                className="rank pair"
                key={r.ids.join()}
                onClick={() =>
                  edit({
                    title: pair
                      .map((s) => s.m.title)
                      .join(" + ")
                      .slice(0, 60),
                    ids: r.ids,
                    id: crypto.randomUUID(),
                    task: "",
                  })
                }
              >
                <Glyph m={pair[0].m} />
                <b>{pair[0].m.title}</b>
                <Plus />
                <Glyph m={pair[1].m} />
                <b>{pair[1].m.title}</b>
                <div className="grow" />
                <small>同轮 {r.count} 次</small>
                <span>存为组合</span>
                <ChevronRight />
              </button>
            );
          })
        ) : (
          <small>还没有新的搭配建议。你可以随时手动创建组合。</small>
        )}
      </div>
    </>
  );
}
export function EditBundle({
  initial,
  items,
  Glyph,
  cancel,
  save,
}: {
  initial: Bundle;
  items: any[];
  Glyph: Tile;
  cancel: () => void;
  save: (b: Bundle) => void;
}) {
  const [b, B] = useState(initial);
  const [q, Q] = useState("");
  const x = bundleEntry(b, items),
    options = items
      .filter((v) => routable(v) && !v.command?.startsWith("/") && !b.ids.includes(v.id) && match(v, q))
      .sort((a, b) => rank(b, q) - rank(a, q) || frequent(a, b));
  const move = (i: number, n: number) => {
    const ids = b.ids.slice();
    ids.splice(i + n, 0, ...ids.splice(i, 1));
    B({ ...b, ids });
  };
  return (
    <>
      <label>
        组合名称
        <input
          autoFocus
          maxLength={60}
          placeholder="例如，周报整理与复核"
          value={b.title}
          onChange={(e) => B({ ...b, title: e.target.value })}
        />
      </label>
      <div
        className="combo-edit"
        data-unsaved={
          JSON.stringify(b) === JSON.stringify(initial) ? "no" : "yes"
        }
      >
        <section>
          <h4>添加技能</h4>
          <input
            aria-label="查找可用技能"
            placeholder="名称、拼音或标签"
            value={q}
            onChange={(e) => Q(e.target.value)}
          />
          <div className="picker">
            {options.map((v) => (
              <button
                className="rank"
                key={v.id}
                disabled={b.ids.length >= 8}
                onClick={() => B({ ...b, ids: [...b.ids, v.id] })}
              >
                <Glyph m={v.m} />
                <span>
                  <b>{v.m.title}</b>
                  <small>
                    {v.platform} · ${v.name}
                  </small>
                </span>
                <div className="grow" />
                <Plus />
              </button>
            ))}
            {!options.length && <p>没有更多可用项</p>}
          </div>
        </section>
        <section>
          <h4>指令顺序　{b.ids.length} / 8</h4>
          <div className="picker selected-list">
            {b.ids.map((id, i) => {
              const v = x.members[i];
              return (
                <div className="row" key={id}>
                  <small>{i + 1}</small>
                  <b className={routable(v) ? "" : "danger"}>
                    {v?.m.title || id}
                  </b>
                  <div className="grow" />
                  <button
                    className="plain"
                    disabled={!i}
                    onClick={() => move(i, -1)}
                    title="上移"
                  >
                    <ArrowUp />
                  </button>
                  <button
                    className="plain"
                    disabled={i === b.ids.length - 1}
                    title="下移"
                    onClick={() => move(i, 1)}
                  >
                    <ArrowDown />
                  </button>
                  <button
                    title="移除"
                    className="plain"
                    onClick={() =>
                      B({ ...b, ids: b.ids.filter((k) => k !== id) })
                    }
                  >
                    <X />
                  </button>
                </div>
              );
            })}
            {!b.ids.length && (
              <p>从左侧选择 1 至 8 项。仅列出名称唯一、可用于 Codex 的技能。</p>
            )}
          </div>
        </section>
      </div>
      <label>
        固定任务提示（可选）
        <input
          value={b.task || ""}
          placeholder="保持原有格式，列出需要我确认的地方"
          maxLength={280}
          onChange={(e) => B({ ...b, task: e.target.value })}
        />
      </label>
      <p className="cmd-line">
        {x.missing.length
          ? "请先移除红色的不可用项"
          : x.command.trim() || "这里会显示插入预览"}
      </p>
      <footer className="row">
        <div className="grow" />
        <button className="btn" onClick={cancel}>
          取消
        </button>
        <button
          className="primary"
          disabled={!b.title.trim() || !b.ids.length || !!x.missing.length}
          onClick={() =>
            save({ ...b, title: b.title.trim(), task: b.task?.trim() || "" })
          }
        >
          <Check />
          保存组合
        </button>
      </footer>
    </>
  );
}

function startDay(ago: number) {
  const d = new Date();
  d.setHours(0, 0, 0, 0);
  d.setDate(d.getDate() - ago);
  return d.getTime();
}
const date = (t: number) => new Date(t).toLocaleDateString("zh-CN");
export function Stats({
  items,
  events,
  info,
  prefs,
  Glyph,
  open,
  go,
}: {
  items: any[];
  events: Evidence[];
  info: any;
  prefs: any;
  Glyph: Tile;
  open: (v: any) => void;
  go: (p: string) => void;
}) {
  const [period, P] = useState(0),
    [evidence, E] = useState("all"),
    [agent, A] = useState("all");
  const pool = filterEvents(events, 0, evidence, agent);
  const rows = filterEvents(
    pool,
    period ? startDay(period - 1) : 0,
    "all",
    "all",
  );
  const days = period || 30;
  const n = rows.filter((r) => r[2]).length,
    requested = rows.filter((r) => r[6] === "request").length;
  const counts = new Map<string, number>();
  for (const e of rows) {
    const key = eventKey(e);
    counts.set(key, (counts.get(key) || 0) + 1);
  }
  const series = new Map<number, number>();
  for (const e of pool) {
    const d = new Date(e[1]);
    const k = d.setHours(0, 0, 0, 0);
    series.set(k, (series.get(k) || 0) + 1);
  }
  const daily = (i: number) => series.get(startDay(i)) || 0;
  const bars = Array.from({ length: days }, (_, i) => daily(days - 1 - i));
  const heat = Array.from({ length: 84 }, (_, i) => daily(83 - i));
  const stats = [
    ["记录总数", rows.length],
    ["明确点名", n],
    ["其他使用迹象", rows.length - n],
    ["涉及技能", counts.size],
  ];
  const entries = Array.from(counts.entries()).sort((a, b) => b[1] - a[1]);
  if (prefs.history === false)
    return (
      <>
        <h2>使用统计</h2>
        <div className="box">
          <h3>已暂停读取使用记录</h3>
          <p>重新启用后，将根据当前电脑上可用的会话日志重建排行。</p>
          <button className="btn" onClick={() => go("设置")}>
            前往设置
          </button>
        </div>
      </>
    );
  return (
    <>
      <div className="line stat-top">
        <h2>使用统计</h2>
        <span className="grow" />
        {prefs.claudeStats && (
          <select
            aria-label="统计来源"
            value={agent}
            onChange={(e) => A(e.target.value)}
          >
            <option value="all">全部来源</option>
            <option>Codex</option>
            <option>Claude</option>
          </select>
        )}
        <select
          aria-label="使用依据"
          value={evidence}
          onChange={(e) => E(e.target.value)}
        >
          <option value="all">全部依据</option>
          <option value="mention">明确点名</option>
          <option value="inferred">其他使用迹象</option>
          <option value="read">读取成功</option>
          <option value="request">仅读取请求</option>
          {prefs.claudeStats && <option value="tool">技能工具</option>}
        </select>
        <select
          aria-label="统计周期"
          value={period}
          onChange={(e) => P(+e.target.value)}
        >
          {[0, 7, 30, 90].map((d) => (
            <option key={d} value={d}>
              {d ? "近 " + d + " 天" : "全部时间"}
            </option>
          ))}
        </select>
      </div>
      <div className="box stats-box">
        <div className="metrics">
          {stats.map(([label, k]) => (
            <div key={label}>
              <small>{label}</small>
              <h1>{k}</h1>
            </div>
          ))}
        </div>
        <div className="line">
          <h3>近 {days} 天趋势</h3>
          <small>每轮同名只记一次</small>
        </div>
        <div className="chart">
          {bars.map((k, i) => (
            <div
              key={i}
              title={date(startDay(days - i - 1)) + " · " + k + " 次"}
              style={{ height: (k * 100) / Math.max(1, ...bars) + "%" }}
            />
          ))}
        </div>
        <div className="line">
          <small>{date(startDay(days - 1))}</small>
          <small>今天</small>
        </div>
      </div>
      <details className="stat-info">
        <summary>
          已分析 {info.files || 0} 份本机日志，{info.cached || 0} 份来自缓存
          {info.failures ? "，" + info.failures + " 份读取失败" : ""} ·
          查看统计说明
        </summary>
        <p>
          来源为 Codex{prefs.claudeStats ? " 和 Claude Code" : ""}
          。按当前可见的技能名匹配，日志缺失、改名和超大记录都会影响数字。明确点名来自用户消息中的技能标记，其他迹象来自工具请求或文件读取。记录不代表任务成功。浏览、复制、插入草稿均不计数。
        </p>
        <p>
          筛选结果中有 {requested}{" "}
          项仅观察到读取请求。排行按平台和名称合并，同名副本不重复累加。切换时间范围会更新上方数字、趋势和排行，下方日历固定显示近
          12 周。
        </p>
      </details>
      <div className="stats-grid">
        <div className="box">
          <h3>技能排行</h3>
          <div className="ranking">
            {entries.map(([key, count]) => {
              const v =
                items.find((x) => x.eventKey === key && availableItem(x)) ||
                items.find((x) => x.eventKey === key);
              return (
                <button
                  key={key}
                  className="rank"
                  disabled={!v}
                  onClick={() => open(v)}
                >
                  {v && <Glyph m={v.m} />}
                  <b>{v?.m.title || key}</b>
                  <div className="grow" />
                  <small>{v?.ambiguous ? "同名合计" : key.split(":")[0]}</small>
                  <strong>{count} 次</strong>
                </button>
              );
            })}
            {!entries.length && <p>当前范围没有可识别的使用记录。</p>}
          </div>
        </div>
        <div className="box">
          <h3>近 12 周活跃度</h3>
          <div className="heat">
            {heat.map((n, i) => (
              <i
                key={i}
                title={date(startDay(83 - i)) + " · " + n + " 次"}
                style={
                  n
                    ? {
                        background: "var(--accent)",
                        opacity: Math.min(1, 0.34 + n / Math.max(2, ...heat)),
                      }
                    : {}
                }
              />
            ))}
          </div>
          <small>每列 7 天，最后一格是今天。</small>
          <h3 className="section-title">近 30 天未见记录</h3>
          <p>
            {items
              .filter(
                (v) =>
                  !v.ro &&
                  availableItem(v) &&
                  v.platform !== "Cursor" &&
                  (v.platform !== "Claude" || prefs.claudeStats) &&
                  (agent === "all" || v.eventKey.startsWith(agent + ":")) &&
                  !pool.some(
                    (e) =>
                      eventKey(e) === v.eventKey &&
                      Date.parse(e[1]) >= startDay(29),
                  ),
              )
              .map((x) => x.m.title)
              .join("、") || "暂无"}
          </p>
        </div>
      </div>
    </>
  );
}
const availableItem = (x: any) => !x.off && !x.blocked && !x.error;

export function InstallReview({
  data,
  load,
  commit,
  cancel,
}: {
  data: any;
  load: (i: number, file: string) => Promise<string>;
  commit: (selected: number[], reviewed: boolean) => void;
  cancel: () => void;
}) {
  const { rows } = data;
  const usable = rows
    .map((v: any, i: number) => (v.block ? -1 : i))
    .filter((i: number) => i >= 0);
  const [selected, select] = useState<number[]>(
      usable.length === 1 && rows.length === 1 ? usable : [],
    ),
    [ok, confirm] = useState(false);
  const [query, Q] = useState(""),
    [preview, view] = useState<{ file: string; body: string } | null>(null);
  const visible = rows
    .map((v: any, i: number) => ({ ...v, i }))
    .filter((v: any) =>
      [v.title, v.desc, v.id]
        .join(" ")
        .toLowerCase()
        .includes(query.trim().toLowerCase()),
    );
  const need = selected.some((i) => rows[i].alerts.length > 0);
  const update = (next: number[]) => {
    select(next);
    confirm(false);
  };
  async function read(i: number, file: string) {
    try {
      view({ file, body: await load(i, file) });
    } catch (e) {
      view({ file, body: String(e) });
    }
  }
  if (preview)
    return (
      <>
        <div className="line">
          <b>{preview.file}</b>
          <button className="btn" onClick={() => view(null)}>
            返回清单
          </button>
        </div>
        <pre className="inspected">{preview.body}</pre>
      </>
    );
  return (
    <>
      <p>
        安装到 <b>{data.platform}</b>　发现 {rows.length} 项，可选{" "}
        {usable.length} 项。预览只读取文件，安装后其他工具可能会运行脚本。
      </p>
      {rows.length > 1 && (
        <div className="row review-input">
          <input
            placeholder="筛选本次发现的技能"
            value={query}
            onChange={(e) => Q(e.target.value)}
          />
          <button
            className="btn"
            onClick={() =>
              update([
                ...new Set([
                  ...selected,
                  ...visible.filter((v: any) => !v.block).map((v: any) => v.i),
                ]),
              ] as number[])
            }
          >
            选择可见项
          </button>
          <button className="plain" onClick={() => update([])} title="清空选择">
            <X />
          </button>
        </div>
      )}
      <div className="review-list">
        {visible.map((v: any) => (
          <section key={v.i} className={v.block ? "refused" : ""}>
            <label className="row">
              <input
                type="checkbox"
                checked={selected.includes(v.i)}
                disabled={!!v.block}
                onChange={(e) =>
                  update(
                    e.target.checked
                      ? [...selected, v.i]
                      : selected.filter((j) => j !== v.i),
                  )
                }
              />
              <b>{v.title}</b>
              <span className="grow" />
              <small>
                {v.files} 个文件 · {Math.ceil(v.size / 1024)} KiB
              </small>
            </label>
            {v.block && <div className="danger">{v.block}</div>}
            <p>{v.desc}</p>
            {v.alerts.map((s: string) => (
              <div className="risk" key={s}>
                <AlertCircle size={14} />
                {s}
              </div>
            ))}
            {v.paths.length > 0 && (
              <details>
                <summary>查看文件与来源</summary>
                <small>{v.source || "本地来源，未绑定更新"}</small>
                <small>SHA-256　{v.hash}</small>
                {v.paths.map((file: string) => (
                  <button
                    className="read-file"
                    onClick={() => read(v.i, file)}
                    key={file}
                  >
                    <FileText />
                    {file}
                  </button>
                ))}
                {v.files > v.paths.length && (
                  <small>
                    仅列出前 {v.paths.length} 个文件。请同时核对原始来源。
                  </small>
                )}
              </details>
            )}
          </section>
        ))}
        {!visible.length && <p>没有匹配项</p>}
      </div>
      <small>
        提示基于文件类型和少量文本规则，可能遗漏风险。仅安装自己信任的内容。
      </small>
      {need && (
        <label className="confirm-read">
          <input
            type="checkbox"
            checked={ok}
            onChange={(e) => confirm(e.target.checked)}
          />
          我已核对所选项目的来源、脚本与提示
        </label>
      )}
      <footer className="row">
        <button className="btn" onClick={cancel}>
          取消
        </button>
        <div className="grow" />
        <button
          className="primary"
          disabled={!selected.length || (!ok && need)}
          onClick={() => commit(selected, ok)}
        >
          <CheckCheck />
          安装所选 {selected.length} 项
        </button>
      </footer>
    </>
  );
}
