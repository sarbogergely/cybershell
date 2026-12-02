[← Back to README](../../README.md) · **English** · [Magyar](../hu/claude-usage.md)

# Where Claude usage comes from

It uses three sources, in this order:

1. **Your claude.ai account (recommended, also works with the Claude desktop app).** The **Sign in** button on the panel opens a small window where you sign in to claude.ai. After signing in the window closes by itself, and every five minutes CyberShell fetches the same limits claude.ai shows. The sign-in stays in CyberShell's own browser profile (`%LOCALAPPDATA%\CyberShell\WebView2`); the Claude desktop app is not touched. The sign-in is remembered for 30 days, so you do not need to sign in again after a restart (unless claude.ai itself signs you out). If claude.ai is not reachable at start (e.g. no network yet), the panel shows "Connecting…" and retries within half a minute – it asks you to sign in only when claude.ai really reports a signed-out state. To sign out, delete this folder while CyberShell is not running. The query is unofficial and may stop working after a later claude.ai change.

2. **The Claude Code status line.** After every reply Claude Code passes the 5-hour and weekly limits to the status line. If CyberShell is the status line, it stores them and the panel shows them. Set it up in `%USERPROFILE%\.claude\settings.json`:

   ```json
   "statusLine": { "type": "command", "command": "\"C:\\Users\\<name>\\OneDrive\\Dokumentumok\\GitHub\\cybershell\\CyberShell.exe\" --statusline" }
   ```

   A short line also appears at the bottom of Claude Code in the terminal, for example: `Opus · 5h 12% · hét 40%`. The data reflects the time of the latest Claude Code reply; if the 5-hour window has expired since then, the panel shows "—".

3. **Direct query** with the Claude Code sign-in (`%USERPROFILE%\.claude\.credentials.json`), if the token is stored there in readable form. Newer Claude Code versions no longer store it this way, so this is usually not available.

The second method is not officially documented, so it may stop working after a later change.

CyberShell only reads the sign-in, never refreshes it, and never writes the token anywhere. If the panel says there is no data yet, start a Claude Code session in a terminal (`claude`) and send a message: the panel updates within 30 seconds after the first reply. If you do not need this feature, set `claudeUsage` to `false` in `config.json`.

## Several accounts (Claude and ChatGPT)

If you have more than one Claude subscription, or also want to see your ChatGPT limits, list the accounts in `usageAccounts` in `config.json`:

```json
"usageAccounts": [
  { "id": "work",     "name": "Work",     "provider": "claude" },
  { "id": "personal", "name": "Personal", "provider": "claude" },
  { "id": "gpt",      "name": "ChatGPT",  "provider": "chatgpt" }
]
```

- **`id`**: a permanent identifier (letters, digits, hyphen). Every account gets **its own browser profile** (`%LOCALAPPDATA%\CyberShell\WebView2-<provider>-<id>`), so the sign-ins never mix. If you change the `id` later you have to sign in again; `name` can be changed freely. A Claude account with the id `"default"` uses the earlier shared profile (so an existing sign-in is kept).
- **`name`**: what the panel shows.
- **`provider`**: `"claude"` (claude.ai) or `"chatgpt"` (chatgpt.com).
- **`org`** (optional, Claude): if one sign-in belongs to several organizations (e.g. a personal Max plan and a company Team), this picks whose limit is shown: `"personal"` (your own Pro/Max/Ultra plan), `"team"` (a team or enterprise organization), or part of the organization's name. Empty means your own plan. To see both organizations of the same sign-in, add two accounts (with different `id`s, one with `"org": "personal"`, the other with `"org": "team"`) and sign in to both. The log (`cybershell.log`) lists the available organizations in its "elérhető szervezetek" line.

Claude accounts appear in the **// CLAUDE** section, one below the other (side by side on a horizontal panel), each with its plan and two limits: the weekly one on top, the 5-hour one below. For Team accounts, the time the 5-hour limit resets is shown next to **OPEN ↗** (below it on a side panel), e.g. `↻ 14:35` (hover it for the time left), also on a horizontal panel and in compact view, where the time left under the limits does not fit. ChatGPT accounts appear in the **// CODEX** section (turn the Codex module on in the Panels tab); when there is one, it is shown instead of the data read from the Codex logs. A signed-out account shows a **Sign in** button in its row, which opens that account's own sign-in window. Under the name of a signed-in account, above the limits, the **OPEN ↗** link opens claude.ai (in the chosen organization) or chatgpt.com in a normal, resizable window with that account's own sign-in, so you can switch between accounts without signing out and in. The sign-in is kept after you close the window.

The ChatGPT limit is the same one Codex shows (5-hour and weekly window); CyberShell queries it with the chatgpt.com session, and the token stays inside the page. This query is not official either and may stop working after a chatgpt.com change.

The data from the Claude Code status line and sign-in (methods 2 and 3 above) is only used when there is a single Claude account, because it is unknown which account it belongs to.

Every account runs a separate hidden browser process (about 100 MB of memory each). Changes to the list take effect after a restart (`Ctrl+Alt+Q`, then start `CyberShell.exe` again).
