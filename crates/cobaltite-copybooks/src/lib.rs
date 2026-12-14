//! Copybooks which belong to z/OS, CICS, MQ, OpenTP1, Dialog System or a precompiler rather than to a project.
//! Ours stand in for those of the vendor when a project does not have them.
//!
//! They are written to disk, so that they are found, read and opened the way
//! any copybook is.

use std::io;
use std::path::{Path, PathBuf};

/// The GUI tells our copybooks by this folder (`isBuiltIn` in `paths.ts`).
const FOLDER: &str = "cobaltite-builtin";

/// An SQL precompiler which brings copybooks of its own. These have the same
/// names for several, so it has to be said which one is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Precompiler {
    /// Pro*COBOL.
    Oracle,
    /// That of Db2 for z/OS.
    Db2,
    /// That of Hitachi HiRDB.
    HiRdb,
}

const ORACLE: &[(&str, &str)] = &[
    ("SQLCA.cpy", include_str!("../builtin/oracle/SQLCA.cpy")),
    ("SQLCA5.cpy", include_str!("../builtin/oracle/SQLCA5.cpy")),
    ("ORACA.cpy", include_str!("../builtin/oracle/ORACA.cpy")),
    ("ORACA5.cpy", include_str!("../builtin/oracle/ORACA5.cpy")),
];

const DB2: &[(&str, &str)] = &[
    ("SQLCA.cpy", include_str!("../builtin/db2/SQLCA.cpy")),
    ("SQLDA.cpy", include_str!("../builtin/db2/SQLDA.cpy")),
];

/// Those for 64 bits are for UNIX only.
const HIRDB: &[(&str, &str)] = &[
    ("SQLCA.cpy", include_str!("../builtin/hirdb/SQLCA.cpy")),
    ("SQLDA.cpy", include_str!("../builtin/hirdb/SQLDA.cpy")),
    ("SQLDA64.cpy", include_str!("../builtin/hirdb/SQLDA64.cpy")),
    ("SQLCSNA.cpy", include_str!("../builtin/hirdb/SQLCSNA.cpy")),
    ("SQLCSNA64.cpy", include_str!("../builtin/hirdb/SQLCSNA64.cpy")),
];

const CICS: &[(&str, &str)] = &[
    ("DFHAID.cpy", include_str!("../builtin/cics/DFHAID.cpy")),
    ("DFHBMSCA.cpy", include_str!("../builtin/cics/DFHBMSCA.cpy")),
];

/// The conditions of Language Environment and its services, like CEEDAYS, and those of COBOL.
const LE: &[(&str, &str)] = &[
    ("CEEIGZCT.cpy", include_str!("../builtin/le/CEEIGZCT.cpy")),
    ("IGZIGZCT.cpy", include_str!("../builtin/le/IGZIGZCT.cpy")),
];

/// For the calls of IBM MQ.
const MQ: &[(&str, &str)] = &[
    ("CMQV.cpy", include_str!("../builtin/mq/CMQV.cpy")),
    ("CMQMDV.cpy", include_str!("../builtin/mq/CMQMDV.cpy")),
    ("CMQMDL.cpy", include_str!("../builtin/mq/CMQMDL.cpy")),
    ("CMQODV.cpy", include_str!("../builtin/mq/CMQODV.cpy")),
    ("CMQODL.cpy", include_str!("../builtin/mq/CMQODL.cpy")),
    ("CMQGMOV.cpy", include_str!("../builtin/mq/CMQGMOV.cpy")),
    ("CMQGMOL.cpy", include_str!("../builtin/mq/CMQGMOL.cpy")),
    ("CMQPMOV.cpy", include_str!("../builtin/mq/CMQPMOV.cpy")),
    ("CMQPMOL.cpy", include_str!("../builtin/mq/CMQPMOL.cpy")),
    ("CMQTMV.cpy", include_str!("../builtin/mq/CMQTMV.cpy")),
    ("CMQTML.cpy", include_str!("../builtin/mq/CMQTML.cpy")),
    ("CMQTMC2V.cpy", include_str!("../builtin/mq/CMQTMC2V.cpy")),
    ("CMQTMC2L.cpy", include_str!("../builtin/mq/CMQTMC2L.cpy")),
    ("CMQDLHV.cpy", include_str!("../builtin/mq/CMQDLHV.cpy")),
    ("CMQDLHL.cpy", include_str!("../builtin/mq/CMQDLHL.cpy")),
];

/// For XATMI and TX, the interfaces which OpenTP1 took over from X/Open.
const XOPEN: &[(&str, &str)] = &[
    ("TPSTATUS.cpy", include_str!("../builtin/xopen/TPSTATUS.cpy")),
    ("TPSVCDEF.cpy", include_str!("../builtin/xopen/TPSVCDEF.cpy")),
    ("TPSVCRET.cpy", include_str!("../builtin/xopen/TPSVCRET.cpy")),
    ("TPTYPE.cpy", include_str!("../builtin/xopen/TPTYPE.cpy")),
    ("TXINFDEF.cpy", include_str!("../builtin/xopen/TXINFDEF.cpy")),
    ("TXSTATUS.cpy", include_str!("../builtin/xopen/TXSTATUS.cpy")),
];

/// For the calls of Dialog System of Micro Focus. Programs write the name with its extension,
/// and DS-CNTRL.ANS is another one.
const DIALOG: &[(&str, &str)] = &[("DS-CNTRL.MF", include_str!("../builtin/dialog/DS-CNTRL.MF"))];

/// The folders with our copybooks. To be searched after those of the project,
/// so that its own ones are found first.
pub fn folders(sql: Option<Precompiler>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    // If they cannot be written they are missing, which gets reported.
    let mut add = |name: &str, files| paths.extend(write(&cache().join(FOLDER).join(name), files));
    match sql {
        None => {}
        Some(Precompiler::Oracle) => add("oracle", ORACLE),
        Some(Precompiler::Db2) => add("db2", DB2),
        Some(Precompiler::HiRdb) => add("hirdb", HIRDB),
    }
    // No setting for these: names with DFH are reserved for CICS.
    add("cics", CICS);
    // Nor for these, as little else has such names.
    add("xopen", XOPEN);
    add("mq", MQ);
    add("le", LE);
    add("dialog", DIALOG);
    paths
}

/// Whether it is one of [`folders`]. The copybooks in these end in `.cpy`, whatever those of
/// the project do, or in the extension which programs have to write.
pub fn is_built_in(folder: &Path) -> bool {
    folder.starts_with(cache().join(FOLDER))
}

/// A folder of the user, as others could put their own files in a shared one.
fn cache() -> PathBuf {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let found = if cfg!(windows) {
        folder("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        folder("HOME").map(|h| h.join("Library").join("Caches"))
    } else {
        folder("XDG_CACHE_HOME").or_else(|| folder("HOME").map(|h| h.join(".cache")))
    };
    found.unwrap_or_else(std::env::temp_dir)
}

/// Makes sure the files are there, as they are here.
fn write(folder: &Path, files: &[(&str, &str)]) -> io::Result<PathBuf> {
    for (name, text) in files {
        let path = folder.join(name);
        if std::fs::read(&path).is_ok_and(|found| found == text.as_bytes()) {
            continue;
        }
        std::fs::create_dir_all(folder)?;
        // Another thread may be reading or writing it as well.
        let new = folder.join(format!("{name}.{}-{:?}.tmp", std::process::id(), std::thread::current().id()));
        std::fs::write(&new, text)?;
        let moved = std::fs::rename(&new, &path);
        if moved.is_err() {
            let _ = std::fs::remove_file(&new);
        }
        if !path.is_file() {
            moved?;
        }
    }
    Ok(folder.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_what_is_missing_or_different() {
        let folder = std::env::temp_dir().join(format!("cobaltite-builtin-test-{}", std::process::id()));
        for before in [None, Some("other")] {
            if let Some(text) = before {
                std::fs::write(folder.join("SQLCA.cpy"), text).unwrap();
            }
            write(&folder, ORACLE).unwrap();
            assert_eq!(std::fs::read_to_string(folder.join("SQLCA.cpy")).unwrap(), ORACLE[0].1);
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), ORACLE.len());
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn comp_5_versions_are_the_same_otherwise() {
        let body = |i: usize| ORACLE[i].1.lines().skip(1).collect::<Vec<_>>().join("\n");
        for i in [0, 2] {
            assert_eq!(body(i).replace(" COMP.", " COMP-5."), body(i + 1));
        }
    }

    #[test]
    fn fits_every_source_format() {
        for (name, text) in ORACLE.iter().chain(DB2).chain(HIRDB).chain(CICS).chain(XOPEN).chain(MQ).chain(LE).chain(DIALOG) {
            assert!(text.lines().all(|l| l.len() <= 72 && l.is_ascii() && l.starts_with("      ")), "{name}");
        }
    }
}
