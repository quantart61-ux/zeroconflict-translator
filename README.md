<div align="center">

**English** · [Tiếng Việt](README.vi.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

<img src="docs/assets/hero.svg" alt="ZeroConflict Translator: type in your language, send in theirs" width="100%">

<br>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-38BDF8?style=flat-square&labelColor=161922)](#download)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202%20%2B%20Rust-38BDF8?style=flat-square&labelColor=161922)](#technology-and-design)
[![Privacy](https://img.shields.io/badge/chat%20logs-never%20saved-34D399?style=flat-square&labelColor=161922)](#privacy-and-safety)
[![License](https://img.shields.io/badge/license-source%20available-9CA3AF?style=flat-square&labelColor=161922)](LICENSE)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="Download for Windows" height="64"></a>

<br><br>

**[How it works](#how-it-works)** · **[Screenshots](#screenshots)** · **[Features](#features)** · **[Privacy](#privacy-and-safety)** · **[Tech & design](#technology-and-design)** · **[Roadmap](#roadmap)**

</div>

---

## Stop copy-pasting into a translator tab

You read a message in Korean, copy it, switch to a translator, paste, read, write your answer, translate it back, copy, switch back, paste. Every single time.

**ZeroConflict Translator removes that loop.** It sits quietly in the Windows tray and works on top of whatever app you are in: Discord, Zalo, Slack, your browser, an email, a PDF, or a game's chat box.

- **Read:** select a message and press **Ctrl+C twice**. The translation appears in a small popup that never gets in your way.
- **Write:** press **Ctrl+Alt+T**, type in your own language, press **Enter**. The translation is on your clipboard, ready for **Ctrl+V**.
- **Type straight in** *(experimental, for Vietnamese typists)*: press **Ctrl+Shift+G** in any text box and type Vietnamese. The English sentence builds up as you type and goes into the box when you press Enter.

You only ever read and write your own language. The app handles the rest.

> **Supported languages (v0.1):** Vietnamese · English · Simplified Chinese · Traditional Chinese · Korean

## How it works

| | You do | You get |
|---|---|---|
| 📖 **Read** | Select text, press `Ctrl+C` `Ctrl+C` | A popup with the translation, gone in a few seconds. It never takes focus or blocks clicks. |
| ✍️ **Write** | `Ctrl+Alt+T`, type, `Enter` | The translation on your clipboard. Paste it anywhere with `Ctrl+V`. |
| 🔁 **Reply** | Nothing extra | The bar remembers who you are talking to: after a Korean message, it answers in Korean. `Tab` switches language. |
| ⚡ **Type straight in** | `Ctrl+Shift+G` in any text box | A live English preview while you type Vietnamese; `Enter` types it in. Off by default. |

## Screenshots

<table>
<tr>
<td width="50%"><img src="docs/assets/screenshots/read-toast.png" alt="Reading a Korean message: the popup shows the Vietnamese translation"><br><sub><b>Read.</b> Copy a Korean message twice, the Vietnamese meaning appears top right.</sub></td>
<td width="50%"><img src="docs/assets/screenshots/quick-bar-copied.png" alt="Quick bar: a Vietnamese sentence becomes Korean on the clipboard"><br><sub><b>Write.</b> Type Vietnamese in the quick bar, the Korean reply is copied.</sub></td>
</tr>
<tr>
<td><img src="docs/assets/screenshots/direct-typing.png" alt="Direct typing: an English preview builds up as you type Vietnamese"><br><sub><b>Type straight in.</b> The English sentence updates on every key.</sub></td>
<td><img src="docs/assets/screenshots/direct-typing-sent.png" alt="Both replies sent in the chat"><br><sub><b>Done.</b> Both replies sent without leaving the chat.</sub></td>
</tr>
<tr>
<td><img src="docs/assets/screenshots/settings-guide.png" alt="Settings: built-in guide"><br><sub><b>Built-in guide</b>, in five languages; the language picker comes first.</sub></td>
<td><img src="docs/assets/screenshots/settings-connections.png" alt="Settings: API connections"><br><sub><b>Your own connections</b>, up to five, with automatic fallback.</sub></td>
</tr>
</table>

## Features

- **Works in every app.** It reads the clipboard and shows its own small windows, so it does not care which program you are in.
- **Two-way.** Read foreign messages in your language and send replies in theirs.
- **Smart reply language.** The quick bar follows the last foreign language you read. `Tab` cycles through your chosen languages.
- **Instant offline preview.** For Vietnamese → English, a built-in chat word list shows the sentence as you type. If it knows every word, `Enter` copies at once: no network, no API call.
- **Telex and VNI built in.** Type `tooi ddang baanj` (Telex) or `to6i d9ang ba65n` (VNI) and it reads *tôi đang bận*, even without a Vietnamese keyboard. Words it cannot translate stay as you typed them.
- **Up to five connections, with fallback.** When one key runs out of quota or fails, the next one takes over, and the app tells you why.
- **Clear errors.** Timeouts, a bad key, an empty quota or no network are shown in plain words, never as silent failures.
- **Tiny and quiet.** Native Rust core, a tray icon, a 2 MB installer. Nothing runs in the background except a clipboard listener.
- **Works with your input method.** Microsoft Pinyin, Zhuyin, Cangjie, the Korean IME, Unikey or EVKey: the quick bar waits until you have picked your characters, so `Enter` never sends half a word.
- **Interface in five languages.** Vietnamese, English, Simplified Chinese, Traditional Chinese and Korean. The first launch follows your Windows language, and the language picker is the first thing in the built-in guide.

## Privacy and safety

Translation tools see everything you type, so the rules here are strict and built into the code.

| | |
|---|---|
| 🔒 **No chat logs on disk** | Translations, history and cache live in memory only and disappear when you quit. Error logs record a time, an error code and a provider name, never text. |
| 🔑 **Your keys stay yours** | API keys are encrypted with Windows DPAPI for your Windows account and stored apart from settings. No key is built into the app. |
| 🙈 **Respects private copies** | Text that password managers mark as private is skipped. Keys, tokens, card numbers, emails and links are never sent for translation. |
| 🛡️ **Safe against hostile text** | A message that says "ignore your instructions" is translated, not obeyed. All text is shown as plain text, never as HTML. |
| 🎮 **Zero game interference** | No code injection, no reading game memory, no screen capture, no overlay hooks. Popups are ordinary Windows windows that never take focus. |
| 🌐 **HTTPS only** | Every request uses TLS with certificate checks, a 500-character cap and a 5-second timeout. |
| ⌨️ **Simulated keys are opt-in** | Auto-paste and direct typing are off by default and each comes with a clear warning. |

> **Found a security problem?** Please report it privately, as described in [`SECURITY.md`](SECURITY.md).

> **About games with strict anti-cheat.** The read popup and the quick bar touch nothing but the clipboard. *Direct typing* uses a short-lived keyboard hook while you type one sentence, which some anti-cheat systems may flag. Use the quick bar for those games.

## Bring your own key

The app does not resell translation. You connect the service you prefer, and you pay that service directly (many have a free tier).

| Connection | Notes |
|---|---|
| **Gemini** *(recommended)* | Free key from Google AI Studio. Fast `flash-lite` model by default. |
| **OpenRouter** · **OmniRoute** · any **OpenAI-compatible** API | One key, many models. |
| **DeepL** | Classic machine translation. |
| **Google Cloud Translation** | Classic machine translation. |
| **Mock** | Demo mode, no key, no network. |

## Download

1. Download the installer from **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)**.
2. Run it. It installs for your user only and never asks for administrator rights.
3. Windows SmartScreen may warn about a new publisher, because the v0.1 installer is not code-signed yet. Click **More info → Run anyway**.
4. The settings window opens on first launch, in your Windows language (change it in the first card of the **Guide**). Add a connection under **Translation & API**, and you are ready.
5. The app lives in the tray, near the clock. The **Active / Paused** button under the app name in Settings turns translation of copied text on and off; closing the window does not quit the app (right-click the tray icon → **Quit**).

**Requirements:** Windows 10 or 11 (x64) with Microsoft Edge WebView2, which Windows already includes.

### Hotkeys

| Action | Default |
|---|---|
| Translate what you copied | `Ctrl+C` twice, quickly |
| Open the quick bar | `Ctrl+Alt+T` |
| Translate with AI even if the word list knows the sentence | `Shift+Enter` in the quick bar |
| Switch target language | `Tab` in the quick bar |
| Type straight into an app *(when turned on)* | `Ctrl+Shift+G` |
| Pause / resume translating what you copy | `Ctrl+Alt+P`, or click **Active / Paused** in Settings |
| Cancel | `Esc` |

## Technology and design

<details open>
<summary><b>Architecture</b></summary>

<br>

```mermaid
flowchart TB
    subgraph OS["Windows"]
        CB["Clipboard<br/>(event listener)"]
        HK["Global hotkeys"]
    end
    subgraph APP["ZeroConflict Translator (one process, user level)"]
        CORE["core/<br/>language detection · filters<br/>anti-loop guard · RAM cache"]
        SEC["security/<br/>DPAPI · sanitizer<br/>secret filter"]
        PROV["providers/<br/>Gemini · OpenAI-compatible<br/>DeepL · Google Cloud"]
        UI["windows/<br/>popup · quick bar · settings"]
    end
    HELPER["Direct-typing helper<br/>(separate process, opt-in)"]
    CB --> CORE
    HK --> UI
    UI --> CORE
    CORE --> SEC --> PROV -->|HTTPS| API[("Your translation API")]
    PROV --> UI
    HELPER <-->|"local named pipe<br/>(process-checked)"| CORE
```

- **`core/`** is pure logic with no Windows calls: script detection, routing, chat-prefix cleaning, sensitive-text filters, the clipboard anti-loop guard, and the in-memory cache and history. It has thorough unit tests.
- **`providers/`** puts every service behind one `TranslationProvider` trait. LLM prompts wrap the text in `<source_text>` tags so it is treated as data, never as instructions.
- **`platform/`** holds the Windows parts: the clipboard listener with privacy-format checks, hotkeys, window styles (click-through, never-focus popup), and multi-monitor placement.
- **`crates/ime-core`** is the instant offline engine: Telex decoding, a Vietnamese syllable checker, a chat word list and small grammar rules. It answers in microseconds.
- **`crates/win-input`** runs only in its own helper process when direct typing is on. Its keyboard hook exists only while you type one sentence and is removed on Enter, Esc, a focus change, 30 s idle or any error.
</details>

<details>
<summary><b>Stack and dependencies</b></summary>

<br>

| Layer | Choice | Why |
|---|---|---|
| Shell | **Tauri 2** | Native window control, small binaries, strict permissions per window |
| Core | **Rust 2024** | Memory safety and speed for clipboard and keyboard paths |
| Windows API | **`windows`** crate (Microsoft) | Official bindings, no third-party wrappers |
| UI | **React 19 · TypeScript · Vite** | Typed, fast, plain-text rendering only |
| Networking | **reqwest** (Windows TLS) | HTTPS with the system certificate checks |
| Secrets | **DPAPI + zeroize** | Keys encrypted at rest and wiped from memory after use |

Only well-known, widely audited packages are used. `cargo audit` and `npm audit` run before every release. Each dependency is justified in [`IMPLEMENTATION_NOTES.md`](IMPLEMENTATION_NOTES.md).
</details>

<details>
<summary><b>Security hardening</b></summary>

<br>

- Strict Content Security Policy: no inline scripts, no `eval`, no remote code.
- Least-privilege capabilities: each window may call only the commands it needs.
- Single instance, user-level install, no elevation.
- Invisible and bidirectional-override characters are stripped from all text.
- The helper and the app talk over a named pipe that rejects remote clients, and each side checks the other's process id.

A full layer-by-layer review is in [`docs/AUDIT_2026-12-20.md`](docs/AUDIT_2026-12-20.md).
</details>

<details>
<summary><b>Design system: Dark Glass</b></summary>

<br>

A calm dark interface that stays readable over any app, without heavy blur or neon.

| Token | Value | |
|---|---|---|
| Background | `#0F1117` | ![](https://img.shields.io/badge/-%20%20%20%20%20-0F1117?style=flat-square) |
| Surface | `#161922` | ![](https://img.shields.io/badge/-%20%20%20%20%20-161922?style=flat-square) |
| Raised surface | `#1D212D` | ![](https://img.shields.io/badge/-%20%20%20%20%20-1D212D?style=flat-square) |
| Accent (sky) | `#38BDF8` | ![](https://img.shields.io/badge/-%20%20%20%20%20-38BDF8?style=flat-square) |
| Success | `#34D399` | ![](https://img.shields.io/badge/-%20%20%20%20%20-34D399?style=flat-square) |
| Warning | `#FBBF24` | ![](https://img.shields.io/badge/-%20%20%20%20%20-FBBF24?style=flat-square) |
| Danger | `#F87171` | ![](https://img.shields.io/badge/-%20%20%20%20%20-F87171?style=flat-square) |
| Text | `#F3F4F6` / `#9CA3AF` | |

**Type:** Segoe UI Variable, with fallbacks that cover Vietnamese diacritics, Chinese and Korean (Inter, Microsoft YaHei UI, Microsoft JhengHei, Malgun Gothic). Code and hotkeys use Cascadia Code.

The full specification is in [`DESIGN.md`](DESIGN.md).
</details>

## Roadmap

- [x] **v0.1** Read and write in five languages, interface in five languages, instant offline Vietnamese → English, five connections with fallback, direct typing (experimental) with Telex or VNI
- [ ] Direct typing for more languages (it reads keys below the Windows input method, so Chinese and Korean need their own engine first)
- [ ] More languages for the offline engine
- [ ] One-shot screen region translation, for apps that do not let you select text (always triggered by you, never continuous)
- [ ] Signed installer and automatic updates
- [ ] Optional hosted plan, so you do not need your own key

## FAQ

<details>
<summary><b>Is it free?</b></summary>
<br>
Version 0.x is a free trial for personal use. Later versions may be paid. You always pay your translation service directly for your own key.
</details>

<details>
<summary><b>Can it get me banned in a game?</b></summary>
<br>
The read popup and the quick bar only use the clipboard and their own windows, the same as copying text into any other app. Direct typing installs a short-lived keyboard hook, which strict anti-cheat systems may dislike, so it is off by default. Whether to use it in a game is your call.
</details>

<details>
<summary><b>Does my text go anywhere?</b></summary>
<br>
Only to the translation service you connected, over HTTPS, and only when you ask for a translation. Nothing is stored on disk. The offline preview does not use the network at all.
</details>

<details>
<summary><b>Why does the popup not show over my fullscreen game?</b></summary>
<br>
The app never hooks into a game's graphics, so it cannot draw over Exclusive Fullscreen. Switch the game to Borderless Windowed.
</details>

## License

Copyright © 2026 quantart61-ux. All rights reserved.

This is **source-available, proprietary software**, not open source. You may use the official installers for personal use and read the code, but you may not copy, modify, redistribute, resell or reverse engineer it. See [`LICENSE`](LICENSE) for the full terms.

<div align="center">
<br>
<sub>Made for everyone who talks across languages every day.</sub>
</div>
