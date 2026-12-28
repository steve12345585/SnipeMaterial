use super::saved_graph_view::{SavedGraphView, root};
use crate::SnipeMaterialApp;
use snipematerial_engine::GraphTarget;

pub(super) struct GraphViewTab {
    pub(super) id: usize,
    pub(super) saved: Option<SavedGraphView>,
    pub(super) pinned: bool,
    pub(super) floating: bool,
    pub(super) maximized: bool,
    pub(super) preview: Option<([u64; 3], Box<SnipeMaterialApp>)>,
}

impl GraphViewTab {
    pub(super) fn new(id: usize) -> Self {
        Self { id, saved: None, pinned: false, floating: false, maximized: false, preview: None }
    }

    pub(super) fn graph(&self, app: &SnipeMaterialApp) -> GraphTarget {
        self.saved.as_ref().map_or_else(|| GraphTarget::active(&app.session), |view| view.graph)
    }

    pub(super) fn root(&self, app: &SnipeMaterialApp) -> GraphTarget {
        self.saved.as_ref().map_or_else(|| root(GraphTarget::active(&app.session), &app.graph_parents), |view| root(view.graph, &view.parents))
    }
}
