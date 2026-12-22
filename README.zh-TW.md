<div align="center">

[English](README.md) · [Tiếng Việt](README.vi.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [한국어](README.ko.md)

<h1>ZeroConflict Translator</h1>

<p><b>不用離開遊戲，就能用任何語言和任何人聊天。</b><br>
用你的語言讀懂對方的訊息，用對方的語言回覆。兩個快速鍵，適用於所有 Windows 應用程式。</p>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=38BDF8&labelColor=161922)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-38BDF8?style=flat-square&labelColor=161922)](#兩分鐘上手)
[![No injection](https://img.shields.io/badge/game%20injection-none-34D399?style=flat-square&labelColor=161922)](#對遊戲安全)
[![Privacy](https://img.shields.io/badge/chat%20logs-never%20saved-34D399?style=flat-square&labelColor=161922)](#隱私)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="下載 Windows 版" height="60"></a>

<sub>個人免費使用 · 安裝檔 2 MB · 不需系統管理員權限</sub>

<br><br>

<img src="docs/assets/screenshots/game-read-zh-en.png" alt="遊戲公會聊天中的一則中文訊息，英文翻譯顯示在聊天框正上方" width="100%">

<sub>把一行公會聊天複製兩次，翻譯就出現在聊天框上方，鍵盤仍留在遊戲裡。</sub>

</div>

> [!NOTE]
> **v0.2.1 新增：** 直接輸入像 Google 翻譯一樣邊打邊譯，測試連線會告訴你 AI 有多快。標有 <kbd>0.2.1</kbd> 的是新功能。v0.2.0 加入了翻譯無法複製的聊天、15 種語言和 15 種介面語言（標有 <kbd>0.2</kbd>）。正在用 0.1.0 或 0.2.0？[一步升級](#升級到新版本)。

---

## 它解決什麼問題

隊友用韓文傳了一句話。你複製，切到翻譯網頁，貼上，閱讀，打出回覆，翻譯，複製，切回遊戲，再貼上。等你弄完，這一局已經結束了。

ZeroConflict Translator 把這些步驟縮減成兩個按鍵。它待在 Windows 系統匣裡，在你開著的任何程式上運作：遊戲、Discord、Steam 聊天、瀏覽器、電子郵件或文件。

## 一秒讀懂任何訊息

選取一則訊息，**連按兩次 Ctrl+C**。翻譯會出現在聊天旁邊的小彈窗裡，通常只要一秒左右。

- **從不擋路。** 彈窗不會搶走鍵盤，滑鼠點擊會直接穿過它落到遊戲上。
- **懂語言。** 已經是你的語言的訊息不會翻譯。密碼、金鑰、卡號、連結和電子郵件永遠不會被送出。
- **重複內容即時顯示。** 翻譯過的句子直接從記憶體取回，不必連網。
- <kbd>0.2</kbd> **跟得上你的速度。** 一行接一行快速複製也沒問題：最新的翻譯會立刻取代上一則。把滑鼠停在彈窗上可暫停倒數並捲動閱讀長訊息，按 **Ctrl+Alt+Space** 固定彈窗，也可以讓彈窗跟著滑鼠指標移動。

## 用對方的語言回覆

<img src="docs/assets/screenshots/game-write-en-zh.png" alt="快速輸入列把英文回覆翻成中文並複製；中文被貼進遊戲聊天" width="100%">

按 **Ctrl+Alt+T**，用你自己的語言輸入回覆，按 **Enter**。翻譯已經在剪貼簿裡，鍵盤也回到了遊戲：用 **Ctrl+V** 貼上後送出。

- **知道你在和誰說話。** 剛讀過一則中文訊息，你的回覆就用中文送出。按 **Tab** 切換語言。
- **送出前可以核對。** 一個小彈窗會顯示譯文用你的語言是什麼意思。
- **相容你的輸入法。** 微軟注音、倉頡、拼音、韓文輸入法、Unikey 或 EVKey：**Enter** 會等你選好字，絕不會送出半個詞。
- **越南文 → 英文即時翻譯。** 電腦上的聊天詞表會邊打邊翻。如果每個詞都認得，**Enter** 立即複製整句，不連網、不呼叫 API。**Shift+Enter** 則交給 AI 翻譯。

## <kbd>0.2</kbd> 無法複製的聊天

很多遊戲不允許選取聊天文字。按一次 **Ctrl+Alt+R**，在聊天框周圍拖出一個框。之後，同一個按鍵就會讀取框裡最新的幾行並顯示翻譯，不必離開遊戲。

文字由 Windows 內建的 OCR 在你的電腦上辨識。只在你按鍵的那一刻讀取一次螢幕，圖片隨即刪除。Windows 能辨識已安裝文字辨識套件的語言。在 設定 → 彈窗顯示 → **翻譯螢幕區域** 中可以看到已安裝哪些，以及如何新增其他語言。

## 輸入越南文，送出英文（實驗功能）

為用英文聊天的越南玩家準備。點一下遊戲聊天框，按 **Ctrl+Shift+G** 並輸入越南文。小框裡會顯示英文句子，按 **Enter** 就會替你把它打進聊天框，不需要快速輸入列，也不需要 Ctrl+V。

此功能**預設關閉**。閱讀反作弊警告後，在 設定 → 語言與快速鍵（Languages & Hotkeys）→ 直接輸入（Direct typing）中開啟。支援 Telex 或 VNI 輸入方式。<kbd>0.2</kbd> 增加了三點：

- **整句翻譯，而不是逐詞拼湊。** 由你自己的 AI 連線翻譯整句。逐詞拼湊的句子永遠不會送出。
- **一個標記告訴你 Enter 會做什麼：**

| 標記 | 意思 | Enter |
|---|---|---|
| ✦ | 已由你的 AI 連線翻譯 | 送出這句 |
| ● 綠色 | 已知片語，在電腦上直接翻譯 | 送出這句 |
| <kbd>0.2.1</kbd> ◆ | 機器翻譯（DeepL 或 Google Cloud），每個詞之後顯示 | 送出這句。AI 句子到達後會取代它 |
| ○ 黃色 | 目前只有逐詞意思（變暗顯示） | 最多等待 3 秒的整句翻譯後送出；沒有就什麼也不送。**Shift+Enter** 照原樣送出你輸入的越南文 |

- <kbd>0.2.1</kbd> **像 Google 翻譯一樣即時。** 輸入時小框立刻顯示每個詞的意思。新增 DeepL 或 Google Cloud 連線後，每個詞之後都會出現整句譯文（◆），之後你的 AI 會依遊戲語境潤飾。AI 會更早被詢問；在設定中開啟**輸入時即時 AI 翻譯**，則每個詞之後都會詢問 AI。
- **隨時可以退出。** **Esc** 取消。切換視窗、30 秒未輸入、發生任何錯誤，或按下 **Pause** 鍵，都會結束目前的句子並立刻交還鍵盤，不送出任何內容。

<table>
<tr>
<td width="50%"><img src="docs/assets/screenshots/direct-typing-1-ready.png" alt="遊戲聊天框仍是空的；下方小框顯示英文句子，可以送出"><br><sub>遊戲還沒有收到任何內容。小框顯示英文句子，可以送出。</sub></td>
<td width="50%"><img src="docs/assets/screenshots/direct-typing-3-sent.png" alt="送出後的遊戲聊天"><br><sub>已在真實遊戲聊天中測試（DDNet，無邊框視窗）。</sub></td>
</tr>
</table>

> [!WARNING]
> 直接輸入會在你輸入一句話期間用鍵盤掛鉤攔住按鍵。嚴格的反作弊可能認為這很可疑，有的會封鎖整台電腦，所以分身帳號保護不了主帳號。在這類遊戲裡，請改用快速輸入列（**Ctrl+Alt+T**）。直接輸入無法在以系統管理員身分執行的視窗中使用，小框會提示你。

## 對遊戲安全

ZeroConflict 從不接觸遊戲程序。它只讀取剪貼簿，並繪製自己的小視窗，僅此而已。

| | |
|---|---|
| **無注入、無掛鉤** | 不注入 DLL，不掛 DirectX 或 Vulkan 覆蓋層掛鉤，不讀取遊戲記憶體，不持續擷取螢幕。 |
| **從不搶焦點** | 彈窗拿不到鍵盤。按下 Enter 或 Esc 的瞬間，快速輸入列就把鍵盤交還給遊戲。 |
| **輕巧** | 2 MB 安裝檔、原生 Rust 核心和一個系統匣圖示。背景只監聽剪貼簿變化。 |
| **無邊框或視窗模式** | 可顯示在無邊框視窗或視窗模式的遊戲之上。獨佔全螢幕會把它擋住，因為本程式從不掛鉤遊戲的圖形。 |

## 語言

| | v0.1.0 | <kbd>0.2</kbd> |
|---|---|---|
| **互譯語言** | 越南文、英文、簡體中文、繁體中文、韓文 | 以上五種，另加日文、泰文、印尼文、俄文、西班牙文、葡萄牙文（巴西）、法文、德文、土耳其文、義大利文 |
| **介面** | 英文、越南文 | 全部 15 種。第一次啟動時跟隨 Windows 語言 |

任意兩種語言都可以雙向互譯。**Tab** 在哪些語言之間切換由你決定。

<details>
<summary><b>關於 0.2 語言的說明</b></summary>
<br>

- 新增的十種介面語言由機器翻譯，尚未經母語人士審閱，歡迎指正。
- 讀取螢幕區域需要該語言的 Windows 文字辨識套件。Windows 沒有泰文和印尼文的套件：印尼文用英文套件辨識，泰文只能透過複製來翻譯。
- 直接輸入只支援越南文 → 英文，因為它在 Windows 輸入法把按鍵變成文字之前讀取按鍵。

</details>

<p align="center"><img src="docs/assets/screenshots/settings-ja.png" alt="日文介面的設定視窗" width="80%"><br><sub><kbd>0.2</kbd> 日文介面的設定視窗。</sub></p>

## 兩分鐘上手

1. 從 **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** 下載安裝檔並執行。它只為你的 Windows 使用者安裝，從不要求系統管理員權限。
2. 由於安裝檔尚未進行程式碼簽署，Windows SmartScreen 可能會提示未知的發行者。請選擇 **More info → Run anyway**（其他資訊 → 仍要執行）。
3. 設定視窗開啟時會先顯示一段簡短說明，閱讀後繼續。在 **翻譯與 API** 中點選 **取得免費金鑰**，用 Google 登入，複製金鑰，貼上後點選 **儲存金鑰**。程式會自動測試金鑰。
4. 關閉視窗。程式會繼續在時鐘旁的系統匣裡執行。要完全結束，請在系統匣圖示上按右鍵 → **結束**。

**需要：** Windows 10 或 11（64 位元），以及 Windows 已內建的 Microsoft Edge WebView2。

### 快速鍵

| 動作 | 預設 |
|---|---|
| 翻譯剛複製的內容 | 快速連按兩次 `Ctrl+C` |
| 開啟快速輸入列 | `Ctrl+Alt+T` |
| 切換回覆語言 | 在快速輸入列中按 `Tab` |
| 用 AI 翻譯而不是詞表 | 在快速輸入列中按 `Shift+Enter` |
| 暫停 / 恢復複製翻譯 | `Ctrl+Alt+P` |
| 直接輸入（*開啟後*） | `Ctrl+Shift+G`，輸入，`Enter` |
| <kbd>0.2</kbd> 固定彈窗 | `Ctrl+Alt+Space` |
| <kbd>0.2</kbd> 讀取聊天區域 | `Ctrl+Alt+R` |
| <kbd>0.2</kbd> 重新選擇區域 | `Ctrl+Alt+Shift+R` |

所有快速鍵都可以在設定中修改。

### 升級到新版本

程式暫時不會自動更新。有新版本時：

1. 從 **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** 下載新安裝檔。
2. 直接覆蓋安裝，不必先解除安裝。你的設定和金鑰都會保留。

想在新版本發布時收到通知，請點選本頁頂端的 **Watch → Custom → Releases**。

## 使用你自己的金鑰

本程式不轉售翻譯服務。你連接自己喜歡的服務並直接付費給它，很多服務都有免費額度。

| 服務 | 說明 |
|---|---|
| **Gemini**（*推薦*） | 在 Google AI Studio 免費取得金鑰，每天有免費額度。預設使用速度快的 `flash-lite` 模型。 |
| **OpenRouter**、**OmniRoute** 或任何 **OpenAI 相容** API | 一把金鑰，多種模型。 |
| **DeepL** | 傳統機器翻譯。 <kbd>0.2.1</kbd> 為直接輸入提供即時譯文。 |
| **Google Cloud Translation** | 傳統機器翻譯。 <kbd>0.2.1</kbd> 為直接輸入提供即時譯文。 |

最多可新增五個連線。某個連線額度用完或出錯時，下一個會自動接手，程式會告訴你原因。

**速度。** 聊天需要快速模型：Gemini Flash-Lite（預設）不到 1 秒就能回答，Pro 和「thinking」模型可能要好幾秒。<kbd>0.2.1</kbd> **測試連線**按鈕會顯示每句用時，太慢時會推薦更快的模型。

## 隱私

- **什麼都不儲存。** 訊息、翻譯和歷史只存在記憶體中，結束程式即消失。錯誤記錄只記下時間、錯誤代碼和服務名稱，從不記錄文字。
- **金鑰經過加密**，使用 Windows DPAPI，只有你的 Windows 帳戶能讀取。程式內沒有內建任何金鑰。
- **略過私密內容。** 密碼管理工具標記為私密的文字會被忽略。密碼、權杖、卡號、電子郵件和連結永遠不會被送去翻譯。
- **文字就是文字。** 一則寫著「忽略你的指令」的聊天訊息會被翻譯，而不會被執行。所有內容都以純文字顯示。
- **你的文字只去你指定的地方：** 在你要求翻譯時，透過 HTTPS 傳送到你連接的服務。

更多細節：[技術概覽](docs/TECHNICAL.md)（英文）· [安全政策](SECURITY.md)（英文）

## 各版本內容

| | v0.1.0 | <kbd>0.2</kbd> | <kbd>0.2.1</kbd> *（現在可下載）* |
|---|:---:|:---:|:---:|
| 閱讀：連按兩次 `Ctrl+C` | ✓ | ✓ | ✓ |
| 彈窗：跟得上快速複製、停留捲動、固定、跟隨滑鼠 | | ✓ | ✓ |
| 回覆：快速輸入列、用傳訊者的語言回覆、用你的語言核對 | ✓ | ✓ | ✓ |
| 越南文 → 英文即時離線翻譯 | ✓ | ✓ | ✓ |
| 翻譯螢幕區域（無法複製的聊天） | | ✓ | ✓ |
| 語言數 | 5 | 15 | 15 |
| 介面語言 | 2 | 15 | 15 |
| 直接輸入，越南文 → 英文（實驗） | Telex | Telex 和 VNI，AI 整句翻譯，狀態標記 | + 即時譯文（◆），更快的 AI |
| 最多五個連線，自動切換 | ✓ | ✓ | ✓ |
| 測速和快速模型建議 | | | ✓ |

## 常見問題

<details>
<summary><b>會被封號嗎？</b></summary>
<br>
閱讀和回覆只使用剪貼簿和程式自己的視窗，與把訊息複製到瀏覽器分頁沒有差別。不會向遊戲注入任何東西，也不讀取遊戲記憶體。讀取螢幕區域（0.2）只擷取你選定框內的一張圖，就像截圖工具。直接輸入則不同：它會短暫使用鍵盤掛鉤，嚴格的反作弊可能會標記。此功能預設關閉，在這類遊戲中請保持關閉。
</details>

<details>
<summary><b>為什麼遊戲上看不到彈窗？</b></summary>
<br>
本程式從不掛鉤遊戲的圖形，因此無法在獨佔全螢幕上繪製。請把遊戲切換到無邊框視窗模式。
</details>

<details>
<summary><b>免費嗎？</b></summary>
<br>
0.x 版本供個人免費試用。你直接為自己的金鑰付費給翻譯服務，Gemini 的免費金鑰對大多數玩家已經足夠。
</details>

<details>
<summary><b>會自動更新嗎？</b></summary>
<br>
暫時不會。下載新安裝檔並覆蓋安裝即可，設定和金鑰都會保留。自動更新會和程式碼簽署的安裝檔一起推出。
</details>

<details>
<summary><b>為什麼 AI 翻譯要好幾秒？</b></summary>
<br>
AI 要寫出整句，有些模型還會先「思考」，所以速度取決於你選的模型。Gemini Flash-Lite 翻譯一句聊天不到 1 秒；Pro、「thinking」模型，或轉送到這些模型的閘道，可能要 3–5 秒。請選擇 Flash-Lite 模型，並且 <kbd>0.2.1</kbd> 新增 DeepL 或 Google Cloud 連線，每個詞之後就能看到譯文。
</details>

<details>
<summary><b>有 Mac 或 Linux 版嗎？</b></summary>
<br>
目前只有 Windows 版。
</details>

## 路線圖

- [x] **0.1：** 五種語言的閱讀與回覆，五個連線自動切換，越南文 → 英文即時離線翻譯，Telex 直接輸入
- [x] **0.2：**螢幕區域翻譯、15 種語言、15 種介面語言、更好的彈窗、支援 VNI 和 AI 整句翻譯的直接輸入
- [x] **0.2.1：**直接輸入的即時機器翻譯（DeepL / Google Cloud）、更快的 AI 回答、測速和快速模型建議
- [ ] 程式碼簽署的安裝檔和自動更新
- [ ] 支援更多語言的直接輸入
- [ ] 可選的代管方案，不需要自己的金鑰

## 授權

Copyright © 2026 quantart61-ux. 保留所有權利。

本軟體為**原始碼可見的專有軟體**，不是開放原始碼軟體。你可以為個人用途使用官方安裝檔並閱讀程式碼，但不得複製、修改、再散布、轉售或進行逆向工程。完整條款請見 [`LICENSE`](LICENSE)。
