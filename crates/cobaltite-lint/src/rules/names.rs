//! Names of procedures (group `lint.names`).

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::Model;

use crate::Settings;

/// A paragraph whose name is that of another paragraph of the same section (or of the program
/// when it is in no section), or a section whose name is that of another section of the program.
/// ISO/IEC FCD 1989:2001 (COBOL 2002), 8.4.1.1.2 rule 5: if explicitly referenced, a paragraph-name
/// shall not be duplicated within a section. Style: two procedures have the same name.
pub const DUPLICATE_PROCEDURE: &str = "lint.names.duplicate-procedure";

/// Procedures whose name is already defined in the same scope.
fn duplicate_procedures(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for p in &model.programs {
        // The scope of a section is the program; that of a paragraph is its section, or the
        // program when it has none.
        let mut seen: HashSet<(String, bool, Option<usize>)> = HashSet::new();
        for proc in &p.procedures {
            let scope = if proc.is_section { None } else { proc.section };
            if seen.insert((proc.name.clone(), proc.is_section, scope)) {
                continue;
            }
            let text = match (proc.is_section, proc.section) {
                (true, _) => format!("section {} is defined more than once", proc.name),
                (false, Some(s)) => format!("paragraph {} is defined more than once in section {}", proc.name, p.procedures[s].name),
                (false, None) => format!("paragraph {} is defined more than once", proc.name),
            };
            found.push((DUPLICATE_PROCEDURE, proc.name_node.clone(), text));
        }
    }
}

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    duplicate_procedures(model, found);
}
