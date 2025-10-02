#![cfg(feature = "archive-zip")]
use std::fs::File;
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};

use zip::write::FileOptions;
use zip::ZipWriter;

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
    fn append_file(&mut self, path: &Path, file: &mut File) -> std::io::Result<()> {
        let name = path.to_string_lossy();
        let options = FileOptions::default();
        self.inner.start_file(name, options).map_err(map_zip_err)?;
        std::io::copy(file, &mut self.inner)
            .map(|_| ())
            .map_err(|e| e)
    }

    fn append_dir(&mut self, path: &Path, src_path: &Path) -> std::io::Result<()> {
        let base = path.to_path_buf();
        let src = src_path.to_path_buf();
        add_dir_recursive(&mut self.inner, &base, &src)
    }

    fn finish(self: Box<Self>) -> std::io::Result<()> {
        let mut this = *self;
        this.inner.finish().map(|_| ()).map_err(map_zip_err)
    }
}

fn add_dir_recursive<W: Write + Seek>(
    zw: &mut ZipWriter<W>,
    base: &PathBuf,
    src: &PathBuf,
) -> std::io::Result<()> {
    if src.is_dir() {
        // Add a directory entry
        let dir_name = base.to_string_lossy().to_string() + "/";
        zw.add_directory(dir_name, FileOptions::default())
            .map_err(map_zip_err)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            let file_path = entry.path();
            let rel_name = match file_path.strip_prefix(src) {
                Ok(r) => r,
                Err(_) => continue,
            };
            let child_base = base.join(rel_name);
            if file_path.is_dir() {
                add_dir_recursive(zw, &child_base, &file_path)?;
            } else {
                let mut f = File::open(&file_path)?;
                let name = child_base.to_string_lossy();
                zw.start_file(name, FileOptions::default())
                    .map_err(map_zip_err)?;
                std::io::copy(&mut f, zw)?;
            }
        }
    } else {
        // Single file
        let mut f = File::open(&src)?;
        let name = base.to_string_lossy();
        zw.start_file(name, FileOptions::default())
            .map_err(map_zip_err)?;
        std::io::copy(&mut f, zw)?;
    }
    Ok(())
}

fn map_zip_err(e: zip::result::ZipError) -> std::io::Error {
    match e {
        zip::result::ZipError::Io(e) => e,
        other => std::io::Error::new(std::io::ErrorKind::Other, format!("zip error: {other}")),
    }
}
