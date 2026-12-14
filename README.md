# Rainbow 彩虹括号

[English](#english) | [中文](#中文)

<a name="english"></a>
## English

Rainbow brackets, indentation, variables, lambdas and scope highlight for OpenIDEA, with a **bilingual settings tool window** (Chinese by default, one-click 中/EN switch).

Based on [openidea-rainbow-things](https://github.com/hwajin-me/openidea-rainbow-things) by hwajin.lee.

### Features

- **Brackets & lambdas**: `()`, `[]`, `{}`, generic `<>`, arrows (`=>`, `->`), closure pipes (`|x|`), anonymous-function keywords colored by depth. Optional backgrounds (none / caret pair / all); Python gets bracket tints automatically.
- **Indents**: rainbow blocks or 1-column guides, current indent guide, wrong-indent highlight. **Off by default** — enable *Rainbow indentation* in settings.
- **Variables**: stable per-name colors with neighbor separation, doc-comment parameter matching, optional tints.
- **Scope & blocks**: highlight the enclosing `{}` block, light its indents, or dim everything outside (per-file commands, too).
- **Tags**: optional HTML/XML/JSX tag-name coloring.
- **Presets**: `reference`, `comfort`, `comfort-light`, `night`, `minimal`, `focus`, `intellij`, `ocean`, `forest`, `nord`, `dracula`, `catppuccin`, `gruvbox`, `solarized-light`, `colorblind`, `vivid`.
- **Large files**: windowed incremental indexing for files over 4 MB.

### Settings

Open the settings window via **Tools ▸ Rainbow ▸ Open Settings** (Ctrl+Alt+R), or the `Rainbow: Open Settings` command:

- The whole page speaks **Chinese by default**; the **EN/中文** button in its toolbar switches and remembers the language (labels, descriptions, options, buttons and notices).
- Changes apply with **Apply**; ✎ marks values that differ from the default; per-field Reset and a global Reset to Defaults are included.
- **Open Preview** writes a sample file and opens it with the current settings applied.
- Values persist in plugin storage across restarts.

### Build

```sh
rustup target add wasm32-wasip2
cargo test --profile checked
cargo build --release --target wasm32-wasip2
```

### License

MIT — see [LICENSE](LICENSE).

<a name="中文"></a>
## 中文

OpenIDEA 的彩虹括号、彩虹缩进、彩虹变量、箭头与作用域高亮插件，带**双语设置工具窗口**（默认中文，一键中/EN 切换）。

基于 hwajin.lee 的 [openidea-rainbow-things](https://github.com/hwajin-me/openidea-rainbow-things) 复刻改造。

### 功能

- **括号与匿名函数**：`()`、`[]`、`{}`、泛型 `<>`、箭头（`=>`、`->`）、闭包竖线（`|x|`）、匿名函数关键字按嵌套深度着色；可选背景（无/光标括号对/全部）；Python 自动改用底色。
- **缩进**：彩虹色块或单列细线、当前缩进线、错误缩进高亮。**默认关闭**——在设置中开启「彩虹缩进」。
- **变量**：按名字稳定配色，邻近变量强制不同色，文档注释参数联动，可选背景。
- **作用域与块**：高亮光标所在的 `{}` 块整行、点亮块内缩进、或把块外内容调暗（也可按文件用命令切换）。
- **标签**：可选的 HTML/XML/JSX 标签名着色。
- **预设**：`reference`、`comfort`、`comfort-light`、`night`、`minimal`、`focus`、`intellij`、`ocean`、`forest`、`nord`、`dracula`、`catppuccin`、`gruvbox`、`solarized-light`、`colorblind`、`vivid`。
- **超大文件**：超过 4 MB 的文件用窗口化增量索引。

### 设置

通过 **工具 ▸ Rainbow ▸ 打开设置**（Ctrl+Alt+R）或命令 `Rainbow: Open Settings` 打开设置窗口：

- 整个页面**默认中文**；工具栏的 **EN/中文** 按钮一键切换并记住语言（标题、说明、选项、按钮、通知全部跟随）。
- 修改后点「应用」生效；✎ 标记与默认值不同的项；支持单字段「还原」与全局「恢复默认设置」。
- 「打开预览」会写入示例文件并用当前设置打开，实时查看效果。
- 所有设置存在插件侧存储中，重启后保留。

### 构建

```sh
rustup target add wasm32-wasip2
cargo test --profile checked
cargo build --release --target wasm32-wasip2
```

### 许可证

MIT — 见 [LICENSE](LICENSE)。
