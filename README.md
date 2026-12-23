# Monstermalspiel

Ein Malspiel für Kinder: Jeder malt einen Teil des Monsters auf ein gefaltetes Blatt, ohne die anderen Teile zu sehen.

Die App ist eine PWA in Rust (Canvas und WebAssembly) für iPhone und iPad. Zum Installieren die Seite in Safari öffnen und über das Teilen-Menü "Zum Home-Bildschirm" wählen.

## Entwicklung

```sh
cargo test
scripts/build.sh
python3 -m http.server --directory dist
```

`scripts/build.sh` braucht das Rust-Target `wasm32-unknown-unknown` und installiert beim ersten Lauf `wasm-bindgen-cli` nach `.tools/`. Jeder Push auf `master` testet, baut und veröffentlicht die App über GitHub Pages.

## Farbmodell

Jeder Strich ist eine zusammenhängende nasse Schicht. Beim Absetzen trocknet sie nach der Kubelka-Munk-Theorie auf die Farbe darunter, gerechnet in 8 Spektralbändern statt in RGB. Die Spektraldaten in `src/bands.rs` stammen aus [spectral.js](https://github.com/rvanwijnen/spectral.js) (MIT, siehe `licenses/spectral.js.txt`) und werden mit `scripts/derive_pigment_bands.py` erzeugt.
