# PackPilot · Projektdefinition und HTTP-Protokoll v1

Diese Spezifikation richtet sich an Publisher, Serverentwickler und KI-Agenten. Die Client-Schnittstelle deckt Aktivierung, Manifest, Pakete und optionale Fehlerberichte ab. Die Verwaltung auf dem Server kannst du unabhängig implementieren.

## Eingabe des Publishers

Die [Beispieldatei](example/project.json) enthält exakt `profile`, `addons` und `notes`. Das [JSON-Schema nach Draft 2020-12](project.schema.json) prüft diese **Eingabe**, bevor der Publisher die Release-Felder ergänzt. Alle Felder sind Pflicht, sofern nicht als optional markiert. Unbekannte Felder weglassen. Das Schema allein kann Bytegrenzen, Abhängigkeiten und Dateiinhalte nicht abschließend prüfen. Maßgeblich sind [Profilvalidierung](../src/addons.rs), [Paketprüfung](../core/src/lib.rs) und [Client](../src/lib.rs).

### Profil

Ein **Text** enthält 1–256 UTF-8-Bytes ohne Steuerzeichen und besteht nicht nur aus Leerraum. Eine **Übersetzung** ist ein Objekt aus `de` und `en` mit je einem Text. Ein **Segment** besteht aus 1–80 ASCII-Zeichen, erlaubt sind Buchstaben, Ziffern, Leerzeichen, `_`, `!` und `-`. Leerzeichen am Rand sind verboten.

| Feld in `profile` | Typ und Regeln |
| --- | --- |
| `name`, `game` | Je ein Text für Paketname und Spielname |
| `logo` | Leerer String oder `data:image/png;base64,` mit eingebettetem PNG, Breite und Höhe jeweils 1–512 Pixel |
| `store_game` | CurseForge-Spielkennung aus `[a-z0-9-]+`. Bei `wow` sind manuelle und automatische Installationen im laufenden Spiel möglich. Für Reparatur und Wiederherstellung muss es geschlossen sein. |
| `directory`, `path` | Spielordner als Segment, danach 2–6 weitere Segmente bis zum Installationsordner |
| `processes` | 1–32 Prozessnamen ohne `.exe`, jeweils ein Segment mit mindestens drei Zeichen, optional gefolgt von `*` für Präfixvergleich. Großschreibung wird ignoriert. |
| `suffixes`, `interface_keys` | Je 1–10 Segmente in Suchreihenfolge für externe Addons. Ein leeres Suffix erlaubt `Ordner.toc`. Die erste gefundene TOC und der erste vorhandene Interface-Schlüssel zählen. |
| `spec` | Verbindliche Installationsregeln, siehe unten |
| `modules` | Je ein Objekt aus `folder` und `description` (Übersetzung). Die Ordner entsprechen exakt `spec.modules` in derselben Reihenfolge. |
| `catalog` | 0–64 Beschreibungen externer Addons. Jedem Eintrag in `addons` entspricht genau eine Beschreibung mit gleichem `folder`. |

### Module und ZIP

- `spec.modules` enthält 1–4096 eindeutige Ordnernamen direkt im ZIP-Wurzelverzeichnis. `.packpilot` und `.packpilot-diagnostics` sind reserviert. Kein umschließender AddOns-Ordner.
- Jedes Modul `M` enthält `M/M.toc` in UTF-8 bis 128 KiB. Jeweils genau einmal am Zeilenanfang stehen `## Interface: <interface>`, `## Version: <version>` und `## <marker>: 1`. Die Schreibweise muss exakt stimmen. Alle Module haben dieselbe Version.
- `spec.interface` ist ein Text ohne äußeren Leerraum. `spec.marker` besteht aus 1–128 Zeichen aus `[A-Za-z0-9_-]`. `Interface` und `Version` sind auch in anderer Großschreibung reserviert.
- Jede nicht leere TOC-Zeile außerhalb von Kommentaren verweist auf eine vorhandene, nicht leere Datei im Modul. In TOCs werden Rückstriche zu `/` normalisiert. `spec.libraries` listet zwingende TOC-Verweise und `spec.scripts` zwingend vorhandene, nicht leere Dateien. Beide Listen sind relativ zum **ersten** Modul, je 0–4096 eindeutige Pfade.
- Nutze `sb_addon_core::pack` für ein klassisches, einteiliges ZIP ohne Kommentar, Verschlüsselung, Links, doppelte oder überlappende Einträge. Nur Modul-TOCs und Dateien mit Endungen `lua`, `png`, `xml`, `ttf`, `txt` oder `textile` sind erlaubt. Höchstens 4096 Einträge, 16 MiB je Datei und 64 MiB jeweils für ZIP und entpackte Daten.
- Pfade mit `/` umfassen höchstens 240 Bytes und 16 Komponenten. Verwende ASCII-Buchstaben und Ziffern, Leerzeichen, `-`, `_` oder `.`. Der Modulordner und seine gleichnamige TOC dürfen mit `!` beginnen. Keine leeren Teile, abschließenden Punkte oder Leerzeichen, Windows-Gerätenamen oder Kollisionen bei ignorierter Großschreibung.

### Zusatzaddons und Änderungen

`addons` enthält je externem Addon `folder` (eindeutiges Segment außerhalb der Paketmodule), `slug` (1–100 Zeichen aus `[a-z0-9-]`), `project` und `file` (positive 32-Bit-IDs ohne Vorzeichen) sowie `required` (Boolean). `profile.catalog` ergänzt `folder`, `name` (Text) und `description` (Übersetzung). Optional sind `requires` als Liste anderer Katalogordner und `alternative_to` als einzelner anderer Katalogordner. Exakte Schreibweise verwenden. Verweise auf sich selbst sind ungültig. Erforderliche und installierte Addons machen ihre Abhängigkeiten transitiv erforderlich. Zusatzaddons werden über CurseForge angeboten und bleiben außerhalb des ZIPs.

`notes` ist ein Array von Strings, zum Beispiel `["Anzeige korrigiert"]`. Ein leeres Array ist zulässig.

## Signiertes Release

Ergänze das Eingabeobjekt direkt um folgende Felder. Kein zusätzliches `project`-Objekt einfügen.

| Feld | Wert |
| --- | --- |
| `version` | 1–128 UTF-8-Bytes, keine Steuerzeichen, kein `@` oder äußerer Leerraum. Identisch mit jeder TOC-Version. Für geänderte Module immer eine neue Version verwenden. |
| `published` | Positive ganzzahlige Unixzeit in Sekunden. Je Server akzeptiert der Client keinen kleineren Wert als den zuletzt geprüften. |
| `committed` | Optional. Positive Unixzeit des Quellcommits in Sekunden, höchstens 8640000000000. Bei fehlendem Feld zeigt der Client die Veröffentlichungszeit an. |
| `bytes` | Länge der ZIP-Datei in Bytes, 1–67108864 |
| `sha256` | SHA-256 der exakten ZIP-Bytes als 64 kleine Hexzeichen |
| `diagnostics` | Optional für WoW. Beschreibt das separate Paket für Fehlerberichte. |

`diagnostics` enthält genau `version`, `bytes`, `sha256`, `spec` und `variable`. Die Versionsangabe entspricht dem Release. Größe und Prüfsumme beziehen sich auf das separate ZIP, dessen Prüfsumme sich von der des Hauptpakets unterscheidet. Das Profil hat `store_game: "wow"` und endet in `Interface/AddOns`. `spec.modules` enthält genau einen mit `!` beginnenden Addon-Ordner, der weder im Hauptpaket noch im Zusatzaddon-Katalog steht. `variable` ist der Lua-Bezeichner der Account-weiten `## SavedVariables:` aus der TOC. PackPilot lädt und installiert das separate Paket auf ausdrückliche Anforderung. Die Installation verwendet `.packpilot-diagnostics` als eigenen Transaktionsordner.

Serialisiere das Release einmal als JSON-String `payload`. Signiere dessen unveränderte UTF-8-Bytes mit Ed25519. Das äußere JSON enthält genau zwei Strings, `payload` und `signature`. Letzterer ist die Standard-Base64-Kodierung der 64 Signaturbytes mit Padding. Den öffentlichen Schlüssel als 32 Rohbytes in Standard-Base64 hinterlegen. Das gesamte äußere JSON darf höchstens 131072 Bytes umfassen.

```js
const payload = JSON.stringify(release);
const signature = sign(null, Buffer.from(payload, "utf8"), privateKey).toString("base64");
const body = JSON.stringify({ payload, signature });
```

Hier bezeichnet `sign` die Funktion aus `node:crypto` und `privateKey` ein bereits geladenes Ed25519-Schlüsselobjekt. Der Server liefert die unveränderte Hülle aus. Der Client prüft die Signatur vor dem Lesen des Profils. Eine erneute Serialisierung des inneren JSON kann die Signatur ungültig machen. Ein ausführbarer Rust-Test steht in [tests/profile.rs](../tests/profile.rs).

## Einladung und HTTP-Vertrag

Der Link lautet `https://updates.example/#<code>`. Verwende eine HTTPS-Origin ohne Benutzerinfo, Unterpfad oder Query. Lokal akzeptiert der Client HTTP nur für `localhost`, `127.0.0.1` und `[::1]`. Der Code besteht aus 16 kryptografisch zufälligen Bytes als 32 Hexzeichen. Der Teil hinter `#` ist ein einmaliger Zugangscode. Er enthält keinen Signaturschlüssel. Der Client trennt ihn vor dem HTTP-Aufruf ab und folgt keinen Weiterleitungen.

| Methode und Pfad | Anfrage | Erfolgsantwort |
| --- | --- | --- |
| `POST /v1/activate` | JSON `{"code":"<32 Hexzeichen>"}` | `200` mit `{"token":"<64 Hexzeichen>"}`, maximal 4096 Bytes |
| `GET /v1/latest` | `Authorization: Bearer <token>` | `200` mit der signierten JSON-Hülle |
| `GET /v1/packages/<sha256>` | Derselbe Gerätezugang, Hash ohne `.zip` | `200` mit exakt den signierten ZIP-Bytes |
| `POST /v1/reports` | Derselbe Gerätezugang und JSON `{"data":"<Base64>"}` | `201` oder `200` mit `{"id":"<64 kleine Hexzeichen>"}` |

Ein Code darf **atomar genau einmal** gegen ein neues, zufälliges 32-Byte-Gerätetoken getauscht werden. Verbrauchte Codes und gesperrte Geräte mit `401` ablehnen. Der Client speichert das Token im Systemschlüsselbund. Eine gültige Aktivierung bleibt bei vorübergehend fehlendem Manifest nutzbar. Abrufe authentifizieren und Antworten mit `Cache-Control: no-store` versehen. Weder Einladungen noch Tokens in Logs, Tickets oder Testdaten übernehmen.

### Fehlerberichte

Das optionale Addon speichert seine Variable als Lua-Tabelle mit höchstens 50 Einträgen, indiziert durch die jeweilige Berichts-ID. Die Datei liegt relativ zum WoW-Spielverzeichnis unter `WTF/Account/<Konto>/SavedVariables/<Modul>.lua`. PackPilot liest Tabellenliterale und führt kein Lua aus. Der Client zeigt den einzelnen Bericht zur Prüfung an und sendet ihn erst nach Auswahl von **Hochladen**.

Die Standard-Base64-Kodierung mit Padding unter `data` enthält genau ein UTF-8-JSON-Objekt mit diesen Feldern.

| Feld | Typ und Grenzen |
| --- | --- |
| `id` | 1–64 ASCII-Zeichen aus `[A-Za-z0-9_-]`, identisch mit dem Tabellenschlüssel |
| `kind` | `error`, `LUA_WARNING`, `ADDON_ACTION_BLOCKED` oder `ADDON_ACTION_FORBIDDEN` |
| `message`, `stack`, `addon` | Strings bis 2048, 8192 bzw. 128 UTF-8-Bytes. `message` enthält sichtbaren Text. |
| `first`, `last` | Positive Unixzeit in ganzen Sekunden bis 8640000000000. `last` ist mindestens `first`. |
| `count` | Ganzzahl von 1 bis 2147483647 |
| `context` | `character`, `realm`, `class`, `locale`, `build`, `resolution` und `version` als Strings bis je 128 UTF-8-Bytes. `level` als Ganzzahl von 0 bis 10000. `scale` als Zahl von 0 bis 100. `addons` als Array mit höchstens 256 Objekten aus `name` und `version`, je bis 128 UTF-8-Bytes. |

Der Server begrenzt die Anfragegröße, akzeptiert nur diese Felder und löscht Berichte nach 30 Tagen. Bei einer Wiederholung desselben Berichts durch dasselbe Gerät gibt er die bestehende Empfangs-ID zurück. Verwende für Tests ausschließlich fiktive Berichte. Nach einer gültigen Bestätigung merkt PackPilot sich lokal den Fingerabdruck des Eintrags und entfernt ihn bei geschlossenem Spiel, wenn er noch übereinstimmt.

### Beispiel für eine getrennte Verwaltung

Diese Endpunkte sind ein Vorschlag für deinen Dienst. Der Desktop ruft sie nie auf. Schütze sie mit separaten Publisher-Rechten.

| Methode und Pfad | Verhalten |
| --- | --- |
| `PUT /v1/packages/<sha256>` | ZIP mit `Content-Length` empfangen, Größe und Hash prüfen und privat speichern |
| `PUT /v1/latest` | Signatur und Paketverfügbarkeit prüfen, dann das Manifest atomar freischalten. Veraltete Veröffentlichungen abweisen. |
| `POST /v1/invite` | `{"label":"demo-01"}` registriert ein Gerät und liefert `{"code":"<32 Hexzeichen>"}` für den Link |
| `POST /v1/revoke` | Gleiches Label sperrt die Einladung oder das aktive Gerät |

Speichere zur Prüfung nur Hashes zufälliger Zugangsdaten. Für den Wiederabruf offener Links kann die Verwaltung zusätzlich den Code verschlüsselt ablegen und den Schlüssel getrennt verwahren. Lösche diese Kopie bei Aktivierung. Zeige aktive Tokens nie an. Ein bestätigter Ersatz muss den bisherigen Zugang und die neue Einladung in einem Schritt austauschen. Prüfe dabei die zuvor angezeigte Revision, damit ein veralteter Browser-Tab keinen neueren Zugang sperrt.
