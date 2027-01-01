use snipematerial_engine::core::PatternNodeKind;

use crate::SnipeMaterialApp;

/// Add an FX-Map node of `kind` in the middle of the open FX-Map canvas
pub(crate) fn add(app: &mut SnipeMaterialApp, kind: PatternNodeKind) {
    if let Some(editor) = &app.pattern_editor {
        add_at(app, kind, [editor.view.center.x as f32, editor.view.center.y as f32]);
    }
}

pub(crate) fn add_at(app: &mut SnipeMaterialApp, kind: PatternNodeKind, at: [f32; 2]) {
    if let Some(mut editor) = app.pattern_editor.take() {
        editor.edit(app, snipematerial_engine::PatternEdit::Add { kind, at, snap: app.ui.prefs.snap_to_grid, connect: None }, false);
        app.pattern_editor = Some(editor);
    }
}
