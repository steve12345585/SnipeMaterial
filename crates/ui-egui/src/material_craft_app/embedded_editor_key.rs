use crate::function;

/// Which embedded editor a selection in `SnipeMaterialApp::seen_editor` belongs to.
#[derive(Clone, PartialEq)]
pub(super) enum EmbeddedEditorKey {
    Pattern(snipematerial_engine::core::NodeId, usize),
    Function(Option<snipematerial_engine::core::NodeId>, usize, function::FunctionTarget),
}
