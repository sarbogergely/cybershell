//! Jobb gombos menük a panelen és a kereteken: a Start gomb menüje (mint a Windows Win+X
//! menüje: Eszközkezelő, Lemezkezelés, Terminál…) és a keretekre kattintva a „Gép adatai”
//! ablak (processzor, gyártó és típus, memória, háttértárak, kijelzők).

use crate::hub::Hub;
use crate::{log, sysinfo, wintrack};
use serde_json::{Value, json};

/// A Start menü (Win+X) parancsai: azonosító, ikon, magyar/angol/lengyel/német/spanyol felirat.
const WINX: &[(&str, &str, [&str; 5])] = &[
    (
        "apps",
        "box",
        ["Telepített alkalmazások", "Installed apps", "Zainstalowane aplikacje", "Installierte Apps", "Aplicaciones instaladas"],
    ),
    ("power", "power", ["Energiagazdálkodási lehetőségek", "Power options", "Opcje zasilania", "Energieoptionen", "Opciones de energía"]),
    ("eventvwr", "doc", ["Eseménynapló", "Event Viewer", "Podgląd zdarzeń", "Ereignisanzeige", "Visor de eventos"]),
    ("system", "pc", ["Rendszer", "System", "System", "System", "Sistema"]),
    ("devmgmt", "chip", ["Eszközkezelő", "Device Manager", "Menedżer urządzeń", "Geräte-Manager", "Administrador de dispositivos"]),
    (
        "network",
        "network",
        ["Hálózati kapcsolatok", "Network connections", "Połączenia sieciowe", "Netzwerkverbindungen", "Conexiones de red"],
    ),
    ("diskmgmt", "disk", ["Lemezkezelés", "Disk Management", "Zarządzanie dyskami", "Datenträgerverwaltung", "Administración de discos"]),
    (
        "compmgmt",
        "settings",
        ["Számítógép-kezelés", "Computer Management", "Zarządzanie komputerem", "Computerverwaltung", "Administración de equipos"],
    ),
    ("terminal", "terminal", ["Terminál", "Terminal", "Terminal", "Terminal", "Terminal"]),
    (
        "terminal-admin",
        "shield",
        [
            "Terminál (rendszergazda)",
            "Terminal (Admin)",
            "Terminal (administrator)",
            "Terminal (Administrator)",
            "Terminal (administrador)",
        ],
    ),
    ("taskmgr", "bar", ["Feladatkezelő", "Task Manager", "Menedżer zadań", "Task-Manager", "Administrador de tareas"]),
    ("settings", "settings", ["Gépház", "Settings", "Ustawienia", "Einstellungen", "Configuración"]),
    ("explorer", "folder", ["Fájlkezelő", "File Explorer", "Eksplorator plików", "Explorer", "Explorador de archivos"]),
    ("run", "rocket", ["Futtatás", "Run", "Uruchom", "Ausführen", "Ejecutar"]),
    ("desktop", "panels", ["Asztal", "Desktop", "Pulpit", "Desktop", "Escritorio"]),
    ("signout", "user", ["Kijelentkezés", "Sign out", "Wyloguj się", "Abmelden", "Cerrar sesión"]),
    ("sleep", "moon", ["Alvó állapot", "Sleep", "Uśpij", "Energie sparen", "Suspender"]),
    ("restart", "reload", ["Újraindítás", "Restart", "Uruchom ponownie", "Neu starten", "Reiniciar"]),
    ("shutdown", "power", ["Leállítás", "Shut down", "Zamknij", "Herunterfahren", "Apagar"]),
];

impl Hub {
    fn tr5(&self, t: &[&str; 5]) -> String {
        self.tr(t[0], t[1], t[2], t[3], t[4])
    }

    /// Jobb kattintás a panel Start gombján: a Windows Win+X menüjének parancsai.
    pub(crate) fn start_menu(&mut self, idx: usize, msg: &Value) {
        let items: Vec<Value> = WINX
            .iter()
            .map(|(cmd, icon, t)| {
                let danger = matches!(*cmd, "shutdown" | "restart" | "signout");
                json!({ "cmd": cmd, "icon": icon, "label": self.tr5(t), "danger": danger })
            })
            .collect();
        let n = items.len() as f64;
        let h = 38.0 + n * 30.0 + (n - 1.0) * 2.0 + 10.0;
        let payload = json!({ "type": "menu", "name": "START", "hwnd": 0, "items": items, "compact": true });
        log("Start gomb: jobb gombos menü");
        self.popup_open(idx, msg, 300.0, h, json!({ "menu": true, "winx": true }), payload);
    }

    /// A Start gomb menüjének választása (és a Gép adatai ablak Rendszer gombja).
    pub(crate) fn winx_pick(&mut self, cmd: &str) {
        log(format!("Start gomb menü: {cmd}"));
        let open = |f: &str, a: &str| wintrack::shell_open(f, a, "", false);
        let ok = match cmd {
            "apps" => open("ms-settings:appsfeatures", ""),
            "power" => open("ms-settings:powersleep", ""),
            "eventvwr" => open("eventvwr.msc", ""),
            "system" => open("ms-settings:about", ""),
            "devmgmt" => open("devmgmt.msc", ""),
            "network" => open("ms-settings:network", ""),
            "diskmgmt" => open("diskmgmt.msc", ""),
            "compmgmt" => open("compmgmt.msc", ""),
            "terminal" => open("wt.exe", "") || open("powershell.exe", ""),
            "terminal-admin" => wintrack::shell_verb("runas", "wt.exe", "") || wintrack::shell_verb("runas", "powershell.exe", ""),
            "taskmgr" => open("taskmgr.exe", ""),
            "settings" => open("ms-settings:", ""),
            "explorer" => open("explorer.exe", ""),
            // a Windows Futtatás ablaka, illetve az Asztal megjelenítése (shell-mappák)
            "run" => open("explorer.exe", "shell:::{2559a1f3-21d7-11d4-bdaf-00c04f60b9f0}"),
            "desktop" => open("explorer.exe", "shell:::{3080F90D-D7AD-11D9-BD98-0000947B0257}"),
            "signout" | "sleep" | "restart" | "shutdown" => {
                self.power(cmd);
                true
            }
            _ => return,
        };
        if !ok {
            log(format!("Start gomb menü: nem sikerült megnyitni ({cmd})"));
        }
    }

    /// Jobb kattintás a kereteken (a képernyő szélén): a gép adatai egy kis ablakban.
    pub(crate) fn sysinfo_popup(&mut self, idx: usize, msg: &Value) {
        let d = sysinfo::collect();
        let mut rows: Vec<Value> = Vec::new();
        let head = |t: String| json!({ "h": t });
        let row = |k: String, v: String| json!({ "k": k, "v": v });
        // gyártó és típus; ha a típus a gyártóval kezdődik (pl. „HP EliteBook…”), a gyártó egyszer
        let placeholder =
            |s: &&str| s.is_empty() || s.to_lowercase().starts_with("system ") || s.eq_ignore_ascii_case("To be filled by O.E.M.");
        let (mk, md) = (d["maker"].as_str().unwrap_or(""), d["model"].as_str().unwrap_or(""));
        let (mk, md) = (if placeholder(&mk) { "" } else { mk }, if placeholder(&md) { "" } else { md });
        let device = if !mk.is_empty() && md.to_lowercase().starts_with(&mk.to_lowercase()) {
            md.to_string()
        } else {
            format!("{mk} {md}").trim().to_string()
        };
        rows.push(head(self.tr("RENDSZER", "SYSTEM", "SYSTEM", "SYSTEM", "SISTEMA")));
        if !device.is_empty() {
            rows.push(row(self.tr("Gép", "Device", "Urządzenie", "Gerät", "Equipo"), device));
        }
        let threads = d["threads"].as_u64().unwrap_or(0);
        let cpu = d["cpu"].as_str().unwrap_or("").replace("(R)", "").replace("(TM)", "").replace(" CPU", "");
        let cpu = cpu.split_whitespace().collect::<Vec<_>>().join(" ");
        let cpu =
            if threads > 0 { format!("{cpu} · {threads} {}", self.tr("szál", "threads", "wątków", "Threads", "hilos")) } else { cpu };
        rows.push(row(self.tr("Processzor", "Processor", "Procesor", "Prozessor", "Procesador"), cpu));
        for g in d["gpus"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            rows.push(row(self.tr("Videókártya", "Graphics", "Grafika", "Grafik", "Gráficos"), g.to_string()));
        }
        rows.push(row("Windows".into(), d["os"].as_str().unwrap_or("").to_string()));

        rows.push(head(self.tr("MEMÓRIA ÉS TÁRHELY", "MEMORY AND STORAGE", "PAMIĘĆ I DYSKI", "SPEICHER", "MEMORIA Y DISCOS")));
        let free_of = self.tr("szabad", "free", "wolne", "frei", "libre");
        let (rt, rf) = (d["ramTotal"].as_u64().unwrap_or(0), d["ramFree"].as_u64().unwrap_or(0));
        if rt > 0 {
            rows.push(row(
                self.tr("Memória", "Memory", "Pamięć", "Arbeitsspeicher", "Memoria"),
                format!("{} / {} {free_of}", self.gb(rf), self.gb(rt)),
            ));
        }
        for disk in d["disks"].as_array().into_iter().flatten() {
            let (t, f) = (disk["total"].as_u64().unwrap_or(0), disk["free"].as_u64().unwrap_or(0));
            let label = disk["label"].as_str().unwrap_or("");
            let k = format!(
                "{}:{}",
                disk["letter"].as_str().unwrap_or("?"),
                if label.is_empty() { String::new() } else { format!(" {label}") }
            );
            rows.push(row(k, format!("{} / {} {free_of}", self.gb(f), self.gb(t))));
        }

        rows.push(head(self.tr("KIJELZŐK", "DISPLAYS", "WYŚWIETLACZE", "BILDSCHIRME", "PANTALLAS")));
        for (i, m) in d["displays"].as_array().into_iter().flatten().enumerate() {
            let inches = m["inches"].as_f64().unwrap_or(0.0);
            let size = if inches > 0.0 { format!("{}\" · ", self.num1(inches)) } else { String::new() };
            // az általános meghajtónév („Generic PnP Monitor”) nem mond semmit
            let name = m["name"].as_str().filter(|n| !n.starts_with("Generic")).unwrap_or("");
            let v = format!(
                "{size}{} × {} · {} Hz{}",
                m["w"],
                m["h"],
                m["hz"],
                if name.is_empty() { String::new() } else { format!(" · {name}") }
            );
            let k = format!("{} {}", self.tr("Kijelző", "Display", "Ekran", "Bildschirm", "Pantalla"), i + 1);
            rows.push(row(k, v));
        }

        let n_head = rows.iter().filter(|r| r.get("h").is_some()).count() as f64;
        let n_row = rows.len() as f64 - n_head;
        let h = 38.0 + n_head * 24.0 + n_row * 22.0 + 8.0 + 32.0 + 10.0;
        let btn =
            self.tr("Rendszer beállításai", "System settings", "Ustawienia systemu", "Systemeinstellungen", "Configuración del sistema");
        let title = self.tr("GÉP ADATAI", "THIS PC", "TEN KOMPUTER", "DIESER PC", "ESTE EQUIPO");
        let payload = json!({ "type": "info", "name": title, "rows": rows, "button": { "cmd": "system", "label": btn } });
        log("keret: gép adatai");
        self.popup_open(idx, msg, 420.0, h, json!({ "menu": true, "winx": true }), payload);
    }

    /// Bájt GB-ban, egy tizedessel (a nyelv tizedesjelével), 1000 GB fölött TB-ban.
    fn gb(&self, b: u64) -> String {
        let g = b as f64 / 1024f64.powi(3);
        if g >= 1000.0 { format!("{} TB", self.num1(g / 1024.0)) } else { format!("{} GB", self.num1(g)) }
    }

    fn num1(&self, x: f64) -> String {
        let s = if (x - x.round()).abs() < 0.05 { format!("{}", x.round() as i64) } else { format!("{x:.1}") };
        if self.cfg.language == "en" { s } else { s.replace('.', ",") }
    }
}
