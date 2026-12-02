[← Vissza a README-hez](../../README.hu.md) · **Magyar**

# A fork módosításai

Ez a fájl összefoglalja, miben tér el ez a fork (`sarbogergely/cybershell`, `multi-account-usage` ág) az eredeti CyberShelltől (`gergo85/cybershell`, v2.3). A részletes működést a hivatkozott dokumentációs oldalak írják le; itt csak az áll, mi változott, miért, és hol van a kódban.

Állapot: 2026-12-02. Az eredeti repóba (upstream) egyik módosítás sem került be: PR nem nyílt.

## Áttekintés

| Terület | Mi változott | Commit |
|---|---|---|
| AI-keretek | Több Claude- és ChatGPT-fiók kerete egyszerre, fiókonként saját belépéssel | `f510377` |
| AI-keretek | Fiókonként választható Claude-szervezet (magán vagy Team) | `170a06b` |
| AI-keretek | **MEGNYIT ↗** link: a fiók oldala a fiók saját belépésével | `400e712` |
| AI-keretek | Kártyasorrend: név, MEGNYIT, heti keret, 5 órás keret | `e7dcd3e` |
| AI-keretek | Team fióknál az 5 órás keret nullázásának időpontja a MEGNYIT mellett | – |
| Telepítés | Egyfájlos telepítő (IExpress), a beállításokkal együtt | `c8c379f` |
| Javítás | Win+Shift+S beragadás, levágott ékezetek, világos téma kontrasztja | `544c4ca` |
| Háttérben modul | Nagyobb ikonok | `b60aa05` |
| Háttérben modul | Saját jobb gombos menü (Megnyitás, Fájl helye, Újraindítás, Kilépés) | `954abdb` |
| Terhelés modul | A processzor hőmérséklete | `fbe9137` |
| Ikonok sáv | Rögzítés és rögzítés feloldása jobb gombbal; a Windows tálca rögzítéseinek átvétele | `a622ecd` |
| Ikonok sáv | A programok saját, színes Windows-ikonja (Windows-ikonok kapcsoló) | `89fa21c` |
| Panel | A Start gomb jobb gombos menüje (a Windows Win+X menüjének parancsai) | `e7dcd3e` |
| Keretek | Jobb kattintásra a „Gép adatai” ablak | `e7dcd3e` |

## AI-fiókok kerete

**Probléma:** az eredeti egyetlen Claude-fiók 5 órás és heti keretét mutatta, a ChatGPT-ét (Codex) csak a helyi naplóból.

**Megoldás:**
- A `config.json` új `usageAccounts` listája: fiókonként `id`, `name`, `provider` (`claude` vagy `chatgpt`) és `org`. A lista üresen nem kerül a fájlba; üres listánál a régi, egyfiókos működés marad.
- Minden fiók saját WebView2-profilt kap (`WebView2-<provider>-<id>` az adatmappában; a `default` azonosítójú Claude-fiók a közös profilt), így a belépések egymástól függetlenül megmaradnak. Kijelentkezett fióknál a panelen **Belépés** gomb van.
- Claude: a `claude.ai/api/organizations` és a `…/organizations/{uuid}/usage` végpont, a fiók saját munkamenetével. ChatGPT: a `chatgpt.com/api/auth/session` tokenjével a `backend-api/wham/usage`; a token az oldalon belül marad.
- Szervezet (`org`): `personal`, `team`, a szervezet neve vagy uuid-ja. A „personal” a Max/Pro/Ultra képességű, a „team” a Team (raven) szervezet. A naplóba kerül az elérhető szervezetek listája, ebből látszik a pontos név.
- **MEGNYIT ↗:** a fiók oldalát (claude.ai a választott szervezettel, illetve chatgpt.com) rendes, átméretezhető ablakban nyitja meg, a fiók belépésével, így ki- és bejelentkezés nélkül lehet a fiókok között váltani.
- Kártyán a sorrend: a fiók neve és előfizetése, alatta a MEGNYIT, alatta a heti, legalul az 5 órás keret.
- Team fióknál a MEGNYIT mellett (álló panelen alatta) az 5 órás keret nullázásának időpontja (`↻ ÓÓ:PP`, a keret színével; fölötte időzve a hátralévő idő). Vízszintes panelen és kompakt nézetben a keretek alatti hátralévő idő rejtve van, így ott is látszik, mikor nullázódik a keret (`ui/modules/claude.js`: `accountsHtml`; `ui/modules/claude.css`: `.acc-row`, `.acc-reset`).

**Kód:** `src/config.rs` (`UsageAccount`, `usage_account_list`), `src/hub/claude.rs` (lekérdezés, ablakok, belépés), `src/main.rs` (fiókonkénti WebContext), `ui/modules/claude.js`, `ui/modules/codex.js`, `ui/modules/claude.css`.
**Dokumentáció:** [Claude-használat](claude-usage.md), [Testreszabás](configuration.md) (`usageAccounts`).

## Telepítő

**Probléma:** másik gépen kézzel kellett a helyére tenni az exe-t és a beállításokat.

**Megoldás:** `packaging/installer/`: egyetlen exe a Windows beépített IExpress eszközével.
- `build-installer.ps1`: a lefordított exe, a telepítő szkriptek és a gép `config.json`-jából készült `preset.json` egy csomagba. A presetből kimarad a jegyzet, a naptárcímek, a háttérkép és a `taskbarPinsImported` (így az új gép a saját tálcarögzítéseit veszi át).
- `install.ps1`: rendszergazdai jog nélkül, a `%LOCALAPPDATA%\Programs\CyberShell` mappába; meglévő beállításnál csak az AI-fiókok listája íródik át (mentés: `config.json.bak`); Start menü parancsikon és bejegyzés a Telepített alkalmazások közé. `-Quiet` kapcsolóval kérdés nélkül fut.
- `uninstall.ps1`: eltávolítás; a beállítások és a belépések törlését külön kérdezi.

⚠ A kész telepítő a fiókok nevét is tartalmazza, ezért nem kerül nyilvános helyre (a repóba sem); privát tárhelyen tároljuk.

**Kód:** `packaging/installer/` (`README.md` a részletekkel).

## Javítások

- **Win+Shift+S:** a Win billentyű figyelése a Shift+S kombinációt keresésnek vette, és a Win „beragadt”. Most a Win+S csak Shift, Ctrl és Alt nélkül nyitja a keresőt (`src/keyhook.rs`, `held()`).
- **Levágott ékezetek:** a fióknevek sormagassága nőtt, az ékezetes nagybetűk nem vágódnak le (`ui/modules/claude.css`).
- **Világos téma:** a keretek sávjai átlátszatlanok lettek, jobb a kontraszt.

## Háttérben modul (értesítési ikonok)

- Nagyobb ikonok: oldalt 22 px, vízszintes panelen két sorban 20 px, szűk helyen három sorban 16 px (`ui/modules/tray.css`).
- Jobb gombos menü: **Megnyitás**, **Fájl helye**, **Újraindítás**, **Kilépés a programból**. A kilépés előbb szabályos bezárást kér (WM_CLOSE minden ablaknak), és ha a program 4 másodperc múlva is fut, leállítja. Az indítás az Intézőn át megy, így nem függ a CyberShell folyamatától (`src/tray.rs`: `quit`, `launch`, `reveal`; `src/hub/preview.rs`: `tray_menu`).
- A Zene (Spotify) modul kikapcsolható maradt; ezen a gépen ki van kapcsolva (beállítás, nem kódváltozás).

## Terhelés modul

- A CPU és a GPU felirat mellett a hőmérséklet. A processzoré a gép ACPI hőzónáiból jön (PDH számláló: `Thermal Zone Information\High Precision Temperature`, rendszergazdai jog nélkül), elsősorban a „cpu” nevű zónából, különben a legmelegebből, 15–125 °C között (`src/monitor.rs`: `PdhArray`, `hottest_zone`).

## Ikonok sáv: rögzítés és Windows-ikonok

- **Rögzítés jobb gombbal:** a futó, nem kitűzött programon **Rögzítés a sávon**, a kitűzötten **Rögzítés feloldása**. A menü a nem futó kitűzött programon is megnyílik (benne **Megnyitás**). Store-appnál a Start menü bejegyzésével rögzít (`shell:AppsFolder\…`), az ablakokat az exe neve párosítja (`src/hub/pins.rs`, `src/hub/preview.rs`: `app_menu`).
- **A Windows tálca rögzítései:** az első induláskor egyszer átveszi a Windows tálcájára rögzített programokat (`%APPDATA%\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar`); ami még nincs a sávon, a végére kerül. A `config.json` `taskbarPinsImported` jelzője miatt többször nem fut le (`src/sys.rs`: `taskbar_pins`; `src/hub/pins.rs`: `import_taskbar_pins`).
- **Windows-ikonok:** a kitűzött programok a saját, színes ikonjukkal látszanak (exe- és parancsikon-ikon, Store-appnál a csomag ikonja, URI-nál a Start menü azonos nevű bejegyzéséé), színezés nélkül, világos témában is. Ha a kép nem tölthető be, a beépített vonalas ikon látszik. Kapcsoló: Beállítások › Elrendezés › **Windows-ikonok**; `config.json`: `nativeIcons` (alapból `true`) (`src/hub.rs`: `native_icon`; `ui/parts/icons.js`; `ui/css/icons.css`).

**Dokumentáció:** [Felület](interface.md), [Testreszabás](configuration.md).

## Start gomb: jobb gombos menü

A panel Start gombján jobb gombbal a Windows Win+X menüjének parancsai: Telepített alkalmazások, Energiagazdálkodási lehetőségek, Eseménynapló, Rendszer, Eszközkezelő, Hálózati kapcsolatok, Lemezkezelés, Számítógép-kezelés, Terminál, Terminál (rendszergazda), Feladatkezelő, Gépház, Fájlkezelő, Futtatás, Asztal, valamint Kijelentkezés, Alvó állapot, Újraindítás és Leállítás (ezek megerősítés nélkül, mint a Windowsban).

**Kód:** `src/hub/sysmenu.rs` (`start_menu`, `winx_pick`), `ui/parts/panel.js`, `ui/parts/peek.js` (tömör menü).

## Keretek: Gép adatai

A képernyő szélén futó keretekre (pl. a jobb szélre) jobb gombbal kis ablak nyílik: a gép gyártója és típusa, a processzor (szálak száma), a videókártya, a Windows-változat, a memória és a helyi meghajtók szabad / összes helye (a felhős meghajtók, pl. a Google Drive betűjelei kimaradnak), valamint kijelzőnként a képátló, a felbontás és a frekvencia. Az adatok a megnyitás pillanatában frissek, WMI nélkül (registry és Win32): a képátló a monitor EDID-jéből jön. Alul a **Rendszer beállításai** gomb a Windows Névjegy oldalát nyitja meg.

**Kód:** `src/sysinfo.rs` (`collect`, `parse_edid`), `src/hub/sysmenu.rs` (`sysinfo_popup`), `src/hub/preview.rs` (`popup_open`: általános felugró ablak), `ui/parts/strip.js`, `ui/parts/peek.js` (`renderInfo`), `ui/css/peek.css`.

## Ellenőrzés

Minden változás után: `cargo build --release`, `cargo clippy --release --all-targets` (figyelmeztetés nélkül), `cargo test --release` (33 teszt zöld, 3 kézi teszt kihagyva), `cargo fmt --check`. A felületi változásokat a futó programon is kipróbáltuk, képernyőképpel. Nem ellenőriztük élesben: a „Gép adatai” ablakot két kijelzővel (a próbánál csak egy volt csatlakoztatva), és a Start gomb menüjének parancsait egyenként.

## Ismert korlátok, nyitott pontok

- A Start gomb menüjének energiaparancsai megerősítés nélkül futnak, ahogy a Windowsban.
- A kijelző neve csak akkor látszik, ha a monitor EDID-je tartalmazza; a laptopok beépített kijelzőjénél ez gyakran hiányzik.
- A módosítások nincsenek az upstream repóban; ha egyszer PR készül, a magyar szövegek mellé a többi nyelv (en, pl, de, es) fordításait és az angol dokumentációt is át kell nézni.
