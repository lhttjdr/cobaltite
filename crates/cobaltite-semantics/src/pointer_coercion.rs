//! The coercion of a typed pointer, and what SET and MOVE do with addresses.
//!
//! "Pointer coercion can be specified after the pointer or ADDRESS OF identifier to ensure the types match" ([MF] USAGE,
//! orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0). The grammar cannot tell `AS typedef-name` from the object view of managed
//! COBOL, `AS class-name`, and takes it for that (`objectView`), as a part of the identifier before it. Here, where the types
//! are known, such a view in SET and MOVE is made the coercion which it is (`pointerCoercion`), beside the operand and not in it,
//! so that all the rest takes it as it takes a coercion which the grammar has found.
//!
//! [MF] MOVE of a pointer or of ADDRESS OF does what SET does (HRLHLHPDFA02 of Enterprise Developer 2.1). The grammar has
//! `ADDRESS OF X` there as an identifier (`dataAddressIdentifier`), and in SET as `addressOf`: here it becomes that, so that the
//! readers of an address know both statements. [`address_moves`] and [`gets_address`] tell them what a statement does.

use std::rc::Rc;

use cobaltite_core::data::{Data, NodeName};
use cobaltite_core::trees::Tree;
use cobaltite_rules::of_dialect::{Colons, PointersInMove};

use crate::syntax::{all_below, first_below, is_unit, name_of};
use crate::{Model, ProgramId, Settings};

/// Doing it again changes nothing.
pub(crate) fn to_coercions(model: &Model) {
    for id in 0..model.programs.len() {
        let settings = &model.programs[id].settings;
        let (has_coercions, moves_as_set) = (has_coercions(settings), moves_as_set(settings));
        if !has_coercions && !moves_as_set {
            continue;
        }
        let mut todo = vec![model.programs[id].node.clone()];
        while let Some(node) = todo.pop() {
            todo.extend(node.children().into_iter().filter(|c| c.is_node() && !is_unit(c)));
            let is_move = node.is_node_named("moveStatement") && moves_as_set && !node.has_child("corresponding");
            if is_move {
                addresses_in_move(&node);
            }
            if has_coercions && (is_move || node.is_node_named("setStatement")) {
                in_statement(model, id, &node);
            }
        }
    }
}

/// The coercion came with pointer dereferencing, which the rule of `::` tells.
fn has_coercions(settings: &Settings) -> bool {
    settings.rules.dialect().colons == Colons::NamesAndPointers
}

/// [MF] Whether MOVE of an address is read as the SET which does the same, also at a level which does not allow it.
pub fn moves_as_set(settings: &Settings) -> bool {
    settings.rules.dialect().pointers_in_move != PointersInMove::ByRunRules
}

/// `ADDRESS OF X` as the sender or a receiver of MOVE becomes `addressOf`, with what the identifier had.
fn addresses_in_move(s: &Rc<Tree>) {
    let sender = s.child_named("sending").and_then(|sending| sending.child_named("identifier"));
    for operand in sender.into_iter().chain(s.children_named("identifier")) {
        let (Some(within), Some(address)) = (operand.parent(), operand.child_named("dataAddressIdentifier")) else { continue };
        let at = operand.child_index() as usize;
        operand.remove_child(address.child_index() as usize);
        within.remove_child(at);
        within.insert_child(at, renamed(&address, "addressOf"));
    }
}

/// The value of SET is in `to`, with its coercion; each receiver, and the sender of MOVE, is in the statement, with its own behind it.
fn in_statement(model: &Model, id: ProgramId, statement: &Rc<Tree>) {
    for operand in statement.children().into_iter().filter(|c| c.is_node()) {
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
            statement.insert_child(operand.child_index() as usize + 1, coercion);
        }
    }
}

/// The object view at the end of an operand of SET or MOVE, which is in the innermost identifier: `ADDRESS OF G AS T` has it in G.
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
pub(crate) fn is_typedef(model: &Model, id: ProgramId, name: &str) -> bool {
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

/// An operand of a statement which gives addresses, with the coercion behind it, or an object view which is there, as its name is no
/// TYPEDEF. That view can be within the operand too.
#[derive(Clone)]
pub struct End {
    pub node: Rc<Tree>,
    pub coercion: Option<Rc<Tree>>,
}

impl End {
    /// The name behind AS, and its node.
    pub(crate) fn wanted(&self) -> Option<(String, Rc<Tree>)> {
        if let Some(name) = self.coercion.as_ref().and_then(|c| c.child_named("typedefName")) {
            return Some((name_of(&name), name));
        }
        let view = self.coercion.clone().or_else(|| view_of(&self.node))?;
        Some((typedef_name(&view)?, view.child_named("typeName")?))
    }
}

/// What the receivers of an address get.
pub enum From {
    /// The operand, of whose kind the tree does not tell: only a pointer, ADDRESS OF and NULL are addresses.
    Value(End),
    /// Their own address changes, by UP or DOWN.
    Moved,
}

/// Receivers which get one value.
pub struct AddressMove {
    pub receivers: Vec<End>,
    pub from: From,
}

/// What a SET or MOVE statement gives to its receivers, if that can be an address: the tree alone does not tell. Of SET each group of
/// receivers with its TO, UP or DOWN, of MOVE the one sender with all receivers; nothing of another statement.
pub fn address_moves(statement: &Rc<Tree>) -> Vec<AddressMove> {
    let nodes = |n: &Rc<Tree>| n.children().into_iter().filter(|c| c.is_node()).collect::<Vec<_>>();
    // With the coercion behind each, or the view where the name is no TYPEDEF.
    let ends = |of: Vec<Rc<Tree>>| {
        let mut all: Vec<End> = Vec::new();
        for node in of {
            match all.last_mut() {
                Some(end) if ["pointerCoercion", "objectView"].iter().any(|n| node.is_node_named(n)) => end.coercion = Some(node),
                _ => all.push(End { node, coercion: None }),
            }
        }
        all
    };
    if statement.is_node_named("moveStatement") {
        let mut all = ends(nodes(statement)).into_iter();
        let Some(sent) = all.next().filter(|s| ["sending", "literal"].iter().any(|n| s.node.is_node_named(n))) else { return Vec::new() };
        let value = if sent.node.is_node_named("sending") { nodes(&sent.node).into_iter().next() } else { Some(sent.node) };
        let Some(node) = value else { return Vec::new() };
        let receivers = all.filter(|e| ["identifier", "addressOf"].iter().any(|n| e.node.is_node_named(n))).collect();
        return vec![AddressMove { receivers, from: From::Value(End { node, coercion: sent.coercion }) }];
    }
    if !statement.is_node_named("setStatement") {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut receivers = Vec::new();
    for end in ends(nodes(statement)) {
        let from = match end.node.name().unwrap_or_default() {
            "to" => ends(nodes(&end.node)).into_iter().next().map(From::Value),
            "up" | "down" => Some(From::Moved),
            "qualifiedDataName" | "identifier" | "addressOf" => {
                receivers.push(end);
                continue;
            }
            _ => None,
        };
        // Another phrase of SET has other receivers.
        let receivers = std::mem::take(&mut receivers);
        found.extend(from.map(|from| AddressMove { receivers, from }));
    }
    found
}

/// Whether this `addressOf` gets an address from SET or MOVE. What comes after TO of SET, and the sender of MOVE, are in nodes of their
/// own.
pub fn gets_address(address_of: &Rc<Tree>) -> bool {
    address_of.is_node_named("addressOf") && address_of.parent().is_some_and(|s| ["setStatement", "moveStatement"].iter().any(|n| s.is_node_named(n)))
}

/// [MF] Why AS cannot be in this MOVE of an address, below the level of typed pointers.
pub(crate) fn coercion_not_allowed(settings: &Settings, statement: &str) -> Option<String> {
    (!has_coercions(settings)).then(|| format!("{statement}: AS in a MOVE came with typed pointers in Visual COBOL and Enterprise Developer 10.0, level 23 (USAGE, orn0QZ4XgkL2ETAB_kfGIw)"))
}

/// [MF] Whether AS of SET and MOVE is asked for its TYPEDEF.
pub(crate) fn looks_at_names(settings: &Settings) -> bool {
    moves_as_set(settings) && has_coercions(settings)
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
