//! The index of a project kept between runs of `export` and `find`, so that only the files
//! are indexed again for which something changed: the file, its settings, or what indexing
//! it read besides it ([`ReadInputs`]: the folders listed to find copybooks, which tell
//! whether a copybook comes before the one found or one which was missing is there now, the
//! files read or looked for, and environment variables), and this program itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cobaltite_api::{FileIndex, IndexJob, ReadInputs};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// Changes when what is kept changes its form.
const FORM: u64 = 1;

/// What was kept: for each file, the key it was indexed with, the run in which it was, and
/// what was found.
pub struct Kept {
    pub path: PathBuf,
    pub runs: u64,
    files: BTreeMap<String, (String, FileIndex, u64)>,
}

impl Kept {
    /// What is kept at `path`. If it cannot be read, or is not what this program writes, the
    /// warning says so, and all files are indexed again.
    pub fn load(path: &Path) -> Kept {
        let mut kept = Kept { path: path.to_path_buf(), runs: 0, files: BTreeMap::new() };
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
    pub fn take(&mut self, job: &IndexJob, tool: &str) -> Option<(FileIndex, u64)> {
        let (key, entry, run) = self.files.remove(&job.file)?;
        (key_of(job, &entry.read, tool, &self.path).as_deref() == Some(key.as_str())).then_some((entry, run))
    }

    /// Keeps the entries, those indexed in this run and those taken from before; writes them
    /// to a file next to the one they go to first, so that none is ever half written.
    pub fn save(&self, entries: &[(IndexJob, FileIndex, u64)], tool: &str) -> std::io::Result<()> {
        let mut files = serde_json::Map::new();
        for (job, entry, run) in entries {
            let Some(key) = key_of(job, &entry.read, tool, &self.path) else { continue };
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

/// What this program is: a hash of its own file, as what it finds can change with any change of it.
pub fn tool() -> String {
    let bytes = std::env::current_exe().and_then(std::fs::read).unwrap_or_default();
    hex(&Sha256::digest(&bytes))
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
pub fn key_of(job: &IndexJob, read: &ReadInputs, tool: &str, kept: &Path) -> Option<String> {
    let mut h = Sha256::new();
    let mut part = |tag: &str, bytes: &[u8]| {
        h.update(tag.as_bytes());
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(bytes);
    };
    part("tool", tool.as_bytes());
    part("settings", &serde_json::to_vec(&job.settings).ok()?);
    part("source", &std::fs::read(&job.file).ok()?);
    // What the directives from outside the sources depend on (cobaltite_rules::Directives::gather).
    for variable in ["COBDIR", "COBOPT"].iter().copied().chain(read.variables.iter().map(String::as_str)) {
        part("variable", variable.as_bytes());
        part("value", std::env::var_os(variable).map(|v| v.to_string_lossy().into_owned()).unwrap_or_else(|| "\0none".into()).as_bytes());
    }
    let current = std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    part("current", current.as_bytes());
    let grammars = (!job.settings.grammar_dir.is_empty()).then(|| PathBuf::from(&job.settings.grammar_dir));
    let kept = std::path::absolute(kept).unwrap_or_else(|_| kept.to_path_buf());
    for folder in read.folders.iter().map(PathBuf::from).chain(grammars.clone()) {
        part("folder", folder.to_string_lossy().as_bytes());
        part("listing", listing(&folder, &kept, &job.settings).as_bytes());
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

/// The names in a folder, in order, but not that of the file or folder in it which has
/// `kept`; another text if it is not there. Not those of programs either (an extension of
/// sources which is not one of copybooks), unless the folder is one of the copybook paths, where a
/// copybook can have the extension of programs, or directives may set the extensions (COPYEXT):
/// so a program which is added or removed beside the source does not change the key.
fn listing(folder: &Path, kept: &Path, settings: &cobaltite_api::ParserSettings) -> String {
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
    let keeps_programs = settings.copybook_paths.iter().any(|p| canonical(Path::new(p)) == here)
        || include.iter().any(|p| canonical(&working.join(p)) == here)
        || settings.directives.iter().any(|d| d.to_uppercase().contains("COPYEXT"));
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
