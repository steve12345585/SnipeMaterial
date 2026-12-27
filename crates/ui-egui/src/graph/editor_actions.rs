use super::editor_target::EditorTarget;
use crate::SnipeMaterialApp;

pub(crate) fn shortcut_enabled(app: &SnipeMaterialApp, command: &str) -> bool {
    if command != "graph.node.edit" {
        return true;
    }

    // Ctrl+E edits embedded canvases; the linked source preference also applies to graph instances
    match EditorTarget::resolve(app) {
        EditorTarget::Function => app.ui.prefs.edit_linked_graphs,
        EditorTarget::Pattern => false,
        EditorTarget::Material => {
            app.ui.prefs.edit_linked_graphs
                || app.session.selection.last().and_then(|id| app.session.graph().ok()?.node(*id).ok()).is_none_or(|node| node.def != "graph_instance")
        }
    }
}

pub(crate) fn enabled(app: &SnipeMaterialApp, command: &str) -> Option<bool> {
    if command == "ui.graph.parent" {
        return Some(super::subgraph_navigation::can_return(app));
    }
    match EditorTarget::resolve(app) {
        EditorTarget::Function => crate::function::enabled(app, command),
        EditorTarget::Pattern => crate::pattern::enabled(app, command),
        EditorTarget::Material => None,
    }
}

pub(crate) fn invoke(app: &mut SnipeMaterialApp, command: &str) -> bool {
    if command == "ui.graph.parent" {
        super::subgraph_navigation::parent(app);
        return true;
    }
    match EditorTarget::resolve(app) {
        EditorTarget::Function => crate::function::invoke(app, command),
        EditorTarget::Pattern => crate::pattern::invoke(app, command),
        EditorTarget::Material => false,
    }
}
