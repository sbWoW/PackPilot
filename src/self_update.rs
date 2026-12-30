use super::*;
use app_release::{Candidate, CURRENT, TARGET};

#[derive(Serialize)]
pub(crate) struct Offer {
    pub version: String,
    pub notes: Vec<String>,
}
pub(crate) struct Updates {
    candidate: Option<Candidate>,
    pub problem: Option<String>,
    pub checked: Option<u64>,
    next: Instant,
    pub exiting: bool,
    pub ready: bool,
}
impl Default for Updates {
    fn default() -> Self {
        Self {
            candidate: None,
            problem: None,
            checked: None,
            next: Instant::now(),
            exiting: false,
            ready: false,
        }
    }
}
impl Updates {
    pub fn offer(&self) -> Option<Offer> {
        self.candidate.as_ref().map(|c| Offer {
            version: c.release.version.clone(),
            notes: c.release.notes.clone(),
        })
    }
}
impl App {
    fn receive_app(&mut self, candidate: Result<Option<Candidate>>) -> Result<()> {
        self.updates.candidate = None;
        self.updates.checked = None;
        if let Some(c) = candidate? {
            if c.release.newer_than(CURRENT)? {
                self.updates.candidate = Some(c);
            }
        }
        self.updates.checked = Some(now());
        Ok(())
    }
    fn check_app(&mut self) -> Result<()> {
        self.updates.next = Instant::now() + PERIOD;
        self.receive_app(fetch())
    }
    fn install_app(&mut self, handle: &tauri::AppHandle) -> Result<()> {
        #[cfg(not(target_os = "macos"))]
        let _ = handle;
        ensure!(!self.updates.exiting, "Restart in progress");

        let c = self
            .updates
            .candidate
            .as_ref()
            .context("Check for app updates first")?;
        let release = app_release::verify(&c.envelope, TARGET)?;
        ensure!(
            release == c.release && release.newer_than(CURRENT)?,
            "Invalid application update"
        );
        // A read-only launch must not consume the automatic installation attempt.
        #[cfg(target_os = "macos")]
        mac_update::preflight()?;
        let bytes = release.download()?;
        let envelope = c.envelope.clone();
        // Persist before handing off so a restored version never loops on a bad build.
        self.save(Config {
            app_attempt: Some(release.version.clone()),
            ..self.config.clone()
        })?;
        #[cfg(any(windows, target_os = "linux"))]
        portable::start(&bytes, &envelope)?;
        #[cfg(target_os = "macos")]
        mac_update::start(handle, &release, &bytes, &envelope)?;
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
        bail!("Unsupported platform");
        self.updates.exiting = true;
        handle.exit(0);
        Ok(())
    }
    pub(crate) fn app_action(
        &mut self,
        action: &str,
        value: &str,
        handle: &tauri::AppHandle,
    ) -> Result<()> {
        match action {
            "appAuto" => {
                let app_auto = value.parse::<bool>()?;

                self.save(Config {
                    app_auto,
                    ..self.config.clone()
                })?;
                if app_auto {
                    self.updates.next = Instant::now();
                }
            }
            "appCheck" => self.check_app()?,
            "appInstall" => self.install_app(handle)?,
            _ => bail!("Unknown app command"),
        }
        Ok(())
    }
    fn app_tick(
        &mut self,
        handle: &tauri::AppHandle,
        result: Result<Option<Candidate>>,
    ) -> Result<()> {
        self.receive_app(result)?;
        if let Some(c) = &self.updates.candidate {
            if self.config.app_attempt.as_ref() == Some(&c.release.version) {
                bail!("Previous app update did not complete. Check the update folder before retrying.")
            }
            if self.config.app_auto {
                self.install_app(handle)?
            }
        }
        Ok(())
    }
}

fn fetch() -> Result<Option<Candidate>> {
    app_release::latest(TARGET)
}

// Delay network access until rendering has acknowledged startup. This keeps a
// slow network or a locked keychain from being mistaken for a failed launch.
pub(crate) fn start_loop(shared: Shared, handle: tauri::AppHandle) {
    use tauri::Emitter;
    let app_state = shared.clone();
    let app_handle = handle.clone();
    std::thread::spawn(move || loop {
        let Ok(mut state) = app_state.lock() else {
            break;
        };
        if state.updates.exiting {
            break;
        }
        if Instant::now() >= state.updates.next {
            let next = Instant::now() + PERIOD;
            state.updates.next = next;
            drop(state);
            let result = fetch();
            let Ok(mut state) = app_state.lock() else {
                break;
            };
            if state.updates.exiting {
                break;
            }
            // A manual check supersedes this response.
            if state.updates.next == next {
                state.updates.problem = state
                    .app_tick(&app_handle, result)
                    .err()
                    .map(|e| format!("{e:#}"));
                drop(state);
                let _ = app_handle.emit("updates-changed", ());
            }
        } else {
            drop(state);
        }
        std::thread::sleep(Duration::from_secs(15));
    });
    std::thread::spawn(move || {
        let mut initial = true;
        loop {
            let Ok(mut state) = shared.lock() else { break };
            if state.updates.exiting {
                break;
            }
            let refresh = initial
                || (state.config.server.is_some()
                    && (state.waiting_for_game || Instant::now() >= state.next));
            if let Err(e) = state.tick(initial) {
                state.invalidate_denied_access(&e);
                state.problem = Some(format!("{e:#}"))
            }
            drop(state);
            if refresh {
                let _ = handle.emit("updates-changed", ());
            }
            initial = false;
            std::thread::sleep(Duration::from_secs(15));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn self_updates_without_an_invitation() -> Result<()> {
        let dir = tempfile::tempdir()?;
        fs::write(
            dir.path().join("settings.json"),
            br#"{"newest":{"channel":7}}"#,
        )?;
        let mut app = App::load(dir.path())?;
        assert!(app.config.server.is_none() && !app.config.app_auto);

        app.save(Config {
            app_auto: true,
            app_attempt: Some("1.0.0".into()),
            ..app.config.clone()
        })?;
        let mut restored = App::load(dir.path())?;
        assert!(restored.config.app_auto && restored.config.server.is_none());
        assert_eq!(restored.config.app_attempt.as_deref(), Some("1.0.0"));
        restored.receive_app(Ok(None))?;
        assert!(restored.updates.checked.is_some() && restored.updates.offer().is_none());
        assert!(restored
            .receive_app(Err(anyhow::anyhow!("offline")))
            .is_err());
        assert!(restored.updates.checked.is_none());
        assert_eq!(restored.config.newest["channel"], 7);
        assert!(restored.problem.is_none());
        Ok(())
    }
}
