use super::{NodeBadge, NodePalette, NodeType};
use craft_ui::{
    contract::{Props as _, Show as _},
    menu::{Menu, MenuIcons, MenuItem},
    runtime::env::Env,
    style::StyleCx,
};
use snipematerial_engine::core::PatternNodeKind;

/// Builds command rows for the supplied node entries in catalog order.
pub(crate) fn rows(
    command: &'static str,
    entries: impl IntoIterator<Item = (&'static str, &'static str, &'static str)>,
    params: impl Fn(&str) -> serde_json::Value,
) -> Vec<craft_menu::Node> {
    let mut rows = Vec::new();
    let mut previous_category = None;
    for (id, label, category) in entries {
        if previous_category.is_some_and(|previous| previous != category) {
            rows.push(craft_menu::Node::Separator);
        }
        previous_category = Some(category);
        rows.push(craft_menu::Node::Item(craft_menu::Item::new(craft_keymap::CommandRef::with_params(command, params(id)), crate::i18n::tr(label))));
    }
    rows
}

pub(super) fn node_type(item: &craft_menu::Item) -> Option<NodeType<'_>> {
    let param = |name: &str| item.command.params.get(name).and_then(serde_json::Value::as_str);
    if let Some(def) = param("def") {
        return Some(NodeType::Material(def));
    }

    if let Some(op) = param("operation") {
        return Some(NodeType::Function(op));
    }
    let kind = snipematerial_engine::core::PatternNodeKind::ALL.into_iter().find(|kind| Some(kind.native_id()) == param("kind"))?;
    Some(crate::pattern::kind::icon(kind))
}
