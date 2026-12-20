<div align="center">

[English](README.md) · [Tiếng Việt](README.vi.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

<h1>ZeroConflict Translator</h1>

<p><b>PC 游戏实时聊天翻译。</b><br>
用对方的语言读懂队友，用你的语言回复，无需离开游戏。</p>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-C9A75A?style=flat-square&labelColor=141B33)](#开始使用)
[![Anti-cheat](https://img.shields.io/badge/game%20injection-none-34D399?style=flat-square&labelColor=141B33)](#为游戏而做)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="下载 Windows 版" height="60"></a>

<br><br>

<img src="docs/assets/screenshots/game-read-zh-en.png" alt="游戏聊天框里的中文公会消息，英文译文显示在聊天框上方的弹窗中" width="100%">

<sub>把公会聊天的一行复制两次，译文就出现在聊天框上方，游戏不会失去焦点。</sub>

</div>

---

## 一秒读懂任何聊天

选中消息，按两次 **Ctrl+C**。大约一秒后，译文出现在聊天框旁的小弹窗里。

- **快。** 复制后弹窗立即确认，译文一到就显示。重复的句子直接从内存取出，瞬间显示。
- **跟得上你。** 读多快就复制多快：最新的译文总是立刻替换上一条。
- **长消息。** 把鼠标移到弹窗上，倒计时停止，可以滚动阅读全文。按 **Ctrl+Alt+Space** 固定弹窗，读完再放开。
- **自定义布局。** 把弹窗放在游戏聊天框旁边，或让它跟随鼠标指针。

## 用对方的语言回复

<img src="docs/assets/screenshots/game-write-en-zh.png" alt="快捷输入栏把英文回复翻译成中文并复制，中文被粘贴到游戏聊天框" width="100%">

按 **Ctrl+Alt+T**，用你的语言输入回复，按 **Enter**。译文已在剪贴板中，焦点也回到了游戏：用 **Ctrl+V** 粘贴并发送。

输入栏记得你在和谁聊天。刚读过中文消息，它就用中文回复；按 **Tab** 切换语言。支持所有 Windows 输入法（拼音、注音、仓颉、韩文、越南文），所以 **Enter** 永远不会只发出半个词。

## 无法复制的聊天

有些游戏不允许选中聊天文字。按一次 **Ctrl+Alt+R**，拖动框选聊天框。之后同一个键会用 Windows 内置的文字识别读取框内最新的几行并显示译文，无需离开游戏。

只有在你按键的那一刻才读取屏幕，从不连续读取，图像随即删除。Windows 能识别已安装文字识别包的语言；设置 → 屏幕区域会显示你已有的语言以及如何添加其他语言。

## 为游戏而做

ZeroConflict 从不接触游戏进程。它只读取剪贴板，并绘制自己的小窗口。

| | |
|---|---|
| **不注入，不挂钩** | 没有 DLL，没有 DirectX/Vulkan 覆盖层钩子，不读内存，不连续截屏（区域键只截取一次你选定的框，和截图工具一样）。 |
| **不抢焦点** | 弹窗不会接收键盘输入。鼠标点击会穿过弹窗到达游戏，只有在你把指针停在弹窗上滚动时除外。 |
| **轻量** | 2 MB 安装包，原生 Rust 核心，一个托盘图标。后台只运行一个剪贴板监听。 |
| **无边框或窗口模式** | 可显示在无边框窗口或窗口模式的游戏上方。 |

> **关于反作弊。** 阅读和快捷输入栏只使用剪贴板，就像把文字复制到其他应用。可选的“直接输入”模式（越南语，默认关闭）会使用短时键盘钩子，严格的反作弊系统可能会标记；在这类游戏中请保持关闭。

游戏之外同样好用：Discord、Steam 聊天、浏览器、邮件、文档。

## 语言

英语 · 简体中文 · 繁体中文 · 韩语 · 越南语。任意组合，双向翻译。界面支持全部五种语言，首次启动跟随 Windows 语言。

## 开始使用

1. 从 **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** 下载安装包并运行。只为当前用户安装，不需要管理员权限。
2. 安装包尚未代码签名，Windows SmartScreen 可能会提示新发布者。选择 **More info → Run anyway**。
3. 在设置窗口中选择语言并添加翻译连接（见下文）。之后应用常驻在时钟旁的托盘中。

| 操作 | 默认快捷键 |
|---|---|
| 翻译复制的文字 | 按两次 `Ctrl+C` |
| 回复（快捷输入栏） | `Ctrl+Alt+T`，输入，`Enter` |
| 切换回复语言 | 输入栏中按 `Tab` |
| 固定弹窗 | `Ctrl+Alt+Space` |
| 读取聊天区域 | `Ctrl+Alt+R` |
| 选择新区域 | `Ctrl+Alt+Shift+R` |
| 暂停 / 继续 | `Ctrl+Alt+P` |

所有快捷键都可在设置中修改。

## 使用你自己的密钥

你连接自己喜欢的翻译服务并直接向其付费，很多服务有免费额度。最多可添加五个连接：一个额度用完或出错时，下一个自动接替，应用会告诉你原因。

**Gemini**（推荐，可在 Google AI Studio 免费获取密钥）· **OpenRouter** 及任何 **OpenAI 兼容** API · **DeepL** · **Google Cloud Translation**

## 隐私

- **什么都不保存。** 消息、译文和历史只在内存中，退出即消失。日志只有错误代码和时间，从不含文字。
- **密钥已加密**，使用绑定你账户的 Windows DPAPI。应用内不含任何密钥。
- **跳过私密内容。** 密码、令牌、卡号、邮箱和链接从不发送翻译。
- **文字只是文字。** 写着“忽略你的指令”的聊天消息会被翻译，而不会被执行。

详情：[技术概览](docs/TECHNICAL.md) · [安全政策](SECURITY.md)

## 常见问题

<details>
<summary><b>会被封号吗？</b></summary>
<br>
阅读和回复只使用剪贴板和应用自己的窗口，和把消息复制到浏览器标签页一样。不向游戏注入任何东西，也不读取游戏内存或屏幕。可选的直接输入模式默认关闭；在反作弊严格的游戏中请保持关闭。
</details>

<details>
<summary><b>为什么游戏上方看不到弹窗？</b></summary>
<br>
应用从不挂钩游戏的图形，所以无法显示在独占全屏之上。请把游戏切换为无边框窗口模式。
</details>

<details>
<summary><b>免费吗？</b></summary>
<br>
0.x 版本为个人免费试用版。你直接为自己的密钥向翻译服务付费。
</details>

<details>
<summary><b>我的文字会发到哪里？</b></summary>
<br>
只会通过 HTTPS 发送到你连接的翻译服务，并且只在你请求翻译时发送。
</details>

## 路线图

- 更多语言
- 签名安装包与自动更新
- 可选托管方案，无需自己的密钥

## 许可

Copyright © 2026 quantart61-ux。保留所有权利。源码可见的专有软件：你可以将官方安装包用于个人用途并阅读代码，但不得复制、修改、再分发或转售。以英文版 [`LICENSE`](LICENSE) 为准。
