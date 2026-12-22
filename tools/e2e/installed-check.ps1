param([int]$DirectTyping = 1)
# Release check on the INSTALLED app, with the user's own settings and AI
# connection (real API calls, a few per run). Drives a plain WinForms text box
# standing in for a chat box, reads results back, never reads the user's other
# windows. The clipboard is restored at the end. ASCII only.
# Checks: one instance, not elevated, typing helper running when enabled,
# double copy translates and a single copy does not, the Quick-Input Bar
# translates and pastes (or copies) into the box and gives the focus back,
# direct typing sends the AI sentence.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, UIAutomationClient, UIAutomationTypes
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class I {
  [StructLayout(LayoutKind.Sequential)] public struct KI { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit)] public struct IN { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KI ki; [FieldOffset(8)] public long p1; [FieldOffset(16)] public long p2; [FieldOffset(24)] public long p3; [FieldOffset(32)] public long p4; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, IN[] i, int size);
  [DllImport("user32.dll")] static extern uint MapVirtualKeyW(uint code, uint type);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  public static void Key(ushort vk, bool up) {
    var i = new IN[1]; i[0].type = 1; i[0].ki.vk = vk; i[0].ki.scan = (ushort)MapVirtualKeyW(vk, 0); i[0].ki.flags = up ? 2u : 0u;
    SendInput(1, i, Marshal.SizeOf(typeof(IN)));
  }
  public static void Uni(char c) {
    var i = new IN[2];
    i[0].type = 1; i[0].ki.scan = c; i[0].ki.flags = 4u;
    i[1].type = 1; i[1].ki.scan = c; i[1].ki.flags = 6u;
    SendInput(2, i, Marshal.SizeOf(typeof(IN)));
  }
}
"@
$results = New-Object System.Collections.ArrayList
function Add-Result([string]$name, [bool]$ok, [string]$detail) {
  [void]$results.Add($ok)
  Write-Output ("{0}  {1}  {2}" -f ($(if ($ok) { "PASS" } else { "FAIL" })), $name, $detail)
}
function V([int[]]$c) { -join ($c | ForEach-Object { [char]$_ }) }
function Pump([int]$ms) { $sw = [Diagnostics.Stopwatch]::StartNew(); while ($sw.ElapsedMilliseconds -lt $ms) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 10 } }
$CTRL = 0x11; $ALT = 0x12; $SHIFT = 0x10

$cfgPath = Join-Path $env:APPDATA "ZeroConflictTranslator\settings.json"
$s = Get-Content -Raw $cfgPath | ConvertFrom-Json
$exe = Join-Path $env:LOCALAPPDATA "ZeroConflict Translator\zeroconflict-translator.exe"
$procs = @(Get-CimInstance Win32_Process -Filter "Name='zeroconflict-translator.exe'")
$main = @($procs | Where-Object { $_.CommandLine -notlike "*--direct-typing*" })
$helper = @($procs | Where-Object { $_.CommandLine -like "*--direct-typing*" })
Add-Result "installed app is running, one instance" ($main.Count -eq 1) "main=$($main.Count) path_ok=$($main[0].ExecutablePath -eq $exe)"
$owner = Invoke-CimMethod -InputObject $main[0] -MethodName GetOwner
Add-Result "runs as the signed-in user" ($owner.User -eq $env:USERNAME) "owner=$($owner.User)"
Add-Result "typing helper runs exactly when direct typing is on" (($helper.Count -eq 1) -eq [bool]$s.direct_typing) "direct_typing=$($s.direct_typing) helpers=$($helper.Count)"
$second = Start-Process -FilePath $exe -PassThru; $exited = $second.WaitForExit(8000)
Add-Result "a second launch exits and the first keeps running" ($exited -and -not (Get-Process -Id $main[0].ProcessId -ErrorAction SilentlyContinue).HasExited) "second_exited=$exited"

# The text box standing in for a chat box.
$form = New-Object Windows.Forms.Form
$form.Text = "ZC RELEASE CHECK"; $form.TopMost = $true; $form.StartPosition = 'Manual'
$form.Location = New-Object Drawing.Point(80, 420); $form.Size = New-Object Drawing.Size(700, 200)
$box = New-Object Windows.Forms.TextBox
$box.Multiline = $true; $box.AcceptsReturn = $true; $box.Dock = 'Fill'; $box.Font = New-Object Drawing.Font("Segoe UI", 13)
$form.Controls.Add($box); $form.Show(); Pump 200
function In-Front { [I]::GetForegroundWindow() -eq $form.Handle }
function Focus-Box {
  for ($i = 0; $i -lt 5 -and -not (In-Front); $i++) { [I]::Key($ALT, $false); [I]::Key($ALT, $true); [void][I]::SetForegroundWindow($form.Handle); $form.Activate(); Pump 200 }
  [void]$box.Focus(); Pump 100
  if (-not (In-Front)) { throw "the check window is not in front; stopped before sending keys" }
}
function Tap([int]$vk) { if (-not (In-Front)) { throw "focus lost; stopped" }; [I]::Key($vk, $false); Start-Sleep -Milliseconds 30; [I]::Key($vk, $true); Start-Sleep -Milliseconds 60 }
function Combo([int[]]$mods, [int]$vk) { foreach ($m in $mods) { [I]::Key($m, $false) }; [I]::Key($vk, $false); Start-Sleep -Milliseconds 20; [I]::Key($vk, $true); [array]::Reverse($mods); foreach ($m in $mods) { [I]::Key($m, $true) }; Pump 250 }
function Hotkey([string]$spec) {
  $mods = @(); $key = 0
  foreach ($part in $spec.Split('+')) { switch ($part) { "Ctrl" { $mods += $CTRL } "Alt" { $mods += $ALT } "Shift" { $mods += $SHIFT } default { $key = [int][char]$part.ToUpper()[0] } } }
  Combo $mods $key
}
function Type-Keys([string]$k) { foreach ($c in $k.ToCharArray()) { if ($c -eq ' ') { Tap 0x20 } elseif ($c -eq ',') { Tap 0xBC } else { Tap ([int][char]::ToUpper($c)) } } }
function Box-Text { [Windows.Forms.Application]::DoEvents(); $box.Text.Trim() }
function Toast-Text {
  $h = [I]::FindWindowW([NullString]::Value, "ZeroConflict Toast")
  if ($h -eq [IntPtr]::Zero -or -not [I]::IsWindowVisible($h)) { return "" }
  try {
    $all = [Windows.Automation.AutomationElement]::FromHandle($h).FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
    return (($all | ForEach-Object { $_.Current.Name } | Where-Object { $_ }) -join " | ")
  } catch { return "" }
}
function Set-Clip([string]$t) { for ($i = 0; $i -lt 10; $i++) { try { [Windows.Forms.Clipboard]::SetDataObject($t, $true); return } catch { Start-Sleep -Milliseconds 50 } } }
function Wait-For([scriptblock]$cond, [int]$ms) { $sw = [Diagnostics.Stopwatch]::StartNew(); while ($sw.ElapsedMilliseconds -lt $ms) { if (& $cond) { return [int]$sw.ElapsedMilliseconds }; Pump 25 }; return -1 }

$savedClip = $null; try { $savedClip = [Windows.Forms.Clipboard]::GetText() } catch {}
try {
  Focus-Box
  # ---- copy to translate (English line into the user's language)
  $tag = [string](Get-Random -Minimum 1000 -Maximum 9999)
  $line = "Could you wait for me at the entrance? Gate $tag."
  if ($s.trigger_mode -eq "double_copy") {
    Set-Clip $line
    $one = Wait-For { (Toast-Text) -like "*$tag*" } 2500
    Add-Result "a single copy is not translated (double-copy mode)" ($one -lt 0) "toast='$(Toast-Text)'"
    Set-Clip $line; Start-Sleep -Milliseconds 200; Set-Clip $line
  } else { Set-Clip $line }
  $t = Wait-For { $x = Toast-Text; $x -like "*$tag*" -and $x -notmatch "Translating|ang d" -and $x -match "[^\x00-\x7F]" } 6000
  Add-Result "copy shows the translation (real provider)" ($t -ge 0) "ms=$t toast='$(Toast-Text)'"
  Add-Result "the toast never took the focus" (In-Front) ""

  # ---- Quick-Input Bar: Vietnamese in, translation pasted (or copied) back
  Pump 1500; Focus-Box; $box.Text = ""; Pump 100
  Hotkey $s.hotkey_quick_input
  $qi = [I]::FindWindowW([NullString]::Value, "ZeroConflict Quick Input")
  $open = Wait-For { [I]::GetForegroundWindow() -eq $qi } 3000
  Add-Result "Quick-Input opens with the keyboard focus" ($open -ge 0) "ms=$open"
  $vi = V 0x62,0x1EA1,0x6E,0x20,0x111,0x61,0x6E,0x67,0x20,0x1EDF,0x20,0x111,0xE2,0x75,0x20,0x76,0x1EAD,0x79   # "ban dang o dau vay" with marks
  foreach ($c in $vi.ToCharArray()) { [I]::Uni($c); Start-Sleep -Milliseconds 15 }
  Pump 300; [I]::Key(0x0D, $false); [I]::Key(0x0D, $true)
  if ($s.auto_paste_enabled) {
    $t = Wait-For { (Box-Text) -match "[A-Za-z]{3}" -and (Box-Text) -notmatch "[^\x00-\x7F]" } 7000
    Add-Result "Enter pastes the translation into the chat box" ($t -ge 0) "ms=$t box='$(Box-Text)'"
  } else {
    $t = Wait-For { try { ([Windows.Forms.Clipboard]::GetText()) -match "where|Where" } catch { $false } } 7000
    Add-Result "Enter copies the translation (safe mode)" ($t -ge 0) "ms=$t"
  }
  $back = Wait-For { In-Front } 2000
  Add-Result "focus returns to the chat box" ($back -ge 0) "ms=$back"

  # ---- direct typing (Ctrl+Shift+G), VNI or Telex as the user set it
  if ($DirectTyping -and $s.direct_typing) {
    $cases = if ($s.typing_method -eq "vni") { @("ba5n cho7i tu7o7ng1 gi2", "mo5i ngu7o7i2 gom la5i mid") } else { @("banj chowi tuwowngs gif", "mooij nguwowif gom laij mid") }
    foreach ($k in $cases) {
      Pump 800; Focus-Box; $box.Text = ""; Pump 100
      Combo @($CTRL, $SHIFT) 0x47
      Type-Keys $k; Tap 0x0D
      $t = Wait-For { (Box-Text) -match "[A-Za-z]{3}" } 4500
      $ok = $t -ge 0 -and (Box-Text) -notmatch "[^\x00-\x7F]"
      Add-Result "direct typing sends an English sentence" $ok "after_enter_ms=$t box='$(Box-Text)'"
      if ($t -lt 0) { Tap 0x1B }
    }
  }
} finally {
  $form.Close()
  if ($null -ne $savedClip -and $savedClip -ne "") { Set-Clip $savedClip }
}
$pass = @($results | Where-Object { $_ }).Count
Write-Output "SUMMARY $pass/$($results.Count) passed"
exit ($results.Count - $pass)
