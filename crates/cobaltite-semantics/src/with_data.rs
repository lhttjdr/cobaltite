//! The classes whose data the classes of a source get by WITH DATA, for what looks at each source by itself (`check`, `lint`,
//! `flow`, `uses`, `layout`, `analyze`, the language server, the desktop application): they are looked for in other sources.
//! The Checker takes that data from files which compiling the other class made (15.2.1), so the order of the sources does not
//! matter here, as it does for `run`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_core::class_headings::Headings;
use cobaltite_core::trees::Tree;
use cobaltite_core::util::{set_thread_source_encoding, thread_source_encoding};
use cobaltite_rules::unspecified::{note, take_reached};

use crate::inherited::{self, Found, Inherited};

/// Parses a source, `None` if it cannot be read or parsed. What is wrong with it is told when it is looked at itself.
pub type Read<'a> = &'a mut dyn FnMut(&Path) -> Option<Rc<Tree>>;

/// The sources in which classes are looked for, with what is known of them so far.
pub struct Classes {
    /// Those which were given, in their order, then the others.
    sources: Vec<Other>,
    given: usize,
}

/// A source in which classes are looked for.
struct Other {
    path: PathBuf,
    /// The same for the same file.
    full: PathBuf,
    /// What its CLASS-IDs say, once its bytes were looked at.
    headings: Option<Headings>,
    /// Once it was needed.
    content: Option<Content>,
    /// Its classes have got the data which they get by WITH DATA themselves.
    is_whole: bool,
    /// One of them gets data back from a class which gets its data.
    is_in_circle: bool,
}

#[derive(Clone)]
enum Content {
    /// It has classes.
    Classes(Rc<Tree>),
    Nothing,
    /// It could not be read or parsed.
    Unreadable,
}

/// A source which is being done, with its tree.
type Busy = (PathBuf, Rc<Tree>);

fn full_of(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

impl Classes {
    /// The classes of the sources given come before those of the others, as for `run`.
    pub fn new(given: Vec<PathBuf>, others: Vec<PathBuf>) -> Classes {
        let source = |path: PathBuf| Other { full: full_of(&path), path, headings: None, content: None, is_whole: false, is_in_circle: false };
        let mut sources: Vec<Other> = given.into_iter().map(source).collect();
        let (given, names) = (sources.len(), sources.iter().map(|s| s.full.clone()).collect::<HashSet<PathBuf>>());
        sources.extend(others.into_iter().map(source).filter(|s| !names.contains(&s.full)));
        Classes { sources, given }
    }

    /// Gives the classes of the source `this`, which was read as `tree`, the data of the others. To be done once to a tree.
    pub fn inherit(&mut self, this: &Path, tree: &Rc<Tree>, read: Read) -> Inherited {
        // What the thread keeps of the source is not that of the others.
        let (reached, encoding) = (take_reached(), thread_source_encoding());
        let found = self.with_data_of(tree, &mut vec![(full_of(this), tree.clone())], read);
        take_reached();
        reached.iter().for_each(|(notice, _)| note(notice));
        // It was in use, so it is known.
        let _ = set_thread_source_encoding(encoding.as_deref());
        inherited::inherit_data_to_check(&found, tree)
    }

    /// What is found of the classes whose data those of `tree` get, by their files; the sources have got theirs. `busy`: those
    /// which are being done, the one which is looked at first.
    fn with_data_of(&mut self, tree: &Rc<Tree>, busy: &mut Vec<Busy>, read: Read) -> HashMap<String, Found> {
        let mut all = HashMap::new();
        for (class, name) in inherited::classes_with_data_of(tree) {
            let mut found = self.source_of(&class, &name, 0..self.given, busy, read);
            if found.is_none() {
                found = self.source_of(&class, &name, self.given..self.sources.len(), busy, read);
            }
            if let Some(found) = found {
                all.insert(class, found);
            }
        }
        all
    }

    /// What is found of a class in these sources, `None` if nothing is.
    fn source_of(&mut self, class: &str, name: &str, among: std::ops::Range<usize>, busy: &mut Vec<Busy>, read: Read) -> Option<Found> {
        let (mut with_it, mut unreadable) = (Vec::new(), None);
        let mut seen = HashSet::new();
        for i in among {
            // One can be given twice.
            if !seen.insert(self.sources[i].full.clone()) {
                continue;
            }
            let done = busy.iter().find(|(full, _)| *full == self.sources[i].full).map(|(_, tree)| Content::Classes(tree.clone()));
            match done.unwrap_or_else(|| self.content(i, class, read)) {
                Content::Classes(tree) if inherited::has_class_of_file(&tree, class) => with_it.push((i, tree)),
                Content::Unreadable if self.seems_to_have(i, class, name) => {
                    unreadable.get_or_insert(i);
                }
                _ => {}
            }
        }
        let told = |i: usize| self.sources[i].path.display().to_string();
        if with_it.len() > 1 {
            return Some(Found::Several(with_it.iter().map(|(i, _)| told(*i)).collect()));
        }
        let Some((i, tree)) = with_it.pop() else { return unreadable.map(|i| Found::Unreadable(told(i))) };
        if let Some(at) = busy.iter().position(|(full, _)| *full == self.sources[i].full) {
            return Some(if at + 1 < busy.len() { Found::Circle } else { Found::Itself });
        }
        if !std::mem::replace(&mut self.sources[i].is_whole, true) {
            busy.push((self.sources[i].full.clone(), tree.clone()));
            let its = self.with_data_of(&tree, busy, read);
            busy.pop();
            self.sources[i].is_in_circle = its.values().any(|f| matches!(f, Found::Circle));
            inherited::inherit_data_to_check(&its, &tree);
        }
        Some(if self.sources[i].is_in_circle { Found::Circle } else { Found::Source(tree) })
    }

    /// What a source has, as far as it may have the class. Base, which a run has without its source, is only looked for where
    /// a CLASS-ID names it.
    fn content(&mut self, at: usize, class: &str, read: Read) -> Content {
        let headings = self.headings(at);
        if !(if class == "base" { headings.names("BASE") } else { headings.may_have_classes }) {
            return Content::Nothing;
        }
        let source = &mut self.sources[at];
        let path = &source.path;
        let content = source.content.get_or_insert_with(|| match read(path) {
            Some(tree) if inherited::has_classes(&tree) => Content::Classes(tree),
            Some(_) => Content::Nothing,
            None => Content::Unreadable,
        });
        content.clone()
    }

    fn headings(&mut self, at: usize) -> &Headings {
        let Other { path, headings, .. } = &mut self.sources[at];
        headings.get_or_insert_with(|| Headings::of(path))
    }

    /// Whether a source which cannot be parsed is likely to be that of the class: it is named like it, or a CLASS-ID of it is.
    fn seems_to_have(&mut self, at: usize, class: &str, name: &str) -> bool {
        let is_named_so = self.sources[at].path.file_stem().is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case(class));
        is_named_so || self.headings(at).names(name)
    }
}
