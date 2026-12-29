//! Elements of tables whose subscripts are arithmetic expressions.
//!
//! "A subscript can be an arithmetic expression" ([MF] HRLHLHCLANU045F002 of Visual COBOL 11.0; in the general format
//! GUID-651DDF89). Without a qualifier the grammar cannot tell `E(I * J)` from a call of a function without the word
//! FUNCTION, and takes it for that (`functionWithoutKeyword`). Here, where the data items are known, such a call is made
//! the element which it is, so that all the rest takes it as it takes `E(I)`. With a qualifier, `E OF T(I * J)`, the
//! expression is put in a `subscript` as the others are.

use std::rc::Rc;

use cobaltite_core::data::{Data, NodeName, Tag};
use cobaltite_core::trees::Tree;

use crate::syntax::{is_unit, name_of, text_of};
use crate::{Definition, Model, ProgramId};

/// Doing it again changes nothing.
pub(crate) fn to_elements(model: &Model) {
    for id in 0..model.programs.len() {
        let mut todo = vec![model.programs[id].node.clone()];
        while let Some(node) = todo.pop() {
            // The nodes are moved, not copied, so one inside, as in E(E(I * J) * J), is found in its new place.
            todo.extend(node.children().into_iter().filter(|c| c.is_node() && !is_unit(c)));
            if node.is_node_named("qualifiedDataName") {
                put_in_subscript(&node);
            } else if node.is_node_named("functionWithoutKeyword") && is_element(model, id, &node) {
                replace(&node);
            }
        }
    }
}

fn node(like: &Tree, name: &str) -> Rc<Tree> {
    Tree::new(Data::Start(NodeName::new(like.namespace().unwrap_or_default(), name)))
}

/// `within` [ `child` ]
fn around(within: &str, child: Rc<Tree>) -> Rc<Tree> {
    let out = node(&child, within);
    out.add_child(child);
    out
}

fn put_in_subscript(name: &Rc<Tree>) {
    while let Some(at) = name.children().iter().position(|c| c.is_node_named("arithmeticSubscript")) {
        let expression = name.remove_child(at);
        name.insert_child(at, around("subscript", expression));
    }
}

/// Whether the name before the arguments is that of a table, of an item in one or of a condition-name of either, and
/// the arguments can be subscripts.
fn is_element(model: &Model, id: ProgramId, call: &Rc<Tree>) -> bool {
    let Some(function) = call.child_named("functionName") else { return false };
    let arguments = call.children_named("argument");
    // Not `F : LENGTH (…)`, and not a section with BY REFERENCE, BY VALUE or BY CONTENT.
    let is_plain = call.child_tokens().iter().filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA)).all(|t| matches!(t.text().trim(), "" | "(" | ")" | ","));
    is_plain && !arguments.is_empty() && arguments.iter().all(can_be_subscript) && is_in_table(model, id, &name_of(&function))
}

/// The definition in the innermost program which has one, as elsewhere; whether that can be used is told when the
/// name is resolved.
fn is_in_table(model: &Model, id: ProgramId, name: &str) -> bool {
    let mut program = Some(id);
    while let Some(id) = program {
        let p = &model.programs[id];
        if let Some(found) = p.names.get(name) {
            // A section or a function of the user of that name is what is called.
            let item = |d: &Definition| match *d {
                Definition::Item(i) => Some(i),
                Definition::Condition(c) => Some(p.conditions[c].item),
                _ => None,
            };
            let mut items = found.iter().map(item);
            return items.all(|i| i.is_some_and(|i| std::iter::successors(Some(i), |&i| p.items[i].parent).any(|i| p.items[i].occurs.is_some())));
        }
        program = p.parent;
    }
    false
}

/// A number with decimals or characters is none, and stays the argument it is.
fn can_be_subscript(argument: &Rc<Tree>) -> bool {
    match argument.children().into_iter().find(|c| c.is_node()) {
        Some(n) if n.is_node_named("literal") => {
            let text = text_of(&n);
            let digits = text.strip_prefix(['+', '-']).unwrap_or(&text);
            !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
        }
        n => n.is_some(),
    }
}

fn replace(call: &Rc<Tree>) {
    let Some(parent) = call.parent() else { return };
    let Ok(at) = usize::try_from(call.child_index()) else { return };
    let (name, element) = (node(call, "qualifiedDataName"), node(call, "identifier_format2"));
    let mut modifier = None;
    while call.child_count() > 0 {
        let child = call.remove_child(0);
        match child.name() {
            Some("functionName") => name.add_child(renamed(&child, "dataName")),
            Some("argument") => {
                while child.child_count() > 0 {
                    let part = child.remove_child(0);
                    let subscript = match part.name() {
                        Some("arithmeticExpression") => around("subscript", around("arithmeticSubscript", part)),
                        Some(_) => around("subscript", around("directSubscript", part)),
                        None => part,
                    };
                    name.add_child(subscript);
                }
            }
            Some("referenceModifier") => modifier = Some(child),
            _ => name.add_child(child),
        }
    }
    element.add_child(name);
    if let Some(m) = modifier {
        element.add_child(m);
    }
    parent.remove_child(at);
    parent.insert_child(at, element);
}

fn renamed(from: &Rc<Tree>, name: &str) -> Rc<Tree> {
    let out = node(from, name);
    while from.child_count() > 0 {
        out.add_child(from.remove_child(0));
    }
    out
}
