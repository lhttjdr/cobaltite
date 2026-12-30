//! Behaviour no manual settles: the registry of such points, the policy of the user for them, and
//! the one resolver which turns the two into a decision (docs/unspecified-behaviour.md).
//!
//! A point is a place where the manuals, after a full search, do not settle what a program does:
//! they call the result undefined, leave it to the implementor without telling the choice, or are
//! silent. For each the user chooses a level:
//!
//! - `refuse`, the default of all but a few points ([`Point::default`]): nothing is executed, as with any refusal.
//! - `measured`: the value measured on an allowed source ([`Source`]), with a warning. Without
//!   such a source for the point, or without a recorded value, it still refuses.
//! - `unguaranteed`: the choice recorded in the registry, with a warning that no manual guarantees
//!   it. Without a recorded choice it still refuses.
//!
//! Every back end asks [`Registry::decide`] and nothing else; no crate keeps its own switch for
//! these points. The texts of refusals and warnings are written here only, and `Unspecified.java`
//! of `cobaltite-java` is generated from this registry with the same texts.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use toml_edit::{DocumentMut, Item, Table};

/// The class of a point, after the terms of the ISO COBOL standard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Class {
    /// The manual or the standard says that the result is undefined, or that a program must not do it.
    Undefined,
    /// The standard leaves the choice to the implementor, and the manual of the vendor does not state it.
    Unspecified,
    /// The manual neither forbids it nor leaves it open: it is silent, or its pages disagree.
    Unknown,
}

impl Class {
    pub const ALL: [Class; 3] = [Class::Undefined, Class::Unspecified, Class::Unknown];

    pub fn name(self) -> &'static str {
        match self {
            Class::Undefined => "undefined",
            Class::Unspecified => "unspecified",
            Class::Unknown => "unknown",
        }
    }

    pub fn of(name: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.name() == name)
    }
}

impl fmt::Display for Class {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// What the user chooses for a point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Level {
    /// Nothing is executed.
    #[default]
    Refuse,
    /// The value measured on an allowed source.
    Measured,
    /// The choice recorded in the registry, which no manual guarantees.
    Unguaranteed,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Refuse, Level::Measured, Level::Unguaranteed];

    pub fn name(self) -> &'static str {
        match self {
            Level::Refuse => "refuse",
            Level::Measured => "measured",
            Level::Unguaranteed => "unguaranteed",
        }
    }

    pub fn of(name: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|l| l.name() == name)
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The sources on which values may be measured, each for its own scopes only. The compilers and
/// run-time systems of IBM, Micro Focus, Fujitsu and Hitachi are never one (docs/evidence/README.md).
pub const SOURCES: &[(&str, &str, &[&str])] = &[
    ("cobc", "GnuCOBOL cobc", &["GC"]),
    ("oracle-free", "Oracle Database Free", &["ORACLE", "PLSQL"]),
    ("ibm-mq", "the IBM MQ developer queue manager with its C client", &["MQ"]),
];

/// The scopes a point can have: a dialect, as rule files name them, or a subsystem. `ORACLE` is
/// what the database answers to Pro*COBOL; what the precompiler or SQLLIB decide is `SQL`. `SOURCE` is how
/// every dialect but GC reads the text of a source, such as its lines (USR001, USR002).
pub const SCOPES: &[&str] =
    &["MF", "IBM", "GC", "RM", "ACU", "FJ", "HI", "ISO", "SOURCE", "CICS", "DLI", "SQL", "ORACLE", "PLSQL", "MQ", "OPENTP1"];

/// The areas of the registry: the prefix of their codes, the file, and what they are about.
pub const AREAS: &[(&str, &str, &str)] = &[
    ("URR", "run", "run-time rules of the rule files, undefined run-time results"),
    ("UAR", "arithmetic", "arithmetic"),
    ("UDT", "data", "data, statements, intrinsic functions"),
    ("UNC", "national", "DBCS and national characters"),
    ("UFI", "files", "files and SORT"),
    ("UCA", "calls", "CALL, ENTRY, program names"),
    ("UCB", "copybooks", "COPY and copybook search"),
    ("UDI", "directives", "directives, options, run-time configuration"),
    ("USR", "source", "the text of a source: its lines"),
    ("USC", "screens", "screens, ACCEPT and DISPLAY"),
    ("UXJ", "markup", "XML and JSON"),
    ("UOO", "objects", "the Micro Focus class library"),
    ("USQ", "sql", "EXEC SQL"),
    ("UPL", "plsql", "the PL/SQL interpreter"),
    ("UMQ", "mq", "IBM MQ"),
    ("UCI", "cics", "CICS"),
    ("UDL", "dli", "DL/I"),
    ("UTP", "opentp1", "Hitachi OpenTP1"),
];

const FILES: &[(&str, &str)] = &[
    ("run", include_str!("../unspecified/run.toml")),
    ("arithmetic", include_str!("../unspecified/arithmetic.toml")),
    ("data", include_str!("../unspecified/data.toml")),
    ("national", include_str!("../unspecified/national.toml")),
    ("files", include_str!("../unspecified/files.toml")),
    ("calls", include_str!("../unspecified/calls.toml")),
    ("copybooks", include_str!("../unspecified/copybooks.toml")),
    ("directives", include_str!("../unspecified/directives.toml")),
    ("source", include_str!("../unspecified/source.toml")),
    ("screens", include_str!("../unspecified/screens.toml")),
    ("markup", include_str!("../unspecified/markup.toml")),
    ("objects", include_str!("../unspecified/objects.toml")),
    ("sql", include_str!("../unspecified/sql.toml")),
    ("plsql", include_str!("../unspecified/plsql.toml")),
    ("mq", include_str!("../unspecified/mq.toml")),
    ("cics", include_str!("../unspecified/cics.toml")),
    ("dli", include_str!("../unspecified/dli.toml")),
    ("opentp1", include_str!("../unspecified/opentp1.toml")),
];

/// A value measured on an allowed source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measured {
    /// One of [`SOURCES`].
    pub source: String,
    pub version: String,
    pub value: String,
    /// The test which pins it: `<file>::<name>`.
    pub test: String,
}

/// The choice of Cobaltite for `unguaranteed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub value: String,
    pub why: String,
}

/// A point of the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    /// `U` + 2 letters + 3 digits, as `UCI031`.
    pub code: String,
    /// `unspecified.<area>.<name>`.
    pub name: String,
    pub class: Class,
    /// One of [`SCOPES`], or several with `, ` between them, for a rule which dialects share: `MF, IBM`. See [`Point::scopes`].
    pub scope: String,
    /// What a program does there, as a phrase: "READ UPDATE of a record which ...".
    pub what: String,
    /// Where the search is recorded, or the page which calls the result undefined.
    pub searched: String,
    /// What the place which asks can take; empty when it offers none.
    pub values: Vec<String>,
    pub measured: Vec<Measured>,
    pub unguaranteed: Option<Choice>,
    /// The level it has where neither the command line nor the project says anything: `refuse`, or `unguaranteed` for a point
    /// whose choice is what nearly every program expects, so that a run goes on with a warning (`default = "unguaranteed"`).
    pub default: Level,
}

impl Point {
    /// The scopes it is for, each one of [`SCOPES`].
    pub fn scopes(&self) -> impl Iterator<Item = &str> {
        self.scope.split(", ")
    }

    /// The sources allowed for each of its scopes.
    pub fn allowed_sources(&self) -> Vec<&'static str> {
        SOURCES.iter().filter(|(_, _, scopes)| self.scopes().all(|s| scopes.contains(&s))).map(|(s, _, _)| *s).collect()
    }

    /// The levels other than `refuse` which can accept it: `measured` where a value is recorded
    /// from an allowed source, `unguaranteed` where a choice is recorded.
    pub fn levels(&self) -> Vec<Level> {
        let mut levels = Vec::new();
        if self.measurement().is_ok() {
            levels.push(Level::Measured);
        }
        if self.unguaranteed.is_some() {
            levels.push(Level::Unguaranteed);
        }
        levels
    }

    /// The value measured on an allowed source: the last one recorded, when all agree.
    fn measurement(&self) -> Result<&Measured, Why> {
        let allowed = self.allowed_sources();
        if allowed.is_empty() {
            return Err(Why::NoSource);
        }
        // The registry holds only measurements on sources allowed for the scope (`point`).
        let measured: Vec<&Measured> = self.measured.iter().collect();
        match measured.last() {
            None => Err(Why::NotMeasured),
            Some(last) if measured.iter().any(|m| m.value != last.value) => Err(Why::Disagree),
            Some(last) => Ok(last),
        }
    }
}

/// Why a point is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The level is `refuse`.
    Refused,
    /// `measured`, and no source is allowed for the scope of the point.
    NoSource,
    /// `measured`, and nothing is recorded from an allowed source.
    NotMeasured,
    /// `measured`, and the recorded values differ.
    Disagree,
    /// `unguaranteed`, and no choice is recorded.
    NoChoice,
    /// The code is not in the registry: a defect of Cobaltite, which the tests of the registry find.
    NotRegistered,
}

/// A measured value, as a notice names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub name: String,
    pub version: String,
}

/// A point which is refused. [`Refusal::text`] says what was asked and how it could be accepted;
/// [`Refusal::with`] adds that to the text the place had before it moved onto the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: String,
    pub name: String,
    pub class: Option<Class>,
    /// What the policy asked for.
    pub level: Level,
    pub why: Why,
    /// The levels the user could set instead.
    pub levels: Vec<Level>,
    pub text: String,
}

impl Refusal {
    /// The text of the place, with what the registry adds.
    pub fn with(&self, place: &str) -> String {
        format!("{place} ({})", self.text)
    }
}

/// A point which is accepted with a warning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub code: String,
    pub name: String,
    pub class: Class,
    pub level: Level,
    /// With `measured`.
    pub source: Option<Source>,
    pub value: String,
    pub text: String,
}

/// What the resolver decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision<'r> {
    Refuse(Refusal),
    Accept { value: &'r str, notice: Notice },
}

/// The points, by code, and the codes which went away.
#[derive(Debug, Default)]
pub struct Registry {
    points: BTreeMap<String, Point>,
    /// Codes never used again, with why they went away.
    pub retired: BTreeMap<String, String>,
    /// The names which some of them had, with their codes.
    pub retired_names: BTreeMap<String, String>,
}

/// A mistake in a file of the registry, or in a policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake(pub String);

impl fmt::Display for Mistake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Mistake {}

/// The registry which Cobaltite has, read once.
pub fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut all = Registry::default();
        for (area, text) in FILES {
            // A file of the registry which cannot be read is a defect of Cobaltite: the tests read them.
            all.add(area, text).unwrap_or_else(|e| panic!("unspecified/{area}.toml: {e}"));
        }
        all
    })
}

/// Whether `code` is `U` + 2 upper-case letters + 3 digits.
pub fn is_code(code: &str) -> bool {
    let b = code.as_bytes();
    b.len() == 6 && b[0] == b'U' && b[1..3].iter().all(u8::is_ascii_uppercase) && b[3..].iter().all(u8::is_ascii_digit)
}

impl Registry {
    /// Adds the points of the file of `area` (one of [`AREAS`]).
    pub fn add(&mut self, area: &str, text: &str) -> Result<(), Mistake> {
        let wrong = |m: String| Mistake(m);
        let prefix = AREAS.iter().find(|a| a.1 == area).map(|a| a.0).ok_or_else(|| wrong(format!("no area {area}")))?;
        let doc: DocumentMut = text.parse().map_err(|e: toml_edit::TomlError| wrong(e.to_string()))?;
        for (key, item) in doc.iter() {
            if key == "retired" {
                let table = item.as_table_like().ok_or_else(|| wrong("retired is not a table".into()))?;
                for (code, why) in table.iter() {
                    let why = why.as_str().ok_or_else(|| wrong(format!("retired {code}: not a text")))?;
                    self.retired.insert(code.to_string(), why.to_string());
                }
                continue;
            }
            if key == "retired-names" {
                let table = item.as_table_like().ok_or_else(|| wrong("retired-names is not a table".into()))?;
                for (name, code) in table.iter() {
                    let code = code.as_str().ok_or_else(|| wrong(format!("retired {name}: not a text")))?;
                    self.retired_names.insert(name.to_string(), code.to_string());
                }
                continue;
            }
            if !is_code(key) || !key.starts_with(prefix) {
                return Err(wrong(format!("{key}: not a code of the area {prefix}")));
            }
            let table = item.as_table().ok_or_else(|| wrong(format!("{key}: not a table")))?;
            let point = point(key, area, table).map_err(|m| wrong(format!("{key}: {m}")))?;
            if self.points.insert(key.to_string(), point).is_some() {
                return Err(wrong(format!("{key} twice")));
            }
        }
        Ok(())
    }

    pub fn points(&self) -> impl Iterator<Item = &Point> {
        self.points.values()
    }

    /// The point of a code or a name.
    pub fn point(&self, code_or_name: &str) -> Option<&Point> {
        self.points.get(code_or_name).or_else(|| self.points.values().find(|p| p.name == code_or_name))
    }

    /// What to do at the point `code`, under `policy`.
    pub fn decide(&self, code: &str, policy: &Policy) -> Decision<'_> {
        let Some(point) = self.points.get(code) else {
            debug_assert!(false, "{code} is not in the registry");
            let level = policy.level_of(code, None);
            let text = format!("{code} is not in the registry of behaviour no manual settles, which is a defect of Cobaltite");
            return Decision::Refuse(Refusal { code: code.into(), name: String::new(), class: None, level, why: Why::NotRegistered, levels: Vec::new(), text });
        };
        let level = policy.level_of(code, Some(point));
        let accepted = match level {
            Level::Refuse => Err(Why::Refused),
            Level::Measured => point.measurement().map(|m| (m.value.as_str(), Some(Source { name: m.source.clone(), version: m.version.clone() }))),
            Level::Unguaranteed => point.unguaranteed.as_ref().map(|c| (c.value.as_str(), None)).ok_or(Why::NoChoice),
        };
        match accepted {
            Ok((value, source)) => {
                let text = notice_text(point, level, value, source.as_ref());
                Decision::Accept { value, notice: Notice { code: point.code.clone(), name: point.name.clone(), class: point.class, level, source, value: value.to_string(), text } }
            }
            Err(why) => {
                let levels = point.levels();
                let text = refusal_text(point, level, why, &levels);
                Decision::Refuse(Refusal { code: point.code.clone(), name: point.name.clone(), class: Some(point.class), level, why, levels, text })
            }
        }
    }
}

fn point(code: &str, area: &str, table: &Table) -> Result<Point, String> {
    let text = |key: &str| -> Result<String, String> {
        table.get(key).and_then(Item::as_str).map(str::to_string).ok_or_else(|| format!("no text {key}"))
    };
    let texts = |item: Option<&Item>| -> Result<Vec<String>, String> {
        match item {
            None => Ok(Vec::new()),
            Some(i) => i.as_array().ok_or("values is not a list")?.iter().map(|v| v.as_str().map(str::to_string).ok_or_else(|| "values: not a text".to_string())).collect(),
        }
    };
    for (key, _) in table.iter() {
        if !["name", "class", "scope", "what", "searched", "values", "measured", "unguaranteed", "default"].contains(&key) {
            return Err(format!("unknown key {key}"));
        }
    }
    let name = text("name")?;
    if !name.starts_with(&format!("unspecified.{area}.")) {
        return Err(format!("the name {name} is not unspecified.{area}.<name>"));
    }
    let class = text("class")?;
    let class = Class::of(&class).ok_or_else(|| format!("no class {class}"))?;
    let scope = text("scope")?;
    let scopes: Vec<&str> = scope.split(", ").collect();
    if scopes.iter().enumerate().any(|(i, s)| !SCOPES.contains(s) || scopes[..i].contains(s)) {
        return Err(format!("no scope {scope}"));
    }
    let values = texts(table.get("values"))?;
    let value_of = |t: &dyn toml_edit::TableLike, what: &str| -> Result<String, String> {
        let v = t.get("value").and_then(Item::as_str).ok_or_else(|| format!("{what}: no value"))?;
        if !values.iter().any(|x| x == v) {
            return Err(format!("{what}: the value {v} is not one of values"));
        }
        Ok(v.to_string())
    };
    let get = |t: &dyn toml_edit::TableLike, key: &str, what: &str| -> Result<String, String> {
        t.get(key).and_then(Item::as_str).map(str::to_string).ok_or_else(|| format!("{what}: no {key}"))
    };
    let mut measured = Vec::new();
    if let Some(item) = table.get("measured") {
        let list = item.as_array_of_tables().ok_or("measured is not [[measured]]")?;
        for m in list.iter() {
            let source = get(m, "source", "measured")?;
            match SOURCES.iter().find(|s| s.0 == source) {
                None => return Err(format!("measured: no source {source}")),
                // Never a source outside its scopes: GnuCOBOL is no evidence for Micro Focus (docs/evidence/README.md).
                Some((_, _, allowed)) if !scopes.iter().all(|s| allowed.contains(s)) => return Err(format!("measured: {source} is no source for {scope}")),
                Some(_) => {}
            }
            measured.push(Measured { source, version: get(m, "version", "measured")?, value: value_of(m, "measured")?, test: get(m, "test", "measured")? });
        }
    }
    let unguaranteed = match table.get("unguaranteed") {
        None => None,
        Some(item) => {
            let t = item.as_table_like().ok_or("unguaranteed is not a table")?;
            Some(Choice { value: value_of(t, "unguaranteed")?, why: get(t, "why", "unguaranteed")? })
        }
    };
    // `refuse` is not written, as every point without the key has it.
    let default = match table.get("default") {
        None => Level::Refuse,
        Some(d) if d.as_str() == Some(Level::Unguaranteed.name()) && unguaranteed.is_some() => Level::Unguaranteed,
        Some(_) => return Err("default can only be \"unguaranteed\", and needs a choice in [unguaranteed]".into()),
    };
    Ok(Point { code: code.to_string(), name, class, scope, what: text("what")?, searched: text("searched")?, values, measured, unguaranteed, default })
}

/// The name of a source, as a notice gives it.
fn source_name(source: &str) -> &str {
    SOURCES.iter().find(|s| s.0 == source).map_or(source, |s| s.1)
}

/// The text of a refusal. `Unspecified.java` has the same.
pub fn refusal_text(point: &Point, level: Level, why: Why, levels: &[Level]) -> String {
    let head = format!("{} {}, {}: {} is not settled by the manuals (searched: {})", point.code, point.name, point.class, point.what, point.searched);
    let reason = match why {
        Why::Refused | Why::NotRegistered => String::new(),
        Why::NoSource => format!("; {level} was asked, but no source may be measured for {}", point.scope),
        Why::NotMeasured => format!("; {level} was asked, but no value measured on {} is recorded", point.allowed_sources().join(" or ")),
        Why::Disagree => format!("; {level} was asked, but the recorded measurements differ"),
        Why::NoChoice => format!("; {level} was asked, but no choice is recorded"),
    };
    let way = match levels {
        [] => "; no level accepts it".to_string(),
        some => format!("; [unspecified] in cobaltite.toml or --unspecified {}=<level> accepts it with {}", point.code, some.iter().map(|l| l.name()).collect::<Vec<_>>().join(" or ")),
    };
    format!("{head}{reason}{way}")
}

/// The text of a warning. `Unspecified.java` has the same.
pub fn notice_text(point: &Point, level: Level, value: &str, source: Option<&Source>) -> String {
    let head = format!("{} {}, {}: {}", point.code, point.name, point.class, point.what);
    match (level, source, &point.unguaranteed) {
        (Level::Measured, Some(s), _) => format!("{head}: the value {value} measured on {} {} is used", source_name(&s.name), s.version),
        (_, _, Some(c)) => format!("{head}: {value} is used, which no manual guarantees ({})", c.why),
        _ => format!("{head}: {value} is used, which no manual guarantees"),
    }
}

/// Levels by key: a default, classes, and codes or prefixes of codes (names are kept as their codes).
/// Within a layer a point takes, from the most specific to the least, the level of its code, of the
/// longest prefix of its code, of its class, or the default.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Layer {
    pub default: Option<Level>,
    pub classes: BTreeMap<Class, Level>,
    pub rules: BTreeMap<String, Level>,
}

impl Layer {
    /// Sets the level of `key`: `default`, a class, a prefix of codes, a code or a name.
    pub fn set(&mut self, key: &str, level: &str) -> Result<(), Mistake> {
        let level = Level::of(level).ok_or_else(|| Mistake(format!("{level} is no level: refuse, measured or unguaranteed")))?;
        if key == "default" {
            self.default = Some(level);
        } else if let Some(class) = Class::of(key) {
            self.classes.insert(class, level);
        } else {
            let code = code_of(key)?;
            self.rules.insert(code, level);
        }
        Ok(())
    }

    /// What `later` sets replaces what this sets.
    pub fn merge(&mut self, later: &Layer) {
        if later.default.is_some() {
            self.default = later.default;
        }
        self.classes.extend(later.classes.iter().map(|(c, l)| (*c, *l)));
        self.rules.extend(later.rules.iter().map(|(k, l)| (k.clone(), *l)));
    }

    /// The level of its code, of the longest prefix of its code, or of its class.
    fn specific(&self, code: &str, point: Option<&Point>) -> Option<Level> {
        if let Some(level) = self.rules.get(code) {
            return Some(*level);
        }
        let prefix = self.rules.iter().filter(|(k, _)| code.starts_with(k.as_str())).max_by_key(|(k, _)| k.len());
        prefix.map(|(_, l)| *l).or_else(|| point.and_then(|p| self.classes.get(&p.class).copied()))
    }
}

/// The policy of the user, in two layers (docs/unspecified-behaviour.md, "Configuration"):
///
/// - `project`: `[unspecified]` of `cobaltite.toml`, then each `[[override]]` of the file, merged in
///   that order, so that a later one replaces what an earlier one set for the same key;
/// - `command`: `--unspecified`, which wins over the project: `--unspecified LEVEL` gives every point
///   that level, whatever the project says, and `--unspecified KEY=LEVEL` that key.
///
/// A point takes the level of the command line for it (code, prefix or class), else its default,
/// else that of the project for it, else the default of the project, else that of the point itself
/// ([`Point::default`]), which is `refuse` for nearly all.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Policy {
    pub project: Layer,
    pub command: Layer,
}

impl Policy {
    /// Every point at `level`, as `--unspecified LEVEL` gives it.
    pub fn all(level: Level) -> Policy {
        Policy { command: Layer { default: Some(level), ..Default::default() }, ..Default::default() }
    }

    /// Sets `key` in the layer of the project: `default`, a class, a prefix of codes, a code or a name.
    pub fn set(&mut self, key: &str, level: &str) -> Result<(), Mistake> {
        self.project.set(key, level)
    }

    /// Takes `--unspecified LEVEL` (every point) or `--unspecified KEY=LEVEL`, in the layer of the
    /// command line.
    pub fn take(&mut self, argument: &str) -> Result<(), Mistake> {
        match argument.split_once('=') {
            Some((key, level)) => self.command.set(key.trim(), level.trim()),
            None => self.command.set("default", argument.trim()),
        }
    }

    /// What `later` sets replaces what this sets, in each layer.
    pub fn merge(&mut self, later: &Policy) {
        self.project.merge(&later.project);
        self.command.merge(&later.command);
    }

    /// The level of a point.
    pub fn level_of(&self, code: &str, point: Option<&Point>) -> Level {
        self.command
            .specific(code, point)
            .or(self.command.default)
            .or_else(|| self.project.specific(code, point))
            .or(self.project.default)
            .unwrap_or_else(|| point.map(|p| p.default).unwrap_or_default())
    }

    /// The level of every point of the registry, as a translation records it: `compile` and `java`
    /// resolve the policy when they translate.
    pub fn resolved(&self) -> Vec<(&'static str, Level)> {
        registry().points().map(|p| (p.code.as_str(), self.level_of(&p.code, Some(p)))).collect()
    }
}

/// The code of a key of the policy: a code or a name of the registry, or a prefix of codes, which
/// is the prefix of an area or a longer start of a code of the registry.
fn code_of(key: &str) -> Result<String, Mistake> {
    let all = registry();
    if let Some(point) = all.point(key) {
        return Ok(point.code.clone());
    }
    let is_prefix = (3..6).contains(&key.len()) && AREAS.iter().any(|a| key.starts_with(a.0)) && key.bytes().skip(3).all(|b| b.is_ascii_digit());
    if is_prefix {
        return Ok(key.to_string());
    }
    if let Some(why) = all.retired.get(all.retired_names.get(key).map_or(key, |code| code)) {
        return Err(Mistake(format!("{key} is no longer a point, so remove this setting: {why}")));
    }
    if is_code(key) {
        return Err(Mistake(format!("{key} is not in the registry of behaviour no manual settles")));
    }
    Err(Mistake(format!("{key} is no code, prefix, name or class of behaviour no manual settles")))
}

/// The points reached in a run unit: what the command line lists as `unspecified` of `run`, each
/// with its first position and how often it was reached.
#[derive(Clone, Debug)]
pub struct Notices<P> {
    pub reached: Vec<Reached<P>>,
    /// What is told of the run beside the points, see [`tell`].
    pub told: Vec<Told<P>>,
}

impl<P> Default for Notices<P> {
    fn default() -> Self {
        Notices { reached: Vec::new(), told: Vec::new() }
    }
}

#[derive(Clone, Debug)]
pub struct Reached<P> {
    pub notice: Notice,
    pub position: P,
    pub count: u64,
}

/// A warning which only the run could give, with the position where it came first.
#[derive(Clone, Debug)]
pub struct Told<P> {
    pub id: &'static str,
    pub text: String,
    pub position: P,
    pub count: u64,
}

impl<P> Notices<P> {
    pub fn record(&mut self, notice: &Notice, position: impl FnOnce() -> P) {
        match self.reached.iter_mut().find(|r| r.notice.code == notice.code) {
            Some(r) => r.count += 1,
            None => self.reached.push(Reached { notice: notice.clone(), position: position(), count: 1 }),
        }
    }
}

impl<P> Notices<P> {
    /// As [`Notices::record`], for a point reached `count` times, as [`take_reached`] gives them.
    pub fn record_times(&mut self, notice: &Notice, count: u64, position: impl FnOnce() -> P) {
        match self.reached.iter_mut().find(|r| r.notice.code == notice.code) {
            Some(r) => r.count += count,
            None => self.reached.push(Reached { notice: notice.clone(), position: position(), count }),
        }
    }

    /// The same for what [`take_told`] gives.
    pub fn record_told(&mut self, id: &'static str, text: String, count: u64, position: impl FnOnce() -> P) {
        match self.told.iter_mut().find(|t| t.id == id && t.text == text) {
            Some(t) => t.count += count,
            None => self.told.push(Told { id, text, position: position(), count }),
        }
    }
}

// -- the one sink of notices, and codes in texts ------------------------------------------------
//
// A refusal reaches the JSON of check and run with its code, and an accepted point with its notice,
// by one path whatever the crate which asked (docs/unspecified-behaviour.md, "JSON"):
//
// - A refusal travels as the text of the error of its crate (`cobaltite_ir::Error`, a failure of the
//   interpreter, an exception of Java), which [`Refusal::with`] made. [`Registry::named_in`] finds the
//   point again in that text, so that no error type of a back end needs a field of its own for it.
// - A notice goes to the sink of the thread, as charset and the like of `cobaltite-runtime` are of the
//   run unit: [`Decision::noted`] puts it there, and whoever knows where it was reached takes it with
//   [`take_reached`]: the command line after lowering, the interpreter after each operation.

thread_local! {
    /// The notices given since they were last taken, each with how often.
    static REACHED: std::cell::RefCell<Vec<(Notice, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The warnings given since they were last taken, see [`tell`].
    static TOLD: std::cell::RefCell<Vec<(&'static str, String, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Whether [`REACHED`] or [`TOLD`] has any, which the interpreter asks after every operation.
    static ANY_REACHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Records that a point was accepted with its notice; [`take_reached`] gives it to whoever knows where.
pub fn note(notice: &Notice) {
    REACHED.with(|r| {
        let mut r = r.borrow_mut();
        match r.iter_mut().find(|(n, _)| n.code == notice.code) {
            Some((_, count)) => *count += 1,
            None => r.push((notice.clone(), 1)),
        }
    });
    ANY_REACHED.with(|a| a.set(true));
}

/// Records a warning of the run which is no point: its ID and its text, by which it is counted. [`take_told`] gives it as [`take_reached`]
/// gives the notices.
pub fn tell(id: &'static str, text: String) {
    TOLD.with(|t| {
        let mut t = t.borrow_mut();
        match t.iter_mut().find(|(i, x, _)| *i == id && *x == text) {
            Some((.., count)) => *count += 1,
            None => t.push((id, text, 1)),
        }
    });
    ANY_REACHED.with(|a| a.set(true));
}

/// The warnings recorded since this was last called, each with how often.
pub fn take_told() -> Vec<(&'static str, String, u64)> {
    TOLD.with(|t| std::mem::take(&mut *t.borrow_mut()))
}

/// Whether a notice or a warning was recorded since [`take_reached`] was last called.
pub fn any_reached() -> bool {
    ANY_REACHED.with(|a| a.get())
}

/// The notices recorded since this was last called, in the order in which they were first given,
/// each with how often it was given.
pub fn take_reached() -> Vec<(Notice, u64)> {
    ANY_REACHED.with(|a| a.set(false));
    REACHED.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

impl<'r> Decision<'r> {
    /// The value to use, after the notice went to the sink ([`note`]); or the refusal. Every place which
    /// can accept a point asks `registry().decide(code, policy).noted()`.
    pub fn noted(self) -> Result<&'r str, Refusal> {
        match self {
            Decision::Accept { value, notice } => {
                note(&notice);
                Ok(value)
            }
            Decision::Refuse(r) => Err(r),
        }
    }
}

impl Registry {
    /// The point whose refusal or notice is in `text`, as [`refusal_text`] and [`notice_text`] start
    /// it: its code, its name and its class (`UDI006 unspecified.directives.dbspace-mixed-ebcdic,
    /// undefined: `). The first, if the text names several. Nothing else in a text is taken for a point.
    pub fn named_in(&self, text: &str) -> Option<&Point> {
        let bytes = text.as_bytes();
        (0..bytes.len().saturating_sub(5)).filter(|&i| bytes[i] == b'U' && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric())).find_map(|i| {
            let code = text.get(i..i + 6)?;
            let point = self.points.get(code).filter(|_| is_code(code))?;
            text[i..].starts_with(&format!("{} {}, {}: ", point.code, point.name, point.class)).then_some(point)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(argument: &str) -> Policy {
        let mut p = Policy::default();
        p.take(argument).unwrap();
        p
    }

    /// UDI006 (HRCDRHCDIR2J): the text of the place with the refusal names the point; texts which
    /// only mention a code, or which are of no point, name none.
    #[test]
    fn refusal_in_a_text_names_its_point_hrcdrhcdir2j() {
        let Decision::Refuse(r) = registry().decide("UDI006", &Policy::default()) else { panic!("refused") };
        let text = r.with("DBSPACE\"MIXED\" with CHARSET\"EBCDIC\"");
        assert_eq!(registry().named_in(&text).map(|p| p.code.as_str()), Some("UDI006"));
        assert_eq!(registry().named_in(&r.text).map(|p| p.code.as_str()), Some("UDI006"));
        for none in ["", "UDI006", "see UDI006 in the docs", "XUDI006 unspecified.directives.dbspace-mixed-ebcdic, undefined: ", "UZZ999 unspecified.zz.z, unknown: "] {
            assert!(registry().named_in(none).is_none(), "{none}");
        }
    }

    /// URR035 (HRLHLHCLANU944): an accepted point goes to the sink once, with how often it was given,
    /// and is gone after it was taken; a refused one does not go there.
    #[test]
    fn accepted_points_go_to_the_sink_hrlhlhclanu944() {
        take_reached();
        assert_eq!(registry().decide("URR035", &policy("URR035=unguaranteed")).noted(), Ok("little-endian"));
        assert!(registry().decide("URR035", &policy("URR035=unguaranteed")).noted().is_ok());
        assert!(registry().decide("UMQ001", &policy("measured")).noted().is_err());
        assert!(any_reached());
        let reached = take_reached();
        assert_eq!(reached.iter().map(|(n, c)| (n.code.as_str(), *c)).collect::<Vec<_>>(), [("URR035", 2)]);
        assert!(!any_reached() && take_reached().is_empty());
        let mut notices = Notices::default();
        notices.record_times(&reached[0].0, 2, || 1);
        notices.record_times(&reached[0].0, 3, || 9);
        assert_eq!((notices.reached.len(), notices.reached[0].count, notices.reached[0].position), (1, 5, 1));
    }
}
