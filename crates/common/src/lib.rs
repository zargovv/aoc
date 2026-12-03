use std::{
  fs::File,
  io::{self, BufRead, BufReader},
  path::Path,
};

#[macro_export]
macro_rules! input_file {
  () => {
    $crate::InputFile {
      kind: if cfg!(test) {
        $crate::InputFileKind::Sample
      } else {
        $crate::InputFileKind::Full
      },
      root: ::std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
    }
  };
}

#[derive(Debug, Clone, Copy)]
pub enum InputFileKind {
  Sample,
  Full,
}

impl InputFileKind {
  fn filename(&self) -> &str {
    match self {
      InputFileKind::Sample => "sample.txt",
      InputFileKind::Full => "input.txt",
    }
  }
}

pub struct InputFile {
  pub kind: InputFileKind,
  pub root: &'static Path,
}

impl InputFile {
  pub fn open(&self) -> io::Result<BufReader<File>> {
    Ok(BufReader::new(File::open(
      self.root.join(self.kind.filename()),
    )?))
  }

  pub fn read(&self) -> io::Result<Vec<u8>> {
    let path = self.root.join(self.kind.filename());
    std::fs::read(&path).map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))
  }
}

pub struct Records<R> {
  reader: R,
  sep: u8,
  buf: Vec<u8>,
}

impl<R: BufRead> Records<R> {
  pub fn new(reader: R, sep: u8) -> Self {
    Self {
      reader,
      sep,
      buf: Vec::new(),
    }
  }

  /// Borrowed record, valid until the next call. No per-record allocation.
  pub fn next_record(&mut self) -> Option<io::Result<&[u8]>> {
    self.buf.clear();
    match self.reader.read_until(self.sep, &mut self.buf) {
      Ok(0) => None,
      Ok(_) => {
        if self.buf.last() == Some(&self.sep) {
          self.buf.pop();
        }
        Some(Ok(&self.buf))
      }
      Err(e) => Some(Err(e)),
    }
  }

  pub fn map<F, T>(self, f: F) -> MapRecords<R, F>
  where
    F: FnMut(&[u8]) -> T,
  {
    MapRecords { inner: self, f }
  }

  pub fn try_map<F, T, E>(self, f: F) -> TryMapRecords<R, F>
  where
    F: FnMut(&[u8]) -> Result<T, E>,
    E: From<io::Error>,
  {
    TryMapRecords { inner: self, f }
  }
}

pub struct MapRecords<R, F> {
  inner: Records<R>,
  f: F,
}

impl<R, F, T> Iterator for MapRecords<R, F>
where
  R: BufRead,
  F: FnMut(&[u8]) -> T,
{
  type Item = io::Result<T>;
  fn next(&mut self) -> Option<Self::Item> {
    let rec = self.inner.next_record()?;
    Some(rec.map(&mut self.f))
  }
}

pub struct TryMapRecords<R, F> {
  inner: Records<R>,
  f: F,
}

impl<R, F, T, E> Iterator for TryMapRecords<R, F>
where
  R: BufRead,
  F: FnMut(&[u8]) -> Result<T, E>,
  E: From<io::Error>,
{
  type Item = Result<T, E>;
  fn next(&mut self) -> Option<Self::Item> {
    Some(match self.inner.next_record()? {
      Ok(bytes) => (self.f)(bytes),
      Err(e) => Err(e.into()),
    })
  }
}

pub trait BufReadRecordsExt: BufRead + Sized {
  fn records(self, sep: u8) -> Records<Self> {
    Records::new(self, sep)
  }
}

impl<R: BufRead> BufReadRecordsExt for R {}
