# End-to-end test of the real app, one command.
#
# Starts a separate debug test instance (own identifier, own settings folder in
# %TEMP%, offline Mock provider, test-only hotkeys), drives it like a user with
# real keys, clipboard and windows, and checks the rules in CLAUDE.md:
# click-through toast that never takes focus, Quick-Input focus save/restore,
# clipboard privacy formats, secret filter, anti-loop, single instance, no
# elevation, region picker ways out, and that no text ever reaches the disk.
#
# Build the test instance first (from Git Bash or cmd; PowerShell breaks the JSON):
#   npx tauri build --debug --no-bundle --config '{"identifier":"app.zeroconflict.translator.e2e"}'
# Then:
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File tools/e2e/run-all.ps1
#
# Safe next to an installed copy of the app: different hotkeys, and every
# clipboard write is a single copy (the installed app reacts to double copies
# by default). The clipboard text is restored at the end. ASCII only
# (PowerShell 5.1 reads files without BOM as ANSI).

param(
  [string]$Exe = "",
  [switch]$SkipRegion,
  [switch]$KeepConfig
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if (-not $Exe) { $Exe = Join-Path $root "src-tauri\target\debug\zeroconflict-translator.exe" }
if (-not (Test-Path $Exe)) { throw "Test build not found: $Exe (see the build command at the top of this file)" }

Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class E {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint code, uint type);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool OpenClipboard(IntPtr h);
  [DllImport("user32.dll")] public static extern bool CloseClipboard();
  [DllImport("user32.dll")] public static extern bool EmptyClipboard();
  [DllImport("user32.dll")] public static extern IntPtr SetClipboardData(uint fmt, IntPtr mem);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern uint RegisterClipboardFormat(string name);
  [DllImport("kernel32.dll")] public static extern IntPtr GlobalAlloc(uint flags, UIntPtr bytes);
  [DllImport("kernel32.dll")] public static extern IntPtr GlobalLock(IntPtr h);
  [DllImport("kernel32.dll")] public static extern bool GlobalUnlock(IntPtr h);
  [DllImport("kernel32.dll")] public static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
  [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h);
  [DllImport("advapi32.dll")] public static extern bool OpenProcessToken(IntPtr p, uint access, out IntPtr t);
  [DllImport("advapi32.dll")] public static extern bool GetTokenInformation(IntPtr t, int cls, out int info, int len, out int ret);
  [StructLayout(LayoutKind.Sequential)] public struct INPUT { public uint type; public KI ki; public long pad; }
  [StructLayout(LayoutKind.Sequential)] public struct KI { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
  [DllImport("user32.dll")] public static extern uint SendInput(uint n, INPUT[] i, int size);

  public static IntPtr Find(uint want, string title) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((h, l) => {
      uint pid; GetWindowThreadProcessId(h, out pid);
      if (pid != want) return true;
      var sb = new StringBuilder(256); GetWindowText(h, sb, 256);
      if (sb.ToString() == title) { found = h; return false; }
      return true;
    }, IntPtr.Zero);
    return found;
  }
  static void K(byte vk, bool up) { keybd_event(vk, (byte)MapVirtualKey(vk, 0), up ? 2u : 0u, UIntPtr.Zero); }
  public static void Combo(byte[] mods, byte key) {
    foreach (var m in mods) K(m, false);
    K(key, false); K(key, true);
    for (int i = mods.Length - 1; i >= 0; i--) K(mods[i], true);
  }
  public static void Type(string s) {
    foreach (char c in s) {
      var a = new INPUT[2];
      a[0].type = 1; a[0].ki.scan = c; a[0].ki.flags = 4;
      a[1].type = 1; a[1].ki.scan = c; a[1].ki.flags = 6;
      SendInput(2, a, Marshal.SizeOf(typeof(INPUT)));
      System.Threading.Thread.Sleep(8);
    }
  }
  static IntPtr Global(byte[] data) {
    IntPtr h = GlobalAlloc(2, (UIntPtr)data.Length);
    IntPtr p = GlobalLock(h); Marshal.Copy(data, 0, p, data.Length); GlobalUnlock(h);
    return h;
  }
  // One clipboard update, owned by a window as real apps do: text plus optional privacy formats.
  public static bool SetClip(IntPtr owner, string text, bool exclude, int history) {
    for (int i = 0; i < 20 && !OpenClipboard(owner); i++) System.Threading.Thread.Sleep(25);
    try {
      EmptyClipboard();
      SetClipboardData(13, Global(Encoding.Unicode.GetBytes(text + "\0")));
      if (exclude) SetClipboardData(RegisterClipboardFormat("ExcludeClipboardContentFromMonitorProcessing"), Global(new byte[4]));
      if (history >= 0) SetClipboardData(RegisterClipboardFormat("CanIncludeInClipboardHistory"), Global(BitConverter.GetBytes(history)));
      return true;
    } finally { CloseClipboard(); }
  }
  // TokenElevation (20): 1 when the process runs elevated.
  public static int Elevated(uint pid) {
    IntPtr p = OpenProcess(0x1000, false, pid);
    if (p == IntPtr.Zero) return -1;
    try {
      IntPtr t; if (!OpenProcessToken(p, 8, out t)) return -1;
      int v, r; bool ok = GetTokenInformation(t, 20, out v, 4, out r); CloseHandle(t);
      return ok ? v : -1;
    } finally { CloseHandle(p); }
  }
}
"@

$VK_CTRL = 0x11; $VK_ALT = 0x12; $VK_SHIFT = 0x10; $VK_ENTER = 0x0D; $VK_ESC = 0x1B
$VK_F11 = 0x7A
$results = New-Object System.Collections.ArrayList
function Add-Result($name, [bool]$pass, $detail) {
  [void]$results.Add([pscustomobject]@{ Case = $name; Pass = $pass; Detail = $detail })
  $mark = if ($pass) { "PASS" } else { "FAIL" }
  Write-Output ("{0}  {1}  {2}" -f $mark, $name, $detail)
}
function Wait-Until([scriptblock]$cond, [int]$ms) {
  $sw = [Diagnostics.Stopwatch]::StartNew()
  while ($sw.ElapsedMilliseconds -lt $ms) {
    if (& $cond) { return [int]$sw.ElapsedMilliseconds }
    Start-Sleep -Milliseconds 25
    [Windows.Forms.Application]::DoEvents()
  }
  return -1
}

# ------------------------------------------------------------ OCR target
# A window with one printed English line. Its rectangle, in physical pixels,
# becomes the saved region, so one press of the region hotkey must capture it,
# read it with Windows OCR and show the translation (one-shot, CLAUDE.md rule 2).
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class Dpi {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  // Physical pixels whatever this script's own DPI awareness is.
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint f);
  // Top-level window at a physical point.
  public static IntPtr At(int x, int y) {
    IntPtr old = SetThreadDpiAwarenessContext(new IntPtr(-4));
    POINT p; p.X = x; p.Y = y; IntPtr w = GetAncestor(WindowFromPoint(p), 2);
    SetThreadDpiAwarenessContext(old);
    return w;
  }
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint f);
  // Put the window back on its physical rectangle, on top of the topmost band,
  // without taking the focus (SWP_NOACTIVATE). Later UI in this script can
  // change the DPI context and move it.
  public static void Place(IntPtr h, RECT r) {
    IntPtr old = SetThreadDpiAwarenessContext(new IntPtr(-4));
    SetWindowPos(h, new IntPtr(-1), r.L, r.T, r.R - r.L, r.B - r.T, 0x10);
    SetThreadDpiAwarenessContext(old);
  }
  public static RECT Physical(IntPtr h) {
    IntPtr old = SetThreadDpiAwarenessContext(new IntPtr(-4));
    RECT r; GetWindowRect(h, out r);
    SetThreadDpiAwarenessContext(old);
    return r;
  }
}
"@
$ocrForm = New-Object Windows.Forms.Form
$ocrForm.Text = "ZC E2E OCR"; $ocrForm.TopMost = $true; $ocrForm.StartPosition = 'Manual'; $ocrForm.FormBorderStyle = 'None'
$ocrForm.Location = New-Object Drawing.Point(620, 60); $ocrForm.Size = New-Object Drawing.Size(640, 90); $ocrForm.BackColor = [Drawing.Color]::White
$ocrLabel = New-Object Windows.Forms.Label
$ocrLabel.Text = "Where is the nearest train station?"; $ocrLabel.Dock = 'Fill'; $ocrLabel.ForeColor = [Drawing.Color]::Black
$ocrLabel.Font = New-Object Drawing.Font("Segoe UI", 22); $ocrLabel.TextAlign = 'MiddleLeft'
$ocrForm.Controls.Add($ocrLabel); $ocrForm.Show(); [Windows.Forms.Application]::DoEvents()
$ocrRect = [Dpi]::Physical($ocrForm.Handle)

# ------------------------------------------------------------ test instance
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$cfg = Join-Path $env:TEMP "zc-e2e-all-$stamp"
New-Item -ItemType Directory -Force $cfg | Out-Null
$marker = "ZcMarker$((Get-Random -Maximum 99999))"
$settings = [ordered]@{
  ui_lang = "en"; native_lang = "vi"; target_lang = "en"
  enabled_target_langs = @("en", "zh-CN", "ko")
  trigger_mode = "single_copy"; double_copy_window_ms = 500
  hotkey_quick_input = "Ctrl+Alt+F11"; hotkey_toggle_pause = ""; hotkey_pin_toast = ""
  hotkey_region = "Ctrl+Alt+F9"; hotkey_region_pick = "Ctrl+Alt+F10"
  region = @{ x = $ocrRect.L; y = $ocrRect.T; w = $ocrRect.R - $ocrRect.L; h = $ocrRect.B - $ocrRect.T }
  toast_corner = "top-right"; toast_opacity = 0.88; toast_font_size = 15; toast_margin_pct = 3.0
  toast_max_chars = 500; strip_chat_prefix = $true; auto_paste_enabled = $false; game_name = ""
  back_translate = $false; reply_follows_sender = $false; fast_translate = $false; ai_refine = $false
  direct_typing = $false; typing_method = "telex"
  connections = @(@{ id = "mock"; kind = "mock"; label = "Mock"; model = ""; endpoint = ""; enabled = $true; daily_limit = 0 })
  disclaimer_accepted = $true; launch_at_startup = $false
}
# No BOM: Set-Content -Encoding UTF8 in PowerShell 5.1 adds one.
[IO.File]::WriteAllText((Join-Path $cfg "settings.json"), ($settings | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))

$savedClip = $null
try { $savedClip = [Windows.Forms.Clipboard]::GetText() } catch {}

$env:ZC_E2E_CONFIG_DIR = $cfg
$app = Start-Process -FilePath $Exe -PassThru
$appPid = [uint32]$app.Id
$ready = Wait-Until { [E]::Find($appPid, "ZeroConflict Toast") -ne [IntPtr]::Zero } 15000
Add-Result "app starts and creates its windows" ($ready -ge 0) "ready_ms=$ready pid=$appPid"
Start-Sleep -Milliseconds 1500

# A plain window standing in for the game: it holds the focus.
$form = New-Object Windows.Forms.Form
$form.Text = "ZC E2E GAME"; $form.TopMost = $true; $form.StartPosition = 'Manual'
$form.Location = New-Object Drawing.Point(80, 500); $form.Size = New-Object Drawing.Size(500, 200)
$form.Show(); [Windows.Forms.Application]::DoEvents()
function Game-HasFocus { [E]::GetForegroundWindow() -eq $form.Handle }
# Windows only lets the foreground app hand the focus on; a tap of Alt (as a
# user would press) lifts that lock for the test window.
function Focus-Game {
  for ($i = 0; $i -lt 5 -and -not (Game-HasFocus); $i++) {
    [E]::Combo([byte[]]@(), 0x12)
    [void][E]::SetForegroundWindow($form.Handle)
    $form.Activate(); [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 200
  }
  Start-Sleep -Milliseconds 200
  if (-not (Game-HasFocus)) { Write-Output "WARN  could not give the test window the focus" }
}

function Toast-Text {
  $h = [E]::Find($appPid, "ZeroConflict Toast")
  if ($h -eq [IntPtr]::Zero -or -not [E]::IsWindowVisible($h)) { return "" }
  try {
    $el = [Windows.Automation.AutomationElement]::FromHandle($h)
    $all = $el.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
    return (($all | ForEach-Object { $_.Current.Name } | Where-Object { $_ }) -join " | ")
  } catch { return "" }
}
function Copy-Text($text, [bool]$exclude = $false, [int]$history = -1) {
  [void][E]::SetClip($form.Handle, $text, $exclude, $history)
  Start-Sleep -Milliseconds 700  # never two copies inside a double-copy window
}

try {
  # ------------------------------------------------------- process rules
  $elev = [E]::Elevated($appPid)
  Add-Result "runs without administrator rights" ($elev -eq 0) "token_elevated=$elev"

  $second = Start-Process -FilePath $Exe -PassThru
  $exited = $second.WaitForExit(8000)
  $alive = -not $app.HasExited
  Add-Result "second launch exits, first keeps running" ($exited -and $alive) "second_exited=$exited first_alive=$alive"

  # ---------------------------------------------------- inbound + toast
  Focus-Game
  $hadFocus = Game-HasFocus
  [void][E]::SetCursorPos(10, 10)
  $text = "Where is the station $marker"
  $sw = [Diagnostics.Stopwatch]::StartNew()
  [void][E]::SetClip($form.Handle, $text, $false, -1)
  $t = Wait-Until { (Toast-Text) -like "*[[]VI[]] $text*" } 5000
  Add-Result "copy shows a translation toast" ($t -ge 0) "shown_ms=$t text='$(Toast-Text)'"
  Add-Result "toast never takes the focus" ($hadFocus -and (Game-HasFocus)) "game_had_focus=$hadFocus still_has_it=$(Game-HasFocus)"
  $th = [E]::Find($appPid, "ZeroConflict Toast")
  $ex = [E]::GetWindowLong($th, -20)
  $want = @{ TOPMOST = 0x8; TRANSPARENT = 0x20; TOOLWINDOW = 0x80; LAYERED = 0x80000; NOACTIVATE = 0x08000000 }
  $missing = @($want.Keys | Where-Object { ($ex -band $want[$_]) -eq 0 })
  Add-Result "toast is topmost, click-through, no-activate, hidden from Alt+Tab" ($missing.Count -eq 0) ("exstyle=0x{0:X} missing={1}" -f $ex, ($missing -join ","))
  Start-Sleep -Milliseconds 600

  # ------------------------------------------------ clipboard privacy
  # Each skipped copy is followed by a normal copy that must show: otherwise
  # "nothing shown" could just mean the app was not listening at all.
  $script:ctl = 0
  function Expect-Skipped($name, $text, [bool]$exclude = $false, [int]$history = -1) {
    [void][E]::SetClip($form.Handle, $text, $exclude, $history)
    Start-Sleep -Milliseconds 1200
    $shownSkipped = (Toast-Text) -like "*$text*"
    $script:ctl++
    $control = "Control check $($script:ctl) $marker"
    Start-Sleep -Milliseconds 300
    [void][E]::SetClip($form.Handle, $control, $false, -1)
    $c = Wait-Until { (Toast-Text) -like "*$control*" } 4000
    Add-Result $name ((-not $shownSkipped) -and ($c -ge 0)) "skipped_shown=$shownSkipped control_shown_ms=$c"
    Start-Sleep -Milliseconds 700
  }
  Expect-Skipped "ExcludeClipboardContentFromMonitorProcessing is respected" "Private note one $marker" $true
  Expect-Skipped "CanIncludeInClipboardHistory=0 is respected" "Private note two $marker" $false 0
  Expect-Skipped "a copied API key is never sent or shown" "my key is sk-proj-Q7wErTy9uIoP3aSdF6gHjK2lZxCvBnM8 ok"
  Expect-Skipped "a copied URL is skipped" "https://example.com/some/page"
  # "ban dang o dau vay" with its marks, built from code points (this file stays ASCII).
  $viText = -join ([char[]](0x62,0x1EA1,0x6E,0x20,0x111,0x61,0x6E,0x67,0x20,0x1EDF,0x20,0x111,0xE2,0x75,0x20,0x76,0x1EAD,0x79))
  Expect-Skipped "Vietnamese (the user's own language) is not translated" $viText

  # ------------------------------------------------- Quick-Input Bar
  Focus-Game
  $qiTitle = "ZeroConflict Quick Input"
  [E]::Combo([byte[]]@($VK_CTRL, $VK_ALT), $VK_F11)
  $t = Wait-Until { $q = [E]::Find($appPid, $qiTitle); ($q -ne [IntPtr]::Zero) -and [E]::IsWindowVisible($q) -and ([E]::GetForegroundWindow() -eq $q) } 3000
  Add-Result "Quick-Input opens with keyboard focus" ($t -ge 0) "focus_ms=$t"
  $qh = [E]::Find($appPid, $qiTitle)
  $qex = [E]::GetWindowLong($qh, -20)
  Add-Result "Quick-Input is topmost and hidden from Alt+Tab" ((($qex -band 0x8) -ne 0) -and (($qex -band 0x80) -ne 0)) ("exstyle=0x{0:X}" -f $qex)

  Start-Sleep -Milliseconds 400
  [E]::Type("xin chao ban $marker")
  Start-Sleep -Milliseconds 300
  [E]::Combo([byte[]]@(), $VK_ENTER)
  $expect = "[EN] xin chao ban $marker"
  $t = Wait-Until { try { [Windows.Forms.Clipboard]::GetText() -eq $expect } catch { $false } } 4000
  Add-Result "Enter copies the translation (safe mode: no paste)" ($t -ge 0) "clip_ms=$t clip='$(try { [Windows.Forms.Clipboard]::GetText() } catch { '?' })'"
  $t = Wait-Until { (Game-HasFocus) -and -not [E]::IsWindowVisible($qh) } 3000
  Add-Result "after Enter the bar hides and focus returns to the game" ($t -ge 0) "back_ms=$t"
  Start-Sleep -Milliseconds 1200
  Add-Result "the app's own clipboard write is not translated again" ((Toast-Text) -notlike "*[[]VI[]] [[]EN[]]*") "toast='$(Toast-Text)'"

  Focus-Game
  [void][E]::SetClip($form.Handle, "keep me $marker", $false, -1)
  Start-Sleep -Milliseconds 900
  [E]::Combo([byte[]]@($VK_CTRL, $VK_ALT), $VK_F11)
  [void](Wait-Until { [E]::GetForegroundWindow() -eq $qh } 3000)
  Start-Sleep -Milliseconds 300
  [E]::Type("do not send")
  [E]::Combo([byte[]]@(), $VK_ESC)
  $t = Wait-Until { (Game-HasFocus) -and -not [E]::IsWindowVisible($qh) } 3000
  $clip = try { [Windows.Forms.Clipboard]::GetText() } catch { "?" }
  Add-Result "Esc cancels: bar hides, focus returns, clipboard untouched" (($t -ge 0) -and ($clip -eq "keep me $marker")) "back_ms=$t clip='$clip'"

  # ------------------------------------------------------ one-shot region OCR
  Focus-Game
  # Another always-on-top window may cover the target, and earlier steps can move
  # it: put it back, focus untouched.
  [Dpi]::Place($ocrForm.Handle, $ocrRect); [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 200
  [E]::Combo([byte[]]@($VK_CTRL, $VK_ALT), 0x78)  # F9
  $t = Wait-Until { (Toast-Text) -like "*nearest train station*" } 6000
  $atCenter = [Dpi]::At([int]($ocrRect.L + $ocrRect.R) / 2, [int]($ocrRect.T + $ocrRect.B) / 2)
  Add-Result "region hotkey: one capture, OCR, translation toast" ($t -ge 0) "shown_ms=$t region=$($ocrRect.R - $ocrRect.L)x$($ocrRect.B - $ocrRect.T) text='$(Toast-Text)' window_at_region_is_ocr_target=$($atCenter -eq $ocrForm.Handle) target_visible=$($ocrForm.Visible) target_now=$(([Dpi]::Physical($ocrForm.Handle)).L),$(([Dpi]::Physical($ocrForm.Handle)).T)"
  Add-Result "focus stays in the game after the region hotkey" (Game-HasFocus) ""

  # The same for each other supported language whose Windows OCR pack is installed.
  # Sentences ("Where is the nearest train station") are code points: this file is
  # ASCII. Spaces are ignored. OCR misreads a character now and
  # then, so one wrong character is allowed (and printed); another language is not.
  [void][Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType = WindowsRuntime]
  $packs = @([Windows.Media.Ocr.OcrEngine]::AvailableRecognizerLanguages | ForEach-Object { $_.LanguageTag })
  # The two Korean cases are kept apart, so a toast still on screen cannot pass the next one.
  $ocrCases = @(
    # At this size the Chinese engine used to win with a run of loose strokes.
    @{ Name = "ko, large text"; Tag = "ko*"; Font = "Malgun Gothic"; Size = 28; Cp = @(0xAC00,0xC7A5,0x20,0xAC00,0xAE4C,0xC6B4,0x20,0xAE30,0xCC28,0xC5ED,0xC774,0x20,0xC5B4,0xB514,0xC608,0xC694) },
    @{ Name = "zh-CN"; Tag = "zh-Hans*"; Font = "Microsoft YaHei UI"; Size = 22; Cp = @(0x6700,0x8FD1,0x7684,0x706B,0x8F66,0x7AD9,0x5728,0x54EA,0x91CC) },
    @{ Name = "zh-TW"; Tag = "zh-Hant*"; MaxWrong = 0; Font = "Microsoft JhengHei UI"; Size = 22; Cp = @(0x6700,0x8FD1,0x7684,0x706B,0x8ECA,0x7AD9,0x5728,0x54EA,0x88E1) },
    @{ Name = "ko"; Tag = "ko*"; Font = "Malgun Gothic"; Size = 22; Cp = @(0xAC00,0xC7A5,0x20,0xAC00,0xAE4C,0xC6B4,0x20,0xAE30,0xCC28,0xC5ED,0xC774,0x20,0xC5B4,0xB514,0xC608,0xC694) }
  )
  # Characters that differ from $flat in the closest "[VI] ..." shown (99: other length).
  function Wrong-Chars($shown, $flat) {
    $best = 99
    foreach ($part in ($shown -split ' \| ')) {
      if (-not $part.StartsWith('[VI] ')) { continue }
      $got = $part.Substring(5) -replace '\s', ''
      if ($got.Length -ne $flat.Length) { continue }
      $n = 0; for ($i = 0; $i -lt $flat.Length; $i++) { if ($got[$i] -cne $flat[$i]) { $n++ } }
      if ($n -lt $best) { $best = $n }
    }
    return $best
  }
  foreach ($c in $ocrCases) {
    if (-not ($packs -like $c.Tag)) { Write-Output "SKIP  region OCR $($c.Name): Windows OCR pack not installed"; continue }
    $want = -join ($c.Cp | ForEach-Object { [char]$_ })
    $ocrLabel.Font = New-Object Drawing.Font($c.Font, $c.Size); $ocrLabel.Text = $want
    $allowed = if ($c.ContainsKey("MaxWrong")) { $c.MaxWrong } else { 1 }  # zh-TW: a wrong last character means the Simplified engine was used
    Focus-Game
    [Dpi]::Place($ocrForm.Handle, $ocrRect); $ocrForm.Refresh(); [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 300
    [E]::Combo([byte[]]@($VK_CTRL, $VK_ALT), 0x78)  # F9
    $flat = $want -replace '\s', ''
    # Keep the last text shown: the toast hides itself before a failed wait ends.
    $script:last = ""
    $t = Wait-Until { $x = Toast-Text; if ($x) { $script:last = $x }; $script:wrong = Wrong-Chars $x $flat; $script:wrong -le $allowed } 6000
    $seen = -join ($script:last.ToCharArray() | ForEach-Object { if ([int]$_ -lt 128) { "$_" } else { "\u{0:X4}" -f [int]$_ } })
    Add-Result "region OCR reads $($c.Name)" ($t -ge 0) "shown_ms=$t wrong_chars=$($script:wrong) text='$seen'"
  }

  # ------------------------------------------------------ region picker
  if (-not $SkipRegion) {
    Focus-Game
    # The pick hotkey (Ctrl+Alt+F10) always opens the picker; F9 captures the region saved above.
    $out = & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "region-picker.ps1") -AppPid $appPid -ConfigDir $cfg -HotkeyVk 0x79
    $out | ForEach-Object { Write-Output ("    region: " + $_) }
    $summary = $out | Where-Object { $_ -like "SUMMARY*" }
    $m = [regex]::Match("$summary", "(\d+)/(\d+)")
    Add-Result "region picker suite" ($m.Success -and $m.Groups[1].Value -eq $m.Groups[2].Value) "$summary"
  }
} finally {
  $form.Close(); $ocrForm.Close()
  if (-not $app.HasExited) { Stop-Process -Id $appPid -Force }
  Start-Sleep -Milliseconds 800
  Remove-Item Env:\ZC_E2E_CONFIG_DIR -ErrorAction SilentlyContinue
  if ($null -ne $savedClip -and $savedClip -ne "") { try { [Windows.Forms.Clipboard]::SetText($savedClip) } catch {} }
}

# --------------------------------------------------------- nothing on disk
# Every piece of text above carried $marker. Search the settings folder and
# the WebView2 profile of the test instance (UTF-8 and UTF-16).
$dirs = @($cfg, (Join-Path $env:LOCALAPPDATA "app.zeroconflict.translator.e2e")) | Where-Object { Test-Path $_ }
$u8 = [Text.Encoding]::UTF8.GetBytes($marker)
$u16 = [Text.Encoding]::Unicode.GetBytes($marker)
function Has-Bytes([byte[]]$hay, [byte[]]$needle) {
  for ($i = 0; $i -le $hay.Length - $needle.Length; $i++) {
    if ($hay[$i] -ne $needle[0]) { continue }
    $ok = $true
    for ($j = 1; $j -lt $needle.Length; $j++) { if ($hay[$i + $j] -ne $needle[$j]) { $ok = $false; break } }
    if ($ok) { return $true }
  }
  return $false
}
$hits = @(); $scanned = 0
foreach ($d in $dirs) {
  foreach ($f in Get-ChildItem $d -Recurse -File -ErrorAction SilentlyContinue) {
    if ($f.Length -gt 50MB) { continue }
    try { $bytes = [IO.File]::ReadAllBytes($f.FullName) } catch { continue }
    $scanned++
    if ((Has-Bytes $bytes $u8) -or (Has-Bytes $bytes $u16)) { $hits += $f.FullName }
  }
}
Add-Result "no copied or translated text on disk" ($hits.Count -eq 0) ("files_scanned=$scanned hits=" + ($hits -join ";"))

if (-not $KeepConfig) { Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue }

$failed = @($results | Where-Object { -not $_.Pass }).Count
Write-Output ("SUMMARY {0}/{1} passed" -f ($results.Count - $failed), $results.Count)
exit $failed
