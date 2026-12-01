# CyberShell eltávolítása (amit az install.ps1 telepített). A beállítások és a belépések
# (%LOCALAPPDATA%\CyberShell) törlése külön kérdés.
# -Quiet: kérdések nélkül (a beállításokat és a belépéseket is törli).
param([switch]$Quiet)
Add-Type -AssemblyName System.Windows.Forms
$app = Join-Path $env:LOCALAPPDATA 'Programs\CyberShell'
$data = Join-Path $env:LOCALAPPDATA 'CyberShell'
$exe = Join-Path $app 'CyberShell.exe'
$title = 'CyberShell eltávolítása'
function Show-Box($text, $buttons = 'OK', $icon = 'Question') {
    if ($Quiet) { Write-Host ($text -replace "`n+", ' '); return $(if ($buttons -eq 'YesNo') { 'Yes' } else { 'OK' }) }
    [System.Windows.Forms.MessageBox]::Show($text, $title, $buttons, $icon)
}

$ok = Show-Box "Eltávolítod a CyberShellt?" 'OKCancel'
if ($ok -ne 'OK') { exit 0 }

# leállítás (a --quit visszaállítja a tálcát és a lefoglalt helyet)
if (Test-Path $exe) { & $exe --quit }
for ($i = 0; $i -lt 20 -and (Get-Process CyberShell -ErrorAction SilentlyContinue); $i++) { Start-Sleep -Milliseconds 500 }
Get-Process CyberShell -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 1

# indulás a géppel, parancsikon, Telepített alkalmazások bejegyzés
Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name CyberShell -ErrorAction SilentlyContinue
Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run' -Name CyberShell -ErrorAction SilentlyContinue
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'CyberShell.lnk') -ErrorAction SilentlyContinue
Remove-Item (Join-Path ([Environment]::GetFolderPath('Startup')) 'CyberShell.lnk') -ErrorAction SilentlyContinue
Remove-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CyberShell' -Recurse -ErrorAction SilentlyContinue

$del = Show-Box "A beállításokat és a Claude/ChatGPT-belépéseket is törlöd?`n$data`n`n(Nem: megmaradnak egy későbbi újratelepítéshez.)" 'YesNo'
if ($del -eq 'Yes') { Remove-Item $data -Recurse -Force -ErrorAction SilentlyContinue }

# a programmappát egy külön folyamat törli, mert ez a szkript is benne van
$cmd = "Start-Sleep -Seconds 2; Remove-Item -LiteralPath '$app' -Recurse -Force -ErrorAction SilentlyContinue"
Start-Process powershell -ArgumentList '-NoProfile', '-WindowStyle', 'Hidden', '-Command', $cmd -WindowStyle Hidden
Show-Box "A CyberShell eltávolítva." 'OK' 'Information' | Out-Null
