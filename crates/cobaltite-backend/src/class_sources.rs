//! What a worker has read of the sources in which classes are looked for whose data others get by WITH DATA
//! (`cobaltite_semantics::with_data`; 11.3.2.1 and 15.2.1 of "OO Programming with Object COBOL", Server Express 2.0).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use cobaltite_api::{ClassSources, IndexJob, CLASS_SOURCES};
use cobaltite_core::inputs::{self, Inputs};
use cobaltite_core::sources::SourceBytes;
use cobaltite_core::trees::Tree;
use cobaltite_parser::Platforms;
use cobaltite_semantics::with_data::{Classes, Sources};

use crate::session::{Parsed, Session};

pub(crate) struct ClassTrees {
    sources: Option<Arc<dyn ClassSources>>,
    /// How they were read: as the sources which need them.
    platforms: Platforms,
    classes: Classes,
    /// The files which were parsed so far.
    files: HashMap<PathBuf, ClassFile>,
}

/// A file which can have a class that was looked for.
struct ClassFile {
    /// `None` if it could not be read or parsed.
    tree: Option<Rc<Tree>>,
    /// The codes of its characters, for the values of the data which is copied.
    bytes: SourceBytes,
    /// Everything that was read for it.
    read: Inputs,
    /// The files and folders of `read`, as they were after that, and the file itself as it was before.
    stamps: Vec<(PathBuf, Option<Stamp>)>,
    /// Before they were read.
    since: SystemTime,
}

/// The time and the size of a file.
type Stamp = (SystemTime, u64);

fn stamp(path: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// How far the time of a file may lag the clock (`unchanged_since` of the command line's index_cache).
const FILE_TIME_LAG: Duration = Duration::from_millis(20);

fn is_same(a: &Option<Arc<dyn ClassSources>>, b: &Option<Arc<dyn ClassSources>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::eq(Arc::as_ptr(a).cast::<()>(), Arc::as_ptr(b).cast::<()>()),
        (None, None) => true,
        _ => false,
    }
}

impl ClassFile {
    fn read(job: &IndexJob, session: &mut Session, platforms: Platforms) -> ClassFile {
        let since = SystemTime::now();
        // One which replaces it while it is read can be older.
        let before = (PathBuf::from(&job.file), stamp(Path::new(&job.file)));
        let (parsed, read) = inputs::recorded(|| {
            inputs::file(Path::new(&job.file));
            session.parse_file_for(&job.file, &job.settings, platforms).ok().filter(|p| p.result.valid_input)
        });
        let (tree, bytes) = match parsed {
            Some(Parsed { retained, .. }) => (retained.tree, SourceBytes::clone(&retained.source_bytes)),
            None => (None, SourceBytes::default()),
        };
        let stamps = read.files.iter().chain(&read.folders).map(|p| (p.clone(), stamp(p))).chain([before]).collect();
        ClassFile { tree, bytes, read, stamps, since }
    }

    /// Whether it is still what is on disk.
    fn is_unchanged(&self) -> bool {
        // One written while they were read may have been read before.
        let is_before = |s: &Option<Stamp>| s.is_none_or(|(time, _)| time + FILE_TIME_LAG < self.since);
        self.stamps.iter().all(|(p, s)| is_before(s) && stamp(p) == *s)
    }
}

impl ClassTrees {
    fn new(sources: Option<Arc<dyn ClassSources>>, platforms: Platforms) -> ClassTrees {
        let (jobs, headings) = sources.as_ref().map_or((&[][..], &[][..]), |s| (s.jobs(), s.headings()));
        let all = Sources::with_headings(jobs.iter().zip(headings).map(|(j, h)| (PathBuf::from(&j.file), h.clone())));
        ClassTrees { classes: Classes::new(Arc::new(all)), files: HashMap::new(), sources, platforms }
    }

    /// Gives the classes of a source which was just parsed the data which they get by WITH DATA. `kept`: what this worker has
    /// read so far; only the sources which can have a class that is looked for are read. The thread is left with the settings
    /// of the last one.
    pub(crate) fn inherit(kept: &mut Option<ClassTrees>, sources: Option<Arc<dyn ClassSources>>, session: &mut Session, parsed: &mut Parsed) {
        let platforms = parsed.platforms;
        let is_right = |k: &ClassTrees| k.platforms == platforms && is_same(&k.sources, &sources) && k.files.values().all(ClassFile::is_unchanged);
        let trees = match kept.take().filter(is_right) {
            Some(k) => k,
            None => ClassTrees::new(sources, platforms),
        };
        let ClassTrees { sources, classes, files, .. } = kept.insert(trees);
        let file = parsed.result.file.clone();
        parsed.retained.inherit(|tree| {
            let mut read = |path: &Path| {
                let job = sources.as_ref()?.jobs().iter().find(|j| Path::new(&j.file) == path)?;
                files.entry(path.to_path_buf()).or_insert_with(|| ClassFile::read(job, session, platforms)).tree.clone()
            };
            let inherited = classes.inherit(Path::new(&file), tree, &mut read);
            let (mut all, mut bytes) = (Inputs::default(), SourceBytes::default());
            for path in classes.used() {
                let of = files.get(path).expect("internal error: a source which was looked at was not read");
                all.folders.extend(of.read.folders.iter().cloned());
                all.files.extend(of.read.files.iter().cloned());
                all.variables.extend(of.read.variables.iter().cloned());
                bytes.extend(of.bytes.clone());
            }
            all.variables.extend(sources.as_ref().map(|s| format!("{CLASS_SOURCES}{}", s.fingerprint())));
            // For whoever records what is read for this source.
            all.folders.iter().for_each(|f| inputs::folder(f));
            all.files.iter().for_each(|f| inputs::file(f));
            all.variables.iter().for_each(|v| inputs::variable(v));
            (inherited, all, bytes)
        });
    }
}
