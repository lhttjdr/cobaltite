//! [MF] The INVOKED phrase of the PROCEDURE DIVISION header (Method Interface Definition, HRLHLHOOXT08 of Enterprise
//! Developer 2.1 to 11.0; diagrams HRLHLHOOXT08IMG and HRLHLHOOXT09IMG of 2.1 to 12.0):
//!
//! - "A method interface definition must be nested within an external class", and the phrase is in its header. The
//!   header of a call prototype (`PROGRAM-ID. ... IS EXTERNAL`), format 2, has no INVOKED (HRLHLHDPF602, diagram
//!   HRLHLHPDF604IMG). Programs have it there all the same: the copybook DSLANG.CPY of Dialog System (1994) defines
//!   its vocabulary so, and calls it an early release feature, which the directive EARLY-RELEASE enables and no page
//!   describes. So it is the point UCA017 of behaviour no manual settles (docs/evidence/README.md, "INVOKED AS in a
//!   call prototype"): refused by default; `unguaranteed` takes the phrase as it is written,
//!   with a warning naming HRLHLHOOXT08; `measured` refuses, as no source may be measured for Micro Focus. The
//!   grammar parses it in any case, so that programs which use the statements it defines can be read.
//! - "The words <OBJECT>, <SELF> and <THIS> are equivalent. One of them must be present once and only once in each
//!   verb-signature." A verb-signature of a method interface definition, a method of an external class, with none of them, or with more than one, is an error. The
//!   signatures of a prototype accepted by UCA017 are not checked so: a program has no object, and those of
//!   DSLANG.CPY have none of the words.
//! - Anywhere else (an ordinary program or function, a prototype with IS PROTOTYPE, a method of a class which is not
//!   external) the header is not that of a method interface definition, and no format has the phrase: an error of the
//!   program (`check.objects.invoked-place`), so that `run` and Java refuse it before anything runs.
//!
//! A prototype is never run (`cobaltite_ir` leaves it out, and gives what was refused in it), so only `check` and the
//! refusal of `run` meet the point; they meet it here, where the program is analysed.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::unspecified::registry;

use crate::syntax::{first_below, is_unit, says, text_of};
use crate::{ids, Certainty, Model, Program};

/// Asks each program with INVOKED in its own PROCEDURE DIVISION header: a call prototype for UCA017, a method for its
/// verb-signatures.
pub(crate) fn check(model: &mut Model) {
    for p in &mut model.programs {
        let phrases = own(&p.node, "invokedAs");
        if phrases.is_empty() {
            continue;
        }
        let is_prototype = p.node.has_child("callPrototypeDefinition");
        for phrase in phrases {
            if is_prototype {
                prototype(p, &phrase);
            } else if is_in_external_class(&p.node) {
                signatures(p, &phrase);
            } else {
                elsewhere(p, &phrase);
            }
        }
    }
}

/// UCA017: INVOKED in the header of the call prototype `p`.
fn prototype(p: &mut Program, phrase: &Rc<Tree>) {
    let place = format!(
        "INVOKED in the PROCEDURE DIVISION header of the call prototype {}, which no page of Micro Focus defines: INVOKED is \
         in a method interface definition, nested within an external class, with one of <OBJECT>, <SELF> and <THIS> in each \
         verb-signature (HRLHLHOOXT08), and the header of a call prototype has no INVOKED (HRLHLHDPF602, HRLHLHPDF604IMG)",
        p.name
    );
    if let Err(refusal) = registry().decide("UCA017", &p.settings.rules.unspecified).noted() {
        p.refused.push((phrase.clone(), refusal.with(&place)));
    }
}

/// INVOKED in the header of `p`, which is neither a method of an external class nor a call prototype: an ordinary
/// program or function, a prototype with IS PROTOTYPE, a method of a class which is not external or of none. Its header
/// is not that of a method interface definition, which "must be nested within an external class" (HRLHLHOOXT08), and
/// no other format has the phrase (HRLHLHDPF602, HRLHLHPDF604IMG). An error of the program, as a rule of the manual is
/// broken, not a point: `check` gives it, and `run` and Java lower nothing of the program.
fn elsewhere(p: &mut Program, phrase: &Rc<Tree>) {
    let unit = what(&p.node, &p.name);
    let message = format!(
        "INVOKED in the PROCEDURE DIVISION header of {unit}: the INVOKED phrase is in the header of a method interface \
         definition, and \"a method interface definition must be nested within an external class\" (HRLHLHOOXT08)"
    );
    p.issue(Certainty::Sure, ids::OBJECTS_INVOKED_PLACE, phrase, message);
}

/// What the unit `node` named `name` is, for a message.
fn what(node: &Rc<Tree>, name: &str) -> String {
    if node.is_node_named("methodDefinition") {
        let class = std::iter::successors(node.parent(), |n| n.parent()).find(|n| n.is_node_named("classDefinition"));
        let Some(class) = class else { return format!("the method {name}, which is in no class") };
        // The word after CLASS-ID, as `CLASS-ID. C1.` names the class C1.
        let id = first_below(&class, "classIdParagraph").map(|id| text_of(&id)).unwrap_or_default();
        let words: Vec<&str> = id.split(|c: char| c.is_whitespace() || c == '.').filter(|w| !w.is_empty()).collect();
        let class = words.get(1).copied().unwrap_or_default();
        return format!("the method {name} of the class {class}, which is not external");
    }
    let kinds = [
        ("programPrototype", "the program prototype {} (IS PROTOTYPE)"),
        ("functionPrototype", "the function prototype {} (IS PROTOTYPE)"),
        ("functionDefinition", "the function {}"),
        ("programDefinition", "the program {}"),
    ];
    kinds.iter().find(|(kind, _)| node.has_child(kind)).map_or_else(|| name.to_string(), |(_, text)| text.replace("{}", name))
}

/// The verb-signatures of INVOKED in a method: each has one of <OBJECT>, <SELF> and <THIS>, once (HRLHLHOOXT08).
fn signatures(p: &mut Program, phrase: &Rc<Tree>) {
    for signature in phrase.children_named("pseudoLiteral") {
        let text = text_of(&signature);
        let count = objects(&text);
        if count != 1 {
            let how = if count == 0 { "has none".to_string() } else { format!("has {count}") };
            let message = format!(
                "the verb-signature {} {how} of <OBJECT>, <SELF> and <THIS>, which are equivalent: one of them must be present \
                 once and only once in each verb-signature (HRLHLHOOXT08)",
                text.trim()
            );
            p.issue(Certainty::Sure, ids::OBJECTS_INVOKED, &signature, message);
        }
    }
}

/// How often `<OBJECT>`, `<SELF>` or `<THIS>` is in the text of a verb-signature, in any case and with or without
/// spaces inside the brackets.
fn objects(text: &str) -> usize {
    let mut count = 0;
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('>') else { break };
        let word = after[..close].trim();
        if ["OBJECT", "SELF", "THIS"].iter().any(|w| word.eq_ignore_ascii_case(w)) {
            count += 1;
        }
        rest = &after[close + 1..];
    }
    count
}

/// Whether `unit` is a method of a class with IS EXTERNAL, which is a method interface definition: "A method interface
/// definition must be nested within an external class" (HRLHLHOOXT08). INVOKED anywhere else but in a call prototype is
/// in no format, an error (`elsewhere`).
fn is_in_external_class(unit: &Rc<Tree>) -> bool {
    if !unit.is_node_named("methodDefinition") {
        return false;
    }
    let class = std::iter::successors(unit.parent(), |n| n.parent()).find(|n| n.is_node_named("classDefinition"));
    class.and_then(|c| first_below(&c, "classIdParagraph")).is_some_and(|id| says(&id, "EXTERNAL"))
}

/// The nodes named `name` below `unit` which are its own, not of a unit in it.
fn own(unit: &Rc<Tree>, name: &str) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    for c in unit.children() {
        if c.is_node_named(name) {
            out.push(c.clone());
        } else if !is_unit(&c) {
            out.extend(own(&c, name));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::objects;

    /// HRLHLHOOXT08: the three words are equivalent; the brackets enclose a word, as `<DN3>` for data-name-3.
    #[test]
    fn objects_in_a_verb_signature_hrlhlhooxt08() {
        assert_eq!(objects("== ADDIT <SELF> <A1> =="), 1);
        assert_eq!(objects("== ADDIT < self > <A1> =="), 1);
        assert_eq!(objects("== ADD2 <A1> =="), 0);
        assert_eq!(objects("== TWICE <OBJECT> TO <THIS> =="), 2);
        assert_eq!(objects("== OPEN <A1 =="), 0);
    }
}
