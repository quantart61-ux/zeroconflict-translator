# Test trên app thật (Windows)

## Toàn bộ app, một lệnh (`run-all.ps1`)

Chạy một bản thử riêng của app (identifier riêng, cài đặt riêng trong `%TEMP%`, nhà cung cấp Mock, phím tắt riêng) rồi điều khiển nó như người dùng. Danh sách ca và kết quả nằm trong `docs/TESTING.md`.

Build bản thử từ Git Bash (PowerShell làm hỏng chuỗi JSON):

```bash
npx tauri build --debug --no-bundle --config '{"identifier":"app.zeroconflict.translator.e2e"}'
```

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File tools/e2e/run-all.ps1
```

- `-SkipRegion`: bỏ 7 ca khung chọn vùng (nhanh hơn khoảng 30 giây).
- `-KeepConfig`: giữ lại thư mục cài đặt của bản thử để xem.

Có thể chạy khi app đã cài đang mở: các phím tắt khác nhau, và mỗi lần ghi clipboard chỉ là một lần copy, trong khi app đã cài mặc định chỉ dịch khi copy hai lần. Mã thoát là số ca thất bại.

## Gõ thẳng có AI (`direct-typing-ai.ps1`)

Bản thử (kết nối Mock) tự bật tiến trình phụ gõ thẳng. Script gõ Ctrl+Shift+G vào một ô chữ WinForms, rồi kiểm tra: Enter chờ câu AI, chữ viết tắt được viết đủ, cụm có sẵn được gửi ngay, Shift+Enter gửi tiếng Việt, không có kết nối thì Enter không gửi gì. Phím Ctrl+Shift+G phải còn trống, nên hãy tắt app đã cài trước khi chạy.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File tools/e2e/direct-typing-ai.ps1
```

Thử cùng một bộ gõ khác, ví dụ Unikey bản giải nén. Unikey mở lên ở chế độ tiếng Anh; `-OtherCtrlShift` bấm Ctrl+Shift một lần để chuyển nó sang tiếng Việt. Muốn mở Unikey sau tiến trình phụ thì truyền đường dẫn qua `-StartAfterHelper`. Còn muốn mở trước thì tự mở Unikey rồi mới chạy script. Dòng đối chứng `other_input_method_active=True` cho biết lúc test bộ gõ kia có đang bật hay không.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File tools/e2e/direct-typing-ai.ps1 -StartAfterHelper "C:\path\to\UniKeyNT.exe" -OtherCtrlShift
```

## Chạy dài (`soak.ps1`)

Bản thử dịch một dòng copy mới mỗi 2 giây. Mỗi phút script ghi bộ nhớ, số handle và số thread của app. Cuối lần chạy, script in số lượt gọi nhà cung cấp, để đối chiếu với số lần copy: mỗi lần copy phải đúng một lượt.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File tools/e2e/soak.ps1 -Minutes 30
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File tools/e2e/soak.ps1 -Minutes 1 -Trigger double_copy
```

Với `-Trigger double_copy`, mỗi dòng chỉ được copy một lần, nên số lượt gọi phải bằng 0.

## Bản đã cài (`installed-check.ps1`)

Kiểm tra trước khi phát hành, chạy trên app đã cài với cài đặt và kết nối AI thật của người dùng. Mỗi lần chạy tốn vài lượt API. Script kiểm tra:
- chỉ có một bản chạy, chạy bằng tài khoản người dùng;
- tiến trình phụ chạy đúng theo cài đặt;
- copy một lần thì không dịch, copy hai lần thì dịch;
- thanh nhập nhanh dịch rồi dán vào ô chữ và trả lại focus;
- gõ thẳng gửi câu tiếng Anh.

Script chỉ đọc ô chữ của chính nó và popup của app.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File tools/e2e/installed-check.ps1
```

## Bộ gõ dịch

Script này điều khiển bản thử `poc/win-input` như một người gõ thật, rồi đọc lại chữ trong ô nhập. Nó chỉ gửi phím khi đúng cửa sổ thử đang ở trên cùng; nếu không thì dừng.

```powershell
cargo build --release --manifest-path poc/win-input/Cargo.toml
```

```powershell
Start-Process poc/win-input/target/release/win-input-poc.exe
```

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/e2e/run.ps1 -Phase translate -Target edge
```

- **`-Target`:**
  - `edge`: Edge chạy profile riêng trong `%TEMP%`, mở `poc-edge.html`;
  - `form`: ô nhập WinForms;
  - `notepad`.
- **`-Phase`:** `translate`, `fixes`, `modes`, `matrix`, `clipboard`, `stall`, `esc`, `pause`, `focus`, `idle`, `kill`, `plain`.
  - `matrix`: EN/VI/KO/ZH qua 3 cách xuất chữ (kết quả trong `docs/DIRECT_TYPING_COMPATIBILITY.md`).
  - `clipboard`: đường dán clipboard khi app đã cài đang nghe clipboard. Script đọc clipboard của bạn trước và ghi lại sau khi xong.
  - `stall`: đóng băng luồng chính của tiến trình phụ giữa phiên, kiểm tra watchdog trả bàn phím.
- **Tiêu đề trang `poc-edge.html`:**
  - đếm số lần nhấn và buông Enter (`d=`, `u=`);
  - liệt kê các phím đang bị giữ xuống (`held=`).

  Sau mỗi lượt thử, `held=` phải rỗng, nếu không là app đã làm kẹt phím.
- Script được giữ ở dạng chỉ có ký tự ASCII, vì PowerShell 5.1 đọc file không BOM theo mã ANSI.

## Thử trong game thật không viền (`game-ddnet.ps1`)

DDNet là game mã nguồn mở, không anti-cheat, dùng SDL. Lần thử ngày 2026-12-20 đạt 15/15.

1. Tải `DDNet-<bản>-win64.zip` từ ddnet.org vào một thư mục riêng trong `%TEMP%` rồi giải nén.
2. Trong thư mục game:
   - `storage.cfg`: để `add_path $CURRENTDIR` lên đầu, để game lưu cấu hình trong chính thư mục này, không vào `%APPDATA%`.
   - `autoexec_server.cfg`: `bindaddr 127.0.0.1`, `sv_register 0`. Máy chủ chỉ nghe trên máy này, nên không hiện hộp hỏi tường lửa.
   - `settings_ddnet.cfg`: `player_name zc-test`, `gfx_fullscreen 0`, `gfx_borderless 1`, `gfx_screen_width 1280`, `gfx_screen_height 720`.
3. Chạy `DDNet-Server.exe`, chuyển stdout vào một file log. Chạy `DDNet.exe "connect 127.0.0.1:8303"`.
4. Chạy tiến trình phụ, rồi chạy `powershell.exe -File tools\e2e\game-ddnet.ps1 -ServerLog <file log>`.

Script mở chat bằng T, nhấn Ctrl+Shift+G, gõ, Enter, rồi đọc câu máy chủ nhận được từ log. Mỗi câu cách nhau 3 giây, vì máy chủ tắt tiếng người chat nhanh hơn.

## Thử trong game web thật (`web-game.ps1`)

Script gõ thẳng vào ô chat của skribbl.io. Lần thử ngày 2026-12-20 đã chạy được: chat của game nhận đúng câu tiếng Anh.

1. Mở Edge thử nghiệm với profile riêng và cổng debug (thư mục tạm, không đụng Edge của bạn):

   ```powershell
   Start-Process msedge -ArgumentList "--user-data-dir=$env:TEMP\zc-e2e-edge-profile", "--remote-debugging-port=9333", "--remote-allow-origins=*", "--no-first-run", "--new-window", "https://skribbl.io/"
   ```

2. Tạo phòng riêng (Create Private Room), để không ai thấy tin thử.
3. Chạy tiến trình phụ: `zeroconflict-translator.exe --direct-typing` (hoặc bật Gõ thẳng trong Cài đặt).
4. Chạy `powershell.exe -File tools\e2e\web-game.ps1`. Thêm `-Mode 1|2|3` để chọn cách xuất chữ; câu bắt đầu bằng `S:` được gửi bằng Shift+Enter.

Script làm các bước sau:
- Bấm chuột thật vào ô chat. Script tự nhận DPI, vì PowerShell 5.1 không nhận DPI thì toạ độ bị lệch.
- Kiểm tra gõ thường vẫn vào được ô chat.
- Với từng câu: nhấn Ctrl+Shift+G, gõ Telex, kiểm tra ô chat **vẫn trống** khi chưa Enter (phím được giữ lại), rồi Enter.
- Đọc lại chat qua `cdp.ps1`, một client DevTools nhỏ.

## Thử khung chọn vùng (`region-picker.ps1`)

Script chạy trên một bản debug riêng: thư mục cài đặt tạm và identifier riêng, nên không đụng app đã cài hay cài đặt của bạn.

1. Build bản thử:

   ```powershell
   npx tauri build --debug --no-bundle --config '{"identifier":"app.zeroconflict.translator.e2e"}'
   ```

2. Tạo thư mục `%TEMP%\zc-e2e-region-config` có `settings.json` gồm: `disclaimer_accepted: true`, `direct_typing: false`, `hotkey_region: "Ctrl+Alt+F9"`, `hotkey_region_pick: "Ctrl+Alt+F10"`, các phím tắt khác để trống.
3. Đặt `$env:ZC_E2E_CONFIG_DIR` trỏ tới thư mục đó, chạy `src-tauri\target\debug\zeroconflict-translator.exe`, chờ khoảng 6 giây.
4. Chạy `powershell.exe -File tools\e2e\region-picker.ps1 -AppPid <pid> -ConfigDir <thư mục>`, rồi tắt bản thử theo pid.

Script kiểm tra:
- lần bấm đầu hiện khung;
- Esc đóng khung và trả focus;
- bấm lại phím tắt thì đóng;
- bấm liên tục không làm kẹt;
- Alt+Tab và 20 giây không động chuột thì khung tự đóng;
- kéo chuột chọn vùng thì vùng được lưu.

Trong lúc chạy, màn hình có chuột sẽ bị phủ mờ vài lần, lâu nhất khoảng 20 giây. Đừng động chuột ở bước chờ 20 giây.
