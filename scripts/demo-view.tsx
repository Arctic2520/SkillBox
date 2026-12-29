// Extra controls exclusively for the downloadable, self-contained simulation.
import React from "react";
import { createRoot } from "react-dom/client";
import { Quick } from "../src/app";
import { ArrowLeftRight, X, Trash2, MessageCircle } from "lucide-react";
import "./simulation.css";

type Destination = { stamp: string; title: string };
type Simulated = {
  panel?: boolean;
  dock?: boolean;
  target?: Destination;
  command?: string;
  exists?: boolean;
};
const data = (window as any).demoWindows;
function append(draft: string, command: string) {
  const present = new Set(
    draft.split(/[\s\[\]()（）【】，。,:;：；、！？!?《》"‘’“”]+/),
  );
  const words = command.trim().split(/\s+/);
  const commands = [];
  while (words[0]?.startsWith("$")) {
    const name = words.shift()!;
    if (!present.has(name)) commands.push(name);
  }
  const task = words.join(" ");
  if (task && !draft.includes(task)) commands.push(task);
  if (!commands.length) return draft;
  return (
    draft + (draft && !/\s$/.test(draft) ? " " : "") + commands.join(" ") + " "
  );
}
function Demo() {
  const [showPanel, open] = React.useState(false);
  const [fixed, dock] = React.useState(false);
  const [target, change] = React.useState<Destination | null>(null);
  const drafts = React.useRef<Record<string, string>>({});
  const [value, setValue] = React.useState("");
  const [insertion, markInsertion] = React.useReducer((n: number) => n + 1, 0);
  function write(key: string, text: string) {
    drafts.current[key] = text;
    setValue(text);
  }
  const [visible, show] = React.useState(false);
  const picker = React.useRef<HTMLDivElement>(null);
  const editor = React.useRef<HTMLTextAreaElement>(null);
  React.useLayoutEffect(() => {
    const input = editor.current;
    if (!input || insertion === 0) return;
    input.focus();
    input.setSelectionRange(input.value.length, input.value.length);
  }, [insertion]);
  function next() {
    const row =
      data.items.find((r: Destination) => r.stamp !== target?.stamp) ||
      data.items[0];
    data.selected = row.stamp;
    data.rev = "m" + (Number(data.rev.slice(1)) + 1);
    setValue(drafts.current[row.stamp] || "");
    change(row);
    show(true);
    window.dispatchEvent(new Event("focus"));
  }
  React.useEffect(() => {
    const event = (e: Event) => {
      const v = (e as CustomEvent<Simulated>).detail;
      if (v.panel !== undefined) open(v.panel);
      if (v.dock !== undefined) dock(v.dock);
      if (v.target && v.command) {
        const key = v.target.stamp,
          command = v.command;
        change(v.target);
        show(true);
        const current = drafts.current[key] || "";
        const next = append(current, command);
        v.exists = next === current;
        write(key, next);
        markInsertion();
      }
    };
    const toggle = (e: KeyboardEvent) => {
      if (e.altKey && e.code === "KeyS" && !e.repeat) {
        e.preventDefault();
        open((old) => !old);
      }
    };
    window.addEventListener("simulation", event);
    window.addEventListener("keydown", toggle);
    return () => {
      window.removeEventListener("simulation", event);
      window.removeEventListener("keydown", toggle);
    };
  }, []);
  return (
    <>
      {showPanel && (
        <div
          className={"sim-stage" + (fixed ? " narrow" : "")}
          ref={picker}
          onMouseDown={(e) => {
            if (!fixed && e.target === picker.current) open(false);
          }}
        >
          <Quick />
        </div>
      )}
      {target && visible && (
        <div className={"sim-chat" + (fixed ? " with-panel" : "")}>
          <div>
            <MessageCircle />
            <strong>模拟草稿</strong>
            <span>{target.title}</span>
            <button title="切换模拟窗口" onClick={next}>
              <ArrowLeftRight />
            </button>
            <button
              title="清空这份草稿"
              onClick={() => write(target.stamp, "")}
            >
              <Trash2 />
            </button>
            <button title="收起模拟草稿" onClick={() => show(false)}>
              <X />
            </button>
          </div>
          <textarea
            aria-label="离线模拟输入框"
            ref={editor}
            placeholder="点击技能，体验追加到这份草稿。内容只保留在本页。"
            value={value}
            onChange={(e) => {
              write(target.stamp, e.currentTarget.value);
            }}
          />
        </div>
      )}
    </>
  );
}
const host = document.createElement("div");
document.body.append(host);
createRoot(host).render(<Demo />);
