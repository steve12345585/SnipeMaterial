//! Help ▸ Shortcuts. Keep edits in the dialog until OK, just as Preferences stages them.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use craft_keymap::{CommandDef, Keymap};
use craft_menu::shortcuts::{DialogState, FixedRow, Options, Outcome, ShortcutsDialog};
use egui::Ui;

use crate::SnipeMaterialApp;
use crate::i18n::tr;

/// Shows the app's keymap and its documented gesture shortcuts.
pub(crate) fn show(app: &mut SnipeMaterialApp, ui: &mut Ui) {
    if !app.ui.windows.shortcuts {
        app.shortcuts = None;
        return;
    }
    !def.defaults.is_empty()
        || id.starts_with("view2d.channel.")
        || id.starts_with("view3d.tool.")
        || matches!(id, "window.quit" | "edit.pasteWithoutLinks" | "edit.selectNone" | "graph.selectUpstream" | "graph.selectDownstream")
        || id == "graph.align" && def.command.params.get("mode").is_some()
        || (crate::node_shortcuts::creation(id).is_none() && !matches!(id, "ui.quit" | "ui.view.graph") && action_menu(id).is_some())
}

/// Shared reference rows, translated by the view that presents them.
pub(crate) fn fixed() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    [("Navigation", "Zoom the graph and the views", "Wheel")].into_iter()
}

impl Editor {
    fn new(map: Keymap, prefs: &crate::state::Prefs) -> Self {
        let mut options = Options::default();
        options.title = Some(tr("Shortcuts").to_owned());
        options.allow_keep = false;
        options.summary = false;
        options.backspace_clears = true;
        options.visible = Some(|def| application_action(def) || crate::node_shortcuts::creation(&def.command.id).is_some());
        options.fixed = fixed().map(|(group, label, keys)| FixedRow::new(tr(group), tr(label), tr(keys))).collect();
        for (group, actions) in crate::gesture::Gesture::GROUPS {
            for &action in actions {
                let bindings = action.bindings(prefs);
                let keys = if bindings.is_empty() {
                    tr("Unassigned").into()
                } else {
                    bindings.iter().map(|binding| binding.display(map.platform())).collect::<Vec<_>>().join(", ")
                };
                options.fixed.push(FixedRow::new(tr(group), tr(action.label()), keys));
            }
        }
        Self { state: DialogState::new(), base: map.overrides().clone(), map, options }
    }
}

pub(crate) fn show(app: &mut SnipeMaterialApp, ui: &mut Ui) {
    if app.shortcuts.is_none() {
        let Some(map) = craft_ui::runtime::commands::keymap(ui.ctx()) else {
            app.ui.windows.shortcuts = false;
            return;
        };
        app.shortcuts = Some(Editor::new((*map).clone(), &app.ui.prefs));
    }
    let Some(editor) = app.shortcuts.as_mut() else { return };
    let out = ShortcutsDialog::new(&mut editor.map).options(&editor.options).show(ui, &mut editor.state);
    if matches!(out.outcome, Some(Outcome::Ok)) {
        app.ui.shortcut_overrides = crate::preferences::merge_shortcuts(&editor.base, editor.map.overrides(), &app.ui.shortcut_overrides);
        app.apply_prefs();
    }
    if app.shortcuts.as_ref().is_some_and(|editor| !editor.state.is_open()) {
        app.shortcuts = None;
        app.ui.windows.shortcuts = false;
    }
}
