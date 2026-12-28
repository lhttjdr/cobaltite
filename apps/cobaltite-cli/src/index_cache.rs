//! The index of a project kept between runs of `export` and `find`, so that only the files
//! are indexed again for which something changed: the file, its settings, or what indexing
//! it read besides it ([`ReadInputs`]: the folders listed to find copybooks, which tell
//! whether a copybook comes before the one found or one which was missing is there now, the
//! files read or looked for, and environment variables), and this program itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use cobaltite_api::{ClassSources, FileIndex, IndexJob, ReadInputs, CLASS_SOURCES, PREPROCESSING_PROBLEMS};
use cobaltite_project::{ProjectClasses, Workspace};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// Changes when what is kept changes its form.
const FORM: u64 = 1;

/// What was kept: for each file, the key it was indexed with, the run in which it was, and
/// what was found.
pub struct Kept {
    pub path: PathBuf,
    pub runs: u64,
    /// When it was loaded, before any file of this run was read: see [`unchanged_since`].
    started: SystemTime,
    files: BTreeMap<String, (String, FileIndex, u64)>,
}

impl Kept {
    /// What is kept at `path`. If it cannot be read, or is not what this program writes, the
    /// warning says so, and all files are indexed again.
    pub fn load(path: &Path) -> Kept {
        let mut kept = Kept { path: path.to_path_buf(), runs: 0, started: SystemTime::now(), files: BTreeMap::new() };
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return kept,
            Err(e) => {
                eprintln!("{}: {e}; all files are indexed again.", path.display());
                return kept;
            }
        };
        match read(&text) {
            Some((runs, files)) => (kept.runs, kept.files) = (runs, files),
            None => eprintln!("{}: not an index which this program wrote; all files are indexed again.", path.display()),
        }
        kept
    }

    /// The entry of the job, and the run in which it was indexed, if nothing changed for it since.
    pub fn take(&mut self, job: &IndexJob, tool: &Tool) -> Option<(FileIndex, u64)> {
        let (key, entry, run) = self.files.remove(&job.file)?;
        (key_of(job, &entry.read, tool, &self.path).as_deref() == Some(key.as_str())).then_some((entry, run))
    }

    /// Keeps the entries, those indexed in this run and those taken from before; writes them
    /// to a file next to the one they go to first, so that none is ever half written. The keys
    /// are computed now, after the files were read: an entry one of whose inputs changed since the
    /// run began is not kept ([`unchanged_since`]), as its key would be that of the new files with
    /// what was found in the old ones.
    pub fn save(&self, entries: &[(IndexJob, FileIndex, u64)], tool: &Tool) -> std::io::Result<()> {
        let mut files = serde_json::Map::new();
        for (job, entry, run) in entries {
            let Some(key) = key_of(job, &entry.read, tool, &self.path) else { continue };
            if !unchanged_since(job, &entry.read, self.started) {
                continue;
            }
            files.insert(job.file.clone(), json!({ "key": key, "indexed_in": run, "entry": entry }));
        }
        let text = json!({ "form": FORM, "runs": self.runs + 1, "files": files }).to_string();
        if let Some(folder) = self.path.parent().filter(|f| !f.as_os_str().is_empty()) {
            std::fs::create_dir_all(folder)?;
        }
        let name = self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let temporary = self.path.with_file_name(format!("{name}.{}.tmp", std::process::id()));
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, &self.path).inspect_err(|_| _ = std::fs::remove_file(&temporary))
    }
}

fn read(text: &str) -> Option<(u64, BTreeMap<String, (String, FileIndex, u64)>)> {
    let value: Value = serde_json::from_str(text).ok()?;
    if value.get("form")?.as_u64()? != FORM {
        return None;
    }
    let runs = value.get("runs")?.as_u64()?;
    let mut files = BTreeMap::new();
    for (file, kept) in value.get("files")?.as_object()? {
        let key = kept.get("key")?.as_str()?.to_string();
        let run = kept.get("indexed_in")?.as_u64()?;
        let entry: FileIndex = serde_json::from_value(kept.get("entry")?.clone()).ok()?;
        files.insert(file.clone(), (key, entry, run));
    }
    Some((runs, files))
}

/// What the keys of all files of a project have in common.
#[derive(Default)]
pub struct Tool {
    /// What this program is: a hash of its own file, as what it finds can change with any change of it.
    pub hash: String,
    /// Where classes are looked for whose data others get by WITH DATA: only in the keys of files which need them.
    pub classes: Option<Arc<ProjectClasses>>,
}

impl Tool {
    pub fn of(workspace: &Workspace) -> Tool {
        let bytes = std::env::current_exe().and_then(std::fs::read).unwrap_or_default();
        Tool { hash: hex(&Sha256::digest(&bytes)), classes: Some(workspace.class_sources()) }
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The key of a job: a hash of all which what is found in the file depends on. `None` if
/// the file cannot be read, so that it is not kept. `kept` is where the index is kept: it is
/// left out of the listing of a folder which has it, as it is no copybook, and it is written
/// after the keys are taken, so that it would change them on every run. Such a folder is
/// listed where it is the current folder of the compiler, as the project root is for IBM,
/// which looks there first.
pub fn key_of(job: &IndexJob, read: &ReadInputs, tool: &Tool, kept: &Path) -> Option<String> {
    key_on(job, read, tool, kept, cobaltite_semantics::compile_date().ok())
}

/// [`key_of`] on the day `today` (YYYYMMDD; `None` if SOURCE_DATE_EPOCH is not a number), for a unit whose
/// constants use DATE-COMPILED.
fn key_on(job: &IndexJob, read: &ReadInputs, tool: &Tool, kept: &Path, today: Option<i64>) -> Option<String> {
    let mut h = Sha256::new();
    let mut part = |tag: &str, bytes: &[u8]| {
        h.update(tag.as_bytes());
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(bytes);
    };
    part("tool", tool.hash.as_bytes());
    part("settings", &serde_json::to_vec(&job.settings).ok()?);
    part("source", &std::fs::read(&job.file).ok()?);
    // What the directives from outside the sources depend on (cobaltite_rules::Directives::gather).
    for variable in ["COBDIR", "COBOPT"].iter().copied().chain(read.variables.iter().map(String::as_str)) {
        part("variable", variable.as_bytes());
        // [MF] DATE-COMPILED in a level 78 constant is the date of the analysis, or that of SOURCE_DATE_EPOCH
        // (HRLHLHPDF40R): where a constant uses it, the analysis records `DATE-COMPILED=<YYYYMMDD>`, the date it used,
        // which is no variable. A unit analysed on another date than today has no key, so it is analysed again.
        if let Some(used) = variable.strip_prefix("DATE-COMPILED=") {
            (used == today?.to_string()).then_some(())?;
            part("date", used.as_bytes());
            continue;
        }
        // [MF] Where a class has WITH DATA, the other class is looked for in the sources of the project which have classes
        // (HRLHLHOOXT02, 15.2.1). Those which were parsed for it are among `files`; that one was added or removed, has another
        // setting, or has other classes now, so that it would be parsed too, shows here.
        if let Some(used) = variable.strip_prefix(CLASS_SOURCES) {
            (tool.classes.as_ref()?.fingerprint() == used).then_some(())?;
            part("classes", used.as_bytes());
            continue;
        }
        // The preprocessing problems of a unit, as the manifest lists them in its warnings: a change of a
        // problem, such as a missing copybook or a refusal, gives the unit another key.
        if let Some(used) = variable.strip_prefix(PREPROCESSING_PROBLEMS) {
            part("preprocessing", used.as_bytes());
            continue;
        }
        part("value", std::env::var_os(variable).map(|v| v.to_string_lossy().into_owned()).unwrap_or_else(|| "\0none".into()).as_bytes());
    }
    let current = std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    part("current", current.as_bytes());
    let grammars = (!job.settings.grammar_dir.is_empty()).then(|| PathBuf::from(&job.settings.grammar_dir));
    let kept = std::path::absolute(kept).unwrap_or_else(|_| kept.to_path_buf());
    // [MF] The folders of COPYDIR (nge1742953117033), which a $SET in the source can name, are looked in as those of COPYPATH.
    let copy_dirs: Vec<&str> = read.variables.iter().filter_map(|v| v.strip_prefix(cobaltite_cobol::copybooks::COPY_DIR_USED)).collect();
    for folder in read.folders.iter().map(PathBuf::from).chain(grammars.clone()) {
        part("folder", folder.to_string_lossy().as_bytes());
        part("listing", listing(&folder, &kept, &job.settings, &copy_dirs).as_bytes());
    }
    let in_grammars = grammars.iter().flat_map(|g| std::fs::read_dir(g).into_iter().flatten().flatten().map(|e| e.path()));
    for file in read.files.iter().map(PathBuf::from).chain(in_grammars) {
        part("file", file.to_string_lossy().as_bytes());
        match std::fs::read(&file) {
            Ok(bytes) => part("bytes", &bytes),
            Err(_) => part("absent", b""),
        }
    }
    Some(hex(&h.finalize()))
}

/// How far the time of a file may lag the clock: file systems take it from a coarser clock (Linux:
/// the time of the last tick, up to a jiffy, 4 ms at 250 Hz, behind `SystemTime::now`). An edit in
/// that time after `since` may carry an earlier time, which [`unchanged_since`] cannot see; the
/// tests wait longer than this before they edit.
#[cfg(test)]
pub const FILE_TIME_LAG: std::time::Duration = std::time::Duration::from_millis(20);

/// Whether none of the files a key reads ([`key_of`]) was changed since `since`, a time before the
/// file was read for what is kept under the key: the source, the files read or looked for (one
/// made since has a new time), the folders listed (one in which a name was added or removed has a
/// new time) and the grammar folder. A key is computed from the files as they are when it is
/// computed, after the parse; with this check, what is kept under it was found in those same
/// files. A file whose time is after `since` counts as changed; one written just before `since` (a
/// test which writes a file and runs at once) does not. What is left is the `FILE_TIME_LAG` after
/// `since`, in which an edit may carry an earlier time.
pub fn unchanged_since(job: &IndexJob, read: &ReadInputs, since: SystemTime) -> bool {
    let changed = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t > since);
    let grammars = (!job.settings.grammar_dir.is_empty()).then_some(job.settings.grammar_dir.as_str());
    !(changed(Path::new(&job.file)) || read.files.iter().chain(&read.folders).map(String::as_str).chain(grammars).any(|f| changed(Path::new(f))))
}

/// The names in a folder, in order, but not that of the file or folder in it which has
/// `kept`; another text if it is not there. Not those of programs either (an extension of
/// sources which is not one of copybooks), unless the folder is one of the copybook paths, where a
/// copybook can have the extension of programs, or directives may set the extensions (COPYEXT)
/// or the folders (COPYPATH, which is not in $SET, HRCDRHCDIRCQ; COBCPY too), or it is one of `copy_dirs`, those of COPYDIR:
/// so a program which is added or removed beside the source does not change the key.
fn listing(folder: &Path, kept: &Path, settings: &cobaltite_api::ParserSettings, copy_dirs: &[&str]) -> String {
    let canonical = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf()));
    let here = canonical(folder);
    let copybooks: Vec<String> = settings.copybook_extensions_or_default().iter().map(|e| e.trim().trim_start_matches('.').to_lowercase()).collect();
    // The folders of INCLUDE= of Pro*COBOL, whose members have its default extension of sources, `.cob`
    // (19c, 2.3.3.1; 14.7.24, GUID-FEDE115B), relative ones of the current folder as the parser has them.
    let working = match settings.directives_folder.as_str() {
        "" => std::env::current_dir().unwrap_or_default(),
        folder => PathBuf::from(folder),
    };
    let include: Vec<String> = match settings.sql {
        cobaltite_api::SqlPrecompiler::Oracle => {
            let levels: Vec<&[String]> = settings.precompiler_options.iter().map(Vec::as_slice).collect();
            cobaltite_rules::oracle::include_folders(&levels).into_iter().flatten().collect()
        }
        _ => Vec::new(),
    };
    // Those of cobol.dir, directives.mf and cobopt too; where they are refused, the unit has only that.
    let outside = cobaltite_project::outside_directives(settings).unwrap_or_default();
    let keeps_programs = copy_dirs.iter().any(|p| canonical(Path::new(p)) == here)
        || settings.copybook_paths.iter().any(|p| canonical(Path::new(p)) == here)
        || settings.cobcpy.iter().map(PathBuf::from).chain(outside.cobcpy.iter().flatten().cloned()).any(|p| canonical(&working.join(p)) == here)
        || include.iter().any(|p| canonical(&working.join(p)) == here)
        || settings.directives.iter().chain(&outside.outside).any(|d| ["COPYEXT", "COPYPATH"].iter().any(|n| d.to_uppercase().contains(n)));
    let is_program = |name: &str| {
        let Some((_, ext)) = name.rsplit_once('.') else { return false };
        let ext = ext.to_lowercase();
        !copybooks.contains(&ext) && settings.source_extensions.iter().any(|s| s.trim().trim_start_matches('.').eq_ignore_ascii_case(&ext))
    };
    let absolute = std::path::absolute(folder).unwrap_or_else(|_| folder.to_path_buf());
    let skipped = kept.strip_prefix(&absolute).ok().and_then(|rest| rest.components().next()).map(|c| c.as_os_str().to_os_string());
    match std::fs::read_dir(folder) {
        Ok(entries) => {
            let mut names: Vec<String> = entries
                .flatten()
                .map(|e| e.file_name())
                .filter(|name| Some(name) != skipped.as_ref())
                .map(|name| name.to_string_lossy().into_owned())
                .filter(|name| keeps_programs || !is_program(name))
                .collect();
            names.sort();
            names.join("\0")
        }
        Err(_) => "\0absent".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file changed after the time before its parse is not kept: the key computed after the
    /// parse would pair its new bytes with what was found in the old ones (docs/ai/graph-export/units.md,
    /// "Drill down to one program"). A file not changed since is kept; a copybook read, and one
    /// looked for which was made since, count too.
    #[test]
    fn unchanged_since_the_parse() {
        let dir = std::env::temp_dir().join(format!("cobaltite-unchanged-since-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (source, book, absent) = (dir.join("p.cbl"), dir.join("BOOK.cpy"), dir.join("NEW.cpy"));
        std::fs::write(&source, "old").unwrap();
        std::fs::write(&book, "old").unwrap();
        let job = IndexJob { file: source.to_string_lossy().into_owned(), settings: Default::default() };
        let read = ReadInputs { folders: Vec::new(), files: vec![book.to_string_lossy().into_owned(), absent.to_string_lossy().into_owned()], variables: Vec::new() };
        let settle = || std::thread::sleep(FILE_TIME_LAG * 3);
        settle();
        let before_parse = SystemTime::now();
        assert!(unchanged_since(&job, &read, before_parse));
        settle();
        std::fs::write(&source, "new").unwrap();
        assert!(!unchanged_since(&job, &read, before_parse), "the source changed during the parse");
        settle();
        let before_parse = SystemTime::now();
        assert!(unchanged_since(&job, &read, before_parse));
        settle();
        std::fs::write(&book, "new").unwrap();
        assert!(!unchanged_since(&job, &read, before_parse), "a copybook changed during the parse");
        settle();
        let before_parse = SystemTime::now();
        settle();
        std::fs::write(&absent, "made").unwrap();
        assert!(!unchanged_since(&job, &read, before_parse), "a copybook looked for was made during the parse");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A program added to or removed from a folder of COPYPATH (HRCDRHCDIRCQ) or COBCPY changes the key, as a
    /// copybook there can have the extension of programs; beside the source it does not.
    #[test]
    fn programs_count_in_the_folders_of_copypath_hrcdrhcdircq() {
        let dir = std::env::temp_dir().join(format!("cobaltite-listing-copypath-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("X.cbl"), "").unwrap();
        let kept = dir.join("kept");
        let plain = cobaltite_api::ParserSettings { source_extensions: vec!["cbl".into()], ..Default::default() };
        assert!(!listing(&dir, &kept, &plain, &[]).contains("X.cbl"));
        let folder = dir.to_string_lossy().into_owned();
        let copypath = cobaltite_api::ParserSettings { directives: vec![format!("COPYPATH\"{folder}\"")], ..plain.clone() };
        assert!(listing(&dir, &kept, &copypath, &[]).contains("X.cbl"));
        let cobcpy = cobaltite_api::ParserSettings { cobcpy: vec![folder], ..plain.clone() };
        assert!(listing(&dir, &kept, &cobcpy, &[]).contains("X.cbl"));
        // The folders of COPYDIR (nge1742953117033), which a $SET can give, and no other folder.
        let (here, other) = (dir.join("."), dir.join("other"));
        assert!(listing(&dir, &kept, &plain, &[here.to_str().unwrap()]).contains("X.cbl"));
        assert!(!listing(&dir, &kept, &plain, &[other.to_str().unwrap()]).contains("X.cbl"));
        // From cobol.dir and directives.mf too (HHBUCHCOMP09; chw1776857187575 of Visual COBOL 12.0).
        for (name, text) in [("cobol.dir", "COPYPATH(books)\n"), ("directives.mf", "@root\n[*.cbl]\nCOPYPATH(books)\n")] {
            let project = dir.join(name.replace('.', "-"));
            std::fs::create_dir_all(&project).unwrap();
            let settings = cobaltite_api::ParserSettings {
                dialect: cobaltite_api::Dialect::Mf,
                directives_folder: project.to_string_lossy().into_owned(),
                directives_source: project.join("P.cbl").to_string_lossy().into_owned(),
                ..plain.clone()
            };
            assert!(!listing(&dir, &kept, &settings, &[]).contains("X.cbl"), "{name}");
            std::fs::write(project.join(name), text).unwrap();
            assert!(listing(&dir, &kept, &settings, &[]).contains("X.cbl"), "{name}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// [MF] DATE-COMPILED in a level 78 constant (HRLHLHPDF40R) is the date of the analysis, which records SOURCE_DATE_EPOCH
    /// and `DATE-COMPILED=<date used>` where a constant uses it: the key of such a unit changes with the date, a unit
    /// analysed on another date than today has none (so it is analysed again), and the key of other units stays.
    #[test]
    fn the_date_counts_where_date_compiled_is_used_hrlhlhpdf40r() {
        let dir = std::env::temp_dir().join(format!("cobaltite-key-date-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("p.cbl");
        std::fs::write(&source, "source").unwrap();
        let job = IndexJob { file: source.to_string_lossy().into_owned(), settings: Default::default() };
        let dated = |date: &str| ReadInputs { folders: Vec::new(), files: Vec::new(), variables: vec![format!("DATE-COMPILED={date}"), "SOURCE_DATE_EPOCH".into()] };
        let plain = ReadInputs { folders: Vec::new(), files: Vec::new(), variables: Vec::new() };
        let tool = Tool { hash: "t".into(), classes: None };
        let keys = |epoch: &str| {
            std::env::set_var("SOURCE_DATE_EPOCH", epoch);
            [dated("20241225"), dated("20241226"), plain.clone()].map(|read| key_of(&job, &read, &tool, &dir))
        };
        // 2024-12-25 and 2024-12-26 in UTC.
        let (one, two) = (keys("1735084800"), keys("1735171200"));
        std::env::remove_var("SOURCE_DATE_EPOCH");
        assert!(one[0].is_some() && one[1].is_none(), "{one:?}");
        assert!(two[0].is_none() && two[1].is_some(), "{two:?}");
        assert_ne!(one[0], two[1]);
        assert!(one[2].is_some() && one[2] == two[2]);
        // Without SOURCE_DATE_EPOCH the day is that of the computer: two dates, each on its own day, give two keys.
        let first = key_on(&job, &dated("20241225"), &tool, &dir, Some(20241225));
        let second = key_on(&job, &dated("20241226"), &tool, &dir, Some(20241226));
        assert!(first.is_some() && second.is_some() && first != second, "{first:?} {second:?}");
        assert_eq!(key_on(&job, &dated("20241225"), &tool, &dir, Some(20241226)), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The preprocessing problems of a unit, which the graph puts in its warnings, are in its key: two units
    /// which differ only in that hash have different keys (docs/ai/graph-export/units.md, "Units, keys and the
    /// manifest").
    #[test]
    fn preprocessing_problems_count_in_the_key() {
        let dir = std::env::temp_dir().join(format!("cobaltite-key-problems-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("p.cbl");
        std::fs::write(&source, "source").unwrap();
        let job = IndexJob { file: source.to_string_lossy().into_owned(), settings: Default::default() };
        let tool = Tool { hash: "t".into(), classes: None };
        let with = |hash: Option<&str>| {
            let mut read = ReadInputs { folders: Vec::new(), files: Vec::new(), variables: Vec::new() };
            if let Some(hash) = hash {
                read.variables.push(format!("{PREPROCESSING_PROBLEMS}{hash}"));
            }
            key_of(&job, &read, &tool, &dir)
        };
        let (one, two, none) = (with(Some("1111")), with(Some("2222")), with(None));
        assert!(one.is_some() && two.is_some() && none.is_some(), "{one:?} {two:?} {none:?}");
        assert!(one != two && one != none && two != none, "{one:?} {two:?} {none:?}");
        assert_eq!(with(Some("1111")), one);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
