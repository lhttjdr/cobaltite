//! What a command writes with `-o` is none of the files which it reads.

use std::path::{Path, PathBuf};

/// An error if `target` is one of the files read, by whatever path or link.
pub fn not_a_source(target: &Path, read: &[PathBuf]) -> Result<(), String> {
    match read.iter().find(|r| same_file::is_same_file(target, r).unwrap_or(false)) {
        Some(file) => Err(format!("{}: -o names {}, which is read. Nothing was written; give another file", target.display(), file.display())),
        None => Ok(()),
    }
}
