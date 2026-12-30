use super::*;

const ACK_LIMIT: usize = 512;

#[derive(Serialize)]
pub(super) struct DiagnosticsView {
    status: &'static str,
    version: String,
    installed: Option<String>,
    incomplete: bool,
    queued: usize,
    reports: Vec<reports::Summary>,
    preview: Option<reports::Preview>,
    receipt: Option<String>,
}

impl App {
    fn diagnostics(&self) -> Result<&Diagnostics> {
        self.release()?
            .diagnostics
            .as_ref()
            .context("Error reporting unavailable")
    }

    fn report_collection(&self) -> Result<reports::Collection> {
        let target = self.target()?;
        let info = self.diagnostics()?;
        ensure!(
            sb_addon_core::inspect_diagnostics(&info.spec, &target)?.is_some(),
            "Install the error reporting addon first"
        );
        reports::Collection::read(self.api()?, &target, info)
    }

    pub(super) fn diagnostics_view(&self, target: Option<&Path>) -> Option<DiagnosticsView> {
        let info = self.diagnostics().ok()?;
        let mut view = DiagnosticsView {
            status: "folder",
            version: info.version.clone(),
            installed: None,
            incomplete: false,
            queued: 0,
            reports: Vec::new(),
            preview: None,
            receipt: None,
        };
        let Some(target) = target else {
            return Some(view);
        };
        if sb_addon_core::diagnostics_pending(target) {
            view.status = "pending";
            return Some(view);
        }
        let installed = match sb_addon_core::inspect_diagnostics(&info.spec, target) {
            Ok(Some(version)) => version,
            Ok(None) => {
                view.status = "missing";
                return Some(view);
            }
            Err(_) => {
                view.status = "unreadable";
                return Some(view);
            }
        };
        view.status = "installed";
        view.installed = Some(installed);
        match reports::Collection::read(self.api().ok()?, target, info) {
            Ok(collection) => {
                let mut acks = self.config.report_acks.clone();
                acks.extend(self.unsaved_ack.clone());
                view.queued = acks
                    .iter()
                    .filter(|ack| ack.scope == collection.scope())
                    .count();
                view.incomplete = collection.incomplete;
                view.reports = collection.summaries(&acks);
                view.preview = self
                    .report_preview
                    .as_ref()
                    .filter(|preview| preview.scope == collection.scope())
                    .cloned();
                view.receipt = self
                    .report_receipt
                    .as_ref()
                    .filter(|ack| ack.scope == collection.scope())
                    .map(|ack| ack.receipt.clone());
            }
            Err(_) => view.incomplete = true,
        }
        Some(view)
    }

    pub(super) fn report_action(&mut self, action: &str, value: &str) -> Result<()> {
        match action {
            "diagnosticsInstall" => {
                self.report_preview = None;
                self.install_diagnostics()
            }
            "diagnosticsPreview" => {
                self.report_preview = None;
                let report = self
                    .report_collection()?
                    .find(value)
                    .context("Saved report unavailable")?;
                ensure!(
                    !self
                        .config
                        .report_acks
                        .iter()
                        .chain(self.unsaved_ack.iter())
                        .any(|ack| report.matches(ack)),
                    "Saved report was already sent"
                );
                self.report_preview = Some(report);
                Ok(())
            }
            "diagnosticsCancel" => {
                self.report_preview = None;
                Ok(())
            }
            "diagnosticsSend" => self.send_report(value),
            _ => bail!("Unknown command"),
        }
    }

    fn install_diagnostics(&self) -> Result<()> {
        let target = self.target()?;
        let info = self.diagnostics()?;
        let profile = &self.release()?.profile;
        game::allow_install(profile)?;
        if !sb_addon_core::diagnostics_pending(&target)
            && sb_addon_core::inspect_diagnostics(&info.spec, &target)?.as_deref()
                == Some(&info.version)
        {
            return Ok(());
        }
        let api = self.api()?;
        let bytes = self
            .device
            .request(api, |token| download_diagnostics(api, token, info))?;
        let mut file = tempfile::NamedTempFile::new()?;
        file.write_all(&bytes)?;
        file.flush()?;
        game::allow_install(profile)?;
        ensure!(target == self.target()?, "Game directory changed");
        sb_addon_core::install_diagnostics_guarded(
            &info.spec,
            &target,
            file.path(),
            &info.version,
            || game::allow_install(profile),
        )
    }

    fn send_report(&mut self, reference: &str) -> Result<()> {
        self.remember_receipt()?;
        ensure!(
            self.config.report_acks.len() < ACK_LIMIT,
            "Too many confirmed reports"
        );
        let preview = self
            .report_preview
            .as_ref()
            .context("Preview the report first")?;
        ensure!(preview.reference == reference, "Preview the report first");
        let fresh = self.report_collection()?.find(reference);
        if !fresh.is_some_and(|fresh| {
            fresh.scope == preview.scope && fresh.fingerprint == preview.fingerprint
        }) {
            self.report_preview = None;
            bail!("Saved report changed");
        }
        let api = self.api()?;
        let receipt = self
            .device
            .request(api, |token| reports::send(api, token, preview))?;
        let confirmed = reports::Ack {
            receipt,
            scope: preview.scope.clone(),
            source: preview.source.clone(),
            reference: preview.reference.clone(),
            fingerprint: preview.fingerprint.clone(),
        };
        self.report_preview = None;
        self.report_receipt = Some(confirmed.clone());
        self.unsaved_ack = Some(confirmed);
        // Keep the accepted receipt in memory if settings cannot be written yet.
        // Cleanup is safe to retry and only happens after the receipt is stored.
        let _ = self.sweep_reports();
        Ok(())
    }

    fn remember_receipt(&mut self) -> Result<()> {
        if let Some(ack) = &self.unsaved_ack {
            let mut config = self.config.clone();
            config.report_acks.push(ack.clone());
            self.save(config)?;
            self.unsaved_ack = None;
        }
        Ok(())
    }

    pub(super) fn sweep_reports(&mut self) -> Result<()> {
        self.remember_receipt()?;
        if self.config.report_acks.is_empty() || self.diagnostics().is_err() {
            return Ok(());
        }
        let profile = &self.release()?.profile;
        if game::running(profile)? {
            return Ok(());
        }
        let collection = self.report_collection()?;
        if self
            .config
            .report_acks
            .iter()
            .any(|ack| ack.scope == collection.scope())
        {
            let settled = collection.clear(&self.config.report_acks, || game::closed(profile));
            if !settled.is_empty() {
                let mut config = self.config.clone();
                config
                    .report_acks
                    .retain(|ack| ack.scope != collection.scope() || !settled.contains(&ack.key()));
                self.save(config)?;
            }
        }
        Ok(())
    }
}
