//! The 3D view's saved default, Properties hand-off, keys and pointer input change the view.
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use snipematerial_engine::View3d;
use snipematerial_ui_egui::view3d::Tool;
use snipematerial_ui_egui::{SnipeMaterialApp, UiState, properties, view3d};
use serde_json::json;

/// The 3D view above the Properties panel, as one small window
fn harness() -> Harness<'static, SnipeMaterialApp> {
    let app = SnipeMaterialApp::headless(snipematerial_engine::sample_session(), UiState::default());
    let mut harness = Harness::builder()
        .with_context_setup(|ctx| {
            SnipeMaterialApp::install_headless_runtime(ctx, None).expect("runtime");
        })
        .with_size(vec2(900.0, 900.0))
        .build_ui_state(
            |ui, app: &mut SnipeMaterialApp| {
                let whole = ui.available_rect_before_wrap();
                let (view, panel) = whole.split_top_bottom_at_y(whole.top() + 420.0);
                view3d::show(app, &mut ui.new_child(egui::UiBuilder::new().max_rect(view)));
                properties::show(app, &mut ui.new_child(egui::UiBuilder::new().max_rect(panel)));
            },
            app,
        );
    harness.run_steps(6);
    harness
}

/// The whole window, whose default dock shows the 3D view, the 2D view and Properties together
fn app_harness(size: Vec2) -> Harness<'static, SnipeMaterialApp> {
    let app = SnipeMaterialApp::headless(snipematerial_engine::sample_session(), UiState::default());
    let mut harness = Harness::builder().with_size(size).build_eframe(|cc| {
        SnipeMaterialApp::install_headless_runtime(&cc.egui_ctx, None).expect("runtime");
        app
    });
    harness.run_steps(6);
    harness
}

/// A window tall and narrow enough that the dock gives the 3D picture a portrait rect
const PORTRAIT_WINDOW: Vec2 = vec2(480.0, 1200.0);

#[test]
fn frame_key_fits_a_portrait_viewport() {
    let mut harness = app_harness(PORTRAIT_WINDOW);
    harness.state_mut().run("view.3d", json!({"rendererResolution": {"viewport": true}})).unwrap();
    harness.run_steps(3);
    let area = picture(&harness);
    assert!(area.width() < area.height());

    // A press on the picture gives it the keys
    harness.get_by_role_and_label(Role::Canvas, "3D view").click();
    harness.run_steps(2);
    harness.key_press(Key::F);
    harness.run_steps(2);

    assert!(view(&harness).distance > view(&harness).framing_distance());
}

fn view<'harness>(harness: &'harness Harness<'static, SnipeMaterialApp>) -> &'harness View3d {
    &harness.state().session.view3d
}

fn click(harness: &mut Harness<'static, SnipeMaterialApp>, role: Role, label: &str) {
    harness.get_by_role_and_label(role, label).click();
    harness.run_steps(4);
}

/// Pick a part of the view in the subject `Segmented` of the Properties panel
fn show_part(harness: &mut Harness<'static, SnipeMaterialApp>, label: &str) {
    click(harness, Role::RadioButton, label);
}

/// Open a menu of the view's menu bar and click through to an item: the bar's titles are menu items too
fn choose(harness: &mut Harness<'static, SnipeMaterialApp>, path: &[&str]) {
    for label in path {
        click(harness, Role::MenuItem, label);
    }
}

fn picture(harness: &Harness<'static, SnipeMaterialApp>) -> Rect {
    harness.get_by_role_and_label(Role::Canvas, "3D view").rect()
}

fn press(harness: &mut Harness<'static, SnipeMaterialApp>, button: PointerButton, position: Pos2, pressed: bool) {
    harness.event(Event::PointerButton { pos: position, button, pressed, modifiers: Modifiers::NONE });
    harness.run_steps(2);
}

/// Press `button` at `from`, move to `to` in steps and release there, with `modifiers` held
fn drag(harness: &mut Harness<'static, SnipeMaterialApp>, button: PointerButton, modifiers: Modifiers, from: Pos2, to: Pos2) {
    harness.event(Event::ModifiersChanged(modifiers));
    harness.hover_at(from);
    harness.run_steps(2);
    press(harness, button, from, true);
    for step in 1..=4 {
        harness.hover_at(from + (to - from) * (step as f32 / 4.0));
        harness.run_steps(2);
    }
    press(harness, button, to, false);
    harness.event(Event::ModifiersChanged(Modifiers::NONE));
    harness.run_steps(2);
}

#[test]
fn the_menus_run_their_commands() {
    let mut harness = harness();

    // The default is what a reset goes back to, and what the preferences keep for the next start
    harness.state_mut().run("view.3d", json!({"scene": "torus", "grid": true})).unwrap();
    choose(&mut harness, &["Scene", "Save Current State As Default"]);
    harness.state_mut().run("view.3d", json!({"scene": "cube", "grid": false})).unwrap();
    choose(&mut harness, &["Scene", "Reset Scene"]);
    assert_eq!((view(&harness).scene.as_str(), view(&harness).show_grid), ("torus", true));
    assert_eq!(harness.state().ui.prefs.default_view3d.as_ref().map(|saved| saved.scene.as_str()), Some("torus"));
}

#[test]
fn the_properties_panel_edits_the_part_the_view_asks_for() {
    let mut harness = harness();
    assert_eq!(harness.query_all_by_label("Focal Length (mm)").count(), 0, "the panel starts on the graph");

    choose(&mut harness, &["Camera", "Edit properties"]);
    assert!(harness.query_all_by_label("Focal Length (mm)").count() > 0);

    assert!(harness.query_by_label("3D view part").is_none());
    harness.get_by_role_and_label(Role::Canvas, "3D view").click_secondary();
    harness.run_steps(4);
    harness.get_by_role_and_label(Role::Menu, "3D view menu").get_by_role_and_label(Role::MenuItem, "Lights").click();
    harness.run_steps(4);
    click(&mut harness, Role::MenuItem, "Edit properties");
    assert_eq!(harness.query_all_by_role_and_label(Role::CheckBox, "Created").count(), 3, "the ambient light and the two point lights");
    assert_eq!(harness.query_all_by_label("Focal Length (mm)").count(), 0);

    // Selecting a node gives the panel back to it
    let node = harness.state().session.graph().unwrap().nodes[0].id;
    harness.state_mut().session.selection = vec![node];
    harness.run_steps(4);
    assert_eq!(harness.query_all_by_role_and_label(Role::CheckBox, "Created").count(), 0);
}

#[test]
fn light_colors_are_inline_and_point_lights_only_add_intensity() {
    use egui_kittest::kittest::NodeT as _;
    let mut h = app_harness(vec2(1800.0, 1700.0));
    choose(&mut h, &["Environment", "Edit properties"]);
    let enabled = h.get_by_role_and_label(Role::CheckBox, "Enabled").rect();
    let exposure = h.get_by_role_and_label(Role::Label, "Exposure").rect();
    choose(&mut h, &["Lights", "Edit properties"]);

    for group in ["Ambient Light", "Point Light 1", "Point Light 2"] {
        let light = h.get_by_role_and_label(Role::Group, group);
        let created = light.get_by_role_and_label(Role::CheckBox, "Created").rect();
        let color = light.get_by_role_and_label(Role::Label, "Color").rect();

        assert_eq!(created.left(), enabled.left());
        assert_eq!(color.top() - created.bottom(), exposure.top() - enabled.bottom());
        let widths = ["sRGB", "Float", "HSV"].map(|name| light.get_by_role_and_label(Role::CheckBox, name).rect().width());

        assert_eq!(widths, [widths[0]; 3]);
    }

    for name in ["Angle around the scene", "Angle above the horizon", "Distance"] {
        assert!(h.query_by_role_and_label(Role::Slider, name).is_none(), "{name}");
    }

    let values = |h: &Harness<'static, SnipeMaterialApp>, name| {
        h.query_all_by_role_and_label(Role::Slider, name).map(|n| n.accesskit_node().numeric_value().unwrap()).collect::<Vec<_>>()
    };

    assert_eq!(values(&h, "Red"), vec![0.0, 255.0, 51.0]);
    assert_eq!(values(&h, "Intensity"), vec![1.0, 1.0]);

    h.query_all_by_role_and_label(Role::CheckBox, "Created").nth(1).unwrap().click();
    h.run_steps(3);

    assert!(view(&h).lights[0].enabled);

    let set_red = |h: &mut Harness<'static, SnipeMaterialApp>, value: &str| {
        let input = h.query_all_by_role_and_label(Role::SpinButton, "Red").nth(1).unwrap();
        input.click();
        h.run_steps(2);
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        h.event(Event::Text(value.into()));
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(3);
    };
    set_red(&mut h, "128");

    assert_eq!(values(&h, "Red"), vec![0.0, 128.0, 51.0]);
    assert!((view(&h).lights[0].color[0] - snipematerial_engine::image::srgb_to_linear(128.0 / 255.0)).abs() < 0.0001);

    let unchanged = view(&h).clone();
    h.query_all_by_role_and_label(Role::CheckBox, "Float").nth(1).unwrap().click();
    h.run_steps(3);

    assert!((values(&h, "Red")[1] - 128.0 / 255.0).abs() < 0.001);
    h.query_all_by_role_and_label(Role::CheckBox, "sRGB").nth(1).unwrap().click();
    h.run_steps(3);

    assert!((values(&h, "Red")[1] - f64::from(unchanged.lights[0].color[0])).abs() < 0.001);
    assert_eq!(*view(&h), unchanged);

    set_red(&mut h, "0.5");

    assert!((view(&h).lights[0].color[0] - 0.5).abs() < 0.001);
    let unchanged = view(&h).clone();

    h.query_all_by_role_and_label(Role::CheckBox, "HSV").nth(1).unwrap().click();
    h.run_steps(3);

    assert_eq!(values(&h, "Hue").len(), 1);
    h.query_all_by_role_and_label(Role::CheckBox, "sRGB").nth(1).unwrap().click();
    h.run_steps(3);

    assert_eq!(*view(&h), unchanged);

    h.query_all_by_role_and_label(Role::CheckBox, "Created").nth(1).unwrap().click();
    h.run_steps(3);

    assert!(h.get_by_role_and_label(Role::Slider, "Hue").accesskit_node().is_disabled());
    assert!(!view(&h).lights[0].enabled);
}

#[test]
fn the_camera_background_picker_writes_the_camera_color_independently_of_the_lights() {
    use egui_kittest::kittest::NodeT as _;

    let mut h = app_harness(vec2(1600.0, 1400.0));
    choose(&mut h, &["Camera", "Edit properties"]);
    let initial = view(&h).clone();
    let component = h.get_by_role_and_label(Role::Group, "Camera Component");

    assert!(component.query_by_role_and_label(Role::ComboBox, "Background Type").is_some());
    assert!(h.query_by_role_and_label(Role::Heading, "Camera").is_none());
    assert!(h.get_by_role_and_label(Role::ColorWell, "Background Color").accesskit_node().is_disabled());
    click(&mut h, Role::ComboBox, "Background Type");
    click(&mut h, Role::ListBoxOption, "Uniform Color");
    for name in ["sRGB", "Float", "HSV"] {
        assert!(!h.get_by_role_and_label(Role::CheckBox, name).accesskit_node().is_disabled());
        let caption = h.get_by_role_and_label(Role::Label, name).rect();

        assert!(
            caption.width() > 0.0 && caption.left() >= h.get_by_role_and_label(Role::CheckBox, name).rect().right() - 1.0,
            "{name} caption beside checkbox"
        );
    }
    click(&mut h, Role::ColorWell, "Background Color");

    assert!(h.query_by_role_and_label(Role::Dialog, "Color Editor").is_some());
    h.get_by_label("Hex color").click();
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run_steps(2);
    h.event(Event::Text("#0080ff40".into()));
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(4);
    let background = view(&h).background_color;

    assert_eq!([background[0], background[2]], [0.0, 1.0]);
    assert!((view(&h).background_alpha - 64.0 / 255.0).abs() < 0.0001);
    assert!((background[1] - snipematerial_engine::image::srgb_to_linear(128.0 / 255.0)).abs() < 0.0001);
    assert_eq!((view(&h).ambient, view(&h).lights), (initial.ambient, initial.lights));
}

#[test]
fn the_light_swatch_opens_a_live_rgba_editor_for_its_own_light() {
    let mut h = app_harness(vec2(1600.0, 1300.0));
    choose(&mut h, &["Lights", "Edit properties"]);
    let points = view(&h).lights;
    h.query_all_by_role_and_label(Role::ColorWell, "Color").next().unwrap().click();
    h.run_steps(4);
    let editor = h.get_by_role_and_label(Role::Dialog, "Color Editor");

    assert_eq!(editor.get_by_role_and_label(Role::CheckBox, "sRGB").rect().width(), editor.get_by_role_and_label(Role::CheckBox, "Float").rect().width());
    h.get_by_label("Hex color").click();
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run_steps(2);
    h.event(Event::Text("#ff800040".into()));
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(4);
    let ambient = view(&h).ambient;

    assert_eq!(ambient.color[0], 1.0);
    assert_eq!(ambient.color[2], 0.0);
    assert!((ambient.color[1] - snipematerial_engine::image::srgb_to_linear(128.0 / 255.0)).abs() < 0.0001);
    assert!((ambient.alpha - 64.0 / 255.0).abs() < 0.0001);
    assert_eq!(view(&h).lights, points);
}

#[test]
fn each_view_menu_is_reachable_from_its_title_and_the_viewport() {
    let mut h = harness();
    for (title, role, action) in [
        ("Scene", Role::MenuItem, "Reset Scene"),
        ("Materials", Role::MenuItem, "Add"),
        ("Lights", Role::MenuItem, "Reset Lights"),
        ("Camera", Role::MenuItem, "Front"),
        ("Environment", Role::MenuItem, "Reset Environment"),
        ("Display", Role::MenuItemCheckBox, "Wireframe"),
        ("Renderer", Role::MenuItem, "Edit settings"),
    ] {
        choose(&mut h, &[title]);
        assert!(h.query_by_role_and_label(role, action).is_some(), "missing {action} under {title}");
        if title == "Camera" {
            assert_eq!(painted_font_size(&h, "Viewpoint"), painted_font_size(&h, action));
        }
        h.key_press(Key::Escape);
        h.run_steps(3);
        h.get_by_role_and_label(Role::Canvas, "3D view").click_secondary();
        h.run_steps(3);
        h.get_by_role_and_label(Role::Menu, "3D view menu").get_by_role_and_label(Role::MenuItem, title).click();
        h.run_steps(3);
        assert!(h.query_by_role_and_label(role, action).is_some(), "missing {action} in the {title} context menu");
        if title == "Camera" {
            assert_eq!(painted_font_size(&h, "Viewpoint"), painted_font_size(&h, action));
        }
        h.key_press(Key::Escape);
        h.run_steps(2);
        h.key_press(Key::Escape);
        h.run_steps(2);
    }
}

/// Guards the 3D properties against a render storm (review item 4): a part shown with no input sends no `view.3d`
/// edit, so its colours and numbers do not drift through their sRGB and float round trips and re-render every pass.
#[test]
fn the_properties_panel_leaves_the_view_as_it_is_until_a_control_is_edited() {
    let mut harness = harness();
    let before = view(&harness).clone();
    for path in [
        &["Materials", "Default", "Edit properties"][..],
        &["Lights", "Edit properties"],
        &["Camera", "Edit properties"],
        &["Environment", "Edit properties"],
        &["Renderer", "Edit settings"],
    ] {
        choose(&mut harness, path);
        harness.run_steps(4);
        assert_eq!(*view(&harness), before, "showing {path:?} changed the view");
    }
}

#[test]
fn typed_uv_repeats_can_exceed_the_slider_track_limit() {
    let mut harness = harness();
    choose(&mut harness, &["Materials", "Default", "Edit properties"]);

    let input = harness.get_by_role_and_label(Role::SpinButton, "Tiling");
    input.click();
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run_steps(2);
    harness.event(Event::Text("32".into()));
    harness.run_steps(4);

    assert_eq!(view(&harness).tiling, 32.0);
}

#[test]
fn environment_rotation_sliders_share_both_endpoints() {
    use egui_kittest::kittest::NodeT as _;
    let mut h = app_harness(vec2(1500.0, 1200.0));
    choose(&mut h, &["Environment", "Edit properties"]);
    for (edit, input, turns, degrees) in [("Degrees", "360", 1.0, 360.0), ("Turns", "0.25", 0.25, 90.0), ("Degrees", "0", 0.0, 0.0), ("Turns", "1", 1.0, 360.0)]
    {
        h.get_by_role_and_label(Role::SpinButton, edit).click();
        h.run_steps(2);
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        h.event(Event::Text(input.into()));
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(f64::from(view(&h).env_rotation), degrees);
        for (label, expected) in [("Degrees", degrees), ("Turns", turns)] {
            assert_eq!(
                h.get_by_role_and_label(Role::Slider, label).accesskit_node().numeric_value(),
                Some(expected),
                "{label} after setting {edit} to {input}"
            );
        }
    }
    let track = h.get_by_role_and_label(Role::Slider, "Degrees").rect();
    drag(&mut h, PointerButton::Primary, Modifiers::NONE, track.center(), track.right_center() - vec2(1.0, 0.0));
    assert_eq!(view(&h).env_rotation, 360.0);
    assert_eq!(h.get_by_role_and_label(Role::Slider, "Turns").accesskit_node().numeric_value(), Some(1.0));
}

#[test]
fn dragging_moves_the_camera_or_the_active_light() {
    let mut harness = harness();
    let area = picture(&harness);
    let (from, to) = (area.center(), area.center() + vec2(60.0, 30.0));
    let start = view(&harness).clone();

    drag(&mut harness, PointerButton::Primary, Modifiers::NONE, from, to);
    let orbited = view(&harness).clone();
    assert!(orbited.yaw != start.yaw && orbited.pitch != start.pitch, "the primary button orbits");
    assert_eq!((orbited.target, orbited.distance), (start.target, start.distance));

    drag(&mut harness, PointerButton::Middle, Modifiers::NONE, from, to);
    let panned = view(&harness).clone();
    assert!(panned.target != orbited.target, "the middle button pans");
    assert_eq!((panned.yaw, panned.distance), (orbited.yaw, orbited.distance));

    drag(&mut harness, PointerButton::Secondary, Modifiers::ALT, from, to);
    let zoomed = view(&harness).clone();
    assert!(zoomed.distance > panned.distance, "dragging the secondary button down moves away");
    assert_eq!(zoomed.target, panned.target);

    harness.state_mut().view3d.tool = Tool::Light;
    drag(&mut harness, PointerButton::Primary, Modifiers::NONE, from, to);
    drag(&mut harness, PointerButton::Secondary, Modifiers::NONE, from, to);
    assert_eq!(view(&harness).lights, start.lights, "dragging leaves an uncreated light alone");
    harness.state_mut().run("view.3d", json!({"light1":{"enabled":true}})).unwrap();
    drag(&mut harness, PointerButton::Primary, Modifiers::NONE, from, to);
    let lit = view(&harness).lights[0];
    assert!(lit.enabled && lit.yaw != start.lights[0].yaw && lit.pitch != start.lights[0].pitch);
    assert_eq!(view(&harness).yaw, orbited.yaw, "the camera stays");

    drag(&mut harness, PointerButton::Secondary, Modifiers::NONE, from, to);
    assert!(view(&harness).lights[0].distance > lit.distance);
}

#[test]
fn a_second_button_does_not_steal_a_running_orbit() {
    let mut h = app_harness(vec2(1400.0, 900.0));
    let pos = picture(&h).center();
    h.hover_at(pos);
    press(&mut h, PointerButton::Primary, pos, true);
    let middle = pos + vec2(30.0, 0.0);
    h.hover_at(middle);
    h.run_steps(2);
    let before = view(&h).yaw;
    press(&mut h, PointerButton::Secondary, middle, true);
    press(&mut h, PointerButton::Secondary, middle, false);
    let end = middle + vec2(30.0, 0.0);
    h.hover_at(end);
    h.run_steps(2);
    press(&mut h, PointerButton::Primary, end, false);
    assert_ne!(view(&h).yaw, before);
}

#[test]
fn clicks_select_the_mesh_and_keys_act_on_the_focused_picture() {
    let mut harness = app_harness(vec2(1400.0, 900.0));
    let area = picture(&harness);
    harness.state_mut().view3d.selection_tool = true;

    harness.hover_at(area.center());
    harness.run_steps(2);
    press(&mut harness, PointerButton::Primary, area.center(), true);
    press(&mut harness, PointerButton::Primary, area.center(), false);
    assert!(harness.state().view3d.selected, "a click on the mesh selects it");

    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!harness.state().view3d.selected, "Escape clears the selection");

    let corner = area.left_top() + vec2(6.0, 6.0);
    harness.state_mut().view3d.selected = true;
    harness.hover_at(corner);
    harness.run_steps(2);
    press(&mut harness, PointerButton::Primary, corner, true);
    press(&mut harness, PointerButton::Primary, corner, false);
    assert!(!harness.state().view3d.selected, "a click beside the mesh selects nothing");

    harness.state_mut().session.view3d.yaw = 120.0;
    harness.state_mut().session.view3d.target = [0.4, 0.0, 0.0];
    harness.key_press(Key::F);
    harness.run_steps(2);
    assert_eq!((view(&harness).yaw, view(&harness).target), (120.0, [0.0; 3]), "F frames the mesh from where the camera is");
    harness.key_press(Key::R);
    harness.run_steps(2);
    assert_eq!(view(&harness).yaw, 35.0, "R puts the camera back");

    // Shift+R also puts the camera's properties back
    harness.state_mut().run("view.3d", json!({"focalLength": 80.0, "yaw": 200.0})).unwrap();
    harness.key_press_modifiers(Modifiers::SHIFT, Key::R);
    harness.run_steps(2);
    assert_eq!((view(&harness).focal_length, view(&harness).yaw), (35.0, 35.0));

    // One notch of the wheel moves the camera away by a fortieth of its distance
    let distance = view(&harness).distance;
    harness.hover_at(area.center());
    harness.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, -1.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(30);
    let moved = view(&harness).distance / distance;
    assert!(moved > 1.0 && (moved - 0.025f32.exp()).abs() < 0.002, "scrolling down moves away by 2.5%: {moved}");

    // Only zoom direction should reverse
    harness.state_mut().ui.prefs.invert_zoom = true;
    harness.run_steps(2);
    let before = view(&harness).distance;
    harness.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, -1.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(30);
    assert!(view(&harness).distance < before, "Invert Wheel Zoom makes the same notch zoom in");
}

#[test]
fn temporary_light_controls_leave_control_shift_drag_for_the_environment() {
    let mut harness = harness();
    let from = picture(&harness).center();
    let to = from + vec2(60.0, 30.0);
    drag(&mut harness, PointerButton::Primary, Modifiers::SHIFT, from, to);
    assert!(!view(&harness).lights[0].enabled);
    harness.state_mut().run("view.3d", json!({"light1":{"enabled":true}})).unwrap();
    let start = view(&harness).clone();
    drag(&mut harness, PointerButton::Primary, Modifiers::SHIFT, from, to);
    let lit = view(&harness).lights[0];
    assert!(lit.enabled && lit.yaw != start.lights[0].yaw);
    assert_eq!(view(&harness).yaw, start.yaw);
    drag(&mut harness, PointerButton::Secondary, Modifiers::SHIFT, from, to);
    let moved = view(&harness).lights[0];
    assert!(moved.distance > lit.distance);
    drag(&mut harness, PointerButton::Secondary, Modifiers::SHIFT | Modifiers::CTRL, from, to);
    assert_ne!(view(&harness).env_rotation, start.env_rotation);
    assert_eq!(view(&harness).lights[0], moved);
}

#[test]
fn the_light_tool_moves_the_second_light_selected_in_the_scene_browser() {
    let mut harness = app_harness(vec2(1800.0, 1500.0));
    harness.state_mut().run("view.3d", json!({"light1":{"enabled":true},"light2":{"enabled":true}})).unwrap();
    harness.state_mut().view3d.tool = Tool::Light;
    harness.state_mut().view3d.scene_browser = true;
    harness.run_steps(4);
    click(&mut harness, Role::TreeItem, "Point Light 2");
    let start = view(&harness).lights;
    let from = picture(&harness).center();
    let to = from + vec2(60.0, 30.0);

    drag(&mut harness, PointerButton::Primary, Modifiers::NONE, from, to);
    drag(&mut harness, PointerButton::Secondary, Modifiers::NONE, from, to);

    let moved = view(&harness).lights;
    assert_eq!(moved[0], start[0]);
    assert_ne!(moved[1].yaw, start[1].yaw);
    assert_ne!(moved[1].pitch, start[1].pitch);
    assert!(moved[1].distance > start[1].distance);

    harness.key_press_modifiers(Modifiers::SHIFT, Key::R);
    harness.run_steps(3);

    assert_eq!(view(&harness).lights, start);
}

#[test]
fn a_floating_toolbar_stays_above_the_raised_3d_window() {
    let mut harness = app_harness(vec2(1800.0, 1500.0));
    click_view_title(&mut harness, "Undock");
    let grip = harness.get_by_role_and_label(Role::Button, "Move 3D view tools").rect().center();
    let center = picture(&harness).center();
    drag(&mut harness, PointerButton::Primary, Modifiers::NONE, grip, center);
    let floated = harness.get_by_role_and_label(Role::Button, "Move 3D view tools").rect().center();
    assert!(picture(&harness).contains(floated));

    let point = picture(&harness).center_bottom() - vec2(0.0, 20.0);
    harness.hover_at(point);
    press(&mut harness, PointerButton::Primary, point, true);
    press(&mut harness, PointerButton::Primary, point, false);
    harness.run_steps(3);
    harness.get_by_label("Scene browser").click();
    harness.run_steps(4);

    assert!(harness.state().view3d.scene_browser);
}
