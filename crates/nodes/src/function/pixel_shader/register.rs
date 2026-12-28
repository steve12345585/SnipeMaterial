use super::Source;
use snipematerial_core::ValueType;

pub(super) struct Register {
    pub(super) kind: ValueType,
    pub(super) source: Source,
}
