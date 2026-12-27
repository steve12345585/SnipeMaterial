//! The scene hierarchy beside the 3D viewport.
use std::collections::BTreeSet;

use craft_behavior::{DisplayOrder, IconId, Selection, SelectionChange};
use craft_ui::contract::{ActivateOn, Bind, CollectionEvent, RowHeight, SelectMode, ShowCollection as _};
use craft_ui::list::{List, ListRow};
use egui::Ui;

use super::Subject;
use crate::SnipeMaterialApp;
use crate::i18n::tr;

pub(super) struct SceneBrowser {
    pub(super) selected: Option<SceneItem>,
    pub(super) open: BTreeSet<SceneItem>,
}

impl Default for SceneBrowser {
    fn default() -> Self {
        Self { selected: None, open: BTreeSet::from([SceneItem::Root]) }
    }
}

pub(super) fn show(app: &mut SnipeMaterialApp, ui: &mut Ui) {
    let inspected = super::inspected(app);
    let shader = tr(app.session.view3d.shader.label());
    // Icon, name and the part a click shows in the Properties panel; the mesh has none, a click selects it.
    let rows: [(&'static str, String, Option<Subject>); ROWS] = [
        ("cube", super::scene_label(app), None),
        ("palette", format!("{} ({shader})", tr("Default")), Some(Subject::Material)),
        ("lightbulb", tr("Ambient Light").to_string(), Some(Subject::Lights)),
        ("lightbulb", tr("Point Light 1").to_string(), Some(Subject::Lights)),
        ("lightbulb", tr("Point Light 2").to_string(), Some(Subject::Lights)),
        ("video-camera", tr("Camera").to_string(), Some(Subject::Camera)),
        ("globe-hemisphere-west", tr("Environment").to_string(), Some(Subject::Environment)),
    ];
    let selected: Vec<usize> = (0..ROWS)
        .filter(|&at| match rows[at].2 {
            None => app.view3d.selected,
            Some(subject) => inspected == Some(subject),
        })
        .collect();

    let selection = Selection::new(selected, None, None);
    let mut activated = Vec::new();
    let _ = Stack::new().show(ui, |ui, _| {
        Text::new(tr("Scene")).role(TypeRole::Caption).show(ui);
        let out = List::<usize>::new("Scene")
            .select(SelectMode::Multi)
            .activate(ActivateOn::Click)
            .row_height(RowHeight::Text)
            .selection(Bind::given(selection.clone()))
            .show_items(ui, &Rows, &mut |key, _| ListRow::new(rows[*key].1.clone()).icon(IconId::new(rows[*key].0).into()));
        for event in &out.events {
            if let CollectionEvent::Activate(key) = event {
                activated.push(*key);
            }
        }
    });
    for event in out.events {
        match event {
            CollectionEvent::Selection { change: SelectionChange::Set(keys), .. } => {
                app.view3d.browser.selected = keys.last().copied();
            }
            CollectionEvent::Open(change) => {
                if change.open {
                    app.view3d.browser.open.insert(change.key);
                } else {
                    app.view3d.browser.open.remove(&change.key);
                }
            }
            CollectionEvent::Activate(key) => {
                app.view3d.browser.selected = Some(key);
                match key {
                    SceneItem::Camera => super::inspect(app, Subject::Camera),
                    SceneItem::Environment => super::inspect(app, Subject::Environment),
                    SceneItem::Light(_) => super::inspect(app, Subject::Lights),
                    SceneItem::Mesh => {
                        super::navigation::select_mesh(app);
                        super::inspect(app, Subject::Mesh);
                    }
                    SceneItem::Material(index) | SceneItem::Input(index, _) => {
                        app.view3d.material_index = index;
                        super::inspect(app, Subject::Material);
                    }
                    SceneItem::Root | SceneItem::Object | SceneItem::Materials => {}
                }
            }
            _ => {}
        }
    }
}
