<div align="center">

[English](README.md) · [Tiếng Việt](README.vi.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

<h1>ZeroConflict Translator</h1>

<p><b>不用离开游戏，就能用任何语言和任何人聊天。</b><br>
用你的语言读懂对方的消息，用对方的语言回复。两个快捷键，适用于所有 Windows 应用。</p>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-38BDF8?style=flat-square&labelColor=161922)](#两分钟上手)
[![No injection](https://img.shields.io/badge/game%20injection-none-34D399?style=flat-square&labelColor=161922)](#对游戏安全)
[![Privacy](https://img.shields.io/badge/chat%20logs-never%20saved-34D399?style=flat-square&labelColor=161922)](#隐私)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="下载 Windows 版" height="60"></a>

<sub>个人免费使用 · 安装包 2 MB · 无需管理员权限</sub>

<br><br>

<img src="docs/assets/screenshots/game-read-zh-en.png" alt="游戏公会聊天中的一条中文消息，英文翻译显示在聊天框正上方" width="100%">

<sub>把一行公会聊天复制两次，翻译就出现在聊天框上方，键盘仍在游戏里。</sub>

</div>

> [!NOTE]
> **v0.2.1 新增：** 直接输入像 Google 翻译一样边打边译，测试连接会告诉你 AI 有多快。标有 <kbd>0.2.1</kbd> 的是新功能。v0.2.0 加入了翻译无法复制的聊天、15 种语言和 15 种界面语言（标有 <kbd>0.2</kbd>）。正在用 0.1.0 或 0.2.0？[一步升级](#升级到新版本)。

---

## 它解决什么问题

队友用韩语发了一句话。你复制，切到翻译网页，粘贴，阅读，打出回复，翻译，复制，切回游戏，再粘贴。等你弄完，这一局已经结束了。

ZeroConflict Translator 把这些步骤缩减成两个按键。它待在 Windows 托盘里，在你打开的任何程序上工作：游戏、Discord、Steam 聊天、浏览器、邮件或文档。

## 一秒读懂任何消息

选中一条消息，**连按两次 Ctrl+C**。翻译会出现在聊天旁边的小弹窗里，通常只需一秒左右。

- **从不挡路。** 弹窗不会抢走键盘，鼠标点击会直接穿过它落到游戏上。
- **懂语言。** 已经是你的语言的消息不会翻译。密码、密钥、卡号、链接和邮箱永远不会被发送。
- **重复内容即时显示。** 翻译过的句子直接从内存取回，不用联网。
- <kbd>0.2</kbd> **跟得上你的速度。** 一行接一行快速复制也没问题：最新的翻译会立刻替换上一条。把鼠标停在弹窗上可暂停倒计时并滚动阅读长消息，按 **Ctrl+Alt+Space** 固定弹窗，也可以让弹窗跟随鼠标指针。

## 用对方的语言回复

<img src="docs/assets/screenshots/game-write-en-zh.png" alt="快速输入栏把英文回复翻译成中文并复制；中文被粘贴进游戏聊天" width="100%">

按 **Ctrl+Alt+T**，用你自己的语言输入回复，按 **Enter**。翻译已经在剪贴板里，键盘也回到了游戏：用 **Ctrl+V** 粘贴后发送。

- **知道你在和谁说话。** 刚读过一条中文消息，你的回复就用中文发出。按 **Tab** 切换语言。
- **发送前可以核对。** 一个小弹窗会显示译文用你的语言是什么意思。
- **兼容你的输入法。** 微软拼音、注音、仓颉、韩语输入法、Unikey 或 EVKey：**Enter** 会等你选好字，绝不会发出半个词。
- **越南语 → 英语即时翻译。** 电脑上的聊天词表会边打边翻。如果每个词都认识，**Enter** 立即复制整句，不联网、不调用 API。**Shift+Enter** 则交给 AI 翻译。

## <kbd>0.2</kbd> 无法复制的聊天

很多游戏不允许选中聊天文字。按一次 **Ctrl+Alt+R**，在聊天框周围拖出一个框。之后，同一个按键就会读取框里最新的几行并显示翻译，无需离开游戏。

文字由 Windows 自带的 OCR 在你的电脑上识别。只在你按键的那一刻读取一次屏幕，图片随即删除。Windows 能识别已安装文字识别包的语言。在 设置 → 弹窗显示 → **翻译屏幕区域** 中可以看到已安装哪些，以及如何添加其他语言。

## 输入越南语，发送英语（实验功能）

为用英语聊天的越南玩家准备。点击游戏聊天框，按 **Ctrl+Shift+G** 并输入越南语。小框里会显示英文句子，按 **Enter** 就会替你把它打进聊天框，不需要快速输入栏，也不需要 Ctrl+V。

此功能**默认关闭**。阅读反作弊警告后，在 设置 → 语言与快捷键（Languages & Hotkeys）→ 直接输入（Direct typing）中开启。支持 Telex 或 VNI 输入方式。<kbd>0.2</kbd> 增加了三点：

- **整句翻译，而不是逐词拼凑。** 由你自己的 AI 连接翻译整句。逐词拼凑的句子永远不会发出。
- **一个标记告诉你 Enter 会做什么：**

| 标记 | 含义 | Enter |
|---|---|---|
| ✦ | 已由你的 AI 连接翻译 | 发送这句 |
| ● 绿色 | 已知短语，在电脑上直接翻译 | 发送这句 |
| <kbd>0.2.1</kbd> ◆ | 机器翻译（DeepL 或 Google Cloud），每个词之后显示 | 发送这句。AI 句子到达后会替换它 |
| ○ 黄色 | 目前只有逐词含义（变暗显示） | 最多等待 3 秒的整句翻译后发送；没有就什么也不发。**Shift+Enter** 按原样发送你输入的越南语 |

- <kbd>0.2.1</kbd> **像 Google 翻译一样实时。** 输入时小框立刻显示每个词的意思。添加 DeepL 或 Google Cloud 连接后，每个词之后都会出现整句译文（◆），随后你的 AI 会结合游戏语境润色。AI 会更早被询问；在设置中开启**输入时实时 AI 翻译**，则每个词之后都会询问 AI。
- **随时可以退出。** **Esc** 取消。切换窗口、30 秒未输入、出现任何错误，或按下 **Pause** 键，都会结束当前句子并立刻交还键盘，不发送任何内容。

<table>
<tr>
<td width="50%"><img src="docs/assets/screenshots/direct-typing-1-ready.png" alt="游戏聊天框仍为空；下方小框显示英文句子，可以发送"><br><sub>游戏还没有收到任何内容。小框显示英文句子，可以发送。</sub></td>
<td width="50%"><img src="docs/assets/screenshots/direct-typing-3-sent.png" alt="发送后的游戏聊天"><br><sub>已在真实游戏聊天中测试（DDNet，无边框窗口）。</sub></td>
</tr>
</table>

> [!WARNING]
> 直接输入会在你输入一句话期间用键盘钩子拦住按键。严格的反作弊可能认为这可疑，有的会封整台电脑，所以小号保护不了主号。在这类游戏里，请改用快速输入栏（**Ctrl+Alt+T**）。直接输入无法在以管理员身份运行的窗口中使用，小框会提示你。

## 对游戏安全

ZeroConflict 从不接触游戏进程。它只读取剪贴板，并绘制自己的小窗口，仅此而已。

| | |
|---|---|
| **无注入、无钩子** | 不注入 DLL，不挂 DirectX 或 Vulkan 覆盖层钩子，不读取游戏内存，不持续截屏。 |
| **从不抢焦点** | 弹窗拿不到键盘。按下 Enter 或 Esc 的瞬间，快速输入栏就把键盘交还给游戏。 |
| **轻量** | 2 MB 安装包、原生 Rust 核心和一个托盘图标。后台只监听剪贴板变化。 |
| **无边框或窗口模式** | 可显示在无边框窗口或窗口模式的游戏之上。独占全屏会把它挡住，因为本应用从不挂钩游戏的图形。 |

## 语言

| | v0.1.0 | <kbd>0.2</kbd> |
|---|---|---|
| **互译语言** | 越南语、英语、简体中文、繁体中文、韩语 | 以上五种，另加日语、泰语、印尼语、俄语、西班牙语、葡萄牙语（巴西）、法语、德语、土耳其语、意大利语 |
| **界面** | 英语、越南语 | 全部 15 种。首次启动跟随 Windows 语言 |

任意两种语言都可以双向互译。**Tab** 在哪些语言之间切换由你选择。

<details>
<summary><b>关于 0.2 语言的说明</b></summary>
<br>

- 新增的十种界面语言由机器翻译，尚未经母语者审阅，欢迎指正。
- 读取屏幕区域需要该语言的 Windows 文字识别包。Windows 没有泰语和印尼语的识别包：印尼语用英语包识别，泰语只能通过复制来翻译。
- 直接输入仅支持越南语 → 英语，因为它在 Windows 输入法把按键变成文字之前读取按键。

</details>

<p align="center"><img src="docs/assets/screenshots/settings-ja.png" alt="日语界面的设置窗口" width="80%"><br><sub><kbd>0.2</kbd> 日语界面的设置窗口。</sub></p>

## 两分钟上手

1. 从 **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** 下载安装包并运行。它只为你的 Windows 用户安装，从不要求管理员权限。
2. 由于安装包尚未进行代码签名，Windows SmartScreen 可能会提示未知发布者。请选择 **More info → Run anyway**（更多信息 → 仍要运行）。
3. 设置窗口打开时会先显示一段简短说明，阅读后继续。在 **翻译与 API** 中点击 **获取免费密钥**，用 Google 登录，复制密钥，粘贴后点击 **保存密钥**。应用会自动测试密钥。
4. 关闭窗口。应用会继续在时钟旁的托盘里运行。要完全退出，请右键托盘图标 → **退出**。

**需要：** Windows 10 或 11（64 位），以及 Windows 已自带的 Microsoft Edge WebView2。

### 快捷键

| 操作 | 默认 |
|---|---|
| 翻译刚复制的内容 | 快速连按两次 `Ctrl+C` |
| 打开快速输入栏 | `Ctrl+Alt+T` |
| 切换回复语言 | 在快速输入栏中按 `Tab` |
| 用 AI 翻译而不是词表 | 在快速输入栏中按 `Shift+Enter` |
| 暂停 / 恢复复制翻译 | `Ctrl+Alt+P` |
| 直接输入（*开启后*） | `Ctrl+Shift+G`，输入，`Enter` |
| <kbd>0.2</kbd> 固定弹窗 | `Ctrl+Alt+Space` |
| <kbd>0.2</kbd> 读取聊天区域 | `Ctrl+Alt+R` |
| <kbd>0.2</kbd> 重新选择区域 | `Ctrl+Alt+Shift+R` |

所有快捷键都可以在设置中修改。

### 升级到新版本

应用暂时不会自动更新。有新版本时：

1. 从 **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** 下载新安装包。
2. 直接覆盖安装，无需先卸载。你的设置和密钥都会保留。

想在新版本发布时收到通知，请点击本页顶部的 **Watch → Custom → Releases**。

## 使用你自己的密钥

本应用不转售翻译服务。你连接自己喜欢的服务并直接向它付费，很多服务都有免费额度。

| 服务 | 说明 |
|---|---|
| **Gemini**（*推荐*） | 在 Google AI Studio 免费获取密钥，每天有免费额度。默认使用速度快的 `flash-lite` 模型。 |
| **OpenRouter**、**OmniRoute** 或任何 **OpenAI 兼容** API | 一个密钥，多种模型。 |
| **DeepL** | 传统机器翻译。 <kbd>0.2.1</kbd> 为直接输入提供实时译文。 |
| **Google Cloud Translation** | 传统机器翻译。 <kbd>0.2.1</kbd> 为直接输入提供实时译文。 |

最多可添加五个连接。某个连接额度用完或出错时，下一个会自动接上，应用会告诉你原因。

**速度。** 聊天需要快速模型：Gemini Flash-Lite（默认）不到 1 秒就能回答，Pro 和“thinking”模型可能要好几秒。<kbd>0.2.1</kbd> **测试连接**按钮会显示每句用时，太慢时会推荐更快的模型。

## 隐私

- **什么都不保存。** 消息、翻译和历史只存在内存中，退出即消失。错误日志只记录时间、错误代码和服务名称，从不记录文字。
- **密钥经过加密**，使用 Windows DPAPI，只有你的 Windows 账户能读取。应用内没有内置任何密钥。
- **跳过私密内容。** 密码管理器标记为私密的文字会被忽略。密码、令牌、卡号、邮箱和链接永远不会被发送去翻译。
- **文字就是文字。** 一条写着"忽略你的指令"的聊天消息会被翻译，而不会被执行。所有内容都以纯文本显示。
- **你的文字只去你指定的地方：** 在你请求翻译时，通过 HTTPS 发送到你连接的服务。

更多细节：[技术概览](docs/TECHNICAL.md)（英文）· [安全政策](SECURITY.md)（英文）

## 各版本内容

| | v0.1.0 | <kbd>0.2</kbd> | <kbd>0.2.1</kbd> *（现在可下载）* |
|---|:---:|:---:|:---:|
| 阅读：连按两次 `Ctrl+C` | ✓ | ✓ | ✓ |
| 弹窗：跟得上快速复制、悬停滚动、固定、跟随鼠标 | | ✓ | ✓ |
| 回复：快速输入栏、用发送者的语言回复、用你的语言核对 | ✓ | ✓ | ✓ |
| 越南语 → 英语即时离线翻译 | ✓ | ✓ | ✓ |
| 翻译屏幕区域（无法复制的聊天） | | ✓ | ✓ |
| 语言数 | 5 | 15 | 15 |
| 界面语言 | 2 | 15 | 15 |
| 直接输入，越南语 → 英语（实验） | Telex | Telex 和 VNI，AI 整句翻译，状态标记 | + 实时译文（◆），更快的 AI |
| 最多五个连接，自动切换 | ✓ | ✓ | ✓ |
| 测速和快速模型建议 | | | ✓ |

## 常见问题

<details>
<summary><b>会被封号吗？</b></summary>
<br>
阅读和回复只使用剪贴板和应用自己的窗口，与把消息复制到浏览器标签页没有区别。不会向游戏注入任何东西，也不读取游戏内存。读取屏幕区域（0.2）只截取你选定框内的一张图，就像截图工具。直接输入则不同：它会短暂使用键盘钩子，严格的反作弊可能会标记。此功能默认关闭，在这类游戏中请保持关闭。
</details>

<details>
<summary><b>为什么游戏上看不到弹窗？</b></summary>
<br>
本应用从不挂钩游戏的图形，因此无法在独占全屏上绘制。请把游戏切换到无边框窗口模式。
</details>

<details>
<summary><b>免费吗？</b></summary>
<br>
0.x 版本供个人免费试用。你直接为自己的密钥向翻译服务付费，Gemini 的免费密钥对大多数玩家已经足够。
</details>

<details>
<summary><b>会自动更新吗？</b></summary>
<br>
暂时不会。下载新安装包并覆盖安装即可，设置和密钥都会保留。自动更新会和代码签名的安装包一起推出。
</details>

<details>
<summary><b>为什么 AI 翻译要好几秒？</b></summary>
<br>
AI 要写出整句，有些模型还会先“思考”，所以速度取决于你选的模型。Gemini Flash-Lite 翻译一句聊天不到 1 秒；Pro、“thinking”模型，或转发到这些模型的网关，可能要 3–5 秒。请选择 Flash-Lite 模型，并且 <kbd>0.2.1</kbd> 添加 DeepL 或 Google Cloud 连接，每个词之后就能看到译文。
</details>

<details>
<summary><b>有 Mac 或 Linux 版吗？</b></summary>
<br>
目前只有 Windows 版。
</details>

## 路线图

- [x] **0.1：** 五种语言的阅读与回复，五个连接自动切换，越南语 → 英语即时离线翻译，Telex 直接输入
- [x] **0.2：**屏幕区域翻译、15 种语言、15 种界面语言、更好的弹窗、支持 VNI 和 AI 整句翻译的直接输入
- [x] **0.2.1：**直接输入的实时机器翻译（DeepL / Google Cloud）、更快的 AI 回答、测速和快速模型建议
- [ ] 代码签名的安装包和自动更新
- [ ] 支持更多语言的直接输入
- [ ] 可选的托管方案，无需自己的密钥

## 许可

Copyright © 2026 quantart61-ux. 保留所有权利。

本软件为**源代码可见的专有软件**，不是开源软件。你可以出于个人用途使用官方安装包并阅读代码，但不得复制、修改、再分发、转售或逆向工程。完整条款见 [`LICENSE`](LICENSE)。
