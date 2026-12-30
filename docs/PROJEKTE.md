# Ein eigenes Addon-Projekt mit PackPilot verteilen

PackPilot installiert zusammengehörige Addon-Ordner mit TOC-Dateien. Die Einladung bestimmt, **wo** die App nach Updates sucht. Der im Client hinterlegte öffentliche Schlüssel bestimmt, **wer** Pakete signieren darf. Ein Link allein kann keinen neuen Signaturschlüssel freischalten.

Wenn du nur ein Paket installieren möchtest, reichen die [ersten Schritte](../README.md#erste-schritte). Als Anbieter brauchst du einen Paketbau, einen HTTPS-Dienst und einen Client, der deinem Schlüssel vertraut. Der Quellcode hier enthält den Client und die Paketbibliothek. Die folgenden Schritte zeigen, was du für deinen eigenen Dienst implementieren musst.

## 1. Das Beispiel lokal ausprobieren

Installiere eine aktuelle stabile Rust-Toolchain und führe im PackPilot-Repository diesen Test aus.

```sh
cargo test --locked --no-default-features --test profile documented_project_roundtrip
```

Der [Test](../tests/profile.rs) liest [project.json](example/project.json), packt das Modul [Demo](example/AddOns/Demo/Demo.toc), signiert mit einem reinen Testschlüssel, prüft das Ergebnis und installiert es in einem temporären Verzeichnis. Er braucht weder Spiel noch Server. Übernimm den Testschlüssel niemals für echte Pakete.

## 2. Die eigene Projektdefinition anlegen

Kopiere [das Beispiel](example/) in dein Anbieterprojekt. Bearbeite zuerst die folgenden zusammengehörigen Angaben.

| Was du ändern willst | Wo du es einträgst |
| --- | --- |
| Name und Spiel | `profile.name` und `profile.game` |
| Zielordner | `directory` nennt den Spielordner. `path` führt von dort bis zum Addon-Ordner. Im Beispiel ist das `Example Game/Interface/AddOns`. |
| Eigenes Modul | Für `Demo` müssen `spec.modules`, `modules[].folder`, der Ordner `Demo/` und die Datei `Demo.toc` zusammenpassen. |
| Kompatibilität | Übernimm den Wert von `## Interface:` und den Namen des eigenen Markers aus der TOC in `spec`. Der Marker hat den Wert `1`. |
| Weitere Dateien | Verweise in der TOC auf die zu ladenden Dateien. Lege unter `libraries` und `scripts` fest, was das erste Modul zwingend braucht. |
| Zusatzaddons | Lass `profile.catalog` und `addons` zunächst leer. Externe Addons bekommen später je einen Eintrag in beiden Listen. |

Ändere `## Version:` in **allen** Modulen gemeinsam. Bei geänderten Dateien muss die Version neu sein. Die App überspringt die Installation, wenn die lokale Version bereits der angebotenen entspricht. Für WoW mit `store_game` gleich `wow` kannst du nach dem fertigen Update im Spiel `/reload` eingeben.

## 3. Einen eigenen Schlüssel und Client einrichten

Erzeuge mit deiner Signierumgebung ein eigenes Ed25519-Schlüsselpaar. Schütze den privaten Schlüssel beim Publisher. Nur der öffentliche Schlüssel kommt als Standard-Base64 der 32 Rohbytes in `release.pub` und in die Prüfung des Servers. Für ein unabhängiges Projekt baust du PackPilot anschließend selbst. Ein vorhandener Anbieter kann stattdessen dein geprüftes Projekt mit seinem bereits vertrauten Schlüssel veröffentlichen.

Vor der Verteilung eines eigenen Builds die App-Kennung in `tauri.conf.json` und den Schlüsselbund-Dienst in `src/main.rs` isolieren. Richte auch den **separaten App-Updatekanal** ein. Prüfe `CHANNEL` in `src/app_release.rs`, `app-release.pub`, `tauri-app.pub`, die Updater-Konfiguration und die Repository-Prüfungen in den Workflows. Verwende dafür eigene, vom Paketschlüssel getrennte Schlüssel. Hinweise zu Builds und Releases stehen in [BUILD.md](../BUILD.md).

## 4. Das Paket bauen und bereitstellen

Verwende den Beispieltest als Vorlage für deinen Publisher. Halte Projektdefinition und Quellen versioniert. Die Desktop-App erhält das Profil über das signierte Manifest. Eine lokale `project.json` lässt sich dort nicht importieren.

1. Prüfe die Definition gegen das [Schema](project.schema.json) und mit `Profile::validate`. Baue aus einem sauberen, freigegebenen Commit.
2. Führe `sb_addon_core::pack` auf dem Verzeichnis mit deinen Modulen aus. Verwende die zurückgegebene TOC-Version. Ergänze Größe, SHA-256, Veröffentlichungszeit und möglichst die Commitzeit.
3. Signiere den fertigen JSON-Text genau einmal. Prüfe das Ergebnis mit `packpilot::verify` und `Release::checked`. Das [Protokoll](PROTOKOLL.md) legt Format und Endpunkte fest.
4. Stelle das ZIP unter seinem Hash bereit. Schalte erst danach das signierte Manifest frei. Bereits aktivierte Geräte finden Updates beim nächsten Abruf. Pro Serveradresse liefert `/v1/latest` einen Stand. Nutze für getrennte Kanäle eigene Hostnamen.

Wenn du für WoW ein optionales Fehler-Addon anbietest, packe es als separates ZIP und stelle es unter seinem eigenen Hash bereit. Ergänze `diagnostics` vor dem Signieren des Manifests und biete den Upload-Endpunkt aus dem [Protokoll](PROTOKOLL.md#fehlerberichte) an.

## 5. Ein Gerät einladen

Erzeuge in deiner geschützten Verwaltung für jedes Gerät einen neuen Einmalcode. Sende den vollständigen Link im Format `https://updates.example/#<32-Hexzeichen>` privat an den Empfänger. Die Beispieladresse und der Platzhalter funktionieren absichtlich nicht. Der Empfänger fügt den Link unter **Einladung aktivieren** ein, wählt den Spielordner und installiert das Paket.

Eine offene Einladung kannst du erneut anzeigen, wenn dein Dienst den Code bis zur Aktivierung verschlüsselt aufbewahrt. Nach der Aktivierung hilft ein Ersatzlink. Bestätige dabei die Sperre des alten Geräts. Das lokale Trennen der Verbindung ersetzt keinen serverseitigen Widerruf.

## 6. Vor dem ersten Versand prüfen

- Auf einer Testinstanz ohne Zugang müssen Manifest und Paket gesperrt sein. Eine Einladung darf genau einmal funktionieren.
- Teste die Erstinstallation in einem leeren Testordner und danach ein Update mit neuer TOC-Version. Vergleiche Manifest, installierte TOCs und die Anzeige im Client.
- Prüfe, dass ein widerrufenes Gerät nichts mehr herunterladen kann. Bereits installierte Dateien bleiben erhalten.
- Wenn die Aktivierung klappt, aber das Profil fehlt, prüfe zuerst `release.pub`, die signierten Bytes und die Profilregeln. Ein gültiger Gerätezugang kann den Abruf erneut versuchen.
