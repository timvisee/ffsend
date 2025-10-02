#![cfg(feature = "archive-zip")]
use std::fs;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use crate::archive::format::Reader as ReaderTrait;

pub struct ZipReader<R: Read + Seek> {
    inner: ZipArchive<R>,
}

impl<R: Read + Seek> ZipReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            inner: ZipArchive::new(reader).expect("invalid zip reader"),
        }
    }
}

impl<R: Read + Seek> ReaderTrait for ZipReader<R> {
    fn extract(&mut self, dest: &Path) -> std::io::Result<()> {
        for i in 0..self.inner.len() {
            let mut file = self.inner.by_index(i).map_err(map_zip_err)?;
            let outpath = dest.join(file.mangled_name());

            if file.name().ends_with('/') {
                // Directory
                std::fs::create_dir_all(&outpath)?;
            } else {
                if let Some(p) = outpath.parent() {
                    std::fs::create_dir_all(p)?;
                }
                let mut outfile = std::fs::File::create(&outpath)?;
                std::io::copy(&mut file, &mut outfile)?;
            }
            // Set permissions if possible
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = file.unix_mode() {
                    fs::set_permissions(&outpath, fs::Permissions::from_mode(mode))?;
                }
            }
        }
        Ok(())
    }
}

fn map_zip_err(e: zip::result::ZipError) -> std::io::Error {
    match e {
        zip::result::ZipError::Io(e) => e,
        other => std::io::Error::new(std::io::ErrorKind::Other, format!("zip error: {other}")),
    }
}
