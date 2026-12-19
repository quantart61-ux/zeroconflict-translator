# Yêu cầu review chéo: ZeroConflict Translator

Đây là mã nguồn một app dịch overlay cho game (Tauri v2, Rust + React/TypeScript, ưu tiên Windows).
Hãy **review, không viết lại code**.

## Đọc trước (đây là đề bài bắt buộc)
1. `CLAUDE.md`: các quy tắc bắt buộc (anti-cheat, 4 tầng bảo mật, kiến trúc).
2. `SPEC.md`: đặc tả hành vi.
3. `DESIGN.md`: thiết kế giao diện.
4. `IMPLEMENTATION_NOTES.md`: các giả định đã chọn và lý do. Một số lựa chọn **cố ý** khác cách làm thông thường.
   Ví dụ: không dùng `set_focus()` của Tauri vì khi thất bại nó giả lập phím Alt bằng `SendInput`.
   Nếu cho rằng một lựa chọn trong đó sai, hãy nói rõ vì sao.

## Vòng 2 (bản hiện tại)
Bản này đã sửa các lỗi của vòng 1. Bảng **đúng/sai và cách xử lý** từng phát hiện nằm ở `IMPLEMENTATION_NOTES.md`, mục 5. Ưu tiên:
1. Kiểm tra xem các bản sửa có gây **lỗi hồi quy** không: `windows.rs`, `commands.rs`, `app_state.rs`, `platform/clipboard.rs`, `inbound.rs`, `outbound.rs`, `toast.rs`, `security/`, `providers/gemini.rs`.
2. **Giao diện** (vòng 1 chưa đọc hết): IME (`isComposing`, keyCode 229, chặn 120 ms), timer và mã phiên (`session`) của Quick-Input, `toast_idle(lastId)` / `toast:clear`, revision guard khi autosave Settings, XSS.

## Bản đồ mã nguồn
- `src-tauri/src/core/`: logic thuần (nhận diện ngôn ngữ, định tuyến, lọc, chống vòng lặp clipboard, cache/lịch sử trên RAM, phím tắt, vị trí cửa sổ).
- `src-tauri/src/security/`: DPAPI, kho key, sanitizer, bộ lọc bí mật.
- `src-tauri/src/providers/`: trait `TranslationProvider` và các adapter (Gemini, OpenAI-compatible, Google Cloud, DeepL, Mock, Proxy stub).
- `src-tauri/src/platform/`: Win32 (clipboard listener + cờ riêng tư, style cửa sổ, focus, monitor/DPI, SendInput opt-in).
- `src-tauri/src/*.rs`: lớp ứng dụng (`commands.rs` IPC, `inbound.rs`, `outbound.rs`, `windows.rs`, `tray.rs`, `hotkeys.rs`, `app_state.rs`…).
- `src-tauri/tauri.conf.json` (CSP), `src-tauri/capabilities/` (quyền của từng cửa sổ), `src-tauri/build.rs` (danh sách command).
- `src/windows/{toast,quick-input,settings}/`: giao diện, `src/i18n/`: bản dịch giao diện.

## Trọng tâm review
1. **Anti-cheat và focus:** toast có tuyệt đối không lấy focus và có click xuyên qua được không? Quick-Input có lưu và trả lại đúng HWND foreground không? Có chỗ nào gửi phím giả vào game ngoài Ctrl+V opt-in không? (`platform/`, `windows.rs`, `toast.rs`)
2. **Clipboard:** cờ riêng tư có được kiểm tra **trước** khi đọc text không? Chống vòng lặp (SHA-256 + 1500 ms) có lỗ hổng race không? Bộ lọc dữ liệu nhạy cảm có lọt trường hợp nào không? (`platform/clipboard.rs`, `core/`, `security/`)
3. **Bảo mật:** key có bao giờ lộ ra UI, log, đĩa hoặc URL không? DPAPI dùng có đúng không? Có cách nào vượt qua `<source_text>` để chèn lệnh vào prompt không? Có đường XSS nào không? CSP và capabilities đã đủ chặt chưa?
4. **IME:** Enter khi đang gõ Telex/VNI/Pinyin/Hangul có thể gửi tin nhắn sớm không? (`src/windows/quick-input/`)
5. **Đúng SPEC và logic:** race condition, xử lý lỗi, chỗ làm sai hoặc thiếu so với SPEC.

## Định dạng kết quả
Mỗi phát hiện ghi:
- **Vị trí:** `file:dòng`
- **Mức độ:** nghiêm trọng / trung bình / nhỏ
- **Kịch bản lỗi:** đầu vào hoặc trạng thái cụ thể dẫn tới hành vi sai
- **Đề xuất sửa:** ngắn gọn
- **Độ chắc chắn:** chắc chắn / có thể. Nếu chưa xác minh được thì ghi rõ.

Không cần nhận xét về văn phong hay format. Không đề xuất thêm tính năng ngoài SPEC.

## Ghi chú môi trường
Đã build và test trên Windows 11 x64, Rust 1.100.1, Node 26.
Đã pass: `cargo test` (100/100), `cargo clippy` (0 cảnh báo), `tsc --noEmit`, `npm run build`, `cargo build` (debug + release), `cargo audit` (0 lỗ hổng), `npm audit` (0 lỗ hổng).
Gói này **không** kèm `node_modules/`, `src-tauri/target/`, `dist/`, icon.
Để build lại: `npm install`, rồi `npx tauri build --no-bundle`.
