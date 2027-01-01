import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import {
  ChevronDown,
  Check,
  Crosshair,
  MessageCircle,
  Copy,
  RotateCw,
  Monitor,
  LoaderCircle,
  LockKeyhole,
} from "lucide-react";

type Destination = { stamp: string; title: string; slot: number; host?:string; window?:string };
type Result = {
  items: Destination[];
  rev: string;
  reason?: string;
  selected?: string;
  copyOnly?: boolean;
  pinned?: boolean;
  docked?: boolean; mini?:boolean;free?:boolean;
};
const idle: Result = { items: [], rev: "" };
const win = getCurrentWebviewWindow();
export const rpc = (op: string, a: any = {}): Promise<any> =>
  invoke("rpc", { op, a });
export const instruction = (x: any) => x.command || "$" + x.name + " ";
export const outcome = (r: any) => {
  const to = r.title ? "「" + r.title + "」" : "当前对话";
  if (r.status === "fallback") return r.reason || "没有找到当前对话";
  if (r.status === "exists") return to + " 草稿已有这项技能，未重复插入";
  if (r.status === "mention") return "已选中原生技能 · " + to + "，等待你发送";
  if (r.status === "inserted") return "指令已写入" + to + "的草稿，等待你发送";
  return "请核对" + to + "的输入框，未重复键入或发送";
};
export function useTargets(quick = false) {
  const [result, setResult] = useState<Result>(idle);
  const [manual, choose] = useState("");
  const [pending, busy] = useState(true);
  const [open, toggle] = useState(false);
  const ticket = useRef(0);
  const current = useRef<Result>(idle);
  const picked = useRef("");
  const active = useRef<Promise<void> | null>(null);
  function select(id: string) {
    picked.current = id;
    choose(id);
    toggle(false);
  }
  function refresh(reset = false, dock?: boolean, mode?:{mini?:boolean;free?:boolean}, all=false) {
    const t = ++ticket.current;
    if (reset) select("");
    busy(true);
    active.current = (
      mode?rpc("panel_mode",mode):dock === undefined ? rpc("destinations",{all:all||!!picked.current}) : rpc("dock", { value: dock })
    )
      .then((data: Result) => {
        if (t !== ticket.current) return;
        current.current = data;
        setResult(data);
      })
      .catch(() => {
        if (t !== ticket.current) return;
        current.current = { ...idle, reason: "窗口识别暂不可用，请刷新后重试" };
        setResult(current.current);
      })
      .finally(() => {
        if (t === ticket.current) {
          busy(false);
          active.current = null;
        }
      });
    return active.current;
  }
  useEffect(() => {
    refresh(true);
    const focus = () => refresh(true);
    const blur = () => toggle(false);
    const reconnect = () => {
      if (!quick || current.current.docked) refresh(true);
    };
    const hover = () => {
      if (!document.hasFocus() && !active.current) reconnect();
    };
    window.addEventListener("focus", reconnect);
    document.documentElement.addEventListener("pointerenter", hover);
    window.addEventListener("blur", blur);
    const unlisten = quick ? win.listen("refresh", focus) : null;
    const unfollow = quick ? win.listen("following", focus) : null;
    return () => {
      ticket.current++;
      window.removeEventListener("focus", reconnect);
      document.documentElement.removeEventListener("pointerenter", hover);
      unfollow?.then((f) => f());
      window.removeEventListener("blur", blur);
      unlisten?.then((f) => f());
    };
  }, []);
  const find = (v: Result, stamp: string) =>
    v.items.find((x) => x.stamp === (stamp || v.selected));
  const dest = find(result, manual);
  const host=dest?.host || "Codex";
  async function route(x: any) {
    const seq = ticket.current;
    if (active.current) await active.current;
    if (seq !== ticket.current) throw "对话正在切换，请重新选择";
    const data = current.current;
    if (data.copyOnly) {
      await rpc("copy", { value: instruction(x), insert: false });
      return { status: "copy" };
    }
    const target = find(data, picked.current);
    if (target && target.stamp !== dest?.stamp) throw "目标对话已切换，请核对后重新选择";
    if (!target) {
      toggle(true);
      return {
        status: "fallback",
        reason: picked.current ? "选中的对话已变化，请重新选择" : data.reason,
      };
    }
    const response = await rpc("route", {
      id: x.bundle ? "" : x.id,
      bundle: x.bundle || "",
      quick,
      stamp: target.stamp, window: target.window,
      rev: data.rev,
      command: instruction(x),
    });
    if (response.status === "fallback") refresh();
    return response;
  }
  return {
    result,host,
    manual,
    dest,
    pending,
    open,
    toggle,
    select,
    refresh,
    route,
  };
}
export function TargetPicker({
  target,
  quick = false,
}: {
  target: ReturnType<typeof useTargets>;
  quick?: boolean;
}) {
  const { result, manual, dest, pending, open, toggle, select, refresh } =
    target;
  const box = useRef<HTMLDivElement>(null);
  const anchor = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (!open) return;
    function away(e: Event) {
      if (!box.current?.contains(e.target as Node)) toggle(false);
    }
    function escape(e: KeyboardEvent) {
      if (e.key === "Escape" && !e.isComposing) {
        e.preventDefault();
        e.stopPropagation();
        toggle(false);
        anchor.current?.focus();
      }
    }
    document.addEventListener("pointerdown", away, true);
    document.addEventListener("focusin", away, true);
    document.addEventListener("keydown", escape, true);
    return () => {
      document.removeEventListener("pointerdown", away, true);
      document.removeEventListener("focusin", away, true);
      document.removeEventListener("keydown", escape, true);
    };
  }, [open]);
  const ready = !!dest && !pending;
  const label = pending
    ? "正在识别对话"
    : dest?.title ||
      (result.copyOnly
        ? "仅复制指令"
        : result.items.length
          ? "选择对话"
          : "未连接聊天窗口");
  const text = result.pinned ? "原窗口" : manual ? "本次选择" : "自动跟随";
  const Icon = pending
    ? LoaderCircle
    : result.copyOnly
      ? Copy
      : result.pinned
        ? LockKeyhole
        : manual
          ? Monitor
          : Crosshair;
  return (
    <div
      ref={box}
      className={
        "destination" + (ready ? " ready" : "") + (quick ? " compact" : "")
      }
    >
      <button
        type="button"
        className="target-key"
        ref={anchor}
        aria-label={"目标对话 · " + label}
        aria-expanded={open}
        title={
          ready ? (dest?.host||"Codex")+" · " + text + " · " + label : result.reason || label
        }
        onClick={() => {
          if (!open) refresh(false,undefined,undefined,true);
          toggle(!open);
        }}
      >
        <span className="target-mark">
          <Icon className={pending ? "spin" : ""} />
          {ready && <i />}
        </span>
        <span className="target-title">
          {!quick && <small>{ready ? (dest?.host||"Codex")+" · " + text : "目标对话"}</small>}
          <b>{label}</b>
        </span>
        <ChevronDown className="target-arrow" />
      </button>
      {open && (
        <div className="destinations" role="dialog" aria-label="选择目标对话">
          <div className="dest-top">
            <b>写入对话草稿</b>
            <button
              className="rescan"
              title="重新识别对话"
              onClick={() => refresh(false,undefined,undefined,true)}
            >
              <RotateCw className={pending ? "spin" : ""} />
            </button>
          </div>
          {!result.pinned && !result.copyOnly && (
            <button
              className="follow"
              aria-pressed={!manual}
              onClick={() => select("")}
            >
              <Crosshair />
              <span>自动跟随上次使用的窗口</span>
              {!manual && <small className="auto-signal">跟随中</small>}
            </button>
          )}
          {!!result.items.length && (
            <div className="dest-rows">
              {result.items.map((row) => (
                <button
                  key={row.stamp}
                  title={row.title}
                  aria-pressed={row.stamp === dest?.stamp}
                  onClick={() => select(result.pinned ? "" : row.stamp)}
                >
                  <MessageCircle />
                  <span>{row.title}</span>
                  <small>{row.host||"Codex"} · {row.slot}</small>
                  {row.stamp === dest?.stamp && <Check />}
                </button>
              ))}
            </div>
          )}
          <div className="dest-tip">
            {pending
              ? "正在检查窗口…"
              : !dest
                ? manual
                  ? "所选对话已关闭或切换，请重新选择。"
                  : result.reason
                : result.pinned
                  ? "仅写入唤起快捷面板的对话，不会发送。"
                  : "切换聊天窗口后会重新跟随。仅追加到草稿，由你发送。"}
          </div>
        </div>
      )}
    </div>
  );
}
