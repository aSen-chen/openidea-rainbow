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
    Enum(&'static [&'static str]),
}

impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Kind::Bool => "bool",
            Kind::Number { .. } => "number",
            Kind::Text => "text",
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

/// The settings fields shown on the page, in order. This is the *simple*
/// surface: eleven core controls. Everything else keeps its built-in
/// default (the reference preset) and is deliberately not exposed.
pub(crate) const FIELDS: &[Field] = &[
    b!("brackets", "Rainbow brackets", "彩虹括号", "Color (), [], {} and <> by nesting depth.", "按嵌套深度为 ()、[]、{}、<> 着色。"),
    b!("indents", "Rainbow indentation", "彩虹缩进", "Tint each indentation level of leading whitespace.", "为每级缩进的行首空白着色。"),
    e!("indentStyle", "Indent style", "缩进样式", "block: fill each level with its color · line: thin colored guides.", "block：整级色块填充 · line：细色线。",
        ["line", "block"]),
    n!("indentOpacity", "Indent opacity %", "缩进不透明度 %", "0 = use the built-in value.", "0 表示使用内置值。", 0.0, 100.0),
    b!("variables", "Rainbow variables", "彩虹变量", "Give each identifier a stable color from its name.", "按名字为每个标识符分配稳定颜色。"),
    b!("caretMatch", "Highlight bracket pair at caret", "高亮光标处括号对", "Highlight the bracket pair next to the caret.", "高亮光标旁的成对括号。"),
    b!("skipComments", "Skip comments", "跳过注释", "No colors inside comments.", "注释内容不着色。"),
    b!("skipStrings", "Skip strings", "跳过字符串", "No colors inside string literals.", "字符串字面量不着色。"),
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
            (Kind::Enum(_), Some(v)) | (Kind::Text, Some(v)) => {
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
