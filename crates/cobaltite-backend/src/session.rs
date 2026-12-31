//! Parsing one file, from settings to `cobaltite_api` results. A session owns
//! the (non-`Send`) grammars, so it lives on a single thread.

use cobaltite_parser::Platforms;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use cobaltite_api::{ApiError, DetectVerdict, DetectedDialect, Dialect, ParseResult, ParserSettings, SourceFormat as ApiFormat, SqlPrecompiler};
use cobaltite_cobol::{SourceFormat, TabStops};
use cobaltite_copybooks::{DialogSystem, Precompiler};
use cobaltite_core::sources::line_endings;
use cobaltite_core::trees::Tree;
use cobaltite_grammars::dialects::{CodeTarget, Directives};
use cobaltite_rules::oracle::OracleOptions;
use cobaltite_parser::KeptParse;
use cobaltite_core::util::ReadBytes;
use cobaltite_rules::Rules;
use cobaltite_xpath::Mode;

use crate::convert::{self, Retained};
use crate::grammars::GrammarCache;
use crate::index;
use crate::parser::{GrammarParser, ParseOptions, ParseOutcome, Parser, PreprocessingParser, Told};

/// See [`Session::checking`].
pub struct Checking {
    pub parser: cobaltite_parser::CobolParser,
    pub text: String,
    /// What reading `text` found of its bytes (those which were no character of the encoding, and
    /// the codes of characters with more than one): for [`cobaltite_parser::CobolParser::parse_read`].
    pub read: ReadBytes,
    pub syntax: cobaltite_grammars::dialects::Dialect,
}

/// How `cobaltite format` reads a file of a project: a parser with the settings for it, without
/// preprocessing, as the formatter changes only the file itself; the encoding of the file; and
/// whether its text ends at a Ctrl-Z.
pub struct Formatting {
    pub parser: cobaltite_parser::CobolParser,
    pub encoding: String,
    pub cuts_ctrl_z: bool,
}

#[derive(Default)]
pub struct Session {
    grammars: GrammarCache,
}

impl Session {
    /// A session which shares the grammars of the set, built for the settings, with other sessions.
    pub fn with_grammars(set: Arc<crate::grammars::GrammarSet>, settings: &ParserSettings) -> Result<Session, ApiError> {
        Ok(Session { grammars: GrammarCache::sharing(set, settings)? })
    }
}

/// A parse result (with `parse_id` 0) and what is kept for queries.
pub struct Parsed {
    pub result: ParseResult,
    pub retained: Retained,
    /// The warnings of the line endings of the files read (T0411, T0429), which `result.messages` has too: for the
    /// graph of `analyze`, which has no messages of its own.
    pub endings: Vec<EndingsWarning>,
    /// The messages of the parser as `check --json` names them ([`ParseOutcome::told`]), for the graph too.
    pub told: Vec<Told>,
    /// Which text it is of; the sources which are read for it are read so too.
    pub platforms: Platforms,
}

/// Whether a file is a copybook: by its extension, or in one of the folders in which COPY of the dialect looks for copybooks, without a
/// PROGRAM-ID. These are the copybook paths and those which come after them ([`Dialect::copy_later`]: `cobcpy` or what COBOPT sets in its
/// place, COPYPATH, COPYDIR), of the `working` folder of the compiler, which an empty one is. Asked for after the file was read, with its
/// extensions of copybooks.
///
/// [`Dialect::copy_later`]: cobaltite_grammars::dialects::Dialect::copy_later
pub fn is_copybook(file: &Path, dialect: Option<&cobaltite_grammars::dialects::Dialect>, paths: &[PathBuf], cobcpy: &[PathBuf], working: &Path) -> bool {
    let whole = |p: &Path| {
        let folder = working.join(p);
        std::fs::canonicalize(if folder.as_os_str().is_empty() { Path::new(".") } else { &folder }).ok()
    };
    let is_in_folder = || {
        let here = file.parent().and_then(|f| std::fs::canonicalize(if f.as_os_str().is_empty() { Path::new(".") } else { f }).ok());
        let later = dialect.map(|d| d.copy_later(cobcpy)).unwrap_or_default();
        here.is_some() && paths.iter().chain(&later.folders).chain(&later.copy_dirs).any(|f| whole(f) == here)
    };
    cobaltite_cobol::CobolFiles::with_current(|f| f.is_copybook_file(file)) || is_in_folder() && !cobaltite_core::util::is_program(file)
}

/// [`is_copybook`] with the settings of a project.
pub fn is_copybook_of(file: &Path, settings: &ParserSettings) -> bool {
    let extensions = settings.copybook_extensions_or_default();
    let extensions: Vec<&str> = extensions.iter().map(|e| e.trim().trim_start_matches('.')).collect();
    cobaltite_cobol::files::CobolFiles::set_thread_copybook_extensions(Some(&extensions));
    let paths: Vec<PathBuf> = settings.copybook_paths.iter().map(PathBuf::from).collect();
    // One whose syntax cannot be read is told so where it is parsed.
    let dialect = syntax_of(settings).ok();
    is_copybook(file, dialect.as_ref(), &paths, &cobcpy(settings), Path::new(&settings.directives_folder))
}

/// A warning of the line endings of a file read ([`cobaltite_semantics::line_endings::decide`]): the point USR001
/// (Micro Focus) or USR002 accepted, or a lone CR with text after it, which ends no line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndingsWarning {
    /// The file, as the parse names it (the file parsed or a copybook).
    pub file: String,
    pub line: u32,
    pub column: u32,
    /// The point accepted; `None` for the warning at a lone CR (`check.source.lone-cr`).
    pub notice: Option<cobaltite_rules::unspecified::Notice>,
    pub text: String,
}

/// Sets the encoding of the sources for this thread, in which the file and its copybooks are read, and the
/// encodings which copybooks and members have of their own, by their paths (`[[override]]`s of a project,
/// cobaltite_project::file_encodings).
fn set_thread_encodings(settings: &ParserSettings) -> Result<(), ApiError> {
    cobaltite_core::util::set_thread_source_encoding(Some(&settings.encoding)).map_err(ApiError::new)?;
    cobaltite_cobol::util::set_thread_file_encodings(cobaltite_project::file_encodings(settings).map_err(ApiError::new)?);
    Ok(())
}

/// Sets for this thread how files are read with the settings: their encodings, and whether a lone CR ends a line
/// (`Dialect::cr_ends_lines`, T0411).
pub(crate) fn set_thread(settings: &ParserSettings) -> Result<(), ApiError> {
    set_thread_encodings(settings)?;
    line_endings::set_thread_cr_ends_lines(cr_ends_lines(settings));
    Ok(())
}

/// Reads a source file the way Koopa does (`Files.getReader`).
pub fn read_source(path: &str, settings: &ParserSettings) -> Result<String, ApiError> {
    read_source_checked(path, settings).map(|(text, _)| text)
}

/// As [`read_source`], to the same text, with what reading found of its bytes
/// ([`cobaltite_core::util::read_source_file_checked`]): those which are no character of the encoding, which the
/// parse is to tell, and the codes of the characters with more than one.
pub fn read_source_checked(path: &str, settings: &ParserSettings) -> Result<(String, ReadBytes), ApiError> {
    set_thread_encodings(settings)?;
    // Micro Focus leaves the Ctrl-Z after the text to EOF-1A (see `Dialect::keeps_ctrl_z`). Without a syntax, as
    // for `detect_dialect`, it is read as for the others, as it is parsed without a dialect.
    let cuts_ctrl_z = !syntax_of(settings).is_ok_and(|d| d.keeps_ctrl_z());
    // How a lone CR is read goes with the syntax of the file (Dialect::cr_ends_lines, T0411), for this thread, as the
    // encoding does: its lines, its copybooks and the parse after it.
    cobaltite_core::sources::line_endings::set_thread_cr_ends_lines(syntax_of(settings).is_ok_and(|d| d.cr_ends_lines));
    cobaltite_core::util::read_source_file_checked(path, cuts_ctrl_z).map_err(|e| ApiError::new(format!("{path}: {e}")))
}

/// Whether a lone CR ends a line of a file read with the settings (`Dialect::cr_ends_lines`: Micro Focus with USR001
/// accepted, T0411), as [`read_source_checked`] sets it for its thread: for those who count the lines of the file
/// elsewhere, as the language server (T0429).
pub fn cr_ends_lines(settings: &ParserSettings) -> bool {
    syntax_of(settings).is_ok_and(|d| d.cr_ends_lines)
}

fn has_extension(path: &str, extensions: &[String]) -> bool {
    let ext = Path::new(path).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    extensions.iter().any(|e| e.trim().trim_start_matches('.').to_lowercase() == ext)
}

/// Guesses the source format.
pub fn guess_format(text: &str) -> SourceFormat {
    if cobaltite_project::looks_fixed(text) {
        SourceFormat::FIXED
    } else {
        SourceFormat::FREE
    }
}

/// The folders to search for copybooks. Those of the project come first.
pub(crate) fn copybook_paths(settings: &ParserSettings) -> Vec<PathBuf> {
    let sql = match settings.sql {
        SqlPrecompiler::None => None,
        SqlPrecompiler::Oracle => Some(Precompiler::Oracle),
        SqlPrecompiler::Db2 => Some(Precompiler::Db2),
        SqlPrecompiler::HiRdb => Some(Precompiler::HiRdb),
        SqlPrecompiler::OpenEsql => Some(Precompiler::OpenEsql),
    };
    let dialog = match settings.dialog_system {
        cobaltite_api::DialogSystem::ByNames => DialogSystem::ByNames,
        cobaltite_api::DialogSystem::Graphical => DialogSystem::Graphical,
        cobaltite_api::DialogSystem::Character => DialogSystem::Character,
    };
    settings.copybook_paths.iter().map(PathBuf::from).chain(cobaltite_copybooks::folders(sql, dialog)).collect()
}

/// The folders of COBCPY which the settings give, in their order; an empty one is the current folder
/// of the compiler (see [`cobaltite_cobol::CobolProject::cobcpy`]).
pub(crate) fn cobcpy(settings: &ParserSettings) -> Vec<PathBuf> {
    settings.cobcpy.iter().map(PathBuf::from).collect()
}

/// The parse options for a file.
pub fn options(path: &str, text: &str, settings: &ParserSettings) -> Result<ParseOptions, ApiError> {
    if let Some(why) = settings.refused.first() {
        return Err(ApiError::new(format!("{path}: {why}")));
    }
    if let Some(why) = micro_focus_tabs_problem(settings) {
        return Err(ApiError::new(format!("{path}: {why}")));
    }
    let format = match settings.format {
        ApiFormat::Fixed => SourceFormat::FIXED,
        ApiFormat::Free => SourceFormat::FREE,
        ApiFormat::Variable => SourceFormat::VARIABLE,
        ApiFormat::Tandem => SourceFormat::TANDEM,
        // FORMAT=VARIABLE of Pro*COBOL is the format VARIABLE where no other is given (26,
        // GUID-B054DAC4); see cobaltite_rules::oracle::input_line_problem.
        ApiFormat::Auto if syntax_of(settings).is_ok_and(|d| d.pro_cobol.is_some() && d.pro_cobol_options.input.variable) => SourceFormat::VARIABLE,
        ApiFormat::Auto => guess_format(text),
    };
    let stops = settings.tab_stops.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",");
    let tab_stops = TabStops::from_csv(&stops).map_err(ApiError::new)?;
    // The default of the settings is the reading of COBOL source, which a lone CR may end too where the settings say
    // so (Dialect::cr_ends_lines, T0411): from the settings, not from what this thread last read (T0429).
    let line_endings = match settings.line_endings.trim() {
        "" => line_endings::cobol_source_with(cr_ends_lines(settings)),
        def if def == ParserSettings::default().line_endings => line_endings::cobol_source_with(cr_ends_lines(settings)),
        def => line_endings::decode_choices(def)
            .filter(|c| c.iter().any(|l| !l.is_empty()))
            .ok_or_else(|| ApiError::new(format!("Invalid line endings: {def}")))?,
    };
    Ok(ParseOptions {
        format,
        copybook: has_extension(path, &settings.copybook_extensions_or_default()),
        tab_length: settings.tab_length.max(1) as i32,
        tab_stops,
        line_endings,
        sticky_line_endings: settings.sticky_line_endings,
        preprocessing: settings.preprocessing,
        copybook_paths: copybook_paths(settings),
        // Where the compiler would be started, as for cobol.dir.
        working_folder: (!settings.directives_folder.is_empty()).then(|| PathBuf::from(&settings.directives_folder)),
        copybook_extensions: settings.copybook_extensions_or_default(),
        copy_extensions_first: settings.copybook_extensions.clone().unwrap_or_default(),
        strict: if settings.strict { Some(syntax_of(settings)?) } else { None },
        // Without strict mode it does not have to be known.
        dialect: syntax_of(settings).ok(),
        executing: false,
        debugging_mode: true,
        platforms: Platforms::All,
        symbols: match settings.sql {
            SqlPrecompiler::Oracle => {
                let levels: Vec<&[String]> = settings.precompiler_options.iter().map(Vec::as_slice).collect();
                cobaltite_rules::oracle::define_symbols(&levels)
            }
            _ => Vec::new(),
        },
        // INCLUDE= of Pro*COBOL, for EXEC SQL INCLUDE only (19c, 14.7.24, GUID-FEDE115B).
        sql_include_folders: match settings.sql {
            SqlPrecompiler::Oracle => {
                let levels: Vec<&[String]> = settings.precompiler_options.iter().map(Vec::as_slice).collect();
                cobaltite_rules::oracle::include_folders(&levels).into_iter().map(|l| l.into_iter().map(PathBuf::from).collect()).collect()
            }
            _ => Vec::new(),
        },
        // COBCPY as the settings give it: the environment of this process is not read.
        cobcpy: cobcpy(settings),
        target: CodeTarget::Native,
        read: None,
    })
}

/// The rules which the settings ask for, with the version of their syntax, as `MF:LEVEL-12`: see
/// [`Rules::with_syntax`].
pub fn rules(settings: &ParserSettings) -> Result<Arc<Rules>, ApiError> {
    // Settings which cannot be taken (ParserSettings::refused) give no rules.
    if let Some(why) = settings.refused.first() {
        return Err(ApiError::new(why.clone()));
    }
    // The same as the project decides its tabs by (cobaltite_project::syntax_of).
    cobaltite_project::rules_of(settings).map_err(ApiError::new)
}

/// The dialect of the grammars whose syntax the settings ask for: that of
/// [`cobaltite_project::syntax_of`], by which a project takes or refuses its tab length too, with
/// what Pro*COBOL and OpenESQL add.
pub(crate) fn syntax_of(settings: &ParserSettings) -> Result<cobaltite_grammars::dialects::Dialect, ApiError> {
    // Settings which cannot be taken (ParserSettings::refused) give no syntax, as they give no rules.
    if let Some(why) = settings.refused.first() {
        return Err(ApiError::new(why.clone()));
    }
    let dialect = cobaltite_project::syntax_of(settings).map_err(ApiError::new)?;
    // Pro*COBOL: the version whose SQL strict mode checks, the latest if none is given.
    let pro_cobol = (settings.sql == SqlPrecompiler::Oracle).then(|| match settings.pro_cobol.as_str() {
        "" => cobaltite_grammars::pro_cobol::LATEST,
        v => v,
    });
    let dialect = dialect.with_pro_cobol(pro_cobol).map_err(ApiError::new)?;
    // Its options from outside the sources which strict mode follows: SQLCHECK and COMMON_PARSER.
    let levels: Vec<&[String]> = settings.precompiler_options.iter().map(Vec::as_slice).collect();
    let dialect = dialect.with_pro_cobol_options(&levels).map_err(ApiError::new)?;
    // OpenESQL: its keywords as names in SQL.
    let dialect = dialect.with_open_esql(settings.sql == SqlPrecompiler::OpenEsql).with_db2(settings.sql == SqlPrecompiler::Db2);
    // The policy for behaviour no manual settles, for the points met while the lines are read.
    let policy = cobaltite_project::policy_of(settings).map_err(ApiError::new)?;
    Ok(dialect.with_unspecified(&policy))
}

/// Why the tab length or tab stops of the settings cannot be taken: a tab of Micro Focus is what
/// SOURCETABSTOP from outside the source tells, every 8 columns without it, one column with
/// NO-SOURCETABSTOP (HRCDRHCDIRCE of Visual COBOL 11.0), and it has no tab length of its own. A tab
/// length which differs from that, and any tab stops, would not count, and are refused rather than
/// ignored, as --tab-length and --tab-stops are on the command line. A project sets the tab length
/// to that where its `tab-length` is not set (cobaltite_project::Project::settings_for). By the
/// syntax, as the project decides it: rules which name another one with the dialect of Micro Focus
/// keep the tab length, and rules which name that of Micro Focus with another dialect do not.
pub(crate) fn micro_focus_tabs_problem(settings: &ParserSettings) -> Option<String> {
    // Settings whose syntax or directives cannot be read are told elsewhere.
    let (every, stops) = syntax_of(settings).ok()?.own_tab_length()?;
    let given = match (settings.tab_length != every, !settings.tab_stops.is_empty()) {
        (false, false) => return None,
        (true, false) => format!("tab length {}", settings.tab_length),
        (false, true) => "tab stops".to_string(),
        (true, true) => format!("tab length {} and tab stops", settings.tab_length),
    };
    Some(format!(
        "{given} in the settings: the tab stops of Micro Focus are those of SOURCETABSTOP (HRCDRHCDIRCE), here {stops}; \
         set the tab length to {every} without tab stops, or give SOURCETABSTOP\"n\" in the directives or in cobol.dir."
    ))
}

/// The directives of Micro Focus from outside the sources: those of `cobol.dir` and the
/// settings, with the folders where files of directives are looked for.
/// See [`cobaltite_project::outside_directives`].
pub fn directives(settings: &ParserSettings) -> Result<Arc<Directives>, ApiError> {
    cobaltite_project::outside_directives(settings).map(Arc::new).map_err(ApiError::new)
}

/// The options of Pro*COBOL from outside the sources, by the levels of the settings.
pub fn oracle(settings: &ParserSettings) -> Result<OracleOptions, ApiError> {
    // Settings which cannot be taken (ParserSettings::refused) give no options, as they give no rules: CONFIG= of a file
    // which cannot be read is still among them.
    if let Some(why) = settings.refused.first() {
        return Err(ApiError::new(why.clone()));
    }
    if settings.sql != SqlPrecompiler::Oracle {
        return match settings.precompiler_options.iter().all(Vec::is_empty) {
            true => Ok(OracleOptions::default()),
            false => Err(ApiError::new("Precompiler options are only for Pro*COBOL: sql = \"oracle\".")),
        };
    }
    let levels: Vec<&[String]> = settings.precompiler_options.iter().map(Vec::as_slice).collect();
    let options = OracleOptions::of(&levels).map_err(ApiError::new)?;
    // The release, for the texts of the messages: the latest if none is given, as for the syntax.
    let version = if settings.pro_cobol.is_empty() { cobaltite_grammars::pro_cobol::LATEST } else { settings.pro_cobol.as_str() };
    let release = cobaltite_rules::oracle::release_of(version).ok_or_else(|| ApiError::new(format!("{version} is not a version of Pro*COBOL")))?;
    options.for_release(&levels, release).map(|o| o.of_version(version)).map_err(ApiError::new)
}

/// Whether the lines end as the parser of cobaltite_parser reads them.
fn has_usual_line_endings(opts: &ParseOptions, settings: &ParserSettings) -> bool {
    opts.line_endings == line_endings::cobol_source_with(cr_ends_lines(settings)) && settings.sticky_line_endings == ParserSettings::default().sticky_line_endings
}

fn first(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    if node.is_node_named(name) {
        return Some(node.clone());
    }
    node.children().iter().find_map(|c| first(c, name))
}

impl Session {
    /// The parser to use for the given settings: the full `CobolParser` port
    /// when preprocessing is on or `is_full`, the plain grammar parser otherwise.
    fn parser(&mut self, settings: &ParserSettings, is_full: bool) -> Result<Box<dyn Parser>, ApiError> {
        let set = self.grammars.get(settings)?;
        if settings.preprocessing || is_full {
            return Ok(Box::new(PreprocessingParser { grammars: set.grammars.clone() }));
        }
        Ok(Box::new(GrammarParser { grammars: set.grammars.clone(), cobol: set.ids.cobol }))
    }

    /// Parses `text` as the contents of `path`.
    pub fn parse_text(&mut self, path: &str, text: String, settings: &ParserSettings) -> Result<Parsed, ApiError> {
        self.parse(path, text, None, settings, None, false, Platforms::One)
    }

    /// As [`Session::parse_text`], for text read with [`read_source_checked`]: `read` is what reading
    /// found of its bytes, the bad ones which the messages tell and the codes of characters with more than one.
    /// A file whose lines do not all end alike, which USR001 (Micro Focus) or USR002 decides (T0411): refused,
    /// nothing of it is given, only why, so neither the parse of the desktop application nor the graph and the index
    /// of `analyze` and `export` have it; accepted, the warning of its point is in the messages and in
    /// [`Parsed::endings`], with one at each lone CR with text after it (T0429).
    pub fn parse_read(&mut self, path: &str, text: String, read: ReadBytes, settings: &ParserSettings) -> Result<Parsed, ApiError> {
        self.parse_read_with(path, text, read, settings, false, Platforms::One)
    }

    /// [`Session::parse_read`]; `as_check`: with the parser of `check` ([`Session::checking`]), without preprocessing too.
    fn parse_read_with(&mut self, path: &str, text: String, read: ReadBytes, settings: &ParserSettings, as_check: bool, platforms: Platforms) -> Result<Parsed, ApiError> {
        let mut parsed = self.parse(path, text, Some(read), settings, None, as_check, platforms)?;
        let outside = directives(settings)?;
        let terminal = parsed.retained.tree.as_ref().is_some_and(|t| cobaltite_semantics::names_terminal_format(t, &outside));
        let found = cobaltite_semantics::line_endings::decide(&parsed.retained.source_bytes, &*rules(settings)?, terminal);
        let file = |p: &cobaltite_semantics::line_endings::Place| p.file.as_deref().unwrap_or(path).to_string();
        if let Some((p, text)) = found.refused.into_iter().next() {
            return Err(ApiError::new(format!("{}:{}:{}: {text}", file(&p), p.line, p.column)));
        }
        let accepted = found.accepted.into_iter().map(|(n, p)| (Some(n.clone()), p, n.text));
        let lone = found.warnings.into_iter().map(|(p, text)| (None, p, text));
        for (notice, p, text) in accepted.chain(lone) {
            let (line, column) = (p.line.max(0) as u32, p.column.max(0) as u32);
            parsed.result.messages.push(cobaltite_api::Message {
                severity: cobaltite_api::Severity::Warning,
                text: text.clone(),
                line: Some(line),
                column: Some(column),
                start: None,
                end: None,
                token_text: None,
                resource: Some(file(&p)),
            });
            parsed.endings.push(EndingsWarning { file: file(&p), line, column, notice, text });
        }
        Ok(parsed)
    }

    /// As [`Session::parse_text`], but for a file which is being changed: what is
    /// `kept` makes it faster the next time. What is only there to be shown is
    /// left out: the tree, and the categories and tags of the tokens.
    pub fn parse_again(
        &mut self,
        path: &str,
        text: String,
        settings: &ParserSettings,
        kept: &mut KeptParse,
    ) -> Result<Parsed, ApiError> {
        self.parse(path, text, None, settings, Some(kept), false, Platforms::One)
    }

    fn parse(
        &mut self,
        path: &str,
        text: String,
        read: Option<ReadBytes>,
        settings: &ParserSettings,
        kept: Option<&mut KeptParse>,
        as_check: bool,
        platforms: Platforms,
    ) -> Result<Parsed, ApiError> {
        let started = Instant::now();
        // Copybooks get read while parsing, with the reading of a lone CR of these settings (T0411), whatever this
        // thread read before: the text of an editor too, which read_source_checked did not read (T0429).
        set_thread(settings)?;
        let outside = directives(settings)?;
        // First, as it tells the settings which cannot be taken, with the file.
        let opts = ParseOptions { read, platforms, ..options(path, &text, settings)? };
        let oracle = oracle(settings)?;
        let encoding = convert::program_encoding(Path::new(path), settings)?;
        let format = match opts.format {
            SourceFormat::FIXED => ApiFormat::Fixed,
            SourceFormat::FREE => ApiFormat::Free,
            SourceFormat::VARIABLE => ApiFormat::Variable,
            SourceFormat::TANDEM => ApiFormat::Tandem,
        };
        let parser = self.parser(settings, as_check && has_usual_line_endings(&opts, settings))?;
        let is_shown = kept.is_none();
        let mut outcome = parser.parse(&text, path, &opts, kept);
        let accepted = outcome.accepted;
        let told = std::mem::take(&mut outcome.told);
        // As check has it: a copybook which cannot be read alone is no fault (HRLHLHCOMP02).
        let is_only_part = outcome.is_only_part && is_copybook_of(Path::new(path), settings);
        let mode = if settings.java_xpath { Mode::Java } else { Mode::Standard };
        let mut c = convert::convert(outcome, path, mode, settings, encoding, outside, oracle, is_shown);
        index::place_missing_copybooks(&c.retained, settings, &mut c.messages)?;
        if is_only_part {
            for m in c.messages.iter_mut().filter(|m| m.severity == cobaltite_api::Severity::Error) {
                m.severity = cobaltite_api::Severity::Info;
                m.text = cobaltite_semantics::source_units::copybook_part(&m.text);
            }
            c.messages.sort_by_key(|m| m.severity == cobaltite_api::Severity::Info);
        }
        let result = ParseResult {
            parse_id: 0,
            file: path.to_string(),
            name: Path::new(path).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
            text,
            format,
            tab_length: settings.tab_length.max(1),
            tab_stops: settings.tab_stops.clone(),
            valid_input: accepted,
            is_only_part,
            tokens: c.tokens,
            expansions: c.expansions,
            tree: c.tree,
            outline: c.outline,
            messages: c.messages,
            metrics: c.metrics,
            elapsed_ms: started.elapsed().as_millis() as u64,
        };
        Ok(Parsed { result, retained: c.retained, endings: Vec::new(), told, platforms })
    }

    /// Parses a file which is to be executed, without preparing anything to show it.
    pub fn outcome(&mut self, path: &str, settings: &ParserSettings, target: CodeTarget) -> Result<ParseOutcome, ApiError> {
        // Copybooks are read with the same encoding, which this sets.
        let (text, read) = read_source_checked(path, settings)?;
        let opts = ParseOptions { executing: true, platforms: Platforms::One, target, read: Some(read), ..options(path, &text, settings)? };
        Ok(self.parser(settings, false)?.parse(&text, path, &opts, None))
    }

    /// How `cobaltite check` reads a file of a project: a parser with the settings for it, which
    /// gives the messages of strict mode among the warnings and what they were found in apart
    /// (`ParseResults::dialect_uses`), as a [`ParseOutcome`] does not; the text, read with the
    /// encoding of the settings, which this sets for the thread, as the copybooks are read with
    /// it too; and the syntax of the file. `platforms`: see [`cobaltite_parser::ParserConfig::platforms`].
    pub fn checking(&mut self, path: &str, settings: &ParserSettings, platforms: Platforms) -> Result<Checking, ApiError> {
        let (text, read) = read_source_checked(path, settings)?;
        let parser = self.parser_for_text(path, &text, settings, None, true, platforms)?;
        Ok(Checking { parser, text, read, syntax: syntax_of(settings)? })
    }

    /// As [`Session::checking`], for `cobaltite format`: never with preprocessing, and with its debugging lines as they are written.
    pub fn formatting(&mut self, path: &str, settings: &ParserSettings) -> Result<Formatting, ApiError> {
        let text = read_source(path, settings)?;
        let parser = self.parser_for_text(path, &text, settings, Some(false), false, Platforms::All)?;
        let cuts_ctrl_z = !syntax_of(settings).is_ok_and(|d| d.keeps_ctrl_z());
        Ok(Formatting { parser, encoding: settings.encoding.clone(), cuts_ctrl_z })
    }

    /// The parser of [`Session::checking`] for a file and its text; `preprocessing`, if given, in
    /// place of that of the settings. `debugging_mode`: see [`cobaltite_parser::ParserConfig::debugging_mode`].
    fn parser_for_text(&mut self, path: &str, text: &str, settings: &ParserSettings, preprocessing: Option<bool>, debugging_mode: bool, platforms: Platforms) -> Result<cobaltite_parser::CobolParser, ApiError> {
        let opts = options(path, text, settings)?;
        // The parser of cobaltite_parser does not take them for one parse; only the GrammarParser does.
        if !has_usual_line_endings(&opts, settings) {
            return Err(ApiError::new("check, lint and format do not read with other line endings than the usual ones yet."));
        }
        let extensions: Vec<&str> = opts.copybook_extensions.iter().map(|e| e.trim().trim_start_matches('.')).collect();
        cobaltite_cobol::files::CobolFiles::set_thread_copybook_extensions(Some(&extensions));
        let config = cobaltite_parser::ParserConfig {
            format: opts.format,
            preprocessing: preprocessing.unwrap_or(opts.preprocessing),
            copybook_paths: opts.copybook_paths,
            working_folder: opts.working_folder,
            copy_extensions_first: opts.copy_extensions_first,
            tab_length: opts.tab_length,
            tab_stops: opts.tab_stops,
            build_trees: true,
            strict: opts.strict,
            dialect: opts.dialect,
            debugging_mode,
            platforms,
            symbols: opts.symbols,
            sql_include_folders: opts.sql_include_folders,
            cobcpy: opts.cobcpy,
            ..Default::default()
        };
        let set = self.grammars.get(settings)?;
        cobaltite_parser::CobolParser::with_grammars(config, set.grammars.clone()).map_err(|e| ApiError::new(format!("Invalid parser settings: {e}")))
    }

    /// Parses an SQL statement, as it would be in a program. Gives the tree of
    /// the `execSQLStatement`.
    pub fn parse_sql(&self, sql: &str) -> Option<Rc<Tree>> {
        let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\nEXEC SQL\n{sql}\nEND-EXEC.\n");
        let settings = ParserSettings { format: ApiFormat::Free, preprocessing: false, ..Default::default() };
        let opts = options("", &text, &settings).ok()?;
        let set = self.grammars.latest()?;
        let outcome = GrammarParser { grammars: set.grammars.clone(), cobol: set.ids.cobol }.parse(&text, "", &opts, None);
        first(&outcome.tree?, "execSQLStatement")
    }

    /// For the overview, which tells no refusal of a program: with the branches of all platforms.
    pub fn parse_file(&mut self, path: &str, settings: &ParserSettings) -> Result<Parsed, ApiError> {
        self.parse_file_for(path, settings, Platforms::All)
    }

    /// For who says which text it takes: the index, and the source of a class, which is read as the source which needs it.
    pub fn parse_file_for(&mut self, path: &str, settings: &ParserSettings, platforms: Platforms) -> Result<Parsed, ApiError> {
        // The line endings are decided by parse_read (T0411).
        let (text, bad) = read_source_checked(path, settings)?;
        self.parse_read_with(path, text, bad, settings, false, platforms)
    }

    /// [`Session::parse_file`] with the parser of `check`, whose messages the graph tells: without preprocessing the
    /// plain grammar parser finds fewer. With other line endings than the usual ones, which check does not read, it
    /// is the plain one.
    pub fn parse_file_as_check(&mut self, path: &str, settings: &ParserSettings) -> Result<Parsed, ApiError> {
        let (text, bad) = read_source_checked(path, settings)?;
        self.parse_read_with(path, text, bad, settings, true, Platforms::AllOrOne)
    }

    /// For which compiler a file was written, by what is in it: as `cobaltite detect`
    /// tells, for the one file. It is parsed without a dialect, as the detector needs.
    pub fn detect_dialect(&mut self, path: &str, settings: &ParserSettings) -> Result<DetectedDialect, ApiError> {
        use cobaltite_parser::detect::{Detector, Verdict};
        let text = read_source(path, settings)?;
        let opts = options(path, &text, settings)?;
        let set = self.grammars.get(settings)?;
        let extensions: Vec<&str> = opts.copybook_extensions.iter().map(|e| e.trim().trim_start_matches('.')).collect();
        cobaltite_cobol::files::CobolFiles::set_thread_copybook_extensions(Some(&extensions));
        let config = cobaltite_parser::ParserConfig {
            format: opts.format,
            preprocessing: opts.preprocessing,
            copybook_paths: opts.copybook_paths,
            working_folder: opts.working_folder,
            tab_length: opts.tab_length,
            tab_stops: opts.tab_stops,
            build_trees: true,
            keep_tokens: true,
            dialect: None,
            symbols: opts.symbols,
            sql_include_folders: opts.sql_include_folders,
            cobcpy: opts.cobcpy,
            ..Default::default()
        };
        let parser = cobaltite_parser::CobolParser::with_grammars(config, set.grammars.clone())
            .map_err(|e| ApiError::new(format!("Invalid parser settings: {e}")))?;
        let mut detector = Detector::default();
        detector.add(path, &parser.parse_text(Some(Path::new(path)), &text));
        let report = detector.report();
        let title = |name: &str| cobaltite_parser::DIALECTS.iter().find(|d| d.name == name).map(|d| d.title.to_string());
        let (verdict, syntax) = match report.verdict {
            Verdict::Certain(d) => (DetectVerdict::Certain, Some(d)),
            Verdict::Probable(d) => (DetectVerdict::Probable, Some(d)),
            Verdict::Open => (DetectVerdict::Open, None),
            Verdict::Common => (DetectVerdict::Common, None),
            Verdict::Unknown => (DetectVerdict::Unknown, None),
        };
        let candidates: Vec<String> = match verdict {
            DetectVerdict::Open => report.candidates.iter().map(|(d, _)| d.name.to_string()).collect(),
            _ => Vec::new(),
        };
        let fits = match syntax {
            Some(d) => settings_of(d),
            None => candidates.iter().flat_map(|d| settings_of(d)).collect(),
        };
        let evidence = report.exclusive.first().or(report.hints.first());
        Ok(DetectedDialect {
            configured: settings.dialect,
            verdict,
            syntax: syntax.map(str::to_string),
            title: syntax.and_then(title),
            candidates,
            fits,
            why: evidence.map(|e| e.what.clone()),
            line: evidence.map(|e| e.line),
        })
    }
}

/// The dialects of the settings which have the syntax of the given name.
fn settings_of(syntax: &str) -> Vec<Dialect> {
    match syntax {
        "IBM" => vec![Dialect::Ibm],
        "MF" => vec![Dialect::Mf],
        "FUJITSU" => vec![Dialect::Fujitsu, Dialect::Fujitsu64],
        "HITACHI" => vec![Dialect::Hitachi, Dialect::Hitachi64],
        "GC" => vec![Dialect::Gc],
        "ISO" => vec![Dialect::Iso1985],
        "RM" => vec![Dialect::Rm],
        _ => Vec::new(),
    }
}
