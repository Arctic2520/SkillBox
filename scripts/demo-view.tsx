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
};
const data = (window as any).demoWindows;
const same = (a: string, b: string) => a.trim().split(/\s+/).includes(b.trim());
function Demo() {
  const [showPanel, open] = React.useState(false);
  const [fixed, dock] = React.useState(false);
  const [target, change] = React.useState<Destination | null>(null);
  const [drafts, setDraft] = React.useState<Record<string, string>>({});
  const [visible, show] = React.useState(false);
  const picker = React.useRef<HTMLDivElement>(null);
  const editor = React.useRef<HTMLTextAreaElement>(null);
  function next() {
    const row =
      data.items.find((r: Destination) => r.stamp !== target?.stamp) ||
      data.items[0];
    data.selected = row.stamp;
    data.rev = "m" + (Number(data.rev.slice(1)) + 1);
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
        setDraft((prev) => {
          const draft = prev[key] || "";
          const needed = command
            .trim()
            .split(/\s+/)
            .filter((x) => !same(draft, x));
          if (!needed.length) return prev;
          return {
            ...prev,
            [key]:
              draft +
              (draft && !/\s$/.test(draft) ? " " : "") +
              needed.join(" ") +
              " ",
          };
        });
        requestAnimationFrame(() => editor.current?.focus());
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
              onClick={() =>
                setDraft((old) => ({ ...old, [target.stamp]: "" }))
              }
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
            value={drafts[target.stamp] || ""}
            onChange={(e) => {
              const value = e.currentTarget.value;
              setDraft((old) => ({ ...old, [target.stamp]: value }));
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
