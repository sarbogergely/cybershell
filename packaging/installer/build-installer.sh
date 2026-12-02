#!/usr/bin/env bash
# Telepítő készítése Linuxon: a CyberShell keresztfordítása Windowsra (MinGW) és egy NSIS-csomag,
# ugyanazokkal a telepítő szkriptekkel, mint a Windowson használt build-installer.ps1.
#
# Kell hozzá: rustup target add x86_64-pc-windows-gnu; apt install mingw-w64 nsis
#
#   packaging/installer/build-installer.sh [preset.json]
#
# A preset.json (nem kötelező) a beállítások csomagja (lásd build-installer.ps1): a fiókok nevét
# tartalmazza, ezért az ilyen telepítőt ne töltsd fel nyilvános helyre. Nélküle a telepítő a
# meglévő beállításokat érintetlenül hagyja, új gépen az alapbeállítással indul.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
target=x86_64-pc-windows-gnu
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)"
out="$root/target/CyberShell-telepito-$version.exe"
stage="$root/target/installer-staging"

cargo build --release --target "$target" --manifest-path "$root/Cargo.toml"
rel="$root/target/$target/release"
loader="$(ls "$rel"/build/webview2-com-sys-*/out/x64/WebView2Loader.dll | head -1)"

rm -rf "$stage"
mkdir -p "$stage/payload"
cp "$rel/cybershell.exe" "$stage/payload/CyberShell.exe"
# a MinGW-vel fordított exe a WebView2 betöltőjét külön DLL-ként igényli (MSVC-vel beépül)
cp "$loader" "$stage/payload/WebView2Loader.dll"
cp "$here/install.ps1" "$here/uninstall.ps1" "$here/install.cmd" "$stage/payload/"
cp "$root/assets/cybershell.ico" "$stage/cybershell.ico"
if [ -n "${1:-}" ]; then
  cp "$1" "$stage/payload/preset.json"
  echo "beállítások: $1"
else
  echo "beállítások nélkül (preset.json nincs megadva)"
fi

makensis -V2 -DSTAGE="$stage" -DOUT="$out" -DVERSION="$version" "$here/cybershell.nsi"
echo "kész: $out ($(du -h "$out" | cut -f1))"
