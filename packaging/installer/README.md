# Telepítő (egyetlen exe)

A `build-installer.ps1` a lefordított `CyberShell.exe`-ből és a gépen lévő beállításokból egyetlen
telepítő exe-t készít a Windows beépített IExpress eszközével (nem kell hozzá semmit letölteni):

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File packaging\installer\build-installer.ps1
```

Az eredmény: `target\CyberShell-telepito.exe`. A beállítások a `%LOCALAPPDATA%\CyberShell\config.json`
fájlból kerülnek bele (AI-fiókok, panelek, téma, programok), a jegyzet, a naptárcímek és a háttérkép
nélkül. A szkriptet a saját terminálodban futtasd, ne csomagolt (MSIX) alkalmazásból, mert az a
mappa elkülönített másolatát látja. A telepítő a fiókok nevét tartalmazza, ezért ne töltsd fel.

## Mit csinál a telepítő

- Rendszergazdai jog nélkül, csak az aktuális felhasználónak telepít:
  `%LOCALAPPDATA%\Programs\CyberShell\CyberShell.exe`.
- A beállítások a `%LOCALAPPDATA%\CyberShell\config.json`-ba kerülnek. Ha ott már van beállítás,
  csak az AI-fiókok listája és a Claude/Codex modul láthatósága íródik felül (a régi mentése:
  `config.json.bak`).
- Start menü parancsikont és bejegyzést a Gépház *Telepített alkalmazások* listájába tesz; onnan
  eltávolítható (`uninstall.ps1`, ami a beállítások és a belépések törlését külön megkérdezi).
- A Claude- és ChatGPT-belépések nem vihetők át (a Windows a géphez kötve titkosítja őket): az új
  gépen fiókonként egyszer be kell lépni.

`install.ps1 -Quiet` és `uninstall.ps1 -Quiet`: kérdések nélkül (automatikus telepítéshez, próbához).
A Windows SmartScreen az aláíratlan exe-re figyelmeztethet: *További információ* → *Futtatás mindenképp*.

## Linuxon (NSIS)

Ugyanez a telepítő Linuxon is elkészíthető: a `build-installer.sh` Windowsra fordítja a programot
(MinGW), és NSIS-szel csomagolja, ugyanazokkal a telepítő szkriptekkel (`cybershell.nsi`):

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt install mingw-w64 nsis
packaging/installer/build-installer.sh            # beállítások nélkül
packaging/installer/build-installer.sh preset.json # a Windowson készült beállításokkal
```

Az eredmény: `target/CyberShell-telepito-<verzió>.exe`. A MinGW-vel fordított exe a WebView2
betöltőjét nem építi be, ezért a csomagba és a programmappába a `WebView2Loader.dll` is bekerül.
A `preset.json` a Windowson futtatott `build-installer.ps1` által készített fájl (a fiókok nevével):
beállítások nélkül a telepítő a meglévő `config.json`-hoz nem nyúl, új gépen az alapbeállítással indul.
