# SkillBox

[简体中文](README.md) · [Download for Windows](https://github.com/Arctic2520/SkillBox/releases/latest) · [Build from source](docs/build.md)

SkillBox is a local Windows desktop library for agent skills. Search across sources, keep personal labels separate from SKILL.md, and insert a single skill or a saved group into a Codex draft. The application interface is in Simplified Chinese.

![SkillBox library with fictional data](docs/screenshots/library.png)

## Quick start

1. On Windows 10 or 11 x64, run the installer or extract the entire portable ZIP. Keep WebView2Loader.dll beside the executable. Both distributions use the same account-local data folder. The packages are unsigned. Compare your download against SHA256SUMS.txt.
2. Press **Ctrl + K** to search names, pinyin, tags, descriptions and document text. Pin favorites, sort by estimated usage, or edit your own display metadata.
3. In a Codex desktop chat, press **Alt + S**. Pick a skill or a bundle. **Enter** in the launcher attempts to append text to the draft. **Ctrl + Enter** copies only. Check the draft, add your task and send it yourself.
4. To try the UI without installing, download the Demo HTML file from the release. It runs offline with fictional data and simulates the desktop bridge.

## Draft insertion in 1.3

A temporary picker stays bound to the Codex window that opened it. The pin icon keeps the picker on screen and follows the most recently activated Codex window. Return to the main library to check or change the destination. Move the pointer back onto SkillBox after switching chats inside the same window. The picker supports favorites, recent skills, groups and keyboard navigation. The [offline example](docs/screenshots/simulation.png) lets you simulate two separate drafts.

![Pinned picker with fictional data](docs/screenshots/dock.png)

## What's included

- User-level Codex, Agents, Claude and Cursor libraries, plus read-only Codex system and cached plugin entries. A cached skill may be unavailable in a given conversation.
- Ordered bundles of up to eight skills with a reusable prompt. Pair suggestions use repeated co-occurrence within the same turn and exclude ambiguous names.
- Usage estimates drawn from local Codex transcripts, with optional Claude Code analysis. Filters distinguish mentions, successful reads, requests and tool events. A record does not prove successful execution.
- Staged installation from public GitHub repositories, skills.sh, folders and ZIP files. Inspect differences, protect local edits and review scripts before applying updates. Static checks have limited coverage. Only use sources you trust.
- Editable feedback proposals, local snapshots and rollback. The optional model integration requires explicit confirmation before sending content.
- Liquid glass or solid surfaces, three palettes, dark mode and reduced motion.

![Statistics with sample data](docs/screenshots/statistics.png)

## Boundaries

SkillBox checks the window, conversation title, editor identity, focus and draft with Windows UI Automation. Normal insertion uses Unicode keyboard input without changing the clipboard. For single skills it can press Tab on a unique matching suggestion. Disable native suggestions in Settings to type plain references. Bundles use plain text. Review the result in the composer before sending it yourself. No Enter key is issued to Codex.

Client updates, multiple candidate editors, permissions or a changed destination may prevent insertion. If confirmation fails after typing, the program avoids automatic retries. Outside the supported desktop window the temporary picker only copies. Window names and draft text are not written to the library by the routing code.

By default the app processes Codex logs locally. You can pause analysis and clear the cache. Remote updates and model requests use the network. Do not publish your personal backups. They can include local files, configuration and task hints.

This repository contains source, build instructions, tests, illustrative skills and screenshots generated from fixtures. See the [Chinese user guide](使用说明.md) and [research notes](docs/research.zh-CN.md).

## License

Copyright © 2026 Arctic2520. Released under [GPL-3.0-only](LICENSE). See [third-party notices](src-tauri/THIRD_PARTY.txt) for included components. Installed skills retain their own licenses.
