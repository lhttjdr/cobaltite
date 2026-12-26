//! What a file is assigned to by the ASSIGN clause of its SELECT: the one rule for the lowering, which opens the file, and for
//! the graph, which joins the programs that share it.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_rules::VariableContents;

use crate::syntax::text_of;
use crate::{Outcome, Program};

/// How an ASSIGN clause names the file, before it is asked whether a word is a data item.
pub enum AssignedTo {
    /// A literal, or a word which is an item or a name ([`Program::assigns_to_items`]), also one after PRINTER.
    Named(Rc<Tree>),
    /// The word after EXTERNAL, of which what is after the last hyphen is the external name (HRLHLHPDF209).
    External(Rc<Tree>),
    /// [MF] What is after DYNAMIC: an item whose value is the name (HRLHLHPDF209).
    Dynamic(Rc<Tree>),
    /// [MF] The `diskClause` of PRINTER or PRINTER-1 without the name of a file.
    Printer(Rc<Tree>),
    /// Something which is not executed, as several names or a device: the node which is refused.
    Other(Rc<Tree>),
}

/// The name of the file which a program is assigned to, as far as the source tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileName {
    /// The text of a literal, in its quotes.
    Literal(String),
    /// A word which is the name.
    Word(String),
    /// Known only when the program runs, or not at all.
    Unknown,
}

impl Program {
    /// What `clause`, an `assignClause` of a file of this program, assigns it to.
    ///
    /// [MF] PRINTER and PRINTER-1 are ignored before the name of a file (HRLHLHPDF209 of Enterprise Developer 2.1).
    pub fn assigned_to(&self, clause: &Rc<Tree>) -> AssignedTo {
        let Some(to) = clause.child_named("assignToClause") else { return AssignedTo::Other(clause.clone()) };
        if let Some(device) = self.printer(clause) {
            let names: Vec<Rc<Tree>> = parts(&device).into_iter().filter_map(|p| if let Part::Node(n) = p { Some(n) } else { None }).collect();
            return match names.as_slice() {
                [] => AssignedTo::Printer(device),
                [name] => AssignedTo::Named(name.clone()),
                _ => AssignedTo::Other(clause.clone()),
            };
        }
        let (mut words, mut nodes) = (Vec::new(), Vec::new());
        for part in parts(&to) {
            match part {
                Part::Word(w) if w == "TO" => {}
                Part::Word(w) => words.push(w),
                Part::Node(n) => nodes.push(n),
            }
        }
        let word = match words.as_slice() {
            [] => "",
            [w] if w == "EXTERNAL" || w == "DYNAMIC" && self.maps_file_names() => w.as_str(),
            _ => return AssignedTo::Other(clause.clone()),
        };
        let [name] = nodes.as_slice() else { return AssignedTo::Other(to) };
        match word {
            "" => AssignedTo::Named(name.clone()),
            "DYNAMIC" => AssignedTo::Dynamic(name.clone()),
            _ if name.is_node_named("name") => AssignedTo::External(name.clone()),
            _ => AssignedTo::Other(clause.clone()),
        }
    }

    /// Whether files are named as Micro Focus has it.
    fn maps_file_names(&self) -> bool {
        self.settings.rules.run.variable_contents == Some(VariableContents::MicroFocus)
    }

    /// [MF] The `diskClause` of ASSIGN TO PRINTER or PRINTER-1, with names of files after it or without.
    pub fn printer(&self, clause: &Rc<Tree>) -> Option<Rc<Tree>> {
        let to = clause.child_named("assignToClause").filter(|_| self.maps_file_names())?;
        // Not after DYNAMIC or EXTERNAL.
        let is_alone = parts(&to).iter().all(|p| !matches!(p, Part::Word(w) if w != "TO"));
        to.child_named("diskClause").filter(|d| is_alone && matches!(device_of(d).as_str(), "PRINTER" | "PRINTER-1"))
    }

    /// Whether `name`, a word in an ASSIGN clause, can be an item, by the directive before it or as for the program, as
    /// ASSIGN"DYNAMIC" of Micro Focus has it; with ASSIGN"EXTERNAL" it is an external name (HRCDRHCDIR1D), and for IBM too.
    pub fn assigns_to_items(&self, name: &Rc<Tree>) -> Option<bool> {
        self.rules_of_assigned(name).run.assigns_to_items
    }

    /// The name of the file which `clause` tells, by the rule with which the lowering opens it: a literal, the external name of a
    /// word, in upper case (HRLHLHCLANU005), or a word which is no item, as it is written.
    ///
    /// COBOL 3.2 and Object COBOL 4.1 map the external name by what is after the last hyphen too, though they do not tell which
    /// file is opened when nothing maps it.
    pub fn file_name(&self, clause: &Rc<Tree>) -> FileName {
        let external = |name: &Rc<Tree>| {
            cobaltite_rules::external_name(&text_of(name).to_uppercase()).map_or(FileName::Unknown, |n| FileName::Word(n.to_string()))
        };
        match self.assigned_to(clause) {
            AssignedTo::Named(name) => match name.name().unwrap_or_default() {
                "literal" => FileName::Literal(text_of(&name)),
                "name" | "dataName" => match self.assigns_to_items(&name) {
                    Some(true) if self.is_item(&name) => FileName::Unknown,
                    Some(true) => FileName::Word(text_of(&name)),
                    Some(false) => external(&name),
                    None => FileName::Unknown,
                },
                // A device of another dialect with a name after it, such as DISK of RM/COBOL.
                _ => only_literal(&name),
            },
            AssignedTo::External(name) => external(&name),
            AssignedTo::Dynamic(_) | AssignedTo::Printer(_) | AssignedTo::Other(_) => FileName::Unknown,
        }
    }

    /// Whether `name`, in an ASSIGN clause, is an item of this program, or a GLOBAL one around it.
    fn is_item(&self, name: &Rc<Tree>) -> bool {
        let word = text_of(name);
        self.items.iter().any(|i| i.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&word)))
            || self.references.iter().any(|r| Rc::ptr_eq(&r.node, name) && matches!(r.outcome, Outcome::Resolved(_) | Outcome::Ambiguous(_)))
    }
}

fn only_literal(device: &Rc<Tree>) -> FileName {
    let names: Vec<Rc<Tree>> = parts(device).into_iter().filter_map(|p| if let Part::Node(n) = p { Some(n) } else { None }).collect();
    match names.as_slice() {
        [literal] if literal.is_node_named("literal") => FileName::Literal(text_of(literal)),
        _ => FileName::Unknown,
    }
}

/// The words of a `diskClause` without the names of files: `PRINTER-1` is two tokens, `PRINTER-` and `1`.
pub fn device_of(clause: &Tree) -> String {
    parts(clause).into_iter().filter_map(|p| if let Part::Word(w) = p { Some(w) } else { None }).collect()
}

/// A part of a node which matters: a node, or a word in upper case.
pub enum Part {
    Node(Rc<Tree>),
    Word(String),
}

/// Without statements which the preprocessor has applied, such as COPY, COPY RESOURCE, which puts no
/// text into the program (see [`crate::is_copied`]), and directives:
/// see [`crate::Program::refused`]. A word which goes on on the next line is one part.
pub fn parts(node: &Tree) -> Vec<Part> {
    let mut out = Vec::new();
    let mut continued = false;
    // A COPY in the procedure division is a compilerStatement of a sentence.
    let is_copy = |c: &Tree| crate::is_copied(c) || (c.is_node_named("compilerStatement") && c.child_named("copyStatement").is_some_and(|s| crate::is_copied(&s)));
    for c in node.children().into_iter().filter(|c| !is_copy(c) && !c.is_node_named("directive")) {
        if let Some(t) = c.token() {
            if is_text(t) {
                let text = t.text().to_uppercase();
                match out.last_mut().filter(|_| std::mem::take(&mut continued)) {
                    Some(Part::Word(before)) => before.push_str(&text),
                    _ => out.push(Part::Word(text)),
                }
            }
            // The hyphen before the rest of it.
            continued |= t.has_tag(Tag::SKIPPED);
        } else if c.is_node() && !(c.is_node_named("unknown") && text_of(&c).is_empty()) {
            out.push(Part::Node(c));
            continued = false;
        }
    }
    out
}

fn is_text(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED])
        && !matches!(t.text().trim(), "" | "," | ";" | ".")
}
