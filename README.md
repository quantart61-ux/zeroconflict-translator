<div align="center">

**English** · [Tiếng Việt](README.vi.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

<h1>ZeroConflict Translator</h1>

<p><b>Live chat translation for PC games.</b><br>
Read your squad in their language. Reply in yours. Never leave the game.</p>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-C9A75A?style=flat-square&labelColor=141B33)](#get-started)
[![Anti-cheat](https://img.shields.io/badge/game%20injection-none-34D399?style=flat-square&labelColor=141B33)](#built-for-games)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="Download for Windows" height="60"></a>

<br><br>

<img src="docs/assets/screenshots/game-read-zh-en.png" alt="A Chinese guild message in a game chat, with its English translation shown in a popup just above the chat box" width="100%">

<sub>Copy a line from the guild chat twice. The translation appears above the chat box, without taking focus from the game.</sub>

</div>

---

## Read any chat in a second

Select a message and press **Ctrl+C twice**. The translation appears in a small popup next to your chat, in about a second.

- **Fast.** The popup confirms your copy instantly and fills in the translation as soon as it arrives. A repeated line comes back from memory immediately.
- **Keeps up with you.** Copy line after line as fast as you read: the newest translation always replaces the last one at once.
- **Long messages.** Move the mouse onto the popup to stop its timer and scroll the full text. Press **Ctrl+Alt+Space** to pin it until you are done.
- **Your layout.** Place the popup next to your game's chat box, or let it follow the mouse pointer.

## Reply in their language

<img src="docs/assets/screenshots/game-write-en-zh.png" alt="The quick bar turns an English reply into Chinese and copies it; the Chinese text is pasted into the game chat" width="100%">

Press **Ctrl+Alt+T**, type your reply in your own language and press **Enter**. The translation is on your clipboard and focus is back in your game: paste it with **Ctrl+V** and send.

The bar remembers who you are talking to. After reading a Chinese message, it replies in Chinese; **Tab** switches language. It works with every Windows input method (Pinyin, Zhuyin, Cangjie, Korean, Telex), so **Enter** never sends half a word.

## Chat you cannot copy

Some games do not let you select chat text. Press **Ctrl+Alt+R** once and drag a box around the chat box. From then on, the same key reads the newest lines in that box with the text recognition built into Windows and shows the translation, without leaving the game.

The screen is read only at the moment you press the key, never continuously, and the picture is deleted right after. Windows reads the languages whose text-recognition pack is installed; Settings → Screen region shows which ones you have and how to add the rest.

## Type Vietnamese, send English (optional)

For Vietnamese speakers who chat in English: type in Vietnamese right in the chat box and the English sentence is sent for you, with no quick bar and no Ctrl+V. Off by default, Vietnamese → English only for now.

**1. Turn it on.** Settings → Languages & Hotkeys → Direct typing. Read the anti-cheat warning, confirm, then pick Telex or VNI.

**2. Click the chat box, press `Ctrl+Shift+G` and type Vietnamese.** Your keys are held back while you type, so nothing reaches the game yet. A small box under the window shows the English sentence as you type.

<img src="docs/assets/screenshots/direct-typing-1-ready.png" alt="The game chat box is still empty; the small box below shows a green dot and the English sentence "go jungle", ready to send" width="100%">

<sub>● green: the sentence is fully translated. **Enter** types it into the chat box and sends it.</sub>

**3. Check the mark before pressing Enter.**

| Mark | Meaning | Enter |
|---|---|---|
| ● green | Translated in full on your PC | Sends the English sentence |
| ✦ | Translated by the AI of your own connection (some words were unknown) | Sends the AI sentence |
| ○ yellow | Not fully translated | Sends nothing. **Shift+Enter** sends your Vietnamese as typed |

<img src="docs/assets/screenshots/direct-typing-2-not-complete.png" alt="The small box shows a yellow circle: the sentence is not fully translated, Enter does not send, Shift+Enter sends the Vietnamese" width="100%">

<sub>○ yellow: Enter sends nothing, so a half-translated sentence never goes out. Keep typing, or press Shift+Enter to send the Vietnamese.</sub>

<img src="docs/assets/screenshots/direct-typing-3-sent.png" alt="The game chat after sending: "go jungle" and the Vietnamese sentence sent with Shift+Enter" width="100%">

<sub>Tested in a real game chat (DDNet, borderless window): English, Vietnamese with Shift+Enter, Korean and Chinese all arrive intact.</sub>

**Giving the keyboard back.** **Esc** cancels. Switching window, 30 seconds without typing, any error, or **Pause** (emergency exit) end the sentence and give the keyboard back at once, without sending. If a game does not take the text, try another output method with `Ctrl+Shift+1`, `2` or `3`. The small box's labels are in Vietnamese for now.

> Direct typing holds keys with a keyboard hook while you type a sentence. Some anti-cheat may treat that as suspicious; for games with strict anti-cheat, use the quick bar (`Ctrl+Alt+T`). It does not work in a window running as administrator, and the box tells you so.

## Built for games

ZeroConflict never touches the game process. It reads the clipboard and draws its own small windows, nothing else.

| | |
|---|---|
| **No injection, no hooks** | No DLLs, no DirectX/Vulkan overlay hooks, no memory reading, no continuous screen capture (the region key takes one picture of your box, like a screenshot tool). |
| **Never steals focus** | The popup cannot take the keyboard. Mouse clicks pass through it to the game, except while you hold the pointer on it to scroll. |
| **Light** | A 2 MB installer, a native Rust core and a tray icon. Nothing runs in the background except a clipboard listener. |
| **Borderless or windowed** | Works over games in Borderless Windowed or Windowed mode. |

> **Note on anti-cheat.** Reading and the quick bar only use the clipboard, like copying text into any other app. The optional *direct typing* mode (Vietnamese, off by default) uses a short-lived keyboard hook that strict anti-cheat systems may flag; leave it off in those games.

It is just as useful outside games: Discord, Steam chat, browsers, email, documents.

## Languages

English · Simplified Chinese · Traditional Chinese · Korean · Vietnamese · Japanese · Thai · Indonesian · Russian · Spanish · Portuguese (Brazil) · French · German · Turkish · Italian. Any pair, in both directions; turn on the ones you write to in Settings. The interface speaks the first five and starts in your Windows language.

Screen-region translation reads the languages whose Windows OCR pack is installed. Windows does not offer one for Thai or Indonesian: Indonesian is read with the English pack, Thai cannot be read from the screen (copying works).

## Get started

1. Download the installer from **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** and run it. It installs for your user only, with no administrator rights.
2. Windows SmartScreen may warn about a new publisher while the installer is not code-signed. Choose **More info → Run anyway**.
3. In the settings window, pick your language and add a translation connection (below). The app then lives in the tray, next to the clock.

| Action | Default shortcut |
|---|---|
| Translate the copied text | `Ctrl+C` twice |
| Reply (quick bar) | `Ctrl+Alt+T`, type, `Enter` |
| Switch reply language | `Tab` in the quick bar |
| Pin the popup | `Ctrl+Alt+Space` |
| Read the chat region | `Ctrl+Alt+R` |
| Choose a new region | `Ctrl+Alt+Shift+R` |
| Pause / resume | `Ctrl+Alt+P` |
| Direct typing (optional, Vietnamese → English) | `Ctrl+Shift+G`, type, `Enter` |

Every shortcut can be changed in Settings.

## Bring your own key

You connect the translation service you prefer and pay it directly; many have a free tier. Add up to five connections: if one runs out of quota or fails, the next one takes over, and the app tells you why.

**Gemini** (recommended, free key from Google AI Studio) · **OpenRouter** and any **OpenAI-compatible** API · **DeepL** · **Google Cloud Translation**

## Privacy

- **Nothing is saved.** Messages, translations and history stay in memory and vanish when you quit. Logs contain an error code and a time, never text.
- **Your key is encrypted** with Windows DPAPI for your account. No key is built into the app.
- **Private copies are skipped.** Passwords, tokens, card numbers, emails and links are never sent for translation.
- **Text stays text.** A chat message that says "ignore your instructions" is translated, not obeyed.

Full details: [technical overview](docs/TECHNICAL.md) · [security policy](SECURITY.md)

## FAQ

<details>
<summary><b>Can it get me banned?</b></summary>
<br>
Reading and replying use only the clipboard and the app's own windows, the same as copying a message into a browser tab. Nothing is injected into the game, and no game memory or screen is read. The optional direct-typing mode is off by default; keep it off in games with strict anti-cheat.
</details>

<details>
<summary><b>Why don't I see the popup over my game?</b></summary>
<br>
The app never hooks a game's graphics, so it cannot draw over Exclusive Fullscreen. Switch the game to Borderless Windowed.
</details>

<details>
<summary><b>Is it free?</b></summary>
<br>
Version 0.x is a free trial for personal use. You pay your translation service directly for your own key.
</details>

<details>
<summary><b>Where does my text go?</b></summary>
<br>
Only to the translation service you connected, over HTTPS, and only when you ask for a translation.
</details>

## Roadmap

- More languages
- Signed installer and automatic updates
- Optional hosted plan, so no key of your own is needed

## License

Copyright © 2026 quantart61-ux. All rights reserved. Source-available, proprietary software: you may use the official installers for personal use and read the code, but not copy, modify, redistribute or resell it. See [`LICENSE`](LICENSE).
