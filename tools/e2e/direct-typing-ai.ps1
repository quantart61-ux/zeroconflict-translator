param([string]$Exe = "", [switch]$KeepConfig, [string]$StartAfterHelper = "", [switch]$OtherCtrlShift)
# Direct typing (Ctrl+Shift+G) through the real app, end to end: a test
# instance (own identifier and settings, Mock connection) starts its typing
# helper; keys go into a plain WinForms text box; the box is read back.
# Checks the 2026-12-21 design: the AI translates whole sentences, Enter waits
# for it (at most 3 s), chat abbreviations are spelled out before the AI,
# a single known phrase is sent at once, and without a connection Enter sends
# nothing. Ctrl+Shift+G must be free: close any other ZeroConflict first.
# Another Vietnamese input method (Unikey, EVKey...) can run at the same time:
# start it before this script, or pass -StartAfterHelper <exe> to start it
# once the typing helper is up (its keyboard hook is then the newer one).
# -OtherCtrlShift presses Ctrl+Shift once before the control, to switch an
# input method like Unikey (which starts in English mode) to Vietnamese.
# The script then types Telex outside a session as a control and prints what
# the box received, so you can see whether that input method was active.
# Build first (Git Bash):
#   npx tauri build --debug --no-bundle --config '{"identifier":"app.zeroconflict.translator.e2e"}'
$ErrorActionPreference = 'Stop'
if (-not $Exe) { $Exe = Join-Path $PSScriptRoot "..\..\src-tauri\target\debug\zeroconflict-translator.exe" }
$Exe = (Resolve-Path $Exe).Path
Add-Type -AssemblyName System.Windows.Forms, UIAutomationClient, UIAutomationTypes
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class D {
  [StructLayout(LayoutKind.Sequential)] public struct KI { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit)] public struct IN { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KI ki; [FieldOffset(8)] public long p1; [FieldOffset(16)] public long p2; [FieldOffset(24)] public long p3; [FieldOffset(32)] public long p4; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, IN[] i, int size);
  [DllImport("user32.dll")] static extern uint MapVirtualKeyW(uint code, uint type);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  public static void Key(ushort vk, bool up) {
    var i = new IN[1]; i[0].type = 1; i[0].ki.vk = vk; i[0].ki.scan = (ushort)MapVirtualKeyW(vk, 0); i[0].ki.flags = up ? 2u : 0u;
    SendInput(1, i, Marshal.SizeOf(typeof(IN)));
  }
}
"@
$results = New-Object System.Collections.ArrayList
function Add-Result([string]$name, [bool]$ok, [string]$detail) {
  [void]$results.Add($ok)
  Write-Output ("{0}  {1}  {2}" -f ($(if ($ok) { "PASS" } else { "FAIL" })), $name, $detail)
}
$CTRL = 0x11; $SHIFT = 0x10; $ALT = 0x12

# The text box standing in for a chat box.
$form = New-Object Windows.Forms.Form
$form.Text = "ZC E2E CHAT"; $form.TopMost = $true; $form.StartPosition = 'Manual'
$form.Location = New-Object Drawing.Point(80, 400); $form.Size = New-Object Drawing.Size(700, 220)
$box = New-Object Windows.Forms.TextBox
$box.Multiline = $true; $box.AcceptsReturn = $true; $box.Dock = 'Fill'
$box.Font = New-Object Drawing.Font("Segoe UI", 13)
$form.Controls.Add($box)
$form.Show(); [Windows.Forms.Application]::DoEvents()

function Pump([int]$ms) { $sw = [Diagnostics.Stopwatch]::StartNew(); while ($sw.ElapsedMilliseconds -lt $ms) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 10 } }
function In-Front { [D]::GetForegroundWindow() -eq $form.Handle }
function Focus-Box {
  for ($i = 0; $i -lt 5 -and -not (In-Front); $i++) {
    [D]::Key($ALT, $false); [D]::Key($ALT, $true)
    [void][D]::SetForegroundWindow($form.Handle); $form.Activate(); Pump 200
  }
  $box.Focus() | Out-Null; Pump 100
  if (-not (In-Front)) { throw "the test box is not in front; stopped before sending keys" }
}
function Tap([int]$vk) { if (-not (In-Front)) { throw "focus lost; stopped" }; [D]::Key($vk, $false); Start-Sleep -Milliseconds 12; [D]::Key($vk, $true); Start-Sleep -Milliseconds 18 }
function Combo([int[]]$mods, [int]$vk) {
  if (-not (In-Front)) { throw "focus lost; stopped" }
  foreach ($m in $mods) { [D]::Key($m, $false) }
  [D]::Key($vk, $false); Start-Sleep -Milliseconds 20; [D]::Key($vk, $true)
  [array]::Reverse($mods); foreach ($m in $mods) { [D]::Key($m, $true) }
  Pump 250
}
function Type-Keys([string]$s) { foreach ($c in $s.ToCharArray()) { if ($c -eq ' ') { Tap 0x20 } elseif ($c -eq ',') { Tap 0xBC } else { Tap ([int][char]::ToUpper($c)) } } }
function Box-Text { [Windows.Forms.Application]::DoEvents(); $box.Text }
function Clear-Box { $box.Text = ""; Pump 50 }
function Wait-Box([string]$want, [int]$ms) {
  $sw = [Diagnostics.Stopwatch]::StartNew()
  while ($sw.ElapsedMilliseconds -lt $ms) { if ((Box-Text).Trim() -eq $want) { return [int]$sw.ElapsedMilliseconds }; Pump 20 }
  return -1
}
# Vietnamese built from code points (this file stays ASCII).
function V([int[]]$c) { -join ($c | ForEach-Object { [char]$_ }) }
$toiMuonDiRung = V 0x74,0xF4,0x69,0x20,0x6D,0x75,0x1ED1,0x6E,0x20,0x111,0x69,0x20,0x72,0x1EEB,0x6E,0x67
$moiNguoiDiMid = V 0x6D,0x1ECD,0x69,0x20,0x6E,0x67,0x1B0,0x1EDD,0x69,0x20,0x111,0x69,0x20,0x6D,0x69,0x64,0x20,0x111,0x69

function Start-Instance([string]$name, [bool]$withConnection) {
  $cfg = Join-Path $env:TEMP "zc-e2e-dt-$name-$(Get-Date -Format yyyyMMdd-HHmmss)"
  New-Item -ItemType Directory -Force $cfg | Out-Null
  $conns = @()
  if ($withConnection) { $conns = @(@{ id = "mock"; kind = "mock"; label = "Mock"; model = ""; endpoint = ""; enabled = $true; daily_limit = 0 }) }
  $settings = [ordered]@{
    ui_lang = "vi"; native_lang = "vi"; target_lang = "en"; enabled_target_langs = @("en")
    trigger_mode = "double_copy"; double_copy_window_ms = 500
    hotkey_quick_input = "Ctrl+Alt+F11"; hotkey_toggle_pause = ""; hotkey_pin_toast = ""
    hotkey_region = "Ctrl+Alt+F9"; hotkey_region_pick = "Ctrl+Alt+F10"; region = $null
    fast_translate = $false; ai_refine = $false; back_translate = $false; reply_follows_sender = $false
    direct_typing = $true; typing_method = "telex"; auto_paste_enabled = $false; game_name = ""
    connections = $conns; disclaimer_accepted = $true; launch_at_startup = $false
  }
  [IO.File]::WriteAllText((Join-Path $cfg "settings.json"), ($settings | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))
  $env:ZC_E2E_CONFIG_DIR = $cfg
  $p = Start-Process -FilePath $Exe -PassThru
  Remove-Item Env:\ZC_E2E_CONFIG_DIR
  # The typing helper is the same exe started with --direct-typing.
  $sw = [Diagnostics.Stopwatch]::StartNew(); $helper = $null
  while (-not $helper -and $sw.ElapsedMilliseconds -lt 15000) {
    $helper = Get-CimInstance Win32_Process -Filter "ParentProcessId=$($p.Id)" | Where-Object { $_.CommandLine -like "*--direct-typing*" }
    Pump 200
  }
  Pump 1500  # pipe connected and checked
  return @{ App = $p; Helper = $helper; Cfg = $cfg }
}
function Stop-Instance($inst) {
  if ($inst.App -and -not $inst.App.HasExited) { Stop-Process -Id $inst.App.Id -Force }
  if ($inst.Helper) { Stop-Process -Id $inst.Helper.ProcessId -Force -ErrorAction SilentlyContinue }
  Pump 800
  if (-not $KeepConfig) { Remove-Item -Recurse -Force $inst.Cfg -ErrorAction SilentlyContinue }
}

$inst = $null
try {
  # ------------------------------------------------ with an AI connection
  $inst = Start-Instance "ai" $true
  Add-Result "app starts its typing helper" ($null -ne $inst.Helper) "helper_pid=$($inst.Helper.ProcessId)"
  if ($StartAfterHelper) { $script:other = Start-Process -FilePath $StartAfterHelper -PassThru; Pump 3000; "started after the helper: $StartAfterHelper pid=$($script:other.Id)" }
  Focus-Box
  if ($OtherCtrlShift) { [D]::Key($CTRL, $false); [D]::Key($SHIFT, $false); Start-Sleep -Milliseconds 30; [D]::Key($SHIFT, $true); [D]::Key($CTRL, $true); Pump 400 }
  # Control: Telex typed outside a session. Another active input method turns it into
  # Vietnamese (letters may come out of order: these keys are faster than a person).
  Clear-Box; Type-Keys "tooi muoons "; Pump 400
  # An input method retypes letters itself and can still be at it: wait until
  # nothing has arrived for 600 ms, or a late letter lands in the next case.
  $quiet = 0; $last = Box-Text
  for ($i = 0; $i -lt 50 -and $quiet -lt 6; $i++) { Pump 100; $now = Box-Text; if ($now -ceq $last) { $quiet++ } else { $quiet = 0; $last = $now } }
  $ctl = (Box-Text).Trim()
  "control, outside a session: '$ctl' other_input_method_active=$([bool]($ctl -match '[^\x00-\x7F]'))"

  # 1. Enter right away: no AI answer yet, Enter waits for it, then sends it.
  Clear-Box; Combo @($CTRL, $SHIFT) 0x47
  Type-Keys "tooi muoons ddi rwngf"; Tap 0x0D
  $ms = Wait-Box "[EN] $toiMuonDiRung" 3000
  Add-Result "Enter at once waits for the AI and sends the whole sentence" ($ms -ge 0 -and $ms -lt 1600) "after_enter_ms=$ms box='$((Box-Text).Trim())'"

  # 2. Abbreviations are spelled out before the AI.
  Clear-Box; Combo @($CTRL, $SHIFT) 0x47
  Type-Keys "mn ddi mid ddi"; Pump 900; Tap 0x0D
  $ms = Wait-Box "[EN] $moiNguoiDiMid" 2000
  Add-Result "chat abbreviations reach the AI spelled out (mn)" ($ms -ge 0) "ms=$ms box='$((Box-Text).Trim())'"

  # 3. One known phrase is sent at once, without the AI.
  Clear-Box; Combo @($CTRL, $SHIFT) 0x47
  Type-Keys "gom laij"; Tap 0x0D
  $ms = Wait-Box "group up" 1500
  Add-Result "a single known phrase is sent at once" ($ms -ge 0 -and $ms -lt 600) "ms=$ms box='$((Box-Text).Trim())'"

  # 4. Shift+Enter sends the Vietnamese as typed.
  Clear-Box; Combo @($CTRL, $SHIFT) 0x47
  Type-Keys "tooi muoons ddi rwngf"
  [D]::Key($SHIFT, $false); Tap 0x0D; [D]::Key($SHIFT, $true)
  $ms = Wait-Box $toiMuonDiRung 3000
  Add-Result "Shift+Enter sends the Vietnamese" ($ms -ge 0) "ms=$ms box='$((Box-Text).Trim())'"
  Stop-Instance $inst; $inst = $null

  # ------------------------------------------------ without any connection
  $inst = Start-Instance "noai" $false
  Focus-Box
  Clear-Box; Combo @($CTRL, $SHIFT) 0x47
  Type-Keys "tooi muoons ddi rwngf"; Pump 600; Tap 0x0D; Pump 2000
  $left = (Box-Text).Trim()
  Add-Result "without a connection Enter sends nothing (no word-by-word English)" ($left -eq "") "box='$left'"
  Tap 0x1B; Pump 300
  Add-Result "Esc ends the session; no key leaked into the box" ((Box-Text).Trim() -eq "") "box='$((Box-Text).Trim())'"
} finally {
  if ($inst) { Stop-Instance $inst }
  if ($script:other -and -not $script:other.HasExited) { Stop-Process -Id $script:other.Id -Force }
  $form.Close()
}
$pass = @($results | Where-Object { $_ }).Count
Write-Output "SUMMARY $pass/$($results.Count) passed"
exit ($results.Count - $pass)
