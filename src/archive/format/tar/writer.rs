#![cfg(feature = "archive-tar")]
use std::fs::File;
use std::io::Write;
use std::path::Path;

use tar::Builder as TarBuilder;

use crate::archive::format::Writer as WriterTrait;

pub struct TarWriter<W: Write> {
    inner: TarBuilder<W>,
}

impl<W: Write> TarWriter<W> {
    pub fn new(writer: W) -> Self {
        Self {
            inner: TarBuilder::new(writer),
        }
    }
}

impl<W: Write> WriterTrait for TarWriter<W> {
    fn append_file(&mut self, path: &Path, file: &mut File) -> std::io::Result<()> {
        self.inner.append_file(path, file)
    }

    fn append_dir(&mut self, path: &Path, src_path: &Path) -> std::io::Result<()> {
        self.inner.append_dir_all(path, src_path)
    }

    fn finish(self: Box<Self>) -> std::io::Result<()> {
        // Dropping the builder after finishing ensures all data is flushed
        let mut this = *self;
        this.inner.finish()
    }
}
