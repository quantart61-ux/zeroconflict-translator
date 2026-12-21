# Pha T: đối chiếu báo cáo vấn đề mở (2026-12-21)

Nguồn: `docs/BAO_CAO_GUI_GPT_2026-12-21.md`. Mỗi mục được đối chiếu với mã hiện tại rồi xếp vào một trong ba nhóm: **đã sửa**, **hoãn (có lý do)**, **không còn phù hợp**. Một mục chỉ được ghi "đã sửa" khi có bằng chứng chạy thật: test, số đo hoặc lần chạy trên app.

Quy ước bằng chứng:
- **unit**: test tự động trong `cargo test`.
- **e2e**: chạy trên app thật (bản debug riêng, kết nối Mock), phím, clipboard và cửa sổ thật.
- **cài thật**: bản phát hành cài trên máy người dùng, với nhà cung cấp AI thật.

## 1. Vấn đề chính: gõ thẳng (Ctrl+Shift+G) dịch từng chữ

| Mục | Trạng thái | Bằng chứng |
|---|---|---|
| 1.1–1.2 Câu ghép từng chữ, chỉ 3/30 câu gửi được | **Đã sửa** (commit af40791) | unit `tests/chat_reference.rs`: 30 câu mẫu; chỉ câu khớp đúng bản chuẩn mới được đánh dấu "gửi ngay". e2e `tools/e2e/direct-typing-ai.ps1` 7/7. Cài thật với Gemini: 18/20 câu gửi trong 0,7–1,5 s. |
| 1.3 #1–#3 Từ điển một nghĩa, dấu ● dễ dãi | **Đã sửa** | ● chỉ còn cho câu là đúng một cụm trong từ điển (`translate.rs`, `sentence_complete`). Test `two_phrases_are_never_complete`, `longer_sentences_go_to_the_ai_even_when_a_rule_matched`. |
| 1.3 #4 AI tắt sẵn | **Đã sửa** | Gõ thẳng luôn hỏi AI khi có kết nối (`outbound::refine_in`). Không sửa file cài đặt của người dùng. |
| 1.3 #5 Hỏi AI sau 700 ms, Enter từ chối ngay | **Đã sửa** | Hỏi sau 350 ms. Enter chờ tối đa 3 s rồi gửi câu AI của đúng phiên bản câu đó. Test `enter_waits_for_the_ai_and_sends_its_sentence`, `enter_wait_times_out_and_sends_nothing`, `editing_while_enter_waits_never_sends_the_old_or_new_sentence`. |
| 1.3 #6 "been" (Telex của "bên") bị giữ là chữ Anh | **Không còn phù hợp** | Câu gửi cho AI là phần tiếng Việt, đã đúng: `ddowij been minhf…` thành "đợi bên mình…" (`cargo run --example try`). Bản ghép từng chữ còn chứa "been" nhưng không bao giờ được gửi. |
| Câu đầu tiên sau khi bắt đầu phiên chậm hơn 1,5 s | **Đã sửa** | Mở sẵn kết nối HTTPS khi phiên bắt đầu. Cài thật: trước khi sửa câu đầu không gửi được; sau khi sửa câu đầu gửi sau 1,0 s. |
| Enter chờ 1,5 s là quá ngắn với kết nối thật | **Đã sửa: nâng lên 3 s** | Pha T5 với kết nối OmniRoute của người dùng: copy mất 2,5–2,9 s. Với mức chờ 1,5 s thì 0/2 câu gõ thẳng được gửi; sau khi nâng lên 3 s thì 2/2 câu được gửi, sau 2,0 và 2,5 s. AI trả lời chậm hơn 3 s thì vẫn không gửi, và khung xem trước báo lý do (quy tắc 7a). |
| 1.6 Đếm số lượt AI trong phiên | **Hoãn** | Là tính năng mới, nằm ngoài phạm vi Pha T. |

## 2. Các vấn đề khác

| # | Mục | Mức | Trạng thái | Lý do và bằng chứng |
|---|---|---|---|---|
| 2.1 | Mục "Đóng khung chọn vùng" trên menu khay không bấm được khi khung phủ cả taskbar | Thấp | **Hoãn** | Bốn đường thoát phía Rust vẫn chạy: e2e `region-picker.ps1` 7/7. Muốn sửa phải đổi vùng phủ của khung chọn, mà thay đổi đó không cần cho việc nghiệm thu. |
| 2.2 | Gõ thẳng khi Unikey/EVKey đang bật | Trung bình | **Đã kiểm, không có xung đột** | Người dùng cho phép tải Unikey 4.6 RC2 64-bit (build 230919, unikey.org, 721 KB, chữ ký số hợp lệ của Phạm Kim Long). Chạy bản giải nén, không cài. Unikey mở lên ở chế độ tiếng Anh, nên test bấm Ctrl+Shift để chuyển sang tiếng Việt. Ca đối chứng gõ Telex ngoài phiên ra chữ có dấu, chứng tỏ Unikey đang hoạt động. `direct-typing-ai.ps1` được chạy hai lần: (a) mở Unikey sau tiến trình phụ, (b) mở Unikey trước app. Cả hai lần 7/7 (trên bản debug có mức chờ Enter 1,5 s, chưa chạy lại với mức 3 s): câu gửi đúng, phím không lọt ra ngoài, Esc thoát sạch. Lý do không xung đột: hook bàn phím của phiên gõ thẳng được cài khi phiên bắt đầu, nên mới hơn hook của Unikey và nhận phím trước (suy luận từ thứ tự cài hook, chưa đo trực tiếp). Chữ gõ ra là ký tự Unicode, Unikey bỏ qua. Xong thì tắt Unikey theo pid và xoá thư mục thử; không còn khoá Run hay lối tắt khởi động nào. EVKey chưa thử. |
| 2.3 | Khoá cache không có game hay nhà cung cấp | Thấp | **Đã sửa** | Game nằm trong khoá: unit `game_context_is_part_of_the_key`. Cache được xoá khi đổi kết nối, ngôn ngữ hoặc game (`commands.rs`, có từ trước). |
| 2.4 | Khung xem trước gõ thẳng chỉ có tiếng Việt | Thấp | **Không còn phù hợp** | Gõ thẳng chỉ bật được khi ngôn ngữ của người dùng là tiếng Việt (`Lang::direct_typing_supported`). |
| 2.5 | Game cắt câu dài (DDNet khoảng 255 byte) | Thấp | **Hoãn** | App không có dữ liệu giới hạn của từng game; câu chat thường ngắn hơn nhiều. |
| 2.6 | Chuỗi tạm của khung xem trước không được ghi 0 | Thấp | **Hoãn (giới hạn đã biết)** | Chỉ nằm trong RAM. Câu chính, câu AI và clipboard thì có ghi 0. |
| 2.7 | Khe vài micro-giây khi kiểm tra số thứ tự clipboard | Rất thấp | **Rủi ro chấp nhận** | Windows chỉ đổi số khi đóng clipboard, nên không đọc sớm hơn được. |
| 2.8 | OCR tiếng Trung/Hàn chưa thử | Trung bình | **Đã kiểm; sửa một lỗi, còn một lỗi** | Người dùng cho phép cài ba gói OCR của Windows (zh-CN, zh-TW, ko-KR). **Lỗi:** khi máy có nhiều gói OCR, gói tiếng Trung có thể đọc chữ Hàn thành các nét rời (丿卜丿卜…), và cách chấm điểm của app chọn chuỗi đó. **Sửa:** nét rời không được tính điểm (`ocr_score`). Đo trên 720 ảnh (60 câu, 6 cỡ chữ, nền sáng và nền tối; 676 ảnh có ít nhất một gói đọc ra chữ): chọn sai ngôn ngữ giảm từ 20 xuống 5. Số này coi giản thể và phồn thể là một. Bộ câu thứ hai (323 ảnh) giảm từ 7 xuống 2, nhưng không phải tập kiểm chứng độc lập: cả hai bộ đều đã được xem khi chọn cách sửa. e2e: ca chữ Hàn cỡ lớn trượt trên bản cũ, qua trên bản sửa. **Lỗi còn lại của app (đã sửa 2026-12-22, `region.rs::pick_reading`; ca e2e phồn thể nay không cho sai chữ nào):** chữ phồn thể thường được đọc bằng gói giản thể vì hai gói bằng điểm, nên 裡 thành 裎, trong khi gói phồn thể đọc đúng. Ca e2e cho phép sai một chữ nên không bắt được lỗi này. **Giới hạn của bộ OCR Windows:** gói tiếng Hàn đôi khi sai một chữ (차 thành 자), và câu chỉ có một chữ (네, 好) thường không đọc được. |
| 2.9 | Bộ cài chưa ký số, chưa có tự cập nhật | Trung bình | **Hoãn: người dùng quyết** | Ký số có phí. |
| 2.10 | Gõ thẳng trong game có anti-cheat cấp nhân | Cao | **Rủi ro do người dùng quyết** | App cảnh báo hai lần trước khi bật. Mã không thể giảm rủi ro này mà không lách anti-cheat, và lách anti-cheat là việc bị cấm. |
| 2.11 | Mã chưa theo `rustfmt` | Thấp | **Hoãn** | 421 khối thay đổi, không đổi hành vi. Làm một commit riêng sau Pha T để không lẫn với các bản sửa. |

## 3. Lỗi mới tìm ra trong Pha T

| Lỗi | Hậu quả | Trạng thái | Bằng chứng |
|---|---|---|---|
| Ở chế độ copy một lần, mỗi lần copy bị dịch **hai lần** khi chương trình ghi clipboard hai lượt (OleSetClipboard rồi OleFlushClipboard). Lượt ghi thứ hai đến trong lúc app đang chờ clipboard hết bận, nên bị xử lý trễ và trông như một lần copy mới. | Tốn gấp đôi lượt API. Ở chế độ copy hai lần, một lần Ctrl+C có thể bị coi là copy hai lần. | **Đã sửa** | Sau khi đọc, app ghi nhận số thứ tự clipboard hiện tại (`clipboard.rs`). Chế độ copy một lần gộp các lượt ghi cách nhau dưới 40 ms (`double_copy.rs`, unit `single_copy_counts_a_burst_once_but_a_real_second_copy_again`). Đo bằng `tools/e2e/soak.ps1`: 30 lần copy, trước khi sửa 60 lượt gọi, sau khi sửa 30. Chế độ copy hai lần: 30 lần copy một lần thì 0 lượt dịch. |

## 4. Phần trước đây chưa có test

| Phần | Trạng thái | Bằng chứng |
|---|---|---|
| OCR từ đầu đến cuối | **Đã có test tự động** | e2e `run-all.ps1`: một lần bấm phím tắt thì đọc đúng "Where is the nearest train station?" và hiện popup sau khoảng 0,1 s; game vẫn giữ focus. |
| Chạy dài (rò rỉ bộ nhớ) | **Đã đo, qua** | `tools/e2e/soak.ps1`, chạy trọn 30 phút, mỗi 2 s copy một dòng mới, không ai dùng máy: 888 lần copy, đúng 888 lượt gọi nhà cung cấp. Bộ nhớ riêng của app: 9,1 MB ở phút 5, 9,0 MB ở phút 30. Số handle 419 xuống 417, số thread 26–30. Thêm một lần 8 phút với nhịp 0,5 s: 918 lần copy, bộ nhớ không tăng. Hai lần chạy trước đó bị dừng giữa chừng (sau 676 và 471 lần copy) khi người dùng đang thao tác với app trên máy. Lần chạy không ai đụng vào thì không bị dừng. Nguyên nhân hai lần dừng chưa được chứng minh. |
| Gọi nhà cung cấp thật | **Đo tay** | Gemini thật trên bản đã cài (mục 1). Không đưa vào CI vì cần khoá và tốn tiền. |
| DPI cao | **Một cấu hình** | Mọi e2e chạy ở 200% (2880×1800, 192 DPI). Chưa thử nhiều màn hình. |
| Nhiều màn hình, Windows 10 | **Hoãn** | Không có thiết bị. Windows 10 có thể thử trong VirtualBox sau. |
| Bấm menu khay và các trang Cài đặt | **Hoãn** | Mới kiểm ở mức lệnh và quyền. |
| Cài và gỡ bộ cài NSIS | **Đã thử (mục 5)** | |

## 5. Kiểm tra hồi quy (T4) và kiểm tra bản cài (T5)

### T4: kiểm tra hồi quy (2026-12-21, sau mọi bản sửa)

| Bộ | Kết quả |
|---|---|
| App `src-tauri` (unit, property, hợp đồng HTTP, luật bảo mật) | 196/196 (sau bản sửa OCR) |
| `ime-core` | 93/93 |
| `win-input` | 19/19 |
| `window-identity` | 2/2 |
| Giao diện (vitest), `tsc` + `vite build` | 24/24, sạch |
| Clippy `-D warnings` (4 crate) | sạch |
| `npm audit`, `cargo audit` (4 crate) | 0 lỗ hổng |
| e2e `run-all.ps1` (gồm OCR 4 ngôn ngữ và 7 ca khung chọn vùng) | 25/25 (sau bản sửa OCR) |
| e2e copy hai lần: copy một lần không dịch | 30 lần copy, 0 lượt dịch |
| e2e `direct-typing-ai.ps1` | 7/7 trên bản trước khi đổi mức chờ Enter. **Không chạy lại** sau khi đổi, vì app đã cài đang giữ Ctrl+Shift+G. Thay vào đó, gõ thẳng được kiểm trên bản cài thật (T5). Mức chờ mới có unit test trong `session.rs`. |
| CI trên GitHub (commit 22ff392 và 4d35db5) | xanh: Rust tests + lint, frontend, cargo audit |

### T5: kiểm tra bản cài (`tools/e2e/installed-check.ps1`)

Bộ cài: `ZeroConflict Translator_0.1.0_x64-setup.exe`, 2,03 MB, SHA-256 `685FC3C5…F330B`. Cài đè lên bản đang dùng: mã thoát 0, cài đặt của người dùng giữ nguyên (so hash; bản sao lưu ở `Downloads\zc-config-backup-20261221-192132`).

Cài đặt và kết nối thật của người dùng: copy hai lần, OmniRoute (OpenAI-compatible, `localhost:20128`), gõ thẳng VNI, tự dán.

| Ca | Kết quả |
|---|---|
| Chỉ một bản chạy; chạy bằng tài khoản người dùng; tiến trình phụ chạy vì gõ thẳng đang bật | PASS |
| Mở lần thứ hai thì tự thoát, bản đầu vẫn chạy | PASS |
| Copy một lần thì không dịch (chế độ copy hai lần) | PASS |
| Copy hai lần thì hiện bản dịch thật | PASS, 2,9 s: "Bạn đợi mình ở lối vào được không? Cổng 9700." |
| Popup không lấy focus | PASS |
| Thanh nhập nhanh: có focus, Enter dán bản dịch vào ô chat, trả lại focus | PASS: "where are you?" sau 1,1 s |
| Gõ thẳng VNI gửi câu tiếng Anh | PASS 2/2: "What champion are you playing?" (2,5 s), "everyone group up mid" (2,0 s) |
| **Tổng** | **12/12** |

Gỡ cài đặt im lặng (`uninstall.exe /S`): mã thoát 0. File chạy, tiến trình, khoá gỡ cài đặt trong registry và lối tắt Start menu đều bị xoá. Cài đặt và key mã hoá được giữ lại (so hash). Cài lại: app chạy với đúng cài đặt cũ.

**Chưa kiểm ở T5:**
- **Dịch vùng màn hình trên bản cài:** người dùng chưa chọn vùng nào; đã có e2e.
- **EVKey:** chưa thử. Unikey và OCR tiếng Trung/Hàn đã kiểm sau đó (mục 2.2, 2.8).
- **Cài lại sau bản sửa OCR:** bộ cài SHA-256 `C699C6FE…32B6EB`, `installed-check.ps1` 12/12, cài đặt giữ nguyên. Copy lần này mất 3,4 s.
- **Chạy dài 30 phút liền:** xem mục 4.
