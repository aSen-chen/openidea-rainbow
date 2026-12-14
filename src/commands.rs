//! Command dispatch for refresh, previews and scope highlighting.

use openidea_plugin::{host, Error, Invocation};

use crate::huge::reset_index_budget;
use crate::{palette, preview, RainbowThings};

/// Translate by the saved language; used for notices and command output.
fn tr(en: &str, zh: &str) -> String {
    match crate::settings::read::saved_lang().as_str() {
        "zh" => zh.to_owned(),
        _ => en.to_owned(),
    }
}

impl RainbowThings {
    /// Re-read settings and send `path` (or every open file) again, even
    /// when nothing seems to have changed: what a refresh is for.
    fn force_refresh(&mut self, path: Option<&str>) {
        self.reload_settings();
        for (p, st) in self.files.iter_mut() {
            if path.is_none_or(|q| q == p) {
                st.published = None;
                st.caret_published = None;
                st.prime_published = None;
            }
        }
        match path {
            Some(p) => self.render(p),
            None => self.render_open(),
        }
    }

    /// Dispatch refresh, preview, scope and palette commands.
    pub(super) fn command(&mut self, id: &str, ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
        reset_index_budget();
        match id {
            "refresh" => {
                self.report.clear();
                self.force_refresh(ctx.editor().map(|e| e.path()).as_deref());
                if let Some(fail) = self.report.iter().rev().find(|r| r.starts_with("FAILED")) {
                    return Ok(Some(format!("Rainbow: {fail}")));
                }
                Ok(Some(tr("Rainbow refreshed.", "彩虹效果已刷新。")))
            }
            "refresh-all" => {
                self.force_refresh(None);
                Ok(Some(tr("Rainbow refreshed all editors.", "已刷新所有编辑器的彩虹效果。")))
            }
            "settings" => {
                host::reveal_view(crate::PANEL_VIEW)?;
                Ok(None)
            }
            "preview" => {
                // Pending settings are applied before a settings-page action
                // runs, so the sample opens with what is on screen.
                let lang = host::setting_string("previewLanguage").unwrap_or_else(|| "typescript".into());
                let (ext, text) = preview::sample(lang.trim());
                let project = ctx.project().ok_or_else(|| Error::Invalid("Open a project to preview Rainbow Things.".into()))?;
                let rel = format!(".openidea/rainbow-preview/preview.{ext}");
                if let Err(e) = project.write_file(&rel, text) {
                    // `project.write` is optional: send the user to grant it.
                    let _ = host::open_permissions();
                    return Err(Error::Failed(tr(
                        &format!("Preview needs the optional project.write permission ({e:?}). Grant it in Settings › Plugins, then run Open Preview again."),
                        &format!("预览需要可选权限 project.write（{e:?}）。请在 设置 › 插件 中授权后重试。"),
                    )));
                }
                let root = project.root()?;
                let path = format!("{}/{rel}", root.trim_end_matches('/'));
                host::open_editor(&path, None)?;
                self.reload_settings();
                self.render_open();
                Ok(Some(tr(&format!("Preview: {rel}"), &format!("预览文件：{rel}"))))
            }
            "scope-highlight" | "scope-restrain" | "scope-clear" => {
                let mode = match id {
                    "scope-highlight" => 1,
                    "scope-restrain" => 2,
                    _ => 0,
                };
                // Per-file independent scope mode (split editors stay independent).
                let focused = ctx.editor().map(|e| e.path());
                let targets: Vec<String> = if mode == 0 {
                    // Clear: clear the focused file if it has a command scope,
                    // otherwise clear all active command scopes.
                    match focused {
                        Some(p) if self.scope_modes.contains_key(&p) => vec![p],
                        _ => self.scope_modes.keys().cloned().collect(),
                    }
                } else if let Some(p) = focused {
                    vec![p]
                } else {
                    self.files.keys().cloned().collect()
                };
                let mut active = 0u8;
                let mut turned_on = Vec::new();
                for p in &targets {
                    let cur = self.scope_modes.get(p).copied().unwrap_or(0);
                    // Running the same command again turns it off, like Esc.
                    let next = if mode == 0 || cur == mode { 0 } else { mode };
                    if next == 0 {
                        self.scope_modes.remove(p);
                    } else {
                        self.scope_modes.insert(p.clone(), next);
                        turned_on.push(p.clone());
                    }
                    active = active.max(next);
                }
                if let Some(editor) = ctx.editor()
                    && let Some(r) = editor.selections().ok().and_then(|s| s.into_iter().next())
                {
                    let ep = editor.path();
                    if self.files.get(&ep).is_none_or(|s| s.text_hash == 0) {
                        self.scan(&ep, None);
                    }
                    if let Some(state) = self.files.get_mut(&ep)
                        && state.caret_pos.is_none()
                    {
                        state.caret_pos = Some((r.start.line, r.start.character));
                    }
                }
                for p in &targets {
                    // A file scanned with scope off has no tag pairs or
                    // comment ranges: rescan it with the scope on.
                    if turned_on.contains(p) && self.files.contains_key(p) {
                        if let Some(st) = self.files.get_mut(p) {
                            st.text_hash = 0;
                        }
                        self.scan(p, None);
                    }
                    if let Some(state) = self.files.get_mut(p) {
                        if let Some((l, c)) = state.caret_pos {
                            state.scope = crate::scanner::scope_at(&state.brackets, l, c);
                            state.tag_scope = crate::scanner::tag_scope_at(&state.tag_pairs, l, c);
                        }
                        state.caret_published = None;
                    }
                    self.publish_caret(p);
                }
                Ok(Some(match active {
                    1 => tr("Scope highlighted (run again to clear).", "已高亮当前作用域（再次运行清除）。"),
                    2 => tr("Outside of the scope dimmed (run again to clear).", "已暗显作用域外（再次运行清除）。"),
                    _ => tr("Scope highlight cleared.", "已清除作用域高亮。"),
                }))
            }
            "reset-defaults" => {
                crate::settings::capture_reset_snapshot();
                self.scope_modes.clear();
                self.reload_settings();
                for st in self.files.values_mut() {
                    let (caret_pos, window) = (st.caret_pos, st.window);
                    *st = crate::state::FileState { caret_pos, window, ..crate::state::FileState::default() };
                }
                self.marked.clear();
                self.render_open();
                Ok(Some(tr("Rainbow reset to default settings.", "已恢复默认设置。")))
            }
            "palettes" => Ok(Some(format!(
                "Palettes: {}, generated, custom",
                palette::names().collect::<Vec<_>>().join(", ")
            ))),
            _ => Err(Error::NotFound(id.into())),
        }
    }

}
