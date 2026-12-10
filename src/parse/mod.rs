//! Text parsers for procfs fixtures and live files.
pub mod stat;

use std::fs;
use std::path::Path;

use crate::error::UnavailableReason;

pub fn read_to_vec(path: &Path) -> Result<Vec<u8>, UnavailableReason> {
    match fs::read(path) {
        Ok(b) => Ok(b),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(UnavailableReason::NotFound),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            Err(UnavailableReason::Permission)
        }
        Err(_) => Err(UnavailableReason::Other("read failed".into())),
    }
}

pub fn read_lossy(path: &Path) -> Result<String, UnavailableReason> {
    let bytes = read_to_vec(path)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
