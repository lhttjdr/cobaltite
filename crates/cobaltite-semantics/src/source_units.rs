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

/// What `check --json`, `lint --json` and the manifest of `analyze` tell of a copybook which cannot be read alone, with the message of
/// the parser. It is no fault: "The syntactic correctness of the library text cannot be independently determined" (HRLHLHCOMP02).
pub fn copybook_part(parser: &str) -> String {
    format!("this copybook cannot be read alone: it is only a part of an entry or a statement, or a program without PROGRAM-ID and without the header of a division, or it has a mistake. Check a program that copies it with --preprocess or --project. {parser}")
}

/// The IDs of what is told here of a unit, which `analyze` tells beside its graph too.
pub const TOLD: [&str; 3] = [ids::PROGRAM_LOST_TEXT, ids::PROGRAM_NOT_EXECUTED, ids::PROGRAM_DOES_NOTHING];

/// [MF] What is told of a program of sentences alone, which is not executed yet.
const SENTENCES_ALONE: &str = "not supported: a program of sentences alone, without the header of its Procedure Division";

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

/// ` (page)` behind a sentence, a page of Micro Focus: only for a source of that dialect, not where its rules are taken for another.
fn page(p: &Program, page: &str) -> String {
    match needs_no_procedure_division(p) && p.settings.rules.read_as.is_none() {
        true => format!(" ({page})"),
        false => String::new(),
    }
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

/// Why a unit is refused which is, or has, what belongs to the next one. [MF] The text before a source unit is a unit of its own, with
/// neither a name nor a Procedure Division, so it can only be meant for the next one, whose divisions are in another order
/// (HRLHLHPDF101); or a unit takes in the PROGRAM-ID of the next one.
fn lost_text(model: &Model, id: ProgramId) -> Option<String> {
    let p = &model.programs[id];
    let taken = taken_in(p);
    if let (Some(next), Some(own)) = (&taken, heading(p)) {
        let page = page(p, "HRLHLHPDF102");
        return Some(format!("{own} takes in {next}, as it has no END PROGRAM before that: a source unit before another one has its end marker{page}; write END PROGRAM {}. before {next}", p.name));
    }
    let is_taken_in = taken.is_some();
    let next = match taken {
        Some(next) => Some(next),
        None => heading(&model.programs[idle(model, id).filter(|_| needs_no_procedure_division(p) && !has_name(p))?.next?]),
    };
    let what = match is_taken_in {
        true => "takes it in, so that the program has no name",
        false => "is a program of its own without PROGRAM-ID and PROCEDURE DIVISION, which does nothing",
    };
    // The header of the Identification Division twice.
    let is_header_alone = !is_taken_in && ["metadata", "optionsParagraph", "replaceStatement", "environmentDivision", "dataDivision"].iter().all(|n| !has(p, n));
    let remedy = match &next {
        _ if is_header_alone => "; leave it out".to_string(),
        Some(next) => format!("; write it behind {next}, each part in the division it belongs to, which is there once"),
        None => String::new(),
    };
    let class_control = if has(p, "classControlParagraph") { format!(", and CLASS-CONTROL belongs to the Environment Division{}", page(p, "HRLHLHOOXT04")) } else { String::new() };
    let (before, order) = (next.unwrap_or_else(|| "the next source unit".into()), page(p, "HRLHLHPDF101"));
    Some(format!("the text before {before} {what}: the divisions of a source unit are in the order Identification, Environment, Data and Procedure Division{order}{class_control}{remedy}"))
}

fn has(p: &Program, node: &str) -> bool {
    part(&p.node, node).is_some()
}

/// The PROGRAM-ID, as `PROGRAM-ID M`, of a program which the unit before it takes in: without the header IDENTIFICATION DIVISION the
/// grammar skips it as something of the section before it. It is one only where a heading can stand: in the Environment or Data
/// Division behind a period, with a name. Elsewhere the word is a part of an entry of comments, a data-name or a special register.
/// Where a COPY or REPLACE is left over, the end of the unit before it can be in that text.
fn taken_in(p: &Program) -> Option<String> {
    let definition = p.node.child_named("programDefinition").filter(|_| !has_left_over(p))?;
    let mut words = Vec::new();
    of_environment_and_data(&definition, &mut words);
    // From EXEC to END-EXEC it is another language, also where the grammar skips the statement.
    let mut is_other = false;
    words.retain(|w| {
        is_other |= w.eq_ignore_ascii_case("EXEC") || w.eq_ignore_ascii_case("EXECUTE");
        let is_cobol = !is_other;
        is_other &= !w.eq_ignore_ascii_case("END-EXEC");
        is_cobol
    });
    let at = words.windows(2).position(|w| w[0] == "." && w[1].eq_ignore_ascii_case("PROGRAM-ID"))?;
    let name = words[at + 2..].iter().find(|w| *w != ".")?.trim_matches(['"', '\'']);
    Some(format!("PROGRAM-ID {}", name.to_uppercase()))
}

/// The words of the Environment and Data Divisions of a unit. `false` once its Procedure Division has begun: a PROGRAM-ID behind that
/// begins a contained program in the grammar, and is not looked for.
fn of_environment_and_data(node: &Rc<Tree>, out: &mut Vec<String>) -> bool {
    for c in node.children() {
        match c.token() {
            Some(t) if t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.text().trim().is_empty() => out.push(t.text().trim().to_string()),
            Some(_) => {}
            None if c.is_node_named("procedureDivision") => return false,
            // Its paragraphs have entries of comments, in which a heading can stand as well.
            None if c.is_node_named("identificationDivision") || crate::syntax::is_unit(&c) => {}
            // What they replace, which begins and ends anywhere.
            None if is_of_preprocessor(&c) => out.push(".".into()),
            None if !of_environment_and_data(&c, out) => return false,
            None => {}
        }
    }
    true
}

fn is_of_preprocessor(node: &Tree) -> bool {
    ["copyStatement", "replaceStatement"].iter().any(|n| node.is_node_named(n))
}

/// Whether a statement for the preprocessor is left over in a unit.
fn has_left_over(p: &Program) -> bool {
    p.gaps.iter().any(|g| is_of_preprocessor(g) || g.name().is_some_and(|n| n.starts_with("exec")))
}

/// Whether what the grammar skips in a program is its own PROGRAM-ID, which is told with its cause ([`taken_in`]) in a source of Micro
/// Focus.
pub(crate) fn is_own_heading(p: &Program, skipped: &str) -> bool {
    needs_no_procedure_division(p) && skipped.to_uppercase().starts_with("PROGRAM-ID") && taken_in(p).is_some()
}

/// Whether a unit without a name is the rest of the program before it, whose PROGRAM-ID was taken in: a division which that has itself
/// is another unit then. It is told with that program.
pub fn is_rest(model: &Model, id: ProgramId) -> bool {
    let is_unended = |p: &Program| p.node.child_named("programDefinition").is_some_and(|d| !has_end_marker(&d));
    id > 0 && model.programs[id].name.is_empty() && is_unended(&model.programs[id - 1]) && taken_in(&model.programs[id - 1]).is_some()
}

/// [MF] In a source which does not start the run, the text before the first source unit is a program which nobody means, and the run
/// goes on without it: it is told as a warning, and is no program for a CALL. What the lowering refuses for another reason, as such
/// text behind another program, which has not the name of the file, stays refused.
pub fn is_not_the_start(model: &mut Model) {
    // Without the name of the file it is refused by itself.
    // With the heading of the program in it, it is the program itself, and is refused as well.
    for p in model.programs.iter_mut().filter(|p| !p.name.is_empty() && taken_in(p).is_none()) {
        for i in p.issues.iter_mut().filter(|i| i.id == ids::PROGRAM_LOST_TEXT) {
            i.certainty = Certainty::Unsure;
            p.is_text = true;
        }
    }
}

/// What is told of a program which is valid but does nothing, where a source unit in it or behind it, or the lack of a name, says
/// that it may be meant otherwise. Nothing of one which has a name and its end.
fn does_nothing(model: &Model, id: ProgramId) -> Option<String> {
    let p = &model.programs[id];
    let idle = idle(model, id).filter(|_| needs_no_procedure_division(p))?;
    if !has_name(p) {
        return Some(format!("a program without PROGRAM-ID and PROCEDURE DIVISION, which does nothing{}", page(p, "HRLHLHPDF601")));
    }
    let next = heading(&model.programs[idle.next?]).unwrap_or_else(|| "the next source unit".into());
    Some(match idle.contains && idle.is_ended {
        true => format!("{} has no PROCEDURE DIVISION, so it does nothing, and {next} in it is not executed: a program contains others only in its Procedure Division{}", p.name, page(p, "HRLHLHPDF101")),
        false => format!("{} has neither a PROCEDURE DIVISION nor END PROGRAM before {next}, so it does nothing: a source unit before another one has its end marker{}", p.name, page(p, "HRLHLHPDF102")),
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
        let p = &model.programs[id];
        let is_by_file = p.settings.rules.programs_named_by_file == Some(true) && !p.settings.rules.stand_in();
        let by_file = if is_by_file { format!(", and only the first one of a file can have the name of the file{}", page(p, "HRLHLHPDFX01")) } else { String::new() };
        format!("not supported: what starts here is not a program, as it has no PROGRAM-ID{by_file}")
    })
}

fn has_sentences_alone(p: &Program) -> bool {
    p.node.child_named("programDefinition").is_some_and(|d| d.has_child("procedureWithoutHeader"))
}

/// [MF] Why a program of sentences alone is not executed: its sentences are in the tree of the program itself, where nothing looks
/// for them, so without this it would do nothing.
pub fn sentences_alone(p: &Program) -> Option<String> {
    (has_sentences_alone(p) && needs_no_procedure_division(p)).then(|| format!("{SENTENCES_ALONE}{}", page(p, "HRLHLHPDF601")))
}

pub(crate) fn check(model: &mut Model) {
    for id in 0..model.programs.len() {
        let p = &model.programs[id];
        if !p.node.has_child("programDefinition") || is_rest(model, id) {
            continue;
        }
        let is_taken_in = taken_in(p).is_some();
        // The skipped heading is told by itself for the other dialects, but not in each section.
        let is_skipped = p.issues.iter().any(|i| i.id == ids::SYNTAX_SKIPPED);
        let told = match () {
            _ if is_taken_in && !needs_no_procedure_division(p) => lost_text(model, id).filter(|_| !is_skipped).map(|text| (Certainty::Unsure, ids::PROGRAM_NOT_EXECUTED, text)),
            // What is missing is told of the others.
            _ if !is_taken_in && !is_whole(p) => None,
            _ => {
                if let Some(text) = lost_text(model, id) {
                    Some((Certainty::Sure, ids::PROGRAM_LOST_TEXT, text))
                } else if is_no_program(model, id) {
                    Some((Certainty::Unsure, ids::PROGRAM_NOT_EXECUTED, why_no_program(model, id)))
                } else if let Some(text) = sentences_alone(p) {
                    Some((Certainty::Unsure, ids::PROGRAM_NOT_EXECUTED, text))
                } else {
                    does_nothing(model, id).map(|text| (Certainty::Unsure, ids::PROGRAM_DOES_NOTHING, text))
                }
            }
        };
        if let Some((certainty, id_of, text)) = told {
            let node = first_word(p);
            model.programs[id].issue(certainty, id_of, &node, text);
        }
    }
}

/// [MF] Why nothing else is told of a unit: it is, or has, the text before a source unit, from which all else can come.
pub fn cause(p: &Program) -> Option<(&Rc<Tree>, &str)> {
    p.issues.iter().find(|i| i.id == ids::PROGRAM_LOST_TEXT && i.certainty == Certainty::Sure).map(|i| (&i.node, i.text.as_str()))
}
