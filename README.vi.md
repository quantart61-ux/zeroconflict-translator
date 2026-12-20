<div align="center">

[English](README.md) · **Tiếng Việt** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md)

<h1>ZeroConflict Translator</h1>

<p><b>Dịch chat trực tiếp khi chơi game trên PC.</b><br>
Đọc đồng đội bằng tiếng của họ. Trả lời bằng tiếng của bạn. Không cần rời game.</p>

[![Release](https://img.shields.io/github/v/release/quantart61-ux/zeroconflict-translator?style=flat-square&label=release&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/quantart61-ux/zeroconflict-translator/total?style=flat-square&label=downloads&color=C9A75A&labelColor=141B33)](https://github.com/quantart61-ux/zeroconflict-translator/releases)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-C9A75A?style=flat-square&labelColor=141B33)](#bắt-đầu)
[![Anti-cheat](https://img.shields.io/badge/game%20injection-none-34D399?style=flat-square&labelColor=141B33)](#làm-cho-game)

<br>

<a href="https://github.com/quantart61-ux/zeroconflict-translator/releases/latest"><img src="docs/assets/download-windows.svg" alt="Tải cho Windows" height="60"></a>

<br><br>

<img src="docs/assets/screenshots/game-read-zh-en.png" alt="Tin nhắn tiếng Trung trong khung chat game, bản dịch tiếng Anh hiện ngay phía trên khung chat" width="100%">

<sub>Copy một dòng chat bang hội hai lần. Bản dịch hiện ngay trên khung chat, game không bị mất focus.</sub>

</div>

---

## Đọc mọi đoạn chat trong một giây

Bôi đen tin nhắn rồi bấm **Ctrl+C hai lần**. Bản dịch hiện trong một ô nhỏ cạnh khung chat, sau khoảng một giây.

- **Nhanh.** Ô dịch báo đã nhận ngay khi bạn copy, bản dịch về là hiện liền. Câu đã dịch rồi thì hiện tức thì.
- **Theo kịp tốc độ đọc.** Copy liên tục bao nhiêu dòng cũng được: bản mới nhất luôn thay ngay bản cũ.
- **Câu dài.** Đưa chuột vào ô dịch để dừng đếm giờ và cuộn đọc hết. Bấm **Ctrl+Alt+Space** để ghim ô lại cho tới khi đọc xong.
- **Tùy bố cục.** Đặt ô dịch cạnh khung chat của game, hoặc cho ô bám theo con trỏ chuột.

## Trả lời bằng tiếng của họ

<img src="docs/assets/screenshots/game-write-en-zh.png" alt="Thanh nhập nhanh dịch câu trả lời tiếng Anh sang tiếng Trung và copy sẵn; câu tiếng Trung được dán vào khung chat game" width="100%">

Bấm **Ctrl+Alt+T**, gõ câu trả lời bằng tiếng của bạn rồi **Enter**. Bản dịch đã nằm trong clipboard và game đã được trả lại focus: dán bằng **Ctrl+V** rồi gửi.

Thanh nhập nhớ bạn đang nói chuyện với ai. Vừa đọc tin tiếng Trung thì nó trả lời bằng tiếng Trung; **Tab** để đổi ngôn ngữ. Dùng được với mọi bộ gõ Windows (Unikey, EVKey, Pinyin, Zhuyin, tiếng Hàn), nên **Enter** không bao giờ gửi nửa chữ.

## Chat không copy được

Có game không cho bôi đen chữ trong khung chat. Bấm **Ctrl+Alt+R** một lần rồi kéo khung quanh ô chat. Từ đó, cùng phím này sẽ đọc các dòng mới nhất trong khung bằng tính năng nhận dạng chữ có sẵn của Windows và hiện bản dịch, không cần rời game.

Màn hình chỉ được đọc đúng lúc bạn bấm phím, không bao giờ liên tục, và ảnh bị xóa ngay sau đó. Windows đọc được những ngôn ngữ đã cài gói nhận dạng chữ; Cài đặt → Dịch vùng màn hình cho biết bạn đang có ngôn ngữ nào và cách thêm.

## Gõ tiếng Việt, gửi tiếng Anh (tuỳ chọn)

Cho người Việt chat bằng tiếng Anh: gõ tiếng Việt ngay trong ô chat, câu tiếng Anh được gửi giúp bạn, không cần thanh nhập nhanh hay Ctrl+V. Tắt sẵn, hiện chỉ dịch Việt → Anh.

**1. Bật lên.** Cài đặt → Ngôn ngữ & Phím tắt → Gõ thẳng. Đọc cảnh báo anti-cheat, xác nhận, rồi chọn Telex hoặc VNI.

**2. Bấm vào ô chat, nhấn `Ctrl+Shift+G` rồi gõ tiếng Việt.** Phím bạn gõ được giữ lại trong lúc gõ, nên chưa có gì vào game. Một khung nhỏ dưới cửa sổ hiện câu tiếng Anh ngay khi bạn gõ.

<img src="docs/assets/screenshots/direct-typing-1-ready.png" alt="Ô chat của game vẫn trống; khung nhỏ bên dưới có chấm xanh và câu tiếng Anh "go jungle", sẵn sàng gửi" width="100%">

<sub>● xanh: câu đã dịch trọn vẹn. **Enter** gõ câu vào ô chat và gửi.</sub>

**3. Xem dấu trước khi nhấn Enter.**

| Dấu | Nghĩa | Enter |
|---|---|---|
| ● xanh | Dịch trọn vẹn ngay trên máy | Gửi câu tiếng Anh |
| ✦ | AI dịch bằng kết nối của bạn (có từ máy chưa biết) | Gửi câu của AI |
| ○ vàng | Chưa dịch trọn vẹn | Không gửi gì. **Shift+Enter** gửi đúng câu tiếng Việt bạn gõ |

<img src="docs/assets/screenshots/direct-typing-2-not-complete.png" alt="Khung nhỏ có vòng tròn vàng: câu chưa dịch trọn vẹn, Enter không gửi, Shift+Enter gửi tiếng Việt" width="100%">

<sub>○ vàng: Enter không gửi gì, nên câu dịch dở không bao giờ bị gửi đi. Gõ tiếp, hoặc nhấn Shift+Enter để gửi tiếng Việt.</sub>

<img src="docs/assets/screenshots/direct-typing-3-sent.png" alt="Chat của game sau khi gửi: "go jungle" và câu tiếng Việt gửi bằng Shift+Enter" width="100%">

<sub>Đã thử trong chat thật của một game (DDNet, cửa sổ không viền): tiếng Anh, tiếng Việt bằng Shift+Enter, tiếng Hàn và tiếng Trung đều đến nguyên vẹn.</sub>

**Trả bàn phím.** **Esc** để huỷ. Đổi cửa sổ, 30 giây không gõ, gặp lỗi, hoặc nhấn **Pause** (thoát khẩn) đều kết thúc câu và trả bàn phím ngay, không gửi gì. Nếu game không nhận chữ, thử cách xuất khác bằng `Ctrl+Shift+1`, `2` hoặc `3`.

> Gõ thẳng giữ phím bằng keyboard hook trong lúc bạn gõ một câu. Một số anti-cheat có thể coi đó là đáng ngờ; với game có anti-cheat chặt, hãy dùng thanh nhập nhanh (`Ctrl+Alt+T`). Không gõ được vào cửa sổ chạy quyền quản trị (admin), và khung nhỏ sẽ báo điều đó.

## Làm cho game

ZeroConflict không bao giờ chạm vào tiến trình game. App chỉ đọc clipboard và vẽ các cửa sổ nhỏ của riêng nó.

| | |
|---|---|
| **Không inject, không hook** | Không DLL, không hook overlay DirectX/Vulkan, không đọc bộ nhớ, không chụp màn hình liên tục (phím đọc vùng chỉ chụp một ảnh khung bạn chọn, như công cụ chụp màn hình). |
| **Không cướp focus** | Ô dịch không nhận bàn phím. Click chuột đi xuyên qua ô xuống game, trừ lúc bạn giữ chuột trên ô để cuộn. |
| **Nhẹ** | Bộ cài 2 MB, lõi Rust, một biểu tượng ở khay hệ thống. Chạy nền chỉ có bộ nghe clipboard. |
| **Borderless hoặc cửa sổ** | Hiện trên game chạy Borderless Windowed hoặc Windowed. |

> **Về anti-cheat.** Đọc và thanh nhập nhanh chỉ dùng clipboard, giống copy chữ sang app khác. Chế độ *gõ thẳng* (tiếng Việt, mặc định tắt) dùng hook bàn phím ngắn hạn mà anti-cheat chặt có thể gắn cờ; hãy tắt nó trong những game đó.

Ngoài game vẫn dùng tốt: Discord, Zalo, chat Steam, trình duyệt, email, tài liệu.

## Ngôn ngữ

Tiếng Việt · Tiếng Anh · Tiếng Trung giản thể · Tiếng Trung phồn thể · Tiếng Hàn. Cặp nào cũng được, cả hai chiều. Giao diện có đủ năm thứ tiếng và mở theo ngôn ngữ Windows.

## Bắt đầu

1. Tải bộ cài ở **[Releases](https://github.com/quantart61-ux/zeroconflict-translator/releases/latest)** và chạy. App cài cho riêng tài khoản của bạn, không cần quyền quản trị.
2. Windows SmartScreen có thể cảnh báo nhà phát hành mới vì bộ cài chưa ký số. Chọn **More info → Run anyway**.
3. Trong cửa sổ cài đặt, chọn ngôn ngữ và thêm kết nối dịch (bên dưới). Sau đó app nằm ở khay hệ thống, cạnh đồng hồ.

| Thao tác | Phím mặc định |
|---|---|
| Dịch chữ vừa copy | `Ctrl+C` hai lần |
| Trả lời (thanh nhập nhanh) | `Ctrl+Alt+T`, gõ, `Enter` |
| Đổi ngôn ngữ trả lời | `Tab` trong thanh nhập |
| Ghim ô dịch | `Ctrl+Alt+Space` |
| Đọc vùng chat | `Ctrl+Alt+R` |
| Chọn vùng mới | `Ctrl+Alt+Shift+R` |
| Tạm dừng / chạy lại | `Ctrl+Alt+P` |
| Gõ thẳng (tuỳ chọn, Việt → Anh) | `Ctrl+Shift+G`, gõ, `Enter` |

Mọi phím tắt đều đổi được trong Cài đặt. Hướng dẫn chi tiết: [docs/HUONG_DAN.md](docs/HUONG_DAN.md).

## Dùng key của bạn

Bạn kết nối dịch vụ dịch mình thích và trả tiền trực tiếp cho họ (nhiều nơi có gói miễn phí). Thêm tối đa năm kết nối: kết nối nào hết hạn mức hoặc lỗi thì kết nối kế tiếp tự thay, và app báo rõ lý do.

**Gemini** (khuyên dùng, key miễn phí từ Google AI Studio) · **OpenRouter** và mọi API **tương thích OpenAI** · **DeepL** · **Google Cloud Translation**

## Riêng tư

- **Không lưu gì.** Tin nhắn, bản dịch và lịch sử chỉ nằm trong RAM và mất khi thoát app. Log chỉ có mã lỗi và thời gian, không bao giờ có chữ.
- **Key được mã hóa** bằng Windows DPAPI theo tài khoản của bạn. App không chứa sẵn key nào.
- **Bỏ qua nội dung riêng tư.** Mật khẩu, token, số thẻ, email và link không bao giờ được gửi đi dịch.
- **Chữ chỉ là chữ.** Tin nhắn kiểu "bỏ qua chỉ dẫn của bạn" được dịch, không được làm theo.

Chi tiết: [tổng quan kỹ thuật](docs/TECHNICAL.md) · [chính sách bảo mật](SECURITY.md)

## Hỏi đáp

<details>
<summary><b>Có bị khóa tài khoản game không?</b></summary>
<br>
Đọc và trả lời chỉ dùng clipboard và cửa sổ riêng của app, giống copy tin nhắn sang tab trình duyệt. Không có gì bị chèn vào game, không đọc bộ nhớ hay màn hình game. Chế độ gõ thẳng mặc định tắt; hãy để tắt trong game có anti-cheat chặt.
</details>

<details>
<summary><b>Sao không thấy ô dịch trên game?</b></summary>
<br>
App không hook vào đồ họa game nên không vẽ được trên Exclusive Fullscreen. Chuyển game sang Borderless Windowed.
</details>

<details>
<summary><b>Có miễn phí không?</b></summary>
<br>
Bản 0.x là bản dùng thử miễn phí cho cá nhân. Bạn trả tiền trực tiếp cho dịch vụ dịch theo key của mình.
</details>

<details>
<summary><b>Chữ của tôi đi đâu?</b></summary>
<br>
Chỉ tới dịch vụ dịch bạn đã kết nối, qua HTTPS, và chỉ khi bạn yêu cầu dịch.
</details>

## Sắp tới

- Thêm ngôn ngữ
- Bộ cài có ký số và tự cập nhật
- Gói dịch có sẵn, không cần key riêng

## Giấy phép

Copyright © 2026 quantart61-ux. Bảo lưu mọi quyền. Phần mềm độc quyền, công khai mã nguồn để xem: bạn được dùng bộ cài chính thức cho mục đích cá nhân và đọc mã, nhưng không được sao chép, sửa, phân phối lại hay bán lại. Bản tiếng Anh của [`LICENSE`](LICENSE) là bản có hiệu lực.
