//! Cobaltite projects: a folder with COBOL sources, and the `cobaltite.toml` in it
//! which says where the sources and copybooks are and how to read them.
//!
//! A folder without a `cobaltite.toml` is a project too: [`detect`] finds settings
//! for it, and proposes a `cobaltite.toml`.
//!
//! All paths in a `cobaltite.toml` are relative to the folder it is in.

mod cache;
mod config;
mod detect;
mod workspace;

use std::path::{Component, Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use cobaltite_api::{ParserSettings, ProjectFile, ProjectFileKind};
use cobaltite_core::sources::canonical_name;

pub use config::{update, Config, ConfigError, Copybooks, Lint, LintValue, Override, ParserSection, ProjectSection, Source};
pub use detect::{detect, looks_fixed, Detected};
pub use workspace::{ProjectInfo, Refresh, Workspace};
#[doc(hidden)]
pub use cache::without_cache;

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
}

impl Project {
    /// Reads the `cobaltite.toml` of a folder. Without one, the settings are those
    /// which [`detect`] finds.
    pub fn open(root: &Path) -> Result<Project, ConfigError> {
        match std::fs::read_to_string(root.join(FILE_NAME)) {
            Ok(text) => Project::new(root, Config::parse(&text)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Project::new(root, detect(root).config),
            Err(e) => Err(ConfigError::new(format!("Cannot read {FILE_NAME}: {e}"))),
        }
    }

    pub fn new(root: &Path, config: Config) -> Result<Project, ConfigError> {
        let exclude = globs(&config.project.exclude)?;
        let overrides = config.overrides.iter().map(|o| globs(&o.files)).collect::<Result<_, _>>()?;
        Ok(Project { root: canonical(root), config, exclude, overrides })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn config(&self) -> &Config {
        &self.config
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

    /// As [`Project::settings_for`], with the options for Pro*COBOL of the command line after those of the
    /// configuration. PREPROCESS(cobsql) of Micro Focus, in the directives from outside the source or at its start,
    /// makes the precompiler of Oracle, Pro*COBOL, run (qfm1742952511753): then `sql` is Oracle, and the options
    /// which it passes to Pro*COBOL are the lowest level of them. Where that cannot be (another `sql` than
    /// `none`, the default; an option for Pro*COBOL named there and elsewhere too, see
    /// cobaltite_rules::cobsql::named_twice; NOPREPROCESS with it), the settings are those of the configuration
    /// with the reason in `refused`, so that the file is not read with them and the reason is told.
    pub fn settings_with(&self, path: &Path, command_line: &[String]) -> ParserSettings {
        let mut s = self.configured(path);
        if !command_line.is_empty() {
            s.precompiler_options.push(command_line.to_vec());
            self.imply_format(path, &mut s);
        }
        match self.with_cobsql(path, s.clone()) {
            Ok(chosen) => chosen,
            Err(why) => {
                s.refused.push(why);
                s
            }
        }
    }

    /// `s` with what PREPROCESS(cobsql) says for the file, see [`Project::settings_with`].
    fn with_cobsql(&self, path: &Path, mut s: ParserSettings) -> Result<ParserSettings, String> {
        use cobaltite_rules::cobsql::{named_twice, of_source_in, Layout};
        use std::io::Read;
        if s.dialect != cobaltite_api::Dialect::Mf {
            return Ok(s);
        }
        // What is wrong with them is told when the file is read (cobaltite_backend::session::directives).
        let outside = outside_directives(&s).map(|d| d.outside).unwrap_or_default();
        // The directives are at the start; 64 KiB of it are more than enough. The file as it is saved: see
        // docs/todo.md for the text of an editor.
        let mut head = Vec::new();
        let _ = std::fs::File::open(path).and_then(|f| f.take(64 * 1024).read_to_end(&mut head));
        let layout = match s.format {
            cobaltite_api::SourceFormat::Free => Layout::Free,
            cobaltite_api::SourceFormat::Variable => Layout::Variable,
            _ => Layout::Fixed,
        };
        // Its lines of directives are read in the encoding of the sources, as `outside_directives` reads files.
        let encoding = Some(s.encoding.trim()).filter(|e| !e.is_empty()).map(str::to_string).or_else(cobaltite_core::util::source_encoding);
        let Some(cobsql) = of_source_in(&outside, &head, layout, encoding.as_deref())? else { return Ok(s) };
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
            sql: c.source.sql,
            precompiler_options: vec![c.source.precompiler_options.clone()],
            pro_cobol: c.source.pro_cobol.clone(),
            dialog_system: c.source.dialog_system,
            transactions: c.cics.transactions.clone(),
            encoding: c.source.encoding.clone(),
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
    Ok(rules.with_syntax(&settings.syntax))
}

/// The directives of Micro Focus from outside the sources: those of `cobol.dir` (in `directives_folder`, else the
/// current folder of this process) and of the settings, with the folders where files of directives are looked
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
    let platform = rules_of(settings)?.platform;
    // The files are read in the encoding of the sources: that of the settings, else that of the process
    // (cobaltite_rules::directives, T0247).
    let encoding = Some(settings.encoding.trim()).filter(|e| !e.is_empty()).map(str::to_string).or_else(cobaltite_core::util::source_encoding);
    // The platform itself is in the key: a rule file can be changed in place to give another one. So is the encoding.
    KEPT.get(format!("{platform:?} {encoding:?} {}", directives_key(&current, settings)), || {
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
        cobaltite_rules::directives::Directives::gather(&current, cobdir.as_deref(), platform, &settings.directives)
    })
}

/// What [`outside_directives`] depends on besides the files it reads: the folder, the directives of the settings,
/// and COBDIR and COBOPT, which Directives::gather reads without telling them (cobaltite_core::inputs).
fn directives_key(current: &Path, settings: &ParserSettings) -> String {
    let variable = |name: &str| std::env::var_os(name);
    format!("{:?} {:?} {:?} {:?}", current, variable("COBDIR"), variable("COBOPT"), settings.directives)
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

fn syntax_uncached(settings: &ParserSettings) -> Result<cobaltite_grammars::dialects::Dialect, String> {
    let rules = rules_of(settings)?;
    let name = match &*settings.syntax {
        "" => rules.syntax.clone().ok_or_else(|| format!("The rules of {} do not tell whose syntax it has. Set it in the settings.", rules.name))?,
        name => name.to_string(),
    };
    let dialect = cobaltite_grammars::dialects::Dialect::from_name(&name).ok_or_else(|| format!("Unknown dialect: {name}"))?;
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

#[cfg(test)]
mod tests;
