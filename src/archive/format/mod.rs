//! Pluggable archive format abstraction.

use std::fs::File;
use std::io::{Read, Result, Seek, Write};
use std::path::Path;

#[cfg(feature = "archive-tar")]
pub mod tar;

#[cfg(feature = "archive-zip")]
pub mod zip;

/// A supported archive format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveFormat {
    #[cfg(feature = "archive-tar")]
    Tar,
    #[cfg(feature = "archive-zip")]
    Zip,
}

impl ArchiveFormat {
    /// Get the archive format for the given MIME type, if it is supported.
    pub fn from_mime(mime: &str) -> Option<Self> {
        match mime.to_lowercase().as_str() {
            #[cfg(feature = "archive-tar")]
            "application/x-tar" => Some(ArchiveFormat::Tar),
            #[cfg(feature = "archive-zip")]
            "application/zip" => Some(ArchiveFormat::Zip),
            _ => None,
        }
    }

    /// Get the file extension for this format, including the leading dot.
    pub fn extension(self) -> &'static str {
        match self {
            #[cfg(feature = "archive-tar")]
            ArchiveFormat::Tar => ".tar",
            #[cfg(feature = "archive-zip")]
            ArchiveFormat::Zip => ".zip",
        }
    }

    /// Construct an archive reader for this format.
    pub fn reader<R: Read + Seek + 'static>(self, reader: R) -> Result<Box<dyn Reader>> {
        match self {
            #[cfg(feature = "archive-tar")]
            ArchiveFormat::Tar => Ok(Box::new(tar::reader::TarReader::new(reader))),
            #[cfg(feature = "archive-zip")]
            ArchiveFormat::Zip => Ok(Box::new(zip::reader::ZipReader::new(reader)?)),
        }
    }

    /// Construct an archive writer for this format.
    pub fn writer<W: Write + Seek + 'static>(self, writer: W) -> Box<dyn Writer> {
        match self {
            #[cfg(feature = "archive-tar")]
            ArchiveFormat::Tar => Box::new(tar::writer::TarWriter::new(writer)),
            #[cfg(feature = "archive-zip")]
            ArchiveFormat::Zip => Box::new(zip::writer::ZipWriterWrap::new(writer)),
        }
    }
}

impl Default for ArchiveFormat {
    /// TAR, or ZIP if TAR support is not compiled in.
    fn default() -> Self {
        #[cfg(feature = "archive-tar")]
        {
            ArchiveFormat::Tar
        }
        #[cfg(not(feature = "archive-tar"))]
        {
            ArchiveFormat::Zip
        }
    }
}

pub trait Reader {
    /// Extract the archive to the given destination.
    fn extract(&mut self, destination: &Path) -> Result<()>;
}

pub trait Writer {
    /// Append a file to the archive at the given relative path.
    fn append_file(&mut self, path: &Path, file: &mut File) -> Result<()>;

    /// Append a directory and all its contents to the archive at the given relative path.
    fn append_dir(&mut self, path: &Path, src_path: &Path) -> Result<()>;

    /// Finish the archive, writing all remaining data.
    fn finish(self: Box<Self>) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::{Cursor, Seek, SeekFrom};
    use std::path::Path;

    use super::ArchiveFormat;

    /// Archive a directory and extract it again, for each supported format.
    #[test]
    fn round_trip() {
        let formats = [
            #[cfg(feature = "archive-tar")]
            ArchiveFormat::Tar,
            #[cfg(feature = "archive-zip")]
            ArchiveFormat::Zip,
        ];
        for format in formats {
            let src = tempfile::tempdir().unwrap();
            fs::create_dir_all(src.path().join("dir/sub")).unwrap();
            fs::write(src.path().join("dir/a.txt"), "a").unwrap();
            fs::write(src.path().join("dir/sub/b.txt"), "b").unwrap();

            let mut archive = tempfile::tempfile().unwrap();
            let mut writer = format.writer(archive.try_clone().unwrap());
            writer
                .append_dir(Path::new("dir"), &src.path().join("dir"))
                .unwrap();
            writer.finish().unwrap();
            archive.seek(SeekFrom::Start(0)).unwrap();

            let out = tempfile::tempdir().unwrap();
            format.reader(archive).unwrap().extract(out.path()).unwrap();
            let read = |path: &str| fs::read_to_string(out.path().join(path)).unwrap();
            assert_eq!(read("dir/a.txt"), "a", "{:?}", format);
            assert_eq!(read("dir/sub/b.txt"), "b", "{:?}", format);
        }
    }

    /// An invalid ZIP archive must give an error rather than a panic.
    #[cfg(feature = "archive-zip")]
    #[test]
    fn invalid_zip() {
        assert!(ArchiveFormat::Zip
            .reader(Cursor::new(b"not a zip".to_vec()))
            .is_err());
    }
}
