<p align="center"><img src="logo.svg" width="72" alt="SkillBox"></p>
<h1 align="center">SkillBox</h1>
<p align="center">在 Windows 上整理本地技能，把常用指令放进当前聊天草稿。</p>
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
| [Windows x64 安装版](https://github.com/Arctic2520/SkillBox/releases/download/v2.2.0/SkillBox-2.2.0-Setup.exe) | 在当前用户账户安装 |
| [Windows x64 免安装版](https://github.com/Arctic2520/SkillBox/releases/download/v2.2.0/SkillBox-2.2.0-Portable.zip) | 解压后直接运行 skillbox.exe，保留同目录的 DLL 文件 |
| [离线交互预览](https://github.com/Arctic2520/SkillBox/releases/download/v2.2.0/SkillBox-2.2.0-Demo.html) | 浏览器打开，使用虚构数据，不连接本机技能目录、对话或模型 |
| [对应源码](https://github.com/Arctic2520/SkillBox/releases/download/v2.2.0/SkillBox-2.2.0-Source.zip) · [SHA-256 校验值](https://github.com/Arctic2520/SkillBox/releases/download/v2.2.0/SHA256SUMS.txt) | 复现构建或校验文件 |

适用于 Windows 10 / 11 x64，需要 WebView2 运行时。当前发行包未做代码签名。升级前请从系统托盘退出旧版。安装版和免安装版共用当前账户的本地设置与缓存。

## 2.2 的客户端支持

| Windows 桌面应用 | 点击技能 | 外观 |
| --- | --- | --- |
| Codex | `$技能名`、原生候选与组合 | 标准模式跟随原窗口，沉浸模式在聊天页面内分层（实验） |
| Antigravity | `/技能名` 文本 | 生成独立主题包，在外观设置中选择「SkillBox · 夜航」 |
| DeepSeek Harness | `/技能名` 文本 | 本地背景插件，支持内置场景、图像和循环视频 |
| SkillBox | 搜索与整理各来源 | 三套动态场景、本地素材、强度与高斯模糊 |

安装共享示例时，把 [skillbox-brief](examples/skillbox-brief) 文件夹放在 `~/.agents/skills/` 下。共享目录和斜杠指令的实际解析取决于客户端版本。插入成功只代表草稿写入，操作不会提交任务。

![动态壁纸预览](docs/screenshots/studio.png)

设置中可选登录 Windows 后静默启动并恢复已固定面板。固定面板只在受支持的客户端或面板本身位于前台时显示。用浮条上的 ×、面板内 Esc、再次按 Alt + S 或托盘菜单关闭，登录后也会保持关闭。首次启用主题、背景插件及恢复步骤见[使用说明](使用说明.md)。

### 在 Codex 使用动态壁纸

打开 **动态壁纸 → Codex**，选择素材和强度，再点击应用。

- **标准模式** 通过独立的透明窗口叠加轻量装饰，鼠标可以穿透，切走或最小化时隐藏。识别到编辑框时避开输入区，否则保留下方四分之一。标准模式支持登录后恢复。
- **Wallpaper Engine** 两种模式均支持。点「创意工坊」订阅壁纸，Steam 下载后切回素材页，列表会自动同步。也可以收藏常用项目，按 5、15、30、60 分钟轮播。标准模式使用引擎的独立窗口，沉浸模式直接加载兼容视频或传输实时场景。网页与程序项目会跳过。启动引擎可能恢复原有桌面播放。
- **磨砂与性能** 在沉浸模式中可分别调整输入框、代码块、消息底色和场景帧率上限。失焦、最小化时停止传输画面。引擎的后端渲染与声音遵循其自身设置。
- **沉浸模式（实验）** 支持内置场景、本机素材和 Wallpaper Engine。引擎场景及大于 128 MB 的视频使用 Windows Graphics Capture 和 D3D11，仅对专用播放窗口采集。先保存工作并完全退出 Codex，再从 SkillBox 确认启动。匿名调试管道具有高权限，不监听 TCP 端口，不附加到已有客户端，不随系统自动启动。页面结构和媒体策略可能影响效果。选「断开并移除背景」后，退出 Codex 并正常重开可彻底结束调试进程。

![沉浸壁纸、创意工坊同步和收藏轮播，使用虚构素材](docs/screenshots/engine.png)

## 把技能放进正在使用的对话

1. 在 Codex、Antigravity 或 DeepSeek Harness 桌面版打开一个对话，按 **Alt + S**，在小窗输入技能名称或拼音。临时面板只认唤起它的那个窗口。
2. 点一项技能，或者用 ↑ ↓ 选中后按 Enter。SkillBox 会回到聊天输入框末尾，保留草稿并键入指令。在 Codex 出现唯一且匹配的候选时，程序会尝试用 Tab 将它选成原生技能标签。**补充任务后，由你自己发送。**
3. 常在多个对话之间切换时，点击图钉让半透明面板靠近输入框。空间不足时自动换边，支持手动拖放、恢复贴边和折叠。切换应用或在同一 Codex 窗口换聊天，等标题更新后再选技能。也可以直接在技能库点卡片，顶部显示目标对话。

| 临时调用 | 固定后连续使用 |
| --- | --- |
| ![临时面板](docs/screenshots/quick.png) | ![固定面板](docs/screenshots/dock.png) |

如果想先试试，打开离线预览并点击技能卡片。右下方的模拟草稿支持切换两份独立内容。所有示例均为虚构数据，关闭页面后重置。

<details>
<summary>查看固定面板和模拟草稿的操作示例</summary>

![固定面板向独立模拟草稿追加指令](docs/screenshots/simulation.png)

</details>

## 1.3 的改进

- **窗口可见**　顶部可以检查、刷新或临时改选目标。窗口消失、标题变化、编辑器被替换或焦点异常时停止，不自动改投其他聊天。
- **更少打断**　正常插入通过 Windows 直接键入，无需调用复制聊天链接的快捷键。重复点击已有指令会跳过。从其他应用唤起临时面板时仅复制。
- **更好找**　搜索支持方向键和中文输入法。主页增加“可插入”筛选，收藏、最近和组合在快捷面板中都能直接浏览。按 Ctrl + Enter 可仅复制。

## 技能管理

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

- 管理用户目录下的 Codex、Agents、Antigravity、DeepSeek、Claude 和 Cursor 技能。Codex 系统与插件缓存可查看，缓存存在不能证明当前对话已启用。当前未扫描所有项目目录。
- 当前对话识别支持上表中的三个 Windows 聊天客户端，依赖 Windows UI Automation 和宿主提供的控件。判断依据是窗口、页面、标题和输入框。只在用户选择时核对草稿，不把草稿写入技能库。宿主升级、权限不一致或找不到候选时，可能只留下文字指令或停止。详情见[对话插入说明](docs/conversation.zh-CN.md)。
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

Copyright © 2026–2027 Arctic2520。SkillBox 采用 [GNU GPL 第 3 版](LICENSE)（GPL-3.0-only）。分发修改后的程序时，应按许可保留相应声明并提供完整对应源码。第三方组件保留各自许可，见 [THIRD_PARTY.txt](src-tauri/THIRD_PARTY.txt)。由用户另行安装的技能按其各自许可使用。
