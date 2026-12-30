# Drittanbieter in PackPilot

Die folgenden Komponenten behalten ihre eigenen Lizenzbedingungen.

- Die Icons der Oberfläche stammen aus Lucide und enthalten Teile von Feather. Die [Lizenzhinweise zu ISC und MIT](ui/icons/LICENSE) liegen dem Projekt bei.
- Die angepassten Schriftschnitte von Sofia Sans Semi Condensed stehen unter der [SIL Open Font License 1.1](ui/OFL-SofiaSansSemiCondensed.txt). Die [Änderungen](ui/CHANGES.txt) betreffen die Zifferndarstellung.
- Die Windows-Ausgabe enthält Microsofts WebView2Loader.dll. Für die Weitergabe gelten die [Bedingungen des Microsoft Edge WebView2 SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/).

## Bibliotheken

Die genauen Versionen der Rust-Bibliotheken stehen in [Cargo.lock](https://github.com/sbWoW/PackPilot/blob/main/Cargo.lock). Die zugehörigen Quellpakete mit Lizenzhinweisen sind über crates.io erhältlich. Mit `cargo vendor --locked` im Quellverzeichnis der jeweiligen PackPilot-Version lassen sich die Quellen herunterladen.

Die folgenden unverändert verwendeten Rust-Pakete stehen unter der [Mozilla Public License 2.0](https://www.mozilla.org/MPL/2.0/). Die Links führen zum Quellcode der jeweiligen Version.

- [cssparser 0.38.0](https://docs.rs/crate/cssparser/0.38.0/source/)
- [cssparser-macros 0.7.1](https://docs.rs/crate/cssparser-macros/0.7.1/source/)
- [dtoa-short 0.3.5](https://docs.rs/crate/dtoa-short/0.3.5/source/)
- [option-ext 0.2.0](https://docs.rs/crate/option-ext/0.2.0/source/)
- [selectors 0.41.0](https://docs.rs/crate/selectors/0.41.0/source/)
