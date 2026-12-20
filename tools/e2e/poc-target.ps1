# A plain Win32 EDIT control (WinForms TextBox) used as a neutral test target.
Add-Type -AssemblyName System.Windows.Forms
$f = New-Object System.Windows.Forms.Form
$f.Text = "POC TARGET"
$f.Width = 900; $f.Height = 400
$f.TopMost = $true
$t = New-Object System.Windows.Forms.TextBox
$t.Multiline = $true
$t.AcceptsReturn = $true
$t.Dock = 'Fill'
$t.Font = New-Object System.Drawing.Font("Segoe UI", 14)
$f.Controls.Add($t)
$f.Add_Shown({ $f.Activate(); $t.Focus() })
[System.Windows.Forms.Application]::Run($f)
