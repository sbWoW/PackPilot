#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod device_access;
mod diagnostics;
mod game;
#[cfg(target_os = "macos")]
mod mac_update;
#[cfg(any(windows, target_os = "linux", test))]
mod portable;
mod self_update;
use anyhow::{bail, ensure, Context, Result};
use packpilot::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tauri::Manager;

const PUBLIC: &str = include_str!("../release.pub");
const PERIOD: Duration = Duration::from_secs(15 * 60);
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
struct Config {
    server: Option<String>,
    path: Option<PathBuf>,
    newest: std::collections::BTreeMap<String, u64>,
    dates: Vec<(String, VersionDate)>,
    auto: bool,
    app_auto: bool,
    app_attempt: Option<String>,
    report_acks: Vec<reports::Ack>,
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
struct VersionDate {
    published: u64,
    committed: Option<u64>,
}
const DATE_LIMIT: usize = 32;
impl Config {
    fn date(&self, channel: &str, version: &str) -> Option<VersionDate> {
        let key = digest(format!("{channel}/{version}").as_bytes());
        self.dates
            .iter()
            .find(|(k, _)| k == &key)
            .map(|(_, date)| *date)
    }
    fn remember(
        &mut self,
        channel: &str,
        version: &str,
        date: VersionDate,
        installed: Option<&str>,
    ) {
        let key = digest(format!("{channel}/{version}").as_bytes());
        self.dates.retain(|(k, _)| k != &key);
        self.dates.insert(0, (key, date));
        // Keep the installed version even when automatic updates are disabled.
        if self.dates.len() > DATE_LIMIT {
            if let Some(old) = installed {
                let keep = digest(format!("{channel}/{old}").as_bytes());
                if self.dates[DATE_LIMIT].0 == keep {
                    self.dates.swap(DATE_LIMIT - 1, DATE_LIMIT);
                }
            }
            self.dates.truncate(DATE_LIMIT);
        }
    }
}
#[derive(Serialize)]
struct Summary {
    version: String,
    notes: Vec<String>,
    #[serde(flatten)]
    date: VersionDate,
    bytes: u64,
}
#[derive(Serialize)]
struct View {
    app_version: &'static str,
    app_auto: bool,
    app_update: Option<self_update::Offer>,
    app_problem: Option<String>,
    app_checked: Option<u64>,
    path: String,
    installed: Option<String>,
    installed_date: Option<VersionDate>,
    can_reload: bool,
    backup: Option<String>,
    pending: bool,
    addons: Vec<addons::Check>,
    modules: Vec<String>,
    profile: Option<addons::Profile>,
    running: bool,
    auto: bool,
    source: &'static str,
    latest: Option<Summary>,
    checked: Option<u64>,
    problem: Option<String>,
    diagnostics: Option<diagnostics::DiagnosticsView>,
}
struct App {
    device: device_access::DeviceAccess,
    updates: self_update::Updates,
    file: PathBuf,
    config: Config,
    // The verified profile lives in memory for the current authorization only.
    release: Option<Release>,
    checked: Option<u64>,
    problem: Option<String>,
    next: Instant,
    waiting_for_game: bool,
    report_preview: Option<reports::Preview>,
    report_receipt: Option<reports::Ack>,
    unsaved_ack: Option<reports::Ack>,
}
fn entry(server: &str) -> Result<keyring::Entry> {
    Ok(keyring::Entry::new(
        "io.github.sbwow.packpilot",
        &digest(endpoint(server)?.as_bytes()),
    )?)
}
fn invite(value: &str) -> Result<(String, &str)> {
    let (api, code) = value.trim().split_once('#').context("Invalid invite")?;
    ensure!(
        code.len() == 32 && code.bytes().all(|c| c.is_ascii_hexdigit()),
        "Invalid invite"
    );
    Ok((endpoint(api)?, code))
}
impl App {
    fn load(dir: &Path) -> Result<Self> {
        let file = dir.join("settings.json");
        let config = if file.try_exists()? {
            serde_json::from_slice(&fs::read(&file)?)?
        } else {
            Config::default()
        };
        Ok(Self {
            device: Default::default(),
            config,
            file,
            updates: Default::default(),
            release: None,
            checked: None,
            problem: None,
            next: Instant::now(),
            waiting_for_game: false,
            report_preview: None,
            report_receipt: None,
            unsaved_ack: None,
        })
    }
    fn save(&mut self, config: Config) -> Result<()> {
        fs::create_dir_all(self.file.parent().unwrap())?;
        atomic_write(&self.file, &serde_json::to_vec_pretty(&config)?)?;
        if !config.auto {
            self.waiting_for_game = false
        }
        if self.config.server != config.server {
            self.device.clear();
        }
        self.config = config;
        Ok(())
    }
    fn api(&self) -> Result<&str> {
        self.config
            .server
            .as_deref()
            .context("Activate online access first")
    }
    fn release(&self) -> Result<&Release> {
        self.api()?;
        self.release.as_ref().context("Missing server profile")
    }
    fn target(&self) -> Result<PathBuf> {
        let profile = &self.release()?.profile;
        let path = self
            .config
            .path
            .as_deref()
            .context("Select game directory")?;
        let verified = game::addons(path, profile)?;
        ensure!(path == verified, "Game directory changed");
        Ok(verified)
    }
    fn open_addon(&self, folder: &str, web: bool) -> Result<()> {
        let r = self.release()?;
        let addon = r
            .addons
            .iter()
            .find(|a| a.folder == folder)
            .context("Unknown addon")?;
        if !web {
            #[cfg(windows)]
            let opened = open::that_detached(addon.app_url());
            #[cfg(not(windows))]
            let opened = open::that(addon.app_url());
            if opened.is_ok() {
                return Ok(());
            }
        }
        open::that_detached(addon.web_url(&r.profile)).context("Could not open CurseForge")
    }
    fn view(&self) -> View {
        let mut v = View {
            app_version: app_release::CURRENT,
            app_auto: self.config.app_auto,
            app_update: self.updates.offer(),
            app_problem: self.updates.problem.clone(),
            app_checked: self.updates.checked,
            path: String::new(),
            installed: None,
            installed_date: None,
            can_reload: false,
            backup: None,
            pending: false,
            addons: vec![],
            modules: vec![],
            profile: None,
            running: false,
            auto: false,
            source: if self.config.server.is_some() {
                "online"
            } else {
                "none"
            },
            latest: None,
            checked: self.checked,
            problem: self.problem.clone(),
            diagnostics: None,
        };
        let Ok(r) = self.release() else { return v };
        let profile = &r.profile;
        let spec = &profile.spec;
        v.profile = Some(profile.clone());
        v.can_reload = game::can_reload(profile);
        v.modules = spec.modules.clone();
        v.latest = Some(Summary {
            version: r.version.clone(),
            notes: r.notes.clone(),
            date: VersionDate {
                published: r.published,
                committed: r.committed,
            },
            bytes: r.bytes,
        });
        v.auto = self.config.auto;
        v.running = game::running(profile).unwrap_or_else(|e| {
            v.problem = Some(e.to_string());
            true
        });
        let target = self.target().ok();
        v.diagnostics = self.diagnostics_view(target.as_deref());
        v.addons = addons::scan(target.as_deref(), profile, &r.addons);
        if let Some(target) = target {
            v.path = target.display().to_string();
            v.pending = sb_addon_core::pending(&target);
            if !v.pending {
                match sb_addon_core::inspect(spec, &target) {
                    Ok(i) => {
                        v.installed = i;
                        if let (Some(version), Ok(api)) = (&v.installed, self.api()) {
                            v.installed_date = self.config.date(&digest(api.as_bytes()), version);
                        }
                    }
                    Err(e) => v.problem = Some(format!("{e:#}")),
                }
                match sb_addon_core::backup_version(spec, &target) {
                    Ok(b) => v.backup = b,
                    Err(e) => v.problem = Some(format!("{e:#}")),
                }
            }
        }
        v
    }
    fn check(&mut self) -> Result<()> {
        self.next = Instant::now() + PERIOD;
        self.release = None;
        self.checked = None;
        self.waiting_for_game = false;
        let api = self.api()?;
        let release = self
            .device
            .request(api, |token| latest(api, token, PUBLIC))?;
        let channel = digest(endpoint(api)?.as_bytes());
        let previous = self
            .config
            .newest
            .get(&channel)
            .copied()
            .unwrap_or_default();
        ensure!(release.published >= previous, "Older release rejected");
        let path = self
            .config
            .path
            .clone()
            .or_else(|| game::detect(&release.profile));
        let date = VersionDate {
            published: release.published,
            committed: release.committed,
        };
        if path != self.config.path
            || release.published != previous
            || self.config.date(&channel, &release.version) != Some(date)
        {
            let mut config = self.config.clone();
            let installed = if config.dates.len() >= DATE_LIMIT {
                path.as_ref()
                    .and_then(|dir| game::addons(dir, &release.profile).ok())
                    .and_then(|dir| {
                        sb_addon_core::inspect(&release.profile.spec, &dir)
                            .ok()
                            .flatten()
                    })
            } else {
                None
            };
            config.remember(&channel, &release.version, date, installed.as_deref());
            config.newest.insert(channel, release.published);
            config.path = path;
            self.save(config)?;
        }
        self.checked = Some(now());
        self.release = Some(release);
        self.problem = None;
        Ok(())
    }
    fn install(&self) -> Result<()> {
        let target = self.target()?;
        let r = self.release()?;
        let profile = &r.profile;
        ensure!(
            !sb_addon_core::pending(&target),
            "Recover interrupted installation first"
        );
        if sb_addon_core::inspect(&profile.spec, &target)?.as_deref() == Some(&r.version) {
            return Ok(());
        }
        game::allow_install(profile)?;
        let api = self.api()?;
        let bytes = self.device.request(api, |token| download(api, token, r))?;
        let mut file = tempfile::NamedTempFile::new()?;
        file.write_all(&bytes)?;
        file.flush()?;
        game::allow_install(profile)?;
        ensure!(target == self.target()?, "Game directory changed");
        sb_addon_core::install_guarded(&profile.spec, &target, file.path(), &r.version, || {
            game::allow_install(profile)
        })
    }
    fn perform(&mut self, action: &str, value: &str) -> Result<()> {
        match action {
            "activate" => {
                ensure!(self.config.server.is_none(), "Disconnect first");
                let (server, code) = invite(value)?;
                let credential = entry(&server)?;
                #[cfg(target_os = "linux")]
                device_access::check_store()?;
                let token = zeroize::Zeroizing::new(activate(&server, code)?);
                credential.set_password(&token)?;
                self.save(Config {
                    server: Some(server.clone()),
                    path: None,
                    auto: false,
                    ..self.config.clone()
                })?;
                self.device.remember(&server, token);
                self.check()?;
            }
            "disconnect" => {
                self.report_preview = None;
                self.report_receipt = None;
                let credential = entry(self.api()?)?;
                match credential.delete_credential() {
                    Ok(()) | Err(keyring::Error::NoEntry) => (),
                    Err(e) => return Err(e.into()),
                }
                self.device.clear();
                self.release = None;
                self.checked = None;
                self.save(Config {
                    server: None,
                    path: None,
                    auto: false,
                    ..self.config.clone()
                })?;
            }
            "choose" => {
                let profile = &self.release()?.profile;
                if let Some(dir) = rfd::FileDialog::new()
                    .set_title(&profile.game)
                    .pick_folder()
                {
                    let path = game::addons(&dir, profile)?;
                    self.report_preview = None;
                    self.save(Config {
                        path: Some(path),
                        auto: false,
                        ..self.config.clone()
                    })?;
                }
            }
            "auto" => {
                self.release()?;
                let auto = value.parse::<bool>()?;
                if auto {
                    self.target()?;
                }
                self.save(Config {
                    auto,
                    ..self.config.clone()
                })?;
            }
            "curseforge" | "addonWeb" => self.open_addon(value, action == "addonWeb")?,
            "check" => self.check()?,
            "install" => self.install()?,
            "restore" | "recover" => {
                let target = self.target()?;
                self.save(Config {
                    auto: false,
                    ..self.config.clone()
                })?;
                let profile = &self.release()?.profile;
                game::closed(profile)?;
                if action == "restore" {
                    sb_addon_core::restore_guarded(&profile.spec, &target, || {
                        game::closed(profile)
                    })?
                } else {
                    sb_addon_core::recover(&profile.spec, &target)?
                }
            }
            _ => bail!("Unknown command"),
        }
        self.problem = None;
        Ok(())
    }
    fn invalidate_denied_access(&mut self, error: &anyhow::Error) {
        if device_access::denied(error) {
            self.device.clear();
            self.release = None;
            self.checked = None;
            self.waiting_for_game = false;
            self.report_preview = None;
            self.report_receipt = None;
        }
    }

    fn tick(&mut self, initial: bool) -> Result<()> {
        if self.config.server.is_none() {
            return Ok(());
        }
        if initial || Instant::now() >= self.next {
            self.check()?
        } else if !self.waiting_for_game {
            return Ok(());
        }
        if self.config.auto {
            let profile = &self.release()?.profile;
            self.waiting_for_game = !game::can_reload(profile) && game::running(profile)?;
            if !self.waiting_for_game {
                self.install()?
            }
        }
        Ok(())
    }
}
type Shared = Arc<Mutex<App>>;
#[tauri::command]
async fn run(
    handle: tauri::AppHandle,
    state: tauri::State<'_, Shared>,
    action: String,
    value: Option<String>,
) -> Result<View, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut app = state
            .lock()
            .map_err(|_| "Updater unavailable".to_string())?;
        if app.updates.exiting {
            return Err("Restart in progress".into());
        }
        if action == "appReady" {
            if !app.updates.ready {
                #[cfg(any(windows, target_os = "linux"))]
                let ack = portable::acknowledge();
                #[cfg(target_os = "macos")]
                let ack = mac_update::acknowledge();
                #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
                if let Err(e) = ack {
                    app.updates.exiting = true;
                    handle.exit(1);
                    return Err(format!("{e:#}"));
                }
                app.updates.ready = true;
                self_update::start_loop(state.clone(), handle);
            }
        } else if action.starts_with("app") {
            if let Err(e) = app.app_action(&action, value.as_deref().unwrap_or_default(), &handle) {
                let detail = format!("{e:#}");
                app.updates.problem = Some(detail.clone());
                return Err(detail);
            }
            app.updates.problem = None;
        } else if action.starts_with("diagnostics") {
            if let Err(e) = app.report_action(&action, value.as_deref().unwrap_or_default()) {
                app.invalidate_denied_access(&e);
                return Err(e.to_string());
            }
        } else if action == "status" {
            let _ = app.sweep_reports();
        } else {
            if let Err(e) = app.perform(&action, value.as_deref().unwrap_or_default()) {
                let detail = format!("{e:#}");
                app.invalidate_denied_access(&e);
                app.problem = Some(detail.clone());
                return Err(detail);
            }
        }
        Ok(app.view())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(windows)]
fn webview_available() -> bool {
    if tauri::webview_version().is_ok_and(|version| !version.is_empty()) {
        return true;
    }
    // A native dialog also works when the webview itself cannot be started.
    use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
    let answer=MessageDialog::new()
        .set_title("PackPilot · Microsoft Edge WebView2")
        .set_description("Microsoft Edge WebView2 fehlt. Möchtest du die Downloadseite von Microsoft öffnen? Starte danach den Updater erneut.\n\nMicrosoft Edge WebView2 is unavailable. Open the Microsoft download page? Restart the updater after installing it.")
        .set_level(MessageLevel::Warning)
        .set_buttons(MessageButtons::YesNo)
        .show();
    if answer == MessageDialogResult::Yes {
        let _ = open::that_detached(
            "https://developer.microsoft.com/microsoft-edge/webview2/#download",
        );
    }
    false
}

fn main() {
    #[cfg(target_os = "macos")]
    if mac_update::helper_mode() {
        return;
    }
    #[cfg(any(windows, target_os = "linux"))]
    if portable::helper_mode() {
        return;
    }
    #[cfg(windows)]
    if !webview_available() {
        return;
    }
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(
        tauri_plugin_updater::Builder::new()
            .pubkey(include_str!("../tauri-app.pub").trim())
            .build(),
    );
    builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let shared = Arc::new(Mutex::new(App::load(&app.path().app_config_dir()?)?));
            app.manage(shared);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![run])
        .run(tauri::generate_context!())
        .expect("Could not start PackPilot");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "Requires an isolated desktop Secret Service"]
    fn linux_secret_service() -> Result<()> {
        device_access::check_store()?;
        let endpoint = format!("https://test-{}.example", std::process::id());
        entry(&endpoint)?.set_password("synthetic-value")?;
        assert_eq!(entry(&endpoint)?.get_password()?, "synthetic-value");
        entry(&endpoint)?.delete_credential()?;
        assert!(matches!(
            entry(&endpoint)?.get_password(),
            Err(keyring::Error::NoEntry)
        ));
        Ok(())
    }

    #[test]
    fn denied_download_clears_checked_state_even_after_a_successful_poll() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut app = App::load(dir.path())?;
        app.checked = Some(42);
        app.waiting_for_game = true;
        app.invalidate_denied_access(&anyhow::anyhow!("offline"));
        assert_eq!(app.checked, Some(42));
        app.invalidate_denied_access(&anyhow::anyhow!("Server HTTP 401").context("package"));
        assert!(app.checked.is_none());
        assert!(!app.waiting_for_game);
        Ok(())
    }

    #[test]
    fn uninvited_is_neutral() -> Result<()> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("latest.json"), "{}")?;
        let mut app = App::load(dir.path())?;
        app.tick(true)?;
        for action in [
            "local",
            "choose",
            "check",
            "install",
            "auto",
            "recover",
            "restore",
            "addonWeb",
            "curseforge",
        ] {
            assert!(app.perform(action, "true").is_err(), "{action}");
        }
        let v = app.view();
        assert_eq!(v.source, "none");
        assert!(
            v.path.is_empty()
                && v.profile.is_none()
                && v.latest.is_none()
                && v.modules.is_empty()
                && v.addons.is_empty()
        );
        Ok(())
    }
    #[test]
    fn version_dates_are_scoped_to_the_verified_source() {
        let mut config = Config::default();
        let date = VersionDate {
            published: 120,
            committed: Some(100),
        };
        config.remember("first", "demo", date, None);
        for i in 0..(2 * DATE_LIMIT) {
            config.remember("first", &i.to_string(), date, Some("demo"));
        }
        assert_eq!(config.dates.len(), DATE_LIMIT);
        assert!(config.date("first", "demo") == Some(date));
        assert!(config.date("second", "demo").is_none());
        assert!(config.date("first", "other").is_none());
    }
    #[test]
    fn activation_requires_complete_link() {
        let code = "a".repeat(32);
        assert!(invite(&code).is_err());
        assert!(invite(&format!("https://example.test/#{code}")).is_ok());
        assert!(invite(&format!("https://example.test/sub/#{code}")).is_err());
    }
}
