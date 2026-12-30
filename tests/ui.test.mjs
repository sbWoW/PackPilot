import { test } from "node:test";
import assert from "node:assert/strict";
import { chromium, webkit } from "playwright-core";

const launchBrowser = () =>
  process.env.PACKPILOT_WEBKIT
    ? webkit.launch({ executablePath: process.env.PACKPILOT_WEBKIT })
    : chromium.launch({ channel: "chrome" });

test("activation gates the package workflow and disconnect clears its display", async () => {
  const browser = await launchBrowser();
  try {
    const page = await browser.newPage({
      viewport: { width: 980, height: 680 },
    });
    page.setDefaultTimeout(4000);
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("requestfailed", (request) => errors.push(request.url()));
    const profile = {
      name: "Example Pack",
      game: "Example Game",
      logo: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+a0uQAAAAASUVORK5CYII=",
      modules: [
        {
          folder: "ExampleCore",
          description: {
            de: "Gemeinsame Einstellungen",
            en: "Shared settings",
          },
        },
        {
          folder: "ExampleTools",
          description: { de: "Weitere Werkzeuge", en: "Additional tools" },
        },
      ],
    };
    await page.addInitScript((profile) => {
      window.fixture = {
        path: "",
        installed: null,
        source: "none",
        profile: null,
        auto: false,
        backup: null,
        latest: null,
        checked: null,
        problem: null,
        addons: [],
        modules: [],
        running: false,
        pending: false,
      };
      window.calls = [];
      window.__TAURI__ = {
        core: {
          invoke: async (command, { action, value }) => {
            if (command !== "run") throw Error("wrong command");
            const s = window.fixture;
            window.calls.push(action);
            window.lastValue = value;
            if (action === "status" && window.delayedScan)
              await new Promise((resolve) => setTimeout(resolve, 150));
            if (action === "choose") s.path = "Example Game/Addons";
            if (action === "activate") {
              if (value !== "https://updates.example/#invitation") {
                throw Error("Invalid invite");
              }
              s.source = "online";
              if (!window.serverAvailable) {
                s.problem = "Missing server profile";
                throw Error(s.problem);
              }
            }
            if (action === "check" || action === "activate") {
              s.profile = window.serverAvailable
                ? { ...profile, logo: "" }
                : profile;
              s.problem = null;
              s.latest ||= {
                version: "2.1.0",
                published: 1750000000,
                bytes: 500,
                notes: ["<b>literal</b>", "Change 2", "Change 3", "Change 4"],
              };
            }
            if (action === "disconnect") {
              s.source = "none";
              s.profile = null;
            }
            if (action === "install") {
              s.installed = s.latest.version;
              s.backup = "2.0.0";
              s.modules = profile.modules.map(({ folder }) => folder);
            }
            if (action === "restore") {
              s.installed = s.backup;
              s.auto = false;
            }
            if (action === "recover") s.pending = false;
            if (action === "auto") s.auto = value === "true";
            return s;
          },
        },
      };
    }, profile);
    await page.goto(new URL("../ui/index.html", import.meta.url).href);
    const nav = async (view) =>
      page.locator('.sidebar [data-view-target="' + view + '"]').click();
    const primary = page.locator("#primary");
    const invite = page.locator("#inviteInput");
    const connection = page.locator("#disconnectCard");
    const disconnect = page.locator("#disconnectButton");
    const sync = async (obj) => {
      await page.evaluate((obj) => Object.assign(window.fixture, obj), obj);
      await page.locator("#refreshButton").click();
    };
    const assertNeutral = async () => {
      assert.equal(await page.title(), "PackPilot");
      assert.equal(await page.locator("#brandName").innerText(), "PackPilot");
      assert.equal(
        await page.locator("#brandLogo").getAttribute("src"),
        "./icon.png",
      );
      assert.equal(
        await page.locator("#profileLogo").getAttribute("src"),
        "./icon.png",
      );
      assert.equal(
        await page.locator(".sidebar [data-profile-only]:visible").count(),
        0,
      );
      assert.doesNotMatch(
        await page.locator("#appShell").textContent(),
        /Example (?:Pack|Game)|ExampleCore|ExampleTools|2\.1\.0/,
      );
    };

    await assertNeutral();
    assert.equal(await invite.isVisible(), true);
    assert.equal(await invite.getAttribute("type"), "password");
    await nav("settings");
    assert.equal(await connection.isVisible(), false);
    assert.equal(
      await page.locator("#settingsChooseButton").isVisible(),
      false,
    );
    await nav("activation");
    await invite.fill("invitation");
    await page.locator("#inviteSubmit").click();
    assert.match(
      await page.locator("#toast").innerText(),
      /vollständigen Einladungslink/,
    );
    await invite.fill("https://updates.example/#invitation");
    await page.locator("#inviteSubmit").click();
    await page.locator("#connectionRetry").waitFor();
    assert.equal(await invite.isVisible(), false);
    assert.equal(await invite.inputValue(), "");
    assert.match(
      await page.locator("#connectionProblem").innerText(),
      /kein Paketprofil/,
    );
    await assertNeutral();
    await page.locator("#activationDisconnect").click();
    assert.equal(await page.locator("#modalBackdrop").isVisible(), true);
    await page.keyboard.press("Escape");
    await page.locator("#retryButton").click();

    assert.equal(await page.locator("#brandName").innerText(), profile.name);
    assert.equal(
      await page.locator("#brandLogo").getAttribute("src"),
      profile.logo,
    );
    assert.equal(await page.locator("#heroGame").textContent(), profile.game);
    assert.equal(await primary.getAttribute("data-action"), "choose");
    await primary.click();
    assert.equal(await primary.getAttribute("data-action"), "install");
    assert.equal(await page.locator("#notesList .note-item").count(), 3);
    assert.equal(await page.locator("#notesList b").count(), 0);
    await sync({ running: true });
    assert.equal(await primary.isDisabled(), true);
    assert.match(
      await page.locator("#availableDate").innerText(),
      /Veröffentlicht/,
    );
    await page.evaluate(() => {
      window.fixture.latest.committed = 1700000000;
    });
    await sync({ can_reload: true, installed: "2.0.0" });
    assert.equal(await primary.isDisabled(), false);
    assert.match(
      await page.locator("#heroStateDetail").innerText(),
      /\/reload/,
    );
    assert.match(
      await page.locator("#availableDate").innerText(),
      /Commit.*2023/,
    );
    assert.equal(await page.locator("#installedDate").innerText(), "");
    await primary.click();
    assert.match(
      await page.locator("#installedDate").innerText(),
      /Commit.*2023/,
    );
    assert.equal(await page.locator("#restoreButton").isDisabled(), true);
    await sync({ running: false });
    assert.equal(await page.locator("#installedVersion").innerText(), "2.1.0");
    assert.equal(await page.locator("#moduleCount").innerText(), "2 / 2");
    await nav("modules");
    assert.match(
      await page.locator("#modulesGrid").innerText(),
      /Gemeinsame Einstellungen/,
    );

    await nav("settings");
    assert.equal(await disconnect.innerText(), "Verbindung trennen");
    await page.locator(".switch-track").click();
    assert.equal(await page.evaluate(() => window.fixture.auto), true);
    await page.locator('[data-language="en"]').click();
    await nav("modules");
    assert.match(
      await page.locator("#modulesGrid").innerText(),
      /Shared settings/,
    );
    await nav("overview");
    assert.equal(await page.locator("html").getAttribute("lang"), "en");
    await page.locator("#restoreButton").click();
    await page.keyboard.press("Escape");
    assert.equal(await page.locator("#modalBackdrop").isVisible(), false);
    await page.locator("#restoreButton").click();
    await page.locator("#modalConfirm").click();
    assert.equal(await page.locator("#installedVersion").innerText(), "2.0.0");
    await sync({ pending: true });
    await primary.click();
    await page.locator("#modalConfirm").click();
    assert.equal(await page.evaluate(() => window.calls.at(-1)), "recover");

    const addons = [
      {
        folder: "ExtraNotes",
        name: "Extra Notes",
        required: false,
        status: "missing",
        description: { de: "Notizen hinzufügen", en: "Add notes" },
      },
      {
        folder: "BaseTools",
        name: "Base Tools",
        required: true,
        status: "incompatible",
        version: "1.0",
        description: { de: "Gemeinsame Werkzeuge", en: "Shared tools" },
      },
      {
        folder: "QuickView",
        name: "Quick View",
        required: false,
        status: "installed",
        version: "1.62",
      },
      {
        folder: "OtherTools",
        name: "Other Tools",
        status: "missing",
        alternative: true,
      },
    ];
    await sync({ addons });
    assert.equal(await page.locator("#addonBadge").innerText(), "2");
    assert.match(
      await page.locator("#addonMessage").innerText(),
      /required addons.*Base Tools/,
    );
    await page.locator("#addonNotice").click();
    assert.equal(
      await page.locator(".addon-actions .button-primary").count(),
      2,
    );
    const list = page.locator("#addonList");
    assert.match(await list.innerText(), /Shared tools/);
    assert.match(await list.innerText(), /Other Tools.*Alternative/);
    await page.evaluate(() => {
      window.delayedScan = true;
      window.dispatchEvent(new Event("focus"));
    });
    await list
      .getByRole("button", {
        name: "Install in CurseForge · Base Tools",
        exact: true,
      })
      .click();
    await page.waitForFunction(() => window.calls.at(-1) === "curseforge");
    await page.evaluate(() => {
      window.delayedScan = false;
    });
    assert.deepEqual(
      await page.evaluate(() => [window.calls.at(-1), window.lastValue]),
      ["curseforge", "BaseTools"],
    );
    await list
      .getByRole("button", { name: "Website · Base Tools", exact: true })
      .click();
    assert.equal(await page.evaluate(() => window.calls.at(-1)), "addonWeb");
    await list
      .getByRole("button", {
        name: "Install in CurseForge · Other Tools",
        exact: true,
      })
      .click();
    assert.equal(await page.evaluate(() => window.lastValue), "OtherTools");
    await page.evaluate(() => (window.fixture.addons[1].status = "installed"));
    await page.locator("#rescan").click();
    assert.match(
      await page.locator("#addonMessage").textContent(),
      /optional addons.*Extra Notes/,
    );
    await page.evaluate(() => {
      window.fixture.addons[0].status = "installed";
      window.dispatchEvent(new Event("focus"));
    });
    await page.waitForFunction(
      () => document.querySelector("#addonBadge").hidden,
    );
    assert.equal(
      await page.locator(".addon-actions .button-primary").count(),
      0,
    );
    await nav("settings");
    await page.locator('[data-language="de"]').click();
    await nav("addons");
    assert.match(await list.innerText(), /Gemeinsame Werkzeuge/);
    await nav("settings");
    await page.locator('[data-language="en"]').click();
    await sync({ addons });

    for (const [width, height] of [
      [980, 680],
      [800, 580],
    ]) {
      await page.setViewportSize({ width, height });
      for (const view of [
        "settings",
        "changelog",
        "modules",
        "addons",
        "overview",
      ]) {
        await nav(view);
        const metrics = await page
          .locator(".content-wrap")
          .evaluate((el) => [
            el.scrollWidth - el.clientWidth,
            el.scrollHeight - el.clientHeight,
          ]);
        assert.equal(metrics[0], 0, view + " horizontal overflow");
        if (view === "overview")
          assert.equal(metrics[1], 0, "overview overflow");
      }
    }

    await nav("settings");
    await disconnect.click();
    await page.locator("#modalConfirm").click();
    assert.equal(await connection.isVisible(), false);
    assert.equal(await invite.isVisible(), true);
    assert.equal(await list.locator(".addon-row").count(), 0);
    await assertNeutral();
    assert.equal(
      await page
        .locator(".content-wrap")
        .evaluate((el) => el.scrollWidth - el.clientWidth),
      0,
      "activation horizontal overflow",
    );
    await page.evaluate(() => {
      window.calls.length = 0;
      window.serverAvailable = true;
    });
    await invite.fill("https://updates.example/#invitation");
    await page.locator("#inviteSubmit").click();
    await primary.waitFor();
    assert.equal(await page.locator("#brandName").innerText(), profile.name);
    assert.equal(
      await page.locator("#brandLogo").getAttribute("src"),
      "./icon.png",
    );
    assert.equal(
      await page.evaluate(() => window.calls.includes("check")),
      false,
    );
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
});

test("app self-update works before activation and stays bilingual and snoozable", async () => {
  const browser = await launchBrowser();
  try {
    const page = await browser.newPage({
      viewport: { width: 800, height: 580 },
    });
    page.setDefaultTimeout(4000);
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.addInitScript(() => {
      window.fixture = {
        source: "none",
        profile: null,
        app_version: "0.2.0",
        app_auto: false,
        app_online: true,
        app_update: {
          version: "0.3.0",
          notes: ["Schneller Start", "Sicherere Updates"],
        },
        app_problem: null,
        app_checked: 1750000000,
        addons: [],
      };
      window.calls = [];
      window.__TAURI__ = {
        core: {
          invoke: async (command, { action, value }) => {
            if (command !== "run") throw Error("wrong command");
            window.calls.push([action, value]);
            if (action === "appAuto")
              window.fixture.app_auto = value === "true";
            if (action === "appCheck") {
              window.fixture.app_checked = 1750000100;
              window.fixture.app_problem = null;
            }
            if (action === "appInstall") {
              window.fixture.app_version = "0.3.0";
              window.fixture.app_update = null;
            }
            return window.fixture;
          },
        },
      };
    });
    await page.goto(new URL("../ui/index.html", import.meta.url).href);
    await page.waitForFunction(() =>
      window.calls.some(([action]) => action === "appReady"),
    );
    assert.equal(
      await page.evaluate(
        () => window.calls.filter(([action]) => action === "appReady").length,
      ),
      1,
    );
    assert.equal(await page.locator("#inviteInput").isVisible(), true);
    assert.equal(await page.locator("#appUpdateBanner").isVisible(), true);
    assert.equal(await page.locator("#appUpdateVersion").innerText(), "0.3.0");
    assert.equal(await page.locator("#appUpdateNotes li").count(), 2);
    assert.equal(
      await page
        .locator(".content-wrap")
        .evaluate((el) => el.scrollWidth - el.clientWidth),
      0,
      "app update has no horizontal overflow",
    );
    assert.match(
      await page.locator("#appUpdateInstall").innerText(),
      /Jetzt aktualisieren/,
    );
    await page.locator("#appUpdateLater").click();
    assert.equal(await page.locator("#appUpdateBanner").isVisible(), false);

    await page.locator('.sidebar [data-view-target="settings"]').click();
    assert.equal(await page.locator("#appAutoToggle").isChecked(), false);
    assert.equal(await page.locator("#appCheckButton").isEnabled(), true);
    await page.locator("#appCheckButton").click();
    await page.waitForFunction(() =>
      window.calls.some(([action]) => action === "appCheck"),
    );
    await page.locator(".app-switch-track").click();
    assert.deepEqual(await page.evaluate(() => window.calls.at(-1)), [
      "appAuto",
      "true",
    ]);
    for (const [problem, message] of [
      ["Mac app translocated", /Finder/],
      ["Mac app folder not writable", /beschreibbaren Ordner/],
      ["network problem", null],
    ]) {
      await page.evaluate((problem) => {
        window.fixture.app_problem = problem;
      }, problem);
      await page.locator(".app-switch-track").click();
      await page.waitForFunction(
        () => document.getElementById("appUpdateStatus").textContent === "App-Update fehlgeschlagen",
      );
      if (message) assert.match(await page.locator("#appProblem").innerText(), message);
      else assert.equal(await page.locator("#appProblem").isVisible(), false);
    }
    await page.locator("#appCheckButton").click();
    await page.locator("#appInstallSettingsButton").click();
    await page.waitForFunction(() =>
      window.calls.some(([action]) => action === "appInstall"),
    );
    assert.equal(
      await page.locator("#appUpdateSettingsStatus").innerText(),
      "0.3.0",
    );
    assert.match(
      await page.locator("#toast").innerText(),
      /startet automatisch neu/,
    );

    await page.locator('[data-language="en"]').click();
    assert.match(
      await page.locator("#appCheckButton").innerText(),
      /Check for app updates/,
    );
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
});

test("optional reporting uses a separate install and sends only the selected preview", async () => {
  const browser = await launchBrowser();
  try {
    const page = await browser.newPage({ viewport: { width: 800, height: 580 } });
    page.setDefaultTimeout(4000);
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.addInitScript(() => {
      const fixture = {
        source: "online",
        profile: { name: "Example Pack", game: "Example Game", modules: [] },
        path: "Example Game/Interface/AddOns",
        modules: [],
        addons: [],
        running: true,
        can_reload: true,
        installed: null,
        latest: { version: "2.0", published: 1750000000, notes: [] },
        diagnostics: { status: "missing", version: "2.0", reports: [] },
      };
      const record = {
        id: "demo-1",
        kind: "error",
        message: "<b>Example error</b>",
        stack: "Interface/AddOns/Example/Example.lua:5",
        addon: "Example",
        first: 1750000000,
        last: 1750000010,
        count: 2,
        context: {
          character: "Example Character",
          realm: "Demo Realm",
          class: "MAGE",
          level: 20,
          locale: "enUS",
          build: "00000",
          resolution: "1920x1080",
          scale: 0.75,
          version: "2.0",
          addons: [{ name: "Example", version: "2.0" }],
        },
      };
      window.calls = [];
      window.fixture = fixture;
      window.__TAURI__ = {
        core: {
          invoke: async (_, { action, value }) => {
            window.calls.push([action, value]);
            const info = fixture.diagnostics;
            if (action === "install") fixture.installed = fixture.latest.version;
            if (action === "diagnosticsInstall") {
              info.status = "installed";
              info.installed = info.version;
              info.reports = [
                {
                  reference: "opaque-example",
                  message: record.message,
                  character: record.context.character,
                  realm: record.context.realm,
                  count: 2,
                  last: 1750000000,
                },
                {
                  reference: "other-record",
                  message: "Other error",
                  character: "Other Character",
                  realm: "Demo Realm",
                  count: 1,
                  last: 1750000000,
                },
              ];
            }
            if (action === "diagnosticsPreview") {
              info.preview = { reference: value, report: record };
            }
            if (action === "diagnosticsCancel") info.preview = null;
            if (action === "diagnosticsSend") {
              if (value !== info.preview.reference) throw Error("wrong preview");
              if (window.rejectUpload) throw Error("Server HTTP 500");
              info.receipt = "a".repeat(64);
              info.queued = 1;
              info.reports = info.reports.filter((summary) => summary.reference !== value);
              info.preview = null;
            }
            return fixture;
          },
        },
      };
    });
    await page.goto(new URL("../ui/index.html", import.meta.url).href);
    const panel = page.locator("#diagnosticsPanel");
    const install = page.locator("#diagnosticsInstall");
    await panel.waitFor();
    assert.match(await panel.innerText(), /Fehlerberichte fehlt/);
    assert.match(await panel.innerText(), /Installation ist optional/);
    assert.equal(await install.isEnabled(), true);
    assert.match(await panel.innerText(), /\/reload/);
    assert.doesNotMatch(await panel.innerText(), /Schließe das Spiel/);
    assert.equal(await page.locator("#primary").isEnabled(), true);
    await page.locator("#primary").click();
    assert.equal(await page.locator("#installedVersion").innerText(), "2.0");
    assert.equal(await page.evaluate(() => window.calls.some(([action]) => action === "diagnosticsInstall")), false);
    assert.equal(await page.evaluate(() => window.fixture.running), true);
    await page.evaluate(() => {
      Object.assign(window.fixture.latest, {
        version: "master 1234abcd",
        committed: 1750000000,
        notes: ["One example change", "Another change to the interface", "Third change"],
      });
      window.fixture.installed = window.fixture.latest.version;
      window.fixture.diagnostics.version = window.fixture.latest.version;
    });
    await page.locator("#refreshButton").click();
    await page.waitForFunction(() => document.getElementById("installedVersion").textContent === "master 1234abcd");
    await page.evaluate(() => document.fonts.ready);
    for (const [width, height] of [[1120, 840], [1000, 786]]) {
      await page.setViewportSize({ width, height });
      const overflow = await page.locator(".content-wrap").evaluate(
        (el) => [el.scrollHeight - el.clientHeight, el.scrollWidth - el.clientWidth],
      );
      assert.deepEqual(overflow, [0, 0], "the overview fits at " + width + " × " + height);
    }
    await page.setViewportSize({ width: 800, height: 580 });
    await install.click();
    const status = panel.locator("#diagnosticsStatus");
    const checkCurrent = async () => {
      await page.waitForFunction(() => document.getElementById("diagnosticsInstall").disabled);
      assert.equal(await install.isVisible(), true);
      assert.equal(await install.isDisabled(), true);
      assert.match(await install.innerText(), /Fehler-Addon aktuell/);
      assert.ok(await install.evaluate((button) => Number(getComputedStyle(button).opacity) < 1));
    };
    await checkCurrent();
    assert.match(await status.innerText(), /Installiert.*master 1234abcd.*Verfügbar.*master 1234abcd/);
    await install.evaluate((button) => button.click());
    assert.equal(await page.evaluate(() => window.calls.filter(([action]) => action === "diagnosticsInstall").length), 1);
    // Missing or inconsistent version data must never offer an update.
    await page.evaluate(() => { window.fixture.diagnostics.version = null; });
    await page.locator("#refreshButton").click();
    await page.waitForFunction(() => document.getElementById("diagnosticsStatus").textContent.includes("nicht geprüft"));
    assert.equal(await install.isDisabled(), true);
    // The main package can already be current while the optional addon is behind.
    await page.evaluate(() => {
      window.fixture.diagnostics.version = window.fixture.latest.version;
      window.fixture.diagnostics.installed = "master 5678efab";
    });
    await page.locator("#refreshButton").click();
    await page.waitForFunction(() => !document.getElementById("diagnosticsInstall").disabled);
    assert.match(await install.innerText(), /Fehler-Addon aktualisieren/);
    assert.match(await status.innerText(), /Installiert.*master 5678efab.*Verfügbar.*master 1234abcd/);
    await install.click();
    await checkCurrent();
    const list = page.locator("#reportList");
    assert.equal(await list.locator("b").count(), 0);
    const review = list.locator("li").filter({ hasText: "Example error" }).getByRole("button");
    const modal = page.getByRole("dialog", { name: "Bericht prüfen" });
    await review.click();
    await modal.waitFor();
    assert.equal(await page.evaluate(() => document.activeElement.id), "reportCancel");
    assert.match(await modal.innerText(), /30 Tagen/);
    assert.match(await modal.innerText(), /Example Character/);
    assert.match(await modal.innerText(), /MAGE/);
    assert.match(await modal.locator("#reportStackValue").innerText(), /Example\.lua:5/);
    await modal.locator("#reportAddonsTitle").click();
    assert.match(await modal.locator("#reportAddonList").innerText(), /Example · 2\.0/);
    assert.doesNotMatch(await modal.innerText(), /Other error/);
    assert.equal(await modal.locator("pre b").count(), 0);
    assert.equal(await page.evaluate(() => window.calls.some(([action]) => action === "diagnosticsSend")), false);
    await page.keyboard.press("Escape");
    await modal.waitFor({ state: "hidden" });
    await page.waitForFunction(() => window.calls.some(([action]) => action === "diagnosticsCancel"));
    await review.click();
    await modal.waitFor();
    await page.evaluate(() => {
      window.rejectUpload = true;
      window.fixture.running = true;
    });
    await modal.getByRole("button", { name: "Hochladen" }).click();
    assert.match(await modal.locator('[role="alert"]').innerText(), /bleibt lokal/);
    assert.equal(await list.locator("li").count(), 2);
    await page.evaluate(() => (window.rejectUpload = false));
    await modal.getByRole("button", { name: "Hochladen" }).click();
    await modal.waitFor({ state: "hidden" });
    assert.match(await panel.locator("#reportReceipt").innerText(), /Bericht hochgeladen/);
    assert.match(await panel.locator("#reportCleanup").innerText(), /nach Spielende/);
    await checkCurrent();
    assert.match(await list.innerText(), /Other error/);
    assert.doesNotMatch(await list.innerText(), /Example error/);
    assert.deepEqual(
      await page.evaluate(() => window.calls.filter(([action]) => action === "diagnosticsSend")),
      [["diagnosticsSend", "opaque-example"], ["diagnosticsSend", "opaque-example"]],
    );
    await page.locator('.sidebar [data-view-target="settings"]').click();
    await page.locator('[data-language="en"]').click();
    await page.locator('.sidebar [data-view-target="overview"]').click();
    assert.match(await status.innerText(), /Installed.*master 1234abcd.*Available.*master 1234abcd/);
    assert.equal(await install.isDisabled(), true);
    assert.match(await install.innerText(), /up to date/);
    await list.getByRole("button", { name: "Review report" }).click();
    assert.match(await page.getByRole("dialog").innerText(), /30 days/);
    await page.keyboard.press("Escape");
    assert.equal(
      await page.locator(".content-wrap").evaluate((el) => el.scrollWidth - el.clientWidth),
      0,
    );
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
});
