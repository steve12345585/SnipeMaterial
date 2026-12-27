use crate::SnipeMaterialApp;
use crate::graph::NODE_W;
use egui::{Pos2, pos2};
use serde_json::json;

pub(super) fn view_center(app: &SnipeMaterialApp) -> Pos2 {
    let c = &app.ui.graph_camera;
    let v = app.graph.view;
    pos2(c.pan[0] + v.width() * 0.5 / c.zoom, c.pan[1] + v.height() * 0.5 / c.zoom)
}

/// Add library entry `id` (a comment, frame, pin or graph instance) in the middle of the view
pub fn add_entry_in_view(app: &mut SnipeMaterialApp, id: &str) {
    let c = view_center(app);
    app.run("library.add", json!({"entry": id, "at": [c.x - NODE_W * 0.5, c.y - 60.0], "snapToGrid": app.ui.prefs.snap_to_grid}));
}

/// Add `def` right of the last selected node (wired from it when it fits), else mid-view
pub fn add_node_near_selection(app: &mut SnipeMaterialApp, def: &str) {
    let sel = app.session.selection.last().copied();
    let has_inputs = snipematerial_engine::nodes::find(def).is_some_and(|d| !d.inputs.is_empty());
    let params = match sel {
        Some(id) if has_inputs && !app.session.output_ports(id).is_empty() => json!({"def": def, "connectFrom": {"node": id.0}}),
        _ => {
            let Some(c) = view_center(app) else { return };
            json!({"def": def, "at": [c.x - NODE_W * 0.5, c.y - 60.0]})
        }
    };

    app.run("graph.node.add", params);
}

/// Import the resource and its graph node in one atomic undo entry
fn import_bitmap(app: &mut SnipeMaterialApp, import: impl FnOnce(&mut snipematerial_engine::Session) -> snipematerial_engine::Result<String>) {
    let center = view_center(app);
    let snap = app.ui.prefs.snap_to_grid;
    let result = app.session.group("Import bitmap", |session| {
        let resource = import(session)?;
        let def = if session.pkg.resource(&resource).is_some_and(|resource| resource.file.to_ascii_lowercase().ends_with(".svg")) { "svg" } else { "bitmap" };
        snipematerial_engine::execute(
            session,
            "graph.node.add",
            &json!({
                "def": def, "at": [center.x - NODE_W * 0.5, center.y - 60.0],
                "snapToGrid": snap, "params": {"resource": resource}
            }),
        )?;
        Ok(resource)
    });
    match result {
        Ok(resource) => app.toast(format!("{} {resource}", crate::i18n::tr("Imported")), false),
        Err(error) => app.toast(error.to_string(), true),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn import_bitmap_file(app: &mut SnipeMaterialApp, path: &str) {
    import_bitmap(app, |session| {
        let result = snipematerial_engine::execute(session, "file.importBitmap", &json!({"path": path}))?;
        Ok(result["name"].as_str().unwrap_or_default().to_string())
    });
}

pub fn import_bitmap_bytes(app: &mut SnipeMaterialApp, name: &str, bytes: Vec<u8>) {
    import_bitmap(app, |session| snipematerial_engine::file_cmds::add_resource(session, name, bytes, None));
}
