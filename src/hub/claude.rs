//! AI-használat a weboldalakról: fiókonként egy rejtett belépő- és lekérdezőablak (claude.ai vagy
//! chatgpt.com), a lekérdezés, és az eredmény közzététele a panelnek. Minden fióknak saját
//! böngészőprofilja van (lásd `UsageAccount::profile_dir`), így a belépések nem keverednek.

use crate::UserEvent;
use crate::config::{Config, UsageAccount};
use crate::hub::Hub;
use crate::{appbar, log, send};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tao::dpi::PhysicalPosition;
use tao::window::{Window, WindowBuilder};
use wry::http::Request;
use wry::{WebContext, WebView, WebViewBuilder};

/// Melyik oldalról kérdezünk le.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Provider {
    Claude,
    ChatGpt,
}

impl Provider {
    pub(crate) fn from_name(s: &str) -> Provider {
        if s == "chatgpt" { Provider::ChatGpt } else { Provider::Claude }
    }

    pub(crate) fn site(self) -> &'static str {
        match self {
            Provider::Claude => "claude.ai",
            Provider::ChatGpt => "chatgpt.com",
        }
    }

    pub(crate) fn origin(self) -> &'static str {
        match self {
            Provider::Claude => "https://claude.ai",
            Provider::ChatGpt => "https://chatgpt.com",
        }
    }

    /// Az ablak üresjárati oldala: könnyű, de az oldalhoz tartozik, így innen elérhetők a
    /// saját fiókod adatai (a sütik a fiók saját böngészőprofiljában vannak).
    pub(crate) fn idle_url(self) -> &'static str {
        match self {
            Provider::Claude => "https://claude.ai/robots.txt",
            Provider::ChatGpt => "https://chatgpt.com/robots.txt",
        }
    }

    pub(crate) fn login_url(self) -> &'static str {
        match self {
            Provider::Claude => "https://claude.ai/login",
            Provider::ChatGpt => "https://chatgpt.com/auth/login",
        }
    }

    /// A teljes alkalmazás: ha a munkamenet „kötése” (lásd `UsageWeb::revived`) hosszabb
    /// kikapcsolás alatt lejárt, ennek betöltése megújítja.
    pub(crate) fn app_url(self) -> &'static str {
        match self {
            Provider::Claude => "https://claude.ai/new",
            Provider::ChatGpt => "https://chatgpt.com/",
        }
    }

    /// A lekérdező szkript; Claude-nál a választott szervezettel (lásd `UsageAccount::org`).
    fn fetch_js(self, org: &str) -> String {
        match self {
            Provider::Claude => CLAUDE_FETCH_JS.replace("__ORG__", &serde_json::to_string(org.trim()).unwrap_or_else(|_| "\"\"".into())),
            Provider::ChatGpt => CHATGPT_FETCH_JS.to_string(),
        }
    }
}

/// A claude.ai oldalon futó lekérdezés: a bejelentkezett fiók szervezete, majd annak
/// használati adatai. Ugyanazt az adatot kéri le, amit a claude.ai beállításai is mutatnak.
/// A szervezet: a `__ORG__` helyére kerülő választás ("personal", "team", név vagy azonosító),
/// üresen a saját előfizetés. A szervezetek nevét és képességeit visszaküldi (a naplóba).
pub(crate) const CLAUDE_FETCH_JS: &str = r#"(async () => {
  const post = window.ipc ? (s) => window.ipc.postMessage(s) : (s) => window.chrome.webview.postMessage(s);
  const send = (m) => post(JSON.stringify(Object.assign({ type: 'claude-web' }, m)));
  if (location.origin !== 'https://claude.ai') return send({ status: 'skip' });
  try {
    const r = await fetch('/api/organizations', { credentials: 'include', headers: { accept: 'application/json' } });
    if (r.status === 401 || r.status === 403) return send({ status: 'login', code: r.status });
    if (!r.ok) return send({ status: 'error', code: r.status });
    const orgs = await r.json();
    if (!Array.isArray(orgs) || !orgs.length) return send({ status: 'login', code: 0 });
    const caps = (o) => o.capabilities || [];
    const list = orgs.map((o) => ({ name: String(o.name || ''), caps: caps(o) }));
    const personal = (o) => caps(o).some((c) => /claude_(pro|max|ultra)/.test(c));
    const team = (o) => caps(o).some((c) => /team|enterprise|raven/.test(c));
    const hint = String(__ORG__).trim().toLowerCase();
    let org;
    if (!hint) {
      org = orgs.find(personal) || orgs.find((o) => caps(o).includes('chat')) || orgs[0];
    } else if (/^(personal|private|own|magan|magán|sajat|saját|egyeni|egyéni)$/.test(hint)) {
      org = orgs.find(personal);
    } else if (/^(team|csapat|ceges|céges|work|business|enterprise)$/.test(hint)) {
      org = orgs.find(team) || orgs.find((o) => !personal(o) && caps(o).includes('chat'));
    } else {
      org = orgs.find((o) => String(o.uuid).toLowerCase() === hint)
        || orgs.find((o) => String(o.name || '').toLowerCase().includes(hint));
    }
    if (!org) return send({ status: 'error', message: `Nincs ilyen szervezet: ${hint}`, orgs: list });
    const u = await fetch(`/api/organizations/${org.uuid}/usage`, { credentials: 'include', headers: { accept: 'application/json' } });
    if (!u.ok) return send({ status: 'error', code: u.status, orgs: list });
    send({ status: 'ok', usage: await u.json(), caps: caps(org), org: String(org.name || ''), orgUuid: String(org.uuid || ''), orgs: list });
  } catch (e) {
    send({ status: 'error', message: String(e).slice(0, 120) });
  }
})();"#;

/// A chatgpt.com oldalon futó lekérdezés: a munkamenet hozzáférési tokenjével ugyanazt a
/// keretet kéri le, amit a Codex is mutat (5 órás és heti ablak). A token az oldalon belül
/// marad, a programhoz csak a használati adat jut el.
pub(crate) const CHATGPT_FETCH_JS: &str = r#"(async () => {
  const post = window.ipc ? (s) => window.ipc.postMessage(s) : (s) => window.chrome.webview.postMessage(s);
  const send = (m) => post(JSON.stringify(Object.assign({ type: 'claude-web' }, m)));
  if (location.origin !== 'https://chatgpt.com') return send({ status: 'skip' });
  try {
    const s = await fetch('/api/auth/session', { credentials: 'include', headers: { accept: 'application/json' } });
    if (s.status === 401 || s.status === 403) return send({ status: 'login', code: s.status });
    if (!s.ok) return send({ status: 'error', code: s.status });
    const sess = await s.json().catch(() => null);
    if (!sess || !sess.accessToken) return send({ status: 'login', code: 0 });
    const headers = { accept: 'application/json', authorization: `Bearer ${sess.accessToken}` };
    const acc = sess.account || {};
    if (acc.id) headers['chatgpt-account-id'] = acc.id;
    const u = await fetch('/backend-api/wham/usage', { credentials: 'include', headers });
    if (u.status === 401) return send({ status: 'login', code: 401 });
    if (!u.ok) return send({ status: 'error', code: u.status });
    send({ status: 'ok', usage: await u.json(), plan: String(acc.planType || acc.plan_type || '') });
  } catch (e) {
    send({ status: 'error', message: String(e).slice(0, 120) });
  }
})();"#;

/// Egy fiók belépő- és lekérdezőablaka.
pub(crate) struct UsageWeb {
    pub(crate) account: UsageAccount,
    pub(crate) provider: Provider,
    pub(crate) window: Window,
    pub(crate) webview: WebView,
    pub(crate) visible: bool,
    pub(crate) next_fetch: Instant,
    /// A legutóbbi sikeres lekérés ideje és eredménye (a panel fiók-bejegyzése).
    pub(crate) ok: Option<(Instant, Value)>,
    /// A belépés sütijeit ebben a futásban már tartóssá tettük-e.
    pub(crate) persisted: bool,
    /// A claude.ai a belépést az eszközhöz köti (`__Host-sessionBinding`, néhány percig
    /// érvényes, futás közben folyamatosan megújul). Ha a program hosszabb ideig nem futott,
    /// a kötés lejár, és a puszta lekérdezés „nincs belépve” választ kap, pedig a belépés
    /// (sessionKey) még érvényes. Ilyenkor egyszer betöltjük a teljes oldalt, ami megújítja
    /// a kötést, és csak ha ezután sem megy, kérünk újra belépést.
    pub(crate) revived: bool,
    /// Mit mondott legutóbb az oldal: "pending" (még nem válaszolt), "ok", "login"
    /// (valóban nincs belépve) vagy "error" (nem érhető el, pl. induláskor még nincs hálózat).
    /// Belépést csak "login" esetén kérünk.
    pub(crate) state: &'static str,
    /// A szervezetek listája, amit legutóbb a naplóba írtunk (csak változáskor írjuk újra).
    pub(crate) orgs_logged: String,
    /// A panel „Megnyit” linkjével megnyitott, böngészésre használt ablak (nem belépés): ilyenkor
    /// a lekérdezés nem rejti el és nem navigálja el az ablakot.
    pub(crate) browsing: bool,
    /// A választott Claude-szervezet azonosítója (a legutóbbi lekérésből): megnyitáskor ebben
    /// a szervezetben nyílik meg a claude.ai.
    pub(crate) org_uuid: String,
    /// A belépőablak címe (megnyitáskor a fiók neve kerül a helyére).
    pub(crate) login_title: String,
}

impl UsageWeb {
    /// A naplóban és az ablak címében: „claude.ai” vagy „claude.ai (ADAM)”.
    pub(crate) fn label(&self) -> String {
        if self.account.name.trim().is_empty() {
            self.provider.site().to_string()
        } else {
            format!("{} ({})", self.provider.site(), self.account.name.trim())
        }
    }
}

/// Egy fiók ablaka: rejtve indul, csak belépéskor jelenik meg. A sütik a fiók saját
/// böngészőprofiljában maradnak (`web_context`), az asztali Claude apphoz nem nyúlunk.
pub(crate) fn make_usage_window(
    target: &tao::event_loop::EventLoopWindowTarget<UserEvent>,
    web_context: &mut WebContext,
    cfg: &Config,
    idx: usize,
    account: &UsageAccount,
) -> Option<UsageWeb> {
    let provider = Provider::from_name(&account.provider);
    let (mon, _) = appbar::primary_monitor();
    let name = account.name.trim();
    let site = if name.is_empty() { provider.site().to_string() } else { format!("{} ({name})", provider.site()) };
    let title = match cfg.language.as_str() {
        "en" => format!("CyberShell – sign in to {site}"),
        "pl" => format!("CyberShell – logowanie: {site}"),
        "de" => format!("CyberShell – Anmeldung: {site}"),
        "es" => format!("CyberShell – iniciar sesión: {site}"),
        _ => format!("CyberShell – belépés: {site}"),
    };
    // a több fiók ablaka kicsit eltolva nyílik, hogy látszódjon, melyik melyik
    let shift = (idx as i32 % 6) * 28;
    let window = WindowBuilder::new()
        .with_title(title.clone())
        // a tálcán az exe saját ikonja látszódjon (assets/cybershell.rc, 1-es azonosító)
        .with_window_icon({
            use tao::platform::windows::IconExtWindows;
            tao::window::Icon::from_resource(1, None).ok()
        })
        .with_visible(false)
        .with_inner_size(tao::dpi::LogicalSize::new(480.0, 760.0))
        .with_position(PhysicalPosition::new((mon.left + mon.right) / 2 - 300 + shift, (mon.top + mon.bottom) / 2 - 470 + shift))
        .build(target)
        .ok();
    window.and_then(|window| {
        let webview = WebViewBuilder::new_with_web_context(web_context)
            .with_url(provider.idle_url())
            .with_background_color(cfg.bg_rgba())
            .with_ipc_handler(move |req: Request<String>| send(UserEvent::ClaudeWeb(idx, req.body().clone())))
            // A Google-belépés felugró ablakban zajlik; alapból ezt a komponens letiltaná,
            // és az oldal „There was an error logging you in” hibát adna.
            .with_new_window_req_handler(|url: String, _features| {
                log(format!("belépés felugró ablak: {}", url.split('?').next().unwrap_or("")));
                if url.starts_with("https://") { wry::NewWindowResponse::Allow } else { wry::NewWindowResponse::Deny }
            })
            .with_on_page_load_handler(move |ev, url| {
                if matches!(ev, wry::PageLoadEvent::Finished) {
                    send(UserEvent::ClaudeLoaded(idx, url));
                }
            })
            .build(&window)
            .map_err(|e| log(format!("{site} ablak nem hozható létre: {e}")))
            .ok()?;
        Some(UsageWeb {
            account: account.clone(),
            provider,
            window,
            webview,
            visible: false,
            next_fetch: Instant::now() + Duration::from_secs(300),
            ok: None,
            persisted: false,
            revived: false,
            state: "pending",
            orgs_logged: String::new(),
            browsing: false,
            org_uuid: String::new(),
            login_title: title,
        })
    })
}

/// A munkamenet-sütiket (amelyek a program bezárásakor elvesznének) 30 napig érvényesre
/// állítja, hogy újraindítás után se kelljen újra belépni. A sütik a fiók saját
/// böngészőprofiljában maradnak; értéküket nem írjuk ki.
pub(crate) fn persist_cookies(webview: &WebView, origin: &str) -> usize {
    let Ok(cookies) = webview.cookies_for_url(origin) else {
        return 0;
    };
    let mut n = 0;
    for mut c in cookies {
        let session = matches!(c.expires(), None | Some(wry::cookie::Expiration::Session));
        // a Cloudflare rövid életű sütijeit nem bántjuk
        let cf = ["__cf", "cf_", "_cf"].iter().any(|p| c.name().starts_with(p));
        if session && !cf {
            c.set_max_age(wry::cookie::time::Duration::days(30));
            if webview.set_cookie(&c).is_ok() {
                n += 1;
            }
        }
    }
    n
}

/// A claude.ai használati válaszából a panel bejegyzése (ugyanaz a forma, mint a háttérszálé).
pub(crate) fn claude_web_payload(v: &Value) -> Value {
    let u = &v["usage"];
    let caps: Vec<String> =
        v["caps"].as_array().map(|a| a.iter().filter_map(|c| c.as_str().map(str::to_lowercase)).collect()).unwrap_or_default();
    let plan = if caps.iter().any(|c| c.contains("claude_ultra")) {
        "ultra"
    } else if caps.iter().any(|c| c.contains("claude_max")) {
        "max"
    } else if caps.iter().any(|c| c.contains("claude_pro")) {
        "pro"
    } else if caps.iter().any(|c| c.contains("enterprise")) {
        "enterprise"
    } else if caps.iter().any(|c| c.contains("team") || c.contains("raven")) {
        "team"
    } else {
        ""
    };
    let mut limits = Vec::new();
    for (key, label, always) in crate::usage::LIMITS {
        let l = &u[key];
        let pct = l["utilization"].as_f64().or_else(|| l["used_percentage"].as_f64());
        if let Some(pct) = pct
            && (always || pct > 0.0)
        {
            limits.push(json!({ "key": key, "label": label, "pct": pct, "resetsAt": l["resets_at"] }));
        }
    }
    if limits.is_empty() {
        return json!({ "type": "usage", "status": "error", "plan": plan, "message": "Ismeretlen válasz a claude.ai-tól." });
    }
    let now = crate::unix_ms();
    json!({ "type": "usage", "status": "ok", "plan": plan, "limits": limits, "fetchedAt": now, "source": "web" })
}

/// Egy JSON-értékben (bármilyen mélyen) az az objektum, amelyben a keretablakok vannak
/// (`primary_window`/`secondary_window` vagy a Codex-naplók `primary`/`secondary` alakja).
fn find_windows(v: &Value, depth: u32) -> Option<&Value> {
    let o = v.as_object()?;
    let has = |k: &str| o.get(k).is_some_and(|w| w.get("used_percent").is_some());
    if has("primary_window") || has("secondary_window") || has("primary") || has("secondary") {
        return Some(v);
    }
    if depth == 0 {
        return None;
    }
    o.values().find_map(|x| find_windows(x, depth - 1))
}

/// A chatgpt.com használati válaszából a panel bejegyzése: az 5 órás és a heti keret
/// (a Codex-modul formájában: kulcs, ablak hossza percben, százalék, nullázás ideje ms-ban).
pub(crate) fn chatgpt_web_payload(v: &Value) -> Value {
    let u = &v["usage"];
    let plan = u["plan_type"].as_str().or_else(|| v["plan"].as_str()).unwrap_or("").to_lowercase();
    let now_s = crate::unix_ms() as f64 / 1000.0;
    let mut limits = Vec::new();
    if let Some(w) = find_windows(u, 3) {
        for k in ["primary_window", "secondary_window", "primary", "secondary"] {
            let l = &w[k];
            let Some(pct) = l["used_percent"].as_f64() else { continue };
            let secs = l["limit_window_seconds"].as_f64().or_else(|| l["window_minutes"].as_f64().map(|m| m * 60.0)).unwrap_or(0.0);
            let minutes = (secs / 60.0).round() as u64;
            let reset = l["reset_at"]
                .as_f64()
                .or_else(|| l["resets_at"].as_f64())
                .or_else(|| l["reset_after_seconds"].as_f64().map(|s| now_s + s))
                .or_else(|| l["resets_in_seconds"].as_f64().map(|s| now_s + s));
            let key = match minutes {
                290..=310 => "five_hour",
                10_000..=10_200 => "seven_day",
                _ => "",
            };
            limits.push(json!({
                "key": key,
                "minutes": minutes,
                "pct": pct,
                "resetsAt": reset.map(|r| (if r < 100_000_000_000.0 { r * 1000.0 } else { r }) as u64),
            }));
        }
    }
    if limits.is_empty() {
        return json!({ "status": "error", "plan": plan, "message": "Ismeretlen válasz a chatgpt.com-tól." });
    }
    json!({ "status": "ok", "plan": plan, "limits": limits, "fetchedAt": crate::unix_ms(), "source": "web" })
}

impl Hub {
    /// A háttérszál eredménye (állapotsor vagy közvetlen lekérés).
    pub(crate) fn on_usage(&mut self, payload: String) {
        if let Ok(v) = serde_json::from_str::<Value>(&payload) {
            // csak állapotváltozáskor naplózunk, hogy ne teljen meg a napló
            let changed = self.thread_usage.as_ref().map(|t| t["status"] != v["status"] || t["message"] != v["message"]).unwrap_or(true);
            if changed {
                log(format!("Claude-használat (háttér): {} {}", v["status"].as_str().unwrap_or("?"), v["message"].as_str().unwrap_or("")));
            }
            self.thread_usage = Some(v);
        }
        self.publish_usage();
    }

    /// Egy fiók bejegyzése a panelnek: a frissen lekért adat; ha nincs, a háttérszálé (csak
    /// egyetlen Claude-fióknál, mert nem tudni, melyik fiókhoz tartozik); ha az sincs, a
    /// kapcsolódás állapota vagy belépésre hívás.
    fn account_entry(&self, c: &UsageWeb, fallback: Option<&Value>) -> Value {
        let mut entry = if let Some((_, p)) = c.ok.as_ref().filter(|(at, _)| at.elapsed() < Duration::from_secs(15 * 60)) {
            p.clone()
        } else if let Some(t) = fallback.filter(|t| t["status"] == "ok") {
            t.clone()
        } else if c.state != "login" {
            // az oldal még nem válaszolt, vagy nem érhető el: ez nem kijelentkezés
            json!({ "status": if c.state == "error" { "offline" } else { "wait" }, "plan": "" })
        } else {
            json!({ "status": "login", "plan": "" })
        };
        if let Some(o) = entry.as_object_mut() {
            o.remove("type");
            o.insert("id".into(), json!(c.account.safe_id()));
            o.insert("name".into(), json!(c.account.name.trim()));
            o.insert("site".into(), json!(c.provider.site()));
        }
        entry
    }

    /// A legjobb elérhető adat kiküldése a panelnek. A Claude-modul `usage` üzenete az első
    /// fiók adatait a régi formában is tartalmazza, a fiókok listáját az `accounts` mezőben;
    /// a ChatGPT-fiókoké a Codex-modulnak megy (`codexweb`).
    pub(crate) fn publish_usage(&mut self) {
        let claude: Vec<&UsageWeb> = self.usage_web.iter().filter(|c| c.provider == Provider::Claude).collect();
        let fallback = if claude.len() <= 1 { self.thread_usage.as_ref() } else { None };
        let payload = if claude.is_empty() {
            // nincs claude.ai ablak (nem jött létre): csak a háttérszál adata
            match self.thread_usage.as_ref().filter(|t| t["status"] == "ok") {
                Some(t) => t.to_string(),
                None => json!({ "type": "usage", "status": "login", "plan": "" }).to_string(),
            }
        } else {
            let accounts: Vec<Value> = claude.iter().map(|c| self.account_entry(c, fallback)).collect();
            let mut top = accounts[0].clone();
            if let Some(o) = top.as_object_mut() {
                o.insert("type".into(), json!("usage"));
                o.insert("accounts".into(), json!(accounts));
            }
            top.to_string()
        };
        if self.last_usage.as_deref() != Some(payload.as_str()) {
            self.eval_info(&payload);
            self.last_usage = Some(payload);
        }

        let gpt: Vec<Value> =
            self.usage_web.iter().filter(|c| c.provider == Provider::ChatGpt).map(|c| self.account_entry(c, None)).collect();
        if !gpt.is_empty() {
            let payload = json!({ "type": "codexweb", "accounts": gpt }).to_string();
            if self.last_codexweb.as_deref() != Some(payload.as_str()) {
                self.eval_info(&payload);
                self.last_codexweb = Some(payload);
            }
        }
    }

    /// Egy fiók lekérdezése (az ablakában futó szkripttel).
    pub(crate) fn usage_fetch(&mut self, i: usize) {
        if let Some(c) = self.usage_web.get_mut(i) {
            c.next_fetch = Instant::now() + Duration::from_secs(5 * 60);
            // böngészés közben az ablak oldalát nem cseréljük le
            if c.state == "error" && !c.browsing {
                // ha az oldal sem töltődött be (nem volt hálózat), előbb azt töltjük újra;
                // a betöltés végén magától lekérdez
                let _ = c.webview.load_url(c.provider.idle_url());
            } else {
                let _ = c.webview.evaluate_script(&c.provider.fetch_js(&c.account.org));
            }
        }
    }

    /// Egy szolgáltató összes (épp nem belépés alatt álló) fiókjának lekérdezése.
    pub(crate) fn usage_fetch_provider(&mut self, p: Provider) {
        for i in 0..self.usage_web.len() {
            let c = &self.usage_web[i];
            if c.provider == p && (!c.visible || c.browsing) {
                self.usage_fetch(i);
            }
        }
    }

    /// A panel „Belépés” gombja: a megadott azonosítójú fiók ablaka (ha nincs megadva vagy
    /// nem található, a szolgáltató első kijelentkezett, végül első fiókja).
    pub(crate) fn usage_login(&mut self, p: Provider, id: Option<&str>) {
        let of = |c: &&UsageWeb| c.provider == p;
        let i = self
            .usage_web
            .iter()
            .position(|c| of(&c) && id.is_some_and(|id| c.account.safe_id() == id))
            .or_else(|| self.usage_web.iter().position(|c| of(&c) && c.state == "login"))
            .or_else(|| self.usage_web.iter().position(|c| of(&c)));
        if let Some(i) = i {
            self.usage_show(i);
        }
    }

    /// A panel „Megnyit” linkje: a fiók oldala (claude.ai a választott szervezetben, illetve
    /// chatgpt.com) egy rendes, átméretezhető ablakban, a fiók saját belépésével. Ha a fiók
    /// nincs belépve, a belépőablak nyílik meg.
    pub(crate) fn usage_open(&mut self, p: Provider, id: Option<&str>) {
        let Some(i) = self.usage_web.iter().position(|c| c.provider == p && id.is_none_or(|id| c.account.safe_id() == id)) else {
            return;
        };
        let c = &mut self.usage_web[i];
        if c.state == "login" {
            return self.usage_show(i);
        }
        let label = c.label();
        if !c.browsing {
            log(format!("{label} megnyitva"));
            c.window.set_title(&format!("CyberShell – {label}"));
            c.window.set_inner_size(tao::dpi::LogicalSize::new(1200.0, 860.0));
            // a választott szervezet: a claude.ai a `lastActiveOrg` süti szerint nyit; a süti az
            // üresjárati oldalon (ugyanazon a webhelyen) állítható be, utána jön a teljes alkalmazás
            let uuid: String = c.org_uuid.chars().filter(|ch| ch.is_ascii_hexdigit() || *ch == '-').collect();
            let on_site = c.webview.url().is_ok_and(|u| u.starts_with(&format!("{}/", c.provider.origin())));
            if c.provider == Provider::Claude && !uuid.is_empty() && on_site {
                let _ = c.webview.evaluate_script(&format!(
                    "document.cookie = 'lastActiveOrg={uuid}; path=/; secure; samesite=lax; max-age=31536000'; location.href = '{}';",
                    c.provider.app_url()
                ));
            } else {
                let _ = c.webview.load_url(c.provider.app_url());
            }
        }
        c.browsing = true;
        c.visible = true;
        c.window.set_visible(true);
        c.window.set_focus();
    }

    pub(crate) fn usage_show(&mut self, i: usize) {
        if let Some(c) = self.usage_web.get_mut(i) {
            log(format!("{} belépőablak megnyitva", c.label()));
            c.browsing = false;
            c.window.set_title(&c.login_title);
            let _ = c.webview.load_url(c.provider.login_url());
            c.window.set_visible(true);
            c.window.set_focus();
            c.visible = true;
        }
    }

    pub(crate) fn usage_hide(&mut self, i: usize) {
        if let Some(c) = self.usage_web.get_mut(i) {
            c.window.set_visible(false);
            c.visible = false;
            c.browsing = false;
            // a nehéz webalkalmazás helyett egy üres oldalon várakozunk
            let _ = c.webview.load_url(c.provider.idle_url());
        }
    }

    /// Az ablakban betöltődött egy oldal: ha a szolgáltató oldalán vagyunk, lekérdezünk.
    /// A teljes alkalmazás betöltése után (munkamenet megújítása) hagyunk időt az oldalnak.
    pub(crate) fn on_usage_loaded(&mut self, i: usize, url: &str) {
        let Some(c) = self.usage_web.get_mut(i) else { return };
        // böngészés közben nem kérdezünk le minden oldalváltáskor (az időzített lekérés elég)
        if c.browsing || !url.starts_with(&format!("{}/", c.provider.origin())) {
            return;
        }
        if !c.visible && c.revived && !url.starts_with(c.provider.idle_url()) {
            c.next_fetch = Instant::now() + Duration::from_secs(6);
            return;
        }
        self.usage_fetch(i);
    }

    pub(crate) fn on_usage_web(&mut self, i: usize, raw: &str) {
        let Ok(v) = serde_json::from_str::<Value>(raw) else { return };
        let Some(label) = self.usage_web.get(i).map(UsageWeb::label) else { return };
        let status = v["status"].as_str().unwrap_or("");
        if status == "skip" {
            // nem a szolgáltató oldalán vagyunk (pl. hibaoldal, mert nem volt hálózat):
            // fél perc múlva újratöltjük az oldalt
            if let Some(c) = self.usage_web.get_mut(i)
                && !c.visible
                && c.state != "ok"
            {
                c.state = "error";
                c.next_fetch = Instant::now() + Duration::from_secs(30);
                self.publish_usage();
            }
            return;
        }
        log(format!(
            "AI-használat ({label}): {status} {}{}{}",
            v["code"].as_i64().map(|c| format!("HTTP {c} ")).unwrap_or_default(),
            v["message"].as_str().unwrap_or(""),
            v["org"].as_str().map(|o| format!("szervezet: {o}")).unwrap_or_default()
        ));
        // a belépéssel elérhető szervezetek (név és képességek, nem titok): segít a config.json
        // `org` értékének megválasztásában; csak változáskor írjuk ki
        if let Some(orgs) = v.get("orgs").filter(|o| o.is_array()).map(Value::to_string)
            && self.usage_web[i].orgs_logged != orgs
        {
            log(format!("{label}: elérhető szervezetek: {orgs}"));
            self.usage_web[i].orgs_logged = orgs;
        }
        match status {
            "ok" => {
                let provider = self.usage_web[i].provider;
                let entry = match provider {
                    Provider::Claude => claude_web_payload(&v),
                    Provider::ChatGpt => chatgpt_web_payload(&v),
                };
                if entry["status"] != "ok" {
                    // ismeretlen formátum: a kulcsneveket naplózzuk (használati adat, nem titok)
                    let keys: Vec<&str> = v["usage"].as_object().map(|o| o.keys().map(|k| k.as_str()).collect()).unwrap_or_default();
                    log(format!("ismeretlen válasz ({label}), kulcsok: {keys:?}"));
                }
                let c = &mut self.usage_web[i];
                if let Some(u) = v["orgUuid"].as_str() {
                    c.org_uuid = u.to_string();
                }
                if entry["status"] == "ok" {
                    c.state = "ok";
                    c.ok = Some((Instant::now(), entry));
                    if !c.persisted {
                        c.persisted = true;
                        let n = persist_cookies(&c.webview, c.provider.origin());
                        log(format!("{label}: belépés megjegyezve ({n} süti)"));
                    }
                }
                let (visible, revived) = (c.visible && !c.browsing, c.revived);
                if visible {
                    self.usage_hide(i);
                } else if revived {
                    log(format!("{label}: a munkamenet megújult"));
                    let c = &self.usage_web[i];
                    let _ = c.webview.load_url(c.provider.idle_url());
                }
                // egy későbbi lejáratnál újra megpróbálhatjuk a megújítást
                self.usage_web[i].revived = false;
            }
            "login" => {
                let c = &mut self.usage_web[i];
                // először megpróbáljuk megújítani a munkamenetet (lásd `revived`)
                if !c.revived && !c.visible {
                    c.revived = true;
                    log(format!("{label}: a munkamenet lejárt kötését a teljes oldal betöltésével megújítom"));
                    c.next_fetch = Instant::now() + Duration::from_secs(60);
                    let _ = c.webview.load_url(c.provider.app_url());
                    return;
                }
                c.ok = None;
                c.state = "login";
            }
            // nem érhető el (hálózat, szerverhiba): hamarabb újrapróbáljuk
            _ => {
                let c = &mut self.usage_web[i];
                if c.state != "ok" || c.ok.is_none() {
                    c.state = "error";
                }
                c.next_fetch = Instant::now() + Duration::from_secs(30);
            }
        }
        self.publish_usage();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chatgpt_usage_windows() {
        let v: Value = serde_json::from_str(
            r#"{"status":"ok","plan":"","usage":{"plan_type":"Plus","rate_limit":{"allowed":true,
              "primary_window":{"used_percent":12,"limit_window_seconds":18000,"reset_after_seconds":3600,"reset_at":4102444800},
              "secondary_window":{"used_percent":40.5,"limit_window_seconds":604800,"reset_at":4102444900}}}}"#,
        )
        .unwrap();
        let p = chatgpt_web_payload(&v);
        assert_eq!(p["status"], "ok");
        assert_eq!(p["plan"], "plus");
        assert_eq!(p["limits"][0]["key"], "five_hour");
        assert_eq!(p["limits"][0]["pct"], 12.0);
        assert_eq!(p["limits"][0]["resetsAt"], 4_102_444_800_000u64);
        assert_eq!(p["limits"][1]["key"], "seven_day");
        assert_eq!(p["limits"][1]["minutes"], 10080);
    }

    #[test]
    fn chatgpt_usage_codex_shape_and_unknown() {
        let v: Value = serde_json::from_str(
            r#"{"usage":{"rate_limits":{"primary":{"used_percent":5,"window_minutes":300,"resets_in_seconds":60}}},"plan":"pro"}"#,
        )
        .unwrap();
        let p = chatgpt_web_payload(&v);
        assert_eq!(p["status"], "ok");
        assert_eq!(p["plan"], "pro");
        assert_eq!(p["limits"][0]["key"], "five_hour");
        let bad: Value = serde_json::from_str(r#"{"usage":{"foo":1}}"#).unwrap();
        assert_eq!(chatgpt_web_payload(&bad)["status"], "error");
    }
}
