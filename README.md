<p align="center"><img src="logo.svg" width="72" alt="SkillBox"></p>
<h1 align="center">SkillBox</h1>
<p align="center">在 Windows 上整理本地技能，把常用指令放进当前 Codex 草稿。</p>
<p align="center">
  <a href="https://github.com/Arctic2520/SkillBox/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/Arctic2520/SkillBox?color=5854dc"></a>
  <a href="https://github.com/Arctic2520/SkillBox/actions/workflows/windows.yml"><img alt="Windows" src="https://github.com/Arctic2520/SkillBox/actions/workflows/windows.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-137e79"></a>
</p>

<p align="center"><a href="README.en.md">English</a> · <a href="使用说明.md">使用说明</a> · <a href="docs/research.zh-CN.md">方案调研</a> · <a href="CHANGELOG.md">版本记录</a></p>

![SkillBox 技能库，截图均使用虚构示例](docs/screenshots/library.png)

## 下载与试用

| 文件 | 适合谁 |
| --- | --- |
| [Windows x64 安装版](https://github.com/Arctic2520/SkillBox/releases/download/v1.2.0/SkillBox-1.2.0-Setup.exe) | 在当前用户账户安装 |
| [Windows x64 免安装版](https://github.com/Arctic2520/SkillBox/releases/download/v1.2.0/SkillBox-1.2.0-Portable.zip) | 解压后直接运行 skillbox.exe，保留同目录的 DLL 文件 |
| [离线交互预览](https://github.com/Arctic2520/SkillBox/releases/download/v1.2.0/SkillBox-1.2.0-Demo.html) | 浏览器打开，使用虚构数据，不连接本机技能目录、对话或模型 |
| [对应源码](https://github.com/Arctic2520/SkillBox/releases/download/v1.2.0/SkillBox-1.2.0-Source.zip) · [SHA-256 校验值](https://github.com/Arctic2520/SkillBox/releases/download/v1.2.0/SHA256SUMS.txt) | 复现构建或校验文件 |

适用于 Windows 10 / 11 x64，需要 WebView2 运行时。当前发行包未做代码签名。升级前请从系统托盘退出旧版。安装版和免安装版共用当前账户的本地设置与缓存。

## 从一个任务开始

例如每周都要把会议记录整理成简报，再检查数据。将 [examples](examples) 拖进 SkillBox，预览并勾选两个示例。打开“技能组合”，按顺序选择 brief-builder 和 table-check，添加一句“保留原始数字，单独列出待确认项”。

回到一个已保存的本地 Codex 对话，按 **Alt + S**，输入组合名，按 **Enter**。程序尝试在草稿末尾补入指令和提示。你可以继续补充材料，检查后自行发送。**SkillBox 不会替你按发送键。** 若仅想复制，按 Ctrl + Enter。

![快捷面板](docs/screenshots/quick.png)

## 1.2 带来的变化

- **找得到**　按 Ctrl + K 搜索名称、拼音、标签、说明和正文。首页搜索覆盖个人目录、插件和系统来源。支持调用次数、最近使用、安装和更新时间、名称拼音、大小与自定义排序。
- **少打几行字**　把 1 至 8 项保存为组合，附上固定任务提示。根据同轮出现记录推荐搭配。遇到同名冲突、停用或缺项时停止自动插入。
- **知道数字从哪里来**　区分用户点名、成功读取、读取请求与技能工具记录，支持时间、来源和证据筛选。次数是估计值，无法证明模型实际完成了任务。
- **更新前先看清**　批量预览 GitHub 仓库、ZIP 或目录，显示文件与冲突。一键更新只处理满足条件的项目。来源未核对、本地已改或脚本变化时转入人工确认。
- **让技能逐步变好**　独立编辑展示资料。从反馈整理规则，离线生成改进稿或自行配置兼容模型，确认差异后写入，保留可回退快照。
- **液态玻璃界面**　半透明侧栏、可跟随指针的高光和流动背景。支持三种色调、深色、实色以及减少动态效果。模糊作用于应用内部图层。

| 组合与搭配建议 | 本机使用统计 |
| --- | --- |
| ![组合](docs/screenshots/bundles.png) | ![统计](docs/screenshots/statistics.png) |
| 安装预览 | 外观与动效 |
| ![预览](docs/screenshots/install.png) | ![外观](docs/screenshots/appearance.png) |

## 数据、权限与使用边界

- 管理用户目录下的 Codex、Agents、Claude 和 Cursor 技能。Codex 系统与插件缓存可查看，缓存存在不能证明当前对话已启用。当前未扫描所有项目目录。
- 当前对话识别面向 Windows 上的本机 Codex 桌面应用。识别会改变剪贴板，依赖宿主快捷键、本机会话索引和 Windows 可访问性接口。多个窗口时从目标窗口唤起。无法确认时请检查草稿并按提示操作。在其他应用中唤起的快捷面板会将指令粘贴回原窗口。
- 默认在本机处理 Codex 日志，可单独启用 Claude Code 统计。设置中可清空缓存并暂停读取。应用没有遥测。远程安装、检查和更新会联网。可选模型只在你发起并确认后接收所选文档和反馈。
- 只安装可信来源。静态提示不能证明内容安全。备份可能包含个人文件或配置，**不要把个人备份上传到公开仓库**。
- 详见[设置、恢复与排查步骤](使用说明.md)和[测试边界](docs/research.zh-CN.md)。

## 从源码运行

Windows x64 上准备 Node.js 24、Rust stable、WebView2 和 C++ 构建工具。开发模式运行以下命令。

```powershell
npm ci
npm run tauri -- dev
```

在安装有 Chrome 的机器上运行完整的离线测试和构建。浏览器测试使用虚构的 IPC 数据。

```powershell
npm test
npm run test:ui
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --release --locked --features custom-protocol
npm run tauri -- build --ci --bundles nsis
```

使用默认 Cargo 目录时，安装包位于 `src-tauri/target/release/bundle/nsis`。运行 `npm run demo` 可以生成独立的 `dist-demo/SkillBox.html`。发布构建、目录清单和验证步骤见[构建指南](docs/build.md)。

## 许可

Copyright © 2026 Arctic2520。SkillBox 采用 [GNU GPL 第 3 版](LICENSE)（GPL-3.0-only）。分发修改后的程序时，应按许可保留相应声明并提供完整对应源码。第三方组件保留各自许可，见 [THIRD_PARTY.txt](src-tauri/THIRD_PARTY.txt)。由用户另行安装的技能按其各自许可使用。
