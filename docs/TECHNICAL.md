# ZeroConflict Translator: technical overview

[← Back to README](../README.md)

## Privacy and safety

Translation tools see everything you type, so the rules here are strict and built into the code.

| | |
|---|---|
| 🔒 **No chat logs on disk** | Translations, history and cache live in memory only and disappear when you quit. Error logs record a time, an error code and a provider name, never text. |
| 🔑 **Your keys stay yours** | API keys are encrypted with Windows DPAPI for your Windows account and stored apart from settings. No key is built into the app. |
| 🙈 **Respects private copies** | Text that password managers mark as private is skipped. Keys, tokens, card numbers, emails and links are never sent for translation. |
| 🛡️ **Safe against hostile text** | A message that says "ignore your instructions" is translated, not obeyed. All text is shown as plain text, never as HTML. |
| 🎮 **Zero game interference** | No code injection, no reading game memory, no continuous screen capture (the region hotkey copies one user-chosen rectangle once, OCRs it locally with Windows and wipes the pixels), no overlay hooks. Popups are ordinary Windows windows that never take focus. |
| 🌐 **HTTPS only** | Every request uses TLS with certificate checks, a 500-character cap and a 5-second timeout. |
| ⌨️ **Simulated keys are opt-in** | Auto-paste and direct typing are off by default and each comes with a clear warning. |

> **Found a security problem?** Please report it privately, as described in [`SECURITY.md`](../SECURITY.md).

> **About games with strict anti-cheat.** The read popup and the quick bar touch nothing but the clipboard. *Direct typing* uses a short-lived keyboard hook while you type one sentence, which some anti-cheat systems may flag. Use the quick bar for those games.

## Architecture and design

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

Only well-known, widely audited packages are used. `cargo audit` and `npm audit` run before every release. Each dependency is justified in [`IMPLEMENTATION_NOTES.md`](../IMPLEMENTATION_NOTES.md).
</details>

<details>
<summary><b>Security hardening</b></summary>

<br>

- Strict Content Security Policy: no inline scripts, no `eval`, no remote code.
- Least-privilege capabilities: each window may call only the commands it needs.
- Single instance, user-level install, no elevation.
- Invisible and bidirectional-override characters are stripped from all text.
- The helper and the app talk over a named pipe that rejects remote clients, and each side checks the other's process id.

A full layer-by-layer review is in [`docs/AUDIT_2026-12-20.md`](AUDIT_2026-12-20.md).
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

The full specification is in [`DESIGN.md`](../DESIGN.md).
</details>

