//! Reads rule files.

use std::cell::Cell;
use std::fmt;
use std::ops::Range;
use std::path::{Path, PathBuf};

use toml_edit::{Document, Item, Value};

use crate::layers::{self, Said, Step};
use crate::releases::{later, Since, Vendor};
use crate::*;

/// The version of the format of rule files. It goes up when files would mean
/// something else than before.
pub const FORMAT: i64 = 1;

/// How a rule is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// With the compiler.
    Measured,
    /// From the manual of the compiler.
    Manual,
    /// From the standard which the manual of the compiler says that it has, where the manual itself is silent.
    Standard,
    /// What follows from it is not certain.
    Assumed,
    /// What the rules are for leaves it open, as the COBOL standard does with much. The
    /// value is one which is possible. What follows from it can be different elsewhere.
    Open,
}

impl Evidence {
    const ALL: [(&str, Evidence); 5] = [
        ("measured", Evidence::Measured),
        ("manual", Evidence::Manual),
        ("standard", Evidence::Standard),
        ("assumed", Evidence::Assumed),
        ("open", Evidence::Open),
    ];

    pub fn name(self) -> &'static str {
        Evidence::ALL[self as usize].0
    }
}

/// A rule as it is in a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Known {
    /// In TOML.
    pub value: String,
    /// The name of the built-in rules, or the path of the file.
    pub file: String,
    /// `None` if no file tells.
    pub evidence: Option<Evidence>,
}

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
pub type Problem = (String, Option<Range<usize>>);

/// The line of a place in a text, from 1.
pub fn line_at(text: &str, place: &Range<usize>) -> u32 {
    1 + text.as_bytes()[..place.start.min(text.len())].iter().filter(|b| **b == b'\n').count() as u32
}

/// The lines of a text, found once: for whoever asks for the lines of many places.
pub(crate) struct Lines<'a> {
    text: &'a str,
    /// Where each line starts.
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    pub(crate) fn new(text: &'a str) -> Lines<'a> {
        #[cfg(test)]
        tests::LINES_FOUND.set(tests::LINES_FOUND.get() + 1);
        let starts = std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect();
        Lines { text, starts }
    }

    /// As [`line_at`].
    pub(crate) fn at(&self, place: &Range<usize>) -> u32 {
        self.starts.partition_point(|start| *start <= place.start) as u32
    }

    /// The lines above line `line`, the nearest first.
    pub(crate) fn above(&self, line: u32) -> impl Iterator<Item = &'a str> + '_ {
        (1..line as usize).rev().map(|n| self.text[self.starts[n - 1]..self.starts[n]].trim_end_matches(['\r', '\n']))
    }

    /// The text from `at` to the end of its line.
    pub(crate) fn rest(&self, at: usize) -> Option<&'a str> {
        self.text.get(at..)?.lines().next()
    }
}

thread_local! {
    static READ: Cell<usize> = const { Cell::new(0) };
}

/// How many rule files this thread has read, each one again for each file which extends it. Reading them is a large part of
/// a start, so tests hold it down by this, and not by time.
pub fn files_read() -> usize {
    READ.get()
}

/// Looks at the `format` of a file, which is `what`. This comes before all else,
/// as nothing else may mean the same in another version.
pub fn check_format(format: Option<&Item>, what: &str, known: i64) -> Result<(), Problem> {
    let Some(f) = format else {
        return Err((format!("{what} must say which format it has: format = {known}"), None));
    };
    match f.as_integer() {
        Some(n) if n == known => Ok(()),
        Some(n) if n > known => Err((format!("this file has format {n}, for which a newer version of Cobaltite is needed"), f.span())),
        _ => Err((format!("format must be {known}"), f.span())),
    }
}

pub(crate) fn load(names: &[String], folder: &Path) -> Result<Rules, RuleError> {
    let mut rules = Rules::default();
    let whole = |message| RuleError { file: String::new(), line: None, message };
    for name in names {
        add(&mut rules, name, folder, &mut Vec::new()).map_err(|e| e.unwrap_or_else(whole))?;
    }
    layers::finish(&mut rules).map_err(whole)?;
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
    let is_built_in = !name.to_lowercase().ends_with(".toml");
    let (id, text, folder) = if !is_built_in {
        let path = folder.join(name);
        let bytes = cobaltite_core::inputs::read(&path);
        let path = std::fs::canonicalize(&path).map_err(|e| Failure::NotThere(format!("{}: {e}", path.display())))?;
        let id = plain(&path);
        let bytes = bytes.map_err(|e| Failure::NotThere(format!("{id}: {e}")))?;
        let text = String::from_utf8(bytes).map_err(|_| Failure::NotThere(format!("{id}: stream did not contain valid UTF-8")))?;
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
        let line = span.map(|s: Range<usize>| line_at(&text, &s));
        RuleError { file: id.clone(), line, message }
    };
    let in_file = |p: Problem| Failure::In(failed(p));
    READ.set(READ.get() + 1);
    let document = Document::parse(text.as_str()).map_err(|e| in_file((e.message().trim().to_string(), e.span())))?;
    check_format(document.get("format"), "a rule file", FORMAT).map_err(in_file)?;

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
    if !is_built_in {
        layers::of_user(rules, &id, &text, &document).map_err(in_file)?;
    }
    let lines = Lines::new(&text);
    let by_release = by_release(&document, (!is_built_in).then_some(rules.layers.vendor()).flatten(), is_built_in).map_err(in_file)?;
    let mut steps: Vec<Step> = Vec::new();
    // The rules as the file spells them, by their keys: one rule can be spelled in two ways, see `by_release`.
    let mut spelled: Vec<(String, String)> = Vec::new();
    let of_layers = |key: &str| ["vendor", "since"].contains(&key) || !is_built_in && ["release", "directive", "why"].contains(&key);
    for (key, item) in document.iter().filter(|(k, _)| !["format", "extends", "evidence"].contains(k) && !of_layers(k)) {
        values(key, item, &mut |key, value| {
            if key == "syntax" {
                return layers::set_syntax(rules, value);
            }
            let known = known_key(key);
            if let Some((_, other)) = spelled.iter().find(|(k, _)| *k == known) {
                return Err(twice(key, other, value));
            }
            put(rules, &id, key, value)?;
            if !["name", "syntax", "platform"].contains(&key) {
                steps.push(Step::new(known.clone(), &id, Some(Said::new(&lines, value))));
            }
            spelled.push((known, key.to_string()));
            Ok(())
        })
        .map_err(in_file)?;
    }
    for rule in by_release {
        if let Some(value) = rule.value.at(rule.vendor, rule.vendor.latest) {
            put(rules, &id, &rule.key, value).map_err(in_file)?;
        }
        let key = known_key(&rule.key);
        let at = steps.iter().position(|s| s.key == key).unwrap_or_else(|| {
            steps.push(Step::new(key, &id, None));
            steps.len() - 1
        });
        steps[at].vendor = Some(rule.vendor.name);
        steps[at].value.later = rule.value.later.iter().map(|(start, value)| (*start, value.as_ref().map(|v| Said::new(&lines, v)))).collect();
    }
    std::sync::Arc::make_mut(&mut rules.layers).add(steps);
    // This is also for what this file has inherited and does not say itself.
    if let Some(item) = document.get("evidence") {
        evidence(rules, &id, item).map_err(in_file)?;
    }
    Ok(())
}

/// For single rules, or all in a section: `"storage.binary" = "measured"`. The
/// one for the smaller part counts.
fn evidence(rules: &mut Rules, file: &str, item: &Item) -> Result<(), Problem> {
    let (known, layers) = (&rules.known, std::sync::Arc::make_mut(&mut rules.layers));
    let table = item.as_table_like().ok_or_else(|| ("evidence must be a table".into(), item.span()))?;
    let mut all: Vec<(&str, &Item)> = table.iter().collect();
    all.sort_by_key(|(key, _)| key.len());
    for (key, item) in all {
        let problem = |message: String| (format!("evidence for {key} {message}"), item.span());
        let how = item.as_value().ok_or_else(|| problem("must be one value, and the key in quotes".into()))?;
        let how = choice(how, &Evidence::ALL).map_err(problem)?;
        let key = known_key(key);
        let section = format!("{key}.");
        // A rule which only an earlier release has is no more known here, but there it is.
        // `finish` gives it to the values which count.
        let is_there = layers.tell(how, file, |k| k == key || k.starts_with(&section));
        if !is_there && !known.keys().any(|k| *k == key || k.starts_with(&section)) {
            return Err(problem("is of no use: there is no such rule with a value".into()));
        }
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
const SECTIONS: [&str; 16] = [
    "storage", "storage.binary", "storage.comp-5", "storage.comp-x", "storage.usage", "storage.sync", "storage.sync.usage", "names", "names.words", "types", "calls", "run",
    "run.files", "run.sort", "move", "compare",
];

/// Those which have one key, without the ones in `run`.
const KEYS: [&str; 87] = [
    "storage.placing", "storage.after-variable-table", "storage.picture-from-value", "storage.address", "storage.index", "storage.procedure-pointer", "storage.bit", "storage.comp-1", "storage.comp-2", "storage.comp", "storage.binary.signed",
    "storage.binary.unsigned", "storage.binary.given-bytes", "storage.binary.group-bytes", "storage.embedded-sign", "storage.default-sign", "storage.charset", "storage.comp-5.signed", "storage.comp-5.unsigned", "storage.comp-5.characters", "storage.comp-x.digits",
    "storage.comp-x.characters", "storage.sync.boundaries", "storage.sync.on-group", "storage.sync.groups", "storage.sync.binary", "storage.sync.comp-x", "storage.sync.address",
    "storage.sync.index", "storage.sync.procedure-pointer", "storage.sync.float", "storage.sync.double", "storage.sync.other", "storage.sync.characters", "storage.empty-groups",
    "names.length", "names.assign-to-items", "names.assign-defines-items", "names.assign-devices", "names.implicit-items", "names.keys-qualified-by-file", "names.rename-records", "names.registers", "names.file-registers",
    "names.devices", "names.call-conventions", "names.alphabets", "names.intrinsics", "names.reserved-words", "names.warn-after-constant-conditions", "types.add-to-types", "types.micro-focus", "types.compute-addresses",
    "types.move-decimal-literals", "types.move-spaces-to-edited", "types.comp-5-characters", "types.numbers-for-edited", "types.moved-edited-values", "types.texts-as-integers", "types.string-computational",
    "types.constant-logic", "types.constant-powers-and-bits", "types.hp-octal-literals", "types.odd-hexadecimal-digits", "types.empty-literal-is-space", "types.stop-run-number", "types.computed-subscripts", "types.sort-table-by-indexes", "types.sort-places", "types.sort-registers", "types.composite-subscripts", "types.initialize-phrases", "types.inspect-trailing", "types.constant-signs",
    "types.unbounded-receiver", "types.occurs-unbounded", "types.unbounded-byte-length", "types.length-of-element-alone",
    "types.sort-by-ebcdic-alphabet", "types.functions-by-repository", "types.optional-procedure-division", "types.programs-named-by-file", "types.table-values", "types.texts-in-binary-groups", "types.renames-of-renames",
    "calls.numeric-literals", "calls.null-arguments",
];

/// All keys which are the same in all files: those of usages are not here.
pub(crate) fn keys() -> impl Iterator<Item = &'static str> {
    static PAIRS: OnceLock<Vec<String>> = OnceLock::new();
    let pairs = PAIRS.get_or_init(|| {
        let all = || ItemKind::ALL.into_iter().flat_map(|a| ItemKind::ALL.into_iter().map(move |b| (a, b)));
        let moves = all().map(|(a, b)| format!("move.{}.{}", a.name(), b.name()));
        let comparisons = all().filter(|(a, b)| *a as usize <= *b as usize).map(|(a, b)| format!("compare.{}.{}", a.name(), b.name()));
        moves.chain(comparisons).collect()
    });
    let run = Run::KEYS.iter().copied();
    KEYS.into_iter().chain(run).chain(pairs.iter().map(String::as_str))
}

/// The two kinds in what is after `move.` or `compare.`.
fn pair(key: &str) -> Option<(ItemKind, ItemKind)> {
    let (a, b) = key.split_once('.')?;
    Some((ItemKind::named(a)?, ItemKind::named(b)?))
}

/// The same rule has only one key in [`Rules::known`].
pub(crate) fn known_key(key: &str) -> String {
    for section in ["storage.usage.", "storage.sync.usage."] {
        if let Some(usage) = key.strip_prefix(section) {
            return format!("{section}{}", short(usage));
        }
    }
    match key.strip_prefix("compare.").and_then(pair) {
        Some((a, b)) if a as usize > b as usize => format!("compare.{}.{}", b.name(), a.name()),
        _ => key.to_string(),
    }
}

/// Makes a rule unknown.
pub(crate) fn forget(rules: &mut Rules, key: &str) {
    set(rules, key, &Value::from("unknown")).expect("it has been set before");
    rules.known.remove(key);
}

/// Gives each value below `key` to `to`, with its whole key.
fn values(key: &str, item: &Item, to: &mut dyn FnMut(&str, &Value) -> Result<(), Problem>) -> Result<(), Problem> {
    let is_kind = |name: &str| ItemKind::named(name).is_some();
    if SECTIONS.contains(&key) || ["move.", "compare."].iter().any(|s| key.strip_prefix(s).is_some_and(is_kind)) {
        let Some(table) = item.as_table_like() else {
            return Err((format!("{key} must be a table"), item.span()));
        };
        return table.iter().try_for_each(|(k, v)| values(&format!("{key}.{k}"), v, to));
    }
    match item.as_value() {
        Some(value) => to(key, value),
        None => Err((format!("there is no section {key}"), item.span())),
    }
}

/// `file`: the one it is in.
fn put(rules: &mut Rules, file: &str, key: &str, value: &Value) -> Result<(), Problem> {
    set(rules, key, value).map_err(|message| (format!("{key} {message}"), value.span()))?;
    if !["name", "syntax", "platform"].contains(&key) {
        if value.as_str() == Some("unknown") {
            rules.known.remove(&known_key(key));
        } else {
            let text = value.to_string().trim().to_string();
            rules.known.insert(known_key(key), Known { value: text, file: file.to_string(), evidence: None });
        }
    }
    Ok(())
}

/// Why one rule cannot be there in two spellings.
fn twice(key: &str, other: &str, value: &Value) -> Problem {
    (format!("{key} is there twice, also as {other}"), value.span())
}

/// A rule of a file which is not the same at all releases of its vendor.
struct ByRelease {
    vendor: &'static Vendor,
    key: String,
    value: Since<Option<Value>>,
}

/// What `since` of a file says, by rule. `vendor` of the file is the one whose releases it names, or `own`, with those which
/// users add. The value of the first release is the one outside `since`, which a built-in file must have; without one in a
/// file of a user, what was there before holds.
fn by_release(document: &Document<&str>, own: Option<&'static Vendor>, is_built_in: bool) -> Result<Vec<ByRelease>, Problem> {
    let name = match document.get("vendor") {
        None => None,
        Some(item) => Some(item.as_str().and_then(releases::vendor).ok_or_else(|| ("vendor must be the name of a file of releases".to_string(), item.span()))?),
    };
    let vendor = match (name, document.get("since")) {
        (Some(vendor), Some(_)) => own.unwrap_or(vendor),
        (None, None) => return Ok(Vec::new()),
        (Some(_), None) if !is_built_in => return Ok(Vec::new()),
        (None, Some(since)) => return Err(("a file with since must have vendor, whose releases it names".into(), since.span())),
        (Some(_), None) => return Err(("a file has vendor only for since".into(), document.get("vendor").and_then(Item::span))),
    };
    let entries = later(vendor, document.as_table(), "the file", |item, of| {
        let mut all = Vec::new();
        for (key, item) in releases::table(item, &format!("since of {of}"))?.iter() {
            values(key, item, &mut |key, value| {
                if ["name", "syntax", "platform"].contains(&key) {
                    return Err((format!("{key} cannot differ by release"), value.span()));
                }
                // That it is a rule, and this a value of it.
                put(&mut Rules::default(), "", key, value)?;
                all.push((key.to_string(), value.clone()));
                Ok(())
            })?;
        }
        Ok(all)
    })?;
    let mut rules: Vec<ByRelease> = Vec::new();
    for (start, (key, value)) in entries.into_iter().flat_map(|(start, all)| all.into_iter().map(move |one| (start, one))) {
        // One rule can be spelled in two ways, as COMP-6 and COMPUTATIONAL-6, or the two kinds of `compare` in either order.
        if let Some(rule) = rules.iter_mut().find(|r| known_key(&r.key) == known_key(&key)) {
            if rule.value.later.last().is_some_and(|(at, _)| *at == start) {
                return Err(twice(&key, &rule.key, &value));
            }
            rule.value.later.push((start, Some(value)));
            continue;
        }
        let mut first = None;
        for (top, item) in document.iter().filter(|(top, _)| key == *top || key.strip_prefix(top).is_some_and(|rest| rest.starts_with('.'))) {
            values(top, item, &mut |k, value| {
                if known_key(k) == known_key(&key) {
                    first = Some(value.clone());
                }
                Ok(())
            })?;
        }
        if first.is_none() && is_built_in {
            return Err((format!("{key} is in since, but has no value for the first release"), value.span()));
        }
        rules.push(ByRelease { vendor, key, value: Since { first, later: vec![(start, Some(value))] } });
    }
    Ok(rules)
}

pub(crate) fn set(rules: &mut Rules, key: &str, v: &Value) -> Result<(), String> {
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
        "syntax" => put!(rules.syntax, |v| text(v).and_then(|name| crate::releases::syntax(&name))),
        "platform" => put!(rules.platform, |v| choice(v, &[("windows", Platform::Windows), ("unix", Platform::Unix)])),
        "storage.placing" => put!(s.placing, |v| choice(v, &[("slack-before-group", Placing::SlackBeforeGroup), ("slack-in-group", Placing::SlackInGroup)])),
        "storage.after-variable-table" => put!(s.after_variable_table, |v| choice(v, &AFTER_TABLE)),
        "storage.picture-from-value" => put!(s.picture_from_value, yes_or_no),
        "storage.address" => put!(s.address, bytes),
        "storage.index" => put!(s.index, bytes),
        "storage.procedure-pointer" => put!(s.procedure_pointer, bytes),
        "storage.bit" => put!(s.bit, |v| choice(
            v,
            &[("packed", Bits::Packed), ("packed-except-tables", Bits::PackedExceptTables), ("own-bytes", Bits::OwnBytes)]
        )),
        "storage.comp-1" => put!(s.comp_1, |v| choice(
            v,
            &[("float", Comp1::Float), ("binary-short", Comp1::BinaryShort), ("s9(4)-comp", Comp1::Comp4Digits), ("two-byte-binary", Comp1::TwoByteBinary)]
        )),
        "storage.comp-2" => put!(s.comp_2, |v| choice(v, &[("float", Comp2::Float), ("decimal", Comp2::Decimal)])),
        "storage.comp" => put!(s.comp, |v| choice(v, &[("binary", Comp::Binary), ("decimal", Comp::Decimal), ("display", Comp::Display), ("packed", Comp::Packed), ("unpacked", Comp::Unpacked)])),
        "storage.binary.signed" => put!(s.signed_binary, sizes),
        "storage.binary.unsigned" => put!(s.unsigned_binary, sizes),
        "storage.binary.given-bytes" => put!(s.given_binary_bytes, given_bytes),
        "storage.binary.group-bytes" => {
            put!(s.group_binary_bytes, |v| choice(v, &[("binary-items", GroupBytes::BinaryItems), ("items-without-usage", GroupBytes::ItemsWithoutUsage)]))
        }
        "storage.embedded-sign" => put!(
            s.embedded_sign,
            |v| choice(
                v,
                &[
                    ("ascii", EmbeddedSign::Ascii),
                    ("ebcdic", EmbeddedSign::Ebcdic),
                    ("acu", EmbeddedSign::Acu),
                    ("mbp", EmbeddedSign::Mbp),
                    ("realia", EmbeddedSign::Realia),
                    ("ncr", EmbeddedSign::Ncr),
                    ("vax", EmbeddedSign::Vax),
                ]
            )
        ),
        "storage.default-sign" => put!(s.default_sign, |v| choice(v, &DEFAULT_SIGN)),
        "storage.charset" => put!(s.ebcdic, |v| choice(v, &[("ascii", false), ("ebcdic", true)])),
        "storage.comp-5.signed" => put!(s.signed_native, sizes),
        "storage.comp-5.unsigned" => put!(s.unsigned_native, sizes),
        "storage.comp-5.characters" => put!(s.native_characters, sizes),
        "storage.comp-x.digits" => put!(s.comp_x_digits, sizes),
        "storage.comp-x.characters" => put!(s.comp_x_characters, sizes),
        "storage.sync.boundaries" => put!(s.sync.boundaries, |v| choice(v, &[("by-usage", Boundaries::ByUsage), ("even", Boundaries::Even)])),
        "storage.sync.on-group" => put!(s.sync.inherited, |v| choice(v, &[("inherited", true), ("ignored", false)])),
        "storage.sync.groups" => put!(s.sync.groups_unchanged, |v| choice(v, &[("unchanged", true)])),
        "storage.sync.binary" => put!(s.sync.binary, alignment),
        "storage.sync.comp-x" => put!(s.sync.comp_x, alignment),
        "storage.sync.address" => put!(s.sync.address, alignment),
        "storage.sync.index" => put!(s.sync.index, alignment),
        "storage.sync.procedure-pointer" => put!(s.sync.procedure_pointer, alignment),
        "storage.sync.float" => put!(s.sync.float, alignment),
        "storage.sync.double" => put!(s.sync.double, alignment),
        "storage.sync.other" => put!(s.sync.other, alignment),
        "storage.sync.characters" => put!(s.sync.characters, alignment),
        "storage.empty-groups" => put!(s.empty_groups, |v| choice(v, &[("error", false), ("zero-length", true)])),
        "names.length" => put!(rules.name_length, characters),
        "names.assign-to-items" => put!(rules.assign_to_items, yes_or_no),
        "names.assign-defines-items" => put!(rules.assign_defines_items, yes_or_no),
        "names.assign-devices" => put!(rules.assign_devices, |v| choice(
            v,
            &[("none", AssignDevices::None), ("rm", AssignDevices::Rm), ("rm-and-printers", AssignDevices::RmAndPrinters)]
        )),
        "names.implicit-items" => put!(rules.implicit_items, |v| choice(
            v,
            &[("none", ImplicitItems::None), ("assumed", ImplicitItems::Assumed), ("assumed-with-message", ImplicitItems::AssumedWithMessage)]
        )),
        "names.keys-qualified-by-file" => put!(rules.keys_qualified_by_file, yes_or_no),
        "names.rename-records" => put!(rules.rename_records, yes_or_no),
        "names.registers" => rules.provided.registers = words(v)?,
        "names.file-registers" => rules.provided.file_registers = words(v)?,
        "names.devices" => rules.provided.devices = words(v)?,
        "names.call-conventions" => rules.provided.call_conventions = words(v)?,
        "names.alphabets" => rules.provided.alphabets = words(v)?,
        "names.intrinsics" => rules.provided.intrinsics = intrinsics(v)?,
        "names.reserved-words" => put!(rules.reserved_words, |v| choice(v, &crate::RESERVED_WORD_LISTS.map(|l| (l, l)))),
        "names.warn-after-constant-conditions" => put!(rules.warns_after_constant_conditions, yes_or_no),
        "types.add-to-types" => put!(rules.add_to_types, yes_or_no),
        "types.micro-focus" => put!(rules.micro_focus_types, yes_or_no),
        "types.compute-addresses" => put!(rules.compute_addresses, yes_or_no),
        "types.move-decimal-literals" => put!(rules.move_decimal_literals, yes_or_no),
        "types.move-spaces-to-edited" => put!(rules.move_spaces_to_edited, yes_or_no),
        "types.comp-5-characters" => put!(rules.comp_5_characters, |v| choice(v, &[("text", Comp5Characters::Text), ("number", Comp5Characters::Number), ("number-without-level-88", Comp5Characters::NumberWithoutLevel88)])),
        "types.numbers-for-edited" => put!(rules.numbers_for_edited, yes_or_no),
        "types.moved-edited-values" => put!(rules.moved_edited_values, yes_or_no),
        "types.texts-as-integers" => put!(rules.texts_as_integers, yes_or_no),
        "types.string-computational" => put!(rules.string_computational, yes_or_no),
        "types.constant-logic" => put!(rules.constant_logic, |v| choice(v, &[("bits", ConstantLogic::Bits), ("truth", ConstantLogic::Truth)])),
        "types.constant-powers-and-bits" => put!(rules.constant_powers_and_bits, yes_or_no),
        "types.hp-octal-literals" => put!(rules.hp_octal_literals, yes_or_no),
        "types.odd-hexadecimal-digits" => put!(rules.odd_hexadecimal_digits, yes_or_no),
        "types.empty-literal-is-space" => put!(rules.empty_literal_is_space, yes_or_no),
        "types.stop-run-number" => put!(rules.stop_run_number, yes_or_no),
        "types.computed-subscripts" => put!(rules.computed_subscripts, |v| choice(
            v,
            &[("none", ComputedSubscripts::None), ("truncated", ComputedSubscripts::Truncated), ("of-integers", ComputedSubscripts::OfIntegers)]
        )),
        "types.sort-table-by-indexes" => put!(rules.sort_table_by_indexes, yes_or_no),
        "types.sort-places" => put!(rules.restricts_sort_places, |v| choice(v, &[("any", false), ("restricted", true)])),
        "types.sort-registers" => {
            put!(rules.sort_registers, |v| choice(v, &[("read-by-sort", SortRegisters::ReadBySort), ("constant", SortRegisters::Constant)]))
        }
        "types.unbounded-receiver" => put!(rules.unbounded_receiver, |v| choice(
            v,
            &[
                ("not-told", UnboundedReceiver::NotTold),
                ("actual-length", UnboundedReceiver::ActualLength),
                ("beyond-storage", UnboundedReceiver::BeyondStorage)
            ]
        )),
        "types.occurs-unbounded" => put!(rules.has_occurs_unbounded, yes_or_no),
        "types.unbounded-byte-length" => put!(rules.byte_length_takes_unbounded, yes_or_no),
        "types.length-of-element-alone" => put!(rules.length_of_element_alone, yes_or_no),
        "types.composite-subscripts" => put!(rules.composite_subscripts, yes_or_no),
        "types.initialize-phrases" => put!(rules.initialize_phrases, yes_or_no),
        "types.inspect-trailing" => {
            put!(rules.inspect_trailing, |v| choice(v, &[("none", InspectTrailing::None), ("phrase", InspectTrailing::Phrase), ("format", InspectTrailing::Format)]))
        }
        "types.constant-signs" => put!(rules.constant_signs_are_numbers, |v| choice(v, &[("operators", false), ("numbers", true)])),
        "types.sort-by-ebcdic-alphabet" => put!(rules.sort_by_ebcdic_alphabet, yes_or_no),
        "types.functions-by-repository" => put!(rules.functions_by_repository, yes_or_no),
        "types.optional-procedure-division" => put!(rules.optional_procedure_division, yes_or_no),
        "types.programs-named-by-file" => put!(rules.programs_named_by_file, yes_or_no),
        "types.table-values" => put!(rules.table_values, yes_or_no),
        "types.texts-in-binary-groups" => put!(rules.texts_in_binary_groups, yes_or_no),
        "types.renames-of-renames" => put!(rules.renames_of_renames, yes_or_no),
        "calls.null-arguments" => {
            put!(rules.null_arguments, |v| choice(v, &[("null-address", NullArguments::NullAddress), ("refused", NullArguments::Refused), ("pointer-by-content", NullArguments::PointerByContent), ("pointer-by-value", NullArguments::PointerByValue)]))
        }
        "calls.numeric-literals" => put!(rules.numeric_arguments, |v| choice(
            v,
            &[
                ("only-by-value", NumericArguments::OnlyByValue),
                ("gnucobol", NumericArguments::GnuCobol),
                ("micro-focus", NumericArguments::MicroFocus),
                ("hitachi", NumericArguments::Hitachi),
                ("fujitsu", NumericArguments::Fujitsu),
            ]
        )),
        _ => {
            if let Some(key) = key.strip_prefix("run.") {
                rules.run.set(key, (!is_unknown).then_some(v))?;
            } else if let Some(name) = key.strip_prefix("names.words.") {
                let name = cobol_word(name).ok_or("is not a word of COBOL")?;
                match is_unknown {
                    true => rules.words.remove(&name),
                    false => rules.words.insert(name, word(v)?),
                };
            } else if let Some(usage) = key.strip_prefix("storage.sync.usage.") {
                let a = if is_unknown { None } else { Some(alignment(v)?) };
                s.sync.usages.insert(usage_name(usage)?, a);
            } else if let Some(usage) = key.strip_prefix("storage.usage.") {
                let size = if is_unknown { None } else { Some(usage_size(v)?) };
                s.usages.insert(usage_name(usage)?, size);
            } else if let Some((a, b)) = key.strip_prefix("move.").and_then(pair) {
                rules.moves.set(a, b, if is_unknown { None } else { Some(yes_or_no(v)?) });
            } else if let Some((a, b)) = key.strip_prefix("compare.").and_then(pair) {
                let is_possible = if is_unknown { None } else { Some(yes_or_no(v)?) };
                rules.comparisons.set(a, b, is_possible);
                rules.comparisons.set(b, a, is_possible);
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

/// Names of intrinsic functions, or ALL.
fn intrinsics(v: &Value) -> Result<Vec<String>, String> {
    let all = words(v)?;
    match all.iter().find(|n| *n != "ALL" && !crate::is_intrinsic(n)) {
        Some(n) => Err(format!("{n} is not an intrinsic function")),
        None => Ok(all),
    }
}

/// In upper case, if it can be a word of COBOL.
fn cobol_word(text: &str) -> Option<String> {
    let is_part = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
    let fits = !text.is_empty() && text.chars().all(is_part) && !text.starts_with('-') && !text.ends_with('-');
    fits.then(|| text.to_ascii_uppercase())
}

/// `"reserved"`, `"not-reserved"` or `{ alias = "DISPLAY" }`.
fn word(v: &Value) -> Result<Word, String> {
    const WANTED: &str = "must be \"reserved\", \"not-reserved\" or { alias = \"<reserved word>\" }";
    match v {
        Value::String(s) if s.value() == "reserved" => Ok(Word::Reserved),
        Value::String(s) if s.value() == "not-reserved" => Ok(Word::NotReserved),
        Value::InlineTable(t) if t.len() == 1 => {
            let target = t.get("alias").and_then(|a| a.as_str()).ok_or(WANTED)?;
            cobol_word(target).map(Word::Alias).ok_or_else(|| format!("{target} is not a word of COBOL"))
        }
        _ => Err(WANTED.into()),
    }
}

pub(crate) fn yes_or_no(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "must be true or false".into())
}

fn characters(v: &Value) -> Result<usize, String> {
    v.as_integer().and_then(|n| usize::try_from(n).ok()).filter(|n| (1..=1024).contains(n)).ok_or_else(|| "must be a number of characters".into())
}

fn bytes(v: &Value) -> Result<u64, String> {
    v.as_integer().and_then(|n| u64::try_from(n).ok()).filter(|n| (1..=1024).contains(n)).ok_or_else(|| "must be a number of bytes".into())
}

pub(crate) const DEFAULT_SIGN: [(&str, crate::DefaultSign); 4] = [
    ("trailing", crate::DefaultSign { leading: false, separate: false }),
    ("leading", crate::DefaultSign { leading: true, separate: false }),
    ("trailing-separate", crate::DefaultSign { leading: false, separate: true }),
    ("leading-separate", crate::DefaultSign { leading: true, separate: true }),
];

pub(crate) const AFTER_TABLE:[(&str, AfterTable); 3] =
    [("moves", AfterTable::Moves), ("moves-as-gnucobol", AfterTable::MovesAsGnuCobol), ("stays", AfterTable::Stays)];

pub(crate) fn choice<T: Copy>(v: &Value, all: &[(&str, T)]) -> Result<T, String> {
    let found = v.as_str().and_then(|t| all.iter().find(|(n, _)| *n == t));
    found.map(|(_, x)| *x).ok_or_else(|| {
        let names: Vec<String> = all.iter().map(|(n, _)| format!("\"{n}\"")).collect();
        format!("must be one of {}", names.join(", "))
    })
}

/// Whether the rule of `key`, one of the sizes of COMP, COMP-5 and COMP-X, has this value, which is in TOML.
pub(crate) fn has_sizes(rules: &Rules, key: &str, value: &str) -> bool {
    let s = &rules.storage;
    let own = match key {
        "storage.binary.signed" => &s.signed_binary,
        "storage.binary.unsigned" => &s.unsigned_binary,
        "storage.comp-5.signed" => &s.signed_native,
        "storage.comp-5.unsigned" => &s.unsigned_native,
        "storage.comp-5.characters" => &s.native_characters,
        "storage.comp-x.digits" => &s.comp_x_digits,
        "storage.comp-x.characters" => &s.comp_x_characters,
        _ => unreachable!("{key} is none of these sizes"),
    };
    let value = sizes(&value.parse().expect("it is TOML")).expect("these are sizes");
    own.as_ref() == Some(&value)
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

/// `true`: the bytes which are given; `false`: there is no such usage; `"next-word"`.
fn given_bytes(v: &Value) -> Result<GivenBytes, String> {
    if v.as_str() == Some("next-word") {
        return Ok(GivenBytes::NextWord);
    }
    yes_or_no(v).map(|exact| if exact { GivenBytes::Exact } else { GivenBytes::None }).map_err(|_| "must be true, false or \"next-word\"".into())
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
        Some("packed-by-sign") => Ok(UsageSize::PackedBySign),
        Some("as-comp") => Ok(UsageSize::AsComp),
        Some("two-bytes-each") => Ok(UsageSize::TwoBytesEach),
        _ => bytes(v)
            .map(UsageSize::Bytes)
            .map_err(|e| format!("{e}, \"comp-x\", \"two-digits-per-byte\", \"packed-by-sign\", \"as-comp\" or \"two-bytes-each\"")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        /// How many texts were divided into lines.
        pub(super) static LINES_FOUND: Cell<usize> = const { Cell::new(0) };
    }

    /// The line of a value and the comments at it, found in the simplest way: the whole text for each value.
    fn said_simply(source: &str, value: &Value) -> Said {
        let span = value.span().unwrap();
        let line = line_at(source, &span);
        let lines: Vec<&str> = source.lines().collect();
        let own = line as usize - 1;
        let first = lines[..own].iter().rposition(|l| !l.trim_start().starts_with('#')).map_or(0, |at| at + 1);
        let behind = source[span.end..].lines().next().and_then(|rest| rest.split_once('#')).map(|(_, comment)| comment);
        let comments = lines[first..own].iter().map(|l| l.trim_start().trim_start_matches('#').trim()).chain(behind.map(str::trim));
        let comment = comments.filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
        Said { value: value.to_string().trim().to_string(), line, comment }
    }

    fn values_in<'a>(item: &'a Item, all: &mut Vec<&'a Value>) {
        if let Some(value) = item.as_value() {
            all.push(value);
        }
        for (_, item) in item.as_table_like().iter().flat_map(|t| t.iter()) {
            values_in(item, all);
        }
    }

    /// Lines and comments, which `rules --why` tells, are the same as when each is looked for in the whole text: in all
    /// built-in files, and with the ends of lines of Windows.
    #[test]
    fn lines_found_once_are_the_same() {
        let mut compared = 0;
        for (name, text) in built_in() {
            for text in [text.replace("\r\n", "\n"), text.replace("\r\n", "\n").replace('\n', "\r\n")] {
                let document = Document::parse(text.as_str()).unwrap();
                let lines = Lines::new(&text);
                let mut all = Vec::new();
                values_in(document.as_item(), &mut all);
                for value in all.into_iter().filter(|v| v.span().is_some()) {
                    assert_eq!(Said::new(&lines, value), said_simply(&text, value), "{name}");
                    compared += 1;
                }
            }
        }
        assert!(compared > 500, "{compared}");
        let text = "\n# a\n  # b\n#\nx = 1 # c";
        let document = Document::parse(text).unwrap();
        let said = Said::new(&Lines::new(text), document.get("x").unwrap().as_value().unwrap());
        assert_eq!((said.value.as_str(), said.line, said.comment.as_str()), ("1", 5, "a b c"));
        for at in 0..text.len() + 2 {
            assert_eq!(Lines::new(text).at(&(at..at)), line_at(text, &(at..at)), "{at}");
        }
    }

    /// The text of a file is divided into lines once, not for each of its values.
    #[test]
    fn each_file_is_divided_into_lines_once() {
        let (read, found) = (files_read(), LINES_FOUND.get());
        load(&["MF".to_string()], Path::new("")).unwrap();
        assert!(files_read() > read);
        assert_eq!(LINES_FOUND.get() - found, files_read() - read);
    }

    fn read(text: &str) -> Result<Vec<ByRelease>, (String, Option<u32>)> {
        by_release(&Document::parse(text).unwrap(), None, true).map_err(|(message, span)| (message, span.map(|s| line_at(text, &s))))
    }

    /// What is wrong with `since` of a built-in file is told with its line (docs/execution/semantic-rules.md).
    #[test]
    fn mistakes_in_since_of_a_rule_file() {
        let head = "vendor = 'MF'\n[storage]\naddress = 4\n";
        let good = read(&format!("{head}[since.'NE-3.0'.storage]\naddress = 6\n[since.'level 14'.storage]\naddress = 8\n")).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(good.len(), 1);
        let mf = releases::micro_focus();
        for (release, address) in [("OC-4.1", 4), ("SX-5.0", 4), ("NE-3.0", 6), ("NE-5.1", 6), ("LEVEL-12", 6), ("LEVEL-14", 8), ("VC-12.0", 8)] {
            assert_eq!(good[0].value.at(mf, release).as_ref().and_then(Value::as_integer), Some(address), "{release}");
        }
        assert!(read("[storage]\naddress = 4\n").unwrap_or_else(|e| panic!("{e:?}")).is_empty());
        for (text, message, line) in [
            ("[storage]\naddress = 4\n[since.'NE-3.0']\nname = 'x'\n".to_string(), "a file with since must have vendor, whose releases it names", Some(3)),
            ("vendor = 'MF'\n".to_string(), "a file has vendor only for since", Some(1)),
            ("vendor = 'GC'\n[since.'3.2']\n".to_string(), "vendor must be the name of a file of releases", Some(1)),
            (format!("{head}[since.'2.4']\nname = 'x'\n"), "since of the file names 2.4, which is no release of MF", Some(4)),
            (format!("{head}[since.'LEVEL-12']\nname = 'x'\n"), "since of the file names LEVEL-12, which only stands for a release: give that release, or \"level 12\"", Some(4)),
            (format!("{head}[since]\n'level 14'.storage.address = 8\n'NE-3.0'.storage.address = 6\n"), "since of the file must be in the order of the releases, but NE-3.0 is not after the one before it", Some(6)),
            (format!("{head}[since.'NE-3.0']\nsyntax = 'MF'\n"), "syntax cannot differ by release", Some(5)),
            (format!("{head}[since.'NE-3.0'.storage]\nadress = 6\n"), "storage.adress is not a rule", Some(5)),
            (format!("{head}[since.'NE-3.0'.storage]\naddress = 'x'\n"), "storage.address must be a number of bytes", Some(5)),
            (format!("{head}[since.'NE-3.0'.storage]\nindex = 6\n"), "storage.index is in since, but has no value for the first release", Some(5)),
        ] {
            let e = read(&text).err().unwrap_or_else(|| panic!("{text}"));
            assert_eq!((e.0.as_str(), e.1), (message, line), "{text}");
        }
    }

    /// The rules of Micro Focus which differ by release: the sizes of COMP, COMP-5 and COMP-X, up to 18 digits or 8 characters before
    /// 2.2 Update 2, level 18 (HRLHLHCLANU943, HRCDRHCDIR3T, HRLHLHPDF40G); USAGE BIT from level 14 on (lhpdf40q); and the bytes
    /// of a size error in Net Express 3.0 to 4.0 (e_tGrNvvqQi1SuyfwFUsHw).
    #[test]
    fn micro_focus_rules_by_release_hrlhlhclanu943_hrcdrhcdir3t_lhpdf40q() {
        let last = Rules::of(Dialect::MicroFocus);
        let steps = |sizes: &Option<Sizes>| match sizes {
            Some(Sizes::Table(steps, None)) => *steps.last().unwrap(),
            other => panic!("{other:?}"),
        };
        for release in releases::micro_focus().releases() {
            let rules = last.with_syntax(&format!("MF:{}", release.name));
            let level = release.level.unwrap();
            let s = &rules.storage;
            let digits = if level < 18 { (18, 8) } else { (38, 16) };
            for sizes in [&s.signed_binary, &s.unsigned_binary, &s.signed_native, &s.unsigned_native, &s.comp_x_digits] {
                assert_eq!(steps(sizes), digits, "{}", release.name);
            }
            for sizes in [&s.native_characters, &s.comp_x_characters] {
                assert_eq!(steps(sizes), if level < 18 { (8, 8) } else { (16, 16) }, "{}", release.name);
            }
            assert_eq!(s.bit, (level >= 14).then_some(Bits::Packed), "{}", release.name);
            let is_old = ["NE-3.0", "NE-3.1", "NE-4.0"].contains(&release.name);
            assert_eq!(rules.run.bytes_size_errors, Some(if is_old { SizeErrors::NotruncCut } else { SizeErrors::Undefined }), "{}", release.name);
            // What is known has the same values, and the rest stays.
            assert_eq!(rules.known.get("storage.bit").map(|k| (k.value.as_str(), k.evidence)), (level >= 14).then_some(("\"packed\"", Some(Evidence::Manual))), "{}", release.name);
            assert_eq!(rules.known["run.size-error-bytes"].value, if is_old { "\"notrunc-cut\"" } else { "\"undefined\"" }, "{}", release.name);
            assert_eq!(rules.known["storage.binary.signed"].value.contains("38"), level >= 18, "{}", release.name);
            assert_eq!(rules.known.len(), last.known.len() - usize::from(level < 14), "{}", release.name);
            assert_eq!((&rules.provided, rules.storage.address), (&last.provided, last.storage.address));
        }
        assert_eq!((steps(&last.storage.comp_x_digits), last.storage.bit), ((38, 16), Some(Bits::Packed)));
        assert_eq!(last.known["storage.bit"].evidence, Some(Evidence::Manual));
    }

    /// A value which something else gave stays at every release.
    #[test]
    fn values_which_are_given_stay_at_a_release() {
        let mut given = Rules::clone(&Rules::of(Dialect::MicroFocus));
        given.storage.signed_binary = Some(Sizes::Table(vec![(4, 2), (38, 16)], None));
        given.storage.bit = Some(Bits::OwnBytes);
        given.run.bytes_size_errors = Some(SizeErrors::Cut);
        let given = std::sync::Arc::new(given);
        let old = given.with_syntax("MF:NE-3.0");
        assert_eq!((&old.storage.signed_binary, old.storage.bit), (&given.storage.signed_binary, Some(Bits::OwnBytes)));
        assert_eq!(old.run.bytes_size_errors, Some(SizeErrors::Cut));
        // The other sizes are still those of the dialect.
        assert_eq!(old.storage.unsigned_binary.as_ref().unwrap().get(19), None);
    }
}
