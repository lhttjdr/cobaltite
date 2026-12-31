//! The coercion of a typed pointer.
//!
//! "Pointer coercion can be specified after the pointer or ADDRESS OF identifier to ensure the types match" ([MF] USAGE,
//! orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0). The grammar cannot tell `AS typedef-name` from the object view of managed
//! COBOL, `AS class-name`, and takes it for that (`objectView`), as a part of the identifier before it. Here, where the types
//! are known, such a view in SET is made the coercion which it is (`pointerCoercion`), beside the operand and not in it, so
//! that all the rest takes it as it takes a coercion which the grammar has found.

use std::rc::Rc;

use cobaltite_core::data::{Data, NodeName};
use cobaltite_core::trees::Tree;
use cobaltite_rules::of_dialect::Colons;

use crate::syntax::{all_below, first_below, is_unit, name_of};
use crate::{Model, ProgramId};

/// Doing it again changes nothing.
pub(crate) fn to_coercions(model: &Model) {
    for id in 0..model.programs.len() {
        // The coercion came with pointer dereferencing, which the rule of `::` tells.
        if model.programs[id].settings.rules.dialect().colons != Colons::NamesAndPointers {
            continue;
        }
        let mut todo = vec![model.programs[id].node.clone()];
        while let Some(node) = todo.pop() {
            todo.extend(node.children().into_iter().filter(|c| c.is_node() && !is_unit(c)));
            if node.is_node_named("setStatement") {
                in_set(model, id, &node);
            }
        }
    }
}

/// The value is in `to`, with its coercion; each receiver is in the statement, with its own behind it.
fn in_set(model: &Model, id: ProgramId, set: &Rc<Tree>) {
    for operand in set.children().into_iter().filter(|c| c.is_node()) {
        let Some(view) = view_of(&operand).filter(|v| typedef_name(v).is_some_and(|name| is_typedef(model, id, &name))) else { continue };
        let (Some(within), Some(name)) = (view.parent(), view.child_named("typeName")) else { continue };
        let coercion = node(&view, "pointerCoercion");
        while view.child_count() > 0 {
            let child = view.remove_child(0);
            coercion.add_child(if Rc::ptr_eq(&child, &name) { renamed(&child, "typedefName") } else { child });
        }
        within.remove_child(view.child_index() as usize);
        if operand.is_node_named("to") {
            operand.add_child(coercion);
        } else {
            set.insert_child(operand.child_index() as usize + 1, coercion);
        }
    }
}

/// The object view at the end of an operand of SET, which is in the innermost identifier: `ADDRESS OF G AS T` has it in G.
pub(crate) fn view_of(operand: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut node = operand.clone();
    loop {
        let last = node.children().into_iter().rfind(|c| c.is_node())?;
        match last.name()? {
            "objectView" => return Some(last),
            "identifier" | "addressOf" | "dataAddressIdentifier" => node = last,
            _ => return None,
        }
    }
}

/// The name in `AS name`, if there is nothing else, as TYPE, FACTORY or ONLY.
pub(crate) fn typedef_name(view: &Rc<Tree>) -> Option<String> {
    let ty = view.child_named("typeName")?;
    let name = name_of(&ty);
    (name_of(view).split_whitespace().collect::<Vec<_>>() == ["AS", name.as_str()]).then_some(name)
}

/// A typedef of the program or of one around it, or of any before it in the source ([MF] HRLHLHPDF40P). A class which the
/// REPOSITORY of the program names is nearer than one of another program.
fn is_typedef(model: &Model, id: ProgramId, name: &str) -> bool {
    let has = |p: ProgramId| model.programs[p].items.iter().any(|x| x.is_type() && x.name.as_deref() == Some(name));
    let around: Vec<ProgramId> = std::iter::successors(Some(id), |&p| model.programs[p].parent).collect();
    if around.iter().any(|&p| has(p)) {
        return true;
    }
    let is_class = |p: &ProgramId| {
        let named = all_below(&model.programs[*p].node, "classSpecifier");
        named.iter().filter_map(|c| first_below(c, "className")).any(|c| name_of(&c) == name)
    };
    (0..id).any(has) && !around.iter().any(is_class)
}

fn node(like: &Tree, name: &str) -> Rc<Tree> {
    Tree::new(Data::Start(NodeName::new(like.namespace().unwrap_or_default(), name)))
}

fn renamed(from: &Rc<Tree>, name: &str) -> Rc<Tree> {
    let out = node(from, name);
    while from.child_count() > 0 {
        out.add_child(from.remove_child(0));
    }
    out
}
