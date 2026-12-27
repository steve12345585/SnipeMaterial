//! Opening resource pickers from node properties.

use std::sync::Arc;

use crate::{SnipeMaterialApp, UiState};
use egui::Rect;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{By, Queryable};
use snipematerial_engine::core::{FunctionGraph, NodeId, PatternGraph, PatternNodeKind, Value};
use serde_json::json;

/// The panel's width, as narrow as a docked Properties panel usually is.
const WIDTH: f32 = 320.0;

/// The Properties panel showing what `app` inspects. Set `MC_SNAPSHOT_DIR` to also render it to `<dir>/<name>.png`.
fn panel(app: SnipeMaterialApp, name: &str) -> Harness<'static, SnipeMaterialApp> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(WIDTH, 1600.0))
        .with_pixels_per_point(1.0)
        .with_context_setup(|ctx| {
            SnipeMaterialApp::install_headless_runtime(ctx, None).expect("runtime");
        })
        .wgpu()
        .build_ui_state(|ui, app: &mut SnipeMaterialApp| super::show(app, ui), app);
    harness.run();

    if let Some(dir) = std::env::var_os("MC_SNAPSHOT_DIR") {
        let image = harness.render().expect("render");
        image.save(std::path::Path::new(&dir).join(format!("properties-{name}.png"))).expect("save");
    }

    harness
}

/// A material graph's Transformation 2D node: vector, matrix, choice, integer and colour rows, and the base parameters.
fn material_node() -> Harness<'static, SnipeMaterialApp> {
    let mut app = SnipeMaterialApp::headless(snipematerial_engine::new_session(), UiState::default());
    let id = app.run("graph.node.add", json!({"def": "transformation"})).unwrap()["id"].as_u64().unwrap();
    app.run("graph.select", json!({"ids": [id]})).unwrap();
    let mut harness = panel(app, node_definition);
    let button = |label| By::new().role(Role::Button).label(crate::i18n::tr(label));

/// A material graph with no node selected: the graph's own properties.
fn material_graph() -> Harness<'static, SnipeMaterialApp> {
    let app = SnipeMaterialApp::headless(snipematerial_engine::new_session(), UiState::default());
    assert!(app.session.selection.is_empty(), "a new session selects no node");
    panel(app, "material-graph")
}

/// An FX-Map's Quadrant node.
fn fx_map() -> Harness<'static, SnipeMaterialApp> {
    let mut app = SnipeMaterialApp::headless(snipematerial_engine::new_session(), UiState::default());
    let owner = NodeId(app.run("graph.node.add", json!({"def": "fx_map"})).unwrap()["id"].as_u64().unwrap());
    let graph = PatternGraph::with_root(PatternNodeKind::Quadrant);
    let root = graph.nodes[0].id;
    app.run("graph.pattern.set", json!({"id": owner.0, "pattern": graph})).unwrap();
    let mut editor = crate::pattern::PatternEditor::new(app.session.graph, owner);
    editor.selection = vec![root];
    app.pattern_editor = Some(editor);
    panel(app, "fx-map")
}

/// A function graph's float constant.
fn function_node() -> Harness<'static, SnipeMaterialApp> {
    let mut app = SnipeMaterialApp::headless(snipematerial_engine::new_session(), UiState::default());
    app.run("file.new", json!({"kind": "function"})).unwrap();
    let mut graph = FunctionGraph::default();
    let id = graph.add_constant(Value::Float(0.5));
    app.run("graph.function.set", json!({"function": graph})).unwrap();
    let mut editor = crate::function::FunctionEditor::standalone(app.session.graph);
    editor.selection = vec![id];
    app.function_editor = Some(editor);
    panel(app, "function-node")
}

/// The rects of the nodes of `role`.
fn rects(harness: &Harness<'static, SnipeMaterialApp>, role: Role) -> Vec<Rect> {
    harness.query_all(By::new().role(role)).map(|node| node.rect()).collect()
}

/// Each slider's track with the number on its line after it.
fn sliders(harness: &Harness<'static, SnipeMaterialApp>) -> Vec<(Rect, Rect)> {
    let numbers = rects(harness, Role::SpinButton);
    rects(harness, Role::Slider)
        .into_iter()
        .filter_map(|track| {
            let number = numbers
                .iter()
                .filter(|number| (number.center().y - track.center().y).abs() < 6.0 && number.left() >= track.right() - 0.5)
                .min_by(|a, b| a.left().total_cmp(&b.left()))?;
            Some((track, *number))
        })
        .collect()
}

/// The left of the leftmost and the right of the rightmost editable control: the panel's inner edges.
fn insets(harness: &Harness<'static, SnipeMaterialApp>) -> (f32, f32) {
    let controls: Vec<Rect> = [Role::Slider, Role::SpinButton, Role::ComboBox, Role::TextInput].into_iter().flat_map(|role| rects(harness, role)).collect();
    assert!(!controls.is_empty(), "the panel shows controls");
    let left = controls.iter().map(|rect| rect.left()).fold(f32::INFINITY, f32::min);
    let right = controls.iter().map(|rect| rect.right()).fold(f32::NEG_INFINITY, f32::max);
    (left, WIDTH - right)
}

#[test]
fn svg_resource_picker_opens_an_svg_file_dialog() {
    verify_resource_picker("svg", "Import SVG...", "Import bitmap...", "svg", "png");
}

#[test]
fn bitmap_resource_picker_opens_a_bitmap_file_dialog() {
    verify_resource_picker("bitmap", "Import bitmap...", "Import SVG...", "png", "svg");
}

/// The Properties panel for a node of `def` in a material graph.
fn node_of(def: &str) -> Harness<'static, MaterialCraftApp> {
    let mut app = MaterialCraftApp::headless(materialcraft_engine::new_session(), UiState::default());
    let id = app.run("graph.node.add", json!({"def": def})).unwrap()["id"].as_u64().unwrap();
    app.run("graph.select", json!({"ids": [id]})).unwrap();
    panel(app, def)
}

#[test]
fn curve_drag_through_a_rounded_level_updates_live_and_undoes_once() {
    use materialcraft_engine::core::{Curve, CurvePoint, NodeId, Value};
    let mut app = MaterialCraftApp::headless(materialcraft_engine::new_session(), UiState::default());
    let id = NodeId(app.run("graph.node.add", json!({"def": "curve"})).unwrap()["id"].as_u64().unwrap());
    let middle = CurvePoint { right: Some([0.7, 0.55]), ..CurvePoint::new(0.5, 0.5) };
    let initial = Value::Curve(Curve { points: vec![CurvePoint::new(0.0, 0.0), middle, CurvePoint::new(1.0, 1.0)] });
    app.run("graph.node.param", json!({"id": id.0, "param": "curve", "value": initial})).unwrap();
    app.run("graph.select", json!({"ids": [id.0]})).unwrap();
    let mut h = panel(app, "curve-drag");
    let point = |label| h.get_by_role_and_label(Role::GraphicsObject, label).rect().center();
    let (first, start, last) = (point("Point 1 of 3"), point("Point 2 of 3"), point("Point 3 of 3"));
    let at = |level| egui::pos2(start.x, first.y + (last.y - first.y) * level);
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    h.event(egui::Event::PointerMoved(start));
    h.step();
    h.event(button(start, true));
    h.step();

    // A normalized f32 value of 0.253 scales back to slightly below 253
    for level in [0.3, 0.253, 0.24] {
        h.event(egui::Event::PointerMoved(at(level)));
        h.step();
        let Value::Curve(curve) = &h.state().session.graph().unwrap().node(id).unwrap().params["curve"] else { panic!("expected curve") };

        assert_eq!(curve.points[1].y, level);
        assert_eq!(curve.points[1].right, middle.right);
    }
    h.event(button(at(0.24), false));
    h.step();

    assert_ne!(h.state().session.graph().unwrap().node(id).unwrap().params["curve"], initial);
    h.state_mut().run("edit.undo", json!({})).unwrap();

    assert_eq!(h.state().session.graph().unwrap().node(id).unwrap().params["curve"], initial);
}

#[test]
fn the_value_input_shows_its_default_in_a_group_without_an_image_usage() {
    let harness = node_of("input_value");

    assert!(harness.query_all_by_label("Specific parameters").count() > 0, "value controls sit in the port-specific group");
    assert!(harness.query_all_by_label("Default value").count() > 0, "the default value row is shown");
    let track = harness.get_by_role_and_label(Role::Slider, "Value");

    assert_eq!((track.accesskit_node().min_numeric_value(), track.accesskit_node().max_numeric_value()), (Some(0.0), Some(1.0)));
    assert!(harness.query_all_by_label("Component Usage").count() == 0, "an image usage does not apply to a value");
    assert!(harness.query_by_role_and_label(Role::TextInput, "Identifier").is_some(), "the Attributes group exposes the port identifier");
}

#[test]
fn the_value_input_track_uses_its_authored_range() {
    let mut app = MaterialCraftApp::headless(materialcraft_engine::new_session(), UiState::default());
    app.run("graph.exposed.add", json!({"id": "amount", "label": "Amount", "default": 0.25, "min": -7.0, "max": 42.0})).unwrap();
    app.run("graph.node.add", json!({"def": "input_value", "params": {"identifier": "amount"}})).unwrap();
    let harness = panel(app, "input_value");
    let track = harness.get_by_role_and_label(Role::Slider, "Value");

    assert_eq!((track.accesskit_node().min_numeric_value(), track.accesskit_node().max_numeric_value()), (Some(-7.0), Some(42.0)));
}

#[test]
fn a_value_input_shows_no_image_base_parameters() {
    assert!(node_of("transformation").query_all_by_label("Base parameters").count() > 0, "an image node shows its base parameters");
    assert!(node_of("input_value").query_all_by_label("Base parameters").count() == 0, "a value input makes no image");
}

#[test]
fn a_dot_shows_no_image_base_parameters() {
    assert!(node_of("transformation").query_all_by_label("Base parameters").count() > 0, "an image node shows its base parameters");
    assert!(node_of("dot").query_all_by_label("Base parameters").count() == 0, "a reroute makes no image of its own");
}

#[test]
fn a_directional_filter_can_measure_its_dial_in_a_docked_panel() {
    let harness = node_of("directional_warp");

    assert!(harness.query_by_role_and_label(Role::Slider, "Intensity").is_some());
}

fn input_with_widget(code: u32, default: &str, name: &str, options: &[(&str, &str)]) -> Harness<'static, MaterialCraftApp> {
    let options: String = options.iter().map(|(key, value)| format!(r#"<option><name v="{key}"/><value v="{value}"/></option>"#)).collect();
    let xml = format!(
        r#"<package><content><graph><identifier v="Controls"/><paraminputs><paraminput>
        <identifier v="amount"/><uid v="31"/><isConnectable v="1"/><type v="{code}"/><defaultValue>{default}</defaultValue>
        <defaultWidget><name v="{name}"/><options>{options}</options></defaultWidget></paraminput></paraminputs>
        <compNodes><compNode><uid v="32"/><compImplementation><compInputBridge><entry v="31"/></compInputBridge></compImplementation>
        </compNode></compNodes></graph></content></package>"#
    );
    let package = materialcraft_engine::formats::sbs::read_sbs(xml.as_bytes(), "controls.sbs", &|_| None).unwrap().pkg;
    let id = package.graphs[0].nodes[0].id;
    let mut app = MaterialCraftApp::headless(materialcraft_engine::Session::new(package), UiState::default());
    app.run("graph.select", json!({"ids": [id.0]})).unwrap();
    panel(app, name)
}

#[test]
fn connectable_slider_shows_the_authored_track_and_precision_with_a_soft_limit() {
    let harness = input_with_widget(256, r#"<constantValueFloat1 v="3.125"/>"#, "slider", &[("min", "-2"), ("max", "4"), ("step", "0.125"), ("clamp", "0")]);
    let track = harness.get_by_role_and_label(Role::Slider, "Value");

    assert_eq!((track.accesskit_node().min_numeric_value(), track.accesskit_node().max_numeric_value()), (Some(-2.0), Some(4.0)));
    assert!(harness.get_all(By::new().label("Value")).any(|control| control.value().as_deref() == Some("3.125")));
}

#[test]
fn connectable_integer_menu_shows_the_label_of_its_stored_value() {
    let harness = input_with_widget(16, r#"<constantValueInt1 v="40"/>"#, "dropdownlist", &[("parameters", "1;10;Fast;40;Fine detail")]);
    let dropdown = harness.get_by_role_and_label(Role::ComboBox, "Value");

    assert_eq!(dropdown.value().as_deref(), Some("Fine detail"));
    assert!(harness.query_all_by_role(Role::Slider).next().is_none());
}

#[test]
fn a_connectable_numeric_input_field_does_not_gain_a_slider() {
    let harness = input_with_widget(16, r#"<constantValueInt1 v="7"/>"#, "inputfield", &[("min", "2"), ("max", "9"), ("clamp", "1")]);
    let field = harness.get_by_role_and_label(Role::SpinButton, "Value");

    assert_eq!(field.accesskit_node().numeric_value(), Some(7.0));
    assert!(harness.query_all_by_role(Role::Slider).next().is_none());
}

#[test]
fn sharpen_offers_both_alpha_modes_before_an_image_is_connected() {
    let harness = node_of("sharpen");
    for mode in ["Preserve alpha", "Sharpen alpha"] {
        let entry = harness.get(By::new().label(mode));

        assert!(!entry.accesskit_node().is_disabled());
    }
}

#[test]
fn uniform_base_parameters_show_each_caption_once_and_the_parent_scale_for_both_axes() {
    let mut h = node_of("uniform");
    for label in ["Random seed", "Pixel ratio", "Width", "Height"] {
        assert_eq!(h.query_all(By::new().role(Role::Label).label(label)).count(), 1, "{label}");
    }
    for label in ["Width", "Height", "Random seed"] {
        assert!(h.query_by_role_and_label(Role::Slider, label).is_some(), "{label}");
    }
    assert_eq!(h.query_all(By::new().role(Role::Label).label("Parent x 1")).count(), 2);
    assert!(h.query_by_role_and_label(Role::ComboBox, "Pixel ratio").is_some());
    let base = h.get_by_role_and_label(Role::Group, "Base parameters");

    assert!(base.query_by_role_and_label(Role::Label, "Value").is_none());

    let id = h.state().session.selection[0];
    h.state_mut().run("graph.node.base", json!({"id":id.0,"param":"randomseed","value":1000})).unwrap();
    h.run();

    assert_eq!(h.get_by_role_and_label(Role::Slider, "Random seed").accesskit_node().numeric_value(), Some(1000.0));
    let randomize = h.get_by_role_and_label(Role::Button, "New random seed");
    let actions = h.get_by_role_and_label(Role::Button, "Parameter actions: Random seed").rect();

    assert!(randomize.rect().right() <= actions.left() && randomize.rect().y_range().intersects(actions.y_range()));
    randomize.click();
    h.run();

    assert_ne!(h.state().session.graph().unwrap().node(id).unwrap().base.seed, 1000);
}

#[test]
fn port_table_titles_are_plain_text_and_the_metadata_action_fits_the_section_band() {
    let mut h = node_of("output");
    let add = h.get_by_role_and_label(Role::Button, "Add metadata");
    let band = h.get_by_role_and_label(Role::Heading, "Conditions").rect();

    assert!(add.rect().height() <= band.height() + 1.0, "add {:?}, band {band:?}", add.rect());
    add.click();
    h.run();
    for caption in ["Components", "Usage", "Color space", "Type", "Key", "Value"] {
        let text = h.get_by_role_and_label(Role::Label, caption);

        assert!(!text.accesskit_node().data().supports_action(egui::accesskit::Action::Click), "{caption}");
        text.click_secondary();
        h.run();

        assert!(h.query_all_by_role(Role::Menu).next().is_none(), "{caption}");
    }
    assert!(h.query_by_role_and_label(Role::ComboBox, "Metadata type").is_some());
}

#[test]
fn output_properties_edit_ordered_channel_assignments_and_visibility() {
    let mut h = node_of("output");
    let id = h.state().session.selection[0];

    assert!(h.query_by_role_and_label(Role::ComboBox, "Components").is_none());
    let rows = json!([{"name":"height","components":"R","colorSpace":"raw"},{"name":"roughness","components":"G"}]);
    h.state_mut().run("graph.node.output_settings", json!({"id":id.0,"usages":rows,"visibleIf":"gate"})).unwrap();
    h.run();

    assert_eq!(h.get_by_role_and_label(Role::TextInput, "Visible if").value().as_deref(), Some("gate"));
    let warning = "The visibility condition could not be evaluated. Check the expression and its input names.";

    assert!(h.query_all_by_label(warning).next().is_some());
    h.get_by_role_and_label(Role::ComboBox, "Components 2").click();
    h.run();
    h.get_by_label("B").click();
    h.run();

    assert_eq!(h.state().session.graph().unwrap().node(id).unwrap().usage_bindings()[1].components.as_deref(), Some("B"));
    assert!(h.query_by_role_and_label(Role::ComboBox, "Color space").is_some());
    h.get_by_role_and_label(Role::TextInput, "Visible if").click();
    h.step();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.event(egui::Event::Text("true".into()));
    h.step();
    h.key_press(egui::Key::Enter);
    h.run();

    assert_eq!(h.state().session.graph().unwrap().node(id).unwrap().port_metadata.as_ref().unwrap().visible_if, "true");
    assert!(h.query_all_by_label(warning).next().is_none());
    let bindings = |h: &Harness<'_, MaterialCraftApp>| h.state().session.graph().unwrap().node(id).unwrap().usage_bindings();

    let start = h.get_by_role_and_label(Role::ComboBox, "Components 2").rect();
    let end = h.get_by_role_and_label(Role::ComboBox, "Components").rect();
    let grip_x = start.left() - (start.height() * 0.5);
    let press = egui::pos2(grip_x, start.center().y);
    let drop_at = egui::pos2(grip_x, end.top() + 1.0);
    let pointer = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
    h.event(egui::Event::PointerMoved(press));
    h.step();
    h.event(pointer(press, true));
    h.step();
    h.event(egui::Event::PointerMoved(press + egui::vec2(0.0, -10.0)));
    h.step();
    h.event(egui::Event::PointerMoved(drop_at));
    h.step();
    h.event(pointer(drop_at, false));
    h.run();

    assert_eq!(bindings(&h)[0].name, "roughness");
    assert_eq!(bindings(&h)[1].color_space.as_deref(), Some("raw"));
    h.get_by_role_and_label(Role::Button, "Remove usage 2").click();
    h.run();

    assert_eq!(bindings(&h).len(), 1);
    h.get_by_role_and_label(Role::Button, "Add item").click();
    h.run();

    assert_eq!(bindings(&h)[1].name, "any");
    assert!(h.query_by_role_and_label(Role::ComboBox, "Component Usage 2").is_some());
}

#[test]
fn levels_switches_between_histogram_channels_and_the_numeric_parameters() {
    let mut h = node_of("levels");

    assert!(h.query_by_role_and_label(Role::ComboBox, "Histogram channel").is_some());
    assert!(h.query_by_role_and_label(Role::CheckBox, "Clamp intermediate values").is_none());
    h.get_by_label("Values").click();
    h.run();

    assert!(h.query_by_role_and_label(Role::ComboBox, "Histogram channel").is_none());
    assert!(h.query_by_role_and_label(Role::CheckBox, "Clamp intermediate values").is_some());
    h.get_by_label("Histogram").click();
    h.run();

    assert!(h.query_by_role_and_label(Role::ComboBox, "Histogram channel").is_some());
}

#[test]
fn atomic_material_inspectors_show_the_groups_their_node_uses() {
    for def in materialcraft_engine::nodes::catalog().iter().filter(|d| d.atomic) {
        let h = node_of(def.id);
        let shown = |label: &str| h.query_all_by_label(label).next().is_some();
        let port = matches!(def.id, "output" | "input_value" | "input_color" | "input_grayscale");

        assert_eq!(shown("Base parameters"), !matches!(def.id, "output" | "input_value" | "dot"), "{}", def.id);
        assert_eq!(shown("Value inputs"), !matches!(def.id, "output" | "input_value" | "dot"), "{}", def.id);
        assert_eq!(shown("Integration attributes"), port, "{}", def.id);
        if port {
            assert!(h.query_by_role_and_label(Role::Button, "Remove usage").is_none(), "{}", def.id);
        }
        assert!(!shown("Node label"), "{}", def.id);
    }
}
