//! Reads rule files.

use std::fmt;
use std::ops::Range;
use std::path::{Path, PathBuf};

use toml_edit::{Document, Item, Value};

use crate::*;

/// Why rules cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleError {
    /// The name of built-in rules, or the path of a file. Empty if it is about
    /// the names which were asked for.
    pub file: String,
    pub line: Option<u32>,
    pub message: String,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            _ if self.file.is_empty() => f.write_str(&self.message),
            Some(line) => write!(f, "{}, line {line}: {}", self.file, self.message),
            None => write!(f, "{}: {}", self.file, self.message),
        }
    }
}

impl std::error::Error for RuleError {}

/// A message, and where in the text it is about.
type Problem = (String, Option<Range<usize>>);

pub(crate) fn load(names: &[String], folder: &Path) -> Result<Rules, RuleError> {
    let mut rules = Rules::default();
    for name in names {
        let whole = |message| RuleError { file: String::new(), line: None, message };
        add(&mut rules, name, folder, &mut Vec::new()).map_err(|e| e.unwrap_or_else(whole))?;
    }
    Ok(rules)
}

/// Why rules could not be added: something in a file, or, for whoever named
/// the file, that there is none.
enum Failure {
    In(RuleError),
    NotThere(String),
}

impl Failure {
    fn unwrap_or_else(self, whole: impl FnOnce(String) -> RuleError) -> RuleError {
        match self {
            Failure::In(e) => e,
            Failure::NotThere(message) => whole(message),
        }
    }
}

/// `within`: the files which extend this one, to find circles.
fn add(rules: &mut Rules, name: &str, folder: &Path, within: &mut Vec<String>) -> Result<(), Failure> {
    let (id, text, folder) = if name.to_lowercase().ends_with(".toml") {
        let path = folder.join(name);
        let path = std::fs::canonicalize(&path).map_err(|e| Failure::NotThere(format!("{}: {e}", path.display())))?;
        let id = plain(&path);
        let text = std::fs::read_to_string(&path).map_err(|e| Failure::NotThere(format!("{id}: {e}")))?;
        (id, text, path.parent().map(PathBuf::from).unwrap_or_default())
    } else {
        let Some((id, text)) = built_in().find(|(n, _)| n.eq_ignore_ascii_case(name)) else {
            let known: Vec<&str> = built_in().map(|(n, _)| n).collect();
            let known = known.join(", ");
            return Err(Failure::NotThere(format!("there are no rules {name}; use the path of a .toml file, or one of {known}")));
        };
        (id.to_string(), text.to_string(), PathBuf::new())
    };
    if within.contains(&id) {
        return Err(Failure::NotThere(format!("{id} extends itself")));
    }
    let failed = |(message, span): Problem| {
        let line = span.map(|s: Range<usize>| 1 + text.as_bytes()[..s.start.min(text.len())].iter().filter(|b| **b == b'\n').count() as u32);
        RuleError { file: id.clone(), line, message }
    };
    let in_file = |p: Problem| Failure::In(failed(p));
    let document = Document::parse(text.as_str()).map_err(|e| in_file((e.message().trim().to_string(), e.span())))?;

    within.push(id.clone());
    if let Some(extends) = document.get("extends") {
        let wanted = || in_file(("extends must be a list of names".into(), extends.span()));
        for e in extends.as_array().ok_or_else(wanted)? {
            let name = e.as_str().ok_or_else(wanted)?;
            add(rules, name, &folder, within).map_err(|f| Failure::In(f.unwrap_or_else(|m| failed((m, e.span())))))?;
        }
    }
    within.pop();

    if !document.contains_key("name") {
        return Err(in_file(("a rule file must have a name".into(), None)));
    }
    for (key, item) in document.iter().filter(|(k, _)| *k != "extends") {
        entry(rules, key, item).map_err(in_file)?;
    }
    Ok(())
}

/// Without the prefix which Windows has for long paths.
fn plain(path: &Path) -> String {
    let path = path.to_string_lossy();
    path.strip_prefix(r"\\?\").unwrap_or(&path).to_string()
}

/// The keys under which there are others. What is below any other is a value,
/// which replaces an inherited one as a whole.
const SECTIONS: [&str; 13] = [
    "storage", "storage.binary", "storage.comp-5", "storage.comp-x", "storage.usage", "storage.sync", "storage.sync.usage", "names", "types", "calls", "run",
    "run.files", "run.sort",
];

fn entry(rules: &mut Rules, key: &str, item: &Item) -> Result<(), Problem> {
    if SECTIONS.contains(&key) {
        let Some(table) = item.as_table_like() else {
            return Err((format!("{key} must be a table"), item.span()));
        };
        return table.iter().try_for_each(|(k, v)| entry(rules, &format!("{key}.{k}"), v));
    }
    let Some(value) = item.as_value() else {
        return Err((format!("there is no section {key}"), item.span()));
    };
    let problem = |message: String| (format!("{key} {message}"), value.span());
    set(rules, key, value).map_err(problem)
}

fn set(rules: &mut Rules, key: &str, v: &Value) -> Result<(), String> {
    let s = &mut rules.storage;
    let is_unknown = v.as_str() == Some("unknown");
    // `None` takes back what was inherited.
    macro_rules! put {
        ($to:expr, $read:expr) => {
            $to = if is_unknown { None } else { Some($read(v)?) }
        };
    }
    match key {
        "name" => rules.name = text(v)?,
        "syntax" => put!(rules.syntax, text),
        "storage.placing" => put!(s.placing, |v| choice(v, &[("slack-before-group", Placing::SlackBeforeGroup), ("slack-in-group", Placing::SlackInGroup)])),
        "storage.address" => put!(s.address, bytes),
        "storage.index" => put!(s.index, bytes),
        "storage.procedure-pointer" => put!(s.procedure_pointer, bytes),
        "storage.bit" => put!(s.bit, |v| choice(
            v,
            &[("packed", Bits::Packed), ("packed-except-tables", Bits::PackedExceptTables), ("own-bytes", Bits::OwnBytes)]
        )),
        "storage.binary.signed" => put!(s.signed_binary, sizes),
        "storage.binary.unsigned" => put!(s.unsigned_binary, sizes),
        "storage.comp-5.signed" => put!(s.signed_native, sizes),
        "storage.comp-5.unsigned" => put!(s.unsigned_native, sizes),
        "storage.comp-5.characters" => put!(s.native_characters, sizes),
        "storage.comp-x.digits" => put!(s.comp_x_digits, sizes),
        "storage.comp-x.characters" => put!(s.comp_x_characters, sizes),
        "storage.sync.on-group" => put!(s.sync.inherited, |v| choice(v, &[("inherited", true), ("ignored", false)])),
        "storage.sync.binary" => put!(s.sync.binary, alignment),
        "storage.sync.comp-x" => put!(s.sync.comp_x, alignment),
        "storage.sync.address" => put!(s.sync.address, alignment),
        "storage.sync.index" => put!(s.sync.index, alignment),
        "storage.sync.procedure-pointer" => put!(s.sync.procedure_pointer, alignment),
        "storage.sync.float" => put!(s.sync.float, alignment),
        "storage.sync.double" => put!(s.sync.double, alignment),
        "storage.sync.other" => put!(s.sync.other, alignment),
        "names.assign-to-items" => put!(rules.assign_to_items, yes_or_no),
        "names.assign-defines-items" => put!(rules.assign_defines_items, yes_or_no),
        "names.rename-records" => put!(rules.rename_records, yes_or_no),
        "names.registers" => rules.provided.registers = words(v)?,
        "names.file-registers" => rules.provided.file_registers = words(v)?,
        "names.devices" => rules.provided.devices = words(v)?,
        "names.call-conventions" => rules.provided.call_conventions = words(v)?,
        "names.alphabets" => rules.provided.alphabets = words(v)?,
        "types.add-to-types" => put!(rules.add_to_types, yes_or_no),
        "types.compute-addresses" => put!(rules.compute_addresses, yes_or_no),
        "calls.numeric-literals" => put!(rules.numeric_arguments, |v| choice(
            v,
            &[("only-by-value", NumericArguments::OnlyByValue), ("gnucobol", NumericArguments::GnuCobol)]
        )),
        _ => {
            if let Some(key) = key.strip_prefix("run.") {
                rules.run.set(key, (!is_unknown).then_some(v))?;
            } else if let Some(usage) = key.strip_prefix("storage.sync.usage.") {
                let a = if is_unknown { None } else { Some(alignment(v)?) };
                s.sync.usages.insert(usage_name(usage)?, a);
            } else if let Some(usage) = key.strip_prefix("storage.usage.") {
                let size = if is_unknown { None } else { Some(usage_size(v)?) };
                s.usages.insert(usage_name(usage)?, size);
            } else {
                return Err("is not a rule".into());
            }
        }
    }
    Ok(())
}

/// Those with rules of their own must not be given here, where they would have
/// no effect.
fn usage_name(name: &str) -> Result<String, String> {
    let name = short(name);
    let elsewhere = [
        "DISPLAY", "DISPLAY-1", "NATIONAL", "BINARY", "COMP", "COMP-1", "COMP-2", "COMP-3", "COMP-4", "COMP-5", "COMP-X",
        "PACKED-DECIMAL", "INDEX", "POINTER", "ADDRESS", "PROCEDURE-POINTER", "OBJECT", "BIT",
    ];
    if elsewhere.contains(&name.as_str()) { Err("cannot be set here: its rules are not among the usages".into()) } else { Ok(name) }
}

fn text(v: &Value) -> Result<String, String> {
    v.as_str().map(String::from).ok_or_else(|| "must be a text".into())
}

/// None if they are unknown.
fn words(v: &Value) -> Result<Vec<String>, String> {
    if v.as_str() == Some("unknown") {
        return Ok(Vec::new());
    }
    let words = v.as_array().and_then(|a| a.iter().map(|w| Some(w.as_str()?.to_uppercase())).collect());
    words.ok_or_else(|| "must be a list of words".into())
}

fn yes_or_no(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "must be true or false".into())
}

fn bytes(v: &Value) -> Result<u64, String> {
    v.as_integer().and_then(|n| u64::try_from(n).ok()).filter(|n| (1..=1024).contains(n)).ok_or_else(|| "must be a number of bytes".into())
}

pub(crate) fn choice<T: Copy>(v: &Value, all: &[(&str, T)]) -> Result<T, String> {
    let found = v.as_str().and_then(|t| all.iter().find(|(n, _)| *n == t));
    found.map(|(_, x)| *x).ok_or_else(|| {
        let names: Vec<String> = all.iter().map(|(n, _)| format!("\"{n}\"")).collect();
        format!("must be one of {}", names.join(", "))
    })
}

fn sizes(v: &Value) -> Result<Sizes, String> {
    const WANTED: &str = "must be a table such as { 4 = 2, 9 = 4 }, \"one-byte-each\" or \"none\"";
    match v.as_str() {
        Some("none") => return Ok(Sizes::None),
        Some("one-byte-each") => return Ok(Sizes::OneByteEach),
        _ => {}
    }
    let (mut steps, mut more) = (Vec::new(), None);
    for (key, size) in v.as_inline_table().ok_or(WANTED)?.iter() {
        let size = bytes(size).map_err(|_| WANTED)?;
        match key.parse::<u64>() {
            _ if key == "more" => more = Some(size),
            Ok(n) if n > 0 => steps.push((n, size)),
            _ => return Err(format!("has the key {key}, which is neither a number nor \"more\"")),
        }
    }
    steps.sort();
    if steps.is_empty() || steps.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(WANTED.into());
    }
    Ok(Sizes::Table(steps, more))
}

fn alignment(v: &Value) -> Result<Alignment, String> {
    match v {
        Value::Integer(_) => bytes(v).map(Alignment::Bytes),
        Value::InlineTable(_) => sizes(v).map(Alignment::BySize),
        _ if v.as_str() == Some("size") => Ok(Alignment::Size),
        _ => Err("must be a number of bytes, a table of them by size, or \"size\"".into()),
    }
    .and_then(|a| match &a {
        Alignment::Bytes(n) if !n.is_power_of_two() => Err("must be a power of two".into()),
        Alignment::BySize(Sizes::Table(steps, more)) if steps.iter().map(|s| s.1).chain(*more).any(|n| !n.is_power_of_two()) => {
            Err("must only have powers of two".into())
        }
        _ => Ok(a),
    })
}

fn usage_size(v: &Value) -> Result<UsageSize, String> {
    match v.as_str() {
        Some("comp-x") => Ok(UsageSize::CompX),
        Some("two-digits-per-byte") => Ok(UsageSize::TwoDigitsPerByte),
        _ => bytes(v).map(UsageSize::Bytes).map_err(|e| format!("{e}, \"comp-x\" or \"two-digits-per-byte\"")),
    }
}
