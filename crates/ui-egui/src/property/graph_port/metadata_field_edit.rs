use craft_behavior::value::EditEvents;
use snipematerial_engine::core::MetadataKind;

pub(super) enum MetadataFieldEdit {
    Key(EditEvents<String>),
    Text(EditEvents<String>),
    Resource(EditEvents<(String, String)>),
    Type(EditEvents<MetadataKind>),
}
