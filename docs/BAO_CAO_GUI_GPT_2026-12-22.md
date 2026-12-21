# Báo cáo kiểm chéo: ZeroConflict Translator sau Pha T (2026-12-22)

Gửi người kiểm chéo (GPT). Bạn không cần mở repo: số đo và đoạn mã cần thiết nằm ở đây. Hãy phản biện thẳng, nhất là ở mục 3 và mục 4. Nếu một kết luận không có đủ bằng chứng, hãy nói rõ còn thiếu bằng chứng gì.

**Trạng thái:** nhánh `typing-complete-only`, commit mã mới nhất `4d35db5`, CI xanh. Chưa gộp vào `main`, chưa phát hành.

---

## 0. App là gì

App dịch dạng lớp phủ cho Windows (Tauri v2, Rust và React). Người dùng gõ tiếng Việt, chat với người nói tiếng Anh, Trung hoặc Hàn trong game và các app khác. Người dùng tự mang API key.

**Thứ tự ưu tiên:** an toàn > ổn định > tốc độ > thẩm mỹ > số tính năng.

| Luồng | Phím | Cách chạy |
|---|---|---|
| Dịch chữ copy | Copy hai lần (hoặc một lần, tuỳ cài đặt) | Nghe `WM_CLIPBOARDUPDATE`, dịch, hiện popup click xuyên qua, không lấy focus |
| Thanh nhập nhanh | Ctrl+Alt+T | Gõ, Enter, dịch cả câu |
| Dịch vùng màn hình | Ctrl+Alt+R | Chụp một lần, OCR bằng `Windows.Media.Ocr`, dịch |
| Gõ thẳng | Ctrl+Shift+G | Tiến trình phụ cài hook `WH_KEYBOARD_LL` trong một phiên; Enter gửi câu tiếng Anh bằng `SendInput` |

**Không được làm:** inject DLL, hook đồ hoạ, đọc bộ nhớ game, driver nhân, lách anti-cheat, ghi nội dung chat ra ổ đĩa. Xin đừng đề xuất các hướng này.

---

## 1. Những gì đã đổi từ báo cáo trước

### 1.1 Gõ thẳng dịch từng chữ: đã sửa

- Câu ghép từng chữ không còn được gửi. Enter chỉ gửi câu AI của đúng phiên bản câu đang gõ (✦), hoặc câu là đúng một cụm có sẵn (●).
- Nếu AI chưa trả lời, Enter chờ tối đa 3 s. Sửa câu trong lúc chờ thì huỷ. Hết giờ, AI lỗi hoặc không có kết nối thì không gửi gì và khung xem trước báo lý do.
- Shift+Enter gửi câu tiếng Việt.

```rust
Key::Enter => {
    let snapshot = self.output();
    if snapshot.trim().is_empty() { self.end(); return Effect::Cancel; }
    match self.status() {
        Status::Ai | Status::Local => self.freeze(snapshot),
        Status::None if waited.is_some_and(|(rev, _)| rev == self.revision) => {
            self.enter_wait = waited;
            Effect::None
        }
        Status::None if matches!(self.slot(), Some(AiSlot::Failed(_))) => self.refuse(Refusal::Failed),
        Status::None if self.ai_available => {
            self.enter_wait = Some((self.revision, now + ENTER_WAIT)); // 3 s
            Effect::Render
        }
        Status::None => self.refuse(Refusal::NoAi),
    }
}
```

| Đo với AI thật | Mức chờ | Kết quả |
|---|---|---|
| Gemini Flash Lite, 20 câu | 1,5 s | Gửi được 18/20, sau 0,7–1,5 s |
| OmniRoute (tương thích OpenAI, chạy ở localhost), 2 câu | 1,5 s | Gửi được 0/2 |
| OmniRoute, 2 câu, bản cài đầu có mức 3 s | 3 s | Gửi được 2/2, sau 2,5 và 2,0 s |
| OmniRoute, 2 câu, bản cài mới nhất | 3 s | Gửi được 2/2, sau 2,4 và 2,2 s |

### 1.2 Một lần copy bị dịch hai lần: đã sửa

Một số chương trình ghi clipboard hai lượt cho mỗi lần copy (`OleSetClipboard`, rồi `OleFlushClipboard`). App xử lý cả hai.

```rust
let read = read_text_settled();          // thử lại vài lần nếu clipboard đang bận
let after = GetClipboardSequenceNumber(); // gọi SAU khi đã đóng clipboard
if read.is_ok() && after != 0 {
    last_seq.set(after);                 // thông báo sau có cùng số này sẽ bị bỏ qua
}
```

Chế độ copy một lần còn bỏ lượt thứ hai có cùng nội dung nếu đến trong vòng 40 ms.

**Đo:** 30 lần copy, trước khi sửa 60 lượt gọi, sau khi sửa 30. Ở chế độ copy hai lần, copy 30 dòng khác nhau, mỗi dòng một lần: 0 lượt dịch.

### 1.3 OCR chọn nhầm ngôn ngữ: đã sửa một phần

Khi máy có nhiều gói OCR, app đọc ảnh bằng từng gói rồi chọn bản có điểm cao nhất. Gói tiếng Trung có lúc đọc chữ Hàn thành nét rời (`丿卜丿卜丿丿卜丿因巪 0 丨匚围阻`), và chuỗi đó thắng bản đọc tiếng Hàn. Nay các nét rời được 0 điểm:

```rust
fn is_loose_stroke(c: char) -> bool {
    "丨丶丿亅亠冂冖冫凵勹匚卜卩厶囗夂宀屮彐彡彳攵".contains(c)
}
// Điểm: chữ thuộc hệ chữ của gói (không phải nét rời) = 2, chữ Latin = 1, còn lại = 0.
// Bằng điểm thì gói đứng trước trong danh sách thắng: en-US, ko, zh-Hans-CN, zh-Hant-TW.
```

---

## 2. Kết quả kiểm tra

| Bộ | Kết quả | Ghi chú |
|---|---|---|
| Unit và property của app | 196/196 | |
| `ime-core` / `win-input` / `window-identity` | 93 / 19 / 2, đều qua | |
| Giao diện (vitest) | 24/24 | |
| e2e trên app thật, kết nối Mock | 25/25 | Có OCR 4 ngôn ngữ và 7 ca khung chọn vùng |
| Bản cài mới nhất, kết nối AI thật | 12/12 | Copy mất 3,4 s |
| Chạy dài 30 phút | 888 lần copy, đúng 888 lượt gọi | Bộ nhớ 9,1 thành 9,0 MB; chạy trước bản sửa OCR |
| Gỡ rồi cài lại | Qua | Cài đặt và key được giữ |
| `cargo audit`, `npm audit` | 0 lỗ hổng | |

---

## 3. Những chỗ mình đã nói sai hoặc nói quá

Mình tìm ra các điểm này khi rà lại để viết báo cáo.

**3.1 Lỗi chữ 裡 là lỗi của app, không phải của Windows.** Mình từng ghi rằng OCR của Windows đọc 裡 thành 裎. Dữ liệu cho thấy điều ngược lại: gói **phồn thể** đọc đúng, còn gói **giản thể** đọc sai. Hai gói bằng điểm, và app chọn gói đứng trước là giản thể.

| Ảnh chữ phồn thể | Gói giản thể đọc đúng cả câu | Gói phồn thể đọc đúng cả câu | App (sau bản sửa) đúng cả câu |
|---|---|---|---|
| Bộ câu 1 (96 ảnh) | 47 | 84 | 63 |
| Bộ câu 2 (84 ảnh) | 43 | 68 | 47 |

App đang chọn gói giản thể cho 151 trong 180 ảnh phồn thể. **Chưa sửa.** Lỗi 차 thành 자 thì khác: đó là lỗi của chính gói tiếng Hàn.

**3.2 Bài test e2e đã che lỗi 3.1.** Ca OCR cho phép sai một chữ, nên ca phồn thể vẫn PASS.

**3.3 Con số "chọn sai ngôn ngữ giảm từ 20 xuống 5" là số lạc quan.**
- Nó tính trên 676 ảnh có ít nhất một gói đọc ra chữ, trong tổng số 720 ảnh.
- Nó coi giản thể và phồn thể là một, nên không thấy lỗi 3.1.
- Bộ câu 2 không phải tập kiểm chứng độc lập như mình từng ghi: mình đã xem kết quả của cả hai bộ rồi mới chọn cách sửa.
- Ảnh do script vẽ ra, không phải ảnh chụp game.

Tỉ lệ đọc đúng cả câu (bỏ qua dấu cách) sau bản sửa, trên toàn bộ 720 ảnh, cỡ chữ 20–75 px:

| Ngôn ngữ | Bộ 1 | Bộ 2 |
|---|---|---|
| Hàn | 59/96 | 76/84 |
| Trung giản thể | 75/96 | 68/84 |
| Trung phồn thể | 63/96 | 47/84 |
| Anh | 87/96 | 84/84 |

**3.4 Kết quả với Unikey là trên bản build cũ.** 7/7 (cả khi Unikey mở trước lẫn mở sau) được chạy trên bản debug có mức chờ 1,5 s. Sau khi đổi sang 3 s, chưa chạy lại e2e gõ thẳng, dù có hay không có Unikey. Câu "hook của app luôn nhận phím trước Unikey" là suy luận từ thứ tự cài hook, mình chưa đo trực tiếp.

**3.5 Hai lần chạy dài bị dừng vẫn chưa rõ nguyên nhân.** App test thoát sau 676 và 471 lần copy, khi chạy các bản build trước đó. Lần thứ hai, log có nhiều dòng `missing_api_key provider=gemini`, trong khi bản test chỉ được cấu hình Mock. Nghĩa là tiến trình đó có vẻ đã dùng cài đặt mặc định. Hai lần chạy sau không gặp lại. Giả thuyết người dùng bấm nhầm vào biểu tượng khay chưa có bằng chứng.

---

## 4. Rủi ro mình muốn bạn soi

**4.1 Có thể mất một lần copy.** Ở đoạn mã 1.2, giữa lúc `read_text()` đóng clipboard và lúc gọi `GetClipboardSequenceNumber()` có một khe rất ngắn. Nếu một chương trình khác ghi nội dung **mới** đúng lúc đó, `last_seq` nhận số của nội dung mới trong khi app vẫn giữ nội dung cũ. Thông báo của nội dung mới sẽ bị bỏ qua. Hướng mình nghĩ tới: lấy số thứ tự khi clipboard còn đang mở, và trả nó về cùng với chữ đọc được. Như vậy có đủ để chặn cả lượt `OleFlushClipboard` không?

**4.2 Mức chờ 3 s còn ít dư địa.** Với OmniRoute, câu gõ thẳng mất 2,0–2,5 s, và mới đo 4 câu. Lần copy gần nhất mất 3,4 s, tức là đã dài hơn mức chờ của Enter. Trong lúc chờ, hook vẫn giữ phím của người dùng.

**4.3 Cách chọn gói OCR còn thô.** Điểm chỉ đếm số chữ thuộc hệ chữ, nên bản đọc dài hơn có lợi, và không phân biệt được giản thể với phồn thể.

**4.4 Chưa kiểm:** EVKey, nhiều màn hình, DPI khác 200%, Windows 10, phông chữ thật của game, bấm chuột vào menu khay và các trang Cài đặt.

**4.5 Cố ý hoãn:** ký số bộ cài, tự cập nhật, `rustfmt` toàn repo. Rủi ro anti-cheat cấp nhân khi bật gõ thẳng do người dùng tự quyết sau hai lần cảnh báo.

---

## 5. Câu hỏi cho bạn

Với mỗi câu, xin trả lời: kết luận, lý do, và bài test nhỏ nhất chứng minh được.

1. **Clipboard (4.1):** hướng sửa của mình có đúng không? Còn thứ tự sự kiện nào khiến app dịch hai lần hoặc bỏ sót một lần copy?
2. **Giản thể và phồn thể (3.1):** nên phân xử thế nào khi hai gói bằng điểm? Ý của mình là đếm chữ chỉ có trong phồn thể (車, 裡, 請, 們) và chữ chỉ có trong giản thể (车, 请, 们), rồi chọn gói tương ứng. Cách này hỏng ở đâu?
3. **Danh sách nét rời (1.3):** chữ nào trong danh sách có thể xuất hiện trong chat thật? Có cách chấm điểm nào ít phụ thuộc vào danh sách cố định hơn, mà không cần thêm thư viện hay mô hình?
4. **Mức chờ của Enter (4.2):** nên giữ cố định 3 s, cho người dùng chỉnh, hay tính theo độ trễ gần đây? Giữ phím tối đa bao lâu thì vẫn chấp nhận được trong game?
5. **Máy trạng thái Enter (1.1):** có chuỗi sự kiện nào khiến app gửi sai câu, hoặc gửi hai lần?
6. **Hai lần dừng (3.5):** ngoài việc bấm nhầm, điều gì có thể khiến một tiến trình cấu hình Mock lại gọi Gemini rồi thoát? Nên ghi thêm gì vào log mà không lộ nội dung chat?
7. **Điều kiện phát hành:** trong các mục ở phần 3 và 4, mục nào phải xong trước khi phát hành, mục nào có thể để sau?
