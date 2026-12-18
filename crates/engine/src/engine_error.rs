#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("unknown command `{0}`")]
    UnknownCommand(String),
    #[error("`{cmd}` is not available: {why}")]
    Disabled { cmd: String, why: String },
    #[error("`{cmd}`: {msg}")]
    BadParams { cmd: String, msg: String },
    #[error(transparent)]
    Core(#[from] snipematerial_core::CoreError),
    #[error(transparent)]
    Format(#[from] snipematerial_formats::FormatError),
    #[error("{0}")]
    Other(String),
}
