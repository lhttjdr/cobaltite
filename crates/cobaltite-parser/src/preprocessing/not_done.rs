//! The steps of the reading which were not done, noted in the tree: what they leave may not be the text of the program (design/program-structure.md,
//! "Text skipped in a data entry"). COPY, REPLACE and the includes are not among them, as they stay in the tree.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_cobol::sources::{CompilerDirectives, ProgramArea, SourceCharacters};
use cobaltite_core::sources::Source;
use cobaltite_core::trees::{LinesNotDone, NotDone, Tree};

use super::OldCopy;

/// Notes at the tokens of `tree` which lines `source`, read to its end, has not done.
pub fn note_what_was_not_done(source: &mut dyn Source, tree: &Rc<Tree>) {
    let mut lines: LinesNotDone = source.find_source::<SourceCharacters>().map(|s| s.lines_not_done().clone()).unwrap_or_default();
    // In UTF-16 no column is known, and only the first line is told.
    let of_area = |kind: &str| if kind == "UTF-16" { NotDone::FromHere } else { NotDone::OfLine };
    lines.extend(source.find_source::<ProgramArea>().into_iter().flat_map(|a| a.problems()).map(|p| (p.resource.clone(), p.line, of_area(p.kind))));
    let mut from_here: Vec<(Option<String>, i32)> = source.find_source::<CompilerDirectives>().map(|d| d.lines_not_done().cloned().collect()).unwrap_or_default();
    from_here.extend(source.find_source::<OldCopy>().into_iter().flat_map(|o| o.lines_not_done()).cloned());
    lines.extend(from_here.into_iter().map(|(file, line)| (file, line, NotDone::FromHere)));
    // Later ones win: what counts from the line on goes over what counts for it.
    let mut all: HashMap<(Option<&str>, i32), NotDone> = HashMap::new();
    for (file, line, what) in &lines {
        let known = all.entry((file.as_deref(), *line)).or_default();
        if *known != NotDone::FromHere {
            *known = *what;
        }
    }
    note(tree, &all);
}

/// Each token is set, as one which the editor keeps from the parse before may have another note.
fn note(node: &Rc<Tree>, lines: &HashMap<(Option<&str>, i32), NotDone>) {
    if let Some(t) = node.token() {
        let what = if lines.is_empty() { None } else { lines.get(&(t.start().resource_name(), t.start().linenumber)) };
        node.set_not_done(what.copied().unwrap_or_default());
    }
    node.children().iter().for_each(|c| note(c, lines));
}
