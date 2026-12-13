pub mod reader;
pub mod writer;

use std::io::{Error, ErrorKind};

use zip::result::ZipError;

/// Map a ZIP error into an IO error.
fn map_zip_err(err: ZipError) -> Error {
    match err {
        ZipError::Io(err) => err,
        err => Error::new(ErrorKind::Other, format!("zip error: {}", err)),
    }
}
