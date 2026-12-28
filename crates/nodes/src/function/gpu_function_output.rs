use craft_texture::Kind;
use snipematerial_core::OutputFormat;

#[derive(Clone, Copy)]
pub enum GpuFunctionOutput {
    Value,
    Image { size: [u32; 2], kind: Kind, format: OutputFormat },
}
