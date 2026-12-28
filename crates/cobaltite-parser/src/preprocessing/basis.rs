//! [MF] The BASIS mechanism of Micro Focus, "an entire COBOL source file to be non-interactively edited,
//! temporarily, and the result of this edit to be submitted to your COBOL system" (HRLHLHCOMP0C of Enterprise
//! Developer 2.1 to 11.0; VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0). The file compiled is the edit control
//! file: its first line is the BASIS statement, which names the subject program (HRLHLHCOMP0D;
//! vTyNVv4vLDFqVfCDM8LkGA); its INSERT and DELETE statements edit that by the sequence numbers in columns 1 to 6
//! of its lines (HRLHLHCOMP0E, 0F; XgQvFVBOD_q4sctJW7NFmA, Eyib1hIrzBjB2zK04Q40MQ; HRLHLHCPRO01U979). The
//! result goes on as any source, through COPY, REPLACE and the directives; each line keeps the file and the
//! line it came from. Docs: docs/using/input/README.md#the-basis-mechanism (T0484).
//!
//! What no page settles is a point of the registry of behaviour no manual settles (unspecified/source.toml,
//! USR003 to USR010; UDI069 before 5.0), at the levels which the policy gave the dialect
//! ([`Dialect::with_unspecified`]). A refusal or an error leaves nothing to compile: the stage then gives no
//! line, and the parse fails with the message.

use std::any::Any;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_cobol::{CobolProject, SourceFormat};
use cobaltite_core::sources::{line_endings, LineSplitter, Source, Unseen};
use cobaltite_core::{Data, Tag, Token, TokenRef};
use cobaltite_grammars::dialects::Dialect;
use cobaltite_rules::unspecified::{registry, Decision, Policy};

use crate::bad_bytes::{MemberBytes, SharedCodes};
use crate::tokens::columns_for;

use super::{Problem, ProblemPlace};

/// The pages of the mechanism, as the messages cite them.
const MECHANISM: &str = "HRLHLHCOMP0C; VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0";
const BASIS_PAGES: &str = "HRLHLHCOMP0D; vTyNVv4vLDFqVfCDM8LkGA of Visual COBOL 12.0";
const DELETE_PAGES: &str = "HRLHLHCOMP0E; XgQvFVBOD_q4sctJW7NFmA of Visual COBOL 12.0";
const INSERT_PAGES: &str = "HRLHLHCOMP0F; Eyib1hIrzBjB2zK04Q40MQ of Visual COBOL 12.0";
const COBCH0019: &str = "COBCH0019 BASIS line number sequencing error (puk1742953141611 of the Visual COBOL 12.0 messages; HRERRHSERR0Y of 11.0)";

/// The level of Micro Focus from which the pages require PREPROCESS(BASIS): 5.0 (MFLEVEL 20).
const FIRST_LEVEL_WITH_DIRECTIVE: u32 = 20;

/// The source which the stack of input reads in place of the splitter of the edit control file: the lines of the
/// edited program, or none.
struct BasisEdit {
    /// The splitter of the edit control file, read to its end: the file compiled, by which COPY finds its copybooks
    /// as for any program ([`Source::inner`]).
    control: LineSplitter,
    out: VecDeque<Data>,
    unseen: Unseen,
}

impl Source for BasisEdit {
    fn next(&mut self) -> Option<Data> {
        self.unseen.pop().or_else(|| self.out.pop_front())
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(&mut self.control)
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// What the edit found, which the parse tells: it is made before the first line is read, and the stack of input
/// drops [`BasisEdit`] once it is read, so this stage, above the stack, keeps it.
#[derive(Default)]
pub struct Findings {
    errors: Vec<(Option<TokenRef>, String)>,
    notices: Vec<Problem>,
    bad_bytes: MemberBytes,
}

/// The stage above the stack of input of a file which the BASIS mechanism edited: it passes the data on, and keeps
/// what the edit found ([`Findings`]).
pub struct BasisFindings {
    source: Box<dyn Source>,
    findings: Findings,
}

impl BasisFindings {
    pub(crate) fn new(source: Box<dyn Source>, findings: Findings) -> BasisFindings {
        BasisFindings { source, findings }
    }

    /// The errors and refusals: with any, nothing is compiled.
    pub fn errors(&self) -> &[(Option<TokenRef>, String)] {
        &self.findings.errors
    }

    /// The warnings of the points accepted, with their notices and places.
    pub fn notices(&self) -> &[Problem] {
        &self.findings.notices
    }

    /// The bytes of the subject program which are no character of the encoding ([`crate::bad_bytes`]).
    pub fn bad_bytes(&self) -> &[(Option<TokenRef>, String)] {
        &self.findings.bad_bytes.found
    }
}

impl Source for BasisFindings {
    fn next(&mut self) -> Option<Data> {
        self.source.next()
    }

    fn unshift(&mut self, data: Data) {
        self.source.unshift(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// The source of the lines of `splitter`, the file parsed: as it is, or, for Micro Focus with PREPROCESS(BASIS)
/// from outside the source (`WordDirectives::basis` of the directives from outside, as the dialect has them before
/// the source is read) and preprocessing, the edit, with what it found, for [`BasisFindings`]. A `$SET` cannot turn
/// the mechanism on, as the BASIS statement is the first line (HRLHLHCOMP0D); the options refuse PREPROCESS(BASIS)
/// there.
pub(crate) fn lines_of(
    splitter: LineSplitter,
    project: &Rc<dyn CobolProject>,
    dialect: Option<Dialect>,
    format: SourceFormat,
    preprocessing: bool,
    codes: &SharedCodes,
) -> (Box<dyn Source>, Option<Findings>) {
    let Some(dialect) = dialect.filter(|d| preprocessing && d.name == "MF" && d.word_directives.basis) else {
        return (Box::new(splitter), None);
    };
    let mut findings = Findings::default();
    findings.bad_bytes.codes = codes.clone();
    let mut edit = BasisEdit { control: splitter, out: VecDeque::new(), unseen: Unseen::default() };
    let control = lines(&mut edit.control);
    if let Ok(lines) = findings.edited(control, project, dialect, format) {
        edit.out = output(lines);
    }
    (Box::new(edit), Some(findings))
}

/// A line as the splitter gives it: its text, if it has any, and its line ending, if it has one.
struct Line {
    text: Option<TokenRef>,
    end: Option<TokenRef>,
}

impl Line {
    fn text(&self) -> &str {
        self.text.as_ref().map_or("", |t| t.text())
    }

    /// The token which messages point at.
    fn token(&self) -> Option<TokenRef> {
        self.text.clone().or_else(|| self.end.clone())
    }
}

/// All lines of a splitter.
fn lines(splitter: &mut LineSplitter) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut current: Option<Line> = None;
    while let Some(d) = splitter.next() {
        let Data::Token(t) = d else { continue };
        if t.has_tag(Tag::END_OF_LINE) {
            let mut line = current.take().unwrap_or(Line { text: None, end: None });
            line.end = Some(t);
            lines.push(line);
        } else {
            if let Some(line) = current.take() {
                lines.push(line);
            }
            current = Some(Line { text: Some(t), end: None });
        }
    }
    lines.extend(current);
    lines
}

/// The lines in order as data, each with a line ending: one which the file did not end with gets one where it ends,
/// unless it is the last of all.
fn output(lines: Vec<Line>) -> VecDeque<Data> {
    let mut out = VecDeque::new();
    let count = lines.len();
    for (i, line) in lines.into_iter().enumerate() {
        let end = match (&line.end, &line.text) {
            (Some(end), _) => Some(end.clone()),
            (None, Some(text)) if i + 1 < count => Some(Token::new("\n", text.end().clone(), text.end().clone(), &[Tag::END_OF_LINE])),
            (None, _) => None,
        };
        out.extend(line.text.map(Data::Token));
        out.extend(end.map(Data::Token));
    }
    out
}

/// A statement of the mechanism, as a line of the edit control file has it.
struct Statement<'a> {
    /// BASIS, INSERT or DELETE.
    keyword: &'static str,
    /// In upper case, as the pages want it (HRLHLHCOMP0C).
    upper: bool,
    /// The column of the keyword.
    column: usize,
    /// The text after the keyword, up to column 72.
    rest: &'a str,
}

/// The statement of a line, if its first word, or its second after a sequence number in columns 1 to 6 followed by a
/// space, is BASIS, INSERT or DELETE in any case, starting in columns 1 to 66 (HRLHLHCOMP0D, 0E, 0F: "can commence
/// anywhere between columns 1 and 66"; "Sequence numbers can be included anywhere in columns 1 through 6 of the
/// statement and must be followed by a space"). The text from column 73 on is the identification area.
///
/// `column_of` gives the column at which the character of an index shows, as the line splitter counts it: in bytes
/// of the encoding of the source where the dialect counts bytes, as Micro Focus does (`columns_for` in tokens.rs,
/// `column_rule` of cobaltite-cobol), so that a character of Shift_JIS takes two. A character takes the place of
/// its first column, as the program area of fixed format has it (`ProgramArea::character_index_for_column`).
fn statement(line: &str, column_of: impl Fn(usize) -> usize) -> Option<Statement<'_>> {
    // The program text: the characters which start in columns 1 to 72.
    let end = line.char_indices().enumerate().find(|(i, _)| column_of(*i) > 72).map_or(line.len(), |(_, (at, _))| at);
    let text = &line[..end];
    // The words with the columns where they start and end (the column after them) and their byte offsets.
    let mut words = Vec::new();
    let mut start = None;
    let count = text.chars().count();
    for (i, (at, c)) in text.char_indices().enumerate() {
        match (c == ' ', start) {
            (false, None) => start = Some((column_of(i), at)),
            (true, Some((col, from))) => {
                words.push((col, column_of(i), from, at));
                start = None;
            }
            _ => {}
        }
    }
    if let Some((col, from)) = start {
        words.push((col, column_of(count), from, text.len()));
    }
    let keyword_of = |w: &str| ["BASIS", "INSERT", "DELETE"].into_iter().find(|k| k.eq_ignore_ascii_case(w));
    let first = words.first()?;
    let (column, _, from, to) = match keyword_of(&text[first.2..first.3]) {
        Some(_) => *first,
        // A sequence number wholly in columns 1 to 6, the space after it in column 7 at the latest.
        None if first.1 <= 7 => *words.get(1)?,
        None => return None,
    };
    let word = &text[from..to];
    let keyword = keyword_of(word)?;
    (column <= 66).then_some(Statement { keyword, upper: word == keyword, column, rest: &text[to..] })
}

/// The columns of the characters of a line as the line splitter counted them: from its first column (the line is
/// whole, as the splitter gives it).
fn columns_of(line: &Line) -> impl Fn(usize) -> usize + '_ {
    move |i| match &line.text {
        Some(t) => usize::try_from(t.start().offset_by(i32::try_from(i).unwrap_or(i32::MAX)).column()).unwrap_or(usize::MAX),
        None => i + 1,
    }
}

/// A subject-sequence of DELETE: "6-digit positive integers" (HRLHLHCOMP0E).
fn six_digits(text: &str) -> Option<u64> {
    (text.len() == 6 && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten().filter(|n| *n > 0)
}

/// The subject-sequences and ranges of DELETE, each as an inclusive range of numbers; or why they are not: the
/// comma between them "is mandatory", a range is "two subject-sequence numbers ... separated by a hyphen"
/// (HRLHLHCOMP0E; XgQvFVBOD_q4sctJW7NFmA).
fn delete_list(rest: &str) -> Result<Vec<(u64, u64)>, String> {
    let rest = rest.trim();
    if rest.is_empty() {
        return Err("without a subject-sequence".into());
    }
    rest.split(',')
        .map(|item| {
            let item = item.trim();
            if item.is_empty() {
                return Err("with nothing between two commas".to_string());
            }
            if item.contains(char::is_whitespace) {
                return Err(format!("with {item}, where the comma between subject-sequences is mandatory"));
            }
            let six = |t: &str| six_digits(t).ok_or_else(|| format!("with {t}, which is not a positive integer of 6 digits"));
            match item.split_once('-') {
                None => six(item).map(|n| (n, n)),
                Some((a, b)) => Ok((six(a)?, six(b)?)),
            }
        })
        .collect()
}

/// INSERT's subject-sequence: "a positive numeric integer" (HRLHLHCOMP0F; Eyib1hIrzBjB2zK04Q40MQ).
fn insert_number(rest: &str) -> Option<u64> {
    let rest = rest.trim();
    (!rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())).then(|| rest.parse().ok()).flatten().filter(|n| *n > 0)
}

/// What a line of the edit control file after the first one is.
enum Edit {
    Insert(u64),
    Delete(Vec<(u64, u64)>),
    /// A line of COBOL, which goes into the program.
    Cobol,
}

/// The place of a point which has no value a program could take (USR006, USR009): every level refuses it.
fn always_refused(decision: Decision, place: &str) -> String {
    match decision {
        Decision::Refuse(r) => r.with(place),
        // The registry gives these points no value (unspecified/source.toml), so no level accepts them.
        Decision::Accept { notice, .. } => format!("{place} (internal error: {} has no value which a program could take)", notice.code),
    }
}

impl Findings {
    fn error(&mut self, token: Option<TokenRef>, text: String) {
        self.errors.push((token, text));
    }

    /// Takes a point which the policy accepted: its warning, at the place of `at`, where there is one.
    fn accepted(&mut self, what: &str, notice: &cobaltite_rules::unspecified::Notice, at: Option<&TokenRef>) {
        let place = at.and_then(|t| ProblemPlace::of(t.start()));
        self.notices.push(Problem::new(format!("{what}: {}", notice.text), place));
    }

    /// The lines of the edited program; `Err` after the errors, when there is nothing to compile.
    fn edited(&mut self, control: Vec<Line>, project: &Rc<dyn CobolProject>, dialect: Dialect, format: SourceFormat) -> Result<Vec<Line>, ()> {
        let first = control.first().and_then(Line::token);
        let levels = dialect.basis_levels;
        // "The BASIS mechanism is valid for fixed-format source only" (HRLHLHCOMP0C).
        if format != SourceFormat::FIXED {
            self.error(first, format!("the BASIS mechanism (PREPROCESS(BASIS)) is valid for fixed-format source only, and this source is in the format {format:?} ({MECHANISM})"));
            return Err(());
        }
        // Before 5.0 no page names the directive which turns it on (UDI069).
        if let Some(level) = dialect.micro_focus_level().filter(|l| *l < FIRST_LEVEL_WITH_DIRECTIVE) {
            let place = format!("the BASIS mechanism with PREPROCESS(BASIS) at MFLEVEL {level}, before 5.0");
            match registry().decide("UDI069", &Policy::all(levels.of("UDI069"))) {
                Decision::Refuse(r) => {
                    self.error(first, format!("not supported: {}", r.with(&place)));
                    return Err(());
                }
                Decision::Accept { notice, .. } => self.accepted(&place, &notice, first.as_ref()),
            }
        }
        // Another preprocessor beside it (USR008).
        let others = dialect.other_preprocessors();
        if !others.is_empty() {
            let place = format!("PREPROCESS(BASIS) with the preprocessor {}", others.join(", "));
            match registry().decide("USR008", &Policy::all(levels.of("USR008"))) {
                Decision::Refuse(r) => {
                    self.error(first, format!("not supported: {}", r.with(&place)));
                    return Err(());
                }
                Decision::Accept { notice, .. } => self.accepted(&place, &notice, first.as_ref()),
            }
        }
        // The BASIS statement, which must be the first line (HRLHLHCOMP0D).
        let basis = control.first().and_then(|l| statement(l.text(), columns_of(l))).filter(|s| s.keyword == "BASIS");
        let Some(basis) = basis else {
            let place = "a source compiled with PREPROCESS(BASIS) whose first line is no BASIS statement";
            return match registry().decide("USR010", &Policy::all(levels.of("USR010"))) {
                Decision::Refuse(r) => {
                    self.error(first, format!("not supported: {}", r.with(place)));
                    Err(())
                }
                Decision::Accept { notice, .. } => {
                    self.accepted(place, &notice, first.as_ref());
                    Ok(control)
                }
            };
        };
        if !basis.upper {
            self.error(first, format!("the BASIS statement must be in upper case ({MECHANISM})"));
            return Err(());
        }
        let file = self.subject_file(basis.rest, first.clone(), project, levels)?;
        let text = match self.bad_bytes.read(&file, !dialect.keeps_ctrl_z(), project, Some(dialect)) {
            Ok(text) => text,
            Err(why) => {
                self.error(first, super::copy_include::not_read("the subject program of BASIS", &file, &why));
                return Err(());
            }
        };
        let columns = columns_for(project, Some(&file), Some(dialect));
        let mut splitter = LineSplitter::for_file(&file, &text, line_endings::choices()).with_column_rule(columns);
        let subject = lines(&mut splitter);
        self.apply(control, subject, levels)
    }

    /// The file of the subject program, which the text-name or the literal of BASIS names (HRLHLHCOMP0D).
    fn subject_file(&mut self, rest: &str, at: Option<TokenRef>, project: &Rc<dyn CobolProject>, levels: cobaltite_grammars::dialects::BasisLevels) -> Result<PathBuf, ()> {
        let rest = rest.trim();
        let one_statement = |after: &str| -> Result<(), String> {
            match after.trim() {
                "" => Ok(()),
                more => Err(format!("the BASIS statement has {more} after its file, where it is one statement on its line ({BASIS_PAGES})")),
            }
        };
        let working = || project.working_folder();
        let (name, place, decided) = if let Some(literal) = rest.strip_prefix('"') {
            let Some((name, after)) = literal.split_once('"') else {
                self.error(at, format!("the literal of the BASIS statement has no closing quotation mark, and the statement is on one line ({BASIS_PAGES})"));
                return Err(());
            };
            if let Err(why) = one_statement(after) {
                self.error(at, why);
                return Err(());
            }
            if name.is_empty() {
                self.error(at, format!("the literal of the BASIS statement names no file ({BASIS_PAGES})"));
                return Err(());
            }
            if Path::new(name).is_absolute() {
                return Ok(PathBuf::from(name));
            }
            let place = format!("BASIS \"{name}\", a file name without a folder or with a relative one");
            (name.to_string(), place, registry().decide("USR003", &Policy::all(levels.of("USR003"))))
        } else if rest.starts_with('\'') {
            self.error(at, format!("the literal of the BASIS statement is in apostrophes, where the page has it \"enclosed in quotation marks\" ({BASIS_PAGES}), and the manual has the quotation mark and the apostrophe as two characters, delimiting nonnumeric literals by \"quotation marks or apostrophes\" (HRLHLHCLANU002, HRLHLHCLANU014F001)"));
            return Err(());
        } else {
            let (word, after) = rest.split_once(' ').unwrap_or((rest, ""));
            if word.is_empty() {
                self.error(at, format!("the BASIS statement names no subject program ({BASIS_PAGES})"));
                return Err(());
            }
            if let Err(why) = one_statement(after) {
                self.error(at, why);
                return Err(());
            }
            let is_word = word.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                && word.chars().any(|c| c.is_ascii_alphabetic())
                && !word.starts_with('-')
                && !word.ends_with('-');
            if !is_word {
                self.error(at, format!("the text-name {word} of the BASIS statement does not conform to the rules for user-defined words ({BASIS_PAGES})"));
                return Err(());
            }
            // "Lower case is translated into upper case" (HRLHLHCOMP0D).
            let name = word.to_uppercase();
            let place = format!("BASIS {word}, a text-name, whose file is {name}");
            (name, place, registry().decide("USR004", &Policy::all(levels.of("USR004"))))
        };
        match decided {
            Decision::Refuse(r) => {
                self.error(at, format!("not supported: {}", r.with(&place)));
                Err(())
            }
            Decision::Accept { notice, .. } => {
                let Some(folder) = working() else {
                    self.error(at, format!("not supported: {place}, as the current folder is not known"));
                    return Err(());
                };
                self.accepted(&place, &notice, at.as_ref());
                Ok(folder.join(name))
            }
        }
    }

    /// The edit: the lines of the subject program, less those which DELETE omits, with the lines of the edit control
    /// file after INSERT where it says and after DELETE in place of the last line omitted (HRLHLHCOMP0E, 0F).
    fn apply(&mut self, control: Vec<Line>, subject: Vec<Line>, levels: cobaltite_grammars::dialects::BasisLevels) -> Result<Vec<Line>, ()> {
        // The statements and the lines after each, up to the next (HRLHLHCOMP0E, 0F).
        let mut before: Vec<Line> = Vec::new();
        let mut edits: Vec<(Edit, Option<TokenRef>, Vec<Line>)> = Vec::new();
        let mut failed = false;
        for line in control.into_iter().skip(1) {
            let at = line.token();
            let edit = match statement(line.text(), columns_of(&line)) {
                None => Edit::Cobol,
                Some(s) => match s.keyword {
                    "BASIS" if s.upper => {
                        self.error(at, format!("BASIS is the first line of the edit control file, and only that ({BASIS_PAGES})"));
                        failed = true;
                        continue;
                    }
                    "INSERT" => match (insert_number(s.rest), s.upper) {
                        (Some(n), true) => Edit::Insert(n),
                        (Some(_), false) => {
                            self.error(at, format!("the INSERT statement must be in upper case ({MECHANISM})"));
                            failed = true;
                            continue;
                        }
                        (None, true) => {
                            self.error(at, format!("INSERT is followed by {}, where it takes a positive integer ({INSERT_PAGES})", s.rest.trim()));
                            failed = true;
                            continue;
                        }
                        (None, false) => Edit::Cobol,
                    },
                    "DELETE" => match (delete_list(s.rest), s.upper) {
                        (Ok(list), true) => Edit::Delete(list),
                        (Ok(_), false) => {
                            self.error(at, format!("the DELETE statement must be in upper case ({MECHANISM})"));
                            failed = true;
                            continue;
                        }
                        // "A DELETE statement wholly within area B ... not followed by a valid subject-sequence or
                        // subject-sequence-range, is treated as a COBOL DELETE statement" (HRLHLHCOMP0C).
                        (Err(_), _) if s.column >= 12 => Edit::Cobol,
                        (Err(why), true) => {
                            self.error(at, format!("DELETE {why} ({DELETE_PAGES})"));
                            failed = true;
                            continue;
                        }
                        (Err(_), false) => Edit::Cobol,
                    },
                    _ => Edit::Cobol,
                },
            };
            match edit {
                Edit::Cobol => match edits.last_mut() {
                    Some((_, _, lines)) => lines.push(line),
                    None => before.push(line),
                },
                edit => edits.push((edit, at, Vec::new())),
            }
        }
        // "At least one COBOL statement must immediately follow the BASIS mechanism INSERT statement" (HRLHLHCOMP0F).
        for (edit, at, lines) in &edits {
            if let (Edit::Insert(n), true) = (edit, lines.is_empty()) {
                self.errors.push((at.clone(), format!("INSERT {n} is not followed by a line of COBOL, where at least one must immediately follow it ({INSERT_PAGES})")));
                failed = true;
            }
        }
        if failed {
            return Err(());
        }
        // "Within the edit control file, all subject-sequence and subject-sequence-range numbers must be in ascending
        // numeric order", within a DELETE too (HRLHLHCOMP0C): COBCH0019, whose severity no page gives (USR009).
        let mut last: Option<u64> = None;
        for (edit, at, _) in &edits {
            let ranges = match edit {
                Edit::Insert(n) => vec![(*n, *n)],
                Edit::Delete(list) => list.clone(),
                Edit::Cobol => Vec::new(),
            };
            for (a, b) in ranges {
                if a > b || last.is_some_and(|l| a <= l) {
                    let text = at.as_ref().map_or(String::new(), |t| t.text().trim().to_string());
                    let place = format!("{COBCH0019}: {text}");
                    let why = always_refused(registry().decide("USR009", &Policy::all(levels.of("USR009"))), &place);
                    self.errors.push((at.clone(), why));
                    return Err(());
                }
                last = Some(b);
            }
        }
        // Lines before the first INSERT or DELETE (USR007).
        if !before.is_empty() {
            let place = "lines between BASIS and the first INSERT or DELETE";
            let at = before[0].token();
            match registry().decide("USR007", &Policy::all(levels.of("USR007"))) {
                Decision::Refuse(r) => {
                    self.error(at, format!("not supported: {}", r.with(place)));
                    return Err(());
                }
                Decision::Accept { notice, .. } => self.accepted(place, &notice, at.as_ref()),
            }
        }
        if edits.is_empty() {
            before.extend(subject);
            return Ok(before);
        }
        // The numbers of the subject program: "numeric sequence numbers in ascending order" (HRLHLHCOMP0C,
        // HRLHLHCPRO01U979), which the pages leave open when they are not (USR006).
        let mut numbers = Vec::with_capacity(subject.len());
        for line in &subject {
            let field: String = line.text().chars().take(6).collect();
            let number = six_digits(&field).or_else(|| (field == "000000").then_some(0));
            match number.filter(|n| numbers.last().is_none_or(|l| n > l)) {
                Some(n) => numbers.push(n),
                None => {
                    let place = format!("the subject program, whose line has \"{field}\" in columns 1 to 6, not a number of 6 digits above that of the line before");
                    let why = always_refused(registry().decide("USR006", &Policy::all(levels.of("USR006"))), &place);
                    self.error(line.token(), why);
                    return Err(());
                }
            }
        }
        // Where the lines of each statement go: after the last line of the subject program numbered up to the
        // statement's last number, the line it names or the last one it omits; numbers no line has (USR005).
        let has = |a: u64, b: u64| numbers.iter().any(|n| (a..=b).contains(n));
        let mut missing_taken = false;
        let mut placed: Vec<(Option<usize>, Vec<Line>)> = Vec::new();
        let mut deleted = vec![false; subject.len()];
        for (edit, at, lines) in edits {
            let ranges = match &edit {
                Edit::Insert(n) => vec![(*n, *n)],
                Edit::Delete(list) => list.clone(),
                Edit::Cobol => Vec::new(),
            };
            if let Some((a, b)) = ranges.iter().find(|(a, b)| !has(*a, *b)) {
                let what = if a == b { format!("{a:06}") } else { format!("{a:06}-{b:06}") };
                let place = format!("{}, whose number {what} no line of the subject program has", at.as_ref().map_or("", |t| t.text().trim()));
                match registry().decide("USR005", &Policy::all(levels.of("USR005"))) {
                    Decision::Refuse(r) => {
                        self.error(at, format!("not supported: {}", r.with(&place)));
                        return Err(());
                    }
                    Decision::Accept { notice, .. } if !missing_taken => {
                        missing_taken = true;
                        self.accepted(&place, &notice, at.as_ref());
                    }
                    Decision::Accept { .. } => {}
                }
            }
            if let Edit::Delete(list) = &edit {
                for (i, n) in numbers.iter().enumerate() {
                    deleted[i] |= list.iter().any(|(a, b)| (a..=b).contains(&n));
                }
            }
            let last = ranges.last().map_or(0, |r| r.1);
            let anchor = numbers.iter().rposition(|n| *n <= last);
            placed.push((anchor, lines));
        }
        let mut out = before;
        let mut placed = placed.into_iter().peekable();
        while let Some((_, lines)) = placed.next_if(|(anchor, _)| anchor.is_none()) {
            out.extend(lines);
        }
        for (i, line) in subject.into_iter().enumerate() {
            if !deleted[i] {
                out.push(line);
            }
            while let Some((_, lines)) = placed.next_if(|(anchor, _)| *anchor == Some(i)) {
                out.extend(lines);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A statement read with a column for each character.
    fn statement_of(line: &str) -> Option<Statement<'_>> {
        statement(line, |i| i + 1)
    }

    /// The columns of a line as bytes of Shift_JIS count them: two for each character other than ASCII (none of
    /// half-width katakana below).
    fn shift_jis_columns(line: &str) -> impl Fn(usize) -> usize + '_ {
        move |i| 1 + line.chars().take(i).map(|c| if c.is_ascii() { 1 } else { 2 }).sum::<usize>()
    }

    /// Columns are bytes of the source in fixed format (`column_rule` of cobaltite-cobol, HRCDRHCDIRCH,
    /// HRLHLHINTR01U999), also for the statements of the mechanism, columns 1 to 6, 66 and 72 of HRLHLHCOMP0D, 0E and
    /// 0F: a character of Shift_JIS takes two.
    #[test]
    fn statement_columns_are_bytes_of_shift_jis_hrlhlhcomp0d() {
        let bytes = |line: &str| statement(line, shift_jis_columns(line)).map(|s| (s.keyword, s.column, s.rest.trim().to_string()));
        // Three characters, six bytes: a sequence number in columns 1 to 6.
        assert_eq!(bytes("１２３ INSERT 000200"), Some(("INSERT", 8, "000200".into())));
        // Four characters, eight bytes: none.
        assert!(statement_of("１２３４ INSERT 000200").is_some());
        assert!(bytes("１２３４ INSERT 000200").is_none());
        // The keyword in column 67 by bytes, 64 by characters.
        let late = format!("１２３{}INSERT 000200", " ".repeat(60));
        assert!(statement_of(&late).is_some());
        assert!(bytes(&late).is_none());
        // ABC in columns 73 to 75 by bytes, the identification area; in 70 to 72 by characters.
        let id = format!("１２３ DELETE 000500{}ABC", " ".repeat(52));
        assert_eq!(bytes(&id), Some(("DELETE", 8, "000500".into())));
        assert_eq!(statement_of(&id).map(|s| s.rest.trim().to_string()), Some(format!("000500{}ABC", " ".repeat(52))));
        // A character of two bytes which starts in column 72 is in the program text, as in the program area.
        let edge = format!("       DELETE 000500{}Ａ", " ".repeat(51));
        assert!(bytes(&edge).unwrap().2.ends_with('Ａ'));
    }

    /// The statements as the pages place them: anywhere in columns 1 to 66, after an optional sequence number in
    /// columns 1 to 6 followed by a space (HRLHLHCOMP0D, 0E, 0F; vTyNVv4vLDFqVfCDM8LkGA of Visual COBOL 12.0).
    #[test]
    fn statements_in_columns_1_to_66_hrlhlhcomp0d() {
        let s = statement_of("000100 INSERT 000200").unwrap();
        assert_eq!((s.keyword, s.upper, s.column, s.rest.trim()), ("INSERT", true, 8, "000200"));
        let s = statement_of("BASIS SUBJ").unwrap();
        assert_eq!((s.keyword, s.column), ("BASIS", 1));
        let s = statement_of("  100 BASIS \"a.cbl\"").unwrap();
        assert_eq!((s.keyword, s.column, s.rest.trim()), ("BASIS", 7, "\"a.cbl\""));
        let s = statement_of("           delete 000100").unwrap();
        assert_eq!((s.keyword, s.upper, s.column), ("DELETE", false, 12));
        assert!(statement_of(&format!("{}INSERT 1", " ".repeat(66))).is_none());
        assert!(statement_of(&format!("{}INSERT 1", " ".repeat(65))).is_some());
        // Seven characters before it are no sequence number.
        assert!(statement_of("0001000 INSERT 000200").is_none());
        assert!(statement_of("      * INSERT 000200").is_none());
        assert!(statement_of("       01 X PIC X.").is_none());
        // The identification area is not read.
        let line = format!("       DELETE 000100{}ABCDEFGH", " ".repeat(52));
        let s = statement_of(&line).unwrap();
        assert_eq!(s.rest.trim(), "000100");
    }

    /// DELETE: "6-digit positive integers", ranges with a hyphen, the comma mandatory (HRLHLHCOMP0E;
    /// XgQvFVBOD_q4sctJW7NFmA of Visual COBOL 12.0). INSERT: "a positive numeric integer" (HRLHLHCOMP0F).
    #[test]
    fn delete_and_insert_numbers_hrlhlhcomp0e_0f() {
        assert_eq!(delete_list(" 000100, 000200-000300"), Ok(vec![(100, 100), (200, 300)]));
        assert!(delete_list("100").unwrap_err().contains("6 digits"));
        assert!(delete_list("000100 000200").unwrap_err().contains("comma"));
        assert!(delete_list("000000").is_err());
        assert!(delete_list("").is_err());
        assert!(delete_list("000100,,000200").is_err());
        assert_eq!(insert_number(" 20 "), Some(20));
        assert_eq!(insert_number("0"), None);
        assert_eq!(insert_number("A"), None);
    }
}
