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

use std::rc::Rc;

use cobaltite_core::data::{Data, NodeName};
use cobaltite_core::trees::Tree;

/// Gives each class of the tree whose body has class data or class methods of format 2 a
/// CLASS-OBJECT paragraph with them. A class which has one already is left as it is. Doing it
/// again changes nothing.
pub fn to_class_object_paragraphs(tree: &Rc<Tree>) {
    for class in all_classes(tree) {
        if class.has_child("classObjectDefinition") || class.has_child("factoryDefinition") {
            continue;
        }
        let mut moved: Vec<Rc<Tree>> = Vec::new();
        if let Some(division) = class.child_named("dataDivision") {
            if let Some(at) = division.children().iter().position(|c| c.is_node_named("objectStorageSection")) {
                moved.push(division.remove_child(at));
            }
        }
        // The methods of the class body, and those after the header of its procedure division,
        // whose sentences stay there (17.4, format 2: "the class procedure division").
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
            continue;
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
