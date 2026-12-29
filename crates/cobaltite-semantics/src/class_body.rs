//! [MF OO COBOL] The class body of OOCTRL(-N), format 2 of 17.4 "Class-body" in the Language
//! Reference of Object COBOL 4.1 (lrooxt; the same in Net Express 3.0 to 4.0 and Server Express 2.0
//! and 2.2 SP1): the class data, in the Object-Storage Section of the data division of the class,
//! and the class methods are in the class body itself, before the OBJECT paragraph. With
//! OOCTRL(+N), format 1, they are in a CLASS-OBJECT paragraph, "the preferred syntax".
//!
//! Format 2 is made format 1 here: the Object-Storage Section of the class and the methods of its
//! body go into a CLASS-OBJECT paragraph of their own, which has no words of its own, so that the
//! rest takes them as it takes those of a CLASS-OBJECT paragraph. What else is in the data
//! division of the class stays where it is: "Data items declared in the File Section or
//! Working-Storage Section can be referenced from instance methods and class methods and from the
//! Procedure Division of this class", and so can those of format 1; "Method-1 is a class method"
//! and "Data items declared in the Object-Storage Section may be referenced from class methods"
//! (17.4).
//!
//! The statements of the procedure division of the class, the "class initialization code", can use
//! the class object, in both formats: "You can use it for initializing class object data" (11.4.2 of
//! "OO Programming with Object COBOL" of Server Express 2.0), that of an intrinsic class "must set a
//! default size in bytes ... in data item STORAGEREQUIREMENTS", which its superclass declares
//! (18.3.1, opfwin), and the class library of Personal COBOL for Windows 1.1 (1996) sends messages to
//! SELF there (comp5.cbl, exptnmgr.cbl). So where they do, they go into the CLASS-OBJECT paragraph as
//! a unit of their own, [`INITIALIZATION`], which sees what a class method sees. They stay the
//! statements of the class: a name which both have is that of the class ([`is_initialization`]).

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::data::{Data, NodeName};
use cobaltite_core::trees::Tree;

use crate::syntax::{all_below, name_of, text_of};

/// The node with the class initialization code, in the CLASS-OBJECT paragraph of the class.
pub const INITIALIZATION: &str = "classInitialization";

/// Whether the unit is the class initialization code. "When identically named items exist, a source elements's reference to
/// such a name ... is to the item which that source element describes rather than to the item possessing the same name,
/// described in another source element" (2.2.3 of lrclan in Server Express 2.0, HRLHLHCLANU007 of Visual COBOL 11.0): these
/// statements are of the class, whose data go before those of the class object nested in it (11.4 of opclap).
pub fn is_initialization(unit: &Tree) -> bool {
    unit.is_node_named(INITIALIZATION)
}

/// The sections of a class whose names only the unit which has the section can use, so that its procedure division stays with it.
const OF_ONE_UNIT: [(&str, &str); 3] = [("reportSection", "REPORT SECTION"), ("screenSection", "SCREEN SECTION"), ("communicationSection", "COMMUNICATION SECTION")];

/// Puts the procedure division of a class with a CLASS-OBJECT paragraph into that, as [`INITIALIZATION`], if it uses something
/// of the class object. In format 2 the Local-Storage Section goes with it, and is a reason to move it: this "may be referenced only
/// from the statements in the Procedure Division of this class, not from any methods" (17.4, HRLHLHOOXT04). In format 1 "data items
/// declared in the Data Division may be referenced from instance methods and class methods", so it stays with the class. One with
/// parameters stays, which no page has, and that of a class with a section of [`OF_ONE_UNIT`], where [`why_not_used`] tells it.
fn move_initialization(class: &Rc<Tree>) {
    let Some(paragraph) = class.child_named("classObjectDefinition") else { return };
    let children = class.children();
    let Some(at) = children.iter().position(|c| c.is_node_named("procedureDivision")) else { return };
    let has_parameters = children[at].child_named("header").is_some_and(|h| h.children().iter().any(|c| c.is_node()));
    let data = class.child_named("dataDivision");
    let local = data.as_ref().filter(|_| is_of_class_body(&paragraph)).and_then(|d| d.children().iter().position(|c| c.is_node_named("localStorageSection")));
    if has_parameters || section_of_one_unit(class).is_some() || !has_statement(&children[at]) || local.is_none() && !uses_class_object(&children[at], &paragraph) {
        return;
    }
    let division = class.remove_child(at);
    let node = |name: &str| Tree::new(Data::Start(NodeName::new(class.namespace().unwrap_or_default(), name)));
    let unit = node(INITIALIZATION);
    if let (Some(data), Some(at)) = (data, local) {
        let own = node("dataDivision");
        own.add_child(data.remove_child(at));
        unit.add_child(own);
    }
    unit.add_child(division);
    // Before the class methods, as in the source; without any, after the words and the data of the paragraph.
    let parts = paragraph.children();
    let methods = parts.iter().position(|c| c.is_node_named("methodDefinition") || c.is_node_named("procedureDivision"));
    let after_words = parts.iter().position(|c| c.is_token() && c.text() == ".").map_or(0, |i| i + 1);
    let after_data = parts.iter().rposition(|c| c.is_node()).map_or(0, |i| i + 1);
    paragraph.insert_child(methods.unwrap_or(after_words.max(after_data)), unit);
}

fn section_of_one_unit(class: &Rc<Tree>) -> Option<&'static str> {
    let data = class.child_named("dataDivision")?;
    OF_ONE_UNIT.iter().find(|(node, _)| data.has_child(node)).map(|(_, name)| *name)
}

/// The names of the data of a CLASS-OBJECT paragraph, with those it inherits.
fn names_of(paragraph: &Rc<Tree>) -> HashSet<String> {
    let parts = paragraph.children();
    let data = parts.iter().filter(|c| c.is_node() && !c.is_node_named("methodDefinition") && !c.is_node_named(INITIALIZATION));
    data.flat_map(|c| ["entryName", "indexName"].map(|n| all_below(c, n)).concat()).map(|n| name_of(&n)).collect()
}

/// Whether a word of the statements is SELF or SUPER, or the name of something of the class object. One in a literal does no harm.
fn uses_class_object(statements: &Rc<Tree>, paragraph: &Rc<Tree>) -> bool {
    let names = names_of(paragraph);
    let text = text_of(statements).to_uppercase();
    text.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_').any(|w| w == "SELF" || w == "SUPER" || names.contains(w))
}

/// Why the procedure division of a class does not find `name`, SELF or something of the class object, if it stays with the class
/// for one of its sections.
pub fn why_not_used(unit: &Rc<Tree>, name: &str) -> Option<String> {
    let class = unit.child_named("classDefinition")?;
    let section = section_of_one_unit(&class)?;
    let paragraph = class.child_named("classObjectDefinition")?;
    let is_its = name == "SELF" || names_of(&paragraph).contains(name);
    // Only format 2 of the class body has it so for all programs, and only for two of the sections.
    let page = if is_of_class_body(&paragraph) && section != "COMMUNICATION SECTION" { " (17.4 \"Class-body\", format 2)" } else { "" };
    is_its.then(|| {
        format!("not supported: {name} of the class object in the PROCEDURE DIVISION of a class with a {section}, not yet, as only the class itself can use that section here{page}: use it in a class method")
    })
}

fn has_statement(node: &Rc<Tree>) -> bool {
    node.children().iter().any(|c| c.is_node_named("statement") || has_statement(c))
}

/// Gives each class of the tree whose body has class data or class methods of format 2 a
/// CLASS-OBJECT paragraph with them; a class which has one already keeps it. Then the class
/// initialization code goes there ([`INITIALIZATION`]). Doing it again changes nothing.
pub fn to_class_object_paragraphs(tree: &Rc<Tree>) {
    for class in all_classes(tree) {
        make_paragraph(&class);
        move_initialization(&class);
    }
}

/// The CLASS-OBJECT paragraph of a class body of format 2.
fn make_paragraph(class: &Rc<Tree>) {
    if class.has_child("classObjectDefinition") || class.has_child("factoryDefinition") {
        return;
    }
    let mut moved: Vec<Rc<Tree>> = Vec::new();
    if let Some(division) = class.child_named("dataDivision") {
        if let Some(at) = division.children().iter().position(|c| c.is_node_named("objectStorageSection")) {
            moved.push(division.remove_child(at));
        }
    }
    // The methods of the class body, and those after the header of its procedure division,
    // whose sentences are not those of a method (17.4, format 2: "the class procedure division").
    let mut first = None;
    let mut at = 0;
    while at < class.child_count() {
        let c = class.children()[at].clone();
        if c.is_node_named("methodDefinition") {
            first.get_or_insert(at);
            moved.push(class.remove_child(at));
            continue;
        }
        if c.is_node_named("procedureDivision") {
            let mut i = 0;
            while i < c.child_count() {
                if c.children()[i].is_node_named("methodDefinition") {
                    moved.push(c.remove_child(i));
                } else {
                    i += 1;
                }
            }
        }
        at += 1;
    }
    if !moved.iter().any(|m| m.is_node_named("methodDefinition") || m.is_node_named("objectStorageSection")) {
        return;
    }
    let name = NodeName::new(class.namespace().unwrap_or_default(), "classObjectDefinition");
    let paragraph = Tree::new(Data::Start(name));
    for m in moved {
        paragraph.add_child(m);
    }
    let place = first
        .or_else(|| class.children().iter().position(|c| c.is_node_named("instanceDefinition")))
        .unwrap_or(class.child_count());
    class.insert_child(place.min(class.child_count()), paragraph);
}

/// Whether a CLASS-OBJECT paragraph was made of a class body of format 2: it has no words of its
/// own.
pub fn is_of_class_body(paragraph: &Tree) -> bool {
    paragraph.is_node_named("classObjectDefinition") && !paragraph.children().iter().any(|c| c.is_token())
}

fn all_classes(tree: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    let mut stack = vec![tree.clone()];
    while let Some(t) = stack.pop() {
        if t.is_node_named("classDefinition") {
            out.push(t.clone());
        }
        stack.extend(t.children().into_iter().rev());
    }
    out
}
