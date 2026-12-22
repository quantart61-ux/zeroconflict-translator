# ZeroConflict Translator: hướng dẫn chi tiết

[Giới thiệu (tiếng Việt)](../README.vi.md) · [English](../README.md)

Gõ tiếng mình, gửi tiếng họ. App dịch tức thì trên Windows, dùng được trong mọi ứng dụng: chat, trình duyệt, tài liệu hay game. Bạn đọc tin nhắn tiếng nước ngoài và trả lời bằng tiếng của họ, trong khi chỉ cần đọc và gõ tiếng Việt.

Ngôn ngữ hỗ trợ: Tiếng Việt, English, 简体中文, 繁體中文, 한국어.

**An toàn cho tài khoản game:** app không chèn mã vào game, không đọc bộ nhớ game, không chụp màn hình liên tục (phím dịch vùng chỉ chụp một lần đúng khung bạn chọn, rồi xóa ngay). Ngoài ra app chỉ làm việc với clipboard (Ctrl+C / Ctrl+V) và một cửa sổ nhỏ của chính nó.

## Cách dùng

### Đọc tin nhắn của người khác

**Cách 1: copy hai lần.** Dùng được ở Discord, Steam, trình duyệt và các game cho bôi đen chữ trong khung chat.

1. Bôi đen tin nhắn.
2. Nhấn **Ctrl+C hai lần liền**. Bản dịch tiếng Việt hiện trên màn hình vài giây.

**Cách 2: dán vào thanh dịch nhanh.**

1. Copy tin nhắn, rồi nhấn **Ctrl+Alt+T**.
2. Nhấn **Ctrl+V**, rồi **Enter**. Nghĩa hiện ngay dưới thanh.
3. Gõ luôn câu trả lời vào thanh.

> Nhiều game (Liên Minh Huyền Thoại, Valorant…) không cho bôi đen khung chat, nên chưa đọc được theo cách trên. Chiều gõ trả lời thì dùng được ở mọi game.

### Nhắn cho người nước ngoài

1. Nhấn **Ctrl+Alt+T**. Thanh dịch hiện giữa màn hình.
2. Gõ tiếng Việt như bình thường (có dấu hay không dấu đều được), rồi nhấn **Enter**.
3. App tự chép câu đã dịch. Bấm vào khung chat của game, nhấn **Ctrl+V**, rồi **Enter**.

Một popup nhỏ hiện câu vừa chép kèm nghĩa dịch ngược, để bạn biết mình sắp gửi gì.

**Dịch nhanh (Việt → Anh):**
- **Hiện ngay khi gõ:** câu tiếng Anh hiện dưới thanh dịch theo từng phím, lấy từ từ điển chat game có sẵn trong máy.
- **Enter:** nếu app hiểu hết mọi từ thì chép luôn, không cần mạng, không tốn lượt API. Nếu có từ chưa biết thì dịch bằng AI như cũ.
- **Shift+Enter:** luôn dịch bằng AI.
- **Từ lạ:** câu còn từ chưa có trong từ điển thì app hỏi AI ngay khi bạn ngừng gõ 0,4 giây. Câu AI hiện thay câu dịch nhanh, Enter gửi luôn. Gõ thẳng vào game cũng vậy. Tắt sẵn; bật ở Cài đặt → "Hỏi AI khi có từ lạ". Từ app không dịch được thì giữ nguyên tiếng Việt có dấu.
- **Mẫu câu:** app tự xếp lại vài kiểu câu chat hay gặp: "máu thấp" → "low HP", "đồ của tôi" → "my items", "nó đang đến" → "they're coming", "đi không" → "go?", "địch ở đâu" → "where is enemy?".

### Gõ thẳng vào game (thử nghiệm, tắt sẵn)

Không cần Ctrl+V:
1. Bật trong **Cài đặt → Ngôn ngữ & Phím tắt → Gõ thẳng vào game**. Đọc cảnh báo rồi bấm xác nhận.
2. Trong game, mở ô chat rồi nhấn **Ctrl+Shift+G**.
3. Gõ tiếng Việt (Telex, VNI hoặc không dấu; chọn kiểu gõ ở Cài đặt → Ngôn ngữ & phím tắt). Câu tiếng Anh hiện ngay trên một khung nhỏ.
4. Nhấn **Enter** để gõ câu đó vào ô chat. **Esc** để huỷ, **Pause** là nút thoát khẩn cấp.

> **Rủi ro anti-cheat:** chế độ này giữ phím lại (hook bàn phím) trong lúc bạn gõ. Một số anti-cheat (Vanguard, EAC, BattlEye…) có thể coi đó là đáng ngờ, và lệnh cấm có thể theo cả máy. Với game có anti-cheat nặng, hãy dùng thanh dịch Ctrl+Alt+T. Game chạy toàn màn hình exclusive thì chuyển sang borderless, nếu không khung xem trước không hiện được (app sẽ bíp báo).

### Đổi ngôn ngữ

- App tự trả lời bằng tiếng của người vừa nhắn: vừa đọc tin tiếng Hàn thì câu bạn gõ tiếp theo được dịch sang tiếng Hàn.
- Muốn đổi bằng tay: nhấn **Tab** trong thanh dịch.

## API key: là gì, lấy ở đâu?

App không tự dịch mà gửi câu tới một dịch vụ AI. **API key** là "thẻ ra vào" riêng của bạn để dùng dịch vụ đó. Mỗi người dùng key của chính mình. Key **Gemini** của Google miễn phí.

1. Mở app, vào **Cài đặt → Hướng dẫn** và bấm **Mở trang lấy key Gemini** (hoặc vào https://aistudio.google.com/apikey). Đăng nhập Google.
2. Bấm **Create API key**, rồi bấm nút Copy cạnh key.
3. Vào **Cài đặt → Dịch & API**, dán key vào ô **Dán API key…** rồi bấm **Lưu key**.
4. Bấm **Kiểm tra kết nối**. Thấy dòng chữ xanh là xong.

**Dùng được bao nhiêu?**

- Key Gemini miễn phí dịch được khoảng 500 câu mỗi ngày.
- Trang Dịch & API ghi số câu đã dùng, còn lại, và giờ có lượt mới: 15:00 giờ Việt Nam vào mùa đông, 14:00 vào mùa hè.
- Hết lượt: bấm **Thêm kết nối** và dán một key khác (tối đa 5 kết nối). Kết nối đầu hết lượt hoặc lỗi thì app tự chuyển sang kết nối tiếp theo.

**Dùng OmniRoute hoặc cổng API riêng** (OpenAI-compatible):

1. Thêm kết nối loại **OmniRoute**.
2. Dán địa chỉ của nó:
   - chạy trên máy này: `http://localhost:20128/v1`;
   - chạy trên máy chủ: địa chỉ `https://` của bạn.
3. Dán key nếu có.
4. Điền tên model hoặc tên combo trong trang quản lý của OmniRoute.

Key được mã hóa bằng Windows (DPAPI) trên máy bạn và chỉ gửi tới dịch vụ bạn chọn. Nội dung chat không được lưu ra ổ cứng.

## Mẹo

- Điền **tên game** ở trang Ngôn ngữ & Phím tắt để AI dịch đúng từ lóng, tên tướng và vật phẩm.
- Đặt popup bản dịch **cạnh khung chat** của game: trang Overlay → Vị trí → **Tự chọn**.
- Trong thanh dịch: **Esc** để đóng, **↑** để gọi lại câu chưa gửi.
- **Ctrl+Alt+P** để tạm dừng hoặc bật lại app.
- Game chạy Fullscreen có thể che popup. Chọn chế độ Borderless hoặc Windowed trong cài đặt game.
- Gặp lỗi: Cài đặt → Bảo mật & Giới thiệu → **Sao chép thông tin chẩn đoán**, rồi gửi kèm khi báo lỗi. Báo cáo này không chứa nội dung chat hay key.

## Build từ mã nguồn

Cần Node.js 20+, Rust (stable) và công cụ build của Visual Studio (C++).

```powershell
npm install
npx tauri build
```

File cài đặt nằm ở `src-tauri/target/release/bundle/nsis/`. Kiểm tra:

```powershell
cd src-tauri; cargo test; cargo clippy --all-targets -- -D warnings
```

Tài liệu thiết kế: `SPEC.md`, `DESIGN.md`. Các quyết định triển khai và danh sách thư viện: `IMPLEMENTATION_NOTES.md`.

---

**English (short).** ZeroConflict Translator is a Windows chat translator for games: copy a message twice (or paste it into the Ctrl+Alt+T bar) to read it in your language; press Ctrl+Alt+T, type in your language and press Enter to get a translation on the clipboard, ready to paste into the game chat. Bring your own API key (a free Google Gemini key works; up to 5 connections with automatic failover; OpenAI-compatible gateways such as OmniRoute are supported). No game injection, no memory reading, no continuous screen capture (Ctrl+Alt+R reads one chosen chat box once, with Windows OCR); chat text never touches the disk.
