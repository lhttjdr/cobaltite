//! What a command may write over (design/written-files.md): a file which cobaltite made, an empty one, or the one which
//! `-o` names itself. Everything is looked at before the first file is written.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::index_cache::hex;

/// By what a file is known to be one which the command made before.
pub enum Made {
    /// The user named the file itself, so whatever it holds may go.
    Named,
    /// It has the lines of [`marked`] at its end, and was not changed since; or it has just this text, without them.
    Marked(String),
    /// It begins with the first text and has the second one.
    Shape(String, &'static str),
    /// A file of coverage.
    Coverage,
    /// An index of `export` and `find`, of any version.
    Index,
    /// A program for this or another system.
    Program,
}

impl Made {
    fn is(&self, found: &[u8]) -> bool {
        let text = || String::from_utf8_lossy(found).replace('\r', "");
        match self {
            Made::Named => true,
            Made::Marked(own) => {
                let text = text();
                text == own.replace('\r', "") || is_unchanged(&text)
            }
            Made::Shape(start, inside) => {
                let text = text();
                text.starts_with(start) && text.contains(inside)
            }
            Made::Coverage => is_coverage(found),
            Made::Index => serde_json::from_slice::<Value>(found).is_ok_and(|v| v["form"].is_u64() && v["runs"].is_u64() && v["files"].is_object()),
            // ELF, Windows, macOS (one processor or several).
            Made::Program => [&b"\x7fELF"[..], b"MZ", b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe"].iter().any(|m| found.starts_with(m)),
        }
    }
}

/// Whether these are the bytes of a file of coverage.
pub fn is_coverage(found: &[u8]) -> bool {
    serde_json::from_slice::<Value>(found).is_ok_and(|v| v.get("format").and_then(Value::as_str) == Some("cobaltite-coverage"))
}

const MARK: &str = "Made by cobaltite. SHA-256 of the lines above:";

/// A text which people may go on with, with two comment lines at its end by which it is known again as long as nobody
/// changed it. They are at the end so that no line gets another number.
pub fn marked(text: &str, comment: &str) -> String {
    let end = if text.ends_with('\n') { "" } else { "\n" };
    let text = format!("{text}{end}");
    let sum = hex(&Sha256::digest(text.replace('\r', "").as_bytes()));
    format!("{text}{comment}{MARK}\n{comment}{sum}\n")
}

/// `text` has no `\r`, which Git may have added or taken away.
fn is_unchanged(text: &str) -> bool {
    let Some((above, sum)) = text.strip_suffix('\n').and_then(|t| t.rsplit_once('\n')) else { return false };
    let start = above.rfind('\n').map_or(0, |at| at + 1);
    let Some(comment) = above[start..].strip_suffix(MARK) else { return false };
    sum.strip_prefix(comment).is_some_and(|sum| sum == hex(&Sha256::digest(&above.as_bytes()[..start])))
}

/// An error if one of the files is among those which the command read (`read`), by whatever path or link, if two are
/// the same, or if there is a file which is not known as made by cobaltite. Nothing is written.
pub fn checked(targets: &[(PathBuf, Made)], read: &[PathBuf]) -> Result<(), String> {
    let mut names = std::collections::HashSet::new();
    for (path, made) in targets {
        let name = path.to_string_lossy();
        // These systems do not tell names apart by case.
        if !names.insert(if cfg!(any(windows, target_os = "macos")) { name.to_lowercase() } else { name.into_owned() }) {
            return Err(format!("{}: two of the files to write have this name. Nothing was written", path.display()));
        }
        let told = |e: std::io::Error| format!("{}: {e}. Nothing was written", path.display());
        let found = match fs::metadata(path) {
            Ok(m) => m,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(told(e)),
        };
        if found.is_dir() {
            return Err(format!("{}: this is a folder, not a file. Nothing was written", path.display()));
        }
        if let Some(file) = read.iter().find(|r| same_file::is_same_file(path, r).unwrap_or(false)) {
            return Err(format!("{}: this is {}, which is read. Nothing was written; give another file", path.display(), file.display()));
        }
        // A device or a pipe, such as /dev/stdout, holds nothing.
        if matches!(made, Made::Named) || !found.is_file() || found.len() == 0 {
            continue;
        }
        if !made.is(&fs::read(path).map_err(told)?) {
            return Err(format!("{}: this file is not from cobaltite, or was changed since. Nothing was written; move it away, or give another place", path.display()));
        }
    }
    Ok(())
}

/// A new folder in the temporary one of the system, made by this call, so that it may be removed with all in it.
pub fn own_folder(name: &str) -> std::io::Result<PathBuf> {
    let mut n = 0;
    loop {
        let folder = std::env::temp_dir().join(format!("{name}-{}-{n}", std::process::id()));
        match fs::create_dir(&folder) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => n += 1,
            made => return made.map(|()| folder),
        }
    }
}

/// Whether the file has other names, which would keep the old text if a new file took its place.
fn has_other_names(found: &fs::Metadata) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::MetadataExt::nlink(found) > 1;
    #[cfg(not(unix))]
    {
        let _ = found;
        false
    }
}

/// Writes the file whole or not at all: the text goes into a new file beside it, which then takes its place. A link
/// stays, and the file it leads to is written. One with other names (hard links) is written in place.
pub fn write(path: &Path, text: &[u8]) -> std::io::Result<()> {
    let old = match fs::metadata(path) {
        Ok(m) => Some(m),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if old.as_ref().is_some_and(|m| !m.is_file() || has_other_names(m)) || old.is_none() && fs::symlink_metadata(path).is_ok() {
        return fs::write(path, text);
    }
    let to = match &old {
        Some(_) => {
            // One which may not be written is not replaced either.
            OpenOptions::new().write(true).open(path)?;
            fs::canonicalize(path)?
        }
        None => path.to_path_buf(),
    };
    let mut name = to.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.new", std::process::id()));
    let new = to.with_file_name(name);
    let mut file = match OpenOptions::new().write(true).create_new(true).open(&new) {
        Ok(f) => f,
        // The file may be written, but its folder takes no other one.
        Err(e) if e.kind() == ErrorKind::PermissionDenied && old.is_some() => return fs::write(path, text),
        Err(e) => return Err(e),
    };
    let mut put = || {
        file.write_all(text)?;
        if let Some(m) = &old {
            fs::set_permissions(&new, m.permissions())?;
        }
        fs::rename(&new, &to)
    };
    put().inspect_err(|_| _ = fs::remove_file(&new))
}
