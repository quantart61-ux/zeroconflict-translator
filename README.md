<div align="center">

**English** · [Tiếng Việt](README.vi.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

<h1>ZeroConflict Translator</h1>

<p><b>Chat with anyone in any language, without leaving your game.</b><br>
Read their messages in your language. Reply in theirs. Two hotkeys, in any Windows app.</p>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-38BDF8?style=flat-square&labelColor=161922)](#get-started-in-two-minutes)
[![No injection](https://img.shields.io/badge/game%20injection-none-34D399?style=flat-square&labelColor=161922)](#safe-for-games)
[![Privacy](https://img.shields.io/badge/chat%20logs-never%20saved-34D399?style=flat-square&labelColor=161922)](#privacy)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="Download for Windows" height="60"></a>

<sub>Free for personal use · 2 MB installer · no administrator rights</sub>

<br><br>

<img src="docs/assets/screenshots/game-read-zh-en.png" alt="A Chinese guild message in a game chat, with its English translation in a popup just above the chat box" width="100%">

<sub>Copy a line of guild chat twice. The translation appears above the chat box, and the game keeps the keyboard.</sub>

</div>

> [!NOTE]
> **New in v0.2.1:** direct typing translates as you type, like Google Translate, and the connection test tells you how fast your AI is. Items marked <kbd>0.2.1</kbd> are new. v0.2.0 added chat you cannot copy, 15 languages and an interface in 15 languages (marked <kbd>0.2</kbd>). Already on 0.1.0 or 0.2.0? [Update in one step](#updating-to-a-new-version).

---

## The problem it solves

A teammate writes in Korean. You copy the line, switch to a translator tab, paste it, read it, type your answer, translate it, copy it, switch back and paste it. By then the round is over.

ZeroConflict Translator cuts that down to two keys. It sits in the Windows tray and works on top of whatever you have open: a game, Discord, Steam chat, a browser, an email or a document.

## Read any message in a second

Select a message and press **Ctrl+C twice**. The translation appears in a small popup next to your chat, usually in about a second.

- **Never in your way.** The popup cannot take the keyboard, and clicks pass straight through it to the game.
- **Smart about language.** Messages already in your language are left alone. Passwords, keys, card numbers, links and email addresses are never sent.
- **Instant repeats.** A line you already translated comes back from memory, with no network.
- <kbd>0.2</kbd> **Keeps up with you.** Copy line after line as fast as you read: the newest translation replaces the last one at once. Rest the mouse on the popup to stop its timer and scroll a long message, press **Ctrl+Alt+Space** to pin it, or let the popup follow the mouse pointer.

## Reply in their language

<img src="docs/assets/screenshots/game-write-en-zh.png" alt="The quick bar turns an English reply into Chinese and copies it; the Chinese text is pasted into the game chat" width="100%">

Press **Ctrl+Alt+T**, type your reply in your own language and press **Enter**. The translation is on your clipboard and the game has the keyboard back: paste with **Ctrl+V** and send.

- **It knows who you are talking to.** After you read a Chinese message, your reply goes out in Chinese. **Tab** switches language.
- **Check before you send.** A small popup shows what your translated reply says in your language.
- **Works with your input method.** Microsoft Pinyin, Zhuyin, Cangjie, the Korean IME, Unikey or EVKey: **Enter** waits until you have picked your characters, so it never sends half a word.
- **Instant for Vietnamese → English.** A chat word list on your PC translates as you type. When it knows every word, **Enter** copies the sentence at once, with no network and no API call. **Shift+Enter** asks the AI instead.

## <kbd>0.2</kbd> Chat you cannot copy

Many games do not let you select chat text. Press **Ctrl+Alt+R** once and drag a box around the chat. From then on, the same key reads the newest lines in that box and shows the translation, without leaving the game.

The text is read by the OCR built into Windows, on your PC. The screen is read once, only when you press the key, and the picture is deleted right after. Windows reads the languages whose text-recognition pack is installed. Settings → Overlay → **Translate a screen region** shows which ones you have and how to add the rest.

## Type Vietnamese, send English (experimental)

For Vietnamese players who chat in English. Click the game's chat box, press **Ctrl+Shift+G** and type Vietnamese. A small box shows the English sentence, and **Enter** types it into the chat box for you, with no quick bar and no Ctrl+V.

It is **off by default**. Turn it on under Settings → Languages & Hotkeys → Direct typing, after reading the anti-cheat warning. It reads Telex or VNI. <kbd>0.2</kbd> adds three things:

- **Whole sentences, not word by word.** Your own AI connection translates the full sentence. A sentence assembled word by word is never sent.
- **A mark that tells you what Enter will do:**

| Mark | Meaning | Enter |
|---|---|---|
| ✦ | Translated by your AI connection | Sends this sentence |
| ● green | A known phrase, translated on your PC | Sends this sentence |
| <kbd>0.2.1</kbd> ◆ | Machine translation (DeepL or Google Cloud), shown after every word | Sends this sentence. The AI sentence replaces it when it comes |
| ○ yellow | Only the meaning of each word so far (dimmed) | Waits up to 3 s for a whole-sentence translation, then sends it. Sends nothing if none comes. **Shift+Enter** sends your Vietnamese as typed |

- <kbd>0.2.1</kbd> **Live, like Google Translate.** The small box shows the meaning of each word as you type. Add a DeepL or Google Cloud connection and a translated sentence follows every word (◆); your AI then refines it with the game's context. The AI is asked sooner, and **Live AI while typing** in Settings asks it after every word.
- **A safe way out.** **Esc** cancels. Switching window, 30 seconds without typing, any error, or the **Pause** key end the sentence and give the keyboard back at once, without sending anything.

<table>
<tr>
<td width="50%"><img src="docs/assets/screenshots/direct-typing-1-ready.png" alt="The game chat box is empty; the small box below shows the English sentence, ready to send"><br><sub>The game has received nothing yet. The small box shows the English sentence, ready to send.</sub></td>
<td width="50%"><img src="docs/assets/screenshots/direct-typing-3-sent.png" alt="The game chat after sending"><br><sub>Tested in a real game chat (DDNet, borderless window).</sub></td>
</tr>
</table>

> [!WARNING]
> Direct typing holds keys with a keyboard hook while you type one sentence. Strict anti-cheat systems may treat that as suspicious, and some ban the whole PC, so a second account does not protect your main one. In those games, use the quick bar (**Ctrl+Alt+T**) instead. Direct typing does not work in a window that runs as administrator, and the box tells you so.

## Safe for games

ZeroConflict never touches the game process. It reads the clipboard and draws its own small windows, nothing else.

| | |
|---|---|
| **No injection, no hooks** | No DLLs, no DirectX or Vulkan overlay hooks, no reading game memory, no continuous screen capture. |
| **Never steals focus** | The popup cannot take the keyboard. The quick bar gives the keyboard back to your game the moment you press Enter or Esc. |
| **Light** | A 2 MB installer, a native Rust core and a tray icon. In the background it only listens for clipboard changes. |
| **Borderless or windowed** | It shows over games in Borderless Windowed or Windowed mode. Exclusive Fullscreen hides it, because the app never hooks a game's graphics. |

## Languages

| | v0.1.0 | <kbd>0.2</kbd> |
|---|---|---|
| **Translate between** | Vietnamese, English, Simplified Chinese, Traditional Chinese, Korean | the same five, plus Japanese, Thai, Indonesian, Russian, Spanish, Portuguese (Brazil), French, German, Turkish, Italian |
| **Interface** | English, Vietnamese | all 15. The first launch follows your Windows language |

Any pair works, in both directions. You choose which languages **Tab** cycles through.

<details>
<summary><b>Notes on 0.2 languages</b></summary>
<br>

- The ten newer interface languages were translated by machine and have not been reviewed by native speakers yet. Corrections are welcome.
- Reading a screen region needs a Windows text-recognition pack for that language. Windows has none for Thai or Indonesian: Indonesian is read with the English pack, and Thai can only be translated by copying.
- Direct typing is Vietnamese → English only, because it reads keys before the Windows input method turns them into characters.

</details>

<p align="center"><img src="docs/assets/screenshots/settings-ja.png" alt="The settings window in Japanese" width="80%"><br><sub><kbd>0.2</kbd> The settings window in Japanese.</sub></p>

## Get started in two minutes

1. Download the installer from **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** and run it. It installs for your Windows user only and never asks for administrator rights.
2. Windows SmartScreen may warn about an unknown publisher, because the installer is not code-signed yet. Choose **More info → Run anyway**.
3. The settings window opens with a short notice; read it and continue. Under **Translation & API**, click **Get a free key**, sign in with Google, copy the key, paste it and click **Save key**. The app tests it for you.
4. Close the window. The app keeps running in the tray next to the clock. To quit, right-click the tray icon → **Quit**.

**You need:** Windows 10 or 11 (64-bit) with Microsoft Edge WebView2, which Windows already includes.

### Hotkeys

| Action | Default |
|---|---|
| Translate what you copied | `Ctrl+C` twice, quickly |
| Open the quick bar | `Ctrl+Alt+T` |
| Switch reply language | `Tab` in the quick bar |
| Translate with AI instead of the word list | `Shift+Enter` in the quick bar |
| Pause / resume translating copies | `Ctrl+Alt+P` |
| Direct typing *(when turned on)* | `Ctrl+Shift+G`, type, `Enter` |
| <kbd>0.2</kbd> Pin the popup | `Ctrl+Alt+Space` |
| <kbd>0.2</kbd> Read the chat region | `Ctrl+Alt+R` |
| <kbd>0.2</kbd> Choose a new region | `Ctrl+Alt+Shift+R` |

You can change every hotkey in Settings.

### Updating to a new version

The app does not update itself yet. When a new version comes out:

1. Download the new installer from **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)**.
2. Run it over the old one. You do not need to uninstall first. Your settings and keys stay where they are.

To hear about new versions, click **Watch → Custom → Releases** at the top of this page.

## Bring your own key

The app does not resell translation. You connect the service you prefer and pay it directly, and many have a free tier.

| Service | Notes |
|---|---|
| **Gemini** *(recommended)* | Free key from Google AI Studio, with a free daily allowance. Fast `flash-lite` model by default. |
| **OpenRouter**, **OmniRoute** or any **OpenAI-compatible** API | One key, many models. |
| **DeepL** | Classic machine translation. <kbd>0.2.1</kbd> Gives direct typing its live line. |
| **Google Cloud Translation** | Classic machine translation. <kbd>0.2.1</kbd> Gives direct typing its live line. |

Add up to five connections. If one runs out of quota or fails, the next one takes over, and the app tells you why.

**Speed.** Chat needs a fast model: Gemini Flash-Lite (the default) answers in under a second, while Pro and "thinking" models can take several seconds. <kbd>0.2.1</kbd> The **Test connection** button shows how long a line takes and suggests a faster model when it is slow.

## Privacy

- **Nothing is saved.** Messages, translations and history stay in memory and vanish when you quit. Error logs hold a time, an error code and a service name, never text.
- **Your keys are encrypted** with Windows DPAPI, so only your Windows account can read them. No key is built into the app.
- **Private copies are skipped.** Text that password managers mark as private is ignored. Passwords, tokens, card numbers, emails and links are never sent for translation.
- **Text stays text.** A chat message that says "ignore your instructions" is translated, not obeyed. Everything is shown as plain text.
- **Your text goes only where you send it:** to the service you connected, over HTTPS, when you ask for a translation.

More detail: [technical overview](docs/TECHNICAL.md) · [security policy](SECURITY.md)

## What is in each version

| | v0.1.0 | <kbd>0.2</kbd> | <kbd>0.2.1</kbd> *(download now)* |
|---|:---:|:---:|:---:|
| Read: `Ctrl+C` twice | ✓ | ✓ | ✓ |
| Popup: keeps up with fast copying, hover to scroll, pin, follow the mouse | | ✓ | ✓ |
| Reply: quick bar, reply in the sender's language, check in your language | ✓ | ✓ | ✓ |
| Instant offline Vietnamese → English | ✓ | ✓ | ✓ |
| Translate a screen region (chat you cannot copy) | | ✓ | ✓ |
| Languages | 5 | 15 | 15 |
| Interface languages | 2 | 15 | 15 |
| Direct typing, Vietnamese → English (experimental) | Telex | Telex and VNI, whole sentences by AI, status mark | + live line (◆), faster AI |
| Up to five connections with automatic fallback | ✓ | ✓ | ✓ |
| Speed check, fast-model tip | | | ✓ |

## FAQ

<details>
<summary><b>Can it get me banned?</b></summary>
<br>
Reading and replying use only the clipboard and the app's own windows, the same as copying a message into a browser tab. Nothing is injected into the game, and no game memory is read. Region reading (0.2) takes one picture of the box you chose, like a screenshot tool. Direct typing is different: it uses a short-lived keyboard hook that strict anti-cheat may flag. It is off by default, so keep it off in those games.
</details>

<details>
<summary><b>Why don't I see the popup over my game?</b></summary>
<br>
The app never hooks a game's graphics, so it cannot draw over Exclusive Fullscreen. Switch the game to Borderless Windowed.
</details>

<details>
<summary><b>Is it free?</b></summary>
<br>
Version 0.x is a free trial for personal use. You pay your translation service directly for your own key, and Gemini's free key is enough for most players.
</details>

<details>
<summary><b>Does it update itself?</b></summary>
<br>
Not yet. Download the new installer and run it over the old one: your settings and keys are kept. Automatic updates come with the signed installer.
</details>

<details>
<summary><b>Why does the AI take a few seconds?</b></summary>
<br>
An AI writes the whole sentence and some models "think" first, so speed depends on the model you pick. Gemini Flash-Lite answers a chat line in under a second; Pro and "thinking" models, or a gateway that routes to them, can take 3–5 seconds. Pick a Flash-Lite model, and <kbd>0.2.1</kbd> add a DeepL or Google Cloud connection for a translation after every word.
</details>

<details>
<summary><b>Mac or Linux?</b></summary>
<br>
Windows only for now.
</details>

## Roadmap

- [x] **0.1:** read and reply in five languages, five connections with fallback, instant offline Vietnamese → English, direct typing with Telex
- [x] **0.2:** screen-region translation, 15 languages, a 15-language interface, a better popup, direct typing with VNI and whole-sentence AI
- [x] **0.2.1:** live machine-translation line in direct typing (DeepL / Google Cloud), faster AI answers, speed check with a fast-model tip
- [ ] Signed installer and automatic updates
- [ ] Direct typing for more languages
- [ ] Optional hosted plan, so no key of your own is needed

## License

Copyright © 2026 quantart61-ux. All rights reserved.

This is **source-available, proprietary software**, not open source. You may use the official installers for personal use and read the code, but you may not copy, modify, redistribute, resell or reverse engineer it. See [`LICENSE`](LICENSE) for the full terms.
