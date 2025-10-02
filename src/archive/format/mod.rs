//! Pluggable archive format abstraction.

use std::io::{Read, Seek, Write};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveFormat {
    None,
    #[cfg(feature = "archive-tar")]
    Tar,
    #[cfg(feature = "archive-zip")]
    Zip,
}

pub trait Reader {
    fn extract(&mut self, destination: &Path) -> std::io::Result<()>;
}

pub trait Writer {
    fn append_file(&mut self, path: &Path, file: &mut std::fs::File) -> std::io::Result<()>;
    fn append_dir(&mut self, path: &Path, src_path: &Path) -> std::io::Result<()>;
    fn finish(self: Box<Self>) -> std::io::Result<()>;
}

#[cfg(feature = "archive-tar")]
pub mod tar;

#[cfg(feature = "archive-zip")]
pub mod zip;

/// Construct a reader for the given format from the provided reader.
pub fn make_reader<R: Read + Seek + 'static>(
    fmt: ArchiveFormat,
    reader: R,
) -> Option<Box<dyn Reader>> {
    match fmt {
        #[cfg(feature = "archive-tar")]
        ArchiveFormat::Tar => Some(Box::new(tar::reader::TarReader::new(reader))),
        #[cfg(feature = "archive-zip")]
        ArchiveFormat::Zip => Some(Box::new(zip::reader::ZipReader::new(reader))),
        ArchiveFormat::None => None,
    }
}

/// Construct a writer for the given format from the provided writer.
pub fn make_writer<W: Write + Seek + 'static>(
    fmt: ArchiveFormat,
    writer: W,
) -> Option<Box<dyn Writer>> {
    match fmt {
        ArchiveFormat::None => None,
        #[cfg(feature = "archive-tar")]
        ArchiveFormat::Tar => Some(Box::new(tar::writer::TarWriter::new(writer))),
        #[cfg(feature = "archive-zip")]
        ArchiveFormat::Zip => Some(Box::new(zip::writer::ZipWriterWrap::new(writer))),
    }
}
