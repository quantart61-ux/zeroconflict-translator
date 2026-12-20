# Lỗi người dùng gặp khi thử app

Ghi lại từ các lần người dùng tự thử app. Mỗi mục có: triệu chứng, bằng chứng, nguyên nhân (đã kiểm trên mã hay chỉ là giả thuyết), hướng sửa và trạng thái.

## 1. Ctrl+Alt+R (dịch vùng màn hình) làm đơ cả máy

- **Ngày:** 2026-12-20. **Trạng thái:** chưa sửa.
- **Mức độ:** nghiêm trọng. Người dùng phải khởi động lại máy.

### Triệu chứng (lời người dùng)

- Bấm Ctrl+Alt+R thì không thấy gì hiện ra.
- Bấm thêm vài lần (spam) thì cả máy như đơ: không bấm được tab nào đang mở.
- Chỉ phím Windows còn hoạt động. Phải khởi động lại máy.

### Bằng chứng

- **Chưa từng chọn vùng:** file cài đặt của người dùng có `region: null`. Vì vậy mỗi lần bấm Ctrl+Alt+R, app mở **khung chọn vùng** chứ không chụp màn hình.
- **Khung chọn vùng (`src-tauri/src/region.rs`, `open_picker`) là một cửa sổ đặc biệt:**
  - phủ kín màn hình, luôn nằm trên cùng (always on top), trong suốt;
  - giành focus bàn phím (`focus::take_foreground`).
- **Khung được tạo lần đầu ngay khi bấm phím:**
  - Hàm `picker_window` dựng webview `region.html`.
  - `open_picker` hiện cửa sổ rồi gửi ngay sự kiện `region:open`.

### Nguyên nhân (giả thuyết mạnh, khớp mọi triệu chứng; chưa tái hiện)

Có một cuộc đua (race) giữa app và trang của khung chọn vùng:

1. **Sự kiện tới trước khi trang sẵn sàng.** Ở lần bấm đầu tiên, `region:open` được gửi trước khi trang React kịp đăng ký nghe (`RegionApp.tsx`, `listen("region:open")`), nên sự kiện bị mất.
2. **Trang kẹt ở trạng thái "nghỉ".** Trang đứng ở `region-root--idle`: không vẽ lớp mờ, không có dòng hướng dẫn, nên trên màn hình không thấy gì.
3. **Cửa sổ vô hình vẫn chặn mọi thao tác.** Cửa sổ trong suốt nhưng vẫn phủ kín màn hình, nằm trên cùng và giữ focus. Mọi cú click và phím gõ đều rơi vào nó, kể cả thanh taskbar, nên trông như máy bị đơ.
4. **Esc không đóng được.** Trang chỉ xử lý Esc khi đã nhận `region:open`. Không có hẹn giờ tự đóng.
5. **Phím Windows vẫn chạy.** Hệ thống xử lý phím này trước mọi cửa sổ.
6. **Spam làm tệ hơn.**
   - Mỗi lần bấm lại gọi `open_picker`, giành focus thêm một lần.
   - Nó cũng ghi đè `PREV_FOREGROUND`: khi cửa sổ trước đó chính là khung chọn vùng thì lưu số 0. Vì vậy cửa sổ cũ không bao giờ được trả focus.

### Hướng sửa (chưa làm)

1. **Hết race:**
   - Trang tự hỏi trạng thái khi vừa tải xong (gọi một lệnh `region_state`), không chỉ chờ sự kiện.
   - Hoặc app chờ tín hiệu "trang đã sẵn sàng" rồi mới hiện cửa sổ.
2. **Không bao giờ để lại cửa sổ vô hình chặn màn hình:**
   - Chỉ hiện khung khi trang đã vẽ xong.
   - Tự đóng nếu không có thao tác nào sau khoảng 15–20 giây.
   - Esc luôn đóng được, kể cả khi trang chưa nhận dữ liệu.
   - Phía Rust cũng đóng được khung bằng phím tắt.
3. **Chống spam:**
   - Khung đang mở mà bấm phím tắt lần nữa thì đóng khung (bật/tắt), chứ không mở lại.
   - Không ghi đè `PREV_FOREGROUND` khi khung đang mở.
4. **Lần đầu dùng:** hiện một thông báo nhỏ "Kéo chuột quanh khung chat để chọn vùng; Esc để huỷ", để người dùng biết phải làm gì.
5. **Bài thử thật:**
   - Bấm Ctrl+Alt+R khi chưa có vùng, bấm 5 lần liên tiếp, rồi kiểm tra Esc, tự đóng, và click vào cửa sổ khác.
   - Chạy bằng script e2e, trên bản build cài thật.

### Cơ chế thoát bắt buộc (phải có khi sửa)

Yêu cầu của người dùng: lúc nào cũng phải có đường thoát khỏi trạng thái này.

Lỗi hiện tại là mọi đường thoát (Esc, vẽ khung) đều nằm trong trang web của khung chọn vùng. Trang đó chưa nhận lệnh thì không còn đường thoát nào. Vì vậy đường thoát phải nằm ở phía Rust, không phụ thuộc trang web. Có 5 lớp, lớp sau đỡ cho lớp trước, giống cách gõ thẳng đã làm (phím Pause, watchdog):

1. **Esc do Rust bắt.**
   - Khi khung mở, app đăng ký tạm phím Esc làm phím tắt toàn cục (`RegisterHotKey`). Khung đóng thì gỡ ngay.
   - Esc đóng khung kể cả khi trang web chưa tải xong hoặc bị treo.
   - Đây không phải hook bàn phím: chỉ một phím, chỉ trong lúc khung mở.
2. **Bấm lại phím tắt thì đóng.** Khung đang mở mà bấm Ctrl+Alt+R hoặc Ctrl+Alt+Shift+R lần nữa thì đóng khung, không mở chồng.
3. **Trang không báo sẵn sàng thì không hiện.**
   - Cửa sổ chỉ hiện sau khi trang gửi tín hiệu "đã vẽ xong".
   - Quá 2 giây không có tín hiệu thì huỷ, trả focus, và báo lỗi bằng toast. Không bao giờ để lại cửa sổ vô hình.
4. **Tự đóng khi không thao tác.** Mở quá 20 giây mà không có thao tác chuột hay phím thì Rust tự đóng khung và trả focus cho cửa sổ trước.
5. **Menu khay hệ thống.** Thêm mục "Đóng khung chọn vùng" vào menu ở khay hệ thống (cạnh đồng hồ), luôn dùng được bằng chuột.

**Bài thử cho cơ chế thoát:**

- Cố tình làm trang không nhận lệnh: chặn sự kiện `region:open`. Kiểm tra lớp 1, 3 và 4 vẫn đóng được khung.
- Bấm phím tắt 5 lần liên tiếp. Kiểm tra máy không kẹt và focus về đúng cửa sổ cũ.

**Luật chung, nên thêm vào CLAUDE.md:** mọi cửa sổ phủ màn hình hoặc giữ focus (khung chọn vùng, thanh nhập nhanh) phải có đường thoát nằm ở phía Rust, không phụ thuộc trang web, và phải tự đóng sau một thời gian.

### Cách thoát nếu gặp lại (trước khi sửa)

- Thử Esc vài lần. Nếu không được, thử Alt+F4 khi khung đang giữ focus (chưa kiểm chứng).
- Nếu vẫn kẹt, tắt riêng app, không cần khởi động lại máy:
  1. Bấm Win+R.
  2. Gõ `taskkill /f /im zeroconflict-translator.exe`.
  3. Bấm Enter.
  Hộp Run có thể bị khung vô hình che, nhưng vẫn nhận phím gõ. Task Manager cũng có thể bị che, vì khung chọn vùng luôn nằm trên cùng.

## 2. Gõ thẳng (Ctrl+Shift+G) dịch từng từ, không dịch cả câu

- **Ngày:** 2026-12-20. **Trạng thái:** đang chờ các AI khác phản biện.
- **Chi tiết:** xem `docs/TRANSLATION_QUALITY_PROBLEM.md`.
- **Tóm tắt:** từ điển 432 mục cộng vài luật; tuỳ chọn hỏi AI (`ai_refine`) mặc định tắt và đang tắt trên máy người dùng.
