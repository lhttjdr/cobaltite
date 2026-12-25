//! The rules of the linter which look at the syntax tree and the model (docs/using/lint.md). Each group
//! has a file of its own; the table of all rules (`RULES`) is in the parent, `lib.rs`, and is the
//! only place where the groups meet.

pub mod cics;
pub mod copy;
pub mod data;
pub mod file;
pub mod flow;
pub mod meta;
pub mod names;
pub mod scope;
pub mod size;
pub mod sql;
pub mod style;

pub use cics::{HANDLE_AFTER_COMMAND, RESP2_WITHOUT_RESP, RESP_UNCHECKED};
pub use copy::COPY_REPLACING_CLASH;
pub use data::UNREFERENCED;
pub use file::STATUS_UNCHECKED;
pub use flow::{ALTER, FALL_THROUGH, GO_TO, GO_TO_OUT_OF_RANGE, REPEATED_WHEN};
pub use meta::{BAD_ALLOW, UNUSED_ALLOW};
pub use names::DUPLICATE_PROCEDURE;
pub use scope::{EXIT_PROGRAM_MAIN, IMPLICIT_END, MAIN_NO_STOP_RUN, MISSING_END_PROGRAM};
pub use size::{NESTING, PARAGRAPH};
pub use sql::{HOST_LENGTH, IDENTIFICATION_AREA, NO_WHERE, SELECT_STAR, UNCHECKED};
pub use style::{EVALUATE_NO_OTHER, MAGIC_NUMBER};

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::Model;

use crate::Settings;

/// What the rules which look at the tree find in it: the rule, the node and the text.
pub fn find(tree: &Rc<Tree>, settings: &Settings) -> Vec<(&'static str, Rc<Tree>, String)> {
    let mut found = Vec::new();
    flow::find(tree, settings, &mut found);
    scope::find(tree, settings, &mut found);
    sql::find(tree, settings, &mut found);
    style::find(tree, settings, &mut found);
    size::find(tree, settings, &mut found);
    cics::find(tree, settings, &mut found);
    found
}

/// What the rules which look at the model find in it: the rule, the node and the text. `schema` is the
/// database, for the rules which need one.
pub fn model_rules(model: &Model, settings: &Settings, schema: Option<&mut dyn crate::Schema>) -> Result<Vec<(&'static str, Rc<Tree>, String)>, String> {
    let mut found = Vec::new();
    flow::fall_through(model, &mut found);
    data::model_rules(model, settings, &mut found);
    size::model_rules(model, settings, &mut found);
    sql::model_rules(model, settings, schema, &mut found)?;
    flow::go_to_out_of_range(model, &mut found);
    copy::model_rules(model, settings, &mut found);
    file::model_rules(model, settings, &mut found);
    cics::model_rules(model, settings, &mut found);
    scope::model_rules(model, settings, &mut found);
    names::model_rules(model, settings, &mut found);
    Ok(found)
}
