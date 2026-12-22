param([string]$Exe = "", [int]$Minutes = 30, [int]$EveryMs = 2000, [string]$Trigger = "single_copy")
# Long run of the real app: a test instance (own identifier and settings,
# Mock provider) translates a new copied line every $EveryMs for $Minutes.
# Samples the app's memory and handle counts once a minute and reports the
# trend. Distinct lines, so the RAM cache fills and evicts. The clipboard is
# restored at the end. ASCII only.
# With -Trigger double_copy every line is copied once: the app must translate
# none of them (usage stays empty), however the writer publishes its formats.
# Build first (Git Bash):
#   npx tauri build --debug --no-bundle --config '{"identifier":"app.zeroconflict.translator.e2e"}'
$ErrorActionPreference = 'Stop'
if (-not $Exe) { $Exe = Join-Path $PSScriptRoot "..\..\src-tauri\target\debug\zeroconflict-translator.exe" }
$Exe = (Resolve-Path $Exe).Path
Add-Type -AssemblyName System.Windows.Forms

$cfg = Join-Path $env:TEMP "zc-e2e-soak-$(Get-Date -Format yyyyMMdd-HHmmss)"
New-Item -ItemType Directory -Force $cfg | Out-Null
$settings = [ordered]@{
  ui_lang = "en"; native_lang = "vi"; target_lang = "en"; enabled_target_langs = @("en")
  trigger_mode = $Trigger; double_copy_window_ms = 500
  hotkey_quick_input = "Ctrl+Alt+F11"; hotkey_toggle_pause = ""; hotkey_pin_toast = ""
  hotkey_region = "Ctrl+Alt+F9"; hotkey_region_pick = "Ctrl+Alt+F10"; region = $null
  direct_typing = $false; auto_paste_enabled = $false; fast_translate = $false; ai_refine = $false
  connections = @(@{ id = "mock"; kind = "mock"; label = "Mock"; model = ""; endpoint = ""; enabled = $true; daily_limit = 0 })
  disclaimer_accepted = $true; launch_at_startup = $false
}
[IO.File]::WriteAllText((Join-Path $cfg "settings.json"), ($settings | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))

$saved = $null; try { $saved = [Windows.Forms.Clipboard]::GetText() } catch {}
function Set-Clip([string]$t) {
  for ($i = 0; $i -lt 10; $i++) { try { [Windows.Forms.Clipboard]::SetDataObject($t, $true); return $true } catch { Start-Sleep -Milliseconds 50 } }
  return $false
}
# The app, its WebView2 children and anything else it started.
function Get-Tree([int]$rootPid) {
  $all = Get-CimInstance Win32_Process
  $ids = New-Object System.Collections.Generic.List[int]; $ids.Add($rootPid)
  for ($n = 0; $n -lt $ids.Count; $n++) { foreach ($p in $all) { if ($p.ParentProcessId -eq $ids[$n] -and -not $ids.Contains([int]$p.ProcessId)) { $ids.Add([int]$p.ProcessId) } } }
  return $ids
}
function Sample([int]$rootPid, [int]$minute, [int]$copies) {
  $app = Get-Process -Id $rootPid
  $tree = Get-Tree $rootPid | ForEach-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue }
  [pscustomobject]@{
    min = $minute; copies = $copies
    app_private_mb = [math]::Round($app.PrivateMemorySize64 / 1MB, 1)
    app_handles = $app.HandleCount; app_threads = $app.Threads.Count
    tree_private_mb = [math]::Round((($tree | Measure-Object PrivateMemorySize64 -Sum).Sum) / 1MB, 1)
    tree_procs = @($tree).Count
  }
}

$env:ZC_E2E_CONFIG_DIR = $cfg
# stderr of the debug build: error codes and any panic message, never text.
$errLog = Join-Path $cfg "stderr.txt"
$p = Start-Process -FilePath $Exe -PassThru -RedirectStandardError $errLog -RedirectStandardOutput (Join-Path $cfg "stdout.txt")
$null = $p.Handle  # keep the handle so ExitCode is readable after exit
Remove-Item Env:\ZC_E2E_CONFIG_DIR
Start-Sleep -Seconds 8
$rows = New-Object System.Collections.ArrayList
$copies = 0; $failedSet = 0
try {
  [void]$rows.Add((Sample $p.Id 0 0))
  $sw = [Diagnostics.Stopwatch]::StartNew(); $nextSample = 60000
  while ($sw.ElapsedMilliseconds -lt $Minutes * 60000) {
    if ($p.HasExited) {
      $tail = (Get-Content $errLog -Tail 15 -ErrorAction SilentlyContinue) -join "`n"
      throw "the app exited during the run (after $copies copies, exit code $($p.ExitCode)). stderr tail:`n$tail"
    }
    $copies++
    if (-not (Set-Clip "Soak line ${copies}: the match starts in five minutes, get ready.")) { $failedSet++ }
    Start-Sleep -Milliseconds $EveryMs
    if ($sw.ElapsedMilliseconds -ge $nextSample) { [void]$rows.Add((Sample $p.Id ([int]($nextSample / 60000)) $copies)); $nextSample += 60000 }
  }
  [void]$rows.Add((Sample $p.Id $Minutes $copies))
} finally {
  # Did the app stop by itself (before we stop it below)?
  $died = $p.HasExited
  # Samples so far, also when the run stopped early.
  if ($died) { $rows | Format-Table -AutoSize | Out-String -Width 200 }
  if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
  Start-Sleep -Milliseconds 800
  # Proof the load was real: calls the app counted for the Mock connection.
  $usage = try { Get-Content -Raw (Join-Path $cfg "usage.json") } catch { "<none>" }
  if ($died) { Copy-Item $errLog (Join-Path $env:TEMP "zc-soak-stderr.txt") -ErrorAction SilentlyContinue; Copy-Item (Join-Path $cfg "settings.json") (Join-Path $env:TEMP "zc-soak-settings.json") -ErrorAction SilentlyContinue }
  Remove-Item -Recurse -Force $cfg -ErrorAction SilentlyContinue
  if ($null -ne $saved -and $saved -ne "") { [void](Set-Clip $saved) }
}
$rows | Format-Table -AutoSize | Out-String -Width 200
# Growth after warm-up (minute 5 onwards), so start-up allocation is not counted.
$base = $rows | Where-Object { $_.min -ge 5 } | Select-Object -First 1
$last = $rows[$rows.Count - 1]
if ($base) {
  "growth from minute $($base.min) to $($last.min): app_private_mb {0:+0.0;-0.0} tree_private_mb {1:+0.0;-0.0} handles {2:+0;-0}" -f ($last.app_private_mb - $base.app_private_mb), ($last.tree_private_mb - $base.tree_private_mb), ($last.app_handles - $base.app_handles)
}
"copies=$copies clipboard_write_failures=$failedSet usage=$usage"
