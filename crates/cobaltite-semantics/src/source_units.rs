//! Source units which do nothing though text for another one stands there, and sources without any: what counts as a program.
//!
//! [MF] The Identification Division, PROGRAM-ID and each other division can be left out (HRLHLHPDF101, HRLHLHPDFX01,
//! HRLHLHPDF601), so any division which stands before the header of a program is a whole program of its own: the first of the
//! source, which starts, and does nothing. The rule here is about such units, not about the words they begin with.
//! design/program-structure.md, "Units which do nothing".

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_grammars::headers::{self, Header, Kind};
use cobaltite_parser::SourceFormat;

use crate::build::part;
use crate::syntax::is_unit;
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
pub const TOLD: [&str; 5] = [ids::PROGRAM_LOST_TEXT, ids::PROGRAM_NOT_EXECUTED, ids::PROGRAM_DOES_NOTHING, ids::PROGRAM_LOST_HEADER, ids::SYNTAX_TEXT_BEHIND_COMMENT];

/// [MF] What is told of a program of sentences alone, which is not executed yet.
const SENTENCES_ALONE: &str = "not supported: a program of sentences alone, without the header of its Procedure Division";

/// Whether a copybook which was not read, or another statement for the preprocessor, stands in it: what it lacks can be there.
fn is_whole(p: &Program) -> bool {
    p.gaps.is_empty()
}

/// The first word of a unit, where it is told: the unit itself begins with the space before it.
pub fn first_word(p: &Program) -> Rc<Tree> {
    first_word_of(&p.node).unwrap_or_else(|| p.node.clone())
}

fn is_word(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.text().trim().is_empty()
}

fn first_word_of(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    node.children().iter().find_map(|c| match c.token() {
        Some(t) => is_word(t).then(|| c.clone()),
        None => first_word_of(c),
    })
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

/// A comment of the Identification Division: the entry of a paragraph, or the text behind the program name.
struct Comment {
    node: Rc<Tree>,
    /// `AUTHOR`; `None` behind the program name.
    paragraph: Option<String>,
}

impl Comment {
    /// The words, without what the compiler has for comments in it.
    fn words(&self) -> Vec<Rc<Tree>> {
        fn walk(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
            for c in node.children() {
                match c.token() {
                    Some(t) if is_word(t) && !t.has_tag(Tag::COMMENT) => out.push(c.clone()),
                    Some(_) => {}
                    None => walk(&c, out),
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.node, &mut out);
        out
    }

    fn is_behind_name(&self) -> bool {
        self.paragraph.is_none()
    }

    /// `the comment behind AUTHOR`, with why it is one and the page.
    fn told(&self, p: &Program) -> (String, String) {
        let by_directive = self.is_behind_name() && p.settings.program_id_comment;
        let of = match by_directive {
            true => "HRCDRHCDIR94",
            false if self.is_behind_name() => "HRLHLHPDFX02",
            false => "HRLHLHPDFX01",
        };
        (if by_directive { ", which PROGID-COMMENT asks for".to_string() } else { String::new() }, page(p, of))
    }
}

/// The comments of a unit in their order, not those of the units in it.
fn comments(node: &Rc<Tree>, out: &mut Vec<Comment>) {
    let mut paragraph = None;
    for c in node.children().iter().filter(|c| !is_unit(c)) {
        match c.token() {
            Some(t) if is_word(t) && t.text() != "." => paragraph = Some(t.text().to_uppercase()),
            Some(_) => {}
            None if c.is_node_named("commentEntry") => out.push(Comment { node: c.clone(), paragraph: paragraph.clone() }),
            None if c.is_node_named("commentEntryAfterProgramName") => out.push(Comment { node: c.clone(), paragraph: None }),
            // They stand in the Identification Division alone.
            None if ["environmentDivision", "dataDivision", "procedureDivision"].iter().any(|n| c.is_node_named(n)) => {}
            None => comments(c, out),
        }
    }
}

fn format_of(word: &Tree) -> SourceFormat {
    word.start_token().map_or(SourceFormat::FIXED, |t| SourceFormat::for_token(&t))
}

/// A header which stands in a comment.
struct Lost {
    header: Header,
    comment: Comment,
    /// Its first word.
    at: Rc<Tree>,
}

/// Whether the program has the header of a division: then what a comment has of that division is no header, as each is there once.
fn has_division_header(p: &Program, division: &str) -> bool {
    let of_division = headers::HEADERS.iter().find(|h| h.kind == Kind::Division && h.name == division);
    let header = of_division.and_then(|h| part(&p.node, h.node)).and_then(|n| n.child_named("header"));
    header.and_then(|h| first_word_of(&h)).and_then(|w| w.token().map(|t| t.text().eq_ignore_ascii_case(division))).unwrap_or(false)
}

/// The header in a comment which the program lacks elsewhere: that of the Procedure Division, and else the first one. Not of a
/// paragraph, which can always be left out, nor another one than that of the statements where PROGID-COMMENT asks for the comment.
fn lost(p: &Program) -> Option<Lost> {
    if !is_whole(p) {
        return None;
    }
    let mut found: Option<Lost> = None;
    let mut all = Vec::new();
    comments(&p.node, &mut all);
    for comment in all {
        let nodes = comment.words();
        let words: Vec<String> = nodes.iter().map(|w| w.token().map(|t| t.text().to_uppercase()).unwrap_or_default()).collect();
        for (k, at) in nodes.iter().enumerate() {
            let next: Vec<&str> = words[k..].iter().take(headers::WORDS).map(String::as_str).collect();
            let Some(header) = headers::header_at(&next, false).filter(|h| h.kind != Kind::Paragraph && !has(p, h.node) && !has_division_header(p, h.division)) else { continue };
            let lost = || Lost { header, comment: Comment { node: comment.node.clone(), paragraph: comment.paragraph.clone() }, at: at.clone() };
            if is_of_statements(&header) {
                return Some(lost());
            }
            if !(comment.is_behind_name() && p.settings.program_id_comment) {
                found.get_or_insert_with(lost);
            }
        }
    }
    found
}

fn is_of_statements(header: &Header) -> bool {
    header.node == "procedureDivision"
}

/// `A has no PROCEDURE DIVISION`, and for Micro Focus, where such a program is valid, what comes of it.
fn without_statements(p: &Program) -> String {
    format!("{} has no PROCEDURE DIVISION{}", p.name, if needs_no_procedure_division(p) { ", so it does nothing" } else { "" })
}

/// The header which a comment of the Identification Division has swallowed, and where it is (design/program-structure.md, "What is told").
fn lost_header(p: &Program) -> Option<(Rc<Tree>, String)> {
    let lost = lost(p)?;
    let behind = lost.comment.paragraph.as_deref().unwrap_or("the program name");
    let (why, page) = lost.comment.told(p);
    let remedy = match format_of(&lost.at).area_a() {
        Some(a) => format!("begin it in area A, columns {} to {}, on a line of its own", a.start(), a.end()),
        None => "begin it on a line of its own".to_string(),
    };
    let text = match is_of_statements(&lost.header) {
        true => format!("{}: this one is in the comment behind {behind}{why}{page}; {remedy}", without_statements(p)),
        false => format!("{} is in the comment behind {behind} here, so it is no header, and {} has no other{page}; {remedy}", lost.header.title(), p.name),
    };
    Some((lost.at, text))
}

/// The comment behind the name of a program which has no Procedure Division, and where it is: its statements can stand there.
fn comment_alone(p: &Program) -> Option<(Rc<Tree>, String)> {
    if !is_whole(p) || has(p, "procedureDivision") {
        return None;
    }
    let mut all = Vec::new();
    comments(&p.node, &mut all);
    let comment = all.into_iter().find(Comment::is_behind_name)?;
    let at = comment.words().into_iter().next()?;
    let (why, page) = comment.told(p);
    let place = if format_of(&at).area_a().is_some() { "in area A" } else { "on a line of its own" };
    let text = format!("{}: this text behind the program name is a comment{why}{page}; write PROCEDURE DIVISION. {place} before its statements", without_statements(p));
    Some((at, text))
}

/// Why a program whose dialect wants a Procedure Division has none, and where that is told: in a comment, or that a comment stands in its
/// place; `None` where nothing of the kind is there. What stands behind a comment-entry is told alone ([`texts_behind_comments`]).
pub fn why_no_statements(p: &Program) -> Option<(Rc<Tree>, String)> {
    lost(p).filter(|l| is_of_statements(&l.header)).and_then(|_| lost_header(p)).or_else(|| comment_alone(p))
}

/// The dialect in which the source is written, and the version.
fn source_dialect(p: &Program) -> (&str, Option<&str>) {
    let rules = &p.settings.rules;
    let name = rules.stands_in_for.as_deref().or(rules.read_as.as_deref()).or(rules.syntax.as_deref()).unwrap_or_default();
    name.split_once(':').map_or((name, None), |(name, version)| (name, Some(version)))
}

/// Why text behind the comment-entry of `paragraph` is no part of it. `lost`: the header which that comment has, if the program lacks it.
fn text_behind_comment(p: &Program, paragraph: &str, format: SourceFormat, lost: Option<&Header>) -> String {
    let (dialect, version) = source_dialect(p);
    let page = match (dialect.to_uppercase().as_str(), format.area_a()) {
        ("MF", _) => "HRLHLHPDFX01",
        // What the others say is about area A.
        (_, None) => "",
        ("IBM", _) => "Enterprise COBOL 6.4 Language Reference, p. 117",
        ("ILE", _) => "ILE COBOL Language Reference 7.5, PDF p. 98",
        ("ISO", _) if version == Some("1985") => "X3.23-1985, IV-43",
        ("RM", _) => "RM/COBOL Language Reference 12, PDF p. 69",
        ("ACU", _) => "ACUCOBOL-GT Reference Manual 8.1.3, PDF p. 23",
        ("TANDEM", _) => "COBOL Manual for TNS/E and TNS/X, PDF p. 97",
        _ => "",
    };
    let page = if page.is_empty() { String::new() } else { format!(" ({page})") };
    let (why, remedy) = match format.area_a() {
        Some(a) => (
            format!("this line begins in area A, so it ends the comment-entry of {paragraph}, and it is no header"),
            format!("begin it in column {}, or make it a comment line with * in column {}", a.end() + 1, a.start() - 1),
        ),
        None => (format!("in free format the comment-entry of {paragraph} ends with its line, and this line is no header"), "write *> before it".to_string()),
    };
    let remedy = match lost {
        Some(header) => format!("{} stands in that comment: begin it {}on a line of its own", header.title(), if format.area_a().is_some() { "in area A " } else { "" }),
        None => remedy,
    };
    format!("{why}{page}; {remedy}")
}

/// The text behind the comment-entries of a unit which is neither comment nor a header, each at its first word.
fn texts_behind_comments(p: &Program) -> Vec<(Rc<Tree>, String)> {
    fn collect(node: &Rc<Tree>, out: &mut Vec<(Rc<Tree>, Rc<Tree>)>) {
        for c in node.children().iter().filter(|c| c.is_node() && !is_unit(c)) {
            if c.is_node_named("textBehindComment") {
                out.push((node.clone(), c.clone()));
            } else if !["environmentDivision", "dataDivision", "procedureDivision"].iter().any(|n| c.is_node_named(n)) {
                collect(c, out);
            }
        }
    }
    let mut all = Vec::new();
    collect(&p.node, &mut all);
    let lost = if all.is_empty() { None } else { lost(p) };
    all.into_iter()
        .filter_map(|(paragraphs, text)| {
            let at = first_word_of(&text)?;
            // The last paragraph before it, and its entry if it has one.
            let children = paragraphs.children();
            let before = &children[..children.iter().position(|c| Rc::ptr_eq(c, &text))?];
            let paragraph = before.iter().rev().find(|c| c.token().is_some_and(|t| is_word(t) && t.text() != "."))?;
            let entry = before.iter().rev().find(|c| c.is_node_named("commentEntry"));
            let is_in_entry = |l: &&Lost| entry.is_some_and(|e| Rc::ptr_eq(e, &l.comment.node));
            let format = if format_of(paragraph) == SourceFormat::FREE { SourceFormat::FREE } else { format_of(&at) };
            let name = paragraph.token().map(|t| t.text().to_uppercase()).unwrap_or_default();
            Some((at, text_behind_comment(p, &name, format, lost.as_ref().filter(is_in_entry).map(|l| &l.header))))
        })
        .collect()
}

pub(crate) fn check(model: &mut Model) {
    for id in 0..model.programs.len() {
        let texts = texts_behind_comments(&model.programs[id]);
        if !texts.is_empty() {
            // What else is told of the unit can come of it.
            for (node, text) in texts {
                model.programs[id].issue(Certainty::Sure, ids::SYNTAX_TEXT_BEHIND_COMMENT, &node, text);
            }
            continue;
        }
        let p = &model.programs[id];
        if !p.node.has_child("programDefinition") || is_rest(model, id) {
            continue;
        }
        let is_taken_in = taken_in(p).is_some();
        // The skipped heading is told by itself for the other dialects, but not in each section.
        let is_skipped = p.issues.iter().any(|i| i.id == ids::SYNTAX_SKIPPED);
        let told = match () {
            _ if is_taken_in && !needs_no_procedure_division(p) => lost_text(model, id).filter(|_| !is_skipped).map(|text| (Certainty::Unsure, ids::PROGRAM_NOT_EXECUTED, text, None)),
            // What is missing is told of the others.
            _ if !is_taken_in && !is_whole(p) => None,
            _ => {
                if let Some(text) = lost_text(model, id) {
                    Some((Certainty::Sure, ids::PROGRAM_LOST_TEXT, text, None))
                } else if is_no_program(model, id) {
                    Some((Certainty::Unsure, ids::PROGRAM_NOT_EXECUTED, why_no_program(model, id), None))
                } else if let Some(text) = sentences_alone(p) {
                    Some((Certainty::Unsure, ids::PROGRAM_NOT_EXECUTED, text, None))
                } else {
                    let of_comment = |(node, text)| (Certainty::Unsure, ids::PROGRAM_LOST_HEADER, text, Some(node));
                    let nothing = || does_nothing(model, id).map(|text| (Certainty::Unsure, ids::PROGRAM_DOES_NOTHING, text, None));
                    lost_header(p).map(of_comment).or_else(nothing).or_else(|| comment_alone(p).map(of_comment))
                }
            }
        };
        if let Some((certainty, id_of, text, at)) = told {
            let node = at.unwrap_or_else(|| first_word(p));
            model.programs[id].issue(certainty, id_of, &node, text);
        }
    }
}

/// [MF] Why nothing else is told of a unit: it is, or has, the text before a source unit, from which all else can come.
pub fn cause(p: &Program) -> Option<(&Rc<Tree>, &str)> {
    p.issues.iter().find(|i| i.id == ids::PROGRAM_LOST_TEXT && i.certainty == Certainty::Sure).map(|i| (&i.node, i.text.as_str()))
}
