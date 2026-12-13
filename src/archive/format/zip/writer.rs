use std::fs::{self, File, Metadata};
use std::io::{self, Seek, Write};
use std::path::{Component, Path};
use std::time::SystemTime;

use chrono::{DateTime as ChronoDateTime, Datelike, Local, Timelike};
use zip::write::FileOptions;
use zip::{DateTime, ZipWriter};

use super::map_zip_err;
use crate::archive::format::Writer as WriterTrait;

pub struct ZipWriterWrap<W: Write + Seek> {
    inner: ZipWriter<W>,
}

impl<W: Write + Seek> ZipWriterWrap<W> {
    pub fn new(writer: W) -> Self {
        Self {
            inner: ZipWriter::new(writer),
        }
    }
}

impl<W: Write + Seek> WriterTrait for ZipWriterWrap<W> {
    fn append_file(&mut self, path: &Path, file: &mut File) -> io::Result<()> {
        self.inner
            .start_file(entry_name(path), options(&file.metadata()?))
            .map_err(map_zip_err)?;
        io::copy(file, &mut self.inner).map(|_| ())
    }

    fn append_dir(&mut self, path: &Path, src_path: &Path) -> io::Result<()> {
        // Add directory entry, except for the archive root
        let name = entry_name(path);
        if !name.is_empty() {
            self.inner
                .add_directory(name, options(&fs::metadata(src_path)?))
                .map_err(map_zip_err)?;
        }

        // Recursively add all directory contents
        for entry in fs::read_dir(src_path)? {
            let entry = entry?;
            let src = entry.path();
            let path = path.join(entry.file_name());
            if src.is_dir() {
                self.append_dir(&path, &src)?;
            } else {
                self.append_file(&path, &mut File::open(&src)?)?;
            }
        }

        Ok(())
    }

    fn finish(self: Box<Self>) -> io::Result<()> {
        let mut this = *self;
        this.inner.finish().map(|_| ()).map_err(map_zip_err)
    }
}

/// Build a ZIP entry name for a relative path, ZIP requires `/` as separator on all platforms.
fn entry_name(path: &Path) -> String {
    path.components()
        .filter_map(|c| match c {
            Component::Normal(c) => Some(c.to_string_lossy()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Build entry options, keeping the permissions and modification time of the source.
fn options(metadata: &Metadata) -> FileOptions {
    let mut options = FileOptions::default().large_file(metadata.len() > u32::MAX as u64);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        options = options.unix_permissions(metadata.permissions().mode());
    }

    if let Some(time) = metadata.modified().ok().and_then(zip_time) {
        options = options.last_modified_time(time);
    }

    options
}

/// Convert a system time into a ZIP time, which uses local time.
fn zip_time(time: SystemTime) -> Option<DateTime> {
    let time: ChronoDateTime<Local> = time.into();
    DateTime::from_date_and_time(
        time.year() as u16,
        time.month() as u8,
        time.day() as u8,
        time.hour() as u8,
        time.minute() as u8,
        time.second() as u8,
    )
    .ok()
}
