//! The output folder of `analyze`: where it may be, and what of an earlier output is removed (design/analyze-output.md).
//! Only files which analyze wrote are ever removed. Everything is looked at before the first change.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

/// In the output folder while a run writes there, with the names of the files which it removes and then of those which
/// it writes, one JSON string on a line, each before its file is touched; [`REMOVED`] between them. Its lock is held by the run. It goes when the output is whole, so one which is not locked tells
/// of a run which did not come to its end.
const JOURNAL: &str = "analyze.unfinished";
const HEADER: &str = "{\"cobaltite\":\"analyze\",\"output\":\"unfinished\"}\n";
/// The line after the names of an earlier output, once those files are gone: a file of such a name is not from analyze.
const REMOVED: &str = "null\n";
const MANIFEST: &str = "manifest.json";
/// The files of an output beside `units/`.
const FILES: [&str; 11] =
    [MANIFEST, "links.jsonl", "shared.jsonl", "schema.sql", "graph.ndjson", "graph.ndjson.gz", "changes.json", "delete.jsonl", "upsert.jsonl", "upsert.jsonl.gz", "apply.sql"];
/// The ends of the names of the unit files.
const UNIT_FILES: [&str; 2] = [".cgu.gz", ".jsonl"];
/// The first words of `apply.sql`, which no manifest names.
pub const APPLY_SQL: &str = "-- Apply the upper layer: first delete.jsonl, then upsert.jsonl";

/// The output folder with its links and `..` resolved, once it is sure that analyze can write there: not the project,
/// the working folder or `base` (the folders with files of the base), nor one which holds them; absent, empty or an
/// earlier output. Nothing is changed.
pub fn checked(out: &Path, root: &Path, base: &[PathBuf]) -> Result<PathBuf, String> {
    let folder = resolved(out)?;
    let working = std::env::current_dir().map_err(|e| format!("the working folder: {e}"))?;
    let kept = [("the project", root), ("the working folder", working.as_path())];
    for (what, path) in kept.into_iter().chain(base.iter().map(|b| ("the base", b.as_path()))) {
        let path = resolved(path)?;
        // Compared on the disk too, for one folder at two places (a bind mount).
        if let Some(at) = path.ancestors().position(|a| a == folder || same_file::is_same_file(a, &folder).unwrap_or(false)) {
            let is = if at == 0 { "is" } else { "holds" };
            return Err(format!("this folder {is} that of {what} ({}), and analyze writes its output folder anew. Nothing was removed; give -o a folder for the output alone", path.display()));
        }
    }
    if folder.exists() {
        // Another run can begin or end meanwhile: what is seen counts only if none did.
        let state = || Ok::<_, String>((left_by_a_run(&folder)?, fs::metadata(folder.join(MANIFEST)).and_then(|m| m.modified()).ok()));
        let mut before = state()?;
        loop {
            let seen = looked_through(&folder, before.0.as_deref());
            let after = state()?;
            if before == after {
                seen?;
                break;
            }
            before = after;
        }
    }
    Ok(folder)
}

/// A path without `.`, `..` and links, as far as it is there.
fn resolved(path: &Path) -> Result<PathBuf, String> {
    let told = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut at = PathBuf::new();
    for c in std::path::absolute(path).map_err(told)?.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => _ = at.pop(),
            Component::Normal(name) => {
                at.push(name);
                match fs::canonicalize(&at) {
                    Ok(p) => at = p,
                    // Not there; a link which leads nowhere is.
                    Err(e) if e.kind() == ErrorKind::NotFound && fs::symlink_metadata(&at).is_err() => {}
                    Err(e) => return Err(told(e)),
                }
            }
            c => at.push(c),
        }
    }
    Ok(at)
}

/// A file with its lock, which is given back when this is dropped, not only by closing the file: the lock belongs to the
/// open file, and a process which another thread starts has that one too until its program is there. The next look at
/// the lock would take it for that of another run.
struct Locked(File);

impl Drop for Locked {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

fn locked(file: File) -> Result<Locked, String> {
    match file.try_lock() {
        Ok(()) => Ok(Locked(file)),
        Err(TryLockError::WouldBlock) => Err("another analyze is writing into this folder. Nothing was removed; wait for it, or give -o another folder".into()),
        Err(TryLockError::Error(e)) => Err(format!("{JOURNAL} cannot be locked: {e}")),
    }
}

/// The journal of a run which did not come to its end, `None` without one. An error while its run goes on.
fn left_by_a_run(folder: &Path) -> Result<Option<String>, String> {
    let path = folder.join(JOURNAL);
    if !is_plain_file(&path) {
        return Ok(None);
    }
    let told = |e: std::io::Error| format!("{JOURNAL}: {e}");
    let file = match File::open(&path) {
        // Its run ended meanwhile.
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        opened => opened.map_err(told)?,
    };
    let mut file = locked(file)?;
    let mut text = Vec::new();
    file.0.read_to_end(&mut text).map_err(told)?;
    Ok(Some(String::from_utf8_lossy(&text).into_owned()))
}

/// Whether the path is a file itself, not a link to one.
fn is_plain_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

/// A name in the output folder with `/` between its parts, if analyze can have written it.
fn name_of(name: &str) -> Option<String> {
    let mut parts = Vec::new();
    for c in Path::new(name).components() {
        match c {
            Component::Normal(p) => parts.push(p.to_str()?),
            _ => return None,
        }
    }
    let is_ours = match parts[..] {
        [one] => FILES.contains(&one),
        [first, .., last] => first == "units" && UNIT_FILES.iter().any(|e| last.ends_with(e)),
        [] => false,
    };
    is_ours.then(|| parts.join("/"))
}

/// The files which the output with this manifest has, if it is one. The manifest only says which of the names that
/// analyze gives are there: it cannot bring in another one.
fn of_manifest(folder: &Path) -> Option<BTreeSet<String>> {
    let read = |name: &str| -> Option<Value> {
        let path = folder.join(name);
        is_plain_file(&path).then(|| fs::read(path).ok())?.and_then(|b| serde_json::from_slice(&b).ok())
    };
    let m = read(MANIFEST)?;
    let units = m["units"].as_object()?;
    if !m["format"].is_u64() || !m["cobaltite"].is_string() {
        return None;
    }
    let mut names = vec![MANIFEST.to_string()];
    let mut one_of = |file: &Value, own: &[String]| names.extend(own.iter().filter(|n| file.as_str().and_then(name_of).is_some_and(|f| Some(f) == name_of(n))).cloned());
    let of_unit = |unit: &str| UNIT_FILES.map(|e| format!("units/{unit}{e}"));
    let packed = |name: &str| [name.to_string(), format!("{name}.gz")];
    match m["layer"].as_str()? {
        "base" => {
            units.iter().for_each(|(unit, u)| one_of(&u["file"], &of_unit(unit)));
            one_of(&m["graph"]["file"], &packed("graph.ndjson"));
            names.extend(["links.jsonl", "shared.jsonl", "schema.sql"].map(String::from));
        }
        // The manifest of an upper layer names the units of its base too: only those of changes.json have a file here.
        "upper" => {
            let changes = read("changes.json").unwrap_or_default();
            let touched = ["added", "changed"].iter().flat_map(|k| changes[*k].as_array().into_iter().flatten()).map(|u| &u["unit"]);
            for unit in touched.chain(m["analyzed"].as_array().into_iter().flatten()) {
                let unit = unit.as_str().unwrap_or_default();
                one_of(&m["units"][unit]["file"], &of_unit(unit));
            }
            one_of(&m["upsert"]["file"], &packed("upsert.jsonl"));
            names.extend(["changes.json", "delete.jsonl"].map(String::from));
            let mut start = Vec::new();
            let script = folder.join("apply.sql");
            if is_plain_file(&script) && File::open(script).and_then(|f| f.take(APPLY_SQL.len() as u64).read_to_end(&mut start)).is_ok() && start == APPLY_SQL.as_bytes() {
                names.push("apply.sql".into());
            }
        }
        _ => return None,
    }
    Some(names.iter().filter_map(|n| name_of(n)).collect())
}

/// The files in the folder which analyze wrote. An error if it holds others and is no output of analyze, or if one of
/// them has a place where analyze writes: a name of its own, or anything in `units`. Others are left alone.
fn looked_through(folder: &Path, journal: Option<&str>) -> Result<BTreeSet<String>, String> {
    let told = |e: std::io::Error| format!("{e}. Nothing was removed");
    let listed = journal.and_then(|t| t.strip_prefix(HEADER));
    // One which was cut before its first line was whole: its run had not begun to remove or write.
    let is_cut = journal.is_some_and(|t| t != HEADER && HEADER.starts_with(t));
    let manifest = of_manifest(folder);
    let mut foreign = Vec::new();
    if listed.is_none() && manifest.is_none() {
        for e in fs::read_dir(folder).map_err(told)? {
            let name = e.map_err(told)?.file_name();
            if name != JOURNAL || !is_cut {
                foreign.push(name.to_string_lossy().into_owned());
            }
        }
        if foreign.is_empty() {
            return Ok(BTreeSet::new());
        }
        return Err(format!("this folder holds {}, and is no earlier output of analyze. Nothing was removed; give -o a folder which is empty or not there yet, or empty this one yourself", some_of(foreign)));
    }
    let mut ours = manifest.unwrap_or_default();
    // A last line which was cut is no JSON.
    let listed_now = listed.map(|t| t.rsplit_once(&format!("\n{REMOVED}")).map_or(t, |(_, after)| after));
    ours.extend(listed_now.into_iter().flat_map(str::lines).filter_map(|l| serde_json::from_str::<String>(l).ok()).filter_map(|n| name_of(&n)));
    let mut there = BTreeSet::new();
    let mut sort = |name: String, is_file: bool| if is_file && ours.contains(&name) { _ = there.insert(name) } else { foreign.push(name) };
    let mut folders = Vec::new();
    for e in fs::read_dir(folder).map_err(told)? {
        let e = e.map_err(told)?;
        let (name, kind) = (e.file_name().to_string_lossy().into_owned(), e.file_type().map_err(told)?);
        if name == "units" && kind.is_dir() {
            folders.push((e.path(), name));
        } else if name == JOURNAL {
            if listed.is_none() && !is_cut {
                sort(name, false);
            }
        } else if name == "units" || ours.contains(&name) || FILES.iter().any(|f| f.eq_ignore_ascii_case(&name)) {
            sort(name, kind.is_file());
        }
    }
    while let Some((path, name)) = folders.pop() {
        for e in fs::read_dir(path).map_err(told)? {
            let e = e.map_err(told)?;
            let (name, kind) = (format!("{name}/{}", e.file_name().to_string_lossy()), e.file_type().map_err(told)?);
            if kind.is_dir() {
                folders.push((e.path(), name));
            } else {
                sort(name, kind.is_file());
            }
        }
    }
    if foreign.is_empty() {
        return Ok(there);
    }
    Err(format!("this folder is an earlier output of analyze, but {} in it, where analyze writes, is not from analyze. Nothing was removed; move it away, or give -o another folder", some_of(foreign)))
}

/// The first names of a list, and how many more there are.
fn some_of(mut names: Vec<String>) -> String {
    names.sort();
    let more = names.len().saturating_sub(3);
    names.truncate(3);
    if more > 0 { format!("{} and {more} more", names.join(", ")) } else { names.join(", ") }
}

/// An output folder while a run writes into it.
pub struct Output {
    journal: PathBuf,
    file: Locked,
}

impl Output {
    /// Takes the folder, as [`checked`] gave it, for a run which writes `units`, and removes what an earlier output has
    /// there. The files beside them are told by [`Output::writes`].
    pub fn begin(folder: &Path, units: &[String]) -> Result<Output, String> {
        // `units//a/b` is the file of a source outside the project; `..` would lead out of the folder, but the paths of
        // the project have none, so no program comes here with one.
        let units = units.iter().map(|u| name_of(u).ok_or_else(|| format!("internal error: {u} is no name for a file of the output"))).collect::<Result<Vec<_>, _>>()?;
        let told = |e: std::io::Error| format!("{JOURNAL}: {e}. Nothing was removed");
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let journal = folder.join(JOURNAL);
        let mut file = loop {
            let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&journal).map_err(told)?;
            let file = locked(file)?;
            // The run before can have removed it since it was opened: then another run would lock another file.
            let mine = same_file::Handle::from_file(file.0.try_clone().map_err(told)?).map_err(told)?;
            match same_file::Handle::from_path(&journal) {
                Ok(there) if there == mine => break file,
                Ok(_) => {}
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(told(e)),
            }
        };
        let mut text = Vec::new();
        file.0.read_to_end(&mut text).map_err(told)?;
        let text = String::from_utf8_lossy(&text).into_owned();
        // Again, as another run can have written there since the first look.
        let old = match looked_through(folder, Some(&text)) {
            Ok(old) => old,
            Err(e) => {
                if text.is_empty() {
                    let _ = fs::remove_file(&journal);
                }
                return Err(e);
            }
        };
        // The names are on the disk before anything is removed or written. Those which are there stay, also when this
        // run is stopped in the middle of a line.
        let mut lines = String::new();
        if text.starts_with(HEADER) {
            if !text.ends_with('\n') {
                lines.push('\n');
            }
        } else {
            file.0.set_len(0).map_err(told)?;
            lines.push_str(HEADER);
        }
        let line = |name: &String| format!("{}\n", Value::from(name.as_str()));
        lines.extend(old.iter().map(line));
        file.0.seek(SeekFrom::End(0)).and_then(|_| file.0.write_all(lines.as_bytes())).and_then(|()| file.0.sync_data()).map_err(told)?;

        // The manifest first: a folder without one is no layer.
        let first = old.get(MANIFEST).into_iter();
        for name in first.chain(old.iter().filter(|n| *n != MANIFEST)) {
            let path = folder.join(name);
            fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            // The folders in `units` which are empty now.
            for above in path.ancestors().skip(1).take_while(|a| *a != folder) {
                if fs::remove_dir(above).is_err() {
                    break;
                }
            }
        }
        let lines = format!("\n{REMOVED}{}", units.iter().map(line).collect::<String>());
        file.0.write_all(lines.as_bytes()).and_then(|()| file.0.sync_data()).map_err(|e| format!("{JOURNAL}: {e}"))?;
        fs::create_dir_all(folder.join("units")).map_err(|e| e.to_string())?;
        Ok(Output { journal, file })
    }

    /// Before the file `name`, one beside `units`, is written: from now on it is from analyze.
    pub fn writes(&self, name: &str) -> Result<(), String> {
        let mut file = &self.file.0;
        file.write_all(format!("{}\n", Value::from(name)).as_bytes()).and_then(|()| file.sync_data()).map_err(|e| format!("{JOURNAL}: {e}"))
    }

    /// The output is whole: its manifest names its files from now on.
    pub fn finish(self) -> Result<(), String> {
        fs::remove_file(&self.journal).map_err(|e| format!("{}: {e}", self.journal.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A process which another thread starts has the open file of the journal until its program is there. The folder can
    /// be looked at again and taken at once all the same.
    #[test]
    fn free_while_a_process_which_starts_has_the_journal() {
        let path = std::env::temp_dir().join(format!("cobaltite-analyze-started-{}", std::process::id()));
        fs::write(&path, "").unwrap();
        let open = || locked(File::open(&path).unwrap());
        let ours = open().unwrap();
        assert!(open().err().unwrap().contains("another analyze is writing into this folder"));
        // The same open file, as such a process has it.
        let theirs = ours.0.try_clone().unwrap();
        drop(ours);
        drop(open().unwrap());
        drop(theirs);
        fs::remove_file(&path).unwrap();
    }
}
