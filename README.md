# PackPilot

PackPilot installiert signierte Addon-Pakete unter Windows x64, macOS auf Apple Silicon und Linux x64. Die App startet ohne vorkonfiguriertes Spiel und ohne Paketkatalog. Für Aktualisierungen von PackPilot selbst brauchst du keine Einladung.

## Erste Schritte

1. Lade das passende ZIP auf der [Release-Seite](https://github.com/sbWoW/PackPilot/releases) herunter. Entpacke es vollständig in einen beschreibbaren Ordner. Starte unter Windows `PackPilot.exe`, auf dem Mac `PackPilot.app` und unter Linux `./PackPilot`. Behalte Dateinamen und Begleitdateien bei.
2. Füge bei **Einladung aktivieren** den vollständigen persönlichen Link ein. Der Link gilt einmalig für ein Gerät. Der Gerätezugang liegt im macOS-Schlüsselbund, in der Windows-Anmeldeinformationsverwaltung oder im Secret Service des Linux-Desktops. PackPilot hält den freigegebenen Gerätezugang im Arbeitsspeicher, bis du die Verbindung trennst, der Server ihn ablehnt oder die App endet.
3. Nach der Aktivierung zeigt die App das Profil des Anbieters mit Logo, Spiel, Modulen und Zusatzaddons. Prüfe den erkannten Spielordner oder wähle ihn aus. Bei WoW kann das Spiel während eines Updates geöffnet bleiben. Warte, bis PackPilot fertig ist, und gib dann im Spiel `/reload` ein. Für Reparaturen und Wiederherstellungen das Spiel schließen.

**Verbindung trennen** entfernt den Gerätezugang und das Profil aus der App. Installierte Dateien und Sicherungen bleiben erhalten. Zum erneuten Verbinden brauchst du eine neue Einladung.

## Hinweise zum Start

**Windows** · Wenn noch kein Spielordner ausgewählt ist, sucht PackPilot bei WoW zuerst in der Windows-Registry und danach in den üblichen Installationsordnern. Es berücksichtigt nur vorhandene Addon-Ordner der im Paket angegebenen Spielversion. Bei mehreren passenden Registry-Treffern für unterschiedliche Installationen wählst du den Ordner selbst.

**macOS** · Verschiebe die entpackte App im Finder aus „Downloads“ in deinen eigenen Programme-Ordner, bevor du sie öffnest. Bei einem schreibgeschützten Start die App zuerst beenden, dann im Finder verschieben und dort erneut öffnen. Unter **Einstellungen** kannst du das Update mit **Nach Updates suchen** und **Jetzt aktualisieren** wiederholen.

**Linux x64** · Das ZIP ist für Ubuntu 24.04 mit GTK 3, WebKitGTK 4.1 und einem entsperrten Secret Service wie GNOME Keyring gebaut. Entpacke es mit `unzip`, damit das Ausführungsrecht erhalten bleibt. Bei Wine oder Proton wählst du den Spielordner in der jeweiligen Umgebung manuell aus. Linux ist erstmals im Build nach v0.1.2 enthalten.

## Was wird geladen?

- Vor der Aktivierung prüft PackPilot nur seinen eigenen Updatekanal auf GitHub. Eine öffentliche Version muss dort veröffentlicht sein, damit die App sie ohne Anmeldung laden kann.
- Die Adresse für Addons stammt aus dem Einladungslink. PackPilot lädt das signierte Manifest nach der Authentifizierung und hält das Profil im Arbeitsspeicher. Es gibt keinen lokalen Paketimport und keinen eingebauten Ersatzkatalog.
- Die App prüft die Quelle beim Start und alle 15 Minuten, solange sie geöffnet ist. Ohne erfolgreich abgerufenes Profil sind die Paketfunktionen gesperrt. Der erneute Abruf nach einer Störung benötigt bei gültigem Gerätezugang keine neue Einladung.
- Paket- und App-Updates verwenden getrennte Signaturschlüssel. Die Automatik für beide ist standardmäßig aus. Der Client überprüft Signatur, Dateigröße, Prüfsumme, Pfade, Modulbestand und Paketversion vor dem Austausch.

PackPilot legt Transaktionsdaten und Sicherungen unter `.packpilot` im Zielordner ab. Eine Wiederherstellung setzt dieselbe signierte Installationskonfiguration voraus. Bei einer unterbrochenen Installation zuerst die Reparatur durchführen. Bei geänderten Installationsregeln den Anbieter kontaktieren und die Sicherungen aufbewahren.

## Fehlerberichte für WoW

Wenn dein Anbieter Fehlerberichte unterstützt, findest du in der Übersicht ein optionales Fehler-Addon. WoW kann auch bei der Nachinstallation geöffnet bleiben. Gib danach im Spiel `/reload` ein und prüfe, ob das Fehler-Addon in der Addon-Liste aktiviert ist. Nach einem Fehler kannst du das Spiel beenden oder `/reload` eingeben, um den Bericht zu speichern.

Öffne in der Übersicht **Bericht prüfen**, um die Daten vor dem Senden zu sehen. Der Bericht kann den Charakternamen, Realm, Klasse, Spielversion, Addon-Liste und die Fehlermeldung samt Stacktrace enthalten. **Hochladen** sendet genau den ausgewählten Bericht an den Anbieter. Der Anbieter löscht ihn nach 30 Tagen. Ein bestätigter Bericht wird aus der lokalen Datei entfernt, sobald WoW geschlossen ist und der gespeicherte Bericht weiterhin mit dem gesendeten übereinstimmt.

## Eigene Projekte anbieten

Die [Schritt-für-Schritt-Anleitung](docs/PROJEKTE.md) führt vom ersten Beispielpaket bis zur Einladung. Für eigene Publisher und KI-Agenten gibt es die [technische Spezifikation](docs/PROTOKOLL.md), ein [JSON-Schema](docs/project.schema.json) und ein [getestetes Beispiel](docs/example/project.json). Ein unabhängiger Anbieter mit eigenem Signaturschlüssel braucht einen passenden Client-Build.

## Entwicklung

[Builds, Plattformen und signierte Releases](BUILD.md)

Das Projekt nutzt Tauri, Rust und eine lokal gebündelte Weboberfläche. Die Tests verwenden fiktive Profile. Für den optionalen Integrationstest muss eine lokale Testinstanz eine signierte Veröffentlichung und eine einmalige Einladung bereitstellen.

```sh
npm ci
npm test
cargo test --locked --workspace --features custom-protocol
```

## Lizenz

Der eigene Code von PackPilot steht unter der [MIT-Lizenz](LICENSE). Für [Schriften, Icons und Bibliotheken](THIRD_PARTY.md) gelten die jeweiligen Lizenzen. Die MIT-Lizenz von PackPilot erstreckt sich nicht auf Pakete, die ein Anbieter über die App bereitstellt.
