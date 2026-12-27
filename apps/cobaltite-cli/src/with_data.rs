//! The classes whose data the classes of a source get by WITH DATA, for the commands which look at each source by itself
//! (`check`, `lint`, `flow`, `uses`, `layout`): they are looked for in the sources given, and then in the project. See
//! [`cobaltite_semantics::with_data`], which the backend has in common.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_parser::ParserConfig;
use cobaltite_semantics::inherited::Inherited;
use cobaltite_semantics::with_data;

use crate::reading::{Reading, Shared};
use crate::Options;

pub struct Classes<'a> {
    o: &'a Options,
    shared: &'a Shared,
    config: &'a ParserConfig,
    given: &'a [PathBuf],
    /// Made when the first class is looked for, as most sources need none.
    reading: Option<Reading>,
    classes: Option<with_data::Classes>,
}

impl<'a> Classes<'a> {
    pub fn new(o: &'a Options, shared: &'a Shared, config: &'a ParserConfig, given: &'a [PathBuf]) -> Classes<'a> {
        Classes { o, shared, config, given, reading: None, classes: None }
    }

    /// Gives the classes of the source of this number among those given, which was read as `tree`, the data of the others.
    pub fn inherit(&mut self, number: usize, tree: &Rc<Tree>) -> Inherited {
        let Classes { o, shared, config, given, reading, classes } = self;
        let classes = classes.get_or_insert_with(|| with_data::Classes::new(given.to_vec(), programs_of(shared)));
        let mut read = |path: &Path| {
            if reading.is_none() {
                *reading = Reading::shared(o, shared, config.clone(), false).ok();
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
