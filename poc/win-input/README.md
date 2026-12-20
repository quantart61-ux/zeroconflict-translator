# win-input PoC — bản thử bộ gõ dịch

Bản thử độc lập, không thuộc app v1. Luật cho phép nằm ở `CLAUDE.md` mục 7. Bản thử trả lời hai câu hỏi:
1. Chữ do bộ gõ bắt phím gõ ra có vào được ô chat không?
2. Gõ tiếng Việt có ra ngay tiếng Anh không?

**Dịch nhanh (không cần mạng):** bạn gõ Telex hoặc gõ không dấu. Khung xem trước hiện câu tiếng Anh, cập nhật theo từng phím. Enter gửi đúng câu tiếng Anh đang hiện.
- Ví dụ: gõ `ddi` thấy `go`; gõ tiếp ` rwngf` thấy `go jungle`; gõ `di rung di` cũng ra `go jungle`.
- Dòng dưới hiện câu tiếng Việt đã gõ. Nó cũng liệt kê những từ chưa có trong từ điển; các từ này được gửi nguyên văn.
- Chấm vàng ● nghĩa là đã hiểu hết các từ.

Không có AI, không nối mạng, không ghi gì ra ổ đĩa. Log trên console không bao giờ chứa chữ đã gõ hay đã gửi.

## Chạy

```powershell
cargo run --manifest-path poc/win-input/Cargo.toml
```

| Phím | Việc |
|---|---|
| `Ctrl+Shift+G` | bắt đầu (hoặc huỷ) phiên gõ trong cửa sổ đang ở trên cùng |
| `Ctrl+Shift+1 / 2 / 3` | chọn cách xuất: SendInput Unicode / dán clipboard / WM_CHAR (bấm trước khi bắt đầu phiên) |
| `Enter` | gửi đúng câu đang hiện, rồi Enter |
| `Esc` | huỷ phiên (Esc vẫn đi tới app) |
| `Pause` | thoát khẩn cấp, xử lý ngay trong hook |
| `Ctrl+Shift+Q` | thoát |

Câu mẫu cố định để thử cách xuất chữ (gõ `;` ở đầu): `;vi` (tiếng Việt có dấu), `;ko` (Hàn), `;zh` (Trung), `;zhx` (chữ Hán ngoài BMP), `;long` (74 ký tự).

**Bộ dịch nhanh làm gì:**
- **Telex:** `aa ee oo` → â ê ô; `aw ow uw` → ă ơ ư; `uow` → ươ; `w` đứng riêng → ư; `dd` → đ; dấu bằng `s f r x j`, xoá dấu bằng `z`; bấm lại phím vừa bấm để huỷ (`aaa` → aa). Dấu đặt kiểu cũ (hòa, thủy).
  - Phiên gõ giữ phím lại nên bộ gõ của Windows hay Unikey không thấy phím. Vì vậy bản thử tự đổi Telex.
- **Ghép cụm:** ưu tiên cụm dài nhất, tối đa 3 từ (`gom lại` → group up, `về nhà` → recall). Mỗi cụm được dò theo thứ tự:
  1. dạng có dấu;
  2. dạng gõ thô, cho teencode và từ game tiếng Anh (`ko`, `dc`, `gg`, `farm`);
  3. dạng bỏ hết dấu.
- **Bỏ đi:** các từ đệm (nhé, nha, ạ, ơi…) và chữ "đi" ở cuối câu.
- **Từ điển:** khoảng 300 mục chat game trong `crates/ime-core/data/lexicon.vi-en.json` (dữ liệu, không phải code). Khi một từ không dấu trùng nhiều nghĩa, mục đứng trước thắng ("toi" → tôi, không phải tới).
- **Chat lẫn tiếng Anh:** có từ vừa là tiếng Anh vừa đọc được là tiếng Việt khi bỏ dấu (`no`/nó, `do`/đồ, `may`/mày, `a`/à) hoặc sau Telex (`did`/đi). Bản thử không dùng luật cứng mà cho cả câu "bỏ phiếu":
  - từ chỉ có thể là tiếng Việt (có dấu Telex, hoặc là từ có dấu trong từ điển) đếm một phe;
  - từ chỉ có thể là tiếng Anh đếm phe kia;
  - từ mơ hồ theo phe đông hơn; nếu hoà thì giữ nguyên như đã gõ.

  Ví dụ: `I did` → "I did", `site a` → "site a", nhưng `lay do di` → "take items", `may oi` → "you".
- **Sửa chữ:**
  - Backspace xoá cả một chữ đang hiện, giống Unikey: `as` (á) bấm một lần là hết, dấu của các chữ còn lại vẫn giữ.
  - Ctrl+Backspace xoá một từ.
  - Phím mũi tên, Delete… bị giữ lại, không lọt vào game, và khung xem trước ghi "phím này không dùng khi đang gõ".
- **Bàn phím:** chữ được đọc theo bố cục bàn phím của chính cửa sổ đích (`ToUnicodeEx`, không đổi trạng thái bàn phím). Nhờ vậy số bên bàn phím phụ, bàn phím AZERTY và các phím AltGr đều ra đúng ký tự in trên phím.
- **Không để game nhận phím nửa vời:**
  - Bản thử đợi bạn nhả Enter rồi mới gửi câu, tối đa 300 ms. Hook được gỡ trước khi gửi, đúng luật `CLAUDE.md` mục 7.
  - Phím đang giữ từ trước khi bắt đầu phiên (ví dụ W để di chuyển) không bị gõ lặp vào câu; lúc nhả phím, game vẫn nhận được.
- **Khung xem trước:** câu dài thì xuống dòng và khung cao lên (tối đa 6 dòng), nên luôn thấy đủ câu mà Enter sẽ gửi.

Phiên tự huỷ khi: Esc, Pause, đổi cửa sổ, ngừng gõ 30 giây, phím hệ thống (Alt+Tab, Win, F1–F24, tổ hợp Ctrl/Alt), hoặc lỗi.

## Cấu trúc

| File | Việc |
|---|---|
| `crates/ime-core/` | lõi thuần, dùng chung với app sau này: phiên gõ (Tắt → Đang gõ → Đang gửi), Telex, dịch nhanh, từ điển JSON, câu mẫu (unit test) |
| `crates/win-input/src/keylogic.rs` | quyết định của hook dạng hàm thuần: cho qua hay giữ lại từng phím. Unit test, kèm phép thử ngẫu nhiên 20 000 chuỗi phím chứng minh game không bao giờ bị kẹt phím |
| `crates/win-input/src/hook.rs` | `WH_KEYBOARD_LL`, chỉ cài trong phiên; chỉ là vỏ Win32 quanh `keylogic` |
| `crates/win-input/src/foreground.rs` | theo dõi đổi cửa sổ bằng `SetWinEventHook` out-of-context |
| `crates/win-input/src/preview.rs` | khung xem trước Win32 + GDI, không lấy focus, xuyên chuột, nét theo DPI từng màn hình |
| `crates/win-input/src/output.rs` | 3 cách xuất chữ |
| `crates/win-input/src/app.rs` | vòng lặp thông điệp, phím tắt, nối các phần; thoát khi app mẹ thoát |
| `src/main.rs` | chỉ chạy `win_input::run` kèm log ra console (bản thử chạy riêng) |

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

**Dịch nhanh trên Edge:** 7 câu × 3 cách xuất = 21/21 đúng.

| Gõ | Ô chat nhận |
|---|---|
| `ddi rwngf ddi` | go jungle |
| `di rung di` | go jungle |
| `caanr thaanj, ddichj owr buij` | careful, enemy at bush |
| `gom laij mid nhanh leen` | group up mid hurry |
| `cuwus tooi` | help me |
| `ko dc` | no ok |
| `;zhx` | câu mẫu chữ Hán ngoài BMP, đủ ký tự |

Câu dịch ra là dịch từng cụm, chưa đúng ngữ pháp. Đây là tầng nhanh; tầng AI để sau.

**Sau khi sửa lỗi (thử trên Edge):**

Trang thử đếm số lần nhấn và nhả Enter trên tiêu đề, để bắt lỗi "nhả phím lọt vào game".

| Trường hợp | Kết quả |
|---|---|
| `i did` | "i did" (giữ tiếng Anh) |
| `site a` | "site a" (không còn mất chữ a) |
| `lay do di` | "take items" |
| `ddi rwngf` + Backspace + `g` | "go jungle" (dấu huyền vẫn giữ) |
| `ddi rwngf` + Ctrl+Backspace + `mid` | "go mid" |
| `1` `5` trên numpad + ` phuts` | "15 min" |
| mũi tên ← giữa câu | không ảnh hưởng câu, không lọt vào trang |
| giữ W trước phiên, W lặp 5 lần | câu "go", không dính "wwww" |
| giữ Enter 150 ms | câu gửi sau khi nhả |
| nhấn/nhả Enter sau 9 câu, và sau 21 câu dịch × 3 cách xuất | luôn bằng nhau (9 = 9, 21 = 21) |

Chạy lại các bài cũ: 21 câu dịch × 3 cách xuất vẫn đúng hết; Esc, Pause, đổi cửa sổ, kill vẫn huỷ đúng.

**Chưa thử:** game, cửa sổ borderless toàn màn hình, máy đang chạy Unikey/EVKey, bàn phím AZERTY/AltGr thật (mới kiểm qua code và bố cục US).

**Rủi ro còn lại, chỉ biết khi thử trong game:**
- Toàn màn hình thật (exclusive) có thể che mất khung xem trước.
- Phải mở ô chat trước rồi mới bấm `Ctrl+Shift+G`.
- Có game bỏ qua phím do phần mềm gửi.
- Anti-cheat có thể để ý hook và SendInput.
- Notepad mới của Windows 11 vẫn làm hỏng chữ, chưa rõ nguyên nhân.

## Vòng tách kiến trúc (2026-12-20, sau kiểm chéo)

Kiến trúc chốt nằm ở `docs/IME_ARCHITECTURE.md` (mục 7 ghi phần đã kiểm chéo với Gemini). Ở vòng này:

- **Tách lõi:** lõi thuần chuyển sang `crates/ime-core`, chuyển cả lịch sử git. Từ điển thành file JSON (316 mục, giữ nguyên thứ tự ưu tiên).
- **Hook:** phần quyết định thành hàm thuần (`keylogic.rs`).
- **Lỗi kẹt phím (đã sửa):** phép thử ngẫu nhiên vừa viết đã bắt được nó ngay lần chạy đầu.
  - Cách gây lỗi: giữ một chữ, bấm Ctrl, rồi buông.
  - Hậu quả cũ: lần lặp phím của chữ đó lọt vào game thành Ctrl+chữ, nhưng lệnh buông lại bị giữ lại, nên game kẹt phím đó.
  - Bây giờ: chữ đã bị giữ thì mọi lần lặp đều bị giữ cho tới khi buông.
- **Phím tắt:** đổi sang `Ctrl+Shift`, vì `Ctrl+Alt` trùng phím AltGr trên bàn phím Đức, Ba Lan…
- **Khung xem trước:** nét và đúng kích thước ở 125–150 % (DPI theo từng màn hình).
- **Toàn màn hình exclusive:** nếu game đang chạy ở chế độ này thì không mở phiên gõ mù mà bíp cảnh báo. Chỉ hỏi Windows (`SHQueryUserNotificationState`), không đụng vào game.
- **Script thử thật:** nằm trong repo ở `tools/e2e/`. Trang thử đếm các phím đang bị giữ xuống (`held=`), nên phát hiện được kẹt phím.

**Kết quả thử thật trong Edge:**

| Nhóm thử | Kết quả |
|---|---|
| Dịch (3 cách xuất) | 21/21 |
| Các lỗi đã sửa, kể cả ca kẹt phím mới | 10/10 |
| Mọi lượt thử | số lần nhấn bằng số lần buông, `held=` rỗng |
| Esc, Pause, đổi cửa sổ, tắt tiến trình | đều trả bàn phím |

**Chưa thử:**
- Chưa chạy bản cũ để xem ca kẹt phím có thất bại thật trong Edge không. Lỗi được chứng minh bằng unit test.
- Chưa thử chỗ dò toàn màn hình exclusive, vì máy thử không có game chạy chế độ đó.
