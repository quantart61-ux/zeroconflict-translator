# Kiến trúc bộ gõ dịch (sản phẩm thật)

Trạng thái: **đã chốt sau kiểm chéo với Gemini** (mục 7 ghi những gì nhận, không nhận, và quyết định cuối). Ngày: 2026-12-20.

## 1. Sản phẩm cần làm gì

- Người chơi gõ tiếng Việt (Telex hoặc không dấu). Câu đã dịch (Anh, Hàn, Trung) hiện ra ngay theo từng phím. Enter gửi câu đó vào ô chat game.
- Thứ tự ưu tiên: an toàn anti-cheat và bảo mật, rồi độ tin cậy, rồi tốc độ, rồi giao diện.
- Ngân sách thời gian:
  - Hiện câu dịch: dưới 16 ms mỗi phím.
  - Gửi câu: dưới 100 ms sau khi nhả Enter.

## 2. Bản thử `poc/win-input` đã chứng minh gì

**Đã chứng minh:**
- Hook bàn phím cấp thấp (chỉ bật trong phiên gõ) cộng 3 cách xuất chữ đưa được tiếng Việt, Hàn, Trung, chữ ngoài BMP và câu dài vào ô nhập Win32 và Chromium.
- Huỷ phiên an toàn: Esc, Pause, đổi cửa sổ, ngừng gõ 30 giây, tắt tiến trình.
- Phải tự làm Telex, vì phiên gõ giữ phím nên bộ gõ hệ thống không thấy phím.
- Phải đợi nhả Enter mới gửi, nếu không game nhận lệnh nhả phím lẻ.
- Tầng dịch nhanh (từ điển + ghép cụm + cả câu "bỏ phiếu" Việt/Anh) chạy dưới 1 ms.

**Chưa biết:**
- Có chạy trong game không (đặc biệt chế độ toàn màn hình exclusive).
- Phản ứng của anti-cheat.
- Lý do Notepad mới của Windows 11 làm hỏng chữ. Nhiều khả năng do script thử: Notepad tự mở thêm tab, nên phím đi lạc. Chưa xác nhận.

**Bài học:** bản thử là để vứt đi. Vá nó mãi là tối ưu cái không tối ưu. Từ đây chỉ chuyển những phần đã đúng sang kiến trúc dưới đây.

## 3. Các quyết định

**D1. Lõi thuần `ime-core` (crate riêng).**
- Gồm: Telex, máy trạng thái phiên gõ, tầng dịch nhanh, bộ nạp từ điển.
- Không Win32, không async, không mạng. Test kỹ bằng unit test.
- App Tauri và mọi cách nhập dùng chung lõi này. Lõi chuyển nguyên từ bản thử sang, không viết lại.

**D2. Nhiều "cửa nhập" sau một interface `InputFrontend`.**
- `QuickBar`: thanh gõ nhanh của app v1. Mặc định, không hook, an toàn tuyệt đối.
- `Composer`: hook cấp thấp kiểu bản thử. Phải tự bật trong Cài đặt và có cảnh báo anti-cheat. Đây là cách "gõ thẳng vào game".
- `TsfTip` *(đã bỏ khỏi lộ trình sau kiểm chéo, xem mục 7)*: bộ gõ đăng ký chính thức với Windows (Text Services Framework). Để ngỏ: chỉ làm khi có chữ ký số và anti-cheat chấp nhận. Lý do: DLL của TSF được Windows nạp vào chính tiến trình game.

**D3. Nhiều "cửa ra" sau `OutputAdapter`.**
- Có 3 cửa: Clipboard (mặc định), SendInput Unicode, WM_CHAR.
- Chọn theo hồ sơ từng game.

**D4. Dịch 2 tầng.**
- `Fast`: chạy đồng bộ, dưới 1 ms, luôn hiện trước.
- `Refine`: AI qua lớp `providers/` sẵn có (BYOK, timeout 5 s, `<source_text>`). Chạy bất đồng bộ, đợi 400 ms sau phím cuối, gắn số revision.
- Kết quả AI chỉ thay câu đang hiện khi revision còn khớp. Enter không bao giờ đợi AI: nó gửi đúng câu đang hiện nếu câu đó là `✦` (AI) hoặc `●` (dịch sẵn trọn vẹn); ở `○` (chỉ ghép từng từ) Enter không gửi gì.

**D5. Dữ liệu ngôn ngữ là dữ liệu, không phải code.**
- Từ điển và mẫu ngữ pháp là file JSON nhúng vào binary.
- Có gói theo game (chọn theo tên file chạy của cửa sổ đang mở; chỉ đọc tên, không đọc bộ nhớ).
- Có từ điển riêng của người chơi, lưu ở `%AppData%`, không chứa lịch sử chat.

**D6. Mẫu ngữ pháp nhẹ trong tầng nhanh**, trước khi cần AI:
- "không/đừng + động từ" → "don't + V";
- danh từ + tính từ → tính từ + danh từ ("máu thấp" → "low HP");
- câu hỏi "... không?" → câu hỏi tiếng Anh.

**D7. Chọn nghĩa ngay khi gõ.** Từ mơ hồ hiện nghĩa khác trên khung xem trước, phím ↑ để đổi.

**D8. Khung xem trước vẽ native**, bằng cửa sổ Win32 layered. Không dùng webview, để không lấy focus và không trễ. Khai báo DPI-aware theo từng màn hình (per-monitor).

**D9. Một tiến trình.** *(Đã đổi sau kiểm chéo: tách thành tiến trình phụ `win-input`, xem mục 7.)*
- Hook và vòng lặp thông điệp native chạy trên một luồng riêng; nói chuyện với phần Tauri qua channel.
- Hàm callback của hook không bao giờ chờ.

**D10. Test 3 lớp:**
- unit test cho lõi;
- test thật trên Windows: script nằm trong repo, đích là Edge và một form WinForms;
- checklist thử trong game, do người dùng tự quyết.

## 4. Không làm

- DLL injection, đọc bộ nhớ game, driver, chụp màn hình liên tục.
- Đi đường chat riêng của nhà phát hành (Riot XMPP).
- Làm TSF trước khi có chữ ký số.

## 5. Câu hỏi cần kiểm chéo

1. Với sản phẩm đại chúng: hook cấp thấp hay bộ gõ TSF? Hay giữ cả hai sau một interface như D2?
2. Chế độ toàn màn hình exclusive: có cách nào hiện câu xem trước mà không đụng vào game không?
3. Tầng nhanh dùng từ điển + mẫu câu đã đủ chưa? Hay nên dùng một model dịch nhỏ chạy trên máy (ONNX, vài chục MB)?
4. Có thiếu rủi ro kiến trúc nào sẽ bắt làm lại sau này không?
5. Thứ tự làm ở mục 6 đã hợp lý chưa?

## 6. Lộ trình

1. **Workspace Cargo:**
   - `crates/ime-core`: chuyển `telex`, `translate`, `lexicon`, `session` từ bản thử sang.
   - `crates/win-input`: hook, xuất chữ, khung xem trước, theo dõi đổi cửa sổ.
   - Bản thử chỉ còn là một binary mỏng gọi hai crate này.
   - Script thử thật chuyển vào `tools/e2e/`.
2. Từ điển thành file JSON. Thêm mẫu ngữ pháp (D6) và chọn nghĩa (D7).
3. Gắn vào app Tauri: `QuickBar` dùng `ime-core`; `Composer` để người dùng tự bật. Lúc đó sửa `CLAUDE.md` mục 7, vì ngoại lệ hiện chỉ cho thư mục `poc/`.
4. Tầng `Refine` dùng `providers/` sẵn có.
5. Hồ sơ theo game và gói từ.

## 7. Kết quả kiểm chéo (Gemini, 2026-12-20) và quyết định cuối

**Nhận:**

| Góp ý | Quyết định |
|---|---|
| TSF làm bộ gõ thật tốn công gấp nhiều lần, và Windows nạp DLL vào chính tiến trình game | Bỏ `TsfTip` khỏi lộ trình. Interface `InputFrontend` vẫn mở cho sau này. |
| Toàn màn hình exclusive thật: không có cách vẽ đè mà không đụng vào game | Hướng dẫn dùng chế độ borderless. **Thêm (ý của mình):** dò chế độ này bằng `SHQueryUserNotificationState`, chỉ hỏi Windows chứ không đụng game. Khi dò thấy thì không mở phiên gõ mù: bíp cảnh báo và chuyển sang QuickBar. |
| Không chạy model ONNX theo từng phím | Đồng ý. Tầng nhanh chỉ dùng từ điển + mẫu câu. Model cục bộ (nếu có) chỉ chạy một lần khi ngừng gõ, như tầng AI. |
| Từ điển nhúng cứng thì chậm cập nhật | Từ điển là JSON nhúng sẵn, có thể ghi đè bằng gói trong `%AppData%`. |
| Phím ↑ đụng phím lịch sử chat của game | Dời D7 (chọn nghĩa) đến sau khi thử trong game; phím sẽ cấu hình được. |
| Thứ tự làm | Làm đầu-cuối sớm, hồ sơ theo game trước tầng AI: **(1) lõi + win-input, (2) gắn vào app, (3) từ điển nền + mẫu câu, (4) hồ sơ theo game, (5) tầng AI**. |
| Phím tắt có thể đụng phím game | Phím tắt cấu hình được. Mặc định đổi sang `Ctrl+Shift`, vì `Ctrl+Alt` trùng phím AltGr trên bàn phím Đức, Ba Lan… |

**Sửa lại góp ý của Gemini:**
- **Kẹt phím:** Gemini lo trạng thái phím bị lệch. Thiết kế hiện tại đã loại bỏ việc này bằng một bất biến:
  - không bao giờ giữ lại phím nhả của một phím mà lúc nhấn đã tới game;
  - không bao giờ giữ phím Shift, Ctrl, Alt.

  Game có thể nhận một lệnh nhả thừa (vô hại), nhưng không bao giờ thiếu lệnh nhả, nên không thể kẹt phím. Phần quyết định của hook sẽ được tách thành hàm thuần để unit test chứng minh bất biến này.
- **Bố cục bàn phím (HKL) bị game ép:** nếu game ép bàn phím kiểu Mỹ thì chính game cũng gõ ra ký tự kiểu Mỹ. Cách đọc theo cửa sổ đích vẫn khớp với điều người chơi thấy trong game. Thêm tuỳ chọn ghi đè trong hồ sơ game cho trường hợp hiếm.

**Hướng tốt hơn cả hai đề xuất (D9 đổi):** Gemini nói nên tách hook khỏi vòng đời của Tauri. Mình chọn tách thành **tiến trình phụ native riêng (`win-input`)**:
- **Tiến trình phụ:** giữ hook, khung xem trước, xuất chữ và tầng dịch nhanh. Đường đi phím → xem trước → gửi nằm trọn trong nó, không qua IPC, nên không thêm độ trễ.
- **App Tauri:** giữ cài đặt, tầng AI và providers. Hai bên nói chuyện qua named pipe.
- **Lợi ích:**
  - WebView2 treo hay khởi động lại cũng không làm treo bàn phím.
  - Tiến trình phụ chết thì Windows tự gỡ hook, đúng nguyên tắc "lỗi thì trả bàn phím".
  - Tiến trình phụ còn sống mà vòng lặp bị treo: một luồng canh riêng (`watchdog.rs`) gỡ hook sau 300 ms và tự thoát (mã 5) sau 800 ms. Hàng đợi phím có giới hạn 128; đầy thì thôi giữ phím và huỷ phiên. Không bao giờ tự gửi Enter hay gửi dở câu.
  - Game chạy quyền admin: Windows (UIPI) lặng lẽ bỏ mọi phím mình gửi, `SendInput` vẫn báo thành công. Lúc bấm phím tắt, `elevation.rs` gửi một tin nhắn mang tên riêng của mình tới cửa sổ game: Windows từ chối (`ERROR_ACCESS_DENIED`) thì không bắt đầu phiên và báo trên khung xem trước. Không mở tiến trình game.
  - Xuất chữ: Enter và Ctrl+V do tiến trình phụ nhấn đều kèm scan code thật (`MapVirtualKeyW`). Game dùng SDL, raw input hay DirectInput đọc scan code và bỏ qua phím có scan code 0. Đã thử thật trên DDNet; bảng kết quả ở `docs/DIRECT_TYPING_COMPATIBILITY.md`.
  - Anti-cheat chỉ thấy một file exe nhỏ, dễ ký số.
  - Đây chính là cấu trúc bản thử đang có, nên chuyển lên chứ không phải viết lại.

**Không nhận:** không có điểm nào sai hẳn; các điểm trên đã được điều chỉnh.

**Lộ trình bước 1 (đang làm):**
1. `crates/ime-core` thuần: Telex, phiên gõ, dịch nhanh, từ điển JSON.
2. Phần quyết định của hook thành hàm thuần, có test bất biến.
3. DPI theo từng màn hình.
4. Phím tắt `Ctrl+Shift`.
5. Dò toàn màn hình exclusive.
6. Script thử thật vào `tools/e2e/`.

## 8. Tiến độ

| Bước | Trạng thái |
|---|---|
| 1. Lõi `ime-core`, `win-input`, script thử thật | Xong (2026-12-20) |
| 2. Gắn vào app | Xong (2026-12-20). Chi tiết bên dưới. |
| 3. Từ điển nền + mẫu câu (D6) | Xong (2026-12-20). Chọn nghĩa (D7) dời lại, xem bên dưới. |
| 4. Hồ sơ theo game | Xong (2026-12-20). Chi tiết bên dưới. |
| 5. Tầng AI làm mượt câu | Xong (2026-12-20). Chi tiết bên dưới. |

Bước 2 gồm:
- **Thanh gõ nhanh:** dịch offline theo từng phím. Enter gửi câu đang hiện khi hiểu hết mọi từ; Shift+Enter dùng AI.
- **Gõ thẳng vào game:** bật trong Cài đặt, tắt sẵn. Chính file exe của app chạy lại với `--direct-typing` làm tiến trình phụ, nên chỉ có một exe để ký số.
- **Báo lý do khi dừng:** tiến trình phụ trả mã thoát; app hiện toast giải thích và ghi lỗi trong Cài đặt.

Đổi so với D9: không nối tiến trình phụ với app bằng named pipe. Hiện chưa cần, vì tiến trình phụ tự đủ cho tầng nhanh. Named pipe đã thêm ở bước 5 (tầng AI).

Bước 3 gồm:
- **Từ điển:** 421 mục (trước là 316), mỗi mục có thể gắn loại từ: đại từ, người, vật, động từ, tính từ, trạng thái, không, chưa, đang, của, với/cho, đâu, từ hỏi.
- **Mẫu câu** (`crates/ime-core/src/grammar.rs`, bảng ở đầu file):
  - "máu thấp" → "low HP"; "đồ của tôi" → "my items"; "giết nó" → "kill them";
  - "nó đang đến" → "they're coming"; "tôi không đi" → "I don't go";
  - "xong chưa" → "done yet?"; "đi không" → "go?";
  - "đồng đội của bạn đâu" → "where is your teammate?"; "cứu tôi với" → "help me".
- **Quy tắc an toàn:**
  - Quy tắc chỉ chạy trong một vế câu (dấu câu ngắt vế).
  - Quy tắc chỉ áp lên từ có trong từ điển: gặp từ lạ hay con số thì mọi quy tắc dừng lại, không đoán.
  - Câu chủ yếu là tiếng Anh thì không áp mẫu nào.
- **D7 (chọn nghĩa) dời lại:** cần hồ sơ theo game (bước 4) để chọn phím không đụng phím lịch sử chat của game.

Bước 4 gồm:
- **Dữ liệu:** `crates/ime-core/data/games.vi-en.json`, mỗi game một danh sách từ riêng, chồng lên từ điển chung.
  - Lúc tra, từ của game được thử trước ở mọi độ dài cụm, rồi mới tới từ điển chung. Ví dụ trong PUBG, "cứu tôi" → "revive me".
  - Có 6 game: LoL, Valorant, CS2, PUBG, Dota 2, skribbl.io.
- **Nhận diện game:**
  - Game trên máy: theo tên file chạy, lấy từ danh sách tiến trình của Windows (snapshot ToolHelp). App **không mở handle vào tiến trình game**, vì anti-cheat cấp nhân ghi lại và chặn việc mở handle đó.
  - Game trên web: theo tiêu đề cửa sổ.
  - Code nằm trong crate nhỏ `crates/window-identity`, dùng chung cho app và tiến trình phụ. Nhờ vậy app không phải kéo code của tiến trình phụ (`win-input`) vào.
- **Nơi dùng:**
  - Tiến trình phụ nhận diện lúc bắt đầu phiên gõ, và hiện tên game trên khung xem trước.
  - Thanh gõ Ctrl+Alt+T nhận diện từ cửa sổ đứng sau thanh lúc mở, và hiện tên game cạnh câu dịch nhanh.

Bước 5 gồm:
- **Khi nào hỏi AI:** chỉ khi câu dịch nhanh còn từ chưa có trong từ điển. Câu hiểu hết thì không gọi API, không tốn lượt. Hỏi sau 400 ms kể từ phím cuối; mỗi phím mới huỷ lần chờ.
- **Số revision:** mỗi lần hỏi gắn số revision của câu. Câu trả lời chỉ thay câu đang hiện khi số này còn khớp, nên câu AI trả muộn không bao giờ đè lên chữ gõ sau.
- **Enter không đợi AI:** Enter gửi đúng câu đang hiện khi câu đó là `✦` (câu AI) hoặc `●` (câu dịch nhanh đã được chứng minh trọn vẹn: một cụm có sẵn, hoặc mọi từ thuộc một mẫu ngữ pháp). Ở `○` Enter không gửi, khung xem trước ghi lý do.
- **Thanh gõ nhanh:** lệnh `quick_input_refine`, dùng chung bộ lọc, bộ nhớ đệm RAM, timeout 5 s và chuyển kết nối với Enter. Vì vậy Enter trên cùng câu lấy lại từ bộ nhớ đệm, không gọi API lần hai.
- **Gõ thẳng vào game:** tiến trình phụ không cầm key, không gọi mạng.
  - Nó gửi câu tiếng Việt qua named pipe do app đặt tên, và app gọi AI.
  - Pipe: một instance, `FILE_FLAG_FIRST_PIPE_INSTANCE`, chặn máy khác.
  - Hai đầu kiểm tra nhau bằng process id: tiến trình phụ chỉ nhận app đã khởi chạy nó; app chỉ nhận đúng tiến trình phụ của mình.
  - Hook bàn phím không đụng tới pipe: pipe chạy trên luồng riêng, câu trả lời về vòng lặp thông điệp bằng `PostMessage`.
- **Báo lý do:** AI lỗi (hết lượt, timeout, sai key…) thì khung xem trước và thanh gõ ghi rõ lý do. Câu dịch nhanh vẫn hiện, nhưng nếu nó là `○` thì Enter vẫn không gửi.
- **Tắt được:** "Hỏi AI khi có từ lạ" trong Cài đặt → Ngôn ngữ (tắt sẵn từ 2026-12-20: đây là tính năng của bản 2, mỗi lần ngừng gõ có từ lạ tốn một lượt API). Tắt thì chỉ còn tầng nhanh; Shift+Enter ở thanh gõ vẫn dịch bằng AI.
- **Chưa làm:**
  - Gửi tên game nhận được làm ngữ cảnh cho AI: cần đưa tên game vào khoá cache.
  - Từ điển riêng của người chơi (D5).
  - Chọn nghĩa (D7).
