//! The classes whose data the classes of a source get by WITH DATA, for the commands which look at each source by itself
//! (`check`, `lint`, `flow`, `uses`, `layout`): they are looked for in the sources given, and then in the project. The Checker
//! takes that data from files which compiling the other class made (15.2.1), so the order of the sources does not matter here,
//! as it does for `run`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_core::util::{set_thread_source_encoding, thread_source_encoding};
use cobaltite_parser::ParserConfig;
use cobaltite_rules::unspecified::{note, take_reached};
use cobaltite_semantics::inherited::{self, Found, Inherited};

use crate::reading::{Reading, Shared};
use crate::Options;

pub struct Classes<'a> {
    o: &'a Options,
    shared: &'a Shared,
    config: &'a ParserConfig,
    given: &'a [PathBuf],
    /// Made when the first class is looked for, as most sources need none.
    reading: Option<Reading>,
    /// Those which were given, in their order, then the other programs of the project.
    sources: Vec<Other>,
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

impl<'a> Classes<'a> {
    pub fn new(o: &'a Options, shared: &'a Shared, config: &'a ParserConfig, given: &'a [PathBuf]) -> Classes<'a> {
        Classes { o, shared, config, given, reading: None, sources: Vec::new() }
    }

    /// Gives the classes of the source of this number among those given, which was read as `tree`, the data of the others.
    pub fn inherit(&mut self, number: usize, tree: &Rc<Tree>) -> Inherited {
        if self.sources.is_empty() {
            self.sources = self.all_sources();
        }
        // What the thread keeps of the source is not that of the others.
        let (reached, encoding) = (take_reached(), thread_source_encoding());
        let this = (self.sources[number].full.clone(), tree.clone());
        let found = self.with_data_of(tree, &mut vec![this]);
        take_reached();
        reached.iter().for_each(|(notice, _)| note(notice));
        // It was in use, so it is known.
        let _ = set_thread_source_encoding(encoding.as_deref());
        inherited::inherit_data_to_check(&found, tree)
    }

    fn all_sources(&self) -> Vec<Other> {
        let source = |path: PathBuf| {
            let full = path.canonicalize().unwrap_or_else(|_| path.clone());
            Other { path, full, headings: None, content: None, is_whole: false, is_in_circle: false }
        };
        let mut all: Vec<Other> = self.given.iter().cloned().map(source).collect();
        if let Shared::Project { project, .. } = self.shared {
            let given: HashSet<PathBuf> = all.iter().map(|s| s.full.clone()).collect();
            let programs = project.files().into_iter().filter(|f| f.kind == cobaltite_api::ProjectFileKind::Program);
            all.extend(programs.map(|f| source(PathBuf::from(f.path))).filter(|s| !given.contains(&s.full)));
        }
        all
    }

    /// What is found of the classes whose data those of `tree` get, by their files; the sources have got theirs. `busy`: those
    /// which are being done, the one which is checked first.
    fn with_data_of(&mut self, tree: &Rc<Tree>, busy: &mut Vec<Busy>) -> HashMap<String, Found> {
        let mut all = HashMap::new();
        for (class, name) in inherited::classes_with_data_of(tree) {
            // As for `run`, those which are given come before all others.
            let given = self.given.len();
            let found = self.source_of(&class, &name, 0..given, busy).or_else(|| self.source_of(&class, &name, given..self.sources.len(), busy));
            if let Some(found) = found {
                all.insert(class, found);
            }
        }
        all
    }

    /// What is found of a class in these sources, `None` if nothing is.
    fn source_of(&mut self, class: &str, name: &str, among: std::ops::Range<usize>, busy: &mut Vec<Busy>) -> Option<Found> {
        let (mut with_it, mut unreadable) = (Vec::new(), None);
        let mut seen = HashSet::new();
        for i in among {
            // One can be given twice.
            if !seen.insert(self.sources[i].full.clone()) {
                continue;
            }
            let done = busy.iter().find(|(full, _)| *full == self.sources[i].full).map(|(_, tree)| Content::Classes(tree.clone()));
            match done.unwrap_or_else(|| self.content(i, class)) {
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
            let its = self.with_data_of(&tree, busy);
            busy.pop();
            self.sources[i].is_in_circle = its.values().any(|f| matches!(f, Found::Circle));
            inherited::inherit_data_to_check(&its, &tree);
        }
        Some(if self.sources[i].is_in_circle { Found::Circle } else { Found::Source(tree) })
    }

    /// What a source has, as far as it may have the class.
    fn content(&mut self, at: usize, class: &str) -> Content {
        if self.sources[at].content.is_none() {
            let headings = self.headings(at);
            if !(if class == "base" { headings.names("BASE") } else { headings.may_have_classes }) {
                return Content::Nothing;
            }
            let path = self.sources[at].path.clone();
            let content = match self.read(&path) {
                Some(tree) if inherited::has_classes(&tree) => Content::Classes(tree),
                Some(_) => Content::Nothing,
                None => Content::Unreadable,
            };
            self.sources[at].content = Some(content);
        }
        self.sources[at].content.clone().unwrap_or(Content::Nothing)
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

    /// What is wrong with it is told when it is checked itself.
    fn read(&mut self, path: &Path) -> Option<Rc<Tree>> {
        if self.reading.is_none() {
            self.reading = Reading::shared(self.o, self.shared, self.config.clone(), false).ok();
        }
        let results = self.reading.as_mut()?.read(self.o, path).ok()?.results;
        results.tree.filter(|_| results.valid)
    }
}

/// What the bytes of a source say of its classes, so that not every source of a project is parsed.
struct Headings {
    /// It has a CLASS-ID, or can get one from a copybook, as it has no PROGRAM-ID; or it is in UTF-16.
    may_have_classes: bool,
    /// The words after CLASS-ID, in upper case. Base, which a run has without its source, is only looked for where one names it.
    classes: Vec<String>,
}

impl Headings {
    fn of(path: &Path) -> Headings {
        // One which cannot be read is told when it is parsed.
        let Ok(bytes) = std::fs::read(path) else { return Headings { may_have_classes: true, classes: Vec::new() } };
        let text = String::from_utf8_lossy(&bytes).to_ascii_uppercase();
        let word = |after: &str| -> String {
            let after = after.trim_start_matches(|c: char| c == '.' || c.is_whitespace());
            after.chars().take_while(|c| *c != '.' && !c.is_whitespace()).collect()
        };
        let classes: Vec<String> = text.split("CLASS-ID").skip(1).map(word).collect();
        Headings { may_have_classes: !classes.is_empty() || !text.contains("PROGRAM-ID") || bytes.contains(&0), classes }
    }

    fn names(&self, class: &str) -> bool {
        self.classes.iter().any(|c| c == class)
    }
}
