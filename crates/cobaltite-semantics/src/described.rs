//! [MF managed COBOL] The parameters and the returned item which the header of a method, property, indexer, iterator or
//! operator describes itself, with AS: they "must either be defined as 01 level records in the Linkage Section or be followed by the AS
//! phrase", and references to them "are resolved in accordance with their description in the Linkage Section or the AS phrase"
//! (HRLHLHDPF602 of Enterprise Developer 2.1). They stand in the header of the procedure division, or in parentheses after the
//! name (HRLHLHPDFX06 for a method, GUID-3148BD21 for an indexer, HRLHLHPDFX14 for an iterator, HRLHLHPDFX11 for an operator).

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::name_of;
use crate::{DataItem, ItemId, Program, Section};

/// An item which a header describes.
pub struct Described {
    /// What has the type below it.
    pub node: Rc<Tree>,
    pub name: Rc<Tree>,
    pub ty: Rc<Tree>,
    /// An array of managed COBOL, with OCCURS or PARAMS, which is no table of COBOL.
    pub is_array: bool,
}

/// Those of a unit for Micro Focus, in the order of the source. A call prototype has none: its header only describes another
/// program, and neither has a class or a paragraph of it: what is below them is the header of a member.
pub fn in_header(p: &Program) -> Vec<Described> {
    let (unit, mut out) = (&p.node, Vec::new());
    let is_micro_focus = p.settings.rules.run.objects == Some(cobaltite_rules::Objects::MicroFocus);
    if !is_micro_focus || ["callPrototypeDefinition", "programPrototype", "functionPrototype"].iter().any(|n| unit.has_child(n)) {
        return out;
    }
    if p.is_object && !unit.is_node_named("propertyDefinition") {
        return out;
    }
    let part = |name: &str| crate::build::part(unit, name);
    for paragraph in ["methodIdParagraph", "propertyIdParagraph", "iteratorIdParagraph", "operatorIdParagraph"].iter().filter_map(|n| part(n)) {
        for parameter in paragraph.children_named("formalParameter") {
            let is_array = has_word(&parameter, "OCCURS") || has_word(&parameter, "PARAMS");
            out.extend(described(&parameter, &parameter.children(), is_array));
        }
        // The type of a property comes before its RETURNING, and is not that of the item.
        let returning = |c: &Rc<Tree>| is_word(c, "RETURNING") || is_word(c, "YIELDING");
        let after: Vec<Rc<Tree>> = paragraph.children().iter().skip_while(|c| !returning(c)).cloned().collect();
        let is_array = after.iter().any(|c| is_word(c, "OCCURS"));
        out.extend(described(&paragraph, &after, is_array));
    }
    // The header of a property or an indexer is no procedure division; one below it is that of an accessor.
    let division = if unit.is_node_named("propertyDefinition") { unit.child_named("procedureDivisionHeader") } else { part("procedureDivision") };
    let Some(header) = division.and_then(|d| d.child_named("header")) else { return out };
    for group in header.child_named("using").iter().flat_map(|u| u.children().into_iter().filter(|c| c.is_node())) {
        let parts: Vec<Rc<Tree>> = group.children().into_iter().filter(|c| c.is_node()).collect();
        // The AS phrase comes after the parameter, not in it.
        for pair in parts.windows(2).filter(|p| p[0].is_node_named("arg") && p[1].is_node_named("asTypeName")) {
            let name = pair[0].child_named("value").and_then(|v| v.child_named("dataName"));
            let (Some(name), Some(ty)) = (name, pair[1].child_named("typeName")) else { continue };
            let is_array = has_word(&pair[1], "OCCURS") || group.is_node_named("params");
            out.push(Described { node: pair[1].clone(), name, ty, is_array });
        }
    }
    if let Some(returning) = header.child_named("returning") {
        let is_array = has_word(&returning, "OCCURS");
        out.extend(described(&returning, &returning.children(), is_array));
    }
    out
}

/// The record of the linkage section with the name of a described item, among `items`.
pub(crate) fn record_of(items: &[DataItem], d: &Described) -> Option<ItemId> {
    let name = name_of(&d.name);
    let is_it = |i: &DataItem| i.section == Section::Linkage && i.parent.is_none() && i.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&name));
    items.iter().position(is_it)
}

/// Of the first name and type among `children`; nothing for a name without a type.
fn described(node: &Rc<Tree>, children: &[Rc<Tree>], is_array: bool) -> Option<Described> {
    let one = |name: &str| children.iter().find(|c| c.is_node_named(name)).cloned();
    Some(Described { node: node.clone(), name: one("dataName")?, ty: one("typeName")?, is_array })
}

fn is_word(node: &Rc<Tree>, word: &str) -> bool {
    node.token().is_some_and(|t| t.text().trim().eq_ignore_ascii_case(word))
}

/// Whether `node` has this word itself, not in a node below it.
fn has_word(node: &Rc<Tree>, word: &str) -> bool {
    node.children().iter().any(|c| is_word(c, word))
}
