# Rainbow 彩虹括号

[English](#english) | [中文](#中文)

<a name="english"></a>
## English

**Rainbow brackets, indentation and variables for OpenIDEA** — with a bilingual settings window that speaks Chinese by default and switches to English in one click.

Nested code is hard to read once brackets pile up. Rainbow colors every bracket pair, every indent level and every variable by its nesting depth or name, so the structure of a block is visible at a glance instead of being counted.

### Features

| | |
|---|---|
| **Rainbow brackets** | `()`, `[]`, `{}` and generic `<>` colored by nesting depth, in every language the editor parses. |
| **Rainbow indentation** | Color each indent level as a filled block or a thin guide. **Off by default** — turn it on when you want it. |
| **Rainbow variables** | Every identifier keeps a stable color derived from its name; names used close together never share one, so neighbors stay distinguishable. |
| **Caret bracket pair** | The pair around the caret is highlighted, so you always see which bracket you are inside. |
| **Quiet by default** | Comments and string literals stay plain (both can be re-enabled). |
| **Large files** | Files over 4 MB are indexed incrementally in the background. |

### Settings — a simple panel

Open the settings window with **Ctrl+Alt+R** (Meta+Alt+R on macOS), from the status bar entry, from the **Rainbow** tool window, or via `Rainbow: Open Settings`.

- The page speaks **Chinese by default**; the **EN/中文** button switches and remembers your choice. Every label, description, option and notice follows it.
- **Deliberately small**: eleven controls — five feature switches, indent style and opacity, comment/string skips, and disabled extensions. Colors stay on a curated built-in palette instead of a wall of sliders.
- Changes apply with **Apply**; ✎ marks anything that differs from the default; each field has its own Reset and there is a global Reset to Defaults.
- **Open Preview** writes a sample file into `.openidea/rainbow-preview/` and opens it, so you can see the effect of a change live.
- Values are stored in the plugin's own storage and survive restarts.

### Install

From the OpenIDEA marketplace once listed, or install the signed `.oiplugin` from the [releases page](https://github.com/aSen-chen/openidea-rainbow/releases).

### Build from source

```sh
rustup target add wasm32-wasip2
cargo test --profile checked                    # 182 tests
cargo build --release --target wasm32-wasip2    # → target/wasm32-wasip2/release/*.wasm
```

Then copy the component to `dist/plugin.wasm`, or just run `openidea-plugin build .`.

For development, `openidea-plugin link .` loads the folder directly; press Reload in **Settings › Plugins** after a rebuild.

### License

[MIT](LICENSE) © aSen-chen

<a name="中文"></a>
## 中文

**OpenIDEA 的彩虹括号、彩虹缩进与彩虹变量插件** —— 带一个默认中文、一键切英文的双语设置窗口。

嵌套一深，括号就数不清了。这个插件按嵌套深度给每一对括号上色、按层级给缩进上色、按名字给变量上色，让代码块的结构一眼可见，而不是靠数括号。

### 功能

| | |
|---|---|
| **彩虹括号** | `()`、`[]`、`{}`、泛型 `<>` 按嵌套深度着色，编辑器能解析的语言全覆盖。 |
| **彩虹缩进** | 把每级缩进涂成色块或细色线。**默认关闭**，需要时再打开。 |
| **彩虹变量** | 每个标识符按名字获得稳定颜色；相邻使用的名字强制不同色，一眼分得清。 |
| **光标括号对** | 光标旁的成对括号会高亮，随时知道自己处在哪一层。 |
| **默认安静** | 注释与字符串不着色（两者都可重新开启）。 |
| **超大文件** | 超过 4 MB 的文件在后台增量索引，不卡编辑器。 |

### 设置 —— 一个简单的面板

用 **Ctrl+Alt+R**（macOS 为 Meta+Alt+R）、状态栏入口、**彩虹括号**工具窗口，或命令 `Rainbow: Open Settings` 打开。

- 页面**默认中文**；点 **EN/中文** 一键切换并记住选择，标题、说明、选项、按钮、通知全部跟随。
- **刻意做小**：只有 11 项设置——5 个功能开关、缩进样式与不透明度、跳过注释/字符串、停用扩展名。配色用一套精选的内置色板，而不是给你一整墙滑杆。
- 改完点「应用」生效；✎ 标记与默认值不同的项；每项可单独「还原」，也有全局「恢复默认设置」。
- **打开预览**会把示例文件写进 `.openidea/rainbow-preview/` 并打开，改设置能立刻看到效果。
- 所有设置存在插件自己的存储里，重启后保留。

### 安装

插件市场上架后可直接安装；也可以从 [Releases 页面](https://github.com/aSen-chen/openidea-rainbow/releases) 下载签名好的 `.oiplugin` 本地安装。

### 从源码构建

```sh
rustup target add wasm32-wasip2
cargo test --profile checked                    # 182 个测试
cargo build --release --target wasm32-wasip2    # → target/wasm32-wasip2/release/*.wasm
```

然后把产物复制到 `dist/plugin.wasm`，或者直接跑 `openidea-plugin build .`。

开发时用 `openidea-plugin link .` 直接加载目录，改完在 **设置 › 插件** 里点 Reload 即可。

### 许可证

[MIT](LICENSE) © aSen-chen
