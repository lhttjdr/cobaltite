//! Statements which read one item and change another one that shares storage with it by its description: Micro Focus
//! (HRLHLHDPF60RU031) and IBM (pp. 326 and 327 of the Language Reference of Enterprise COBOL 6.4) call the result undefined, which is
//! the point URR061 when the statement runs (`cobaltite_ir::shared`). On IBM only, also `INSPECT TALLYING` whose inspected item
//! shares storage with a text after `BEFORE` or `AFTER` (identifier-4), even though neither is changed (Enterprise COBOL 6.4
//! Language Reference, PDF p. 387).
//!
//! Told is only what is certain by the descriptions of whole items. Nothing is told of an item with a subscript or a reference
//! modification, of storage at an address, of a MOVE of Micro Focus from a pointer to a pointer, which does what SET does
//! (HRLHLHPDFA02 of Enterprise Developer 2.1) and moves no characters, of a MOVE of IBM which may fill an item with one character, or of one between the
//! same items: that is only known when the statement runs. Two items which UNSTRING changes are not compared here either.

use std::collections::BTreeMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::Overlapping;

use crate::flow::StepKind;
use crate::syntax::{name_of, text_of};
use crate::uses::{Access, Use};
use crate::{ids, Category, Certainty, ItemId, Model, Program, Usage};

/// What tells a statement which the rule is about, by its name in the grammar.
const STATEMENTS: [&str; 15] = [
    "moveStatement", "addStatement", "subtractStatement", "multiplyStatement", "divideStatement", "computeStatement", "stringStatement",
    "unstringStatement", "inspectStatement", "initializeStatement", "readStatement", "returnStatement", "writeStatement", "rewriteStatement",
    "releaseStatement",
];

pub(crate) fn check(model: &mut Model) {
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        let Some(family) = p.settings.overlapping_operands() else { continue };
        let mut by_step: BTreeMap<usize, Vec<&Use>> = BTreeMap::new();
        for u in p.uses.iter().filter(|u| u.program == id) {
            if let Some(step) = u.step {
                by_step.entry(step).or_default().push(u);
            }
        }
        let mut found = Vec::new();
        for (step, uses) in by_step {
            let StepKind::Statement(node) = &p.flow.steps[step].kind else { continue };
            let Some(name) = STATEMENTS.iter().find(|n| node.has_child(n)) else { continue };
            let Some(statement) = node.child_named(name) else { continue };
            if let Some((a, b)) = shared(p, family, name, &statement, &uses) {
                let word = name.trim_end_matches("Statement").to_uppercase();
                let name = |i: ItemId| p.items[i].name.clone().unwrap_or_else(|| "FILLER".to_string());
                let text = format!(
                    "{word} with {} and {}, which share storage: the manual calls the result undefined, and the run stops here by default (URR061)",
                    name(a),
                    name(b)
                );
                found.push((node.clone(), text));
            }
        }
        for (node, text) in found {
            model.programs[id].issue(Certainty::Unsure, ids::STORAGE_SHARED, &node, text);
        }
    }
}

/// The first two operands of a statement which share a byte in any case.
fn shared(p: &Program, family: Overlapping, statement: &str, node: &Rc<Tree>, uses: &[&Use]) -> Option<(ItemId, ItemId)> {
    let named: Vec<&&Use> = uses.iter().filter(|u| !u.implicit && is_whole(p, u)).collect();
    let of = |all: &[Access]| named.iter().copied().filter(|u| all.contains(&u.access)).collect::<Vec<_>>();
    let (read, changed) = match statement {
        // The records of the file, and INTO. Not what else the statement fills: FILE STATUS, the key, the length of the record.
        "readStatement" | "returnStatement" => {
            let name = node.child_named("fileName").map(|n| name_of(&n));
            let file = p.files.iter().position(|f| Some(&f.name) == name.as_ref());
            (uses.iter().filter(|u| u.implicit && file.is_some() && p.items[u.item].file == file).collect(), of(&[Access::Write]))
        }
        // FROM, and the record which is written. Not what else is named: the lines of ADVANCING, KEY.
        "writeStatement" | "rewriteStatement" | "releaseStatement" => {
            let from = crate::into::from_phrase(node).filter(|c| c.is_node_named("identifier"));
            let within = |part: Option<&Rc<Tree>>| named.iter().copied().filter(|u| part.is_some_and(|n| is_within(&u.node, n))).collect::<Vec<_>>();
            (within(from.as_ref()), within(node.child_named("recordName").as_ref()))
        }
        // Two counters of INSPECT are no pair, nor for Micro Focus two items which get the result of an arithmetic statement
        // (HRLHLHDPF60RU032). For IBM all operands of that are (p. 326).
        "inspectStatement" => (of(&[Access::Read]), of(&[Access::Write, Access::Update, Access::ReadWrite])),
        s if is_arithmetic(s) && family == Overlapping::MicroFocus => (of(&[Access::Read]), of(&[Access::Write, Access::Update, Access::ReadWrite])),
        s if is_arithmetic(s) => (named.clone(), of(&[Access::Write, Access::Update, Access::ReadWrite])),
        _ => (of(&[Access::Read, Access::Update, Access::ReadWrite]), of(&[Access::Write, Access::Update, Access::ReadWrite])),
    };
    let is_same_told = match statement {
        "unstringStatement" | "inspectStatement" | "initializeStatement" => true,
        "readStatement" | "returnStatement" | "writeStatement" | "rewriteStatement" | "releaseStatement" => true,
        "stringStatement" => family == Overlapping::Ibm,
        _ => false,
    };
    for b in &changed {
        for a in &read {
            let is_same = a.item == b.item;
            if Rc::ptr_eq(&a.node, &b.node) || is_same && !is_same_told {
                continue;
            }
            let (Some((record, x)), Some((other, y))) = (bytes(p, a.item), bytes(p, b.item)) else { continue };
            if record != other || x.0 >= y.1 || y.0 >= x.1 {
                continue;
            }
            let is_address = || [a, b].iter().all(|u| p.items[u.item].usage.is_pointer());
            let is_allowed = statement == "moveStatement"
                && match family {
                    // As SET, of which nothing is told.
                    Overlapping::MicroFocus if crate::pointer_coercion::moves_as_set(&p.settings) && is_address() => true,
                    // With BYTE-MODE-MOVE; without it the run stops for another reason.
                    Overlapping::MicroFocus => is_text(p, a.item) && is_text(p, b.item) && x.0 < y.0,
                    Overlapping::Ibm if p.items[b.item].justified => false,
                    Overlapping::Ibm => is_text(p, a.item) && is_text(p, b.item) && (x.0 == y.0 || x.0 < y.0 && y.1 - y.0 <= x.1 - x.0),
                };
            if !is_allowed {
                return Some((a.item, b.item));
            }
        }
    }
    // IBM only: the item of INSPECT TALLYING with a text after BEFORE or AFTER (Enterprise COBOL 6.4 Language Reference, PDF
    // p. 387), though neither is changed. The text is named first.
    if statement == "inspectStatement" && family == Overlapping::Ibm && node.has_child("tallyingPhrase") {
        if let Some(item_node) = node.child_named("identifier") {
            if let Some(item) = read.iter().find(|u| is_within(&u.node, &item_node)) {
                for text in read.iter().filter(|u| u.node.ancestor("locationPhrase").is_some()) {
                    let (Some((record, x)), Some((other, y))) = (bytes(p, text.item), bytes(p, item.item)) else { continue };
                    if record != other || x.0 >= y.1 || y.0 >= x.1 {
                        continue;
                    }
                    return Some((text.item, item.item));
                }
            }
        }
    }
    None
}

fn is_within(node: &Rc<Tree>, above: &Rc<Tree>) -> bool {
    std::iter::successors(Some(node.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, above))
}

fn is_arithmetic(statement: &str) -> bool {
    matches!(statement, "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" | "computeStatement")
}

/// Whether a MOVE from or to it is one of characters: a group, or an alphanumeric or alphabetic item.
fn is_text(p: &Program, item: ItemId) -> bool {
    let i = &p.items[item];
    i.is_group() || i.usage == Usage::Display && i.picture.as_ref().is_some_and(|c| matches!(c.category, Category::Alphanumeric | Category::Alphabetic))
}

/// Whether the statement names the whole item, and not in a subscript, a reference modification or an argument.
pub(crate) fn is_whole(p: &Program, u: &Use) -> bool {
    const INSIDE: [&str; 6] = ["subscript", "referenceModifier", "function", "functionWithoutKeyword", "addressOf", "pointedAt"];
    let above = || std::iter::successors(u.node.parent(), |n| n.parent()).take_while(|n| !n.is_node_named("statement"));
    let is_in_table = std::iter::successors(Some(u.item), |&i| p.items[i].parent).any(|i| p.items[i].occurs.is_some());
    let has_part = above().take_while(|n: &Rc<Tree>| !STATEMENTS.iter().any(|s| n.is_node_named(s))).filter(|n| n.is_node_named("identifier")).any(|n| text_of(&n).contains('('));
    !is_in_table && !has_part && !above().any(|n| INSIDE.iter().any(|i| n.is_node_named(i)))
}

/// The storage which an item is in, by the first description of it, and which bytes of that it has.
pub(crate) fn bytes(p: &Program, item: ItemId) -> Option<(ItemId, (u64, u64))> {
    let l = p.items[item].layout.filter(|l| !l.moves && !l.assumed && l.bits.is_none())?;
    let first = |r: ItemId| std::iter::successors(Some(r), |&i| p.items[i].redefines).last().expect("at least itself");
    // The records of a file are in one storage, and with SAME RECORD AREA those of several.
    let record = first(p.record_of(item));
    let storage = p.items[record].file.and_then(|f| p.files[f].first_record).unwrap_or(record);
    Some((storage, (l.offset, l.offset + l.total())))
}
