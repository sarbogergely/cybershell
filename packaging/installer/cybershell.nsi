; CyberShell telepítő NSIS-szel (Linuxon is elkészíthető, lásd build-installer.sh).
; Ugyanazt csinálja, mint az IExpress-csomag: kicsomagolja a fájlokat egy ideiglenes mappába,
; és lefuttatja az install.cmd-t (az a 64 bites PowerShell-lel futtatja az install.ps1-et, ami a
; saját ablakaival kérdez és tájékoztat). A STAGE mappát a build-installer.sh adja meg.
Unicode true
SilentInstall silent
RequestExecutionLevel user
SetCompressor /SOLID lzma

!ifndef STAGE
  !error "STAGE nincs megadva (makensis -DSTAGE=<mappa> -DOUT=<exe> -DVERSION=<x.y.z>)"
!endif

Name "CyberShell"
OutFile "${OUT}"
Icon "${STAGE}\cybershell.ico"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "CyberShell"
VIAddVersionKey "FileDescription" "CyberShell telepito"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT + Commons Clause"

Section
  InitPluginsDir
  SetOutPath "$PLUGINSDIR\cybershell"
  File /r "${STAGE}\payload\*.*"
  nsExec::Exec '"$SYSDIR\cmd.exe" /c "$PLUGINSDIR\cybershell\install.cmd"'
  Pop $0
  SetOutPath "$TEMP"
SectionEnd
