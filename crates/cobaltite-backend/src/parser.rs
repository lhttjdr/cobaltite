//! The one place where COBOL text is turned into a parse.
//!
//! Everything else in this crate works on a [`ParseOutcome`], so swapping
//! the parsing strategy only means providing another [`Parser`].
//!
//! [`GrammarParser`] parses without preprocessing; [`PreprocessingParser`]
//! wraps the full `cobaltite_parser::CobolParser` (COPY, REPLACE, SQL INCLUDE).
//! Tokens coming from copybooks are handled in `crate::convert`.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::{CompilerDirectives, ContinuationOfLines, DebuggingMode, DebuggingReach, InlineComments, LOCCount, ProgramArea, SourceCharacters, SqlComments};
use cobaltite_cobol::files::CobolFiles;
use cobaltite_cobol::sources::conditional_compilation::{first_which_parses, Branches, Platforms, Read};
use cobaltite_cobol::{column_rule, SourceFormat, TabStops};
use cobaltite_core::data::{Data, Position, Report, TokenRef};
use cobaltite_core::grammar::{Gid, Grammars};
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::{EndingHyphens, LineEnding, LineSplitter, Source, TokenSeparator};
use cobaltite_core::targets::{Target, TokenTracker};
use cobaltite_core::trees::{Inclusions, Tree, TreeBuilder};
use cobaltite_grammars::dialects::{CodeTarget, Dialect};
use cobaltite_parser::preprocessing::debugging;
use cobaltite_parser::KeptParse;

/// How to parse one file.
#[derive(Clone, Debug)]
pub struct ParseOptions {
    pub format: SourceFormat,
    /// Parse as a copybook (`copybook` rule) rather than a compilation group.
    pub copybook: bool,
    pub tab_length: i32,
    pub tab_stops: TabStops,
    pub line_endings: Vec<LineEnding>,
    pub sticky_line_endings: bool,
    /// Requested preprocessing (COPY/REPLACE/SQL INCLUDE), handled by
    /// [`PreprocessingParser`].
    pub preprocessing: bool,
    pub copybook_paths: Vec<PathBuf>,
    /// See [`cobaltite_parser::ParserConfig::working_folder`].
    pub working_folder: Option<PathBuf>,
    /// Extensions which make a file a copybook, also when looking one up.
    pub copybook_extensions: Vec<String>,
    /// See [`cobaltite_parser::ParserConfig::copy_extensions_first`].
    pub copy_extensions_first: Vec<String>,
    /// Warn about what this dialect does not have.
    pub strict: Option<Dialect>,
    /// The dialect of the file, see [`Dialect::names`].
    pub dialect: Option<Dialect>,
    /// See [`cobaltite_parser::ParserConfig::executing`].
    pub executing: bool,
    /// See [`cobaltite_parser::ParserConfig::debugging_mode`].
    pub debugging_mode: bool,
    /// See [`cobaltite_parser::ParserConfig::platforms`].
    pub platforms: Platforms,
    /// The symbols which are defined from outside the source: those of DEFINE= of Pro*COBOL (Pro*COBOL Programmer's Guide 10.2,
    /// 14-14), for EXEC ORACLE IFDEF and IFNDEF.
    pub symbols: Vec<String>,
    /// The folders of INCLUDE= of Pro*COBOL by level, for EXEC SQL INCLUDE: see
    /// [`cobaltite_parser::ParserConfig::sql_include_folders`].
    pub sql_include_folders: Vec<Vec<PathBuf>>,
    /// See [`cobaltite_parser::ParserConfig::cobcpy`].
    pub cobcpy: Vec<PathBuf>,
    /// See [`cobaltite_parser::ParserConfig::target`].
    pub target: CodeTarget,
    /// What reading the text found of its bytes ([`cobaltite_core::util::read_source_file_checked`]): those which
    /// were no character of the encoding, told as [`cobaltite_parser::bad_bytes`] tells them, and the codes of the
    /// characters with more than one ([`ParseOutcome::source_bytes`]). `None` for text not read from the file.
    pub read: Option<cobaltite_core::util::ReadBytes>,
}

/// Lines of code, as counted by `LOCCount`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loc {
    pub lines: usize,
    pub code: usize,
    pub comments: usize,
}

/// What a [`Parser`] produces.
#[derive(Default)]
pub struct ParseOutcome {
    /// Whether the whole input was accepted (Java `ParseResults.isValidInput`).
    pub accepted: bool,
    /// The syntax tree, if the parse was accepted.
    pub tree: Option<Rc<Tree>>,
    /// See [`cobaltite_parser::ParseResults::is_only_part`].
    pub is_only_part: bool,
    /// Every token which came out of the token pipeline, in stream order
    /// (Java `TokenTracker`, including the tokens after the end of the parse).
    /// Tree leaves share these tokens (same `Rc`).
    pub tokens: Vec<TokenRef>,
    /// The directives, and COPY and REPLACE statements between these tokens
    /// (see [`TokenTracker::trees`]).
    pub token_trees: Vec<(usize, Rc<Tree>)>,
    pub errors: Vec<(Option<TokenRef>, String)>,
    pub warnings: Vec<(Option<TokenRef>, String)>,
    /// The problems of preprocessing with where each is ([`cobaltite_parser::ParseResults::preprocessing`]);
    /// their texts are in `warnings` too.
    pub preprocessing: Vec<cobaltite_parser::Problem>,
    /// See [`cobaltite_parser::ParseResults::inclusions`].
    pub inclusions: Inclusions,
    /// The errors and warnings of the parser as `check --json` names them, without those of preprocessing and those
    /// of bytes which are no character: for the graph of `analyze`.
    pub told: Vec<Told>,
    pub loc: Loc,
    /// See [`cobaltite_parser::ParseResults::source_bytes`].
    pub source_bytes: cobaltite_core::sources::SourceBytes,
}

/// A message of the parser as `check --json` names it (docs/using/json.md, "Diagnostics").
#[derive(Clone, Debug)]
pub struct Told {
    pub severity: cobaltite_api::Severity,
    pub kind: &'static str,
    /// One of [`cobaltite_semantics::ids`].
    pub id: &'static str,
    pub text: String,
    /// Where it is; `None` where only the file is known.
    pub token: Option<TokenRef>,
}

/// What `check` tells of the messages; `strict` are those of strict mode which it counts as problems.
fn told(errors: &[cobaltite_parser::Message], warnings: &[cobaltite_parser::Message], strict: &[(TokenRef, String)]) -> Vec<Told> {
    use cobaltite_api::Severity;
    use cobaltite_semantics::ids;
    let one = |m: &cobaltite_parser::Message, severity, kind, id| Told { severity, kind, id, text: m.full_text(), token: m.token.clone() };
    let is_strict = |m: &cobaltite_parser::Message| m.token.as_ref().is_some_and(|t| strict.iter().any(|(s, text)| Rc::ptr_eq(s, t) && *text == m.text));
    let is_other = |m: &&cobaltite_parser::Message| !cobaltite_parser::bad_bytes::is_message(&m.text);
    let errors = errors.iter().filter(is_other).map(|m| one(m, Severity::Error, "syntax", ids::SYNTAX_ERROR));
    let warnings = warnings.iter().filter(is_other).map(|m| match is_strict(m) {
        true => one(m, Severity::Error, "dialect", ids::DIALECT_STRICT),
        false => one(m, Severity::Warning, "syntax", ids::SYNTAX_WARNING),
    });
    errors.chain(warnings).collect()
}

/// Turns COBOL text into a [`ParseOutcome`].
pub trait Parser {
    /// With what was `kept` of the last parse of a file it is faster if only a few
    /// things changed since then. It always gives the same as without.
    fn parse(&self, text: &str, path: &str, opts: &ParseOptions, kept: Option<&mut KeptParse>) -> ParseOutcome;
}

/// Parses with the COBOL grammar directly, without preprocessing: the
/// `CobolTokens` pipeline (as in `cobaltite_grammars::tokens::cobol_tokens`, but
/// honouring the line ending settings) wrapped in `LOCCount`, then the
/// `compilationGroup` rule (or `copybook` for copybooks, as
/// `BasicCobolProject.parserFor` does), mirroring `CobolParser.doParse`.
pub struct GrammarParser {
    pub grammars: Arc<Grammars>,
    pub cobol: Gid,
}

impl GrammarParser {
    fn source(&self, text: &str, path: &str, opts: &ParseOptions, branches: Branches) -> Box<dyn Source> {
        let lines =
            LineSplitter::with_options(Some(path.into()), text, opts.line_endings.clone(), opts.sticky_line_endings)
                .with_column_rule(column_rule(opts.tab_length, opts.tab_stops.clone(), opts.dialect.is_some_and(|d| d.counts_bytes())));
        // What some characters are, as the directives say: see `cobol_tokens` in cobaltite-parser.
        let characters = std::rc::Rc::new(std::cell::Cell::new(opts.dialect.map(|d| d.characters()).unwrap_or_default()));
        let lines = SourceCharacters::new(Box::new(lines), characters.clone()).with_stops_of_project(opts.tab_length, opts.tab_stops.clone());
        let directives = CompilerDirectives::new(
            Box::new(lines),
            opts.format,
            cobaltite_grammars::tokens::directive_parser(self.grammars.clone()),
        )
        // As `CobolParser::with_grammars` has them.
        .with_defines(&opts.dialect.map(|d| d.predefined(opts.target)).unwrap_or_default())
        .with_symbols(&opts.symbols)
        .with_not_known(&opts.dialect.map(|d| d.not_known()).unwrap_or_default())
        .with_branches(branches);
        let directives = match opts.dialect {
            Some(d) => d.with_formats(directives).with_character_directives(characters, move |directive, before| d.characters_after(directive, before)),
            None => directives,
        };
        let area = ProgramArea::new(Box::new(directives), opts.tab_length, opts.tab_stops.clone());
        let area = match opts.dialect {
            Some(d) => d.with_comments(area).with_dialect(d.name),
            None => area,
        };
        let tokens = TokenSeparator::new(Box::new(area));
        let comments: Box<dyn Source> = Box::new(InlineComments::new(Box::new(tokens)));
        let reach = debugging::reach_of(opts.dialect);
        let has_debugging_mode = (opts.executing || opts.debugging_mode) && reach != DebuggingReach::Nothing;
        let comments: Box<dyn Source> = if has_debugging_mode { Box::new(DebuggingMode::new(comments, reach)) } else { comments };
        let comments: Box<dyn Source> = match opts.dialect {
            Some(d) => Box::new(cobaltite_grammars::notes::NoteText::new(comments, d)),
            None => comments,
        };
        let continued: Box<dyn Source> = Box::new(ContinuationOfLines::new(Box::new(cobaltite_parser::bad_bytes::BadByteTokens::new(Box::new(SqlComments::new(comments))))).joining_closed_literals(opts.dialect.is_some_and(|d| d.joins_closed_literals())));
        let continued: Box<dyn Source> = Box::new(EndingHyphens::new(continued));
        let words: Box<dyn Source> = match opts.dialect {
            Some(d) => Box::new(cobaltite_grammars::reserved::ReservedWords::new(continued, d)),
            None => continued,
        };
        Box::new(LOCCount::new(words))
    }

    /// One parse, and whether the text is not the same on each platform ([`CompilerDirectives::readings_differ`]).
    fn parse_once(&self, text: &str, path: &str, opts: &ParseOptions, kept: Option<&mut KeptParse>, branches: Branches) -> (ParseOutcome, bool) {
        // A program file with the byte order mark of UTF-8 is a program in UTF-8 (GUID-8D8BB85B).
        let _marked = cobaltite_parser::bad_bytes::MarkedProgram::enter(Some(std::path::Path::new(path)));
        let grammars = &*self.grammars;
        let rule_name = if opts.copybook { "copybook" } else { "compilationGroup" };
        let Some(rule) = grammars.rule(cobaltite_grammars::COBOL, rule_name) else {
            let errors = vec![(None, format!("The COBOL grammar has no rule '{rule_name}'."))];
            return (ParseOutcome { errors, ..Default::default() }, false);
        };

        let mut parse = Parse::new(grammars, self.source(text, path, opts, branches))
            .with_units(&cobaltite_grammars::units(grammars))
            .to(Box::new(TokenTracker::default()))
            .to(Box::new(TreeBuilder::new(false)));
        if let Some(dialect) = opts.dialect {
            parse = parse.with_names(|source| dialect.names(grammars, source));
        }
        let mut begins_unit = true;
        parse = parse.with_placeholders(|source| {
            begins_unit = cobaltite_grammars::source_units::begins_unit(source);
            opts.copybook || cobaltite_grammars::base::may_have_placeholders(source)
        });
        parse = parse.with_picture_end(cobaltite_grammars::decimal_comma::picture_end_of(opts.dialect.or(opts.strict)));
        parse = parse.with_comments(|source| cobaltite_grammars::dialects::comments_of(opts.dialect.or(opts.strict), source));
        // As cobaltite_parser does: a copybook by itself does not tell the decimal point.
        if !opts.copybook {
            parse = parse.with_decimal_comma(cobaltite_grammars::decimal_comma::decimal_comma_of(opts.dialect.or(opts.strict)));
        }
        let mut kept = kept;
        if let Some(kept) = &mut kept {
            parse = parse.keeping(kept.take(&self.grammars, opts.copybook));
        }
        let mut accepted = parse.accepts(rule);
        if let Some(kept) = kept {
            kept.put(parse.take_kept(), opts.copybook);
        }

        // Grab the remaining data, noting whether there was more program
        // text (`CobolParser.grabRemainingProgramText`).
        // The error is put where the text starts which could not be parsed: the
        // first program text after the last token which was matched, which can be
        // lines after that token, where Koopa puts it.
        let behavior = grammars.behavior(self.cobol);
        let final_position = parse.final_position().clone();
        let mut tail = TokenTracker::default();
        let mut saw_more_program_text = false;
        let mut unparsed: Option<TokenRef> = None;
        while let Some(d) = parse.source_mut().next() {
            if let Data::Token(t) = &d {
                if unparsed.is_none() && behavior.is_program_text(&d) && !behavior.can_be_skipped(&d, None) {
                    saw_more_program_text = true;
                    if final_position.position_in_file == 0
                        || t.start().position_in_file > final_position.position_in_file
                    {
                        unparsed = Some(t.clone());
                    }
                }
            }
            tail.push(d);
        }

        let trace = {
            let mut stack = parse.final_rule_stack();
            stack.reverse();
            if stack.is_empty() {
                String::new()
            } else {
                format!(" Last successful match: {}.", stack.join(" > "))
            }
        };

        if accepted && saw_more_program_text {
            accepted = false;
            // With no program text after the last token which was matched, that
            // token itself is what is left.
            let advice = unparsed.as_ref().and_then(|t| cobaltite_parser::parser::unfilled_near(&tail.tokens, t));
            let advice = advice.map_or_else(String::new, |p| format!(" {}.", cobaltite_core::placeholders::advice(&p)));
            let token = unparsed.or_else(|| token_at(&tail.tokens, &final_position));
            parse.messages().error(token, format!("Incomplete parse.{trace}{advice}"));
        }
        let is_not_read = !accepted;

        let loc = parse
            .source_mut()
            .find_source::<LOCCount>()
            .map(|l| Loc {
                lines: l.number_of_lines().max(0) as usize,
                code: l.number_of_lines_with_code().max(0) as usize,
                comments: l.number_of_lines_with_comments().max(0) as usize,
            })
            .unwrap_or_default();
        // Lines of which it is not known what they are, or in which area their text is
        // (`ProgramArea::problems`): a program with them is not executed.
        let mut unclear: Vec<Report> =
            parse.source_mut().find_source::<SourceCharacters>().map(|a| a.problems().to_vec()).unwrap_or_default();
        // With the message of Pro*COBOL instead where it refuses the same line.
        let refused = parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.precompiler_refused_lines().to_vec()).unwrap_or_default();
        let block = parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.precompiler_block_lines().to_vec()).unwrap_or_default();
        let executing = opts.executing;
        unclear.extend(parse.source_mut().find_source::<ProgramArea>().map(|a| a.problems_but(&refused, &block, executing)).unwrap_or_default());
        // Indented lines of free format which look like directives (CompilerDirectives::indented_directives).
        unclear.extend(parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.indented_directives().to_vec()).unwrap_or_default());
        let only_syntax = opts.dialect.is_some_and(|d| !d.layout_checks);
        unclear.extend(parse.source_mut().find_source::<CompilerDirectives>().filter(|_| !only_syntax).map(|d| d.condition_problems().to_vec()).unwrap_or_default());
        let mut reported = cobaltite_parser::preprocessing::Reported::default();
        for told in parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.conditions_told().to_vec()).unwrap_or_default() {
            reported.saw(&told);
            parse.messages().warn(None, told.text);
        }
        // The words which IDENTIFIERLEN of Micro Focus cuts (cobaltite_grammars::long_words): a warning for each, and what is
        // left of some is not known.
        let long = parse.source_mut().find_source::<cobaltite_grammars::reserved::ReservedWords>().map(|w| (w.long_words().cuts().to_vec(), w.long_words().problems().to_vec()));
        let (cuts, uncut) = long.unwrap_or_default();
        unclear.extend(uncut);
        for (token, text) in cuts {
            parse.messages().warn(Some(token), text);
        }
        for Report { text: problem, line } in unclear {
            reported.saw(&Report { text: problem.clone(), line });
            if opts.executing {
                accepted = false;
                parse.messages().error(None, problem);
            } else {
                parse.messages().warn(None, problem);
            }
        }
        // Bytes which are no character of the encoding: a program with them is not executed.
        let read_bad = opts.read.as_ref().map_or(&[][..], |r| &r.bad[..]);
        let bad = match read_bad.is_empty() {
            true => Vec::new(),
            false => {
                let splitter = LineSplitter::with_options(Some(path.into()), text, opts.line_endings.clone(), opts.sticky_line_endings)
                    .with_column_rule(column_rule(opts.tab_length, opts.tab_stops.clone(), opts.dialect.is_some_and(|d| d.counts_bytes())));
                cobaltite_parser::bad_bytes::placed(splitter, text, read_bad)
            }
        };
        if !bad.is_empty() {
            // In a comment they cannot change what runs: a warning also when executing.
            let seen = parse.source_mut().find_source::<cobaltite_parser::bad_bytes::BadByteTokens>().map(|s| s.seen().to_vec()).unwrap_or_default();
            let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree());
            for told in cobaltite_parser::bad_bytes::sorted(bad, &seen, tree.as_ref()) {
                reported.saw_bytes(&told.text);
                if opts.executing && !told.in_comment {
                    accepted = false;
                    parse.messages().error(told.token, told.text);
                } else {
                    parse.messages().warn(told.token, told.text);
                }
            }
        }
        // Statements which may be cut at column 72: a remark only, see `ProgramArea::cut_lines`.
        if let Some(cut) = parse.source_mut().find_source::<ProgramArea>().and_then(|a| a.cut_lines()) {
            reported.saw(&cut);
            parse.messages().warn(None, cut.text);
        }
        // Lines which Pro*COBOL would read otherwise, by its FORMAT and IRECLEN: a program with them
        // is not executed (CompilerDirectives::with_precompiler_lines).
        if opts.executing {
            let refused = parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.precompiler_problems()).unwrap_or_default();
            for problem in refused {
                accepted = false;
                parse.messages().error(None, problem.text);
            }
        }
        parse.done();

        if !accepted && parse.messages().errors.is_empty() {
            // Java reports this one without a token; pointing at where the
            // parse got stuck is more useful in an editor.
            let token = token_at(&tail.tokens, &final_position);
            parse.messages().error(token, format!("Failed to parse.{trace}"));
        }

        let TokenTracker { mut tokens, trees: mut token_trees } =
            parse.take_target::<TokenTracker>().map(|t| *t).unwrap_or_default();
        token_trees.extend(tail.trees.into_iter().map(|(at, t)| (tokens.len() + at, t)));
        tokens.extend(tail.tokens);
        let tree = if accepted { parse.target::<TreeBuilder>().and_then(|t| t.tree()) } else { None };
        let mut strict = Vec::new();
        if let Some(dialect) = opts.strict.filter(|_| accepted) {
            strict = dialect.check(parse.dialect_uses(), tree.as_ref(), &[]);
            for (token, text) in strict.iter().cloned() {
                parse.messages().warn(Some(token), text);
            }
            let unplaced = dialect.check_unplaced(parse.unplaced_dialect_uses(), tree.as_ref());
            for text in unplaced {
                parse.messages().warn(None, text);
            }
        } else if let (None, Some(dialect), Some(tree)) = (opts.strict, opts.dialect, tree.as_ref().filter(|_| accepted)) {
            // [MF] The words which 9.0 newly reserves, used as names, are told without --strict too
            // (ppu1743704978514; design/mf-9-names.md, text 1).
            for (token, text) in dialect.new_reserved_names(tree) {
                parse.messages().warn(Some(token), text);
            }
        }
        let (errors, warnings) = {
            let mut m = parse.messages();
            (std::mem::take(&mut m.errors), std::mem::take(&mut m.warnings))
        };

        let whole = |list: &[(Option<TokenRef>, String)]| -> Vec<cobaltite_parser::Message> {
            list.iter().map(|(token, text)| cobaltite_parser::Message { token: token.clone(), text: text.clone(), unparsed: None }).collect()
        };
        let told = told(&whole(&errors), &whole(&warnings), &strict);
        // The codes of the text, under the name its splitter gives its positions.
        let mut source_bytes = cobaltite_core::sources::SourceBytes::default();
        if let Some(read) = &opts.read {
            source_bytes.add(Some(path), read.codes.clone());
        }
        // As `CobolParser` tells them without preprocessing.
        let (written, library) = cobaltite_parser::preprocessing::statements_written(tree.as_ref(), &tokens, &token_trees, opts.dialect);
        let not_read = cobaltite_parser::preprocessing::statements_not_read(&written).filter(|_| !opts.executing);
        let inclusions = Inclusions { parsed: None, written, library };
        let mut preprocessing: Vec<cobaltite_parser::Problem> = not_read.into_iter().collect();
        if let Some(tree) = tree.as_ref().filter(|_| opts.debugging_mode && !opts.executing) {
            preprocessing.extend(debugging::not_read(tree, opts.dialect));
        }
        if let Some(tree) = &tree {
            let not_told = parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.lines_not_told()).unwrap_or_default();
            reported.note(tree, errors.iter().chain(&warnings), &preprocessing, &not_told);
        }
        let mut warnings = warnings;
        warnings.extend(preprocessing.iter().map(|p| (None, p.text.clone())));
        let differs = parse.source_mut().find_source::<CompilerDirectives>().is_some_and(|d| d.readings_differ());
        (ParseOutcome { accepted, tree, is_only_part: is_not_read && errors.len() == 1 && !begins_unit, tokens, token_trees, errors, warnings, preprocessing, inclusions, told, loc, source_bytes }, differs)
    }
}

impl Parser for GrammarParser {
    fn parse(&self, text: &str, path: &str, opts: &ParseOptions, mut kept: Option<&mut KeptParse>) -> ParseOutcome {
        // As `CobolParser` does it.
        let read = first_which_parses(
            if opts.copybook { Platforms::All } else { opts.platforms },
            |outcome: &ParseOutcome| outcome.accepted,
            |branches, is_first| self.parse_once(text, path, opts, kept.as_deref_mut().filter(|_| is_first), branches),
        );
        match read {
            Read::Whole(outcome) => outcome,
            Read::OfOne { mut result, branches } => {
                if !result.accepted {
                    result.errors.iter_mut().take(1).for_each(|(_, text)| branches.tell_in(text));
                    result.told.iter_mut().take(1).for_each(|told| branches.tell_in(&mut told.text));
                }
                result
            }
        }
    }
}

/// The first token at or after `position`, else the first token
/// (`CobolParser.findTokenAt`).
fn token_at(tokens: &[TokenRef], position: &Position) -> Option<TokenRef> {
    tokens
        .iter()
        .find(|t| t.start().position_in_file >= position.position_in_file)
        .or_else(|| tokens.first())
        .cloned()
}

/// Parses with the full `CobolParser` port, including preprocessing (COPY,
/// REPLACE, SQL INCLUDE), or without it, as [`ParseOptions::preprocessing`] says.
/// Used when preprocessing is switched on, and for the graph, which tells what
/// `check` tells; the [`GrammarParser`] stays in use otherwise because it also
/// honours the line ending settings.
pub struct PreprocessingParser {
    pub grammars: Arc<Grammars>,
}

impl Parser for PreprocessingParser {
    fn parse(&self, text: &str, path: &str, opts: &ParseOptions, kept: Option<&mut KeptParse>) -> ParseOutcome {
        let extensions: Vec<&str> =
            opts.copybook_extensions.iter().map(|e| e.trim().trim_start_matches('.')).collect();
        CobolFiles::set_thread_copybook_extensions(Some(&extensions));

        let config = cobaltite_parser::ParserConfig {
            format: opts.format,
            preprocessing: opts.preprocessing,
            copybook_paths: opts.copybook_paths.clone(),
            working_folder: opts.working_folder.clone(),
            copy_extensions_first: opts.copy_extensions_first.clone(),
            tab_length: opts.tab_length,
            tab_stops: opts.tab_stops.clone(),
            build_trees: true,
            keep_tokens: true,
            strict: opts.strict,
            dialect: opts.dialect,
            executing: opts.executing,
            debugging_mode: opts.debugging_mode,
            platforms: opts.platforms,
            symbols: opts.symbols.clone(),
            sql_include_folders: opts.sql_include_folders.clone(),
            cobcpy: opts.cobcpy.clone(),
            target: opts.target,
            ..Default::default()
        };
        let parser = match cobaltite_parser::CobolParser::with_grammars(config, self.grammars.clone()) {
            Ok(p) => p,
            Err(e) => {
                return ParseOutcome { errors: vec![(None, format!("Invalid parser settings: {e}"))], ..Default::default() }
            }
        };
        let file = Some(std::path::Path::new(path));
        let r = match kept {
            Some(kept) => match &opts.read {
                Some(read) => parser.parse_again_read(file, text, kept, read),
                None => parser.parse_again(file, text, kept),
            },
            None => match &opts.read {
                Some(read) => parser.parse_read(file, text, read),
                None => parser.parse_text(file, text),
            },
        };
        // As check counts them: without what the directives and the COPY and REPLACE statements use.
        let strict = match (&r.tree, opts.strict) {
            (Some(tree), Some(dialect)) if r.valid => dialect.check(&r.dialect_uses, Some(tree), &[]),
            _ => Vec::new(),
        };
        let told = told(&r.errors, &r.warnings, &strict);
        let mut warnings: Vec<(Option<TokenRef>, String)> =
            r.warnings.into_iter().map(|m| (m.token, m.text)).collect();
        let preprocessing = r.preprocessing;
        warnings.extend(preprocessing.iter().map(|p| (None, p.text.clone())));
        ParseOutcome {
            accepted: r.valid,
            tree: r.tree,
            is_only_part: r.is_only_part,
            tokens: r.tokens.unwrap_or_default(),
            token_trees: r.token_trees,
            errors: r.errors.into_iter().map(|m| (m.token, m.text)).collect(),
            warnings,
            preprocessing,
            inclusions: r.inclusions,
            told,
            loc: r
                .line_counts
                .map(|l| Loc {
                    lines: l.lines.max(0) as usize,
                    code: l.lines_with_code.max(0) as usize,
                    comments: l.lines_with_comments.max(0) as usize,
                })
                .unwrap_or_default(),
            source_bytes: r.source_bytes,
        }
    }
}
