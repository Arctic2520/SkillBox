# SkillBox

[简体中文](README.md) · [Download for Windows](https://github.com/Arctic2520/SkillBox/releases/latest) · [Build from source](docs/build.md)

SkillBox is a local Windows desktop library for agent skills. Search across sources, keep personal labels separate from SKILL.md, and insert a single skill or a saved group into a Codex draft. Insert slash commands into Antigravity and DeepSeek Harness. The application interface is in Simplified Chinese.

![SkillBox library with fictional data](docs/screenshots/library.png)

## Quick start

1. On Windows 10 or 11 x64, run the installer or extract the entire portable ZIP. Keep WebView2Loader.dll beside the executable. Both distributions use the same account-local data folder. The packages are unsigned. Compare your download against SHA256SUMS.txt.
2. Press **Ctrl + K** to search names, pinyin, tags, descriptions and document text. Pin favorites, sort by estimated usage, or edit your own display metadata.
3. In a Codex desktop chat, press **Alt + S**. Pick a skill or a bundle. **Enter** in the launcher attempts to append text to the draft. **Ctrl + Enter** copies only. Check the draft, add your task and send it yourself.
4. To try the UI without installing, download the Demo HTML file from the release. It runs offline with fictional data and simulates the desktop bridge.

## Desktop integrations in 2.2

A temporary picker stays bound to the supported chat window that opened it. Pin the picker to follow the foreground chat. It hides when you switch to another app. Close the panel or its collapsed bar with ×, Alt + S or the tray menu. Return to the main library to check or change the destination. From 1.3.1 the pinned picker also tracks chats inside the same foreground window without pointer movement. The picker supports favorites, recent skills, groups and keyboard navigation. The [offline example](docs/screenshots/simulation.png) lets you simulate two separate drafts.

![Pinned picker with fictional data](docs/screenshots/dock.png)

The pinned panel docks beside the editor when space permits, or moves above or below it. Drag it for manual positioning or collapse it into a small bar. Windows sign-in startup is optional. It restores pinned mode without launching chat apps.

SkillBox includes three animated landscapes and local media import. Antigravity receives a separate theme package. Choose **SkillBox · 夜航** in its appearance settings. DeepSeek Harness can load the optional background plugin for images and muted video. Keep a backup before enabling integrations. For Codex, standard mode adds a click-through overlay while the client is in front. It supports local scenes, media and installed Wallpaper Engine scene or video projects via a dedicated playback window. Only standard mode can resume at sign-in. The Wallpaper Engine library checks for locally downloaded subscriptions on focus and periodically while open. Both modes support favorites and timed playlists. Experimental immersive mode plays compatible videos up to 128 MB directly. Scenes and larger videos are streamed from a verified dedicated player using Windows Graphics Capture and D3D11. It never records the monitor. Foreground and low-battery checks limit frame delivery.  Save work and quit Codex first. A separate launch requires explicit consent for a privileged anonymous debugging pipe. No TCP debugging port is opened. Exit and reopen Codex normally to end the debug process.

![Local wallpaper settings](docs/screenshots/studio.png)

## What's included

- User-level Codex, Agents, Antigravity, DeepSeek, Claude and Cursor libraries, plus read-only Codex system and cached plugin entries. A cached skill may be unavailable in a given conversation.
- Ordered bundles of up to eight skills with a reusable prompt. Pair suggestions use repeated co-occurrence within the same turn and exclude ambiguous names.
- Usage estimates drawn from local Codex transcripts, with optional Claude Code analysis. Filters distinguish mentions, successful reads, requests and tool events. A record does not prove successful execution.
- Staged installation from public GitHub repositories, skills.sh, folders and ZIP files. Inspect differences, protect local edits and review scripts before applying updates. Static checks have limited coverage. Only use sources you trust.
- Editable feedback proposals, local snapshots and rollback. The optional model integration requires explicit confirmation before sending content.
- Liquid glass or solid surfaces, three palettes, dark mode and reduced motion.

![Statistics with sample data](docs/screenshots/statistics.png)

## Boundaries

SkillBox checks the window, conversation title, editor identity, focus and draft with Windows UI Automation. Normal insertion uses Unicode keyboard input without changing the clipboard. For single Codex skills it can press Tab on a unique matching suggestion. Disable native suggestions in Settings to type plain references. Bundles use plain text. Review the result in the composer before sending it yourself. No Enter key is issued to Codex.

Client updates, multiple candidate editors, permissions or a changed destination may prevent insertion. If confirmation fails after typing, the program avoids automatic retries. Outside the supported desktop window the temporary picker only copies. Window names and draft text are not written to the library by the routing code.

By default the app processes Codex logs locally. You can pause analysis and clear the cache. Remote updates and model requests use the network. Do not publish your personal backups. They can include local files, configuration and task hints.

This repository contains source, build instructions, tests, illustrative skills and screenshots generated from fixtures. See the [Chinese user guide](使用说明.md) and [research notes](docs/research.zh-CN.md).

## License

Copyright © 2026–2027 Arctic2520. Released under [GPL-3.0-only](LICENSE). See [third-party notices](src-tauri/THIRD_PARTY.txt) for included components. Installed skills retain their own licenses.
