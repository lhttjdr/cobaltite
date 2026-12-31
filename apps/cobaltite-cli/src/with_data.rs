//! The classes whose data the classes of a source get by WITH DATA, for the commands which look at each source by itself
//! (`check`, `lint`, `flow`, `uses`, `layout`): they are looked for in the sources given, and then in the project. See
//! [`cobaltite_semantics::with_data`], which the backend has in common.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use cobaltite_core::trees::Tree;
use cobaltite_parser::ParserConfig;
use cobaltite_semantics::inherited::Inherited;
use cobaltite_semantics::with_data;

use crate::reading::{Reading, Shared};
use crate::Options;

/// The sources in which the classes are looked for, for all threads, made when the first class is, as most sources need none.
pub type Sources = OnceLock<Arc<with_data::Sources>>;

/// Those of one thread.
pub struct Classes<'a> {
    o: &'a Options,
    shared: &'a Shared,
    config: &'a ParserConfig,
    given: &'a [PathBuf],
    sources: &'a Sources,
    /// Made when the first class is looked for.
    reading: Option<Reading>,
    classes: Option<with_data::Classes>,
}

impl<'a> Classes<'a> {
    pub fn new(o: &'a Options, shared: &'a Shared, config: &'a ParserConfig, given: &'a [PathBuf], sources: &'a Sources) -> Classes<'a> {
        Classes { o, shared, config, given, sources, reading: None, classes: None }
    }

    /// Gives the classes of the source of this number among those given, which was read as `tree`, the data of the others.
    pub fn inherit(&mut self, number: usize, tree: &Rc<Tree>) -> Inherited {
        let Classes { o, shared, config, given, sources, reading, classes } = self;
        let sources = sources.get_or_init(|| Arc::new(with_data::Sources::new(given.to_vec(), programs_of(shared))));
        let classes = classes.get_or_insert_with(|| with_data::Classes::new(sources.clone()));
        let mut read = |path: &Path| {
            if reading.is_none() {
                *reading = {
                    // Nothing is told of the source of a class here.
                    let config = ParserConfig { platforms: cobaltite_parser::Platforms::All, ..config.clone() };
                    Reading::shared(o, shared, config, false).ok()
                };
            }
            let results = reading.as_mut()?.read(o, path).ok()?.results;
            results.tree.filter(|_| results.valid)
        };
        classes.inherit(&given[number], tree, &mut read)
    }
}

/// The programs of the project, if there is one.
fn programs_of(shared: &Shared) -> Vec<PathBuf> {
    let Shared::Project { project, .. } = shared else { return Vec::new() };
    let programs = project.files().into_iter().filter(|f| f.kind == cobaltite_api::ProjectFileKind::Program);
    programs.map(|f| PathBuf::from(f.path)).collect()
}
