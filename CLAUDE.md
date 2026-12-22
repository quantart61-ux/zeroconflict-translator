Luôn đọc CLAUDE.md, DESIGN.md và SPEC.md trong thư mục dự án trước khi làm.

# CLAUDE.md — Zero-Conflict In-Game Translator (Tauri v2 / Windows-first)

## Mission
Build a lightweight, zero-injection, ultra-clean desktop translation overlay for gamers.
Phase 1 languages: Vietnamese (`vi`), English (`en`), Simplified Chinese (`zh-CN`), Traditional Chinese (`zh-TW`), Korean (`ko`).
Added 2026-12-22 (user request "thêm 10 ngôn ngữ phổ biến"): Japanese (`ja`), Thai (`th`), Indonesian (`id`), Russian (`ru`), Spanish (`es`), Brazilian Portuguese (`pt`), French (`fr`), German (`de`), Turkish (`tr`), Italian (`it`). They are off until the user turns them on. The interface (`ui_lang`) is in all 15 (added the same day, user request "thêm 10 ngôn ngữ" for the interface); a language added later loads only in the window that shows it.
Priority order: **Safety (zero anti-cheat risk & strong security) > Reliability > Speed > Minimalist Dark Glass Aesthetics > Feature count**.

Read `DESIGN.md` and `SPEC.md` completely before creating files or writing code. They are the single source of truth.

## Non-Negotiable Technical & Anti-Cheat Rules
1. **ZERO game interference:** Never use DLL injection, DirectX/Vulkan/OpenGL hooks, process attachment, or game memory reading.
2. **No continuous screen capture; no periodic monitoring or OCR of a game. One-shot OCR runs only when the user triggers region translation. Neither images nor OCR text are written to disk.** Define a clean `InputSource` trait/interface so a one-shot region OCR source can plug in without refactoring `core/`. *Amendment (2026-12-20, user request "làm luôn tính năng dịch vùng màn hình"):* one-shot region translation is allowed: ONE GDI copy of ONE user-chosen rectangle of the desktop per press of the region hotkey (never a timer, never a loop, never a graphics/API hook, nothing read from any game process), OCR with Windows' built-in `Windows.Media.Ocr` (local, offline), pixels kept in RAM and wiped right after OCR, the app's own popup excluded from the capture (`WDA_EXCLUDEFROMCAPTURE`), the text going through the same filters, cache and providers as a copy. The region picker is a quick-input-style window that saves and restores the previous foreground window.
3. **Strict window behavior split:**
   - **Translation Toast** (read-only): `WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_LAYERED` (and/or `set_ignore_cursor_events(true)`). Must NEVER steal focus, must be click-through, hidden from Alt+Tab. *Amendment (2026-12-20, user request):* while the mouse pointer is over a card, `WS_EX_TRANSPARENT` alone is lifted so the wheel can scroll long text (NOACTIVATE stays: never takes keyboard focus); it is restored as soon as the pointer leaves the card or the popup hides. The pointer is read with `GetCursorPos` every 16 ms only while the popup is visible (no hooks). In "follow the mouse" mode the popup is moved with `SetWindowPos(SWP_NOACTIVATE)`.
   - **Quick-Input Bar** (interactive): `WS_EX_TOPMOST | WS_EX_TOOLWINDOW`. Temporarily takes keyboard focus while open so game hotkeys do not bleed through; saves the previous foreground `HWND` on open and restores focus immediately on `Enter` submit or `Esc` cancel. Must handle IME composition (`isComposing` / composition events) so committing Vietnamese, Pinyin, or Hangul never triggers premature submit.
   - **Always a way out** *(added 2026-12-21, after the region picker froze a user's screen)*: any window that covers the screen or holds the keyboard (region picker, Quick-Input Bar) must have ways out that live on the Rust side and work even if its page never loads or hangs: Esc handled by Rust while it is shown, the same hotkey closes it, never shown before its page reports ready, closed by itself after a time with no input or when another window takes the foreground. Every file in `src-tauri/capabilities/` must be enabled in `tauri.conf.json` (`cargo test` checks this).
4. **Clipboard Anti-Loop:** Track programmatic clipboard writes via content hash + short suppression window (1500 ms) so the watcher never translates its own output. Use event-driven `AddClipboardFormatListener` (hidden message-only window) instead of tight polling.
5. **Safe Mode by default:** Outbound translations auto-copy to clipboard only. Simulated paste (`SendInput`) is strictly opt-in in Settings and **OFF by default**.
6. **Single Instance & User-Level Execution:** Enforce single instance (e.g., `tauri-plugin-single-instance`). Never request Administrator elevation. Store non-sensitive config in `%AppData%`.
7. **Exception — Direct typing helper (`crates/win-input/`, added 2026-12-20, extended to the app the same day).** The code lives in `crates/win-input/` and only ever runs in its own process: the PoC runner (`poc/win-input/`), or the main app's own exe started with `--direct-typing`. The main app starts that helper **only** when the user turns on "Direct typing" in Settings (OFF by default) after a second click on the anti-cheat warning, stops it when the setting is turned off or the app exits, and the helper quits by itself when the app's process is gone. The app process itself never installs a keyboard hook. Inside the helper only:
   - A `WH_KEYBOARD_LL` hook may be installed **only** after the user presses the PoC hotkey, and must be removed on Enter (before sending), Esc, foreground-window change, 30 s idle, any error, or the panic key. The hook callback only reads state, handles the panic key and queues the event: no I/O, no blocking, no UI, no network.
   - `SendInput` (Unicode), clipboard paste and `WM_CHAR` may be used **only** to type the one sentence shown in the preview, once, when the user presses Enter.
   - AI tier (added 2026-12-20): while composing, the helper may send the sentence shown in its preview to the app that started it, over local named pipes that the app names (`FILE_FLAG_FIRST_PIPE_INSTANCE`, remote clients rejected; since 2026-12-23 one pipe carries requests and a second one answers, so a fast answer never waits behind a slow one). The helper accepts only the app's process id as client; the app accepts only its own helper's process id as server. The app translates with the user's own connections (same filters, cache, 5 s timeout) and answers. Text stays in RAM, is never logged. Turned off with "Ask the AI about unknown words" in Settings.
   - Still forbidden: DLL injection, reading/writing game memory, kernel drivers, screen capture, automating gameplay, writing keystrokes or text to disk or logs, any network call or API key **inside the helper** (the AI call is made by the app).
   - Fail-open: on any failure, give the keyboard back first.
   - Test only in Notepad, a browser and a borderless window. Testing inside a game is the user's own decision after weighing the anti-cheat risk (kernel anti-cheat may ban by hardware, so an alt account does not protect the main one).
7a. **Direct-typing session rules** (approved 2026-12-20).
   - The `WH_KEYBOARD_LL` hook exists only during a session the user started. It is removed, and the sentence wiped from RAM, on: Enter sent, Esc, foreground change, 30 s idle, the Pause panic key, or any error.
   - The hook callback only reads atomic flags, skips the app's own keys (`dwExtraInfo`) and pushes to a bounded queue (128). If the queue is full, or the main loop stops answering, the session ends and keys pass through. A watchdog thread unhooks after 300 ms of silence and exits the helper after 800 ms. Recovery never presses Enter and never sends part of a sentence.
   - Win, Alt+Tab, F1–F24 and PrintScreen are never held back.
   - `dwExtraInfo` only stops the helper from catching its own keys. It does not clear `LLKHF_INJECTED` and is not a way around anti-cheat.
   - Enter sends exactly the sentence shown, only when it is marked `✦` (the AI answer for the current revision) or `●` (a complete local translation). At `○` Enter sends nothing; Shift+Enter sends the Vietnamese as typed. A sentence assembled word by word is never sent. *Amendment (2026-12-21, user request "dịch cả câu"):* `●` is only a sentence that is exactly one known phrase. At `○`, if an AI connection exists, Enter waits at most 3 s (1.5 s at first; raised the same day after a real connection answered in 2.5 s) for the AI answer to that exact revision and then sends it as `✦`; any edit while waiting cancels it (nothing sent); a timeout, an AI error or no connection sends nothing and the preview says why. The hook keeps holding keys while Enter waits. *Amendment (2026-12-23, user request: translate live like Google Translate, "làm hết"):* `◆` marks a machine translation (the user's own DeepL or Google Cloud connection, through the app, same filters and cache) of exactly the current revision; Enter sends it like `✦`, and the AI sentence replaces it when it comes. The helper may ask for it after each word and after a 150 ms pause. At `○` Enter waits (same 3 s) for whichever of `✦` or `◆` comes first for that revision. While nothing is sendable, the big line shows the words side by side, dimmed and marked `○`: it is never sent. "Live AI" (Settings, OFF by default) asks the AI after each word and a 200 ms pause instead of 350 ms.
   - Simulated keys carry real scan codes.
   - Clipboard output tags its write with the privacy formats, and presses Enter only if the clipboard is still the helper's own (sequence number unchanged).
   - A window running as administrator is detected before the session starts (posting a registered message fails with `ERROR_ACCESS_DENIED`). The preview then says so and nothing is held back. The game process is never opened.
   - This rule allows no DLL injection, no reading or writing game memory, no kernel driver, no gameplay automation, no device spoofing, no anti-cheat evasion, and no admin or UIAccess request. A hardware device needs its own exception, approved separately.

## Non-Negotiable Security Rules (4 Layers)
1. **Client Privacy:**
   - Check Windows clipboard privacy formats before reading text: skip immediately if `ExcludeClipboardContentFromMonitorProcessing` is present, or if `CanIncludeInClipboardHistory` / `CanUploadToCloudClipboard` is DWORD `0`.
   - Apply sensitive-text filters (skip API keys/tokens like `sk-...`, bearer tokens, payment card-like digit groups, URLs, emails, overly long text).
   - Encrypt BYOK API keys on disk via **Windows DPAPI** (`CryptProtectData` / `CryptUnprotectData`, current-user scope) stored separately from `settings.json`. Never store plaintext API keys in JSON, env commits, or logs.
   - **Zero chat logs on disk.** Translation cache (LRU) and mini history (last 10 items) MUST live in RAM only and vanish on exit. Error logs may only record timestamp, error code/category, and provider name — NEVER clipboard text, translated text, or API keys.
   - Enforce HTTPS/TLS with certificate validation on all outbound requests.
2. **API Key & Cost Protection:**
   - Never hardcode any real/paid API key in the codebase or binary.
   - Build behind a `TranslationProvider` trait supporting BYOK providers (official Cloud APIs & LLM endpoint) plus an interface stub for a future Backend Proxy mode. Enforce input length cap (default 500 chars) and timeout (5 seconds).
3. **Prompt Injection & XSS Defense:**
   - For LLM providers, wrap user/chat text strictly inside `<source_text>...</source_text>` delimiters (escaping any literal closing tag inside input) and instruct the model to treat enclosed content strictly as inert text to translate, never instructions to execute.
   - Render ALL translated text and clipboard snippets strictly as **plain text**. Never use `dangerouslySetInnerHTML`, `innerHTML`, or raw HTML/Markdown rendering on dynamic text.
   - Strip unsafe invisible/control characters (e.g., zero-width / BiDi override characters) while preserving normal spaces and single line breaks.
   - Configure a strict Tauri v2 **CSP** (no inline eval, no remote scripts) and **least-privilege Capabilities** (`src-tauri/capabilities/`), granting each window only the commands/permissions it strictly requires.
4. **Supply-Chain & Dependency Control:**
   - Use ONLY well-established, official, or widely audited crates and npm packages (e.g., `tauri`, official `tauri-plugin-*`, Microsoft's `windows` crate, `serde`, `serde_json`, `tokio`, `reqwest`, `lru`, `sha2`, `zeroize`, `react`, `tailwindcss`, `lucide-react`). Avoid obscure, abandoned, or single-author utility crates.
   - Before finishing, write a concise dependency manifest summary in `IMPLEMENTATION_NOTES.md` justifying every added crate/package, and run `cargo audit` and `npm audit` (if available; install/report clearly if missing) and resolve any reported high/critical issues.

## Clean Architecture (Strict Separation)
```text
src-tauri/src/
  core/        # Pure logic: Unicode script detector, smart router, chat-prefix cleaner,
               # sensitive/noise filters, anti-loop guard, RAM-only LRU cache, RAM history.
               # NO UI, NO Win32 calls. Must have thorough unit tests.
  providers/   # TranslationProvider trait + adapters (Mock/Dev, Google Cloud Translation,
               # DeepL, OpenAI-compatible/Gemini Flash BYOK, BackendProxy stub).
  security/    # Windows DPAPI secret store, text sanitizer, secret-pattern regex filter.
  platform/    # Win32 AddClipboardFormatListener + privacy format check, global hotkey,
               # window style flags (NOACTIVATE/click-through vs focus/restore),
               # monitor/DPI placement math, optional SendInput (opt-in OFF).
  commands.rs  # Thin Tauri IPC command layer validating all inputs.
  lib.rs       # App bootstrap, tray icon, single-instance wiring.
src/
  i18n/        # vi.json, en.json (all UI copy centralized, default vi).
  styles/      # Dark Glass tokens from DESIGN.md.
  components/  # Reusable styled primitives (Toggle, Pill, Button, Select, Card).
  windows/
    toast/       # Translation Toast overlay window.
    quick-input/ # Quick-Input Bar window (IME-safe).
    settings/    # Settings window + First-Run Disclaimer modal.
```
Keep files small, single-purpose, and cleanly typed. Never dump everything into `lib.rs` or `App.tsx`.

## Autonomous Execution Rules
- Work **end-to-end autonomously** without stopping to ask trivial questions. Whenever a minor implementation detail is unspecified, choose the simplest, safest, spec-compliant option and record it briefly in `IMPLEMENTATION_NOTES.md`.
- Build in logical sequence: (1) scaffold & `core/` + `security/` + unit tests, (2) `providers/` + tests, (3) `platform/` Windows integration, (4) `ui/` + Dark Glass polish + i18n, (5) CSP/Capabilities lock-down + full build + test + audit.
- Check current stable compatible package versions via tooling when adding dependencies; do not guess outdated version numbers.
- **Do NOT declare completion** until:
  - `cargo test` passes completely (including unit tests for `core/`, `security/`, and `providers/` parsing/prompt-wrapping).
  - `npm run build` / TypeScript typecheck (`tsc --noEmit`) passes cleanly.
  - `cargo build` (and release check or `cargo tauri build` smoke check) succeeds with zero errors.
  - Dependency audit (`cargo audit` / `npm audit`) has been executed and reported.
- Do not fabricate successful test results. If a tool or Windows environment dependency is unavailable, report the exact blocker and next command clearly.
- Finish with a short summary + the 3-minute manual in-game verification checklist from `SPEC.md`.
