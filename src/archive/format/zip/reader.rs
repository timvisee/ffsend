use std::fs::{self, File};
use std::io::{self, Read, Seek};
use std::path::Path;

use zip::ZipArchive;

use super::map_zip_err;
use crate::archive::format::Reader as ReaderTrait;

pub struct ZipReader<R: Read + Seek> {
    inner: ZipArchive<R>,
}

impl<R: Read + Seek> ZipReader<R> {
    /// Construct a new ZIP reader, fails if the given data is not a valid ZIP archive.
    pub fn new(reader: R) -> io::Result<Self> {
        Ok(Self {
            inner: ZipArchive::new(reader).map_err(map_zip_err)?,
        })
    }
}

impl<R: Read + Seek> ReaderTrait for ZipReader<R> {
    fn extract(&mut self, destination: &Path) -> io::Result<()> {
        for i in 0..self.inner.len() {
            let mut file = self.inner.by_index(i).map_err(map_zip_err)?;

            // Mangled name strips absolute paths and parent components, to stay in destination
            let path = destination.join(file.mangled_name());

            if file.is_dir() {
                fs::create_dir_all(&path)?;
                continue;
            }

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            io::copy(&mut file, &mut File::create(&path)?)?;

            // Restore file permissions, but not special bits such as setuid
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = file.unix_mode() {
                    fs::set_permissions(&path, fs::Permissions::from_mode(mode & 0o777))?;
                }
            }
        }
        Ok(())
    }
}
