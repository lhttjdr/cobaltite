//! Syntax of Micro Focus which the grammar did not have (kind C of the audit
//! against the manual of Visual COBOL 8.0): it parses, Micro Focus has it, and
//! dialects which do not have it object.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Arc<Grammars> = Arc::new(cobaltite_grammars::build_grammars().0);
}

const SAMPLES: [(&str, &str); 10] = [
    ("literals", include_str!("micro_focus/literals.cbl")),
    ("objects", include_str!("micro_focus/objects.cbl")),
    ("divisions", include_str!("micro_focus/divisions.cbl")),
    ("usages", include_str!("micro_focus/usages.cbl")),
    ("headers", include_str!("micro_focus/headers.cbl")),
    ("conditions", include_str!("micro_focus/conditions.cbl")),
    ("statements_a_j", include_str!("micro_focus/statements_a_j.cbl")),
    ("statements_m_z", include_str!("micro_focus/statements_m_z.cbl")),
    ("xml", include_str!("micro_focus/xml.cbl")),
    ("collections", include_str!("micro_focus/collections.cbl")),
];

fn config(dialect: &str, format: SourceFormat) -> ParserConfig {
    let dialect = Some(Dialect::from_name(dialect).unwrap());
    ParserConfig { format, strict: dialect, dialect, ..Default::default() }
}

/// `config` on Windows, where the default COPYEXT takes the upper case copybooks of these
/// tests, names matching without case (HRCDRHCDIR27).
fn config_on_windows(dialect: &str, format: SourceFormat) -> ParserConfig {
    let base = config(dialect, format);
    let set = base.dialect.map(|d| Dialect { platform: Some(cobaltite_grammars::dialects::Platform::Windows), ..d });
    ParserConfig { strict: set, dialect: set, ..base }
}

fn parse(source: &str, config: ParserConfig) -> ParseResults {
    GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source))
}

/// Text which was skipped, as it did not fit the grammar.
fn skipped(tree: &Rc<Tree>, out: &mut Vec<String>) {
    if (tree.is_water() || tree.is_node_named("unknown") || tree.is_node_named("water")) && !tree.program_text().trim().is_empty() {
        out.push(tree.program_text().trim().to_string());
        return;
    }
    for c in tree.children() {
        skipped(&c, out);
    }
}

/// What is wrong with the results, if anything.
fn complaints(r: &ParseResults) -> Vec<String> {
    let mut out: Vec<String> = r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).collect();
    if !r.valid {
        out.push("not valid".into());
    }
    if let Some(t) = &r.tree {
        let mut s = Vec::new();
        skipped(t, &mut s);
        out.extend(s.iter().map(|s| format!("skipped: {s}")));
    }
    out
}

fn count(tree: &Rc<Tree>, name: &str) -> usize {
    usize::from(tree.is_node_named(name)) + tree.children().iter().map(|c| count(c, name)).sum::<usize>()
}

#[test]
fn micro_focus_has_it() {
    for (name, source) in SAMPLES {
        let r = parse(source, config("MF", SourceFormat::FREE));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn others_do_not() {
    for (name, source) in SAMPLES {
        for dialect in ["IBM", "GC"] {
            let r = parse(source, config(dialect, SourceFormat::FREE));
            assert!(r.valid, "{name} {dialect}: {:?}", r.errors);
            assert!(!r.warnings.is_empty(), "{name} {dialect}");
        }
    }
}

/// What the parts are taken for.
#[test]
fn trees() {
    let tree = |name: &str| {
        let source = SAMPLES.iter().find(|s| s.0 == name).unwrap().1;
        parse(source, config("MF", SourceFormat::FREE)).tree.unwrap()
    };
    let expect = |name: &str, counts: &[(&str, usize)]| {
        let t = tree(name);
        for (node, n) in counts {
            assert_eq!(count(&t, node), *n, "{name}: {node}");
        }
    };
    expect("literals", &[("dbcsStringLiteral", 3)]);
    expect("objects", &[("objectView", 5), ("delegateCombination", 3)]);
    expect("conditions", &[("defaultValue", 1)]);
    expect(
        "statements_a_j",
        &[
            ("acceptScreenFormat", 5),
            ("acceptFromMnemonic", 0),
            ("onOverflow", 1),
            ("onException", 1),
            ("language", 2),
            ("continuationOfStatement", 0),
        ],
    );
    expect(
        "statements_m_z",
        &[("startThread", 3), ("createStatement", 2), ("resetCollectionStatement", 1), ("resetTraceStatement", 1), ("varyingThrough", 3)],
    );
    expect(
        "xml",
        &[("xdFileDescriptionEntry", 3), ("xmlStream", 3), ("documentTypeClause", 1), ("checkValidityClause", 1), ("invokedAs", 1)],
    );
    expect("usages", &[("usageClause", 7)]);
    expect(
        "collections",
        &[
            ("createStatement", 3),
            ("writeStatement", 2),
            ("readStatement", 1),
            ("rewriteStatement", 2),
            ("deleteStatement", 2),
            ("resetCollectionStatement", 1),
        ],
    );
    // COUNT IN is no usage.
    expect("xml", &[("usageClause", 1)]);
}

/// MFCOMMENT, on by default: `*` in the sequence area makes a comment line.
#[test]
fn comments_by_sequence_numbers() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n*A COMMENT WHICH STARTS IN COLUMN ONE\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    assert_eq!(complaints(&parse(source, config("MF", SourceFormat::FIXED))), Vec::<String>::new());
    assert!(!complaints(&parse(source, config("GC", SourceFormat::FIXED))).is_empty());
}

/// With NOMFCOMMENT `*` in the first column is part of the sequence number; `$SET` can turn it
/// off and on anywhere, and DIALECT"ANS85" turns it off (HRCDRHCDIR4F, HRCDRHCDIRB0).
#[test]
fn comments_by_sequence_numbers_set() {
    let source = |set: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{set}*00010     STOP RUN.\n           STOP RUN.\n"
        )
    };
    let stops = |set: &str| {
        let r = parse(&source(set), config("MF", SourceFormat::FIXED));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{set}");
        count(r.tree.as_ref().unwrap(), "stopStatement")
    };
    assert_eq!(stops(""), 1);
    assert_eq!(stops("      $SET NOMFCOMMENT\n"), 2);
    assert_eq!(stops("      $SET NO-MF-COMMENT\n"), 2);
    assert_eq!(stops("      $SET NOMFCOMMENT\n      $SET MFCOMMENT\n"), 1);
    assert_eq!(stops("      $SET CONSTANT NOMFCOMMENT \"X\"\n"), 1);
    assert_eq!(stops("      $SET DIALECT\"ANS85\"\n"), 2);
    assert_eq!(stops("      $SET DIALECT\"ANS85\" DIALECT\"MF\"\n"), 1);
    // The names of Visual COBOL 11.0.
    assert_eq!(stops("      $SET NOALTCOMMENT\n"), 2);
    assert_eq!(stops("      $SET DIALECT\"ANS85\" DIALECT\"ROCKET\"\n"), 1);
}

/// A control character below the space in the first column makes a comment line too, as `*` does
/// (HRLHLHINTR01U905 and HRLHLHCPRO01U979 of Visual COBOL 8.0, lrintr of Net Express 3.1). A tab
/// is one where NO-SOURCETABSTOP keeps it as one character; with SOURCETABSTOP, the default, it is
/// spaces up to its stop before the first column is looked at, so the line is program text
/// (HRCDRHCDIRCE). No page tells that order in so many words; the evidence is indirect. "Building
/// the project" of Upgrading to Visual COBOL for Visual Studio 10.0 (Upgrading_to_VC_for_VS_100.pdf,
/// p. 15; the same text in Cumulative Changes from Net Express to Visual COBOL for Visual Studio 10.0,
/// Cumulative_changes_NX_to_VC_for_VS.pdf, pp. 148-149; its HTML page is GUID-66D06BD6): "while a
/// COBOL tab is eight characters long, the IDE's tab is four characters long, and lines of code might
/// be starting in the sequence number and indicator areas section (columns one to seven) of the
/// program instead of from column eight", fixed by SOURCETABSTOP(n), "the number of space characters
/// by which to expand tab characters during compilation". So where code lands among the areas is
/// decided by the tabs as expanded. GUID-52F3D647 of Visual COBOL 3.0 for Eclipse, in Japanese, says
/// the same and advises SOURCETABSTOP"8"; rhcdirce of Net Express 5.1 WP1, which expands tabs "when
/// it is parsed by the checker", is reported, not in reference/. Checked
/// and silent on it: HRLHLHINTR01U903, HRLHLHINTR01U904, HRLHLHINTR01U906, HRLHLHINTR01U907,
/// HRLHLHINTR01U008, HRLHLHINTR01U999, HRLHLHCPRO01U065, HRLHLHCPRO01U066, HRLHLHCPRO01U070,
/// HRLHLHCPRO01U981, HRLHLHCPRO01U989, MFCOMMENT (HRCDRHCDIR4F), SEQCHK (HRCDRHCDIR5W), RESEQ (HRCDRHCDIR5O),
/// SOURCEFORMAT (HRCDRHCDIR63), and the compatibility guides of Server Express 4.0 SP2.
#[test]
fn control_characters_by_sequence_numbers() {
    let source = |first: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{first}00010     STOP RUN.\n           STOP RUN.\n")
    };
    let stops = |first: &str| {
        let r = parse(&source(first), config("MF", SourceFormat::FIXED));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{first:?}");
        count(r.tree.as_ref().unwrap(), "stopStatement")
    };
    assert_eq!(stops("\x0C"), 1);
    assert_eq!(stops("\x01"), 1);
    assert_eq!(stops(" "), 2);

    // A tab at the start: up to column 9 with SOURCETABSTOP"8", the default, so STOP RUN in
    // area B; with NO-SOURCETABSTOP a control character in column 1, so a comment line.
    let program = |set: &str| {
        format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n\t     STOP RUN.\n           STOP RUN.\n")
    };
    let tab_stops = |set: &str, config: ParserConfig| {
        let r = parse(&program(set), config);
        assert!(r.valid, "{set:?}: {:?}", r.errors);
        assert!(r.warnings.is_empty(), "{set:?}: {:?}", r.warnings);
        count(r.tree.as_ref().unwrap(), "stopStatement")
    };
    let mf = || config("MF", SourceFormat::FIXED);
    assert_eq!(tab_stops("", mf()), 2);
    assert_eq!(tab_stops("", ParserConfig { executing: true, ..mf() }), 2);
    assert_eq!(tab_stops("      $SET SOURCETABSTOP\"4\"\n", mf()), 2);
    assert_eq!(tab_stops("      $SET NOSOURCETABSTOP\n", mf()), 1);
    assert_eq!(tab_stops("      $SET NO-SOURCETABSTOP\n", ParserConfig { executing: true, ..mf() }), 1);
    // Without MFCOMMENT the first column is the sequence number area, whatever is in it.
    assert_eq!(tab_stops("      $SET NOMFCOMMENT\n", mf()), 2);
    // Other dialects read the line as before: their tabs are not put to stops by SOURCETABSTOP,
    // and a control character in the first column is no comment.
    for dialect in ["IBM", "GC"] {
        let r = parse(&program(""), config(dialect, SourceFormat::FIXED));
        assert!(r.warnings.iter().all(|w| !w.text.contains("tab")), "{dialect}: {:?}", r.warnings);
    }
}

/// `$REGION` and `$END-REGION`, nested, only for the IDE.
#[test]
fn regions() {
    let source = include_str!("micro_focus/regions.cbl");
    assert_eq!(complaints(&parse(source, config("MF", SourceFormat::FIXED))), Vec::<String>::new());
}

/// The entries of the data division which a COPY statement gives, with the problems. Free format.
fn copied(name: &str, book: &str, copy: &str, dialect: &str) -> (Vec<String>, Vec<String>) {
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{copy}\nPROCEDURE DIVISION.\n    STOP RUN.\n");
    copied_into(name, book, &source, dialect)
}

/// As [`copied`], with the COPY statement where `source` has it.
fn copied_into(name: &str, book: &str, source: &str, dialect: &str) -> (Vec<String>, Vec<String>) {
    let r = parsed_with(name, book, source, dialect);
    fn walk(t: &Rc<Tree>, out: &mut Vec<String>) {
        if t.is_node_named("dataDescriptionEntry") {
            out.push(t.program_text().split_whitespace().collect::<Vec<_>>().join(" "));
        }
        t.children().iter().for_each(|c| walk(c, out));
    }
    let mut out = Vec::new();
    walk(r.tree.as_ref().unwrap(), &mut out);
    (out, r.preprocessing_problems)
}

/// `source` in free format, with `book` as its copybook BOOK.
fn parsed_with(name: &str, book: &str, source: &str, dialect: &str) -> ParseResults {
    let dir = std::env::temp_dir().join(format!("cobaltite-micro-focus-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("BOOK.CPY"), book).unwrap();
    let paths: Vec<PathBuf> = vec![dir.clone()];
    // The copybook is BOOK.CPY: on Windows, where names match without case, the default COPYEXT
    // there takes it (HRCDRHCDIR27).
    let base = config(dialect, SourceFormat::FREE);
    let settings = if dialect == "MF" {
        let mf = base.dialect.map(|d| Dialect { platform: Some(cobaltite_grammars::dialects::Platform::Windows), ..d });
        ParserConfig { preprocessing: true, copybook_paths: paths, strict: mf, dialect: mf, ..base }
    } else {
        ParserConfig { preprocessing: true, copybook_paths: paths, ..base }
    };
    let r = parse(&source, settings);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(r.valid, "{:?}", r.errors);
    r
}

/// Format 2 of COPY (HRLHLHCOMP02 of Visual COBOL 11.0, the syntax of Hitachi): PREFIXING and
/// SUFFIXING put their words before and after the names after a level number but FILLER, after
/// REDEFINES but in an entry of level 01, and the names and qualifiers after RENAMES, and in OCCURS
/// the index names and the names after KEY IS. Not compared with the compiler.
#[test]
fn copy_prefixing() {
    let book = "01 REC.\n  05 A PIC X.\n  05 B REDEFINES A PIC X.\n  05 FILLER PIC X.\n  05 PIC X.\n  05 T OCCURS 3 ASCENDING KEY IS K INDEXED BY I J.\n    10 K PIC 9.\n\
                01 ALSO1 REDEFINES REC PIC X(9).\n66 R RENAMES A THRU B.\n88 C VALUE 'X'.\n";
    let (entries, problems) = copied("prefixing", book, "COPY BOOK PREFIXING ZZ SUFFIXING Y.", "MF");
    assert_eq!(problems, [""; 0]);
    assert_eq!(
        entries,
        [
            "01 ZZRECY.",
            "05 ZZAY PIC X.",
            "05 ZZBY REDEFINES ZZAY PIC X.",
            "05 FILLER PIC X.",
            "05 PIC X.",
            "05 ZZTY OCCURS 3 ASCENDING KEY IS ZZKY INDEXED BY ZZIY ZZJY.",
            "10 ZZKY PIC 9.",
            "01 ZZALSO1Y REDEFINES REC PIC X(9).",
            "66 ZZRY RENAMES ZZAY THRU ZZBY.",
            "88 ZZCY VALUE 'X'.",
        ]
    );
    let (entries, _) = copied("prefix-only", "01 REC PIC X.\n", "COPY BOOK PREFIXING NEW.", "MF");
    assert_eq!(entries, ["01 NEWREC PIC X."]);
    // The page also names address names, which are Hitachi's, defined by the ADDRESSED clause (3021-3-605-60, 15.2.1,
    // p. 308), which Micro Focus does not have: a copybook with ADDRESS OF, which names a data item, is copied, and the
    // references in it are not changed.
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE POINTER.\n\
                  LINKAGE SECTION.\n01 Q PIC X.\nPROCEDURE DIVISION.\nCOPY BOOK PREFIXING ZZ.\n    STOP RUN.\n";
    let (entries, problems) = copied_into("address", "    SET ADDRESS OF Q TO P\n", source, "MF");
    assert_eq!(problems, [""; 0]);
    assert_eq!(entries, ["01 P USAGE POINTER.", "01 Q PIC X."]);
}

/// Formats 2 to 4 of COPY have no dialect icon (HRLHLHCOMP02 of Visual COBOL 7.0, in English, and
/// 11.0), so they are there where PREFIXING, SUFFIXING, JOINING and DISJOINING are reserved: MF13
/// in the tables of Visual COBOL 3.0 to 11.0 (HRLHLHARES01U005), in none of 2.1 to 2.3, and not
/// with NOMF, which DIALECT"OSVS" sets (HRCDRHCDIRB0).
#[test]
fn copy_formats_need_their_words() {
    let problems = |set: &str, dialect: &str, copy: &str| -> Vec<String> {
        let dir = std::env::temp_dir().join(format!("cobaltite-micro-focus-formats-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("BOOK.CPY"), "01 A-REC PIC X.\n").unwrap();
        let source = format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{copy}\nPROCEDURE DIVISION.\n    STOP RUN.\n");
        let paths: Vec<PathBuf> = vec![dir.clone()];
        let r = parse(&source, ParserConfig { preprocessing: true, copybook_paths: paths, ..config_on_windows(dialect, SourceFormat::FREE) });
        let _ = std::fs::remove_dir_all(&dir);
        r.preprocessing_problems
    };
    let formats = ["COPY BOOK PREFIXING ZZ.", "COPY BOOK SUFFIXING ZZ.", "COPY BOOK JOINING ZZ AS PREFIX.", "COPY BOOK DISJOINING A JOINING ZZ AS PREFIX."];
    for copy in formats {
        for (set, dialect) in [("", "MF"), ("$SET MF\"13\"\n", "MF"), ("", "MF:VC-3.0"), ("", "MF:VC-9.0")] {
            assert_eq!(problems(set, dialect, copy), [""; 0], "{set} {dialect} {copy}");
        }
    }
    let title = "Micro Focus Visual COBOL and Enterprise Developer 12.0 (MFLEVEL 24)";
    assert_eq!(
        problems("$SET MF\"12\"\n", "MF", formats[0]),
        [format!("COPY BOOK: PREFIXING is no reserved word of {title} with MF\"12\", so COPY cannot have it")]
    );
    assert_eq!(problems("$SET NOMF\n", "MF", formats[1]), [format!("COPY BOOK: SUFFIXING is no reserved word of {title} with NOMF, so COPY cannot have it")]);
    let osvs = problems("$SET DIALECT\"OSVS\" SOURCEFORMAT\"FREE\"\n", "MF", formats[2]);
    assert!(osvs.len() == 1 && osvs[0].starts_with("COPY BOOK: JOINING is no reserved word of "), "{osvs:?}");
    for dialect in ["MF:VC-2.1", "MF:VC-2.3", "MF:NE-5.1"] {
        let found = problems("", dialect, formats[3]);
        assert!(found.len() == 1 && found[0].starts_with("COPY BOOK: DISJOINING is no reserved word of "), "{dialect} {found:?}");
    }
}

/// TRUNCCOPY cuts the names of copybooks to its length (HRCDRHCDIR9A), and the mainframe dialects
/// set TRUNCCOPY"8" (HRCDRHCDIRB0 and on). The page does not tell whether a literal, which can have
/// a folder and an extension, is cut, so a longer one is refused.
#[test]
fn copy_names_cut() {
    let found = |set: &str, copy: &str| -> (Vec<String>, Vec<String>) {
        let dir = std::env::temp_dir().join(format!("cobaltite-micro-focus-trunccopy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("LONGNAME.CPY"), "01 A PIC X.\n").unwrap();
        let source = format!(
            "{set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{copy}\nPROCEDURE DIVISION.\n    STOP RUN.\n"
        );
        let paths: Vec<PathBuf> = vec![dir.clone()];
        let r = parse(&source, ParserConfig { preprocessing: true, copybook_paths: paths, ..config_on_windows("MF", SourceFormat::FREE) });
        let _ = std::fs::remove_dir_all(&dir);
        let mut out = Vec::new();
        fn walk(t: &Rc<Tree>, out: &mut Vec<String>) {
            if t.is_node_named("dataDescriptionEntry") {
                out.push(t.program_text().split_whitespace().collect::<Vec<_>>().join(" "));
            }
            t.children().iter().for_each(|c| walk(c, out));
        }
        walk(r.tree.as_ref().unwrap(), &mut out);
        (out, r.preprocessing_problems)
    };
    let a = ["01 A PIC X."];
    assert_eq!(found("$SET TRUNCCOPY\"8\"", "COPY LONGNAMEBOOK."), (a.map(String::from).to_vec(), vec![]));
    assert_eq!(found("$SET DIALECT\"OSVS\" SOURCEFORMAT\"FREE\"", "COPY LONGNAMEBOOK.").0, a);
    assert_eq!(found("$SET TRUNCCOPY\"8\"", "COPY \"LONGNAME\".").0, a);
    // Not cut without it, or after NOTRUNCCOPY.
    assert_eq!(found("", "COPY LONGNAMEBOOK.").1, ["Missing copybook LONGNAMEBOOK"]);
    assert_eq!(found("$SET DIALECT\"OSVS\" SOURCEFORMAT\"FREE\" NOTRUNCCOPY", "COPY LONGNAMEBOOK.").1, ["Missing copybook LONGNAMEBOOK; tried with the extensions of COPYEXT\"CPY,CBL\", which DIALECT can set too"]);
    assert_eq!(found("$SET TRUNCCOPY\"9\"", "COPY LONGNAMEBOOK.").1, ["Missing copybook LONGNAMEB"]);
    assert_eq!(
        found("$SET TRUNCCOPY\"8\"", "COPY \"LONGNAMEBOOK\".").1,
        ["not supported: COPY \"LONGNAMEBOOK\" with TRUNCCOPY, as the manual does not tell whether a literal, with its folder and extension, is cut"]
    );
}

/// Format 3 of COPY (HRLHLHCOMP02): JOINING without DISJOINING puts the word and a hyphen before
/// the names after a level number and after REDEFINES but in an entry of level 01, or after them.
#[test]
fn copy_joining_names() {
    let book = "01 REC.\n  05 A PIC X.\n  05 B REDEFINES A PIC X.\n01 ALSO1 REDEFINES REC PIC X.\n";
    let (entries, problems) = copied("joining", book, "COPY BOOK JOINING NEW AS PREFIX.", "MF");
    assert_eq!(problems, [""; 0]);
    assert_eq!(entries, ["01 NEW-REC.", "05 NEW-A PIC X.", "05 NEW-B REDEFINES NEW-A PIC X.", "01 NEW-ALSO1 REDEFINES REC PIC X."]);
    let (entries, _) = copied("joining-suffix", book, "COPY BOOK JOINING NEW AS SUFFIX.", "MF");
    assert_eq!(entries, ["01 REC-NEW.", "05 A-NEW PIC X.", "05 B-NEW REDEFINES A-NEW PIC X.", "01 ALSO1-NEW REDEFINES REC PIC X."]);
    // Fujitsu has it only for the descriptors of XMDLIB and XFDLIB.
    let (entries, problems) = copied("joining-fujitsu", book, "COPY BOOK JOINING NEW AS PREFIX.", "FUJITSU");
    assert!(entries.is_empty());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("not supported: the names of COPY BOOK, as Fujitsu NetCOBOL"), "{problems:?}");
    // AS is not underlined (GUID-76466D08).
    let (entries, problems) = copied("joining-without-as", book, "COPY BOOK JOINING NEW PREFIX.", "MF");
    assert_eq!(problems, [""; 0]);
    assert_eq!(entries, ["01 NEW-REC.", "05 NEW-A PIC X.", "05 NEW-B REDEFINES NEW-A PIC X.", "01 NEW-ALSO1 REDEFINES REC PIC X."]);
}

/// A screen item has USAGE DISPLAY or DISPLAY-1 (HRLHLHPDF50V). Other usages, and words
/// which no clause takes, are not taken for usages of Micro Focus.
#[test]
fn usages_of_screen_items() {
    let source = include_str!("micro_focus/screens.cbl");
    let r = parse(source, config("MF", SourceFormat::FREE));
    assert!(r.valid, "{:?}", r.errors);
    let words: Vec<String> = r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect();
    // PROTECTED and BACK are phrases of ACCEPT and DISPLAY, which no screen item has (HRLHLHPDF501).
    assert_eq!(words, ["USAGE", "AUTOTERMINATE", "PROTECTED", "LEFT", "BACK"]);
    let tree = r.tree.unwrap();
    // LEFT is still taken for one, with the warning above.
    assert_eq!(count(&tree, "usageClause"), 5);
    assert_eq!(count(&tree, "screenEntryPhrase"), 3);
}

/// Words which Micro Focus does not reserve (`words/mf`, from HRLHLHARES01U005), though other
/// dialects start statements with them, are names of paragraphs and sections as well.
#[test]
fn verbs_of_others_as_procedure_names() {
    for word in ["ERASE", "EXAMINE", "NOTE", "SERVICE", "TRANSFORM", "INITIALISE"] {
        let paragraph = format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nPROCEDURE DIVISION.\nMAIN.\nPERFORM {word}.\nSTOP RUN.\n{word}.\nDISPLAY 'A'.\n");
        let r = parse(&paragraph, config("MF", SourceFormat::FREE));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{word}");
        assert_eq!(count(r.tree.as_ref().unwrap(), "paragraphName"), 2, "{word}");
        let section = format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nPROCEDURE DIVISION.\nMAIN SECTION.\nGO TO {word}.\n{word} SECTION.\nSTOP RUN.\n");
        assert_eq!(complaints(&parse(&section, config("MF", SourceFormat::FREE))), Vec::<String>::new(), "{word}");
    }
}

/// `INITIALIZE ... TO DEFAULT` came with Net Express 4.0, level 12: the INITIALIZE of Net Express
/// 3.0 and 3.1, Object COBOL 4.1 and Server Express 2.0 (lrpdf9.htm) has no DEFAULT. Below level
/// 11, which reserves it, DEFAULT can be the name of an item.
#[test]
fn default_in_initialize() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 G.\n 05 DEFAULT PIC X.\n\
                  PROCEDURE DIVISION.\nINITIALIZE DEFAULT OF G.\nSTOP RUN.\n";
    let r = parse(source, config("MF:LEVEL-10", SourceFormat::FREE));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(count(r.tree.as_ref().unwrap(), "toDefault"), 0);
    let phrase = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 G PIC X.\n\
                  PROCEDURE DIVISION.\nINITIALIZE G TO DEFAULT.\nSTOP RUN.\n";
    assert_eq!(complaints(&parse(phrase, config("MF:LEVEL-12", SourceFormat::FREE))), Vec::<String>::new());
    assert!(complaints(&parse(phrase, config("MF:LEVEL-11", SourceFormat::FREE)))[0].contains("which came with 12"));
}

/// Null-terminated literals, `Z"string"` (lhclan of Server Express 5.1, Net Express 5.0 WS3 and
/// 6.0; HRLHLHCLANU014F001), are used from Server Express 2.0, level 11, on (prenvi, opfwcm), and
/// not in the books of Object COBOL 4.1, level 10.
#[test]
fn null_terminated_literals() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 S PIC X(80) VALUE z\"Hello world\".\n\
                  PROCEDURE DIVISION.\nDISPLAY Z'abc'.\nSTOP RUN.\n";
    for level in ["MF:LEVEL-11", "MF:LEVEL-12", "MF"] {
        let r = parse(source, config(level, SourceFormat::FREE));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{level}");
        assert_eq!(count(r.tree.as_ref().unwrap(), "nullTerminatedStringLiteral"), 2, "{level}");
    }
    let complained = complaints(&parse(source, config("MF:LEVEL-10", SourceFormat::FREE)));
    assert!(complained.iter().any(|c| c.contains("which came with 11")), "{complained:?}");
}

/// A control literal is one literal also with `\"` in it (8kfo6_Dgq24rHRNIhKKfRg), of Visual COBOL 12.0, not of 11.0.
#[test]
fn control_literals_8kfo6_dgq24rhrnihkkfrg() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 S PIC X(8) VALUE C\"a\\\"b\".\n\
                  PROCEDURE DIVISION.\nDISPLAY c'\\'*>' c\"\\\\\" \"a\\\".\nSTOP RUN.\n";
    for level in ["MF:VC-12.0", "MF"] {
        let r = parse(source, config(level, SourceFormat::FREE));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{level}");
        assert_eq!(count(r.tree.as_ref().unwrap(), "controlLiteral"), 3, "{level}");
    }
    assert!(!complaints(&parse(source, config("MF:VC-11.0", SourceFormat::FREE))).is_empty());
}

/// `< >` with a space is `<>` for Micro Focus (fhfsha of Object COBOL 4.1.20), and no operator for the other dialects.
#[test]
fn not_equal_with_a_space_fhfsha() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 A PIC 9.\n\
                  PROCEDURE DIVISION.\nIF A < > 0 DISPLAY 'x' END-IF.\nIF A < 1 DISPLAY 'x' END-IF.\nSTOP RUN.\n";
    for level in ["MF:LEVEL-10", "MF:VC-2.1", "MF"] {
        let r = parse(source, config(level, SourceFormat::FREE));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{level}");
        let tree = r.tree.as_ref().unwrap();
        assert_eq!((count(tree, "unequalToOp"), count(tree, "lessThanOp")), (1, 1), "{level}");
    }
    for dialect in ["IBM", "GC", "FUJITSU"] {
        assert!(!complaints(&parse(source, config(dialect, SourceFormat::FREE))).is_empty(), "{dialect}");
    }
}

/// H"nn", a numeric literal (HRLHLHCLANU014F002), from Object COBOL 4.1, level 10, on (its lrclan); not in
/// the manuals of the levels before.
#[test]
fn hexadecimal_numeric_literals() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 B PIC 9(5) COMP-5 VALUE h'8AE9'.\n\
                  PROCEDURE DIVISION.\nMOVE H\"0A\" TO B.\nSTOP RUN.\n";
    for level in ["MF:LEVEL-10", "MF:LEVEL-11", "MF"] {
        let r = parse(source, config(level, SourceFormat::FREE));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{level}");
        assert_eq!(count(r.tree.as_ref().unwrap(), "hexadecimal"), 2, "{level}");
    }
    let complained = complaints(&parse(source, config("MF:LEVEL-9", SourceFormat::FREE)));
    assert!(complained.iter().any(|c| c.contains("which came with 10")), "{complained:?}");
}

/// The NCHAR extension of COBOL 3.2, level 10 (chapter 6 "Procedure Division" of the Language Reference -
/// Additional Topics of COBOL for UNIX as HP printed it for MPE/iX 5.0, additional-topics-49.htm): the class
/// test JAPANESE, older than DBCS and KANJI of level 19 (lhedbc0u.htm of Net Express 5.0, HRLHLHEDBC0U), and
/// NCHAR and JAPANESE as categories of INITIALIZE ... REPLACING (lhedbc0w.htm of Net Express 5.0,
/// HRLHLHEDBC0W). No manual of the levels before has them.
#[test]
fn nchar_extension_of_cobol_3_2_additional_topics_49() {
    let source = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 G.\n 05 N PIC N(2) USAGE NCHAR.\n\
                  PROCEDURE DIVISION.\nIF N IS JAPANESE DISPLAY 'J' END-IF.\nIF N IS NOT JAPANESE DISPLAY 'K' END-IF.\n\
                  INITIALIZE G REPLACING NCHAR BY SPACE.\nINITIALIZE G REPLACING JAPANESE DATA BY SPACE.\nSTOP RUN.\n";
    for level in ["MF:LEVEL-10", "MF:LEVEL-11", "MF:LEVEL-12", "MF:LEVEL-18", "MF:LEVEL-19", "MF"] {
        let r = parse(source, config(level, SourceFormat::FREE));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{level}");
        let tree = r.tree.as_ref().unwrap();
        assert_eq!(count(tree, "classType"), 2, "{level}");
        assert_eq!(count(tree, "categoryName"), 2, "{level}");
    }
    let initialize = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 G PIC X.\n\
                      PROCEDURE DIVISION.\nINITIALIZE G REPLACING NCHAR BY SPACE.\nSTOP RUN.\n";
    let complained = complaints(&parse(initialize, config("MF:LEVEL-9", SourceFormat::FREE)));
    assert!(complained.iter().any(|c| c.contains("which came with 10")), "{complained:?}");
    // DBCS and KANJI came with 2.3 Update 1 (Cumulative Changes 12.0, p. 76; HRLHLHDBCS0ZU903 of ED23U1 draws
    // GUID-30277FCB, that of 2.3 says they "are not supported").
    let dbcs = "IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 X PIC X(2).\n\
                PROCEDURE DIVISION.\nIF X IS KANJI DISPLAY 'K' END-IF.\nSTOP RUN.\n";
    let complained = complaints(&parse(dbcs, config("MF:LEVEL-10", SourceFormat::FREE)));
    assert!(complained.iter().any(|c| c.contains("which came with Visual COBOL and Enterprise Developer 2.3 Update 1")), "{complained:?}");
}

/// A class condition without its operand after WHEN (HRLHLHPDF903), with each class of HRLHLHPDF60H and HRLHLHDBCS0ZU903. An item can have
/// the name of a class which its dialect does not have.
#[test]
fn class_condition_after_when_hrlhlhpdf903_hrlhlhdbcs0zu903() {
    let source = |item: &str, when: &str| {
        format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n01 X PIC X(2).\n{item}PROCEDURE DIVISION.\n\
                 EVALUATE X WHEN {when} DISPLAY 'T' END-EVALUATE.\nSTOP RUN.\n")
    };
    for class in ["NUMERIC", "ALPHABETIC", "ALPHABETIC-LOWER", "ALPHABETIC-UPPER", "DBCS", "KANJI", "JAPANESE"] {
        for when in [class.to_string(), format!("NOT {class}"), format!("IS {class}"), format!("IS NOT {class}")] {
            let r = parse(&source("", &when), config("MF", SourceFormat::FREE));
            assert_eq!(complaints(&r), Vec::<String>::new(), "{when}");
            assert_eq!(count(r.tree.as_ref().unwrap(), "abbreviatedClassCondition"), 1, "{when}");
        }
    }
    let complained = complaints(&parse(&source("", "KANJI"), config("MF:LEVEL-10", SourceFormat::FREE)));
    assert!(complained.iter().any(|c| c.contains("which came with Visual COBOL and Enterprise Developer 2.3 Update 1")), "{complained:?}");
    for dialect in ["GC", "RM"] {
        for name in ["JAPANESE", "DBCS", "KANJI"] {
            for when in [name.to_string(), format!("NOT {name}")] {
                let r = parse(&source(&format!("01 {name} PIC X(2).\n"), &when), config(dialect, SourceFormat::FREE));
                assert_eq!(complaints(&r), Vec::<String>::new(), "{dialect} {when}");
                assert_eq!(count(r.tree.as_ref().unwrap(), "abbreviatedClassCondition"), 0, "{dialect} {when}");
            }
        }
    }
}

/// EOF-1A (GUID-F58A04C3): a character x"1A" ends the source file. Without it, as by default on UNIX, it is a
/// character as others.
#[test]
fn eof_1a() {
    let source = |set: &str| {
        format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           STOP RUN.\x1A NOT COBOL\n           NOT COBOL.\n")
    };
    let r = parse(&source("      $SET EOF-1A\n"), config("MF", SourceFormat::FIXED));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(count(r.tree.as_ref().unwrap(), "stopStatement"), 1);
    for set in ["", "      $SET EOF-1A\n      $SET NOEOF-1A\n"] {
        assert!(!parse(&source(set), config("MF", SourceFormat::FIXED)).valid, "{set:?}");
    }
    // The default is EOF-1A on Windows and NOEOF-1A on UNIX (GUID-F58A04C3), by `platform` of the rules. Without
    // it the default is not known, so a character x"1A" is not either, unless a directive tells.
    let on = |platform| {
        let dialect = Some(Dialect { platform, ..Dialect::from_name("MF").unwrap() });
        ParserConfig { format: SourceFormat::FIXED, strict: dialect, dialect, ..Default::default() }
    };
    let r = parse(&source(""), on(Some(cobaltite_grammars::dialects::Platform::Windows)));
    assert_eq!(complaints(&r), Vec::<String>::new());
    assert_eq!(count(r.tree.as_ref().unwrap(), "stopStatement"), 1);
    assert!(!parse(&source(""), on(Some(cobaltite_grammars::dialects::Platform::Unix))).valid);
    let r = parse(&source(""), ParserConfig { executing: true, ..on(None) });
    let errors: Vec<String> = r.errors.iter().map(|e| e.text.clone()).collect();
    assert!(errors.iter().any(|e| e.starts_with("line 4: not supported: a character x\"1A\", which ends the source with EOF-1A, the default on Windows")), "{errors:?}");
    // It tells how to give the platform.
    assert!(errors.iter().any(|e| e.contains(cobaltite_grammars::dialects::Platform::HOW_TO_SET)), "{errors:?}");
    assert!(parse(&source("      $SET EOF-1A\n"), ParserConfig { executing: true, ..on(None) }).valid);
    // The end of the line comes before the next file: here the end of the copybook.
    let (entries, problems) = copied("eof-1a", "$SET EOF-1A\n01 A PIC X.\x1A 01 B PIC X.\n01 C PIC X.\n", "COPY BOOK.\n01 D PIC X.", "MF");
    assert_eq!((entries, problems), (vec!["01 A PIC X.".to_string(), "01 D PIC X.".to_string()], vec![]));
}

/// NULL-ESCAPE (GUID-4B78F3D5), the default: a character x"00" stands for the control character after it, which
/// is taken as it is, also x"1A" with EOF-1A. With NONULL-ESCAPE it is a character as others.
#[test]
fn null_escape() {
    let literal = |set: &str, text: &str| {
        let source = format!(
            "{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           DISPLAY \"{text}\"\n           STOP RUN.\n"
        );
        let r = parse(&source, config("MF", SourceFormat::FIXED));
        let program = r.tree.as_ref().map(|t| t.program_text()).unwrap_or_default();
        let shown = program.split('"').nth(1).unwrap_or_default().to_string();
        (shown, r.warnings.iter().map(|w| w.text.clone()).collect::<Vec<_>>())
    };
    assert_eq!(literal("", "A\0\x01B"), ("A\x01B".to_string(), vec![]));
    assert_eq!(literal("", "A\0\0B"), ("A\0B".to_string(), vec![]));
    assert_eq!(literal("      $SET EOF-1A\n", "A\0\x1AB"), ("A\x1AB".to_string(), vec![]));
    assert_eq!(literal("      $SET NONULL-ESCAPE\n", "A\0\x01B"), ("A\0\x01B".to_string(), vec![]));
    assert_eq!(literal("      $SET NONULL-ESCAPE NULL-ESCAPE\n", "A\0\x01B"), ("A\x01B".to_string(), vec![]));
    // What is not known.
    let why = |what: &str| {
        format!("line 4: not supported: a NUL character before {what} with NULL-ESCAPE, as GUID-4B78F3D5 only tells that it escapes other characters which cannot be printed")
    };
    assert_eq!(literal("", "A\0B").1, [why("a character which can be printed")]);
    assert_eq!(literal("", "A\0\tB").1, [why("a tab")]);
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           STOP RUN.\0\n";
    let r = parse(source, ParserConfig { executing: true, ..config("MF", SourceFormat::FIXED) });
    assert!(!r.valid);
    assert_eq!(r.errors.iter().map(|e| e.text.clone()).collect::<Vec<_>>(), [why("the end of a line")]);
    // Others have the characters as they are.
    let r = parse(&source.replace("STOP RUN.\0", "DISPLAY \"A\0\x01B\""), config("GC", SourceFormat::FIXED));
    assert!(r.tree.unwrap().program_text().contains("A\0\x01B"));
}

/// Read to be written back, a source keeps what is taken away for a compiler: the x"00" of NULL-ESCAPE
/// (GUID-4B78F3D5). An escaped x"1A" still does not end it.
#[test]
fn as_written_keeps_what_a_compiler_takes_away_guid_4b78f3d5() {
    let source = "      $SET EOF-1A\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           DISPLAY \"A\0\x1AB\0\x01\"\n           STOP RUN.\n";
    let parser = GRAMMARS.with(|g| CobolParser::with_grammars(config("MF", SourceFormat::FIXED), g.clone()).unwrap());
    let text = |r: ParseResults| r.tree.unwrap().all_text();
    assert_eq!(text(parser.parse_as_written(None, source)), source);
    assert_eq!(text(parser.parse_text(None, source)), source.replace('\0', ""));
    // One which is not escaped ends it, as for a compiler.
    let ended = source.replace("STOP RUN.", "STOP RUN.\x1A NOT COBOL");
    assert!(!text(parser.parse_as_written(None, &ended)).contains("NOT COBOL"));
}

/// A x"00" at any place of a line, alone or before text, a control character or a tab (NULL-ESCAPE, GUID-4B78F3D5): the line is
/// told with its number, or read without the x"00"; a line with only that is an empty one. In fixed, variable and free format,
/// also as the first and the last line, before CR LF and with EOF-1A.
#[test]
fn null_at_each_place_of_a_line_guid_4b78f3d5() {
    const HEAD: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n";
    const REST: &str = "           STOP RUN.\n";
    let read = |source: &str, format: SourceFormat, executing: bool| parse(source, ParserConfig { executing, ..config("MF", format) });
    let why = |line: usize, what: &str| {
        format!("line {line}: not supported: a NUL character before {what} with NULL-ESCAPE, as GUID-4B78F3D5 only tells that it escapes other characters which cannot be printed")
    };
    let texts = |all: &[cobaltite_parser::Message]| all.iter().map(|m| m.text.clone()).collect::<Vec<_>>();
    let end = "the end of a line";
    for format in [SourceFormat::FIXED, SourceFormat::VARIABLE, SourceFormat::FREE] {
        for column in [1, 7, 8, 73] {
            for (behind, what) in [("", Some(end)), ("\tX", Some("a tab")), ("*> x", Some("a character which can be printed")), ("\x01", None)] {
                let line = format!("{}\0{behind}", " ".repeat(column - 1));
                let source = format!("{HEAD}{line}\n{REST}");
                let expected: Vec<String> = what.map(|w| why(4, w)).into_iter().collect();
                let r = read(&source, format, false);
                assert_eq!(texts(&r.warnings).into_iter().filter(|t| t.contains("NUL")).collect::<Vec<_>>(), expected, "{format:?} {column} {behind:?}");
                let r = read(&source, format, true);
                assert_eq!(texts(&r.errors).into_iter().filter(|t| t.contains("NUL")).collect::<Vec<_>>(), expected, "{format:?} {column} {behind:?}");
                assert!(what.is_none() || !r.valid);
            }
        }
        // Alone on its line there is an empty line, and those after it keep their numbers.
        for ending in ["\n", "\r\n"] {
            let source = format!("{HEAD}\0\n{REST}").replace('\n', ending);
            let r = read(&source, format, false);
            assert!(r.valid, "{format:?}: {:?}", texts(&r.errors));
            assert_eq!(texts(&r.warnings), [why(4, end)], "{format:?}");
            let tree = r.tree.unwrap();
            assert_eq!(count(&tree, "stopStatement"), 1);
            let stop = tree.tokens().into_iter().find(|t| t.text() == "STOP").unwrap();
            assert_eq!((stop.start().linenumber, stop.start().column()), (5, 12), "{format:?}");
        }
        // The first line and the last one, with and without its end, and two of them.
        for (source, lines) in [(format!("\0\n{HEAD}{REST}"), vec![1]), (format!("{HEAD}{REST}\0"), vec![5]), (format!("{HEAD}{REST}\0\n"), vec![5]), (format!("{HEAD}\0\n\0\n{REST}"), vec![4, 5])] {
            let r = read(&source, format, false);
            assert!(r.valid, "{format:?} {source:?}: {:?}", texts(&r.errors));
            assert_eq!(texts(&r.warnings), lines.iter().map(|&l| why(l, end)).collect::<Vec<_>>(), "{format:?} {source:?}");
        }
        // Only that: there is no program, and nothing stops.
        assert_eq!(texts(&read("\0", format, true).errors).iter().filter(|t| **t == why(1, end)).count(), 1, "{format:?}");
    }
    // Before the x"1A" which ends the source, and inside a literal continued on the next line.
    let r = read(&format!("      $SET EOF-1A\n{HEAD}{REST}\0\n\x1A NOT COBOL\n"), SourceFormat::FIXED, false);
    assert!(r.valid, "{:?}", texts(&r.errors));
    assert_eq!(texts(&r.warnings), [why(6, end)]);
    let continued = |between: &str| read(&format!("{HEAD}           DISPLAY \"AB\n{between}      -    \"CD\".\n{REST}"), SourceFormat::FIXED, false);
    let r = continued("\0\n");
    assert_eq!(texts(&r.warnings).iter().filter(|t| **t == why(5, end)).count(), 1);
    // The literal is that without the line.
    let literal = |r: &ParseResults| {
        let tokens = r.tree.as_ref().unwrap().tokens();
        tokens.iter().filter(|t| t.has_tag(cobaltite_core::Tag::STRING) || t.text().contains(['"'])).map(|t| t.text().to_string()).collect::<String>()
    };
    assert!(literal(&r).contains("AB") && literal(&r).contains("CD"), "{}", literal(&r));
    assert_eq!(literal(&r), literal(&continued("")));
    // With NONULL-ESCAPE, and for others, it is a character as others.
    for (set, dialect) in [("      $SET NONULL-ESCAPE\n", "MF"), ("", "GC")] {
        let r = parse(&format!("{set}{HEAD}\0\n{REST}"), config(dialect, SourceFormat::FIXED));
        assert!(!texts(&r.warnings).iter().any(|t| t.contains("NUL")), "{dialect}");
    }
}

/// REPLACE LEADING and TRAILING on a name which COPY PREFIXING made (HRLHLHCOMP02), whose text is longer than its place in the
/// copybook: cut before, at and behind the length of the name there.
#[test]
fn replace_a_part_of_a_prefixed_name_hrlhlhcomp02() {
    for (i, (how, expected)) in [
        ("LEADING ==L== BY ==X==", "XONGPREFAB"),
        ("LEADING ==LO== BY ==X==", "XNGPREFAB"),
        ("LEADING ==LON== BY ==XA==", "XAGPREFAB"),
        ("LEADING ==LONGPREFA== BY ==XA==", "XAB"),
        ("LEADING ==LONGPREFAB== BY ==XA==", "XA"),
        ("TRAILING ==B== BY ==CD==", "LONGPREFACD"),
        ("TRAILING ==PREFAB== BY ==CD==", "LONGCD"),
        ("TRAILING ==LONGPREFAB== BY ==CD==", "CD"),
    ]
    .into_iter()
    .enumerate()
    {
        let (entries, problems) = copied(&format!("prefixed-part-{i}"), "01 AB PIC X.\n", &format!("REPLACE {how}.\nCOPY BOOK PREFIXING LONGPREF.\nREPLACE OFF."), "MF");
        assert_eq!((entries, problems), (vec![format!("01 {expected} PIC X.")], vec![]), "{how}");
    }
}

/// The places of the characters of a name which COPY PREFIXING, SUFFIXING or JOINING made (HRLHLHCOMP02), alone and after REPLACE:
/// those of the name in the copybook (AB, columns 4 and 5) are where they were, those put before and after it where its first and
/// its last one are, and those of REPLACE are not in the copybook.
#[test]
fn places_of_a_changed_name_hrlhlhcomp02() {
    for (i, (how, replace, name, columns)) in [
        ("PREFIXING PRE", "", "PREAB", &[Some(4), Some(4), Some(4), Some(4), Some(5)][..]),
        ("PREFIXING PRE", "LEADING ==PR== BY ==XY==", "XYEAB", &[None, None, Some(4), Some(4), Some(5)]),
        ("PREFIXING PRE", "LEADING ==PREA== BY ==X==", "XB", &[None, Some(5)]),
        ("PREFIXING PRE", "TRAILING ==B== BY ==X==", "PREAX", &[Some(4), Some(4), Some(4), Some(4), None]),
        ("SUFFIXING SUF", "", "ABSUF", &[Some(4), Some(5), Some(5), Some(5), Some(5)]),
        ("SUFFIXING SUF", "LEADING ==A== BY ==X==", "XBSUF", &[None, Some(5), Some(5), Some(5), Some(5)]),
        ("SUFFIXING SUF", "TRAILING ==BSUF== BY ==X==", "AX", &[Some(4), None]),
        ("PREFIXING Q SUFFIXING S", "LEADING ==Q== BY ==X==", "XABS", &[None, Some(4), Some(5), Some(5)]),
        ("JOINING JJ AS PREFIX", "", "JJ-AB", &[Some(4), Some(4), Some(4), Some(4), Some(5)]),
        ("JOINING JJ AS PREFIX", "LEADING ==JJ== BY ==X==", "X-AB", &[None, Some(4), Some(4), Some(5)]),
        ("JOINING JJ AS SUFFIX", "", "AB-JJ", &[Some(4), Some(5), Some(5), Some(5), Some(5)]),
        ("JOINING JJ AS SUFFIX", "TRAILING ==JJ== BY ==X==", "AB-X", &[Some(4), Some(5), Some(5), None]),
    ]
    .into_iter()
    .enumerate()
    {
        let copy = if replace.is_empty() { format!("COPY BOOK {how}.") } else { format!("REPLACE {replace}.\nCOPY BOOK {how}.\nREPLACE OFF.") };
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{copy}\nPROCEDURE DIVISION.\n    STOP RUN.\n");
        let r = parsed_with(&format!("changed-name-{i}"), "01 AB PIC X.\n", &source, "MF");
        fn entry(t: &Rc<Tree>) -> Option<Rc<Tree>> {
            if t.is_node_named("dataDescriptionEntry") { Some(t.clone()) } else { t.children().iter().find_map(entry) }
        }
        let tokens = entry(r.tree.as_ref().unwrap()).unwrap().tokens();
        let own: Vec<_> = tokens.iter().filter(|t| !t.text().trim().is_empty()).skip(1).take_while(|t| t.text() != "PIC").collect();
        assert_eq!(own.iter().map(|t| t.text()).collect::<String>(), name, "{how} {replace}");
        let places: Vec<Option<i32>> = own
            .iter()
            .flat_map(|t| (0..t.len()).map(|i| cobaltite_core::data::tokens::subtoken(t, i, i + 1)).collect::<Vec<_>>())
            .map(|c| c.start().resource_name().is_some().then(|| c.start().position_in_line))
            .collect();
        assert_eq!(places, columns, "{how} {replace}");
    }
}

/// A file which ends with NUL and x"1A" after its last line, as programs from practice do: the NUL escapes the
/// x"1A" (NULL-ESCAPE, GUID-4B78F3D5), as x"1A" ends a line sequential file "except when preceded by a null
/// character" (30.2.1.1 of fhfile, Object COBOL 4.1), so the file is not cut before the NUL, which would leave it
/// before the end of a line. The x"1A" is then in the sequence area of fixed format. Whatever the platform.
#[test]
fn nul_and_1a_at_the_end_of_a_file() {
    let path = std::env::temp_dir().join(format!("cobaltite-nul-1a-{}.cbl", std::process::id()));
    std::fs::write(&path, "       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. P.\r\n       PROCEDURE DIVISION.\r\n           STOP RUN.\r\n\0\x1A").unwrap();
    for platform in [None, Some(cobaltite_grammars::dialects::Platform::Unix), Some(cobaltite_grammars::dialects::Platform::Windows)] {
        let dialect = Some(Dialect { platform, ..Dialect::from_name("MF").unwrap() });
        let config = ParserConfig { format: SourceFormat::FIXED, strict: dialect, dialect, executing: true, ..Default::default() };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_file(&path)).unwrap();
        assert!(r.valid, "{platform:?}: {:?}", r.errors.iter().map(|e| e.text.clone()).collect::<Vec<_>>());
        assert_eq!(count(r.tree.as_ref().unwrap(), "stopStatement"), 1);
    }
    // A Ctrl-Z alone is left to EOF-1A: it ends the file with it.
    std::fs::write(&path, "      $SET EOF-1A\r\n       IDENTIFICATION DIVISION.\r\n       PROGRAM-ID. P.\r\n       PROCEDURE DIVISION.\r\n           STOP RUN.\x1A NOT COBOL\r\n").unwrap();
    let r = GRAMMARS.with(|g| CobolParser::with_grammars(config("MF", SourceFormat::FIXED), g.clone()).unwrap().parse_file(&path)).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(complaints(&r), Vec::<String>::new());
}

/// The `$` of a line of directives of Micro Focus: in column 7 in fixed and variable format ("the $ character must be
/// in column 7", HHBUCHCOMP08 of Visual COBOL 11.0; "a dollar ($) in column 7 in fixed-format source, or column 1 in
/// free-format source", Conditional Compilation, HRLHLHCOMP0J of Enterprise Developer 2.1, AKAY0qIL~GWOgN13Eu~kiQ of
/// Visual COBOL 12.0 and dWJcfTu5q8~Ds0KaT3rEyw of Visual COBOL 11.0; variable format has the areas of fixed format,
/// OBGYGeKWSP4ZyaeXvNcpBQ of Visual COBOL 12.0), in column 1, the indicator area, in free format (Free Format,
/// qEqyn_rdUHZxTI1S~ofKyA of Visual COBOL 12.0). Elsewhere, also after a tab or in a copybook, the line is refused, as
/// no page tells what the compiler does with it: a program with it is not executed, and an analysis warns of it. The
/// sequence area may hold text before a `$` in column 7, and a `$IF` after such text holds (both branches were
/// compiled before). A tab before the `$` leaves the rest of the line to the directive (its text was read again as
/// program text before).
///
/// cobc 3.2 of GnuCOBOL takes the `$` further right in fixed and variable format and does what the line says (measured
/// with -std=default and mf): the dialect GC reads it so. An indented line of free format is no directive here, as in
/// Koopa's tests, where a `$` line of PL/SQL in a block of EXEC SQL may stand; outside such a block it is refused for
/// every dialect (cobc takes it as a directive), never left out without a word.
#[test]
fn mf_dollar_column() {
    const WHERE: &str = "a line of directives with its $ in column";
    const INDENTED: &str = "indented in free format";
    // `d` before each line of directives: a $SET, the $IF of a name which is not defined, so that only DISPLAY "B" is
    // compiled, and a $DISPLAY.
    let fixed = |d: &str| {
        format!(
            "{d}$SET NOTRUNC\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{d}$IF X DEFINED\n\
             \x20          DISPLAY \"A\".\n{d}$ELSE\n           DISPLAY \"B\".\n{d}$END\n{d}$DISPLAY hello\n           STOP RUN.\n"
        )
    };
    let free = |d: &str| {
        format!(
            "{d}$SET NOTRUNC\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n{d}$IF X DEFINED\n    DISPLAY \"A\".\n\
             {d}$ELSE\n    DISPLAY \"B\".\n{d}$END\n{d}$DISPLAY hello\n    STOP RUN.\n"
        )
    };
    let refused = |r: &ParseResults| {
        r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).filter(|m| m.contains(WHERE) || m.contains(INDENTED)).collect::<Vec<_>>()
    };
    let cases = [
        (fixed("      "), SourceFormat::FIXED, None),
        (fixed("000100"), SourceFormat::FIXED, None),
        (fixed("      ").replace("\n      $IF", "\n001234$IF"), SourceFormat::FIXED, None),
        (fixed("       "), SourceFormat::FIXED, Some("column 8, in the format FIXED")),
        (fixed("           "), SourceFormat::FIXED, Some("column 12, in the format FIXED")),
        // A tab reaches column 9 with SOURCETABSTOP"8", the default (HRCDRHCDIRCE).
        (fixed("\t"), SourceFormat::FIXED, Some("column 9, in the format FIXED")),
        (fixed("      "), SourceFormat::VARIABLE, None),
        (fixed("       "), SourceFormat::VARIABLE, Some("column 8, in the format VARIABLE")),
        (free(""), SourceFormat::FREE, None),
        (free("  "), SourceFormat::FREE, Some(INDENTED)),
        (free("\t"), SourceFormat::FREE, Some(INDENTED)),
    ];
    for (source, format, expected) in &cases {
        let r = parse(source, config("MF", *format));
        let run = parse(source, ParserConfig { executing: true, ..config("MF", *format) });
        match expected {
            None => {
                // The text of $DISPLAY is told (HRLHLHCOMP0K), and nothing else.
                let told = complaints(&r);
                assert!(told.len() == 1 && told[0].ends_with(": $DISPLAY: hello"), "{source}{told:?}");
                assert!(run.valid && refused(&run).is_empty(), "{source}{:?}", run.errors);
                assert_eq!(count(r.tree.as_ref().unwrap(), "displayStatement"), 1, "{source}");
            }
            Some(what) => {
                let found = refused(&r);
                // An indented line is program text then, which the parse may not take.
                assert!((r.valid || *what == INDENTED) && found.len() == 5 && found.iter().all(|m| m.contains(what) && m.contains("qEqyn_rdUHZxTI1S~ofKyA")), "{source}{found:?}");
                assert!(r.warnings.iter().any(|m| m.to_string().contains(what)), "an analysis warns: {source}");
                assert!(!run.valid && refused(&run).len() == 5, "{source}{:?}", run.errors);
            }
        }
    }
    // GnuCOBOL: the same lines of fixed and variable format are read as directives, none refused, and the $IF holds;
    // the indented ones of free format are refused as for MF.
    for (source, format, expected) in &cases {
        let r = parse(source, ParserConfig { executing: true, ..config("GC", *format) });
        if *expected == Some(INDENTED) {
            assert!(!r.valid && refused(&r).len() == 5, "{source}{:?}", r.errors);
            continue;
        }
        assert!(r.valid && refused(&r).is_empty(), "{source}{:?}", r.errors);
        assert_eq!(count(r.tree.as_ref().unwrap(), "displayStatement"), 1, "{source}");
        assert_eq!(count(r.tree.as_ref().unwrap(), "set"), 1, "{source}");
    }
    // A `$` line of PL/SQL, indented in a block of EXEC SQL, is part of the block (Pro*COBOL Programmer's Guide, the
    // conditional compilation of PL/SQL), and no indented directive.
    let block = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    EXEC SQL EXECUTE\n      BEGIN\n        $IF X $THEN NULL;\n        $END\n      END;\n    END-EXEC.\n    STOP RUN.\n";
    // Without Pro*COBOL too, and for GnuCOBOL: for Micro Focus an indented line is a "normal source line"
    // (qEqyn_rdUHZxTI1S~ofKyA), text of the statement; cobc 3.2 compiles no EXEC SQL, which a precompiler takes first.
    for dialect in ["MF", "GC"] {
        let r = parse(block, config(dialect, SourceFormat::FREE));
        assert!(refused(&r).is_empty(), "{dialect}: {:?}", r.warnings);
    }
    // Each word which a directive line may start with, indented: refused once, also with no blank after the word.
    for (line, word) in [
        ("$ELSE-IF X DEFINED", "$ELSE-IF"),
        ("$ELIF X DEFINED", "$ELIF"),
        ("$REGION A", "$REGION"),
        ("$END-REGION", "$END-REGION"),
        ("$END.", "$END"),
        ("$SET\"NOTRUNC\"", "$SET"),
        ("$display hello", "$DISPLAY"),
    ] {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n   {line}\n    STOP RUN.\n");
        let found = refused(&parse(&source, config("MF", SourceFormat::FREE)));
        assert!(found.len() == 1 && found[0].contains(&format!("a line of {word} indented")), "{line}: {found:?}");
    }
    // Not a directive word: no such refusal.
    let other = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n   $ENDX\n    STOP RUN.\n";
    assert!(refused(&parse(other, config("MF", SourceFormat::FREE))).is_empty());

    // In a copybook, as in the source.
    let in_book = |line: &str| {
        let dir = std::env::temp_dir().join(format!("cobaltite-dollar-column-{}-{}", line.len(), std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("BOOK.CPY"), format!("{line}\n       01 A PIC X.\n")).unwrap();
        let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY BOOK.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
        let base = config_on_windows("MF", SourceFormat::FIXED);
        let r = parse(source, ParserConfig { preprocessing: true, copybook_paths: vec![dir.clone()], executing: true, ..base });
        let _ = std::fs::remove_dir_all(&dir);
        r
    };
    let r = in_book("      $SET NOTRUNC");
    assert!(r.valid && refused(&r).is_empty(), "{:?}", r.errors);
    let r = in_book("       $SET NOTRUNC");
    let found = refused(&r);
    assert!(!r.valid && found.len() == 1 && found[0].contains("BOOK") && found[0].contains("column 8"), "{:?}", r.errors);
}

/// DIRECTIVES-IN-COMMENTS (HRCDRHCDIR2S of Visual COBOL 8.0 and 11.0; cyadir of Object COBOL 4.1 and Server Express 4.0
/// SP2): "$SET can appear anywhere on a line, provided it is the first thing on the line. However, if this directive is
/// set, the $SET statement is processed even if the line is a comment line (asterisk in column 7)". Its default,
/// NODIRECTIVES-IN-COMMENTS, leaves the line a comment. "$SET: 任意": from outside the source, in a `$SET` before the
/// line (one after it does not count for it), in a comment line itself, and in a copybook. Seen here by NOMFCOMMENT,
/// which makes `*00010     STOP RUN.` a statement (HRCDRHCDIR4F), and by SOURCEFORMAT"FREE". In fixed and variable
/// format, after a sequence number, after spaces, in lower case, before an inline comment; between a continued line and
/// its continuation as a `$SET` line there. Not processed: `*>`, `**` and other text before `$SET`, which then is not
/// the first thing on the line, and `$DISPLAY`, which is no `$SET`. Refused while it holds, as its page names no other
/// comment line: `/` in column 7, and `*` or `/` in column 1 of free format.
#[test]
fn directives_in_comments_hrcdrhcdir2s() {
    const ON: &str = "      $SET DIRECTIVES-IN-COMMENTS\n";
    const NOT: &str = "with DIRECTIVES-IN-COMMENTS";
    let source = |before: &str, line: &str| {
        format!(
            "{before}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{line}\n\
             *00010     STOP RUN.\n           STOP RUN.\n"
        )
    };
    let refused = |r: &ParseResults| r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).filter(|m| m.contains(NOT)).collect::<Vec<_>>();
    let stops_in = |text: &str, config: ParserConfig| {
        let r = parse(text, config);
        assert_eq!(complaints(&r), Vec::<String>::new(), "{text}");
        count(r.tree.as_ref().unwrap(), "stopStatement")
    };
    let stops = |before: &str, line: &str| stops_in(&source(before, line), config("MF", SourceFormat::FIXED));

    // The default leaves the comment line, and so does the NO form.
    assert_eq!(stops("", "      *$SET NOMFCOMMENT"), 1);
    assert_eq!(stops("      $SET NODIRECTIVES-IN-COMMENTS\n", "      *$SET NOMFCOMMENT"), 1);
    // With it the line is a $SET: the first thing after the asterisk, wherever it is.
    for line in [
        "      *$SET NOMFCOMMENT",
        "      *    $SET NOMFCOMMENT",
        "000100*$SET NOMFCOMMENT",
        "      *$set nomfcomment",
        "      *$SET NOMFCOMMENT *> the rest of the line is a comment",
    ] {
        assert_eq!(stops(ON, line), 2, "{line}");
    }
    // Executed so: the $ after the asterisk is no $ out of column 7 (HHBUCHCOMP08 is for lines of directives).
    let run = parse(&source(ON, "      *$SET NOMFCOMMENT"), ParserConfig { executing: true, ..config("MF", SourceFormat::FIXED) });
    assert!(run.valid && !run.errors.iter().any(|m| m.to_string().contains("its $ in column")), "{:?}", run.errors);
    // NODIRECTIVES-IN-COMMENTS after it, also in a comment line; DIRECTIVES-IN-COMMENTS only after the line.
    assert_eq!(stops("      $SET DIRECTIVES-IN-COMMENTS NODIRECTIVES-IN-COMMENTS\n", "      *$SET NOMFCOMMENT"), 1);
    assert_eq!(stops(&format!("{ON}      *$SET NODIRECTIVES-IN-COMMENTS\n"), "      *$SET NOMFCOMMENT"), 1);
    assert_eq!(stops("", &format!("      *$SET NOMFCOMMENT\n{}", ON.trim_end())), 1);
    // Not the first thing on the line, or no $SET: a comment line, of which nothing is said.
    for line in ["      *> $SET NOMFCOMMENT", "      * NOTE $SET NOMFCOMMENT", "      **$SET NOMFCOMMENT", "      *$DISPLAY hello"] {
        assert_eq!(stops(ON, line), 1, "{line}");
    }
    // From outside the source.
    let outside = cobaltite_grammars::dialects::Directives { outside: vec!["DIRECTIVES-IN-COMMENTS".to_string()], ..Default::default() };
    let mf = Some(Dialect::from_name("MF").unwrap().with_outside(&outside).unwrap());
    assert_eq!(stops_in(&source("", "      *$SET NOMFCOMMENT"), ParserConfig { strict: mf, dialect: mf, ..config("MF", SourceFormat::FIXED) }), 2);
    // Variable format has the indicator area in column 7 too.
    let set_nodes = |text: &str, format: SourceFormat| count(parse(text, config("MF", format)).tree.as_ref().unwrap(), "set");
    assert_eq!(set_nodes(&source(ON, "      *$SET NOMFCOMMENT"), SourceFormat::VARIABLE), 2);
    assert_eq!(set_nodes(&source("", "      *$SET NOMFCOMMENT"), SourceFormat::VARIABLE), 0);
    // The format which it sets.
    let free_after = format!("{ON}      *$SET SOURCEFORMAT\"FREE\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    STOP RUN.\n");
    assert_eq!(stops_in(&free_after, config("MF", SourceFormat::FIXED)), 1);
    // In a copybook.
    let dir = std::env::temp_dir().join(format!("cobaltite-directives-in-comments-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("BOOK.CPY"), "      *$SET NOMFCOMMENT\n").unwrap();
    let in_book = |before: &str| {
        let base = config_on_windows("MF", SourceFormat::FIXED);
        stops_in(&source(before, "           COPY BOOK."), ParserConfig { preprocessing: true, copybook_paths: vec![dir.clone()], ..base })
    };
    let (off, on) = (in_book(""), in_book(ON));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!((off, on), (1, 2));
    // Between a continued literal and its continuation, as a $SET line there.
    let continued = |line: &str| {
        let text = format!(
            "{ON}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n           DISPLAY \"AB\n{line}\n\
             \x20     -    \"CD\".\n           STOP RUN.\n"
        );
        let r = parse(&text, config("MF", SourceFormat::FIXED));
        let tree = r.tree.as_ref().unwrap();
        (r.valid, complaints(&r).len(), count(tree, "displayStatement"), count(tree, "set"))
    };
    assert_eq!(continued("      *$SET KEYCHECK"), continued("      $SET KEYCHECK"));

    // `/` in column 7: refused while it holds, a comment line otherwise.
    for format in [SourceFormat::FIXED, SourceFormat::VARIABLE] {
        let r = parse(&source(ON, "      /$SET NOMFCOMMENT"), config("MF", format));
        let found = refused(&r);
        assert!(found.len() == 1 && found[0].contains("/ in column 7") && found[0].contains("HRCDRHCDIR2S"), "{format:?}: {found:?}");
        assert_eq!(count(r.tree.as_ref().unwrap(), "stopStatement"), 1, "{format:?}");
        let run = parse(&source(ON, "      /$SET NOMFCOMMENT"), ParserConfig { executing: true, ..config("MF", format) });
        assert!(!run.valid && refused(&run).len() == 1, "{format:?}: {:?}", run.errors);
    }
    assert_eq!(stops("", "      /$SET NOMFCOMMENT"), 1);
    // Free format, whose comment lines have `*` or `/` in column 1: refused while it holds.
    let free = |before: &str, line: &str| format!("{before}IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n{line}\n    STOP RUN.\n");
    for line in ["*$SET NOTRUNC", "/ $SET NOTRUNC"] {
        let text = free("$SET DIRECTIVES-IN-COMMENTS\n", line);
        let r = parse(&text, config("MF", SourceFormat::FREE));
        let found = refused(&r);
        assert!(r.valid && found.len() == 1 && found[0].contains("column 1 of free format") && found[0].contains("HRCDRHCDIR2S"), "{line}: {found:?}");
        let run = parse(&text, ParserConfig { executing: true, ..config("MF", SourceFormat::FREE) });
        assert!(!run.valid && refused(&run).len() == 1, "{line}: {:?}", run.errors);
        assert_eq!(complaints(&parse(&free("", line), config("MF", SourceFormat::FREE))), Vec::<String>::new(), "{line}");
    }
    assert!(refused(&parse(&free("$SET DIRECTIVES-IN-COMMENTS\n", "*> $SET NOTRUNC"), config("MF", SourceFormat::FREE))).is_empty());
}
