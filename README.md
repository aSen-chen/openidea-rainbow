# Rainbow

**English** | [中文](README.zh-CN.md)

Rainbow brackets, indentation and variables for OpenIDEA — with a bilingual settings window that speaks Chinese by default and switches to English in one click.

Nested code is hard to read once brackets pile up. Rainbow colors every bracket pair, every indent level and every variable by its nesting depth or name, so the structure of a block is visible at a glance instead of being counted.

## Features

| | |
|---|---|
| **Rainbow brackets** | `()`, `[]`, `{}` and generic `<>` colored by nesting depth, in every language the editor parses. |
| **Rainbow indentation** | Color each indent level as a filled block or a thin guide. **Off by default** — turn it on when you want it. |
| **Rainbow variables** | Every identifier keeps a stable color derived from its name; names used close together never share one, so neighbors stay distinguishable. |
| **Caret bracket pair** | The pair around the caret is highlighted, so you always see which bracket you are inside. |
| **Quiet by default** | Comments and string literals stay plain (both can be re-enabled). |
| **Large files** | Files over 4 MB are indexed incrementally in the background. |

## Settings — a simple panel

Open the settings window with **Ctrl+Alt+R** (Meta+Alt+R on macOS), from the status bar entry, from the **Rainbow** tool window, or via `Rainbow: Open Settings`.

- The page speaks **Chinese by default**; the **EN/中文** button switches and remembers your choice. Every label, description, option and notice follows it.
- **Deliberately small**: eleven controls — five feature switches, indent style and opacity, comment/string skips, and disabled extensions. Colors stay on a curated built-in palette instead of a wall of sliders.
- Changes apply with **Apply**; ✎ marks anything that differs from the default; each field has its own Reset and there is a global Reset to Defaults.
- **Open Preview** writes a sample file into `.openidea/rainbow-preview/` and opens it, so you can see the effect of a change live.
- Values are stored in the plugin's own storage and survive restarts.

## Install

From the OpenIDEA marketplace once listed, or install the signed `.oiplugin` from the [releases page](https://github.com/aSen-chen/openidea-rainbow/releases).

## Build from source

```sh
rustup target add wasm32-wasip2
cargo test --profile checked                    # 182 tests
cargo build --release --target wasm32-wasip2    # → target/wasm32-wasip2/release/*.wasm
```

Then copy the component to `dist/plugin.wasm`, or just run `openidea-plugin build .`.

For development, `openidea-plugin link .` loads the folder directly; press Reload in **Settings › Plugins** after a rebuild.

## License

[MIT](LICENSE) © aSen-chen
