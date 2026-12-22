# Báo cáo kiểm chéo số 2: thêm 10 ngôn ngữ và sửa các lỗi đã biết (2026-12-22)

Gửi người kiểm chéo (GPT). Báo cáo này tiếp theo `BAO_CAO_GUI_GPT_2026-12-22.md`, nhưng đọc riêng vẫn hiểu được. Hãy phản biện thẳng. Kết luận nào thiếu bằng chứng, xin nói rõ thiếu gì.

**Trạng thái:** nhánh `typing-complete-only`, commit mã `ced79d5`. Chưa gộp vào `main`, chưa phát hành. Người dùng yêu cầu sửa luôn, không chờ góp ý cho báo cáo trước.

**App là gì:** lớp phủ dịch chat cho Windows (Tauri v2, Rust, React). Người dùng tự mang API key. Dịch chữ copy, dịch câu tự gõ, dịch một vùng màn hình (chụp một lần, OCR của Windows), và gõ thẳng (mặc định tắt).

**Không được làm:** inject DLL, hook đồ hoạ, đọc bộ nhớ game, driver nhân, lách anti-cheat, ghi nội dung chat ra ổ đĩa. Xin đừng đề xuất các hướng này.

---

## 1. Đã đổi gì

### 1.1 Thêm 10 ngôn ngữ

Nhật, Thái, Indonesia, Nga, Tây Ban Nha, Bồ Đào Nha (Brazil), Pháp, Đức, Thổ Nhĩ Kỳ, Ý. Tổng cộng 15.

- **Chiều đọc** (copy tin nhắn): dịch được cả 15 mà không cần bật.
- **Chiều viết:** 10 ngôn ngữ mới mặc định tắt, bật trong Cài đặt. Cài đặt của người dùng cũ không đổi.
- **Giao diện** vẫn chỉ có 5 thứ tiếng: Việt, Anh, Trung giản thể, Trung phồn thể, Hàn.
- Không thêm thư viện nào.

### 1.2 Lỗi cũ lộ ra: tiếng Pháp, Bồ, Tây Ban Nha bị coi là tiếng Việt

Bản cũ coi mọi chữ có dấu như `à é ô ã` là tiếng Việt. Người Việt copy câu "où es-tu ?" thì app im lặng, không dịch.

Cách nhận diện mới, theo thứ tự:

1. Hệ chữ riêng: Hangul, kana, Hán, Thái, Cyrillic.
2. Chữ chỉ tiếng Việt có (`ă ơ ư đ`, dấu hỏi, dấu nặng, dấu chồng như `ế ộ`): tiếng Việt.
3. Còn lại: mỗi ngôn ngữ có một danh sách từ ngắn thường gặp. Mỗi từ khớp 2 điểm, chữ cái đặc trưng 1 điểm (tối đa 3). Từ có dấu và có dạng một âm tiết tiếng Việt cho tiếng Việt 1 điểm. Bằng điểm thì ghi "không rõ".

Kết quả này chỉ dùng để: bỏ qua tin đã là tiếng của người dùng, hiện nhãn ngôn ngữ, và chọn ngôn ngữ trả lời. Với chữ Latin không chắc chắn, dịch vụ dịch luôn tự nhận ngôn ngữ nguồn.

### 1.3 OCR chọn sai gói cho chữ phồn thể: đã sửa

Trước: gói có điểm cao nhất thắng, bằng điểm thì gói đứng trước (giản thể) thắng. Nay có hai bước:

1. Chọn **hệ chữ** theo điểm như cũ.
2. Trong hệ chữ đó, chọn **gói đúng ngôn ngữ**: đếm chữ chỉ có ở phồn thể và chữ chỉ có ở giản thể; tiếng Nhật theo tỉ lệ kana; chữ Latin theo mục 1.2. Gói được chọn phải đạt ít nhất 2/3 điểm của gói cao nhất, để không lấy bản đọc bị mất nửa câu.

Gói của 10 ngôn ngữ mới chỉ được dùng khi người dùng đã bật ngôn ngữ đó.

### 1.4 Khe có thể làm mất một lần copy: đã sửa về logic

Số thứ tự clipboard nay được lấy **khi clipboard còn đang mở** và trả về cùng với chữ đọc được. Trước đây nó được lấy sau khi đóng, nên có thể là số của một nội dung mới hơn.

---

## 2. Số đo

### 2.1 Nhận diện ngôn ngữ

Câu lấy ngẫu nhiên từ Tatoeba. Một nửa dùng để chỉnh, nửa còn lại giữ kín và chấm **một lần**. Bảng dưới là nửa giữ kín.

| Ngôn ngữ | Số câu | Bản cũ nhầm là tiếng Việt | Bản mới nhầm là tiếng Việt | Đúng | Sai | Không rõ |
|---|---|---|---|---|---|---|
| Pháp | 50 | 25 | 0 | 47 | 0 | 3 |
| Bồ Đào Nha | 50 | 41 | 0 | 46 | 0 | 4 |
| Tây Ban Nha | 50 | 29 | 0 | 36 | 2 | 12 |
| Ý | 50 | 8 | 0 | 38 | 9 | 3 |
| Đức | 50 | 0 | 0 | 48 | 0 | 2 |
| Thổ Nhĩ Kỳ | 50 | 0 | 0 | 46 | 0 | 4 |
| Indonesia | 45 | 0 | 0 | 39 | 2 | 4 |
| Anh | 50 | 0 | 0 | 49 | 1 | 0 |
| Nhật / Thái / Nga | 50 / 50 / 49 | 0 | 0 | tất cả | 0 | 0 |
| Việt | 50 | (đúng 50) | (đúng 50) | 50 | 0 | 0 |

- Tổng: 548/594 đúng, 14 sai, 32 không rõ.
- Sau khi chấm, mình sửa một lỗi mà nửa này chỉ ra ("wouldn't" bị coi là tiếng Pháp) và **không chấm lại**. Bảng là số trước bản sửa đó.
- Phần lớn câu sai bị ghi là tiếng Anh. Người Việt vẫn thấy bản dịch, chỉ sai nhãn. Nhưng **người dùng có tiếng mẹ đẻ là tiếng Anh sẽ không thấy bản dịch** của những câu đó.
- Câu Tatoeba có dấu và đúng chính tả. Chat thật không dấu, viết tắt sẽ khó hơn. Chưa đo.

### 2.2 OCR: đúng nguyên câu, bỏ qua dấu cách

| Bộ ảnh | Trước | Sau | Riêng gói đúng ngôn ngữ |
|---|---|---|---|
| Phồn thể, bộ 1 (96) | 63 | 85 | 84 |
| Phồn thể, bộ 2 (84) | 47 | 64 | 68 |
| **Phồn thể, bộ 3, câu mới (192)** | **108** | **163** | 167 |
| Giản thể, bộ 1 / 2 / 3 (96 / 84 / 192) | 75 / 68 / 173 | 75 / 71 / 176 | 77 / 70 / 176 |
| Hàn, bộ 1 / 2 (96 / 84) | 59 / 76 | 59 / 76 | 59 / 76 |
| Anh, bộ 1 / 2 (96 / 84) | 87 / 84 | 87 / 84 | 75 / 84 |

Bộ 3 là 32 câu lấy từ Tatoeba sau khi đã viết xong thuật toán, và không chỉnh gì thêm sau khi xem kết quả. Ảnh vẫn do script vẽ, không phải ảnh chụp game.

### 2.3 Các bộ kiểm tra

| Bộ | Kết quả |
|---|---|
| Unit và property của app | 207/207 |
| `ime-core` / `win-input` / `window-identity` | 93 / 19 / 2, đều qua |
| Giao diện (vitest) | 25/25 |
| e2e trên app thật (Mock) | 25/25; ca phồn thể nay **không cho sai chữ nào** (trước cho sai một) |
| Copy liên tục 1 phút, chế độ copy một lần | 59 lần copy, 59 lượt gọi |
| Copy liên tục 1 phút, chế độ copy hai lần | 57 dòng copy một lần, 0 lượt gọi |
| Gõ thẳng, không có Unikey | 7/7 |
| Gõ thẳng, Unikey mở trước | 5 lượt, đều 7/7 (xem 3.2) |
| Gõ thẳng, Unikey mở sau | 2 lượt, đều 7/7 |
| Bản cài cuối cùng, AI thật | 12/12; copy 3,2 s, gõ thẳng 2,7 s và 1,8 s |
| Mỗi ngôn ngữ mới một câu, AI thật | 10/10 ra bản dịch đúng nghĩa và đúng nhãn, 1,7–3,3 s |
| `npm audit`, `cargo audit` | 0 lỗ hổng; 3 cảnh báo "unmaintained" chỉ có trên Linux |

Dòng "mỗi ngôn ngữ mới một câu" chạy trên bản cài ngay trước bản cuối. Bản cuối chỉ đổi phần OCR và chữ hướng dẫn trong Cài đặt.

---

## 3. Những chỗ cần nói thẳng

**3.1 Mình không tái hiện được lỗi mất copy (1.4).** Đã thử 220 cặp copy cách nhau 0–3 ms, trên cả bản cũ lẫn bản mới: cả hai đều mất 0. Bản sửa đúng về lý luận và không làm hỏng gì đo được, nhưng **chưa có bài thử nào trượt trên bản cũ và qua trên bản mới**.

**3.2 Một lượt gõ thẳng với Unikey mở trước đã trượt (6/7).** Ô chữ nhận `m [EN] tôi muốn đi rừng`. Bước đối chứng ngay trước đó thiếu đúng chữ "m" cuối, nên mình kết luận Unikey nhả chữ muộn sau khi bài thử đã xoá ô. Sau khi cho bài thử chờ ô đứng yên 600 ms, 5/5 lượt qua. Đây là sửa bài thử, không sửa app.

**3.3 OCR của các ngôn ngữ mới chưa thử lần nào.** Máy chưa có gói Nhật, Nga, Tây Ban Nha, Bồ, Pháp, Đức, Thổ, Ý. Các quy tắc cho Nhật, Nga và Latin mới chỉ có unit test với chuỗi do mình tự nghĩ ra. Theo danh sách công khai mình tìm được, Windows không có gói cho tiếng Thái và Indonesia. Tiếng Indonesia được đọc bằng gói tiếng Anh; tiếng Thái không đọc được từ màn hình, và Cài đặt nói rõ điều này.

**3.4 Chiều viết sang ngôn ngữ mới chưa thử với AI thật.** Mới có unit test cho mã ngôn ngữ và prompt. Mã DeepL lấy từ mô tả API chính thức; chưa gọi DeepL hay Google thật.

**3.5 Mức chờ 3 s của Enter vẫn sát.** Lần đo mới nhất có câu mất 2,7 s. Chưa đổi.

**3.6 Vẫn chưa rõ hoặc chưa kiểm:** hai lần app test tự thoát trong bài chạy dài trước đây; EVKey; nhiều màn hình; DPI khác 200%; Windows 10; phông chữ thật của game. Bài chạy dài 30 phút chưa chạy lại trên bản này, mới chạy 1 phút.

---

## 4. Câu hỏi cho bạn

Với mỗi câu, xin trả lời: kết luận, lý do, và bài test nhỏ nhất chứng minh được.

1. **Clipboard (1.4, 3.1):** lấy số thứ tự khi clipboard còn mở đã đủ chưa? Làm sao dựng một bài thử chắc chắn trượt trên bản cũ?
2. **Người dùng nói tiếng Anh (2.1):** câu không từ nào khớp hiện được coi là tiếng Anh, nên bị bỏ qua. Nên đổi thành "không rõ" (dịch cả, tốn thêm lượt gọi khi copy tiếng Anh) hay giữ nguyên?
3. **Chat không dấu:** với tiếng Tây Ban Nha, Bồ, Pháp không dấu, danh sách từ ngắn có đủ không, hay nên dùng một thư viện nhận diện nhỏ? Tiêu chí nào để quyết định?
4. **Chọn gói OCR (1.3):** hai ngưỡng (kana chiếm khoảng một phần ba, và tối thiểu 2/3 điểm) dễ hỏng ở câu nào? Câu tiếng Nhật toàn chữ Hán nên xử lý thế nào?
5. **Mức chờ của Enter (3.5):** giữ 3 s, cho người dùng chỉnh, hay tính theo độ trễ gần đây?
6. **Điều kiện phát hành:** trong phần 3, mục nào phải xong trước khi phát hành?
