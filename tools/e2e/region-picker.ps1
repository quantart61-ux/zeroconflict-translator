# Region picker escape test (real app, debug test instance).
#
# Start a test instance first (separate settings folder, separate identifier),
# with region hotkeys Ctrl+Alt+F9 / Ctrl+Alt+F10 and no saved region, then run:
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/e2e/region-picker.ps1 -AppPid <pid>
# Against an installed app whose region hotkey is Ctrl+Alt+R: add -HotkeyVk 0x52
# (leave out -ConfigDir there so the drag case does not change its saved region).
#
# Checks: the first press shows the picker (no lost open event), Esc closes it
# and gives focus back, the hotkey toggles it, spamming never leaves it stuck,
# Esc is held only while it is open, idle and Alt+Tab close it.
# ASCII only (PowerShell 5.1 reads files without BOM as ANSI).

param([Parameter(Mandatory = $true)][int]$AppPid, [string]$ConfigDir = "", [int]$HotkeyVk = 0x78)

Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class ZcRp {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool RegisterHotKey(IntPtr h, int id, uint mods, uint vk);
  [DllImport("user32.dll")] public static extern bool UnregisterHotKey(IntPtr h, int id);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint code, uint type);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int dx, int dy, uint d, UIntPtr e);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  public static void Drag(int x1, int y1, int x2, int y2) {
    SetCursorPos(x1, y1); System.Threading.Thread.Sleep(80);
    mouse_event(2, 0, 0, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(80);
    for (int i = 1; i <= 10; i++) { SetCursorPos(x1 + (x2 - x1) * i / 10, y1 + (y2 - y1) * i / 10); System.Threading.Thread.Sleep(25); }
    mouse_event(4, 0, 0, 0, UIntPtr.Zero);
  }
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
  static void K(byte vk, bool up) {
    keybd_event(vk, (byte)MapVirtualKey(vk, 0), (up ? 2u : 0u), UIntPtr.Zero);
  }
  public static void Combo(byte[] mods, byte key) {
    foreach (var m in mods) K(m, false);
    K(key, false); K(key, true);
    for (int i = mods.Length - 1; i >= 0; i--) K(mods[i], true);
  }
}
"@

$VK_CTRL = 0x11; $VK_ALT = 0x12; $VK_TAB = 0x09; $VK_ESC = 0x1B; $VK_F9 = 0x78
$results = New-Object System.Collections.ArrayList

function Get-Picker { [ZcRp]::Find([uint32]$AppPid, "ZeroConflict Region") }
function Test-Shown { $h = Get-Picker; ($h -ne [IntPtr]::Zero) -and [ZcRp]::IsWindowVisible($h) }
function Wait-State([bool]$want, [int]$ms) {
  $sw = [Diagnostics.Stopwatch]::StartNew()
  while ($sw.ElapsedMilliseconds -lt $ms) {
    if ((Test-Shown) -eq $want) { return $sw.ElapsedMilliseconds }
    Start-Sleep -Milliseconds 25
  }
  return -1
}
function Press-Hotkey { [ZcRp]::Combo([byte[]]@($VK_CTRL, $VK_ALT), [byte]$HotkeyVk) }
function Press-Esc { [ZcRp]::Combo([byte[]]@(), $VK_ESC) }
function Test-EscFree {
  # True when no program holds Esc as a global hotkey.
  $ok = [ZcRp]::RegisterHotKey([IntPtr]::Zero, 0x5A01, 0, $VK_ESC)
  if ($ok) { [void][ZcRp]::UnregisterHotKey([IntPtr]::Zero, 0x5A01) }
  return $ok
}
function Add-Result($name, $pass, $detail) {
  [void]$results.Add([pscustomobject]@{ Case = $name; Pass = $pass; Detail = $detail })
  $mark = if ($pass) { "PASS" } else { "FAIL" }
  Write-Output ("{0}  {1}  {2}" -f $mark, $name, $detail)
}
function Close-IfOpen { if (Test-Shown) { Press-Esc; [void](Wait-State $false 1500) } }

$before = [ZcRp]::GetForegroundWindow()

# 1. First press after start: the picker must appear (the bug: nothing showed).
Press-Hotkey
$t = Wait-State $true 2500
$fgIsPicker = ([ZcRp]::GetForegroundWindow() -eq (Get-Picker))
Add-Result "first press shows picker" ($t -ge 0 -and $fgIsPicker) ("shown_ms=$t picker_has_focus=$fgIsPicker")

# 2. While shown, the app holds Esc; Esc closes and gives focus back.
# The app takes Esc just after the window appears; probing at that instant could even
# take Esc before the app does.
Start-Sleep -Milliseconds 300
$escHeld = -not (Test-EscFree)
Press-Esc
$t = Wait-State $false 1500
Start-Sleep -Milliseconds 200
$back = ([ZcRp]::GetForegroundWindow() -eq $before)
$escFree = Test-EscFree
Add-Result "Esc closes, focus back, Esc released" ($escHeld -and $t -ge 0 -and $back -and $escFree) ("esc_held_while_open=$escHeld hidden_ms=$t focus_back=$back esc_free_after=$escFree")

# 3. Hotkey again closes it.
Press-Hotkey
$a = Wait-State $true 2500
Start-Sleep -Milliseconds 300
Press-Hotkey
$b = Wait-State $false 1500
Start-Sleep -Milliseconds 200
$back = ([ZcRp]::GetForegroundWindow() -eq $before)
Add-Result "hotkey toggles closed" ($a -ge 0 -and $b -ge 0 -and $back -and (Test-EscFree)) ("shown_ms=$a hidden_ms=$b focus_back=$back")

# 4. Spam: 7 presses 60 ms apart, then settle. Whatever the end state, Esc
#    (or nothing) must leave no picker, focus back and Esc free.
for ($i = 0; $i -lt 7; $i++) { Press-Hotkey; Start-Sleep -Milliseconds 60 }
Start-Sleep -Milliseconds 2600
$shownAfterSpam = Test-Shown
Close-IfOpen
Start-Sleep -Milliseconds 300
$back = ([ZcRp]::GetForegroundWindow() -eq $before)
Add-Result "spam leaves no stuck picker" ((-not (Test-Shown)) -and $back -and (Test-EscFree)) ("shown_after_spam=$shownAfterSpam focus_back=$back")

# 5. Alt+Tab away: the picker closes by itself.
Press-Hotkey
$a = Wait-State $true 2500
Start-Sleep -Milliseconds 300
[ZcRp]::Combo([byte[]]@($VK_ALT), $VK_TAB)
$b = Wait-State $false 3000
Add-Result "Alt+Tab away closes it" ($a -ge 0 -and $b -ge 0 -and (Test-EscFree)) ("shown_ms=$a hidden_ms=$b")
Close-IfOpen

# 6. Idle: no mouse movement for 20 s closes it (moving the mouse restarts the count).
Start-Sleep -Milliseconds 500
Press-Hotkey
$a = Wait-State $true 2500
$b = Wait-State $false 45000
Add-Result "idle closes it" ($a -ge 0 -and $b -ge 0 -and (Test-EscFree)) ("shown_ms=$a hidden_after_ms=$b (20000 expected if the mouse stayed still)")
Close-IfOpen

# 7. Drag a box: the picker closes and the region is saved (needs -ConfigDir).
if ($ConfigDir) {
  Press-Hotkey
  $a = Wait-State $true 2500
  Start-Sleep -Milliseconds 300
  $r = New-Object ZcRp+RECT
  [void][ZcRp]::GetWindowRect((Get-Picker), [ref]$r)
  $x = $r.L + 200; $y = $r.T + 200
  [ZcRp]::Drag($x, $y, $x + 300, $y + 120)
  $b = Wait-State $false 2000
  Start-Sleep -Milliseconds 800
  $saved = (Get-Content -Raw (Join-Path $ConfigDir "settings.json") | ConvertFrom-Json).region
  $ok = $a -ge 0 -and $b -ge 0 -and $null -ne $saved -and (Test-EscFree)
  Add-Result "drag saves the region" $ok ("shown_ms=$a hidden_ms=$b region=" + ($saved | ConvertTo-Json -Compress))
  Close-IfOpen
}

$failed = @($results | Where-Object { -not $_.Pass }).Count
Write-Output ("SUMMARY {0}/{1} passed" -f ($results.Count - $failed), $results.Count)
