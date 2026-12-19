# Báo cáo sửa lỗi, bài học và kế hoạch cải thiện

Cập nhật: 2026-12-20 · Phiên bản app: 0.1.0 · Repo: `quantart61-ux/zeroconflict-translator`

## 1. Trạng thái hiện tại

| Hạng mục | Trạng thái | Bằng chứng |
|---|---|---|
| Bộ cài Windows (NSIS, per-user, không cần Admin) | ✅ Chạy được | `ZeroConflict Translator_0.1.0_x64-setup.exe`, 1,78 MB, cài im lặng `/S` thành công |
| Mở app, cảnh báo lần đầu, Cài đặt | ✅ Đã chạy thật | Điều khiển app đã cài qua accessibility |
| Phím tắt Ctrl+Alt+T mở thanh nhập, gõ tiếng Việt có dấu | ✅ Đã chạy thật (sau khi sửa B1, B2) | Thanh hiện và giữ focus suốt 1,5 s (đo 5 ms/lần) |
| Nhấn Enter, gửi dịch, báo lỗi rõ ràng | ✅ Đã chạy thật | Hiện "Chưa cấu hình API key…" khi chưa có key |
| Dịch thật bằng Gemini | ✅ Đã chạy thật (sau khi sửa B3) | Nút "Kiểm tra kết nối": OK; 0,35–0,7 s mỗi câu |
| Dịch thật qua thanh Ctrl+Alt+T với key | ⏳ Chưa chạy thật | Môi trường test cần người dùng duyệt từng lần nhấn Enter giả lập |
| Copy hai lần để dịch tin nhắn đến | ⏳ Chưa chạy thật | Chỉ có unit test |
| Test tự động | ✅ | `cargo test` 100/100, clippy 0 cảnh báo, `tsc` + `npm run build` sạch, `cargo audit` / `npm audit` 0 lỗ hổng |

## 2. Lỗi đã sửa

### 2.1 Lỗi phát hiện khi chạy thật bản cài (nghiêm trọng nhất)

Cả ba lỗi đều lọt qua 100 unit test và 2 vòng review chéo của AI khác.

| # | Triệu chứng | Nguyên nhân gốc | Cách sửa | Commit |
|---|---|---|---|---|
| B1 | Bấm Ctrl+Alt+T, thanh nhập không hiện, chỉ có toast "Windows không cho thanh nhập lấy bàn phím" | Windows chặn `SetForegroundWindow` do cơ chế khóa foreground | Nếu bị từ chối thì thử thêm `AttachThreadInput` với luồng đang ở foreground, kích hoạt rồi tách ngay. Không phím giả, không chạm vào tiến trình khác | `27c5a7d` |
| B2 | Thanh hiện ra rồi biến mất ngay (đo được: thanh có focus ở mốc 51 ms rồi bị ẩn) | Sự kiện `Focused(false)` cũng phát ra khi focus chuyển từ khung cửa sổ vào cửa sổ con WebView2, nên app tưởng người dùng bấm ra ngoài | Đợi 120 ms rồi mới đóng, và chỉ đóng nếu foreground thật sự là cửa sổ khác; mã phiên chặn đóng nhầm thanh vừa mở lại | `27c5a7d` |
| B3 | "Dịch quá thời gian chờ. Kiểm tra mạng." dù mạng tốt | Model mặc định `gemini-flash-latest` (Gemini 3.8 Flash) mất 4–17 s mỗi câu, vượt giới hạn 5 s | Đổi mặc định sang `gemini-flash-lite-latest` (Gemini 3.5 Flash-Lite): 0,35–0,7 s kể cả lần gọi đầu, bản dịch như nhau | `2070e50` |

Cách tìm ra:
- **B1, B2:** script đo trạng thái cửa sổ mỗi 5 ms kể từ lúc nhấn phím.
- **B3:** công cụ chẩn đoán tạm, dùng chính code của app đọc key mã hóa rồi gọi từng model, chỉ in thời gian và mã HTTP. Công cụ đã xóa sau khi dùng.

### 2.2 Lỗi từ 2 vòng review chéo

- **Vòng 1:** 26 phát hiện đúng đã sửa, 4 phát hiện sai đã chứng minh.
- **Vòng 2:** sửa thêm 2 điểm, gia cố 1 điểm.

Chi tiết từng điểm nằm ở `IMPLEMENTATION_NOTES.md` mục 5. Các nhóm chính:
- Chống phím lọt vào game: auto-paste kiểm tra lại cửa sổ, không dùng `set_focus` của tao.
- Clipboard: cờ riêng tư fail-closed, sequence number, CRLF.
- Kho key: không xóa key khi lỗi I/O.
- Endpoint chứa mật khẩu bị loại.
- Toast và request cũ không ghi đè dữ liệu mới.
- Lọc bí mật chặt hơn.

### 2.3 Đợt "dễ dùng cho người mới" (2026-12-20)

| # | Vấn đề với người dùng phổ thông | Đã sửa | Kiểm chứng |
|---|---|---|---|
| B4 | Mở app từ Start menu không thấy cửa sổ nào (app chạy ngầm ở khay) | Mở tay luôn hiện cửa sổ; chỉ khởi động cùng Windows mới chạy ngầm | Chạy thật: mở với `--autostart` thì không hiện; mở tay thì hiện |
| B5 | Người mới không biết API key là gì, lấy ở đâu | Lần đầu vào thẳng trang hướng dẫn 3 bước, có nút "Lấy key miễn phí" mở đúng trang Google AI Studio | Chạy thật với máy chưa có key: trang hướng dẫn hiện, nút mở được AI Studio |
| B6 | Lưu key xong không biết key có dùng được không | Tự kiểm tra kết nối ngay sau khi lưu | Build và typecheck sạch; chưa chạy thật vì mình không được nhập key |
| B7 | Câu dịch đầu chậm hơn các câu sau | Mở sẵn kết nối khi thanh nhập mở | Build sạch; chưa đo trên thanh nhập vì cần nhấn Enter |
| B8 | Hết lượt miễn phí chỉ báo chung chung | Báo rõ giới hạn (khoảng 15 câu/phút) và bảo đợi 1 phút | Chuỗi i18n vi/en |
| — | Chưa có build tự động | CI GitHub Actions: test, clippy, build bộ cài, đính kèm file cài | Chạy trên GitHub sau khi push |

## 3. Bài học

1. **Test tự động và review không thay được việc chạy thật.** 100 test và 2 vòng review đều pass, nhưng app không dùng được: phím tắt không mở thanh, dịch thì quá giờ. Cài bản thật và bấm thử chỉ mất khoảng 30 phút là lộ ra cả 3 lỗi.
2. **Hành vi focus của Windows không thể đoán trước.** `SetForegroundWindow` có thể bị từ chối bất cứ lúc nào. Cửa sổ chứa WebView2 sẽ nhận "mất focus" ngay cả khi focus chỉ chuyển vào bên trong nó. Mọi logic dựa trên focus phải được đo trên máy thật.
3. **Giá trị mặc định phải dựa trên số đo, không dựa trên tên gọi.** "Flash" nghe như nhanh nhưng thực tế mất 4–17 s. Ràng buộc trong SPEC (giới hạn 5 s) phải được kiểm tra với độ trễ thật của provider trước khi chọn mặc định.
4. **Đo từng chặng để khoanh vùng.** Tách DNS → TCP → TLS → HTTP → model giúp loại trừ mạng chỉ trong vài phút, thay vì đoán.
5. **Kiểm tra cả công cụ đo.** Một script chẩn đoán từng báo sai, vì PowerShell đổi `$null` thành chuỗi rỗng. Kết quả đo bất thường thì nghi công cụ trước.
6. **Commit nhỏ, push ngay.** Mỗi lỗi một commit có mô tả nguyên nhân, nên dễ truy vết và dễ hoàn tác.

## 4. Quy trình làm việc từ nay

Mỗi thay đổi đi qua đủ các bước sau:

1. **Sửa code**, kèm unit test cho phần logic.
2. **Kiểm tra tự động:** `cargo test`, `cargo clippy --all-targets`, `npm run build`.
3. **Build bộ cài:** `npx tauri build`.
4. **Cài và chạy thật:** cài im lặng `/S`, mở app, chạy luồng chính (phím tắt → gõ → dịch; copy hai lần), đo thời gian.
5. **Commit và push** lên `main`, mỗi lỗi hoặc tính năng một commit.
6. **Báo cáo:** đã sửa gì, bằng chứng, phần nào chưa kiểm chứng.

Cần bổ sung để quy trình chạy nhanh hơn:
- **CI GitHub Actions:** chạy test và build bộ cài Windows mỗi lần push, đính kèm file cài vào artifact.
- **Script kiểm thử E2E:** tự động hóa bước 4 (cài, mở thanh, đo focus, đo độ trễ dịch). Đã có bản nháp script đo focus.

## 5. Research

### 5.1 Hạn mức Gemini miễn phí

Theo các nguồn bên thứ ba, đọc trong AI Studio ngày 2026-10-21, Flash-Lite bản miễn phí cho khoảng **15 request/phút và 500 request/ngày**. Các nguồn khác nhau đưa ra số khác nhau, và trang chính thức của Google không hiển thị được nên chưa xác nhận. Hạn mức còn thay đổi theo project.

Hệ quả cho app:
- Người chat nhiều có thể chạm giới hạn 15 request/phút, hoặc 500 câu/ngày.
- App cần báo rõ khi bị lỗi 429 (hết hạn mức), tận dụng cache, và cho phép chuyển provider dự phòng.

Nguồn: [Rate limits – Gemini API](https://aistudio.google.com/docs/rate-limits) · [aifreeapi.com: rate limits per tier](https://www.aifreeapi.com/en/posts/gemini-api-rate-limits-per-tier) · [aipromptshub.co: free tier limits](https://aipromptshub.co/blog/gemini-api-free-tier-rate-limits)

### 5.2 Sản phẩm tương tự

| Sản phẩm | Điểm đáng chú ý |
|---|---|
| LingoHUD (Steam, early access) | OCR đọc chat game, gõ bằng giọng nói; overlay cần chế độ Borderless Window |
| Game Translation (Steam) | Đánh dấu vùng chat một lần, bấm phím để chụp và dịch; OCR và dịch chạy local, có thể dùng dịch vụ ngoài |
| Playto | OCR local, có từ điển thuật ngữ riêng cho từng game và app điện thoại để ôn từ |
| ALCT (Overwolf) | Dịch voice chat thành phụ đề; nói rõ không đọc bộ nhớ game, không tự gửi input |
| Glint Translator | Hơn 240 ngôn ngữ; DeepL, Google, OpenAI, Azure, Gemini |
| BabelChat (addon WoW) | Độ trễ overlay giảm từ vài giây xuống khoảng 1 s |

Rút ra:
- Đối thủ mạnh ở **OCR vùng chat** và **từ điển thuật ngữ theo game**.
- Lợi thế của mình: **không inject vào game, không đọc bộ nhớ, không chụp liên tục**, và dịch dưới 1 s. Cần nói rõ điều này trên trang giới thiệu.
- Một số listing tự cảnh báo rằng overlay có thể bị anti-cheat như EAC/BattlEye phạt. Đây là điểm cần nhấn khi định vị sản phẩm.

Nguồn: [LingoHUD](https://store.steampowered.com/app/4289950) · [Game Translation](https://store.steampowered.com/app/5352510) · [Playto](https://store.steampowered.com/app/4603950/Playto/) · [ALCT](https://www.overwolf.com/app/shu-rimp-alct) · [Glint Translator](https://sourceforge.net/projects/glint-translator/) · [BabelChat](https://www.curseforge.com/wow/addons/babelchat/files/8253028) · [CaptionsRush](https://overwolf.com/app/equalgaming-captionsrush)

### 5.3 Phát hành: ký số và tự cập nhật

- **Chưa ký số:** khi tải về, Windows SmartScreen cảnh báo "không đáng tin cậy". Tauri hỗ trợ ký qua `bundle > windows > signCommand`.
- **Dịch vụ ký của Microsoft:** Trusted Signing đã đổi tên thành **Artifact Signing**, chính thức phát hành ngày 12/01/2026.
- **Tự cập nhật:** `tauri-plugin-updater` dùng một cặp khóa ký riêng, khác với chữ ký Authenticode.

Nguồn: [Tauri – Windows Code Signing](https://v2.tauri.app/distribute/sign/windows/) · [Microsoft: Artifact Signing GA](https://techcommunity.microsoft.com/blog/microsoft-security-blog/simplifying-code-signing-for-windows-apps-artifact-signing-ga/4482789) · [DEV: release automation cho Tauri v2](https://dev.to/tomtomdu73/ship-your-tauri-v2-app-like-a-pro-github-actions-and-release-automation-part-22-2ef7)

## 6. Kế hoạch cải thiện

Thứ tự ưu tiên giữ nguyên như CLAUDE.md: an toàn > ổn định > tốc độ > thẩm mỹ > tính năng.

### P0: Dùng ổn định hằng ngày (làm ngay)

| Việc | Tiêu chí xong |
|---|---|
| Chạy thật luồng **Ctrl+Alt+T có key** và **copy hai lần**, sửa lỗi phát sinh | Cả hai luồng chạy trên bản cài, có số đo độ trễ |
| **Xử lý hết hạn mức (429)**: thông báo riêng "Hết lượt miễn phí, thử lại sau X giây", không coi là lỗi mạng | Có test parse 429 và chuỗi i18n riêng |
| **Mở sẵn kết nối** khi thanh nhập mở, để lần dịch đầu không chịu chi phí bắt tay TLS | Lần dịch đầu sau khi mở app dưới 1 s |
| **Hướng dẫn lấy key ngay trong app**: nút mở trang AI Studio, chỉ rõ chỗ copy key | Người dùng mới lấy và dán key không cần đọc tài liệu |
| **CI GitHub Actions**: test, build và đính kèm bộ cài | Mỗi lần push có file cài tải được |

### P1: Trải nghiệm tốt hơn

| Việc | Ghi chú |
|---|---|
| **Provider dự phòng**: khi Gemini lỗi hoặc hết hạn mức thì tự chuyển provider thứ hai đã cấu hình | Giữ giới hạn 5 s cho tổng thời gian |
| **Provider Claude**: thêm Claude Haiku 5.5 qua Messages API chính thức | Trả phí theo token; dùng khi người dùng có key Claude |
| **Từ điển thuật ngữ game** (farm, gank, boss…): người dùng tự thêm, nạp vào prompt | Học từ Playto |
| **Tự cập nhật** qua `tauri-plugin-updater` + GitHub Releases | Cần cặp khóa ký cập nhật; phát hành Release cần người dùng duyệt |
| **Ký số** qua Artifact Signing | Hết cảnh báo SmartScreen; cần tài khoản Azure và có phí |
| Thêm ngôn ngữ: Nhật, Thái, Nga | Mở rộng bộ nhận diện chữ viết và i18n |

### P2: Mở rộng (đúng hướng v2 trong CLAUDE.md)

| Việc | Ghi chú an toàn |
|---|---|
| **OCR một lần theo vùng**: người dùng bấm phím, app chụp đúng vùng chat một lần rồi dịch | Dùng `InputSource` đã thiết kế sẵn; chỉ chụp khi người dùng bấm, không chụp liên tục, không hook đồ họa |
| OCR offline bằng Windows OCR có sẵn | Không cần mạng cho bước nhận chữ |
| Chế độ dịch offline (model local) | Cho người không muốn gửi chat lên mạng |

### Việc cần người dùng quyết định hoặc tự làm

- Đổi API key Gemini, vì key đã nằm trong lịch sử chat.
- Có đăng ký ký số (có phí) hay chưa.
- Có phát hành GitHub Release công khai hay chưa: đây là đăng tải công khai, nên cần người dùng duyệt.
