//! Source units which do nothing though text for another one stands there, and sources without any: what counts as a program.
//!
//! [MF] The Identification Division, PROGRAM-ID and each other division can be left out (HRLHLHPDF101, HRLHLHPDFX01,
//! HRLHLHPDF601), so any division which stands before the header of a program is a whole program of its own: the first of the
//! source, which starts, and does nothing. The rule here is about such units, not about the words they begin with.
//! design/program-structure.md, "Units which do nothing".

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;

use crate::build::part;
use crate::{ids, Certainty, Model, Program, ProgramId};

/// Why a source in which no program is found, nor another source unit, is not executed.
pub const NO_PROGRAM: &str = "there is no program";

/// What `check`, `lint`, `analyze` and the editor tell of it, which can be a copybook with the extension of a program.
pub const NO_PROGRAM_CHECKED: &str = "there is no program; if this is a copybook, give its folder with -I, or in paths of [copybooks] in cobaltite.toml";

/// The IDs of what is told here of a unit, which `analyze` tells beside its graph too.
pub const TOLD: [&str; 3] = [ids::PROGRAM_LOST_TEXT, ids::PROGRAM_NOT_EXECUTED, ids::PROGRAM_DOES_NOTHING];

/// [MF] What is told of a program of sentences alone, which is not executed yet.
const SENTENCES_ALONE: &str = "not supported: a program of sentences alone, without the header of its Procedure Division (HRLHLHPDF601)";

/// Whether a copybook which was not read, or another statement for the preprocessor, stands in it: what it lacks can be there.
fn is_whole(p: &Program) -> bool {
    p.gaps.is_empty()
}

/// The first word of a unit, where it is told: the unit itself begins with the space before it.
pub fn first_word(p: &Program) -> Rc<Tree> {
    fn find(node: &Rc<Tree>) -> Option<Rc<Tree>> {
        let is_word = |t: &TokenRef| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.text().trim().is_empty();
        node.children().iter().find_map(|c| match c.token() {
            Some(t) => is_word(t).then(|| c.clone()),
            None => find(c),
        })
    }
    find(&p.node).unwrap_or_else(|| p.node.clone())
}

fn has_name(p: &Program) -> bool {
    part(&p.node, "programIdParagraph").is_some()
}

/// Whether its own END PROGRAM is there: the words of the marker are its own tokens, not those of the programs in it.
fn has_end_marker(definition: &Tree) -> bool {
    definition.child_tokens().iter().any(|t| t.text().trim().eq_ignore_ascii_case("END"))
}

/// The word and the name in the heading of a source unit, as `PROGRAM-ID M`; `None` for one without.
fn heading(p: &Program) -> Option<String> {
    let headings = [("programIdParagraph", "PROGRAM-ID"), ("programPrototypeIdParagraph", "PROGRAM-ID"), ("callPrototypeIdParagraph", "PROGRAM-ID"), ("functionIdParagraph", "FUNCTION-ID"), ("functionPrototypeIdParagraph", "FUNCTION-ID"), ("classIdParagraph", "CLASS-ID"), ("interfaceIdParagraph", "INTERFACE-ID")];
    let word = headings.iter().find(|(node, _)| part(&p.node, node).is_some())?.1;
    Some(format!("{word} {}", p.name))
}

/// [MF] Whether a program is one, and is executed, without a Procedure Division: "The Procedure Division is optional"
/// (HRLHLHPDF601). Not where these rules only stand in for those of another dialect.
pub(crate) fn needs_no_procedure_division(p: &Program) -> bool {
    p.settings.rules.optional_procedure_division == Some(true) && !p.settings.rules.stand_in()
}

/// A program without a Procedure Division, and what else is there.
struct Idle {
    /// The source unit which it contains or, if it has no end marker, which comes next.
    next: Option<ProgramId>,
    contains: bool,
    is_ended: bool,
}

fn idle(model: &Model, id: ProgramId) -> Option<Idle> {
    let p = &model.programs[id];
    if !is_whole(p) {
        return None;
    }
    let definition = p.node.child_named("programDefinition")?;
    if part(&p.node, "procedureDivision").is_some() {
        return None;
    }
    let is_ended = has_end_marker(&definition);
    let contained = model.programs.iter().position(|q| q.parent == Some(id));
    // One which contains nothing: a program in another one which has no end marker goes on to the next one there.
    let behind = || Some(id + 1).filter(|&next| next < model.programs.len());
    Some(Idle { next: contained.or_else(|| behind().filter(|_| !is_ended)), contains: contained.is_some(), is_ended })
}

/// [MF] Why the text before a source unit is refused: it has neither a name nor a Procedure Division, so it can only be meant
/// for that unit, whose divisions are in another order (HRLHLHPDF101).
fn lost_text(model: &Model, id: ProgramId) -> Option<String> {
    let p = &model.programs[id];
    let next = &model.programs[idle(model, id).filter(|_| needs_no_procedure_division(p) && !has_name(p))?.next?];
    let before = heading(next).unwrap_or_else(|| "the next source unit".into());
    let class_control = if has(p, "classControlParagraph") { ", and CLASS-CONTROL belongs to the Environment Division (HRLHLHOOXT04)" } else { "" };
    let remedy = remedy(p, next).map(|r| format!("; {r}")).unwrap_or_default();
    Some(format!("the text before {before} is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division (HRLHLHPDF101){class_control}{remedy}"))
}

fn has(p: &Program, node: &str) -> bool {
    part(&p.node, node).is_some()
}

/// Where the text `lost` goes in the source unit `next`, which has each division, and each header in it, once (HRLHLHPDF101).
/// `None` if that has no name to tell it by.
fn remedy(lost: &Program, next: &Program) -> Option<String> {
    let name = heading(next)?;
    let [environment, data] = ["environmentDivision", "dataDivision"].map(|division| (has(lost, division), has(next, division)));
    let paragraphs = ["metadata", "optionsParagraph", "replaceStatement"].iter().any(|n| has(lost, n));
    let behind = |division: &str| format!("put it behind the {division} of {name}");
    let places = match (environment, data) {
        // The header of the Identification Division twice.
        ((false, _), (false, _)) if !paragraphs => return Some("leave it out".into()),
        ((false, _), (false, _)) => behind("Identification Division"),
        ((true, false), (false, _) | (true, false)) => behind("Identification Division"),
        ((false, has_environment), (true, false)) => behind(if has_environment { "Environment Division" } else { "Identification Division" }),
        ((environment, has_environment), (data, has_data)) => {
            let environment = environment.then(|| match has_environment {
                true => format!("put its paragraphs into the Environment Division of {name}"),
                false => format!("put its Environment Division behind the Identification Division of {name}"),
            });
            let data = data.then(|| match has_data {
                true => format!("put its entries into the Data Division of {name}"),
                false => format!("put its Data Division behind the Environment Division of {name}"),
            });
            let once = if has_environment || has_data { ", which has each header and paragraph once" } else { "" };
            format!("{}{once}", environment.into_iter().chain(data).collect::<Vec<_>>().join(", and "))
        }
    };
    // Its own header of the Identification Division stays before the name, or is there twice.
    let has_header = part(&lost.node, "identificationDivision").is_some_and(|d| d.has_child("header"));
    Some(format!("{places}{}", if has_header { ", without its header IDENTIFICATION DIVISION" } else { "" }))
}

/// [MF] Takes the text before a source unit, which is refused in the source that starts, out of the tree of another source of the
/// run, with the programs which it contains: no CALL finds any of them. Gives each text with its first word. The tree has to be
/// analysed again if there is one.
pub fn take_lost_text(model: &Model) -> Vec<(Rc<Tree>, String)> {
    let mut taken = Vec::new();
    for p in &model.programs {
        let Some(i) = p.issues.iter().find(|i| i.id == ids::PROGRAM_LOST_TEXT) else { continue };
        taken.push((i.node.clone(), i.text.clone()));
        if let Some(parent) = p.node.parent() {
            if let Some(at) = parent.children().iter().position(|c| Rc::ptr_eq(c, &p.node)) {
                parent.remove_child(at);
            }
        }
    }
    taken
}

/// What is told of a program which is valid but does nothing, where a source unit in it or behind it, or the lack of a name, says
/// that it may be meant otherwise. Nothing of one which has a name and its end.
fn does_nothing(model: &Model, id: ProgramId) -> Option<String> {
    let p = &model.programs[id];
    let idle = idle(model, id).filter(|_| needs_no_procedure_division(p))?;
    if !has_name(p) {
        return Some("a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing (HRLHLHPDF601)".into());
    }
    let next = heading(&model.programs[idle.next?]).unwrap_or_else(|| "the next source unit".into());
    Some(match idle.contains && idle.is_ended {
        true => format!("{} has no PROCEDURE DIVISION, so it does nothing, and {next} in it is not executed: a program contains others only in its Procedure Division (HRLHLHPDF101)", p.name),
        false => format!("{} has neither a PROCEDURE DIVISION nor END PROGRAM before {next}, so it does nothing: a source unit before another one has its end marker (HRLHLHPDF102)", p.name),
    })
}

/// Whether a unit without PROGRAM-ID is none which is executed: it does not have the name of the file. Where the rules of another
/// dialect only stand in, that name is not told of it: then text before another unit, and sentences alone.
fn is_no_program(model: &Model, id: ProgramId) -> bool {
    let p = &model.programs[id];
    let is_text = || idle(model, id).is_some_and(|i| i.next.is_some()) || has_sentences_alone(p);
    !has_name(p) && (p.name.is_empty() || p.settings.rules.stand_in() && is_text())
}

/// Why a unit without PROGRAM-ID is no program, where it does not have the name of the file.
pub fn why_no_program(model: &Model, id: ProgramId) -> String {
    lost_text(model, id).unwrap_or_else(|| {
        let rules = &model.programs[id].settings.rules;
        let by_file = match rules.programs_named_by_file == Some(true) && !rules.stand_in() {
            true => ", and only the first one of a file can have the name of the file (HRLHLHPDFX01)",
            false => "",
        };
        format!("not supported: what starts here is not a program, as it has no PROGRAM-ID{by_file}")
    })
}

fn has_sentences_alone(p: &Program) -> bool {
    p.node.child_named("programDefinition").is_some_and(|d| d.has_child("procedureWithoutHeader"))
}

/// [MF] Why a program of sentences alone is not executed: its sentences are in the tree of the program itself, where nothing looks
/// for them, so without this it would do nothing.
pub fn sentences_alone(p: &Program) -> Option<&'static str> {
    (has_sentences_alone(p) && needs_no_procedure_division(p)).then_some(SENTENCES_ALONE)
}

pub(crate) fn check(model: &mut Model) {
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        // What is missing is told of the others.
        if !p.node.has_child("programDefinition") || !is_whole(p) {
            continue;
        }
        let told = if let Some(text) = lost_text(model, id) {
            Some((Certainty::Sure, ids::PROGRAM_LOST_TEXT, text))
        } else if is_no_program(model, id) {
            Some((Certainty::Unsure, ids::PROGRAM_NOT_EXECUTED, why_no_program(model, id)))
        } else if let Some(text) = sentences_alone(p) {
            Some((Certainty::Unsure, ids::PROGRAM_NOT_EXECUTED, text.to_string()))
        } else {
            does_nothing(model, id).map(|text| (Certainty::Unsure, ids::PROGRAM_DOES_NOTHING, text))
        };
        if let Some((certainty, id_of, text)) = told {
            let node = first_word(p);
            model.programs[id].issue(certainty, id_of, &node, text);
        }
    }
}
