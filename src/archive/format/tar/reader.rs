#![cfg(feature = "archive-tar")]
use std::io::{Read, Seek};
use std::path::Path;

use tar::Archive as TarArchive;

use crate::archive::format::Reader as ReaderTrait;

pub struct TarReader<R: Read> {
    inner: TarArchive<R>,
}

impl<R: Read> TarReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            inner: TarArchive::new(reader),
        }
    }
}

impl<R: Read + Seek> ReaderTrait for TarReader<R> {
    fn extract(&mut self, destination: &Path) -> std::io::Result<()> {
        self.inner.unpack(destination)
    }
}
