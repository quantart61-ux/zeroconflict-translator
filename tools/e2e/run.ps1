param([string]$Phase = "all", [string]$Target = "form", [string]$Modes = "1,2,3", [int]$HoldKey = 1)
# Drives the win-input PoC against a dedicated Notepad file and reads the result back.
# Keys are only sent while that Notepad window is in front; otherwise the run stops.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class K {
  [StructLayout(LayoutKind.Sequential)] public struct KI { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit)] public struct IN { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KI ki; [FieldOffset(8)] public long pad1; [FieldOffset(16)] public long pad2; [FieldOffset(24)] public long pad3; [FieldOffset(32)] public long pad4; }
  [DllImport("user32.dll")] public static extern uint SendInput(uint n, IN[] i, int size);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern uint MapVirtualKeyW(uint code, uint type);
  public static void Uni(ushort u, bool up) {
    var i = new IN[1]; i[0].type = 1; i[0].ki.vk = 0; i[0].ki.scan = u; i[0].ki.flags = 4u | (up ? 2u : 0u);
    SendInput(1, i, Marshal.SizeOf(typeof(IN)));
  }
  [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, IntPtr pid);
  [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int vk);
  public static void Key(ushort vk, bool up) {
    var i = new IN[1]; i[0].type = 1; i[0].ki.vk = vk; i[0].ki.scan = (ushort)MapVirtualKeyW(vk, 0); i[0].ki.flags = up ? 2u : 0u;
    SendInput(1, i, Marshal.SizeOf(typeof(IN)));
  }
}
"@

$file = Join-Path $env:TEMP "zc-e2e-notepad.txt"
$script:hwnd = [IntPtr]::Zero

function Find-Window {
  $root = [System.Windows.Automation.AutomationElement]::RootElement
  foreach ($w in $root.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition)) {
    $n = $w.Current.Name
    if ($Target -eq "form" -and $n -eq "POC TARGET") { return $w }
    if ($Target -eq "notepad" -and $w.Current.ClassName -eq "Notepad" -and $n -like "*poc-test*") { return $w }
    if ($Target -eq "edge" -and $n -like "POC TARGET EDGE*") { return $w }
  }
  return $null
}

function Get-Text {
  $w = [System.Windows.Automation.AutomationElement]::FromHandle($script:hwnd)
  if ($Target -eq "edge") {
    $e = $w.FindFirst([System.Windows.Automation.TreeScope]::Descendants,
      [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty, "poc box"))
    if (-not $e) { return "<no box>" }
    return $e.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value
  }
  if ($Target -eq "form") {
    foreach ($ct in [System.Windows.Automation.ControlType]::Edit, [System.Windows.Automation.ControlType]::Document) {
      $e = $w.FindFirst([System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ControlTypeProperty, $ct))
      if ($e) {
        $p = $null
        if ($e.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern, [ref]$p)) { return $p.Current.Value }
        if ($e.TryGetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern, [ref]$p)) { return $p.DocumentRange.GetText(-1) }
      }
    }
    return "<no edit>"
  }
  $doc = $w.FindFirst([System.Windows.Automation.TreeScope]::Descendants,
    [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Document))
  if (-not $doc) { return "<no document>" }
  return $doc.GetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern).DocumentRange.GetText(-1)
}

function Assert-Front {
  $fg = [K]::GetForegroundWindow()
  if ($fg -ne $script:hwnd) {
    $n = try { [System.Windows.Automation.AutomationElement]::FromHandle($fg).Current.Name } catch { "?" }
    throw "target is not in front (front: $fg '$n', target: $($script:hwnd)); stopped before sending keys"
  }
}

function Tap([int]$vk) { Assert-Front; [K]::Key($vk, $false); Start-Sleep -Milliseconds 15; [K]::Key($vk, $true); Start-Sleep -Milliseconds 25 }
function Combo([int[]]$mods, [int]$vk) {
  Assert-Front
  foreach ($m in $mods) { [K]::Key($m, $false) }
  [K]::Key($vk, $false); Start-Sleep -Milliseconds 20; [K]::Key($vk, $true)
  [array]::Reverse($mods); foreach ($m in $mods) { [K]::Key($m, $true) }
  Start-Sleep -Milliseconds 200
}
function TypeAscii([string]$s) {
  foreach ($c in $s.ToCharArray()) {
    if ($c -eq ' ') { Tap 0x20 } elseif ($c -eq ';') { Tap 0xBA } elseif ($c -eq ',') { Tap 0xBC } else { Tap ([int][char]::ToUpper($c)) }
  }
}
$CTRL = 0x11; $ALT = 0x12; $SHIFT = 0x10
function StartSession { Combo @($CTRL, $SHIFT) 0x47; Start-Sleep -Milliseconds 150 }
function SetMode([int]$n) { Combo @($CTRL, $SHIFT) (0x30 + $n); Start-Sleep -Milliseconds 300 }

# --- open the dedicated Notepad file ---
if ($Target -eq "edge") {
  $prof = Join-Path $env:TEMP "zc-e2e-edge-profile"
  $page = "file:///" + ((Join-Path $PSScriptRoot "poc-edge.html") -replace '\\', '/')
  $script:edge = Start-Process "C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe" -PassThru -ArgumentList "--user-data-dir=`"$prof`"", "--no-first-run", "--no-default-browser-check", "--app=$page"
  "edge pid: " + $script:edge.Id
} elseif ($Target -eq "form") {
  Start-Process powershell.exe -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSScriptRoot\poc-target.ps1`""
} else {
  Set-Content -Path $file -Value "" -NoNewline -Encoding utf8
  Start-Process notepad.exe $file
}
for ($i = 0; $i -lt 50 -and -not (Find-Window); $i++) { Start-Sleep -Milliseconds 200 }
$w = Find-Window
if (-not $w) { throw "Notepad window not found" }
$script:hwnd = [IntPtr]$w.Current.NativeWindowHandle
[K]::ShowWindow($script:hwnd, 9) | Out-Null
[K]::SetForegroundWindow($script:hwnd) | Out-Null
Start-Sleep -Milliseconds 500
if ([K]::GetForegroundWindow() -ne $script:hwnd) {
  # Foreground lock: a tap of Alt lets SetForegroundWindow through.
  [K]::Key($ALT, $false); [K]::Key($ALT, $true)
  [K]::SetForegroundWindow($script:hwnd) | Out-Null
  Start-Sleep -Milliseconds 500
  "used Alt trick for foreground; leaving menu mode with Esc"
  Assert-Front
  # The Alt tap puts the window in menu mode: letters would become menu mnemonics.
  [K]::Key(0x1B, $false); [K]::Key(0x1B, $true); Start-Sleep -Milliseconds 100
  [K]::Key(0x1B, $false); [K]::Key(0x1B, $true); Start-Sleep -Milliseconds 200
}
Assert-Front
$doc = $w.FindFirst([System.Windows.Automation.TreeScope]::Descendants,
  [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::Document))
if ($doc) { try { $doc.SetFocus() } catch {} }
if ($Target -eq "edge") {
  for ($i = 0; $i -lt 30 -and (Get-Text) -eq "<no box>"; $i++) { Start-Sleep -Milliseconds 300 }
  $box = $w.FindFirst([System.Windows.Automation.TreeScope]::Descendants,
    [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty, "poc box"))
  $box.SetFocus()
  "box focused: " + $box.Current.HasKeyboardFocus
}
Start-Sleep -Milliseconds 300

$cases = @("vi", "ko", "zh", "zhx", "long", "hello there")
$results = @()
if ($Phase -eq "all" -or $Phase -eq "modes") {
  foreach ($mode in ($Modes -split ',' | ForEach-Object { [int]$_ })) {
    SetMode $mode
    foreach ($c in $cases) {
      $before = Get-Text
      StartSession
      TypeAscii $c
      Tap 0x0D
      Start-Sleep -Milliseconds 700
      $after = Get-Text
      $added = $after.Substring([Math]::Min($before.Length, $after.Length))
      $results += [pscustomobject]@{ mode = $mode; case = $c; added = ($added -replace "`r", "\r" -replace "`n", "\n") }
    }
  }
  # Backspace: "vix" + Backspace -> phrase "vi"
  SetMode 1
  $before = Get-Text; StartSession; TypeAscii "vix"; Tap 0x08; Tap 0x0D; Start-Sleep -Milliseconds 700
  $results += [pscustomobject]@{ mode = 1; case = "vix+BS"; added = ((Get-Text).Substring($before.Length) -replace "`r", "\r" -replace "`n", "\n") }
  # Esc cancels: nothing typed is sent; Esc itself reaches Notepad (no text effect)
  $before = Get-Text; StartSession; TypeAscii "ko"; Tap 0x1B; Start-Sleep -Milliseconds 400; TypeAscii "ab"; Start-Sleep -Milliseconds 300
  $results += [pscustomobject]@{ mode = 1; case = "ko+Esc then ab"; added = ((Get-Text).Substring($before.Length) -replace "`r", "\r" -replace "`n", "\n") }
}
if ($Phase -eq "plain") {
  $before = Get-Text; TypeAscii "ab"; Start-Sleep -Milliseconds 400
  $results += [pscustomobject]@{ mode = 0; case = "plain ab, no session"; added = (Get-Text).Substring($before.Length) }
  $before = Get-Text; [K]::Uni(0x63, $false); [K]::Uni(0x63, $true); [K]::Uni(0x64, $false); [K]::Uni(0x64, $true); Start-Sleep -Milliseconds 400
  $results += [pscustomobject]@{ mode = 0; case = "unicode cd"; added = (Get-Text).Substring($before.Length) }
  "layout of target thread: " + ('{0:X}' -f [int64][K]::GetKeyboardLayout([K]::GetWindowThreadProcessId($script:hwnd, [IntPtr]::Zero)))
  "ctrl/alt/shift async: " + [K]::GetAsyncKeyState(0x11) + " " + [K]::GetAsyncKeyState(0x12) + " " + [K]::GetAsyncKeyState(0x10)
}
if ($Phase -eq "esc") {
  $before = Get-Text; StartSession; TypeAscii "ko"; Tap 0x1B; Start-Sleep -Milliseconds 600
  $mid = Get-Text
  TypeAscii "bk "; Start-Sleep -Milliseconds 400
  $results += [pscustomobject]@{ mode = 0; case = "after Esc"; added = $mid.Substring($before.Length) }
  $results += [pscustomobject]@{ mode = 0; case = "after bk-space"; added = (Get-Text).Substring($before.Length) }
  "fg is target: " + ([K]::GetForegroundWindow() -eq $script:hwnd)
}
if ($Phase -eq "kill") {
  $before = Get-Text; StartSession; TypeAscii "ab"; Start-Sleep -Milliseconds 300
  Get-Process win-input-poc | Stop-Process -Force
  Start-Sleep -Milliseconds 400
  TypeAscii "bk "; Start-Sleep -Milliseconds 400
  $results += [pscustomobject]@{ mode = 0; case = "ab, kill, bk-space"; added = (Get-Text).Substring($before.Length) }
}
if ($Phase -eq "stall") {
  # Freeze only the helper's main thread (message loop + hook callback) in the
  # middle of a session, optionally with a letter held down. The watchdog
  # thread must unhook and end the process (exit code 5) so the keyboard comes
  # back; nothing typed may be sent and no key may stay down in the page.
  # Probe text ends with a space: a Telex IME keeps "ok" in composition until then.
  Add-Type @"
using System; using System.Runtime.InteropServices;
public static class T { [DllImport("kernel32.dll")] public static extern IntPtr OpenThread(uint a, bool i, uint id);
[DllImport("kernel32.dll")] public static extern uint SuspendThread(IntPtr h); [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h); }
"@
  $poc = Get-Process win-input-poc | Select-Object -First 1; $null = $poc.Handle  # keep a handle so ExitCode is readable
  $main = $poc.Threads | Sort-Object StartTime | Select-Object -First 1
  $before = Get-Text
  StartSession; TypeAscii "ab"; Assert-Front; if ($HoldKey) { [K]::Key(0x44, $false) }
  $th = [T]::OpenThread(0x0002, $false, [uint32]$main.Id); [void][T]::SuspendThread($th); [void][T]::CloseHandle($th)
  $t0 = Get-Date
  $exited = $poc.WaitForExit(5000)
  $ms = [int]((Get-Date) - $t0).TotalMilliseconds
  if ($HoldKey) { [K]::Key(0x44, $true) }; Start-Sleep -Milliseconds 300
  TypeAscii "ok "; Start-Sleep -Milliseconds 400
  $results += [pscustomobject]@{ case = "stall, hold=$HoldKey"; exited = $exited; code = $(if ($exited) { $poc.ExitCode }); ms = $ms; added = (Get-Text).Substring($before.Length); title = [System.Windows.Automation.AutomationElement]::FromHandle($script:hwnd).Current.Name }
}
if ($Phase -eq "translate") {
  $tcases = [ordered]@{
    "ddi rwngf ddi" = "go jungle"
    "di rung di" = "go jungle"
    # No complete translation (word by word): Enter sends nothing.
    "caanr thaanj, ddichj owr buij" = ""
    "gom laij mid nhanh leen" = ""
    "cuwus tooi" = "help me"
    "ko dc" = ""
    ";zhx" = "HANGUL-OR-HAN"
  }
  foreach ($mode in ($Modes -split ',' | ForEach-Object { [int]$_ })) {
    SetMode $mode
    foreach ($typed in $tcases.Keys) {
      $before = Get-Text
      StartSession; TypeAscii $typed; Tap 0x0D; Start-Sleep -Milliseconds 700
      if ($tcases[$typed] -eq "") { Tap 0x1B; Start-Sleep -Milliseconds 300 }
      $got = ((Get-Text).Substring($before.Length)).TrimEnd("`n").TrimEnd([char]0x23CE)
      # ;zhx is the fixed sample with a surrogate pair: 22 UTF-16 units, starts with U+20BB7.
      $ok = if ($typed -eq ";zhx") { $got.Length -eq 12 -and [char]::ConvertToUtf32($got, 0) -eq 0x20BB7 } else { $got -ceq $tcases[$typed] }
      $results += [pscustomobject]@{ mode = $mode; case = $typed; ok = $ok; got = $got }
    }
  }
}
if ($Phase -eq "fixes") {
  function Title { [System.Windows.Automation.AutomationElement]::FromHandle($script:hwnd).Current.Name }
  function Check([string]$case, [string]$want, [scriptblock]$body) {
    $before = Get-Text
    & $body
    Start-Sleep -Milliseconds 700
    $got = ((Get-Text).Substring($before.Length)).TrimEnd("`n").TrimEnd([char]0x23CE)
    $ok = if ($want.StartsWith("re:")) { $got -cmatch $want.Substring(3) } else { $got -ceq $want }
    $script:results += [pscustomobject]@{ case = $case; ok = $ok; got = $got; title = (Title) }
  }
  SetMode 1
  Check "english: i did" "i did" { StartSession; TypeAscii "i did"; Tap 0x0D }
  Check "english: site a" "site a" { StartSession; TypeAscii "site a"; Tap 0x0D }
  Check "viet: lay do di" "take items" { StartSession; TypeAscii "lay do di"; Tap 0x0D }
  Check "word by word: Enter sends nothing" "" { StartSession; TypeAscii "tooi muoons ddi rwngf"; Tap 0x0D; Start-Sleep -Milliseconds 400; Tap 0x1B }
  # "toi muon di rung" with its marks, built from code points (this file stays ASCII).
  $vi = "t" + [char]0xF4 + "i mu" + [char]0x1ED1 + "n " + [char]0x111 + "i r" + [char]0x1EEB + "ng"
  Check "shift+enter sends the vietnamese" $vi { StartSession; TypeAscii "tooi muoons ddi rwngf"; Combo @($SHIFT) 0x0D }
  # Shift still down 600 ms after Enter: the send waits, and the page must get a plain Enter (no <S>).
  Check "shift released late" $vi {
    StartSession; TypeAscii "tooi muoons ddi rwngf"; Assert-Front
    [K]::Key($SHIFT, $false); Tap 0x0D; Start-Sleep -Milliseconds 600; [K]::Key($SHIFT, $true)
  }
  Check "enter after refused enter still works" "go jungle" { StartSession; TypeAscii "xyzw"; Tap 0x0D; Combo @($CTRL) 0x08; TypeAscii "ddi rwngf"; Tap 0x0D }
  Check "backspace keeps tone" "go jungle" { StartSession; TypeAscii "ddi rwngf"; Tap 0x08; TypeAscii "g"; Tap 0x0D }
  Check "ctrl+backspace" "go mid" { StartSession; TypeAscii "ddi rwngf"; Combo @($CTRL) 0x08; TypeAscii "mid"; Tap 0x0D }
  Check "numpad digits" "15 min" { StartSession; Tap 0x61; Tap 0x65; TypeAscii " phuts"; Tap 0x0D }
  Check "arrow is held back" "go jungle" { StartSession; TypeAscii "ddi"; Tap 0x25; TypeAscii " rwngf"; Tap 0x0D }
  # W held down before the session: the session ignores its auto-repeat. The press
  # before the session reaches the page; the Windows Telex IME may or may not show it.
  Check "held W auto-repeat" "re:^w?go$" {
    Assert-Front; [K]::Key(0x57, $false); Start-Sleep -Milliseconds 100
    StartSession
    for ($r = 0; $r -lt 5; $r++) { [K]::Key(0x57, $false); Start-Sleep -Milliseconds 30 }
    TypeAscii "ddi"; [K]::Key(0x57, $true); Tap 0x0D
  }
  # Enter held 150 ms: the sentence must wait for the release, and the page must see equal presses and releases.
  Check "slow Enter release" "go" {
    StartSession; TypeAscii "ddi"; Assert-Front; [K]::Key(0x0D, $false); Start-Sleep -Milliseconds 150; [K]::Key(0x0D, $true)
  }
  # Hold A while composing, press Ctrl, A auto-repeats, let go: the page must not be left with A down.
  Check "ctrl during held letter" "" {
    StartSession; Assert-Front; [K]::Key(0x41, $false); Start-Sleep -Milliseconds 30
    [K]::Key($CTRL, $false); [K]::Key(0x41, $false); Start-Sleep -Milliseconds 30; [K]::Key(0x41, $false)
    [K]::Key($CTRL, $true); [K]::Key(0x41, $true); Tap 0x1B
  }
  "final title (presses must equal releases, held must be empty): " + (Title)
}
if ($Phase -eq "pause") {
  $before = Get-Text; StartSession; TypeAscii "ko"; Tap 0x13; Start-Sleep -Milliseconds 600
  TypeAscii "bk "; Start-Sleep -Milliseconds 400
  $results += [pscustomobject]@{ mode = 0; case = "ko, Pause, bk-space"; added = (Get-Text).Substring($before.Length) }
}
if ($Phase -eq "idle") {
  $before = Get-Text; StartSession; TypeAscii "ko"; "waiting 33 s for idle cancel"; Start-Sleep -Seconds 33
  Assert-Front; TypeAscii "bk "; Start-Sleep -Milliseconds 400
  $results += [pscustomobject]@{ mode = 0; case = "ko, 33 s, bk-space"; added = (Get-Text).Substring($before.Length) }
}
if ($Phase -eq "focus") {
  # Another window takes the foreground mid-session; the session must end and send nothing.
  Start-Process powershell.exe -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSScriptRoot\poc-target.ps1`""
  $form = $null
  for ($i = 0; $i -lt 50 -and -not $form; $i++) {
    Start-Sleep -Milliseconds 200
    $form = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children,
      [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty, "POC TARGET"))
  }
  [K]::SetForegroundWindow($script:hwnd) | Out-Null; Start-Sleep -Milliseconds 400
  $before = Get-Text; StartSession; TypeAscii "ko"
  [K]::SetForegroundWindow([IntPtr]$form.Current.NativeWindowHandle) | Out-Null; Start-Sleep -Milliseconds 600
  "form in front: " + ([K]::GetForegroundWindow() -eq [IntPtr]$form.Current.NativeWindowHandle)
  [K]::SetForegroundWindow($script:hwnd) | Out-Null; Start-Sleep -Milliseconds 600
  Assert-Front; TypeAscii "bk "; Start-Sleep -Milliseconds 400
  $results += [pscustomobject]@{ mode = 0; case = "ko, switch away+back, bk-space"; added = (Get-Text).Substring($before.Length) }
}
$results | Format-Table -AutoSize | Out-String -Width 300
"FULLTEXT:"
Get-Text

