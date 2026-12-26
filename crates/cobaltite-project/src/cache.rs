//! What [`rules_of`](crate::rules_of), [`outside_directives`](crate::outside_directives) and
//! [`syntax_of`](crate::syntax_of) find for settings, kept for this process, so that the many files of a
//! project (the indexer of docs/ai/ai-loop.md, `export`, `find`, the language server) do not load the same rule
//! files and read the same `cobol.dir` once per file and several times for each.
//!
//! What is kept is right as long as all it was found from is the same: the settings it was asked with and the
//! environment variables COBDIR and COBOPT (in the key), for the directives the platform of the rules (in the key,
//! as a rule file can be changed in place), and the files it read or looked for and the other
//! variables it used, as [`cobaltite_core::inputs`] records them. Before a kept value is given, each such file
//! is looked at again:
//!
//! - its size and times (written; created; on UNIX also changed and the inode), or that it is not there, must
//!   be the same;
//! - a value found from a file written less than [`COARSE`] before is not kept, as a later write (also one
//!   while the value was found) may leave the same time of writing: the next call finds it again.
//!
//! A kept value tells what it was found from to [`cobaltite_core::inputs`] again, so that a cache of what was
//! found in a source (the index of `export` and `find`, cobaltite-cli index_cache) still has these inputs in
//! its key.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use cobaltite_core::inputs::{self, Inputs};

/// How long after a write another one may leave the same time of writing: FAT has 2 seconds.
const COARSE: Duration = Duration::from_secs(2);

/// So many kept values at most, of one kind; then they are all dropped. Settings which change often (as the
/// directives being written in an editor) would otherwise grow it without end.
const MOST: usize = 256;

/// What tells that a file changed, short of reading it; `None` where it is not there.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    len: u64,
    written: Option<SystemTime>,
    created: Option<SystemTime>,
    /// The time its inode changed and the inode, on UNIX: a time of writing set back (as by `touch -d` or
    /// `cp -p`) changes the first, a file put in its place the second.
    #[cfg(unix)]
    inode: (i64, i64, u64, u64),
}

fn stamp(path: &std::path::Path) -> Option<Stamp> {
    let m = std::fs::metadata(path).ok()?;
    #[cfg(unix)]
    let inode = {
        use std::os::unix::fs::MetadataExt;
        (m.ctime(), m.ctime_nsec(), m.ino(), m.dev())
    };
    Some(Stamp {
        len: m.len(),
        written: m.modified().ok(),
        created: m.created().ok(),
        #[cfg(unix)]
        inode,
    })
}

/// A file which what is kept was found from.
struct Seen {
    path: PathBuf,
    stamp: Option<Stamp>,
}

impl Seen {
    fn same(&self) -> bool {
        stamp(&self.path) == self.stamp
    }
}

struct Kept<T> {
    value: T,
    inputs: Inputs,
    files: Vec<Seen>,
    variables: Vec<(String, Option<OsString>)>,
}

impl<T> Kept<T> {
    fn same(&self) -> bool {
        self.files.iter().all(Seen::same) && self.variables.iter().all(|(name, value)| std::env::var_os(name) == *value)
    }
}

/// Values of one kind, by key.
pub(crate) struct Cache<T>(Mutex<BTreeMap<String, Arc<Kept<T>>>>);

thread_local! {
    /// How many values were found rather than taken from a cache, on this thread.
    static FOUND: Cell<u64> = const { Cell::new(0) };
    /// Whether nothing is taken from a cache, on this thread ([`without_cache`]).
    static BYPASS: Cell<bool> = const { Cell::new(false) };
}

/// How many values the caches of this crate found rather than kept, on this thread.
#[cfg(test)]
pub(crate) fn found() -> u64 {
    FOUND.with(Cell::get)
}

/// Runs `f` without taking or keeping anything in the caches of this crate, on this thread: what it finds
/// is found again each time, as before there were any. For measuring them (tests/settings_cache.rs).
#[doc(hidden)]
pub fn without_cache<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            BYPASS.with(|b| b.set(self.0));
        }
    }
    let _back = Back(BYPASS.with(|b| b.replace(true)));
    f()
}

/// Tells again what was read to find a value, to a recording around (see the module).
fn tell(read: &Inputs) {
    read.folders.iter().for_each(|f| inputs::folder(f));
    read.files.iter().for_each(|f| inputs::file(f));
    read.contents.iter().for_each(|(f, all)| all.iter().for_each(|c| inputs::had(f, c.as_deref())));
    read.variables.iter().for_each(|v| inputs::variable(v));
}

impl<T: Clone> Cache<T> {
    pub(crate) const fn new() -> Cache<T> {
        Cache(Mutex::new(BTreeMap::new()))
    }

    /// The value kept for `key`, if nothing it was found from changed; else that which `find` finds, which is
    /// then kept.
    pub(crate) fn get(&self, key: String, find: impl FnOnce() -> T) -> T {
        if BYPASS.with(Cell::get) {
            FOUND.with(|n| n.set(n.get() + 1));
            return find();
        }
        // Looked at outside the lock, so that threads do not wait for each other's files.
        let kept = self.0.lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned();
        if let Some(k) = kept.filter(|k| k.same()) {
            tell(&k.inputs);
            return k.value.clone();
        }
        // Not under the lock: finding can take another value of the caches, and other threads go on.
        let started = SystemTime::now();
        let (value, read) = inputs::recorded(find);
        FOUND.with(|n| n.set(n.get() + 1));
        tell(&read);
        if let Some(kept) = Self::to_keep(&value, read, started) {
            let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
            if all.len() >= MOST {
                all.clear();
            }
            all.insert(key, Arc::new(kept));
        }
        value
    }

    /// What to keep of a value found from `read`, finding having started at `started`; `None` if it cannot be
    /// told later whether these changed: a folder was listed, or a file was written less than [`COARSE`] before
    /// it was found or while it was, or its time of writing cannot be told.
    fn to_keep(value: &T, read: Inputs, started: SystemTime) -> Option<Kept<T>> {
        if !read.folders.is_empty() {
            return None;
        }
        let mut files = Vec::new();
        for path in &read.files {
            let stamp = stamp(path);
            // By the time of writing. The time the inode changed (UNIX) is not taken here: setting the time of
            // writing back sets it to now, and such a file would never be kept; a change of it still makes the
            // stamp differ.
            match stamp.as_ref().map(|s| s.written) {
                // Not there.
                None => {}
                Some(Some(at)) if at + COARSE <= started => {}
                Some(_) => return None,
            }
            files.push(Seen { path: path.clone(), stamp });
        }
        let variables = read.variables.iter().map(|v| (v.clone(), std::env::var_os(v))).collect();
        Some(Kept { value: value.clone(), inputs: read, files, variables })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_api::{Dialect, ParserSettings};
    use cobaltite_core::sources::canonical_name;
    use std::path::Path;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[(&str, &str)]) -> Folder {
            let root = std::env::temp_dir().join(format!("cobaltite-project-cache-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            for (path, text) in files {
                std::fs::write(root.join(path), text).unwrap();
            }
            Folder(PathBuf::from(&*canonical_name(&root)))
        }

        fn write(&self, name: &str, text: &str) {
            std::fs::write(self.0.join(name), text).unwrap();
        }

        /// Sets the time of writing back, as if the file had been written long ago.
        fn age(&self, name: &str) {
            let file = std::fs::OpenOptions::new().write(true).open(self.0.join(name)).unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(3600)).unwrap();
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn mf(folder: &Folder, rules: &[&str]) -> ParserSettings {
        ParserSettings {
            dialect: Dialect::Mf,
            directives_folder: folder.0.to_string_lossy().into_owned(),
            rules: rules.iter().map(|r| folder.0.join(r).to_string_lossy().into_owned()).collect(),
            ..ParserSettings::default()
        }
    }

    fn tabs(settings: &ParserSettings) -> Option<u32> {
        crate::syntax_of(settings).ok().and_then(|d| d.own_tab_length()).map(|(n, _)| n)
    }

    /// SOURCETABSTOP from cobol.dir (HRCDRHCDIRCE of Visual COBOL 11.0; cobol.dir: HHBUCHCOMP09): a change
    /// of cobol.dir is seen on the next call, also one of the same size; without a change nothing is found
    /// again; a value found from a file written just before is not kept (T0219).
    #[test]
    fn cobol_dir_changed_or_not() {
        let f = Folder::new("cobol-dir", &[("cobol.dir", "SOURCETABSTOP\"3\"\n")]);
        f.age("cobol.dir");
        let s = mf(&f, &[]);
        assert_eq!(tabs(&s), Some(3));
        let before = found();
        assert_eq!(tabs(&s), Some(3));
        assert_eq!(crate::outside_directives(&s).unwrap().outside.len(), 1);
        assert_eq!(found(), before, "nothing changed, nothing is found again");
        // The same size: seen by its time of writing.
        f.write("cobol.dir", "SOURCETABSTOP\"4\"\n");
        assert_eq!(tabs(&s), Some(4));
        // Written just now: a later write might leave the same time, so it is found again each time.
        let before = found();
        assert_eq!(tabs(&s), Some(4));
        assert!(found() > before, "a file written just now is not kept");
        f.age("cobol.dir");
        assert_eq!(tabs(&s), Some(4));
        let before = found();
        assert_eq!(tabs(&s), Some(4));
        assert_eq!(found(), before);
        f.write("cobol.dir", "SOURCETABSTOP\"5\"\n");
        assert_eq!(tabs(&s), Some(5));
        // Removed, and there again: one which is not there is looked for again too.
        std::fs::remove_file(f.0.join("cobol.dir")).unwrap();
        assert_eq!(tabs(&s), Some(8));
        let before = found();
        assert_eq!(tabs(&s), Some(8));
        assert_eq!(found(), before, "one which is not there is kept as not there");
        f.write("cobol.dir", "NO-SOURCETABSTOP\n");
        assert_eq!(tabs(&s), Some(1));
    }

    /// The directives from outside are kept by the encoding too, in which their files are read (directives.rs of
    /// cobaltite-rules, HHBUCHCOMP09): the same `cobol.dir` in Shift_JIS is read again when the encoding of the
    /// settings changes, and the thread keeps the encoding it had (T0247).
    #[test]
    fn cobol_dir_by_the_encoding_hhbuchcomp09() {
        let f = Folder::new("encoding", &[]);
        // 日本 in Shift_JIS.
        std::fs::write(f.0.join("cobol.dir"), b"CONSTANT MSG \"\x93\xfa\x96\x7b\"\n").unwrap();
        f.age("cobol.dir");
        let mut s = mf(&f, &[]);
        s.encoding = "Shift_JIS".into();
        assert_eq!(crate::outside_directives(&s).unwrap().outside, ["CONSTANT MSG \"日本\""]);
        s.encoding = "EUC-JP".into();
        let error = crate::outside_directives(&s).unwrap_err();
        assert!(error.contains("cobol.dir: it has bytes which are no characters of EUC-JP"), "{error}");
        s.encoding = "Shift_JIS".into();
        let before = found();
        assert_eq!(crate::outside_directives(&s).unwrap().outside, ["CONSTANT MSG \"日本\""]);
        assert_eq!(found(), before, "kept for Shift_JIS");
        assert_eq!(cobaltite_core::util::thread_source_encoding(), None);
        s.encoding = "no-such-code-set".into();
        assert!(crate::outside_directives(&s).unwrap_err().contains("Unknown encoding: no-such-code-set"));
    }

    /// A rule file and the one it extends (docs/execution/semantic-rules.md): a change of either is seen; without one the rules
    /// are not loaded again (T0219).
    #[test]
    fn rule_files_changed_or_not() {
        let base = "format = 1\nname = \"base\"\nextends = [\"MF\"]\n";
        let mine = "format = 1\nname = \"mine\"\nextends = [\"base.toml\"]\n";
        let f = Folder::new("rules", &[("base.toml", base), ("mine.toml", mine)]);
        f.age("base.toml");
        f.age("mine.toml");
        let s = mf(&f, &["mine.toml"]);
        assert_eq!(crate::rules_of(&s).unwrap().syntax.as_deref(), Some("MF"));
        let before = found();
        let again = crate::rules_of(&s).unwrap();
        assert_eq!(found(), before);
        assert_eq!(again.name, "mine");
        f.write("base.toml", "format = 1\nname = \"base\"\nextends = [\"MF\"]\nsyntax = \"IBM\"\n");
        assert_eq!(crate::rules_of(&s).unwrap().syntax.as_deref(), Some("IBM"));
        f.write("mine.toml", "format = 1\nname = \"mine2\"\nextends = [\"base.toml\"]\n");
        assert_eq!(crate::rules_of(&s).unwrap().name, "mine2");
        // One which is not there is an error which is seen to go away.
        std::fs::remove_file(f.0.join("base.toml")).unwrap();
        assert!(crate::rules_of(&s).is_err());
        f.write("base.toml", base);
        assert!(crate::rules_of(&s).is_ok());
    }

    /// A kept value tells the files it was found from to a recording around it, as when it was found, so that
    /// the key of the index (cobaltite-cli index_cache::key_of) still has cobol.dir and the rule files (T0219).
    #[test]
    fn kept_values_tell_their_inputs() {
        let f = Folder::new("inputs", &[("cobol.dir", "SOURCETABSTOP\"3\"\n"), ("r.toml", "format = 1\nname = \"r\"\nextends = [\"MF\"]\n")]);
        f.age("cobol.dir");
        f.age("r.toml");
        let s = mf(&f, &["r.toml"]);
        let (_, first) = inputs::recorded(|| tabs(&s));
        let before = found();
        let (_, second) = inputs::recorded(|| tabs(&s));
        assert_eq!(found(), before, "the second is kept");
        assert_eq!(first, second);
        for name in ["cobol.dir", "r.toml"] {
            assert!(second.files.iter().any(|p| p.ends_with(name)), "{name}: {:?}", second.files);
        }
    }

    /// The directives of the settings and COBDIR are in the key: other ones are not those kept.
    #[test]
    fn other_directives_other_value() {
        let f = Folder::new("directives", &[("cobol.dir", "SOURCETABSTOP\"3\"\n")]);
        let mut s = mf(&f, &[]);
        assert_eq!(tabs(&s), Some(3));
        s.directives = vec!["SOURCETABSTOP\"6\"".into()];
        assert_eq!(tabs(&s), Some(6));
        s.directives_folder = Path::new(&s.directives_folder).join("nowhere").to_string_lossy().into_owned();
        assert_eq!(tabs(&s), Some(6));
        s.directives.clear();
        assert_eq!(tabs(&s), Some(8));
    }

    #[test]
    fn without_cache_finds_each_time() {
        let f = Folder::new("bypass", &[("cobol.dir", "SOURCETABSTOP\"3\"\n")]);
        let s = mf(&f, &[]);
        tabs(&s);
        let before = found();
        without_cache(|| tabs(&s));
        assert!(found() > before);
    }
}
