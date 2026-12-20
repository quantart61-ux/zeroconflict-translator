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
- **`-Phase`:** `translate`, `fixes`, `modes`, `esc`, `pause`, `focus`, `idle`, `kill`, `plain`.
- **Tiêu đề trang `poc-edge.html`:**
  - đếm số lần nhấn và buông Enter (`d=`, `u=`);
  - liệt kê các phím đang bị giữ xuống (`held=`).

  Sau mỗi lượt thử, `held=` phải rỗng, nếu không là app đã làm kẹt phím.
- Script được giữ ở dạng chỉ có ký tự ASCII, vì PowerShell 5.1 đọc file không BOM theo mã ANSI.
