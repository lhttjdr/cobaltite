//! What a worker has read of the sources in which classes are looked for whose data others get by WITH DATA
//! (`cobaltite_semantics::with_data`; 11.3.2.1 and 15.2.1 of "OO Programming with Object COBOL", Server Express 2.0).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use cobaltite_api::{ClassSources, CLASS_SOURCES};
use cobaltite_core::inputs::{self, Inputs};
use cobaltite_core::sources::SourceBytes;
use cobaltite_core::trees::Tree;
use cobaltite_semantics::with_data::Classes;

use crate::session::{Parsed, Session};

pub(crate) struct ClassTrees {
    sources: Option<Arc<dyn ClassSources>>,
    classes: Classes,
    trees: HashMap<PathBuf, Rc<Tree>>,
    /// The codes of their characters, for the values of the data which is copied.
    bytes: SourceBytes,
    /// Everything that was read for them, and which sources they are.
    read: Inputs,
    /// The files and folders of `read`, as they were after that.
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

impl ClassTrees {
    /// Reads them all, as the class can be in each of them.
    fn read(sources: Option<Arc<dyn ClassSources>>, session: &mut Session) -> ClassTrees {
        let since = SystemTime::now();
        let (mut trees, mut bytes) = (HashMap::new(), SourceBytes::default());
        let jobs = sources.as_ref().map_or(&[][..], |s| s.jobs());
        let ((), mut read) = inputs::recorded(|| {
            for job in jobs {
                inputs::file(Path::new(&job.file));
                let parsed = session.parse_file(&job.file, &job.settings).ok().filter(|p| p.result.valid_input);
                if let Some(Parsed { retained, .. }) = parsed {
                    bytes.extend(SourceBytes::clone(&retained.source_bytes));
                    trees.extend(retained.tree.map(|t| (PathBuf::from(&job.file), t)));
                }
            }
        });
        read.variables.extend(sources.as_ref().map(|s| format!("{CLASS_SOURCES}{}", s.fingerprint())));
        let classes = Classes::new(Vec::new(), jobs.iter().map(|j| PathBuf::from(&j.file)).collect());
        let stamps = read.files.iter().chain(&read.folders).map(|p| (p.clone(), stamp(p))).collect();
        ClassTrees { sources, classes, trees, bytes, read, stamps, since }
    }

    /// Whether they are still those of these sources, as they are on disk.
    fn is_right_for(&self, sources: &Option<Arc<dyn ClassSources>>) -> bool {
        // One written while they were read may have been read before.
        let is_before = |s: &Option<Stamp>| s.is_none_or(|(time, _)| time + FILE_TIME_LAG < self.since);
        is_same(&self.sources, sources) && self.stamps.iter().all(|(p, s)| is_before(s) && stamp(p) == *s)
    }

    /// Gives the classes of a source which was just parsed the data which they get by WITH DATA. `kept`: what this worker has
    /// read so far. The thread is left with the settings of the last source read.
    pub(crate) fn inherit(kept: &mut Option<ClassTrees>, sources: Option<Arc<dyn ClassSources>>, session: &mut Session, parsed: &mut Parsed) {
        let trees = match kept.take().filter(|k| k.is_right_for(&sources)) {
            Some(k) => k,
            None => ClassTrees::read(sources, session),
        };
        let ClassTrees { classes, trees, bytes, read, .. } = kept.insert(trees);
        // For whoever records what is read for this source.
        read.folders.iter().for_each(|f| inputs::folder(f));
        read.files.iter().for_each(|f| inputs::file(f));
        read.variables.iter().for_each(|v| inputs::variable(v));
        let file = parsed.result.file.clone();
        parsed.retained.inherit(read, bytes, |tree| classes.inherit(Path::new(&file), tree, &mut |path: &Path| trees.get(path).cloned()));
    }
}
