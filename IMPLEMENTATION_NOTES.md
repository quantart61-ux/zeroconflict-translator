# IMPLEMENTATION_NOTES.md

Ghi chú triển khai v1: các giả định nhỏ đã chọn theo hướng **đơn giản và an toàn nhất** đúng SPEC, cùng danh sách dependency kèm lý do.

## 1. Môi trường đã dùng để build & kiểm thử

| Công cụ | Phiên bản |
|---|---|
| Windows | 11 (10.0.26300) x64 |
| Rust / Cargo | 1.100.1 (stable-x86_64-pc-windows-msvc) |
| MSVC Build Tools | Visual Studio Build Tools 2026 (18.x), workload VCTools |
| Node.js / npm | 26.15.1 / 11.21.3 |
| WebView2 Runtime | 159.0.4402.55 (có sẵn trong Windows) |

> **Lưu ý:** **Smart App Control** của Windows 11 (chế độ Enforce) chặn mọi `.exe` tự biên dịch chưa ký (lỗi `os error 4551`): build script, file chạy test, cả app. Trên máy này người dùng đã tắt nó để build. Khi phát hành thật nên **ký số (Authenticode)** file cài đặt.

## 2. Cấu trúc (đúng phân lớp trong CLAUDE.md)

```
src-tauri/src/
  core/         logic thuần + unit test (không UI, không Win32, không mạng)
  security/     DPAPI, secret store, sanitizer, secret-pattern filter
  providers/    trait TranslationProvider + adapter Mock/Gemini/OpenAI-compatible/Google Cloud/DeepL/Proxy-stub
  platform/     Win32: clipboard listener + cờ riêng tư, window style, focus, monitor/DPI, SendInput (opt-in)
  commands.rs   lớp IPC mỏng: kiểm tra nhãn cửa sổ gọi tới + validate input
  lib.rs        bootstrap: plugin (single-instance đầu tiên), state, overlay, tray, hotkey
  (thêm) app_state.rs, storage.rs, i18n.rs, inbound.rs, outbound.rs, toast.rs,
         tray.rs, tray_icon.rs, hotkeys.rs, windows.rs: mỗi file một việc, để lib.rs gọn.
src/  i18n/ (vi.json, en.json), styles/, components/, windows/{toast,quick-input,settings}/, lib/
```

## 3. Giả định & quyết định triển khai

### Chống can thiệp game / cửa sổ
- **Không** inject DLL, không hook đồ họa, không đọc bộ nhớ, không chụp màn hình. Chỉ dùng API cấp hệ điều hành: clipboard listener, `RegisterHotKey` (qua plugin chính thức), style cửa sổ.
- **Toast**: tạo sẵn và ẩn. Cờ `focusable(false)` + `set_ignore_cursor_events(true)` + Win32 `WS_EX_TOPMOST|NOACTIVATE|TRANSPARENT|TOOLWINDOW|LAYERED` (gọi `SetLayeredWindowAttributes(255)` nếu tự thêm LAYERED). Hiện/ẩn bằng `SetWindowPos(SWP_NOACTIVATE|SWP_SHOWWINDOW)` / `ShowWindow(SW_HIDE)`, **không bao giờ activate**. Khi không còn toast, cửa sổ bị **ẩn** (không để overlay trong suốt thường trực), tránh làm game Borderless mất chế độ independent-flip.
- **Quick-Input**: `WS_EX_TOPMOST|TOOLWINDOW`. Lưu `HWND` foreground trước khi mở, rồi lấy focus bằng `SetForegroundWindow` **thuần**. Đã đọc mã nguồn `tao::set_focus`: khi `SetForegroundWindow` thất bại, nó **giả lập phím Alt bằng `SendInput`**, nên app **không dùng** `set_focus()` cho Quick-Input mà chỉ gọi `SetForegroundWindow` + `MoveFocus` của WebView2. Sau khi gọi, app **kiểm tra `GetForegroundWindow()`**: nếu Windows từ chối chuyển focus thì thanh **đóng ngay** và hiện toast lỗi `focus_denied`. Như vậy không bao giờ có trạng thái thanh trông như đang nhập trong khi phím vẫn đi vào game.
- Bấm ra ngoài (thanh mất focus): thanh ẩn, **bản nháp vẫn giữ trong RAM**, không ép focus về game. Bấm hotkey lần nữa khi thanh đang mở: đóng thanh và trả focus về game.
- Vị trí cửa sổ đặt hai lần liên tiếp, vì khi chuyển sang màn hình có DPI khác, `WM_DPICHANGED` có thể đổi kích thước lần đầu.
- Settings: tạo khi mở, **hủy khi đóng** (tiết kiệm RAM). Đóng Settings không thoát app (`prevent_exit` khi exit không có mã); thoát bằng tray → Thoát.

### Clipboard / luồng dịch đến
- Listener: cửa sổ message-only (`HWND_MESSAGE`) + `AddClipboardFormatListener`, không polling.
- Mỗi thông báo `WM_CLIPBOARDUPDATE` được đối chiếu với `GetClipboardSequenceNumber()`: nhiều thông báo cùng thấy một nội dung chỉ tính là **một** lần cập nhật. Thông báo bị bỏ qua (cờ riêng tư, không phải text…) sẽ **reset** bộ đếm double-copy.
- Cờ riêng tư được xử lý theo hướng **fail-closed**: nếu format có mặt mà không đọc được giá trị DWORD thì coi như đã opt-out.
- Thứ tự kiểm tra: **pause** (không mở clipboard) → bỏ qua nếu clipboard owner là chính app → **cờ riêng tư** (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory=0`, `CanUploadToCloudClipboard=0`) **trước khi đọc text** → chỉ `CF_UNICODETEXT` (bỏ qua khi có `CF_HDROP`) → đọc tối đa 2048 đơn vị UTF-16 → anti-loop (SHA-256 + 1500 ms) → double-copy → sanitize → lọc bí mật → làm sạch tiền tố chat → lọc nhiễu → nhận diện ngôn ngữ → định tuyến.
- **Double-copy**: hai lần cập nhật clipboard **cùng nội dung** trong cửa sổ thời gian (mặc định 500 ms). Các cập nhật cách nhau < 40 ms coi là cùng một lần copy (nhiều app phát nhiều format trong một lần copy). Lần copy thứ ba bắt đầu một cặp mới.
- Văn bản Latin không dấu, mơ hồ (`en` / `unknown_latin`): gửi `source = None` để provider tự nhận diện. Chỉ Hangul/Hán/có dấu tiếng Việt mới gửi gợi ý nguồn. Nếu provider trả về **y nguyên** câu gốc (ví dụ tiếng Việt không dấu khi native = vi), **không hiện toast**.
- Phân biệt Giản/Phồn thể bằng một tập nhỏ ký tự đặc trưng. Mơ hồ thì mặc định `zh-CN` (badge toast chỉ hiện `ZH` theo SPEC).
- Tiền tố chat: bỏ `[21:05]`, `(10:22 PM)`, một tag kênh ngắn kiểu `[All]`, và một tên người gửi ≤ 24 ký tự không có khoảng trắng. Giữ nguyên các nhãn phổ biến (`Note:`, `PS:`, `http:`…). Có thể tắt trong Cài đặt.
- Yêu cầu inbound mới sẽ **abort** task cũ; kết quả cũ bị bỏ qua nhờ `request_id`.

### Luồng gửi đi
- Enter → dịch → đăng ký anti-loop **trước** → ghi clipboard (owner = cửa sổ listener) → lưu lịch sử RAM → hiện check "Đã copy" ~900 ms → ẩn thanh → trả focus. Tự dán (opt-in, mặc định TẮT): đợi 60 ms rồi chỉ `Ctrl+V`, **không bao giờ Enter**.
- Outbound không áp dụng bộ lọc slang/độ dài tối thiểu (người dùng chủ động gõ), nhưng **vẫn chặn** nội dung trông giống bí mật (`sensitive_blocked`).
- IME: chặn Enter/Tab/Esc khi `compositionstart…end`, khi `isComposing`, khi `keyCode 229`, **và 120 ms sau `compositionend`** (IME tiếng Hàn trên Chromium gửi lại chính phím Enter vừa chốt chữ). Unikey/EVKey (Telex/VNI) không dùng composition nên không bị ảnh hưởng.
- Tab đổi ngôn ngữ đích ngay lập tức và **lưu luôn** (`target_lang`), đồng bộ với tray.

### Provider
- `gemini`: `POST …/v1beta/models/{model}:generateContent`, key nằm trong header `x-goog-api-key` (**không bao giờ đặt key trong URL**). Model mặc định `gemini-flash-lite-latest`, sửa được trong Settings. Đo thật với key người dùng (2026-12-20): Flash-Lite 0,35–0,72 s mỗi câu kể cả lần gọi đầu; `gemini-flash-latest` (3.8 Flash) mất 4–17 s nên vượt giới hạn 5 s. Vì token suy nghĩ được tính vào `maxOutputTokens` và mức suy nghĩ mặc định là "medium", request gửi `thinkingConfig.thinkingLevel = "low"` (trừ các model `gemini-1*`/`gemini-2*`, vốn không hỗ trợ trường này) và đặt `maxOutputTokens = 4096`. Nếu model trả về rỗng vì hết token, lỗi hiện mã `MAX_TOKENS`. **Cần kiểm chứng bằng nút "Kiểm tra kết nối"** với key thật. Tên model đặt trong URL nên được lọc chặt (`[A-Za-z0-9._-]`, không có dấu chấm ở đầu).
- `openai_compatible`: endpoint do người dùng nhập, **bắt buộc HTTPS**, không chứa credential, query hay fragment. Gọi `{base}/chat/completions`. Model **bắt buộc nhập**: không đặt sẵn model mặc định vì tên model thay đổi theo dịch vụ. Không gửi `temperature`, để tương thích với các model reasoning.
- `google_cloud` (v2 Basic, `format: text` để không nhận HTML entity) và `deepl` (key `:fx` → `api-free`). DeepL có thể không hỗ trợ một số cặp ngôn ngữ; khi đó trả lỗi `provider_error` có mã.
- `proxy`: chỉ là interface, luôn trả `proxy_not_available`. Không có URL hay secret.
- HTTP: `reqwest` + **native-tls (Windows SChannel)**: xác thực chứng chỉ bằng kho chứng chỉ của hệ điều hành, `https_only(true)`, **không theo redirect** (để không chuyển tiếp header xác thực), timeout cứng 5 s (thêm `tokio::time::timeout`), body tối đa 256 KB. Không dùng proxy hệ thống (đã tắt feature `system-proxy`), có thể bổ sung sau nếu cần.
- Lỗi chỉ dùng **mã của app** (`http_500`, `bad_json`…). Body từ server chỉ dùng nội bộ để phân loại 400-invalid-key và **không bao giờ** được lưu hay hiển thị. Thêm biến thể `InvalidConfig` (model/endpoint sai) ngoài danh sách trong SPEC.

### Bảo mật & quyền riêng tư
- Khóa API: một blob DPAPI (`CryptProtectData`, phạm vi user hiện tại, `CRYPTPROTECT_UI_FORBIDDEN`, entropy riêng của app) tại `%AppData%\ZeroConflictTranslator\secrets.bin`, ghi atomic. Bản plaintext chỉ tồn tại trong `Zeroizing`. Lệnh IPC chỉ **ghi/xóa** key và trả về trạng thái có/không, **không bao giờ đọc key ra UI**.
- `settings.json` (cùng thư mục) chỉ chứa tùy chọn không nhạy cảm. File hỏng thì dùng mặc định.
- Cache LRU (256 mục), lịch sử (10 mục), bản nháp: **chỉ trên RAM**, được `zeroize` khi bị xóa hoặc evict, và khi thoát app (`RunEvent::Exit` → `clear_ram_data`).
- **Không có file log.** `log_error` chỉ in `timestamp + mã lỗi + provider` ra stderr **ở bản debug**. Bản release không có console và không ghi gì.
- Sanitizer bỏ ký tự zero-width, BiDi override/isolate, tag char, ký tự điều khiển. Giữ khoảng trắng đơn và **một** lần xuống dòng.
- Prompt injection: `<source_text>…</source_text>`, mọi biến thể thẻ (khác hoa/thường, có khoảng trắng, `source-text`, có thuộc tính) trong input được đổi thành `[source text]`. System prompt đúng nguyên văn SPEC.
- XSS: toàn bộ text động render bằng text node của React. Không có `innerHTML`/`dangerouslySetInnerHTML`/Markdown/`eval`, không dùng `localStorage`.
- **CSP** (`tauri.conf.json`): `default-src 'self'; script-src 'self'; style-src 'self'; connect-src ipc: http://ipc.localhost; object-src/base-uri/form-action/frame-src/worker-src 'none'`, `freezePrototype: true`, `withGlobalTauri: false`. Asset build không có script/style inline. Tauri tự thêm hash/nonce cho script nội bộ của nó.
- **Capabilities** (`src-tauri/capabilities/`): mỗi cửa sổ chỉ có `event:listen/unlisten` + đúng các lệnh của nó (toast: 1 lệnh; quick-input: 6; settings: 10). **Không** cấp `core:default` và không cấp quyền plugin nào cho JS (global-shortcut, autostart chỉ dùng từ Rust). Ngoài ra mỗi command còn tự kiểm tra `window.label()`.
- Single instance: mở app lần hai thì chỉ focus Settings của instance đang chạy. Không bao giờ yêu cầu quyền Admin. Autostart dùng khóa `HKCU\…\Run` (plugin chính thức). Installer NSIS ở chế độ `currentUser`.

### UI
- Không dùng Tailwind: CSS thuần với token từ DESIGN.md trong `src/styles/tokens.css`. Ít dependency hơn, dễ khớp CSP hơn.
- Không có checkbox, radio, select hay alert gốc: Toggle, Segmented (radiogroup) và Select (listbox) đều tự vẽ, hỗ trợ bàn phím. Slider là `input[type=range]` đã style lại toàn bộ.
- Settings **tự lưu** ngay khi thay đổi; slider lưu khi thả tay, ô text lưu khi blur hoặc Enter. Có chỉ báo "Đã lưu".
- Icon tray được vẽ bằng code (bong bóng chat + chấm trạng thái xanh/xám), không cần file ảnh. Icon app sinh từ `src-tauri/app-icon.png` bằng `tauri icon`.
- Font: dùng stack hệ thống theo DESIGN.md (Segoe UI Variable → YaHei/JhengHei → Malgun Gothic). Không tải font từ xa.

## 4. Dependency manifest

Phiên bản lấy từ registry chính thức (crates.io / npmjs) ngày 2026-12-19. crates.io đã có Tauri 3 alpha nhưng SPEC yêu cầu **Tauri v2** nên dùng bản 2.x ổn định mới nhất.

### Rust (crates.io)
| Crate | Phiên bản | Lý do |
|---|---|---|
| `tauri` (feature `tray-icon`) | 2.13.1 | Framework app chính thức (Tauri v2) + tray. |
| `tauri-build` | 2.8.1 | Build script chính thức: sinh context, ACL/permission cho từng command. |
| `tauri-plugin-single-instance` | 2.5.5 | Plugin chính thức: chỉ một instance. |
| `tauri-plugin-global-shortcut` | 2.4.1 | Plugin chính thức: hotkey toàn cục bằng `RegisterHotKey` (không hook bàn phím). |
| `tauri-plugin-autostart` | 2.7.0 | Plugin chính thức: khởi động cùng Windows ở mức user (HKCU). |
| `windows` | 0.101.0 | Binding Win32 chính thức của Microsoft: clipboard, DPAPI, style cửa sổ, monitor/DPI, SendInput. |
| `serde` / `serde_json` | 1.0.230 / 1.0.157 | Chuẩn de-facto cho (de)serialize IPC/settings. |
| `tokio` (`time`,`sync`,`macros`,`rt`) | 1.54.2 | Timeout cứng 5 s; là runtime nền của Tauri. `test-util` chỉ dùng trong dev. |
| `reqwest` (`json`,`native-tls`,`http2`, tắt default) | 0.13.5 | HTTP client phổ biến nhất; TLS qua SChannel của Windows (xác thực chứng chỉ bằng kho của OS). |
| `lru` | 0.19.2 | Cache LRU trên RAM, crate phổ biến, được duy trì tốt. |
| `sha2` | 0.11.3 | SHA-256 cho anti-loop (RustCrypto). |
| `zeroize` | 1.9.2 | Xóa sạch khóa/chuỗi nhạy cảm khỏi RAM (RustCrypto). |
| `regex` | 1.13.2 | Crate chính thức của rust-lang: lọc bí mật, timestamp, URL (không có backtracking, an toàn trước ReDoS). |
| `proptest` (dev, app + `ime-core`) | 1.12.0 | Property test: sinh hàng nghìn đầu vào và thu gọn ca lỗi. Thư viện chuẩn của hệ sinh thái Rust, chỉ có trong test, không vào bản build. |
| `tokio` features `net`, `io-util` (dev) | 1.54.2 | Chỉ cho máy chủ HTTP giả trên 127.0.0.1 trong test hợp đồng nhà cung cấp. |

### npm
| Package | Phiên bản | Lý do |
|---|---|---|
| `react`, `react-dom` | 19.3.1 | UI; JSX tự escape text (plain text). |
| `@tauri-apps/api` | 2.13.0 | API JS chính thức (`invoke`, event). |
| `lucide-react` | 1.94.0 | Bộ icon duy nhất theo DESIGN.md (stroke 1.5). |
| `@tauri-apps/cli` (dev) | 2.13.1 | CLI chính thức: build, tạo icon. |
| `typescript` (dev) | 7.1.2 | Typecheck (`tsc --noEmit`). |
| `vite` (dev) | 8.4.4 | Bundler (multi-page cho 3 cửa sổ). |
| `@vitejs/plugin-react` (dev) | 6.3.1 | Plugin React chính thức của Vite. |
| `@types/react`, `@types/react-dom` (dev) | 19.3.4 / 19.3.0 | Kiểu dữ liệu cho React. |
| `vitest` (dev) | 5.1.2 | Chạy test giao diện; cùng hệ với Vite, dùng lại cấu hình React. |
| `jsdom` (dev) | 31.3.0 | DOM giả lập cho test React (không cần trình duyệt). |
| `@testing-library/react`, `@testing-library/dom` (dev) | 16.3.3 / 10.4.2 | Thư viện test React phổ biến nhất: tương tác như người dùng (gõ, Enter, dán, IME). |

Không dùng thêm crate hay package nào khác. Các gói test chỉ nằm trong dev-dependencies, không có trong bản cài. **Không dùng plugin JS** của Tauri (clipboard, fs, shell…).

### Kết quả audit
- `cargo audit`: **0 lỗ hổng**. Có 3 cảnh báo *unmaintained* (`zbus_names`, `zvariant`, `zvariant_derive`, RUSTSEC-2026-0370/0371/0372). Các crate này đến từ `tauri-plugin-single-instance` **chỉ trên Linux** (D-Bus). `cargo tree --target x86_64-pc-windows-msvc` xác nhận chúng **không có** trong bản build Windows. Hiện chưa có bản sửa từ upstream.
- `npm audit`: **0 lỗ hổng**.

## 5. Review chéo (2 AI khác) và kết quả xử lý

Mỗi phát hiện đã được đối chiếu với code thật, và với mã nguồn Tauri/tao/wry khi cần, trước khi sửa. Các điểm đã sửa đều có test hồi quy (`cargo test`: 92 → 100 test).

| Phát hiện | Kết luận | Xử lý |
|---|---|---|
| Quick-Input bỏ qua kết quả `SetForegroundWindow` | Đúng | Kiểm tra foreground; nếu thất bại thì đóng thanh và hiện toast `focus_denied` |
| Auto-paste không kiểm tra lại cửa sổ sau 60 ms | Đúng | Chỉ Ctrl+V khi foreground vẫn là cửa sổ cũ và thanh đang đóng |
| `open_settings` gọi `set_focus()` của tao (giả lập Alt) | Đúng (đã đọc mã tao 0.38) | Dùng `SetForegroundWindow` thuần |
| Race đóng/mở Quick-Input qua `run_on_main_thread` | **Sai**: `run_on_main_thread` chạy ngay khi đã ở main thread (tauri-runtime-wry 2.14) | Thêm chú thích, không đổi logic |
| `Webview::set_focus()` có thể gọi `SendInput` | **Không**: wry 0.58 chỉ `MoveFocus` + `SetFocus` | — |
| Cờ riêng tư clipboard fail-open | Đúng | Fail-closed |
| `GetMessageW` = -1 lặp vô hạn | Đúng | `while … .0 > 0` |
| Thông báo clipboard trùng làm double-copy kích hoạt nhầm | Đúng (có điều kiện) | Đối chiếu sequence number |
| Sự kiện bị bỏ qua không reset double-copy | Đúng | Thêm `InputEvent::Skipped` |
| Base64Blob chỉ xét lần khớp đầu | Đúng (ví dụ của review là chuỗi hex nên vốn đã bị HexBlob bắt) | `find_iter` cho mọi mẫu |
| Mẫu bí mật bị lọt (`_` trước tiền tố, UUID hoa, thẻ có dấu `.`, PGP, `sk_live_`) | Đúng | Bổ sung mẫu, thêm cửa sổ nhóm số cho thẻ |
| Hash anti-loop lệch khi đổi CRLF; giữ hash khi ghi lỗi | Đúng | Chuẩn hóa xuống dòng; `forget()` khi ghi lỗi |
| `ftp:`/`ws:`/`file:` bị cắt như tên người gửi | Đúng | Bỏ qua mọi `scheme://`; lọc URL theo mọi scheme |
| Bare domain thiếu TLD | Đúng một phần | Thêm TLD phổ biến; không dùng "mọi TLD" vì sẽ nuốt chat kiểu `gg.ez` |
| `SecretStore` xóa key khác khi lỗi I/O | Đúng | Chỉ thay blob khi lỗi Crypto/Corrupt; ghi có khóa |
| Lỗi kho key hiện thành `missing_api_key`; giải mã 4 lần | Đúng | Lỗi `secret_store` riêng; `present_ids()` chỉ giải mã một lần |
| Endpoint có credential được lưu vào `settings.json` | Đúng | Validate trước khi lưu, và `normalized()` loại `@ ? #` |
| `save_settings` không rollback / bỏ qua lỗi autostart | Đúng | Ghi đĩa trước rồi mới cập nhật RAM; autostart lỗi thì giữ giá trị cũ |
| Autosave: phản hồi cũ ghi đè UI | Có thể (lệnh sync vốn chạy tuần tự) | Revision guard ở frontend |
| `toast_idle` ẩn nhầm toast mới | Đúng | `toast_idle(lastId)` + kiểm tra `is_latest` trên main thread; nội dung chỉ gửi sau khi đặt cửa sổ |
| Hủy/đóng thanh không vô hiệu request outbound | Đúng | Đóng thanh làm tăng `outbound_seq` |
| Cache không xóa khi đổi provider/model/ngôn ngữ gốc | Đúng | Xóa cache |
| `clean_output` chạy cả với DeepL/Google | Đúng | Chỉ chạy với provider LLM (`is_llm`) |
| Toast VI→VI khi provider tự nhận diện là ngôn ngữ gốc; cache hit không hủy task cũ | Đúng | Bỏ qua kết quả đó; abort task cũ |
| OpenAI-compatible không lọc `type` | Đúng | Chỉ lấy phần `text` |
| Gemini `maxOutputTokens: 1024` với thinking | Đúng (theo tài liệu Gemini) | `thinkingLevel: low`, 4096 token |
| Ký tự vô hình còn sót / thẻ `＜/source_text＞` | Đúng (rủi ro thấp) | Bổ sung VS, U+2028/2029, ngoặc toàn khổ, thẻ thiếu `>` |
| "Xóa dữ liệu RAM" không xóa text trong WebView | Đúng với toast; **sai** với Quick-Input (thanh tự xóa nội dung khi đóng) | Phát `toast:clear` + ẩn cửa sổ |
| Bản sao chuỗi chưa zeroize | Đúng | `CapturedText` zeroize khi drop; header DeepL dùng `Zeroizing`; bỏ `clone()` ở submit |
| CSP `style-src 'self'` chặn style động của React | **Sai**: đã thử thực tế, CSP chỉ chặn thuộc tính `style` viết trong HTML; style gán qua CSSOM (cách React làm) vẫn áp dụng | — |
| *Vòng 2:* `thinkingLevel` gửi cho model tùy chỉnh không hỗ trợ → HTTP 400 | Đúng một phần (Gemini 1.x/2.x vốn đã loại trừ, nhưng `gemma-*` thì chưa) | Đổi sang danh sách cho phép: chỉ `gemini-*` từ bản 3 trở lên |
| *Vòng 2:* endpoint bẩn bị xóa lẻ ký tự thành host rác | **Không**: thay nguyên URL bằng endpoint mặc định | Thêm ví dụ của review vào test |
| *Vòng 2:* gộp sequence number làm hỏng double-copy | **Không**: đã thử thật, copy lại cùng câu vẫn làm số tăng (48 → 53) | — |
| *Vòng 2:* click ra ngoài có vô hiệu request outbound không | Có: mọi đường đóng thanh đều đi qua `dismiss_quick_input` | — |
| *Vòng 2:* `quick_input_finish` gọi trễ có đóng nhầm thanh mới mở không | Không xảy ra được với timer JS (đã xóa khi mở lại), nhưng backend chưa tự bảo vệ | Thêm mã phiên `session`: lệnh finish/cancel của phiên cũ bị bỏ qua |
| *Vòng 2:* "Xóa dữ liệu RAM" có xóa text trong WebView Quick-Input không | Thanh đang ẩn thì vốn không giữ text, nhưng cứ chắc ăn | Phát thêm `quick-input:clear` |
| *Vòng 2:* bị chặn focus có làm mất bản nháp không | **Không**: đường đóng thanh khi bị từ chối không đụng tới `draft` | — |
| *Chạy thật (bản cài NSIS):* bấm Ctrl+Alt+T không mở được thanh nhập | **Lỗi thật**, gồm 2 nguyên nhân | (1) `SetForegroundWindow` thuần bị khóa foreground từ chối, nên khi thất bại sẽ thử thêm `AttachThreadInput` với luồng đang ở foreground, kích hoạt rồi tách ngay (không phím giả, không chạm vào process khác). (2) `Focused(false)` phát ra cả khi focus chỉ chuyển vào cửa sổ con WebView2, nên trước đây thanh tự đóng ngay sau khi mở. Giờ đợi 120 ms rồi mới đóng nếu foreground thật sự là cửa sổ khác. Đo thực tế: thanh hiện và giữ focus suốt 1,5 s |

### Dễ dùng cho người mới (2026-12-20)
- **Mở tay luôn hiện cửa sổ.** Chỉ khi Windows tự khởi động app (tham số `--autostart`), và app đã sẵn sàng dịch (đã đồng ý điều khoản, đã có key), thì app mới chạy ngầm ở khay. Trước đây mở từ Start menu không thấy gì xảy ra.
- **Lần đầu vào thẳng trang "Dịch & API"** khi chưa có key, kèm hướng dẫn lấy key Gemini miễn phí trong 3 bước.
- **Nút "Lấy key miễn phí"** gọi lệnh `open_key_page(provider)`.
  - Rust tra URL từ danh sách cố định trong `platform/key_page.rs` (chỉ HTTPS) rồi mở bằng `ShellExecuteW`. Frontend không thể truyền URL tùy ý.
  - Lệnh này chỉ cấp cho cửa sổ Settings (capability `allow-open-key-page`).
  - Thêm feature `Win32_UI_Shell` của crate `windows`; không thêm dependency mới.
- **Lưu key xong tự chạy "Kiểm tra kết nối".**
- **Mở sẵn kết nối:** khi thanh nhập mở, app gửi một `HEAD` không kèm key tới host của provider, để kết nối TLS nằm sẵn trong pool trước câu dịch đầu.
- **Thông báo lỗi dễ hiểu hơn:** hết hạn mức (429) nói rõ giới hạn của key miễn phí; quá thời gian chờ gợi ý dùng Flash-Lite.
- **CI** `.github/workflows/build.yml`: chạy `npm run build`, `cargo test`, clippy `-D warnings`, `tauri build` trên `windows-latest`, rồi đính kèm bộ cài làm artifact. Chỉ dùng action chính chủ của GitHub (`checkout`, `setup-node`, `upload-artifact` v7) và quyền `contents: read`.

### Chống hỏng im lặng (2026-12-20)
- **`core/health.rs`** (logic thuần, có test) gom mọi kết quả gọi provider thành một trạng thái `ok | warning | error` kèm mã `health.*`.
  - Chỉ lưu mã lỗi, không bao giờ lưu nội dung chat.
  - Lỗi phía đầu vào (quá dài, nhạy cảm, yêu cầu cũ, không lấy được focus) bị bỏ qua, vì không nói lên việc dịch vụ có hoạt động hay không.
- **`health.rs`** (lớp app) ghi nhận kết quả của mọi lần dịch: dịch đến, dịch đi và "Kiểm tra kết nối".
  - Khi trạng thái đổi: vẽ lại icon khay, tooltip và menu khay, đồng thời đẩy sang Cài đặt.
  - Icon khay: chấm xanh khi ổn, xám khi tạm dừng, vàng khi có cảnh báo, đỏ khi lỗi. Lỗi luôn hiện, kể cả lúc đang tạm dừng.
- **Hết lượt:**
  - 429 đọc `retryDelay` của Google (lấy số giây, giới hạn 1–3600).
  - Nếu quota id chứa `PerDay` thì coi là `quota_exhausted`. DeepL 456 cũng là `quota_exhausted`.
  - Trong thời gian chờ, app không gọi mạng (mặc định 30 s; hết quota ngày thì 5 phút) và trả lỗi ngay. "Kiểm tra kết nối" bỏ qua thời gian chờ.
  - Đổi key hoặc provider thì xóa lỗi và thời gian chờ cũ.
  - Đọc tối đa 8 KB thân phản hồi lỗi để phân loại; không lưu, không hiển thị.
- **Thử lại 1 lần** với lỗi tạm thời (mất kết nối, HTTP 500/502/503), sau 250 ms, chỉ khi còn ít nhất 1,5 s. Tổng thời gian vẫn không vượt 5 s.
- **Chậm kéo dài:** nếu trung bình 5 lần gần nhất ≥ 3 s (cần tối thiểu 3 mẫu) thì cảnh báo và gợi ý dùng Flash-Lite.
- **Phím tắt bị chiếm khi khởi động:** đánh dấu `hotkey_in_use` và luôn mở Cài đặt, kể cả khi khởi động cùng Windows.
- **Không theo dõi được clipboard:** app vẫn chạy (đánh dấu `clipboard_unavailable`), thay vì thoát.
- **Lỗi khởi tạo** (ví dụ thiếu WebView2): hiện `MessageBoxW` song ngữ vi/en, chỉ kèm tên loại lỗi, rồi thoát.

### Nhiều kết nối API, tự chuyển khi hết lượt, đếm lượt (2026-12-20)
- **Tối đa 5 kết nối** (`Settings.connections`), dùng theo thứ tự từ trên xuống.
  - Mỗi kết nối có loại, tên, model, endpoint, bật/tắt và số câu được dịch mỗi ngày.
  - Key lưu trong DPAPI theo `id` của kết nối.
  - File cài đặt 0.1.0 (`active_provider` + `provider_models`) tự chuyển thành kết nối #1, giữ `id` = mã provider cũ, nên key đã lưu vẫn dùng được, không phải nhập lại.
- **Tự chuyển kết nối** (`translate.rs`): khi kết nối trước hết lượt, đang chờ, sai key, thiếu key, mất mạng, quá giờ hoặc lỗi máy chủ, app thử kết nối kế tiếp. Chỉ lỗi "văn bản quá dài" không chuyển.
  - Tổng thời gian vẫn tối đa 5 s.
  - Khi còn kết nối dự phòng, kết nối đang thử được tối đa 3,5 s (để lại 1,5 s cho dự phòng) và không thử lại; chuyển sang dự phòng nhanh hơn.
  - Lỗi báo cho người dùng khi tất cả đều hỏng là lỗi của kết nối #1.
- **Theo dõi sức khỏe theo từng kết nối:** mỗi kết nối có lỗi và thời gian chờ riêng.
  - Còn ít nhất một kết nối chạy được: cảnh báo vàng "Kết nối X đang lỗi, đang dịch bằng kết nối dự phòng".
  - Không kết nối nào chạy được: hiện lỗi của kết nối #1.
- **Đếm lượt** (`core/usage.rs`, `usage.rs`): đếm số lần dịch thành công của mỗi kết nối trong ngày.
  - "Ngày" theo giờ Thái Bình Dương (Mỹ), vì quota ngày của Gemini làm mới lúc nửa đêm giờ đó; mùa đông là 15:00 giờ Việt Nam. Có xử lý giờ mùa hè.
  - Lưu ở `%APPDATA%\ZeroConflictTranslator\usage.json`, chỉ có ngày và số đếm, ghi atomic.
  - Khi máy chủ báo hết quota ngày, bộ đếm được đặt đầy.
  - Lưu key mới thì bộ đếm của kết nối đó về 0.
- **Hiển thị lượt dùng:**
  - Cài đặt: mỗi kết nối hiện "đã dùng X/Y, còn Z, lượt mới lúc HH:MM" (giờ máy).
  - Khay: tooltip ghi số lượt còn lại hôm nay của kết nối #1, và cảnh báo khi còn ≤ 10 %.
  - Toast hết quota: ghi giờ có lượt mới và gợi ý thêm kết nối với key khác.
  - Giới hạn mỗi ngày do người dùng nhập (mặc định Gemini 500), chỉ để báo, không chặn. Máy chủ vẫn là nơi quyết định.
- **Cổng chạy trên máy (OmniRoute, LiteLLM…):** endpoint OpenAI-compatible được dùng `http://` nếu máy chủ là `localhost`, `127.0.0.1` hoặc `::1`.
  - Client riêng: không redirect, không proxy, chờ kết nối tối đa 700 ms.
  - Key không bắt buộc; nếu không có key thì không gửi header `Authorization`.
  - Mọi máy chủ khác vẫn bắt buộc HTTPS. Đã test: `http://192.168.x`, `localhost.evil.com`, `127.0.0.2`, `user@localhost` đều bị từ chối.
- **Xóa kết nối thì xóa luôn key của nó.** Đổi loại kết nối (ví dụ Gemini sang DeepL) cũng xóa key, vì key của dịch vụ này không được gửi sang dịch vụ khác.

### Proxy, phím tắt tự lấy lại, chẩn đoán (2026-12-20)
- **Proxy hệ thống:** bật tính năng `system-proxy` của `reqwest`, nên app đọc proxy cấu hình trong Windows (mạng trường học, công ty).
  - Không thêm thư viện mới: `windows-registry` đã có trong cây phụ thuộc, do `tauri-plugin-autostart` kéo vào.
  - Cổng chạy trên máy (localhost) vẫn bỏ qua proxy (`no_proxy`).
- **Phím tắt tự lấy lại:** khi một phím tắt đang bị app khác giữ (`in_use`), cứ 15 s app thử đăng ký lại đúng phím đó. Những phím đang chạy bình thường thì không bị đụng tới.
  - Lấy lại được thì cảnh báo tự tắt và trang Cài đặt tự cập nhật.
  - Việc đăng ký chạy trên luồng chính, vì cửa sổ ẩn của plugin phím tắt nằm ở đó.
- **"Sao chép thông tin chẩn đoán"** (trang Bảo mật & Giới thiệu, lệnh `copy_diagnostics`, chỉ cửa sổ Cài đặt được gọi) gồm:
  - Phiên bản và hệ điều hành; mã trạng thái; các ngôn ngữ đang chọn; trạng thái phím tắt.
  - Độ trễ trung bình; key store đọc được hay không.
  - Mỗi kết nối: loại, đích (`official`, `local` hoặc chỉ tên máy chủ), model, có key hay không, trạng thái, số lượt hôm nay.
  - **Không có:** nội dung chat, bản dịch, key, tên gợi nhớ do người dùng đặt, đường dẫn endpoint.
  - Đi qua bộ chống vòng lặp clipboard, nên app không tự dịch báo cáo mình vừa sao chép.

### Thanh dịch 2 chiều, dịch ngược, tên game, vị trí popup, hướng dẫn (2026-12-20)
- **Thanh dịch nhanh hai chiều** (`core::router::bar_mode`):
  - Chữ khác hệ chữ của người dùng (Trung, Hàn; hoặc tiếng Việt có dấu khi ngôn ngữ của bạn không phải tiếng Việt) được coi là tin nhắn của người khác. App dịch sang ngôn ngữ của bạn, hiện ngay dưới thanh, **không chép** vào clipboard, và để thanh mở để gõ trả lời.
  - Chữ Latinh thì khó đoán: có thể là tiếng Anh, tiếng Việt không dấu, hay "go mid". App chỉ coi là tin của người khác khi nó được **dán** vào (thanh báo `pasted`) và không có từ viết tắt tiếng Việt. Gõ tay thì luôn là câu của bạn để gửi.
- **Trả lời bằng tiếng người kia** (`reply_follows_sender`, mặc định bật):
  - Sau khi đọc một tin (copy 2 lần hoặc dán vào thanh), ngôn ngữ đích chuyển sang ngôn ngữ của tin đó, nếu nó có trong vòng Tab.
  - Tiếng Trung phồn thể khi vòng Tab chỉ có giản thể thì vẫn trả lời bằng tiếng Trung (`reply_lang`).
- **Dịch ngược** (`back_translate`, mặc định bật):
  - Sau khi chép câu đã dịch, app dịch câu đó về ngôn ngữ của bạn và hiện cả hai trong popup ("Đã chép" + nghĩa).
  - Chạy sau khi thanh đã đóng, nên không làm chậm việc gửi. Tốn thêm một lượt mỗi câu (có cache). Lỗi khi dịch ngược thì popup chỉ hiện câu đã chép.
- **Tên game** (`game_name`):
  - Đưa vào hướng dẫn cho AI thành một dòng: "The players are playing the video game X…". DeepL nhận qua tham số `context`.
  - `clean_game_name` chỉ giữ chữ cái (mọi hệ chữ), số, khoảng trắng và `-:.'&+`, tối đa 40 ký tự. Không có dấu ngoặc kép, `<>` hay xuống dòng, nên không thể chèn lệnh hay thẻ `<source_text>` vào prompt. Có test.
  - Đổi tên game thì xóa cache dịch.
- **Vị trí popup tự chọn** (`toast_custom`):
  - Bản đồ màn hình thu nhỏ trong trang Overlay: bấm, kéo, hoặc dùng phím mũi tên.
  - Góc gần nhất của popup đặt đúng điểm đã chọn, và popup luôn nằm trong màn hình (`toast_placement_at`, có test).
  - Popup vẫn click-through, NOACTIVATE như cũ. Không có chế độ kéo popup trực tiếp, vì như vậy phải tạm bỏ cờ click-through.
- **Thanh dịch nhanh cao 200 DIP** (trước là 120): đủ chỗ cho nghĩa dài tối đa 4 dòng. Vùng thêm vào trong suốt.
- **Trang "Hướng dẫn"** là trang mở đầu của Cài đặt:
  - Đọc tin, nhắn tin, đổi ngôn ngữ.
  - API key là gì và lấy ở đâu; dùng được bao nhiêu; hết lượt thì sao; OmniRoute.
  - Phím tắt lấy từ cài đặt thật.
  - Thêm `README.md` cho người dùng.
- **Ô "Game đang chơi"** cũng tự lưu sau 0,8 s ngừng gõ (`CommitInput.autoCommitMs`), để gõ xong đóng cửa sổ ngay vẫn không mất. Các ô endpoint vẫn chỉ lưu khi rời ô, để không báo lỗi khi địa chỉ mới gõ dở.

### Bản thử bộ gõ dịch `poc/win-input/` (2026-12-20)
- Mục đích: kiểm tra chữ do bộ gõ bắt phím gõ ra có vào được ô chat không. Đây là crate riêng, không thuộc app v1; `CLAUDE.md` mục 7 cho phép riêng thư mục này.
- Quyết định sau 4 bản kiểm chéo:
  - chạy trong một tiến trình;
  - 3 trạng thái: Tắt → Đang gõ → Đang gửi → Tắt;
  - chỉ cài hook trong phiên gõ;
  - Enter chốt đúng câu đang hiện, không gửi lại;
  - có lỗi thì trả bàn phím trước;
  - thử 3 cách xuất chữ;
  - khung xem trước Win32 thuần.
- Dependency: chỉ crate `windows` 0.101 (cùng bản với app v1, thêm feature `Win32_UI_Accessibility` và `Win32_Security`).
- Kết quả thử thật: xem `poc/win-input/README.md`.
  - Ô nhập Win32 cổ điển: cả 3 cách đều đúng với tiếng Việt, Hàn, Trung, chữ ngoài BMP và câu dài.
  - Esc và kill giữa phiên đều trả bàn phím ngay.
  - Notepad mới của Windows 11 làm hỏng chữ.
  - Edge: cả 3 cách đều đúng, Enter được nhận như phím gửi chat.
  - Pause, đổi cửa sổ và ngừng gõ 30 giây đều huỷ phiên đúng.
- Tầng dịch nhanh (không mạng, không dependency mới):
  - `telex.rs` tự đổi Telex, vì phiên gõ giữ phím nên bộ gõ của Windows không thấy phím. Dấu đặt kiểu cũ.
  - `lexicon.rs` là từ điển chat game Việt → Anh.
  - `translate.rs` ghép cụm dài nhất, tối đa 3 từ. Thứ tự dò: có dấu, rồi dạng gõ thô, rồi bỏ dấu.
  - Từ chưa có được gửi nguyên văn dạng gõ thô, để từ tiếng Anh không bị Telex làm hỏng ("good" không thành "gôd").
  - Câu mẫu cũ chuyển sang tiền tố `;`.
  - Trên Edge: 21/21 câu dịch đúng qua cả 3 cách xuất.
- Vá lỗi sau khi rà soát (2026-12-20):
  - **Chat lẫn tiếng Anh:** cả câu "bỏ phiếu" Việt hay Anh, từ mơ hồ theo phe đông, hoà thì giữ nguyên như gõ. Chọn cách này thay vì danh sách chặn cứng, vì cùng một chữ "do" phải ra "do" trong "I do" nhưng ra "items" trong "lay do di".
  - **Backspace:** xoá một chữ đang hiện bằng cách dựng lại phím Telex từ chữ đã đổi (`telex::to_telex`). Thêm test bảo đảm mọi từ có dấu trong từ điển đều gõ được bằng Telex, để chặn việc thêm từ viết kiểu dấu mới ("hoà") mà không bao giờ khớp.
  - **Phím:** chữ được đọc bằng `ToUnicodeEx` theo bố cục của cửa sổ đích, cờ `0x4` để không đổi trạng thái bàn phím (Windows 10 1607 trở lên). Bố cục US là dự phòng khi không lấy được bố cục.
  - **Ctrl+Backspace** xoá từ, thay vì huỷ phiên.
  - **Phím không gõ ra chữ** bị giữ lại và khung xem trước báo.
  - **Phím đang giữ trước phiên:** bỏ qua phím lặp, phím nhả vẫn tới game.
  - **Enter:** bản thử đợi nhả Enter (tối đa 300 ms) rồi mới gỡ hook và gửi. Hook vẫn được gỡ trước khi gửi, đúng mục 7; trong lúc chờ, hook không giữ phím mới nào, chỉ giữ lại phím nhả và phím lặp của Enter. Trang thử đếm nhấn/nhả Enter: luôn bằng nhau.
  - **Khung xem trước:** câu dài thì xuống dòng (tối đa 6 dòng), khung cao lên phía trên.
  - 40 unit test; các bài thử thật trên Edge đều đạt (xem README).
- Chưa thử trong game. Việc thử trong game là quyết định của người dùng, vì có rủi ro anti-cheat.

## 6. Việc còn để ngỏ (v2)
- `OneShotOcrInputSource` (hợp đồng đã ghi trong `core/input_source.rs`).
- `BackendProxyProvider` thật (quota, rate-limit, cache dùng chung).
- Ký số Authenticode cho installer; hỗ trợ proxy hệ thống nếu người dùng cần.

### Tách kiến trúc bộ gõ (2026-12-20)
- **Kiểm chéo và quyết định:**
  - Kiến trúc chốt sau kiểm chéo với Gemini: `docs/IME_ARCHITECTURE.md` mục 7.
  - Bỏ bộ gõ TSF khỏi lộ trình.
  - Hook tách thành tiến trình phụ native: nếu nó chết, Windows tự gỡ hook.
  - Thứ tự làm: gắn vào app sớm, hồ sơ theo game trước tầng AI.
- **Crate mới `crates/ime-core`:**
  - Không Win32, không async, không mạng.
  - Phụ thuộc: chỉ `serde` và `serde_json`, cùng phiên bản app đang dùng.
  - Từ điển nhúng bằng `include_str!` và được parse một lần.
  - Có test kiểm tra mọi khoá gõ được bằng Telex.
- **Bản thử `poc/win-input`:**
  - Dùng `ime-core` qua path dependency.
  - Thêm feature `windows`: `Win32_UI_HiDpi`, `Win32_UI_Shell`, `Win32_System_Diagnostics_Debug`.
- **Bất biến chống kẹt phím:** được chứng minh bằng phép thử ngẫu nhiên trong `keylogic.rs`.
  - Phép thử này bắt được một lỗi thật (Ctrl lúc đang giữ chữ), đã sửa.
- **Script e2e:** `tools/e2e/run.ps1`. Chỉ dùng thư mục tạm `%TEMP%`, không có đường dẫn cá nhân.

### Gắn bộ gõ vào app (bước 2, 2026-12-20)

**Dịch nhanh trong thanh gõ** (`core/fast_tier.rs`, setting `fast_translate`, bật sẵn):
- Chỉ Việt → Anh, vì đó là từ điển duy nhất hiện có.
- Mỗi lần gõ, thanh gọi lệnh `quick_input_fast`. Lệnh này chạy offline, không lưu gì, không ghi log.
- Khi gửi, backend tự dịch lại từ văn bản đã làm sạch. Giao diện không gửi câu dịch lên, nên không thể giả mạo kết quả.
- Gửi offline thì bỏ bước dịch ngược, vì người dùng vừa đọc chính câu đó.
- Tin dán vào (có thể là tin của người khác) không có dịch nhanh.

**Gõ thẳng vào game** (setting `direct_typing`, tắt sẵn):
- Phải bấm thêm nút xác nhận sau khi đọc cảnh báo anti-cheat mới bật được.
- Tiến trình phụ là chính file exe của app chạy với `--direct-typing --parent <pid>`.
  - Nó không khởi tạo Tauri, nên không đụng cơ chế chỉ chạy một bản (single-instance).
  - Chạy với `CREATE_NO_WINDOW`, không mở cửa sổ console.
- Mã thoát → mã lỗi → toast giải thích: 0 = người dùng tắt bằng Ctrl+Shift+Q; 2 = đang có bản khác chạy; 4 = Ctrl+Shift+G đã bị app khác dùng; còn lại = dừng bất ngờ.
- Sau khi tiến trình phụ dừng, người dùng tắt rồi bật lại công tắc để khởi động lại. Không tự thử lại, để không hiện toast liên tục.
- CLAUDE.md quy tắc 7 đã sửa cho phù hợp. Tiến trình app chính không bao giờ cài hook.

**Thư viện:** mã chặn phím chuyển sang `crates/win-input`. `poc/win-input` chỉ còn là chương trình chạy riêng để thử. Không thêm gói bên ngoài nào: chỉ có hai crate nội bộ.

**Thử trên bản đã cài (NSIS, cài lặng):**

| Ca thử | Kết quả |
|---|---|
| Thanh gõ: gõ "di rung di" | hiện "go jungle", Enter chép offline, focus trả về cửa sổ trước |
| Thanh gõ: có từ lạ | hiện cảnh báo và dùng AI |
| Shift+Enter | dùng AI |
| Tiến trình phụ khi gõ trong Edge | dịch 7/7, các ca lỗi đã sửa 10/10, `held=` rỗng |
| Ctrl+Shift+Q | toast báo lý do |
| Tắt app bằng lệnh kill | tiến trình phụ tự thoát sau 0,23 giây |

Cài đặt của người dùng được sao lưu trước khi thử và trả lại sau, khớp hash cả 3 file.

### Mẫu câu và từ điển nền (bước 3, 2026-12-20)

- **Định dạng từ điển:** mỗi mục là `[khoá, tiếng Anh]` hoặc `[khoá, tiếng Anh, nhãn]`.
  - Mục không có nhãn thì giữ nguyên như cũ, nên dữ liệu cũ vẫn chạy được.
  - Nhãn sai thì test đọc từ điển báo lỗi ngay khi build.
- **Hai loại tính từ:**
  - `a`: tính từ đứng trước danh từ trong tiếng Anh, nên đảo chỗ ("máu thấp" → "low HP").
  - `st`: từ chỉ trạng thái, giữ nguyên chỗ ("địch yếu" vẫn là "enemy weak", không thành "weak enemy").
  - Đặt "yếu"/"mạnh" vào nhóm `a`, còn "an toàn", "sẵn sàng" vào nhóm `st`.
- **"Đi" ở cuối câu:**
  - Là trợ từ, nên bị bỏ, khi đứng sau một cụm động từ ("lấy đồ đi" → "take items").
  - Là động từ khi đứng sau chủ ngữ, "không", "chưa", "đang", "đừng" hay "sẽ" ("tôi không đi" → "I don't go"). Trước đây câu này ra "I?".
- **Test chặn từ trùng:** một test liệt kê mọi từ tiếng Anh có thể đọc thành tiếng Việt.
  - Thêm "thế" vào nhóm trợ từ đã làm chữ "the" bị xoá khỏi câu tiếng Anh. Test bắt được nên "thế" đã bị bỏ.
  - "it" (đọc thành "ít") được chấp nhận: câu tiếng Anh vẫn giữ nguyên "it", vì từng câu tự bỏ phiếu xem đang viết tiếng gì.
- **Thử nhanh:** `cargo run --example try -- "câu telex"` (trong `crates/ime-core`) in ra câu nguồn, câu dịch và các từ chưa biết.
- **Thử thật:** trên bản cài, gõ vào chat skribbl.io qua tiến trình phụ, cả 8 câu mẫu ra đúng.

### Hồ sơ theo game (bước 4, 2026-12-20)

- **Dữ liệu:** `games.vi-en.json` dùng cùng định dạng mục và nhãn với từ điển chung. Test kiểm tra:
  - mỗi game có id riêng, không trùng;
  - mỗi game có ít nhất một cách nhận diện (tên file chạy hoặc tiêu đề);
  - tên dùng để so khớp đều viết thường;
  - mọi khoá gõ được bằng Telex.
- **Thứ tự tra:** từ của game trước, từ điển chung sau, ở cùng một độ dài cụm. Cụm dài vẫn thắng: "đi rừng" chung vẫn thắng "rừng" của game.
- **Crate mới `crates/window-identity`:**
  - Không thêm gói bên ngoài. Chỉ thêm feature `Win32_System_Diagnostics_ToolHelp` cho crate `windows` có sẵn.
  - Lý do là một crate riêng: CLAUDE.md quy tắc 7 nói code `win-input` chỉ chạy trong tiến trình phụ, mà app chính cũng cần nhận diện game.
- **Không mở handle vào game:** dùng `CreateToolhelp32Snapshot` thay cho `OpenProcess` + `QueryFullProcessImageNameW`. Tiêu đề lấy bằng `GetWindowTextW`: với cửa sổ của tiến trình khác, hàm này đọc tiêu đề Windows đã lưu sẵn, không gửi thông điệp vào game.
- **Log của tiến trình phụ** chỉ ghi id hồ sơ (`game profile: pubg`), không ghi tiêu đề cửa sổ.
- **Thử thật:** trên bản cài, trong skribbl.io, hồ sơ được nhận qua tiêu đề và gõ ra "guess", "hint", "nice drawing". Ngoài hồ sơ vẫn ra "help me" như cũ.
  - Lần chạy đầu ngay sau khi cài, script thử dừng sớm mà không in gì. Chạy lại thì qua. Mình chưa tìm ra nguyên nhân.
  - Chưa thử trong các game có anti-cheat cấp nhân.

## Step 5: AI tier (2026-12-20)
- **When:** only when the fast tier has unknown words, 400 ms after the last key (design D4). Sentences the word list fully covers never call the API.
- **Revisions:** every request carries the session revision; an answer for an older revision is dropped (`Session::refine_done`). Enter sends the sentence shown and never waits.
- **Bar:** `quick_input_refine` → `outbound::refine` → `cached_translate`. Same filters (`prepare_outbound`), RAM cache, failover and 5 s timeout as Enter, so Enter on the same text is a cache hit.
- **Helper link (rule 7 amended):** the helper still has no key and no network.
  - The app picks a pipe name (`\\.\pipe\ZeroConflictTranslator-<pid>-<random>`) and passes it with `--pipe`.
  - The helper creates the pipe: one instance, `FILE_FLAG_FIRST_PIPE_INSTANCE`, `PIPE_REJECT_REMOTE_CLIENTS`. It accepts only the parent pid (`GetNamedPipeClientProcessId`).
  - The app connects and accepts only its child's pid (`GetNamedPipeServerProcessId`).
  - JSON lines (`ime_core::wire`), capped at 4 KiB. The pipe runs on its own thread; answers reach the message loop by `PostMessage` (`WM_REFINED`, boxed reply).
  - Only the newest pending question is sent. If the link breaks, the preview says "không kết nối được với app".
- **Errors:** `i18n::error_text` turns an error code into the same words the UI shows, for the helper preview.
- **Setting:** `ai_refine` (default **off** since the architecture audit: a v2 feature that spends API calls while typing). Off: the bar shows only the fast line, and the helper is told nothing (`refine_off` → empty reply).
- **No new dependencies.** windows crate features added: `Win32_System_Pipes`, `Win32_System_IO` (win-input), `Win32_System_Pipes` (app).

## VNI cho gõ thẳng (2026-12-20)

- `ime_core::telex::Method { Telex, Vni }`. VNI là bộ chuyển riêng (`convert_vni`), không đổi sang phím Telex rồi chạy lại, vì `w` của Telex chọn nguyên âm khác VNI (`cu7a` phải ra "cưa"). Dùng chung phần đặt dấu thanh (`render`, `tone_position`).
- Số chỉ là dấu khi trong từ đã có nguyên âm (`9` cho đ thì luôn được): "15", "lv3" giữ nguyên số. Gõ cùng số hai lần thì bỏ dấu, giống Unikey.
- Ô gõ vẫn giữ phím đã gõ (ví dụ `to6i`). Vì vậy từ lạ không dịch được vẫn hiện đúng như người dùng gõ, và Backspace xoá một chữ đã hiện qua `to_vni` + `delete_last_letter_with`.
- Cài đặt `typing_method` (mặc định `telex`; file cấu hình cũ chưa có trường này cũng đọc ra Telex, có test). App truyền `--vni` cho helper; đổi kiểu gõ thì khởi động lại helper.
- Chạy thật trên trang chat mẫu: `to6i kho6ng hie63u` hiện "tôi không hiểu", ra "I don't understand", Enter gõ câu vào ô. Đổi Telex ↔ VNI trong Cài đặt thì helper khởi động lại đúng cờ.
## Giao diện 5 ngôn ngữ và cách gõ theo ngôn ngữ (2026-12-20)
- `UiLang` có 5 mã giống `Lang` (`vi`, `en`, `zh-CN`, `zh-TW`, `ko`); file cài đặt cũ ("vi"/"en") đọc như trước. Bộ chữ `src/i18n/{zh-CN,zh-TW,ko}.json`; test kiểm tra 5 bộ cùng khóa và cùng `{placeholder}`. Bản dịch do AI viết, cần người bản ngữ đọc lại.
- Lần đầu chạy (chưa có settings.json): giao diện và "ngôn ngữ của bạn" theo `GetUserDefaultUILanguage` (Win32_Globalization, chỉ đọc). Không lưu cho tới khi người dùng đổi một mục. Windows tiếng Anh do người Việt dùng sẽ đoán sai, nên bộ chọn ngôn ngữ là thẻ đầu tiên của trang Hướng dẫn.
- Mỗi ngôn ngữ khai báo cách gõ (`Lang::input`, bản TS `LANG_INPUT`): tiếng Việt do app tự đổi phím (Telex/VNI), tiếng Anh gõ thường, tiếng Trung/Hàn qua bộ gõ Windows. Gõ thẳng đọc phím bằng hook mức thấp, nằm dưới bộ gõ Windows, nên chỉ chạy khi "ngôn ngữ của bạn" là tiếng Việt (`Settings::direct_typing_active`); ngôn ngữ khác thấy lời giải thích và được chỉ sang thanh Ctrl+Alt+T (đã có chống gửi sớm khi đang ghép chữ IME).
- Nút Đang chạy/Tạm dừng có biểu tượng ▶/⏸ và chú thích. Tạm dừng chỉ dừng dịch chữ copy; thanh dịch nhanh vẫn mở khi bấm phím (hành động chủ động), ghi rõ trong Hướng dẫn.
- README có thanh ngôn ngữ và bản vi/zh-CN/zh-TW/ko; hướng dẫn chi tiết tiếng Việt cũ chuyển sang `docs/HUONG_DAN.md`.

## Ô dịch khi copy nhanh, đọc câu dài (2026-12-20)
- Lỗi cũ: mỗi lần copy mới hủy yêu cầu dịch đang chờ. Copy nhanh hơn thời gian API trả lời (~0,8–1,9 s) thì yêu cầu nào cũng bị hủy trước khi xong: 8 câu chỉ hiện 4, màn hình đứng ở câu cũ.
- Sửa: không hủy vì có bản mới; mỗi lần copy có số thứ tự (`core::toast_track::InboundGate`), kết quả về sau chỉ hiện nếu chưa có bản mới hơn trên màn hình. Tối đa 3 yêu cầu chạy cùng lúc (`MAX_INFLIGHT`), cái cũ nhất bị hủy nếu vượt, để giữ hạn mức. Bản mới hiện ra là các bản cũ biến mất ngay (140 ms), trừ ô đã ghim.
- Copy hai lần là thấy phản hồi ngay: ô "Đang dịch…" hoặc ba chấm trên ô đang hiện.
- Cài đặt `toast_motion`: `anchored` (mặc định, đứng yên; đưa chuột vào thì dừng đếm giờ, hiện hết chữ, lăn chuột để cuộn; rời ra thì còn ít nhất 1,5 s) hoặc `follow` (bám theo chuột, lật phía ở mép màn hình).
- Phím ghim `hotkey_pin_toast` (mặc định Ctrl+Alt+Space, đăng ký bằng RegisterHotKey như các phím khác): giữ ô đứng yên, không đếm giờ, không bám chuột; bấm lại để thả.
- Ngoại lệ có ghi trong CLAUDE.md: chỉ khi con trỏ nằm trên ô thì bỏ `WS_EX_TRANSPARENT` để nhận cuộn chuột; NOACTIVATE luôn giữ. Đo thật: ex-style 0x80801B8 → 0x8080198 khi trỏ vào, trở lại 0x80801B8 khi rời; cửa sổ đang dùng không đổi.
- Cuộn chuột vào cửa sổ không có focus cần tùy chọn Windows "Scroll inactive windows when I hover over them" (mặc định bật trên Windows 10/11).
## Dịch vùng màn hình (2026-12-20)
- Dành cho game không copy được chat. `Ctrl+Alt+R` (`hotkey_region`): chụp MỘT lần đúng khung đã lưu (`settings.region`, px vật lý), OCR bằng `Windows.Media.Ocr` có sẵn trong Windows (offline, không tải thêm gói nào ngoài gói ngôn ngữ của Windows), rồi đi đúng đường dịch như khi copy (bộ lọc, cache, kết nối). Lần đầu chưa có khung thì mở màn hình chọn vùng. `Ctrl+Alt+Shift+R` (`hotkey_region_pick`) và nút trong Cài đặt → Màn hình: chọn lại vùng.
- Chụp bằng GDI `StretchBlt` trên DC màn hình (như công cụ chụp ảnh), phóng 2x nếu còn nhỏ hơn `OcrEngine::MaxImageDimension` để chữ chat nhỏ đọc tốt hơn. Ô dịch của app được loại khỏi ảnh (`SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`) trong lúc chụp. Pixel chỉ nằm trong RAM và được ghi 0 khi bỏ (`Drop` của `Pixels`).
- Chọn ngôn ngữ OCR: thử mọi ngôn ngữ OCR có cài mà người dùng đọc (trừ tiếng của mình, trừ khi chỉ có nó), giữ bản đọc có điểm cao nhất (`ocr_score`: chữ đúng hệ chữ của ngôn ngữ đó tính 2, chữ Latin tính 1). Dòng tiếng Trung/Nhật OCR hay chèn khoảng trắng giữa các chữ: `clean_ocr_line` bỏ đi.
- Chỉ lấy các dòng mới nhất ở cuối khung vừa với giới hạn ký tự (`tail_within`). Không bỏ tiền tố "[Guild] Tên:" với vùng màn hình, vì một khung có nhiều người nói.
- Bấm phím là người dùng chủ động hỏi, nên luôn báo kết quả: không thấy chữ, đã là tiếng của bạn, Windows thiếu gói nhận dạng (kèm cách cài), không chụp được (gợi ý Borderless). Không có kiểm tra tạm dừng / chống lặp clipboard / copy hai lần cho nguồn này.
- Máy test chỉ có OCR en-US. Đọc tiếng Trung/Hàn cần người dùng thêm ngôn ngữ đó trong Windows (Cài đặt → Time & language → Language & region); thẻ Cài đặt liệt kê ngôn ngữ còn thiếu.
- Chạy thật: cảnh game giả hiện toàn màn hình, bấm Ctrl+Alt+R bằng phím ảo, 5 dòng chat tiếng Anh được đọc đúng và dịch sang tiếng Việt trong ô dịch; cửa sổ đang dùng không đổi. Lưu ý thấy được khi test: nếu khung đã lưu bị cửa sổ khác che, app đọc chữ của cửa sổ đó (đúng như một ảnh chụp màn hình). Khi đó chữ vẫn qua bộ lọc nhạy cảm trước khi gửi đi dịch.

## Gõ thẳng: không gửi câu ghép từng từ (2026-12-20, bước 1)
- Lỗi: Enter gửi câu dịch nhanh dù đó chỉ là các từ đặt cạnh nhau ("tôi muốn đi rừng" → "I want go jungle", "ko dc" → "no ok"), kể cả khi có từ chưa biết (test cũ `unknown_text_is_sent_as_typed` khẳng định hành vi này).
- `Translation::complete` (ime-core `translate.rs`). Mỗi vế câu (ngắt bởi dấu câu) phải là một trong: (1) đúng một cụm của từ điển hoặc của game, số và từ giữ nguyên bên cạnh; (2) mọi từ đều được một quy tắc ngữ pháp giải thích (`grammar::apply` giờ trả về từ nào được quy tắc nào phủ); (3) toàn từ tiếng Anh hoặc số. Có từ lạ là không trọn vẹn. Không chứng minh được thì là `○`.
- Hai mẫu mới chỉ để đánh dấu, không đổi câu dịch: động từ + danh từ ("đi rừng", "lấy đồ") và chủ ngữ + động từ ("mn đi").
- Phiên gõ có `Status { Ai, Local, None }` (✦ ● ○). Enter ở `○` không gửi, phiên vẫn mở, khung xem trước ghi "Enter chưa gửi". AI được hỏi khi câu là `○` (trước đây chỉ khi có từ lạ). Chờ ngừng gõ 700 ms (trước 400 ms). `Key::EnterOriginal` (gửi nguyên văn tiếng Việt) đã có trong lõi; phím Shift+Enter nối vào hook ở bước 2.
- Văn bản gõ và câu AI được ghi 0 (`zeroize`, cùng phiên bản app đang dùng) khi Enter đóng băng câu và khi phiên kết thúc.
- Lỗi thứ hai, tìm ra khi chạy thật: hook tự ngừng bắt phím ngay lúc nhấn Enter, trước khi phiên quyết định gửi hay không. Enter bị từ chối thì các phím sau lọt thẳng vào trang ("gom laij mid nhanh leen" hiện thô trong ô). Sửa: hook chỉ ngừng khi app thực sự gửi (`hook::stop_capturing` trong `begin_commit`). Test ngẫu nhiên 20 000 chuỗi phím chống kẹt phím giờ có thêm lúc gửi ngẫu nhiên.
- Thanh gõ nhanh v1 (`fast_tier.rs`) không đổi hành vi: chỉ thêm trường mới.
- Chạy thật trên Edge (`tools/e2e/run.ps1`): 21/21 ở cả 3 cách xuất chữ (câu `○` không gửi gì), 11/11 ca "fixes" gồm Enter bị từ chối; số lần nhấn và nhả Enter của trang bằng nhau, không phím nào kẹt, Enter bị từ chối không tới trang.
- Lưu ý: "Hỏi AI khi có từ lạ" đang tắt sẵn. Khi tắt, câu `○` chỉ gửi được bằng Shift+Enter (bước 2) hoặc viết lại cho gọn.

## Gõ thẳng: Shift+Enter gửi nguyên văn tiếng Việt (2026-12-20, bước 2)
- Hook đọc Shift (`Mods::shift`); Enter khi Shift đang giữ thành `Key::EnterOriginal`, gửi đúng câu tiếng Việt đang hiện. Shift vẫn luôn đi qua tới game (bất biến 2 giữ nguyên, có test).
- Trước khi gửi, app đợi người dùng nhả Shift (tối đa 2 s). Nếu gửi khi Shift còn giữ, phím Enter app gửi sẽ thành Shift+Enter, nhiều ô chat hiểu là xuống dòng chứ không phải gửi. Quá 2 s vẫn giữ Shift thì không gửi gì (log `shift_held`), không gửi sai phím. Nhánh quá 2 s chưa thử thật.
- Thanh gõ nhanh v1 (Ctrl+Alt+T) không đổi: ở đó Shift+Enter vẫn là "dịch bằng AI".
- Trang thử `poc-edge.html` giờ ghi `<S>` khi nhận Enter kèm Shift, để bắt lỗi trên.
- Chạy thật trên Edge: 14/14 ca "fixes", gồm Shift+Enter, Shift nhả trễ 600 ms (trang nhận Enter thường) và Enter sau một lần bị từ chối; số lần nhấn và nhả Enter bằng nhau, không phím nào kẹt.

## Gõ thẳng: khung xem trước có nhãn ✦ ● ○ (2026-12-20, bước 3)
- `preview::Badge`: dấu màu trước câu lớn và màu thanh bên trái, theo token DESIGN.md: ✦ AI `#38BDF8`, ● dịch sẵn `#34D399`, ○ chưa trọn vẹn `#FBBF24`. Ở ○ câu lớn hiện màu phụ `#9CA3AF` để thấy rõ nó sẽ không được gửi.
- Dòng nhỏ bị cắt ở mép phải, nên điều Enter sẽ làm đứng đầu và in đậm cùng màu nhãn: "Dịch sẵn · Enter: gửi", "Chưa dịch trọn vẹn · Shift+Enter: gửi tiếng Việt", sau Enter bị từ chối là "Enter chưa gửi: câu chưa dịch trọn vẹn". Sau đó mới tới chữ tiếng Việt, tên game, Esc và cách xuất chữ.
- Hai lỗi chỉ thấy khi chụp khung thật:
  - `DrawTextW` với chuỗi rỗng (nhãn trống lúc chưa gõ) làm tiến trình phụ chết trong hàm vẽ (mã 0xC000041D) ngay khi bắt đầu phiên. `draw` giờ bỏ qua chuỗi rỗng.
  - Đo độ rộng bằng `DrawTextW(DT_CALCRECT)` trên khung rộng 0 cho số sai, hai đoạn chữ đè lên nhau. Đổi sang `GetTextExtentPoint32W`.
- Đã chụp 3 trạng thái ●, ○ và Enter bị từ chối (chụp đúng cửa sổ khung xem trước bằng PrintWindow theo pid). Trạng thái ✦ cần app chạy kèm để có AI: chưa chụp.
- Chạy lại 14/14 ca "fixes" trên Edge sau khi đổi khung, tiến trình phụ vẫn sống.
## Gõ thẳng: trả bàn phím khi tiến trình phụ treo (2026-12-20, bước 4)
- Hook và vòng lặp tin nhắn chạy chung một luồng. Nếu luồng đó treo trong lúc đang giữ phím, Windows chỉ bỏ qua hook sau thời gian chờ của nó, và bàn phím bị khựng. Có hai lớp chặn việc này.
- **Hàng đợi có giới hạn** (`hook::QUEUE_MAX` = 128). Đầy nghĩa là vòng lặp không theo kịp: hook thôi giữ phím mới (phím lại tới game), vòng lặp huỷ phiên khi chạy lại (`queue_full`). Phím đã giữ vẫn được nhả đúng, nên không kẹt phím.
- **Luồng canh** (`watchdog.rs`). Chỉ canh khi hook đang cài. Vòng lặp báo còn sống sau mỗi tin nhắn và theo nhịp 100 ms.
  - Im 300 ms: luồng canh gỡ hook ngay từ luồng của nó (Windows cho phép, có unit test) và gửi `WM_WATCHDOG` để vòng lặp huỷ phiên nếu chạy lại.
  - Vẫn im tới 800 ms: thoát tiến trình với mã 5. Windows gỡ mọi thứ của tiến trình chết. App hiện thông báo `direct_typing_watchdog` (5 thứ tiếng).
  - Không bao giờ tự gửi Enter, không gửi dở câu, không ghi gì ra đĩa.
- Thử thật trên Edge (`run.ps1 -Phase stall`): đóng băng riêng luồng chính của tiến trình phụ giữa phiên, có và không có phím đang giữ. Cả hai lần tự thoát mã 5 sau khoảng 0,8 giây. Chữ "ok " gõ sau đó vào đúng trang, chữ đã gõ trong phiên không bị gửi, không phím nào kẹt. Ca `kill` và 14/14 ca `fixes` vẫn đúng.
- Bài học khi thử: lần đầu tưởng bàn phím không trở lại sau khi treo, nhưng do bộ gõ Telex của máy giữ "ok" (không có dấu cách) và phím số trong ô soạn, nên chữ chưa vào ô nhập. Ca thử giờ luôn kết thúc bằng dấu cách. Kiểm tra lại cách đo trước khi sửa code.
## Gõ thẳng: nhận biết game chạy quyền admin (2026-12-20, bước 5)
- Vấn đề: game chạy "Run as administrator" có mức toàn vẹn cao hơn tiến trình phụ. Windows (UIPI) lặng lẽ bỏ phím mình gửi tới nó.
- Đo thật trên Windows 11 với Task Manager (tự chạy quyền admin, không hiện hộp UAC):
  - `SendInput` vẫn trả về đủ số phím, lỗi 0. Sau khi gửi không thể biết phím đã bị bỏ, nên phải kiểm tra trước.
  - `PostMessage(WM_NULL)` qua được, nên không dùng làm tín hiệu được.
  - `PostMessage` một tin nhắn đăng ký tên riêng (`ZeroConflict.UipiProbe`) bị từ chối với lỗi 5 (`ERROR_ACCESS_DENIED`). Với cửa sổ thường thì qua.
- Cách làm (`crates/win-input/src/elevation.rs`):
  - Lúc bấm Ctrl+Shift+G, gửi đúng một tin nhắn đó tới cửa sổ đang ở trước.
  - Bị từ chối thì không cài hook, không giữ phím nào, khung xem trước báo "Cửa sổ này chạy quyền quản trị (admin)" trong 5 giây, kèm cách khác: chạy game không cần admin, hoặc dịch bằng thanh nhập nhanh rồi tự dán.
  - Không mở tiến trình game (không handle, không đọc token).
  - Cửa sổ thường nhận tin nhắn này nhưng không biết tên nên chuyển cho `DefWindowProc`, và hàm này bỏ qua nó.
  - Mọi kết quả khác (cửa sổ đã đóng, lỗi lạ) coi như không bị chặn, nên phiên chạy như trước.
- Đây là hành vi mới với cửa sổ game (một tin nhắn vô hại cho mỗi lần bấm phím tắt). CLAUDE.md quy tắc 7 chưa nhắc tới: sẽ đưa vào bản sửa 7a ở bước 7, chờ duyệt.
- Kiểm tra:
  - Unit test: cửa sổ cùng mức thì không bị chặn; cửa sổ đã đóng thì không bị báo chặn.
  - `cargo run --example uipi_check -- <pid>`: Task Manager trả `true`, Notepad trả `false`.
  - Chạy lại trên Edge: 14/14 ca `fixes` và 21/21 ca `translate` vẫn đúng.
- Chưa kiểm được: bấm phím tắt thật trong cửa sổ admin. Windows cũng chặn phím giả lập tới cửa sổ admin, nên script không bấm được Ctrl+Shift+G ở đó; cần bấm bằng bàn phím thật.
## Gõ thẳng: kiểm tra đường clipboard và bảng tương thích (2026-12-20, bước 6)
- Bảng đầy đủ: `docs/DIRECT_TYPING_COMPATIBILITY.md`. Edge 15/15 và chat thật của skribbl.io 15/15 (EN, VI bằng Shift+Enter, KO, ZH, ZH ngoài BMP × 3 cách xuất). Cột game borderless chưa thử: cần tải game, chờ bạn cho phép.
- Kiểm tra clipboard a/b/c chạy với app đã cài đang nghe clipboard. Có ca đối chứng (copy thường thì app hiện ô dịch) để chứng minh app nghe thật.
  - App đang ở chế độ "copy hai lần" nên ca đối chứng phải copy hai lần.
  - Ca a0 copy hai lần nhưng có cờ của tiến trình phụ: app không dịch.
- **Lỗi tìm ra và đã sửa (ca b):**
  - Nếu chương trình khác ghi clipboard trong vài mili giây giữa lúc tiến trình phụ ghi câu và lúc game đọc, ô chat có thể nhận thứ khác (ví dụ mật khẩu vừa copy), mà tiến trình phụ vẫn nhấn Enter. Lần thử thật đã gửi một dòng trống.
  - Giờ `send_clipboard` kiểm tra số thứ tự clipboard ngay trước Enter. Đổi rồi thì không nhấn Enter (`clipboard_changed_before_enter`).
- **Báo lỗi gửi:** trước đây gửi thất bại thì im lặng. Giờ khung xem trước hiện "Chưa gửi xong" kèm lý do trong 4 giây, nhắc kiểm tra ô chat.
- Script thử bảo vệ clipboard của bạn: đọc trước, ghi lại sau (kèm cờ để không vào lịch sử). Nếu clipboard không phải chữ thì không ghi lại được: script báo trước.- **Game borderless: DDNet 20.2.1** (tải từ ddnet.org với sự cho phép của bạn, 60,9 MB, quét Windows Defender sạch; file exe không ký số, đây là bình thường với DDNet). Chạy máy chủ riêng chỉ nghe 127.0.0.1, chat thật 15/15 qua cả 3 cách xuất.
  - **Lỗi tìm ra và đã sửa:** chữ vào đúng ô chat nhưng Enter không gửi. Tiến trình phụ nhấn Enter (và Ctrl+V) với scan code 0, mà game SDL, raw input và DirectInput đọc scan code. Giờ `vk_input` điền scan code bằng `MapVirtualKeyW`. Chạy lại Edge: translate 21/21, fixes 14/14, matrix 15/15.
  - Lần chạy đầu với script sai tham số dòng lệnh làm máy chủ nghe trên mọi địa chỉ, nên hiện hộp hỏi tường lửa của Windows. Mình không bấm gì trong hộp đó. Sau đó đã chuyển cấu hình vào file, và máy chủ chỉ nghe 127.0.0.1.
## Gõ thẳng: hướng dẫn có ảnh trong README (2026-12-20, bước 7)
- README cả 5 thứ tiếng có thêm mục "Gõ tiếng Việt, gửi tiếng Anh (tuỳ chọn)" và một dòng trong bảng phím tắt. Mục này gồm các bước bật tính năng, ý nghĩa ba dấu `●` / `✦` / `○` và Shift+Enter, cách trả bàn phím (Esc, đổi cửa sổ, 30 giây, Pause), cách xuất 1/2/3, cảnh báo anti-cheat và giới hạn với cửa sổ admin.
- Ảnh trong `docs/assets/screenshots/direct-typing-*.png` chụp trong DDNet trên máy này: cửa sổ game và khung xem trước, mỗi cái chụp bằng `PrintWindow` theo process id rồi ghép lại, nên không lọt cửa sổ nào khác. Chat trong ảnh là của máy chủ DDNet riêng, người chơi `zc-test`.
- Chưa có ảnh dấu `✦`: bản thử (PoC) không nối với app nên không có tầng AI, và mình không bật gõ thẳng trong app bạn đang dùng để chụp. README mô tả `✦` bằng chữ trong bảng.
- Nhãn trên khung xem trước hiện chỉ có tiếng Việt; README các thứ tiếng khác ghi rõ điều này.
- CLAUDE.md (mục 7a và câu chữ OCR) chưa sửa: bản nháp đang chờ bạn duyệt.
## Kiểm chéo bằng AI và sửa lỗi (2026-12-20)
- **Phím gõ ngay sau Enter bị nuốt (đã sửa).** Hook giữ phím cho tới khi vòng lặp xử lý Enter, và hàng đợi bị xoá khi gửi. Giờ app báo cho hook biết Enter có gửi hay không (`set_enter_sends`, cập nhật mỗi lần vẽ khung xem trước). Enter gửi và Shift+Enter thôi giữ phím ngay tại phím đó. Nếu app đoán sai (câu đổi trong hàng đợi), nó gọi `resume` hoặc `stop`.
  - Phím đã tới game trong lúc đó được tính như phím giữ từ trước phiên: tự lặp bị giữ, nhả thì tới game. Bài thử ngẫu nhiên (20.000 chuỗi phím) tìm ra đúng lỗi kẹt phím này ở bản sửa đầu, và bản sửa thứ hai qua được.
- **Shift+Enter mà Shift giữ quá 2 giây (đã sửa).** Trước đây câu bị bỏ mà không báo gì, và hẹn giờ còn chạy. Giờ phiên kết thúc đúng cách và khung xem trước báo "Chưa gửi".
- **Script DDNet có thể làm kẹt Ctrl/Shift (đã sửa).** Phím bổ trợ giờ luôn được nhả trong `finally`.
- **Câu dài:** thêm câu mẫu `;max` (433 ký tự), một hàng câu tiếng Việt gõ 113 phím, và so SHA-256 trong `run.ps1 -Phase matrix`. Edge 24/24. DDNet cắt câu quá khoảng 255 byte (giới hạn của game).
## Kiểm chéo lần 2: Gemini và GPT (2026-12-20)
Cả hai chưa đọc được mã, chỉ nêu các kịch bản cần kiểm tra. Mình kiểm từng kịch bản trên mã thật:
- **Sửa: Enter đoán sai khi gõ nhanh.** Cờ "Enter sẽ gửi" chỉ đúng khi app đã xử lý hết các phím đang chờ. Nếu còn phím chờ, hook coi như Enter có thể không gửi và tiếp tục giữ phím. Trước đây, khi gõ nhanh một phím làm câu thành chưa trọn vẹn rồi Enter rồi W, phím W có thể lọt vào ô chat của game. Giờ trường hợp xấu nhất chỉ là mất một lần nhấn phím sau Enter.
- **Sửa: trả lại clipboard cũ.** Giờ số thứ tự được kiểm tra trong lúc app đang giữ clipboard, nên không thể đè lên bản copy người dùng vừa làm.
- **Sửa: phím Ctrl.** Nếu Windows chỉ nhận một phần chuỗi Ctrl+V, app vẫn gửi phím nhả Ctrl và V.
- **Sửa: xoá câu khỏi RAM.** Câu đang chờ gửi, nội dung khung xem trước, byte ghi vào clipboard và clipboard cũ của người dùng đều được xoá khỏi RAM (zeroize, cùng crate với ime-core). Các chuỗi tạm khi định dạng khung xem trước được giải phóng nhưng không xoá: đây là giới hạn đã biết.
- **Đã thử và bỏ: kiểm tra chủ sở hữu clipboard.** Lấy cửa sổ của tiến trình phụ làm chủ clipboard thì app khác phải chờ tiến trình phụ mỗi khi copy (`WM_DESTROYCLIPBOARD`), và bài thử bị mất bản copy của người dùng.
- **Rủi ro chấp nhận: đọc số thứ tự clipboard.** Số được đọc ngay sau khi ghi; Windows đổi số khi đóng clipboard nên không đọc sớm hơn được. Một lần ghi chen vào trong vài micro-giây đó sẽ không bị phát hiện.
- **Không phải lỗi, đã kiểm trên mã:**
  - Watchdog gỡ hook khi W đang bị giữ: game chỉ nhận thêm một phím nhả (bất biến 1).
  - Gỡ hook hai lần: `HOOK.swap(0)` là thao tác nguyên tử.
  - Ctrl+V gửi bằng một lần `SendInput`.
  - Cặp surrogate không bị chia đôi (`utf16_chunks`).
  - Hàng đợi hook được cấp phát sẵn 128 chỗ khi cài hook.
  - Khi đang gửi thì hook đã gỡ, nên watchdog không thoát giữa chừng.

## Khung chọn vùng: luôn có đường thoát (2026-12-21)

Người dùng bấm Ctrl+Alt+R thì không thấy gì, bấm thêm vài lần thì cả màn hình không bấm được, phải khởi động lại máy.

- **Nguyên nhân:** quyền `region` chưa được bật trong `tauri.conf.json`. Trang của khung chọn vùng không nghe được sự kiện, không gọi được lệnh nào. Cửa sổ vô hình phủ kín màn hình, giữ bàn phím, không có đường thoát.
- **Sửa:**
  - Bật quyền `region`. Thêm bài kiểm tra `every_capability_file_is_enabled`.
  - Trang hỏi `region_state` khi tải xong. Cửa sổ chỉ hiện sau `region_ready`.
  - Năm lớp thoát phía Rust: Esc toàn cục tạm thời (`RegisterHotKey`, chỉ khi khung đang hiện, không phải hook bàn phím), bấm lại phím tắt, hết 2 s chờ trang, 20 s không động chuột hoặc cửa sổ khác lên trước 1 s, mục trên menu khay.
- **Đường thử riêng cho bản debug:** biến môi trường `ZC_E2E_CONFIG_DIR` chỉ có tác dụng trong bản debug (`cfg(debug_assertions)`). Bản phát hành luôn dùng `%AppData%`. Bài thử build với `--config '{"identifier":"app.zeroconflict.translator.e2e"}'` để không đụng bản đã cài (khoá chạy một bản).
- **Bài thử:** `tools/e2e/region-picker.ps1` đạt 7/7. Kết quả chi tiết ở `docs/USER_TEST_ISSUES.md`.

## Gõ thẳng (Ctrl+Shift+G): AI dịch cả câu (2026-12-21)

Người dùng báo: Ctrl+Shift+G dịch từng chữ, không dịch cả câu. Nguyên nhân: tầng dịch nhanh ghép nghĩa từng từ trong từ điển rồi đánh dấu "●" (gửi được) khi mọi từ đều có trong từ điển. Thiết kế mới theo câu trả lời của GPT (docs/HOI_GPT_DICH_GO_THANG.md) và yêu cầu Vietnamese Chat Normalizer của người dùng:

- **AI là đường chính.** "●" chỉ còn cho câu là đúng một cụm có sẵn trong từ điển (ví dụ "gom lại" → "group up", "bạn ở đâu vậy"), để vẫn dùng được khi không có mạng. Câu có từ hai cụm trở lên luôn chờ AI. Câu ghép từng chữ không bao giờ được gửi (đúng CLAUDE.md 7a).
- **Enter chờ AI tối đa 3 s** (`session::ENTER_WAIT`). Lúc đầu đặt 1,5 s theo đề xuất của GPT; khi kiểm tra bản cài với kết nối OmniRoute của người dùng (trả lời mất khoảng 2,5 s), nhiều câu không được gửi, nên nâng lên 3 s, vì CLAUDE.md xếp ổn định trên tốc độ. nếu câu đang ở "○", Enter hỏi AI ngay và gửi câu "✦" của đúng phiên bản câu đó khi có. Sửa câu trong lúc chờ thì huỷ, không gửi câu cũ lẫn câu mới. Quá giờ, AI lỗi, hoặc không có kết nối thì không gửi gì và khung xem trước nói lý do. Shift+Enter vẫn gửi tiếng Việt như đã gõ. Hook vẫn giữ phím trong lúc chờ (cờ "Enter sẽ gửi" tắt khi trạng thái là ○).
- **Hỏi AI sau 350 ms ngừng gõ** (trước là 400 ms), và mở sẵn kết nối HTTPS tới nhà cung cấp khi phiên bắt đầu (một yêu cầu `rev = 0` rỗng qua pipe; app chỉ gửi HEAD không khoá, không chữ). Lần đo đầu tiên với Gemini thật: câu đầu tiên sau khi bắt đầu mất hơn 1,5 s vì phải bắt tay TLS.
- **Gõ thẳng luôn dùng AI** khi có kết nối. Mục "Hỏi AI…" trong Cài đặt giờ chỉ áp dụng cho thanh dịch nhanh (Ctrl+Alt+T), vì ở đó mỗi lần ngừng gõ tốn một lượt gọi. Không đổi mặc định và không sửa file cài đặt của người dùng.
- **Chuẩn hoá chữ viết tắt** (`ime-core/src/normalize.rs`) trước khi gửi AI: ko/kh/hok/hong, dc/đc, mn/mng, mk/mik, j, rùi, nx, cx, ib luôn được viết đủ; k, bn, gj, r, nt chỉ khi ngữ cảnh chắc chắn (k sau số là nghìn, bn trước "người/cái" là bao nhiêu, gj đứng đầu là "good job", r sau tên kỹ năng là chiêu R, nt chỉ khi sau là "cho/với"). Không thêm dấu, không sửa chính tả, không đụng từ có chữ số. Chữ người dùng thấy trên khung xem trước và khi Shift+Enter vẫn là chữ họ gõ.
- **Prompt:** khi nguồn là tiếng Việt, thêm 4 quy tắc (dịch cả câu như chat tự nhiên, không dịch từng chữ; giữ nghĩa, phủ định, dạng câu hỏi, chủ ngữ bị lược; đọc chữ không dấu và viết tắt theo cả câu; giữ từ tiếng Anh và thuật ngữ game). Có hồ sơ game thì gửi kèm tối đa 12 thuật ngữ khớp trong câu, lấy từ hồ sơ có sẵn trong app (không lấy từ tiến trình phụ), đã làm sạch như tên game và ghi rõ "dữ liệu, không phải lệnh".
- **Cache** có thêm ngữ cảnh game trong khoá, để cùng một câu ở hai game khác nhau không dùng lẫn bản dịch.
- **Không làm:** không dùng tên model GPT gợi ý (không kiểm chứng được; người dùng tự chọn model). Không giới hạn số lượt gọi mỗi phút: hàng đợi chỉ giữ câu mới nhất và mỗi kết nối đã có hạn mức theo ngày.
- **Kiểm tra:** 30 câu mẫu (`tests/data/chat_vi_en.json`, kèm bản dịch chuẩn) trong `tests/chat_reference.rs`; `tools/e2e/direct-typing-ai.ps1` 7/7 trên app thật với Mock; Gemini thật trên bản đã cài: xem docs/TESTING.md.

## Pha T: đối chiếu báo cáo vấn đề mở (2026-12-21)

Mỗi mục trong `docs/BAO_CAO_GUI_GPT_2026-12-21.md` được xếp vào một trong ba nhóm: đã sửa, hoãn có lý do, hoặc không còn phù hợp. Mỗi mục kèm bằng chứng, xem `docs/PHA_T_DANH_GIA.md`. Pha T có thêm hai bản sửa:

- **Mỗi lần copy bị dịch hai lần.** Một số chương trình ghi clipboard hai lượt cho mỗi lần copy (OleSetClipboard rồi OleFlushClipboard). Trong lúc app chờ clipboard hết bận để đọc, lượt ghi thứ hai đã nằm trong hàng đợi. Nó được xử lý trễ, nên trông như một lần copy mới.
  - Hậu quả: ở chế độ copy một lần, mỗi lần copy tốn hai lượt gọi API. Ở chế độ copy hai lần, một lần Ctrl+C có thể bị coi là copy hai lần.
  - Cách sửa: sau khi đọc được chữ, bộ nghe ghi nhận số thứ tự clipboard hiện tại. Nếu đọc thất bại thì không ghi nhận, để notification sau vẫn được xử lý. Chế độ copy một lần cũng gộp các lượt ghi cách nhau dưới 40 ms.
  - Đo bằng `soak.ps1`: 30 lần copy, trước khi sửa 60 lượt gọi, sau khi sửa 30.
- **Enter chờ AI tối đa 3 s** (trước là 1,5 s), xem mục gõ thẳng ở trên.

- **OCR chọn nhầm ngôn ngữ khi có nhiều gói:** gói tiếng Trung đọc chữ Hàn thành chuỗi nét rời (丿 卜 丨 匚), và chuỗi này từng có điểm cao hơn bản đọc đúng của gói tiếng Hàn. `core/region.rs::ocr_score` nay không tính điểm cho các nét rời. Đã thử thêm cách trừ điểm và cách tăng trọng số cho chữ riêng của ngôn ngữ; trên bộ câu thứ hai không cách nào tốt hơn, nên chọn cách đơn giản nhất.

## Thêm 10 ngôn ngữ (2026-12-22)

Người dùng yêu cầu "thêm 10 ngôn ngữ phổ biến" và "sửa luôn khỏi đợi GPT".

- **Danh sách:** Nhật, Thái, Indonesia, Nga, Tây Ban Nha, Bồ Đào Nha (Brazil), Pháp, Đức, Thổ Nhĩ Kỳ, Ý. Chọn theo cộng đồng chat và game đông người. Chưa thêm tiếng Ả Rập: chữ viết từ phải sang trái cần sửa bố cục popup và bộ lọc ký tự BiDi.
- **Tắt sẵn:** `Lang::DEFAULT_ENABLED` vẫn là 5 ngôn ngữ cũ, để Tab trong thanh nhập nhanh không phải bấm qua 14 ngôn ngữ. File cài đặt cũ giữ nguyên lựa chọn. Chiều đọc (copy) thì dịch được cả 15 ngôn ngữ mà không cần bật.
- **Giao diện:** lúc đầu vẫn 5 thứ tiếng; cùng ngày đã thêm đủ 15 (xem mục dưới).
- **Nhận diện chữ Latin** (`core/latin.rs`): danh sách từ ngắn thường gặp cộng chữ cái riêng. Không thêm thư viện (đã xem `whatlang` và `lingua`), vì chỉ cần trả lời "có phải tiếng của người dùng không", nhãn ngôn ngữ, và trả lời bằng tiếng nào. Bản dịch luôn để dịch vụ tự nhận ngôn ngữ nguồn.
- **Lỗi cũ lộ ra và đã sửa:** dấu dùng chung (à é ô ã) từng đủ để coi là tiếng Việt, nên câu tiếng Pháp, Bồ, Tây Ban Nha bị bỏ qua, không dịch.
- **OCR:** `pick_reading` chọn hệ chữ theo điểm như cũ, rồi chọn gói đúng ngôn ngữ trong hệ chữ đó (phồn thể hay giản thể theo chữ riêng, Nhật theo kana, Latin theo từ). Gói của 10 ngôn ngữ mới chỉ được dùng khi người dùng bật ngôn ngữ đó, nên mỗi lần chụp không chậm đi vì những gói không cần.
- **Clipboard:** số thứ tự được lấy khi clipboard còn mở (`read_text_seq`).
- **Mã DeepL** lấy từ `openapi.yaml` chính thức của DeepL (đọc 2026-12-22): đích tiếng Bồ là `PT-BR`, nguồn là `PT`.
- **Dependency:** không thêm gói nào.

## Giao diện 15 ngôn ngữ (2026-12-22)

Người dùng hỏi "còn ngôn ngữ hiển thị thì sao, sao ko thêm vô?", rồi "thêm 10 ngôn ngữ".

- **Một bộ từ điển** `src/i18n/*.json` cho cả giao diện và Rust (khay, lỗi). `UiLang` có 15 giá trị; máy Windows tiếng Nhật, Pháp… mở lần đầu sẽ thấy giao diện tiếng đó.
- **Bản dịch do máy viết** từ `en.json`, chưa có người bản ngữ đọc lại. Tên phím giữ `Ctrl`, `Shift`, `Alt` như nhãn trong app (kể cả tiếng Đức). Tên tính năng của Windows (Ngôn ngữ và vùng, OCR) dịch theo nghĩa, có thể khác đôi chút với chữ trên Windows tiếng đó.
- **Nạp khi cần:** 5 từ điển đầu nằm sẵn trong mọi cửa sổ. 10 từ điển sau là file riêng (`import.meta.glob`), chỉ cửa sổ nào dùng mới nạp; trong lúc nạp (vài ms) chữ hiện tiếng Anh. Nhờ vậy gói JS chung chỉ tăng ~2,8 KB thay vì ~320 KB, popup mở nhanh như cũ. Hook `useT` thay cho `makeT` ở 4 cửa sổ; ở bộ chọn vùng, hook được gọi trước lệnh `return` sớm.
- **Test mới:** `dictionaries_are_translated` (Rust) báo lỗi nếu một từ điển còn trên 6% chuỗi giống hệt tiếng Anh (bắt bản chép chưa dịch); vitest nạp đủ 15 từ điển rồi kiểm tên ngôn ngữ và gợi ý gõ, và kiểm việc nạp khi cần.
- **Kiểm tra trên app thật:** bản debug mở Cài đặt bằng tiếng Nhật, Thái, Nga, Đức; chữ hiện đủ, phông Nhật/Thái không vỡ.
- **Dependency:** không thêm gói nào.

## Dịch nhanh khi gõ thẳng: dịch máy ◆, AI ít suy nghĩ, báo tốc độ (2026-12-23)

Người dùng: Ctrl+Shift+G chờ AI 3–4 giây với câu ngắn; muốn dòng dịch hiện theo từng chữ như Google Dịch. Đo thật: 2,8 giây một câu ngắn qua cổng OmniRoute (combo của người dùng). Quyết định:

- **AI ít suy nghĩ.** Kết nối OpenAI-compatible gửi `reasoning_effort: "low"`; Gemini 3 Flash dùng `thinkingLevel: "minimal"`, Gemini 2.5 Flash `thinkingBudget: 0` (Pro không tắt được nên để nguyên). Máy chủ không hiểu trường này mà trả 400/422 thì gửi lại một lần không kèm, và kết nối đó không gửi kèm nữa cho tới khi app khởi động lại (cờ trong RAM). Không thêm `max_tokens`: với model suy nghĩ, nó tính cả token suy nghĩ và có thể cắt cụt câu trả lời.
- **Không dùng streaming.** Một câu chat chỉ 5–20 token: thời gian sinh chữ chưa tới 0,1 giây, cái chậm là chờ token đầu. Streaming tốn công sức (phải lọc từng mảnh) mà gần như không nhanh hơn.
- **Dịch máy ◆ (DeepL / Google Cloud).** Kết nối loại `deepl`, `google_cloud` là "máy"; `Tier::Machine` chỉ dùng chúng, `Tier::Ai` (câu ✦ của gõ thẳng) chỉ dùng kết nối AI. Thanh dịch nhanh và đọc tin vẫn dùng mọi kết nối theo thứ tự như cũ (`Tier::Any`). Bộ nhớ đệm tách khóa `~mt|` để bản dịch máy không lẫn với câu AI. Câu gửi đi đã được viết đầy đủ các chữ tắt (`normalize`), như câu gửi AI. DeepL nhận tên game qua `context`.
- **Quy tắc 7a sửa đổi.** Enter gửi ◆ như ✦ (người dùng duyệt phương án C). Ở ○, Enter chờ tối đa 3 giây, gửi bản nào tới trước cho đúng câu đó. Câu AI tới sau thay ◆; ◆ tới sau không đè câu AI.
- **Dòng lớn ở ○ hiện nghĩa từng từ** (làm mờ, không bao giờ gửi), dòng nhỏ giữ tiếng Việt. Trước đây (21/12) dòng lớn hiện lại tiếng Việt; người dùng muốn thấy chữ đã dịch.
- **Hai đường ống một chiều.** Trên một handle đồng bộ, Windows xếp hàng mọi thao tác đọc/ghi, nên một lần đọc đang chờ câu AI sẽ chặn yêu cầu dịch máy mới. Giờ yêu cầu đi một ống (`--pipe <tên>`), trả lời về ống thứ hai (`<tên>-replies`). Cả hai cùng `FILE_FLAG_FIRST_PIPE_INSTANCE`, từ chối máy khác, kiểm tra số tiến trình hai phía. App trả lời mỗi yêu cầu trên một tác vụ riêng; yêu cầu đã cũ (người dùng gõ tiếp) thì bỏ, không gọi mạng. Bộ gõ thẳng chỉ gửi yêu cầu mới nhất của mỗi loại, riêng yêu cầu làm nóng luôn được gửi.
- **Khả năng của app** (có AI, có dịch máy, "AI liên tục") đi kèm câu trả lời làm nóng ở đầu mỗi phiên, nên đổi cài đặt có tác dụng từ câu gõ kế tiếp. Làm nóng thêm kết nối DeepL (cả hai máy chủ Free và Pro, vì không biết key loại nào) hoặc Google Cloud.
- **Thời điểm hỏi.** Dịch máy: ngay khi gõ dấu cách, và sau 150 ms ngừng gõ. AI: 350 ms ngừng gõ như cũ; bật "Dịch AI liên tục" (tắt sẵn vì tốn lượt) thì 200 ms và mỗi dấu cách.
- **Báo tốc độ.** Nút Kiểm tra kết nối hiện số giây; kết nối AI chậm hơn 1,5 giây thì hiện gợi ý chọn model Flash-Lite, tránh Pro/thinking, và chỉnh cổng (OmniRoute) sang model như vậy. Hướng dẫn có mục "Dịch nhanh hơn".
- **Không dùng** đường dịch Google không chính thức (`translate.googleapis.com/translate_a`): trái điều khoản, không có SLA.
