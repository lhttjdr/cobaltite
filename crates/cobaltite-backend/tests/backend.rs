//! Tests of `CobaltiteBackend` on samples from the Java project (found via
//! `KOOPA_JAVA`, or as a `koopa` folder next to one of this crate's
//! ancestors) and on small inline samples.

#[path = "../../../apps/cobaltite-cli/tests/parallel/mod.rs"]
mod parallel;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cobaltite_api::*;
use cobaltite_backend::CobaltiteBackend;

fn java_root() -> PathBuf {
    if let Ok(base) = std::env::var("KOOPA_JAVA") {
        return PathBuf::from(base);
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in here.ancestors() {
        let candidate = dir.join("koopa");
        if candidate.join("test").is_dir() && candidate.join("src").is_dir() {
            return candidate;
        }
    }
    panic!("cannot find the Java koopa project; set KOOPA_JAVA");
}

fn cobol85(name: &str) -> String {
    java_root().join("testsuite").join("cobol85").join(name).to_string_lossy().into_owned()
}

/// The results of Java for the COBOL 85 test suite (no preprocessing), by the name of the
/// file, or those which were reviewed where Java is wrong: see `golden.rs` of
/// cobaltite-cli. (valid, tokens, coverage, errors)
fn all_expected() -> BTreeMap<String, (bool, usize, f32, usize)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/golden-parser");
    // The later ones replace the others.
    let tables = ["expected/cobol85.tsv", "cobol85.corrected.tsv"].map(|n| std::fs::read_to_string(folder.join(n)).unwrap());
    let rows = tables.iter().flat_map(|t| t.lines().skip(1)).filter(|l| !l.is_empty());
    rows.map(|line| {
        let cols: Vec<&str> = line.split('\t').collect();
        let number = |n: usize| cols[n].parse::<usize>().unwrap();
        let (tokens, land, water) = (number(2), number(3), number(4));
        let is_valid = cols[1] == "true";
        // A file which is not valid has none.
        let coverage = match land + water {
            _ if !is_valid => 0.0,
            0 => 100.0,
            all => 100.0 * land as f32 / all as f32,
        };
        (cols[0].to_string(), (is_valid, tokens, coverage, number(5)))
    })
    .collect()
}

fn expected(name: &str) -> (bool, usize, f32, usize) {
    all_expected()[name]
}

fn parse(b: &CobaltiteBackend, path: &str, settings: &ParserSettings) -> ParseResult {
    b.parse(&ParseRequest { path: path.to_string(), settings: settings.clone() }).unwrap()
}

fn walk<'a>(n: &'a TreeNode, out: &mut Vec<&'a TreeNode>) {
    out.push(n);
    for c in &n.children {
        walk(c, out);
    }
}

/// Checks the invariants the frontend relies on.
fn check_consistency(r: &ParseResult) {
    let chars: Vec<char> = r.text.chars().collect();
    let mut prev = 0;
    for t in &r.tokens {
        assert!(t.start >= prev && t.end >= t.start && t.end <= chars.len(), "token out of order: {t:?}");
        prev = t.end;
    }
    if let Some(tree) = &r.tree {
        let mut nodes = Vec::new();
        walk(tree, &mut nodes);
        for (i, n) in nodes.iter().enumerate() {
            assert_eq!(n.id as usize, i, "pre-order ids");
            if let Some(t) = n.token {
                let tok = &r.tokens[t];
                // Tokens from copybooks or replacements have an empty range
                // in the main file and point to their origin instead.
                if tok.source.is_none() {
                    let text: String = chars[tok.start..tok.end].iter().collect();
                    assert_eq!(text, n.name, "leaf text matches the source");
                } else {
                    assert_eq!(tok.start, tok.end, "copied tokens have an empty range");
                }
            }
            if let (Some(a), Some(b)) = (n.first_token, n.last_token) {
                assert!(a <= b);
                assert_eq!(n.start, Some(r.tokens[a].start));
                assert_eq!(n.end, Some(r.tokens[b].end));
            }
        }
    }
}

#[test]
fn matches_the_java_batch_results() {
    let b = CobaltiteBackend::new();
    let settings = ParserSettings::default();
    for name in ["SG302M.CBL", "SM401M.CBL", "NC303M.CBL", "CM303M.CBL", "KP005.CPY", "K3SML.CPY", "K1P01.CPY"] {
        let r = parse(&b, &cobol85(name), &settings);
        let (valid, tokens, coverage, errors) = expected(name);
        assert_eq!(r.valid_input, valid, "{name}: {:?}", r.messages);
        assert_eq!(r.metrics.tokens, tokens, "{name}: tokens");
        assert!((r.metrics.coverage - coverage).abs() < 0.01, "{name}: coverage {}", r.metrics.coverage);
        // K3SML.CPY is the number `8` alone and K1P01.CPY the name `RCD-1`, for the program which copies them (HRLHLHCOMP02): what Java
        // counts as an error is information.
        let of = |severity| r.messages.iter().filter(|m| m.severity == severity).count();
        let is_part = matches!(name, "K3SML.CPY" | "K1P01.CPY");
        assert_eq!((of(Severity::Error), of(Severity::Info), r.is_only_part), if is_part { (0, errors, true) } else { (errors, 0, false) }, "{name}");
        assert_eq!(r.tree.is_some(), valid, "{name}");
        check_consistency(&r);
        b.release(r.parse_id);
    }
    assert_eq!(b.retained_count(), 0);
}

#[test]
fn tokens_tree_outline_and_metrics() {
    let b = CobaltiteBackend::new();
    let r = parse(&b, &cobol85("SM401M.CBL"), &ParserSettings::default());
    check_consistency(&r);
    assert_eq!(r.name, "SM401M.CBL");
    // Without preprocessing its COPY is not done, which is all there is to tell (HRLHLHCOMP02).
    let [not_read] = &r.messages[..] else { panic!("{:?}", r.messages) };
    assert_eq!(not_read.severity, Severity::Warning);
    assert!(not_read.text.starts_with("COPY KSM41 REPLACING \"PIG\" BY \"HORSE\". in line 25 was not read, so what it brings in is not known here"), "{not_read:?}");
    assert_eq!((r.metrics.loc, r.metrics.sloc, r.metrics.cloc), (33, 24, 8));

    let tree = r.tree.as_ref().unwrap();
    assert_eq!(tree.name, "compilationGroup");

    // Highlighting categories.
    let chars: Vec<char> = r.text.chars().collect();
    let text_of = |t: &TokenInfo| chars[t.start..t.end].iter().collect::<String>();
    let find = |s: &str| r.tokens.iter().find(|t| text_of(t) == s).unwrap_or_else(|| panic!("no token {s}"));
    let has = |t: &TokenInfo, c: &str| t.categories.iter().any(|x| x == c);
    assert!(has(find("PROGRAM-ID"), "keyword") && has(find("PROGRAM-ID"), "land"));
    assert!(has(find("SM4014.2"), "skipped"));
    assert!(r.tokens.iter().any(|t| has(t, "comment")));
    // Words are split into several tokens; user words are not keywords.
    assert!(!has(find("SM"), "keyword") && has(find("SM"), "word"));
    assert_eq!((find("SM").line, find("SM").column), (4, 12));

    // Outline: the program with its divisions and paragraphs.
    assert_eq!(r.outline.len(), 1);
    let program = &r.outline[0];
    assert_eq!((program.kind, program.name.as_str()), (OutlineKind::Program, "SM401M"));
    let names = |items: &[OutlineItem]| items.iter().map(|i| i.name.clone()).collect::<Vec<_>>();
    assert_eq!(
        names(&program.children),
        ["IDENTIFICATION DIVISION", "ENVIRONMENT DIVISION", "DATA DIVISION", "PROCEDURE DIVISION"]
    );
    assert!(program.children.iter().all(|d| d.kind == OutlineKind::Division));
    let procedure = &program.children[3];
    assert!(!procedure.children.is_empty());
    assert!(procedure.children.iter().all(|p| p.kind == OutlineKind::Paragraph && !p.name.is_empty()));
    let para = &procedure.children[0];
    let para_text: String = chars[para.start..para.end].iter().collect();
    assert!(para_text.starts_with(&para.name), "{para_text}");
    assert!(para.node_id.is_some());
}

#[test]
fn xpath_queries() {
    let b = CobaltiteBackend::new();
    let r = parse(&b, &cobol85("SM401M.CBL"), &ParserSettings::default());
    let chars: Vec<char> = r.text.chars().collect();

    let q = b.query_xpath(r.parse_id, "//paragraphName").unwrap();
    assert_eq!(q.hits.len(), r.outline[0].children[3].children.len());
    for h in &q.hits {
        assert_eq!(h.kind, HitKind::Node);
        assert_eq!(h.label, "paragraphName");
        let (s, e) = (h.start.unwrap(), h.end.unwrap());
        assert_eq!(chars[s..e].iter().collect::<String>(), h.text);
        assert!(h.node_id.is_some() && h.line.is_some());
    }

    let q = b.query_xpath(r.parse_id, "count(//sourceUnit)").unwrap();
    assert_eq!((q.hits[0].kind, q.hits[0].text.as_str()), (HitKind::Value, "1"));

    let q = b.query_xpath(r.parse_id, "//programName//text()").unwrap();
    assert_eq!((q.hits[0].kind, q.hits[0].text.as_str()), (HitKind::Token, "SM"));

    let q = b.query_xpath(r.parse_id, "//programName/@line").unwrap();
    assert_eq!((q.hits[0].label.as_str(), q.hits[0].text.as_str()), ("@line", "4"));

    // Standard XPath: elements have a string-value.
    let q = b.query_xpath(r.parse_id, "concat(//programName, '!')").unwrap();
    assert_eq!(q.hits[0].text, "SM401M!");

    assert!(b.query_xpath(r.parse_id, "//[").is_err());
    assert!(b.query_xpath(12345, "/").is_err());

    // Java (Jaxen) compatible XPath: elements have no string-value.
    let java = ParserSettings { java_xpath: true, ..Default::default() };
    let r = parse(&b, &cobol85("SM401M.CBL"), &java);
    let q = b.query_xpath(r.parse_id, "concat(//programName, '!')").unwrap();
    assert_eq!(q.hits[0].text, "null!");
}

#[test]
fn outline_of_the_data_division() {
    let text = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. DATA-ITEMS.
DATA DIVISION.
FILE SECTION.
FD IN-FILE.
01 IN-REC.
   05 IN-KEY PIC X.
01 IN-REC-2 PIC X.
SD SORT-FILE.
01 SORT-REC PIC X.
WORKING-STORAGE SECTION.
77 COUNTER PIC 9.
1 GROUP-1.
  05 PART PIC X.
     88 IS-SET VALUE 'Y'.
01 PIC X.
01 FILLER PIC X.
78 LIMIT-1 VALUE 10.
LINKAGE SECTION.
PROCEDURE DIVISION.
MAIN-PARA.
    STOP RUN.
";
    let settings = ParserSettings { format: SourceFormat::Free, ..Default::default() };
    let r = CobaltiteBackend::new().parse_text("data.cbl", text.to_string(), &settings).unwrap();
    assert!(r.valid_input, "{:?}", r.messages);

    fn dump(items: &[OutlineItem], depth: usize, out: &mut Vec<String>) {
        for i in items {
            out.push(format!("{}{}:{}", "  ".repeat(depth), i.line, i.name));
            dump(&i.children, depth + 1, out);
        }
    }
    let mut lines = Vec::new();
    dump(&r.outline[0].children, 0, &mut lines);
    assert_eq!(
        lines,
        [
            "1:IDENTIFICATION DIVISION",
            "3:DATA DIVISION",
            "  4:FILE SECTION",
            "    5:FD IN-FILE",
            "      6:01 IN-REC",
            "      8:01 IN-REC-2",
            "    9:SD SORT-FILE",
            "      10:01 SORT-REC",
            "  11:WORKING-STORAGE SECTION",
            "    12:77 COUNTER",
            "    13:01 GROUP-1",
            "    16:01 FILLER",
            "    17:01 FILLER",
            "    18:78 LIMIT-1",
            "  19:LINKAGE SECTION",
            "20:PROCEDURE DIVISION",
            "  21:MAIN-PARA",
        ]
    );
}

const FREE_SAMPLE: &str = "\
IDENTIFICATION DIVISION.
PROGRAM-ID. HELLO.
PROCEDURE DIVISION.
MAIN SECTION.
FIRST-PARA.
    DISPLAY \"Hello\".
SECOND-PARA.
    STOP RUN.
";

#[test]
fn free_format_and_auto_detection() {
    let b = CobaltiteBackend::new();
    for format in [SourceFormat::Free, SourceFormat::Auto] {
        let settings = ParserSettings { format, ..Default::default() };
        let r = b.parse_text("hello.cbl", FREE_SAMPLE.to_string(), &settings).unwrap();
        assert!(r.valid_input, "{:?}", r.messages);
        check_consistency(&r);
        let program = &r.outline[0];
        assert_eq!(program.name, "HELLO");
        let procedure = &program.children[1];
        assert_eq!((procedure.kind, procedure.name.as_str()), (OutlineKind::Division, "PROCEDURE DIVISION"));
        let section = &procedure.children[0];
        assert_eq!((section.kind, section.name.as_str()), (OutlineKind::Section, "MAIN"));
        let names: Vec<&str> = section.children.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["FIRST-PARA", "SECOND-PARA"]);
        assert_eq!(section.children[1].line, 7);
        let string = r.tokens.iter().find(|t| t.categories.iter().any(|c| c == "string")).unwrap();
        assert_eq!((string.line, string.column), (6, 13));
    }
}

#[test]
fn errors_point_at_the_offending_token() {
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { format: SourceFormat::Free, ..Default::default() };
    // Junk after the program, which island parsing cannot absorb.
    let text = format!("{FREE_SAMPLE})\n");
    let r = b.parse_text("bad.cbl", text, &settings).unwrap();
    assert!(!r.valid_input);
    assert!(r.tree.is_none());
    assert_eq!(r.metrics.coverage, 0.0);
    let e = &r.messages[0];
    assert_eq!(e.severity, Severity::Error);
    assert!(e.text.starts_with("Incomplete parse") || e.text.starts_with("Failed to parse"), "{}", e.text);
    assert!(e.start.is_some() && e.line.is_some());
    assert_eq!(e.resource.as_deref(), Some("bad.cbl"));
    check_consistency(&r);
}

/// `A-(B)-D` has two minus signs in a program, as a word does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68), and is a word with a
/// placeholder in a copybook by itself (HRLHLHCOMP02 of Visual COBOL 11.0). Where nothing filled a placeholder in, the message says so.
#[test]
fn a_placeholder_in_parentheses_or_a_difference_hrlhlhcomp02() {
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { format: SourceFormat::Free, ..Default::default() };
    let names = |path: &str, text: &str| -> Vec<String> {
        let r = b.parse_text(path, text.to_string(), &settings).unwrap();
        assert!(r.valid_input, "{path}: {:?}", r.messages);
        check_consistency(&r);
        let chars: Vec<char> = r.text.chars().collect();
        let mut nodes = Vec::new();
        walk(r.tree.as_ref().unwrap(), &mut nodes);
        let identifiers = nodes.iter().filter(|n| n.name == "identifier");
        identifiers.map(|n| chars[n.start.unwrap()..n.end.unwrap()].iter().collect()).collect()
    };
    let found = names("p.cbl", "ID DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nCOMPUTE C = A-(B)-D.\nSTOP RUN.\n");
    assert!(["A", "B", "D"].iter().all(|n| found.iter().any(|f| f == n)), "{found:?}");
    let found = names("c.cpy", "MOVE A-(B)-D TO C.\n");
    assert!(found.iter().any(|f| f == "A-(B)-D"), "{found:?}");

    let r = b.parse_text("bad.cbl", "ID DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nP-(TAG)-X.\n    DISPLAY 'A'.\n".to_string(), &settings).unwrap();
    assert!(r.messages.iter().any(|m| m.text.contains(" (TAG) looks like a placeholder which COPY REPLACING or REPLACE fills in")), "{:?}", r.messages);
}

#[test]
fn preprocessing_expands_copybooks() {
    let b = CobaltiteBackend::new();
    let dir = java_root().join("testsuite").join("cobol85").to_string_lossy().into_owned();
    let plain = parse(&b, &cobol85("SM101A.CBL"), &ParserSettings::default());
    let settings = ParserSettings { preprocessing: true, copybook_paths: vec![dir], ..Default::default() };
    let r = parse(&b, &cobol85("SM101A.CBL"), &settings);
    assert!(r.valid_input, "{:?}", r.messages);
    assert!(!r.messages.iter().any(|m| m.text.contains("Preprocessing")));
    // The copied text adds tokens which have no range in the main file.
    assert!(r.tokens.len() > plain.tokens.len(), "{} vs {}", r.tokens.len(), plain.tokens.len());
    check_consistency(&r);

    // The copybook extensions from the settings are used to find copybooks, where the dialect
    // takes any extension of copybooks, as Fujitsu here: its translation option LIBEXT
    // "登録集ファイルの拡張子を指定します。拡張子には、任意の文字列を指定できます" and tries several "指定
    // された順序で" (A.3.24 LIBEXT, p. 695 of the NetCOBOL V13.0 User's Guide for Windows,
    // B1WD-3698-01), which the extensions of the settings stand for. (In this test rather than
    // its own, as these are process-wide.)
    let dir = temp_dir("extensions");
    std::fs::write(dir.join("GREETING.INC"), "           DISPLAY 'HI'.\n").unwrap();
    let text = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n       P.\n           COPY GREETING.\n";
    let mut settings = ParserSettings {
        preprocessing: true,
        copybook_paths: vec![dir.to_string_lossy().into_owned()],
        dialect: Dialect::Fujitsu,
        ..Default::default()
    };
    let copied = |r: &ParseResult| r.tokens.iter().any(|t| t.source.is_some());
    let r = b.parse_text("a.cbl", text.to_string(), &settings).unwrap();
    assert!(!copied(&r));
    assert!(r.messages.iter().any(|m| m.severity == Severity::Warning), "missing copybook: {:?}", r.messages);
    settings.copybook_extensions = Some(vec![".inc".into()]);
    let r = b.parse_text("a.cbl", text.to_string(), &settings).unwrap();
    assert!(r.valid_input && copied(&r), "{:?}", r.messages);
    // Not IBM, the default: in the z/OS UNIX shell a word is "searched for under the following
    // names, in this order": text-name.cpy, .CPY, .cbl, .CBL, .cob, .COB and text-name, whatever
    // the settings, so not GREETING.INC (the COPY statement under "Compiling in the z/OS UNIX
    // shell", p. 440 of the Programming Guide of Enterprise COBOL 6.4).
    let ibm = ParserSettings { dialect: Dialect::Ibm, ..settings.clone() };
    let r = b.parse_text("a.cbl", text.to_string(), &ibm).unwrap();
    assert!(!copied(&r), "{:?}", r.messages);
    assert!(r.messages.iter().any(|m| m.text.starts_with("The copybook GREETING was not found")), "{:?}", r.messages);
    let _ = std::fs::remove_dir_all(&dir);

    // Free format text without COPY still parses with preprocessing on.
    let settings = ParserSettings { format: SourceFormat::Free, preprocessing: true, ..Default::default() };
    let r = b.parse_text("hello.cbl", FREE_SAMPLE.to_string(), &settings).unwrap();
    assert!(r.valid_input, "{:?}", r.messages);
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cobaltite-backend-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn grammars_from_a_folder() {
    let b = CobaltiteBackend::new();
    let dir = temp_dir("grammars");
    let embedded = cobaltite_grammars::GrammarSources::default().cobol.text;
    let kg = dir.join("Cobol.kg");

    // A modified copy of the grammar is used, and shown in the grammar view.
    let renamed = {
        let nl = if embedded.contains("\r\n") { "\r\n" } else { "\n" };
        embedded.replace("def paragraphName =", &format!("# edited{nl}def paragraphName ="))
    };
    assert_ne!(renamed, embedded);
    std::fs::write(&kg, &renamed).unwrap();
    let settings =
        ParserSettings { format: SourceFormat::Free, grammar_dir: dir.to_string_lossy().into_owned(), ..Default::default() };
    let r = b.parse_text("hello.cbl", FREE_SAMPLE.to_string(), &settings).unwrap();
    assert!(r.valid_input, "{:?}", r.messages);
    let g = b.grammar(&settings).unwrap();
    assert!(g.name.ends_with("Cobol.kg") && g.text.contains("# edited"));
    assert!(g.rules.iter().any(|(n, _)| n == "compilationGroup"));

    // Editing the file is picked up by the next parse.
    std::fs::write(&kg, embedded.replace("def compilationGroup =", "def compilationGroup = noSuchRule")).unwrap();
    let e = b.parse_text("hello.cbl", FREE_SAMPLE.to_string(), &settings).unwrap_err();
    assert!(e.message.contains("noSuchRule"), "{}", e.message);

    // A folder which does not exist.
    let missing = ParserSettings { grammar_dir: dir.join("nope").to_string_lossy().into_owned(), ..Default::default() };
    assert!(b.parse_text("hello.cbl", FREE_SAMPLE.to_string(), &missing).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn batch_parsing_with_custom_columns() {
    let b = CobaltiteBackend::new();
    let dir = temp_dir("batch");
    for name in ["SM401M.CBL", "KP005.CPY", "K3SML.CPY"] {
        std::fs::copy(cobol85(name), dir.join(name)).unwrap();
    }
    std::fs::write(dir.join("notes.txt"), "not COBOL").unwrap();
    std::fs::write(dir.join("BAD.CBL"), "       IDENTIFICATION DIVISION.\n       PROGRAM-ID BAD\n       XYZ.\n").unwrap();
    let settings = ParserSettings {
        custom_columns: vec![
            CustomColumn { title: "Program".into(), xpath: "//programName".into() },
            CustomColumn { title: "Paragraphs".into(), xpath: "count(//paragraph)".into() },
        ],
        ..Default::default()
    };
    let mut rows = Vec::new();
    let summary = b
        .batch_parse(
            &BatchRequest { path: dir.to_string_lossy().into_owned(), settings },
            &mut |p| rows.push(p.row),
            &CancelFlag::new(),
        )
        .unwrap();
    // The warning is that the COPY of SM401M is not done without preprocessing.
    assert_eq!((summary.total, summary.ok, summary.warnings, summary.errors), (4, 2, 1, 1));
    let sm = rows.iter().find(|r| r.name == "SM401M.CBL").unwrap();
    assert_eq!(sm.custom, vec![Some("SM401M".to_string()), Some("3".to_string())]);
    assert_eq!(sm.metrics.tokens, 66);
    let bad = rows.iter().find(|r| r.name == "BAD.CBL").unwrap();
    assert_eq!((bad.status, bad.errors), (FileStatus::Error, 1));
    // The number `8` alone, a part of a statement of the program which copies it (HRLHLHCOMP02).
    let part = rows.iter().find(|r| r.name == "K3SML.CPY").unwrap();
    assert_eq!((part.status, part.errors, part.warnings, part.messages[0].severity), (FileStatus::Ok, 0, 0, Severity::Info));
    // Batch parses are not kept.
    assert_eq!(b.retained_count(), 0);

    let cancel = CancelFlag::new();
    cancel.cancel();
    let s = b
        .batch_parse(
            &BatchRequest { path: dir.to_string_lossy().into_owned(), settings: Default::default() },
            &mut |_| {},
            &cancel,
        )
        .unwrap();
    assert!(s.cancelled);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unreadable_files_are_errors() {
    let b = CobaltiteBackend::new();
    assert!(b.parse(&ParseRequest { path: "no/such/file.cbl".into(), settings: Default::default() }).is_err());
    assert!(!b.info().mock);
}

/// The copybooks of the suite which cannot be read alone: clauses, an entry without its beginning or end, an IF without its statements, a word or a
/// literal; KP004 has a sentence which is no COBOL and which REPLACING of its program replaces.
const PARTS: [&str; 13] = [
    "K101A.CPY", "K1FDA.CPY", "K1P01.CPY", "K1PRC.CPY", "K1W01.CPY", "K1W02.CPY", "K1W03.CPY", "K3SML.CPY", "K5SDA.CPY", "K5SDB.CPY", "KP004.CPY", "KP009.CPY", "KP010.CPY",
];

/// The programs of the suite which have WITH DEBUGGING MODE and debugging lines. These are text of the program here, as for `check` (X3.23-1985, VI-10), and
/// comments in Java: the counts are those of the same text with a space for the `D`.
const DEBUGGING: [&str; 2] = ["DB101A.CBL", "DB102A.CBL"];

/// The files of the COBOL 85 test suite against the expected results: all with
/// `COBALTITE_GOLDEN=full`, and otherwise some, as debug builds are slow.
#[test]
fn whole_cobol85_suite() {
    let step = if std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full") { 1 } else { 16 };
    let cases: Vec<(String, (bool, usize, f32, usize))> = all_expected().into_iter().step_by(step).collect();
    // On several threads, each with a backend of its own (a backend parses on the thread of its
    // own); the failures are taken in the order of the names, as before.
    let failures: Vec<String> = parallel::each(&cases, CobaltiteBackend::new, |b, (name, (valid, tokens, coverage, errors))| {
        let r = parse(b, &cobol85(name), &ParserSettings::default());
        // What Java counts as an error in a copybook which cannot be read alone is information (STR-271, HRLHLHCOMP02).
        let of = |severity| r.messages.iter().filter(|m| m.severity == severity).count();
        let is_part = PARTS.contains(&name.as_str());
        let got_errors = of(if is_part { Severity::Info } else { Severity::Error });
        let (mut tokens, mut coverage) = (*tokens, *coverage);
        if DEBUGGING.contains(&name.as_str()) {
            let is_one = |l: &str| l.as_bytes().get(6) == Some(&b'D');
            let blank = |l: &str| if is_one(l) { format!("{} {}", &l[..6], &l[7..]) } else { l.to_string() };
            assert!(r.text.lines().any(is_one), "{name}");
            let text: String = r.text.split_inclusive('\n').map(blank).collect();
            let plain = b.parse_text(name, text, &ParserSettings::default()).unwrap();
            (tokens, coverage) = (plain.metrics.tokens, plain.metrics.coverage);
            b.release(plain.parse_id);
        }
        let mut failures = Vec::new();
        if r.is_only_part != is_part || is_part && of(Severity::Error) != 0 {
            failures.push(format!("{name}: only a part {}, errors {}", r.is_only_part, of(Severity::Error)));
        }
        if r.valid_input != *valid
            || r.metrics.tokens != tokens
            || (r.metrics.coverage - coverage).abs() > 0.01
            || got_errors != *errors
        {
            failures.push(format!(
                "{name}: valid {} tokens {} coverage {} errors {}",
                r.valid_input, r.metrics.tokens, r.metrics.coverage, got_errors
            ));
        }
        check_consistency(&r);
        b.release(r.parse_id);
        failures
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn data_in_and_out_of_a_program() {
    let b = CobaltiteBackend::new();
    let text = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO INDD.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(80).
       PROCEDURE DIVISION.
       MAIN SECTION.
       P1.
           READ F.
           CALL 'SUB' USING R.
           STOP RUN.
       P2.
           DISPLAY R.
";
    let r = b.parse_text("t.cbl", text.to_string(), &ParserSettings::default()).unwrap();
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).unwrap();
    let flow = &s.flows[0];
    let of = |p: &Place| r.text.chars().skip(p.start.unwrap()).take(p.end.unwrap() - p.start.unwrap()).collect::<String>();
    let found: Vec<_> = flow
        .transfers
        .iter()
        .map(|t| {
            let store = &flow.stores[t.store];
            let node = flow.nodes[t.node].name.as_deref().unwrap();
            (node, store.kind, store.name.as_str(), t.reads, t.writes, t.reached, t.places[0].line.unwrap())
        })
        .collect();
    use cobaltite_api::StoreKind::*;
    assert_eq!(
        found,
        [
            ("P1", File, "F", true, false, true, 14),
            ("P1", Program, "SUB", true, true, true, 15),
            ("P2", Terminal, "", false, true, false, 18),
        ]
    );
    assert_eq!(flow.stores[0].detail, "INDD");
    assert!(of(flow.stores[0].place.as_ref().unwrap()).contains('F'));
    assert_eq!(of(&flow.transfers[0].places[0]), "READ F");
}

/// What is in an item by TYPE is written elsewhere, but has its own place in
/// its own record.
#[test]
fn semantics_of_types() {
    let b = CobaltiteBackend::new();
    let text = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S TYPEDEF.
           05 A PIC X(3).
              88 C VALUE 'ABC'.
       01 R.
           05 FILLER PIC X.
           05 X TYPE S.
       PROCEDURE DIVISION.
           MOVE 'ABC' TO A.
           IF C STOP RUN.
";
    let r = b.parse_text("t.cbl", text.to_string(), &ParserSettings::default()).unwrap();
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Gc, ..Default::default() }).unwrap();
    assert!(s.messages.is_empty(), "{:?}", s.messages);
    let at = |name: &str| s.definitions.iter().position(|d| d.name == name).unwrap();
    let copies: Vec<_> = s.definitions.iter().filter_map(|d| Some((d.name.as_str(), d.copy_of?))).collect();
    assert_eq!(copies, [("A OF X OF R", at("A OF S")), ("C OF A OF X OF R", at("C OF A OF S"))]);
    assert_eq!(s.definitions[at("A OF X OF R")].place, s.definitions[at("A OF S")].place);
    let rows: Vec<_> = s.layouts[0].rows.iter().map(|r| (r.name.as_str(), r.offset, r.definition)).collect();
    let expected = [
        ("S", Some(0), Some(at("S"))),
        ("A", Some(0), Some(at("A OF S"))),
        ("R", Some(0), Some(at("R"))),
        ("FILLER", Some(0), None),
        ("X", Some(1), Some(at("X OF R"))),
        ("A", Some(1), Some(at("A OF X OF R"))),
    ];
    assert_eq!(rows, expected);
}

#[test]
fn semantics_of_a_program_with_a_copybook() {
    let b = CobaltiteBackend::new();
    let dir = temp_dir("semantics");
    std::fs::write(dir.join("REC.CPY"), "           05 A PIC X(3).\n           05 B PIC S9(5) COMP-3.\n").unwrap();
    let text = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R.
           COPY REC.
           05 C PIC 9(4) COMP OCCURS 3.
       PROCEDURE DIVISION.
       MAIN.
           MOVE B TO C (1).
           MOVE C (2) TO NOWHERE.
           PERFORM MAIN.
";
    let settings = ParserSettings {
        preprocessing: true,
        copybook_paths: vec![dir.to_string_lossy().into_owned()],
        ..Default::default()
    };
    let r = b.parse_text("t.cbl", text.to_string(), &settings).unwrap();
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).unwrap();

    let rows: Vec<_> =
        s.layouts[0].rows.iter().map(|r| (r.depth, r.name.as_str(), r.offset, r.size, r.occurs)).collect();

    let flow = &s.flows[0];
    let main = &flow.nodes[0];
    assert_eq!((main.name.as_deref(), main.entry, main.reached), (Some("MAIN"), true, true));
    let of = |p: &cobaltite_api::Place| r.text.chars().skip(p.start.unwrap()).take(p.end.unwrap() - p.start.unwrap()).collect::<String>();
    assert_eq!(of(&main.place), "MAIN");
    assert!(of(&main.extent).ends_with("PERFORM MAIN."));
    assert_eq!((flow.links.len(), flow.links[0].kind), (1, cobaltite_api::FlowKind::Perform));
    assert_eq!(of(&flow.links[0].places[0]), "PERFORM MAIN");
    assert_eq!(
        rows,
        [
            (0, "R", Some(0), Some(12), None),
            (1, "A", Some(0), Some(3), None),
            (1, "B", Some(3), Some(3), None),
            (1, "C", Some(6), Some(2), Some(3)),
        ]
    );
    let source = |p: &Place| r.text.chars().skip(p.start.unwrap()).take(p.end.unwrap() - p.start.unwrap()).collect();
    let uses: Vec<(String, u32, Vec<&str>)> = s
        .uses
        .iter()
        .map(|u| {
            let names = u.definitions.iter().map(|&d| s.definitions[d].name.as_str()).collect();
            (source(&u.place), u.place.line.unwrap(), names)
        })
        .collect();
    assert_eq!(
        uses,
        [
            ("B".to_string(), 10, vec!["B OF R"]),
            ("C".to_string(), 10, vec!["C OF R"]),
            ("C".to_string(), 11, vec!["C OF R"]),
            ("NOWHERE".to_string(), 11, vec![]),
            ("MAIN".to_string(), 12, vec!["MAIN"]),
        ]
    );
    // B is defined in the copybook: no text in this file, but a place there.
    let b_def = &s.definitions[s.uses[0].definitions[0]];
    assert_eq!(b_def.place.start, b_def.place.end);
    assert_eq!(b_def.place.line, Some(2));
    assert!(b_def.place.resource.as_ref().unwrap().ends_with("REC.CPY"), "{:?}", b_def.place);
    assert!(Path::new(b_def.place.resource.as_ref().unwrap()).is_file());
    assert_eq!(b_def.layout.as_deref(), Some("offset 3, length 3"));

    let messages: Vec<_> = s.messages.iter().map(|m| (m.severity, m.line, m.text.as_str())).collect();
    assert_eq!(
        messages,
        [
            (Severity::Error, Some(11), "NOWHERE is not defined"),
            (Severity::Warning, Some(10), "B is used, but never given a value"),
        ]
    );

    b.release(r.parse_id);
    assert!(b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Directives, and statements of the preprocessor, are trees of their own in
/// the stream of tokens. They need tokens all the same.
#[test]
fn directives_and_copy_statements_have_tokens() {
    let b = CobaltiteBackend::new();
    let dir = temp_dir("tokens");
    std::fs::write(dir.join("ITEM.CPY"), "       01  ITEM PIC X.\n").unwrap();
    let eject = format!("{:<72}00101700", "001317     EJECT");
    let text = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{eject}\n           COPY ITEM.\n       PROCEDURE DIVISION.\n       P.\n           GOBACK.\n");
    for preprocessing in [false, true] {
        let settings =
            ParserSettings { preprocessing, copybook_paths: vec![dir.to_string_lossy().into_owned()], ..Default::default() };
        let r = b.parse_text("a.cbl", text.clone(), &settings).unwrap();
        assert!(r.valid_input, "{:?}", r.messages);
        // All of the text is covered, in order.
        let covered: String = r.tokens.iter().map(|t| &text[t.start..t.end]).collect();
        assert_eq!(covered, text);
        let has = |word: &str, category: &str| {
            r.tokens.iter().any(|t| &text[t.start..t.end] == word && t.categories.iter().any(|c| c == category))
        };
        assert!(has("EJECT", "directive") && has("001317", "skipped") && has("00101700", "skipped"));
        assert!(has("COPY", "keyword"), "{preprocessing}");
        assert_eq!(r.metrics.coverage, 100.0);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// "Incomplete parse" is shown where the text starts which could not be parsed,
/// not on the period after the name of the paragraph, the last token which was
/// matched, a line before.
#[test]
fn incomplete_parse_is_where_the_text_starts_which_could_not_be_parsed() {
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { format: SourceFormat::Free, ..Default::default() };
    let text = format!("{FREE_SAMPLE}THIRD-PARA.\n    ) DISPLAY \"A\".\n");
    let r = b.parse_text("bad.cbl", text, &settings).unwrap();
    assert!(!r.valid_input);
    let e = &r.messages[0];
    assert!(e.text.starts_with("Incomplete parse"), "{}", e.text);
    assert_eq!(e.token_text.as_deref(), Some(")"));
    assert_eq!((e.line, e.column), (Some(10), Some(5)));
    check_consistency(&r);
}

#[test]
fn detects_the_dialect_of_a_file() {
    let dir = temp_dir("detect");
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { format: SourceFormat::Fixed, dialect: Dialect::Mf, ..Default::default() };
    let detect = |name: &str, before: &str, data: &str| {
        let lines = [before, "IDENTIFICATION DIVISION.", "PROGRAM-ID. P.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", data, "PROCEDURE DIVISION.", "    STOP RUN."];
        let text: String = lines.iter().filter(|l| !l.is_empty()).map(|l| format!("       {l}\n")).collect();
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        b.detect_dialect(&path.to_string_lossy(), &settings).unwrap()
    };
    // The dialect of the settings does not matter.
    let d = detect("gc.cbl", "", "01 A BINARY-INT.");
    assert_eq!((d.verdict, d.syntax.as_deref(), &d.fits[..]), (DetectVerdict::Certain, Some("GC"), &[Dialect::Gc][..]));
    assert_eq!((d.title.as_deref(), d.line), (Some("GnuCOBOL"), Some(5)));
    let d = detect("ibm.cbl", "CBL TRUNC(BIN)", "01 A PIC X.");
    assert_eq!((d.verdict, &d.fits[..], d.line), (DetectVerdict::Certain, &[Dialect::Ibm][..], Some(1)));
    let d = detect("common.cbl", "", "01 A PIC X.");
    assert_eq!((d.verdict, d.fits.len(), d.why, d.configured), (DetectVerdict::Common, 0, None, Dialect::Mf));
    std::fs::remove_dir_all(&dir).ok();
}

/// The constants which Micro Focus defines itself from 9.0 on, as `__native` (the page of $IF of
/// Visual COBOL and Enterprise Developer 9.0, HRLHLHCOMP0N), count with and without preprocessing,
/// and so do the names given from outside.
#[test]
fn constants_which_micro_focus_defines() {
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                $IF __native DEFINED\n01 NATIVE-1 PIC X.\n$ELSE\n01 OTHER-1 PIC X.\n$END\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    let names = |settings: &ParserSettings| {
        let r = CobaltiteBackend::new().parse_text("p.cbl", text.to_string(), settings).unwrap();
        assert!(r.valid_input, "{:?}", r.messages);
        let data = &r.outline[0].children[1].children[0].children;
        data.iter().map(|i| i.name.clone()).collect::<Vec<_>>()
    };
    for preprocessing in [false, true] {
        let mf = ParserSettings { format: SourceFormat::Free, dialect: Dialect::Mf, preprocessing, ..Default::default() };
        assert_eq!(names(&mf), ["01 NATIVE-1"], "preprocessing {preprocessing}");
        let ibm = ParserSettings { dialect: Dialect::Ibm, ..mf.clone() };
        assert_eq!(names(&ibm), ["01 OTHER-1"], "preprocessing {preprocessing}");
        let old = ParserSettings { syntax: "MF:VC-8.0".into(), ..mf.clone() };
        assert_eq!(names(&old), ["01 OTHER-1"], "preprocessing {preprocessing}");
    }
}

/// The version of Pro*COBOL of the settings (`pro-cobol` of a cobaltite.toml) is what strict mode
/// checks the SQL for: the LOB statements came with 8.1.5 (appendix F of its Programmer's Guide,
/// F-1 to F-4). Without a version it is the latest, and without Oracle the pseudotypes are reported
/// (Table 4-6 on 4-12 of the Programmer's Guide 10.2).
#[test]
fn versions_of_pro_cobol() {
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                01 L SQL-BLOB.\n01 X PIC X(10).\nPROCEDURE DIVISION.\n    EXEC SQL LOB READ :X FROM :L INTO :X END-EXEC.\n    STOP RUN.\n";
    let warnings = |sql: SqlPrecompiler, pro_cobol: &str| {
        let settings = ParserSettings { format: SourceFormat::Free, strict: true, sql, pro_cobol: pro_cobol.into(), ..Default::default() };
        let r = CobaltiteBackend::new().parse_text("p.cbl", text.to_string(), &settings).unwrap();
        r.messages.into_iter().map(|m| m.text).collect::<Vec<_>>()
    };
    let old = warnings(SqlPrecompiler::Oracle, "8.0.5");
    assert_eq!(old.len(), 2, "{old:?}");
    assert!(old.iter().any(|w| w.starts_with("Pro*COBOL 8.0.5 does not have the LOB pseudotypes, which came with 8.1.5")), "{old:?}");
    assert!(old.iter().any(|w| w.starts_with("Pro*COBOL 8.0.5 does not have the LOB statements, which came with 8.1.5")), "{old:?}");
    assert_eq!(warnings(SqlPrecompiler::Oracle, ""), Vec::<String>::new());
    assert_eq!(warnings(SqlPrecompiler::None, ""), ["SQL-BLOB: a pseudotype of Pro*COBOL, only with its precompiler (--sql oracle)."]);
}

/// GnuCOBOL has spaces up to the next stop for a tab, in a literal too (cobc 3.2, measured), by the tab length of the settings, or by their
/// tab stops. IBM keeps it, and NetCOBOL, where "a tab as a value is the tab value itself" (J2UL-2305-03Z0, p. 583). The places are those of
/// the file. Row SRL-020 of `design/cases/source-characters.tsv`. SRL-023, a defect not corrected yet: Hitachi has spaces up to the next stop
/// of 8 columns (3021-3-602-50, pp. 741 and 863).
#[test]
fn tabs_in_literals_of_gnucobol() {
    let b = CobaltiteBackend::new();
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY \"A\tB\" C.\n    STOP RUN.\n";
    let cases: [(Dialect, u32, &[u32], &str); 7] =
        [(Dialect::Gc, 8, &[], "\"A  B\""), (Dialect::Gc, 4, &[], "\"A  B\""), (Dialect::Gc, 1, &[], "\"A B\""), (Dialect::Gc, 8, &[20], "\"A      B\""), (Dialect::Ibm, 8, &[], "\"A\tB\""), (Dialect::Fujitsu, 8, &[], "\"A\tB\""), (Dialect::Hitachi, 8, &[], "\"A\tB\"")];
    for (dialect, tab_length, tab_stops, literal) in cases {
        let settings = ParserSettings { format: SourceFormat::Free, dialect, tab_length, tab_stops: tab_stops.to_vec(), ..Default::default() };
        let r = b.parse_text("p.cbl", text.to_string(), &settings).unwrap();
        assert!(r.valid_input, "{:?}", r.messages);
        let mut nodes = Vec::new();
        walk(r.tree.as_ref().unwrap(), &mut nodes);
        let place = |name: &str| nodes.iter().find(|n| n.token.is_some() && n.name == name).map(|n| (n.start.unwrap(), n.end.unwrap()));
        let at = text.find('"').unwrap();
        assert_eq!((place(literal), place("C")), (Some((at, at + 5)), Some((at + 6, at + 7))), "{dialect:?} {tab_length} {tab_stops:?}");
    }
}

/// The tab length and tab stops of the settings with the dialect of Micro Focus, which has none of its own:
/// a tab is padded to the stops of SOURCETABSTOP from outside the source, every 8 columns without it, and
/// one column with NO-SOURCETABSTOP (HRCDRHCDIRCE of Visual COBOL 11.0). Settings which say the same are
/// taken, and the result tells that tab length, by which the columns are shown; others are refused, not
/// ignored, as by the command line. Other dialects keep theirs.
#[test]
fn micro_focus_tabs_of_the_settings_hrcdrhcdirce() {
    let b = CobaltiteBackend::new();
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n\tSTOP RUN.\n".to_string();
    let mf = |directives: &[&str], tab_length: u32, tab_stops: &[u32]| ParserSettings {
        format: SourceFormat::Free,
        dialect: Dialect::Mf,
        directives: directives.iter().map(|d| d.to_string()).collect(),
        tab_length,
        tab_stops: tab_stops.to_vec(),
        ..Default::default()
    };
    for (settings, shown) in [(mf(&[], 8, &[]), 8), (mf(&["SOURCETABSTOP\"4\""], 4, &[]), 4), (mf(&["NOSOURCETABSTOP"], 1, &[]), 1)] {
        let r = b.parse_text("p.cbl", text.clone(), &settings).unwrap();
        // With NO-SOURCETABSTOP the tab stays x"09" in the text.
        assert!(r.valid_input || shown == 1, "{:?}", r.messages);
        assert_eq!((r.tab_length, r.tab_stops.len()), (shown, 0));
    }
    for (settings, given, stops) in [
        (mf(&[], 4, &[]), "tab length 4 in the settings:", "every 8 columns"),
        (mf(&["SOURCETABSTOP\"4\""], 8, &[]), "tab length 8 in the settings:", "every 4 columns"),
        (mf(&["NOSOURCETABSTOP"], 8, &[]), "tab length 8 in the settings:", "none, with NO-SOURCETABSTOP"),
        (mf(&[], 8, &[7, 11]), "tab stops in the settings:", "every 8 columns"),
        (mf(&[], 4, &[7]), "tab length 4 and tab stops in the settings:", "every 8 columns"),
    ] {
        let why = b.parse_text("p.cbl", text.clone(), &settings).err().map(|e| e.message).unwrap_or_default();
        assert!(why.starts_with(&format!("p.cbl: {given}")) && why.contains(&format!("SOURCETABSTOP (HRCDRHCDIRCE), here {stops}")), "{why}");
    }
    let ibm = ParserSettings { format: SourceFormat::Free, tab_length: 4, tab_stops: vec![7], ..Default::default() };
    assert_eq!(b.parse_text("p.cbl", text.clone(), &ibm).unwrap().tab_length, 4);
    // By the syntax, as a project decides it (cobaltite_project::syntax_of): rules which name another one keep
    // the tab length with the dialect of Micro Focus, and rules which name that of Micro Focus refuse another
    // one with another dialect.
    let mf_with_ibm_rules = ParserSettings { rules: vec!["IBM".to_string()], ..mf(&["SOURCETABSTOP\"4\""], 8, &[7]) };
    assert_eq!(b.parse_text("p.cbl", text.clone(), &mf_with_ibm_rules).unwrap().tab_length, 8);
    let ibm_with_mf_rules = ParserSettings { rules: vec!["MF".to_string()], ..ibm };
    let why = b.parse_text("p.cbl", text, &ibm_with_mf_rules).err().map(|e| e.message).unwrap_or_default();
    assert!(why.starts_with("p.cbl: tab length 4 and tab stops in the settings:") && why.contains("here every 8 columns"), "{why}");
}

/// The batch parse reads COBOL source as check and run do: each LF ends a line, after a CR or
/// not, and a lone CR ends none; the settings say so by default. This is the reading GnuCOBOL 3.2
/// measures and the one USR002 accepts with `unguaranteed`; text given to the editor is not
/// checked for USR001 or USR002 (T0411, docs/using/input/README.md#line-endings).
#[test]
fn mixed_line_endings_usr002() {
    let settings = ParserSettings::default();
    assert_eq!((settings.line_endings.as_str(), settings.sticky_line_endings), ("13-10,10", false));
    let b = CobaltiteBackend::new();
    let text = "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. MIX.\r\n       PROCEDURE DIVISION.\r\n      * A COMMENT LINE\n           DISPLAY \"A\".\r\n      * A LONE CR\r           DISPLAY \"HIDDEN\".\r\n           DISPLAY \"B\".\n           STOP RUN.\r\n";
    let r = b.parse_text("mix.cbl", text.to_string(), &settings).unwrap();
    assert!(r.valid_input, "{:?}", r.messages);
    let chars: Vec<char> = r.text.chars().collect();
    let words: Vec<(String, u32, u32)> = r.tokens.iter().map(|t| (chars[t.start..t.end].iter().collect::<String>(), t.line, t.column)).filter(|(w, _, _)| w.chars().all(|c| c.is_ascii_alphabetic() || c == '"')).collect();
    let displays: Vec<u32> = words.iter().filter(|(w, _, _)| w == "DISPLAY").map(|(_, line, _)| *line).collect();
    assert_eq!(displays, [5, 7], "{words:?}");
    assert!(words.contains(&("STOP".to_string(), 8, 12)), "{words:?}");
    assert!(!words.iter().any(|(w, _, _)| w.contains("HIDDEN")), "{words:?}");
    check_consistency(&r);
}

/// The parse of a file, as the desktop application asks for it, decides its line endings as the command line does
/// (T0411, T0429): refused by default (USR002; USR001 for Micro Focus), nothing of it is given, only why; accepted, the
/// warning of the point is among the messages, at its place; GC reads it as GnuCOBOL 3.2 does, with the warning at
/// the lone CR with text after it (check.source.lone-cr).
#[test]
fn the_parse_of_a_file_decides_the_line_endings_usr001_usr002() {
    let dir = std::env::temp_dir().join(format!("cobaltite-backend-endings-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("MIX.cbl");
    let text = "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. MIX.\r\n       PROCEDURE DIVISION.\r\n      * A COMMENT LINE\n           DISPLAY \"A\".\r\n      * A LONE CR\r           DISPLAY \"HIDDEN\".\r\n           STOP RUN.\r\n";
    std::fs::write(&path, text).unwrap();
    let path = path.to_string_lossy().into_owned();
    let b = CobaltiteBackend::new();
    let parse = |settings: ParserSettings| b.parse(&ParseRequest { path: path.clone(), settings });
    let refused = parse(ParserSettings::default()).unwrap_err().message;
    assert!(refused.contains("MIX.cbl:4:23: a source with lines which do not all end in the same way, from here on (USR002 "), "{refused}");
    let mf = ParserSettings { dialect: Dialect::Mf, ..Default::default() };
    let refused = parse(mf.clone()).unwrap_err().message;
    assert!(refused.contains("(USR001 "), "{refused}");
    let accepted = parse(ParserSettings { unspecified_command: vec!["USR001=unguaranteed".into()], ..mf }).unwrap();
    let warnings: Vec<&Message> = accepted.messages.iter().filter(|m| m.text.starts_with("USR001 ")).collect();
    assert_eq!(warnings.len(), 1, "{:?}", accepted.messages);
    assert_eq!(warnings[0].severity, Severity::Warning);
    assert!(warnings[0].text.contains("GUID-69AC447D") && warnings[0].resource.as_deref().is_some_and(|r| r.ends_with("MIX.cbl")), "{:?}", warnings[0]);
    let gc = parse(ParserSettings { dialect: Dialect::Gc, ..Default::default() }).unwrap();
    let lone: Vec<&Message> = gc.messages.iter().filter(|m| m.text == cobaltite_semantics::line_endings::LONE_CR).collect();
    assert_eq!(lone.iter().map(|m| (m.line, m.column)).collect::<Vec<_>>(), [(Some(6), Some(18))], "{:?}", gc.messages);
    assert!(!gc.messages.iter().any(|m| m.text.starts_with("USR00")), "{:?}", gc.messages);
    // The batch of the desktop application and the program ids of analyze give nothing of a refused file, only why.
    let row = b.batch_row(&path, &ParserSettings::default());
    assert!(row.status != FileStatus::Ok && row.messages.iter().any(|m| m.severity == Severity::Error && m.text.contains("(USR002 ")), "{row:?}");
    let (ids, _) = b.top_program_ids(&IndexJob { file: path.clone(), settings: ParserSettings::default() });
    assert!(ids.unwrap_err().message.contains("(USR002 "));
    let _ = std::fs::remove_dir_all(&dir);
}

/// [MF] The policy of the settings reaches the points of the BASIS mechanism, which the preprocessing decides
/// (T0484; Dialect::with_unspecified): lines between BASIS and the first INSERT or DELETE (USR007) are an error with the
/// code by default, nothing of the program is given; with `--unspecified USR007=unguaranteed` the edit is made, with
/// the warning of the point (HRLHLHCOMP0C to 0F; VXx5lDb2L5_aJr7hhpO9UQ of Visual COBOL 12.0).
#[test]
fn basis_points_follow_the_policy_of_the_settings_usr007() {
    // Short, as the BASIS statement with the path ends in column 72.
    let dir = std::env::temp_dir().join(format!("bb{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let subject = dir.join("SUBJ.cbl");
    std::fs::write(&subject, "000100 IDENTIFICATION DIVISION.\n000200 PROGRAM-ID. SUBJ.\n000300 PROCEDURE DIVISION.\n000400     DISPLAY \"OLD\".\n000500     STOP RUN.\n").unwrap();
    let path = dir.join("EDIT.cbl");
    std::fs::write(&path, format!("       BASIS \"{}\"\n      * A COMMENT FIRST\n       DELETE 000400\n           DISPLAY \"NEW\".\n", subject.display())).unwrap();
    let path = path.to_string_lossy().into_owned();
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { dialect: Dialect::Mf, directives: vec!["P(BASIS) ENDP".into()], preprocessing: true, ..Default::default() };
    let messages = |settings: ParserSettings| match b.parse(&ParseRequest { path: path.clone(), settings }) {
        Ok(parsed) => parsed.messages.iter().map(|m| (m.severity, m.text.clone())).collect::<Vec<_>>(),
        Err(e) => vec![(Severity::Error, e.message)],
    };
    let refused = messages(settings.clone());
    assert!(refused.iter().any(|(s, t)| *s == Severity::Error && t.contains("(USR007 unspecified.source.basis-lines-before-edit")), "{refused:?}");
    let accepted = messages(ParserSettings { unspecified_command: vec!["USR007=unguaranteed".into()], ..settings });
    assert!(!accepted.iter().any(|(s, _)| *s == Severity::Error), "{accepted:?}");
    assert!(accepted.iter().any(|(s, t)| *s == Severity::Warning && t.contains("USR007 unspecified.source.basis-lines-before-edit")), "{accepted:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The text of an editor (parse_text, parse_again; preprocessing or not) is read with the reading of a lone CR of its
/// own settings, whatever the same backend parsed before in another dialect (T0429): with USR001 accepted a lone CR
/// ends a line (GUID-69AC447D), in GC it does not.
#[test]
fn the_text_of_an_editor_is_read_as_its_settings_say_usr001_guid_69ac447d() {
    let text = "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. P.\r\n      * X\r       PROCEDURE DIVISION.\r\n           DISPLAY \"U\".\r\n           STOP RUN.\r\n";
    let b = CobaltiteBackend::new();
    let display = |r: &ParseResult| {
        let chars: Vec<char> = r.text.chars().collect();
        r.tokens.iter().find(|t| chars[t.start..t.end].iter().collect::<String>() == "DISPLAY").map(|t| t.line)
    };
    for preprocessing in [false, true] {
        let gc = ParserSettings { dialect: Dialect::Gc, preprocessing, ..Default::default() };
        let mf = ParserSettings { dialect: Dialect::Mf, unspecified_command: vec!["USR001=unguaranteed".into()], preprocessing, ..Default::default() };
        for _ in 0..2 {
            assert_eq!(display(&b.parse_text("p.cbl", text.to_string(), &gc).unwrap()), Some(4), "GC: {preprocessing}");
            assert_eq!(display(&b.parse_text("p.cbl", text.to_string(), &mf).unwrap()), Some(5), "MF: {preprocessing}");
            assert_eq!(display(&b.parse_again("q.cbl", text.to_string(), &gc).unwrap()), Some(4), "GC again: {preprocessing}");
            assert_eq!(display(&b.parse_again("r.cbl", text.to_string(), &mf).unwrap()), Some(5), "MF again: {preprocessing}");
        }
    }
}

/// At a version of Micro Focus whose storage pages were not read (cobaltite_rules::storage_checked; 3.0 is not
/// known), the backend gives no offsets and lengths, in the
/// layouts and the declarations alike, and says why once, as `cobaltite layout` refuses such a version (T0415,
/// T0425). The names, the rows of the records and the clauses stay. At 8.0 to 11.0, whose
/// pages were read (10.0: orn0QZ4XgkL2ETAB_kfGIw), they are there.
#[test]
fn storage_rules_not_known_at_a_version_withhold_offsets_hrlhlhpdf40q() {
    let b = CobaltiteBackend::new();
    let text = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R.
           05 A PIC X(3).
           05 B PIC 9(4) COMP-X.
       PROCEDURE DIVISION.
           MOVE 'ABC' TO A.
           MOVE 1 TO B.
           GOBACK.
";
    let at = |syntax: &str| ParserSettings { dialect: Dialect::Mf, syntax: syntax.to_string(), ..Default::default() };
    let r = b.parse_text("t.cbl", text.to_string(), &at("MF:VC-11.0")).unwrap();

    for syntax in ["MF:VC-8.0", "MF:VC-9.0", "MF:VC-10.0", "MF:LEVEL-22", "MF:VC-11.0"] {
        let s = b.semantics(r.parse_id, &at(syntax)).unwrap();
        assert_eq!(s.storage_unknown, None, "{syntax}");
        let rows: Vec<_> = s.layouts[0].rows.iter().map(|r| (r.name.as_str(), r.offset, r.size)).collect();
        assert_eq!(rows, [("R", Some(0), Some(5)), ("A", Some(0), Some(3)), ("B", Some(3), Some(2))], "{syntax}");
        assert!(s.definitions.iter().any(|d| d.layout.as_deref() == Some("offset 3, length 2")), "{syntax}: {:?}", s.definitions);
        assert!(!s.messages.iter().any(|m| m.text.contains("storage rules")), "{syntax}: {:?}", s.messages);
        let names = b.names(r.parse_id, &at(syntax)).unwrap();
        assert!(names.definitions.iter().any(|d| d.layout.as_deref() == Some("offset 3, length 2")), "{syntax}");
        assert!(!names.messages.iter().any(|m| m.text.contains("storage rules")), "{syntax}");
    }

    let s = b.semantics(r.parse_id, &at("MF:VC-3.0")).unwrap();
    let why = s.storage_unknown.clone().expect("the storage rules of MF:VC-3.0 are not known");
    assert!(why.starts_with("The storage rules of ") && why.contains("MF:VC-2.1, MF:VC-2.2"), "{why}");
    let rows: Vec<_> = s.layouts[0].rows.iter().map(|r| (r.name.as_str(), r.offset, r.size, r.moves, r.assumed)).collect();
    assert_eq!(rows, [("R", None, None, false, false), ("A", None, None, false, false), ("B", None, None, false, false)]);
    assert!(s.layouts[0].rows[2].clauses.contains("COMP-X"), "{:?}", s.layouts[0].rows);
    assert!(s.definitions.iter().all(|d| d.layout.is_none()), "{:?}", s.definitions);
    let warned: Vec<_> = s.messages.iter().filter(|m| m.text.contains("storage rules")).collect();
    assert_eq!(warned.len(), 1, "{:?}", s.messages);
    assert_eq!((warned[0].severity, warned[0].line, warned[0].start), (Severity::Warning, None, None));
    assert_eq!(warned[0].text, format!("{why} Offsets and lengths of data items are not shown."));

    // What the language server asks for: the names alone.
    let names = b.names(r.parse_id, &at("MF:VC-3.0")).unwrap();
    assert!(names.definitions.iter().any(|d| d.name == "B OF R") && names.definitions.iter().all(|d| d.layout.is_none()));
    assert_eq!(names.messages.iter().filter(|m| m.text.contains("storage rules")).count(), 1, "{:?}", names.messages);
}

/// [MF] A class gets the data of a class in another file by WITH DATA (HRLHLHOOXT02; 11.3.2.1 of "OO Programming with Object
/// COBOL", Server Express 2.0) once, however often what its names stand for is asked; XPath and the outline show the file as
/// it is. Without the other sources the class is told.
#[test]
fn data_of_another_class_hrlhlhooxt02() {
    let dir = temp_dir("with-data");
    let class = |head: &str, item: &str, shown: &str| {
        format!(
            "CLASS-ID. {head}.\nOBJECT SECTION.\nCLASS-CONTROL.\nAccount IS CLASS \"account\"\nSavings IS CLASS \"savings\"\nBase IS CLASS \"base\".\nOBJECT.\nOBJECT-STORAGE SECTION.\n01 {item} PIC X(5).\nMETHOD-ID. \"show\".\nPROCEDURE DIVISION.\nDISPLAY {shown}\nEXIT METHOD.\nEND METHOD \"show\".\nEND OBJECT.\nEND CLASS {}.\n",
            head.split(' ').next().unwrap()
        )
    };
    std::fs::write(dir.join("Account.cbl"), class("Account DATA IS PROTECTED INHERITS FROM Base", "Item", "Item")).unwrap();
    std::fs::write(dir.join("Savings.cbl"), class("Savings INHERITS FROM Account WITH DATA", "Own", "Item Own")).unwrap();
    std::fs::write(dir.join("cobaltite.toml"), "[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let workspace = cobaltite_project::Workspace::open(&dir).unwrap();
    let file = workspace.programs().into_iter().find(|f| f.ends_with("Savings.cbl")).unwrap();
    let settings = workspace.jobs(&[file.clone()])[0].settings.clone();
    let b = CobaltiteBackend::new();
    let named = |s: &cobaltite_api::Semantics, name: &str| s.definitions.iter().filter(|d| d.name == name).map(|d| d.place.resource.clone().unwrap()).collect::<Vec<_>>();

    let alone = parse(&b, &file, &settings);
    let s = b.semantics(alone.parse_id, &settings).unwrap();
    // Not the remarks.
    let told = |s: &cobaltite_api::Semantics| s.messages.iter().map(|m| m.text.clone()).filter(|t| t.contains("not defined") || t.contains("WITH DATA")).collect::<Vec<_>>();
    assert!(told(&s).len() == 1 && told(&s)[0].contains("the class \"account\" was not found"), "{:?}", s.messages);

    b.set_class_sources(Some(workspace.class_sources()));
    let r = parse(&b, &file, &settings);
    for _ in 0..2 {
        let s = b.semantics(r.parse_id, &settings).unwrap();
        assert!(told(&s).is_empty(), "{:?}", s.messages);
        let places = named(&s, "ITEM");
        assert!(places.len() == 1 && places[0].ends_with("Account.cbl"), "{places:?}");
        assert!(named(&s, "OWN")[0].ends_with("Savings.cbl"));
    }
    let entries = |r: &ParseResult| b.query_xpath(r.parse_id, "count(//*)").unwrap().hits[0].text.clone();
    assert_eq!(entries(&r), entries(&alone));
    // What was found is stale once the other class is changed.
    let mut workspace = workspace;
    let mut found = Vec::new();
    b.index(workspace.jobs(&workspace.programs()), &mut |p| found.push(p.entry), &Default::default());
    found.into_iter().for_each(|e| workspace.add(e));
    assert_eq!(workspace.refresh(&[]).unwrap().stale, Vec::<String>::new());
    let account = file.replace("Savings.cbl", "Account.cbl");
    assert_eq!(workspace.refresh(&[account.clone()]).unwrap().stale, [account.clone(), file.clone()]);
    // What was read of the class is not used for the file which replaces it, though that is older, and nobody told the change.
    let written = |item: &str, hours: u64| {
        std::fs::write(&account, class("Account DATA IS PROTECTED INHERITS FROM Base", item, item)).unwrap();
        let time = std::time::SystemTime::now() - std::time::Duration::from_secs(hours * 3600);
        std::fs::File::options().write(true).open(&account).unwrap().set_modified(time).unwrap();
        let r = parse(&b, &file, &settings);
        told(&b.semantics(r.parse_id, &settings).unwrap())
    };
    assert_eq!(written("Item", 1), Vec::<String>::new());
    assert_eq!(written("Atem", 2), ["ITEM is not defined"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// [MF] What a unit WITH DATA depends on (11.3.2.1 and 15.2.1 of "OO Programming with Object COBOL", Server Express 2.0) does
/// not depend on what the worker has done before: classes which get data of each other, with a third one which gets data of
/// one of them, and a class two others get data of, one of them through another class.
#[test]
fn sources_of_a_class_in_any_order_11_3_2_1() {
    let dir = temp_dir("with-data-order");
    let pairs = [("Alpha", "Zed"), ("Cara", "Zed"), ("Zed", "Alpha"), ("Account", "Root"), ("Gold", "Savings"), ("Savings", "Account"), ("Zeta", "Account"), ("Root", "")];
    let control: String = pairs.iter().map(|(name, _)| format!("{name} IS CLASS \"{}\"\n", name.to_lowercase())).collect();
    for (name, other) in pairs {
        let from = if other.is_empty() { "INHERITS FROM Base".to_string() } else { format!("INHERITS FROM {other} WITH DATA") };
        let text = format!("CLASS-ID. {name} DATA IS PROTECTED {from}.\nOBJECT SECTION.\nCLASS-CONTROL.\n{control}Base IS CLASS \"base\".\nOBJECT.\nOBJECT-STORAGE SECTION.\n01 Own-{name} PIC X.\nEND OBJECT.\nEND CLASS {name}.\n");
        std::fs::write(dir.join(format!("{name}.cbl")), text).unwrap();
    }
    std::fs::write(dir.join("cobaltite.toml"), "[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let workspace = cobaltite_project::Workspace::open(&dir).unwrap();
    let jobs = workspace.jobs(&workspace.programs());
    assert_eq!(jobs.len(), pairs.len());
    let with_classes = || {
        let b = CobaltiteBackend::new();
        b.set_class_sources(Some(workspace.class_sources()));
        b
    };
    let of = |b: &CobaltiteBackend, job: &cobaltite_api::IndexJob| {
        let (unit, read) = b.graph_shared(job, &dir, &job.file, true, &[]);
        let unit = unit.unwrap();
        (unit.lines, unit.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>(), format!("{read:?}"), read)
    };
    let alone: Vec<_> = jobs.iter().map(|job| of(&with_classes(), job)).collect();
    let count = jobs.len();
    for start in 0..count {
        for is_backwards in [false, true] {
            let b = with_classes();
            for k in 0..count {
                let i = if is_backwards { (start + count - k) % count } else { (start + k) % count };
                let found = of(&b, &jobs[i]);
                assert_eq!((&found.0, &found.1, &found.2), (&alone[i].0, &alone[i].1, &alone[i].2), "{} from {start}, {is_backwards}", jobs[i].file);
            }
        }
    }
    let used = |name: &str| -> Vec<String> {
        let i = jobs.iter().position(|j| j.file.ends_with(&format!("{name}.cbl"))).unwrap();
        let stems = alone[i].3.files.iter().filter(|f| f.ends_with(".cbl")).map(|f| std::path::Path::new(f).file_stem().unwrap().to_string_lossy().into_owned());
        stems.filter(|s| s != name).collect::<std::collections::BTreeSet<_>>().into_iter().collect()
    };
    assert_eq!(used("Cara"), ["Alpha", "Zed"]);
    assert_eq!(used("Alpha"), ["Zed"]);
    assert_eq!(used("Zeta"), ["Account", "Root"]);
    assert_eq!(used("Gold"), ["Account", "Root", "Savings"]);
    assert!(used("Root").is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Conditional compilation of Micro Focus is told without preprocessing as with it: a second $ELSE is refused (HRLHLHCOMP0L), and
/// an $END without its $IF is ignored (ngz1742953186086 of the messages of Visual COBOL 12.0).
#[test]
fn conditions_are_told_without_preprocessing_hrlhlhcomp0l_ngz1742953186086() {
    let head = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n";
    let second = format!("{head}      $IF U DEFINED\n           DISPLAY \"1\".\n      $ELSE\n           DISPLAY \"2\".\n      $ELSE\n           DISPLAY \"3\".\n      $END\n           GOBACK.\n");
    let lone = format!("{head}      $END\n           GOBACK.\n");
    let b = CobaltiteBackend::new();
    for (name, source, words) in [("second", second, "a second $ELSE of one $IF"), ("lone", lone, "COBCH0650 No matching $IF - ignored")] {
        let file = std::env::temp_dir().join(format!("cobaltite-conditions-{name}-{}.cbl", std::process::id()));
        std::fs::write(&file, source).unwrap();
        for preprocessing in [false, true] {
            let r = parse(&b, &file.to_string_lossy(), &ParserSettings { preprocessing, dialect: Dialect::Mf, ..Default::default() });
            assert!(r.messages.iter().any(|m| m.text.contains(words)), "{name}, {preprocessing}: {:?}", r.messages);
        }
        std::fs::remove_file(&file).unwrap();
    }
}

/// The desktop reads with a parser of its own, which has to end a picture as that of the command line does, also in a copybook, whose
/// decimal point is not known: cobc 3.2 takes off two commas (measured: design/probes/comma-after-picture/cobc-3.2.txt), IBM keeps the
/// comma before a space and the period (Enterprise COBOL 6.4 Language Reference, p. 794), Micro Focus does not (HRLHLHCLANU904).
#[test]
fn a_comma_ends_a_picture_hrlhlhclanu904() {
    let entries = "01 A PIC 99, VALUE 5.\n01 B PIC 9,999,, VALUE ZERO.\n01 C PIC 99, .\n";
    let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{entries}PROCEDURE DIVISION.\n    STOP RUN.\n");
    for (dialect, expected) in [(Dialect::Gc, ["99", "9,999", "99"]), (Dialect::Ibm, ["99", "9,999,", "99,"]), (Dialect::Mf, ["99", "9,999,", "99"])] {
        let settings = ParserSettings { format: SourceFormat::Free, preprocessing: false, dialect, ..Default::default() };
        for (file, text) in [("m.cbl", program.as_str()), ("m.cpy", entries)] {
            let r = CobaltiteBackend::new().parse_text(file, text.to_string(), &settings).unwrap();
            assert!(r.valid_input, "{dialect:?} {file}: {:?}", r.messages);
            let mut nodes = Vec::new();
            walk(r.tree.as_ref().unwrap(), &mut nodes);
            let pictures: Vec<String> = nodes.iter().filter(|n| n.name == "pictureString").map(|n| n.children.iter().map(|c| c.name.as_str()).collect()).collect();
            assert_eq!(pictures, expected, "{dialect:?} {file}");
        }
    }
}

/// STR-270, 272, 273 (HRLHLHCOMP02): what the desktop application gets of a copybook which cannot be read alone, with copybooks read and
/// without: information, and no error in the status of the file. A source and a copybook with a source unit have the error.
#[test]
fn a_copybook_which_is_a_part_is_no_error_hrlhlhcomp02() {
    let folder = std::env::temp_dir().join(format!("cobaltite-part-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("copy")).unwrap();
    std::fs::create_dir_all(folder.join("src")).unwrap();
    let part = "PIC X(20).\n";
    for (file, text, is_part) in [("src/N.cpy", part, true), ("copy/N.cbl", part, true), ("src/N.cbl", part, false), ("src/W.cpy", "PROGRAM-ID. W.\n)( IS NOT COBOL.\n", false)] {
        let path = folder.join(file);
        std::fs::write(&path, text).unwrap();
        for preprocessing in [true, false] {
            let settings = ParserSettings { format: SourceFormat::Free, dialect: Dialect::Mf, preprocessing, copybook_paths: vec![folder.join("copy").to_string_lossy().into_owned()], ..Default::default() };
            let r = parse(&CobaltiteBackend::new(), &path.to_string_lossy(), &settings);
            let [one] = &r.messages[..] else { panic!("{file} {preprocessing}: {:?}", r.messages) };
            let (severity, status) = if is_part { (Severity::Info, (FileStatus::Ok, 0, 0)) } else { (Severity::Error, (FileStatus::Error, 1, 0)) };
            assert_eq!((one.severity, r.valid_input, r.is_only_part, r.status()), (severity, false, is_part, status), "{file} {preprocessing}: {one:?}");
            assert!(one.text.starts_with(if is_part { "this copybook cannot be read alone: " } else { "Incomplete parse." }), "{}", one.text);
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// MIF-093 (HRLHLHCOMP0N): the desktop application and the editor read what a file needs of others as the file, as on one platform: the class whose data it gets, and
/// the programs which the index has. No item has two descriptions, and what was not read is told. The index of `find` and `export`, which tells no refusal, has all branches.
#[test]
fn further_sources_are_read_as_the_file_which_needs_them_hrlhlhcomp0n() {
    let dir = temp_dir("platform-further");
    let class = |head: &str, entry: &str, shown: &str| {
        let name = head.split(' ').next().unwrap();
        format!("CLASS-ID. {head}.\nOBJECT SECTION.\nCLASS-CONTROL.\nAccount IS CLASS \"account\"\nSavings IS CLASS \"savings\"\nBase IS CLASS \"base\".\nOBJECT.\nOBJECT-STORAGE SECTION.\n{entry}\nMETHOD-ID. \"show\".\nPROCEDURE DIVISION.\nDISPLAY {shown}\nEXIT METHOD.\nEND METHOD \"show\".\nEND OBJECT.\nEND CLASS {name}.\n")
    };
    let branches = |name: &str| format!(">>IF __unix DEFINED\n01 {name} PIC X.\n>>ELSE\n01 {name} PIC X(5).\n>>END-IF");
    std::fs::write(dir.join("Account.cbl"), class("Account DATA IS PROTECTED INHERITS FROM Base", &branches("Item"), "\"a\"")).unwrap();
    std::fs::write(dir.join("Savings.cbl"), class("Savings INHERITS FROM Account WITH DATA", "01 Own PIC X.", "Item")).unwrap();
    std::fs::write(dir.join("Sub.cbl"), format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n{}\nPROCEDURE DIVISION USING P.\n>>IF __unix DEFINED\nCALL \"U\".\n>>ELSE\nCALL \"W\".\n>>END-IF\nGOBACK.\n", branches("P"))).unwrap();
    std::fs::write(dir.join("cobaltite.toml"), "[source]\nformat = \"free\"\ndialect = \"mf\"\n").unwrap();
    let workspace = cobaltite_project::Workspace::open(&dir).unwrap();
    let file = |name: &str| workspace.programs().into_iter().find(|f| f.ends_with(name)).unwrap();
    let note = "; read as on UNIX: the branch for Windows was not checked";
    let settings = workspace.jobs(&[file("Savings.cbl")])[0].settings.clone();
    let b = CobaltiteBackend::new().with_index_of(cobaltite_backend::Platforms::One);
    b.set_class_sources(Some(workspace.class_sources()));
    let r = parse(&b, &file("Savings.cbl"), &settings);
    let texts: Vec<String> = b.semantics(r.parse_id, &settings).unwrap().messages.iter().map(|m| m.text.clone()).collect();
    assert!(!texts.iter().any(|t| t.contains("ambiguous")) && texts.iter().filter(|t| t.contains("SAVINGS inherits from ACCOUNT WITH DATA, for which ") && t.ends_with(note)).count() == 1, "{texts:?}");
    for (platforms, called, is_one) in [(cobaltite_backend::Platforms::One, &["U"][..], true), (cobaltite_backend::Platforms::All, &["U", "W"], false)] {
        let b = CobaltiteBackend::new().with_index_of(platforms);
        b.set_class_sources(Some(workspace.class_sources()));
        let mut found = Vec::new();
        b.index(workspace.jobs(&workspace.programs()), &mut |p| found.push(p.entry), &Default::default());
        let of = |name: &str| found.iter().find(|e| e.row.file.ends_with(name)).unwrap();
        let sub: Vec<&str> = of("Sub.cbl").names.iter().map(|m| m.text.as_str()).collect();
        assert_eq!(sub.iter().any(|t| t.contains("P is ambiguous")), !is_one, "{platforms:?}: {sub:?}");
        assert_eq!(sub.iter().filter(|t| t.contains(">>IF __unix DEFINED") && t.ends_with(note)).count() > 0, is_one, "{platforms:?}: {sub:?}");
        assert_eq!(of("Savings.cbl").names.iter().any(|m| m.text.contains("ambiguous")), !is_one, "{platforms:?}");
        let mut calls: Vec<String> = of("Sub.cbl").calls.iter().flat_map(|c| c.programs.clone()).collect();
        calls.sort();
        assert_eq!(calls, called, "{platforms:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
