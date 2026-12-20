# Thử thật bộ gõ dịch (Windows)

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
