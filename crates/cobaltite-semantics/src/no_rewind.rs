//! [MF] CLOSE WITH NO REWIND of a line sequential file. The phrase is there for record sequential files only (HRLHLHPDF807), and without
//! DIALECT"RM" a CLOSE of a line sequential file "cannot specify" it (sjz1742952238557). Programs with it run here as a CLOSE without it, and the
//! remark FIL002 says that the compiler can refuse it.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::{is_unit, says, text_of};
use crate::{remarks, Certainty, File, Model, Program};

/// Whether ORGANIZATION, or the directives where it does not tell the kind of file, makes the file line sequential.
pub(crate) fn is_line_sequential(p: &Program, file: &File) -> bool {
    let Some(select) = file.select.as_ref().filter(|_| !file.is_sort_file) else { return false };
    let is_by_directive = p.settings.sequential_lines;
    match select.child_named("organizationClause") {
        None => is_by_directive,
        Some(c) if says(&c, "LINE") => !says(&c, "ADVANCING"),
        Some(c) if says(&c, "INDEXED") || says(&c, "RELATIVE") || says(&c, "RECORD") => false,
        // RM"ANSI" makes it line sequential (HRLHLHDRMF01U904).
        Some(c) if says(&c, "BINARY") => p.settings.rm == Some(true),
        Some(_) => is_by_directive,
    }
}

/// The CLOSE statements of a program, without those of the programs in it.
fn closes(node: &Rc<Tree>, found: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        if c.is_node_named("closeStatement") {
            found.push(c.clone());
        } else if !is_unit(&c) {
            closes(&c, found);
        }
    }
}

/// The names of the files which the statement closes WITH NO REWIND: the phrase is behind its name. CLOSE of a window or of a cursor has none.
fn without_rewind(statement: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut names: Vec<(Rc<Tree>, bool)> = Vec::new();
    for c in statement.children() {
        if c.is_node_named("fileName") {
            names.push((c.clone(), false));
        } else if let Some((_, told)) = names.last_mut() {
            *told |= text_of(&c).to_uppercase().split_whitespace().any(|word| word == "REWIND");
        }
    }
    names.into_iter().filter(|(_, told)| *told).map(|(name, _)| name).collect()
}

/// The program which describes the file `name` for `p`: its own, or a GLOBAL one of a program around it.
pub(crate) fn described<'a>(model: &'a Model, p: usize, name: &str) -> Option<(&'a Program, &'a File)> {
    let mut at = Some(p);
    while let Some(id) = at {
        let q = &model.programs[id];
        if let Some(f) = q.files.iter().find(|f| f.name.eq_ignore_ascii_case(name) && (id == p || f.global)) {
            return Some((q, f));
        }
        at = q.parent;
    }
    None
}

pub(crate) fn remark(model: &mut Model) {
    let mut found = Vec::new();
    for (id, p) in model.programs.iter().enumerate() {
        if !p.settings.rules.mf_lacks_clauses_of_rm(p.settings.mf_dialect) {
            continue;
        }
        let mut statements = Vec::new();
        closes(&p.node, &mut statements);
        for name in statements.iter().flat_map(without_rewind) {
            if described(model, id, &text_of(&name)).is_some_and(|(q, f)| is_line_sequential(q, f)) {
                found.push((id, name));
            }
        }
    }
    for (id, name) in found {
        let text = format!(
            "CLOSE of {} WITH NO REWIND, a line sequential file: the phrase is there for record sequential files only (HRLHLHPDF807), and the \
             compiler takes it for this one only with DIALECT\"RM\" (sjz1742952238557); it does nothing here: leave it out",
            text_of(&name)
        );
        model.programs[id].issue(Certainty::Remark, remarks::CLOSE_NO_REWIND, &name, text);
    }
}
