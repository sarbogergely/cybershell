# Telepítő készítése (egyetlen exe, a Windows beépített IExpress eszközével): a lefordított
# CyberShell.exe, a telepítő szkriptek és a beállítások (preset.json) egy csomagban.
#
# A beállítások a gépen lévő %LOCALAPPDATA%\CyberShell\config.json-ból jönnek (AI-fiókok,
# panelek, téma, programok), a gépfüggő és személyes részek nélkül (jegyzet, naptárcímek,
# háttérkép). Ezért a saját terminálodban futtasd, ne egy csomagolt (MSIX) alkalmazásból, mert
# az a mappa egy elkülönített másolatát látja.
#
#   powershell -ExecutionPolicy Bypass -File packaging\installer\build-installer.ps1
param(
    [string]$Exe = (Join-Path $PSScriptRoot '..\..\target\release\CyberShell.exe'),
    [string]$Out = (Join-Path $PSScriptRoot '..\..\target\CyberShell-telepito.exe'),
    [string]$Config = (Join-Path $env:LOCALAPPDATA 'CyberShell\config.json')
)
$ErrorActionPreference = 'Stop'
$Exe = [IO.Path]::GetFullPath($Exe)
$Out = [IO.Path]::GetFullPath($Out)
if (-not (Test-Path $Exe)) { throw "Nincs lefordított exe: $Exe (cargo build --release)" }

$stage = Join-Path ([IO.Path]::GetDirectoryName($Out)) 'installer-staging'
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item $Exe (Join-Path $stage 'CyberShell.exe')
foreach ($f in 'install.ps1', 'uninstall.ps1', 'install.cmd') { Copy-Item (Join-Path $PSScriptRoot $f) (Join-Path $stage $f) }

$files = @('CyberShell.exe', 'install.ps1', 'uninstall.ps1', 'install.cmd')
if (Test-Path $Config) {
    $cfg = Get-Content $Config -Raw -Encoding UTF8 | ConvertFrom-Json
    # a taskbarPinsImported nélkül az új gépen a CyberShell az ottani Windows tálca rögzítéseit veszi át
    foreach ($k in 'note', 'calendar', 'wallpaper', 'taskbarPinsImported') { $cfg.PSObject.Properties.Remove($k) }
    [IO.File]::WriteAllText((Join-Path $stage 'preset.json'), ($cfg | ConvertTo-Json -Depth 30), (New-Object System.Text.UTF8Encoding $false))
    $files += 'preset.json'
    $n = @($cfg.usageAccounts).Count
    "beállítások: $Config ($n AI-fiók)"
} else {
    "figyelem: nincs $Config, a telepítő beállítások nélkül készül"
}

# IExpress leíró (ANSI, ezért csak ASCII szöveg)
$sed = Join-Path $stage 'cybershell.sed'
$lines = @(
    '[Version]', 'Class=IEXPRESS', 'SEDVersion=3',
    '[Options]', 'PackagePurpose=InstallApp', 'ShowInstallProgramWindow=1', 'HideExtractAnimation=1', 'UseLongFileName=1',
    'InsideCompressed=0', 'CAB_FixedSize=0', 'CAB_ResvCodeSigning=0', 'RebootMode=N',
    'InstallPrompt=%InstallPrompt%', 'DisplayLicense=%DisplayLicense%', 'FinishMessage=%FinishMessage%',
    'TargetName=%TargetName%', 'FriendlyName=%FriendlyName%', 'AppLaunched=%AppLaunched%', 'PostInstallCmd=%PostInstallCmd%',
    'AdminQuietInstCmd=%AdminQuietInstCmd%', 'UserQuietInstCmd=%UserQuietInstCmd%', 'SourceFiles=SourceFiles',
    '[Strings]', 'InstallPrompt=', 'DisplayLicense=', 'FinishMessage=',
    "TargetName=$Out", 'FriendlyName=CyberShell telepito', 'AppLaunched=cmd /c install.cmd', 'PostInstallCmd=<None>',
    'AdminQuietInstCmd=', 'UserQuietInstCmd='
)
for ($i = 0; $i -lt $files.Count; $i++) { $lines += "FILE$i=`"$($files[$i])`"" }
$lines += '[SourceFiles]', "SourceFiles0=$stage\", '[SourceFiles0]'
for ($i = 0; $i -lt $files.Count; $i++) { $lines += "%FILE$i%=" }
[IO.File]::WriteAllLines($sed, $lines, [Text.Encoding]::ASCII)

Remove-Item $Out -Force -ErrorAction SilentlyContinue
# az IExpress az idézőjeles útvonalat nem érti: a rövid (szóköz nélküli) alakot kapja
$short = (New-Object -ComObject Scripting.FileSystemObject).GetFile($sed).ShortPath
$p = Start-Process (Join-Path $env:SystemRoot 'System32\iexpress.exe') -ArgumentList "/N /Q $short" -Wait -PassThru
if (-not (Test-Path $Out)) { throw "Az IExpress nem készítette el a telepítőt (kilépési kód: $($p.ExitCode))." }
"kész: $Out ($([math]::Round((Get-Item $Out).Length / 1MB, 1)) MB)"
