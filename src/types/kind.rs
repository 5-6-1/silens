pub(crate) mod kind_detect;

use kind_detect::{is_binary_magic, is_container_magic, is_text_name, looks_like_text};
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

/// How many leading bytes are read for content sniffing.
const HEAD_BYTES: usize = 8 * 1024;

/// What a file is, not how it should be displayed.
#[derive(Copy, Clone, Default, Hash, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Bytes decode to characters (code, config, logs, Markdown, ...).
    Text,
    /// An archive or package: it can be walked into (zip, docx, apk, ...).
    Container,
    /// Bytes that do not decode to text (executables, images, media, ...).
    Binary,
    /// Neither the name nor the content decided yet.
    #[default]
    Unknown,
}

impl From<&str> for Kind {
    fn from(ext: &str) -> Self {
        let ext = ext.strip_prefix('.').unwrap_or(ext).to_ascii_lowercase();
        if ext.is_empty() {
            return Self::Unknown;
        }
        // A picture is binary by the same list the image configuration presents, so a suffix
        // added there cannot keep being routed as text here. This is exactly where the three
        // lists used to disagree: `.jpe` was a picture to `kind` and unknown to the viewer, so
        // it opened as a read-only page of its own bytes.
        if crate::types::picture::SUFFIXES.contains(&ext.as_str()) {
            return Self::Binary;
        }

        match ext.as_str() {
            // -----------------------------------------------------------------
            // Containers: archives and packages that can be walked into.
            // -----------------------------------------------------------------
            "zip" | "tar" | "gz" | "tgz" | "bz2" | "tbz2" | "xz" | "txz" | "7z" | "rar" | "zst"
            | "lz4" | "lz" | "z" | "br" | "ar" | "cab" | "deb" | "rpm" | "xar" | "docx"
            | "xlsx" | "pptx" | "docm" | "xlsm" | "pptm" | "odt" | "ods" | "odp" | "odg"
            | "epub" | "apk" | "jar" | "war" | "ear" | "whl" | "vsix" | "nupkg" | "crate"
            | "xpi" | "ipa" | "pkg" | "aab" | "aar" | "egg" | "gem" | "asar" | "cbz" | "cbr"
            | "cbt" | "cb7" | "xps" | "oxps" | "svgz" | "crx" => Self::Container,

            // -----------------------------------------------------------------
            // Text: documents, data, config, source code, markup.
            // -----------------------------------------------------------------
            "txt" | "text" | "md" | "markdown" | "mdx" | "rst" | "adoc" | "asciidoc" | "org"
            | "tex" | "bib" | "typ" | "log" | "diff" | "patch" | "rtf" | "ps" | "eps" | "fb2"
            | "torrent" => Self::Text,

            "json" | "jsonc" | "json5" | "jsonl" | "ndjson" | "yaml" | "yml" | "toml" | "ron"
            | "kdl" | "hjson" | "ini" | "cfg" | "conf" | "config" | "cnf" | "properties"
            | "env" | "lock" | "csv" | "tsv" | "tab" | "psv" | "plist" => Self::Text,

            "xml" | "xsd" | "xsl" | "xslt" | "svg" | "html" | "htm" | "xhtml" | "sgml" | "xaml"
            | "axaml" | "razor" | "cshtml" | "xib" | "storyboard" | "resx" | "resw" => Self::Text,

            "css" | "scss" | "sass" | "less" | "styl" | "js" | "mjs" | "cjs" | "jsx" | "ts"
            | "tsx" | "mts" | "cts" | "vue" | "svelte" | "astro" | "ejs" | "hbs" | "mustache"
            | "pug" | "jade" | "haml" | "slim" | "twig" | "liquid" | "erb" | "ftl" | "vm" => {
                Self::Text
            }

            "c" | "h" | "cpp" | "cc" | "cxx" | "c++" | "hpp" | "hh" | "hxx" | "rs" | "py"
            | "pyi" | "pyw" | "pyx" | "go" | "java" | "kt" | "kts" | "scala" | "sc" | "rb"
            | "php" | "swift" | "pl" | "pm" | "lua" | "r" | "jl" | "cs" | "fs" | "fsx" | "fsi"
            | "vb" | "vbs" | "pas" | "pp" | "asm" | "s" | "f" | "f90" | "f95" | "for" | "ada"
            | "adb" | "ads" | "zig" | "nim" | "nims" | "d" | "erl" | "hrl" | "ex" | "exs"
            | "eex" | "heex" | "leex" | "hs" | "lhs" | "ml" | "mli" | "clj" | "cljs" | "cljc"
            | "edn" | "scm" | "ss" | "lisp" | "el" | "vim" | "rkt" | "vala" | "vapi" | "odin"
            | "gleam" | "dart" | "groovy" | "elm" | "sh" | "bash" | "zsh" | "fish" | "ksh"
            | "csh" | "tcsh" | "bat" | "cmd" | "ps1" | "psm1" | "psd1" | "awk" | "sed" | "make"
            | "mk" | "cmake" | "gradle" | "sbt" | "bazel" | "bzl" | "nix" | "hcl" | "tf"
            | "tfvars" | "proto" | "thrift" | "sql" | "graphql" | "gql" | "rake" | "gemspec"
            | "podspec" | "mm" | "m" => Self::Text,

            "v" | "sv" | "svh" | "vhdl" | "verilog" | "wat" | "wast" | "sol" | "vy" | "move"
            | "cairo" | "qml" | "ui" | "pro" | "g4" | "bnf" | "ebnf" | "y" | "l" | "glsl"
            | "hlsl" | "wgsl" | "metal" | "comp" | "frag" | "vert" | "geom" | "tesc" | "tese"
            | "cu" | "cuh" | "ptx" | "ll" => Self::Text,

            "map" | "sln" | "csproj" | "fsproj" | "vbproj" | "vcxproj" | "props" | "targets"
            | "nuspec" | "cabal" | "nimble" | "am" | "ac" | "m4" | "in" | "ninja" | "build"
            | "rc" | "inf" | "reg" | "url" | "desktop" | "service" | "socket" | "timer"
            | "rules" | "spec" | "pem" | "crt" | "key" | "pub" | "asc" | "http" | "rest"
            | "har" | "geojson" | "topojson" | "code-workspace" | "dot" | "gv" | "puml"
            | "plantuml" | "mmd" | "mermaid" | "drawio" | "srt" | "vtt" | "ass" | "ssa" | "lrc"
            | "m3u" | "m3u8" | "pls" | "cue" | "nfo" | "diz" | "me" | "ans" | "1" | "2" | "3"
            | "4" | "5" | "6" | "7" | "8" | "9" => Self::Text,

            // -----------------------------------------------------------------
            // Binary: bytes that are not meant to be decoded as text.
            // -----------------------------------------------------------------
            "exe" | "msi" | "dll" | "sys" | "drv" | "ocx" | "so" | "dylib" | "a" | "o" | "obj"
            | "lib" | "class" | "wasm" | "bin" | "elf" | "ko" | "pdb" | "com" | "app" | "out"
            | "scr" | "pyc" | "pyo" | "dex" | "rlib" | "rmeta" | "spv" | "ilk" | "exp" => {
                Self::Binary
            }

            "png" | "jpg" | "jpeg" | "jpe" | "gif" | "bmp" | "ico" | "icns" | "webp" | "avif"
            | "heic" | "heif" | "tif" | "tiff" | "jxr" | "psd" | "xcf" | "tga" | "dds" | "exr"
            | "hdr" | "ktx" | "astc" | "cr2" | "cr3" | "nef" | "arw" | "orf" | "rw2" | "dng"
            | "raw" | "pbm" | "pgm" | "ppm" | "pnm" => Self::Binary,

            "mp3" | "wav" | "wave" | "flac" | "ogg" | "oga" | "opus" | "aac" | "m4a" | "wma"
            | "aiff" | "aif" | "aifc" | "amr" | "mid" | "midi" | "dsf" | "dff" | "tta" | "ape"
            | "wv" | "mp4" | "m4v" | "mkv" | "webm" | "avi" | "mov" | "qt" | "wmv" | "flv"
            | "mpg" | "mpeg" | "mpe" | "m2ts" | "vob" | "3gp" | "ogv" | "rm" | "rmvb" | "asf" => {
                Self::Binary
            }

            "pdf" | "doc" | "xls" | "ppt" | "dvi" | "djvu" | "chm" | "mobi" | "azw" | "azw3" => {
                Self::Binary
            }

            "ttf" | "otf" | "woff" | "woff2" | "eot" | "ttc" | "pfb" | "pfa" | "pfm" | "afm" => {
                Self::Binary
            }

            "iso" | "dmg" | "img" | "vhdx" | "vmdk" | "qcow2" => Self::Binary,

            "db" | "sqlite" | "sqlite3" | "mdb" | "accdb" | "realm" | "pkl" | "npy" | "npz"
            | "parquet" | "avro" | "orc" | "arrow" | "h5" | "hdf5" | "nc" | "mat" | "rds"
            | "rdata" | "dta" | "sav" | "feather" | "msgpack" | "cbor" | "bson" | "pickle"
            | "joblib" => Self::Binary,

            "onnx" | "pb" | "tflite" | "pt" | "pth" | "ckpt" | "safetensors" | "gguf" => {
                Self::Binary
            }

            "swf" | "blend" | "sketch" | "keystore" | "jks" | "p12" | "pfx" | "der" | "cer"
            | "gpg" => Self::Binary,

            _ => Self::Unknown,
        }
    }
}
impl From<&Path> for Kind {
    fn from(path: &Path) -> Self {
        if let Some(ext) = path.extension().and_then(|ext| ext.to_str())
            && !ext.is_empty()
        {
            let kind = ext.into();
            if kind != Self::Unknown {
                return kind;
            }
        }
        if let Some(name) = path.file_name().and_then(|name| name.to_str())
            && is_text_name(&name.to_ascii_lowercase())
        {
            Self::Text
        } else {
            Self::Unknown
        }
    }
}
impl From<&PathBuf> for Kind {
    fn from(path: &PathBuf) -> Self {
        Self::from(path.as_path())
    }
}

impl Kind {
    pub fn from_content(head: &[u8]) -> Self {
        if is_container_magic(head) {
            return Self::Container;
        }
        if is_binary_magic(head) {
            return Self::Binary;
        }
        if looks_like_text(head) { Self::Text } else { Self::Binary }
    }
    pub fn classify(path: &Path, head: &[u8]) -> Self {
        match path.into() {
            Self::Unknown => Self::from_content(head),
            Self::Text => match Self::from_content(head) {
                Self::Container => Self::Container,
                Self::Binary => Self::Binary,
                _ => Self::Text,
            },
            known => known,
        }
    }
    pub fn from_file(path: &Path) -> std::io::Result<Self> {
        let hint = path.into();
        if matches!(hint, Self::Container | Self::Binary) {
            return Ok(hint);
        }

        let mut file = File::open(path)?;
        let mut head = [0u8; HEAD_BYTES];
        let read = file.read(&mut head)?;
        Ok(Self::classify(path, &head[..read]))
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Text => "text",
            Self::Container => "container",
            Self::Binary => "binary",
            Self::Unknown => "unknown",
        })
    }
}
