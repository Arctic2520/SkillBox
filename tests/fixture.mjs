// Fictional test data and a local IPC stub. No files are read.
export function demo() {
  const rows = [
    [
      "brief-builder",
      "简报整理",
      "从会议笔记提炼关键结论，按主题整理进度、风险和下一步安排。",
      "办公",
      2,
      1,
    ],
    [
      "field-notes",
      "现场记录",
      "把分散的记录整理成时间线，保留数据、地点和待确认事项。",
      "办公",
      5,
      2,
    ],
    [
      "deck-outline",
      "演示大纲",
      "围绕一个核心结论规划演示结构，为每页补充图表与讲解提示。",
      "设计",
      3,
      3,
    ],
    [
      "table-check",
      "表格复核",
      "核对表头、单位和数据范围，标记缺失值与计算异常。",
      "数据",
      8,
      2,
    ],
    [
      "paper-scout",
      "文献速读",
      "对比多份研究的研究方法、主要结论与适用范围。",
      "研究",
      6,
      5,
    ],
    [
      "visual-review",
      "版式检查",
      "检查留白、字体和层次，列出需要调整的页面与建议。",
      "设计",
      9,
      4,
    ],
    [
      "spec-to-test",
      "测试用例",
      "根据需求整理输入条件、边界情况和预期结果。",
      "开发",
      11,
      6,
    ],
    [
      "log-insight",
      "日志分析",
      "归纳常见报错，梳理关联事件并生成排查清单。",
      "开发",
      12,
      7,
    ],
    [
      "data-chart",
      "趋势图表",
      "比较各月数据，为图表添加标题和单位。",
      "数据",
      8,
      0,
    ],
    [
      "draft-audit",
      "草稿核查",
      "检查文章中的前后表述。",
      "办公",
      2,
      5,
      "插件·editor",
    ],
    ["query-lab", "查询助手", "查找数据。", "数据", 8, 4, "Agents"],
    ["blocked-demo", "已禁用示例", "此项被配置禁用。", "范例", 10, 3, "系统"],
    ["dupe-demo", "示例 A", "同名示例。", "范例", 11, 3, "插件·demo"],
    ["dupe-demo", "示例 B", "同名示例。", "范例", 11, 3, "系统"],
  ];
  const list = rows.map(
    ([name, title, desc, cat, icon, color, platform = "Codex"], i) => ({
      name,
      platform,
      id: platform + "/" + name,
      source:
        i === 0
          ? { url: "https://github.com/example/skills", status: "需审查" }
          : {},
      meta: { title, cat, desc, icon, color, star: i === 1 || i === 0 },
      hash: "demo-" + i,
      off: false,
      error: false,
      blocked: name === "blocked-demo",
      ro: platform.startsWith("插件") || platform === "系统",
      size: 2450 + 340 * i,
      created: 12500 + i,
      modified: 12500 + i,
      raw:
        "---\nname: " +
        name +
        "\ndescription: " +
        desc +
        "\n---\n\n# " +
        title +
        "\n\n" +
        desc +
        "\n",
      desc,
      path: "示例目录 / " + name,
    }),
  );
  const events = [23, 17, 12, 9, 6, 5, 4, 3, 2, 2].flatMap((n, i) =>
    Array.from({ length: n }, (_, j) => {
      const d = (i === 0 || i === 1 ? j * 7 : i + j * 3) % 30;
      return [
        rows[i][0],
        new Date(Date.now() - 86400000 * d).toISOString(),
        j % 3 === 0,
        "s" + j,
        (i < 2 && j < 5 ? "joint" : "turn" + i + "-") + j,
        "Codex",
        j % 3 === 0 ? "mention" : j % 5 === 0 ? "request" : "read",
      ];
    }),
  );
  let prefs = {},
    bundles = [
      {
        title: "周报与复核",
        ids: ["Codex/brief-builder", "Codex/table-check"],
        task: "保留原始数据，单独列出待确认项。",
        id: "weekly",
      },
      {
        title: "演示准备",
        ids: ["Codex/deck-outline", "Codex/visual-review"],
        task: "每页只保留一个结论。",
        id: "talk",
      },
    ];
  const change = {
    local: "base",
    remote: "next",
    raw: list[0].raw + "\n检查日期。",
    status: "需审查",
    review: true,
    blocked: false,
    alerts: ["1 个脚本或依赖文件"],
    changes: ["~ SKILL.md", "+ scripts/check.py"],
    details: [
      { path: "SKILL.md", kind: "修改" },
      {
        path: "scripts/check.py",
        kind: "新增",
        attention: true,
        old: "",
        new: "print('demo')",
      },
    ],
  };
  window.demoWindows = {
    rev: "m1",
    selected: "talk-1",
    items: [
      { stamp: "talk-1", title: "产品周报 · 十二月", slot: 1 },
      { stamp: "talk-2", title: "整理调研记录", slot: 2 },
    ],
    pinned: false,
    reason: "请选择要插入的对话",
  };
  if (location.search)
    window.demoWindows = {
      ...window.demoWindows,
      pinned: true,
      rev: "q1",
      items: window.demoWindows.items.slice(0, 1),
    };
  let cx = {};
  const walls = { items: [], startup: false };
  const calls = (window.invocations = []);
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
  window.__TAURI_INTERNALS__ = {
    metadata: {
      currentWindow: { label: location.search ? "quick" : "main" },
      currentWebview: { label: location.search ? "quick" : "main" },
    },
    transformCallback: () => 1,
    invoke: async (cmd, { op, a } = {}) => {
      if (cmd !== "rpc") return 0;
      calls.push({ op, ...a });
      if (op === "cx_info") return cx;
      if (op === "cx_library") return {rows:[{group:"内置",kind:"场景",label:"晨间示例",key:"we-1",preview:false},{group:"创意工坊",kind:"视频",label:"星海示例",key:"we-2",preview:false}]};
      if (["cx_stop","cx_standard","cx_immersive"].includes(op)){
         cx=op==="cx_stop"?{message:"已恢复官方外观"}:{enabled:op==="cx_standard",live:op==="cx_immersive",scene:a.value,message:"离线演示 · 不会控制本机客户端"};
         return cx;
      }
      if (op === "studio_active") return walls.SkillBox;
      if (op === "studio_import") throw "离线演示不读取本地文件";
      if (op === "studio_apply") walls[a.target] = a.value;
      if (op === "studio_startup") walls.startup = a.value;
      if (op === "studio_plugin") walls.dsh = a.value;
      if (op.startsWith("studio_")) return structuredClone(walls);
      if (op === "panel_mode") return Object.assign(window.demoWindows, a);
      if (op === "scan" || op === "quick_list")
        return {
          list,
          settings: prefs,
          bundles,
          counts: { "Codex:brief-builder": [23, events[0][1]] },
          hot: true,
        };
      if (op === "usage")
        return {
          events: prefs.history === false ? [] : events,
          files: 16,
          cached: 15,
          notes: [["2026-02-02", "检查图表编号。"]],
        };
      if (op === "settings") prefs = a.value;
      if (op === "meta") list.find((x) => x.id === a.id).meta = a.value;
      if (op === "bundles") bundles = a.value;
      if (op === "dock") {
        window.demoWindows = {
          ...window.demoWindows,
          docked: a.value,
          pinned: !a.value,
          rev: a.value ? "d1/1" : "q2",
        };
        return structuredClone(window.demoWindows);
      }
      if (op === "destinations") return structuredClone(window.demoWindows);
      if (op === "route") {
        const target = window.demoWindows.items.find(
          (x) => x.stamp === a.stamp,
        );
        if (!target || a.rev !== window.demoWindows.rev)
          return { status: "fallback", reason: "原对话已切换或关闭，未插入" };
        return {
          status: a.bundle || prefs.mention === false ? "inserted" : "mention",
          title: target.title,
        };
      }
      if (op === "compare")
        return { same: false, oldRaw: list[0].raw, ...change };
      if (op === "versions") return ["1760000000000-编辑前"];
      if (op === "check" || op === "old") return change;
      if (op === "preview_install")
        return {
          serial: 3,
          platform: "Codex",
          rows: [
            {
              title: "chart-helper",
              desc: "辅助检查图表标题和数值单位。",
              files: 3,
              size: 1650,
              block: "",
              alerts: ["1 个脚本、程序或依赖文件"],
              paths: ["SKILL.md", "scripts/check.py"],
              source:
                "https://github.com/example/skills/tree/main/chart-helper",
              hash: "sample",
            },
            {
              title: "link-check",
              desc: "检查引用链接，汇总无效条目。",
              files: 1,
              size: 1254,
              block: "",
              alerts: [],
              paths: ["SKILL.md"],
              hash: "sample",
            },
            {
              title: "field-notes",
              desc: "整理现场记录。",
              files: 1,
              size: 1418,
              block: "已存在，不会覆盖",
              alerts: [],
              paths: ["SKILL.md"],
              hash: "sample",
            },
          ],
        };
      if (op === "preview_file") return "print('sample')";
      if (op === "install_selected")
        return { installed: ["chart-helper", "link-check"], errors: [] };
      return true;
    },
  };
}
