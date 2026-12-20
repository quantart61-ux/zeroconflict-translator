<div align="center">

[English](README.md) · [Tiếng Việt](README.vi.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

<img src="docs/assets/hero.svg" alt="ZeroConflict Translator：用你的语言输入，用对方的语言发送" width="100%">

<br>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-38BDF8?style=flat-square&labelColor=161922)](#下载)
[![License](https://img.shields.io/badge/license-source%20available-9CA3AF?style=flat-square&labelColor=161922)](LICENSE)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="下载 Windows 版" height="64"></a>

<br><br>

**[使用方法](#使用方法)** · **[截图](#截图)** · **[功能](#功能)** · **[隐私](#隐私与安全)** · **[下载](#下载)**

</div>

---

## 不用再在翻译网页之间来回复制粘贴

你看到一条韩语消息，复制，切到翻译网页，粘贴，阅读，写回复，再翻译回去，复制，切回来，粘贴。每次都是这样。

**ZeroConflict Translator 帮你省掉这一整套流程。** 它安静地待在 Windows 系统托盘里，在你正在使用的任何应用上工作：Discord、Zalo、Slack、浏览器、邮件、PDF，或者游戏的聊天框。

- **阅读：** 选中消息，**快速按两次 Ctrl+C**。译文会出现在一个小弹窗里，从不挡你的路。
- **书写：** 按 **Ctrl+Alt+T**，用你的语言输入，按 **Enter**。译文已经在剪贴板里，直接 **Ctrl+V** 即可。
- **直接输入** *（实验功能，面向越南语用户）*：在任意输入框按 **Ctrl+Shift+G** 并输入越南语，英文句子随按键实时生成，按 Enter 即输入到框中。

你只需要阅读和书写自己的语言，其余的交给应用。

> **支持的语言（v0.1）：** Tiếng Việt · English · 简体中文 · 繁體中文 · 한국어

## 使用方法

| | 你的操作 | 你得到 |
|---|---|---|
| 📖 **阅读** | 选中文字，按 `Ctrl+C` `Ctrl+C` | 显示译文的小弹窗，几秒后自动消失。不抢键盘，不挡鼠标。 |
| ✍️ **书写** | `Ctrl+Alt+T`，输入，`Enter` | 译文在剪贴板中，用 `Ctrl+V` 粘贴到任何地方。 |
| 🔁 **回复** | 无需额外操作 | 快捷栏记得你在和谁聊天：读完韩语消息后，就用韩语回复。按 `Tab` 切换语言。 |
| ⚡ **直接输入** | 在输入框按 `Ctrl+Shift+G` | 输入越南语时实时预览英文，按 `Enter` 输入进去。默认关闭。 |

### 中文输入法也没问题

你照常使用 Windows 输入法（微软拼音、五笔、注音、仓颉……）在快捷栏中输入。快捷栏会等你从候选列表中选好字，所以按 Enter 不会发出打了一半的词。

“直接输入”目前只支持越南语：它在 Windows 输入法把按键变成文字之前读取按键，所以看不到拼音或注音的输入过程。中文用户请使用 `Ctrl+Alt+T` 快捷栏，它在任何应用中都能配合你的输入法。

## 截图

<table>
<tr>
<td width="50%"><img src="docs/assets/screenshots/read-toast.png" alt="阅读韩语消息：弹窗显示越南语译文"><br><sub><b>阅读。</b>把韩语消息复制两次，译文出现在右上角。</sub></td>
<td width="50%"><img src="docs/assets/screenshots/quick-bar-copied.png" alt="快捷栏：越南语句子变成韩语并复制到剪贴板"><br><sub><b>书写。</b>在快捷栏输入，韩语回复已复制。</sub></td>
</tr>
<tr>
<td><img src="docs/assets/screenshots/direct-typing.png" alt="直接输入：输入越南语时英文句子实时生成"><br><sub><b>直接输入。</b>英文句子随每次按键更新。</sub></td>
<td><img src="docs/assets/screenshots/direct-typing-sent.png" alt="两条回复都已在聊天中发出"><br><sub><b>完成。</b>不离开聊天就发出了两条回复。</sub></td>
</tr>
<tr>
<td><img src="docs/assets/screenshots/settings-guide.png" alt="设置：内置使用指南"><br><sub><b>内置使用指南</b>，共 5 种语言，语言选择放在最前面。</sub></td>
<td><img src="docs/assets/screenshots/settings-connections.png" alt="设置：API 连接"><br><sub><b>你自己的连接</b>，最多 5 个，自动切换备用。</sub></td>
</tr>
</table>

## 功能

- **适用于所有应用。** 它读取剪贴板并显示自己的小窗口，所以不在乎你用的是什么程序。
- **双向翻译。** 用你的语言读外语消息，用对方的语言回复。
- **智能选择回复语言。** 快捷栏会跟随你最后读到的外语。按 `Tab` 在你选择的语言之间切换。
- **配合你的输入法。** 微软拼音、注音、仓颉、韩语输入法、Unikey 或 EVKey 都可以，Enter 不会发出打了一半的词。
- **5 种界面语言。** 首次启动跟随 Windows 的显示语言，内置指南的第一项就是语言选择。
- **最多 5 个连接，自动备用。** 一个密钥额度用完或出错时，下一个自动接上，并告诉你原因。
- **清楚的错误提示。** 超时、密钥错误、额度用完或断网都会用简单的话告诉你，从不默默失败。
- **小巧安静。** Rust 原生核心、一个托盘图标、2 MB 的安装包。除了剪贴板监听，后台不运行其他东西。

## 隐私与安全

| | |
|---|---|
| 🔒 **不在磁盘保存聊天记录** | 译文、历史和缓存只存在内存中，退出即消失。错误日志只记录时间、错误代码和服务名称，从不记录文字。 |
| 🔑 **你的密钥只属于你** | API 密钥用 Windows DPAPI 针对你的 Windows 账户加密，并与设置分开保存。应用不内置任何密钥。 |
| 🙈 **尊重私密内容** | 密码管理器标记为私密的内容会被跳过。密钥、令牌、银行卡号、邮箱和链接永远不会被发送翻译。 |
| 🛡️ **不受恶意文本操控** | 写着“忽略你的指令”的消息只会被翻译，不会被执行。所有文字都以纯文本显示，从不作为 HTML。 |
| 🎮 **不干扰游戏** | 不注入代码、不读取游戏内存、不截屏、不挂钩图形。弹窗是普通的 Windows 窗口，从不抢焦点。 |
| 🌐 **只用 HTTPS** | 每个请求都使用带证书校验的 TLS，限制 500 个字符和 5 秒超时。 |
| ⌨️ **模拟按键需手动开启** | 自动粘贴和直接输入默认关闭，并各有明确警告。 |

> **发现安全问题？** 请按照 [`SECURITY.md`](SECURITY.md) 的说明私下报告。

## 自带密钥

应用不转卖翻译服务。你连接自己喜欢的服务，并直接向该服务付费（很多服务有免费额度）。

| 连接 | 说明 |
|---|---|
| **Gemini** *（推荐）* | Google AI Studio 的免费密钥，默认使用快速的 `flash-lite` 模型。 |
| **OpenRouter** · **OmniRoute** · 任何 **OpenAI 兼容** API | 一个密钥，多个模型。 |
| **DeepL** | 传统机器翻译。 |
| **Google Cloud Translation** | 传统机器翻译。 |
| **Mock** | 演示模式，无需密钥，不联网。 |

## 下载

1. 从 **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** 下载安装包。
2. 运行它。它只为你的用户账户安装，从不要求管理员权限。
3. 因为 v0.1 安装包还没有代码签名，Windows SmartScreen 可能会提示未知发布者。点击 **More info → Run anyway**（更多信息 → 仍要运行）。
4. 首次启动时设置窗口会以 Windows 的语言显示（可在 **使用指南** 的第一张卡片中更改）。在 **翻译与 API** 中添加一个连接即可使用。
5. 应用待在时钟旁边的系统托盘中。设置中应用名称下方的 **运行中 / 已暂停** 按钮用于开启或关闭对复制文字的翻译；关闭窗口不会退出应用（右键托盘图标 → **退出**）。

**系统要求：** Windows 10 或 11（x64），需要 Microsoft Edge WebView2（Windows 已自带）。

### 快捷键

| 操作 | 默认 |
|---|---|
| 翻译刚复制的内容 | 快速按两次 `Ctrl+C` |
| 打开快捷栏 | `Ctrl+Alt+T` |
| 即使词库认识整句也用 AI 翻译 | 在快捷栏中按 `Shift+Enter` |
| 切换目标语言 | 在快捷栏中按 `Tab` |
| 直接输入到应用 *（开启后）* | `Ctrl+Shift+G` |
| 暂停 / 继续翻译复制的内容 | `Ctrl+Alt+P`，或在设置中点击 **运行中 / 已暂停** |
| 取消 | `Esc` |

## 技术与设计

核心使用 Tauri 2 + Rust，界面使用 React 19 + TypeScript，Windows 接口使用微软官方的 `windows` crate。核心逻辑（`core/`）不调用 Windows 并有完整测试；所有翻译服务都在同一个接口之后；直接输入只在你开启时于独立进程中运行。界面采用 **Dark Glass** 风格：柔和深色、不用霓虹、不用重度模糊，字体覆盖越南语声调、中文和韩文。

架构、依赖、安全层和配色的详细说明请见[英文版](README.md#technology-and-design)。

## 路线图

- [x] **v0.1** 5 种语言的阅读和书写、5 种界面语言、离线即时预览（越南语 → 英语）、5 个连接自动备用、直接输入（实验功能，Telex 或 VNI）
- [ ] 为更多语言提供直接输入（它在 Windows 输入法之前读取按键，中文和韩文需要先有自己的引擎）
- [ ] 离线引擎支持更多语言
- [ ] 一键翻译屏幕上的一个区域，用于不能选中文字的应用（始终由你触发，绝不持续运行）
- [ ] 签名安装包和自动更新
- [ ] 可选的托管方案，无需自己的密钥

## 常见问题

<details>
<summary><b>免费吗？</b></summary>
<br>
0.x 版本是供个人使用的免费试用版，以后的版本可能收费。翻译服务的费用始终由你通过自己的密钥直接支付给该服务。
</details>

<details>
<summary><b>会导致游戏封号吗？</b></summary>
<br>
阅读弹窗和快捷栏只使用剪贴板和自己的窗口，和把文字复制到其他应用一样。直接输入会安装一个短时的键盘钩子，严格的反作弊系统可能不喜欢，所以默认关闭。是否在游戏中使用由你决定。
</details>

<details>
<summary><b>我的文字会被发送到哪里？</b></summary>
<br>
只会在你请求翻译时，通过 HTTPS 发送给你连接的翻译服务。磁盘上不保存任何内容。离线预览完全不联网。
</details>

<details>
<summary><b>为什么弹窗不显示在全屏游戏上方？</b></summary>
<br>
应用从不挂钩游戏的图形，所以无法在独占全屏上绘制。请把游戏切换为无边框窗口模式。
</details>

## 许可

Copyright © 2026 quantart61-ux. 保留所有权利。

这是**源代码可见的专有软件**，不是开源软件。你可以将官方安装包用于个人用途并阅读代码，但不得复制、修改、再分发、转售或逆向工程。完整条款见 [`LICENSE`](LICENSE)（以英文版为准）。

<div align="center">
<br>
<sub>献给每天跨语言交流的每一个人。</sub>
</div>
