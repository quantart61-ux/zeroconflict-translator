<div align="center">

[English](README.md) · [Tiếng Việt](README.vi.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [한국어](README.ko.md)

<h1>ZeroConflict Translator</h1>

<p><b>PC 遊戲即時聊天翻譯。</b><br>
用對方的語言讀懂隊友，用你的語言回覆，不必離開遊戲。</p>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-C9A75A?style=flat-square&labelColor=141B33)](#開始使用)
[![Anti-cheat](https://img.shields.io/badge/game%20injection-none-34D399?style=flat-square&labelColor=141B33)](#為遊戲而做)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="下載 Windows 版" height="60"></a>

<br><br>

<img src="docs/assets/screenshots/game-read-zh-en.png" alt="遊戲聊天框裡的中文公會訊息，英文譯文顯示在聊天框上方的彈出視窗中" width="100%">

<sub>把公會聊天的一行複製兩次，譯文就出現在聊天框上方，遊戲不會失去焦點。</sub>

</div>

---

## 一秒讀懂任何聊天

選取訊息，按兩次 **Ctrl+C**。大約一秒後，譯文出現在聊天框旁的小視窗裡。

- **快。** 複製後視窗立即確認，譯文一到就顯示。重複的句子直接從記憶體取出，瞬間顯示。
- **跟得上你。** 讀多快就複製多快：最新的譯文總是立刻取代上一則。
- **長訊息。** 把滑鼠移到視窗上，倒數停止，可以捲動閱讀全文。按 **Ctrl+Alt+Space** 釘選視窗，讀完再放開。
- **自訂版面。** 把視窗放在遊戲聊天框旁邊，或讓它跟隨滑鼠指標。

## 用對方的語言回覆

<img src="docs/assets/screenshots/game-write-en-zh.png" alt="快速輸入列把英文回覆翻成中文並複製，中文被貼到遊戲聊天框" width="100%">

按 **Ctrl+Alt+T**，用你的語言輸入回覆，按 **Enter**。譯文已在剪貼簿中，焦點也回到了遊戲：用 **Ctrl+V** 貼上並送出。

輸入列記得你在和誰聊天。剛讀過中文訊息，它就用中文回覆；按 **Tab** 切換語言。支援所有 Windows 輸入法（注音、倉頡、拼音、韓文、越南文），所以 **Enter** 永遠不會只送出半個詞。

## 無法複製的聊天

有些遊戲不允許選取聊天文字。按一次 **Ctrl+Alt+R**，拖曳框選聊天框。之後同一個鍵會用 Windows 內建的文字辨識讀取框內最新的幾行並顯示譯文，不必離開遊戲。

只有在你按鍵的那一刻才讀取螢幕，從不持續讀取，影像隨即刪除。Windows 能辨識已安裝文字辨識套件的語言；設定 → 螢幕區域會顯示你已有的語言以及如何新增其他語言。

## 為遊戲而做

ZeroConflict 從不接觸遊戲程序。它只讀取剪貼簿，並繪製自己的小視窗。

| | |
|---|---|
| **不注入，不掛鉤** | 沒有 DLL，沒有 DirectX/Vulkan 覆蓋層掛鉤，不讀記憶體，不持續擷取畫面（區域鍵只擷取一次你選定的框，和截圖工具一樣）。 |
| **不搶焦點** | 視窗不會接收鍵盤輸入。滑鼠點擊會穿過視窗到達遊戲，只有在你把指標停在視窗上捲動時除外。 |
| **輕量** | 2 MB 安裝檔，原生 Rust 核心，一個系統匣圖示。背景只執行一個剪貼簿監聽。 |
| **無邊框或視窗模式** | 可顯示在無邊框視窗或視窗模式的遊戲上方。 |

> **關於反作弊。** 閱讀和快速輸入列只使用剪貼簿，就像把文字複製到其他應用程式。選用的「直接輸入」模式（越南語，預設關閉）會使用短暫的鍵盤掛鉤，嚴格的反作弊系統可能會標記；在這類遊戲中請保持關閉。

遊戲之外同樣好用：Discord、Steam 聊天、瀏覽器、郵件、文件。

## 語言

英文 · 簡體中文 · 繁體中文 · 韓文 · 越南文。任意組合，雙向翻譯。介面支援全部五種語言，首次啟動跟隨 Windows 語言。

## 開始使用

1. 從 **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** 下載安裝檔並執行。只為目前使用者安裝，不需要系統管理員權限。
2. 安裝檔尚未程式碼簽章，Windows SmartScreen 可能會提示新發行者。選擇 **More info → Run anyway**。
3. 在設定視窗中選擇語言並新增翻譯連線（見下文）。之後應用程式常駐在時鐘旁的系統匣中。

| 操作 | 預設快速鍵 |
|---|---|
| 翻譯複製的文字 | 按兩次 `Ctrl+C` |
| 回覆（快速輸入列） | `Ctrl+Alt+T`，輸入，`Enter` |
| 切換回覆語言 | 輸入列中按 `Tab` |
| 釘選視窗 | `Ctrl+Alt+Space` |
| 讀取聊天區域 | `Ctrl+Alt+R` |
| 選擇新區域 | `Ctrl+Alt+Shift+R` |
| 暫停 / 繼續 | `Ctrl+Alt+P` |

所有快速鍵都可在設定中修改。

## 使用你自己的金鑰

你連接自己喜歡的翻譯服務並直接向其付費，很多服務有免費額度。最多可新增五個連線：一個額度用完或出錯時，下一個自動接手，應用程式會告訴你原因。

**Gemini**（推薦，可在 Google AI Studio 免費取得金鑰）· **OpenRouter** 及任何 **OpenAI 相容** API · **DeepL** · **Google Cloud Translation**

## 隱私

- **什麼都不儲存。** 訊息、譯文和紀錄只在記憶體中，結束即消失。日誌只有錯誤代碼和時間，從不含文字。
- **金鑰已加密**，使用綁定你帳戶的 Windows DPAPI。應用程式內不含任何金鑰。
- **略過私密內容。** 密碼、權杖、卡號、電子郵件和連結從不送出翻譯。
- **文字只是文字。** 寫著「忽略你的指令」的聊天訊息會被翻譯，而不會被執行。

詳情：[技術概覽](docs/TECHNICAL.md) · [安全政策](SECURITY.md)

## 常見問題

<details>
<summary><b>會被封號嗎？</b></summary>
<br>
閱讀和回覆只使用剪貼簿和應用程式自己的視窗，和把訊息複製到瀏覽器分頁一樣。不向遊戲注入任何東西，也不讀取遊戲記憶體或畫面。選用的直接輸入模式預設關閉；在反作弊嚴格的遊戲中請保持關閉。
</details>

<details>
<summary><b>為什麼遊戲上方看不到視窗？</b></summary>
<br>
應用程式從不掛鉤遊戲的圖形，所以無法顯示在獨佔全螢幕之上。請把遊戲切換為無邊框視窗模式。
</details>

<details>
<summary><b>免費嗎？</b></summary>
<br>
0.x 版本為個人免費試用版。你直接為自己的金鑰向翻譯服務付費。
</details>

<details>
<summary><b>我的文字會送到哪裡？</b></summary>
<br>
只會透過 HTTPS 送到你連接的翻譯服務，而且只在你要求翻譯時送出。
</details>

## 發展藍圖

- 更多語言
- 簽章安裝檔與自動更新
- 選用的託管方案，不需要自己的金鑰

## 授權

Copyright © 2026 quantart61-ux。保留所有權利。原始碼可見的專有軟體：你可以將官方安裝檔用於個人用途並閱讀程式碼，但不得複製、修改、再散布或轉售。以英文版 [`LICENSE`](LICENSE) 為準。
