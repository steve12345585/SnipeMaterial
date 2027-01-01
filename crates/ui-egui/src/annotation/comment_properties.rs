use super::frame_properties::text_row;
use crate::{SnipeMaterialApp, i18n::tr};
use egui::Ui;
use serde_json::json;

pub(super) fn show(app: &mut SnipeMaterialApp, ui: &mut Ui, comment: &snipematerial_engine::core::Comment) {
    let id = comment.id;
    crate::properties::section(ui, "comment-parameters", tr("Parameters"), |ui| {
        let events = text_row(ui, tr("Description"), "Comment description", &comment.text, 8, None);
        let _ = crate::edit_commit::send(app, &events, "graph.comment.edit", |v| json!({"id": id, "text": v}));
    });
}
