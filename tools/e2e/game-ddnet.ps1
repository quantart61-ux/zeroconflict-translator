# Direct typing in a real borderless game: DDNet (open source, no anti-cheat), on a
# local server of its own bound to 127.0.0.1. Reads what the server received from
# its chat log. Keys are only sent while the DDNet window is in front.
#
# Setup (see README.md): DDNet-Server.exe with stdout redirected to -ServerLog, and
# DDNet.exe connected to it; the win-input PoC (or the app's helper) running.
# -List: sentences separated by "|"; "S:" in front sends with Shift+Enter.
# -GapMs: wait after each Enter; under ~3 s the server mutes the player for spam.
param([string]$ServerLog, [string]$Modes = "1,2,3", [string]$List = "ddi rwngf ddi|S:ddi rwngf|;ko|;zh|;zhx", [int]$GapMs = 3000)
$ErrorActionPreference = 'Stop'
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public static class G {
  [StructLayout(LayoutKind.Sequential)] public struct KI { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit)] public struct IN { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KI ki; [FieldOffset(8)] public long p1; [FieldOffset(16)] public long p2; [FieldOffset(24)] public long p3; [FieldOffset(32)] public long p4; }
  [DllImport("user32.dll")] public static extern uint SendInput(uint n, IN[] i, int size);
  [DllImport("user32.dll")] public static extern uint MapVirtualKeyW(uint c, uint t);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  public static void Key(ushort vk, bool up) { var i = new IN[1]; i[0].type = 1; i[0].ki.vk = vk; i[0].ki.scan = (ushort)MapVirtualKeyW(vk, 0); i[0].ki.flags = up ? 2u : 0u; SendInput(1, i, Marshal.SizeOf(typeof(IN))); }
}
"@
$game = Get-Process DDNet -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne [IntPtr]::Zero } | Select-Object -First 1
if (-not $game) { throw "DDNet client window not found" }
$hwnd = $game.MainWindowHandle
[G]::Key(0x12, $false); [G]::Key(0x12, $true); [void][G]::SetForegroundWindow($hwnd); Start-Sleep -Milliseconds 500
function Assert-Front { if ([G]::GetForegroundWindow() -ne $hwnd) { throw "DDNet is not in front; stopped before sending keys" } }
function Tap([int]$vk) { Assert-Front; [G]::Key($vk, $false); Start-Sleep -Milliseconds 15; [G]::Key($vk, $true); Start-Sleep -Milliseconds 35 }
function VkOf([char]$c) { switch ($c) { ' ' {0x20} ',' {0xBC} ';' {0xBA} default { [int][char]::ToUpper($c) } } }
# Modifiers are always released, even when a check stops the run (no stuck Ctrl/Shift).
function Ctrl-Shift([int]$vk) { Assert-Front; try { [G]::Key(0x11, $false); [G]::Key(0x10, $false); Tap $vk } finally { [G]::Key(0x10, $true); [G]::Key(0x11, $true) }; Start-Sleep -Milliseconds 300 }
function Chat-Lines { Get-Content $ServerLog -Encoding UTF8 | Where-Object { $_ -match ' chat: \d+:-?\d+:zc-test: ' } | ForEach-Object { ($_ -split ':zc-test: ', 2)[1] } }

function FromCodes([int[]]$c) { -join ($c | ForEach-Object { [char]$_ }) }
$want = @{
  "ddi rwngf ddi" = "go jungle"
  "ddi rwngf" = (FromCodes 0x0111,0x0069,0x0020,0x0072,0x1EEB,0x006E,0x0067)
  ";ko" = (FromCodes 0xC815,0xAE00,0x0020,0xAC31,0x0020,0xC640,0xC918,0x002C,0x0020,0xBBF8,0xB4DC,0x0020,0xC704,0xD5D8,0xD574)
  ";zh" = (FromCodes 0x6211,0x4EEC,0x53BB,0x6253,0x5C0F,0x9F99,0x5427)
}
$results = @()
foreach ($mode in ($Modes -split ',' | ForEach-Object { [int]$_ })) {
  Ctrl-Shift (0x30 + $mode)
  foreach ($s in ($List -split '\|')) {
    $shift = $s.StartsWith("S:"); if ($shift) { $s = $s.Substring(2) }
    $n0 = @(Chat-Lines).Count
    Tap 0x54; Start-Sleep -Milliseconds 300            # T: open the game's chat
    Ctrl-Shift 0x47                                    # Ctrl+Shift+G: start a session
    foreach ($c in $s.ToCharArray()) { Tap (VkOf $c) }
    Start-Sleep -Milliseconds 200
    if ($shift) { Assert-Front; try { [G]::Key(0x10, $false); Tap 0x0D } finally { [G]::Key(0x10, $true) } } else { Tap 0x0D }
    Start-Sleep -Milliseconds $GapMs
    $new = @(Chat-Lines | Select-Object -Skip $n0)
    $got = if ($new.Count) { $new[-1] } else { "" }
    $ok = if ($s -eq ";zhx") { $got.Length -ge 12 -and [char]::ConvertToUtf32($got, 0) -eq 0x20BB7 } else { $new.Count -eq 1 -and $got -ceq $want[$s] }
    $results += [pscustomobject]@{ mode = $mode; sent = $(if ($shift) { "S:" + $s } else { $s }); ok = $ok; lines = $new.Count; got = $got }
  }
}
$results | Format-Table -AutoSize | Out-String -Width 300
