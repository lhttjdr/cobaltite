//! `koopa.cobol.sources.CopyInclude`: expands COPY statements.

use std::any::Any;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::ReplacementData;
use cobaltite_cobol::util::eq_ignore_case;
use cobaltite_cobol::{is_built_in, library_folders, locate_in_library, next_to_the_program, CobolProject, FirstFolder};
use cobaltite_core::data::DialectUse;
use cobaltite_core::grammar::Grammars;
use cobaltite_core::sources::{line_endings, AsReplacing, LineSplitter, ListSource, Source, StackOfSources, Unseen};
use cobaltite_core::trees::{library_include, Tree};
use cobaltite_core::{Data, Position, Replaced, Tag};

use cobaltite_cobol::sources::ReplacingPhrase;
use cobaltite_grammars::dialects::{as_directive, CopyRenaming, Dialect, Platform};

use super::includes_in_comments::{include_in_comment, IncludeInComment};
use super::old_copy::{Mark, Phrases, Sentence};
use cobaltite_cobol::sources::Places;
use super::replacing::{all_phrases_from, phrases_for_joining, refused_operand, PhrasesOf, RenameNames, Renaming};
use super::statement::{self, Block, InBlock, Line};
use super::{Problem, ProblemPlace};
use crate::tokens::columns_for;

/// [MF] ++INCLUDE in free format. The ++INCLUDE Statement gives its column (8; HRLHLHCOMP0I,
/// HETE0En8QamYlmViTKEfDA of Visual COBOL 12.0), the page of PANVALET its area (A or B; HRCDRHCDIR93,
/// J4cMXaAKOg3eOwXUuYa1dg), both terms of fixed format; neither says where it may stand in free format.
const FREE_INCLUDE: &str = "not supported: ++INCLUDE in free format, as the Language Reference gives it column 8 (HRLHLHCOMP0I; HETE0En8QamYlmViTKEfDA of Visual COBOL 12.0) and the page of PANVALET area A or B (HRCDRHCDIR93; J4cMXaAKOg3eOwXUuYa1dg of Visual COBOL 12.0), and neither tells where it stands in free format";

/// Detects COPY statements in the token stream, and replaces them by the
/// contents of the copybook (pushed onto the input [`StackOfSources`],
/// which must be upstream of this source). The COPY statement itself is
/// passed on as a [`Data::Tree`]. Any REPLACING phrases are activated for the
/// copybook's contents by means of in-band [`ReplacementData`].
pub struct CopyInclude {
    source: Box<dyn Source>,
    unseen: Unseen,
    grammars: Arc<Grammars>,
    grammar: &'static str,
    project: Rc<dyn CobolProject>,
    debugging_lines: bool,
    /// See [`Dialect::ignores_missing_libraries`](cobaltite_grammars::dialects::Dialect::ignores_missing_libraries).
    ignores_missing_libraries: bool,
    /// For the names which PREFIXING, SUFFIXING and JOINING change: whose syntax it is, and which
    /// words are reserved.
    dialect: Option<Dialect>,
    pending: VecDeque<Data>,
    handled: Vec<Rc<Tree>>,
    /// See [`CopyInclude::inclusions`].
    inclusions: Vec<Rc<Tree>>,
    /// What the statements use of the syntax of some dialects, for strict mode.
    dialect_uses: Vec<DialectUse>,
    problems: Vec<Problem>,
    /// The bytes of the copybooks which are no character of the encoding.
    bad_bytes: crate::bad_bytes::MemberBytes,
    /// Whether the warning of PANVALET with LIBRARIAN was given.
    warned_of_both: bool,
    /// Where comment-entries are.
    places: Places,
    /// Where a block of EXEC is, in which COPY can be a word of its own.
    block: Block,
    /// Micro Focus: where each COPY with REPLACING is which was done.
    with_replacing: Vec<Position>,
    /// Micro Focus: the text to replace of each of their phrases, in words, for OLDCOPY.
    operands: Vec<(Position, Vec<String>)>,
    /// Micro Focus: where each COPY with PREFIXING, SUFFIXING, JOINING or DISJOINING is which was done.
    with_other_names: Vec<Position>,
    /// Micro Focus: with OLDCOPY, what goes behind the COPY statement which was done, for the stage behind the replacements
    /// (`super::old_copy`).
    old_copy: Option<Mark>,
    /// The start of the copybook which is being read, for the same stage.
    begin: Option<Rc<RefCell<Sentence>>>,
}

impl CopyInclude {
    /// `grammar` names the grammar whose `copyStatement` rule is used (the
    /// COBOL grammar, in Java `project.getGrammar()`). `debugging_lines` tells
    /// whether the words of these count in the text to replace.
    pub fn new(
        source: Box<dyn Source>,
        grammars: Arc<Grammars>,
        grammar: &'static str,
        project: Rc<dyn CobolProject>,
        debugging_lines: bool,
    ) -> CopyInclude {
        CopyInclude {
            source,
            unseen: Unseen::default(),
            grammars,
            grammar,
            project,
            debugging_lines,
            ignores_missing_libraries: false,
            dialect: None,
            pending: VecDeque::new(),
            handled: Vec::new(),
            inclusions: Vec::new(),
            dialect_uses: Vec::new(),
            problems: Vec::new(),
            bad_bytes: Default::default(),
            warned_of_both: false,
            places: Places::default(),
            block: Default::default(),
            with_replacing: Vec::new(),
            operands: Vec::new(),
            with_other_names: Vec::new(),
            old_copy: None,
            begin: None,
        }
    }

    /// A copybook which the library does not have is looked for as if no library was named.
    pub fn ignoring_missing_libraries(self, ignores: bool) -> CopyInclude {
        CopyInclude { ignores_missing_libraries: ignores, ..self }
    }

    /// The dialect of the source, for PREFIXING, SUFFIXING and JOINING without DISJOINING.
    pub fn with_dialect(self, dialect: Option<Dialect>) -> CopyInclude {
        let mut this = CopyInclude { dialect, ..self };
        this.warn_of_both(None);
        this
    }

    /// How the COPY statement changes the names of the copybook, if it does: by PREFIXING and
    /// SUFFIXING of Micro Focus, or by JOINING without DISJOINING. `Err` tells why it cannot be done.
    fn renaming(&self, copy: &Tree, library: Option<&str>) -> Result<Option<Renaming>, String> {
        let joining = copy.child_named("joining").filter(|j| j.children_named("disjoined").is_empty());
        let prefixing = copy.child_named("prefixing");
        if joining.is_none() && prefixing.is_none() {
            return Ok(None);
        }
        let Some(dialect) = self.dialect else {
            return Err("as the dialect is not known, and so neither which words are names".into());
        };
        if let Some(prefixing) = prefixing {
            if dialect.copy_renaming() != CopyRenaming::Any {
                return Err(format!("as PREFIXING and SUFFIXING are only known for Micro Focus, not {}", dialect.title));
            }
            let (mut prefix, mut suffix, mut last) = (None, None, String::new());
            for c in prefixing.children() {
                let text = c.all_text().trim().to_string();
                if c.is_node_named("cobolWord") {
                    let to = if last == "PREFIXING" { &mut prefix } else { &mut suffix };
                    if to.replace(text.to_uppercase()).is_some() {
                        return Err(format!("as {last} is there twice"));
                    }
                } else if !text.is_empty() {
                    last = text.to_uppercase();
                }
            }
            return Ok(Some(Renaming::Prefixing { prefix: prefix.unwrap_or_default(), suffix: suffix.unwrap_or_default() }));
        }
        let joining = joining.expect("one of them is there");
        let word = joining.child_named("joined").map(|w| w.all_text().trim().to_uppercase()).unwrap_or_default();
        let is_prefix = joining.has_child("prefix");
        match dialect.copy_renaming() {
            CopyRenaming::Any => Ok(Some(Renaming::Joining { word, is_prefix, redefines_of_01: false })),
            CopyRenaming::JoiningOfDescriptors if library.is_some_and(|l| eq_ignore_case(l, "XMDLIB") || eq_ignore_case(l, "XFDLIB")) => {
                Ok(Some(Renaming::Joining { word, is_prefix, redefines_of_01: true }))
            }
            CopyRenaming::JoiningOfDescriptors => Err(format!("as {} has JOINING without DISJOINING only for XMDLIB and XFDLIB", dialect.title)),
            CopyRenaming::None => Err(format!("as {} has no JOINING", dialect.title)),
        }
    }

    /// All COPY statements which got handled, in syntax tree form.
    /// What the statements which were parsed use of the syntax of some dialects.
    pub fn dialect_uses(&self) -> &[DialectUse] {
        &self.dialect_uses
    }

    pub fn handled_directives(&self) -> &[Rc<Tree>] {
        &self.handled
    }

    /// Each COPY, `-INC` and `++INCLUDE` which was parsed, done or not ([`Tree::is_applied`]), in the order of the text. One which
    /// level 1 of LIBRARIAN or PANVALET ignores is applied and has no copybook.
    pub fn inclusions(&self) -> &[Rc<Tree>] {
        &self.inclusions
    }

    /// Problems met while expanding COPY statements (e.g. missing
    /// copybooks). Java logged these as errors; they do not count as parse
    /// errors.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// The codes of the characters of the members read which the encoding has more than one code for,
    /// and of the other files whose codes it shares ([`Self::with_codes`]).
    pub fn source_bytes(&self) -> cobaltite_core::sources::SourceBytes {
        self.bad_bytes.codes.borrow().clone()
    }

    /// Notes the codes of the members it reads in these, which the other stages of the parse share,
    /// and which its replacing phrases compare ([`crate::tokens::cobol_tokens_with_codes`]).
    pub fn with_codes(mut self, codes: crate::bad_bytes::SharedCodes) -> Self {
        self.bad_bytes.codes = codes;
        self
    }

    /// The bytes of the copybooks which are no character of the encoding, each with the token of its
    /// U+FFFD ([`crate::bad_bytes`]); each file once.
    pub fn bad_bytes(&self) -> &[(Option<cobaltite_core::TokenRef>, String)] {
        &self.bad_bytes.found
    }

    fn nxt1(&mut self) -> Option<Data> {
        loop {
            if let Some(d) = self.pending.pop_front() {
                return Some(d);
            }

            let mut line = statement::get_line(self.source.as_mut())?;

            // Pending = the line, up to the first COPY.
            self.anything_up_to_copy_becomes_pending(&mut line);

            if line.is_empty() {
                // No COPY found.
                return self.pending.pop_front();
            }

            let found = match self.block.inside {
                true => match self.block.copy_in(self.source.as_mut(), &mut line) {
                    InBlock::Statement(statement) => Some(statement),
                    InBlock::Word(alone) => {
                        self.word_of_block(&mut line, alone);
                        return self.pending.pop_front();
                    }
                },
                false => statement::get_dotted_statement(self.source.as_mut(), &mut line),
            };
            let Some(copy_statement) = found else {
                // The COPY statement could not be detected in full.
                self.pending.extend(line);
                return self.pending.pop_front();
            };

            let uses_before = self.dialect_uses.len();
            let Some(copy) =
                statement::parse_statement(&self.grammars, self.grammar, "copyStatement", &copy_statement, true, &mut self.dialect_uses)
            else {
                // Probably a malformed COPY statement (Java dropped it), or COPY INTO of Transact-SQL, which can have a password.
                let text = statement::text(&copy_statement);
                self.problems.push(Problem::of_data(format!("Could not parse {}", cobaltite_core::password::in_statement(&text)), &copy_statement));
                self.see_all(&copy_statement);
                self.pending.extend(copy_statement);
                self.unshift_all(line);
                return self.pending.pop_front();
            };

            self.inclusions.push(copy.clone());
            if self.handle_copy_statement(&copy, &mut line) {
                self.pending.push_back(Data::Tree(copy));
                self.pending.extend(self.old_copy.take().map(Data::custom));
            } else {
                // The statement goes on as program text, whose parse finds what it uses.
                self.dialect_uses.truncate(uses_before);
                self.see_all(&copy_statement);
                self.pending.extend(copy_statement);
                self.unshift_all(line);
                return self.pending.pop_front();
            }
        }
    }

    /// A statement which stays in the text.
    fn see_all(&mut self, statement: &[Data]) {
        statement.iter().filter_map(|d| d.as_token()).for_each(|t| self.block.see(t));
    }

    /// COPY at the start of the line is a word of the block which it is in: only the word is taken. Where all that follows it up to END-EXEC
    /// is one name, it may be meant as a COPY statement without its period, and that is told.
    fn word_of_block(&mut self, line: &mut Line, alone: Option<String>) {
        if let (Some(name), Some(copy)) = (alone, line.front().and_then(|d| d.as_token())) {
            let text = format!("COPY {name} before END-EXEC has no period, so it is text of the block and no COPY statement");
            self.problems.push(Problem::of_token(text, copy));
        }
        let word: Vec<Data> = line.pop_front().into_iter().collect();
        self.see_all(&word);
        self.pending.extend(word);
        self.unshift_all(std::mem::take(line));
    }

    /// The rest of a line may hold another COPY statement.
    fn unshift_all(&mut self, line: Line) {
        for d in line.into_iter().rev() {
            self.source.unshift(d);
        }
    }

    fn anything_up_to_copy_becomes_pending(&mut self, line: &mut Line) {
        // "A COPY statement shall be preceded by a space except when it is
        // the first statement in a compilation group."
        let mut can_start_copy_here = true;
        let column_8 = super::debugging::column_8_counts(self.dialect);
        // Whether a token of program text came before on this line.
        let mut text_seen = false;
        while let Some(d) = line.front() {
            if let Data::Token(t) = d {
                // In a comment-entry COPY is a part of it, but with OSVS it is processed (HRLHLHCOMP02).
                let in_comment_entry = self.dialect.is_some_and(|d| d.has_no_copy_in_comment_entries()) && self.places.in_comment_entry(t);
                if can_start_copy_here
                    && !in_comment_entry
                    && t.has_tag(Tag::PROGRAM_TEXT_AREA)
                    && eq_ignore_case(t.text(), "copy")
                    && statement::is_space(line, 1)
                {
                    return;
                }
                can_start_copy_here = statement::can_start_after(t, column_8);
                if t.has_tag(Tag::PROGRAM_TEXT_AREA) && !can_start_copy_here {
                    let t = t.clone();
                    if !text_seen {
                        self.misplaced_include(&t, line);
                    }
                    text_seen = true;
                }
            }
            let mut d = line.pop_front().unwrap();
            if let Data::Token(t) = &d {
                self.places.see(t);
                self.block.see(t);
            }
            // TRUNCCOPY, which changes the names of the COPY statements after it.
            if let (Data::Tree(t), Some(dialect)) = (&d, self.dialect) {
                if let Some(directive) = as_directive(t).filter(|_| dialect.follows_directives_in_source()) {
                    let place = t.start_position().as_ref().and_then(ProblemPlace::of);
                    self.dialect = Some(dialect.with_directives([directive]));
                    self.warn_of_both(place);
                }
            }
            let included = self.library_include(&mut d, line);
            self.pending.push_back(d);
            if included {
                return;
            }
        }
    }

    /// [MF] ++INCLUDE first on a line of program text, but not in column 8, under PANVALET: The ++INCLUDE
    /// Statement has it "begin in column 8" (HRLHLHCOMP0I; HETE0En8QamYlmViTKEfDA of Visual COBOL 12.0),
    /// the page of PANVALET "starting in Area A or Area B" (HRCDRHCDIR93; J4cMXaAKOg3eOwXUuYa1dg of 12.0).
    /// Column 8 is taken; in another column the statement is not read, and this says why. At both levels:
    /// with PANVALET"1" too the line is then no ++INCLUDE which the level ignores but text which the parse
    /// stops at. (A comment line under PANVALET"1" stays silent: read either way it ends as nothing, an
    /// ignored statement "that is, no error message is generated", or a comment.) In free format, of which
    /// these pages say nothing, any column is refused (`FREE_INCLUDE`). `first` is the first token of
    /// program text of the line, still at the front of `line`.
    fn misplaced_include(&mut self, first: &cobaltite_core::TokenRef, line: &Line) {
        if !self.dialect.and_then(|d| d.directives_of_libraries()).is_some_and(|w| w.panvalet.is_some()) {
            return;
        }
        let token = |i: usize| match line.get(i) {
            Some(Data::Token(t)) => Some(t.text().to_string()),
            _ => None,
        };
        let column = first.start().column();
        if !(column != 8
            && first.text() == "+"
            && token(1).as_deref() == Some("+")
            && token(2).as_deref() == Some("INCLUDE")
            && statement::is_space(line, 3))
        {
            return;
        }
        let place = ProblemPlace::of(first.start());
        if first.has_tag(Tag::FREE) {
            self.problems.push(Problem::new(FREE_INCLUDE, place));
        } else {
            self.problems.push(Problem::new(format!(
                "not supported: ++INCLUDE in column {column}, as the Language Reference has it begin in column 8 (HRLHLHCOMP0I; HETE0En8QamYlmViTKEfDA of Visual COBOL 12.0) and the page of PANVALET in area A or B (HRCDRHCDIR93; J4cMXaAKOg3eOwXUuYa1dg of Visual COBOL 12.0)"
            ), place));
        }
    }

    /// -INC of LIBRARIAN and ++INCLUDE of PANVALET of Micro Focus, "used to include all of the data
    /// records of one source file in another source file at compilation time" (HRLHLHCOMP0G to 0I):
    /// the file goes where the statement is, after it, as for COPY; the rest of the line is a comment.
    /// Level 1 of the directives ignores them, without an error (HRCDRHCDIR8W, 93): the statement is
    /// then applied, as it says nothing more. With PANVALET-INCLUDES-IN-COMMENTS, the default, ++INCLUDE
    /// in a comment line is done too (GUID-5E14B067): the comment becomes such a directive. One which is
    /// not applied leaves the program incomplete, which the semantics refuse, as for a COPY statement
    /// without its copybook; without its directive Micro Focus does not recognise it and gives an error
    /// (HRCDRHCDIR8W, 93). Whether the file was put on the input stack, after the rest of the line.
    fn library_include(&mut self, d: &mut Data, line: &mut Line) -> bool {
        let Some(dialect) = self.dialect else { return false };
        let Some(w) = dialect.directives_of_libraries() else { return false };
        let (statement, replaced) = match &*d {
            Data::Tree(t) => {
                let Some(directive) = as_directive(t) else { return false };
                // BASIS, INSERT and DELETE which the BASIS mechanism did not take (crate::preprocessing::basis):
                // the options refuse them too.
                if let Some(s) = ["basis", "insert", "delete"].iter().find_map(|n| directive.descendant(&["ibm", n])) {
                    let text = s.all_text();
                    self.problems.push(Problem::of_tree(basis_not_taken(text.trim(), dialect), t));
                    return false;
                }
                let Some(statement) = library_include(&directive) else { return false };
                let Some(replaced) = replaced(&statement) else { return false };
                (statement, replaced)
            }
            // A comment line with ++INCLUDE.
            Data::Token(t) => {
                let t = t.clone();
                let Some(IncludeInComment { directive, include, column }) = include_in_comment(d, &w) else { return false };
                *d = Data::Tree(directive);
                if column != 8 {
                    self.inclusions.push(include);
                    self.problems.push(Problem::new(format!(
                        "not supported: ++INCLUDE in column {column} of a comment line, as the Language Reference has it begin in column 8 (HRLHLHCOMP0I; HETE0En8QamYlmViTKEfDA of Visual COBOL 12.0) and the page of PANVALET in area A or B (HRCDRHCDIR93; J4cMXaAKOg3eOwXUuYa1dg of Visual COBOL 12.0)"
                    ), ProblemPlace::of(t.start())));
                    return false;
                }
                (include, Replaced::new(t.start().clone(), t.end().clone(), t.replaced().cloned()))
            }
            _ => return false,
        };
        let text = statement.all_text();
        let text = text.trim();
        let at = || ProblemPlace::of(&replaced.start);
        let (keyword, level) = if text.get(..1) == Some("-") { ("-INC", w.librarian) } else { ("++INCLUDE", w.panvalet) };
        self.inclusions.push(statement.clone());
        match level {
            None => {
                let directive = if keyword == "-INC" { "LIBRARIAN (HRCDRHCDIR8W)" } else { "PANVALET (HRCDRHCDIR93)" };
                self.problems.push(Problem::new(format!("{text} is not included: Micro Focus takes {keyword} only with {directive}"), at()));
                return false;
            }
            Some(1) => {
                statement.set_applied();
                return false;
            }
            Some(_) => {}
        }
        if keyword == "++INCLUDE" && statement.start_token().is_some_and(|t| t.has_tag(Tag::FREE)) {
            self.problems.push(Problem::new(FREE_INCLUDE, at()));
            return false;
        }
        // "It must, in its entirety, be contained on a single line and must be in upper case": the name,
        // up to the first space, and any other text "is treated as a comment" (HRLHLHCOMP0H, 0I).
        let Some(rest) = text.get(keyword.len()..).filter(|_| text.starts_with(keyword)) else {
            self.problems.push(Problem::new(format!("not supported: {text}, as Micro Focus has {keyword} in upper case (HRLHLHCOMP0H, 0I)"), at()));
            return false;
        };
        let mut name = rest.split_whitespace().next().unwrap_or_default().to_string();
        if name.is_empty() {
            self.problems.push(Problem::new(format!("{keyword} without the name of a file"), at()));
            return false;
        }
        if w.inc_format_mainframe {
            self.problems.push(Problem::new(format!(
                "not supported: {keyword} {name} with INC-FORMAT\"MAINFRAME\", as its page tells only that a period is then part of a superset.subset name, not which file that is (GUID-EDF17D22)"
            ), at()));
            return false;
        }
        // TRUNCINC cuts the names of ++INCLUDE, by default to 10 characters (HRCDRHCDIRCC). Its page does not
        // tell whether an extension, which INC-FORMAT"PC" takes a period for (GUID-EDF17D22), is cut too.
        if let Some(length) = w.inc_names.filter(|_| keyword == "++INCLUDE") {
            if let Some((cut, _)) = name.char_indices().nth(usize::from(length)) {
                if name.contains('.') {
                    self.problems.push(Problem::new(format!(
                        "not supported: ++INCLUDE {name}, longer than TRUNCINC\"{length}\" with an extension, as the page of TRUNCINC does not tell whether the extension is cut (HRCDRHCDIRCC)"
                    ), at()));
                    return false;
                }
                name.truncate(cut);
            }
        }
        let explicit = self.project.explicit_copybook_extensions().to_vec();
        let extensions = dialect.library_include_extensions(&name, &explicit);
        let file = self.current_file();
        let later = dialect.copy_later(self.project.cobcpy());
        let first = dialect.copy_first_folder();
        let found = match self.project.locate_copybook_in_order(&name, None, file.as_deref(), first, &extensions, &later) {
            Ok(Some(found)) => found,
            Ok(None) => {
                let hint = self.next_to_the_program(&name, None, file.as_deref(), first, &extensions).unwrap_or_default();
                self.problems.push(Problem::new(format!("Missing copybook {name} of {keyword}{hint}"), at()));
                return false;
            }
            Err(why) => {
                self.problems.push(Problem::new(format!("{keyword} {name}: {why}"), at()));
                return false;
            }
        };
        if is_expanded_at(&replaced.start, replaced.context.clone(), &found) {
            self.problems.push(Problem::new(format!("Recursive inclusion of copybook {}", found.display()), at()));
            return false;
        }
        let text = match self.bad_bytes.read(&found, !dialect.keeps_ctrl_z(), &self.project, self.dialect) {
            Ok(text) => text,
            Err(why) => {
                self.problems.push(Problem::new(not_read("copybook", &found, &why), at()));
                return false;
            }
        };
        let columns = columns_for(&self.project, Some(&found), self.dialect);
        statement::before_copybook(self.source.as_mut(), line);
        let Some(stack) = self.input_stack() else { return false };
        if !line.is_empty() {
            stack.push(Box::new(ListSource::new(line.drain(..))));
        }
        let splitter = LineSplitter::for_file(&found, &text, line_endings::choices()).with_column_rule(columns);
        stack.push(Box::new(AsReplacing::new(Box::new(splitter), replaced)));
        statement.set_applied();
        statement.set_copybook(&found);
        self.handled.push(statement);
        true
    }

    /// PANVALET and LIBRARIAN together: "the compiled program is not compatible with the mainframe",
    /// a warning (HRCDRHCDIR93 of Visual COBOL 11.0; COBCH1155), once.
    fn warn_of_both(&mut self, place: Option<ProblemPlace>) {
        let Some(w) = self.dialect.and_then(|d| d.directives_of_libraries()) else { return };
        if w.librarian.is_some() && w.panvalet.is_some() && !self.warned_of_both {
            self.warned_of_both = true;
            self.problems.push(Problem::new("PANVALET and LIBRARIAN together: the compiled program is not compatible with the mainframe (HRCDRHCDIR93, COBCH1155)", place));
        }
    }

    fn input_stack(&mut self) -> Option<&mut StackOfSources> {
        self.source.find_source::<StackOfSources>()
    }

    /// The file being read, as found by the first [`LineSplitter`] on the
    /// input stack (bottom first, as in Java).
    fn current_file(&mut self) -> Option<PathBuf> {
        let stack = self.input_stack()?;
        let stack: &mut dyn Source = stack;
        stack.find_source::<LineSplitter>().and_then(|s| s.file().map(|f| f.to_path_buf()))
    }

    /// Where the dialect does not look next to the program but a file of the name is there: the
    /// folders which were looked in, why that file is not taken, and how to get it.
    fn next_to_the_program(
        &self,
        text_name: &str,
        library_name: Option<&str>,
        file: Option<&Path>,
        first: FirstFolder,
        extensions: &cobaltite_cobol::Extensions,
    ) -> Option<String> {
        if first == FirstFolder::OfSource {
            return None;
        }
        let beside = self.project.locate_copybook_in_order(text_name, library_name, file, FirstFolder::OfSource, extensions, &Default::default()).ok()??;
        if beside.parent() != file.and_then(Path::parent) {
            return None;
        }
        let working = self.project.working_folder();
        let paths = self.project.copybook_paths().unwrap_or_default();
        Some(next_to_the_program(&beside, first, working.as_deref(), paths, self.dialect?.working_folder_why(false)))
    }

    /// Where a COPY with REPLACING is whose copybook has this statement, also through other copybooks.
    fn copied_with_replacing(&self, copy: &Tree) -> Option<String> {
        Self::copied_by_one_of(&self.with_replacing, copy)
    }

    /// Where the COPY statement is, of those at these places, whose copybook has this statement, also through other copybooks.
    fn copied_by_one_of(places: &[Position], copy: &Tree) -> Option<String> {
        let mut context = copy.start_token().and_then(|t| t.replaced().cloned());
        while let Some(outer) = context {
            let p = &outer.start;
            let is_same = |q: &Position| (q.resource_name(), q.linenumber, q.position_in_line) == (p.resource_name(), p.linenumber, p.position_in_line);
            if places.iter().any(is_same) {
                return Some(match p.resource_name() {
                    Some(file) => format!("{file} line {}", p.linenumber),
                    None => format!("line {}", p.linenumber),
                });
            }
            context = outer.context.clone();
        }
        None
    }

    fn handle_copy_statement(&mut self, copy: &Rc<Tree>, line: &mut Line) -> bool {
        let at = || copy.start_position().as_ref().and_then(ProblemPlace::of);
        let Some(mut text_name) = statement::all_text_of(copy, "textName") else { return false };
        let name_as_written = text_name.clone();
        // TRUNCCOPY cuts the name to its length (HRCDRHCDIR9A).
        if let Some(length) = self.dialect.and_then(|d| d.word_directives.copy_names) {
            let length = usize::from(length);
            if text_name.starts_with(['"', '\'']) {
                if text_name.chars().count() > length + 2 {
                    self.problems.push(Problem::new(format!(
                        "not supported: COPY {text_name} with TRUNCCOPY, as the manual does not tell whether a literal, with its folder and extension, is cut"
                    ), at()));
                    return false;
                }
            } else if let Some((cut, _)) = text_name.char_indices().nth(length) {
                text_name.truncate(cut);
            }
        }
        let library_name = statement::all_text_of(copy, "libraryName");
        // FOLD-COPY-NAME of Micro Focus: the text and library names, words or literals, are
        // converted to that case before the copybook is looked for (HRCDRHCDIR3G); without it words
        // are, to upper case (HRLHLHCOMP02). IBM folds the text name if it is a word, takes it from an environment variable of its name, and has
        // its own order of extensions (see `Dialect::copy_lookup`). The messages keep the names as
        // written.
        let fold = |name: &str| self.dialect.map_or_else(|| name.to_string(), |d| d.fold_copy_name(name));
        let explicit = self.project.explicit_copybook_extensions().to_vec();
        let (lookup_name, extensions) = match self.dialect {
            Some(d) => d.copy_lookup(&text_name, &explicit),
            None => (text_name.clone(), Default::default()),
        };
        let lookup_library = library_name.as_deref().map(fold);
        // Why a file in other letters is not found where names match in their case.
        let folded = match self.dialect {
            Some(d) if d.folds_words_of_copy() && d.platform != Some(Platform::Windows) && (lookup_name != text_name || lookup_library != library_name) => {
                let library = lookup_library.as_deref().map(|l| format!(" in {l}")).unwrap_or_default();
                format!("; looked for as {lookup_name}{library}, as names without quotation marks are converted to upper case with NOFOLDCOPYNAME, the default (HRLHLHCOMP02). For files in lower case set FOLDCOPYNAME\"LOWER\"; or write the name in quotation marks, in the letters of the file")
            }
            _ => String::new(),
        };
        // Which extensions were tried where COPYEXT, which only Micro Focus has, is set (HRCDRHCDIR27), as DIALECT sets it without a word of the user: "MF" to
        // "cbl,CPY," (HRCDRHCDIRB7). A name with an extension is looked for with none of them.
        let tried = match self.dialect.and_then(|d| d.word_directives.copy_extensions) {
            Some(list) if Path::new(&lookup_name).extension().is_none() => format!("; tried with the extensions of COPYEXT\"{list}\", which DIALECT can set too"),
            _ => String::new(),
        };
        // Formats 2 to 4 of Micro Focus have no dialect icon (HRLHLHCOMP02 of Visual COBOL 7.0, in
        // English, and 11.0), so they are there where their words are reserved: from MF"13" of the
        // products whose table has them (HRLHLHARES01U005), not with NOMF.
        if let Some(why) = self.dialect.filter(Dialect::copy_needs_reserved_words).and_then(|d| unreserved_copy_word(&d, copy)) {
            self.problems.push(Problem::new(format!("COPY {text_name}: {why}"), at()));
            return false;
        }
        // Left out where it cannot be done, so that the program is known to be incomplete.
        let renaming = match self.renaming(copy, library_name.as_deref()) {
            Ok(renaming) => renaming,
            Err(why) => {
                self.problems.push(Problem::new(format!("not supported: the names of COPY {text_name}, {why}"), at()));
                return false;
            }
        };

        let instructions = statement::replacement_instructions(copy);
        if let Some(why) = self.dialect.and_then(|d| d.operand_rules()).and_then(|rules| refused_operand(&instructions, PhrasesOf::Copy, rules)) {
            self.problems.push(Problem::new(format!("not supported: COPY {text_name} REPLACING {why}"), at()));
            return false;
        }
        if self.dialect.is_some_and(|d| d.has_one_replacing()) && !instructions.is_empty() {
            if let Some(outer) = self.copied_with_replacing(copy) {
                self.problems.push(Problem::new(format!(
                    "not supported: COPY {text_name} REPLACING in a copybook of a COPY with REPLACING, {outer}: \"One of the COPY statements in this structure may include the REPLACING phrase\" (HRLHLHCOMP02)"
                ), at()));
                return false;
            }
        }

        let file = self.current_file();
        // The folder of the main source or the current one, by the dialect.
        let first = self.dialect.map_or_else(Default::default, |d| d.copy_first_folder());
        // COBCPY, or COPYPATH in its place, and where the copybook paths come, by the dialect and its version.
        let later = self.dialect.map_or_else(Default::default, |d| d.copy_later(self.project.cobcpy()));
        // IBM: the folders of the library from its environment variable, or its literal.
        let in_library = match &library_name {
            Some(library) if self.dialect.is_some_and(|d| d.copy_library_from_environment()) => {
                match library_folders(library, self.project.working_folder().as_deref()) {
                    Ok(folders) => Some(folders),
                    Err(why) => {
                        self.problems.push(Problem::new(format!("COPY {text_name}, library {library}: {why}"), at()));
                        return false;
                    }
                }
            }
            _ => None,
        };
        let locate = |library: Option<&str>| match (&in_library, library) {
            (Some(folders), Some(_)) => locate_in_library(&lookup_name, file.as_deref(), folders, &extensions),
            _ => self.project.locate_copybook_in_order(&lookup_name, library, file.as_deref(), first, &extensions, &later),
        };
        let mut found = locate(lookup_library.as_deref());
        if matches!(found, Ok(None)) && self.ignores_missing_libraries {
            if let Some(library) = &library_name {
                found = locate(None);
                if matches!(found, Ok(Some(_))) {
                    self.problems.push(Problem::new(format!("Copybook {text_name} not found in library {library}, which is ignored"), at()));
                }
            }
        }
        let found = match found {
            Ok(found) => found,
            Err(why) => {
                self.problems.push(Problem::new(format!("COPY {text_name}: {why}{folded}"), at()));
                return false;
            }
        };
        // Not for a library: its folders are those which are looked in.
        let beside = || in_library.is_none().then(|| self.next_to_the_program(&lookup_name, lookup_library.as_deref(), file.as_deref(), first, &extensions)).flatten();
        let Some(copybook) = found else {
            let hint = beside().unwrap_or_default();
            let library = library_name.as_deref().map(|l| format!(" in {l}")).unwrap_or_default();
            self.problems.push(Problem::new(format!("Missing copybook {text_name}{library}{folded}{tried}{hint}"), at()));
            return false;
        };
        // A built-in one stands in for that of the project, which the dialect does not look for there.
        if is_built_in(&copybook) {
            if let Some(hint) = beside() {
                self.problems.push(Problem::new(format!("Copybook {text_name}: the built-in {} is taken{hint}", copybook.display()), at()));
            }
        }

        if is_being_expanded(copy, &copybook) {
            // It would never end.
            self.problems.push(Problem::new(format!("Recursive inclusion of copybook {}", copybook.display()), at()));
            return false;
        }

        // [Fujitsu] ENCODING names the encoding of the descriptor (COPY, format 3, p. 430 of
        // NetCOBOL V12.2), which is not read so.
        if copy.has_child("encoding") {
            self.problems.push(Problem::new(format!("not supported: ENCODING of COPY {text_name}, the encoding of the descriptor"), at()));
            return false;
        }

        let cuts_ctrl_z = !self.dialect.is_some_and(|d| d.keeps_ctrl_z());
        let text = match self.bad_bytes.read(&copybook, cuts_ctrl_z, &self.project, self.dialect) {
            Ok(text) => text,
            Err(why) => {
                self.problems.push(Problem::new(not_read("copybook", &copybook, &why), at()));
                return false;
            }
        };

        // The page of PREFIXING also names "アドレス名" (HRLHLHCOMP02 of Visual COBOL 11.0; "address name" in the
        // English one of 7.0). The format is that of Hitachi, where an address name is a user-defined word which the
        // ADDRESSED clause of a data description entry defines (15.2.1 and 15.3.1 of COBOL2002 言語 拡張仕様編,
        // 3021-3-605-60, pp. 308-309). Micro Focus has no ADDRESSED clause (no page of its manuals has it, and the
        // grammar takes it only for Hitachi), so a copybook of its programs has no address names to change: ADDRESS
        // OF names a data item, which the rules above cover.

        // Any REPLACING instructions which need to be activated.
        let replacements = match (renaming, copy.child_named("joining")) {
            (Some(how), _) => {
                let dialect = self.dialect.expect("the renaming needs one");
                let reserves = Box::new(move |w: &str| dialect.reserves(w) != Some(false));
                let phrase: Rc<dyn ReplacingPhrase> = Rc::new(RenameNames::new(how, reserves, dialect.has_text_words_of_micro_focus()));
                Some(Rc::new(vec![phrase]))
            }
            // [Fujitsu] One group of DISJOINING and JOINING after another (p. 430 of V12.2).
            (None, Some(_)) => {
                let all: Vec<_> = copy.children_named("joining").iter().filter_map(|j| phrases_for_joining(j, &self.bad_bytes.codes, self.dialect.is_some_and(|d| d.has_text_words_of_micro_focus()))).flat_map(|p| p.iter().cloned().collect::<Vec<_>>()).collect();
                (!all.is_empty()).then(|| Rc::new(all))
            }
            (None, None) if instructions.is_empty() => None,
            (None, None) => Some(all_phrases_from(&instructions, self.debugging_lines, &self.bad_bytes.codes, self.dialect.is_some_and(|d| d.has_text_words_of_micro_focus()))),
        };

        let Some(replaced) = replaced(copy) else { return false };

        let columns = columns_for(&self.project, Some(&copybook), self.dialect);
        let has_old_copy = self.dialect.is_some_and(|d| d.has_old_copy());
        let has_other_names = copy.has_child("prefixing") || copy.has_child("joining");
        let old_copy = has_old_copy.then(|| {
            let replacing = !instructions.is_empty() || self.copied_with_replacing(copy).is_some();
            let around = self.operands.iter().filter(|(at, _)| Self::copied_by_one_of(std::slice::from_ref(at), copy).is_some());
            Phrases {
                replacing,
                operands: instructions.iter().map(operand_words).chain(around.map(|(_, words)| words.clone())).collect(),
                other_names: has_other_names || Self::copied_by_one_of(&self.with_other_names, copy).is_some(),
            }
        });
        statement::before_copybook(self.source.as_mut(), line);
        let Some(stack) = self.input_stack() else { return false };

        // Sources are pushed in reverse order: the rest of the line, the end
        // of the replacements, the copybook, the start of the replacements.
        if !line.is_empty() {
            stack.push(Box::new(ListSource::new(line.drain(..))));
        }
        if let Some(r) = &replacements {
            stack.push(Box::new(ListSource::new([Data::from(ReplacementData::new(false, false, r.clone()))])));
        }
        if old_copy.is_some() {
            stack.push(Box::new(ListSource::new([Data::custom(Mark::End)])));
        }
        let splitter = LineSplitter::for_file(&copybook, &text, line_endings::choices()).with_column_rule(columns);
        stack.push(Box::new(AsReplacing::new(Box::new(splitter), replaced)));
        if let Some(r) = &replacements {
            stack.push(Box::new(ListSource::new([Data::from(ReplacementData::new(true, false, r.clone()))])));
        }

        if !instructions.is_empty() {
            self.with_replacing.extend(copy.start_position());
            self.operands.extend(copy.start_position().into_iter().flat_map(|at| instructions.iter().map(move |i| (at.clone(), operand_words(i)))));
        }
        if has_other_names {
            self.with_other_names.extend(copy.start_position());
        }
        // Not on the stack: a directive on the first line of the copybook would come before it.
        self.old_copy = old_copy.map(|phrases| Mark::Start {
            name: name_as_written,
            place: copy.start_position().map(|p| p.to_string()).unwrap_or_default(),
            phrases,
            begin: Default::default(),
        });
        copy.set_applied();
        copy.set_copybook(&copybook);
        self.handled.push(copy.clone());
        true
    }
}

/// The words of the text to replace of a phrase of REPLACING, without a period at the end of one.
fn operand_words(instruction: &Rc<Tree>) -> Vec<String> {
    let operand = instruction.child_named("replacementOperand").map(|o| o.program_text()).unwrap_or_default();
    operand.trim().trim_matches('=').split_whitespace().map(|w| w.trim_end_matches('.').to_string()).filter(|w| !w.is_empty()).collect()
}

/// Why the dialect, with its directives, cannot have the phrase of the COPY statement: one of
/// PREFIXING, SUFFIXING, JOINING and DISJOINING which it does not reserve.
fn unreserved_copy_word(dialect: &Dialect, copy: &Tree) -> Option<String> {
    let names = ["cobolWord", "disjoined", "joined", "prefix", "suffix"];
    let words = ["prefixing", "joining"].into_iter().flat_map(|n| copy.children_named(n)).flat_map(|p| {
        p.children()
            .iter()
            .filter(|c| !names.iter().any(|n| c.is_node_named(n)))
            .map(|c| c.all_text().trim().to_uppercase())
            .filter(|w| matches!(w.as_str(), "PREFIXING" | "SUFFIXING" | "JOINING" | "DISJOINING"))
            .collect::<Vec<_>>()
    });
    let word = words.into_iter().find(|w| dialect.reserves(w) == Some(false))?;
    let with = dialect.word_directives.to_string();
    let with = if with.is_empty() { String::new() } else { format!(" with {with}") };
    Some(format!("{word} is no reserved word of {}{with}, so COPY cannot have it", dialect.full_title()))
}

/// [MF] Why BASIS, INSERT or DELETE (`text`) in the program read is not taken: the BASIS mechanism, which edits the
/// subject program by them, takes them only as lines of the edit control file, the file compiled, whose first line is
/// BASIS (HRLHLHCOMP0C, 0D), with PREPROCESS(BASIS) from 5.0 on (VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0;
/// HRLHLHCOMP0C of 5.0 to 11.0). Before 5.0 (MFLEVEL below 20) no page names the directive which turns it on: the point
/// UDI069, refused by default, as at 5.0 with `unguaranteed` (T0484).
fn basis_not_taken(text: &str, dialect: Dialect) -> String {
    use cobaltite_rules::unspecified::{registry, Decision, Policy};
    if dialect.word_directives.basis {
        return format!("not supported: {text}, as BASIS, INSERT and DELETE are statements of the edit control file, the file compiled with PREPROCESS(BASIS) from outside it, whose first line is the BASIS statement (HRLHLHCOMP0C, HRLHLHCOMP0D; vTyNVv4vLDFqVfCDM8LkGA of Visual COBOL 12.0)");
    }
    let needs = format!("{text}, as the BASIS mechanism needs PREPROCESS(BASIS) or P(BASIS) from outside the source (VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0; HRLHLHCOMP0C of 5.0 to 11.0)");
    match dialect.level_without_basis_directive() {
        None => format!("not supported: {needs}"),
        Some(level) => match registry().decide("UDI069", &Policy::all(dialect.basis_levels.of("UDI069"))) {
            Decision::Refuse(r) => format!("not supported: {}", r.with(&format!("{text}, the BASIS mechanism at MFLEVEL {level}, before 5.0"))),
            Decision::Accept { notice, .. } => format!("not supported: {needs}, which is taken at MFLEVEL {level} too: {}", notice.text),
        },
    }
}

/// The problem of a member (`what`: "copybook", "SQL include file") which was found but not read, with the
/// reader's own reason. A refusal of the reader stays one ("not supported: ..."), so that the program is known
/// to be refused and why, as a member which begins with the byte order mark of UTF-16 under another encoding
/// (GUID-8D8BB85B); any other error is told with its message.
pub(crate) fn not_read(what: &str, file: &Path, why: &std::io::Error) -> String {
    let why = why.to_string();
    match why.strip_prefix("not supported: ") {
        Some(reason) => format!("not supported: {what} {}: {reason}", file.display()),
        None => format!("IOException while opening {what} {}: {why}", file.display()),
    }
}

/// Whether the statement is in this file, or in something which the file
/// includes.
pub(crate) fn is_being_expanded(statement: &Tree, file: &Path) -> bool {
    let Some(start) = statement.start_position() else { return false };
    is_expanded_at(&start, statement.start_token().and_then(|t| t.replaced().cloned()), file)
}

/// The same for what starts here, in this context.
fn is_expanded_at(start: &Position, context: Option<Rc<Replaced>>, file: &Path) -> bool {
    let same = |p: &Position| {
        p.resource_name().is_some_and(|r| {
            let other = Path::new(r);
            other == file || matches!((other.canonicalize(), file.canonicalize()), (Ok(a), Ok(b)) if a == b)
        })
    };
    if same(start) {
        return true;
    }
    let mut context = context;
    while let Some(r) = context {
        if same(&r.start) {
            return true;
        }
        context = r.context.clone();
    }
    false
}

/// The replaced range for text which replaces a statement.
pub(crate) fn replaced(statement: &Tree) -> Option<Rc<Replaced>> {
    let start = statement.start_position()?;
    let end = statement.end_position()?;
    let context = statement.start_token().and_then(|t| t.replaced().cloned());
    Some(Replaced::new(start, end, context))
}

impl Source for CopyInclude {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => {
                let d = self.nxt1()?;
                // How the copybook begins, before its replacements.
                match d.as_custom::<Mark>() {
                    Some(Mark::Start { begin, .. }) => self.begin = Some(begin.clone()),
                    Some(Mark::End) => self.begin = None,
                    None => {}
                }
                if self.begin.as_ref().is_some_and(|b| b.borrow_mut().begins_with(&d)) {
                    self.begin = None;
                }
                Some(d)
            }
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
