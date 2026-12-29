//! `ALTER`, `GO TO` and the flow of control (group `lint.flow`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::{text_of, Model};

use crate::Settings;

/// `ALTER`. ANSI X3.23-1985 lists it among the obsolete elements (Appendix C), to be deleted from the
/// next standard, and ISO/IEC 1989:2002 has no `ALTER`: GnuCOBOL 3.2 has `alter-statement: obsolete` in
/// `config/cobol85.conf` and `unconformable` in `cobol2002.conf` and `cobol2014.conf`.
pub const ALTER: &str = "lint.flow.alter";
/// `GO TO`, a matter of style.
pub const GO_TO: &str = "lint.flow.go-to";

/// A paragraph which a `PERFORM` runs and which also falls through into the next one: the flow of
/// `check` says that control can go on from its end to what follows it. Not reported when it does so only inside the
/// range of a `PERFORM ... THRU`. Style.
pub const FALL_THROUGH: &str = "lint.flow.fall-through";

/// A GO TO from a paragraph which an active PERFORM runs, to a procedure outside the range of that PERFORM.
/// Which PERFORM returns then differs between compilers and settings (docs/dialects/compatibility/option-effects.md, PERFORM-TYPE), so it is
/// a matter of style to avoid it.
pub const GO_TO_OUT_OF_RANGE: &str = "lint.flow.go-to-out-of-range";

/// A `WHEN` of an `EVALUATE` which repeats the values of an earlier `WHEN` of the same statement: the
/// `WHEN`s are tested in order and the first one which matches is taken, so the repeated one can never
/// be chosen. Style: dead code. Not reported when an object calls a function, whose result can differ
/// from one test to the next.
pub const REPEATED_WHEN: &str = "lint.flow.repeated-when";

/// The values of each object of a `WHEN`, upper case outside literals, or `None` when it cannot be
/// compared safely (a function call). Literals keep their spaces; between other text one space stays
/// where it parts two words, or a name from a minus sign: `N - 1` is not `N-1`.
fn when_key(when: &Rc<Tree>) -> Option<Vec<String>> {
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_');
    let mut out = Vec::new();
    for object in when.children_named("object") {
        let mut text = String::new();
        let mut is_apart = false;
        let mut quote = None;
        for c in text_of(&object).chars() {
            if quote.is_some() {
                text.push(c);
                quote = quote.filter(|&q| q != c);
                continue;
            }
            if c.is_whitespace() {
                is_apart = true;
                continue;
            }
            if is_apart && text.ends_with(is_word) && is_word(c) {
                text.push(' ');
            }
            is_apart = false;
            quote = Some(c).filter(|c| matches!(c, '"' | '\''));
            text.extend(c.to_uppercase());
        }
        if text.contains("FUNCTION") || text.contains('%') {
            return None;
        }
        out.push(text);
    }
    (!out.is_empty()).then_some(out)
}

/// `WHEN`s which repeat an earlier `WHEN` of the same `EVALUATE`.
fn repeated_when(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    match node.name().unwrap_or_default() {
        "sqlStatement" | "execSQLStatement" | "execCICSStatement" => return,
        "evaluateStatement" => {
            let mut seen: Vec<Vec<String>> = Vec::new();
            for when in node.children_named("when") {
                let Some(key) = when_key(&when) else { continue };
                if seen.contains(&key) {
                    found.push((REPEATED_WHEN, when.clone(), "WHEN repeats the values of an earlier WHEN, which is chosen first".into()));
                } else {
                    seen.push(key);
                }
            }
        }
        _ => {}
    }
    for c in node.children() {
        repeated_when(&c, found);
    }
}

/// What the rules of this group find in the tree.
pub(super) fn find(tree: &Rc<Tree>, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    fn walk(node: &Rc<Tree>, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
        match node.name().unwrap_or_default() {
            "alterStatement" => found.push((ALTER, node.clone(), "ALTER is obsolete in the standard of 1985 and not in that of 2002".into())),
            "goToStatement" => found.push((GO_TO, node.clone(), "GO TO".into())),
            _ => {}
        }
        for c in node.children() {
            walk(&c, found);
        }
    }
    walk(tree, found);
    repeated_when(tree, found);
}

/// A paragraph which a PERFORM which can be executed runs, and from whose end control can go on to
/// what follows it, other than inside the range of a `PERFORM ... THRU` which goes on there: that asks for it.
pub(super) fn fall_through(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for p in &model.programs {
        let flow = &p.flow;
        // As for the remarks of `check`: with gaps, the flow is not known.
        if !flow.complete || flow.entries.is_empty() {
            continue;
        }
        let reach = flow.reach();
        let mut performed = vec![false; p.procedures.len()];
        for (s, step) in flow.steps.iter().enumerate() {
            if !reach.steps[s] {
                continue;
            }
            if let StepKind::Perform { first, last } = step.kind {
                for i in first..=last.min(p.procedures.len().saturating_sub(1)) {
                    performed[i] = true;
                }
            }
        }
        let falls_out = super::falls_out(&p.procedures, flow, &reach);
        for (i, proc) in p.procedures.iter().enumerate() {
            if proc.is_section || flow.declaratives.contains(&i) {
                continue;
            }
            if performed[i] && falls_out[i] {
                let to = if i + 1 < p.procedures.len() { "next one" } else { "end of the program" };
                found.push((FALL_THROUGH, proc.name_node.clone(), format!("paragraph {} is performed, and also falls through to the {to}", proc.name)));
            }
        }
    }
}

/// A GO TO which leaves the range of a PERFORM which can be running it.
pub(super) fn go_to_out_of_range(model: &Model, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    use cobaltite_semantics::flow::Case;
    let mut reported: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for p in &model.programs {
        let flow = &p.flow;
        if !flow.complete || flow.entries.is_empty() {
            continue;
        }
        let reach = flow.reach();
        let ranges: Vec<(usize, usize)> = flow
            .steps
            .iter()
            .enumerate()
            .filter(|(s, step)| reach.steps[*s] && matches!(step.kind, StepKind::Perform { .. }))
            .filter_map(|(_, step)| match step.kind {
                StepKind::Perform { first, last } => Some((first, last)),
                _ => None,
            })
            .collect();
        if ranges.is_empty() {
            continue;
        }
        for (s, step) in flow.steps.iter().enumerate() {
            if !reach.steps[s] {
                continue;
            }
            let Some(g) = step.procedure else { continue };
            let StepKind::Statement(node) = &step.kind else { continue };
            let go_node = if node.is_node_named("goToStatement") {
                Some(node.clone())
            } else {
                node.children().into_iter().find(|c| c.is_node_named("goToStatement"))
            };
            let Some(go_node) = go_node else { continue };
            // The procedures GO TO goes to: Case::GoToOther is what follows a DEPENDING ON out of range.
            let targets: Vec<usize> = step
                .next
                .iter()
                .filter(|n| step.cases.iter().any(|(t, c)| t == *n && matches!(c, Case::GoTo | Case::GoToN(_) | Case::Altered)))
                .filter_map(|n| match flow.steps[*n].kind {
                    StepKind::Start(t) => Some(t),
                    _ => None,
                })
                .collect();
            for &(first, last) in &ranges {
                if first <= g && g <= last {
                    if let Some(&t) = targets.iter().find(|&&t| t < first || t > last) {
                        if reported.insert(Rc::as_ptr(&go_node) as usize) {
                            let text = format!("GO TO to {} leaves the range of PERFORM {} THRU {}", p.procedures[t].name, p.procedures[first].name, p.procedures[last].name);
                            found.push((GO_TO_OUT_OF_RANGE, go_node.clone(), text));
                        }
                    }
                }
            }
        }
    }
}
