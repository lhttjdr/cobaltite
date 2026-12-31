//! Detecting compiler directives, source format and source listing
//! statements, and applying source format switches
//! (`koopa.cobol.sources.CompilerDirectives`).
//!
//! The Java class parses each line with `DirectivesGrammar`. That parse is
//! abstracted here as a [`DirectiveParser`] hook, which the parser layer
//! provides.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::trees::Tree;
use cobaltite_core::data::{tokens, DialectUse, Report, SourceLine};
use cobaltite_core::{Data, Replaced, Tag, TokenRef};

use super::conditional_compilation::{Branches, ConditionalCompilation, MicroFocus};
use super::source_characters::Characters;
use super::{get_line, SourceFormat};

/// Tries to parse a compiler directive from a single source line.
///
/// It receives the raw line (as read from the source: line tokens and the
/// END_OF_LINE token, untagged by this stage) and the currently active
/// source format. It should return the directive on success, `None`
/// otherwise.
///
/// The Java implementation does this as follows: it feeds the line through
/// `TagAll(format, PROGRAM_TEXT_AREA)` and `TokenSeparator`, then runs
/// `DirectivesGrammar.directive()` on the result with a `KoopaTreeBuilder`,
/// returning the built tree if the rule accepts. The returned tree is
/// inspected by name for `iso/instruction/source/format`,
/// `mf/set/sourceformat/parameter` and `listing`.
pub type DirectiveParser = Box<dyn FnMut(&[Data], SourceFormat) -> Option<Directive>>;

/// A directive which was parsed, with what it uses of the syntax which not all
/// dialects have, for strict mode.
pub struct Directive {
    pub tree: Rc<Tree>,
    pub dialect_uses: Vec<DialectUse>,
}

/// A [`DirectiveParser`] which never finds a directive.
pub fn no_directives() -> DirectiveParser {
    Box::new(|_: &[Data], _: SourceFormat| None)
}

pub struct CompilerDirectives {
    source: Box<dyn Source>,
    unseen: Unseen,
    parser: DirectiveParser,
    format: SourceFormat,
    pending: VecDeque<Data>,
    handled: Vec<Rc<Tree>>,
    /// What the directives which are compiled use of the syntax of some dialects.
    dialect_uses: Vec<DialectUse>,
    conditions: ConditionalCompilation,
    /// The copybooks we are in, each with the format outside of it.
    copybooks: Vec<(Rc<Replaced>, SourceFormat)>,
    /// Whether a format set in a copybook ends with it, see [`CompilerDirectives::with_local_formats`].
    local_formats: bool,
    /// See [`CompilerDirectives::with_local_format_directives`].
    local_format_directives: Option<Box<dyn Fn(&Rc<Tree>, bool) -> bool>>,
    /// Whether the lines now get [`Tag::LINE_END_LITERALS`], see [`CompilerDirectives::with_line_end_literals`].
    line_end_literals: bool,
    line_end_directives: Option<Box<dyn Fn(&Rc<Tree>, bool) -> bool>>,
    /// Whether a `$SET` in a comment line is a directive now, see [`CompilerDirectives::with_directives_in_comments`].
    in_comments: bool,
    in_comments_directives: Option<Box<dyn Fn(&Rc<Tree>, bool) -> bool>>,
    /// See [`CompilerDirectives::with_format_directives`].
    format_directives: Option<Box<dyn Fn(&Rc<Tree>) -> Option<SourceFormat>>>,
    /// See [`CompilerDirectives::with_character_directives`].
    character_directives: Option<(Rc<Cell<Characters>>, CharacterDirectives)>,
    /// Whether a CBL or PROCESS card of IBM may stand here: "before the IDENTIFICATION DIVISION header
    /// of an outermost program", "before any comment lines or other compiler-directing statements", one
    /// card after the other (PROCESS(CBL) statement, chapter 113 of the Enterprise COBOL 6.4 Language
    /// Reference, p. 686). So only cards and blank lines come before it, from the start of the source or
    /// an END PROGRAM; elsewhere CBL and PROCESS are words, as `PROCESS SECTION.` of a program has it.
    cards: bool,
    /// See [`CompilerDirectives::with_statements`].
    statements: bool,
    /// Whether the lines are in a PROCEDURE DIVISION, see [`procedure_after`].
    procedure: Procedure,
    /// Where the lines are, as a precompiler which runs before the compiler sees them, if there
    /// is one: see [`CompilerDirectives::with_precompiled_blocks`].
    precompiled: Option<Exec>,
    /// See [`CompilerDirectives::with_precompiler_lines`].
    precompiler_lines: Option<PrecompilerLines>,
    /// See [`CompilerDirectives::with_precompiler_members`].
    precompiler_members: Option<PrecompilerMembers>,
    /// Where the lines are, as for the blocks of `EXEC SQL` (or ORACLE, TOOLS, IAF), whatever the precompiler:
    /// see [`CompilerDirectives::indented_directives`].
    blocks: Exec,
    entries: Entries,
    /// See [`CompilerDirectives::indented_directives`].
    indented: Vec<Report>,
}

/// The members which a precompiler copies into its input itself, as Pro*COBOL each one of EXEC SQL
/// INCLUDE: the stage which expands them adds each one, by the [`Replaced`] which its lines carry,
/// before its lines are read here (see [`CompilerDirectives::with_precompiler_members`]).
pub type PrecompilerMembers = Rc<RefCell<Vec<Rc<Replaced>>>>;

/// What a precompiler finds in the lines which it reads, with the first line of each kind of
/// problem and how many lines have it.
struct PrecompilerLines {
    check: LineCheck,
    problems: Vec<(LineProblem, usize, SourceLine)>,
    /// Each line with a problem which is refused.
    refused: Vec<RefusedLine>,
    /// Each line of a block in fixed format which the check read, by its file and number: see
    /// [`CompilerDirectives::precompiler_block_lines`].
    block: Vec<(Option<String>, i32)>,
    /// Whether the line last read in a block left a comment of the precompiler open (`/* ... */` of SQL),
    /// as the check tells.
    in_comment: bool,
    /// The lines before this one from one which ended with `EXEC`: whether they are of a block, the next word tells.
    waiting: Vec<WaitingLine>,
}

/// A line of [`PrecompilerLines::waiting`], as a [`PrecompilerLine`].
struct WaitingLine {
    format: SourceFormat,
    text: Vec<char>,
    columns: Vec<i32>,
    tabs: Vec<(usize, usize)>,
    resource: Option<String>,
    number: i32,
}

impl PrecompilerLines {
    /// Keeps the `problems` of the line `number` of the file `resource`.
    fn tell(&mut self, problems: Vec<LineProblem>, resource: &Option<String>, number: i32) {
        // As the lines of a copybook or member name it (ProgramArea::problems).
        let at = format!("{}line {number}", resource.as_deref().map(|r| format!("{r}: ")).unwrap_or_default());
        for problem in problems {
            let text = format!("{at}: {}", problem.text);
            if problem.refused {
                self.refused.push(RefusedLine { resource: resource.clone(), line: number, kind: problem.kind, text: text.clone() });
            }
            match self.problems.iter_mut().find(|(p, _, _)| p.kind == problem.kind) {
                Some((_, n, _)) => *n += 1,
                None => self.problems.push((LineProblem { text, ..problem }, 1, (resource.clone(), number))),
            }
        }
    }

    /// The lines which waited are of a block: what the check tells only of such a line.
    fn tell_waiting(&mut self) {
        for w in std::mem::take(&mut self.waiting) {
            let of = |in_block| (self.check)(&PrecompilerLine { format: w.format, text: &w.text, columns: &w.columns, in_block, tabs: &w.tabs, in_comment: false, in_copybook: false, file: w.resource.as_deref() }).0;
            let told = of(false);
            let problems = of(true).into_iter().filter(|p| told.iter().all(|t| t.kind != p.kind)).collect();
            if w.format == SourceFormat::FIXED {
                self.block.push((w.resource.clone(), w.number));
            }
            self.tell(problems, &w.resource, w.number);
        }
    }
}

/// A line with a [`LineProblem`] which is refused, see [`CompilerDirectives::precompiler_refused_lines`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedLine {
    /// The file of the line, as its tokens have it.
    pub resource: Option<String>,
    /// Its number.
    pub line: i32,
    /// The kind of the problem.
    pub kind: &'static str,
    /// What the precompiler tells of it, as `line n: ...`.
    pub text: String,
}

/// A line which a precompiler reads, as [`CompilerDirectives::with_precompiler_lines`] hands it over.
pub struct PrecompilerLine<'a> {
    /// The format in which it is read here.
    pub format: SourceFormat,
    /// Its characters, as they are read here, without the end of the line.
    pub text: &'a [char],
    /// The column of each of them, from 1, by the tab stops ([`crate::util::column_after`]).
    pub columns: &'a [i32],
    /// Whether it is in a block of the precompiler, from `EXEC SQL` (or ORACLE, TOOLS, IAF) to `END-EXEC`.
    pub in_block: bool,
    /// Its tabs, which may have become spaces already: the index in `text` of the first character which each became, or
    /// of the tab itself, and how many characters it is.
    pub tabs: &'a [(usize, usize)],
    /// Whether it starts in a comment which a line before in the block left open, as the check told of
    /// that line (`/* ... */` of SQL for Pro*COBOL).
    pub in_comment: bool,
    /// Whether it is a line of a copybook, which the precompiler does not read, where a block starts:
    /// only such lines of copybooks are handed over, see [`CompilerDirectives::with_precompiler_lines`].
    pub in_copybook: bool,
    /// The file it is in, by the name which the parser gives it: a copybook may have an encoding of its
    /// own ([`crate::util::file_encoding`]).
    pub file: Option<&'a str>,
}

/// What a precompiler does not take of a line, or takes otherwise than it is read here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineProblem {
    /// Problems of one kind are told once, with how many lines have them.
    pub kind: &'static str,
    pub text: String,
    /// Whether a program with it is not executed; the others are not told.
    pub refused: bool,
}

/// What a check of a [`PrecompilerLine`] gives: its problems, and whether the line leaves a comment open.
type LineCheck = Box<dyn Fn(&PrecompilerLine) -> (Vec<LineProblem>, bool)>;

/// Where a line is, as for the blocks of `EXEC` which a precompiler takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Exec {
    /// Between `EXEC SQL` (or ORACLE, TOOLS, IAF) and `END-EXEC`.
    inside: bool,
    /// After an `EXEC` which ended a line: the next word tells whether a block starts.
    after_exec: bool,
    /// Whether the line last read had words of a block, see [`exec_after`].
    touched: bool,
    /// In a comment `/* ... */` of SQL which the line last read left open.
    in_comment: bool,
}

/// Where the comment-entries of the identification division are, whose words are no statements: from `REMARKS.` and the like up to the next text
/// in area A, in free format up to the end of the line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Entries {
    after_identification: bool,
    /// Whether the line last read is of one.
    inside: bool,
}

impl Entries {
    fn after(self, line: &[Data], format: SourceFormat) -> Entries {
        const WITH_ENTRY: [&str; 6] = ["AUTHOR", "INSTALLATION", "DATE-WRITTEN", "DATE-COMPILED", "SECURITY", "REMARKS"];
        let text = with_columns(line);
        let (indicator, first, last) = areas(format);
        let is_comment = text.iter().any(|(column, c)| *column == indicator && matches!(c, '*' | '/'));
        let start = text.iter().find(|(column, c)| (first..=last).contains(column) && !c.is_whitespace()).map(|(column, _)| *column);
        let Some(start) = start.filter(|_| !is_comment) else { return self };
        let program: String = text.iter().filter(|(column, _)| (first..=last).contains(column)).map(|(_, c)| c.to_ascii_uppercase()).collect();
        let words: Vec<&str> = program.split_whitespace().take(2).map(|w| w.trim_end_matches('.')).collect();
        let is_free = format == SourceFormat::FREE;
        if self.inside && !is_free && start >= first + 4 {
            return self;
        }
        let after_identification = match words[..] {
            [name, "DIVISION"] => !matches!(name, "IDENTIFICATION" | "ID"),
            ["PROGRAM-ID" | "CLASS-ID" | "FUNCTION-ID" | "METHOD-ID" | "INTERFACE-ID", ..] => false,
            _ => self.after_identification,
        };
        let begins = words.first().is_some_and(|w| WITH_ENTRY.contains(w) || w.split_once('.').is_some_and(|(w, _)| WITH_ENTRY.contains(&w)));
        Entries { after_identification, inside: begins && !after_identification }
    }
}

/// What the characters of a source are after a directive, when they were so before.
type CharacterDirectives = Box<dyn Fn(&Rc<Tree>, Characters) -> Characters>;

impl CompilerDirectives {
    pub fn new(source: Box<dyn Source>, initial_format: SourceFormat, parser: DirectiveParser) -> CompilerDirectives {
        CompilerDirectives {
            source,
            unseen: Unseen::default(),
            parser,
            format: initial_format,
            pending: VecDeque::new(),
            handled: Vec::new(),
            dialect_uses: Vec::new(),
            conditions: ConditionalCompilation::default(),
            copybooks: Vec::new(),
            local_formats: true,
            local_format_directives: None,
            line_end_literals: false,
            line_end_directives: None,
            in_comments: false,
            in_comments_directives: None,
            format_directives: None,
            character_directives: None,
            cards: true,
            statements: false,
            procedure: Procedure::default(),
            precompiled: None,
            precompiler_lines: None,
            precompiler_members: None,
            blocks: Exec::default(),
            entries: Entries::default(),
            indented: Vec::new(),
        }
    }

    /// Checks each line which the precompiler reads with `check`: those of the source and of the
    /// members which it copies in itself ([`CompilerDirectives::with_precompiler_members`]), not those
    /// of copybooks, as "Copy statements are not parsed by Pro*COBOL" (Programmer's Guide 26, 2.2.8,
    /// GUID-0499C071; 10.2, 2-10). Of a copybook only a line where a block of the precompiler starts is
    /// handed over, with `in_copybook`: the precompiler does not see that block either, and the compiler
    /// would get it as it is. See [`CompilerDirectives::precompiler_problems`].
    pub fn with_precompiler_lines(self, check: impl Fn(&PrecompilerLine) -> (Vec<LineProblem>, bool) + 'static) -> CompilerDirectives {
        let lines = PrecompilerLines { check: Box::new(check), problems: Vec::new(), refused: Vec::new(), block: Vec::new(), in_comment: false, waiting: Vec::new() };
        CompilerDirectives { precompiler_lines: Some(lines), ..self }
    }

    /// The members which the precompiler copies in itself: their lines are checked as those of the
    /// source, also in a member of a member. Pro*COBOL: "each EXEC SQL INCLUDE statement is replaced by a
    /// copy of the file named in the statement" (Programmer's Guide 26, 2.3.3, GUID-807D6563; 10.2, 2-15),
    /// and FORMAT and IRECLEN, which "cannot be entered inline", hold for the whole input (GUID-B054DAC4,
    /// GUID-251BA944). A copybook of COPY, also in a member, is the compiler's, and so is a member of
    /// EXEC SQL INCLUDE in a copybook, which the precompiler does not see: its statement is handed over
    /// with `in_copybook` ([`CompilerDirectives::with_precompiler_lines`]).
    pub fn with_precompiler_members(self, members: PrecompilerMembers) -> CompilerDirectives {
        CompilerDirectives { precompiler_members: Some(members), ..self }
    }

    /// What the check of [`CompilerDirectives::with_precompiler_lines`] found which is refused: each
    /// kind of problem with the first line which has it, and how many more have it.
    pub fn precompiler_problems(&self) -> Vec<Report> {
        self.precompiler_problems_where(|p| p.refused)
    }

    /// Those of one kind.
    pub fn precompiler_problems_of(&self, kind: &str) -> Vec<Report> {
        self.precompiler_problems_where(|p| p.refused && p.kind == kind)
    }

    fn precompiler_problems_where(&self, is_asked: impl Fn(&LineProblem) -> bool) -> Vec<Report> {
        let Some(lines) = &self.precompiler_lines else { return Vec::new() };
        let more = |n: usize| match n {
            1 => String::new(),
            2 => " (and 1 more line)".to_string(),
            n => format!(" (and {} more lines)", n - 1),
        };
        lines.problems.iter().filter(|(p, _, _)| is_asked(p)).map(|(p, n, line)| Report { text: format!("{}{}", p.text, more(*n)), line: Some(line.clone()) }).collect()
    }

    /// Each line with a problem which [`CompilerDirectives::precompiler_problems`] refuses, so that the
    /// same line is not refused twice for the same reason ([`crate::sources::ProgramArea::problems_but`]).
    pub fn precompiler_refused_lines(&self) -> &[RefusedLine] {
        self.precompiler_lines.as_ref().map_or(&[], |l| &l.refused)
    }

    /// The lines of blocks in fixed format which the precompiler read, by file and number. Their columns
    /// are the precompiler's to check: it comments the lines of a block out before the compiler reads the
    /// source, so [`crate::sources::ProgramArea::problems_but`] leaves a character across the end of an
    /// area there to the check of [`CompilerDirectives::with_precompiler_lines`], which refuses it where
    /// the precompiler would read it otherwise, and the two cannot differ.
    pub fn precompiler_block_lines(&self) -> &[(Option<String>, i32)] {
        self.precompiler_lines.as_ref().map_or(&[], |l| &l.block)
    }

    /// Lines of free format which are indented and start with `$SET`, `$IF`, `$ELSE`, `$ELSE-IF`, `$ELIF`, `$END`,
    /// `$DISPLAY`, `$REGION` or `$END-REGION` (the word ends where its letters do: `$END.`, `$SET"x"`), as
    /// `file: line n: ...`. They are no directives here, as the `$` of one is in column 1, the indicator area of
    /// free format (Micro Focus: Free Format, qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0; Conditional
    /// Compilation, HRLHLHCOMP0J), and Koopa's tests have them so. But such a line is not left out without a
    /// word: no page of Micro Focus tells what its compiler does with it, and cobc 3.2 of GnuCOBOL takes it as a
    /// directive (measured), so a program with one is not executed.
    ///
    /// Not in a block of `EXEC SQL` (or ORACLE, TOOLS, IAF), whatever the precompiler: there the line is text of
    /// the block for every dialect. For Micro Focus a line of free format with any character but `*`, `/`, `D` or
    /// `$` in column 1 is a "normal source line" (qEqyn_rdUHZxTI1S~ofKyA), so inside the block it is text of the
    /// statement which the SQL preprocessor gets (as a `$IF` of PL/SQL); cobc 3.2 does not compile `EXEC SQL` at
    /// all (a syntax error, measured), so a precompiler of GnuCOBOL takes the block, lines and all, before it does.
    ///
    /// Also the comment lines which start with `$SET` where DIRECTIVES-IN-COMMENTS does not tell what it does with
    /// them, see [`CompilerDirectives::with_directives_in_comments`].
    pub fn indented_directives(&self) -> &[Report] {
        &self.indented
    }

    /// The lines which may be read otherwise than here, and of which no message tells: the conditions without a value, and what the
    /// precompiler reads otherwise, which is told only when the program is to be executed.
    pub fn lines_not_told(&self) -> Vec<SourceLine> {
        self.conditions.lines_not_done().iter().cloned().chain(self.precompiler_refused_lines().iter().map(|l| (l.resource.clone(), l.line))).collect()
    }

    /// Takes note of a line of [`CompilerDirectives::indented_directives`].
    fn check_indented(&mut self, line: &[Data]) {
        if self.format != SourceFormat::FREE {
            return;
        }
        let Some(first) = line.iter().find_map(|d| d.as_token()) else { return };
        let text: String = line.iter().filter_map(|d| d.as_token()).filter(|t| !t.has_tag(Tag::END_OF_LINE)).map(|t| t.text()).collect();
        let rest = text.trim_start();
        if rest.len() == text.len() {
            return;
        }
        let Some(after) = rest.strip_prefix('$') else { return };
        let word: String = after.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
        let known = ["SET", "IF", "ELSE", "ELSE-IF", "ELIF", "END", "DISPLAY", "REGION", "END-REGION"];
        // The word ends where its letters do, as in `$END.` or `$SET"x"`.
        if !known.iter().any(|k| word.eq_ignore_ascii_case(k)) {
            return;
        }
        let resource = first.start().resource_name().map(|r| format!("{r}: ")).unwrap_or_default();
        self.indented.push(Report::at(first.start(), format!(
            "{resource}line {}: not supported: a line of ${} indented in free format: it is no directive here, as the $ \
             of one is in column 1, the indicator area (Free Format, qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0; \
             Conditional Compilation, HRLHLHCOMP0J of Enterprise Developer 2.1); no page of Micro Focus tells what the \
             compiler does with it, and cobc 3.2 of GnuCOBOL takes it as a directive (docs/evidence/micro-focus.md, mf-dollar-column)",
            first.start().linenumber,
            word.to_ascii_uppercase()
        )));
    }

    /// Takes note of a comment line which starts with `$SET` while DIRECTIVES-IN-COMMENTS holds, where its page
    /// does not tell that it is processed: it names only "a comment line (asterisk in column 7)" (HRCDRHCDIR2S of
    /// Visual COBOL 8.0 and 11.0; cyadir of Object COBOL 4.1 and Server Express 4.0 SP2). So not one with `/` in
    /// column 7, nor one with `*` or `/` in column 1 of free format. Those with `*` in column 7 are directives
    /// (`inComment` of the Directives grammar); one of them which the grammar does not read is noted too, as the
    /// page makes it a `$SET` line. `*>` is no such line, as `$SET` is not the first thing on it.
    fn check_comment_set(&mut self, line: &[Data]) {
        if !self.in_comments {
            return;
        }
        let Some(first) = line.iter().find_map(|d| d.as_token()) else { return };
        if first.start().column() != 1 {
            return;
        }
        let column = match self.format {
            SourceFormat::FREE => 1,
            SourceFormat::FIXED | SourceFormat::VARIABLE => 7,
            _ => return,
        };
        // The character in that column, by the place of each character, as one of several bytes may take more
        // than one column.
        let column_of = |i: usize| tokens::subtoken(first, i, i + 1).start().column();
        let Some(at) = (0..first.len()).find(|&i| column_of(i) >= column) else { return };
        let Some(indicator) = first.char_at(at).filter(|_| column_of(at) == column) else { return };
        if !matches!(indicator, '*' | '/') {
            return;
        }
        let rest: String = first.text().chars().skip(at + 1).collect();
        let rest = rest.trim_start();
        let is_set = rest.get(..4).is_some_and(|w| w.eq_ignore_ascii_case("$SET"))
            && rest[4..].chars().next().is_none_or(|c| c.is_whitespace() || c == '"' || c == '\'');
        if !is_set {
            return;
        }
        let resource = first.start().resource_name().map(|r| format!("{r}: ")).unwrap_or_default();
        // With `*` in column 7 the page makes the line a $SET; this one the Directives grammar does not read as one, so
        // it is refused as such a `$SET` line would be, not left a comment.
        if indicator == '*' && column == 7 {
            self.indented.push(Report::at(first.start(), format!(
                "{resource}line {}: not supported: a $SET in a comment line, with DIRECTIVES-IN-COMMENTS, which is not read as \
                 a $SET here: with the directive the page makes the line a $SET statement (HRCDRHCDIR2S of Visual COBOL 11.0; \
                 cyadir of Object COBOL 4.1)",
                first.start().linenumber
            )));
            return;
        }
        let place = if column == 1 { format!("{indicator} in column 1 of free format") } else { "/ in column 7".to_string() };
        self.indented.push(Report::at(first.start(), format!(
            "{resource}line {}: not supported: $SET in a comment line with {place}, with DIRECTIVES-IN-COMMENTS: its page \
             tells that $SET is processed in a comment line with an asterisk in column 7, and of no other comment line \
             (HRCDRHCDIR2S of Visual COBOL 11.0; cyadir of Object COBOL 4.1)",
            first.start().linenumber
        )));
    }

    /// Where the line after this one is; the words of a comment-entry start no block.
    fn exec_after(&self, line: &[Data], before: Exec) -> Exec {
        match self.entries.inside && !before.inside {
            true => Exec { touched: false, after_exec: false, ..before },
            false => exec_after(line, self.format, before),
        }
    }

    /// Takes note of `-INC` in column 1 and `++INCLUDE` in a block of the precompiler: statements of the compiler for the libraries of
    /// Micro Focus (HRLHLHCOMP0H, HRLHLHCOMP0I), which Pro*COBOL would read as text of SQL, `-INC` in the columns which it skips.
    fn check_library_statement(&mut self, line: &[Data]) {
        let text: String = line.iter().filter_map(|d| d.as_token()).filter(|t| !t.has_tag(Tag::END_OF_LINE)).map(|t| t.text()).collect();
        let area = text.get(7..).unwrap_or_default().trim_start();
        let is = |text: &str, word: &str| text.get(..word.len()).is_some_and(|t| t.eq_ignore_ascii_case(word)) && text[word.len()..].starts_with(' ');
        let is_comment = self.format != SourceFormat::FREE && matches!(text.as_bytes().get(6), Some(b'*' | b'/'));
        if (self.format == SourceFormat::FREE || !is(&text, "-INC")) && (is_comment || !is(area, "++INCLUDE")) {
            return;
        }
        let Some(first) = line.iter().find_map(|d| d.as_token()) else { return };
        let resource = first.start().resource_name().map(|r| format!("{r}: ")).unwrap_or_default();
        self.indented.push(Report::at(first.start(), format!(
            "{resource}line {}: not supported: {} in a block of EXEC SQL, which Pro*COBOL reads before the compiler: it does not include the file \
             (\"Copy statements are not parsed by Pro*COBOL\", Programmer's Guide 26, 2.2.8, GUID-0499C071); write the text in the block",
            first.start().linenumber,
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        )));
    }

    fn check_precompiler_line(&mut self, line: &[Data]) {
        if self.precompiler_lines.is_none() {
            return;
        }
        let before = self.precompiled.unwrap_or_default();
        let after = self.precompiled.map(|e| self.exec_after(line, e)).unwrap_or_default();
        let Some(lines) = &mut self.precompiler_lines else { return };
        let Some(first) = line.iter().find_map(|d| d.as_token()) else { return };
        // A line of a copybook, unless it and all which hold it are members which the precompiler copies in.
        let in_copybook = first.replaced().is_some_and(|replaced| {
            let members = self.precompiler_members.as_ref().map(|m| m.borrow());
            let member = |r: &Rc<Replaced>| members.as_ref().is_some_and(|m| m.iter().any(|m| Rc::ptr_eq(m, r)));
            !std::iter::successors(Some(replaced), |r| r.context.as_ref()).all(member)
        });
        // Of a copybook only a line where a block starts, which the precompiler does not see either, and
        // only in a branch which is compiled: the compiler drops the others of a copybook, as it reads it.
        let starts = !before.inside && after.touched;
        if in_copybook && !(starts && self.conditions.is_active()) {
            return;
        }
        let tokens: Vec<&TokenRef> = line.iter().filter_map(|d| d.as_token()).filter(|t| !t.has_tag(Tag::END_OF_LINE)).collect();
        let (columns, text): (Vec<i32>, Vec<char>) = with_columns(line).into_iter().unzip();
        // A line without text, as what is left of a line after a directive, is the same in all formats.
        if text.iter().all(|c| c.is_whitespace()) {
            return;
        }
        // A tab which became spaces leaves a range at its place for each of them (Position::is_tab), also
        // where it became one space.
        let has_tab = tokens.iter().any(|t| t.text().contains('\t') || t.ranges().iter().any(|r| r.start.is_tab()));
        let tabs = if has_tab { tabs_of(&tokens) } else { Vec::new() };
        let in_block = before.inside || after.touched;
        match after.touched {
            true if before.after_exec => lines.tell_waiting(),
            _ if !after.after_exec => lines.waiting.clear(),
            _ => {}
        }
        let facts = PrecompilerLine { format: self.format, text: &text, columns: &columns, in_block, tabs: &tabs, in_comment: in_block && lines.in_comment, in_copybook, file: first.start().resource_name() };
        // As the lines of a copybook or member name it (ProgramArea::problems).
        let (resource, number) = (first.start().resource_name().map(str::to_string), first.start().linenumber);
        let (problems, open) = (lines.check)(&facts);
        // A comment goes on only while the block does.
        lines.in_comment = open && after.inside;
        if in_block && !in_copybook && self.format == SourceFormat::FIXED {
            lines.block.push((resource.clone(), number));
        }
        lines.tell(problems, &resource, number);
        if after.after_exec && !in_block {
            lines.waiting.push(WaitingLine { format: self.format, text, columns, tabs, resource, number });
        }
    }

    /// Whether `READY TRACE.`, `RESET TRACE.` and `ENTER language-name.` on a line of their own in the PROCEDURE DIVISION are
    /// statements of the program, as they are within a line, and no directives: their full stop ends a sentence, and an
    /// IF before them, and what is not executed of them is told. Koopa takes such lines for directives, which leave the
    /// program without their full stop.
    pub fn with_statements(self, yes: bool) -> CompilerDirectives {
        CompilerDirectives { statements: yes, ..self }
    }

    /// Whether the blocks from `EXEC SQL`, `EXEC ORACLE`, `EXEC TOOLS` and `EXEC IAF` to
    /// `END-EXEC` are a precompiler's, which runs before the compiler: Pro*COBOL. The lines in
    /// them are then never directives of the compiler, as a PL/SQL `$IF` in column 1 of free
    /// format (Pro*COBOL Programmer's Guide; the program "must be processed by the precompiler of
    /// Oracle before it is compiled by the COBOL compiler", BKDBDBCSQL of Enterprise Developer
    /// 2.2). Its own `$IF`, `$SET` and the others stay those of the compiler outside them.
    pub fn with_precompiled_blocks(self, yes: bool) -> CompilerDirectives {
        CompilerDirectives { precompiled: yes.then(Exec::default), ..self }
    }

    /// Whether a continued literal ends at the end of its line at first, and after each
    /// directive, when it did or did not before: ALPHA-LIT-CONT of Micro Focus. The lines get
    /// [`Tag::LINE_END_LITERALS`] while it holds.
    pub fn with_line_end_literals(self, at_first: bool, after: impl Fn(&Rc<Tree>, bool) -> bool + 'static) -> CompilerDirectives {
        CompilerDirectives { line_end_literals: at_first, line_end_directives: Some(Box::new(after)), ..self }
    }

    /// Whether a `$SET` in a comment line is a directive at first, and after each directive, when it was
    /// or was not before: DIRECTIVES-IN-COMMENTS of Micro Focus, "the $SET statement is processed even if
    /// the line is a comment line (asterisk in column 7)", where it is "the first thing on the line"
    /// (HRCDRHCDIR2S of Visual COBOL 8.0 and 11.0; cyadir of Object COBOL 4.1, Server Express 4.0 SP2).
    /// The Directives grammar takes such a line (`inComment` of its `set`); without this it stays the
    /// comment line it is. A `$SET` first in a comment line which its page does not name, with `/` in
    /// column 7 or in free format, is noted in [`CompilerDirectives::indented_directives`] while it holds.
    pub fn with_directives_in_comments(self, at_first: bool, after: impl Fn(&Rc<Tree>, bool) -> bool + 'static) -> CompilerDirectives {
        CompilerDirectives { in_comments: at_first, in_comments_directives: Some(Box::new(after)), ..self }
    }

    /// Whether the format which a copybook sets ends with it, as the standard has it, which is
    /// the default. With Micro Focus only with LOCALSOURCEFORMAT (GUID-7E443122, Visual COBOL
    /// 8.0), whose default is NOLOCALSOURCEFORMAT: without it the format stays after the copybook.
    pub fn with_local_formats(self, yes: bool) -> CompilerDirectives {
        CompilerDirectives { local_formats: yes, ..self }
    }

    /// The format which a `$SET` sets, if any, where something other than SOURCEFORMAT can set
    /// it: DIALECT of Micro Focus, whose directives set SOURCEFORMAT"FIXED" for most dialects
    /// (HRCDRHCDIR2P), in its order with SOURCEFORMAT. Without it only SOURCEFORMAT counts.
    pub fn with_format_directives(self, by: impl Fn(&Rc<Tree>) -> Option<SourceFormat> + 'static) -> CompilerDirectives {
        CompilerDirectives { format_directives: Some(Box::new(by)), ..self }
    }

    /// Whether a format which a copybook sets ends with it after each directive, when it did or
    /// did not before: LOCALSOURCEFORMAT and NOLOCALSOURCEFORMAT in `$SET` of Micro Focus.
    pub fn with_local_format_directives(self, after: impl Fn(&Rc<Tree>, bool) -> bool + 'static) -> CompilerDirectives {
        CompilerDirectives { local_format_directives: Some(Box::new(after)), ..self }
    }

    /// What the characters of the source are after each directive, for [`SourceCharacters`](super::SourceCharacters),
    /// which reads the lines with `characters`: EOF-1A and NULL-ESCAPE in `$SET` of Micro Focus.
    pub fn with_character_directives(self, characters: Rc<Cell<Characters>>, after: impl Fn(&Rc<Tree>, Characters) -> Characters + 'static) -> CompilerDirectives {
        CompilerDirectives { character_directives: Some((characters, Box::new(after))), ..self }
    }

    /// "If a SOURCE FORMAT directive is specified in library text, the
    /// specified format shall be in effect until [...] the end of the library
    /// text is reached." Then it is that of the COPY statement again.
    fn enter_or_leave_copybooks(&mut self, line: &[Data]) {
        let Some(t) = line.iter().find_map(|d| d.as_token()) else { return };
        let Some(current) = t.replaced() else {
            if let Some((_, outside)) = self.copybooks.drain(..).next() {
                if self.local_formats {
                    self.format = outside;
                }
            }
            return;
        };
        match self.copybooks.iter().position(|(c, _)| Rc::ptr_eq(c, current)) {
            Some(i) => {
                if let Some((_, outside)) = self.copybooks.drain(i + 1..).next() {
                    if self.local_formats {
                        self.format = outside;
                    }
                }
            }
            None => {
                // Those which do not hold this one have ended.
                let holds = |c: &Rc<Replaced>| {
                    std::iter::successors(current.context.as_ref(), |r| r.context.as_ref()).any(|r| Rc::ptr_eq(r, c))
                };
                let kept = self.copybooks.iter().take_while(|(c, _)| holds(c)).count();
                if let Some((_, outside)) = self.copybooks.drain(kept..).next() {
                    if self.local_formats {
                        self.format = outside;
                    }
                }
                self.copybooks.push((current.clone(), self.format));
            }
        }
    }

    /// Parameters for `>>DEFINE name AS PARAMETER`, and whether `$SET DEFINE` gives them, as with
    /// Micro Focus: see [`ConditionalCompilation::with_parameters`].
    pub fn with_parameters(mut self, by_set: bool, given: &[(String, String)]) -> CompilerDirectives {
        self.conditions.with_parameters(by_set, given);
        self
    }

    /// Whether DEFINE in a CBL or PROCESS line is ignored, as with GnuCOBOL: see
    /// [`ConditionalCompilation::ignoring_process_defines`].
    pub fn ignoring_process_defines(mut self, ignores: bool) -> CompilerDirectives {
        self.conditions.ignoring_process_defines(ignores);
        self
    }

    /// Defines symbols of Pro*COBOL alone, those of its option DEFINE=.
    pub fn with_symbols(mut self, symbols: &[String]) -> CompilerDirectives {
        symbols.iter().for_each(|s| self.conditions.define_symbol(s.trim()));
        self
    }

    /// Defines variables for conditional compilation, given as `NAME` or
    /// `NAME=value`, which are symbols of Pro*COBOL too.
    pub fn with_defines(mut self, defines: &[String]) -> CompilerDirectives {
        for define in defines {
            self.conditions.define_symbol(define.split_once('=').map_or(&define[..], |(name, _)| name).trim());
            match define.split_once('=') {
                Some((name, value)) => self.conditions.define(name.trim(), Some(value.trim().to_string())),
                None => self.conditions.define(define.trim(), None),
            }
        }
        self
    }

    /// Variables which the compiler may define itself, by what is not known here (see
    /// [`ConditionalCompilation::not_known`]); those which are defined win.
    pub fn with_not_known(mut self, names: &[String]) -> CompilerDirectives {
        for name in names {
            self.conditions.not_known(name);
        }
        self
    }

    /// Conditional compilation as Micro Focus has it: see [`ConditionalCompilation::with_micro_focus`].
    pub fn with_micro_focus(mut self, by: MicroFocus) -> CompilerDirectives {
        self.conditions.with_micro_focus(by);
        self
    }

    /// Which lines go on where the platform is not known and the source asks for it.
    pub fn with_branches(mut self, branches: Branches) -> CompilerDirectives {
        self.conditions.with_branches(branches);
        self
    }

    /// See [`ConditionalCompilation::readings_differ`].
    pub fn readings_differ(&self) -> bool {
        self.conditions.readings_differ()
    }

    /// See [`ConditionalCompilation::number_of_readings`].
    pub fn number_of_readings(&self) -> usize {
        self.conditions.number_of_readings()
    }

    /// What of conditional compilation is refused: see [`ConditionalCompilation::problems`].
    pub fn condition_problems(&self) -> &[Report] {
        self.conditions.problems()
    }

    /// What of conditional compilation is told and stops no program: see [`ConditionalCompilation::told`].
    pub fn conditions_told(&self) -> &[Report] {
        self.conditions.told()
    }

    /// The currently active source format.
    pub fn format(&self) -> SourceFormat {
        self.format
    }

    /// All directives found so far.
    pub fn handled_directives(&self) -> &[Rc<Tree>] {
        &self.handled
    }

    /// What the directives which are compiled use of the syntax of some dialects.
    pub fn dialect_uses(&self) -> &[DialectUse] {
        &self.dialect_uses
    }

    fn nxt1(&mut self) -> Option<Data> {
        if let Some(d) = self.pending.pop_front() {
            return Some(d);
        }

        // Grab a line from the source.
        let Some(line) = get_line(self.source.as_mut()) else {
            self.conditions.end();
            return None;
        };
        let line: Vec<Data> = line.into();
        self.enter_or_leave_copybooks(&line);
        self.entries = self.entries.after(&line, self.format);
        // Of SQL, before this line.
        let in_sql_comment = self.blocks.in_comment;
        self.check_precompiler_line(&line);

        // Check if it contains a compiler directive. A CBL or PROCESS card is one only where it may
        // stand (see `cards`).
        // In a block of the precompiler, which has taken it before the compiler reads, no line is
        // a directive. The precompiler sees all lines, also those which a directive leaves out.
        let in_block = self.precompiled.is_some_and(|e| e.inside);
        if in_block && !in_sql_comment {
            self.check_library_statement(&line);
        }
        let directive = if in_block { None } else { (self.parser)(&line, self.format) };
        // In a comment of SQL there is no statement for the libraries, and in free format `-INC` in column 1 of a block is text of SQL.
        let is_of_library = |d: &Directive, all: &[&str]| all.iter().any(|n| d.tree.descendant(&["mf", n]).is_some());
        let is_free = self.format == SourceFormat::FREE;
        let blocks = self.blocks;
        let directive = directive.filter(|d| !(in_sql_comment && is_of_library(d, &["inc", "include"]) || is_free && blocks.inside && is_of_library(d, &["inc"])));
        // A `$SET` in a comment line only while DIRECTIVES-IN-COMMENTS holds (HRCDRHCDIR2S); a comment line otherwise.
        let in_comment = |d: &Directive| d.tree.descendant(&["mf", "set", "inComment"]).is_some();
        let in_comments = self.in_comments;
        let directive = directive.filter(|d| in_comments || !in_comment(d));
        // A line which may be a statement, see `with_statements`.
        let is_statement = |d: &Directive| ["readyTrace", "resetTrace", "enter"].iter().any(|n| d.tree.descendant(&["ibm", n]).is_some());
        let are_statements = self.statements && self.procedure.inside;
        let directive = directive.filter(|d| !are_statements || !is_statement(d));
        if let (Some(exec), None) = (self.precompiled, &directive) {
            self.precompiled = Some(self.exec_after(&line, exec));
        }
        let card = directive.as_ref().is_some_and(|d| d.tree.descendant(&["ibm", "process"]).is_some());
        let directive = directive.filter(|_| !card || self.cards);
        self.cards = cards_after(&line, card && self.cards, self.cards);
        let was_active = self.conditions.is_active();
        if directive.is_none() && was_active {
            self.procedure = procedure_after(&line, self.format, std::mem::take(&mut self.procedure));
        }
        if directive.is_none() {
            if was_active && !self.blocks.inside {
                self.check_indented(&line);
                self.check_comment_set(&line);
            }
            // Also where the line counts for the other platform alone.
            if !self.blocks.inside {
                let in_copybook = line.iter().find_map(|d| d.as_token()).is_some_and(|t| t.replaced().is_some());
                if let Some(text) = program_text(&line, self.format) {
                    self.conditions.line(&text, in_copybook);
                }
            }
            self.blocks = self.exec_after(&line, self.blocks);
        }
        let splits = directive.as_ref().is_some_and(|d| self.conditions.saw(&d.tree));

        match directive {
            // A branch which is not compiled is as good as a comment.
            _ if !was_active && !splits => {
                let tagged = self.tagged(line, self.format, &[Tag::COMMENT]);
                self.pending.extend(tagged);
            }
            // If not, mark it all with the current active source format.
            None => {
                let format = self.format;
                let tagged = self.tagged(line, format, &[]);
                self.pending.extend(tagged);
            }
            // If so, handle it. Whatever follows it on the line is seen as a
            // fresh line, in what may be a new format.
            Some(Directive { tree: directive, dialect_uses }) => {
                DialectUse::append(&mut self.dialect_uses, &dialect_uses);
                let prefix = self.extract_parsed_prefix(&directive, line);
                let handled = self.handle_compiler_directive(directive.clone(), prefix);
                self.emit_as_tree(directive, handled);
            }
        }

        self.pending.pop_front()
    }

    /// Splits the line at the end of the directive. The first half is returned,
    /// the second one goes back into the source, untagged.
    fn extract_parsed_prefix(&mut self, directive: &Rc<Tree>, mut line: Vec<Data>) -> Vec<Data> {
        let Some(end) = directive.end_position() else { return line };
        let end = end.position_in_file;
        let start = line.iter().find_map(|d| d.as_token()).map(|t| t.start().position_in_file);
        if start.is_some_and(|s| end < s) {
            // Not a tree of this line. Never hand back all of the line, or
            // there would be no end to it.
            return line;
        }
        while let Some(d) = line.pop() {
            let Data::Token(t) = &d else {
                self.source.unshift(d);
                continue;
            };
            if t.start().position_in_file > end {
                self.source.unshift(d);
                continue;
            }
            // By the place of each character, not by their count: a tab padded with spaces to its stop
            // (SOURCETABSTOP of Micro Focus) is several characters in one place of the file.
            let cut = (0..t.len()).take_while(|&i| tokens::subtoken(t, i, i + 1).start().position_in_file <= end).count();
            let (head, tail) = tokens::split(t, cut);
            if let Some(tail) = tail {
                self.source.unshift(Data::Token(tail));
            }
            line.extend(head.map(Data::Token));
            break;
        }
        line
    }

    /// The tree takes the place of the directive's tokens, and takes over
    /// their tags. [`super::ProgramArea`] gives it its place on the line.
    fn emit_as_tree(&mut self, directive: Rc<Tree>, line: Vec<Data>) {
        if let Some(t) = line.iter().find_map(|d| d.as_token()) {
            let tags: Vec<Tag> = t.tags().iter().collect();
            retag(&directive, &tags);
        }
        self.pending.push_back(Data::Tree(directive));
        self.pending.extend(line.into_iter().filter(|d| d.as_token().is_none()));
    }

    fn handle_compiler_directive(&mut self, directive: Rc<Tree>, line: Vec<Data>) -> Vec<Data> {
        self.handled.push(directive.clone());
        if let Some(after) = &self.local_format_directives {
            self.local_formats = after(&directive, self.local_formats);
        }
        if let Some(after) = &self.line_end_directives {
            self.line_end_literals = after(&directive, self.line_end_literals);
        }
        if let Some(after) = &self.in_comments_directives {
            self.in_comments = after(&directive, self.in_comments);
        }
        if let Some((characters, after)) = &self.character_directives {
            characters.set(after(&directive, characters.get()));
        }

        let by_set = || directive.descendant(&["iso", "instruction", "set", "source", "format"]);
        if let Some(iso_source_format) = directive.descendant(&["iso", "instruction", "source", "format"]).or_else(by_set) {
            let value = iso_source_format.all_text().trim_matches(['"', '\'']).to_uppercase();
            return match SourceFormat::from_name(&value) {
                Some(declared) => self.source_format_directive(line, declared),
                None => self.compiler_directive(line),
            };
        }

        if let Some(mf_set) = directive.descendant(&["mf", "set"]) {
            if let Some(by) = &self.format_directives {
                return match by(&directive) {
                    Some(f) => self.source_format_directive(line, f),
                    None => self.compiler_directive(line),
                };
            }
            let mut new_format = None;
            for t in mf_set.children_named("sourceformat") {
                let raw = t.child_named("parameter").map(|p| p.all_text()).unwrap_or_default();
                // Strip the surrounding quotes.
                let chars: Vec<char> = raw.chars().collect();
                let value: String = if chars.len() >= 2 {
                    chars[1..chars.len() - 1].iter().collect::<String>().to_uppercase()
                } else {
                    String::new()
                };
                if let Some(declared) = SourceFormat::from_name(&value) {
                    new_format = Some(declared);
                }
            }
            return match new_format {
                Some(f) => self.source_format_directive(line, f),
                None => self.compiler_directive(line),
            };
        }

        if directive.has_child("listing") {
            return self.source_listing_directive(line);
        }

        self.compiler_directive(line)
    }

    fn source_format_directive(&mut self, line: Vec<Data>, new_format: SourceFormat) -> Vec<Data> {
        self.tagged(line, new_format, &[Tag::COMPILER_DIRECTIVE, Tag::SOURCE_FORMAT_DIRECTIVE])
    }

    fn compiler_directive(&mut self, line: Vec<Data>) -> Vec<Data> {
        let format = self.format;
        self.tagged(line, format, &[Tag::COMPILER_DIRECTIVE])
    }

    fn source_listing_directive(&mut self, line: Vec<Data>) -> Vec<Data> {
        let format = self.format;
        self.tagged(line, format, &[Tag::COMPILER_DIRECTIVE, Tag::SOURCE_LISTING_DIRECTIVE])
    }

    /// Tags the line's tokens with the current format (and the given tags),
    /// except for the END_OF_LINE, which gets the new format. Then switches
    /// to the new format.
    fn tagged(&mut self, data: Vec<Data>, new_format: SourceFormat, tags: &[Tag]) -> Vec<Data> {
        let current = self.format.tag();
        let line_end: &[Tag] = if self.line_end_literals { &[Tag::LINE_END_LITERALS] } else { &[] };
        let tagged = data
            .into_iter()
            .map(|d| match d {
                Data::Token(t) => {
                    if t.has_tag(Tag::END_OF_LINE) {
                        Data::Token(t.tagged(&[new_format.tag()]))
                    } else {
                        Data::Token(t.tagged(&[current]).tagged(tags).tagged(line_end))
                    }
                }
                other => other,
            })
            .collect();
        self.format = new_format;
        tagged
    }
}

/// The directive's tokens were tagged as program text for the parse. From here
/// on they are the contents of a directive.
/// Whether a CBL or PROCESS card may stand after the line (see `CompilerDirectives::cards`): after a
/// card, or a blank line where one could, and after an END PROGRAM, as a batch of programs has a card
/// before each.
fn cards_after(line: &[Data], card: bool, before: bool) -> bool {
    let words: Vec<String> = line
        .iter()
        .filter_map(|d| match d {
            Data::Token(t) => Some(t.text()),
            _ => None,
        })
        .collect::<String>()
        .split_whitespace()
        .map(|w| w.trim_end_matches('.').to_ascii_uppercase())
        .collect();
    if card {
        return true;
    }
    if words.is_empty() {
        return before;
    }
    words.windows(2).any(|w| w[0] == "END" && w[1] == "PROGRAM")
}

/// The tabs of a line, each as the index in the text of the tokens of the first character which it became, and how many it became: a
/// tab kept as it is, or the spaces of a tab padded to its stop, which all start at the place of the tab (`Position::is_tab`), also
/// where it is one space.
fn tabs_of(line: &[&TokenRef]) -> Vec<(usize, usize)> {
    let mut tabs: Vec<(usize, usize)> = Vec::new();
    let mut index = 0;
    // Where the tab of the character before was in the file.
    let mut last = None;
    for t in line {
        for (i, c) in t.text().chars().enumerate() {
            let one = tokens::subtoken(t, i, i + 1);
            let place = (c != '\t' && one.start().is_tab()).then(|| one.start().position_in_line);
            match tabs.last_mut() {
                Some(tab) if place.is_some() && place == last => tab.1 += 1,
                _ if c == '\t' || place.is_some() => tabs.push((index, 1)),
                _ => {}
            }
            last = place;
            index += 1;
        }
    }
    tabs
}

/// The characters of a line, each with its column, from 1 ([`crate::util::column_after`]): a tab which is kept takes more than one, and
/// a character of several bytes can. The spaces of a tab padded to its stop all have the column of the tab.
fn with_columns(line: &[Data]) -> Vec<(i32, char)> {
    let tokens: Vec<&TokenRef> = line.iter().filter_map(|d| d.as_token()).filter(|t| !t.has_tag(Tag::END_OF_LINE)).collect();
    if tokens.iter().all(|t| t.text().bytes().all(|b| b.is_ascii() && b != b'\t')) {
        return (1..).zip(tokens.iter().flat_map(|t| t.text().chars().collect::<Vec<_>>())).collect();
    }
    let column = |t: &TokenRef, i| tokens::subtoken(t, i, i + 1).start().column();
    tokens.iter().flat_map(|t| t.text().chars().enumerate().map(|(i, c)| (column(t, i), c)).collect::<Vec<_>>()).collect()
}

/// The column of the indicator, and the first and last one of the program text.
fn areas(format: SourceFormat) -> (i32, i32, i32) {
    match format {
        SourceFormat::FREE => (1, 1, i32::MAX),
        SourceFormat::TANDEM => (1, 2, i32::MAX),
        SourceFormat::FIXED => (7, 8, 72),
        SourceFormat::VARIABLE => (7, 8, i32::MAX),
    }
}

/// The program text of a line, without a comment line and a debugging line.
fn program_text(line: &[Data], format: SourceFormat) -> Option<Vec<char>> {
    let tokens = line.iter().filter_map(|d| d.as_token()).filter(|t| !t.has_tag(Tag::END_OF_LINE));
    let text: Vec<char> = tokens.flat_map(|t| t.text().chars().collect::<Vec<_>>()).collect();
    let (indicator, program) = match format {
        SourceFormat::FREE => (text.first().filter(|c| matches!(c, '*' | '/')), &text[..]),
        SourceFormat::TANDEM => (text.first(), text.get(1..).unwrap_or(&[])),
        SourceFormat::FIXED => (text.get(6), text.get(7..text.len().min(72)).unwrap_or(&[])),
        SourceFormat::VARIABLE => (text.get(6), text.get(7..).unwrap_or(&[])),
    };
    (!indicator.is_some_and(|c| matches!(c, '*' | '/' | 'D' | 'd'))).then(|| program.to_vec())
}

/// Where the line after this one is, as for the blocks of a precompiler, when this one was at
/// `before`: by the words `EXEC SQL`, `EXEC ORACLE`, `EXEC TOOLS`, `EXEC IAF` and `END-EXEC` of
/// its program text, not those in literals, in comment lines or after `*>`.
fn exec_after(line: &[Data], format: SourceFormat, before: Exec) -> Exec {
    let text = with_columns(line);
    let (at, first, last) = areas(format);
    let indicator = text.iter().find(|(column, _)| *column == at).map(|(_, c)| *c);
    let program: Vec<char> = text.iter().filter(|(column, _)| (first..=last).contains(column)).map(|(_, c)| *c).collect();
    if indicator.is_some_and(|c| c == '*' || c == '/') {
        return Exec { touched: before.inside, ..before };
    }
    // Whether the line has words of a block: inside one at its start, or where one starts.
    let mut exec = Exec { touched: before.inside, ..before };
    let mut i = 0;
    while i < program.len() {
        let c = program[i];
        let next = program.get(i + 1);
        // The comments of SQL, whose END-EXEC does not end the block.
        if exec.in_comment || exec.inside && c == '/' && next == Some(&'*') {
            let from = if exec.in_comment { i } else { i + 2 };
            exec.in_comment = true;
            let Some(end) = (from..program.len().saturating_sub(1)).find(|&k| program[k] == '*' && program[k + 1] == '/') else { break };
            exec.in_comment = false;
            i = end + 2;
            continue;
        }
        if exec.inside && c == '-' && next == Some(&'-') {
            break;
        }
        if c == '\'' || c == '"' {
            i += 1;
            while i < program.len() && program[i] != c {
                i += 1;
            }
            i += 1;
            continue;
        }
        if c == '*' && program.get(i + 1) == Some(&'>') {
            break;
        }
        if c.is_alphanumeric() || c == '-' || c == '_' {
            let start = i;
            while i < program.len() && (program[i].is_alphanumeric() || program[i] == '-' || program[i] == '_') {
                i += 1;
            }
            let word = program[start..i].iter().collect::<String>().to_ascii_uppercase();
            if exec.after_exec {
                exec.after_exec = false;
                exec.inside = matches!(word.as_str(), "SQL" | "ORACLE" | "TOOLS" | "IAF");
                exec.touched |= exec.inside;
            } else if !exec.inside && word == "EXEC" {
                exec.after_exec = true;
            } else if exec.inside && word == "END-EXEC" {
                exec.inside = false;
            }
            continue;
        }
        i += 1;
    }
    exec
}

/// Where a line is, as [`procedure_after`] tells.
#[derive(Clone, Default)]
struct Procedure {
    /// In a PROCEDURE DIVISION.
    inside: bool,
    /// The word which starts a sentence at the end of the line before, in capitals: a header can go on in the next line.
    word: Option<String>,
}

/// Whether the line after this one is in a PROCEDURE DIVISION, by the headers of divisions and the ends of programs, each at the start of a line or
/// behind a full stop. The areas of a line are by its columns ([`crate::util::column_after`]), as a tab which is kept takes more than one.
fn procedure_after(line: &[Data], format: SourceFormat, before: Procedure) -> Procedure {
    let text = with_columns(line);
    let (indicator, first, last) = areas(format);
    let marked = text.iter().find(|(column, _)| *column == indicator).map(|(_, c)| *c);
    // A comment line, or one which goes on with a word or literal.
    if matches!(marked, Some('*' | '/')) || marked == Some('-') && format != SourceFormat::FREE {
        return before;
    }
    // The text without what is in literals, up to a comment.
    let (mut program, mut quote) = (String::new(), None);
    for (_, c) in text.into_iter().filter(|(column, _)| (first..=last).contains(column)) {
        match quote {
            Some(q) => {
                program.push(if c == q { c } else { '_' });
                quote = quote.filter(|q| *q != c);
            }
            None => {
                program.push(c);
                quote = matches!(c, '"' | '\'').then_some(c);
            }
        }
    }
    let program = program.split("*>").next().unwrap_or_default();
    let Procedure { mut inside, mut word } = before;
    let mut starts = true;
    for w in program.split_whitespace() {
        let ends = w.ends_with('.');
        let w = w.trim_end_matches('.').to_ascii_uppercase();
        match (word.take().as_deref(), w.as_str()) {
            (Some("PROCEDURE"), "DIVISION") => inside = true,
            (Some("IDENTIFICATION" | "ID" | "ENVIRONMENT" | "DATA"), "DIVISION") | (Some("END"), "PROGRAM" | "CLASS" | "METHOD" | "FUNCTION") => inside = false,
            _ => {
                if starts && w == "PROGRAM-ID" {
                    inside = false;
                }
                word = (starts && !ends).then_some(w);
            }
        }
        starts = ends;
    }
    Procedure { inside, word }
}

fn retag(node: &Rc<Tree>, tags: &[Tag]) {
    for (i, child) in node.children().into_iter().enumerate() {
        if let Some(t) = child.token() {
            let token = t.without_tags(&[Tag::PROGRAM_TEXT_AREA]).with_tags(tags);
            node.remove_child(i);
            node.insert_child(i, Tree::new(Data::Token(token)));
        } else {
            retag(&child, tags);
        }
    }
}

impl Source for CompilerDirectives {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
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
