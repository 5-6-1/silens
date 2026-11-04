use std::fs::{self, File};
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use super::data::Member;

#[derive(Clone, Debug)]
pub enum Source {
    Direct(PathBuf),
    Indirect(Box<Source>, String),
}

impl From<PathBuf> for Source {
    fn from(path: PathBuf) -> Self {
        Source::Direct(path)
    }
}

impl From<String> for Source {
    fn from(s: String) -> Self {
        Source::Direct(PathBuf::from(s))
    }
}

impl From<&str> for Source {
    fn from(s: &str) -> Self {
        Source::Direct(PathBuf::from(s))
    }
}

impl Source {
    /// Display form: `a.zip!/inner.zip!/c.txt`.
    pub fn display(&self) -> String {
        match self {
            Source::Direct(path) => path.display().to_string(),
            Source::Indirect(parent, name) => format!("{}!/{}", parent.display(), name),
        }
    }
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> io::Result<u64> {
        match self {
            Source::Direct(path) => Ok(fs::metadata(path)?.len()),
            Source::Indirect(parent, name) => {
                let mut archive = parent.as_archive()?;
                let member = archive.by_name(name).map_err(zip_error)?;
                Ok(member.size())
            }
        }
    }

    /// The members of this source, when it is a directory or a zip archive.
    pub fn members(&self) -> io::Result<Vec<Member>> {
        match self {
            Source::Direct(path) if path.is_dir() => list_directory(path),
            _ => list_zip(self.as_archive()?),
        }
    }

    pub fn read_range(&self, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        match self {
            Source::Direct(path) => read_file_range(path, offset, len),
            Source::Indirect(parent, name) => {
                let mut archive = parent.as_archive()?;

                // Stored members can be seeked directly. Compressed members are
                // not seekable in zip 9, so fall back to skipping from the start.
                if let Ok(mut member) = archive.by_name_seek(name) {
                    member.seek(SeekFrom::Start(offset))?;
                    let mut bytes = Vec::new();
                    member.take(len as u64).read_to_end(&mut bytes)?;
                    return Ok(bytes);
                }

                let mut member = archive.by_name(name).map_err(zip_error)?;
                let skipped = io::copy(&mut member.by_ref().take(offset), &mut io::sink())?;
                if skipped < offset {
                    return Ok(Vec::new());
                }

                let mut bytes = Vec::new();
                member.take(len as u64).read_to_end(&mut bytes)?;
                Ok(bytes)
            }
        }
    }

    pub fn read_all(&self) -> io::Result<Vec<u8>> {
        match self {
            Source::Direct(path) => fs::read(path),
            Source::Indirect(parent, name) => {
                let mut archive = parent.as_archive()?;
                let mut member = archive.by_name(name).map_err(zip_error)?;
                let mut bytes = Vec::new();
                member.read_to_end(&mut bytes)?;
                Ok(bytes)
            }
        }
    }

    fn as_archive(&self) -> io::Result<ZipArchive<ArchiveReader>> {
        match self {
            Source::Direct(path) => {
                let file = File::open(path)?;
                ZipArchive::new(ArchiveReader::File(file)).map_err(zip_error)
            }
            Source::Indirect(parent, name) => {
                let mut archive = parent.as_archive()?;
                let mut member = archive.by_name(name).map_err(zip_error)?;
                let mut bytes = Vec::new();
                member.read_to_end(&mut bytes)?;
                ZipArchive::new(ArchiveReader::Memory(Cursor::new(bytes))).map_err(zip_error)
            }
        }
    }
}

enum ArchiveReader {
    File(File),
    Memory(Cursor<Vec<u8>>),
}

impl Read for ArchiveReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            ArchiveReader::File(file) => file.read(buf),
            ArchiveReader::Memory(cursor) => cursor.read(buf),
        }
    }
}

impl Seek for ArchiveReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        match self {
            ArchiveReader::File(file) => file.seek(pos),
            ArchiveReader::Memory(cursor) => cursor.seek(pos),
        }
    }
}

fn zip_error(error: zip::result::ZipError) -> io::Error {
    io::Error::other(error.to_string())
}

fn read_file_range(path: &Path, offset: u64, len: usize) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;

    let mut bytes = vec![0; len];
    let mut read = 0;
    while read < len {
        let count = file.read(&mut bytes[read..])?;
        if count == 0 {
            break;
        }
        read += count;
    }
    bytes.truncate(read);
    Ok(bytes)
}

fn list_directory(path: &Path) -> io::Result<Vec<Member>> {
    let mut members = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        members.push(Member {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_dir: metadata.is_dir(),
            size: metadata.len(),
            compressed_size: None,
        });
    }
    members.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(members)
}

fn list_zip<R: Read + Seek>(mut archive: ZipArchive<R>) -> io::Result<Vec<Member>> {
    let mut members = Vec::new();
    for index in 0..archive.len() {
        let member = archive.by_index(index).map_err(zip_error)?;
        let name = member.name().map_err(zip_error)?.into_owned();
        members.push(Member {
            name,
            is_dir: member.is_dir(),
            size: member.size(),
            compressed_size: Some(member.compressed_size()),
        });
    }
    members.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(members)
}
