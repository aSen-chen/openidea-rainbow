# Rainbow

Rainbow brackets, indentation, variables, lambdas and scope highlight for OpenIDEA — with a bilingual settings tool window (中文 default, one-click 中/EN switch).

Inspired by [Rainbow Brackets](https://plugins.jetbrains.com/plugin/10080-rainbow-brackets/), [Indent Rainbow](https://plugins.jetbrains.com/plugin/13308-indent-rainbow) and [Rainbow Variable](https://plugins.jetbrains.com/plugin/17748-rainbow-variable).

## Features

- **Brackets & lambdas**: `()`, `[]`, `{}`, generic `<>`, arrows (`=>`, `->`), closure pipes (`|x|`) and anonymous-function keywords colored by depth. Optional backgrounds (none / caret pair / all); Python gets bracket tints automatically.
- **Indents**: rainbow blocks or 1-column guides, current indent guide, wrong-indent highlight, ignore-line prefixes. **Off by default** — enable *彩虹缩进 / Rainbow indentation* in settings.
- **Variables**: stable per-name colors with neighbor separation, doc-comment parameter matching, optional tints.
- **Scope & blocks**: the enclosing `{}` block highlighted over its whole rows, its indents lit, or everything outside dimmed (also per-file commands).
- **Tags**: optional HTML/XML/JSX tag-name coloring.
- **Presets**: `reference`, `comfort`, `comfort-light`, `night`, `minimal`, `focus`, `intellij`, `ocean`, `forest`, `nord`, `dracula`, `catppuccin`, `gruvbox`, `solarized-light`, `colorblind`, `vivid`.
- **Large files**: windowed incremental indexing for files over 4 MB.

## Settings — Settings › 插件 › Rainbow › 设置 (Tools ▸ Rainbow ▸ 打开设置)

The settings live in a dedicated tool window (bottom), not the IDE's Settings
tree, so they can speak your language:

- **中文界面默认**；右上角 **EN/中文** 按钮一键切换并记住选择，全部界面文字（分组、
  字段标题、说明、枚举选项、按钮、通知）随语言切换。
- Changes apply with **应用 / Apply** (batched); ✎ marks values that differ from
  the built-in default; per-field 还原/Reset and a global 恢复默认/Reset to Defaults.
- **Open Preview** writes a sample file (`.openidea/rainbow-preview/`) and opens
  it, showing the current settings live (optional `project.write` permission).
- Settings persist in plugin storage and survive restarts.

Commands (Tools ▸ Rainbow): *打开设置 / Open Settings* (Ctrl+Alt+R), *刷新当前文件 / Refresh Current File*, *刷新所有编辑器 / Refresh All Editors*, *打开预览 / Open Preview*, *高亮当前作用域 / Highlight Current Scope*, *暗显作用域外 / Dim Outside Scope*, *清除作用域 / Clear Scope Highlight*, *列出调色板 / List Palettes*, *恢复默认设置 / Reset to Defaults*.

## Build

```sh
rustup target add wasm32-wasip2
cargo test --profile checked
cargo build --release --target wasm32-wasip2
```

## License

MIT, based on [openidea-rainbow-things](https://github.com/hwajin-me/openidea-rainbow-things) © hwajin.lee.
