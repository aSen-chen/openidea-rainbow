//! The bilingual settings tool window: a `Views` export whose page
//! (`web/index.html`) edits the plugin's own persisted settings, switches
//! the UI language (中文 default) and previews the effect.
//!
//! Protocol (JSON over view messages, same shape as MyBatis Log):
//! - page → plugin: `refresh`, `save-settings {key: value, …}`,
//!   `save-lang {lang}`, `reset-defaults`, `preview {lang}`, `open-external`
//! - plugin → page: `state {lang, settings}`, `notice {message, kind}`

use openidea_plugin::views::{Body, View, ViewEvent, Viewport, Views};
use openidea_plugin::{Error, host, Invocation, NotificationLevel};

use crate::settings::read;
use crate::RainbowThings;

/// One editable setting: storage key, en/zh titles, en/zh descriptions,
/// value kind (for page-side rendering), optional enum options, and bounds
/// for numbers.
pub(crate) struct Field {
    pub(crate) key: &'static str,
    pub(crate) en: &'static str,
    pub(crate) zh: &'static str,
    pub(crate) desc_en: &'static str,
    pub(crate) desc_zh: &'static str,
    pub(crate) kind: Kind,
}

pub(crate) enum Kind {
    Bool,
    Number { min: f64, max: f64, integer: bool },
    Text,
    Color,
    Enum(&'static [&'static str]),
}

impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Kind::Bool => "bool",
            Kind::Number { .. } => "number",
            Kind::Text => "text",
            Kind::Color => "color",
            Kind::Enum(_) => "enum",
        }
    }
    fn options(&self) -> &'static [&'static str] {
        match self {
            Kind::Enum(o) => o,
            _ => &[],
        }
    }
    fn bounds(&self) -> (f64, f64, bool) {
        match self {
            Kind::Number { min, max, integer } => (*min, *max, *integer),
            _ => (0.0, 0.0, false),
        }
    }
}

macro_rules! b {
    ($key:literal, $en:literal, $zh:literal, $de:literal, $dz:literal) => {
        Field { key: $key, en: $en, zh: $zh, desc_en: $de, desc_zh: $dz, kind: Kind::Bool }
    };
}
macro_rules! n {
    ($key:literal, $en:literal, $zh:literal, $de:literal, $dz:literal, $min:literal, $max:literal) => {
        Field {
            key: $key,
            en: $en,
            zh: $zh,
            desc_en: $de,
            desc_zh: $dz,
            kind: Kind::Number { min: $min, max: $max, integer: true },
        }
    };
}
macro_rules! t {
    ($key:literal, $en:literal, $zh:literal, $de:literal, $dz:literal) => {
        Field { key: $key, en: $en, zh: $zh, desc_en: $de, desc_zh: $dz, kind: Kind::Text }
    };
}
macro_rules! c {
    ($key:literal, $en:literal, $zh:literal, $de:literal, $dz:literal) => {
        Field { key: $key, en: $en, zh: $zh, desc_en: $de, desc_zh: $dz, kind: Kind::Color }
    };
}
macro_rules! e {
    ($key:literal, $en:literal, $zh:literal, $de:literal, $dz:literal, [$($o:literal),+ $(,)?]) => {
        Field {
            key: $key,
            en: $en,
            zh: $zh,
            desc_en: $de,
            desc_zh: $dz,
            kind: Kind::Enum(&[$($o),+]),
        }
    };
    ($key:literal, $en:literal, $zh:literal, $de:literal, $dz:literal, $opts:expr) => {
        Field {
            key: $key,
            en: $en,
            zh: $zh,
            desc_en: $de,
            desc_zh: $dz,
            kind: Kind::Enum($opts),
        }
    };
}

/// Every palette name the color pickers offer (upstream `palette::names()` order).
const PALETTES: &[&str] = &[
    "inherit",
    "classic",
    "jetbrains",
    "rainbow-brackets",
    "rainbow-brackets-light",
    "vscode",
    "pastel",
    "vivid",
    "neon",
    "ocean",
    "sunset",
    "forest",
    "nord",
    "dracula",
    "solarized",
    "catppuccin",
    "gruvbox",
    "indent-rainbow",
    "indent-rainbow-pastel",
    "light",
    "soft",
    "soft-variables",
    "soft-light",
    "night",
    "okabe-ito",
    "monochrome",
    "indent-soft",
    "generated",
    "custom",
    "variables",
];

/// The settings fields in page order (groups are declared page-side).
pub(crate) const FIELDS: &[Field] = &[
    // 1. Style
    e!("preset", "Preset", "预设", "Starting point for every setting below.", "下面所有设置的起点。",
        ["none", "reference", "comfort", "comfort-light", "night", "minimal", "focus", "intellij", "ocean", "forest",
         "nord", "dracula", "catppuccin", "gruvbox", "solarized-light", "colorblind", "vivid"]),
    e!("palette", "Color palette", "主调色板", "Main colors for brackets, indents and variables.", "括号、缩进与变量用的主色板。",
        ["classic", "jetbrains", "rainbow-brackets", "rainbow-brackets-light", "vscode", "pastel", "vivid", "neon",
         "ocean", "sunset", "forest", "nord", "dracula", "solarized", "catppuccin", "gruvbox", "indent-rainbow",
         "indent-rainbow-pastel", "light", "soft", "soft-variables", "soft-light", "night", "okabe-ito", "monochrome",
         "indent-soft", "generated", "custom", "variables"]),
    // 2. Features
    b!("brackets", "Rainbow brackets", "彩虹括号", "Color (), [], {} and <> by nesting depth.", "按嵌套深度为 ()、[]、{}、<> 着色。"),
    b!("indents", "Rainbow indentation", "彩虹缩进", "Tint each indentation level of leading whitespace.", "为每级缩进的行首空白着色。"),
    e!("indentsReach", "Indent highlight", "缩进高亮范围", "selected: the caret's block · related: every block around the caret · all: every line equally.",
        "selected：光标所在块 · related：光标周围的块 · all：所有行。",
        ["selected", "related", "all"]),
    b!("variables", "Rainbow variables", "彩虹变量", "Give each identifier a stable color from its name.", "按名字为每个标识符分配稳定颜色。"),
    b!("caretMatch", "Highlight bracket pair at caret", "高亮光标处括号对", "Highlight the bracket pair next to the caret.", "高亮光标旁的成对括号。"),
    b!("tagNames", "Rainbow tag names", "彩虹标签名", "Color HTML/XML tag names by nesting depth.", "按嵌套深度为 HTML/XML 标签名着色。"),
    // 3. Colors
    t!("customColors", "Custom colors", "自定义颜色", "Comma-separated #rrggbb colors used when a palette is 'custom'.", "调色板选 custom 时使用的颜色，逗号分隔 #rrggbb。"),
    n!("colors", "Depth colors", "层级颜色数", "Distinct colors for nesting levels (default 5).", "嵌套层级的颜色数量（默认 5）。", 1.0, 32.0),
    n!("lightThemeDarken", "Light theme darkening %", "浅色主题加深 %", "Colors are darkened by this much on light themes.", "浅色主题下颜色加深的百分比。", 0.0, 90.0),
    e!("generatorHue", "Generated hue", "生成色相", "How levels past the palette are colored.", "超出调色板的层级如何取色。",
        ["palette", "random", "red", "orange", "yellow", "green", "blue", "purple", "pink", "monochrome"]),
    e!("generatorLuminosity", "Generated luminosity", "生成亮度", "Brightness of generated colors.", "生成颜色的亮度。",
        ["auto", "bright", "light", "dark", "random"]),
    e!("bracketsPalette", "Bracket palette", "括号调色板", "Colors for brackets; inherit uses the main palette.", "括号用色；inherit 表示跟随主调色板。", PALETTES),
    e!("indentsPalette", "Indent palette", "缩进调色板", "Colors for indentation; inherit uses the main palette.", "缩进用色；inherit 表示跟随主调色板。", PALETTES),
    e!("variablesPalette", "Variable palette", "变量调色板", "Colors for variables; inherit uses the main palette.", "变量用色；inherit 表示跟随主调色板。", PALETTES),
    e!("roundBracketsPalette", "() palette", "() 调色板", "Own colors for ().", "圆括号专用配色。", PALETTES),
    e!("squareBracketsPalette", "[] palette", "[] 调色板", "Own colors for [].", "方括号专用配色。", PALETTES),
    e!("curlyBracketsPalette", "{} palette", "{} 调色板", "Own colors for {}.", "花括号专用配色。", PALETTES),
    e!("angleBracketsPalette", "<> palette", "<> 调色板", "Own colors for <>.", "尖括号专用配色。", PALETTES),
    // 4. Bracket kinds
    b!("roundBrackets", "Color ( )", "圆括号 ( )", "Rainbow round brackets.", "为圆括号着色。"),
    b!("squareBrackets", "Color [ ]", "方括号 [ ]", "Rainbow square brackets.", "为方括号着色。"),
    b!("curlyBrackets", "Color { }", "花括号 { }", "Rainbow curly braces.", "为花括号着色。"),
    b!("angleBrackets", "Color < >", "尖括号 < >", "Rainbow angle brackets.", "为尖括号着色。"),
    e!("angleBracketsMode", "Angle detection", "尖括号识别", "generics: only type-parameter lists like Vec<T>; all: every < > pair.", "generics：仅泛型列表如 Vec<T>；all：所有成对尖括号。",
        ["generics", "all"]),
    b!("bracketDepthPerKind", "Depth per kind", "按括号种类计深度", "Each kind counts its own nesting.", "每种括号单独计算嵌套深度。"),
    b!("bracketsSkipFirstLevel", "Skip first level", "跳过最外层", "Leave the outermost brackets uncolored.", "最外层括号不着色。"),
    // 5. Arrows & lambdas
    b!("arrows", "Rainbow arrows", "彩虹箭头", "Color =>, -> and match arms by depth.", "按深度为 =>、-> 与 match 分支着色。"),
    t!("arrowTokens", "Arrow tokens", "箭头符号", "auto picks by language, or list tokens like =>, ->.", "auto 按语言选择，或列出符号如 =>, ->。"),
    b!("anonymousFunctions", "Rainbow lambdas", "彩虹匿名函数", "Color anonymous function keywords and closure pipes.", "为匿名函数关键字与闭包竖线着色。"),
    // 6. Backgrounds
    n!("bracketTintOpacity", "Bracket tint %", "括号底色 %", "Tint where the editor shows no plugin text colors (Python, huge files).", "编辑器文字色不可用时（Python、超大文件）的底色浓度。", 5.0, 100.0),
    n!("bracketBackgroundOpacity", "Bracket background %", "括号背景 %", "Strength of the bracket background with 'all'.", "背景模式为 all 时括号背景的浓度。", 1.0, 100.0),
    e!("bracketBackgroundMode", "Bracket background", "括号背景模式", "none / selected: the caret pair / all: every bracket.", "none：无 · selected：光标括号对 · all：全部括号。",
        ["none", "selected", "all"]),
    b!("highlightUnmatched", "Highlight unmatched", "高亮未闭合括号", "Brackets without a partner use the unmatched color.", "没有配对的括号使用未闭合颜色。"),
    c!("unmatchedColor", "Unmatched color", "未闭合颜色", "#rrggbb color for unmatched brackets.", "未闭合括号的 #rrggbb 颜色。"),
    // 7. Caret pair
    e!("caretMatchStyle", "Caret pair style", "光标括号对样式", "tint: bracket-colored background; inverse: swapped colors.", "tint：括号色背景；inverse：反转颜色。",
        ["inverse", "tint"]),
    n!("caretMatchOpacity", "Caret pair tint %", "光标括号对底色 %", "Background strength of the tint style.", "tint 样式的背景浓度。", 5.0, 100.0),
    c!("caretMatchTextColor", "Caret pair text", "光标括号对文字色", "'auto' picks black or white for contrast, or #rrggbb.", "auto 自动取黑或白，也可填 #rrggbb。"),
    // 8. Scope
    b!("scopeHighlight", "Highlight block", "高亮所在块", "Tint every row of the block around the caret.", "为光标所在块的每一行着色。"),
    b!("scopeIndent", "Light block indents", "点亮块内缩进", "Light the whole indentation of every row in the block.", "点亮块内每一行的缩进。"),
    b!("scopeRestrain", "Dim outside block", "暗显块外代码", "Dim everything outside the block.", "将块外的内容调暗。"),
    e!("scopeTarget", "Scope target", "作用域目标", "block: the enclosing { }; bracket: the innermost pair.", "block：所在 { } 块；bracket：最内层括号对。",
        ["block", "bracket"]),
    n!("scopeOpacity", "Scope background %", "作用域背景 %", "Strength of the block background tint.", "块背景色的浓度。", 1.0, 100.0),
    n!("scopeRestrainStrength", "Dim strength %", "暗显强度 %", "Opacity of the dimming color outside the block.", "块外暗显颜色的不透明度。", 5.0, 100.0),
    c!("scopeRestrainColor", "Dim color", "暗显颜色", "Color drawn over text outside the block.", "覆盖块外文字的颜色。"),
    b!("scopeClearOnEdit", "Clear scope on edit", "编辑时清除作用域", "Clear a command-toggled scope when the file is edited.", "编辑文件时自动清除命令切换的作用域。"),
    // 9. Blocks
    e!("blockFill", "Block fill", "块填充", "Tint inside { } blocks with the block's depth color.", "用块的层级色填充 { } 内部。",
        ["none", "current", "all"]),
    n!("blockFillOpacity", "Block fill %", "块填充浓度 %", "Strength of the fill (kept faint).", "块填充的浓度（保持淡雅）。", 1.0, 20.0),
    b!("blockSkipTopLevel", "Skip top-level blocks", "跳过顶层块", "No fill for top-level blocks.", "顶层块不填充。"),
    // 10. Indent look
    n!("indentGuideOpacity", "Caret block strength %", "光标块强度 %", "Strength of the caret's block color.", "光标所在块颜色的强度。", 1.0, 100.0),
    e!("indentGuideColor", "Caret block color", "光标块颜色", "bracket: the block's bracket color · indent: the level's indent color.", "bracket：块的括号色 · indent：层级的缩进色。",
        ["bracket", "indent"]),
    b!("indentBaseTint", "Rainbow on every indent", "所有缩进保持淡彩虹", "A faint rainbow on every indent; caret blocks are stronger.", "所有缩进保持淡彩虹，光标块更醒目。"),
    b!("indentGuideFade", "Fade outer blocks", "外层渐淡", "In related mode, outer blocks are fainter.", "related 模式下越外层越淡。"),
    e!("indentStyle", "Indent style", "缩进样式", "line: thin colored guides · block: filled blocks.", "line：细色线 · block：色块填充。",
        ["line", "block"]),
    n!("indentOpacity", "Indent opacity %", "缩进不透明度 %", "0 = use the preset's value.", "0 表示沿用预设值。", 0.0, 100.0),
    e!("indentCurrentStyle", "Caret indent block", "光标缩进块", "guide: one-column line · full: the whole indent · off: none.", "guide：单列线 · full：整段缩进 · off：无。",
        ["off", "guide", "full"]),
    n!("indentCurrentOpacity", "Caret indent opacity %", "光标缩进不透明度 %", "0 = use the preset's value.", "0 表示沿用预设值。", 0.0, 100.0),
    // 11. Indent width
    b!("indentWidthAuto", "Detect indent width", "自动检测缩进宽度", "Use each file's own indent unit (2, 4, …).", "使用文件自身的缩进单位（2、4…）。"),
    n!("indentWidth", "Indent width (spaces)", "缩进宽度（空格）", "How many spaces form one level.", "多少个空格构成一级缩进。", 1.0, 16.0),
    t!("indentIgnoreLinesStartingWith", "Ignore lines starting with", "忽略起始为…的行", "Comma-separated prefixes with no indent color.", "逗号分隔的前缀，这些行不着缩进色。"),
    // 12. Broken indentation
    b!("indentErrorHighlight", "Highlight broken indentation", "高亮错误缩进", "Leading spaces that do not fill a level use the error color.", "未能填满一级的行首空格用错误色。"),
    c!("indentErrorColor", "Broken indentation color", "错误缩进颜色", "#rrggbb color for partial indentation.", "部分缩进的 #rrggbb 颜色。"),
    n!("indentErrorOpacity", "Wrong-indent opacity %", "错误缩进不透明度 %", "0 = same as indent opacity (at least 40).", "0 表示与缩进不透明度相同（至少 40）。", 0.0, 100.0),
    // 13. Variable coloring
    e!("variablesColorMode", "Color mode", "着色模式", "distinct: per-name hues · palette: hashed into the palette.", "distinct：每个名字独立色相 · palette：散列到调色板。",
        ["distinct", "palette"]),
    n!("variablesColors", "Variable colors", "变量颜色数", "How many palette colors names spread over.", "变量名分布到的颜色数量。", 1.0, 64.0),
    b!("variablesNeighborDistinct", "Distinct nearby variables", "邻近变量不同色", "Names used close together never share a color.", "邻近使用的名字永不共色。"),
    n!("variablesNeighborLines", "Neighbor distance (lines)", "邻近判定行数", "Within this many lines counts as neighbors (0 = same line).", "多少行内算邻近（0 表示同一行）。", 0.0, 50.0),
    e!("variablesBackgroundMode", "Variable backgrounds", "变量背景", "none / selected: the caret's variable / all.", "none：无 · selected：光标处变量 · all：全部。",
        ["none", "selected", "all"]),
    // 14. Variable skips
    n!("variablesMinLength", "Minimum name length", "最小名字长度", "Shorter names stay uncolored.", "更短的名字不着色。", 1.0, 32.0),
    b!("variablesSkipKeywords", "Skip keywords", "跳过关键字", "Keywords and primitive types stay uncolored.", "关键字与基本类型不着色。"),
    b!("variablesSkipCapitalized", "Skip capitalized", "跳过大写开头", "Type-like names (String, MyClass) stay uncolored.", "类型风格的名字（String、MyClass）不着色。"),
    b!("variablesSkipCalls", "Skip functions", "跳过函数名", "Names followed by ( or ! stay uncolored.", "后跟 ( 或 ! 的名字不着色。"),
    b!("variablesSkipTypes", "Skip type names", "跳过类型名", "Leave type names to the theme.", "类型名交给主题着色。"),
    // 15. Doc comments
    b!("variablesDocParams", "Color doc parameters", "注释参数着色", "Color @param names in doc comments.", "为文档注释中的 @param 名着色。"),
    n!("variablesDocTint", "Doc parameter tint %", "注释参数底色 %", "Background behind parameter names in doc comments.", "文档注释参数名的背景浓度。", 0.0, 100.0),
    // 16. Avoid colors
    t!("variablesAvoidColors", "Colors variables avoid", "变量避让颜色", "Theme colors variable colors keep away from.", "变量颜色避让的主题色。"),
    n!("variablesAvoidHue", "Minimum hue distance", "最小色相距离", "Degrees on the color wheel.", "色轮上的角度。", 0.0, 60.0),
    // 17. Tags & advanced
    t!("tagNameExtensions", "Tag file extensions", "标签文件扩展名", "Extensions where tag names are colored.", "为标签名着色的文件扩展名。"),
    n!("tagNameBackgroundOpacity", "Tag background %", "标签背景 %", "Tag names show as a background tint.", "标签名以背景色呈现。", 0.0, 100.0),
    b!("skipComments", "Skip comments", "跳过注释", "No colors inside comments.", "注释内容不着色。"),
    b!("skipStrings", "Skip strings", "跳过字符串", "No colors inside string literals.", "字符串字面量不着色。"),
    n!("maxFileSize", "Max file size (chars)", "最大文件大小（字符）", "Larger files stay uncolored.", "超过此大小的文件不着色。", 1000.0, 200000000.0),
    t!("disabledExtensions", "Disabled extensions", "停用的扩展名", "Extensions or languages where nothing is colored.", "这些扩展名/语言完全不着色。"),
];

/// UI strings the page renders in the saved language.
fn tr(lang: &str, en: &str, zh: &str) -> String {
    if lang == "zh" {
        zh.to_owned()
    } else {
        en.to_owned()
    }
}

impl RainbowThings {
}

/// Current persisted values for the page, as JSON (`key → value`).
fn panel_settings_json() -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for f in FIELDS {
        let raw = read::raw_setting(f.key);
        let value = match (&f.kind, raw) {
            // Unset: the page renders its own default per field.
            (_, None) => serde_json::Value::Null,
            (Kind::Bool, Some(v)) => serde_json::Value::Bool(v == "true"),
            (Kind::Number { .. }, Some(v)) => serde_json::from_str::<serde_json::Value>(&v).unwrap_or(serde_json::Value::Null),
            (Kind::Enum(_), Some(v)) | (Kind::Text, Some(v)) | (Kind::Color, Some(v)) => {
                serde_json::from_str::<serde_json::Value>(&v).unwrap_or(serde_json::Value::Null)
            }
        };
        map.insert(f.key.to_owned(), value);
    }
    serde_json::Value::Object(map)
}

/// Push the full panel state: language, settings values and field metadata.
fn push_state(view: &str) {
    let lang = read::saved_lang();
    let settings = panel_settings_json();
    let fields: Vec<serde_json::Value> = FIELDS
        .iter()
        .map(|f| {
            let (min, max, integer) = f.kind.bounds();
            serde_json::json!({
                "key": f.key,
                "en": f.en,
                "zh": f.zh,
                "descEn": f.desc_en,
                "descZh": f.desc_zh,
                "kind": f.kind.name(),
                "options": f.kind.options(),
                "min": min,
                "max": max,
                "integer": integer,
            })
        })
        .collect();
    let message = serde_json::json!({
        "op": "state",
        "lang": lang,
        "settings": settings,
        "fields": fields,
    });
    let _ = host::post_view_message(view, &message.to_string());
}

fn reply(view: &str, message: serde_json::Value) {
    let _ = host::post_view_message(view, &message.to_string());
}

/// Validate one saved value against its field kind; `None` rejects it.
fn validate(f: &Field, value: &serde_json::Value) -> bool {
    match (&f.kind, value) {
        (Kind::Bool, serde_json::Value::Bool(_)) => true,
        (Kind::Number { min, max, integer }, serde_json::Value::Number(num)) => {
            let v = num.as_f64().unwrap_or(0.0);
            (*min..=*max).contains(&v) && (!*integer || num.is_i64() || num.as_f64().map_or(false, |x| x.fract() == 0.0))
        }
        (Kind::Text, serde_json::Value::String(s)) => s.len() <= 2000,
        (Kind::Color, serde_json::Value::String(s)) => {
            let body = s.strip_prefix('#').unwrap_or(s);
            (body.len() == 6) && body.chars().all(|c| c.is_ascii_hexdigit())
        }
        (Kind::Enum(options), serde_json::Value::String(s)) => options.contains(&s.as_str()),
        _ => false,
    }
}

impl Views for RainbowThings {
    fn render(&mut self, _view: &str, _viewport: Option<Viewport>, _ctx: &Invocation) -> Result<View, Error> {
        // The page draws the window; this body is only a fallback.
        Ok(View::new(Body::Message("Rainbow Settings".into())))
    }

    fn handle(&mut self, view: &str, event: ViewEvent, ctx: &Invocation) -> Result<(), Error> {
        let ViewEvent::Message(raw) = event else { return Ok(()) };
        let Ok(message) = serde_json::from_str::<serde_json::Value>(&raw) else { return Ok(()) };
        let op = message.get("op").and_then(|o| o.as_str()).unwrap_or_default().to_owned();

        match op.as_str() {
            "refresh" => push_state(view),
            "save-settings" => {
                let Some(entries) = message.get("values").and_then(|v| v.as_object()) else { return Ok(()) };
                let mut saved = 0usize;
                let mut rejected: Vec<&str> = Vec::new();
                for (key, value) in entries {
                    match FIELDS.iter().find(|f| f.key == key) {
                        Some(f) if validate(f, value) => {
                            if read::write_setting(key, value).is_ok() {
                                saved += 1;
                            }
                        }
                        _ => rejected.push(key.as_str()),
                    }
                }
                let lang = read::saved_lang();
                let (en, zh) = (
                    format!("Saved {saved} setting(s)"),
                    format!("已保存 {saved} 项设置"),
                );
                let mut note = serde_json::json!({ "op": "notice", "kind": "ok", "message": tr(&lang, &en, &zh) });
                if !rejected.is_empty() {
                    let (en, zh) = (
                        format!("Rejected: {}", rejected.join(", ")),
                        format!("以下值无效：{}", rejected.join("、")),
                    );
                    note = serde_json::json!({ "op": "notice", "kind": "err", "message": tr(&lang, &en, &zh) });
                }
                reply(view, note);
                // Applied values re-render every file (settings-changed does
                // this for host settings; storage writes do not).
                self.reload_settings();
                self.marked.clear();
                for st in self.files.values_mut() {
                    let (caret_pos, window) = (st.caret_pos, st.window);
                    *st = crate::state::FileState { caret_pos, window, ..crate::state::FileState::default() };
                }
                self.render_open();
                push_state(view);
            }
            "save-lang" => {
                if let Some(lang) = message.get("lang").and_then(|v| v.as_str()) {
                    let result = read::write_lang(lang);
                    let lang_now = read::saved_lang();
                    let (en, zh) = match result {
                        Ok(()) => (
                            if lang_now == "zh" { "界面语言：中文" } else { "UI language: English" },
                            if lang_now == "zh" { "界面语言：中文" } else { "界面语言：English" },
                        ),
                        Err(_) => ("Could not save the language".into(), "语言保存失败".into()),
                    };
                    reply(view, serde_json::json!({ "op": "notice", "kind": if result.is_ok() { "ok" } else { "err" }, "message": tr(&lang_now, &en, &zh) }));
                }
                push_state(view);
            }
            "reset-defaults" => {
                read::capture_reset_snapshot();
                self.scope_modes.clear();
                self.settings = None;
                self.reload_settings();
                for st in self.files.values_mut() {
                    let (caret_pos, window) = (st.caret_pos, st.window);
                    *st = crate::state::FileState { caret_pos, window, ..crate::state::FileState::default() };
                }
                self.marked.clear();
                self.render_open();
                let lang = read::saved_lang();
                reply(
                    view,
                    serde_json::json!({
                        "op": "notice",
                        "kind": "ok",
                        "message": tr(&lang, "Settings reset to defaults. Edit a value to change it again.", "已恢复默认设置。修改任意一项即可再次生效。"),
                    }),
                );
                push_state(view);
            }
            "preview" => {
                let lang = message.get("lang").and_then(|v| v.as_str()).unwrap_or("typescript");
                let (ext, text) = crate::preview::sample(lang.trim());
                let Some(project) = ctx.project() else {
                    let l = read::saved_lang();
                    reply(
                        view,
                        serde_json::json!({
                            "op": "notice",
                            "kind": "err",
                            "message": tr(&l, "Open a project to preview Rainbow.", "请先打开一个项目再预览彩虹效果。"),
                        }),
                    );
                    return Ok(());
                };
                let rel = format!(".openidea/rainbow-preview/preview.{ext}");
                if let Err(e) = project.write_file(&rel, text) {
                    let _ = host::open_permissions();
                    let l = read::saved_lang();
                    let (en, zh) = (
                        format!("Preview needs the optional project.write permission ({e:?}). Grant it in Settings › Plugins, then run Open Preview again."),
                        format!("预览需要可选权限 project.write（{e:?}）。请在 设置 › 插件 中授权后重新打开预览。"),
                    );
                    reply(view, serde_json::json!({ "op": "notice", "kind": "err", "message": tr(&l, &en, &zh) }));
                    return Ok(());
                }
                let root = project.root()?;
                let path = format!("{}/{rel}", root.trim_end_matches('/'));
                host::open_editor(&path, None)?;
                self.settings = None;
                self.reload_settings();
                self.render_open();
                let l = read::saved_lang();
                let (en, zh) = (format!("Preview: {rel}"), format!("预览文件：{rel}"));
                host::notify(NotificationLevel::Info, "Rainbow", &tr(&l, &en, &zh));
            }
            _ => {}
        }
        Ok(())
    }
}
