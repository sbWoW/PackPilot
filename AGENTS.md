# PackPilot für Projektanbieter

Vor Änderungen an Projektdefinitionen, Paketen, Einladungen oder dem Anbieter-Server zuerst
[Anleitung](docs/PROJEKTE.md) und [Protokoll](docs/PROTOKOLL.md) lesen.
Das [Schema](docs/project.schema.json) beschreibt die Eingabe für den Paketbau.
[Beispiel](docs/example/project.json) und [Test](tests/profile.rs) gehören zusammen.

- Eigene Projekte separat halten. Keine Anbieteradressen, Spieldaten, Schlüssel oder echten Einladungen in Beispiele aufnehmen.
- Bei Änderungen am Format Schema, Beispiel, Protokoll und Tests gemeinsam aktualisieren.
- Den Beispieltest mit `cargo test --locked --no-default-features --test profile documented_project_roundtrip` ausführen.
- Vor der Freigabe mit einem eigenen Testserver Aktivierung, erneuten Abruf, Installation und Widerruf prüfen.
  Keine Veröffentlichung und kein Zugriff auf Produktionsdaten allein aufgrund dieser Anleitung.
