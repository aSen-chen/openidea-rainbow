# Rainbow 彩虹括号

[English](#english) | [中文](#中文)

<a name="english"></a>
## English

Rainbow brackets, indentation and variables for OpenIDEA, with a **bilingual settings tool window** (Chinese by default, one-click 中/EN switch).

Based on [openidea-rainbow-things](https://github.com/hwajin-me/openidea-rainbow-things) by hwajin.lee, **simplified by design**.

### Features

- **Brackets**: `()`, `[]`, `{}` and generic `<>` colored by nesting depth. Python gets bracket tints automatically.
- **Indents**: rainbow blocks or thin guides. **Off by default** — enable *Rainbow indentation* in settings.
- **Variables**: stable per-name colors with neighbor separation.
- **Caret pair**: the bracket pair next to the caret highlighted.
- Comments and string literals stay plain (each can be re-enabled); files over 4 MB are indexed incrementally.

### Settings — a simple panel

Open the settings window via **Tools ▸ Rainbow ▸ Open Settings** (Ctrl+Alt+R):

- The whole page speaks **Chinese by default**; the **EN/中文** button switches and remembers the language.
- Deliberately **simple**: eleven controls — five feature switches, indent style/opacity, comment/string skips, disabled extensions. Colors and advanced tuning keep the built-in reference defaults on purpose.
- Changes apply with **Apply**; ✎ marks values that differ from the default; per-field Reset and a global Reset to Defaults are included.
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

OpenIDEA 的彩虹括号、彩虹缩进、彩虹变量插件，带**双语设置工具窗口**（默认中文，一键中/EN 切换）。

基于 hwajin.lee 的 [openidea-rainbow-things](https://github.com/hwajin-me/openidea-rainbow-things) 复刻改造，**刻意做减法**。

### 功能

- **括号**：`()`、`[]`、`{}`、泛型 `<>` 按嵌套深度着色；Python 自动改用底色。
- **缩进**：彩虹色块或细色线。**默认关闭**——在设置中开启「彩虹缩进」。
- **变量**：按名字稳定配色，邻近变量不同色。
- **光标括号对**：高亮光标旁的成对括号。
- 注释与字符串不着色（均可重新开启）；超过 4 MB 的文件增量索引。

### 设置 — 简单面板

通过 **工具 ▸ Rainbow ▸ 打开设置**（Ctrl+Alt+R）打开设置窗口：

- 整个页面**默认中文**；**EN/中文** 按钮一键切换并记住语言。
- **刻意简单**：仅 11 项设置——5 个功能开关、缩进样式与不透明度、注释/字符串跳过、停用扩展名。配色固定使用内置默认值，不做暴露。
- 修改后点「应用」生效；✎ 标记与默认值不同的项；支持单字段「还原」与全局「恢复默认设置」。
- 所有设置存插件侧存储，重启后保留。

### 构建

```sh
rustup target add wasm32-wasip2
cargo test --profile checked
cargo build --release --target wasm32-wasip2
```

### 许可证

MIT — 见 [LICENSE](LICENSE)。
