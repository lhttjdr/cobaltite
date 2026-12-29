//! What the versions of compilers do differently is told by rule files, not asked for in the code
//! (docs/execution/semantic-rules.md): outside cobaltite-rules and cobaltite-grammars no code asks anew which dialect,
//! level or product of Micro Focus it has.
//!
//! `dialect_questions.tsv` has the places which still do, by file and question. The list may only get shorter: a new
//! question needs a rule in place of it, and one which is gone goes out of the list, with
//! `COBALTITE_WRITE_DIALECT_QUESTIONS=1 cargo test -p cobaltite-rules --test dialect_questions`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Functions a call of which is such a question, or giving one to another function: those of the rules and of
/// `releases`. `is_exact` is a rule about arithmetic, but it is asked in place of whether it is GnuCOBOL.
/// `dialect_for_texts` is for a text which cites the pages of a dialect, and for nothing else: what is done is a rule
/// (`Rules::dialect`).
const WORDS: &[&str] = &[
    "is_micro_focus", "is_gnucobol", "is_exact", "mf_level", "level_of_micro_focus", "micro_focus_level", "micro_focus_product_before", "micro_focus",
    "descends", "is_before_at_level", "has_level", "dialect_for_texts",
];
/// What is before a function which is given to another one, and not called: `is_some_and(is_micro_focus)`.
const GIVEN_AFTER: &[&str] = &["::", "is_some_and(", "is_none_or(", "map(", "filter(", "and_then("];
/// Any use of the module of the releases.
const RELEASES: &str = "releases::";
/// The names of dialects: comparing with one, or with one of its versions, as `d.name == "MF"` and `s.starts_with("RM:")`.
const NAMES: &[&str] = &["IBM", "ILE", "MF", "GC", "FUJITSU", "HITACHI", "ACU", "RM", "TANDEM", "ISO"];
const NAME: &str = "name of a dialect compared";
/// A `match` with an arm for the name of a dialect, as `match d.name { "MF" => …`.
const MATCHED: &str = "match on the name of a dialect";
/// Taking the syntax of rules apart.
const SPLIT: &str = "syntax split at ':'";

/// By the file and the question, how often.
type Found = BTreeMap<(String, String), usize>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The code of a file: without its comments, and without what is for tests alone.
fn code(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut in_tests = false;
    for line in text.lines() {
        if line == "#[cfg(test)]" {
            in_tests = true;
        } else if in_tests {
            // To the end of the item, which starts in the first column.
            in_tests = !(line == "}" || (line.ends_with(';') && !line.starts_with(' ')));
        } else if !line.trim_start().starts_with("//") {
            lines.push(line.split(" // ").next().unwrap_or_default());
        }
    }
    lines
}

/// How often a line calls the function of this name, or gives it to another one.
fn count_calls(line: &str, word: &str) -> usize {
    let is_part = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    let is_call = |at: usize| line[at + word.len()..].starts_with('(') && !is_part(line[..at].chars().next_back()) && !line[..at].ends_with("fn ");
    let is_import = line.trim_start().trim_start_matches("pub ").starts_with("use ");
    let is_given = |at: usize| !is_import && line[at + word.len()..].starts_with([')', ',']) && GIVEN_AFTER.iter().any(|b| line[..at].ends_with(*b));
    line.match_indices(word).filter(|(at, _)| is_call(*at) || is_given(*at)).count()
}

fn questions(line: &str) -> Vec<(String, usize)> {
    let mut all: Vec<(String, usize)> = WORDS.iter().map(|w| (w.to_string(), count_calls(line, w))).collect();
    all.push((RELEASES.to_string(), line.matches(RELEASES).count()));
    all.extend(NAMES.iter().map(|n| (format!("\"{n}:"), line.matches(&format!("\"{n}:")).count())));
    let compared = NAMES.iter().flat_map(|n| [format!("== \"{n}\""), format!("!= \"{n}\"")]).map(|c| line.matches(&c).count()).sum::<usize>();
    let is_name = |rest: &str| rest.split_once(", \"").is_some_and(|(asked, names)| asked.ends_with(".name") && names.split('"').next().is_some_and(|n| NAMES.contains(&n)));
    let by_macro = line.match_indices("matches!(").filter(|(at, found)| is_name(&line[at + found.len()..])).count();
    all.push((NAME.to_string(), compared + by_macro));
    let splits = line.contains("syntax") && (line.contains("split(':')") || line.contains("split_once(':')"));
    all.push((SPLIT.to_string(), usize::from(splits)));
    all.retain(|(_, n)| *n > 0);
    all
}

/// How many `match` have an arm which begins with the name of a dialect. Not those on `dialect_for_texts()`, which is counted
/// itself. An arm is inside the last `match` with a smaller indentation.
fn matches_on_names(code: &[&str]) -> usize {
    let mut open: Vec<(usize, bool)> = Vec::new();
    let mut count = 0;
    for line in code.iter().filter(|l| !l.trim().is_empty()) {
        let text = line.trim_start();
        let indentation = line.len() - text.len();
        while open.last().is_some_and(|(i, _)| *i >= indentation) {
            open.pop();
        }
        let is_name = text.strip_prefix('"').and_then(|t| t.split_once('"')).is_some_and(|(name, after)| {
            let after = after.trim_start();
            NAMES.contains(&name) && (after.is_empty() || after.starts_with("=>") || after.starts_with("| ") || after.starts_with("if "))
        });
        if let Some((_, counts)) = open.last_mut().filter(|_| is_name) {
            count += usize::from(std::mem::take(counts));
        }
        let is_match = text.starts_with("match ") || text.contains(" match ") || text.contains("(match ");
        if is_match && text.trim_end().ends_with('{') {
            open.push((indentation, !text.contains("dialect_for_texts")));
        }
    }
    count
}

/// The Rust files below a folder which are no tests.
fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        if path.is_dir() {
            if name != "tests" {
                sources(&path, out);
            }
        } else if path.extension().is_some_and(|x| x == "rs") && name != "tests.rs" {
            out.push(path);
        }
    }
}

/// The name of the constant or static which a line declares, however visible it is.
fn constant(line: &str) -> Option<&str> {
    let rest = line.trim_start();
    let rest = match rest.strip_prefix("pub") {
        Some(scope) if scope.starts_with('(') => scope.split_once(')')?.1,
        Some(rest) => rest,
        None => rest,
    };
    let rest = rest.trim_start();
    rest.strip_prefix("const ").or_else(|| rest.strip_prefix("static "))?.split(':').next()
}

fn found() -> Found {
    let root = root();
    let mut all = Found::new();
    for parts in ["crates", "apps"] {
        for part in fs::read_dir(root.join(parts)).unwrap().flatten() {
            let part_name = part.file_name().to_string_lossy().into_owned();
            let mut files = Vec::new();
            sources(&part.path().join("src"), &mut files);
            sources(&part.path().join("src-tauri/src"), &mut files);
            for file in files {
                let name = file.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
                let text = fs::read_to_string(&file).unwrap();
                let lines = code(&text);
                let matched = matches_on_names(&lines);
                if matched > 0 && !matches!(part_name.as_str(), "cobaltite-rules" | "cobaltite-grammars") {
                    all.insert((name.clone(), MATCHED.to_string()), matched);
                }
                for line in lines {
                    if part_name == "cobaltite-rules" {
                        // What came or went with a version is said at the version, not in a constant.
                        if let Some(constant) = constant(line).filter(|c| c.contains("CAME_WITH") || c.contains("GONE_WITH")) {
                            *all.entry((name.clone(), format!("const {constant}"))).or_default() += 1;
                        }
                    } else if part_name != "cobaltite-grammars" {
                        for (question, n) in questions(line) {
                            *all.entry((name.clone(), question)).or_default() += n;
                        }
                    }
                }
            }
        }
    }
    all
}

#[test]
fn no_new_questions_for_the_dialect() {
    let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dialect_questions.tsv");
    let found = found();
    if std::env::var_os("COBALTITE_WRITE_DIALECT_QUESTIONS").is_some() {
        let lines = found.iter().map(|((file, question), n)| format!("{file}\t{question}\t{n}\n"));
        fs::write(&list, format!("# The places which still ask for the dialect, see dialect_questions.rs. May only get shorter.\n{}", lines.collect::<String>())).unwrap();
    }
    let text = fs::read_to_string(&list).unwrap();
    let allowed: Found = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let parts: Vec<&str> = l.split('\t').collect();
            let [file, question, n] = parts[..] else { panic!("{l}") };
            ((file.to_string(), question.to_string()), n.parse().unwrap())
        })
        .collect();
    let mut wrong = Vec::new();
    for ((file, question), n) in &found {
        let before = allowed.get(&(file.clone(), question.clone())).copied().unwrap_or(0);
        if *n > before {
            wrong.push(format!("{file} asks {question} {n} times, {before} are allowed: make it a rule"));
        }
    }
    for ((file, question), before) in &allowed {
        let n = found.get(&(file.clone(), question.clone())).copied().unwrap_or(0);
        if n < *before {
            wrong.push(format!("{file} asks {question} only {n} times, not {before}: shorten the list"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What counts as a question, and what does not.
#[test]
fn questions_are_found_in_code_alone() {
    let text = "//! is_micro_focus\nfn a() {\n    // mf_level\n    if is_micro_focus(r) && r.mf_level() > 3 { } // is_gnucobol\n    is_micro_focus_objects(r) && p.is_gnucobol;\n}\nfn mf_level() {}\n\
                #[cfg(test)]\nmod tests {\n    is_gnucobol(r);\n}\nfn b() {\n    syntax.split(':');\n    x == \"MF:COBOL-3.2\";\n}\n\
                use a::{is_gnucobol, releases::vendor};\nfn c() {\n    r.is_some_and(is_micro_focus) && f(b::is_gnucobol) && [is_micro_focus];\n    r.is_exact();\n    \
                d.name == \"MF\" || s == \"RM\" || s.starts_with(\"RM:\") || d.name == \"MFX\";\n    micro_focus().descends(a, b);\n    self.rules.dialect_for_texts().0;\n    dialect_for_texts = 1;\n}\n";
    let found: Vec<(String, usize)> = code(text).into_iter().flat_map(questions).collect();
    let found: Vec<(&str, usize)> = found.iter().map(|(q, n)| (q.as_str(), *n)).collect();
    let expected = [
        ("is_micro_focus", 1), ("mf_level", 1), (SPLIT, 1), ("\"MF:", 1), (RELEASES, 1), ("is_micro_focus", 1), ("is_gnucobol", 1), ("is_exact", 1),
        ("\"RM:", 1), (NAME, 2), ("micro_focus", 1), ("descends", 1), ("dialect_for_texts", 1),
    ];
    assert_eq!(found, expected);
    assert_eq!(code("#[cfg(test)]\nmod dump;\nfn c() {}"), ["fn c() {}"]);
    for line in ["const A_CAME_WITH: &str = X;", "    pub const A_CAME_WITH: u8 = 1;", "pub(crate) const A_CAME_WITH: u8 = 1;", "pub(super) static A_CAME_WITH: u8 = 1;"] {
        assert_eq!(constant(line), Some("A_CAME_WITH"), "{line}");
    }
    assert_eq!(constant("let a = A_CAME_WITH;"), None);
}

/// A `match` on the name counts once, whatever is inside its arms.
#[test]
fn matches_on_names_are_found() {
    let text = "fn a() {\n    match d.name {\n        \"MF\" => 1,\n        \"IBM\" | \"GC\" => 2,\n        _ => match dialect {\n            \"ISO\" if v => 3,\n            _ => 4,\n        },\n    }\n}\n\
                fn b() {\n    f(match r.dialect_for_texts().0 {\n        \"MF\" => 1,\n    });\n    match unit {\n        \"MONTH\" | \"RM\" => 1,\n        \"MFX\" => 2,\n    }\n}\n\
                fn c() {\n    let x = [\n        \"MF\"\n    ];\n}\n#[cfg(test)]\nmod tests {\n    match n {\n        \"MF\" => 1,\n    }\n}\n";
    assert_eq!(matches_on_names(&code(text)), 2);
    assert_eq!(questions("matches!(o.syntax.name, \"MF\" | \"IBM\") && matches!(s.name, \"NOP\") && matches!(d.name, \"RM\")"), [(NAME.to_string(), 2)]);
}
