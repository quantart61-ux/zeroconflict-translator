# Minimal Chrome DevTools Protocol client for the isolated test Edge (port 9333).
# Usage: . .\cdp.ps1 ; Cdp-Eval "document.title"
$script:CdpPort = 9333
function Cdp-Target {
  $t = @(Invoke-RestMethod "http://127.0.0.1:$script:CdpPort/json") | ForEach-Object { $_ } | Where-Object { $_.type -eq 'page' } | Select-Object -First 1
  if (-not $t) { throw "no page target" }
  $t
}
function Cdp-Eval([string]$expr) {
  $t = Cdp-Target
  $ws = [System.Net.WebSockets.ClientWebSocket]::new()
  $ws.ConnectAsync([Uri]([string]$t.webSocketDebuggerUrl), [Threading.CancellationToken]::None).Wait(5000) | Out-Null
  if ($ws.State -ne "Open") { throw "CDP websocket not open" }
  $msg = @{ id = 1; method = 'Runtime.evaluate'; params = @{ expression = $expr; returnByValue = $true; awaitPromise = $true } } | ConvertTo-Json -Depth 5 -Compress
  $bytes = [Text.Encoding]::UTF8.GetBytes($msg)
  $ws.SendAsync([ArraySegment[byte]]::new($bytes), 'Text', $true, [Threading.CancellationToken]::None).Wait()
  $buf = [byte[]]::new(1MB); $sb = [Text.StringBuilder]::new()
  do {
    $r = $ws.ReceiveAsync([ArraySegment[byte]]::new($buf), [Threading.CancellationToken]::None).Result
    [void]$sb.Append([Text.Encoding]::UTF8.GetString($buf, 0, $r.Count))
  } while (-not $r.EndOfMessage -and $r.Count -gt 0)
  $ws.Dispose()
  $res = $sb.ToString() | ConvertFrom-Json
  if ($res.result.exceptionDetails) { return "JS error: " + $res.result.exceptionDetails.exception.description }
  $res.result.result.value
}

