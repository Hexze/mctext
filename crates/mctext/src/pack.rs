use std::collections::HashMap;
use std::fmt;
use std::io::{Cursor, Read};

use zip::ZipArchive;

use crate::identifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetError {
    Archive(String),
    MissingFile(String),
    InvalidDefinition { path: String, message: String },
    InvalidImage { path: String, message: String },
    InvalidHex { path: String, line: usize },
    UnsupportedProvider(String),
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

/// The files of a resource pack, keyed by their path inside it (`assets/<namespace>/...`).
pub struct Pack {
    files: HashMap<String, Vec<u8>>,
}

impl Pack {
    pub fn from_zip(bytes: &[u8]) -> Result<Self, AssetError> {
        Ok(Self {
            files: read_zip(bytes)?,
        })
    }

    /// This pack with `top` laid over it: files in both come from `top`, as when a resource
    /// pack is placed above another.
    pub fn with_layer(mut self, top: Pack) -> Self {
        self.files.extend(top.files);
        self
    }

    /// Paths of every file in the pack.
    pub(crate) fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    pub(crate) fn read(&self, path: &str) -> Result<&[u8], AssetError> {
        self.files
            .get(path)
            .map(Vec::as_slice)
            .ok_or_else(|| AssetError::MissingFile(path.to_string()))
    }
}

/// Where a resource location such as `minecraft:font/ascii.png` lives inside a pack.
pub(crate) fn resource_path(id: &str, folder: &str, suffix: &str) -> String {
    let (namespace, path) = identifier::split(id);
    format!("assets/{namespace}/{folder}/{path}{suffix}")
}

pub(crate) fn read_zip(bytes: &[u8]) -> Result<HashMap<String, Vec<u8>>, AssetError> {
    let archive_error = |error: zip::result::ZipError| AssetError::Archive(error.to_string());
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(archive_error)?;
    let mut files = HashMap::with_capacity(archive.len());
    for index in 0..archive.len() {
        let mut file = archive.by_index(index).map_err(archive_error)?;
        if file.is_dir() {
            continue;
        }
        let mut contents = Vec::with_capacity(file.size() as usize);
        file.read_to_end(&mut contents)
            .map_err(|error| AssetError::Archive(error.to_string()))?;
        files.insert(file.name().to_string(), contents);
    }
    Ok(files)
}
