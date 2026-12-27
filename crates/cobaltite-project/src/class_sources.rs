//! The programs of a project which have classes, in which the classes are looked for whose data others get by WITH DATA
//! ([MF OO COBOL] 11.3.2.1 and 15.2.1 of "OO Programming with Object COBOL", Server Express 2.0).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

use cobaltite_api::{ClassSources, IndexJob};
use cobaltite_core::class_headings::Headings;

use crate::workspace::key;
use crate::Project;

/// See [`crate::Workspace::class_sources`]. The files are read when it is first asked, as most projects need none of it.
pub struct ProjectClasses {
    project: Project,
    command_line: Vec<String>,
    programs: Vec<String>,
    /// Of the files which did not change since, by [`key`].
    known: HashMap<String, Headings>,
    found: OnceLock<Found>,
}

struct Found {
    headings: HashMap<String, Headings>,
    jobs: Vec<IndexJob>,
    /// Those of `jobs`.
    of_jobs: Vec<Headings>,
    fingerprint: String,
}

impl ProjectClasses {
    pub(crate) fn new(project: Project, command_line: Vec<String>, programs: Vec<String>) -> ProjectClasses {
        ProjectClasses { project, command_line, programs, known: HashMap::new(), found: OnceLock::new() }
    }

    /// Those after some files were `changed`, added or removed, by [`key`]; `programs` are all there are now. The settings
    /// are the same.
    pub(crate) fn after(&self, project: Project, changed: &HashSet<String>, programs: Vec<String>) -> ProjectClasses {
        let known = self.found.get().map_or(&self.known, |f| &f.headings);
        let known = known.iter().filter(|(file, _)| !changed.contains(*file)).map(|(file, h)| (file.clone(), h.clone())).collect();
        ProjectClasses { known, ..ProjectClasses::new(project, self.command_line.clone(), programs) }
    }

    fn found(&self) -> &Found {
        self.found.get_or_init(|| {
            // What the settings are found from is no input of the file which is being read: they are in the fingerprint.
            cobaltite_core::inputs::recorded(|| self.find()).0
        })
    }

    fn find(&self) -> Found {
        let of = |file: &String| {
            let key = key(file);
            let headings = self.known.get(&key).cloned().unwrap_or_else(|| Headings::of(Path::new(file)));
            (key, headings)
        };
        let headings: HashMap<String, Headings> = self.programs.iter().map(of).collect();
        let with_classes = self.programs.iter().filter_map(|f| Some((f, headings.get(&key(f)).filter(|h| h.may_have_classes)?.clone())));
        let job = |file: &String| IndexJob { file: file.clone(), settings: self.project.settings_with(Path::new(file), &self.command_line) };
        let (jobs, of_jobs): (Vec<IndexJob>, Vec<Headings>) = with_classes.map(|(file, h)| (job(file), h)).unzip();
        // FNV-1a.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in format!("{jobs:?}{of_jobs:?}").bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
        Found { headings, jobs, of_jobs, fingerprint: format!("{hash:016x}") }
    }
}

impl ClassSources for ProjectClasses {
    fn jobs(&self) -> &[IndexJob] {
        &self.found().jobs
    }

    fn headings(&self) -> &[Headings] {
        &self.found().of_jobs
    }

    fn fingerprint(&self) -> &str {
        &self.found().fingerprint
    }
}
