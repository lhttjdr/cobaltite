//! Where SORT and MERGE of files cannot be, and the files which MERGE cannot name.
//!
//! - "A Format 1 SORT statement cannot appear in the declaratives portion of the Procedure Division, or in an input or output procedure associated
//!   with a SORT or MERGE statement" ([MF] HRLHLHPDFC04). The SORT of a table can.
//! - "MERGE statements can appear anywhere except in the declaratives portion of the Procedure Division", "The range of the output procedure must
//!   not cause the execution of any MERGE, RELEASE, or SORT statement", "File-names must not be repeated in the MERGE statement" ([MF] HRLHLHPDFA01).
//! - The same in "MERGE statement" and "SORT statement" of IBM (Language Reference of Enterprise COBOL 6.4) and of RM (RM/COBOL Language Reference
//!   Manual, the statements MERGE and SORT).
//!
//! What a PERFORM, GO TO or CALL in such a procedure gets to is only known when it runs: `cobaltite_runtime::sorting::nested_text`.

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::flow::StepKind;
use crate::syntax::name_of;
use crate::{ids, Certainty, Program};

pub(crate) fn check(p: &mut Program) {
    if p.settings.rules.restricts_sort_places != Some(true) {
        return;
    }
    let is_in = |at: usize, first: usize, last: usize| (first..=last).contains(&at) || p.procedures[at].section == Some(last);
    let steps = &p.flow.steps;
    // Those of files, with the procedures which each has, and where they are.
    let mut sorts: Vec<(&Rc<Tree>, Option<usize>, Vec<(usize, usize)>)> = Vec::new();
    for step in steps {
        let StepKind::Statement(statement) = &step.kind else { continue };
        let Some(s) = statement.children().into_iter().find(is_sort_of_file) else { continue };
        let has_procedures = s.has_child("input") || s.has_child("output");
        let mut ranges = Vec::new();
        let mut next = step.next.clone();
        while let (true, [one]) = (has_procedures, &next[..]) {
            let StepKind::Perform { first, last } = steps[*one].kind else { break };
            ranges.push((first, last));
            next = steps[*one].next.clone();
        }
        sorts.push((statement, step.procedure, ranges));
    }
    let mut found = Vec::new();
    for (statement, procedure, _) in &sorts {
        let Some(at) = *procedure else { continue };
        let section = p.procedures[at].section.unwrap_or(at);
        let why = if p.flow.declaratives.contains(&section) {
            Some("in the declaratives")
        } else if sorts.iter().flat_map(|s| &s.2).any(|&(first, last)| is_in(at, first, last)) {
            Some("in a procedure of a SORT or MERGE")
        } else {
            None
        };
        if let Some(why) = why {
            found.push((ids::SORT_PLACE, (*statement).clone(), format!("SORT and MERGE of a file cannot be {why}")));
        }
    }
    for (statement, ..) in &sorts {
        let Some(merge) = statement.child_named("mergeStatement") else { continue };
        let mut names: HashSet<String> = HashSet::new();
        let phrases = merge.children().into_iter().filter(|c| c.is_node_named("using") || c.is_node_named("giving"));
        let all = merge.child_named("fileName").into_iter().chain(phrases.flat_map(|p| p.children_named("fileName")));
        for n in all {
            let name = name_of(&n);
            if !names.insert(name.clone()) {
                found.push((ids::SORT_REPEATED, n.clone(), format!("MERGE names the file {name} twice")));
            }
        }
    }
    for (id, node, text) in found {
        p.issue(Certainty::Sure, id, &node, text);
    }
}

fn is_sort_of_file(s: &Rc<Tree>) -> bool {
    s.is_node_named("mergeStatement") || s.is_node_named("sortStatement") && s.has_child("fileName")
}
