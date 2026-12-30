//! The corpus of docs/using/formatter.md, "Validation on MF and Pro*COBOL code": generated Pro*COBOL
//! programs and copybooks (`parse_speed write-corpus`), the Pro*COBOL samples of `tests/oracle`,
//! the MF samples of the parser tests, and the programs inside the Rust string literals of the
//! interp and Java tests.
//!
//! Every file is formatted in the four variants of the table (default, `--renumber`, `--case
//! upper`, `--case lower`). `format_bytes_with` itself checks that the result is the same tree,
//! and refuses it otherwise; here a refusal for any other reason than the parser not parsing or
//! not understanding the file is a failure, and so is a result which changes when formatted
//! again or leaves its encoding.
//!
//! `cargo test -p cobaltite-cli --test format_corpus` runs a small corpus (a few seconds).
//! `cargo test -p cobaltite-cli --test format_corpus -- --ignored --nocapture` runs the whole
//! corpus and checks its numbers against the table.

mod parallel;

#[path = "../../../crates/cobaltite-parser/tests/common/corpus.rs"]
mod corpus;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_cli::format::{format_bytes_with, LetterCase, Refusal, Style};
use cobaltite_core::util::{decode_bytes_with, encode_with};
use cobaltite_parser::{CobolParser, Dialect, ParserConfig, SourceFormat};

/// How the files of a row of the table are read.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Setup {
    dialect: String,
    oracle: bool,
    format: SourceFormat,
    options: Vec<String>,
    encoding: Option<String>,
}

impl Setup {
    fn mf(oracle: bool, format: SourceFormat) -> Setup {
        Setup { dialect: "MF".into(), oracle, format, options: Vec::new(), encoding: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Variant {
    Default,
    Renumber,
    Upper,
    Lower,
}

const VARIANTS: [Variant; 4] = [Variant::Default, Variant::Renumber, Variant::Upper, Variant::Lower];

impl Variant {
    fn name(self) -> &'static str {
        match self {
            Variant::Default => "default",
            Variant::Renumber => "--renumber",
            Variant::Upper => "--case upper",
            Variant::Lower => "--case lower",
        }
    }

    fn style(self) -> Style {
        match self {
            Variant::Default => Style::default(),
            Variant::Renumber => Style { renumber: Some(10), ..Style::default() },
            Variant::Upper => Style { case: LetterCase::Upper, ..Style::default() },
            Variant::Lower => Style { case: LetterCase::Lower, ..Style::default() },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Group {
    Generated,
    Copybooks,
    Oracle,
    MfSamples,
    Extracted,
}

const GROUPS: [Group; 5] = [Group::Generated, Group::Copybooks, Group::Oracle, Group::MfSamples, Group::Extracted];

impl Group {
    fn name(self) -> &'static str {
        match self {
            Group::Generated => "generated programs",
            Group::Copybooks => "generated copybooks",
            Group::Oracle => "Pro*COBOL samples",
            Group::MfSamples => "MF samples",
            Group::Extracted => "extracted programs",
        }
    }
}

struct Sample {
    group: Group,
    /// The name in messages: a path, or a made up one for an extracted program.
    file: PathBuf,
    bytes: Vec<u8>,
    setup: Setup,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|d| d.join("crates/cobaltite-parser/tests").is_dir()).expect("the workspace root").to_path_buf()
}

/// The parser of `setup`, as `cobaltite format` makes it from the same options.
fn build_parser(setup: &Setup, grammars: &Arc<cobaltite_core::grammar::Grammars>) -> CobolParser {
    let dialect = Dialect::from_name(&setup.dialect).unwrap_or_else(|| panic!("unknown dialect {}", setup.dialect));
    let rules = cobaltite_rules::Rules::of(match dialect.name {
        "ACU" | "MF" => cobaltite_semantics::Dialect::MicroFocus,
        "RM" => cobaltite_semantics::Dialect::Rm,
        _ => cobaltite_semantics::Dialect::Ibm,
    });
    let version = setup.oracle.then_some(cobaltite_grammars::pro_cobol::LATEST);
    let mut dialect = dialect.with_rules(&rules).unwrap().with_pro_cobol(version).unwrap();
    if setup.oracle {
        let levels: Vec<&[String]> = if setup.options.is_empty() { Vec::new() } else { vec![setup.options.as_slice()] };
        dialect = dialect.with_pro_cobol_options(&levels).unwrap();
    }
    let config = ParserConfig { format: setup.format, dialect: Some(dialect), ..ParserConfig::default() };
    CobolParser::with_grammars(config, grammars.clone()).unwrap()
}

struct Parsers {
    grammars: Arc<cobaltite_core::grammar::Grammars>,
    cache: HashMap<Setup, CobolParser>,
}

impl Parsers {
    fn new() -> Parsers {
        Parsers { grammars: Arc::new(cobaltite_grammars::build_grammars().0), cache: HashMap::new() }
    }

    fn parser(&mut self, setup: &Setup) -> &CobolParser {
        if !self.cache.contains_key(setup) {
            let parser = build_parser(setup, &self.grammars);
            self.cache.insert(setup.clone(), parser);
        }
        self.cache.get(setup).unwrap()
    }
}

enum Outcome {
    Formatted { changed: bool, idempotent: bool, failure: Option<String> },
    RefusedNotParsed(String),
    RefusedNotUnderstood(String),
    Failed(String),
}

#[derive(Default)]
struct Counts {
    files: usize,
    formatted: usize,
    refused_not_parsed: usize,
    refused_not_understood: usize,
    idempotent: usize,
    changed: usize,
    refused_details: Vec<String>,
    failures: Vec<String>,
}

fn run(samples: &[Sample]) -> Vec<((Group, Variant), Counts)> {
    let cases: Vec<(Variant, usize)> = VARIANTS.iter().flat_map(|v| (0..samples.len()).map(move |i| (*v, i))).collect();
    let outcomes = parallel::each(&cases, Parsers::new, |parsers, (variant, i)| {
        let sample = &samples[*i];
        let style = variant.style();
        let parser = parsers.parser(&sample.setup);
        let encoding = sample.setup.encoding.as_deref();
        let what = format!("{} [{}]", sample.file.display(), variant.name());
        match format_bytes_with(parser, Some(&sample.file), &sample.bytes, encoding, true, &style) {
            Ok(out) => {
                let changed = out != sample.bytes;
                let encoding_ok = match encoding {
                    Some(enc) => {
                        let text = decode_bytes_with(&out, Some(enc));
                        encode_with(&text, Some(enc)).ok().as_deref() == Some(&out[..])
                    }
                    None => std::str::from_utf8(&out).is_ok(),
                };
                match format_bytes_with(parser, Some(&sample.file), &out, encoding, true, &style) {
                    Ok(again) => {
                        let idempotent = again == out;
                        let failure = if !idempotent {
                            Some(format!("{what}: not idempotent"))
                        } else if !encoding_ok {
                            Some(format!("{what}: the result is not in the encoding of the source"))
                        } else {
                            None
                        };
                        Outcome::Formatted { changed, idempotent, failure }
                    }
                    Err(e) => Outcome::Formatted {
                        changed,
                        idempotent: false,
                        failure: Some(format!("{what}: the result is refused: {e}")),
                    },
                }
            }
            Err(Refusal::NotParsed(why) | Refusal::OnlyPart(why)) => Outcome::RefusedNotParsed(format!("{what}: {why}")),
            Err(Refusal::NotUnderstood(places)) => Outcome::RefusedNotUnderstood(format!("{what}: {}", places.join(", "))),
            Err(e) => Outcome::Failed(format!("{what}: {e}")),
        }
    });
    let mut by_key: HashMap<(Group, Variant), Counts> = HashMap::new();
    for ((variant, i), outcome) in cases.iter().zip(outcomes) {
        let sample = &samples[*i];
        let counts = by_key.entry((sample.group, *variant)).or_default();
        counts.files += 1;
        match outcome {
            Outcome::Formatted { changed, idempotent, failure } => {
                counts.formatted += 1;
                if changed {
                    counts.changed += 1;
                }
                if idempotent {
                    counts.idempotent += 1;
                }
                counts.failures.extend(failure);
            }
            Outcome::RefusedNotParsed(r) => {
                counts.refused_not_parsed += 1;
                counts.refused_details.push(r);
            }
            Outcome::RefusedNotUnderstood(r) => {
                counts.refused_not_understood += 1;
                counts.refused_details.push(r);
            }
            Outcome::Failed(f) => counts.failures.push(f),
        }
    }
    let mut ordered = Vec::new();
    for g in GROUPS {
        for v in VARIANTS {
            ordered.push(((g, v), by_key.remove(&(g, v)).unwrap_or_default()));
        }
    }
    ordered
}

fn report(samples: &[Sample]) -> (Vec<((Group, Variant), Counts)>, Vec<String>) {
    let counts = run(samples);
    for ((group, variant), c) in &counts {
        eprintln!(
            "{} ({}): {} files, {} formatted ({} changed), {} refused ({} not parsed, {} not understood), {} idempotent",
            group.name(),
            variant.name(),
            c.files,
            c.formatted,
            c.changed,
            c.refused_not_parsed + c.refused_not_understood,
            c.refused_not_parsed,
            c.refused_not_understood,
            c.idempotent
        );
        if *group != Group::Extracted || c.refused_not_understood > 0 {
            for r in &c.refused_details {
                eprintln!("  refused: {r}");
            }
        }
    }
    let failures: Vec<String> = counts.iter().flat_map(|(_, c)| c.failures.clone()).collect();
    (counts, failures)
}

/// The oracle samples: each with the options in its `.args` file.
fn oracle_setup(args: &str) -> Setup {
    let mut setup = Setup { dialect: "IBM".into(), oracle: false, format: SourceFormat::FIXED, options: Vec::new(), encoding: None };
    let mut words = args.split_whitespace();
    while let Some(a) = words.next() {
        match a {
            "--dialect" => setup.dialect = words.next().expect("a dialect").to_string(),
            "--sql" => {
                assert_eq!(words.next(), Some("oracle"));
                setup.oracle = true;
            }
            "--precompiler-option" => setup.options.push(words.next().expect("an option").to_string()),
            "--encoding" => setup.encoding = Some(words.next().expect("an encoding").to_string()),
            other => panic!("unexpected argument {other:?} in {args:?}"),
        }
    }
    setup
}

fn add(samples: &mut Vec<Sample>, group: Group, file: PathBuf, bytes: Vec<u8>, setup: Setup) {
    samples.push(Sample { group, file, bytes, setup });
}

fn add_generated(samples: &mut Vec<Sample>, dir: &Path, programs: usize, lines: usize) {
    let _ = std::fs::remove_dir_all(dir);
    corpus::write_corpus(dir, programs, lines);
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    files.sort();
    for file in files {
        if file.extension().and_then(|e| e.to_str()) == Some("pco") {
            let bytes = std::fs::read(&file).unwrap();
            add(samples, Group::Generated, file, bytes, Setup::mf(true, SourceFormat::FIXED));
        }
    }
    let mut copies: Vec<PathBuf> = std::fs::read_dir(dir.join("copy")).unwrap().flatten().map(|e| e.path()).collect();
    copies.sort();
    for file in copies {
        if file.extension().and_then(|e| e.to_str()) == Some("cpy") {
            let bytes = std::fs::read(&file).unwrap();
            add(samples, Group::Copybooks, file, bytes, Setup::mf(true, SourceFormat::FIXED));
        }
    }
}

fn oracle_files() -> Vec<(String, PathBuf, PathBuf)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracle");
    let mut found: Vec<(String, PathBuf, PathBuf)> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("cbl"))
        .map(|file| {
            let name = file.file_stem().unwrap().to_string_lossy().into_owned();
            let args = dir.join(format!("{name}.args"));
            (name, file, args)
        })
        .collect();
    found.sort();
    found
}

fn add_oracle(samples: &mut Vec<Sample>, names: Option<&[&str]>) {
    for (name, file, args) in oracle_files() {
        if names.is_some_and(|n| !n.contains(&name.as_str())) {
            continue;
        }
        let args = std::fs::read_to_string(&args).unwrap();
        let bytes = std::fs::read(&file).unwrap();
        add(samples, Group::Oracle, file, bytes, oracle_setup(args.trim()));
    }
}

fn mf_files() -> Vec<(String, PathBuf, SourceFormat)> {
    let dir = root().join("crates/cobaltite-parser/tests");
    let mut found = Vec::new();
    for (folder, ext) in [("micro_focus", "cbl"), ("copybooks", "CPY")] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir.join(folder))
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some(ext))
            .collect();
        files.sort();
        for file in files {
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            let format = if name == "regions.cbl" || ext == "CPY" { SourceFormat::FIXED } else { SourceFormat::FREE };
            found.push((name, file, format));
        }
    }
    found
}

fn add_mf(samples: &mut Vec<Sample>, names: Option<&[&str]>) {
    for (name, file, format) in mf_files() {
        if names.is_some_and(|n| !n.contains(&name.as_str())) {
            continue;
        }
        let bytes = std::fs::read(&file).unwrap();
        add(samples, Group::MfSamples, file, bytes, Setup::mf(false, format));
    }
}

// --- The Rust string literals of the interp and Java tests, as in the validation of 2026-12-21:
// `//` and `/* */` comments are skipped, raw strings and ordinary strings with their escapes are
// read, and a literal is a program when it has IDENTIFICATION DIVISION or PROGRAM-ID (or
// FUNCTION-ID) and PROCEDURE DIVISION (or CLASS-ID), no `{` or `}`, and at least 40 characters. It
// is fixed format when the line with IDENTIFICATION DIVISION or PROGRAM-ID starts with 6 spaces.

fn is_ident_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn starts_with_ci(text: &str, word: &str) -> bool {
    text.as_bytes().get(..word.len()).is_some_and(|s| s.eq_ignore_ascii_case(word.as_bytes()))
}

fn find_ci(text: &str, needle: &str) -> Option<usize> {
    let (bytes, needle) = (text.as_bytes(), needle.as_bytes());
    if needle.len() > bytes.len() {
        return None;
    }
    (0..=bytes.len() - needle.len()).find(|&i| bytes[i..i + needle.len()].eq_ignore_ascii_case(needle))
}

/// `first`, whitespace, `second`, without case.
fn has_qualified(text: &str, first: &str, second: &str) -> bool {
    let mut from = 0;
    while let Some(i) = find_ci(&text[from..], first) {
        let after = from + i + first.len();
        let rest = &text[after..];
        let spaces = rest.len() - rest.trim_start().len();
        if spaces > 0 && starts_with_ci(&rest[spaces..], second) {
            return true;
        }
        from = from + i + 1;
        if from >= text.len() {
            break;
        }
    }
    false
}

fn has_program_start(lit: &str) -> bool {
    has_qualified(lit, "IDENTIFICATION", "DIVISION")
        || find_ci(lit, "PROGRAM-ID").is_some()
        || find_ci(lit, "FUNCTION-ID").is_some()
        || find_ci(lit, "CLASS-ID").is_some()
}

fn has_procedure(lit: &str) -> bool {
    has_qualified(lit, "PROCEDURE", "DIVISION") || find_ci(lit, "CLASS-ID").is_some()
}

fn decode_escape(s: &[char], i: usize) -> (String, usize) {
    let Some(&c) = s.get(i) else { return (String::new(), i) };
    match c {
        'n' => ("\n".into(), i + 1),
        'r' => ("\r".into(), i + 1),
        't' => ("\t".into(), i + 1),
        '\\' => ("\\".into(), i + 1),
        '"' => ("\"".into(), i + 1),
        '\'' => ("'".into(), i + 1),
        '0' => ("\0".into(), i + 1),
        'x' => {
            let hex: String = s.get(i + 1..i + 3).unwrap_or(&[]).iter().collect();
            let c = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or('\u{FFFD}');
            (c.to_string(), i + 3)
        }
        'u' => {
            if s.get(i + 1) == Some(&'{') {
                let mut j = i + 2;
                while j < s.len() && s[j] != '}' {
                    j += 1;
                }
                let hex: String = s.get(i + 2..j).unwrap_or(&[]).iter().collect();
                let c = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or('\u{FFFD}');
                (c.to_string(), j + 1)
            } else {
                let hex: String = s.get(i + 1..i + 5).unwrap_or(&[]).iter().collect();
                let c = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or('\u{FFFD}');
                (c.to_string(), i + 5)
            }
        }
        '\n' | '\r' => {
            let mut j = i + 1;
            while j < s.len() && matches!(s[j], ' ' | '\t' | '\n' | '\r') {
                j += 1;
            }
            (String::new(), j)
        }
        other => (other.to_string(), i + 1),
    }
}

fn extract_literals(src: &str) -> Vec<String> {
    let s: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c == '/' && s.get(i + 1) == Some(&'/') {
            while i < s.len() && s[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && s.get(i + 1) == Some(&'*') {
            i += 2;
            while i < s.len() && !(s[i] == '*' && s.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i = (i + 2).min(s.len());
            continue;
        }
        if c == 'r' && matches!(s.get(i + 1), Some('"') | Some('#')) && (i == 0 || !is_ident_word(s[i - 1])) {
            let mut j = i + 1;
            let mut hashes = 0;
            while s.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if s.get(j) == Some(&'"') {
                let open = j + 1;
                let mut k = open;
                let mut found = None;
                while k < s.len() {
                    if s[k] == '"' && (0..hashes).all(|h| s.get(k + 1 + h) == Some(&'#')) {
                        found = Some(k);
                        break;
                    }
                    k += 1;
                }
                if let Some(k) = found {
                    out.push(s[open..k].iter().collect());
                    i = k + 1 + hashes;
                    continue;
                }
            }
        }
        if c == '"' && (i == 0 || !is_ident_word(s[i - 1]) || s[i - 1] == '!' || s[i - 1] == '(') {
            let mut j = i + 1;
            let mut val = String::new();
            let mut ok = false;
            while j < s.len() {
                let d = s[j];
                if d == '"' {
                    ok = true;
                    j += 1;
                    break;
                }
                if d == '\\' {
                    let (text, next) = decode_escape(&s, j + 1);
                    val.push_str(&text);
                    j = next;
                    continue;
                }
                val.push(d);
                j += 1;
            }
            if ok {
                out.push(val);
                i = j;
                continue;
            }
        }
        if c == '\'' && (i == 0 || !is_ident_word(s[i - 1])) {
            let mut j = i + 1;
            if s.get(j) == Some(&'\\') {
                j += 2;
            }
            if s.get(j) == Some(&'\'') {
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn is_fixed(lit: &str) -> bool {
    let lines: Vec<&str> = lit.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let line = lines.iter().find(|l| has_program_start(l)).copied().unwrap_or_else(|| lines.first().copied().unwrap_or(""));
    line.starts_with("      ")
}

/// The unique programs of the Rust string literals of the interp and Java tests, with whether
/// each is fixed format.
fn extracted_programs() -> Vec<(String, bool)> {
    let base = root();
    let mut files = Vec::new();
    rust_files(&base.join("crates/cobaltite-interp/tests"), &mut files);
    rust_files(&base.join("crates/cobaltite-java/tests"), &mut files);
    let mut seen = HashSet::new();
    let mut programs = Vec::new();
    for file in files {
        let src = std::fs::read_to_string(&file).unwrap();
        for lit in extract_literals(&src) {
            if !has_program_start(&lit) || !has_procedure(&lit) {
                continue;
            }
            if lit.contains('{') || lit.contains('}') {
                continue;
            }
            if lit.encode_utf16().count() < 40 {
                continue;
            }
            if seen.insert(lit.clone()) {
                let fixed = is_fixed(&lit);
                programs.push((lit, fixed));
            }
        }
    }
    programs
}

fn add_extracted(samples: &mut Vec<Sample>, take: Option<usize>) {
    for (n, (lit, fixed)) in extracted_programs().into_iter().enumerate() {
        if take.is_some_and(|k| n >= k) {
            continue;
        }
        let format = if fixed { SourceFormat::FIXED } else { SourceFormat::FREE };
        let ext = if fixed { "cbl" } else { "cob" };
        add(samples, Group::Extracted, PathBuf::from(format!("extracted/E{n:04}.{ext}")), lit.into_bytes(), Setup::mf(false, format));
    }
}

/// A small corpus with every kind of source and option, to be run with the other tests.
#[test]
fn a_small_corpus() {
    let dir = std::env::temp_dir().join(format!("cobaltite-format-corpus-small-{}", std::process::id()));
    let mut samples = Vec::new();
    add_generated(&mut samples, &dir, 20, 120);
    add_oracle(&mut samples, Some(&["at", "descvals", "loop", "nls", "rowid", "subquery"]));
    add_mf(&mut samples, Some(&["regions.cbl", "SOME.CPY", "collections.cbl", "literals.cbl"]));
    add_extracted(&mut samples, Some(40));
    let (counts, failures) = report(&samples);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    for ((group, variant), c) in &counts {
        assert_eq!(c.files, c.formatted + c.refused_not_parsed + c.refused_not_understood, "{} ({}): a file is not accounted for", group.name(), variant.name());
        assert_eq!(c.idempotent, c.formatted, "{} ({}): not every result formats to itself", group.name(), variant.name());
        if *group != Group::Extracted {
            assert_eq!(c.refused_not_parsed + c.refused_not_understood, 0, "{} ({}): refused", group.name(), variant.name());
        }
    }
    // The Shift_JIS sample stays Shift_JIS and is not ASCII.
    let nls = samples.iter().find(|s| s.file.file_stem().and_then(|n| n.to_str()) == Some("nls")).unwrap();
    assert!(std::str::from_utf8(&nls.bytes).is_err(), "nls.cbl should not be UTF-8");
    let mut parsers = Parsers::new();
    let parser = parsers.parser(&nls.setup);
    let out = format_bytes_with(parser, Some(&nls.file), &nls.bytes, Some("Shift_JIS"), true, &Variant::Default.style()).unwrap();
    assert!(std::str::from_utf8(&out).is_err(), "the result of nls.cbl should stay Shift_JIS");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The whole corpus: the numbers of every row and variant must be those of the table in
/// docs/using/formatter.md. Ignored by default; run it with
/// `cargo test -p cobaltite-cli --test format_corpus -- --ignored --nocapture`.
#[test]
#[ignore]
fn the_corpus_of_the_table() {
    let dir = std::env::temp_dir().join(format!("cobaltite-format-corpus-full-{}", std::process::id()));
    let mut samples = Vec::new();
    add_generated(&mut samples, &dir, 200, 120);
    add_oracle(&mut samples, None);
    add_mf(&mut samples, None);
    add_extracted(&mut samples, None);
    // The table: files, formatted, refused, idempotent, for each variant.
    let table: [(Group, usize, usize, usize, usize); 5] = [
        (Group::Generated, 200, 200, 0, 200),
        (Group::Copybooks, 24, 24, 0, 24),
        (Group::Oracle, 39, 39, 0, 39),
        (Group::MfSamples, 17, 17, 0, 17),
        (Group::Extracted, 130, 122, 8, 122),
    ];
    let (counts, failures) = report(&samples);
    let mut not_understood = 0;
    let mut not_parsed = 0;
    for ((group, variant), c) in &counts {
        let (_, files, formatted, refused, idempotent) = table.iter().find(|(g, ..)| *g == *group).unwrap();
        assert_eq!(c.files, *files, "{} ({}): files", group.name(), variant.name());
        assert_eq!(c.formatted, *formatted, "{} ({}): formatted", group.name(), variant.name());
        assert_eq!(c.refused_not_parsed + c.refused_not_understood, *refused, "{} ({}): refused", group.name(), variant.name());
        assert_eq!(c.idempotent, *idempotent, "{} ({}): idempotent", group.name(), variant.name());
        not_understood += c.refused_not_understood;
        not_parsed += c.refused_not_parsed;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(samples.len(), 410);
    assert_eq!(not_understood, 0, "the parser did not understand the text");
    assert_eq!(not_parsed, 32, "not parsed, 8 files in 4 variants");
    let _ = std::fs::remove_dir_all(&dir);
}
