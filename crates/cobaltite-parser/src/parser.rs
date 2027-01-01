//! `koopa.cobol.parser.CobolParser` and `ParseResults`.

use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use cobaltite_cobol::sources::conditional_compilation::{first_which_parses, Read};
pub use cobaltite_cobol::sources::conditional_compilation::{Branches, Platforms};
use cobaltite_cobol::sources::{CompilerDirectives, DebuggingIndicators, LOCCount, Over, ProgramArea, Replacing, SourceCharacters};
use cobaltite_cobol::{CobolProject, CopybookPaths, ParserKind, SourceFormat, StandardCobolProject, TabStops};
use cobaltite_core::grammar::Grammars;
use cobaltite_core::parse::{Kept, Parse};
use cobaltite_core::targets::{Target, TokenTracker};
use cobaltite_core::data::{DialectUse, Report};
use cobaltite_core::trees::{Inclusions, Tree, TreeBuilder};
use cobaltite_core::{Data, Position, Tag, TokenRef};
use cobaltite_grammars::dialects::{CodeTarget, Dialect};

use crate::preprocessing::{debugging, statements_not_read, statements_written, BasisFindings, CopyInclude, OldCopy, Problem, ProblemPlace, Replace, Reported, SqlInclude};
use crate::tokens::{cobol_tokens_with_codes, columns_for, Reading};
use cobaltite_core::sources::{LineSplitter, SourceBytes};
use cobaltite_core::util::ReadBytes;
use cobaltite_rules::pro_cobol_text::{blocks_not_read, copy_in_blocks_of_db2, said_of_block};
use cobaltite_rules::unspecified::{registry, Decision, Policy};

/// How files get parsed. Turned into a [`StandardCobolProject`] by
/// [`CobolParser::new`]; use [`CobolParser::with_project`] for other
/// projects.
#[derive(Clone, Debug)]
pub struct ParserConfig {
    /// The default source format (`FIXED` unless set otherwise).
    pub format: SourceFormat,
    /// Expand COPY, REPLACE and EXEC SQL INCLUDE statements.
    pub preprocessing: bool,
    /// Where to look for copybooks (after the folder of the file being
    /// parsed, or [`ParserConfig::working_folder`]). Must be folders.
    pub copybook_paths: Vec<PathBuf>,
    /// The folder which the compiler would have as its current one, where some dialects look
    /// for copybooks first (see [`cobaltite_cobol::FirstFolder`]); `None` for the current folder
    /// of this process.
    pub working_folder: Option<PathBuf>,
    /// The extensions of copybooks which the project or the command line set; GnuCOBOL tries
    /// them as those of `-ext` (see [`Dialect::copy_extensions_with`]). Empty unless set.
    pub copy_extensions_first: Vec<String>,
    /// Variables for conditional compilation, as `NAME` or `NAME=value`.
    pub defines: Vec<String>,
    /// Symbols which only EXEC ORACLE IFDEF and IFNDEF ask for: those of DEFINE= of Pro*COBOL.
    pub symbols: Vec<String>,
    /// The folders of INCLUDE= of Pro*COBOL, by level, for EXEC SQL INCLUDE only (see
    /// [`cobaltite_cobol::CobolProject::sql_include_folders`]). Need not exist.
    pub sql_include_folders: Vec<Vec<PathBuf>>,
    /// The folders of COBCPY, in their order, as given: the environment of this process is not
    /// read (see [`cobaltite_cobol::CobolProject::cobcpy`]). Need not exist.
    pub cobcpy: Vec<PathBuf>,
    /// Tab length, as a number of spaces (at least 1). The default is 8, as it
    /// is for compilers. (It was 1 in Java.)
    pub tab_length: i32,
    pub tab_stops: TabStops,
    /// Build the syntax tree (needed for XML and XPath).
    pub build_trees: bool,
    /// Keep all tokens which passed through the parser (needed for
    /// [`ParseResults::coverage`] and [`ParseResults::significant_token_count`]).
    pub keep_tokens: bool,
    /// Warn about syntax which this dialect does not have, and (if trees get
    /// built) about names which are reserved words. It all gets parsed.
    pub strict: Option<Dialect>,
    /// The dialect of the sources. What its words mean is up to [`Dialect::names`].
    pub dialect: Option<Dialect>,
    /// The program is to be executed: what cannot be read as the compiler reads it is an error and no warning. The debugging
    /// lines are read as with `debugging_mode`.
    pub executing: bool,
    /// WITH DEBUGGING MODE the debugging lines are program text, as far as the clause reaches ([`Dialect::debugging_reach`]).
    /// Otherwise they are always comments, as they were in Java: the text as it is written.
    pub debugging_mode: bool,
    /// Which text is taken where Micro Focus defines `__unix` or `__windows` by the platform, which is not known, and the source asks for
    /// it. All but [`Platforms::All`] are for who tells the refusals of the program. A copybook by itself is no program, so it has all.
    pub platforms: Platforms,
    /// What the programs are compiled to, for the constants which the compiler of the dialect
    /// defines itself (see [`Dialect::predefined`]). Native code unless set otherwise.
    pub target: CodeTarget,
}

impl Default for ParserConfig {
    fn default() -> Self {
        ParserConfig {
            format: SourceFormat::FIXED,
            preprocessing: false,
            copybook_paths: Vec::new(),
            working_folder: None,
            copy_extensions_first: Vec::new(),
            defines: Vec::new(),
            symbols: Vec::new(),
            sql_include_folders: Vec::new(),
            cobcpy: Vec::new(),
            tab_length: 8,
            tab_stops: TabStops::new(),
            build_trees: true,
            keep_tokens: false,
            strict: None,
            dialect: None,
            executing: false,
            debugging_mode: false,
            platforms: Platforms::All,
            target: CodeTarget::Native,
        }
    }
}

/// Invalid parser configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError(pub String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

/// An error or warning from the parse.
#[derive(Clone, Debug)]
pub struct Message {
    /// The token the message is about, if any.
    pub token: Option<TokenRef>,
    pub text: String,
    /// For "Incomplete parse": the first program text after the last token which
    /// was matched, where the text starts which could not be parsed. The message
    /// itself is just after the last token which was matched, as in Koopa, and
    /// that can be lines before.
    pub unparsed: Option<TokenRef>,
}

impl Message {
    /// Where the message applies: the start of its token.
    pub fn position(&self) -> Option<&Position> {
        self.token.as_ref().map(|t| t.start())
    }

    /// Where the text starts which could not be parsed, if the message tells it.
    pub fn unparsed_position(&self) -> Option<&Position> {
        self.unparsed.as_ref().map(|t| t.start())
    }

    /// The text, with where the text starts which could not be parsed, if the message tells it.
    pub fn full_text(&self) -> String {
        match self.unparsed_position() {
            Some(u) => format!("{} The text which could not be parsed starts at {}:{}.", self.text, u.linenumber, u.position_in_line),
            None => self.text.clone(),
        }
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.position() {
            Some(p) => write!(f, "{}:{}: {}", p.linenumber, p.position_in_line, self.text)?,
            None => f.write_str(&self.text)?,
        }
        if let Some(u) = self.unparsed_position() {
            write!(f, " The text which could not be parsed starts at {}:{}.", u.linenumber, u.position_in_line)?;
        }
        Ok(())
    }
}

/// Line counts (`LOCCount`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineCounts {
    pub lines: i32,
    pub lines_with_code: i32,
    pub lines_with_comments: i32,
}

/// The outcome of parsing one file (`ParseResults`, plus what Java kept in
/// the `Parse`).
#[derive(Debug)]
pub struct ParseResults {
    pub file: Option<PathBuf>,
    /// Did the parse succeed, consuming all program text ?
    pub valid: bool,
    /// The syntax tree, if trees were built. Also set for invalid input
    /// (holding whatever was matched).
    pub tree: Option<Rc<Tree>>,
    /// Not valid, but only as the text was not read to its end, and no source unit begins in it: if it is a copybook, it can be
    /// a part of an entry or a statement, which only the program that copies it completes (HRLHLHCOMP02).
    pub is_only_part: bool,
    /// All tokens, if they were kept. Tokens which were parsed are tagged
    /// `LAND` or `WATER`.
    pub tokens: Option<Vec<TokenRef>>,
    /// The directives, and COPY and REPLACE statements found between these
    /// tokens (see [`TokenTracker::trees`]).
    pub token_trees: Vec<(usize, Rc<Tree>)>,
    pub errors: Vec<Message>,
    pub warnings: Vec<Message>,
    /// The syntax met which not all dialects have, in order. Empty for
    /// invalid input.
    pub dialect_uses: Vec<DialectUse>,
    /// The start of the last token of the furthest successful rule match.
    pub final_position: Position,
    /// The rules being matched at the final position, innermost first.
    pub final_rule_stack: Vec<String>,
    /// Line counts; only for valid input (as in Java).
    pub line_counts: Option<LineCounts>,
    /// Number of COPY and REPLACE statements handled by preprocessing.
    pub preprocessed_directives: usize,
    /// Number of EXEC SQL INCLUDE statements handled by preprocessing.
    pub sql_includes: usize,
    /// The statements which bring in the text of a file. Those in the text are known where the tokens are kept
    /// ([`ParserConfig::keep_tokens`]), and without preprocessing where they are told.
    pub inclusions: Inclusions,
    /// Problems met while preprocessing (e.g. missing copybooks). These do
    /// not affect the outcome; Java only logged them.
    pub preprocessing_problems: Vec<String>,
    /// The preprocessing problems with the place of the statement or token each is about, in the same
    /// order as [`ParseResults::preprocessing_problems`], which holds their texts.
    pub preprocessing: Vec<Problem>,
    /// The codes of the characters which the encoding has more than one code for (Shift_JIS ≒
    /// X'8790' and X'81E0'), by their places, in the source read from a file and in the members it
    /// includes, each in the encoding it was read in: for the bytes of literals and the comparison of
    /// words, by the ranges of their tokens ([`SourceBytes::codes_in`]). Empty for text not read from
    /// a file ([`CobolParser::parse_text`]), whose codes are not known.
    pub source_bytes: SourceBytes,
    /// See [`cobaltite_core::parse::Parse::reads`].
    pub reads: u64,
    pub time: Duration,
}

impl ParseResults {
    pub fn success(&self) -> bool {
        self.valid
    }

    /// The syntax tree as XML (`XMLSerializer`), optionally with position
    /// attributes. An empty document if there is no tree.
    pub fn to_xml(&self, include_positioning: bool) -> String {
        cobaltite_core::xml::serialize(self.tree.as_deref(), include_positioning)
    }

    fn significant_tokens(&self) -> impl Iterator<Item = &TokenRef> {
        self.tokens.iter().flatten().filter(|t| is_significant_token(t))
    }

    /// Program text tokens, excluding comments and whitespace
    /// (`Metrics.getSignificantTokenCount`). 0 if tokens were not kept.
    pub fn significant_token_count(&self) -> usize {
        self.significant_tokens().count()
    }

    /// Significant tokens which were parsed as land and as water.
    pub fn land_and_water(&self) -> (usize, usize) {
        let (mut land, mut water) = (0, 0);
        for t in self.significant_tokens() {
            if t.has_tag(Tag::LAND) {
                land += 1;
            } else if t.has_tag(Tag::WATER) {
                water += 1;
            }
        }
        (land, water)
    }

    /// Percentage of significant tokens parsed as land
    /// (`Metrics.getCoverage`). 0 for invalid input or if tokens were not
    /// kept.
    pub fn coverage(&self) -> f32 {
        if !self.valid || self.tokens.is_none() {
            return 0.0;
        }
        let (land, water) = self.land_and_water();
        if land == 0 && water == 0 {
            return 100.0;
        }
        100.0 * land as f32 / (land as f32 + water as f32)
    }
}

fn is_significant_token(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_tag(Tag::COMMENT)
        && !(t.has_tag(Tag::SEPARATOR) && t.text().chars().all(|c| c <= ' '))
}

/// What is kept of a parse, to parse the same file again after a change. See
/// [`CobolParser::parse_again`].
#[derive(Default)]
pub struct KeptParse {
    /// Those it was made with.
    grammars: Option<Arc<Grammars>>,
    /// As a compilation group, and as a copybook.
    kept: [Option<Kept>; 2],
}

impl KeptParse {
    /// What is kept for a grammar rule, if it was made with these grammars.
    pub fn take(&mut self, grammars: &Arc<Grammars>, is_copybook: bool) -> Option<Kept> {
        if !self.grammars.as_ref().is_some_and(|g| Arc::ptr_eq(g, grammars)) {
            *self = KeptParse { grammars: Some(grammars.clone()), ..Default::default() };
        }
        self.kept[usize::from(is_copybook)].take()
    }

    /// To be called after [`KeptParse::take`].
    pub fn put(&mut self, kept: Option<Kept>, is_copybook: bool) {
        self.kept[usize::from(is_copybook)] = kept;
    }

    /// How many units the last parse took over, and how many there are.
    pub fn counts(&self) -> (usize, usize) {
        self.kept.iter().flatten().map(Kept::counts).fold((0, 0), |(a, b), (c, d)| (a + c, b + d))
    }
}

/// Parses COBOL files (`CobolParser`).
///
/// ```no_run
/// use cobaltite_parser::{CobolParser, ParserConfig};
///
/// let parser = CobolParser::new(ParserConfig::default()).unwrap();
/// let results = parser.parse_file("HELLO.CBL").unwrap();
/// if results.success() {
///     println!("{}", results.to_xml(false));
/// }
/// ```
pub struct CobolParser {
    grammars: Arc<Grammars>,
    project: Rc<dyn CobolProject>,
    build_trees: bool,
    keep_tokens: bool,
    strict: Option<Dialect>,
    dialect: Option<Dialect>,
    executing: bool,
    /// See [`ParserConfig::debugging_mode`].
    debugging_mode: bool,
    /// See [`ParserConfig::platforms`].
    platforms: Platforms,
    /// See [`CobolParser::parse_as_written`].
    as_written: bool,
}

/// The embedded grammars, built once for the process: building them takes a good part of a
/// second of CPU, and tests which parse one program at a time used to build them for each.
fn default_grammars() -> Arc<Grammars> {
    static GRAMMARS: OnceLock<Arc<Grammars>> = OnceLock::new();
    GRAMMARS.get_or_init(|| Arc::new(cobaltite_grammars::build_grammars().0)).clone()
}

impl CobolParser {
    /// A parser for a [`StandardCobolProject`] set up from `config`, using
    /// the embedded grammars.
    pub fn new(config: ParserConfig) -> Result<CobolParser, ConfigError> {
        CobolParser::with_grammars(config, default_grammars())
    }

    /// As [`CobolParser::new`], with grammars from
    /// [`cobaltite_grammars::build_grammars_from`] (e.g. edited `.kg` files).
    pub fn with_grammars(config: ParserConfig, grammars: Arc<Grammars>) -> Result<CobolParser, ConfigError> {
        let mut project = StandardCobolProject::new();
        project.set_default_format(config.format);
        project.set_default_preprocessing(config.preprocessing);
        project.set_default_tab_length(config.tab_length).map_err(ConfigError)?;
        project.set_default_tab_stops(config.tab_stops);
        // Those which were given come after, so that they win.
        let predefined = config.dialect.map(|d| d.predefined(config.target)).unwrap_or_default();
        project.set_defines(predefined.into_iter().chain(config.defines).collect());
        project.set_symbols(config.symbols);
        project.set_working_folder(config.working_folder);
        project.set_explicit_copybook_extensions(config.copy_extensions_first);
        project.set_sql_include_folders(config.sql_include_folders);
        project.set_cobcpy(config.cobcpy);
        for path in config.copybook_paths {
            project.add_copybook_path(path).map_err(ConfigError)?;
        }
        Ok(CobolParser {
            grammars,
            project: Rc::new(project),
            build_trees: config.build_trees,
            keep_tokens: config.keep_tokens,
            strict: config.strict,
            dialect: config.dialect,
            executing: config.executing,
            debugging_mode: config.debugging_mode,
            platforms: config.platforms,
            as_written: false,
        })
    }

    /// A parser for any project, building trees but not keeping tokens.
    pub fn with_project(project: Box<dyn CobolProject>, grammars: Arc<Grammars>) -> CobolParser {
        CobolParser { grammars, project: Rc::from(project), build_trees: true, keep_tokens: false, strict: None, dialect: None, executing: false, debugging_mode: false, platforms: Platforms::All, as_written: false }
    }

    pub fn set_build_trees(&mut self, on: bool) {
        self.build_trees = on;
    }

    /// See [`ParserConfig::strict`].
    pub fn set_strict(&mut self, dialect: Option<Dialect>) {
        self.strict = dialect;
    }

    /// See [`ParserConfig::dialect`].
    pub fn set_dialect(&mut self, dialect: Option<Dialect>) {
        self.dialect = dialect;
    }

    pub fn set_keep_tokens(&mut self, on: bool) {
        self.keep_tokens = on;
    }

    pub fn project(&self) -> &dyn CobolProject {
        &*self.project
    }

    pub fn grammars(&self) -> &Arc<Grammars> {
        &self.grammars
    }

    /// The dialect of the sources, if one was given or set.
    pub fn dialect(&self) -> Option<Dialect> {
        self.dialect
    }

    /// Reads and parses a file. The encoding is UTF-8 unless set otherwise
    /// with `COBALTITE_ENCODING` (see [`cobaltite_core::util::read_source_file`]).
    ///
    /// Bytes which are no character of the encoding are read as U+FFFD, as Koopa reads them, and
    /// told ([`crate::bad_bytes`]): a warning, an error when executing.
    pub fn parse_file(&self, path: impl AsRef<Path>) -> std::io::Result<ParseResults> {
        let path = path.as_ref();
        // How a lone CR is read goes with the dialect (Dialect::cr_ends_lines, T0411), for this thread.
        cobaltite_core::sources::line_endings::set_thread_cr_ends_lines(self.dialect.is_some_and(|d| d.cr_ends_lines));
        let (text, read) = cobaltite_core::util::read_source_file_checked(path, !self.dialect.is_some_and(|d| d.keeps_ctrl_z()))?;
        Ok(self.parse_read(Some(path), &text, &read))
    }

    /// As [`CobolParser::parse_text`], for text read with
    /// [`cobaltite_core::util::read_source_file_checked`]: `read.bad` are its bytes which were no
    /// character of the encoding, told as [`CobolParser::parse_file`] tells them, and `read.codes`
    /// the codes of its characters with more than one ([`ParseResults::source_bytes`]).
    pub fn parse_read(&self, file: Option<&Path>, text: &str, read: &ReadBytes) -> ParseResults {
        self.parse(file, text, None, Some(read))
    }

    /// As [`CobolParser::parse_again`], for text read as for [`CobolParser::parse_read`].
    pub fn parse_again_read(&self, file: Option<&Path>, text: &str, kept: &mut KeptParse, read: &ReadBytes) -> ParseResults {
        self.parse(file, text, Some(kept), Some(read))
    }

    /// Parses text. `file`, if given, is used to pick the grammar rule
    /// (copybook or compilation group), to find copybooks, and to name
    /// positions; it is not read.
    ///
    /// The file's extension does not always tell a copybook from a program:
    /// a file which is not a program is also tried as a copybook.
    pub fn parse_text(&self, file: Option<&Path>, text: &str) -> ParseResults {
        self.parse(file, text, None, None)
    }

    /// As [`CobolParser::parse_text`], for text which is to be written back: the tokens keep what the
    /// reader takes away for a compiler, a character x"00" before the one which it escapes
    /// (NULL-ESCAPE, GUID-4B78F3D5) and double-byte spaces (CONVSPACE, HRCDRHCDIR26). So the columns
    /// of a line with these are not those of the compiler.
    pub fn parse_as_written(&self, file: Option<&Path>, text: &str) -> ParseResults {
        let own = CobolParser {
            grammars: self.grammars.clone(),
            project: self.project.clone(),
            build_trees: true,
            keep_tokens: self.keep_tokens,
            strict: self.strict,
            dialect: self.dialect,
            executing: self.executing,
            debugging_mode: self.debugging_mode,
            platforms: self.platforms,
            as_written: true,
        };
        own.parse_text(file, text)
    }

    /// As [`CobolParser::parse_text`], but faster if only a few things changed
    /// since the last time with the same `kept`. Gives exactly the same.
    pub fn parse_again(&self, file: Option<&Path>, text: &str, kept: &mut KeptParse) -> ParseResults {
        self.parse(file, text, Some(kept), None)
    }

    /// `read`: what reading `text` from `file` found of its bytes; `None` for text not read.
    fn parse(&self, file: Option<&Path>, text: &str, mut kept: Option<&mut KeptParse>, read: Option<&ReadBytes>) -> ParseResults {
        let start = Instant::now();
        // How a lone CR is read goes with the dialect (Dialect::cr_ends_lines, T0411): the lines and the copybooks.
        cobaltite_core::sources::line_endings::set_thread_cr_ends_lines(self.dialect.is_some_and(|d| d.cr_ends_lines));
        if let Some(folder) = std::env::var_os("COBALTITE_DUMP_SOURCES") {
            self.dump_source_into(Path::new(&folder), file, text);
        }
        // A program file with the byte order mark of UTF-8 is a program in UTF-8 (GUID-8D8BB85B).
        let _marked = crate::bad_bytes::MarkedProgram::enter(file);
        let kind = self.project.parser_for(file);
        let mut results = self.parse_as(file, text, kind, kept.as_deref_mut(), read);
        if !results.valid && file.is_some() && matches!(kind, ParserKind::CompilationGroup) {
            let copybook = self.parse_as(file, text, ParserKind::Copybook, kept, read);
            if copybook.valid {
                results = copybook;
            } else {
                results.is_only_part = copybook.is_only_part;
            }
        }
        results.time = start.elapsed();
        results
    }

    /// With `COBALTITE_DUMP_SOURCES=<folder>`, writes a text which is parsed without a file to
    /// `<folder>/<program>/<format>[-<dialect>]/<hash>.cbl`, `<program>` being the name of this
    /// process without the suffix which cargo gives test programs. The tests build most of their
    /// programs with `format!` from fragments; `tools/analyze-test-sources.sh` collects them this
    /// way and runs `cobaltite analyze` on them (docs/ai/ai-loop.md). Nothing is written without the
    /// variable, and a text which cannot be written is left out.
    ///
    /// Text from a file (`file`) is not written: the file is there already. Gives the path written, if it was.
    fn dump_source_into(&self, folder: &Path, file: Option<&Path>, text: &str) -> Option<PathBuf> {
        if file.is_some() {
            return None;
        }
        use std::hash::{Hash, Hasher};
        let program = std::env::current_exe()
            .ok()
            .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .map(|s| match s.rsplit_once('-') {
                Some((name, hash)) if hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()) => name.to_string(),
                _ => s,
            })
            .unwrap_or_else(|| "unknown".into());
        let format = format!("{:?}", self.project.default_format()).to_lowercase();
        let kind = match self.dialect {
            Some(d) => format!("{format}-{}", d.name.to_lowercase()),
            None => format,
        };
        // The hasher of the standard library with its fixed keys: the same text has the same name in
        // every run, so that texts which many tests parse are written once.
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hasher);
        let dir = folder.join(program).join(kind);
        let path = dir.join(format!("{:016x}.cbl", hasher.finish()));
        if path.exists() {
            return Some(path);
        }
        std::fs::create_dir_all(&dir).ok()?;
        // Through a file of this process and thread, renamed: tests in threads and processes may write the same text at once.
        let partial = dir.join(format!("{:016x}.{}.{:?}.part", hasher.finish(), std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
        std::fs::write(&partial, text).ok()?;
        std::fs::rename(&partial, &path).ok()?;
        Some(path)
    }

    /// Parses text which does not come from a file, as a compilation group.
    pub fn parse_string(&self, text: &str) -> ParseResults {
        self.parse_text(None, text)
    }

    /// Parses once, and again only where the text differs by the platform, which is not known. What is kept is that of the first parse.
    fn parse_as(&self, file: Option<&Path>, text: &str, kind: ParserKind, mut kept: Option<&mut KeptParse>, read: Option<&ReadBytes>) -> ParseResults {
        let platforms = if matches!(kind, ParserKind::Copybook) { Platforms::All } else { self.platforms };
        let read = first_which_parses(
            platforms,
            |results: &ParseResults| results.valid,
            |branches, is_first| self.do_parse(file, text, kind, kept.as_deref_mut().filter(|_| is_first), read, branches),
        );
        match read {
            Read::Whole(results) => results,
            // The semantics tells it with the refusal for the platform, but of a source which does not parse it has nothing.
            Read::OfOne { mut result, branches } => {
                if let Some(error) = result.errors.first_mut().filter(|_| !result.valid) {
                    branches.tell_in(&mut error.text);
                }
                result
            }
        }
    }

    /// Also tells whether the text is not the same on each platform ([`CompilerDirectives::readings_differ`]).
    fn do_parse(&self, file: Option<&Path>, text: &str, kind: ParserKind, kept: Option<&mut KeptParse>, read: Option<&ReadBytes>, branches: Branches) -> (ParseResults, bool) {
        #[cfg(test)]
        tests::PARSES.with(|n| n.set(n.get() + 1));
        let bad = read.map_or(&[][..], |r| &r.bad[..]);
        let grammars = &*self.grammars;
        let cobol = grammars.grammar_id(cobaltite_grammars::COBOL).expect("the COBOL grammar");

        // The codes of the source, under the name its splitter gives its positions, and of the members
        // as the preprocessing reads them, which COPY REPLACING and REPLACE compare.
        let codes = crate::bad_bytes::SharedCodes::default();
        if let Some(read) = read {
            codes.borrow_mut().add(file.map(cobaltite_core::sources::canonical_name).as_deref(), read.codes.clone());
        }
        let source = Box::new(LOCCount::new(cobol_tokens_with_codes(file, text, &self.project, &self.grammars, self.dialect, Reading { executing: self.executing, debugging_mode: self.debugging_mode, as_written: self.as_written, branches }, codes.clone())));
        let mut parse = Parse::new(grammars, source).with_units(&cobaltite_grammars::units(grammars));
        if let Some(dialect) = self.dialect {
            parse = parse.with_names_and_statements(
                |source| dialect.names(grammars, source),
                cobaltite_grammars::dialects::defined_statements,
            );
        } else {
            parse = parse.with_statements(cobaltite_grammars::dialects::defined_statements);
        }
        let is_copybook = matches!(kind, ParserKind::Copybook);
        let is_replaced = self.project.is_preprocessing(file);
        let mut begins_unit = true;
        parse = parse.with_placeholders(|source| {
            begins_unit = !is_copybook || cobaltite_grammars::source_units::begins_unit(source);
            is_copybook || !is_replaced && cobaltite_grammars::base::may_have_placeholders(source)
        });
        parse = parse.with_picture_end(cobaltite_grammars::decimal_comma::picture_end_of(self.dialect.or(self.strict)));
        parse = parse.with_comments(|source| cobaltite_grammars::dialects::comments_of(self.dialect.or(self.strict), source));
        // A copybook by itself does not tell whether the program which copies it has
        // DECIMAL-POINT IS COMMA, so its parse does not know the decimal point.
        if !is_copybook {
            parse = parse.with_decimal_comma(cobaltite_grammars::decimal_comma::decimal_comma_of(self.dialect.or(self.strict)));
        }
        let mut kept = kept;
        if let Some(kept) = &mut kept {
            parse = parse.keeping(kept.take(&self.grammars, is_copybook));
        }
        if self.keep_tokens {
            parse.add_target(Box::new(TokenTracker::default()));
        }
        if self.build_trees {
            parse.add_target(Box::new(TreeBuilder::new(false)));
        }

        let rule = match kind {
            ParserKind::Copybook => "copybook",
            ParserKind::CompilationGroup => "compilationGroup",
        };
        let p = grammars.rule(cobaltite_grammars::COBOL, rule).expect("the top level COBOL rule");
        let mut accepts = parse.accepts(p);
        if let Some(kept) = kept {
            kept.put(parse.take_kept(), is_copybook);
        }

        // Have we seen all program text ? This also passes the remaining
        // tokens to the token tracker, if there is one. Without the tracker
        // it reads on only to the first program text after the furthest place
        // matched, where an error points; the parse may have gone well past
        // the first program text which is left.
        let final_position = parse.final_position().clone();
        // Whether the statements which were not read are told, for which the whole text is looked through.
        let tells_unread = !self.executing && !self.as_written && !self.project.is_preprocessing(file);
        // Java only has a final frame once a rule matched a token.
        let has_final_frame = final_position.position_in_file > 0;
        let mut remaining: Vec<Data> = Vec::new();
        let mut saw_more_program_text = false;
        // The first program text after the last token which was matched: where
        // the text starts which could not be parsed.
        let mut unparsed: Option<TokenRef> = None;
        while let Some(d) = parse.source_mut().next() {
            if let Some(tracker) = parse.target_mut::<TokenTracker>() {
                tracker.push(d.clone());
            }
            if let Data::Token(t) = &d {
                if unparsed.is_none()
                    && grammars.is_program_text(cobol, &d)
                    && !grammars.behavior(cobol).can_be_skipped(&d, None)
                {
                    saw_more_program_text = true;
                    if !has_final_frame || t.start().position_in_file > final_position.position_in_file {
                        unparsed = Some(t.clone());
                    }
                }
            }
            remaining.push(d);
            if unparsed.is_some() && !self.keep_tokens && !tells_unread {
                break;
            }
        }

        // A bit more, to see whether that is a placeholder (`unfilled_near`).
        if unparsed.is_some() && !self.keep_tokens {
            for _ in 0..8 {
                let Some(d) = parse.source_mut().next() else { break };
                remaining.push(d);
            }
        }

        // Without the tracker: what the tree does not have.
        let behind: Vec<TokenRef> = remaining.iter().filter(|_| tells_unread && !self.keep_tokens).filter_map(Data::as_token).cloned().collect();
        let final_rule_stack = parse.final_rule_stack();
        let trace = || format!(" Last successful match: {}.", final_rule_stack.join(" < "));

        // Did the parser consume all input ? If not, flag the point of
        // failure as best we can: the message is just after the last token which
        // was matched starts, as in Koopa, and it also tells where the text
        // starts which could not be parsed, which can be lines after.
        let mut incomplete: Option<(usize, Option<TokenRef>)> = None;
        if accepts && saw_more_program_text {
            accepts = false;
            let mut msg = String::from("Incomplete parse.");
            if has_final_frame {
                msg.push_str(&trace());
            }
            let tokens: Vec<TokenRef> = remaining.iter().filter_map(Data::as_token).cloned().collect();
            if let Some(p) = unparsed.as_ref().and_then(|t| unfilled_near(&tokens, t)) {
                msg.push_str(&format!(" {}.", cobaltite_core::placeholders::advice(&p)));
            }
            let token = find_token_at(&remaining, &final_position);
            incomplete = Some((parse.messages().errors.len(), unparsed.clone()));
            parse.messages().error(token, msg);
        }

        // Put the tail back, so the sources see the same data as in Java.
        for d in remaining.into_iter().rev() {
            parse.source_mut().unshift(d);
        }
        parse.done();

        // [MF] Why the BASIS mechanism left nothing to compile (crate::preprocessing::basis): the program is the edit,
        // which is not there, so these are the errors, and no "Failed to parse" after them.
        let basis_errors = parse.source_mut().find_source::<BasisFindings>().map(|b| b.errors().to_vec()).unwrap_or_default();
        // The error for the text which was not read is there already, or comes below if there is no other.
        let is_not_read = !accepts;
        accepts &= basis_errors.is_empty();
        for (token, text) in basis_errors {
            parse.messages().error(token, text);
        }

        if !accepts && parse.messages().errors.is_empty() {
            let mut msg = String::from("Failed to parse.");
            if has_final_frame {
                msg.push_str(&trace());
            }
            parse.messages().error(None, msg);
        }

        let problems: Vec<String> = parse
            .source_mut()
            .find_source::<cobaltite_grammars::reserved::ReservedWords>()
            .map(|w| w.problems().to_vec())
            .unwrap_or_default();
        // cobc does not compile anything then.
        accepts &= problems.is_empty();
        for problem in problems {
            parse.messages().error(None, problem);
        }
        // Lines of which it is not known what they are, or in which area their text is
        // (`ProgramArea::problems`): a program with them is not executed.
        let mut unclear: Vec<Report> =
            parse.source_mut().find_source::<SourceCharacters>().map(|a| a.problems().to_vec()).unwrap_or_default();
        // With the message of Pro*COBOL instead where it refuses the same line.
        let refused = parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.precompiler_refused_lines().to_vec()).unwrap_or_default();
        let block = parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.precompiler_block_lines().to_vec()).unwrap_or_default();
        let executing = self.executing;
        unclear.extend(parse.source_mut().find_source::<ProgramArea>().map(|a| a.problems_but(&refused, &block, executing)).unwrap_or_default());
        // Indented lines of free format which look like directives (CompilerDirectives::indented_directives).
        unclear.extend(parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.indented_directives().to_vec()).unwrap_or_default());
        // Conditions of directives which are not understood, and those without their end (ConditionalCompilation::problems), but
        // where only the syntax of single sentences is asked for, whose names nothing defines.
        let only_syntax = self.dialect.is_some_and(|d| !d.layout_checks);
        unclear.extend(parse.source_mut().find_source::<CompilerDirectives>().filter(|_| !only_syntax).map(|d| d.condition_problems().to_vec()).unwrap_or_default());
        // Text of EXEC SQL which Pro*COBOL does not read, or perhaps reads otherwise. When executing, the lines of copybooks where a
        // block begins are among what `precompiler_problems` tells.
        if let Some(dialect) = self.dialect.filter(|d| d.pro_cobol.is_some()) {
            let replaced = parse.source_mut().find_source::<Replacing>().map(|r| r.replaced_in_sql().to_vec()).unwrap_or_default();
            let lines: Vec<_> = refused.iter().filter(|l| l.kind == "copybook").map(|l| (l.resource.as_deref(), l.line)).collect();
            let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree());
            let not_read = tree.and_then(|t| blocks_not_read(&t, &lines));
            // Text which REPLACE took away, so that no block is left to tell it.
            let taken = replaced.iter().find(|(_, over)| *over == Over::ProgramByCopybook || *over == Over::Copybook && lines.is_empty());
            unclear.extend(not_read.or(taken.map(|(t, over)| Report::at(t.start(), match over {
                Over::ProgramByCopybook => said_of_block(&format!("EXEC SQL, of which a REPLACE statement of a copybook of COPY changes text at {}", t.start()), true),
                Over::Copybook | Over::Program => said_of_block(&format!("EXEC SQL, of which REPLACE changes text in a copybook of COPY at {}", t.start()), false),
            }))));
            // REPLACE over the text of the program: whether Pro*COBOL does it is told nowhere.
            if let Some((t, _)) = replaced.iter().find(|(_, over)| *over == Over::Program) {
                let place = format!("REPLACE of text in EXEC SQL, at {}", t.start());
                match registry().decide("USR013", &Policy::all(dialect.level_of_condition_point("USR013"))) {
                    Decision::Refuse(r) => unclear.push(Report::at(t.start(), format!("not supported: {}", r.with(&place)))),
                    Decision::Accept { notice, .. } => parse.messages().warn(Some(t.clone()), format!("{place}: {}", notice.text)),
                }
            }
        }
        if self.dialect.is_some_and(|d| d.db2) {
            let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree());
            unclear.extend(tree.and_then(|t| copy_in_blocks_of_db2(&t)));
        }
        // COPY in an entry with OLDCOPY, where it is not known what becomes of the entry.
        unclear.extend(parse.source_mut().find_source::<OldCopy>().map(|o| o.refused().to_vec()).unwrap_or_default());
        // EXEC SQL in a copybook of COPY, which Pro*COBOL does not read. When executing, it is among what `precompiler_problems` tells.
        if !self.executing {
            unclear.extend(parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.precompiler_problems_of("copybook")).unwrap_or_default());
        }
        // COPY and REPLACE which stayed in the program.
        if self.project.is_preprocessing(file) {
            let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree());
            let source = parse.source_mut();
            let mut told: Vec<Option<ProblemPlace>> = source.find_source::<CopyInclude>().map(|s| s.problems().iter().map(|p| p.place.clone()).collect()).unwrap_or_default();
            told.extend(source.find_source::<Replace>().map(|s| s.problems().iter().map(|p| p.place.clone()).collect::<Vec<_>>()).unwrap_or_default());
            let mut left = Vec::new();
            tree.iter().for_each(|t| not_done(t, &mut left));
            for statement in left {
                let Some(start) = statement.start_position() else { continue };
                let is_told = told.contains(&ProblemPlace::of(&start));
                let text = statement.program_text().split_whitespace().collect::<Vec<_>>().join(" ");
                let is_replace = statement.is_node_named("replaceStatement");
                match (is_told, is_replace) {
                    // A COPY which is told stops the program as something which is missing.
                    (true, false) => {}
                    (true, true) if !self.executing => {}
                    (true, true) => unclear.push(Report::at(&start, format!("not supported: {text}, at {start}, is not done, for the reason which is told for it"))),
                    (false, _) => {
                        let why = match self.dialect.is_some_and(|d| d.has_one_replacing()) {
                            true => "the text which COPY REPLACING or REPLACE makes must have no COPY and no REPLACE statement (HRLHLHCOMP02, HRLHLHCOMP03)",
                            false => "it is in text which COPY REPLACING or REPLACE makes, or in another place where it is not looked for",
                        };
                        unclear.push(Report::at(&start, format!("not supported: {text}, at {start}, is not done: {why}")));
                    }
                }
            }
        }
        // The words which IDENTIFIERLEN of Micro Focus cuts (cobaltite_grammars::long_words): a warning for each, and what is
        // left of some is not known.
        let long = parse.source_mut().find_source::<cobaltite_grammars::reserved::ReservedWords>().map(|w| (w.long_words().cuts().to_vec(), w.long_words().problems().to_vec()));
        let (cuts, uncut) = long.unwrap_or_default();
        unclear.extend(uncut);
        for (token, text) in cuts {
            parse.messages().warn(Some(token), text);
        }
        // Copybooks in an encoding of their own with characters other than ASCII in program text.
        if let Some(own) = parse.source_mut().find_source::<crate::bad_bytes::BadByteTokens>() {
            unclear.extend(own.in_own_encoding().into_iter().map(|(t, text)| Report::at(t.start(), text)));
        }
        // What is told without a token, with its line.
        let mut reported = Reported::default();
        for told in parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.conditions_told().to_vec()).unwrap_or_default() {
            reported.saw(&told);
            parse.messages().warn(None, told.text);
        }
        for Report { text: problem, line } in unclear {
            reported.saw(&Report { text: problem.clone(), line });
            if self.executing {
                accepts = false;
                parse.messages().error(None, problem);
            } else {
                parse.messages().warn(None, problem);
            }
        }
        // Bytes which are no character of the encoding, in the source and in what it includes: a
        // program with them is not executed (crate::bad_bytes).
        let mut bad_bytes = Vec::new();
        if !bad.is_empty() {
            let splitter = LineSplitter::for_source(file, text);
            bad_bytes = crate::bad_bytes::placed(splitter.with_column_rule(columns_for(&self.project, file, self.dialect)), text, bad);
        }
        if let Some(basis) = parse.source_mut().find_source::<BasisFindings>() {
            bad_bytes.extend(basis.bad_bytes().iter().cloned());
        }
        if let Some(copy) = parse.source_mut().find_source::<CopyInclude>() {
            bad_bytes.extend(copy.bad_bytes().iter().cloned());
        }
        if let Some(sql) = parse.source_mut().find_source::<SqlInclude>() {
            bad_bytes.extend(sql.bad_bytes().iter().cloned());
        }
        if !bad_bytes.is_empty() {
            // In a comment they cannot change what runs: a warning also when executing.
            let seen = parse.source_mut().find_source::<crate::bad_bytes::BadByteTokens>().map(|s| s.seen().to_vec()).unwrap_or_default();
            let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree());
            for told in crate::bad_bytes::sorted(bad_bytes, &seen, tree.as_ref()) {
                reported.saw_bytes(&told.text);
                if self.executing && !told.in_comment {
                    accepts = false;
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
        if self.executing {
            let refused = parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.precompiler_problems()).unwrap_or_default();
            for problem in refused {
                accepts = false;
                parse.messages().error(None, problem.text);
            }
        }

        let mut dialect_uses = Vec::new();
        // The trees of what is parsed on its own, whose words strict mode may name.
        let mut parsed_apart = Vec::new();
        if accepts {
            dialect_uses.extend_from_slice(parse.dialect_uses());
            // Compiler directives, COPY and REPLACE are parsed on their own,
            // before the program is.
            let source = parse.source_mut();
            let others = [
                source.find_source::<CompilerDirectives>().map(|s| (s.dialect_uses().to_vec(), s.handled_directives().to_vec())),
                source.find_source::<CopyInclude>().map(|s| (s.dialect_uses().to_vec(), s.handled_directives().to_vec())),
                source.find_source::<SqlInclude>().map(|s| (s.dialect_uses().to_vec(), s.handled_directives().to_vec())),
                source.find_source::<Replace>().map(|s| (s.dialect_uses().to_vec(), s.handled_directives().to_vec())),
            ];
            for (uses, trees) in others.into_iter().flatten() {
                DialectUse::append(&mut dialect_uses, &uses);
                parsed_apart.extend(trees);
            }
        }
        let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree()).filter(|_| accepts);
        if let Some(dialect) = self.strict {
            for (token, text) in dialect.check(&dialect_uses, tree.as_ref(), &parsed_apart) {
                parse.messages().warn(Some(token), text);
            }
            // An empty compilation group has no word to put the objection on.
            let unplaced = if accepts { dialect.check_unplaced(parse.unplaced_dialect_uses(), tree.as_ref()) } else { Vec::new() };
            for text in unplaced {
                parse.messages().warn(None, text);
            }
            let indicators = parse.source_mut().find_source::<DebuggingIndicators>().map(|d| d.indicators().to_vec());
            for t in indicators.unwrap_or_default().into_iter().filter(|t| !dialect.has_debugging_indicator(t.text())) {
                let text = format!("{} has no debugging lines with {}.", dialect.full_title(), t.text().trim());
                parse.messages().warn(Some(t), text);
            }
        } else if let (Some(dialect), Some(tree)) = (self.dialect, tree.as_ref()) {
            // [MF] The words which 9.0 newly reserves, used as names, are told without --strict too
            // (ppu1743704978514; design/mf-9-names.md, text 1).
            for (token, text) in dialect.new_reserved_names(tree) {
                parse.messages().warn(Some(token), text);
            }
        }

        let differs = parse.source_mut().find_source::<CompilerDirectives>().is_some_and(|d| d.readings_differ());
        let source = parse.source_mut();
        let line_counts = if accepts {
            source.find_source::<LOCCount>().map(|loc| LineCounts {
                lines: loc.number_of_lines(),
                lines_with_code: loc.number_of_lines_with_code(),
                lines_with_comments: loc.number_of_lines_with_comments(),
            })
        } else {
            None
        };

        let mut preprocessed_directives = 0;
        let mut sql_includes = 0;
        let mut inclusions = self.project.is_preprocessing(file).then(Vec::new);
        let mut preprocessing: Vec<Problem> = Vec::new();
        // The codes of the source and of the members, which the preprocessing stages noted.
        let source_bytes: SourceBytes = codes.borrow().clone();
        // The warnings of the points of the BASIS mechanism which the policy accepted.
        if let Some(basis) = source.find_source::<BasisFindings>() {
            preprocessing.extend(basis.notices().iter().cloned());
        }
        if let Some(copy) = source.find_source::<CopyInclude>() {
            preprocessed_directives += copy.handled_directives().len();
            inclusions.iter_mut().for_each(|all| all.extend_from_slice(copy.inclusions()));
            preprocessing.extend(copy.problems().iter().cloned());
        }
        if let Some(sql) = source.find_source::<SqlInclude>() {
            sql_includes += sql.handled_directives().len();
            inclusions.iter_mut().for_each(|all| all.extend_from_slice(sql.inclusions()));
            preprocessing.extend(sql.problems().iter().cloned());
        }
        if let Some(replace) = source.find_source::<Replace>() {
            preprocessed_directives += replace.handled_directives().len();
            preprocessing.extend(replace.problems().iter().cloned());
        }
        // Without preprocessing, one message for all COPY, REPLACE and EXEC SQL INCLUDE statements. When executing, the
        // lowering refuses the program at each of them, and the formatter has no use for it.
        let mut inclusions = Inclusions { parsed: inclusions, ..Inclusions::default() };
        if tells_unread || self.keep_tokens {
            let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree());
            let (written, library) = match parse.target::<TokenTracker>() {
                Some(t) => statements_written(tree.as_ref(), &t.tokens, &t.trees, self.dialect),
                None => {
                    let tokens: Vec<TokenRef> = tree.iter().flat_map(|t| t.tokens()).chain(behind).collect();
                    statements_written(tree.as_ref(), &tokens, &[], self.dialect)
                }
            };
            preprocessing.extend(statements_not_read(&written).filter(|_| tells_unread));
            inclusions.written = written;
            inclusions.library = if inclusions.parsed.is_none() { library } else { Vec::new() };
        }
        // Debugging lines of which it is not known, or not told by the clause in the tree, what they are. The lowering tells its own.
        if accepts && self.debugging_mode && !self.executing && !self.as_written {
            let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree());
            preprocessing.extend(tree.iter().flat_map(|t| debugging::not_read(t, self.dialect)));
        }
        let preprocessing_problems: Vec<String> = preprocessing.iter().map(|p| p.text.clone()).collect();

        let reads = parse.reads();
        let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree());
        if let Some(tree) = &tree {
            let not_told = parse.source_mut().find_source::<CompilerDirectives>().map(|d| d.lines_not_told()).unwrap_or_default();
            let messages = parse.messages();
            reported.note(tree, messages.errors.iter().chain(&messages.warnings), &preprocessing, &not_told);
        }
        let (tokens, token_trees) = match parse.take_target::<TokenTracker>() {
            Some(t) => (Some(t.tokens), t.trees),
            None => (None, Vec::new()),
        };
        if let (Some(tree), Some(dialect)) = (&tree, self.dialect) {
            dialect.drop_ignored_exec(tree);
        }
        let (errors, warnings) = {
            let mut m = parse.messages();
            let to_messages = |v: &mut Vec<(Option<TokenRef>, String)>| {
                std::mem::take(v).into_iter().map(|(token, text)| Message { token, text, unparsed: None }).collect::<Vec<_>>()
            };
            (to_messages(&mut m.errors), to_messages(&mut m.warnings))
        };
        let mut errors = errors;
        // Any other error is one of its own, whatever copies the text.
        let is_only_part = is_not_read && errors.len() == 1 && !begins_unit;
        if let Some((i, unparsed)) = incomplete {
            if let Some(e) = errors.get_mut(i) {
                e.unparsed = unparsed;
            }
        }

        let results = ParseResults {
            file: file.map(Path::to_path_buf),
            valid: accepts,
            tree,
            is_only_part,
            tokens,
            token_trees,
            errors,
            warnings,
            dialect_uses,
            final_position,
            final_rule_stack,
            line_counts,
            preprocessed_directives,
            sql_includes,
            inclusions,
            preprocessing_problems,
            preprocessing,
            source_bytes,
            reads,
            time: Duration::ZERO,
        };
        (results, differs)
    }
}

/// The COPY and REPLACE statements which were not done, but those of a resource, which goes into the object file.
fn not_done(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    if matches!(node.name(), Some("copyStatement" | "replaceStatement")) {
        if !node.is_applied() && !node.has_child("copyResource") {
            out.push(node.clone());
        }
        return;
    }
    node.children().iter().for_each(|c| not_done(c, out));
}

/// The first token at or after `best`, else the first token.
/// The placeholder which COPY REPLACING or REPLACE did not fill in, where the text which could not be parsed starts in one or in its name.
pub fn unfilled_near(tokens: &[TokenRef], unparsed: &TokenRef) -> Option<String> {
    let at = tokens.iter().position(|t| Rc::ptr_eq(t, unparsed))?;
    cobaltite_core::placeholders::unfilled(&tokens[at.saturating_sub(6)..tokens.len().min(at + 9)])
}

fn find_token_at(data: &[Data], best: &Position) -> Option<TokenRef> {
    let mut first: Option<&TokenRef> = None;
    for d in data {
        if let Data::Token(t) = d {
            if first.is_none() {
                first = Some(t);
            }
            if t.start().position_in_file >= best.position_in_file {
                return Some(t.clone());
            }
        }
    }
    first.cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        /// How often [`CobolParser::do_parse`] was called.
        pub(super) static PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    /// MIF-085: a source is read and parsed once, as before; only one which asks for `__unix` or `__windows` (HRLHLHCOMP0N) while the platform
    /// is not known has a second reading, from that directive on, and is parsed again only if its text differs by it and did not parse.
    #[test]
    fn a_source_is_read_and_parsed_once_unless_it_asks_for_the_platform() {
        let program = |directive: &str, one: &str| format!("PROGRAM-ID. A.\nPROCEDURE DIVISION.\n{directive}\n{one}\n>>ELSE\nDISPLAY 'B'.\n>>END-IF\nGOBACK.\n");
        let bad = "THIS IS NOT COBOL.";
        let mf = Dialect::from_name("MF").unwrap();
        let unix = Dialect { platform: Some(cobaltite_rules::Platform::Unix), ..mf };
        let given = vec!["__unix".to_string()];
        // The dialect, --define, the source; how many readings there are at its end, and how many parses for each of `Platforms`: One, AllOrOne, All.
        let ask = ">>IF __unix DEFINED";
        for (dialect, defines, text, readings, parses) in [
            (mf, vec![], "PROGRAM-ID. A.\nPROCEDURE DIVISION.\nDISPLAY '__unix'.\nGOBACK.\n".to_string(), 1, [1, 1, 1]),
            (mf, vec![], program(">>IF SITE DEFINED", "DISPLAY 'A'."), 1, [1, 1, 1]),
            (mf, vec![], program(">>IF SITE NOT DEFINED", bad), 1, [1, 1, 1]),
            (unix, vec![], program(ask, bad), 1, [1, 1, 1]),
            (mf, given, program(ask, bad), 1, [1, 1, 1]),
            (mf, vec![], program(ask, "DISPLAY 'A'."), 2, [1, 1, 1]),
            (mf, vec![], program(ask, bad), 2, [2, 3, 1]),
        ] {
            let config = |platforms| ParserConfig { format: SourceFormat::FREE, dialect: Some(dialect), defines: defines.clone(), platforms, ..Default::default() };
            let parser = CobolParser::new(config(Platforms::One)).unwrap();
            let mut source = cobol_tokens_with_codes(None, &text, &parser.project, &parser.grammars, Some(dialect), Reading::default(), Default::default());
            while source.next().is_some() {}
            let of = |source: &mut Box<dyn cobaltite_core::sources::Source>| source.find_source::<CompilerDirectives>().unwrap().number_of_readings();
            assert_eq!(of(&mut source), readings, "{text}");
            for (platforms, wanted) in [Platforms::One, Platforms::AllOrOne, Platforms::All].into_iter().zip(parses) {
                PARSES.with(|n| n.set(0));
                CobolParser::new(config(platforms)).unwrap().parse_string(&text);
                assert_eq!(PARSES.with(|n| n.get()), wanted, "{platforms:?}\n{text}");
            }
        }
        // What differs always stands behind a marked directive, for which the program is refused.
        fn is_marked(tree: &Rc<Tree>) -> bool {
            tree.is_node_named("notKnown") || tree.children().iter().filter(|c| c.is_node()).any(is_marked)
        }
        for (first, differs) in [
            (">>IF __unix DEFINED\n>>DEFINE X AS 1\n>>ELSE\n>>DEFINE X AS 2\n>>END-IF", true),
            (">>IF __unix DEFINED\n>>DEFINE X AS 1\n>>END-IF", true),
            ("$IF __windows DEFINED\n$SET CONSTANT K(1)\n$END", true),
            (">>DEFINE X AS __unix", false),
            (">>IF __unix DEFINED OR __windows DEFINED\n>>DEFINE X AS 1\n>>END-IF", false),
        ] {
            let text = program(&format!("{first}\n>>IF X DEFINED"), "DISPLAY 'A'.");
            let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: Some(mf), ..Default::default() }).unwrap();
            let (results, differ) = parser.do_parse(None, &text, ParserKind::CompilationGroup, None, None, Branches::Every);
            assert_eq!(differ, differs, "{text}");
            assert!(!differ || is_marked(results.tree.as_ref().unwrap()), "{text}");
        }
        // Up to the directive there is one reading.
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: Some(mf), ..Default::default() }).unwrap();
        let text = format!("PROGRAM-ID. A.\nPROCEDURE DIVISION.\n{}", "DISPLAY 'X'.\n".repeat(50)) + &program(ask, "DISPLAY 'A'.");
        let mut source = cobol_tokens_with_codes(None, &text, &parser.project, &parser.grammars, Some(mf), Reading::default(), Default::default());
        let mut counts = Vec::new();
        while source.next().is_some() {
            counts.push(source.find_source::<CompilerDirectives>().unwrap().number_of_readings());
        }
        counts.dedup();
        assert_eq!(counts, [1, 2]);
    }

    /// `COBALTITE_DUMP_SOURCES` (tools/analyze-test-sources.sh, docs/ai/ai-loop.md): a text parsed without a
    /// file goes to `<folder>/<program>/<format>[-<dialect>]/<hash>.cbl`, once for the same text.
    #[test]
    fn texts_are_dumped_by_format_and_dialect() {
        let folder = std::env::temp_dir().join(format!("cobaltite-dump-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n";
        let free = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let path = free.dump_source_into(&folder, None, text).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert_eq!(path.parent().unwrap().file_name().unwrap(), "free");
        // The program is that of the test, without cargo's hash.
        let program = path.parent().unwrap().parent().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        assert!(program.starts_with("cobaltite_parser"), "{program}");
        assert_eq!(free.dump_source_into(&folder, None, text).unwrap(), path, "the same text, the same file");
        let mf = CobolParser::new(ParserConfig { dialect: Dialect::from_name("MF"), ..Default::default() }).unwrap();
        let fixed = mf.dump_source_into(&folder, None, text).unwrap();
        assert_eq!(fixed.parent().unwrap().file_name().unwrap(), "fixed-mf");
        assert_eq!(fixed.file_name(), path.file_name());
        let written = std::fs::read_dir(path.parent().unwrap()).unwrap().count();
        assert_eq!(written, 1, "no file of a thread is left");
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// Text read from a file is not dumped, whatever the folder: the file is there already.
    #[test]
    fn texts_are_dumped_only_without_a_file() {
        let folder = std::env::temp_dir().join(format!("cobaltite-dump-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n";
        assert_eq!(parser.dump_source_into(&folder, Some(Path::new("T.cbl")), text), None);
        assert!(!folder.exists(), "nothing is written for a text from a file");
    }
}
