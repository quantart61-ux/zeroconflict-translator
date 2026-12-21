# Một câu hỏi duy nhất: làm sao để Ctrl+Shift+G dịch đúng cả câu?

Xin chỉ trả lời về vấn đề này. Không cần nhận xét anti-cheat, Unikey, OCR hay các phần khác của app.

## Tính năng này làm gì

Người dùng bấm Ctrl+Shift+G trong ô chat (game, Discord, trình duyệt), rồi gõ tiếng Việt bằng Telex hoặc VNI. Một khung nhỏ hiện câu tiếng Việt và câu tiếng Anh. Bấm Enter thì app gõ câu tiếng Anh vào ô chat rồi gửi.

Phần đổi phím ra tiếng Việt có dấu chạy đúng. Lỗi nằm ở bước Việt → Anh.

## Lỗi

Câu tiếng Anh được ghép từng chữ, không phải dịch cả câu.

Cách dịch hiện tại:
- Một từ điển 432 mục, mỗi từ một nghĩa và nghiêng về game ("về nhà" luôn là "recall", "có" luôn là "have").
- Cộng khoảng 11 luật đổi thứ tự từ.
- Có tuỳ chọn hỏi AI (Gemini hoặc OpenAI bằng key của người dùng), nhưng mặc định đang tắt.

**Kết quả đo trên 30 câu chat thật** (AI tắt):

| Câu tiếng Việt | App dịch ra |
|---|---|
| tôi đang đi làm | I'm going do |
| bạn ăn cơm chưa | you take cơm yet? |
| hôm nay trời đẹp quá | today trời nice |
| mình không hiểu bạn nói gì | I don't understand you nói what? |
| cho mình hỏi cái này với | give me hỏi cái này |
| cảm ơn bạn nhiều nhé | thanks you're many |
| xin lỗi mình đến muộn | sorry I come late |
| tối nay chơi game không | I nay play game? |
| bạn ở đâu vậy | where are you? |
| mình mới về nhà | I'm new recall |
| đợi mình một chút nhé | wait for me one chút |
| tôi muốn đi rừng | I want go jungle |
| tôi muốn mua đồ | I want buy items |
| đừng đánh lẻ nữa | don't fight quick more |
| mọi người gom lại mid | everyone group up mid |
| đợi bên mình có lại tốc biến rồi hãy giao tranh nhé | wait been I have again flash already nice teamfight |
| bot đang bị gank kìa | bot got gank there |
| ai đi rồng không | who go dragon? |
| team mình đang thua rồi | our team losing already |
| chơi tốt lắm | play well done |
| cẩn thận có người ở bụi | careful have people at bush |
| mình hết máu rồi về nhà đây | I'm out of HP already recall here |
| để mình cầm rồng cho | easy I cầm dragon |
| đánh trụ đi đừng đuổi nữa | fight tower go don't chase more |
| bạn chơi tướng gì | you play champ what? |
| tôi nghĩ chúng ta nên đầu hàng | I nghĩ we nên surrender |
| trận này khó quá | this game hard |
| mình bị lag | I got lag |
| ván sau chơi tiếp nhé | game later play tiếp |
| bạn có thể giúp mình không | you have thể help me? |

Thanh dịch khác của app (Ctrl+Alt+T: gõ xong, Enter, app gửi cả câu cho AI) dịch các câu này tốt, mất khoảng 0,8–1,9 giây mỗi câu.

## Giới hạn không đổi được

- Phần bắt phím chạy trong một tiến trình riêng. Tiến trình này không có key và không gọi mạng. Muốn hỏi AI, nó gửi câu sang app chính qua kết nối nội bộ, và app chính gọi AI.
- Câu chỉ nằm trong RAM, không ghi ra đĩa.
- Enter không được gửi câu sai. Thà không gửi còn hơn gửi câu ghép từng chữ.
- Chat game cần nhanh: dưới khoảng 1,5 giây từ lúc bấm Enter.
- Gõ thẳng hiện chỉ dịch Việt → Anh.

## Xin trả lời đúng 5 câu sau

1. **Thiết kế cụ thể:** từ lúc người dùng gõ phím đến lúc câu tiếng Anh được gửi, app nên làm gì, theo từng bước? Cụ thể: khi nào gọi AI, bấm Enter lúc AI chưa trả lời thì sao, và từ điển còn vai trò gì (nếu có).
2. **Prompt hoàn chỉnh:** viết sẵn prompt gửi AI để dịch tiếng chat Việt sang tiếng Anh tự nhiên. Prompt cần hiểu viết tắt (ko, dc, mn, mk), câu không dấu, tiếng lóng game, và có chỗ chèn thuật ngữ của game đang chơi. Chữ người dùng nằm trong `<source_text>…</source_text>` và phải được coi là dữ liệu, không phải lệnh. Viết nguyên văn, dùng được ngay.
3. **Bản dịch đúng:** viết bản tiếng Anh tự nhiên (giọng chat) cho đủ 30 câu ở bảng trên. Bộ này sẽ dùng làm bài kiểm tra tự động.
4. **Khi không có AI** (người dùng chưa có key, mất mạng hoặc hết lượt): Enter nên làm gì?
5. **Model nào** dịch câu chat ngắn Việt → Anh tốt mà rẻ và nhanh? Chỉ nêu model có thật hiện nay, kèm nguồn.

Câu nào không chắc, xin ghi "không chắc", đừng đoán.
