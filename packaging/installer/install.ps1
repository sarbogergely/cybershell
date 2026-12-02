# CyberShell telepítő: rendszergazdai jog nélkül, csak az aktuális felhasználónak.
# - az exe a %LOCALAPPDATA%\Programs\CyberShell mappába kerül
# - a beállítások (preset.json) a %LOCALAPPDATA%\CyberShell\config.json-ba: ha ott már van
#   beállítás, csak az AI-fiókok listája és a Claude/Codex modul láthatósága íródik felül
# - Start menü parancsikon, és bejegyzés a Windows „Telepített alkalmazások” listájába
#   (onnan eltávolítható)
#
# -Quiet: kérdések és üzenetek nélkül (automatikus telepítéshez, próbához); a végén nem indítja el.
param([switch]$Quiet)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
$src = Split-Path -Parent $MyInvocation.MyCommand.Path
$app = Join-Path $env:LOCALAPPDATA 'Programs\CyberShell'
$data = Join-Path $env:LOCALAPPDATA 'CyberShell'
$exe = Join-Path $app 'CyberShell.exe'
$title = 'CyberShell telepítő'

function Show-Box($text, $icon = 'Information', $buttons = 'OK') {
    if ($Quiet) { Write-Host ($text -replace "`n+", ' '); return $(if ($buttons -eq 'YesNo') { 'No' } else { 'OK' }) }
    [System.Windows.Forms.MessageBox]::Show($text, $title, $buttons, $icon)
}

try {
    $answer = Show-Box "A CyberShell telepítése ide:`n$app`n`nA beállítások (AI-fiókok, panelek) ide kerülnek:`n$data\config.json`n`nFolytatod?" 'Question' 'OKCancel'
    if ($answer -ne 'OK') { exit 0 }

    # ha fut (bármelyik példány), leállítjuk, hogy az exe cserélhető legyen
    $running = Get-Process CyberShell -ErrorAction SilentlyContinue
    if ($running) {
        $any = ($running | Select-Object -First 1).Path
        if ($any) { & $any --quit }
        for ($i = 0; $i -lt 20 -and (Get-Process CyberShell -ErrorAction SilentlyContinue); $i++) { Start-Sleep -Milliseconds 500 }
        Get-Process CyberShell -ErrorAction SilentlyContinue | Stop-Process -Force
        Start-Sleep -Seconds 1
    }

    New-Item -ItemType Directory -Force -Path $app, $data | Out-Null
    Copy-Item (Join-Path $src 'CyberShell.exe') $exe -Force
    # a Linuxon (MinGW-vel) fordított exe a WebView2Loader.dll-t külön fájlként igényli
    $loader = Join-Path $src 'WebView2Loader.dll'
    if (Test-Path $loader) { Copy-Item $loader (Join-Path $app 'WebView2Loader.dll') -Force }
    Copy-Item (Join-Path $src 'uninstall.ps1') (Join-Path $app 'uninstall.ps1') -Force

    # beállítások
    $cfgPath = Join-Path $data 'config.json'
    $presetPath = Join-Path $src 'preset.json'
    $utf8 = New-Object System.Text.UTF8Encoding $false
    if (Test-Path $presetPath) {
        $preset = Get-Content $presetPath -Raw -Encoding UTF8 | ConvertFrom-Json
        if (Test-Path $cfgPath) {
            # meglévő beállítás: csak a fiókok és a két modul láthatósága változik
            Copy-Item $cfgPath "$cfgPath.bak" -Force
            $cfg = Get-Content $cfgPath -Raw -Encoding UTF8 | ConvertFrom-Json
            $cfg | Add-Member -NotePropertyName usageAccounts -NotePropertyValue $preset.usageAccounts -Force
            if (-not $cfg.sections) { $cfg | Add-Member -NotePropertyName sections -NotePropertyValue ([pscustomobject]@{}) -Force }
            $cfg.sections | Add-Member -NotePropertyName claude -NotePropertyValue $true -Force
            $cfg.sections | Add-Member -NotePropertyName codex -NotePropertyValue $true -Force
            [IO.File]::WriteAllText($cfgPath, ($cfg | ConvertTo-Json -Depth 30), $utf8)
            $cfgNote = "A meglévő beállításokat megtartottam, csak az AI-fiókok listáját írtam át (mentés: config.json.bak)."
        } else {
            [IO.File]::WriteAllText($cfgPath, ($preset | ConvertTo-Json -Depth 30), $utf8)
            $cfgNote = "A beállítások a csomagból kerültek fel."
        }
    } else {
        $cfgNote = "A csomagban nem volt beállítás, a CyberShell az alapbeállítással indul."
    }

    # Start menü parancsikon
    $lnk = Join-Path ([Environment]::GetFolderPath('Programs')) 'CyberShell.lnk'
    $sh = New-Object -ComObject WScript.Shell
    $s = $sh.CreateShortcut($lnk)
    $s.TargetPath = $exe
    $s.WorkingDirectory = $app
    $s.IconLocation = "$exe,0"
    $s.Description = 'CyberShell'
    $s.Save()

    # bejegyzés a Telepített alkalmazások közé (felhasználói szinten)
    $ver = (Get-Item $exe).VersionInfo.ProductVersion
    $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\CyberShell'
    New-Item -Path $key -Force | Out-Null
    $ps = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    Set-ItemProperty $key DisplayName 'CyberShell'
    Set-ItemProperty $key DisplayIcon "$exe,0"
    Set-ItemProperty $key DisplayVersion ($(if ($ver) { $ver } else { '' }))
    Set-ItemProperty $key Publisher 'CyberShell'
    Set-ItemProperty $key InstallLocation $app
    Set-ItemProperty $key UninstallString "`"$ps`" -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$app\uninstall.ps1`""
    Set-ItemProperty $key NoModify 1 -Type DWord
    Set-ItemProperty $key NoRepair 1 -Type DWord

    $start = Show-Box "A CyberShell telepítve.`n`n$cfgNote`n`nA Claude- és ChatGPT-fiókokba ezen a gépen egyszer újra be kell lépni (a panel Belépés gombjaival); a belépés utána megmarad.`n`nKilépés: Ctrl+Alt+Q. Eltávolítás: Gépházban a Telepített alkalmazások között.`n`nElindítsam most?" 'Information' 'YesNo'
    if ($start -eq 'Yes') { Start-Process $exe -WorkingDirectory $app }
} catch {
    Show-Box "A telepítés nem sikerült:`n$($_.Exception.Message)" 'Error' | Out-Null
    exit 1
}
