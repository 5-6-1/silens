//! A document and the data loaded from it: [`Document`] here, payload types in
//! `data`, and path / archive access in `source`.

mod data;
mod source;

use std::io;
use std::path::{Path, PathBuf};

use crate::types::kind::Kind;

pub use data::{BinaryData, ContainerData, Data, Member, TextData, Ty, UnknownData};
pub use source::Source;

#[derive(Clone, Debug)]
pub struct Document {
    data: Data,
    path: Source,
    name: String,
    ty: Ty,
    size: u64,
}

impl Document {
    pub fn new(path: impl Into<PathBuf>) -> std::io::Result<Self> {
        let path = path.into();
        let meta = std::fs::metadata(&path)?;
        let kind = if meta.is_dir() { Kind::Container } else { Kind::from_file(&path)? };
        Ok(Self::with_meta(path, &meta, kind))
    }

    /// Open `path` as text whatever the name says; a directory stays a container.
    ///
    /// This is the entry point for a text-only viewer: no content sniffing, so a
    /// file without a known name or with an odd encoding still opens as text.
    pub fn open(path: impl Into<PathBuf>) -> std::io::Result<Self> {
        let path = path.into();
        let meta = std::fs::metadata(&path)?;
        let kind = if meta.is_dir() { Kind::Container } else { Kind::Text };
        Ok(Self::with_meta(path, &meta, kind))
    }

    /// The name an unsaved tab carries in the model. It is a sentinel, not a word: the tab
    /// draws `tab-untitled` from the catalogue so the label follows the interface language.
    pub(crate) const UNTITLED: &'static str = "未命名";

    /// An empty in-memory document with no file behind it (the "new tab" case).
    pub fn untitled() -> Self {
        Self {
            // An empty buffer is fully loaded by definition.
            data: Data::Text(TextData { eof: true, ..TextData::default() }),
            path: Source::Direct(PathBuf::from(Self::UNTITLED)),
            name: Self::UNTITLED.to_owned(),
            ty: Ty::Unknown,
            size: 0,
        }
    }

    /// A tab that has never been saved, so its name is a placeholder rather than a file name.
    pub fn is_untitled(&self) -> bool {
        self.name == Self::UNTITLED
    }

    pub fn from_member(parent: Source, member: String, size: u64) -> Self {
        let member_path = Path::new(&member);
        let name = member_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(member.as_str())
            .to_owned();
        let kind = Kind::from(member_path);
        let ty = member_path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| Ty::Suffix(ext.to_ascii_lowercase()))
            .unwrap_or_else(|| Ty::from(kind));

        Self { data: kind.into(), path: Source::Indirect(Box::new(parent), member), name, ty, size }
    }

    fn with_meta(path: PathBuf, meta: &std::fs::Metadata, kind: Kind) -> Self {
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_owned();
        let ty = if meta.is_dir() {
            Ty::Dir
        } else {
            path.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| Ty::Suffix(ext.to_ascii_lowercase()))
                .unwrap_or_else(|| Ty::from(kind))
        };
        Self { data: kind.into(), path: path.into(), name, ty, size: meta.len() }
    }

    pub fn data(&self) -> &Data {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut Data {
        &mut self.data
    }

    pub fn source(&self) -> &Source {
        &self.path
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn ty(&self) -> &Ty {
        &self.ty
    }

    /// Rename the tab without touching the buffer, so unsaved edits survive.
    /// For an unsaved tab only the display name changes.
    pub fn rename_to(&mut self, path: PathBuf) {
        self.name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        self.ty = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| Ty::Suffix(extension.to_lowercase()))
            .unwrap_or(Ty::Unknown);
        self.path = Source::Direct(path);
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    pub fn kind(&self) -> Kind {
        self.data.kind()
    }

    /// Load only a text window. The previous window is discarded.
    pub fn load_text_window(&mut self, offset: u64, max_len: usize) -> io::Result<()> {
        self.load_text_window_as(offset, max_len, None)
    }

    /// The same window, decoded with the encoding the reader named rather than the detected one.
    pub fn load_text_window_as(
        &mut self, offset: u64, max_len: usize, forced: Option<&'static str>,
    ) -> io::Result<()> {
        let Self { data, path, .. } = self;
        match data {
            Data::Text(text) => text.ensure_window_as(path, offset, max_len, forced),
            _ => Err(wrong_kind("text")),
        }
    }

    /// Load the first bytes for a binary or unknown document.
    pub fn load_head(&mut self, max_len: usize) -> io::Result<()> {
        let Self { data, path, .. } = self;
        match data {
            Data::Binary(binary) => {
                binary.head = path.read_range(0, max_len)?;
                Ok(())
            }
            Data::Unknown(unknown) => {
                unknown.head = path.read_range(0, max_len)?;
                Ok(())
            }
            _ => Err(wrong_kind("binary or unknown")),
        }
    }

    /// Load the member list for a directory or archive container.
    pub fn load_container(&mut self) -> io::Result<()> {
        let Self { data, path, .. } = self;
        let Data::Container(container) = data else {
            return Err(wrong_kind("container"));
        };
        if container.loaded {
            return Ok(());
        }

        container.members = path.members()?;
        container.loaded = true;
        Ok(())
    }

    pub fn read_all(&self) -> io::Result<Vec<u8>> {
        self.path.read_all()
    }
}

fn wrong_kind(expected: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("document is not {expected}"))
}
