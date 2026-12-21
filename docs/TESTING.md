# Kiểm thử

Tài liệu này mô tả bộ test của app: mỗi tầng kiểm tra gì, chạy thế nào, kết quả lần chạy gần nhất và những gì chưa được phủ.

## Nguyên tắc

- **Một bộ test chỉ có giá trị khi nó bắt được lỗi.** Mỗi bộ test mới đều được kiểm chứng ngược: cố tình làm hỏng code rồi xác nhận test báo đỏ (bảng "Kiểm chứng ngược" bên dưới).
- **Kiểm tra trên app thật, không chỉ unit test.** Lỗi đơ màn hình của Ctrl+Alt+R lọt qua 157 unit test, vì cửa sổ chọn vùng chưa từng được mở trên bản build thật.
- **Một ca "không hiện gì" luôn đi kèm ca đối chứng.** Ví dụ: kiểm tra clipboard riêng tư bị bỏ qua, rồi copy một câu thường và câu đó phải hiện ra. Nếu không có ca đối chứng, "không hiện gì" có thể chỉ có nghĩa là app không nghe clipboard.
- **Test không đụng dữ liệu người dùng.** Bản thử end-to-end có identifier riêng, thư mục cài đặt riêng trong `%TEMP%`, nhà cung cấp Mock (không gọi mạng) và phím tắt riêng. Clipboard được trả lại như cũ khi chạy xong.

## Các tầng

| Tầng | Ở đâu | Kiểm tra gì |
|---|---|---|
| Unit | `src-tauri/src/**` (`#[cfg(test)]`), `crates/*` | Logic thuần: phát hiện ngôn ngữ, bộ lọc, cache, anti-loop, cài đặt, Telex/VNI, phiên gõ thẳng, watchdog. |
| Property | `src-tauri/src/property_tests.rs`, `crates/ime-core/tests/properties.rs` | Hàng nghìn đầu vào sinh ngẫu nhiên (proptest, tự thu gọn ca lỗi): sanitizer sạch và ổn định, chữ người dùng không bao giờ thoát khỏi `<source_text>`, khóa API luôn bị chặn, giới hạn 500 ký tự, chỉ cho HTTP thường tới máy này, cache có giới hạn, cửa sổ anti-loop đúng 1500 ms, Telex/VNI không panic và Backspace luôn xóa đúng một chữ. |
| Hợp đồng HTTP | `src-tauri/src/providers/contract_tests.rs` | Adapter thật gọi một máy chủ HTTP giả trên 127.0.0.1: khóa chỉ nằm trong header, chữ được bọc và chuỗi tấn công bị vô hiệu ngay trên đường truyền. Mọi mã lỗi (401, 403, 404, 429 kèm thời gian chờ, 456, 5xx, 418) thành lỗi có kiểu, không lộ chữ của máy chủ. Thử lại đúng một lần, quá giờ trong 5 s, không đi theo chuyển hướng, giới hạn 256 KB. |
| Luật bảo mật | `src-tauri/src/policy_tests.rs` | Luật trong CLAUDE.md viết thành test: CSP chặt, mỗi lệnh chỉ được cấp cho đúng một cửa sổ và tự kiểm tra cửa sổ gọi nó, tên lệnh và tên tham số khớp giữa giao diện và Rust, mỗi cửa sổ chỉ gọi lệnh được cấp, không có chỗ nào render HTML, không có khóa thật trong repo, chỉ các module đã biết được ghi đĩa, log lỗi không mang chữ, không xin quyền admin, các tính năng rủi ro tắt mặc định. |
| Giao diện | `src/**/*.test.ts(x)` (vitest + Testing Library) | Enter/Esc an toàn với IME (tiếng Việt, Pinyin, Hangul, keyCode 229, Enter lặp sau composition), gửi, hủy, gọi lại bản nháp, cờ "dán", lỗi hiển thị bằng thông báo dịch sẵn, chữ dạng HTML hiện ra đúng như chữ. |
| End-to-end | `tools/e2e/run-all.ps1` | App thật, phím thật, clipboard thật, cửa sổ thật (chi tiết bên dưới). |
| Gõ thẳng có AI | `tools/e2e/direct-typing-ai.ps1` | App thật (bản debug, kết nối Mock) khởi động tiến trình phụ; gõ Ctrl+Shift+G vào ô chữ thật: Enter chờ câu AI, chữ viết tắt được viết đủ, cụm đã biết gửi ngay, Shift+Enter gửi tiếng Việt, không có kết nối thì Enter không gửi gì. |
| Câu mẫu | `crates/ime-core/tests/data/chat_vi_en.json` | 30 câu chat thường ngày và trong game, kèm bản dịch chuẩn. Tầng dịch nhanh chỉ được đánh dấu "gửi được" khi ra đúng bản chuẩn. |
| Gõ thẳng, game thật | `tools/e2e/run.ps1`, `game-ddnet.ps1`, `web-game.ps1` | Tiến trình phụ gõ thẳng trong Notepad, Edge, WinForms, DDNet, skribbl.io (xem `tools/e2e/README.md`). |

## Cách chạy

Mọi thứ trừ end-to-end (giống CI):

```powershell
npm ci; npm run build; npm test
```

```powershell
cd src-tauri; cargo test; cargo clippy --all-targets -- -D warnings; cd ..
```

```powershell
foreach ($d in "crates/ime-core","crates/win-input","crates/window-identity") { Push-Location $d; cargo test; Pop-Location }
```

End-to-end trên app thật. Bước build chạy từ Git Bash, vì PowerShell làm hỏng chuỗi JSON:

```bash
npx tauri build --debug --no-bundle --config '{"identifier":"app.zeroconflict.translator.e2e"}'
```

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File tools/e2e/run-all.ps1
```

Trong khoảng 2 phút chạy, không chạm chuột và bàn phím. Script bấm phím, đổi clipboard và mở cửa sổ thật.

### End-to-end kiểm tra gì

| Nhóm | Ca |
|---|---|
| Tiến trình | Khởi động. Chạy không có quyền admin (đọc token). Lần mở thứ hai tự thoát, bản đầu vẫn chạy. |
| Popup dịch | Copy thì hiện bản dịch. Popup không lấy focus của cửa sổ đang dùng. Cờ cửa sổ đủ TOPMOST, TRANSPARENT (click xuyên qua), TOOLWINDOW (ẩn khỏi Alt+Tab), LAYERED, NOACTIVATE. |
| Clipboard | Tôn trọng `ExcludeClipboardContentFromMonitorProcessing` và `CanIncludeInClipboardHistory=0`. Khóa API, URL và tiếng Việt của chính người dùng đều bị bỏ qua. Mỗi ca có đối chứng. |
| Thanh nhập nhanh | Mở và nhận bàn phím. Topmost và ẩn khỏi Alt+Tab. Enter chép bản dịch vào clipboard (chế độ an toàn, không dán). Sau đó thanh ẩn và trả focus lại cửa sổ trước. Chữ app vừa ghi không bị dịch lại. Esc hủy, trả focus, không đụng clipboard. |
| Dịch vùng màn hình | Một cửa sổ in sẵn một dòng tiếng Anh. Vùng đã lưu là đúng hình chữ nhật của cửa sổ đó, tính bằng pixel vật lý. Một lần bấm phím tắt phải chụp đúng một lần, OCR đọc đúng câu, popup hiện bản dịch, và cửa sổ đang dùng vẫn giữ focus. |
| Khung chọn vùng | Gọi `region-picker.ps1`, 7 ca: hiện ngay lần bấm đầu, Esc, bấm lại phím tắt, bấm liên tục, Alt+Tab, để yên 20 giây, kéo chọn vùng thì vùng được lưu. |
| Ổ đĩa | Mọi câu trong bài test mang một mã đánh dấu ngẫu nhiên. Sau khi chạy, script quét toàn bộ thư mục cài đặt và profile WebView2 của bản thử (UTF-8 và UTF-16) và không được tìm thấy mã đó. |

### Vì sao end-to-end không chạy trên CI

Máy chạy CI của GitHub chạy bằng tài khoản admin, nên ca "không chạy quyền admin" luôn sai ở đó. Bộ test cũng cần một màn hình thật để điều khiển focus và clipboard. Vì vậy CI chạy mọi tầng còn lại (unit, property, hợp đồng HTTP, luật bảo mật, giao diện, audit), còn end-to-end chạy trên máy Windows trước mỗi lần phát hành.

## Kết quả lần chạy gần nhất (2026-12-21 tối, Windows 11)

| Bộ | Kết quả |
|---|---|
| App (`src-tauri`: unit, property, hợp đồng HTTP, luật bảo mật) | 207/207 |
| Bộ gõ (`ime-core`: unit và property; property được chạy thêm 3 lần × 30.000 ca) | 93/93 |
| Tiến trình phụ gõ thẳng (`win-input`) | 19/19 |
| `window-identity` | 2/2 |
| Giao diện (vitest) | 25/25 |
| End-to-end trên app thật | 25/25 (gồm OCR tiếng Anh, Trung giản thể, Trung phồn thể, Hàn; khung chọn vùng 7/7) |
| Gõ thẳng có AI trên app thật (Mock) | 7/7; thêm 7/7 khi Unikey 4.6 đang bật tiếng Việt, cả khi Unikey mở trước lẫn mở sau (chạy lại 2026-12-22 trên bản chờ 3 s: mở trước 5/5 lượt, mở sau 2/2 lượt) |
| Chạy dài (`soak.ps1`) | 30 phút: 888 lần copy, đúng 888 lượt gọi, bộ nhớ app 9,1 MB thành 9,0 MB, handle không tăng |
| Bản đã cài, kết nối thật của người dùng (`installed-check.ps1`) | 12/12; gỡ và cài lại giữ nguyên cài đặt |
| Gõ thẳng với Gemini thật (bản đã cài, `gemini-flash-lite-latest`) | 18/20 câu gửi trong 1,5 s (0,7–1,5 s), đo khi mức chờ Enter còn là 1,5 s; nay mức chờ là 3 s. 2 câu AI trả lời chậm hơn nên chưa gửi và báo lý do; 1 câu gửi được ở lần Enter thứ hai. |
| Clippy `-D warnings` (4 crate), `tsc`, `vite build` | sạch |
| `npm audit`, `cargo audit` (4 crate) | 0 lỗ hổng (3 cảnh báo unmaintained chỉ có trên Linux, xem IMPLEMENTATION_NOTES.md) |

## Lỗi thật do bộ test mới tìm ra (đã sửa)

| Lỗi | Hậu quả cho người dùng | Tìm bằng |
|---|---|---|
| Đọc clipboard ngay lúc chương trình khác vừa ghi xong: Windows báo trống trong vài ms. | Thỉnh thoảng copy mà không có bản dịch. Trong lần đo, 5 lần copy liên tiếp đều bị bỏ qua. | End-to-end (ca đối chứng). Sửa: đọc lại tối đa 3 lần, cách nhau 40 ms. Copy file thì bỏ qua ngay. |
| `settings.json` có BOM (sửa bằng Notepad cũ hoặc PowerShell) bị coi là hỏng. | Mất toàn bộ cài đặt: app chạy với mặc định, rồi ghi đè file ở lần lưu sau. | End-to-end (bản thử bỏ qua cấu hình). Sửa và thêm unit test. |
| Gỡ thẻ `<source_text>` có thể ghép phần còn lại thành một thẻ mới. | Câu trả lời của AI có thể còn sót thẻ khi hiện ra. | Property test. |
| Backspace trong gõ thẳng: "oám" thành "oam" (mất dấu). "EjƯ" chỉ bỏ dấu móc. Một số chuỗi phím lạ không xóa được chữ nào. | Gõ sai và xóa thì chữ hiện ra không đúng. | Property test (3 × 30.000 ca). |

## Kiểm chứng ngược (test có bắt được lỗi không)

| Cố tình làm hỏng | Test báo đỏ |
|---|---|
| Bỏ bước vô hiệu hóa thẻ trong `wrap_source` | `injected_closing_tag_is_escaped_on_the_wire` |
| Cho HTTP đi theo chuyển hướng | `redirects_are_not_followed` |
| Thêm `'unsafe-eval'` vào CSP | `production_csp_is_strict` |
| Bỏ dòng kiểm tra cửa sổ trong một lệnh | `every_command_is_granted_to_one_window_and_checks_it` |
| Cấp thêm quyền lưu cài đặt cho popup dịch | 2 test luật |
| Đổi tên tham số trong `ipc.ts` | `frontend_calls_match_backend_signatures` |
| Gọi một lệnh không được cấp từ khung chọn vùng | `each_window_only_calls_what_it_is_granted` |
| Bỏ kiểm tra composition của IME | `Enter that confirms a composition never submits` |
| Bỏ xử lý BOM | `roundtrip_and_corrupt_fallback` |
| Bỏ đọc lại clipboard | End-to-end: 5 ca đối chứng báo đỏ |
| Bỏ quyền của khung chọn vùng trong `tauri.conf.json` | `every_capability_file_is_enabled` |

## Chưa phủ (nói thẳng)

- **Gọi nhà cung cấp thật (Gemini, DeepL, OpenAI…):** cần khóa và tốn tiền, nên không chạy trong CI. Đường gọi được kiểm bằng hợp đồng HTTP. Dạng câu trả lời của từng dịch vụ được kiểm bằng unit test phần đọc kết quả.
- **Độ chính xác của OCR:** `run-all.ps1` đã có ca tự động cho tiếng Anh, Trung giản thể, Trung phồn thể và Hàn (ngôn ngữ nào chưa có gói OCR thì bỏ qua). Ba ngôn ngữ sau được phép sai một chữ, vì OCR đôi khi đọc nhầm. Riêng phồn thể không được sai chữ nào, từ khi app chọn đúng gói phồn thể (2026-12-22). Tiếng Nhật, Nga, Tây Ban Nha, Bồ, Pháp, Đức, Thổ, Ý chưa thử OCR vì máy thử chưa có gói. Chưa đo trên phông chữ riêng của game.
- **Nhiều màn hình, DPI khác nhau:** chưa có máy để thử.
- **Bấm chuột vào menu khay hệ thống, các trang trong cửa sổ Cài đặt:** mới kiểm ở mức lệnh và quyền, chưa điều khiển giao diện thật.
- **Cài đặt và gỡ cài đặt (NSIS), Windows 10, chạy lâu nhiều giờ (rò rỉ bộ nhớ):** chưa có bài test tự động.
- **Định dạng mã (`cargo fmt`):** code hiện chưa theo rustfmt. Bật kiểm tra này sẽ đổi gần như mọi file, nên để làm riêng.
