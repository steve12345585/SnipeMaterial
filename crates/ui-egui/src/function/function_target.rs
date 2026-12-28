#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FunctionTarget {
    Graph,
    Parameter(String),
    Dynamic(String),
    Base(snipematerial_engine::core::BaseParameter),
    Pattern { node: u32, parameter: String },
}

impl FunctionTarget {
    pub(crate) fn command_target(&self, owner: Option<snipematerial_engine::core::NodeId>) -> Option<snipematerial_engine::FunctionGraphTarget> {
        use snipematerial_engine::FunctionGraphTarget;
        Some(match self {
            Self::Graph => FunctionGraphTarget::Graph,
            Self::Parameter(parameter) => FunctionGraphTarget::Parameter { node: owner?, parameter: parameter.clone() },
            Self::Dynamic(parameter) => FunctionGraphTarget::Dynamic { node: owner?, parameter: parameter.clone() },
            Self::Base(parameter) => FunctionGraphTarget::Base { node: owner?, parameter: *parameter },
            Self::Pattern { node, parameter } => FunctionGraphTarget::Pattern { owner: owner?, node: *node, parameter: parameter.clone() },
        })
    }

    pub fn parameter(&self) -> &str {
        match self {
            Self::Graph => "",
            Self::Base(parameter) => parameter.identifier(),
            Self::Parameter(parameter) | Self::Dynamic(parameter) | Self::Pattern { parameter, .. } => parameter,
        }
    }
}
