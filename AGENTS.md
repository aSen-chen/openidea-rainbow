# Agent instructions

Rust WASM plugin (`wasm32-wasip2`) for OpenIDEA: rainbow brackets, indents, variables, lambdas.
Forked from hwajin-me/openidea-rainbow-things; settings moved from declarative
schema pages to a bilingual in-plugin tool window (see `web/index.html`).

## Layout
- `src/lib.rs`: plugin entry, settings cache, file bookkeeping.
- `src/publish.rs`: publishing styled decorations; `src/marks.rs`: syntax marks for host requests.
- `src/events.rs`: event handling (caret, document, file/project lifecycle) and background indexing.
- `src/commands.rs`: command dispatch, previews and scope toggles.
- `src/state.rs`: per-file state, scanning and huge-file window construction.
- `src/settings.rs`: `Settings::load`, per-language `kinds_for`; `settings/read.rs` reads the
  plugin's own persisted settings (`raw_setting` via storage, lang default zh, indents off),
  `settings/languages.rs` the extensions.
- `src/scanner/`: language rules and scanners (unchanged from upstream).
- `src/render.rs`: styled decorations (static items, caret/scope/indent items).
- `src/panel.rs`: the settings tool window (`Views` export): state push, `save-settings` op,
  language switch, preview samples, notifications.
- `web/index.html`: the bilingual settings page (zh default, 中/EN button).
- `src/palette.rs`, `src/presets.rs`: palettes, presets.
- `src/tests/`: shared `helpers.rs` and area files; `mod.rs` includes area files.

## Rules
- Settings persist in plugin storage (`settings` key) as a JSON map, read through
  `settings::read::raw_setting`; never write `host::setting`.
- Keep `plugin.toml` and `Cargo.toml` versions equal; add a CHANGELOG entry.
- Default `lang` is `zh`; the 中/EN button toggles and persists it.
- Rainbow indentation (`indents`) defaults to off.

## Checks
```sh
export PATH="$HOME/.cargo/bin:$PATH"   # rustup toolchain, not Homebrew
cargo test --profile checked   # release speed + overflow checks (CI uses this)
cargo build --release --target wasm32-wasip2   # no warnings
```

## Git hooks
Run `git config core.hooksPath .githooks` once per clone.

## Release
Bump versions, update CHANGELOG, push, then push a `vX.Y.Z` tag: `.github/workflows/release.yml`
builds, signs (publisher `asen-chen`) and publishes the `.oiplugin`.
