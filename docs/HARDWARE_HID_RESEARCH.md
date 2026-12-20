# Nghiên cứu: thiết bị phần cứng (USB HID) thay cho hook bàn phím

Ngày 2026-12-20. **Chỉ là nghiên cứu.** Không viết firmware, không mua phần cứng, không đổi code. CLAUDE.md mục 7a ghi rõ: thiết bị phần cứng cần một ngoại lệ riêng, được duyệt sau.

## 1. Câu hỏi

Gõ thẳng hiện dùng một tiến trình phụ cài `WH_KEYBOARD_LL` trong lúc gõ một câu, rồi gửi câu bằng `SendInput`. Có nên thay bằng một thiết bị nhỏ cắm giữa bàn phím và máy, tự giữ phím và tự gõ câu, như một bàn phím thật?

## 2. Kết luận ngắn

**Chưa nên làm**, vì ba lý do. Chi tiết ở mục 5 và 6.

1. **Không giảm rủi ro anti-cheat, có thể còn tăng.** Thiết bị nằm giữa bàn phím và máy, sửa hoặc chèn phím, chính là loại thiết bị mà anti-cheat đang săn. Activision gọi Cronus Zen và XIM là công cụ gian lận, và nói Ricochet nhận ra cả một lớp hành vi do máy tạo ra, không cần chữ ký riêng (mục 5).
2. **Vướng giấy phép.** Cách miễn phí để có mã USB (VID/PID) hợp lệ là pid.codes, nhưng họ chỉ cấp cho dự án phần cứng mã nguồn mở. App này là phần mềm độc quyền. Mượn VID/PID của hãng bàn phím khác là giả mạo thiết bị, CLAUDE.md cấm.
3. **Đổi một vấn đề nhỏ lấy nhiều vấn đề lớn.** Lợi ích thật chỉ có hai: gõ được vào cửa sổ admin, và không có hook trên máy. Cái giá là firmware, mạch bypass, giao thức với app, bảo hành phần cứng, và người dùng phải mua thêm đồ.

## 3. Thiết bị sẽ hoạt động thế nào (nếu làm)

```
Bàn phím ──USB──▶ [cổng host]  MCU  [cổng device] ──USB──▶ PC
                     │                        ▲
                     └── công tắc bypass ─────┘  (mặc định: bàn phím nối thẳng PC)
```

- **Lúc thường:** thiết bị chuyển nguyên từng phím. Tốt hơn nữa: công tắc bypass nối thẳng bàn phím với PC, MCU không đụng tới.
- **Khi bấm phím tắt:** MCU giữ phím lại, gửi chúng cho app qua một giao diện riêng (HID vendor hoặc CDC). App dịch và hiện khung xem trước như bây giờ.
- **Khi Enter:** app gửi câu cho MCU, MCU gõ câu như một bàn phím rồi nhấn Enter.
- **Chỗ khó:** chữ Việt, Hàn, Trung không có phím trên bàn phím Mỹ. Bàn phím HID chỉ gửi mã phím, không gửi ký tự Unicode. MCU phải gõ qua bộ gõ của Windows (Alt+mã chỉ dùng được trong một số app), hoặc vẫn phải nhờ clipboard của PC. Đây là giới hạn của chuẩn HID, không phải của chip.

## 4. So sánh phần cứng

| | RP2040 / RP2350 + Pico-PIO-USB | Teensy 4.1 + USBHost_t36 |
|---|---|---|
| Cổng USB host | Giả lập bằng PIO: low-speed và full-speed, **không có high-speed** | Cổng host thật, 480 / 12 / 1,5 Mbit/s |
| Đủ cho bàn phím? | Đủ: bàn phím thường chạy low/full-speed | Đủ, dư nhiều |
| Thư viện | Pico-PIO-USB (MIT), TinyUSB (MIT) | USBHost_t36 (giấy phép kiểu MIT, không có file LICENSE riêng) |
| Dự án mẫu | hid-remapper (MIT; mạch in CC BY 4.0): một Pico, hai Pico (A/B), Feather RP2040 USB Host | Chưa tìm dự án tương tự |
| Watchdog | `watchdog_enable(delay_ms, pause_on_debug)` trong Pico SDK | Thư viện ngoài WDT_T4 (dùng RTWDOG); API kiểu Arduino chung không chạy trên Teensy 4 |
| Giá | Chưa kiểm tra | Trang PJRC không ghi giá, chỉ có nút mua ở SparkFun |

- **RP2040 là lựa chọn rẻ và có sẵn mẫu.** hid-remapper đã làm đúng phần "đọc bàn phím, gửi lại cho PC" và hỗ trợ tần số poll tới 1000 Hz.
- **Teensy 4.1 chỉ đáng khi cần high-speed**, mà bàn phím không cần.

## 5. Anti-cheat nhìn thiết bị này thế nào

- **Activision (Call of Duty, Ricochet):** từ Season 02 năm 2026 có phát hiện Cronus Zen và XIM Matrix. Họ nói không có một chữ ký duy nhất để chặn, nên phát hiện theo lớp hành vi do máy tạo ra. Season 03 và 04 mở rộng thêm. Activision không công bố cách làm, nên mức hiệu quả chưa được kiểm chứng độc lập.
- **Riot (Vanguard):** năm 2026 chặn phần cứng DMA bằng hạn chế IOMMU. Trưởng nhóm anti-cheat của Riot nói lệnh cấm phần cứng kéo dài tối đa 4 tháng và chỉ áp dụng cho game bị phát hiện. Đây là lời kể lại qua báo; mình chưa đọc trực tiếp bài của Riot. Không tìm thấy phát biểu riêng của Riot về thiết bị kiểu KMBox.
- **Easy Anti-Cheat, BattlEye:** không tìm thấy phát biểu chính thức về thiết bị HID.
- **Suy ra cho app này:** một thiết bị chèn phím và gõ chữ thay người, nhìn từ phía anti-cheat, giống hệt một "thiết bị sửa đầu vào". Không có gì bảo đảm nó an toàn hơn hook phần mềm. Nó còn khó chứng minh vô hại hơn, vì anti-cheat không thấy được firmware bên trong.

## 6. Giấy phép và mã thiết bị

| Thành phần | Giấy phép | Dùng trong sản phẩm độc quyền? |
|---|---|---|
| hid-remapper | MIT (phần mềm), CC BY 4.0 (mạch in) | Được, giữ thông báo bản quyền; mạch in phải ghi công |
| Pico-PIO-USB | MIT | Được, giữ thông báo |
| TinyUSB | MIT | Được, giữ thông báo |
| USBHost_t36 | Kiểu MIT, ghi trong đầu `USBHost_t36.h` | Có vẻ được; nên hỏi tác giả vì không có file LICENSE |

- **Mã USB (VID/PID):**
  - pid.codes cấp PID miễn phí, nhưng chỉ cho dự án có mã nguồn công khai và giấy phép nguồn mở được công nhận (cả phần cứng lẫn phần mềm nếu có cả hai). Giấy phép hiện tại của app (độc quyền, chỉ cho xem mã) **không đủ điều kiện**.
  - Cách khác: mua VID riêng từ USB-IF. Mình chưa kiểm tra giá.
  - Không được dùng VID/PID của hãng khác hay của bàn phím người dùng: đó là giả mạo thiết bị.

## 7. Nếu sau này vẫn làm: yêu cầu an toàn

- **Bypass vật lý mặc định.** Công tắc USB 2.0 kiểu 2:1, ví dụ TI TS3USB221 (480 Mbps, băng thông khoảng 1 GHz) hoặc TS3USB30E (480 Mbps, có chống tĩnh điện 8 kV). Khi MCU tắt, treo hoặc khởi động lại, điện trở kéo phải giữ công tắc ở vị trí "bàn phím nối thẳng PC".
- **Không dùng relay cơ** cho đường dữ liệu USB. Đây là suy luận kỹ thuật chung (relay chậm, nảy tiếp điểm, không được thiết kế cho tín hiệu 480 Mbit/s), chưa có tài liệu mình đã đọc xác nhận. TI có app note SCDA017 về chọn mux theo băng thông, nhưng mình chưa đọc được nội dung.
- **Watchdog 500 ms.** MCU không nhận nhịp từ firmware chính trong 500 ms thì tự khởi động lại, và công tắc rơi về bypass.
  - RP2040 / RP2350: Pico SDK có `watchdog_enable(delay_ms, ...)`. Giới hạn tối đa khoảng 8,3 s (RP2040) và 16,7 s (RP2350), lấy từ bản tóm tắt tài liệu SDK, chưa đọc nguyên văn. 500 ms nằm trong giới hạn.
  - Teensy 4.1: dùng WDT_T4.
- **Giữ nguyên các quy tắc của 7a:** chỉ giữ phím khi người dùng bấm phím tắt; Esc, đổi cửa sổ, 30 giây, lỗi hay Pause đều trả bàn phím; Enter chỉ gửi câu `✦` hoặc `●`; không bao giờ tự gửi khi phục hồi.
- **Thiết bị khai báo đúng mình là ai:** VID/PID riêng, tên sản phẩm rõ ràng, không giả bàn phím của hãng khác.

## 8. Câu hỏi còn mở

- Gõ chữ Việt, Hàn, Trung từ một thiết bị HID mà không dùng clipboard của PC thế nào cho tin cậy trong game?
- Giá RP2040 và Teensy 4.1 hiện tại, và giá VID của USB-IF.
- Anti-cheat có phân biệt được "thiết bị gõ câu do người dùng duyệt" với "thiết bị macro" không? Không có tài liệu nào trả lời; nhiều khả năng là không.
- Có đổi giấy phép (ví dụ mở mã nguồn firmware riêng) để dùng pid.codes không? Đây là quyết định của bạn.

## 9. Nguồn

- hid-remapper: https://github.com/jfedor2/hid-remapper (LICENSE: https://github.com/jfedor2/hid-remapper/blob/master/LICENSE)
- Pico-PIO-USB: https://github.com/sekigon-gonnoc/Pico-PIO-USB
- TinyUSB: https://github.com/hathach/tinyusb
- USBHost_t36: https://github.com/PaulStoffregen/USBHost_t36 (giấy phép trong `USBHost_t36.h`)
- Teensy 4.1: https://www.pjrc.com/store/teensy41.html
- pid.codes: https://pid.codes/ và https://pid.codes/howto/
- TI TS3USB221: https://www.ti.com/product/TS3USB221 · TS3USB30E: https://www.ti.com/product/TS3USB30E · app note SCDA017: https://www.ti.com/lit/pdf/SCDA017
- Pico SDK watchdog: https://www.raspberrypi.com/documentation/pico-sdk/hardware.html#group_hardware_watchdog
- WDT_T4: https://forum.pjrc.com/showthread.php?p=307431
- Activision Ricochet Season 02: https://www.callofduty.com/blog/2026/02/call-of-duty-black-ops-7-ricochet-anti-cheat-season-02 · Season 04: https://www.callofduty.com/blog/2026/06/call-of-duty-black-ops-7-warzone-ricochet-anti-cheat-season-04
- Riot và phần cứng gian lận (báo chí): https://pcgamer.com/hardware/vr-hardware/riot-taunts-would-be-hackers-using-physical-hardware-to-cheat-congrats-to-the-owners-of-a-brand-new-usd6k-paperweight · https://mixed-news.com/en/?p=35439
- Riot "What is Vanguard?": https://support.riotgames.com/en-us/valorant/performance/what-is-vanguard
