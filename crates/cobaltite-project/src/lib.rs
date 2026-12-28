//! Cobaltite projects: a folder with COBOL sources, and the `cobaltite.toml` in it
//! which says where the sources and copybooks are and how to read them.
//!
//! A folder without a `cobaltite.toml` is a project too: [`detect`] finds settings
//! for it, and proposes a `cobaltite.toml`.
//!
//! All paths in a `cobaltite.toml` are relative to the folder it is in.

mod cache;
mod class_sources;
mod config;
mod detect;
mod workspace;

use std::path::{Component, Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use cobaltite_api::{ParserSettings, ProjectFile, ProjectFileKind};
use cobaltite_core::sources::canonical_name;

pub use config::{update, Config, ConfigError, Copybooks, Lint, LintValue, Override, ParserSection, ProjectSection, Source, Unspecified};
pub use detect::{detect, looks_fixed, Detected};
pub use workspace::{ProjectInfo, Refresh, Workspace};
#[doc(hidden)]
pub use cache::without_cache;
pub use class_sources::ProjectClasses;
pub use cobaltite_rules::oracle_config::Source as OptionSource;

/// ORACLE_HOME, below which the system configuration file of Pro*COBOL is. The unit tests of this crate do not depend on an
/// Oracle of the machine; tests/oracle_home.rs has that.
fn oracle_home() -> Option<PathBuf> {
    std::env::var_os("ORACLE_HOME").filter(|_| !cfg!(test)).map(PathBuf::from)
}

/// The encoding of the configuration files of Pro*COBOL: that of the sources.
fn config_encoding(s: &ParserSettings) -> Option<String> {
    Some(s.encoding.trim()).filter(|e| !e.is_empty()).map(str::to_string).or_else(cobaltite_core::util::source_encoding)
}

/// The name of the file which defines a project.
pub const FILE_NAME: &str = "cobaltite.toml";

/// The nearest folder around a file which has a `cobaltite.toml`.
pub fn root_of(file: &Path) -> Option<&Path> {
    file.ancestors().skip(1).find(|p| !p.as_os_str().is_empty() && p.join(FILE_NAME).is_file())
}

/// A project folder with its configuration.
#[derive(Debug, Clone)]
pub struct Project {
    root: PathBuf,
    config: Config,
    exclude: GlobSet,
    overrides: Vec<GlobSet>,
    /// Whether the settings are those which [`detect`] found, as the folder has no `cobaltite.toml`.
    detected: bool,
}

impl Project {
    /// Reads the `cobaltite.toml` of a folder. Without one, the settings are those
    /// which [`detect`] finds.
    pub fn open(root: &Path) -> Result<Project, ConfigError> {
        match std::fs::read_to_string(root.join(FILE_NAME)) {
            Ok(text) => Project::new(root, Config::parse(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Project::new(root, detect(root).config).map(|p| Project { detected: true, ..p }),
            Err(e) => Err(ConfigError::new(format!("Cannot read {FILE_NAME}: {e}"))),
        }
    }

    pub fn new(root: &Path, config: Config) -> Result<Project, ConfigError> {
        // A configuration from the desktop application or from code has not been through Config::parse.
        config.check_unspecified()?;
        let exclude = globs(&config.project.exclude)?;
        let overrides = config.overrides.iter().map(|o| globs(&o.files)).collect::<Result<_, _>>()?;
        Ok(Project { root: canonical(root), config, exclude, overrides, detected: false })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Whether the folder has no `cobaltite.toml`, so that the settings are those which [`detect`] found.
    pub fn is_detected(&self) -> bool {
        self.detected
    }

    /// The encoding which the `cobaltite.toml` gives a file: that of the last `[[override]]` for it which
    /// gives one, else `encoding` of `[source]` if it is not empty. None without a `cobaltite.toml`, where
    /// [`detect`] only guessed it.
    pub fn gives_encoding(&self, path: &Path) -> Option<String> {
        if self.detected {
            return None;
        }
        let relative = self.relative(path);
        let matching = self.config.overrides.iter().zip(&self.overrides).filter(|(_, globs)| relative.as_ref().is_some_and(|r| globs.is_match(r)));
        let own = matching.filter_map(|(o, _)| o.encoding.clone()).last();
        own.or_else(|| Some(self.config.source.encoding.trim().to_string()).filter(|e| !e.is_empty()))
    }

    /// Where COBALTITE_ENCODING names another encoding than the `cobaltite.toml` gives a file
    /// ([`Project::gives_encoding`]), which the file is read in: what to tell. `--encoding` is refused with a
    /// project; COBALTITE_ENCODING is taken where the project has no `cobaltite.toml`, or one which gives none.
    pub fn environment_disagrees(&self, path: &Path) -> Option<String> {
        // One which is no encoding is told, not compared (cobaltite_core::util::environment_encoding); without a
        // cobaltite.toml the settings of the file refuse it (settings_with), which tells it once.
        let wanted = match cobaltite_core::util::environment_encoding() {
            Ok(wanted) => wanted?,
            Err(why) => return (!self.detected).then_some(why),
        };
        let own = self.gives_encoding(path)?;
        (!same_encoding(&own, &wanted)).then(|| {
            let toml = self.root.join(FILE_NAME);
            match cobaltite_core::util::has_byte_order_mark(path) == Some(true) && !cobaltite_core::util::is_utf8(Some(&own)) {
                // The mark makes the file UTF-8 (GUID-8D8BB85B); the encoding of the project is that of its copybooks.
                true => format!(
                    "{} is read in UTF-8 by its byte order mark (GUID-8D8BB85B), and its copybooks without one in {own}, the \
                     encoding which {} gives it, not in {wanted} of COBALTITE_ENCODING",
                    path.display(),
                    toml.display()
                ),
                false => format!("{} is read in {own}, the encoding which {} gives it, not in {wanted} of COBALTITE_ENCODING", path.display(), toml.display()),
            }
        })
    }

    /// The name from the configuration, else that of the folder.
    pub fn name(&self) -> String {
        if !self.config.project.name.trim().is_empty() {
            return self.config.project.name.trim().to_string();
        }
        self.root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "COBOL".into())
    }

    fn resolve(&self, path: &str) -> PathBuf {
        canonical(&normalize(&self.root.join(path)))
    }

    /// With the full path of those which are files.
    fn rules(&self, names: &[String]) -> Vec<String> {
        let full = |n: &String| match n.to_lowercase().ends_with(".toml") {
            true => self.resolve(n).to_string_lossy().into_owned(),
            false => n.clone(),
        };
        names.iter().map(full).collect()
    }

    pub fn copybook_folders(&self) -> Vec<PathBuf> {
        self.config.copybooks.paths.iter().map(|p| self.resolve(p)).collect()
    }

    /// Folders which the configuration names but which are not there, as
    /// they are written in it.
    pub fn missing_folders(&self) -> Vec<String> {
        let mut named: Vec<&String> = self.config.project.sources.iter().chain(&self.config.copybooks.paths).collect();
        if !self.config.parser.grammars.is_empty() {
            named.push(&self.config.parser.grammars);
        }
        named.into_iter().filter(|p| !self.resolve(p).is_dir()).cloned().collect()
    }

    /// A path relative to the project folder, with forward slashes. `None`
    /// if it is outside of it.
    pub fn relative(&self, path: &Path) -> Option<String> {
        let rest = path.strip_prefix(&self.root).ok()?;
        Some(rest.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
    }

    /// The settings for a file. The last exception which has something to
    /// say about it wins. With PREPROCESS(cobsql), as [`Project::settings_with`] has it.
    pub fn settings_for(&self, path: &Path) -> ParserSettings {
        self.settings_with(path, &[])
    }

    /// As [`Project::settings_for`], with PREPROCESS(cobsql) at the start of `text`, the file as an editor has it
    /// and not as it is saved: a `$SET P(cobsql)` added or removed there counts before it is saved. The language
    /// server gives it the text of an open document. Its lines are taken as the bytes which they have in the
    /// encoding of the file (cobaltite_rules::cobsql::leading_sets_of_text).
    pub fn settings_of_text(&self, path: &Path, text: &str) -> ParserSettings {
        self.settings_from(path, &[], Some(text))
    }

    /// As [`Project::settings_for`], with the options for Pro*COBOL of the command line after those of the
    /// configuration. PREPROCESS(cobsql) of Micro Focus, in the directives from outside the source or at its start,
    /// makes the precompiler of Oracle, Pro*COBOL, run (qfm1742952511753): then `sql` is Oracle, and the options
    /// which it passes to Pro*COBOL are the lowest level of them. Where that cannot be (another `sql` than
    /// `none`, the default; an option for Pro*COBOL named there and elsewhere too, see
    /// cobaltite_rules::cobsql::named_twice; NOPREPROCESS with it), the settings are those of the configuration
    /// with the reason in `refused`, so that the file is not read with them and the reason is told. The options of the
    /// configuration files of Pro*COBOL are in them, below all others (cobaltite_rules::oracle_config).
    pub fn settings_with(&self, path: &Path, command_line: &[String]) -> ParserSettings {
        self.settings_from(path, command_line, None)
    }

    /// [`Project::settings_with`], with the start of the source from `text` where there is one, else from the file.
    fn settings_from(&self, path: &Path, command_line: &[String], text: Option<&str>) -> ParserSettings {
        let (mut s, format) = self.given(path, command_line);
        match self.with_cobsql(path, s.clone(), format, text).and_then(|s| self.with_config_files(path, s)) {
            Ok(chosen) => chosen,
            Err(why) => {
                // An unknown COBALTITE_ENCODING may be refused already (configured): told once.
                if !s.refused.contains(&why) {
                    s.refused.push(why);
                }
                s
            }
        }
    }

    /// The settings of the configuration with the options of the command line, and the format in which the start of the
    /// file is looked through for PREPROCESS(cobsql).
    fn given(&self, path: &Path, command_line: &[String]) -> (ParserSettings, cobaltite_api::SourceFormat) {
        let mut s = self.configured(path);
        if !command_line.is_empty() {
            s.precompiler_options.push(command_line.to_vec());
            self.imply_format(path, &mut s);
        }
        // The format may be that of FORMAT=VARIABLE in a configuration file of Pro*COBOL.
        let format = self.with_config_files(path, s.clone()).map_or(s.format, |s| s.format);
        (s, format)
    }

    /// The version of Pro*COBOL for a file, and its options by level, the lowest first, as [`Project::settings_with`] has
    /// them, with where each is from; `None` where Pro*COBOL is not the precompiler. An error where the settings cannot be
    /// taken.
    pub fn precompiler_option_sources(&self, path: &Path, command_line: &[String]) -> Result<Option<(String, Vec<Vec<(String, OptionSource)>>)>, String> {
        let (s, format) = self.given(path, command_line);
        let from_command_line = usize::from(!command_line.is_empty());
        let configured = s.precompiler_options.len() - from_command_line;
        let s = self.with_cobsql(path, s, format, None)?;
        if s.sql != cobaltite_api::SqlPrecompiler::Oracle {
            return Ok(None);
        }
        // PREPROCESS(cobsql) puts its level below the others.
        let cobsql = s.precompiler_options.len() - from_command_line - configured;
        let source = |level: usize| match level {
            l if l < cobsql => OptionSource::Cobsql,
            l if l < cobsql + configured => OptionSource::Project,
            _ => OptionSource::CommandLine,
        };
        let levels = s.precompiler_options.iter().enumerate().map(|(i, l)| l.iter().map(|o| (o.clone(), source(i))).collect()).collect();
        let version = if s.pro_cobol.is_empty() { cobaltite_grammars::pro_cobol::LATEST } else { s.pro_cobol.as_str() };
        let release = cobaltite_rules::oracle::release_of(version).ok_or_else(|| format!("unknown version of Pro*COBOL `{version}`"))?;
        let levels = cobaltite_rules::oracle_config::with_sources(levels, release, &self.root, oracle_home().as_deref(), config_encoding(&s).as_deref())?;
        Ok(Some((version.to_string(), levels)))
    }

    /// `s` with what PREPROCESS(cobsql) says for the file, see [`Project::settings_with`]: at the start of `text`
    /// where there is one, else of the file as it is saved.
    /// The lines are in `format`.
    fn with_cobsql(&self, path: &Path, mut s: ParserSettings, format: cobaltite_api::SourceFormat, text: Option<&str>) -> Result<ParserSettings, String> {
        use cobaltite_rules::cobsql::{named_twice, of_source_in, of_text_in, Layout};
        use std::io::Read;
        if s.dialect != cobaltite_api::Dialect::Mf {
            return Ok(s);
        }
        // What is wrong with them is told when the file is read (cobaltite_backend::session::directives).
        let outside = outside_directives(&s).map(|d| d.outside).unwrap_or_default();
        let layout = match format {
            cobaltite_api::SourceFormat::Free => Layout::Free,
            cobaltite_api::SourceFormat::Variable => Layout::Variable,
            _ => Layout::Fixed,
        };
        // Its lines of directives are read in the encoding in which the file is read: that of the last
        // `[[override]]` which gives the file one (file_encodings, as cobaltite_backend::convert::program_encoding
        // has it), else that of the sources, as `outside_directives` reads files; in UTF-8 where the saved file
        // begins with the byte order mark of UTF-8, which overrides that (GUID-8D8BB85B,
        // cobaltite_core::util::program_encoding). The text of an editor is parsed in that encoding too, also where
        // it begins with U+FEFF and the saved file does not.
        let own = file_encodings(&s)?.and_then(|own| own(path));
        let given = own.or_else(|| Some(s.encoding.trim()).filter(|e| !e.is_empty()).map(str::to_string));
        // A COBALTITE_ENCODING which is no encoding that is known is refused here, as the reader refuses it, never
        // looked through as one which has no characters.
        let given = match given {
            Some(given) => Some(given),
            None => cobaltite_core::util::checked_source_encoding()?,
        };
        let encoding = given.map(|e| cobaltite_core::util::program_encoding(path, &e));
        let found = match text {
            Some(text) => of_text_in(&outside, text, layout, encoding.as_deref())?,
            None => {
                // The directives are at the start; 64 KiB of it are more than enough.
                let mut head = Vec::new();
                let _ = std::fs::File::open(path).and_then(|f| f.take(64 * 1024).read_to_end(&mut head));
                of_source_in(&outside, &head, layout, encoding.as_deref())?
            }
        };
        let Some(cobsql) = found else { return Ok(s) };
        // `sql = "none"` is the default, which the cobaltite.toml that a project proposes also writes (crate::detect),
        // so it is no other precompiler.
        if !matches!(s.sql, cobaltite_api::SqlPrecompiler::None | cobaltite_api::SqlPrecompiler::Oracle) {
            return Err(format!(
                "sql = {:?} and PREPROCESS(cobsql), with which the precompiler of Oracle, Pro*COBOL, runs (qfm1742952511753), disagree.",
                s.sql
            ));
        }
        let levels: Vec<&[String]> = s.precompiler_options.iter().map(Vec::as_slice).collect();
        if let Some(why) = named_twice(&cobsql.precompiler_options, &levels) {
            return Err(format!("{why}: precompiler-options and PREPROCESS(cobsql)."));
        }
        s.sql = cobaltite_api::SqlPrecompiler::Oracle;
        // No option is in two levels, so their order does not count.
        s.precompiler_options.insert(0, cobsql.precompiler_options);
        self.imply_format(path, &mut s);
        Ok(s)
    }

    /// `s` with the options of the configuration files of Pro*COBOL as the lowest levels of its options: the system
    /// configuration file below ORACLE_HOME and that which CONFIG= names, a relative one in the folder of the project,
    /// where the precompiler would be started, in the encoding of the sources (cobaltite_rules::oracle_config).
    fn with_config_files(&self, path: &Path, mut s: ParserSettings) -> Result<ParserSettings, String> {
        if s.sql != cobaltite_api::SqlPrecompiler::Oracle {
            return Ok(s);
        }
        let version = if s.pro_cobol.is_empty() { cobaltite_grammars::pro_cobol::LATEST } else { s.pro_cobol.as_str() };
        // Another version is refused where the settings are taken (cobaltite_backend::session::oracle).
        let Some(release) = cobaltite_rules::oracle::release_of(version) else { return Ok(s) };
        let levels: Vec<&[String]> = s.precompiler_options.iter().map(Vec::as_slice).collect();
        let levels = cobaltite_rules::oracle_config::with_files(&levels, release, &self.root, oracle_home().as_deref(), config_encoding(&s).as_deref())?;
        s.precompiler_options = levels;
        self.imply_format(path, &mut s);
        Ok(s)
    }

    /// The settings of the configuration for a file.
    fn configured(&self, path: &Path) -> ParserSettings {
        let c = &self.config;
        let mut s = ParserSettings {
            format: c.source.format,
            dialect: c.source.dialect,
            rules: self.rules(&c.source.rules),
            strict: c.source.strict,
            syntax: c.source.syntax.clone(),
            directives: c.source.directives.clone(),
            // Where the compiler would be started.
            directives_folder: self.root.to_string_lossy().into_owned(),
            directives_source: String::new(),
            sql: c.source.sql,
            precompiler_options: vec![c.source.precompiler_options.clone()],
            pro_cobol: c.source.pro_cobol.clone(),
            dialog_system: c.source.dialog_system,
            transactions: c.cics.transactions.clone(),
            encoding: c.source.encoding.clone(),
            // Copybooks and members are read in their own, by their own paths (file_encodings).
            file_encodings: c
                .overrides
                .iter()
                .filter_map(|o| o.encoding.as_ref().map(|e| (o, e)))
                .map(|(o, e)| cobaltite_api::FileEncoding { root: self.root.to_string_lossy().into_owned(), files: o.files.clone(), encoding: e.clone() })
                .collect(),
            tab_length: c.source.tab_length.unwrap_or(ParserSettings::default().tab_length),
            tab_stops: c.source.tab_stops.clone(),
            source_extensions: c.source.extensions.clone(),
            preprocessing: c.copybooks.expand,
            // A folder which is not there would fail every parse.
            copybook_paths: self
                .copybook_folders()
                .into_iter()
                .filter(|p| p.is_dir())
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
            // Relative ones of the folder of the project, as the compiler would be started there; one which
            // is not there is looked in all the same, as the compiler does.
            cobcpy: c.copybooks.cobcpy.iter().map(|p| if p.is_empty() { String::new() } else { self.resolve(p).to_string_lossy().into_owned() }).collect(),
            copybook_extensions: c.copybooks.extensions.clone(),
            extended_word_chars_in_copybooks: !c.copybooks.extra_word_characters.is_empty(),
            extended_word_chars: c.copybooks.extra_word_characters.clone(),
            cobol_word_length: c.parser.word_length,
            line_endings: c.parser.line_endings.clone(),
            sticky_line_endings: c.parser.sticky_line_endings,
            java_xpath: c.parser.java_xpath,
            grammar_dir: match c.parser.grammars.as_str() {
                "" => String::new(),
                g => self.resolve(g).to_string_lossy().into_owned(),
            },
            custom_columns: c.columns.clone(),
            refused: Vec::new(),
            unspecified: self.unspecified_for(path),
            // A project has no command line; its caller adds --unspecified.
            unspecified_command: Vec::new(),
        };
        // The tab length which is set, told apart from the default.
        let mut tab_length = c.source.tab_length;
        let relative = self.relative(path);
        for (o, globs) in c.overrides.iter().zip(&self.overrides) {
            if !relative.as_ref().is_some_and(|r| globs.is_match(r)) {
                continue;
            }
            if let Some(x) = o.format {
                s.format = x;
            }
            if let Some(x) = o.dialect {
                s.dialect = x;
                // Those for the other files are not for this compiler.
                s.rules = Vec::new();
                s.directives = Vec::new();
            }
            if let Some(x) = &o.directives {
                s.directives = x.clone();
            }
            if let Some(x) = &o.rules {
                s.rules = self.rules(x);
            }
            if let Some(x) = o.strict {
                s.strict = x;
            }
            if let Some(x) = &o.syntax {
                s.syntax = x.clone();
            }
            if let Some(x) = o.sql {
                s.sql = x;
                // Those for the other files are not for this precompiler.
                s.precompiler_options = Vec::new();
                s.pro_cobol = String::new();
            }
            if let Some(x) = &o.pro_cobol {
                s.pro_cobol = x.clone();
            }
            if let Some(x) = &o.precompiler_options {
                s.precompiler_options = vec![x.clone()];
            }
            if let Some(x) = o.dialog_system {
                s.dialog_system = x;
            }
            if let Some(x) = &o.encoding {
                s.encoding = x.clone();
            }
            if let Some(x) = o.tab_length {
                s.tab_length = x;
                tab_length = Some(x);
            }
            if let Some(x) = &o.tab_stops {
                s.tab_stops = x.clone();
            }
            if let Some(x) = o.expand {
                s.preprocessing = x;
            }
        }
        // detect only guessed the encoding, which COBALTITE_ENCODING tells.
        // One which is no encoding is refused, never read as UTF-8.
        match cobaltite_core::util::environment_encoding() {
            Ok(Some(e)) if self.detected => s.encoding = e,
            Err(why) if self.detected => s.refused.push(why),
            _ => {}
        }
        // Only where a directives.mf is, so that the files of other projects have the same settings.
        if s.dialect == cobaltite_api::Dialect::Mf && has_common_directives(&self.root, &s) {
            s.directives_source = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()).to_string_lossy().into_owned();
        }
        if let Err(why) = micro_focus_tabs(&mut s, tab_length) {
            s.refused.push(why);
        }
        self.imply_format(path, &mut s);
        s
    }

    /// Whether the cobaltite.toml gives the format of a file, in `[source]` or in an override for it.
    fn gives_format(&self, path: &Path) -> bool {
        let relative = self.relative(path);
        let matching = self.config.overrides.iter().zip(&self.overrides).filter(|(_, globs)| relative.as_ref().is_some_and(|r| globs.is_match(r)));
        self.config.source_format_given || matching.into_iter().any(|(o, _)| o.format.is_some())
    }

    /// The format of a file of Pro*COBOL which the cobaltite.toml gives none: FORMAT=VARIABLE of its
    /// options is the format VARIABLE (Programmer's Guide 26, GUID-B054DAC4; 11.1, 14-17), otherwise
    /// that of `[source]`. By the file's own `sql` and options, so after those of the command line are
    /// added to `s` call it again.
    pub fn imply_format(&self, path: &Path, s: &mut ParserSettings) {
        if self.gives_format(path) {
            return;
        }
        let levels: Vec<&[String]> = s.precompiler_options.iter().map(Vec::as_slice).collect();
        let variable = s.sql == cobaltite_api::SqlPrecompiler::Oracle && cobaltite_grammars::pro_cobol::format_is_variable(&levels);
        s.format = if variable { cobaltite_api::SourceFormat::Variable } else { self.config.source.format };
    }

    /// The severities of rules of the linter for a file, by ID: those of `[lint]`, then those of each
    /// exception which has something to say about it, so that the last one wins.
    pub fn lint_for(&self, path: &Path) -> Vec<(&str, &str)> {
        let relative = self.relative(path);
        let exceptions = self.config.overrides.iter().zip(&self.overrides);
        let matching = exceptions.filter(|(_, globs)| relative.as_ref().is_some_and(|r| globs.is_match(r)));
        let lints = std::iter::once(&self.config.lint).chain(matching.filter_map(|(o, _)| o.lint.as_ref()));
        lints.flat_map(|l| l.rules.iter().map(|(id, severity)| (id.as_str(), severity.as_str()))).collect()
    }

    /// The severities of the sources of rules of the linter for a file: those of `[lint]`, then those
    /// of each exception which has something to say about it.
    pub fn lint_sources_for(&self, path: &Path) -> Vec<(&str, &str)> {
        let relative = self.relative(path);
        let exceptions = self.config.overrides.iter().zip(&self.overrides);
        let matching = exceptions.filter(|(_, globs)| relative.as_ref().is_some_and(|r| globs.is_match(r)));
        let lints = std::iter::once(&self.config.lint).chain(matching.filter_map(|(o, _)| o.lint.as_ref()));
        lints.flat_map(|l| l.sources.iter().map(|(s, severity)| (s.as_str(), severity.as_str()))).collect()
    }

    /// The options of rules of the linter for a file, by rule, then option: those of `[lint]`, then
    /// those of each exception which has something to say about it, so that the last one wins.
    pub fn lint_options_for(&self, path: &Path) -> Vec<(&str, &str, &LintValue)> {
        let relative = self.relative(path);
        let exceptions = self.config.overrides.iter().zip(&self.overrides);
        let matching = exceptions.filter(|(_, globs)| relative.as_ref().is_some_and(|r| globs.is_match(r)));
        let lints = std::iter::once(&self.config.lint).chain(matching.filter_map(|(o, _)| o.lint.as_ref()));
        lints
            .flat_map(|l| l.options.iter())
            .flat_map(|(id, options)| options.iter().map(move |(key, value)| (id.as_str(), key.as_str(), value)))
            .collect()
    }
    /// The policy for behaviour no manual settles for a file, as keys with levels: those of
    /// `[unspecified]`, then those of each exception which has something to say about it, so that the
    /// last one wins. They go to [`ParserSettings::unspecified`], which [`rules_of`] takes.
    pub fn unspecified_for(&self, path: &Path) -> Vec<(String, String)> {
        let relative = self.relative(path);
        let exceptions = self.config.overrides.iter().zip(&self.overrides);
        let matching = exceptions.filter(|(_, globs)| relative.as_ref().is_some_and(|r| globs.is_match(r)));
        std::iter::once(&self.config.unspecified).chain(matching.filter_map(|(o, _)| o.unspecified.as_ref())).flat_map(|u| u.pairs()).collect()
    }

    /// The programs below the source folders, and the copybooks there and in
    /// the copybook folders; sorted by path. Folders whose name starts with
    /// a dot are left out, as is what cannot be read.
    pub fn files(&self) -> Vec<ProjectFile> {
        let sources = Extensions::new(&self.config.source.extensions);
        let copybooks = Extensions::new(&self.config.copybooks.extensions_or_default());
        let folders = self.copybook_folders();
        // Those of OpenTP1 are named like programs. The same as the parser
        // accepts (see `locate_by_name`).
        let is_copybook = |p: &Path| {
            let like_source = || p.extension().is_some_and(|e| ["cbl", "cob"].iter().any(|x| e.eq_ignore_ascii_case(x)));
            copybooks.has(p)
                || p.parent().is_some_and(|f| folders.iter().any(|x| x == f))
                    && like_source()
                    && !cobaltite_core::util::is_program(p)
        };
        let mut found: Vec<(PathBuf, ProjectFileKind)> = Vec::new();
        for folder in &self.config.project.sources {
            walk(&self.resolve(folder), &mut |p| {
                // As for the parser, an extension in both lists makes a copybook.
                let kind = if is_copybook(p) {
                    ProjectFileKind::Copybook
                } else if sources.has(p) {
                    ProjectFileKind::Program
                } else {
                    return;
                };
                found.push((p.to_path_buf(), kind));
            });
        }
        // The parser does not look into the subfolders of these.
        for folder in &folders {
            for p in entries(folder).0 {
                if is_copybook(&p) {
                    found.push((p, ProjectFileKind::Copybook));
                }
            }
        }
        let mut out: Vec<ProjectFile> = found
            .into_iter()
            .filter_map(|(path, kind)| {
                let relative = self.relative(&path);
                if relative.as_ref().is_some_and(|r| self.exclude.is_match(r)) {
                    return None;
                }
                Some(ProjectFile { path: path.to_string_lossy().into_owned(), relative, kind })
            })
            .collect();
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out.dedup_by(|a, b| a.path == b.path);
        out
    }
}

/// The rules of the settings: those of `rules`, built-in names or rule files with absolute paths, else the
/// built-in ones of `dialect`; then for `syntax`, as [`Rules::with_syntax`](cobaltite_rules::Rules::with_syntax).
/// The backend reads with these (cobaltite_backend::session::rules), and the project decides tabs with them.
/// Rule files are loaded once while they do not change.
pub fn rules_of(settings: &ParserSettings) -> Result<std::sync::Arc<cobaltite_rules::Rules>, String> {
    let mut rules = rules_cached(settings)?;
    // The policy for behaviour no manual settles goes with the rules (docs/unspecified-behaviour.md), for every
    // caller alike: the command line, the language server and the desktop application.
    if !settings.unspecified.is_empty() || !settings.unspecified_command.is_empty() {
        std::sync::Arc::make_mut(&mut rules).unspecified = policy_of(settings)?;
    }
    Ok(rules)
}

/// The policy for behaviour no manual settles of the settings: [`ParserSettings::unspecified`] in the layer
/// of the project, and [`ParserSettings::unspecified_command`] in that of the command line, which wins.
pub fn policy_of(settings: &ParserSettings) -> Result<cobaltite_rules::unspecified::Policy, String> {
    let mut policy = cobaltite_rules::unspecified::Policy::default();
    for (key, level) in &settings.unspecified {
        policy.set(key, level).map_err(|e| format!("[unspecified]: {key} = {level}: {e}"))?;
    }
    for argument in &settings.unspecified_command {
        policy.take(argument).map_err(|e| format!("--unspecified {argument}: {e}"))?;
    }
    Ok(policy)
}

fn rules_cached(settings: &ParserSettings) -> Result<std::sync::Arc<cobaltite_rules::Rules>, String> {
    static KEPT: cache::Cache<Result<std::sync::Arc<cobaltite_rules::Rules>, String>> = cache::Cache::new();
    if settings.rules.is_empty() {
        // The built-in ones are loaded once anyway (Rules::of).
        return rules_uncached(settings);
    }
    KEPT.get(rules_key(settings), || rules_uncached(settings))
}

/// What [`rules_of`] depends on besides the files it reads; with the current folder where a rule file is named
/// by a relative path (a project makes them absolute, Project::rules; other callers may not).
fn rules_key(settings: &ParserSettings) -> String {
    let relative = settings.rules.iter().any(|r| r.to_lowercase().ends_with(".toml") && Path::new(r).is_relative());
    let current = relative.then(|| std::env::current_dir().unwrap_or_default());
    format!("{:?} {:?} {:?} {:?}", settings.dialect, settings.rules, settings.syntax, current)
}

fn rules_uncached(settings: &ParserSettings) -> Result<std::sync::Arc<cobaltite_rules::Rules>, String> {
    use cobaltite_api::Dialect as D;
    use cobaltite_rules::Dialect as R;
    let rules = if settings.rules.is_empty() {
        cobaltite_rules::Rules::of(match settings.dialect {
            D::Ibm => R::Ibm,
            D::Mf => R::MicroFocus,
            D::Fujitsu => R::Fujitsu,
            D::Fujitsu64 => R::Fujitsu64,
            D::Hitachi => R::Hitachi,
            D::Hitachi64 => R::Hitachi64,
            D::Gc => R::GnuCobol,
            D::Iso1985 => R::Iso1985,
            D::Rm => R::Rm,
        })
    } else {
        // The paths are absolute by now.
        std::sync::Arc::new(cobaltite_rules::Rules::load(&settings.rules, Path::new("")).map_err(|e| e.to_string())?)
    };
    // Whether a rule file adds the release is only known here (Config::check).
    if !settings.syntax.is_empty() {
        named_syntax(&rules, &settings.syntax)?;
    }
    Ok(rules.with_syntax(&settings.syntax))
}

/// The encodings of copybooks and members of their own, by their paths, for the file which is read with
/// `settings`: `file_encodings`, of the `[[override]]`s which give one, where the last one which has the path
/// wins. `None` for a file which none has, or whose encoding is that of `settings` (`encoding`, which the file
/// that is read has), so that it is read in that. `None` where no `[[override]]` gives an encoding.
/// The parser reads members with it (cobaltite_cobol::util::set_thread_file_encodings).
#[allow(clippy::type_complexity)]
pub fn file_encodings(settings: &ParserSettings) -> Result<Option<std::rc::Rc<dyn Fn(&Path) -> Option<String>>>, String> {
    if settings.file_encodings.is_empty() {
        return Ok(None);
    }
    let mut matchers = Vec::with_capacity(settings.file_encodings.len());
    for f in &settings.file_encodings {
        let set = globs(&f.files).map_err(|e| e.to_string())?;
        matchers.push((PathBuf::from(&f.root), set, f.encoding.clone()));
    }
    let program = settings.encoding.clone();
    Ok(Some(std::rc::Rc::new(move |file: &Path| {
        let own = matchers.iter().rev().find(|(root, set, _)| relative_to(root, file).is_some_and(|r| set.is_match(r))).map(|(_, _, e)| e)?;
        (!same_encoding(own, &program)).then(|| own.clone())
    })))
}


/// The path of a file in a folder, with forward slashes, as [`Project::relative`] gives it; also by the one
/// name of the file (canonical) where its path is written otherwise.
fn relative_to(root: &Path, file: &Path) -> Option<String> {
    let join = |rest: &Path| rest.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
    if let Ok(rest) = file.strip_prefix(root) {
        return Some(join(rest));
    }
    let named = canonical(file);
    named.strip_prefix(root).ok().map(join)
}

/// Whether two names of encodings, as `encoding` of a project has them, are the same encoding: empty is
/// UTF-8, and labels are compared as the reader takes them (cobaltite_core::util, Latin-1 and ASCII apart
/// from windows-1252, the WHATWG labels by their encoding).
pub fn same_encoding(a: &str, b: &str) -> bool {
    fn key(name: &str) -> String {
        let n = name.trim().to_ascii_lowercase().replace('_', "-");
        if cobaltite_core::util::is_utf8(Some(name)) {
            return "utf-8".into();
        }
        match n.as_str() {
            "iso-8859-1" | "iso8859-1" | "latin1" | "l1" | "8859-1" | "iso-latin-1" | "cp819" => "latin-1".into(),
            "us-ascii" | "ascii" | "646" | "iso646-us" => "ascii".into(),
            _ => encoding_rs::Encoding::for_label(n.as_bytes()).map_or(n.clone(), |e| e.name().to_ascii_lowercase()),
        }
    }
    key(a) == key(b)
}

/// The directives of Micro Focus from outside the sources: those of `cobol.dir` (in `directives_folder`, else the
/// current folder of this process), of `directives.mf` for `directives_source`, and of the settings, with the folders where files of directives are looked
/// for (HHBUCHCOMP09, HHBUCHCOMP0A). None for another dialect, which may not have any. Files are read once while
/// they do not change, in the encoding of the settings (else that of the process), which is part of the key.
pub fn outside_directives(settings: &ParserSettings) -> Result<cobaltite_rules::directives::Directives, String> {
    static KEPT: cache::Cache<Result<cobaltite_rules::directives::Directives, String>> = cache::Cache::new();
    if settings.dialect != cobaltite_api::Dialect::Mf {
        return match settings.directives.is_empty() {
            true => Ok(Default::default()),
            false => Err("Directives are only for the dialect of Micro Focus.".to_string()),
        };
    }
    let current = match &*settings.directives_folder {
        "" => std::env::current_dir().map_err(|e| format!("No current folder: {e}"))?,
        folder => PathBuf::from(folder),
    };
    // COBOPT and `$COBDIR/etc/cobopt` count on the platform of the rules (GUID-BC811861).
    let rules = rules_of(settings)?;
    let (platform, version) = (rules.platform, &rules.syntax);
    // The files are read in the encoding of the sources: that of the settings, else that of the process
    // (cobaltite_rules::directives, T0247).
    let encoding = Some(settings.encoding.trim()).filter(|e| !e.is_empty()).map(str::to_string).or_else(cobaltite_core::util::source_encoding);
    // The platform and the version themselves are in the key: a rule file can be changed in place to give another one. So is the encoding.
    KEPT.get(format!("{platform:?} {version:?} {encoding:?} {}", directives_key(&current, settings)), || {
        use cobaltite_core::util::{set_thread_source_encoding, thread_source_encoding};
        // The thread goes back to what it had, also to none of its own, and also after a panic.
        struct Back(Option<String>);
        impl Drop for Back {
            fn drop(&mut self) {
                // It was set before, so it is known.
                let _ = set_thread_source_encoding(self.0.as_deref());
            }
        }
        let cobdir = std::env::var_os("COBDIR").map(PathBuf::from);
        let before = thread_source_encoding();
        set_thread_source_encoding(encoding.as_deref())?;
        let _back = Back(before);
        use cobaltite_rules::directives::{Compiled, Directives};
        let compiled = match &*settings.directives_source {
            "" => Compiled::NotTold,
            source => Compiled::Source(Path::new(source)),
        };
        Directives::gather_for(&current, cobdir.as_deref(), &rules, compiled, &settings.directives)
    })
}

/// Whether a file with common directives is around the folder of a project: `directives.mf`, or one which MFCROW_CONFIG names, in the
/// environment or by a line `set` of `cobopt`, which the directives of no source have. Where these are refused, it may be for want of
/// the source.
fn has_common_directives(root: &Path, s: &ParserSettings) -> bool {
    use cobaltite_rules::directives::has_common_directives_around;
    has_common_directives_around(root, None) || outside_directives(s).map_or(true, |found| has_common_directives_around(root, Some(&found)))
}

/// What to tell where a line `set COBCPY=...` of `cobopt` or COBOPT counts for these settings of a project in place of its `cobcpy` (10.2.2.1.2
/// of cycobc, Server Express 4.0 SP2).
pub fn cobcpy_instead(settings: &ParserSettings) -> Option<String> {
    if settings.cobcpy.is_empty() {
        return None;
    }
    let given: Vec<PathBuf> = settings.cobcpy.iter().map(PathBuf::from).collect();
    // Settings whose syntax cannot be known are refused when a file is read.
    syntax_of(settings).ok()?.cobcpy_instead(&given, "`cobcpy` in cobaltite.toml")
}

/// What [`outside_directives`] depends on besides the files it reads: the folder, the source, the directives of the
/// settings, and COBDIR and COBOPT, which Directives::gather reads without telling them (cobaltite_core::inputs).
fn directives_key(current: &Path, settings: &ParserSettings) -> String {
    let variable = |name: &str| std::env::var_os(name);
    format!("{:?} {:?} {:?} {:?} {:?}", current, settings.directives_source, variable("COBDIR"), variable("COBOPT"), settings.directives)
}

/// The syntax of the settings as the grammars name it: `syntax`, else that of the rules ([`rules_of`]), with the
/// rules and the directives from outside the source ([`outside_directives`]). The backend builds on it
/// (cobaltite_backend::session::syntax_of), and so does [`micro_focus_tabs`], so that both read the tabs alike.
/// Found once while the files it is found from do not change.
pub fn syntax_of(settings: &ParserSettings) -> Result<cobaltite_grammars::dialects::Dialect, String> {
    static KEPT: cache::Cache<Result<cobaltite_grammars::dialects::Dialect, String>> = cache::Cache::new();
    // Where there is none, outside_directives tells it.
    let current = match &*settings.directives_folder {
        "" => std::env::current_dir().unwrap_or_default(),
        folder => PathBuf::from(folder),
    };
    let key = format!("{} {}", rules_key(settings), directives_key(&current, settings));
    KEPT.get(key, || syntax_uncached(settings))
}

/// The dialect of the grammars by this name. A release which a rule file of these rules adds is, for the grammars, the one from which
/// it comes.
fn named_syntax(rules: &cobaltite_rules::Rules, name: &str) -> Result<cobaltite_grammars::dialects::Dialect, String> {
    use cobaltite_grammars::dialects::Dialect;
    let named = || Dialect::from_name(&rules.named_release(name)?.syntax);
    Dialect::from_name(name).or_else(named).ok_or_else(|| {
        let now = Dialect::renamed(name).map_or(String::new(), |now| format!(". It is now called {now}."));
        let own = match &*rules.own_releases() {
            [] => String::new(),
            own => format!(". The rule files add {}.", own.join(", ")),
        };
        format!("Unknown dialect: {name}{now}{own}")
    })
}

fn syntax_uncached(settings: &ParserSettings) -> Result<cobaltite_grammars::dialects::Dialect, String> {
    let rules = rules_of(settings)?;
    let name = match &*settings.syntax {
        "" => rules.syntax.clone().ok_or_else(|| format!("The rules of {} do not tell whose syntax it has. Set it in the settings.", rules.name))?,
        name => name.to_string(),
    };
    let dialect = named_syntax(&rules, &name)?;
    dialect.with_rules(&rules)?.with_outside(&outside_directives(settings)?)
}

/// Micro Focus has no tab length of a project: a tab is padded to the stops of SOURCETABSTOP from outside the
/// source, every 8 columns without it, and is one column with NO-SOURCETABSTOP (HRCDRHCDIRCE of Visual COBOL
/// 11.0 and 8.0). So where the syntax of the settings ([`syntax_of`]) is that of Micro Focus, a `tab-length`
/// which is not set (`tab_length`) is that, so that the parser and what shows the source count the columns
/// alike; one which is set to another, and any `tab-stops`, are refused, as --tab-length and --tab-stops are on
/// the command line, rather than ignored. Another syntax, also one which the rules name with the dialect `mf`,
/// does not read SOURCETABSTOP, and keeps them.
fn micro_focus_tabs(s: &mut ParserSettings, tab_length: Option<u32>) -> Result<(), String> {
    // Settings whose syntax cannot be known are refused when a file is read (cobaltite_backend::session::options).
    let Some((every, stops)) = syntax_of(s).ok().and_then(|d| d.own_tab_length()) else { return Ok(()) };
    let given = match (tab_length.filter(|n| *n != every), !s.tab_stops.is_empty()) {
        (None, false) => {
            s.tab_length = every;
            return Ok(());
        }
        (Some(n), false) => format!("tab-length = {n}"),
        (None, true) => "tab-stops".to_string(),
        (Some(n), true) => format!("tab-length = {n} and tab-stops"),
    };
    Err(format!(
        "{given} in {FILE_NAME}: the tab stops of Micro Focus are those of SOURCETABSTOP (HRCDRHCDIRCE), here {stops}; \
         leave them out and give SOURCETABSTOP\"n\" in `directives` or in cobol.dir instead."
    ))
}

/// What to tell of the syntax of these settings of a project, or of that of its rule files: that it is a patch which is not listed.
pub fn syntax_warning(settings: &ParserSettings) -> Option<String> {
    // Rules which cannot be read are refused when a file is read.
    let rules = rules_of(settings).ok()?;
    match &*settings.syntax {
        "" => rules.syntax_warning().map(str::to_string),
        name => rules.named_release(name)?.warning,
    }
}

/// The one name of a folder, if it is there. The parser calls files by theirs,
/// and they are compared.
fn canonical(folder: &Path) -> PathBuf {
    if folder.exists() {
        PathBuf::from(&*canonical_name(folder))
    } else {
        folder.to_path_buf()
    }
}

/// Removes `.` and resolves `..`, without looking at the disk.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            c => out.push(c),
        }
    }
    out
}

fn globs(patterns: &[String]) -> Result<GlobSet, ConfigError> {
    let mut set = GlobSetBuilder::new();
    for p in patterns {
        let glob = GlobBuilder::new(p.trim_start_matches("./"))
            .literal_separator(true)
            .case_insensitive(cfg!(windows))
            .build()
            .map_err(|e| ConfigError::new(format!("Invalid file pattern: {e}")))?;
        set.add(glob);
    }
    set.build().map_err(|e| ConfigError::new(e.to_string()))
}

/// File name extensions, without dot, in any case. An empty one stands for
/// files without extension.
struct Extensions(Vec<String>);

impl Extensions {
    fn new(list: &[String]) -> Extensions {
        Extensions(list.iter().map(|e| e.trim().trim_start_matches('.').to_lowercase()).collect())
    }

    fn has(&self, path: &Path) -> bool {
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        self.0.contains(&ext)
    }
}

/// The files and the folders in a folder. Links to folders are not
/// followed, as they can go in circles.
fn entries(folder: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut files, mut folders) = (Vec::new(), Vec::new());
    for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let hidden = e.file_name().to_string_lossy().starts_with('.');
        match e.file_type() {
            _ if hidden => {}
            Ok(t) if t.is_dir() => folders.push(e.path()),
            Ok(_) if e.path().is_file() => files.push(e.path()),
            _ => {}
        }
    }
    (files, folders)
}

fn walk(folder: &Path, visit: &mut dyn FnMut(&Path)) {
    let (files, folders) = entries(folder);
    files.iter().for_each(|f| visit(f));
    folders.iter().for_each(|f| walk(f, visit));
}

/// Why the storage rules of the settings are not known, where they are not (T0415): `syntax` is a version of the
/// dialect of the built-in rules, as `dialect = "mf"` with `syntax = "MF:LEVEL-12"`, at which those rules are not known to
/// hold (cobaltite_rules::storage_checked). What lays out or runs programs refuses such settings, as `--dialect MF:LEVEL-12`
/// on the command line; `rules`, or another dialect, gives the storage rules. None for rule files, which say what
/// they are for, and for a syntax of another dialect, as the storage rules are then chosen apart from it.
pub fn storage_unknown(settings: &ParserSettings) -> Option<String> {
    if !settings.rules.is_empty() || !settings.syntax.contains(':') {
        return None;
    }
    use cobaltite_grammars::dialects::Dialect;
    let named = || Dialect::from_name(&cobaltite_rules::Rules::default().named_release(&settings.syntax)?.syntax);
    let syntax = Dialect::from_name(&settings.syntax).or_else(named)?;
    let full = syntax.full_name();
    // That of the built-in rules themselves, before Rules::with_syntax gives them the version.
    let plain = ParserSettings { syntax: String::new(), ..settings.clone() };
    let own = rules_of(&plain).ok()?.syntax.clone().unwrap_or_default();
    let name = |s: &str| s.split(':').next().unwrap_or_default().to_ascii_uppercase();
    if name(&full) != name(&own) || own.eq_ignore_ascii_case(&full) || cobaltite_rules::storage_checked(&full) {
        return None;
    }
    Some(cobaltite_rules::storage_unknown(&syntax.full_title(), &full, "`rules` in cobaltite.toml"))
}

#[cfg(test)]
mod tests;
