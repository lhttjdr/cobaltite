//! The contents of a `cobaltite.toml`.

use std::collections::BTreeMap;

use cobaltite_api::{CustomColumn, Dialect, DialogSystem, ParserSettings, SourceFormat, SqlPrecompiler};
use cobaltite_grammars::dialects::{Dialect as Syntax, DIALECTS};
use serde::{Deserialize, Serialize};
use toml_edit::{DocumentMut, Item, Table, Value};

/// What is wrong with a `cobaltite.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub message: String,
    /// 1-based, if it is about a place in the file.
    pub line: Option<u32>,
}

impl ConfigError {
    pub(crate) fn new(message: impl Into<String>) -> ConfigError {
        ConfigError { message: message.into(), line: None }
    }

    fn at(text: &str, message: &str, span: Option<std::ops::Range<usize>>) -> ConfigError {
        let line = span.map(|s| {
            let before = &text.as_bytes()[..s.start.min(text.len())];
            1 + before.iter().filter(|b| **b == b'\n').count() as u32
        });
        ConfigError { message: message.trim().to_string(), line }
    }
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub project: ProjectSection,
    pub source: Source,
    pub copybooks: Copybooks,
    pub parser: ParserSection,
    pub cics: Cics,
    #[serde(rename = "override")]
    pub overrides: Vec<Override>,
    #[serde(rename = "column")]
    pub columns: Vec<CustomColumn>,
    pub lint: Lint,
    pub unspecified: Unspecified,
    /// Whether `[source]` gives `format`, for [`crate::Project::imply_format`]. One which [`crate::detect`]
    /// finds gives the format which it found.
    #[serde(skip)]
    pub source_format_given: bool,
}

/// `[lint]`: the severities of rules of the linter, by ID, and their options (docs/using/lint.md). Which
/// IDs and options are rules the linter knows, not this crate: `cobaltite check` and `lint` refuse a
/// file with one which is not.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Lint {
    /// The severity of all rules of a source: `style = "off"`; before those of `rules`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub sources: BTreeMap<String, String>,
    pub rules: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, BTreeMap<String, LintValue>>,
}

/// `[unspecified]`: the policy for behaviour no manual settles (docs/unspecified-behaviour.md): the
/// level of every point, of a class, and of codes, prefixes and names. [`Config::parse`] refuses a key
/// or a level which is not one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Unspecified {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub classes: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub rules: BTreeMap<String, String>,
}

impl Unspecified {
    /// Its keys with their levels, in the order in which they are taken: `default`, the classes, the
    /// codes, prefixes and names. `cobaltite_project::rules_of` takes them from
    /// `ParserSettings::unspecified`.
    pub fn pairs(&self) -> Vec<(String, String)> {
        let default = self.default.iter().map(|l| ("default".to_string(), l.clone()));
        let classes = self.classes.iter().map(|(k, l)| (k.clone(), l.clone()));
        let rules = self.rules.iter().map(|(k, l)| (k.clone(), l.clone()));
        default.chain(classes).chain(rules).collect()
    }

    /// What is not a level, a class, a code, a prefix or a name of the registry.
    pub fn check(&self) -> Result<(), String> {
        use cobaltite_rules::unspecified::{Class, Policy};
        let mut here = Policy::default();
        if let Some(level) = &self.default {
            here.set("default", level).map_err(|e| e.to_string())?;
        }
        for (class, level) in &self.classes {
            if Class::of(class).is_none() {
                return Err(format!("{class} is no class: undefined, unspecified or unknown"));
            }
            here.set(class, level).map_err(|e| e.to_string())?;
        }
        for (key, level) in &self.rules {
            if key == "default" || Class::of(key).is_some() {
                return Err(format!("{key} is no code, prefix or name: give it as default or in classes"));
            }
            here.set(key, level).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

/// A value of an option of a rule of the linter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LintValue {
    Int(i64),
    Bool(bool),
    Text(String),
    Ints(Vec<i64>),
    Texts(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct ProjectSection {
    /// That of the folder if empty.
    pub name: String,
    /// Folders, searched with their subfolders.
    pub sources: Vec<String>,
    /// Patterns for files to leave out.
    pub exclude: Vec<String>,
}

impl Default for ProjectSection {
    fn default() -> Self {
        ProjectSection { name: String::new(), sources: vec![".".into()], exclude: Vec::new() }
    }
}

/// How to read the sources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Source {
    pub format: SourceFormat,
    pub dialect: Dialect,
    /// Rules to use instead of those of `dialect`: names of built-in ones, and
    /// rule files (`.toml`). Later ones win.
    pub rules: Vec<String>,
    /// Warn about syntax which `syntax` does not have.
    pub strict: bool,
    /// Whose syntax that is: `GC`, `ISO:1985`. That of the dialect if empty.
    pub syntax: String,
    /// Directives of Micro Focus, as on its command line: `["IBMCOMP", "USE\"proj\""]`. Only
    /// with the dialect `mf`. Files of directives are looked for in the folder of the project.
    pub directives: Vec<String>,
    pub sql: SqlPrecompiler,
    /// Options of Pro*COBOL, as on its command line: `["MODE=ANSI"]`. Only with `sql` oracle.
    pub precompiler_options: Vec<String>,
    /// The version of Pro*COBOL whose SQL strict mode checks, as `8.0.5`; the latest if empty.
    /// Only with `sql` oracle.
    pub pro_cobol: String,
    pub dialog_system: DialogSystem,
    /// UTF-8 if empty.
    pub encoding: String,
    /// `""` for files without extension.
    pub extensions: Vec<String>,
    /// The columns from one tab stop to the next; 8 if it is not set. With the dialect `mf` a tab is what
    /// SOURCETABSTOP tells (HRCDRHCDIRCE): one which differs from that is refused, and one which is not set
    /// is that (crate::Project::settings_with).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_length: Option<u32>,
    /// Refused with the dialect `mf`, as `tab-length`.
    pub tab_stops: Vec<u32>,
}

impl Default for Source {
    fn default() -> Self {
        let s = ParserSettings::default();
        Source {
            format: s.format,
            dialect: s.dialect,
            rules: s.rules,
            strict: s.strict,
            syntax: s.syntax,
            directives: s.directives,
            sql: s.sql,
            precompiler_options: Vec::new(),
            pro_cobol: String::new(),
            dialog_system: s.dialog_system,
            encoding: s.encoding,
            extensions: ["cbl", "cob", "cobol", "pco"].map(String::from).to_vec(),
            tab_length: None,
            tab_stops: s.tab_stops,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Copybooks {
    /// Expand COPY, REPLACE and EXEC SQL INCLUDE.
    pub expand: bool,
    /// Folders, searched in this order (after that of the program).
    pub paths: Vec<String>,
    /// The folders of COBCPY, in their order, relative ones of the project folder; `""` is the
    /// project folder itself, the current one of the compiler. Micro Focus and GnuCOBOL look in
    /// them after `paths`; the environment variable is not read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cobcpy: Vec<String>,
    /// The extensions of copybooks; not set for [`cobaltite_api::DEFAULT_COPYBOOK_EXTENSIONS`].
    /// Only a list which is set is that of `-ext` of GnuCOBOL, which it tries first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensions: Option<Vec<String>>,
    /// Characters allowed in COBOL words in copybooks, besides the usual ones.
    pub extra_word_characters: String,
}

impl Copybooks {
    /// The extensions which are set, else [`cobaltite_api::DEFAULT_COPYBOOK_EXTENSIONS`].
    pub fn extensions_or_default(&self) -> Vec<String> {
        self.extensions.clone().unwrap_or_else(|| cobaltite_api::DEFAULT_COPYBOOK_EXTENSIONS.map(String::from).to_vec())
    }
}

impl Default for Copybooks {
    fn default() -> Self {
        Copybooks {
            expand: true,
            paths: Vec::new(),
            cobcpy: Vec::new(),
            extensions: None,
            extra_word_characters: String::new(),
        }
    }
}

/// What is rarely needed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct ParserSection {
    /// A folder with `.kg` files to use instead of the built-in grammars.
    pub grammars: String,
    pub word_length: i32,
    pub line_endings: String,
    pub sticky_line_endings: bool,
    pub java_xpath: bool,
}

impl Default for ParserSection {
    fn default() -> Self {
        let s = ParserSettings::default();
        ParserSection {
            grammars: s.grammar_dir,
            word_length: s.cobol_word_length,
            line_endings: s.line_endings,
            sticky_line_endings: s.sticky_line_endings,
            java_xpath: s.java_xpath,
        }
    }
}

/// What is defined in CICS, not in the sources.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Cics {
    /// The program which each transaction starts: `MENU = "MENUPGM"`.
    pub transactions: BTreeMap<String, String>,
}

/// Other options for some of the files.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Override {
    /// Patterns, relative to the project: `src/online/**`.
    #[serde(deserialize_with = "one_or_more")]
    pub files: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<SourceFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dialect: Option<Dialect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub syntax: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directives: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sql: Option<SqlPrecompiler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precompiler_options: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pro_cobol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dialog_system: Option<DialogSystem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_length: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_stops: Option<Vec<u32>>,
    /// Expand copybooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expand: Option<bool>,
    /// Severities of rules of the linter for these files, after those of `[lint]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lint: Option<Lint>,
    /// The policy for behaviour no manual settles for these files, after `[unspecified]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unspecified: Option<Unspecified>,
}

fn one_or_more<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Files {
        One(String),
        More(Vec<String>),
    }
    Ok(match Files::deserialize(d)? {
        Files::One(f) => vec![f],
        Files::More(f) => f,
    })
}

/// The names which `sql` takes, as serde writes them. A match with no `_`, so that a new
/// precompiler has to be listed.
fn sql_name(sql: SqlPrecompiler) -> &'static str {
    match sql {
        SqlPrecompiler::None => "none",
        SqlPrecompiler::Oracle => "oracle",
        SqlPrecompiler::Db2 => "db2",
        SqlPrecompiler::HiRdb => "hirdb",
        SqlPrecompiler::OpenEsql => "openesql",
    }
}

pub(crate) const SQL: [SqlPrecompiler; 5] =
    [SqlPrecompiler::None, SqlPrecompiler::Oracle, SqlPrecompiler::Db2, SqlPrecompiler::HiRdb, SqlPrecompiler::OpenEsql];

/// The names which `dialect` takes, as serde writes them. A match with no `_`, so that a new dialect
/// has to be listed.
pub(crate) fn dialect_name(dialect: Dialect) -> &'static str {
    match dialect {
        Dialect::Ibm => "ibm",
        Dialect::Mf => "mf",
        Dialect::Fujitsu => "fujitsu",
        Dialect::Fujitsu64 => "fujitsu64",
        Dialect::Hitachi => "hitachi",
        Dialect::Hitachi64 => "hitachi64",
        Dialect::Gc => "gc",
        Dialect::Iso1985 => "iso:1985",
        Dialect::Rm => "rm",
    }
}

/// The dialects whose versions `dialect` takes, as `dialect = "MF:VC-2.3-U2"`: those which have versions
/// (cobaltite_grammars::dialects) and storage rules. The version goes to `syntax`; whether the storage rules
/// hold at it is told where programs are laid out or run (crate::storage_unknown).
const VERSIONED: [Dialect; 3] = [Dialect::Ibm, Dialect::Mf, Dialect::Fujitsu];

/// What is written after the name in `[source]` or an `[[override]]`, read as two settings:
/// - `sql = "oracle:19"`: the version of Pro*COBOL, as with `--sql oracle:19`. It stands for `sql = "oracle"`
///   with `pro-cobol = "19"`.
/// - `dialect = "MF:VC-2.3-U2"`: the version of the dialect, as with `--dialect MF:VC-2.3-U2`. It stands for
///   `dialect = "mf"` with `syntax = "MF:VC-2.3-U2"`.
#[derive(Default)]
struct SqlVersions {
    /// Where such a value is in the text, and what it is read as there (`"oracle"`, `"mf"`).
    spans: Vec<(std::ops::Range<usize>, String)>,
    source: Option<String>,
    /// By the place of the `[[override]]`.
    overrides: Vec<Option<String>>,
    /// The syntax which `dialect` of `[source]` names, as `MF:VC-2.3-U2`.
    source_syntax: Option<String>,
    /// By the place of the `[[override]]`.
    override_syntax: Vec<Option<String>>,
    /// Whether a `rules` of the project names a rule file, which can add releases.
    has_rule_files: bool,
}

/// Whether a syntax with a version which the grammars do not have can still be one: a patch which is not listed, or, with a rule
/// file, a release which that adds. Whether the file does is seen where it is read ([`crate::syntax_of`]).
fn can_be_release(name: &str, has_rule_files: bool) -> bool {
    let of_vendor = || name.split_once(':').is_some_and(|(d, v)| !v.is_empty() && cobaltite_rules::has_releases(d));
    Syntax::renamed(name).is_none() && (cobaltite_rules::Rules::default().named_release(name).is_some() || has_rule_files && of_vendor())
}

fn is_rule_file(name: &str) -> bool {
    name.to_lowercase().ends_with(".toml")
}

impl SqlVersions {
    fn of(text: &str) -> Result<SqlVersions, ConfigError> {
        let mut found = SqlVersions::default();
        // One which is not TOML: the deserializer says why.
        let Ok(doc) = toml_edit::Document::parse(text) else { return Ok(found) };
        let tables = doc.get("source").into_iter().chain(doc.get("override"));
        let mut lists = tables.flat_map(|item| match item {
            Item::ArrayOfTables(a) => a.iter().filter_map(|t| t.get("rules")?.as_array()).collect::<Vec<_>>(),
            Item::Value(Value::Array(a)) => a.iter().filter_map(|t| t.as_inline_table()?.get("rules")?.as_array()).collect(),
            table => table.get("rules").and_then(Item::as_array).into_iter().collect(),
        });
        found.has_rule_files = lists.any(|rules| rules.iter().filter_map(Value::as_str).any(is_rule_file));
        if let Some(source) = doc.get("source").and_then(Item::as_table_like) {
            found.source = found.one(text, source)?;
            found.source_syntax = found.dialect(text, source)?;
        }
        let mut each = |t: Option<&dyn toml_edit::TableLike>| -> Result<(), ConfigError> {
            let (v, s) = match t {
                Some(t) => (found.one(text, t)?, found.dialect(text, t)?),
                None => (None, None),
            };
            found.overrides.push(v);
            found.override_syntax.push(s);
            Ok(())
        };
        match doc.get("override") {
            Some(Item::ArrayOfTables(a)) => {
                for t in a.iter() {
                    each(Some(t as &dyn toml_edit::TableLike))?;
                }
            }
            Some(Item::Value(Value::Array(a))) => {
                for t in a.iter() {
                    each(t.as_inline_table().map(|t| t as &dyn toml_edit::TableLike))?;
                }
            }
            _ => {}
        }
        Ok(found)
    }

    fn one(&mut self, text: &str, table: &dyn toml_edit::TableLike) -> Result<Option<String>, ConfigError> {
        let Some((item, given)) = table.get("sql").and_then(|i| Some((i, i.as_str()?))) else { return Ok(None) };
        let span = item.span();
        let names = SQL.map(sql_name);
        if names.contains(&given) {
            return Ok(None);
        }
        let accepted = || {
            let versions = cobaltite_grammars::pro_cobol::VERSIONS.join(", ");
            let names = names.map(|n| format!("\"{n}\"")).join(", ");
            format!("expected one of {names}, or \"oracle:\" and a version of Pro*COBOL: {versions}")
        };
        let Some(version) = given.strip_prefix("oracle:") else {
            return Err(ConfigError::at(text, &format!("unknown sql \"{given}\", {}", accepted()), span));
        };
        let Some(version) = cobaltite_grammars::pro_cobol::version(version) else {
            return Err(ConfigError::at(text, &format!("unknown version of Pro*COBOL in sql = \"{given}\", {}", accepted()), span));
        };
        if let Some(other) = table.get("pro-cobol").and_then(Item::as_str).filter(|p| *p != version) {
            let span = table.get("pro-cobol").and_then(Item::span);
            return Err(ConfigError::at(
                text,
                &format!("sql = \"{given}\" and pro-cobol = \"{other}\" disagree: give the version of Pro*COBOL in one of them"),
                span,
            ));
        }
        // A parsed document has the places of its values.
        let Some(span) = span else { return Err(ConfigError::new(format!("sql = \"{given}\": not found in the text"))) };
        self.spans.push((span, "\"oracle\"".into()));
        Ok(Some(version.to_string()))
    }

    /// `dialect = "MF:VC-2.3-U2"`: the syntax it names, `MF:VC-2.3-U2`; none for a name without a version, which the
    /// deserializer reads. The name is taken in either case, as `--dialect` takes it, and so is a level of
    /// Micro Focus, as `MF:LEVEL-18`, which stands for the product of that level.
    fn dialect(&mut self, text: &str, table: &dyn toml_edit::TableLike) -> Result<Option<String>, ConfigError> {
        let Some((item, given)) = table.get("dialect").and_then(|i| Some((i, i.as_str()?))) else { return Ok(None) };
        if !given.contains(':') || given == dialect_name(Dialect::Iso1985) {
            return Ok(None);
        }
        let span = item.span();
        let accepted = || {
            let versions = VERSIONED.iter().flat_map(|d| {
                let name = dialect_name(*d).to_uppercase();
                DIALECTS.iter().filter(move |x| x.name == name).flat_map(|x| x.all_versions()).map(|x| x.full_name())
            });
            let versions = versions.collect::<Vec<_>>().join(", ");
            format!("expected \"iso:1985\", or the name of ibm, mf or fujitsu with a version after a colon: {versions}")
        };
        let (name, version) = given.split_once(':').unwrap_or_default();
        if given.eq_ignore_ascii_case(dialect_name(Dialect::Iso1985)) {
            let Some(span) = span else { return Err(ConfigError::new(format!("dialect = \"{given}\": not found in the text"))) };
            self.spans.push((span, "\"iso:1985\"".into()));
            return Ok(None);
        }
        let Some(dialect) = VERSIONED.into_iter().find(|d| dialect_name(*d).eq_ignore_ascii_case(name)) else {
            let why = match Syntax::from_name(&given.to_uppercase()).is_some() {
                // ISO:2002 and the like: the syntax is known, the storage rules are not.
                true => format!(
                    "the versions of {} have no storage rules: give the storage rules with `dialect` (or `rules`) and the version with `syntax = \"{}\"`",
                    name.to_uppercase(),
                    given.to_uppercase()
                ),
                false => accepted(),
            };
            return Err(ConfigError::at(text, &format!("unknown dialect \"{given}\", {why}"), span));
        };
        let syntax = Syntax::from_name(&format!("{}:{version}", name.to_uppercase())).filter(|s| s.version.is_some());
        let own = || can_be_release(given, self.has_rule_files).then(|| format!("{}:{version}", name.to_uppercase()));
        let Some(syntax) = syntax.map(|s| s.full_name()).or_else(own) else {
            let why = Syntax::renamed(given).map_or_else(accepted, |now| format!("it is now called \"{now}\""));
            return Err(ConfigError::at(text, &format!("unknown version in dialect = \"{given}\", {why}"), span));
        };
        let other = table.get("syntax").and_then(Item::as_str);
        // One which is no syntax: Config::check says so, as without a version in `dialect`.
        let has_rule_files = self.has_rule_files;
        let differs = |s: &&str| match Syntax::from_name(s) {
            Some(s) => s.full_name() != syntax,
            None => can_be_release(s, has_rule_files) && !s.eq_ignore_ascii_case(&syntax),
        };
        if let Some(other) = other.filter(differs) {
            let span = table.get("syntax").and_then(Item::span);
            return Err(ConfigError::at(
                text,
                &format!("dialect = \"{given}\" and syntax = \"{other}\" disagree: give the version of the dialect in one of them"),
                span,
            ));
        }
        let Some(span) = span else { return Err(ConfigError::new(format!("dialect = \"{given}\": not found in the text"))) };
        self.spans.push((span, format!("\"{}\"", dialect_name(dialect))));
        // A syntax given as well stays as it is written.
        Ok(other.is_none().then_some(syntax))
    }

    /// The text with `"oracle"` for each `"oracle:V"` and `"mf"` for each `"MF:V"`. Only those values change,
    /// so lines stay where they were for the messages of the deserializer.
    fn text(&self, text: &str) -> String {
        let mut out = text.to_string();
        let mut spans = self.spans.clone();
        spans.sort_by_key(|(s, _)| std::cmp::Reverse(s.start));
        for (s, by) in spans {
            out.replace_range(s, &by);
        }
        out
    }
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, ConfigError> {
        let versioned = SqlVersions::of(text)?;
        let plain = versioned.text(text);
        let mut config: Config =
            toml_edit::de::from_str(&plain).map_err(|e| ConfigError::at(&plain, e.message(), e.span()))?;
        if let Some(v) = versioned.source {
            config.source.pro_cobol = v;
        }
        for (o, v) in config.overrides.iter_mut().zip(versioned.overrides) {
            if v.is_some() {
                o.pro_cobol = v;
            }
        }
        if let Some(s) = versioned.source_syntax {
            config.source.syntax = s;
        }
        for (o, s) in config.overrides.iter_mut().zip(versioned.override_syntax) {
            if s.is_some() {
                o.syntax = s;
            }
        }
        config.check()?;
        // Without it FORMAT=VARIABLE of Pro*COBOL gives the format of a file (Project::imply_format).
        config.source_format_given = text.parse::<DocumentMut>().ok().is_some_and(|d| d.get("source").and_then(|s| s.get("format")).is_some());
        Ok(config)
    }

    /// `[unspecified]` and that of each `[[override]]`, which [`crate::Project::new`] checks as well, as a
    /// configuration may come from elsewhere than [`Config::parse`].
    pub(crate) fn check_unspecified(&self) -> Result<(), ConfigError> {
        self.unspecified.check().map_err(|e| ConfigError::new(format!("[unspecified]: {e}")))?;
        for (i, o) in self.overrides.iter().enumerate() {
            if let Some(u) = &o.unspecified {
                u.check().map_err(|e| ConfigError::new(format!("[[override]] {} (files = {:?}): unspecified: {e}", i + 1, o.files.join(", "))))?;
            }
        }
        Ok(())
    }

    fn check(&self) -> Result<(), ConfigError> {
        for e in self.overrides.iter().filter_map(|o| o.encoding.as_ref()).chain([&self.source.encoding]) {
            cobaltite_core::util::check_encoding(e).map_err(ConfigError::new)?;
        }
        let mut rules = self.overrides.iter().filter_map(|o| o.rules.as_ref()).chain([&self.source.rules]).flatten();
        let has_rule_files = rules.any(|r| is_rule_file(r));
        for s in self.overrides.iter().filter_map(|o| o.syntax.as_ref()).chain([&self.source.syntax]) {
            if !s.is_empty() && Syntax::from_name(s).is_none() && !can_be_release(s, has_rule_files) {
                if let Some(now) = Syntax::renamed(s) {
                    return Err(ConfigError::new(format!("unknown syntax `{s}`, it is now called `{now}`")));
                }
                let known = DIALECTS.iter().flat_map(|d| d.all_versions()).map(|d| d.full_name());
                let known = known.collect::<Vec<_>>().join(", ");
                return Err(ConfigError::new(format!("unknown syntax `{s}`, expected one of {known}")));
            }
        }
        let not_mf = |d: Option<Dialect>, directives: Option<&Vec<String>>| {
            d.unwrap_or(self.source.dialect) != Dialect::Mf && directives.is_some_and(|d| !d.is_empty())
        };
        if not_mf(None, Some(&self.source.directives)) || self.overrides.iter().any(|o| not_mf(o.dialect, o.directives.as_ref())) {
            return Err(ConfigError::new("directives are only for the dialect mf"));
        }
        let not_oracle = |sql: Option<SqlPrecompiler>, options: Option<&Vec<String>>| {
            sql.unwrap_or(self.source.sql) != SqlPrecompiler::Oracle && options.is_some_and(|o| !o.is_empty())
        };
        if not_oracle(None, Some(&self.source.precompiler_options)) || self.overrides.iter().any(|o| not_oracle(o.sql, o.precompiler_options.as_ref())) {
            return Err(ConfigError::new("precompiler-options are only for sql = \"oracle\""));
        }
        let not_oracle = |sql: Option<SqlPrecompiler>, version: Option<&String>| {
            sql.unwrap_or(self.source.sql) != SqlPrecompiler::Oracle && version.is_some_and(|v| !v.is_empty())
        };
        if not_oracle(None, Some(&self.source.pro_cobol)) || self.overrides.iter().any(|o| not_oracle(o.sql, o.pro_cobol.as_ref())) {
            return Err(ConfigError::new("pro-cobol is only for sql = \"oracle\""));
        }
        let versions = self.overrides.iter().filter_map(|o| o.pro_cobol.as_ref()).chain([&self.source.pro_cobol]);
        if let Some(v) = versions.filter(|v| !v.is_empty()).find(|v| cobaltite_grammars::pro_cobol::version(v).is_none()) {
            let known = cobaltite_grammars::pro_cobol::VERSIONS.join(", ");
            return Err(ConfigError::new(format!("unknown version of Pro*COBOL `{v}`, expected one of {known}")));
        }
        self.check_unspecified()?;
        if self.parser.word_length < 0 {
            return Err(ConfigError::new("word-length must not be negative"));
        }
        if self.overrides.iter().filter_map(|o| o.tab_length).chain(self.source.tab_length).any(|n| n == 0) {
            return Err(ConfigError::new("tab-length must be at least 1"));
        }
        let mut stops = self.overrides.iter().filter_map(|o| o.tab_stops.as_ref()).chain([&self.source.tab_stops]);
        if stops.any(|s| !s.is_sorted()) {
            return Err(ConfigError::new("tab-stops must be in ascending order"));
        }
        Ok(())
    }
}

/// The text of a `cobaltite.toml` changed to say what `config` does. Only what
/// differs is touched, so comments and layout stay.
pub fn update(text: &str, config: &Config) -> Result<String, ConfigError> {
    config.check()?;
    let old = Config::parse(text)?;
    let mut doc: DocumentMut =
        text.parse().map_err(|e: toml_edit::TomlError| ConfigError::at(text, e.message(), e.span()))?;
    let write = |c: &Config| toml_edit::ser::to_document(c).map_err(|e| ConfigError::new(e.to_string()));
    let (before, after) = (write(&old)?, write(config)?);
    let had_pro_cobol = doc.get("source").and_then(|s| s.get("pro-cobol")).is_some();
    let had_syntax = doc.get("source").and_then(|s| s.get("syntax")).is_some();
    let given = doc.get("source").and_then(|s| s.get("dialect")).and_then(Item::as_str);
    let had_versioned_dialect = given.is_some_and(|d| d.contains(':') && d != dialect_name(Dialect::Iso1985));
    for section in ["project", "source", "copybooks", "parser", "cics"] {
        // By key, as one which is not set (`None`) is not there.
        let was = values(&before, section);
        let now = values(&after, section);
        for (key, _) in was.iter().filter(|(k, _)| !now.iter().any(|(n, _)| n == k)) {
            if let Some(here) = doc.get_mut(section).and_then(Item::as_table_like_mut) {
                here.remove(key);
            }
        }
        for (key, new) in now {
            if was.iter().any(|(k, v)| *k == key && same(v, &new)) {
                continue;
            }
            let here = doc.entry(section).or_insert_with(|| Item::Table(Table::new()));
            let Some(here) = here.as_table_like_mut() else { continue };
            if let (Some(new), Some(old)) = (new.as_inline_table(), here.get_mut(&key).and_then(Item::as_table_like_mut)) {
                merge(old, new);
                continue;
            }
            match here.get_mut(&key).and_then(Item::as_value_mut) {
                // Keeps a comment behind the value.
                Some(v) => {
                    let decor = v.decor().clone();
                    *v = new;
                    *v.decor_mut() = decor;
                }
                None => {
                    here.insert(&key, Item::Value(new.decorated(" ", "")));
                }
            }
        }
    }
    // `sql = "oracle:19"`, still Oracle, with another version: the version goes there too, so that the
    // two do not disagree, and no `pro-cobol` is added beside it.
    if old.source.pro_cobol != config.source.pro_cobol {
        if let Some(here) = doc.get_mut("source").and_then(Item::as_table_like_mut) {
            if let Some(v) = here.get_mut("sql").and_then(Item::as_value_mut).filter(|v| v.as_str().is_some_and(|s| s.starts_with("oracle:"))) {
                let version = &config.source.pro_cobol;
                let decor = v.decor().clone();
                *v = Value::from(if version.is_empty() { "oracle".to_string() } else { format!("oracle:{version}") });
                *v.decor_mut() = decor;
                if !had_pro_cobol {
                    here.remove("pro-cobol");
                }
            }
        }
    }
    // `dialect = "MF:VC-2.3-U2"`: the dialect and its version stay in one value where they still fit, so that
    // no `syntax` is added beside it; where they do not, as with another dialect, the two are written apart,
    // and the syntax is not lost.
    if had_versioned_dialect && (old.source.dialect != config.source.dialect || old.source.syntax != config.source.syntax) {
        if let Some(here) = doc.get_mut("source").and_then(Item::as_table_like_mut) {
            let (dialect, syntax) = (config.source.dialect, &config.source.syntax);
            let fits = VERSIONED.contains(&dialect)
                && Syntax::from_name(syntax).is_some_and(|s| s.version.is_some() && s.name.eq_ignore_ascii_case(dialect_name(dialect)));
            let value = if fits { syntax.clone() } else { dialect_name(dialect).to_string() };
            if let Some(v) = here.get_mut("dialect").and_then(Item::as_value_mut) {
                let decor = v.decor().clone();
                *v = Value::from(value);
                *v.decor_mut() = decor;
            }
            if fits && !had_syntax {
                here.remove("syntax");
            } else if !fits && !syntax.is_empty() && here.get("syntax").is_none() {
                here.insert("syntax", Item::Value(Value::from(syntax.clone()).decorated(" ", "")));
            }
        }
    }
    if old.overrides != config.overrides {
        replace_list(&mut doc, &after, "override");
    }
    if old.columns != config.columns {
        replace_list(&mut doc, &after, "column");
    }
    if old.unspecified != config.unspecified {
        match after.get("unspecified").filter(|_| config.unspecified != Unspecified::default()) {
            Some(u) => {
                doc.insert("unspecified", u.clone());
            }
            None => {
                doc.remove("unspecified");
            }
        }
    }
    if old.lint != config.lint {
        match after.get("lint").filter(|_| config.lint != Lint::default()) {
            Some(lint) => {
                doc.insert("lint", lint.clone());
            }
            None => {
                doc.remove("lint");
            }
        }
    }
    Ok(doc.to_string())
}

/// Changes a table with names of the user, such as `[cics.transactions]`.
fn merge(here: &mut dyn toml_edit::TableLike, new: &toml_edit::InlineTable) {
    let gone: Vec<String> = here.iter().map(|(k, _)| k.to_string()).filter(|k| !new.contains_key(k)).collect();
    gone.iter().for_each(|k| drop(here.remove(k)));
    for (k, v) in new.iter() {
        match here.get_mut(k).and_then(Item::as_value_mut) {
            Some(old) => {
                let decor = old.decor().clone();
                *old = v.clone();
                *old.decor_mut() = decor;
            }
            None => {
                here.insert(k, Item::Value(v.clone().decorated(" ", "")));
            }
        }
    }
}

/// The sections are written in full, so always have the same keys.
fn values(doc: &DocumentMut, section: &str) -> Vec<(String, Value)> {
    doc.get(section)
        .and_then(Item::as_table_like)
        .map(|t| t.iter().filter_map(|(k, v)| Some((k.to_string(), v.as_value()?.clone()))).collect())
        .unwrap_or_default()
}

fn same(a: &Value, b: &Value) -> bool {
    a.to_string().trim() == b.to_string().trim()
}

fn replace_list(doc: &mut DocumentMut, from: &DocumentMut, name: &str) {
    let mut out = toml_edit::ArrayOfTables::new();
    match from.get(name) {
        Some(Item::ArrayOfTables(a)) => a.iter().for_each(|t| out.push(t.clone())),
        Some(Item::Value(Value::Array(a))) => {
            a.iter().filter_map(Value::as_inline_table).for_each(|t| out.push(t.clone().into_table()))
        }
        _ => {}
    }
    // Positions from the other document would put it in an odd place.
    doc.remove(name);
    if !out.is_empty() {
        let tables: toml_edit::ArrayOfTables = out
            .iter()
            .map(|t| {
                let mut fresh = Table::new();
                t.iter().for_each(|(k, v)| {
                    if let Some(v) = v.as_value() {
                        fresh.insert(k, Item::Value(v.clone().decorated(" ", "")));
                    }
                });
                fresh.decor_mut().set_prefix("\n");
                fresh
            })
            .collect();
        doc.insert(name, Item::ArrayOfTables(tables));
    }
}
