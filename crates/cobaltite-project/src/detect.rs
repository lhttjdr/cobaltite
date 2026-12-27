//! Proposes a `cobaltite.toml` for a folder, from a look at the files in it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use encoding_rs::Encoding;
use cobaltite_api::{SourceFormat, SqlPrecompiler};

use crate::{update, walk, Config, Extensions};

/// Files read to find out the format and encoding.
const SAMPLE: usize = 200;

/// What a folder seems to hold.
#[derive(Debug, Clone)]
pub struct Detected {
    pub config: Config,
    /// The text of the `cobaltite.toml`.
    pub text: String,
    pub programs: usize,
    pub copybooks: usize,
}

/// Whether text is in fixed format: (nearly) all lines which are not blank
/// have a sequence number area of digits and spaces and a valid indicator.
pub fn looks_fixed(text: &str) -> bool {
    let (mut fixed, mut other) = (0usize, 0usize);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let chars: Vec<char> = line.chars().take(7).collect();
        let sequence = chars.iter().take(6).all(|c| c.is_ascii_digit() || *c == ' ');
        let indicator = chars.len() < 7 || matches!(chars[6], ' ' | '*' | '/' | '-' | 'D' | 'd' | '$');
        if sequence && indicator {
            fixed += 1;
        } else {
            other += 1;
        }
    }
    fixed >= other * 9
}

/// Of the characters outside ASCII, the part for which `test` holds.
fn share(text: &str, test: impl Fn(char) -> bool) -> f64 {
    let (mut all, mut hits) = (0usize, 0usize);
    for c in text.chars().filter(|c| !c.is_ascii()) {
        all += 1;
        hits += test(c) as usize;
    }
    hits as f64 / all.max(1) as f64
}

/// A guess at the encoding of text which is not UTF-8. Japanese text is told
/// by its kana, Korean by its hangul.
fn guess_encoding(bytes: &[u8]) -> &'static str {
    let kana = |c: char| ('\u{3041}'..='\u{30FE}').contains(&c);
    let hangul = |c: char| ('\u{AC00}'..='\u{D7A3}').contains(&c);
    let han = |c: char| matches!(c, '\u{4E00}'..='\u{9FFF}' | '\u{3000}'..='\u{303F}' | '\u{FF01}'..='\u{FF5E}');
    let is = |e: &'static Encoding, test: &dyn Fn(char) -> bool, least: f64| {
        e.decode_without_bom_handling_and_without_replacement(bytes).is_some_and(|t| share(&t, test) >= least)
    };
    // Letters with accents mostly stand between plain ones.
    let runs: Vec<usize> = bytes.split(|b| b.is_ascii()).map(<[u8]>::len).filter(|n| *n > 0).collect();
    if runs.iter().filter(|n| **n == 1).count() * 2 > runs.len() {
        return "windows-1252";
    }
    if is(encoding_rs::SHIFT_JIS, &kana, 0.2) {
        "Shift_JIS"
    } else if is(encoding_rs::EUC_JP, &kana, 0.2) {
        "EUC-JP"
    } else if is(encoding_rs::EUC_KR, &hangul, 0.95) {
        "EUC-KR"
    } else if is(encoding_rs::GBK, &han, 0.9) {
        "GBK"
    } else if is(encoding_rs::BIG5, &han, 0.9) {
        "Big5"
    } else {
        "windows-1252"
    }
}

pub fn detect(root: &Path) -> Detected {
    let mut config = Config::default();
    let sources = Extensions::new(&config.source.extensions);
    let copybooks = Extensions::new(&config.copybooks.extensions_or_default());
    let mut programs = Vec::new();
    let mut copybook_count = 0;
    // Programs: the folders right below the project. Copybooks: each folder
    // which has them, as they are not looked for in subfolders.
    let mut source_folders = BTreeSet::new();
    let mut copybook_folders = BTreeSet::new();
    walk(root, &mut |p| {
        let Some(folder) = p.parent().and_then(|f| f.strip_prefix(root).ok()) else { return };
        let parts: Vec<String> = folder.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        let name = |parts: &[String]| if parts.is_empty() { ".".to_string() } else { parts.join("/") };
        if copybooks.has(p) {
            copybook_count += 1;
            copybook_folders.insert(name(&parts));
        } else if sources.has(p) {
            source_folders.insert(name(&parts[..parts.len().min(1)]));
            programs.push(p.to_path_buf());
        }
    });

    // What programs for Pro*COBOL are called.
    if programs.iter().any(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pco"))) {
        config.source.sql = SqlPrecompiler::Oracle;
    }

    let (mut fixed, mut read) = (0, 0);
    let mut encodings: BTreeMap<&str, usize> = BTreeMap::new();
    // Spread over the folders, rather than the first ones.
    for p in programs.iter().step_by(programs.len().div_ceil(SAMPLE).max(1)) {
        let Ok(bytes) = std::fs::read(p) else { continue };
        read += 1;
        fixed += looks_fixed(&String::from_utf8_lossy(&bytes)) as usize;
        if std::str::from_utf8(&bytes).is_err() {
            *encodings.entry(guess_encoding(&bytes)).or_default() += 1;
        }
    }
    config.source.format = match fixed {
        f if f == read => SourceFormat::Fixed,
        0 => SourceFormat::Free,
        _ => SourceFormat::Auto,
    };
    // The proposal writes it, so it is given.
    config.source_format_given = true;
    let encoding = encodings.into_iter().max_by_key(|(_, n)| *n).map(|(e, _)| e);
    config.source.encoding = encoding.unwrap_or("UTF-8").into();
    if source_folders.contains(".") {
        config.project.sources = vec![".".into()];
    } else if !source_folders.is_empty() {
        config.project.sources = source_folders.into_iter().collect();
    }
    config.copybooks.paths = copybook_folders.into_iter().collect();
    config.project.name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();

    let text = update(TEMPLATE, &config).unwrap_or_else(|_| TEMPLATE.into());
    Detected { config, text, programs: programs.len(), copybooks: copybook_count }
}

const TEMPLATE: &str = r#"# How Cobaltite (a COBOL parser) reads this folder.
# Paths are relative to this file.

[project]
name = ""
sources = ["."]
exclude = []

[source]
format = "fixed" # fixed, free, variable, tandem or auto
dialect = "ibm" # whose storage rules apply: ibm, mf, fujitsu, fujitsu64, hitachi, hitachi64, gc, iso:1985
rules = [] # rule files (.toml) to use instead of those of the dialect
strict = false # warn about syntax which that compiler does not have
syntax = "" # check for that of another one instead, e.g. GC, IBM:6.2, MF:LEVEL-12, ISO:1985
sql = "none" # the SQL precompiler: none, oracle (Pro*COBOL), db2, hirdb or openesql (Micro Focus)
encoding = "UTF-8"
extensions = ["cbl", "cob", "cobol", "pco"]

[copybooks]
expand = true
paths = []
# extensions = ["cpy", "copy"] # these unless set; GnuCOBOL tries those which are set first, as -ext
"#;
