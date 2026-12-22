# -List: sentences separated by "|" (powershell -File passes one string).
# -WaitMs: pause before Enter, e.g. 4000 to let the AI tier answer.
# -Mode: output mode 1/2/3 (Ctrl+Shift+1..3); 0 leaves it as is.
# A sentence starting with "S:" is sent with Shift+Enter (the Vietnamese as typed).
param([string]$List = "ddi rwngf ddi|caanr thaanj, ddichj owr buij|cuwus tooi", [int]$WaitMs = 200, [int]$Mode = 0)
$Sentences = $List -split '\|'
# Real-input test in skribbl.io: real mouse click into the chat box, then the
# direct-typing helper (Ctrl+Shift+G, Telex, Enter). Reads the box and chat via CDP.
. "$PSScriptRoot\cdp.ps1"
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public static class S {
  [StructLayout(LayoutKind.Sequential)] public struct KI { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
  [StructLayout(LayoutKind.Explicit)] public struct IN { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KI ki; [FieldOffset(8)] public long p1; [FieldOffset(16)] public long p2; [FieldOffset(24)] public long p3; [FieldOffset(32)] public long p4; }
  [DllImport("user32.dll")] public static extern uint SendInput(uint n, IN[] i, int size);
  [DllImport("user32.dll")] public static extern uint MapVirtualKeyW(uint c, uint t);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  [StructLayout(LayoutKind.Sequential)] public struct R { public int l, t, r, b; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
  public static void Key(ushort vk, bool up) { var i = new IN[1]; i[0].type = 1; i[0].ki.vk = vk; i[0].ki.scan = (ushort)MapVirtualKeyW(vk, 0); i[0].ki.flags = up ? 2u : 0u; SendInput(1, i, Marshal.SizeOf(typeof(IN))); }
  public static void Click() { var i = new IN[2]; i[0].type = 0; i[0].p2 = ((long)2) << 32; i[1].type = 0; i[1].p2 = ((long)4) << 32; SendInput(2, i, Marshal.SizeOf(typeof(IN))); }
  public static string Front() { var sb = new StringBuilder(256); GetWindowTextW(GetForegroundWindow(), sb, 256); return sb.ToString(); }
}
"@
$box = @'
Array.from(document.querySelectorAll('input')).find(e => e.placeholder && e.placeholder.startsWith('Type your guess') && e.offsetParent !== null)
'@
$state = "(() => { const i = $box; return 'box=[' + i.value + '] focused=' + (document.activeElement === i) })()"
$where = "(() => { const i = $box; const b = i.getBoundingClientRect(); const d = devicePixelRatio; const bx = (outerWidth - innerWidth) / 2; return Math.round((screenX + bx + b.x + b.width / 2) * d) + ' ' + Math.round((screenY + outerHeight - innerHeight - bx + b.y + b.height / 2) * d) })()"
$chat = @'
(document.querySelector('.chat-content') || document.body).innerText.split('\n').filter(x => x.trim()).slice(-6).join('\n')
'@
function Tap([int]$vk) { [S]::Key($vk,$false); Start-Sleep -Milliseconds 15; [S]::Key($vk,$true); Start-Sleep -Milliseconds 35 }
function VkOf([char]$c) { switch ($c) { ' ' {0x20} ',' {0xBC} ';' {0xBA} default { [int][char]::ToUpper($c) } } }

[void][S]::SetProcessDpiAwarenessContext([IntPtr]-4)
$edge = Get-Process msedge | Where-Object { $_.MainWindowTitle -like '*skribbl*' } | Select-Object -First 1
if (-not $edge) { throw "skribbl window not found" }
[S]::Key(0x12,$false); [S]::Key(0x12,$true); [void][S]::SetForegroundWindow($edge.MainWindowHandle); Start-Sleep -Milliseconds 400
if ([S]::IsIconic($edge.MainWindowHandle)) { [void][S]::ShowWindow($edge.MainWindowHandle, 9); Start-Sleep -Milliseconds 500 }
$rc = New-Object S+R; [void][S]::GetWindowRect($edge.MainWindowHandle, [ref]$rc); "edge window rect: $($rc.l),$($rc.t) - $($rc.r),$($rc.b)"
"page says: " + (Cdp-Eval "screenX + ',' + screenY + ' outer ' + outerWidth + 'x' + outerHeight + ' inner ' + innerWidth + 'x' + innerHeight + ' dpr ' + devicePixelRatio")
$xy = (Cdp-Eval $where) -split ' '
"click chat box at $($xy -join ',')"
[void][S]::SetCursorPos([int]$xy[0], [int]$xy[1]); Start-Sleep -Milliseconds 100; [S]::Click(); Start-Sleep -Milliseconds 300
"front=" + [S]::Front() + " | " + (Cdp-Eval $state)
Tap 0x58; Tap 0x59; Start-Sleep -Milliseconds 200
"plain XY without helper: " + (Cdp-Eval $state)
Tap 0x08; Tap 0x08
if ($Mode) { [S]::Key(0x11,$false); [S]::Key(0x10,$false); Tap (0x30 + $Mode); [S]::Key(0x10,$true); [S]::Key(0x11,$true); Start-Sleep -Milliseconds 400 }
foreach ($s in $Sentences) {
  $shift = $s.StartsWith("S:"); if ($shift) { $s = $s.Substring(2) }
  if ([S]::Front() -notlike '*skribbl*') { throw "game not in front: $([S]::Front())" }
  [S]::Key(0x11,$false); [S]::Key(0x10,$false); Tap 0x47; [S]::Key(0x10,$true); [S]::Key(0x11,$true); Start-Sleep -Milliseconds 250
  foreach ($c in $s.ToCharArray()) { Tap (VkOf $c) }
  Start-Sleep -Milliseconds $WaitMs
  "typed [$s] before Enter: " + (Cdp-Eval $state)
  if ($shift) { [S]::Key(0x10,$false); Tap 0x0D; [S]::Key(0x10,$true) } else { Tap 0x0D }; Start-Sleep -Milliseconds 900
}
"--- chat:"
Cdp-Eval $chat

