use crate::{Error, Result};
use serde::de::DeserializeOwned;
use std::path::Path;

/// Load a TOML configuration file into `T`.
pub fn load_toml<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T> {
    let text = std::fs::read_to_string(path.as_ref()).map_err(Error::Io)?;
    toml::from_str(&text).map_err(|e| Error::Config(format!("{}: {e}", path.as_ref().display())))
}

/// Parse a TOML string into `T`.
pub fn parse_toml<T: DeserializeOwned>(text: &str) -> Result<T> {
    toml::from_str(text).map_err(|e| Error::Config(e.to_string()))
}
