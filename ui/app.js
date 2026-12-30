(() => {
  "use strict";

  const translations = {
    de: {
      addons: "Zusatzaddons",
      rescan: "Erneut prüfen",
      showAddons: "Ansehen",
      requires: "Erforderlich",
      optional: "Optional",
      requiredProblem: "Pflichtaddons prüfen",
      optionalProblem: "Optionale Addons prüfen",
      addonsHelp:
        "Die App prüft die Dateien im Addon-Ordner. Ob ein Addon aktiviert ist, siehst du im Spiel.",
      addonFoot:
        "Wähle in CurseForge die passende Spielinstallation. PackPilot prüft beim Zurückwechseln erneut.",
      installCF: "In CurseForge installieren",
      website: "Webseite",
      scanMissing: "Fehlt",
      scanIncompatible: "Falsche Spielversion",
      scanUnreadable: "Nicht prüfbar",
      scanInstalled: "Installiert",
      addonEmpty: "Für diese Version sind keine Zusatzaddons hinterlegt.",
      addonOpen: "CurseForge wird geöffnet …",
      addonScan: "Addons geprüft",
      alternative: "Alternative",
      notInstalled: "Nicht installiert",
      skip: "Zum Inhalt springen",
      overview: "Übersicht",
      changelog: "Changelog",
      modules: "Module",
      settings: "Einstellungen",
      sourceLabel: "Quelle",
      sourceNone: "Nicht verbunden",
      notChecked: "Noch nicht geprüft",
      refresh: "Aktualisieren",
      firstRunDetail: "Wähle deinen Spielordner, um zu beginnen.",
      chooseFolder: "Ordner wählen",
      checkNow: "Jetzt prüfen",
      updates: "Aktualisierungen",
      appVersion: "Updater-Version",
      appUpdateAvailable: "Neue Updater-Version",
      appUpdateSummary: "Die App startet nach dem Update automatisch neu.",
      appInstall: "Jetzt aktualisieren",
      appLater: "Später",
      appAuto: "App-Updates automatisch installieren",
      appAutoHelp:
        "Die App prüft alle 15 Minuten auf Updates. Ist diese Option aktiv, installiert sie neue Versionen und startet selbstständig neu.",
      appCheck: "Nach Updates suchen",
      appChecking: "Prüfe den Updater …",
      appChecked: "Updater geprüft",
      appCurrent: "Der Updater ist aktuell.",
      appNoNotes: "Keine Release Notes verfügbar.",
      appRestart: "Der Updater startet automatisch neu.",
      appProblem: "App-Update fehlgeschlagen",
      secretStore: "Entsperre deinen Schlüsselbund und prüfe, ob Secret Service verfügbar ist. Der Einladungslink wurde noch nicht eingelöst.",
      appMoveMac: "macOS hat PackPilot schreibgeschützt gestartet. Beende die App, verschiebe sie im Finder aus „Downloads“ in deinen Programme-Ordner und öffne sie dort erneut.",
      appFolderMac: "PackPilot braucht einen beschreibbaren Ordner. Beende die App und verschiebe sie im Finder in deinen eigenen Programme-Ordner.",
      appRetry: "Der letzte Versuch wurde unterbrochen. Prüfe den Installationsordner und klicke dann auf „Jetzt aktualisieren“.",
      installed: "Installiert",
      available: "Verfügbar",
      noRelease: "Paket nicht verfügbar",
      install: "Update installieren",
      rollback: "Backup wiederherstellen",
      repair: "Installation reparieren",
      latestChanges: "Letzte Änderungen",
      allChanges: "Alle anzeigen",
      noChangelog: "Noch keine Änderungen verfügbar.",
      moduleDetails: "Module",
      installation: "Installation",
      gameFolder: "Spielordner",
      notSet: "Nicht festgelegt",
      chooseFolderHint: "Ordner auswählen, um den Pfad zu setzen.",
      choose: "Auswählen",
      automaticUpdates: "Automatische Updates",
      automaticHelp:
        "Alle 15 Minuten prüfen und verfügbare Updates installieren, solange PackPilot geöffnet ist.",
      activation: "Aktivierung",
      navigation: "Hauptnavigation",
      close: "Schließen",
      inviteActivation: "Einladung aktivieren",
      activating: "Einladung wird aktiviert …",
      retry: "Erneut versuchen",
      connectionProblem: "Die Verbindung konnte noch nicht überprüft werden.",
      connectionProblemShort: "Verbindung prüfen",
      connectionFailed: "Die Verbindung konnte nicht hergestellt werden.",
      missingProfile: "Der Server hat kein Paketprofil bereitgestellt.",
      inviteHelp:
        "Füge deinen vollständigen persönlichen Einladungslink ein. Er gilt für ein Gerät.",
      inviteLink: "Einladungslink",
      activate: "Aktivieren",
      connection: "Verbindung",
      disconnect: "Verbindung trennen",
      disconnectHelp:
        "Entfernt den Zugang auf diesem Gerät. Die installierten Addons bleiben erhalten.",
      language: "Sprache",
      interfaceLanguage: "Oberflächensprache",
      safetyCheck: "Bestätigung",
      rollbackConfirmTitle: "Auf Backup zurücksetzen?",
      rollbackConfirmCopy:
        "Die App sichert den aktuellen Stand und schaltet automatische Updates aus.",
      recoverConfirmTitle: "Installation reparieren?",
      recoverConfirmCopy:
        "Die App setzt die unterbrochene Installation zurück.",
      cancel: "Abbrechen",
      confirmRollback: "Backup wiederherstellen",
      confirmRecover: "Installation reparieren",
      checking: "Prüfe auf Updates …",
      installing: "Installiere Update …",
      restoring: "Stelle Backup wieder her …",
      recovering: "Repariere Installation …",
      connectedOnline: "Online-Kanal",
      updateAvailable: "Update verfügbar",
      upToDate: "Paket ist aktuell",
      folderSelected: "Erkannt",
      disconnected: "Verbindung getrennt",
      autoOn: "An",
      autoOff: "Aus",
      noRuntime: "Tauri-Runtime nicht verfügbar.",
      moduleNotDetected: "Im Paket",
      moduleInstalled: "Installiert",
      checkedAt: "Geprüft",
      bytes: "MB",
      reloadGame: "Nach dem Update im Spiel /reload eingeben.",
      published: "Veröffentlicht",
      gameRunning: "Schließe das Spiel vor der Installation.",
      unknownError: "Unbekannter Fehler",
      signed: "Signatur geprüft",
      running: "Läuft",
      closed: "Geschlossen",
      installNew: "Paket installieren",
      noBackup: "Noch kein Backup",
      unauthorized: "Einladung oder Gerätezugang ungültig.",
      missing: "Kein Paket auf dem Server gefunden.",
      invalidInvite: "Bitte den vollständigen Einladungslink einfügen.",
      signature: "Die Signatur ist ungültig.",
      older: "Dieses Paket ist älter als die letzte geprüfte Version.",
      wrongFolder: "Wähle den Spielordner aus.",
      installedOK: "Paket wurde installiert.",
      restored: "Vorheriger Stand wiederhergestellt.",
      disconnectConfirmTitle: "Gerätezugang trennen?",
      disconnectConfirmCopy:
        "Zum erneuten Verbinden brauchst du eine neue Einladung.",
      diagnosticsTitle: "Fehlerberichte",
      diagnosticsMissing: "Das Addon für Fehlerberichte fehlt.",
      diagnosticsOptional:
        "Die Installation ist optional. Du entscheidest bei jedem Fehler, ob du ihn hochlädst.",
      diagnosticsFolder:
        "Wähle den Spielordner aus, um das optionale Fehler-Addon zu installieren.",
      diagnosticsInstall: "Fehler-Addon installieren",
      diagnosticsUpdate: "Fehler-Addon aktualisieren",
      diagnosticsRepair: "Fehler-Addon reparieren",
      diagnosticsPending: "Die Installation des Fehler-Addons wurde unterbrochen.",
      diagnosticsUnreadable: "Das Fehler-Addon konnte nicht geprüft werden.",
      diagnosticsReload: "Gib nach der Installation im Spiel /reload ein.",
      diagnosticsCurrent: "Fehler-Addon aktuell",
      diagnosticsHelp:
        "Aktiviere das Addon im Spiel und gib /reload ein. Mit einem weiteren /reload speicherst du neue Fehlerberichte.",
      reportEmpty: "Keine lokalen Fehlerberichte gefunden.",
      reportIncomplete: "Einige lokale Fehlerberichte konnten nicht gelesen werden.",
      reportPreview: "Bericht prüfen",
      reportConsent:
        "Prüfe den Bericht einschließlich Charaktername, Realm und Addon-Liste. Erst mit „Hochladen“ wird dieser eine Bericht an den Paketanbieter gesendet. Er wird dort nach 30 Tagen gelöscht.",
      reportSend: "Hochladen",
      reportSending: "Bericht wird hochgeladen …",
      reportSent: "Bericht hochgeladen",
      reportCleanupRunning:
        "Bestätigte Berichte werden nach Spielende automatisch aus der lokalen Datei entfernt.",
      reportCleanupPending: "Die lokale Bereinigung bestätigter Berichte steht noch aus.",
      reportSendFailed: "Der Upload konnte nicht bestätigt werden. Der Bericht bleibt lokal gespeichert.",
      reportChanged: "Dieser Bericht hat sich geändert. Öffne die Vorschau erneut.",
      reportActionFailed: "Die Aktion für Fehlerberichte ist fehlgeschlagen.",
      reportMessage: "Fehlermeldung",
      reportStack: "Aufrufliste",
      reportContext: "Spielumgebung",
      reportAddons: "Geladene Addons",
      reportId: "Berichts-ID",
      reportKind: "Typ",
      reportAddon: "Addon",
      reportFirst: "Erstmals aufgetreten",
      reportLast: "Zuletzt aufgetreten",
      reportCount: "Häufigkeit",
      reportCharacter: "Charakter",
      reportRealm: "Realm",
      reportClass: "Klasse",
      reportLevel: "Stufe",
      reportLocale: "Spielsprache",
      reportBuild: "Spiel-Build",
      reportResolution: "Auflösung",
      reportScale: "UI-Skalierung",
      reportVersion: "Paketversion",
    },
    en: {
      addons: "Addons",
      rescan: "Scan again",
      showAddons: "Review",
      requires: "Required",
      optional: "Optional",
      requiredProblem: "Check required addons",
      optionalProblem: "Check optional addons",
      addonsHelp:
        "The app checks files in your addons folder. Check in the game to see whether an addon is enabled.",
      addonFoot:
        "Select the matching game installation in CurseForge. PackPilot scans again when you return.",
      installCF: "Install in CurseForge",
      website: "Website",
      scanMissing: "Missing",
      scanIncompatible: "Wrong game version",
      scanUnreadable: "Cannot verify",
      scanInstalled: "Installed",
      addonEmpty: "This release lists no other addons.",
      addonOpen: "Opening CurseForge…",
      addonScan: "Addons checked",
      alternative: "Alternative",
      notInstalled: "Not installed",
      skip: "Skip to content",
      overview: "Overview",
      changelog: "Changelog",
      modules: "Modules",
      settings: "Settings",
      sourceLabel: "Source",
      sourceNone: "Not connected",
      notChecked: "Not checked yet",
      refresh: "Refresh",
      firstRunDetail: "Choose your game folder to get started.",
      chooseFolder: "Choose folder",
      checkNow: "Check now",
      updates: "Updates",
      appVersion: "Updater version",
      appUpdateAvailable: "New updater version",
      appUpdateSummary: "The app will restart automatically after updating.",
      appInstall: "Update now",
      appLater: "Later",
      appAuto: "Install app updates automatically",
      appAutoHelp:
        "The app checks every 15 minutes. Enable this option to install updates and restart automatically.",
      appCheck: "Check for app updates",
      appChecking: "Checking the updater …",
      appChecked: "Updater checked",
      appCurrent: "The updater is up to date.",
      appNoNotes: "No release notes available.",
      appRestart: "The updater will restart automatically.",
      appProblem: "App update failed",
      secretStore: "Unlock your keyring and check that Secret Service is available. The invitation has not been redeemed.",
      appMoveMac: "macOS opened PackPilot as read-only. Quit the app, move it from Downloads to your Applications folder in Finder and reopen it there.",
      appFolderMac: "PackPilot needs a writable folder. Quit the app and move it to your own Applications folder in Finder.",
      appRetry: "The last attempt was interrupted. Check the installation folder, then click Update now.",
      installed: "Installed",
      available: "Available",
      noRelease: "Package unavailable",
      install: "Install update",
      rollback: "Restore backup",
      repair: "Repair installation",
      latestChanges: "Latest changes",
      allChanges: "View all",
      noChangelog: "No release notes yet.",
      moduleDetails: "Modules",
      installation: "Installation",
      gameFolder: "Game folder",
      notSet: "Not set",
      chooseFolderHint: "Choose a folder to set the path.",
      choose: "Choose",
      automaticUpdates: "Automatic updates",
      automaticHelp:
        "Check every 15 minutes and install available updates while PackPilot is open.",
      activation: "Activation",
      navigation: "Primary navigation",
      close: "Close",
      inviteActivation: "Activate your invitation",
      activating: "Activating invitation …",
      retry: "Try again",
      connectionProblem: "The connection could not be verified yet.",
      connectionProblemShort: "Check connection",
      connectionFailed: "Could not connect.",
      missingProfile: "The server did not provide a package profile.",
      inviteHelp:
        "Paste your full personal invitation link. It works on one device.",
      inviteLink: "Invitation link",
      activate: "Activate",
      connection: "Connection",
      disconnect: "Disconnect",
      disconnectHelp:
        "Removes access on this device. Your installed addons will stay in place.",
      language: "Language",
      interfaceLanguage: "Interface language",
      safetyCheck: "Confirmation",
      rollbackConfirmTitle: "Restore backup?",
      rollbackConfirmCopy:
        "The app saves the current version and turns off automatic updates.",
      recoverConfirmTitle: "Repair installation?",
      recoverConfirmCopy: "The app will revert the interrupted installation.",
      cancel: "Cancel",
      confirmRollback: "Restore backup",
      confirmRecover: "Repair installation",
      checking: "Checking for updates …",
      installing: "Installing update …",
      restoring: "Restoring backup …",
      recovering: "Repairing installation …",
      connectedOnline: "Online channel",
      updateAvailable: "Update available",
      upToDate: "Package is up to date",
      folderSelected: "Detected",
      disconnected: "Disconnected",
      autoOn: "On",
      autoOff: "Off",
      noRuntime: "Tauri runtime is not available.",
      moduleNotDetected: "Included",
      moduleInstalled: "Installed",
      checkedAt: "Checked",
      bytes: "MB",
      reloadGame: "Type /reload in game after updating.",
      published: "Published",
      gameRunning: "Close the game before installing.",
      unknownError: "Unknown error",
      signed: "Signature verified",
      running: "Running",
      closed: "Closed",
      installNew: "Install package",
      noBackup: "No backup yet",
      unauthorized: "Invitation or device access is invalid.",
      missing: "No package found on the server.",
      invalidInvite: "Paste the full invitation link.",
      signature: "Invalid signature.",
      older: "This release is older than the last verified version.",
      wrongFolder: "Select the game directory.",
      installedOK: "Package installed.",
      restored: "Previous state restored.",
      disconnectConfirmTitle: "Disconnect this device?",
      disconnectConfirmCopy: "You will need another invitation to reconnect.",
      diagnosticsTitle: "Error reports",
      diagnosticsMissing: "The error reporting addon is missing.",
      diagnosticsOptional:
        "Installation is optional. You choose which errors to upload.",
      diagnosticsFolder: "Choose the game folder to install the optional error reporting addon.",
      diagnosticsInstall: "Install error reporting addon",
      diagnosticsUpdate: "Update error reporting addon",
      diagnosticsRepair: "Repair error reporting addon",
      diagnosticsPending: "The error reporting addon installation was interrupted.",
      diagnosticsUnreadable: "The error reporting addon could not be verified.",
      diagnosticsReload: "Run /reload in the game after installation.",
      diagnosticsCurrent: "Error reporting addon up to date",
      diagnosticsHelp:
        "Enable the addon in the game and run /reload. Run /reload again to save new reports.",
      reportEmpty: "No local error reports found.",
      reportIncomplete: "Some local error reports could not be read.",
      reportPreview: "Review report",
      reportConsent:
        "Review the report, including your character name, realm, and addon list. Clicking Upload sends this one report to the package provider. The provider deletes it after 30 days.",
      reportSend: "Upload",
      reportSending: "Uploading report…",
      reportSent: "Report uploaded",
      reportCleanupRunning: "Confirmed reports will be cleared automatically after you exit the game.",
      reportCleanupPending: "Local cleanup of confirmed reports is pending.",
      reportSendFailed: "The upload could not be confirmed. The report remains stored locally.",
      reportChanged: "This report changed. Open the preview again.",
      reportActionFailed: "The error reporting action failed.",
      reportMessage: "Error message",
      reportStack: "Stack trace",
      reportContext: "Game environment",
      reportAddons: "Loaded addons",
      reportId: "Report ID",
      reportKind: "Type",
      reportAddon: "Addon",
      reportFirst: "First seen",
      reportLast: "Last seen",
      reportCount: "Occurrences",
      reportCharacter: "Character",
      reportRealm: "Realm",
      reportClass: "Class",
      reportLevel: "Level",
      reportLocale: "Game language",
      reportBuild: "Game build",
      reportResolution: "Resolution",
      reportScale: "UI scale",
      reportVersion: "Package version",
    },
  };
  let language = "de";
  let state = {
    path: "",
    installed: null,
    backup: null,
    modules: [],
    running: false,
    auto: false,
    source: "none",
    profile: null,
    addons: [],
    latest: null,
    checked: null,
    problem: null,
    pending: false,
    app_version: "",
    app_auto: false,
    app_update: null,
    app_problem: null,
    app_checked: null,
    diagnostics: null,
  };
  let lastFocus = null;
  let appUpdateSnoozed = null;
  let appReadySent = false;

  const $ = (id) => document.getElementById(id);
  const t = (key) =>
    (translations[language] && translations[language][key]) ||
    translations.de[key] ||
    key;
  const safe = (value) =>
    typeof value === "string" ? value : value == null ? "" : String(value);
  const invoke = async (action, value = "") => {
    const tauri = window.__TAURI__;
    if (!tauri || !tauri.core || typeof tauri.core.invoke !== "function")
      throw new Error(t("noRuntime"));
    return tauri.core.invoke("run", { action, value });
  };
  const showToast = (message, isError = false) => {
    const node = $("toast");
    node.textContent = safe(message);
    node.hidden = false;
    node.classList.toggle("is-error", isError);
    window.clearTimeout(showToast.timer);
    showToast.timer = window.setTimeout(() => {
      node.hidden = true;
    }, 4600);
  };
  const formatBytes = (bytes) => {
    const n = Number(bytes);
    return Number.isFinite(n) && n > 0
      ? `${(n / 1000000).toLocaleString(language, { maximumFractionDigits: 1 })} ${t("bytes")}`
      : "";
  };
  const formatTime = (seconds) => {
    const n = Number(seconds);
    if (!Number.isFinite(n) || n > 8640000000000) return "";
    return new Intl.DateTimeFormat(language === "de" ? "de-DE" : "en-US", {
      dateStyle: "medium",
      timeStyle: "short",
    }).format(new Date(n * 1000));
  };
  const normalizeState = (next) => {
    if (!next || typeof next !== "object") return state;
    state = {
      ...state,
      ...next,
      modules: Array.isArray(next.modules) ? next.modules : state.modules,
      latest: next.latest === undefined ? state.latest : next.latest,
      pending: Boolean(next.pending),
    };
    return state;
  };
  const setText = (id, value) => {
    const node = $(id);
    if (node) node.textContent = safe(value);
  };

  function renderAppNotes(targetId, notes) {
    const target = $(targetId);
    if (!target) return;
    target.replaceChildren();
    const entries = Array.isArray(notes)
      ? notes.filter((note) => safe(note))
      : [];
    if (!entries.length) {
      const empty = document.createElement("li");
      empty.className = "app-update-empty";
      empty.textContent = t("appNoNotes");
      target.append(empty);
      return;
    }
    entries.forEach((note) => {
      const item = document.createElement("li");
      item.textContent = safe(note);
      target.append(item);
    });
  }

  function acknowledgeReady() {
    if (appReadySent) return;
    appReadySent = true;
    // The backend uses this one-way acknowledgement to finish a guarded rollback.
    Promise.resolve(invoke("appReady")).catch(() => {});
  }

  function applyLanguage() {
    document.documentElement.lang = language;
    document.querySelectorAll("[data-i18n]").forEach((node) => {
      const key = node.dataset.i18n;
      node.textContent = t(key);
    });
    document.querySelectorAll("[data-i18n-aria]").forEach((node) => {
      node.setAttribute("aria-label", t(node.dataset.i18nAria));
    });
    document
      .querySelectorAll("[data-language]")
      .forEach((node) =>
        node.classList.toggle("is-active", node.dataset.language === language),
      );
    updateView();
    navigate(document.documentElement.dataset.view);
  }

  const localized = (copy) => safe(copy?.[language] || copy?.en || copy?.de);

  function renderModuleGrid() {
    const grid = $("modulesGrid");
    grid.replaceChildren();
    const found = new Set(state.installed ? state.modules : []);
    for (const { folder, description } of state.profile?.modules || []) {
      const card = document.createElement("article");
      const installed = found.has(folder);
      card.className = "module-card panel" + (installed ? " is-installed" : "");
      const title = document.createElement("h2");
      title.textContent = folder;
      card.append(title);
      const details = localized(description);
      if (details) {
        const copy = document.createElement("p");
        copy.textContent = details;
        card.append(copy);
      }
      const status = document.createElement("span");
      status.className = "module-status";
      status.textContent = t(
        installed ? "moduleInstalled" : "moduleNotDetected",
      );
      card.append(status);
      grid.append(card);
    }
  }
  function renderNotes(targetId, compact = false) {
    const target = $(targetId);
    if (!target) return;
    target.replaceChildren();
    if (!state.profile) return;
    const notes =
      state.latest && Array.isArray(state.latest.notes)
        ? state.latest.notes
        : [];
    if (!notes.length) {
      const empty = document.createElement("div");
      empty.className = "empty-state" + (compact ? " compact" : "");
      const icon = document.createElement("img");
      icon.className = "empty-icon";
      icon.src = "./icons/file-text.svg";
      icon.alt = "";
      const copy = document.createElement("span");
      copy.textContent = t("noChangelog");
      empty.append(icon, copy);
      target.append(empty);
      return;
    }
    (compact ? notes.slice(0, 3) : notes).forEach((note) => {
      const item = document.createElement("div");
      item.className = "note-item";
      const marker = document.createElement("span");
      marker.className = "note-marker";
      marker.setAttribute("aria-hidden", "true");
      const body = document.createElement("div");
      const text = document.createElement("p");
      text.textContent = compact
        ? safe(note).replace(/^.*?\w+\(([^)]+)\):\s*/, "$1 · ")
        : safe(note);
      text.title = safe(note);
      body.append(text);
      item.append(marker, body);
      target.append(item);
    });
  }
  let lastAddonView;
  function showAddons() {
    const addons = state.profile && state.path ? state.addons : [];
    const key = JSON.stringify([
      language,
      Boolean(state.profile),
      state.path,
      addons,
    ]);
    if (key === lastAddonView) return;
    lastAddonView = key;
    const issues = addons.filter(
      (a) => a.status !== "installed" && !a.alternative,
    );
    const required = issues.filter((a) => a.required);
    const relevant = required.length ? required : issues;
    const name = (addon) => addon.name || addon.folder;
    $("addonBadge").hidden = $("addonNotice").hidden = !issues.length;
    setText("addonBadge", issues.length || "");
    $("addonNotice").classList.toggle("required", !!required.length);
    const names = relevant.map(name).join(", ");
    setText(
      "addonMessage",
      issues.length
        ? `${t(required.length ? "requiredProblem" : "optionalProblem")} · ${names}`
        : "",
    );
    $("addonNotice").title = names;
    setText(
      "addonIntro",
      !state.path
        ? t("firstRunDetail")
        : addons.length
          ? t("addonsHelp")
          : t("addonEmpty"),
    );
    const list = $("addonList");
    list.hidden = !addons.length;
    list.replaceChildren();
    function node(tag, cls, text) {
      const el = document.createElement(tag);
      el.className = cls;
      el.textContent = text;
      return el;
    }
    const priority = (a) =>
      a.alternative && a.status !== "installed"
        ? 4
        : (a.status === "installed" ? 2 : 0) + (a.required ? 0 : 1);
    for (const a of [...addons].sort((a, b) => priority(a) - priority(b))) {
      const row = node("article", "addon-row", "");
      const info = node("div", "addon-info", "");
      const heading = node("h2", "", name(a));
      const tag = node(
        "span",
        a.required ? "required" : "",
        t(a.required ? "requires" : a.alternative ? "alternative" : "optional"),
      );
      heading.append(tag);
      info.append(heading);
      const details = localized(a.description);
      if (details) info.append(node("p", "", details));
      const status = t(
        {
          installed: "scanInstalled",
          missing: a.alternative ? "notInstalled" : "scanMissing",
          incompatible: "scanIncompatible",
          unreadable: "scanUnreadable",
        }[a.status],
      );
      info.append(
        node(
          "strong",
          a.status === "installed" ? "found" : a.alternative ? "" : "absent",
          status + (a.version ? " · " + a.version : ""),
        ),
      );
      row.append(info);
      const actions = node("div", "addon-actions", "");
      function link(label, action, style) {
        const button = node("button", style, t(label));
        button.type = "button";
        button.setAttribute("aria-label", t(label) + " · " + name(a));
        button.onclick = () => perform(action, a.folder);
        actions.append(button);
      }
      if (a.status !== "installed")
        link(
          "installCF",
          "curseforge",
          a.alternative ? "button button-secondary" : "button button-primary",
        );
      link("website", "addonWeb", "text-button");
      row.append(actions);
      list.append(row);
    }
  }
  function renderAppUpdate() {
    const update =
      state.app_update && typeof state.app_update === "object"
        ? state.app_update
        : null;
    const version = safe(update?.version);
    const visible = Boolean(update && version && appUpdateSnoozed !== version);
    $("appUpdateBanner").hidden = !visible;
    if (visible) {
      setText("appUpdateVersion", version);
      setText("appUpdateSummary", t("appUpdateSummary"));
      renderAppNotes("appUpdateNotes", update.notes);
    }
    setText(
      "appVersionFoot",
      state.app_version ? `PackPilot · ${state.app_version}` : "PackPilot",
    );
    setText(
      "appUpdateSettingsStatus",
      version ? `${state.app_version} → ${version}` : state.app_version || "—",
    );
    $("appInstallSettingsButton").hidden = !update;
    const settingsNotes = $("appSettingsNotes");
    if (settingsNotes) {
      settingsNotes.hidden = !update;
      renderAppNotes("appSettingsNotes", update?.notes);
    }
    const help = !state.app_checked
      ? t("notChecked")
      : update
        ? t("appUpdateAvailable")
        : t("appCurrent");
    setText("appUpdateConnectionHelp", help);
    setText(
      "appUpdateStatus",
      state.app_problem
        ? t("appProblem")
        : state.app_checked
          ? `${t("appChecked")} · ${formatTime(state.app_checked)}`
          : t("notChecked"),
    );
    const status = $("appUpdateStatus");
    if (status) status.classList.toggle("is-error", Boolean(state.app_problem));
    const detail = state.app_problem
      ? errorText(state.app_problem, "appProblem")
      : "";
    const problem = $("appProblem");
    const showDetail = detail && detail !== t("appProblem");
    setText("appProblem", showDetail ? detail : "");
    if (problem) problem.hidden = !showDetail;
    $("appUpdateInstall").disabled = !update;
    $("appInstallSettingsButton").disabled = !update;
    $("appAutoToggle").checked = Boolean(state.app_auto);
    setText("appAutoLabel", t(state.app_auto ? "autoOn" : "autoOff"));
  }
  const publicIcon = "./icon.png";

  // Both installed versions come from their own TOCs. The signed release
  // supplies a single target version for the package and its optional addon.
  function versionMode(installed, available) {
    if (!available) return "retry";
    if (!installed) return "first";
    return installed === available ? "current" : "update";
  }

  let lastReports;
  function renderDiagnostics(available) {
    const info = state.profile && state.diagnostics;
    $("diagnosticsPanel").hidden = !info;
    const modal = $("reportModal");
    if (!info?.preview && modal.open && !busy) modal.close();
    if (!info) return;
    const install = $("diagnosticsInstall");
    const installed = info.status === "installed";
    const verified = Boolean(available && info.version === available);
    const mode = verified ? versionMode(info.installed, available) : "retry";
    const current = installed && mode === "current";
    const update = installed && mode === "update";
    const needsInstall =
      update || (verified && ["missing", "pending"].includes(info.status));
    $("diagnosticsPanel").classList.toggle("is-warning", info.status === "missing");
    install.hidden = !installed && !needsInstall;
    install.disabled = !needsInstall;
    install.textContent = t(
      current
        ? "diagnosticsCurrent"
        : installed
          ? "diagnosticsUpdate"
          : info.status === "pending"
            ? "diagnosticsRepair"
            : "diagnosticsInstall",
    );
    setText(
      "diagnosticsStatus",
      installed
        ? current || update
          ? `${t("installed")} · ${info.installed}  |  ${t("available")} · ${available}`
          : t("diagnosticsUnreadable")
        : t({
            folder: "diagnosticsFolder",
            missing: "diagnosticsMissing",
            pending: "diagnosticsPending",
            unreadable: "diagnosticsUnreadable",
          }[info.status]),
    );
    setText("diagnosticsHelp", [
      info.status === "missing" && t("diagnosticsOptional"),
      state.running && needsInstall && t("diagnosticsReload"),
      installed && t("diagnosticsHelp"),
    ].filter(Boolean).join(" "));
    const reports = info.reports || [];
    $("reportReceipt").hidden = !info.receipt;
    setText("reportReceipt", info.receipt ? `${t("reportSent")} · ${info.receipt}` : "");
    $("reportCleanup").hidden = !info.queued;
    setText("reportCleanup", t(state.running ? "reportCleanupRunning" : "reportCleanupPending"));
    $("reportScanProblem").hidden = !installed || (reports.length && !info.incomplete);
    setText("reportScanProblem", t(info.incomplete ? "reportIncomplete" : "reportEmpty"));
    const list = $("reportList");
    list.hidden = !installed || !reports.length;
    const key = JSON.stringify([language, reports]);
    if (key === lastReports) return;
    lastReports = key;
    list.replaceChildren();
    for (const report of reports) {
      const item = document.createElement("li");
      const body = document.createElement("div");
      const message = document.createElement("strong");
      message.textContent = report.message;
      const meta = document.createElement("p");
      meta.textContent = [
        [report.character, report.realm].filter(Boolean).join(" · "),
        formatTime(report.last),
        `×${report.count}`,
      ].filter(Boolean).join(" · ");
      body.append(message, meta);
      const review = document.createElement("button");
      review.className = "button button-secondary";
      review.type = "button";
      review.textContent = t("reportPreview");
      review.onclick = () => perform("diagnosticsPreview", report.reference);
      item.append(body, review);
      list.append(item);
    }
  }

  function openReport(preview) {
    if (!preview?.report) return;
    const modal = $("reportModal");
    const report = preview.report;
    const context = report.context;
    function facts(id, fields) {
      const list = $(id);
      list.replaceChildren();
      for (const [label, value] of Object.entries(fields)) {
        const name = document.createElement("dt");
        const item = document.createElement("dd");
        name.textContent = t(label);
        item.textContent = safe(value) || "—";
        list.append(name, item);
      }
    }

    setText("reportMessageValue", report.message);
    setText("reportStackValue", report.stack || "—");
    facts("reportFacts", {
      reportId: report.id,
      reportKind: report.kind,
      reportAddon: report.addon,
      reportFirst: formatTime(report.first),
      reportLast: formatTime(report.last),
      reportCount: report.count,
    });
    facts("reportContextFacts", {
      reportCharacter: context.character,
      reportRealm: context.realm,
      reportClass: context.class,
      reportLevel: context.level,
      reportLocale: context.locale,
      reportBuild: context.build,
      reportResolution: context.resolution,
      reportScale: context.scale,
      reportVersion: context.version,
    });
    const addons = context.addons || [];
    $("reportAddonList").replaceChildren(
      ...addons.map(({ name, version }) => {
        const item = document.createElement("li");
        item.textContent = [name, version].filter(Boolean).join(" · ");
        return item;
      }),
    );
    $("reportAddons").open = false;
    setText("reportAddonsTitle", `${t("reportAddons")} (${addons.length})`);
    $("reportSendProblem").hidden = true;
    $("reportPreview").scrollTop = 0;
    modal.showModal();
    $("reportCancel").focus();
  }

  function updateView() {
    const { profile, source } = state;
    const active = Boolean(profile);
    const online = source === "online";
    const view = document.documentElement.dataset.view;
    const landingView = active ? "overview" : "activation";
    if (view !== "settings" && (view === "activation" ? active : !active))
      navigate(landingView);

    document.querySelectorAll("[data-profile-only]").forEach((el) => {
      el.hidden = !active;
    });
    document.querySelector('[data-view-target="activation"]').hidden = active;
    $("connectionCard").hidden = !online;
    $("connectionCard").classList.toggle("is-online", active);
    $("topbarActions").hidden = !online;
    $("disconnectCard").hidden = !online;
    $("inviteEntry").hidden = online;
    $("connectionRetry").hidden = !online;
    $("inviteTitle").textContent = t(
      online ? "connection" : "inviteActivation",
    );
    setText(
      "connectionProblem",
      online && !active
        ? state.problem
          ? errorText(state.problem, "connectionFailed")
          : t("connectionProblem")
        : "",
    );

    const logo = /^data:image\/png;base64,[A-Za-z0-9+/]+=*$/.test(profile?.logo)
      ? profile.logo
      : publicIcon;
    for (const id of ["brandLogo", "profileLogo"]) {
      if ($(id).getAttribute("src") !== logo) $(id).src = logo;
    }
    const brandName = profile?.name || "PackPilot";
    setText("brandName", brandName);
    $("brandName").title = active ? brandName : "";
    $("brandProduct").hidden = !active;

    const { installed, latest, path, running, pending, backup, auto } = active
      ? state
      : {};
    const available = latest?.version;
    const mode = pending
      ? "recover"
      : !path
        ? "choose"
        : versionMode(installed, available);
    const [title, action, icon, label] = {
      recover: ["repair", "recover", "rotate-ccw", "repair"],
      choose: ["chooseFolder", "choose", "folder-open", "chooseFolder"],
      retry: ["noRelease", "check", "refresh-cw", "checkNow"],
      update: ["updateAvailable", "install", "download", "install"],
      first: ["installNew", "install", "download", "installNew"],
      current: ["upToDate", "check", "refresh-cw", "checkNow"],
    }[mode];
    const canReload = active && state.can_reload;
    const dateText = (date) => {
      if (!date) return "";
      const time = formatTime(date.committed ?? date.published);
      return time
        ? (date.committed ? "Commit" : t("published")) + " · " + time
        : "";
    };
    const detail = pending
      ? t("recoverConfirmCopy")
      : !path
        ? t("firstRunDetail")
        : running && canReload && ["install", "check"].includes(action)
          ? t("reloadGame")
          : running && action === "install"
            ? t("gameRunning")
            : latest
              ? [formatBytes(latest.bytes), t("signed")]
                  .filter(Boolean)
                  .join("  ·  ")
              : t("noChangelog");

    for (const [id, value] of Object.entries({
      overviewTitle: active ? t(title) : "",
      heroStateDetail: active ? detail : "",
      heroGame: profile?.game,
      runningGame: profile?.game,
      installedVersion: active ? installed || "—" : "",
      availableVersion: active ? available || "—" : "",
      availableDate: active ? dateText(latest) : "",
      installedDate:
        active && installed
          ? dateText(installed === available ? latest : state.installed_date)
          : "",
      sourceValue: t(
        active
          ? "connectedOnline"
          : online
            ? "connectionProblemShort"
            : "sourceNone",
      ),
      pathValue: active ? path || t("chooseFolderHint") : "",
      pathStatus: active ? t(path ? "folderSelected" : "notSet") : "",
      moduleCount: active
        ? installed
          ? state.modules.length + " / " + profile.modules.length
          : "—"
        : "",
      modulesMeta: active ? profile.modules.length + " " + t("modules") : "",
      changelogMeta: active ? available || "—" : "",
      autoLabel: active ? t(auto ? "autoOn" : "autoOff") : "",
      autoState: active ? t(auto ? "autoOn" : "autoOff") : "",
      runningPill: active ? t(running ? "running" : "closed") : "",
      restoreLabel: active
        ? t(pending ? "repair" : backup ? "rollback" : "noBackup")
        : "",
    }))
      setText(id, value);
    $("pathValue").title = path || "";
    $("runningPill").classList.toggle("running", Boolean(running));
    const primary = $("primary");
    primary.dataset.action = active ? action : "";
    primary.querySelector("img").src = "./icons/" + icon + ".svg";
    primary.querySelector("span").textContent = active ? t(label) : "";
    primary.disabled =
      !active ||
      (running &&
        (action === "recover" || (action === "install" && !canReload)));
    $("restoreButton").disabled = !active || running || (!backup && !pending);
    $("restoreButton").title = backup || "";
    $("autoToggle").disabled = !active || !path || pending;
    $("autoToggle").checked = Boolean(auto);

    const sync = $("syncStatus");
    const { checked, problem } = state;
    sync.classList.toggle("is-ok", Boolean(active && checked && !problem));
    sync.classList.toggle("is-error", Boolean(online && problem));
    const msg =
      online && problem
        ? errorText(problem)
        : active && checked
          ? t("checkedAt") + " " + formatTime(checked)
          : t("notChecked");
    setText("syncLabel", msg);
    sync.title = msg;
    $("refreshButton").title = t("refresh");

    renderNotes("notesList", true);
    renderNotes("fullNotesList");
    renderModuleGrid();
    showAddons();
    renderDiagnostics(available);
    renderAppUpdate();
  }

  function errorText(error, fallback = "unknownError") {
    const text = String(error?.message || error);
    const errors = {
      "Secret Service unavailable": "secretStore",
      "Mac app translocated": "appMoveMac",
      "Mac app folder not writable": "appFolderMac",
      "Start the original PackPilot.app": "appFolderMac",
      "Previous app update did not complete": "appRetry",
      "Invalid app signature": "signature",
      "App update checksum mismatch": "signature",
      "Server HTTP 401": "unauthorized",
      "Server HTTP 404": "missing",
      "Game is running": "gameRunning",
      "Invalid invite": "invalidInvite",
      "Invalid server URL": "invalidInvite",
      "Expected an HTTPS server URL": "invalidInvite",
      "Invalid release signature": "signature",
      "Missing server profile": "missingProfile",
      "Older release rejected": "older",
      "Select game directory": "wrongFolder",
      "Game directory changed": "wrongFolder",
      "Tauri runtime": "noRuntime",
      "Tauri-Runtime": "noRuntime",
      "Saved report changed": "reportChanged",
    };
    const key = Object.keys(errors).find((k) => text.includes(k));
    return t(key ? errors[key] : fallback);
  }

  let busy = false;
  let scanning = null;
  async function perform(action, value = "") {
    if (busy) return;
    if (action === "status") {
      if (!scanning)
        scanning = invoke("status")
          .then(normalizeState)
          .then(updateView)
          .then(acknowledgeReady)
          .catch((error) => showToast(errorText(error), true))
          .finally(() => {
            scanning = null;
          });
      return scanning;
    }
    busy = true;
    if (scanning) await scanning;
    {
      $("syncStatus").classList.add("is-loading");
      setText(
        "syncLabel",
        t(
          {
            curseforge: "addonOpen",
            addonWeb: "addonOpen",
            install: "installing",
            appInstall: "installing",
            appCheck: "appChecking",
            diagnosticsInstall: "installing",
            diagnosticsSend: "reportSending",
            restore: "restoring",
            recover: "recovering",
          }[action] || "checking",
        ),
      );
      $("mainContent").setAttribute("aria-busy", "true");
      if (action === "activate") {
        $("inviteSubmit").disabled = true;
        setText("inviteSubmit", t("activating"));
      }
      if (action === "diagnosticsSend") {
        $("reportModal").setAttribute("aria-busy", "true");
        $("reportSendProblem").hidden = true;
        $("reportSend").disabled = $("reportCancel").disabled = true;
        setText("reportSend", t("reportSending"));
      }
    }
    try {
      const data = await invoke(action, value);
      normalizeState(data);
      if (action === "activate") $("inviteInput").value = "";
      if (action === "disconnect") {
        navigate("activation");
        showToast(t("disconnected"));
      }
      if (["restore", "recover", "install"].includes(action))
        showToast(t(action === "install" ? "installedOK" : "restored"));
      if (action === "appInstall") showToast(t("appRestart"));
      if (action === "diagnosticsPreview") openReport(state.diagnostics?.preview);
      if (action === "diagnosticsSend") {
        $("reportModal").close();
        showToast(t("reportSent"));
      }
      if (action === "appCheck" && state.app_problem)
        showToast(errorText(state.app_problem, "appProblem"), true);
    } catch (error) {
      try {
        normalizeState(await invoke("status"));
      } catch {}
      if (action === "diagnosticsSend" && $("reportModal").open) {
        setText("reportSendProblem", errorText(error, "reportSendFailed"));
        $("reportSendProblem").hidden = false;
      }
      showToast(
        errorText(
          error,
          action.startsWith("app")
            ? "appProblem"
            : ["activate", "check", "disconnect"].includes(action)
              ? "connectionFailed"
              : action === "diagnosticsSend"
                ? "reportSendFailed"
                : action.startsWith("diagnostics")
                  ? "reportActionFailed"
                  : "unknownError",
        ),
        true,
      );
    } finally {
      if (action === "activate") {
        if (state.source === "online") $("inviteInput").value = "";
        $("inviteSubmit").disabled = false;
        setText("inviteSubmit", t("activate"));
      }
      if (action === "diagnosticsSend") {
        $("reportModal").removeAttribute("aria-busy");
        $("reportSend").disabled = $("reportCancel").disabled = false;
        setText("reportSend", t("reportSend"));
      }
      busy = false;
      $("mainContent").removeAttribute("aria-busy");
      $("syncStatus").classList.remove("is-loading");
      updateView();
    }
  }

  function navigate(view) {
    if (view !== "settings") {
      if (!state.profile) view = "activation";
      else if (view === "activation") view = "overview";
    }
    document.querySelectorAll(".view").forEach((el) => {
      el.hidden = el.dataset.view !== view;
    });
    document.querySelectorAll(".sidebar [data-view-target]").forEach((el) => {
      el.classList.toggle("is-active", el.dataset.viewTarget === view);
      if (el.dataset.viewTarget === view)
        el.setAttribute("aria-current", "page");
      else el.removeAttribute("aria-current");
    });
    document.documentElement.dataset.view = view;
    setText("breadcrumb", t(view));
    document.querySelector(".content-wrap").scrollTop = 0;
  }
  let confirmation;
  function confirmAction(action) {
    if (busy) return;
    lastFocus = document.activeElement;
    confirmation = { action, version: state.backup };
    const key =
      action === "recover"
        ? "recoverConfirm"
        : action === "disconnect"
          ? "disconnectConfirm"
          : "rollbackConfirm";
    setText("modalTitle", t(key + "Title"));
    setText(
      "modalCopy",
      (action === "restore" ? state.backup + " · " : "") + t(key + "Copy"),
    );
    $("modalConfirm").querySelector("span").textContent = t(
      action === "recover"
        ? "confirmRecover"
        : action === "disconnect"
          ? "disconnect"
          : "confirmRollback",
    );
    $("appShell").inert = true;
    $("modalBackdrop").hidden = false;
    $("modalCancel").focus();
  }
  function closeModal() {
    $("modalBackdrop").hidden = true;
    $("appShell").inert = false;
    lastFocus?.focus();
    setText("modalCopy", "");
  }
  document
    .querySelectorAll("[data-view-target]")
    .forEach((el) =>
      el.addEventListener("click", () => navigate(el.dataset.viewTarget)),
    );
  $("primary").onclick = () => {
    const action = $("primary").dataset.action;
    if (action === "recover") confirmAction(action);
    else if (action) perform(action);
  };
  $("rescan").onclick = async () => {
    await perform("status");
    if (!state.problem) showToast(t("addonScan"));
  };
  window.addEventListener("focus", () => {
    if (!document.hidden) perform("status");
  });
  $("refreshButton").onclick = $("retryButton").onclick = () =>
    perform("check");
  $("appUpdateInstall").onclick = () => perform("appInstall");
  $("appInstallSettingsButton").onclick = () => perform("appInstall");
  $("appUpdateLater").onclick = () => {
    appUpdateSnoozed = safe(state.app_update?.version) || null;
    updateView();
  };
  $("appCheckButton").onclick = () => perform("appCheck");
  $("diagnosticsInstall").onclick = () => perform("diagnosticsInstall");
  $("reportCancel").onclick = () => {
    if (!busy) $("reportModal").close();
  };
  $("reportModal").oncancel = (event) => {
    if (busy) event.preventDefault();
  };
  $("reportModal").onclose = () => {
    for (const id of ["reportMessageValue", "reportStackValue", "reportAddonsTitle"])
      setText(id, "");
    for (const id of ["reportFacts", "reportContextFacts", "reportAddonList"])
      $(id).replaceChildren();
    if (state.diagnostics?.preview && !busy) perform("diagnosticsCancel");
  };
  $("reportSend").onclick = () => {
    const reference = state.diagnostics?.preview?.reference;
    if (reference) perform("diagnosticsSend", reference);
  };
  $("settingsChooseButton").onclick = () => perform("choose");
  $("restoreButton").onclick = () =>
    confirmAction(state.pending ? "recover" : "restore");
  $("modalCancel").onclick = $("modalClose").onclick = closeModal;
  $("modalConfirm").onclick = () => {
    const { action, version } = confirmation;
    closeModal();
    if (action !== "restore" || state.backup === version) perform(action);
  };
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !$("modalBackdrop").hidden) closeModal();
  });
  $("autoToggle").onchange = (e) => perform("auto", String(e.target.checked));
  $("appAutoToggle").onchange = (e) =>
    perform("appAuto", String(e.target.checked));
  $("inviteForm").onsubmit = (e) => {
    e.preventDefault();
    perform("activate", $("inviteInput").value.trim());
  };
  $("disconnectButton").onclick = $("activationDisconnect").onclick = () =>
    confirmAction("disconnect");
  document.querySelectorAll("[data-language]").forEach(
    (el) =>
      (el.onclick = () => {
        language = el.dataset.language;
        localStorage.setItem("language", language);
        applyLanguage();
      }),
  );
  language = localStorage.getItem("language") === "en" ? "en" : "de";
  applyLanguage();
  perform("status");
  const tauriEvent = window.__TAURI__?.event?.listen;
  if (typeof tauriEvent === "function") {
    Promise.resolve(
      tauriEvent("updates-changed", () => perform("status")),
    ).catch(() => {});
  }
  window.setInterval(() => {
    if (!document.hidden && $("modalBackdrop").hidden && !$("reportModal").open)
      perform("status");
  }, 15000);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) perform("status");
  });
})();
