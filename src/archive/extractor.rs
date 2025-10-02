use std::io::{Read, Seek};
use std::path::Path;

use crate::archive::format::{make_reader, ArchiveFormat, Reader as ReaderTrait};

/// A format-dispatching extractor that can handle multiple archive formats.
pub struct Extractor {
    inner: Box<dyn ReaderTrait>,
}

impl Extractor {
    /// Construct a new extractor for the given format from the supplied reader.
    pub fn with_format<R: Read + Seek + 'static>(fmt: ArchiveFormat, reader: R) -> Self {
        Self {
            inner: make_reader(fmt, reader).expect("REASON"),
        }
    }

    /// Extract the archive to the given destination.
    pub fn extract<P: AsRef<Path>>(&mut self, destination: P) -> std::io::Result<()> {
        self.inner.extract(destination.as_ref())
    }
}
