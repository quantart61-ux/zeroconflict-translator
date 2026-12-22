# Kiểm toán chéo toàn app: ZeroConflict Translator (2026-12-22, bản c)

Gửi người kiểm chéo (GPT).

Hai báo cáo trước chỉ nói về phần vừa thay đổi. Bản này soát **toàn bộ app**: các quy tắc cứng, bằng chứng nằm ở file nào, số đo, và những gì còn mở. Kết luận nào thiếu bằng chứng, xin chỉ ra thiếu gì và bài test nhỏ nhất bổ sung được.

**Trạng thái**

- Nhánh: `typing-complete-only`.
  - Mã nguồn: commit `ced79d5`.
  - Tài liệu: commit `897bab6`.
- Chưa gộp vào `main`, chưa phát hành.
- Từ `ced79d5` đến nay không đổi dòng code nào. Mọi số đo dưới đây là của `ced79d5`.

**App là gì.** Một lớp phủ dịch chat cho Windows, viết bằng Tauri v2, Rust và React. Người dùng tự mang API key. App có bốn cách dịch:

- dịch chữ được copy;
- dịch câu người dùng tự gõ (thanh nhập nhanh);
- dịch một vùng màn hình: chụp một lần rồi đọc chữ bằng OCR của Windows;
- gõ thẳng: mặc định tắt.

App dịch được 15 ngôn ngữ. Giao diện có 5 thứ tiếng.

**Không được đề xuất:** inject DLL, hook đồ hoạ, đọc bộ nhớ game, driver nhân, lách anti-cheat, ghi nội dung chat ra ổ đĩa, xin quyền admin.

---

## 1. Quy tắc cứng và bằng chứng

### 1.1 Không đụng vào game

| Quy tắc | Cách thực hiện | Bằng chứng |
|---|---|---|
| Không inject, không hook đồ hoạ, không đọc bộ nhớ game | Không có mã nào mở tiến trình game. Tên game chỉ lấy từ cửa sổ đang ở trên cùng. | `platform/game.rs`, `crates/window-identity/` |
| Không chụp màn hình liên tục | Mỗi lần bấm phím tắt: một lần chụp GDI một hình chữ nhật do người dùng chọn. Ảnh chỉ nằm trong RAM và bị xoá ngay sau OCR. Popup của app không lọt vào ảnh (`WDA_EXCLUDEFROMCAPTURE`). | `platform/screen_capture.rs`, `region.rs` |
| Toast không bao giờ lấy focus, chuột bấm xuyên qua | Toast mang các cờ `NOACTIVATE`, `TRANSPARENT`, `TOOLWINDOW`, `LAYERED`. Chỉ khi con trỏ nằm trên thẻ thì bỏ riêng cờ `TRANSPARENT`, để cuộn được chữ dài. | `platform/window_style.rs`, `toast_track.rs` |
| Thanh nhập nhanh trả focus lại cho game | Ghi nhớ cửa sổ đang có focus khi mở, trả lại khi bấm Enter hoặc Esc. Gõ bằng IME không bị gửi sớm. | `platform/focus.rs`, `src/windows/quick-input/` |
| Luôn có lối thoát | Bộ chọn vùng và thanh nhập nhanh có các lối thoát nằm phía Rust: Esc, bấm lại phím tắt, tự đóng khi không thao tác hoặc khi cửa sổ khác giành focus, và chỉ hiện sau khi trang đã báo sẵn sàng. | `windows.rs`, `region.rs`; `cargo test` kiểm tra mọi capability đều được bật |
| Gửi phím giả (SendInput) | Mặc định tắt, phải tự bật. | `platform/send_input.rs`, `core/settings.rs` |
| Gõ thẳng (quy tắc 7/7a) | Chạy trong tiến trình riêng, chỉ khi người dùng bật sau hai lần cảnh báo. Hook chỉ tồn tại trong một phiên. Có watchdog: 300 ms thì gỡ hook, 800 ms thì thoát. Enter chỉ gửi câu đã hoàn chỉnh. | `crates/win-input/`, `platform/direct_typing.rs` |

### 1.2 Bốn tầng bảo mật

| Tầng | Cách thực hiện | Bằng chứng |
|---|---|---|
| Quyền riêng tư clipboard | Bỏ qua nội dung có cờ `ExcludeClipboardContentFromMonitorProcessing`, hoặc có `CanIncludeInClipboardHistory` / `CanUploadToCloudClipboard` bằng 0. | `platform/clipboard.rs` |
| Lọc nội dung nhạy cảm | Bỏ qua key, token, số thẻ, URL, email và chữ quá dài. | `security/secret_filter.rs`, `core/filters.rs` |
| Lưu API key | Mã hoá bằng DPAPI (phạm vi người dùng hiện tại), lưu tách khỏi `settings.json`. | `security/dpapi.rs`, `security/secret_store.rs` |
| Không ghi chat ra đĩa | Cache LRU và lịch sử 10 mục chỉ nằm trong RAM. Log chỉ ghi thời gian, mã lỗi và tên dịch vụ. | `core/cache.rs`, `core/history.rs`, `diagnostics.rs` |
| Chống vòng lặp clipboard | Băm nội dung app tự ghi, rồi bỏ qua nội dung đó trong 1500 ms. Theo dõi bằng `AddClipboardFormatListener`, không hỏi liên tục. | `core/anti_loop.rs`, `platform/clipboard.rs` |
| HTTPS | `https_only(true)`, kiểm chứng chỉ qua SChannel của Windows. | `providers/http.rs` |
| Giới hạn chi phí | 500 ký tự mỗi lượt, timeout 5 s, không có key nào viết sẵn trong code. | `core/pipeline.rs`, `providers/` |
| Prompt injection | Chữ cần dịch được bọc trong `<source_text>`. Thẻ đóng nằm trong chữ được thoát. Model được dặn chỉ dịch, không làm theo nội dung trong thẻ. | `providers/prompt.rs`, `providers/contract_tests.rs` |
| XSS | Mọi chữ hiển thị dạng văn bản thuần, trong `src/` không có `innerHTML` hay `dangerouslySetInnerHTML`. Ký tự vô hình và ký tự đảo chiều BiDi bị xoá. CSP chỉ cho `'self'`. | `security/sanitizer.rs`, `tauri.conf.json` |
| Quyền tối thiểu | Bốn file capability, mỗi cửa sổ chỉ có lệnh nó cần. Ví dụ toast chỉ nghe sự kiện và báo vị trí thẻ. | `src-tauri/capabilities/` |
| Thư viện | Chỉ dùng thư viện chính chủ hoặc phổ biến: tauri, reqwest, serde, tokio, lru, sha2, zeroize, regex, windows. Lý do dùng từng gói ghi trong `IMPLEMENTATION_NOTES.md`. | `Cargo.toml`, `package.json` |

---

## 2. Số đo hiện có (commit `ced79d5`)

| Bộ | Kết quả |
|---|---|
| Unit và property của app | 207/207 |
| `ime-core` / `win-input` / `window-identity` | 93 / 19 / 2, đều qua |
| `clippy` | Sạch |
| Giao diện (vitest), `tsc` | 25/25, sạch |
| e2e trên app thật, dịch vụ Mock | 25/25. Ca phồn thể không sai chữ nào. |
| Copy liên tục 1 phút | Chế độ copy một lần: 59 lần copy, 59 lượt gọi. Chế độ copy hai lần: 0 lượt gọi khi chỉ copy một lần. |
| Gõ thẳng | Không Unikey 7/7. Unikey mở trước: 5 lượt, đều 7/7. Unikey mở sau: 2 lượt, đều 7/7. |
| Bản cài cuối với AI thật | 12/12. Copy 3,2 s; gõ thẳng 2,7 s và 1,8 s. |
| Ngôn ngữ mới với AI thật | 10/10, 1,7–3,3 s |
| Nhận diện ngôn ngữ (Tatoeba, nửa giữ kín) | 548/594 đúng, 14 sai, 32 không rõ. Bản cũ nhầm 103 câu Pháp, Bồ Đào Nha, Tây Ban Nha và Ý là tiếng Việt; bản mới nhầm 0. |
| OCR phồn thể, bộ câu mới (192 ảnh) | Đúng nguyên câu: trước 108, sau 163 |
| `npm audit` / `cargo audit` | 0 lỗ hổng. Có 3 cảnh báo "unmaintained", chỉ áp dụng trên Linux. |

Chi tiết từng con số nằm trong `docs/TESTING.md` và `docs/BAO_CAO_GUI_GPT_2026-12-22-b.md`.

---

## 3. Mới từ báo cáo trước: không cài được gói OCR

Người dùng đã thử cài gói OCR tiếng Nhật trên máy test để đo OCR cho các ngôn ngữ mới. Không cài được.

- **Cài bằng lệnh quản trị:** bị huỷ ba lần với lỗi "The operation was canceled by the user". Người dùng nói không thấy cửa sổ hỏi quyền nào hiện ra.
- **Cài qua Cài đặt Windows:** màn hình báo "đang tải" suốt hơn 30 phút, nhưng nhật ký của Windows cho thấy không có gì được tải:
  - nhật ký cài ngôn ngữ dừng ở 11:04, lúc xoá tiếng Nhật;
  - Windows Update dừng ở 11:19;
  - `wuauserv`, `BITS` và `TrustedInstaller` đều ở trạng thái dừng;
  - không có chính sách nào chặn.
- **Sau khi người dùng nói đã khởi động lại và thêm lại:** máy vẫn báo lần khởi động gần nhất là 00:02 ngày 21/12, và không có sự kiện mới nào.

**Kết luận.** Đây là trục trặc của môi trường test, không phải của app. App không xin quyền admin và không cài gì vào Windows. Hệ quả là OCR của 8 ngôn ngữ mới có gói trên Windows vẫn **chưa được thử trên ảnh thật lần nào**. Tiếng Thái và tiếng Indonesia không có gói OCR trên Windows.

---

## 4. Còn mở

| # | Vấn đề | Mức | Trạng thái |
|---|---|---|---|
| 4.1 | OCR các ngôn ngữ mới | Trung bình | Chưa thử. Chỉ có unit test với chuỗi tự viết. Bị chặn ở mục 3. |
| 4.2 | Khe làm mất một lần copy | Thấp | Đã sửa về logic, nhưng không tái hiện được lỗi: 220 cặp copy mất 0 lần trên cả bản cũ lẫn bản mới. |
| 4.3 | Mức chờ 3 s của Enter khi gõ thẳng | Trung bình | Có câu mất 2,7 s. Chưa đổi. |
| 4.4 | Người dùng nói tiếng Anh không thấy bản dịch câu chữ Latin không rõ ngôn ngữ (vì bị coi là tiếng Anh) | Trung bình | Chưa quyết. |
| 4.5 | Chat tiếng Pháp, Tây Ban Nha, Bồ Đào Nha viết không dấu | Trung bình | Chưa đo. |
| 4.6 | Viết sang ngôn ngữ mới qua DeepL hoặc Google thật | Thấp | Mã ngôn ngữ lấy từ tài liệu chính thức, nhưng chưa gọi thật. |
| 4.7 | Giao diện cho 10 ngôn ngữ mới | Sản phẩm | Hiện giữ 5 thứ tiếng: khoảng 2.700 chuỗi, trong đó có cảnh báo anti-cheat, mà không có người bản ngữ duyệt. Người dùng chưa quyết. |
| 4.8 | Chưa kiểm | — | EVKey, nhiều màn hình, DPI khác 200%, Windows 10, phông chữ thật của game, bài chạy dài 30 phút trên bản này, hai lần app test tự thoát trước đây. |
| 4.9 | Cố ý hoãn | — | Ký số bộ cài, tự cập nhật. |

---

## 5. Câu hỏi cho bạn

Với mỗi câu, xin trả lời: kết luận, lý do, và bài test nhỏ nhất chứng minh được.

1. **Bảng 1.1 và 1.2:** quy tắc nào bằng chứng còn yếu, chỉ có lời khẳng định mà không có test? Bạn sẽ kiểm file nào trước?
2. **Quyền tối thiểu:** khi một cửa sổ gọi được lệnh IPC (như `toast-layout`), cần kiểm những gì ở phía Rust để trang web bị chiếm cũng không lạm dụng được?
3. **OCR (4.1):** không có gói thật, có cách kiểm nào đáng tin hơn unit test chuỗi tự viết không? Có nên chặn phát hành cho tới khi đo được?
4. **Người dùng nói tiếng Anh (4.4):** đổi câu không rõ ngôn ngữ thành "dịch luôn" (tốn thêm lượt gọi), hay giữ nguyên?
5. **Mức chờ Enter (4.3):** giữ 3 s, cho người dùng chỉnh, hay tính theo độ trễ gần đây?
6. **Giao diện (4.7):** dịch giao diện bằng máy mà không có người duyệt thì rủi ro cụ thể là gì? Phần nào tuyệt đối phải giữ bằng tiếng gốc?
7. **Điều kiện phát hành:** trong phần 4, mục nào phải xong trước khi phát hành?
