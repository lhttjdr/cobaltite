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
    /// OpenESQL of Micro Focus.
    OpenEsql,
}

/// Dialog System of Micro Focus has two copybooks with the same name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSystem {
    /// The names which a program uses tell which one it is for, see [`is_meant`].
    #[default]
    ByNames,
    /// For graphical screens.
    Graphical,
    /// For character mode.
    Character,
}

const ORACLE: &[(&str, &str)] = &[
    ("SQLCA.cpy", include_str!("../builtin/oracle/SQLCA.cpy")),
    ("SQLCA5.cpy", include_str!("../builtin/oracle/SQLCA5.cpy")),
    ("ORACA.cpy", include_str!("../builtin/oracle/ORACA.cpy")),
    ("ORACA5.cpy", include_str!("../builtin/oracle/ORACA5.cpy")),
    // EXEC SQL INCLUDE SQLCA.ANX: the SQLCA which is EXTERNAL (Pro*COBOL Programmer's Guide 10.2, 2-20).
    ("SQLCA.ANX", include_str!("../builtin/oracle/SQLCA.ANX")),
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

/// OpenESQL brings only its SQLCA here; its SQLDA is not executed.
const OPEN_ESQL: &[(&str, &str)] = &[("SQLCA.cpy", include_str!("../builtin/openesql/SQLCA.cpy"))];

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
    ("TPRETURN.cpy", include_str!("../builtin/xopen/TPRETURN.cpy")),
    ("TPSTATUS.cpy", include_str!("../builtin/xopen/TPSTATUS.cpy")),
    ("TPSVCDEF.cpy", include_str!("../builtin/xopen/TPSVCDEF.cpy")),
    ("TPSVCRET.cpy", include_str!("../builtin/xopen/TPSVCRET.cpy")),
    ("TPTYPE.cpy", include_str!("../builtin/xopen/TPTYPE.cpy")),
    ("TXINFDEF.cpy", include_str!("../builtin/xopen/TXINFDEF.cpy")),
    ("TXSTATUS.cpy", include_str!("../builtin/xopen/TXSTATUS.cpy")),
];

/// For the calls of Dialog System of Micro Focus, for graphical screens. Programs write the name
/// with its extension. Its DS-CNTRL.ANS is not known.
const DIALOG: &[(&str, &str)] = &[("DS-CNTRL.MF", include_str!("../builtin/dialog/DS-CNTRL.MF"))];

/// [MF] For the tests of the Micro Focus Unit Testing Framework, which `cobaltite test` runs.
const MFUNIT: &[(&str, &str)] = &[
    ("mfunit.cpy", include_str!("../builtin/mfunit/mfunit.cpy")),
    ("mfunit_prototypes.cpy", include_str!("../builtin/mfunit/mfunit_prototypes.cpy")),
];

/// The same for character mode: see [`is_meant`].
const DIALOG_CHARACTER: &[(&str, &str)] = &[
    ("DS-CNTRL.MF", include_str!("../builtin/dialog-character/DS-CNTRL.MF")),
    ("DS-CNTRL.ANS", include_str!("../builtin/dialog-character/DS-CNTRL.ANS")),
];

/// What only the copybooks for character mode have, of what programs use.
const ONLY_IN_CHARACTER_MODE: &[&str] = &[
    "DS-SYSTEM-ERROR-NO",
    "DS-NOT-INITIALIZED",
    "DS-PROC-NO",
    "DS-PROC-TYPE",
    "DS-PANEL-NAME",
    "DS-MOUSE-DETAILS",
    "DS-OUTPUT-MOUSE-X",
    "DS-OUTPUT-MOUSE-Y",
    "DS-OUTPUT-MOUSE-FLD",
    "DS-OUTPUT-MOUSE-OCCURRENCE",
    "DS-MULTI-POP",
    "DS-TRACE-ON",
    "DS-TRACE-OFF",
    "DS-WHAT-SET",
];

/// The folders with our copybooks. To be searched after those of the project,
/// so that its own ones are found first.
pub fn folders(sql: Option<Precompiler>, dialog: DialogSystem) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    // If they cannot be written they are missing, which gets reported.
    let mut add = |name: &str, files| paths.extend(write(&cache().join(FOLDER).join(name), files));
    match sql {
        None => {}
        Some(Precompiler::Oracle) => add("oracle", ORACLE),
        Some(Precompiler::Db2) => add("db2", DB2),
        Some(Precompiler::HiRdb) => add("hirdb", HIRDB),
        Some(Precompiler::OpenEsql) => add("openesql", OPEN_ESQL),
    }
    // No setting for these: names with DFH are reserved for CICS.
    add("cics", CICS);
    // Nor for these, as little else has such names.
    add("xopen", XOPEN);
    add("mq", MQ);
    add("le", LE);
    add("mfunit", MFUNIT);
    match dialog {
        DialogSystem::ByNames => {
            add("dialog-by-names/graphical", DIALOG);
            add("dialog-by-names/character", DIALOG_CHARACTER);
        }
        DialogSystem::Graphical => add("dialog-graphical", DIALOG),
        DialogSystem::Character => add("dialog-character", DIALOG_CHARACTER),
    }
    paths
}

/// Whether it is one of [`folders`]. The copybooks in these end in `.cpy`, whatever those of
/// the project do, or in the extension which programs have to write.
pub fn is_built_in(folder: &Path) -> bool {
    folder.starts_with(cache().join(FOLDER))
}

/// The name of a file of one of [`folders`] relative to where they all are, with `/`, as
/// `oracle/SQLCA.cpy`: the same on every machine. `None` for another file.
pub fn built_in_name(file: &Path) -> Option<String> {
    file.strip_prefix(cache().join(FOLDER)).ok().map(|rest| rest.to_string_lossy().replace('\\', "/"))
}

/// Whether one of [`folders`] is to be searched for a copybook of this name. For
/// [`DialogSystem::ByNames`] the names which the program itself uses tell which one is meant. If there are none it is the one for graphical screens.
pub fn is_meant(folder: &Path, name: &str, source_file: Option<&Path>) -> bool {
    let by_names = cache().join(FOLDER).join("dialog-by-names");
    if !folder.starts_with(&by_names) {
        return true;
    }
    let is_for_characters = folder.starts_with(by_names.join("character"));
    if !name.to_ascii_uppercase().starts_with("DS-CNTRL.") {
        return false;
    }
    let text = source_file.and_then(|f| std::fs::read(f).ok()).unwrap_or_default();
    is_for_characters == uses_character_mode(&text)
}

fn uses_character_mode(text: &[u8]) -> bool {
    let words = text.split(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')));
    words.filter(|w| w.len() > 3).any(|w| ONLY_IN_CHARACTER_MODE.iter().any(|n| w.eq_ignore_ascii_case(n.as_bytes())))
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
    fn only_those_for_character_mode_have_these_names() {
        assert!(!uses_character_mode(DIALOG[0].1.as_bytes()));
        for (name, text) in DIALOG_CHARACTER {
            let has = |n: &&&str| uses_character_mode(text.as_bytes()) && text.contains(&format!(" {n}"));
            let missing: Vec<_> = ONLY_IN_CHARACTER_MODE.iter().filter(|n| !has(n)).collect();
            // The other one has no names for the mouse and for tracing.
            assert_eq!(missing.len(), if *name == "DS-CNTRL.MF" { 0 } else { 9 }, "{missing:?}");
        }
    }

    #[test]
    fn fits_every_source_format() {
        for (name, text) in ORACLE.iter().chain(DB2).chain(HIRDB).chain(OPEN_ESQL).chain(CICS).chain(XOPEN).chain(MQ).chain(LE).chain(DIALOG).chain(DIALOG_CHARACTER) {
            assert!(text.lines().all(|l| l.len() <= 72 && l.is_ascii() && l.starts_with("      ")), "{name}");
        }
    }
}
