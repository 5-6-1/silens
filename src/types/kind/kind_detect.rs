//! Detecting what a file is: by name, by magic number, by content.

/// Well-known extension-less names that are always text.
pub(crate) fn is_text_name(name: &str) -> bool {
    const EXACT: &[&str] = &[
        "readme",
        "license",
        "licence",
        "copying",
        "notice",
        "authors",
        "contributors",
        "changelog",
        "changes",
        "history",
        "install",
        "todo",
        "makefile",
        "gnumakefile",
        "dockerfile",
        "containerfile",
        "justfile",
        "rakefile",
        "gemfile",
        "podfile",
        "brewfile",
        "procfile",
        "vagrantfile",
        "tiltfile",
        "jenkinsfile",
        "fastfile",
        "appfile",
        "matchfile",
        "dangerfile",
        "berksfile",
        "cheffile",
        "snakefile",
        "sconstruct",
        "sconscript",
        "kconfig",
        "pkgbuild",
        "apkbuild",
        "ebuild",
        "taskfile",
        "caddyfile",
        "build",
        "workspace",
        "configure",
        ".gitignore",
        ".gitattributes",
        ".gitmodules",
        ".gitconfig",
        ".mailmap",
        ".editorconfig",
        ".npmrc",
        ".nvmrc",
        ".yarnrc",
        ".prettierrc",
        ".eslintrc",
        ".babelrc",
        ".clang-format",
        ".clang-tidy",
        ".dockerignore",
        ".npmignore",
        ".htaccess",
        ".keep",
        ".gitkeep",
        ".bashrc",
        ".bash_profile",
        ".zshrc",
        ".zprofile",
        ".profile",
        ".vimrc",
        ".inputrc",
        ".screenrc",
        ".curlrc",
        ".wgetrc",
        ".netrc",
        ".flake8",
        ".pylintrc",
        ".envrc",
        ".prettierignore",
        ".eslintignore",
        ".stylelintrc",
        ".swcrc",
        ".browserslistrc",
    ];

    EXACT.contains(&name)
        || name.starts_with("readme")
        || name.starts_with("license")
        || name.starts_with("licence")
        || name.starts_with("copying")
        || name.starts_with("changelog")
        || name.starts_with("notice")
        || name.starts_with("authors")
        || name.starts_with("dockerfile.")
        || name.starts_with("containerfile.")
        || name.starts_with(".env")
}

/// Archive/package signatures that mean "container".
pub(crate) fn is_container_magic(head: &[u8]) -> bool {
    head.starts_with(b"PK\x03\x04") // zip local header
        || head.starts_with(b"PK\x05\x06") // empty zip
        || head.starts_with(b"PK\x07\x08") // spanned zip
        || head.starts_with(&[0x1F, 0x8B]) // gzip
        || head.starts_with(b"BZh") // bzip2
        || head.starts_with(&[0xFD, b'7', b'z', b'X', b'Z', 0x00]) // xz
        || head.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) // zstd
        || head.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) // 7z
        || head.starts_with(b"Rar!\x1A\x07") // rar
        || head.starts_with(b"!<arch>\n") // ar / deb
        || head.starts_with(b"MSCF") // cab
        || head.starts_with(b"xar!") // xar / pkg
        || head.starts_with(&[0xED, 0xAB, 0xEE, 0xDB]) // rpm
        || head.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) // OLE/CFB
        || head.starts_with(b"Cr24") // crx
        || head.starts_with(&[0x04, 0x22, 0x4D, 0x18]) // lz4
        || head.starts_with(&[0x1F, 0x9D]) // compress .Z
        || (head.len() >= 262 && &head[257..262] == b"ustar") // tar
}

/// Unambiguous binary signatures that should not be decoded as text.
pub(crate) fn is_binary_magic(head: &[u8]) -> bool {
    if head.starts_with(b"\x7FELF")
        || head.starts_with(b"\x00asm")
        || head.starts_with(b"%PDF-")
        || head.starts_with(b"SQLite format 3\0")
        || head.starts_with(b"bplist00")
        || head.starts_with(b"dex\n")
        || head.starts_with(b"wOFF")
        || head.starts_with(b"wOF2")
        || head.starts_with(b"OTTO")
        || head.starts_with(b"OggS")
        || head.starts_with(b"fLaC")
        || head.starts_with(b"FLV\x01")
        || head.starts_with(b"FWS")
        || head.starts_with(b"CWS")
        || head.starts_with(b"ZWS")
        || head.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
        || head.starts_with(&[0xFF, 0xD8, 0xFF])
        || head.starts_with(&[0xCA, 0xFE, 0xBA, 0xBE])
        || head.starts_with(&[0x1A, 0x45, 0xDF, 0xA3])
        || head.starts_with(&[0xFE, 0xED, 0xFA, 0xCE])
        || head.starts_with(&[0xCE, 0xFA, 0xED, 0xFE])
        || head.starts_with(&[0xFE, 0xED, 0xFA, 0xCF])
        || head.starts_with(&[0xCF, 0xFA, 0xED, 0xFE])
    {
        return true;
    }

    if head.len() >= 12 && &head[4..8] == b"ftyp" {
        return true;
    }

    if head.len() >= 12
        && &head[0..4] == b"RIFF"
        && (&head[8..12] == b"WAVE" || &head[8..12] == b"AVI " || &head[8..12] == b"WEBP")
    {
        return true;
    }

    if head.starts_with(b"ID3") && head.len() >= 4 && (2..=4).contains(&head[3]) {
        return true;
    }

    // Windows PE: only trust "MZ" when the PE header is actually there.
    if head.starts_with(b"MZ") && head.len() >= 0x40 {
        let offset = u32::from_le_bytes([head[0x3C], head[0x3D], head[0x3E], head[0x3F]]) as usize;
        if offset + 4 <= head.len() && &head[offset..offset + 4] == b"PE\0\0" {
            return true;
        }
    }

    head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a")
}

/// Cheap text heuristic: no NUL, few control bytes.
pub(crate) fn looks_like_text(head: &[u8]) -> bool {
    if head.is_empty() || has_text_bom(head) {
        return true;
    }

    let mut controls = 0usize;
    for &byte in head {
        if byte == 0 {
            return false;
        }
        if is_disallowed_control(byte) {
            controls += 1;
        }
    }

    controls * 100 <= head.len() * 5
}

pub(crate) fn has_text_bom(head: &[u8]) -> bool {
    head.starts_with(&[0xEF, 0xBB, 0xBF]) // UTF-8
        || head.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) // UTF-32 LE
        || head.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) // UTF-32 BE
        || head.starts_with(&[0xFF, 0xFE]) // UTF-16 LE
        || head.starts_with(&[0xFE, 0xFF]) // UTF-16 BE
}

pub(crate) fn is_disallowed_control(byte: u8) -> bool {
    matches!(byte, 0x01..=0x08 | 0x0B | 0x0E..=0x1A | 0x1C..=0x1F | 0x7F)
}
