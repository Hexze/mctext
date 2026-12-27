use std::collections::HashMap;
use std::io::{Cursor, Read};

use zip::ZipArchive;

const MAX_UNPACKED_BYTES: u64 = 1024 * 1024 * 1024;

pub(crate) fn read_zip(bytes: &[u8]) -> Result<HashMap<String, Vec<u8>>, String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|error| error.to_string())?;
    let mut files = HashMap::with_capacity(archive.len());
    let mut remaining = MAX_UNPACKED_BYTES;
    for index in 0..archive.len() {
        let file = archive.by_index(index).map_err(|error| error.to_string())?;
        if file.is_dir() {
            continue;
        }
        let name = file.name().to_string();
        let mut contents = Vec::new();
        file.take(remaining + 1)
            .read_to_end(&mut contents)
            .map_err(|error| error.to_string())?;
        remaining = remaining
            .checked_sub(contents.len() as u64)
            .ok_or("unpacks to more than the size limit")?;
        files.insert(name, contents);
    }
    Ok(files)
}
