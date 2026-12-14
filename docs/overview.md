# Rainbow

Rainbow brackets, indentation and variables for OpenIDEA — with a bilingual settings tool window (中文 default, one-click 中/EN switch).

Inspired by [Rainbow Brackets](https://plugins.jetbrains.com/plugin/10080-rainbow-brackets/), [Indent Rainbow](https://plugins.jetbrains.com/plugin/13308-indent-rainbow) and [Rainbow Variable](https://plugins.jetbrains.com/plugin/17748-rainbow-variable).

## Features

- **Brackets**: `()`, `[]`, `{}` and generic `<>` colored by nesting depth, in every language the editor parses. Python gets bracket tints automatically.
- **Indents**: rainbow blocks or thin guides. **Off by default** — enable *彩虹缩进 / Rainbow indentation* in settings.
- **Variables**: stable per-name colors with neighbor separation.
- **Caret pair**: the bracket pair next to the caret highlighted.
- Comments and string literals stay plain (each can be re-enabled); files over 4 MB are indexed incrementally.

## Settings — Tools ▸ Rainbow ▸ 打开设置 (Ctrl+Alt+R)

The settings live in a dedicated tool window (bottom), not the IDE's Settings
tree, so they can speak your language:

- **中文界面默认**；右上角 **EN/中文** 按钮一键切换并记住选择。
- **刻意简单**：仅 11 项设置——彩虹括号、彩虹缩进（默认关）、缩进样式与不透明度、
  彩虹变量、光标括号对高亮、跳过注释/字符串、停用扩展名。配色固定使用内置默认值。
- Changes apply with **应用 / Apply**; ✎ marks values that differ from
  the built-in default; per-field 还原/Reset and a global 恢复默认/Reset to Defaults.
- **Open Preview** writes a sample file (`.openidea/rainbow-preview/`) and opens
  it, showing the current settings live (optional `project.write` permission).
- Settings persist in plugin storage and survive restarts.

Commands (Tools ▸ Rainbow): *打开设置 / Open Settings* (Ctrl+Alt+R), *刷新当前文件 / Refresh Current File*, *刷新所有编辑器 / Refresh All Editors*, *打开预览 / Open Preview*, *恢复默认设置 / Reset to Defaults*.

## Build

```sh
rustup target add wasm32-wasip2
cargo test --profile checked
cargo build --release --target wasm32-wasip2
```

## License

MIT, based on [openidea-rainbow-things](https://github.com/hwajin-me/openidea-rainbow-things) © hwajin.lee.
