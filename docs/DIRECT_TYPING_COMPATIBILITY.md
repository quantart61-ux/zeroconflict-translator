# Gõ thẳng: bảng tương thích

Chỉ ghi "đạt" khi đã thử thật trên máy. Ô chưa thử ghi "chưa thử", không đoán.

Cách xuất chữ (đổi bằng Ctrl+Shift+1/2/3):
1. **SendInput Unicode**: gửi từng ký tự như bàn phím.
2. **Clipboard**: chép câu vào clipboard (gắn cờ để lịch sử clipboard, đồng bộ đám mây và app không đọc), nhấn Ctrl+V, rồi trả clipboard cũ.
3. **WM_CHAR**: gửi tin nhắn ký tự thẳng vào ô đang nhận phím.

Câu thử:
- **EN**: gõ `ddi rwngf ddi`, Enter, ra `go jungle`.
- **VI**: gõ `ddi rwngf`, Shift+Enter, ra `đi rừng`.
- **KO**: câu mẫu `;ko`, ra `정글 갱 와줘, 미드 위험해`.
- **ZH**: câu mẫu `;zh`, ra `我们去打小龙吧`.
- **ZH-ext**: câu mẫu `;zhx`, có chữ ngoài BMP (`𠮷`, cặp surrogate).

Tầng dịch nhanh trên máy chỉ dịch Việt sang Anh. Câu tiếng Hàn và tiếng Trung đến từ tầng AI, nên ở đây dùng câu mẫu cố định để thử riêng đường xuất chữ.

## Kết quả (2026-12-20, Windows 11, bộ gõ Telex của Windows đang bật)

| Ngôn ngữ | Edge (trang thử) 1 / 2 / 3 | skribbl.io (chat thật) 1 / 2 / 3 | DDNet, game borderless 1 / 2 / 3 |
|---|---|---|---|
| EN | đạt / đạt / đạt | đạt / đạt / đạt | đạt / đạt / đạt |
| VI (Shift+Enter) | đạt / đạt / đạt | đạt / đạt / đạt | đạt / đạt / đạt |
| KO | đạt / đạt / đạt | đạt / đạt / đạt | đạt / đạt / đạt |
| ZH | đạt / đạt / đạt | đạt / đạt / đạt | đạt / đạt / đạt |
| ZH-ext (ngoài BMP) | đạt / đạt / đạt | đạt / đạt / đạt | đạt / đạt / đạt |
| VI dài, gõ 113 phím (Shift+Enter, 88 ký tự) | đạt / đạt / đạt | chưa thử | đạt / đạt / đạt |
| Câu mẫu dài `;long` (74 ký tự) | đạt / đạt / đạt | chưa thử | đạt / đạt / đạt |
| Câu mẫu `;max` (433 ký tự, Việt + Hàn + Trung + chữ ngoài BMP) | đạt / đạt / đạt | chưa thử | game cắt còn 157 ký tự (253 byte) |

- **Edge:** `tools/e2e/run.ps1 -Phase matrix -Target edge`, 15/15. Không phím nào bị kẹt (`held=` rỗng).
- **skribbl.io:** `tools/e2e/web-game.ps1 -Mode 1|2|3 -List "ddi rwngf ddi|S:ddi rwngf|;ko|;zh|;zhx"`, trong phòng riêng, 15/15. Ô chat vẫn trống cho tới khi Enter.
- **DDNet** (mã nguồn mở, SDL, không anti-cheat; cửa sổ popup không viền 1280×720, máy chủ riêng chỉ nghe 127.0.0.1): `tools/e2e/game-ddnet.ps1`, 15/15. Đọc lại chat từ log của máy chủ.
  - Lần đầu: chữ vào đúng ô chat ở mọi ngôn ngữ, nhưng **Enter không gửi**, vì tiến trình phụ nhấn Enter với scan code 0 mà game SDL đọc scan code. Đã sửa: Enter và Ctrl+V giờ kèm scan code thật.
  - Máy chủ DDNet tắt tiếng người chơi 60 giây nếu chat dưới khoảng 3 giây một câu (chống spam của game, không phải lỗi của tiến trình phụ).
- **Câu dài** (thêm ngày 2026-12-20): Edge so độ dài và SHA-256 của cả câu, 24/24. DDNet nhận nguyên câu 74 và 88 ký tự ở cả 3 cách xuất. Câu 433 ký tự bị chính DDNet cắt còn 157 ký tự đầu (253 byte UTF-8): ô chat của DDNet giới hạn khoảng 255 byte. Tiến trình phụ vẫn gửi đủ, phần thừa do game bỏ. Chưa thử câu dài trên skribbl.io.
- **Cửa sổ chạy quyền admin:** không bắt đầu phiên, khung xem trước báo lý do (bước 5). Đã thử bằng code với Task Manager; chưa thử bấm phím thật.
- **Không thử:** Liên Minh Huyền Thoại, Valorant và game có anti-cheat nặng (ngoài phạm vi cho tới khi được duyệt riêng).

## Đường đi clipboard (cách xuất 2)

`run.ps1 -Phase clipboard -Target edge`. App đã cài đang chạy và nghe clipboard (chế độ "copy hai lần"). Đạt cả hai lần chạy liên tiếp:

| Ca | Kết quả |
|---|---|
| Đối chứng: copy thường hai lần | App hiện ô dịch, nghĩa là app đang nghe thật |
| a0: copy hai lần có cờ của tiến trình phụ | Không hiện ô dịch |
| a: tiến trình phụ dán câu | Đúng chữ, không hiện ô dịch |
| b: bạn copy ngay lúc tiến trình phụ vừa ghi (0 ms) | Bản copy của bạn được giữ; **không nhấn Enter** |
| b: bạn copy sau Enter (150 ms) | Câu đúng đã gửi; bản copy của bạn được giữ, không bị trả đè |
| c: tiến trình phụ bị kill lúc đang chờ trả clipboard | Câu dịch còn lại trên clipboard, vẫn có cờ, app không dịch ngược |

Rủi ro còn lại:
- Nếu tiến trình phụ chết đúng lúc đang chờ, clipboard cũ của bạn bị mất (câu dịch nằm lại).
- Clipboard cũ khi được trả lại cũng mang cờ, nên không vào lịch sử clipboard của Windows.
- Vẫn còn một khe rất ngắn: có thứ ghi clipboard sau lần kiểm tra trước Enter nhưng trước khi game đọc clipboard. Khi đó game có thể dán thứ đó. Muốn chắc chắn tuyệt đối thì dùng cách xuất 1.
