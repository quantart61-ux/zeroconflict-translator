# Vấn đề: gõ thẳng (Ctrl+Shift+G) dịch sai câu bình thường

Ngày 2026-12-20. Nhánh `typing-complete-only`.

Tài liệu này dùng để nhờ các AI khác (GPT, Gemini…) cùng phân tích và đề xuất cách sửa. Đọc hết mục 1–5 trước khi đọc mã.

## 1. Triệu chứng

- **Người dùng thấy gì:** gõ câu tiếng Việt bình thường, có dấu đầy đủ, không viết tắt, mà câu tiếng Anh vẫn sai hoặc vô nghĩa.
- **Mức độ:** đo 30 câu chat thường ngày và chat game (mục 2).
  - 4/30 câu được đánh dấu ● (Enter gửi luôn), và ít nhất 1 trong 4 câu đó vẫn sai.
  - 26/30 câu chỉ là ghép từng từ (○, Enter không gửi gì).

## 2. Kết quả đo (bản dịch tức thời trên máy, không AI)

Cột "Typed" là chuỗi phím Telex do script sinh ra từ câu tiếng Việt chuẩn.

| Dấu | Câu tiếng Việt | Câu tiếng Anh app tạo ra | Từ không có trong từ điển |
|---|---|---|---|
| ○ | tôi đang đi làm | I'm going do | |
| ○ | bạn ăn cơm chưa | you take cơm yet? | cơm |
| ○ | hôm nay trời đẹp quá | today trời nice | trời |
| ○ | mình không hiểu bạn nói gì | I don't understand you nói what? | nói |
| ○ | cho mình hỏi cái này với | give me hỏi cái này | hỏi, cái, này |
| ○ | cảm ơn bạn nhiều nhé | thanks you're many | |
| ○ | xin lỗi mình đến muộn | sorry I come late | |
| ○ | tối nay chơi game không | I nay play game? | nay |
| ● | bạn ở đâu vậy | where are you? | |
| ○ | mình mới về nhà | I'm new recall | |
| ○ | đợi mình một chút nhé | wait for me one chút | chút |
| ○ | tôi muốn đi rừng | I want go jungle | |
| ○ | tôi muốn mua đồ | I want buy items | |
| ○ | đừng đánh lẻ nữa | don't fight quick more | |
| ● | mọi người gom lại mid | everyone group up mid | |
| ○ | đợi bên mình có lại tốc biến rồi hãy giao tranh nhé | wait been I have again flash already nice teamfight | |
| ○ | bot đang bị gank kìa | bot got gank there | |
| ● | ai đi rồng không | who go dragon? | |
| ○ | team mình đang thua rồi | our team losing already | |
| ○ | chơi tốt lắm | play well done | |
| ○ | cẩn thận có người ở bụi | careful have people at bush | |
| ○ | mình hết máu rồi về nhà đây | I'm out of HP already recall here | |
| ○ | để mình cầm rồng cho | easy I cầm dragon | cầm |
| ○ | đánh trụ đi đừng đuổi nữa | fight tower go don't chase more | |
| ● | bạn chơi tướng gì | you play champ what? | |
| ○ | tôi nghĩ chúng ta nên đầu hàng | I nghĩ we nên surrender | nghĩ, nên |
| ○ | trận này khó quá | this game hard | |
| ○ | mình bị lag | I got lag | |
| ○ | ván sau chơi tiếp nhé | game later play tiếp | tiếp |
| ○ | bạn có thể giúp mình không | you have thể help me? | thể |

Ghi chú: ○ nghĩa là Enter không gửi gì. Người dùng chỉ có thể chờ AI (nếu đã bật) hoặc bấm Shift+Enter để gửi nguyên văn tiếng Việt.

## 3. Nguyên nhân (đã kiểm trên mã)

1. **Bản dịch tức thời chỉ là từ điển + vài luật.**
   - Từ điển `crates/ime-core/data/lexicon.vi-en.json` có 432 mục, chia 10 nhóm: người 33, di chuyển 59, đánh nhau 87, bản đồ và game 76, trạng thái 64, hỏi đáp 40, từ nối 8, lịch sự 48, hư từ 15, thời gian 2.
   - Phần ngữ pháp `grammar.rs` có khoảng 11 luật đổi thứ tự từ.
   - Câu tự nhiên luôn có từ ngoài từ điển (cơm, trời, nói, nghĩ, nên…), hoặc có từ nhiều nghĩa.
2. **Mỗi từ chỉ có một nghĩa, và nghiêng về game.**
   - "về nhà" luôn là "recall", "lẻ" luôn là "quick", "mới" luôn là "new", "có" luôn là "have", "cho" luôn là "give", "để" luôn là "easy".
   - Tiếng Việt dựa nhiều vào ngữ cảnh, nên dịch từng từ một nghĩa thì sai.
3. **Dấu ● quá dễ dãi.**
   - Một câu được coi là trọn vẹn (●) nếu mọi từ đều có trong từ điển và có luật phủ, hoặc chỉ có một cụm từ.
   - Ví dụ "bạn chơi tướng gì" ra "you play champ what?" mà vẫn được ●. Enter gửi ngay câu sai, và AI không bao giờ được hỏi, vì AI chỉ được hỏi khi câu là ○ (`session.rs`, `refine_request`).
4. **AI tắt sẵn.**
   - `ai_refine` mặc định là `false` (`src-tauri/src/core/settings.rs`).
   - Máy của người dùng: `direct_typing = true`, `ai_refine = false`. Vì vậy mọi câu chỉ đi qua từ điển.
5. **Kể cả khi bật AI:**
   - AI chỉ được hỏi sau 700 ms ngừng gõ (`REFINE_MS`).
   - Enter trên câu ○ không chờ AI mà từ chối gửi.
   - Ai gõ nhanh rồi Enter ngay sẽ không bao giờ có câu AI.
6. **Từ hai nghĩa Telex/tiếng Anh.**
   - "been" là Telex của "bên", nhưng cũng là từ tiếng Anh, nên bị giữ nguyên là "been".
   - Cơ chế bỏ phiếu theo câu (`translate.rs`, hàm `vote`) xử lý sai khi câu dài.

## 4. Ràng buộc bắt buộc với mọi cách sửa

Đây là các ràng buộc từ `CLAUDE.md`, không được vi phạm:

- **Không can thiệp game:**
  - Không chèn DLL, không đọc bộ nhớ game, không hook đồ hoạ.
  - Tiến trình phụ gõ thẳng không được gọi mạng và không cầm API key.
  - AI được gọi từ app chính qua named pipe, bằng key của chính người dùng (BYOK).
- **Riêng tư:**
  - Chữ chỉ nằm trong RAM, không ghi ra đĩa hay log.
  - Câu gửi cho AI phải đi qua bộ lọc thông tin nhạy cảm, giới hạn 500 ký tự, timeout 5 giây, và được bọc trong `<source_text>`.
- **Enter chỉ gửi đúng câu đang hiện, và chỉ khi câu đáng tin.**
  - Không bao giờ gửi một câu ghép từng từ.
  - Gửi sai còn tệ hơn không gửi.
- **Tốc độ:**
  - Bản dịch tức thời chạy ở mỗi phím gõ, nên phải dưới vài mili-giây.
  - Người chơi muốn gửi trong khoảng 1 giây.
- **Thư viện:** chỉ dùng crate hoặc package uy tín, chính chủ. Mỗi dependency mới phải có lý do rõ ràng.
- **Phạm vi:** app phục vụ mọi ô chat (Discord, Zalo, trình duyệt…), không chỉ game.
- **Ngôn ngữ:** giai đoạn 1 gồm vi, en, zh-CN, zh-TW, ko. Gõ thẳng hiện chỉ dịch Việt → Anh.

## 5. Hướng đã nghĩ tới (cần các AI khác phản biện)

- **A. AI là đường chính, từ điển chỉ là đường tắt.**
  - Chỉ ● cho cụm ngắn đã biết chắc (một cụm từ điển, ví dụ "gg", "đi rừng").
  - Mọi câu khác: hỏi AI ngay khi ngừng gõ khoảng 250–300 ms.
  - Enter trên câu chưa có AI thì chờ AI tối đa khoảng 1,5 giây, rồi mới báo không gửi được.
  - Bật AI mặc định khi người dùng đã có kết nối AI.
  - Câu hỏi: chi phí token, độ trễ, khi mất mạng thì sao?
- **B. Thêm một tầng dịch máy chạy offline trên máy.**
  - Ví dụ một mô hình dịch vi→en nhỏ (dòng OPUS-MT / Marian) chạy bằng ONNX Runtime hoặc CTranslate2, khoảng 80–300 MB, khoảng 100–300 ms trên CPU.
  - Câu hỏi: crate nào đủ uy tín, kích thước bộ cài, chất lượng tiếng lóng game, giấy phép của mô hình.
- **C. Từ điển trở thành bảng thuật ngữ cho AI.**
  - Không dùng từ điển để dịch, mà đưa vào prompt các thuật ngữ game của game đang mở ("về nhà" = recall chỉ khi đang chơi LMHT).
- **D. Mở rộng từ điển và thêm luật.** Mình cho là ngõ cụt: tiếng Việt quá phụ thuộc ngữ cảnh. Cần các AI khác xác nhận hoặc bác bỏ.

## 6. Câu hỏi cho người kiểm chéo

1. Đồng ý hay không với các nguyên nhân ở mục 3? Có nguyên nhân nào mình bỏ sót trong mã không?
2. Nên chọn hướng nào (A/B/C/D, hoặc kết hợp)? Vì sao? Ước lượng độ trễ và chi phí.
3. Tiêu chí ● nên là gì để không bao giờ gửi câu sai mà vẫn đủ nhanh?
4. Enter trên câu chưa có AI nên làm gì: chờ, từ chối, hay gửi tiếng Việt?
5. Nếu chọn B: tên mô hình, giấy phép, crate Rust, kích thước, và chất lượng thực tế với tiếng chat Việt (viết tắt, không dấu, tiếng lóng game). Chỉ dẫn nguồn có thật.
6. Có cách đo chất lượng tự động nào để làm bài thử hồi quy không? Ví dụ bộ câu chuẩn kèm bản dịch mẫu, chấm bằng chrF hoặc COMET, hoặc dùng AI chấm.

## 7. Mã liên quan

| File | Vai trò |
|---|---|
| `crates/ime-core/src/translate.rs` | Bản dịch tức thời: ghép cụm dài nhất, bỏ phiếu Việt/Anh, tiêu chí ● |
| `crates/ime-core/src/grammar.rs` | Khoảng 11 luật đổi thứ tự từ |
| `crates/ime-core/src/lexicon.rs` | Đọc từ điển |
| `crates/ime-core/data/lexicon.vi-en.json` | Từ điển 432 mục |
| `crates/ime-core/src/games.rs`, `crates/ime-core/data/games.vi-en.json` | Từ riêng theo game |
| `crates/ime-core/src/session.rs` | Trạng thái phiên: ●/✦/○, khi nào hỏi AI (`refine_request`) |
| `crates/ime-core/src/telex.rs` | Telex/VNI ra tiếng Việt (phần này chạy đúng) |
| `crates/win-input/src/app.rs` | Hẹn giờ 700 ms hỏi AI, xử lý Enter |
| `src-tauri/src/platform/refine_link.rs` | Pipe nối tiến trình phụ với app |
| `src-tauri/src/outbound.rs` | `refine`: lọc, cache, gọi nhà cung cấp |
| `src-tauri/src/providers/prompt.rs` | Prompt gửi cho LLM |
| `src-tauri/src/core/settings.rs` | `ai_refine` mặc định `false` |

Có thể tạo lại bảng đo ở mục 2 bằng lệnh:

```
cargo run --example try --manifest-path crates/ime-core/Cargo.toml -- "<chuỗi Telex>" …
```
