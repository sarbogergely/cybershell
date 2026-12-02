//! Rögzítés az Ikonok sávján: a futó program rögzítése és a rögzítés feloldása (jobb gombos
//! menüből), valamint a Windows tálcájára rögzített programok egyszeri átvétele.

use crate::hub::Hub;
use crate::{apps, config, log, sys, wintrack};

/// A Windows Fájlkezelőjének parancsikonja: a célja nem fájl, ezért név szerint ismerjük fel.
fn is_explorer_link(name: &str) -> bool {
    let n = name.to_lowercase();
    ["file explorer", "fájlkezelő", "intéző", "eksplorator plików", "explorador de archivos"].contains(&n.as_str()) || n == "explorer"
}

/// Az útvonal utolsó tagja (a fájlnév).
fn file_name(path: &str) -> String {
    std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

impl Hub {
    /// Rajta van-e már a sávon ez a program (azonos útvonal, vagy azonos exe-név).
    fn pinned_index(&self, path: &str) -> Option<usize> {
        let exe = |p: &str| {
            let p = p.to_lowercase();
            p.ends_with(".exe").then(|| file_name(&p))
        };
        let want = exe(path);
        self.cfg.apps.iter().position(|a| {
            let p = a.resolved_path();
            p.eq_ignore_ascii_case(path) || (want.is_some() && exe(&p) == want) || a.exe_names().iter().any(|e| Some(e) == want.as_ref())
        })
    }

    /// Egy futó program (az ablaka exe-je alapján) a sávra kerül. Store-appnál a Start menü
    /// bejegyzésével (`shell:AppsFolder\…`), az ablakokat az exe neve párosítja hozzá.
    pub(crate) fn pin_running(&mut self, path: &str) {
        if path.is_empty() {
            return;
        }
        if let Some(i) = self.pinned_index(path) {
            log(format!("rögzítés: már a sávon van – {}", self.cfg.apps[i].name));
            return;
        }
        let name: String = self.program_name(path).chars().take(24).collect();
        let exe_name = file_name(path).to_lowercase();
        let entry = match apps::app_for_path(&self.start_apps, path).filter(|a| a.target.is_empty()) {
            Some(a) => config::AppEntry {
                name: name.clone(),
                path: format!("shell:AppsFolder\\{}", a.id),
                match_exe: vec![exe_name],
                ..Default::default()
            },
            None => config::AppEntry { name: name.clone(), path: path.to_string(), icon: "exe".into(), ..Default::default() },
        };
        log(format!("rögzítés a sávon: {name} ({})", entry.path));
        self.cfg.apps.push(entry);
        if self.save_config() {
            self.reload();
            let t =
                self.tr("Rögzítve a sávon", "Pinned to the bar", "Przypięto do paska", "An die Leiste angeheftet", "Anclado a la barra");
            self.toast(&format!("{t}: {name}"));
        }
    }

    /// A rögzítés feloldása: a program lekerül a sávról (ha fut, a futó programok közt marad).
    pub(crate) fn unpin(&mut self, id: usize) {
        if id >= self.cfg.apps.len() {
            return;
        }
        let app = self.cfg.apps.remove(id);
        log(format!("rögzítés feloldva: {} ({})", app.name, app.path));
        if self.save_config() {
            self.reload();
            let t = self.tr("Rögzítés feloldva", "Unpinned", "Odpięto", "Losgelöst", "Desanclado");
            self.toast(&format!("{t}: {}", app.name));
        }
    }

    /// Egyszer, az első induláskor (a `check_available` előtt hívandó, az a párosítókat is
    /// újraépíti): a Windows tálcájára rögzített programok közül ami még nincs
    /// a sávon, a végére kerül. Utána a jelző miatt többé nem fut le (a felhasználó által
    /// feloldott programok nem jönnek vissza).
    pub(crate) fn import_taskbar_pins(&mut self) {
        if self.cfg.taskbar_pins_imported {
            return;
        }
        let start = if self.start_apps.is_empty() { apps::enumerate() } else { self.start_apps.clone() };
        let mut added = Vec::new();
        for p in sys::taskbar_pins() {
            let entry = if p.path.to_lowercase().ends_with(".lnk") {
                if is_explorer_link(&p.name) {
                    if self.cfg.apps.iter().any(|a| a.path.eq_ignore_ascii_case("explorer.exe")) {
                        continue;
                    }
                    config::AppEntry {
                        name: self.tr("Fájlkezelő", "File Explorer", "Eksplorator plików", "Explorer", "Explorador de archivos"),
                        path: "explorer.exe".into(),
                        icon: "folder".into(),
                        maximize: Some(false),
                        color: "#f2c94c".into(),
                        ..Default::default()
                    }
                } else if let Some(a) = start.iter().find(|a| a.name.eq_ignore_ascii_case(&p.name)) {
                    // Store-app vagy webes alkalmazás: a Start menü bejegyzésével indul
                    let is_exe = a.target.to_lowercase().ends_with(".exe");
                    let path = if is_exe { a.target.clone() } else { format!("shell:AppsFolder\\{}", a.id) };
                    if self.pinned_index(&path).is_some() {
                        continue;
                    }
                    config::AppEntry {
                        name: p.name.chars().take(24).collect(),
                        path,
                        icon: if is_exe { "exe".into() } else { String::new() },
                        match_title: if is_exe { String::new() } else { p.name.clone() },
                        ..Default::default()
                    }
                } else {
                    log(format!("Windows tálca: nem azonosítható parancsikon, kimarad – {}", p.name));
                    continue;
                }
            } else {
                if self.pinned_index(&p.path).is_some() {
                    continue;
                }
                let name = if p.name.is_empty() { wintrack::display_name(&p.path) } else { p.name.clone() };
                config::AppEntry {
                    name: name.chars().take(24).collect(),
                    path: p.path,
                    args: p.args,
                    icon: "exe".into(),
                    ..Default::default()
                }
            };
            added.push(entry.name.clone());
            self.cfg.apps.push(entry);
        }
        self.cfg.taskbar_pins_imported = true;
        log(format!("Windows tálca rögzítései átvéve: {}", if added.is_empty() { "nincs új".into() } else { added.join(", ") }));
        self.save_config();
    }
}
