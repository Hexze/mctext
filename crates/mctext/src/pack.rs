use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use crate::archive::read_zip;
use crate::identifier;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AssetError {
    Archive(String),
    MissingFile(String),
    InvalidDefinition { path: String, message: String },
    InvalidImage { path: String, message: String },
    InvalidHex { path: String, line: usize },
    UnsupportedProvider(String),
}

#[derive(Clone)]
pub struct Pack {
    layers: Vec<Arc<HashMap<String, Vec<u8>>>>,
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AssetError::Archive(message) => write!(f, "invalid archive: {message}"),
            AssetError::MissingFile(path) => write!(f, "missing file: {path}"),
            AssetError::InvalidDefinition { path, message } => write!(f, "{path}: {message}"),
            AssetError::InvalidImage { path, message } => write!(f, "{path}: {message}"),
            AssetError::InvalidHex { path, line } => {
                write!(f, "{path}: invalid glyph on line {line}")
            }
            AssetError::UnsupportedProvider(kind) => write!(f, "unsupported font provider: {kind}"),
        }
    }
}

impl std::error::Error for AssetError {}

impl Pack {
    pub fn from_zip(bytes: &[u8]) -> Result<Self, AssetError> {
        Ok(Self {
            layers: vec![Arc::new(read_zip(bytes).map_err(AssetError::Archive)?)],
        })
    }

    pub fn with_layer(mut self, top: Pack) -> Self {
        self.layers.extend(top.layers);
        self
    }

    pub(crate) fn paths(&self) -> impl Iterator<Item = &str> {
        let unique: HashSet<&str> = self
            .layers
            .iter()
            .flat_map(|layer| layer.keys().map(String::as_str))
            .collect();
        unique.into_iter()
    }

    pub(crate) fn read(&self, path: &str) -> Result<&[u8], AssetError> {
        self.versions(path)
            .next()
            .ok_or_else(|| AssetError::MissingFile(path.to_string()))
    }

    pub(crate) fn versions(&self, path: &str) -> impl DoubleEndedIterator<Item = &[u8]> {
        self.layers
            .iter()
            .rev()
            .filter_map(move |layer| layer.get(path).map(Vec::as_slice))
    }

    pub(crate) fn read_metadata(&self, path: &str, metadata_path: &str) -> Option<&[u8]> {
        let source = self
            .layers
            .iter()
            .rposition(|layer| layer.contains_key(path))?;
        self.layers[source..]
            .iter()
            .rev()
            .find_map(|layer| layer.get(metadata_path).map(Vec::as_slice))
    }
}

pub(crate) fn resource_path(id: &str, folder: &str, suffix: &str) -> String {
    let (namespace, path) = identifier::split(id);
    format!("assets/{namespace}/{folder}/{path}{suffix}")
}
