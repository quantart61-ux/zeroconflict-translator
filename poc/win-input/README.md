# win-input PoC — bản thử bộ gõ dịch

Bản thử độc lập (không thuộc app v1), chỉ để trả lời một câu: **chữ do bộ gõ bắt phím gõ ra có vào được ô chat không?** Luật cho phép nằm ở `CLAUDE.md` mục 7.

Không có AI, không có Telex, không nối mạng, không ghi gì ra ổ đĩa. Log trên console không bao giờ chứa chữ đã gõ hay đã gửi.

## Chạy

```powershell
cargo run --manifest-path poc/win-input/Cargo.toml
```

| Phím | Việc |
|---|---|
| `Ctrl+Alt+G` | bắt đầu (hoặc huỷ) phiên gõ trong cửa sổ đang ở trên cùng |
| `Ctrl+Alt+1 / 2 / 3` | chọn cách xuất: SendInput Unicode / dán clipboard / WM_CHAR (bấm trước khi bắt đầu phiên) |
| `Enter` | gửi đúng câu đang hiện, rồi Enter |
| `Esc` | huỷ phiên (Esc vẫn đi tới app) |
| `Pause` | thoát khẩn cấp, xử lý ngay trong hook |
| `Ctrl+Alt+Q` | thoát |

Câu mẫu (gõ không dấu): `vi` (tiếng Việt có dấu), `ko` (Hàn), `zh` (Trung), `zhx` (chữ Hán ngoài BMP), `long` (74 ký tự), `dirung`, `gg`, `ff`. Gõ gì khác thì gửi nguyên văn.

Phiên tự huỷ khi: Esc, Pause, đổi cửa sổ, ngừng gõ 30 giây, phím hệ thống (Alt+Tab, Win, F1–F24, tổ hợp Ctrl/Alt), hoặc lỗi.

## Cấu trúc

| File | Việc |
|---|---|
| `src/session.rs` | 3 trạng thái Tắt → Đang gõ → Đang gửi, bộ đệm, chốt câu khi Enter, chia UTF-16 không tách cặp surrogate (unit test) |
| `src/phrases.rs` | câu mẫu (unit test) |
| `src/hook.rs` | `WH_KEYBOARD_LL`, chỉ cài trong phiên; callback chỉ đọc cờ, xử lý Pause, đẩy sự kiện vào hàng đợi |
| `src/foreground.rs` | theo dõi đổi cửa sổ bằng `SetWinEventHook` out-of-context |
| `src/preview.rs` | khung xem trước Win32 + GDI, không lấy focus, xuyên chuột |
| `src/output.rs` | 3 cách xuất chữ |
| `src/main.rs` | vòng lặp thông điệp, phím tắt, nối các phần |

## Kết quả thử (2026-12-20)

Máy thử: Windows 11, bộ gõ Telex tiếng Việt của Windows đang bật (HKL `0409042A`). Phím được gửi bằng một script giả lập phím; nội dung ô nhập được đọc lại bằng UI Automation.

**Ô nhập Win32 cổ điển (WinForms TextBox):**

| Mẫu | Unicode | Clipboard | WM_CHAR |
|---|---|---|---|
| `vi` tiếng Việt có dấu | đúng | đúng | đúng |
| `ko` tiếng Hàn | đúng | đúng | đúng |
| `zh` tiếng Trung | đúng | đúng | đúng |
| `zhx` chữ Hán ngoài BMP | đúng | đúng | đúng |
| `long` 74 ký tự | đúng | đúng | đúng |
| `hello there` | đúng | đúng | đúng |

- Backspace trong phiên (`vix` + Backspace → câu `vi`): đúng.
- Esc: phiên huỷ, phím gõ sau đó vào ô nhập bình thường.
- Kill tiến trình giữa phiên: chữ đã gõ trong phiên không lọt ra; bàn phím trở lại bình thường ngay.

**Notepad mới của Windows 11 (WinUI):**
- Unicode: hỏng (mất ký tự, lặp "ééé").
- Clipboard và WM_CHAR: không thấy chữ.
- Notepad còn tự mở thêm tab. Chưa rõ nguyên nhân; nghi bộ gõ Telex TSF chen vào.

Chữ do Unicode SendInput gửi đi vòng qua ô soạn của bộ gõ Telex Windows. Phím chữ thường (mã phím ảo) thì bị bộ gõ giữ lại chờ ghép vần.

**Trình duyệt Edge (ô `textarea`, Enter = gửi chat như trong game):**
- Cả 3 cách xuất đều đúng với cả 6 mẫu.
- Trang nhận Enter như một phím Enter thật, nên dòng chat được "gửi" đúng lúc.
- WM_CHAR cũng gửi được vào Edge.

**Huỷ phiên (thử trên Edge):**

| Cách huỷ | Kết quả |
|---|---|
| Phím Pause | phiên huỷ (`panic`), phím sau đó vào ô bình thường |
| Đổi sang cửa sổ khác rồi quay lại | phiên huỷ (`focus_changed`), không gửi gì |
| Ngừng gõ 33 giây | phiên huỷ (`idle`), phím sau đó vào ô bình thường |

Trong mọi trường hợp huỷ, chữ đã gõ trong phiên không lọt ra ô nhập.

**Chưa thử:** game, cửa sổ borderless toàn màn hình.
