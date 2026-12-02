[← Vissza a README-hez](../../README.hu.md) · [English](../en/claude-usage.md) · **Magyar**

# A Claude-használat forrása

Három forrásból dolgozik, ebben a sorrendben:

1. **A claude.ai-fiókod (ajánlott, az asztali Claude-hoz is jó).** A panelen a **Belépés** gombbal megnyílik egy kis ablak, ahol bejelentkezel a claude.ai-ra. Belépés után az ablak magától bezárul, és a CyberShell ötpercenként lekéri ugyanazokat a korlátokat, amelyeket a claude.ai is mutat. A bejelentkezés a CyberShell saját böngészőprofiljában marad (`%LOCALAPPDATA%\CyberShell\WebView2`), az asztali Claude apphoz nem nyúl. A belépést 30 napig megjegyzi, így újraindítás után sem kell újra belépni (hacsak a claude.ai maga ki nem léptet). Ha induláskor a claude.ai még nem érhető el (pl. nincs még hálózat), a panel „Kapcsolódás…” állapotot mutat, és fél percen belül újrapróbálja – belépést csak akkor kér, ha a claude.ai valóban kijelentkezett állapotot jelez. Ha valaha kijelentkeznél, töröld ezt a mappát, amíg a CyberShell nem fut. A lekérdezés nem hivatalos, egy későbbi claude.ai-változás után előfordulhat, hogy nem működik.

2. **A Claude Code állapotsora.** A Claude Code minden válasz után átadja az állapotsornak az 5 órás és a heti korlátot. Ha a CyberShell az állapotsor, ezeket elmenti, és a panel kiírja. Beállítás a `%USERPROFILE%\.claude\settings.json` fájlban:

   ```json
   "statusLine": { "type": "command", "command": "\"C:\\Users\\<név>\\OneDrive\\Dokumentumok\\GitHub\\cybershell\\CyberShell.exe\" --statusline" }
   ```

   Ilyenkor a terminálban a Claude Code alján is megjelenik egy rövid sor, például: `Opus · 5h 12% · hét 40%`. Az adat a legutóbbi Claude Code-válasz idejét tükrözi; ha az 5 órás ablak azóta lejárt, a panel „—” jelet mutat.

3. **Közvetlen lekérdezés** a Claude Code bejelentkezésével (`%USERPROFILE%\.claude\.credentials.json`), ha a token olvasható formában van benne. Az újabb Claude Code-változatok ezt már nem így tárolják, ezért ez többnyire nem elérhető.

A második módszer nem hivatalosan dokumentált, ezért egy későbbi változás után előfordulhat, hogy nem működik.

A CyberShell a bejelentkezést csak olvassa, nem frissíti, és a tokent sehova nem írja ki. Ha a panelen az áll, hogy még nincs adat, indíts el egy terminálban egy Claude Code-munkamenetet (`claude`), és küldj egy üzenetet: az első válasz után a panel 30 másodpercen belül frissül. Ha a funkcióra nincs szükséged, a `config.json`-ban állítsd a `claudeUsage` értékét `false`-ra.

## Több fiók (Claude és ChatGPT)

Ha több Claude-előfizetésed van, vagy a ChatGPT keretét is látni szeretnéd, sorold fel a fiókokat a `config.json` `usageAccounts` listájában:

```json
"usageAccounts": [
  { "id": "adam",  "name": "ADAM",    "provider": "claude" },
  { "id": "oce",   "name": "OCE",     "provider": "claude" },
  { "id": "magan", "name": "Magán",   "provider": "claude" },
  { "id": "gpt",   "name": "ChatGPT", "provider": "chatgpt" }
]
```

- **`id`**: állandó azonosító (betű, szám, kötőjel). Minden fiók **saját böngészőprofilt** kap (`%LOCALAPPDATA%\CyberShell\WebView2-<provider>-<id>`), így a belépések nem keverednek. Ha később átírod az `id`-t, újra be kell lépni; a `name` szabadon változtatható. A `"default"` azonosítójú Claude-fiók a korábbi, közös profilt használja (így egy már meglévő belépés megmarad).
- **`name`**: ez látszik a panelen.
- **`provider`**: `"claude"` (claude.ai) vagy `"chatgpt"` (chatgpt.com).
- **`org`** (nem kötelező, Claude): ha egy belépéssel több szervezethez is tartozol (pl. magán Ultra és céges Team), ez dönti el, melyiknek a kerete látszik: `"personal"` (a saját Pro/Max/Ultra előfizetés), `"team"` (csapat- vagy vállalati szervezet), vagy a szervezet nevének egy része. Üresen a saját előfizetés látszik. Ha ugyanazt a belépést mindkét szervezethez látni szeretnéd, vegyél fel két fiókot (eltérő `id`-vel, az egyiknél `"org": "personal"`, a másiknál `"org": "team"`), és lépj be mindkettőbe. Az elérhető szervezetek nevét a napló (`cybershell.log`) „elérhető szervezetek” sora mutatja.

A Claude-fiókok a **// CLAUDE** szekcióban, egymás alatt (vízszintes panelen egymás mellett) jelennek meg, mindegyik az előfizetésével és a két keretével: fent a heti, alatta az 5 órás. A Team előfizetésű fiókoknál a **MEGNYIT ↗** mellett (álló panelen alatta) az is látszik, hogy az 5 órás keret mikor nullázódik (pl. `↻ 14:35`; fölötte időzve a hátralévő idő), vízszintes panelen és kompakt nézetben is, ahol a keretek alatti hátralévő idő nem fér ki. A ChatGPT-fiókok a **// CODEX** szekcióban látszanak (ehhez kapcsold be a Codex modult a Panelek fülön); ha van ilyen fiók, a Codex-naplóból olvasott adat helyett ez jelenik meg. Kijelentkezett fióknál a sorában **Belépés** gomb van: az a fiók saját belépőablakát nyitja meg. Belépett fióknál a neve alatt, a keretek fölött a **MEGNYIT ↗** link a claude.ai-t (a választott szervezetben), illetve a chatgpt.com-ot nyitja meg egy rendes, átméretezhető ablakban, a fiók saját belépésével; így ki- és bejelentkezés nélkül lehet a fiókok között váltani. Az ablak bezárása után a belépés megmarad.

A ChatGPT kerete ugyanaz, amit a Codex mutat (5 órás és heti ablak); a CyberShell a chatgpt.com munkamenetével kérdezi le, a token az oldalon belül marad. Ez is nem hivatalos lekérdezés, egy chatgpt.com-változás után előfordulhat, hogy nem működik.

A Claude Code állapotsorából és bejelentkezéséből érkező adat (2. és 3. pont fent) csak akkor számít, ha egyetlen Claude-fiók van, mert nem tudni, melyik fiókhoz tartozik.

Minden fiók egy külön, rejtett böngészőfolyamatot futtat (fiókonként nagyjából 100 MB memória). A lista változása újraindítás után lép életbe (`Ctrl+Alt+Q`, majd újra a `CyberShell.exe`).
