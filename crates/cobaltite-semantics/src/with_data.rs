//! The classes whose data the classes of a source get by WITH DATA, for what looks at each source by itself (`check`, `lint`,
//! `flow`, `uses`, `layout`, `analyze`, the language server, the desktop application): they are looked for in other sources.
//! The Checker takes that data from files which compiling the other class made (15.2.1), so the order of the sources does not
//! matter here, as it does for `run`.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use cobaltite_core::class_headings::Headings;
use cobaltite_core::trees::Tree;
use cobaltite_core::util::{set_thread_source_encoding, thread_source_encoding};
use cobaltite_rules::unspecified::{note, take_reached};

use crate::inherited::{self, Found, Inherited};

/// Parses a source, `None` if it cannot be read or parsed. What is wrong with it is told when it is looked at itself.
pub type Read<'a> = &'a mut dyn FnMut(&Path) -> Option<Rc<Tree>>;

/// The sources in which classes are looked for, for all threads.
pub struct Sources {
    /// Those which were given, in their order, then the others.
    all: Vec<Source>,
    given: usize,
}

struct Source {
    path: PathBuf,
    /// The same for the same file.
    full: PathBuf,
    /// Once its bytes were looked at.
    headings: OnceLock<Headings>,
}

/// What a thread knows of these sources so far. Only those which can have a class that is looked for are parsed.
pub struct Classes {
    sources: Arc<Sources>,
    /// By the same numbers.
    known: Vec<Known>,
    /// The sources which the last [`Classes::inherit`] depends on.
    used: BTreeSet<usize>,
}

/// What is known of a source.
#[derive(Default)]
struct Known {
    /// Once it was needed.
    tree: Option<Option<Rc<Tree>>>,
    /// Its classes have got the data which they get by WITH DATA themselves.
    is_whole: bool,
    /// One of them gets data back from a class which gets its data.
    is_in_circle: bool,
}

/// The source whose classes are given their data. Its tree can be that of a text which is not on disk.
struct This {
    full: PathBuf,
    tree: Rc<Tree>,
}

/// What the sources have of a class, by their numbers.
enum Look {
    Nothing,
    One(usize),
    Several(Vec<usize>),
    /// None has it, but this one, which seems to, could not be read.
    Unreadable(usize),
}

fn full_of(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

impl Sources {
    /// The classes of the sources given come before those of the others, as for `run`.
    pub fn new(given: Vec<PathBuf>, others: Vec<PathBuf>) -> Sources {
        let source = |path: PathBuf| Source { full: full_of(&path), path, headings: OnceLock::new() };
        let mut all: Vec<Source> = given.into_iter().map(source).collect();
        let (given, names) = (all.len(), all.iter().map(|s| s.full.clone()).collect::<HashSet<PathBuf>>());
        all.extend(others.into_iter().map(source).filter(|s| !names.contains(&s.full)));
        Sources { all, given }
    }

    /// None of them given, with what their bytes say.
    pub fn with_headings(all: impl IntoIterator<Item = (PathBuf, Headings)>) -> Sources {
        let source = |(path, headings): (PathBuf, Headings)| Source { full: full_of(&path), path, headings: OnceLock::from(headings) };
        Sources { all: all.into_iter().map(source).collect(), given: 0 }
    }
}

impl Source {
    fn headings(&self) -> &Headings {
        self.headings.get_or_init(|| Headings::of(&self.path))
    }

    /// Whether it has to be parsed to look for a class, by its file and its name where that is told. Base, which a run has
    /// without its source, is only looked for where a CLASS-ID names it.
    fn may_have(&self, class: &str, name: &str) -> bool {
        let headings = self.headings();
        match class {
            "base" => headings.names("BASE"),
            _ => headings.may_have(class) || headings.may_have_classes && self.seems_to_have(class, name),
        }
    }

    /// Whether it is likely to be that of the class, if it cannot be parsed: it is named like it, or a CLASS-ID of it is.
    fn seems_to_have(&self, class: &str, name: &str) -> bool {
        let is_named_so = self.path.file_stem().is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case(class));
        is_named_so || self.headings().names(name)
    }
}

impl Classes {
    pub fn new(sources: Arc<Sources>) -> Classes {
        let known = sources.all.iter().map(|_| Known::default()).collect();
        Classes { sources, known, used: BTreeSet::new() }
    }

    /// The other sources on which the last [`Classes::inherit`] depends: those which can have one of its classes, and so on for
    /// each class found. It does not matter what was looked for before.
    pub fn used(&self) -> impl Iterator<Item = &Path> {
        self.used.iter().map(move |&i| self.sources.all[i].path.as_path())
    }

    /// Gives the classes of the source `this`, which was read as `tree`, the data of the others. To be done once to a tree.
    pub fn inherit(&mut self, this: &Path, tree: &Rc<Tree>, read: Read) -> Inherited {
        // What the thread keeps of the source is not that of the others.
        let (reached, encoding) = (take_reached(), thread_source_encoding());
        let this = This { full: full_of(this), tree: tree.clone() };
        self.used = self.used_by(&this, read);
        let unread = self.unread_of(&this, read);
        let found = self.with_data_of(&this, tree, &mut vec![this.full.clone()], read);
        take_reached();
        reached.iter().for_each(|(notice, _)| note(notice));
        // It was in use, so it is known.
        let _ = set_thread_source_encoding(encoding.as_deref());
        let mut inherited = inherited::inherit_data_to_check(&found, tree);
        inherited.tell_unread(tree, &unread);
        inherited
    }

    /// The classes with data for `this` for which a source was read as on one platform, with what tells it. Not for a source given, for which it is told
    /// itself.
    fn unread_of(&mut self, this: &This, read: Read) -> HashMap<String, String> {
        let mut unread = HashMap::new();
        for (class, name) in inherited::classes_with_data_of(&this.tree) {
            let (mut followed, mut open) = (HashSet::new(), vec![(class.clone(), name)]);
            while let Some((of, name)) = open.pop() {
                let Look::One(i) = self.look(&of, &name, this, &mut BTreeSet::new(), read) else { continue };
                let source = &self.sources.all[i];
                if source.full == this.full || !followed.insert(i) {
                    continue;
                }
                let (is_given, path) = (i < self.sources.given, source.path.display().to_string());
                let Some(tree) = self.tree_of(i, this, read) else { continue };
                if let Some((directive, why)) = crate::build::read_as_on_one_platform(&tree).filter(|_| !is_given) {
                    // It can be in a copybook of the source.
                    let at = directive.start_position();
                    let line = at.as_ref().map_or(String::new(), |at| format!("line {} of {}: ", at.linenumber, at.resource_name().unwrap_or(&path)));
                    unread.entry(class.clone()).or_insert_with(|| format!("for which {path} was read, {line}{why}"));
                }
                open.extend(inherited::classes_with_data_of(&tree));
            }
        }
        unread
    }

    fn used_by(&mut self, this: &This, read: Read) -> BTreeSet<usize> {
        let (mut all, mut followed) = (BTreeSet::new(), HashSet::new());
        let mut open = vec![this.tree.clone()];
        while let Some(tree) = open.pop() {
            for (class, name) in inherited::classes_with_data_of(&tree) {
                if let Look::One(i) = self.look(&class, &name, this, &mut all, read) {
                    if followed.insert(i) {
                        open.extend(self.tree_of(i, this, read));
                    }
                }
            }
        }
        let sources = &self.sources.all;
        all.retain(|&i| sources[i].full != this.full);
        all
    }

    /// What is found of the classes whose data those of `tree` get, by their files; the sources have got theirs. `busy`: those
    /// which are being done, `this` first.
    fn with_data_of(&mut self, this: &This, tree: &Rc<Tree>, busy: &mut Vec<PathBuf>, read: Read) -> HashMap<String, Found> {
        let mut all = HashMap::new();
        for (class, name) in inherited::classes_with_data_of(tree) {
            if let Some(found) = self.source_of(&class, &name, this, busy, read) {
                all.insert(class, found);
            }
        }
        all
    }

    /// What is found of a class, `None` if nothing is.
    fn source_of(&mut self, class: &str, name: &str, this: &This, busy: &mut Vec<PathBuf>, read: Read) -> Option<Found> {
        let sources = self.sources.clone();
        let told = |i: usize| sources.all[i].path.display().to_string();
        let i = match self.look(class, name, this, &mut BTreeSet::new(), read) {
            Look::Nothing => return None,
            Look::Several(all) => return Some(Found::Several(all.into_iter().map(told).collect())),
            Look::Unreadable(i) => return Some(Found::Unreadable(told(i))),
            Look::One(i) => i,
        };
        let full = &sources.all[i].full;
        if let Some(at) = busy.iter().position(|b| b == full) {
            return Some(if at + 1 < busy.len() { Found::Circle } else { Found::Itself });
        }
        let tree = self.tree_of(i, this, read)?;
        if !std::mem::replace(&mut self.known[i].is_whole, true) {
            busy.push(full.clone());
            let its = self.with_data_of(this, &tree, busy, read);
            busy.pop();
            self.known[i].is_in_circle = its.values().any(|f| matches!(f, Found::Circle));
            inherited::inherit_data_to_check(&its, &tree);
        }
        Some(if self.known[i].is_in_circle { Found::Circle } else { Found::Source(tree) })
    }

    /// Looks for a class in the sources given, and in the others if those have none. The sources which were parsed for it, as their
    /// bytes say that they can have it, go into `uses`; `this` is taken as one of them.
    fn look(&mut self, class: &str, name: &str, this: &This, uses: &mut BTreeSet<usize>, read: Read) -> Look {
        let sources = self.sources.clone();
        for among in [0..sources.given, sources.given..sources.all.len()] {
            let (mut with_it, mut unreadable, mut seen) = (Vec::new(), None, HashSet::new());
            for i in among {
                let source = &sources.all[i];
                // One can be given twice.
                if !seen.insert(&source.full) || !source.may_have(class, name) {
                    continue;
                }
                uses.insert(i);
                match self.tree_of(i, this, read) {
                    Some(tree) if inherited::has_class_of_file(&tree, class) => with_it.push(i),
                    None if source.seems_to_have(class, name) => unreadable = unreadable.or(Some(i)),
                    _ => {}
                }
            }
            match (with_it.as_slice(), unreadable) {
                ([], None) => {}
                ([], Some(i)) => return Look::Unreadable(i),
                ([i], _) => return Look::One(*i),
                _ => return Look::Several(with_it),
            }
        }
        Look::Nothing
    }

    /// The tree of a source, `None` if it could not be read or parsed.
    fn tree_of(&mut self, at: usize, this: &This, read: Read) -> Option<Rc<Tree>> {
        let source = &self.sources.all[at];
        if source.full == this.full {
            return Some(this.tree.clone());
        }
        self.known[at].tree.get_or_insert_with(|| read(&source.path)).clone()
    }
}
