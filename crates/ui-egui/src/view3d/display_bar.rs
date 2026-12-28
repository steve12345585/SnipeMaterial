//! The bar under the 3D view: what the picture shows (shading data or the lit material, the channels, the color
//! space) on the left, how far the render is on the right

use craft_behavior::IconId;
use craft_ui::bars::{Bar, BarKind};
use craft_ui::buttons::{ActiveLook, IconButton, PopupMark};
use craft_ui::contract::{Bind, Entry, Gap, PadEdges, PopupKind, Props as _, Show as _, ShowContainer as _, Trigger};
use craft_ui::menu::{Menu, MenuItem};
use craft_ui::pickers::Select;
use egui::Ui;
use snipematerial_engine::geom::view::{ColorSpace, ViewChannels};
use snipematerial_engine::view_cmds::SCENES;
use serde_json::json;

use crate::SnipeMaterialApp;
use crate::i18n::tr;
use crate::viewport_toolbar::Toolbar;

pub(super) fn show(app: &mut SnipeMaterialApp, ui: &mut Ui) {
    // The body and the trailing group are both held by the bar for the pass, and each runs on its own.
    let app = RefCell::new(app);
    let _ = Bar::new(tr("3D view display"), BarKind::Options).trailing(|ui, _| scene_menu(&mut app.borrow_mut(), ui)).show(ui, |ui, _| {
        let app = &mut app.borrow_mut();
        channel_menu(app, ui);
        color_space_menu(app, ui, side);
    });
    moving
}

/// A button that opens a menu, its arrow beside the icon; pressed in while the menu's choice is not the usual one
fn menu_button(ui: &mut Ui, glyph: &'static str, name: &'static str, shown: &'static str, unusual: bool) -> egui::Response {
    let button = IconButton::new(IconSpec::svg(IconId::new(glyph)))
        .label(tr(name))
        .description(tr(shown).to_string())
        .tooltip(format!("{}: {}", tr(name), tr(shown)))
        .selected(unusual)
        .popup(PopupKind::Menu)
        .popup_mark(PopupMark::Beside)
        .glyphs(GlyphRole::ToolRail);
    with_env(
        ui,
        |scope| {
            scope.values.set(ActiveLook::Pressed);
        },
        |ui| button.show(ui).response,
    )
}

/// Choose shading data of the mesh to show in place of the lit material
fn shading_menu(app: &mut SnipeMaterialApp, ui: &mut Ui) {
    let mode = app.session.view3d.diagnostic_mode;
    let button = menu_button(ui, "stack-fill", "Diagnostic mode", mode.label(), mode != DiagnosticMode::None);
    Menu::new(tr("Diagnostic mode")).values().opened_by(&button, Trigger::Press).show(ui, |ui, _| {
        for &choice in DiagnosticMode::ALL {
            if MenuItem::new(tr(choice.label())).check(mode == choice).show(ui).ran {
                app.run("view.3d", json!({"diagnosticMode": choice.id()}));
            }
        }
    });
}

/// Choose the color channels shown, or the material's alpha in their place
fn channel_menu(app: &mut SnipeMaterialApp, ui: &mut Ui) {
    let view = &app.session.view3d;
    let (channels, alpha) = (view.view_channels, view.alpha_view);
    let shown = if alpha { "Alpha" } else { channels.label() };
    let button = menu_button(ui, "color-layers", "Channels shown", shown, alpha || channels != ViewChannels::Rgb);
    Menu::new(tr("Channels shown")).values().opened_by(&button, Trigger::Press).show(ui, |ui, _| {
        for &choice in ViewChannels::ALL {
            if MenuItem::new(tr(choice.label())).check(!alpha && channels == choice).show(ui).ran {
                app.run("view.3d", json!({"viewChannels": choice.id(), "alphaView": false}));
            }
        }
        if MenuItem::new(tr("Alpha")).check(alpha).show(ui).ran {
            app.run("view.3d", json!({"alphaView": true}));
        }
    });
}

/// Choose how rendered light becomes display colors
fn color_space_menu(app: &mut SnipeMaterialApp, ui: &mut Ui) {
    let entries: Vec<Entry<String>> = ColorSpace::ALL.iter().map(|space| Entry::new(space.id().to_string(), tr(space.label()))).collect();
    let current = app.session.view3d.color_space.id().to_string();
    let (rect, _) = ui.allocate_exact_size(vec2(COLOR_SPACE_WIDTH, height), Sense::hover());
    let picked = Select::new(tr("Color space"), Bind::given(current), &entries).show_at(ui, rect);
    if let Some(space) = picked.events.committed() {
        app.run("view.3d", json!({"colorSpace": space}));
    }
}

fn scene_menu(app: &mut SnipeMaterialApp, ui: &mut Ui) {
    let entries: Vec<Entry<String>> = SCENES.iter().map(|(id, label)| Entry::new((*id).to_string(), tr(label)).icon(IconId::new("sphere"))).collect();
    let current = app.session.view3d.scene.clone();
    // The custom mesh is no entry: the face shows its name as the placeholder.
    let picked = Select::new(tr("Scene"), Bind::given(current), &entries).placeholder(super::scene_label(app)).show(ui);
    if let Some(scene) = picked.events.committed() {
        app.run("view.3d", json!({"scene": scene}));
    }
}
