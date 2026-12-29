//! Options in the source, in what is known of programs.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

fn model(dialect: Dialect, source: &str) -> Model {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    analyze(&results.tree.unwrap(), Options::of(dialect))
}

fn program(name: &str, data: &str, procedure: &str) -> String {
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n    {procedure}\n    GOBACK.\nEND PROGRAM {name}."
    );
    text.lines().map(|l| format!("       {l}\n")).collect()
}

fn size(p: &Program, name: &str) -> u64 {
    p.items.iter().find(|i| i.name.as_deref() == Some(name)).unwrap().layout.unwrap().size
}

fn told(p: &Program) -> Vec<(Certainty, &str)> {
    p.issues.iter().map(|i| (i.certainty, i.text.as_str())).filter(|(_, t)| t.contains("support") || t.contains("ambiguous")).collect()
}

#[test]
fn sizes() {
    let data = "01 G.\n  05 P POINTER.\n  05 X PIC X.\n01 B PIC 9 COMP.";
    let (a, b, c) = (program("A", data, "DISPLAY X"), program("B", data, "DISPLAY X"), program("C", data, "DISPLAY X"));
    let m = model(Dialect::Ibm, &format!("       CBL LP(64)\n{a}{b}       CBL LIST\n{c}"));
    assert_eq!(m.programs.iter().map(|p| size(p, "G")).collect::<Vec<_>>(), [9, 9, 5]);
    let m = model(Dialect::MicroFocus, &format!("      $SET IBMCOMP\n{a}{b}"));
    assert_eq!(m.programs.iter().map(|p| size(p, "B")).collect::<Vec<_>>(), [2, 2]);
    assert_eq!(size(&model(Dialect::MicroFocus, &a).programs[0], "B"), 1);
    assert_eq!(m.programs[0].settings.rules.known["storage.binary.signed"].file, "IBMCOMP");
}

/// Directives of Micro Focus from outside the source come first; a file which `USE` names in `$SET` is
/// read in its place (GUID-BC811861, HHBUCHCOMP0A of Visual COBOL 8.0).
#[test]
fn directives_from_outside() {
    let folder = std::env::temp_dir().join(format!("cobaltite-semantic-outside-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("comp.dir"), "IBMCOMP\n").unwrap();
    let a = program("A", "01 B PIC 9 COMP.", "DISPLAY B");
    let with = |outside: &[&str], source: &str| {
        let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
        let directives = std::sync::Arc::new(Directives::gather(&folder, None, None, &lines).unwrap());
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        analyze(&results.tree.unwrap(), Options { directives, ..Options::of(Dialect::MicroFocus) })
    };
    assert_eq!(size(&with(&["IBMCOMP"], &a).programs[0], "B"), 2);
    assert_eq!(size(&with(&["USE\"comp\""], &a).programs[0], "B"), 2);
    assert_eq!(size(&with(&[], &format!("      $SET USE\"comp\"\n{a}")).programs[0], "B"), 2);
    assert_eq!(size(&with(&["IBMCOMP"], &format!("      $SET NOIBMCOMP\n{a}")).programs[0], "B"), 1);
    let m = with(&["MS"], &a);
    assert!(told(&m.programs[0]).is_empty(), "{:?}", told(&m.programs[0]));
    let m = with(&[], &format!("      $SET USE\"nowhere\"\n{a}"));
    let texts: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
    assert!(texts.iter().any(|t| t.contains("nowhere")), "{texts:?}");
    let _ = std::fs::remove_dir_all(&folder);
}


/// SOURCEFORMAT counts when the source is read; of its formats FIXED, FREE, VARIABLE and TERMINAL
/// (HRCDRHCDIR63) TERMINAL is not read here, so it is refused, in `$SET` and from outside the source,
/// rather than the source being read in another format.
#[test]
fn source_formats_which_are_not_read() {
    let a = program("A", "01 B PIC 9.", "DISPLAY B");
    let with = |outside: &[&str], source: &str| {
        let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
        let directives = std::sync::Arc::new(Directives::gather(&std::env::temp_dir(), None, None, &lines).unwrap());
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        let m = analyze(&results.tree.unwrap(), Options { directives, ..Options::of(Dialect::MicroFocus) });
        m.programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
    };
    let refused = "as only the formats FIXED, FREE and VARIABLE are read here (HRCDRHCDIR63)";
    for told in [with(&["SOURCEFORMAT\"TERMINAL\""], &a), with(&[], &format!("      $SET SOURCEFORMAT\"TERMINAL\"\n{a}"))] {
        assert!(told.iter().any(|t| t.contains("SOURCEFORMAT\"TERMINAL\"") && t.contains(refused)), "{told:?}");
    }
    for told in [with(&["SOURCEFORMAT\"VARIABLE\""], &a), with(&["SOURCEFORMAT(free)"], &a), with(&[], &format!("      $SET SOURCEFORMAT\"FIXED\"\n{a}"))] {
        assert!(!told.iter().any(|t| t.contains("SOURCEFORMAT")), "{told:?}");
    }
}

/// A directive of cobol.dir which the books of the level do not have (ALPHALITCONT came with level 22): at Enterprise
/// Developer 2.3 the compiler goes on without it (HHBUCHCOMP09 of 2.3), and so does the analysis, with the remark
/// PRT002 and nothing refused; from 3.0 on it ends compilation (HHBUCHCOMP09 of 3.0), and the program is refused.
#[test]
fn rejected_directive_of_cobol_dir_hhbuchcomp09() {
    let folder = std::env::temp_dir().join(format!("cobaltite-semantic-cobol-dir-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("cobol.dir"), "ALPHALITCONT IBMCOMP\n").unwrap();
    let a = program("A", "01 B PIC 9 COMP.", "DISPLAY B");
    let at = |syntax: &str| {
        let directives = std::sync::Arc::new(Directives::gather(&folder, None, Some(cobaltite_rules::Platform::Windows), &[]).unwrap());
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&a);
        let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        analyze(&results.tree.unwrap(), Options { directives, rules, ..Options::of(Dialect::MicroFocus) })
    };
    let m = at("MF:VC-2.3");
    let _ = std::fs::remove_dir_all(&folder);
    let p = &m.programs[0];
    assert_eq!(size(p, "B"), 2);
    let remarks: Vec<&Issue> = p.issues.iter().filter(|i| i.id == remarks::COBOL_DIR_REJECTED).collect();
    assert!(remarks.len() == 1 && remarks[0].certainty == Certainty::Remark, "{:?}", p.issues);
    assert!(remarks[0].text.starts_with("the directive ALPHALITCONT of cobol.dir is passed over: the compiler of this level rejects it, which is no directive of level 18"), "{}", remarks[0].text);
    assert!(told(p).is_empty(), "{:?}", told(p));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("cobol.dir"), "ALPHALITCONT IBMCOMP\n").unwrap();
    let m = at("MF:VC-3.0");
    let _ = std::fs::remove_dir_all(&folder);
    let p = &m.programs[0];
    assert!(p.issues.iter().all(|i| i.id != remarks::COBOL_DIR_REJECTED), "{:?}", p.issues);
    assert!(told(p).iter().any(|(_, t)| t.starts_with("not supported: the option ALPHALITCONT, which is no directive of level 19")), "{:?}", told(p));
}

/// FLAG with FLAGSTD where their flags are errors: "only one can be used" (HRCDRHCDIR3E). It counts what holds once the
/// directives before the program are read: a pair of cobol.dir, or of a line, can be ended by a later NOFLAGSTD or NOFLAG.
#[test]
fn flag_with_flagstd_after_all_directives_hrcdrhcdir3e() {
    let folder = std::env::temp_dir().join(format!("cobaltite-semantic-flags-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let a = program("A", "01 B PIC 9.", "DISPLAY B");
    let with = |cobol_dir: &str, source: &str| {
        std::fs::write(folder.join("cobol.dir"), format!("{cobol_dir}\n")).unwrap();
        let directives = std::sync::Arc::new(Directives::gather(&folder, None, Some(cobaltite_rules::Platform::Unix), &[]).unwrap());
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        let m = analyze(&results.tree.unwrap(), Options { directives, ..Options::of(Dialect::MicroFocus) });
        let all = m.programs.iter().flat_map(|p| p.issues.iter().map(|i| i.text.clone()));
        all.filter(|t| t.contains("FLAG")).collect::<Vec<_>>()
    };
    let refused = |flag: &str| format!("not supported: FLAG\"{flag}\" with FLAGSTD and FLAGAS\"S\", as only one of FLAG and FLAGSTD can be used (HRCDRHCDIR3E): give NOFLAG or NOFLAGSTD");
    let pair = "FLAG\"OSVS\" FLAGSTD\"H\" FLAGAS\"S\"";
    // Told once, though two programs follow it.
    let two = format!("{a}{}", program("C", "01 B PIC 9.", "DISPLAY B"));
    assert_eq!(with(pair, &two), [refused("OSVS")]);
    assert_eq!(with("NOALTER", &format!("      $SET {pair}\n{two}")), [refused("OSVS")]);
    assert_eq!(with("DIALECT\"ANS85\"", &format!("      $SET FLAG\"ANS85\"\n      $SET FLAGAS\"S\"\n{a}")), [refused("ANS85")]);
    for (cobol_dir, set) in [(pair, "NOFLAGSTD"), (pair, "NOFLAG"), ("NOALTER", "DIALECT\"ANS85\" FLAG\"ANS85\" FLAGAS\"S\" NOFLAGSTD")] {
        assert_eq!(with(cobol_dir, &format!("      $SET {set}\n{a}")), [""; 0], "{cobol_dir} {set}");
    }
    // In a program FLAG is refused for its place.
    let inside = a.replacen("       DATA DIVISION.", "      $SET FLAG\"OSVS\"\n       DATA DIVISION.", 1);
    assert_eq!(with("FLAGSTD\"H\" FLAGAS\"S\"", &inside), ["not supported: the option FLAG\"OSVS\", which is not before a program: its page lets it be in any $SET (HRCDRHCDIR39), but only one before a program is done here"]);
    let _ = std::fs::remove_dir_all(&folder);
}

/// INTLEVEL in `$SET`, which its page does not let be there (HRCDRHCDIR3T of Enterprise Developer 2.1: "$SET: 不可"): below 4 it
/// is taken with the remark PRT003 at the line, and nothing is refused; from 4 on, which gives numbers of more digits, it is
/// refused. At 2.3, whose page forbids the place too and has every value ignored, each is taken with the remark; at 3.0, whose page
/// says nothing of `$SET`, there is neither.
#[test]
fn intlevel_in_set_hrcdrhcdir3t() {
    let at = |syntax: &str, directive: &str| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&format!("      $SET {directive}\n{}", program("A", "01 B PIC 9 COMP.", "DISPLAY B")));
        analyze(&results.tree.unwrap(), Options { rules: Rules::of(Dialect::MicroFocus).with_syntax(syntax), ..Options::of(Dialect::MicroFocus) })
    };
    let remarks = |m: &Model| m.programs[0].issues.iter().filter(|i| i.id == remarks::NOT_IN_SET).map(|i| (i.certainty, i.text.clone())).collect::<Vec<_>>();
    for directive in ["INTLEVEL\"2\"", "NOINTLEVEL", "INT-LEVEL\"2\""] {
        let m = at("MF:VC-2.1", directive);
        let found = remarks(&m);
        assert!(found.len() == 1 && found[0].0 == Certainty::Remark, "{:?}", m.programs[0].issues);
        assert!(found[0].1.starts_with(&format!("the directive {directive} in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR3T")), "{found:?}");
        assert!(told(&m.programs[0]).is_empty(), "{:?}", told(&m.programs[0]));
    }
    for directive in ["INTLEVEL\"2\"", "INTLEVEL\"4\"", "NOINTLEVEL"] {
        let m = at("MF:VC-2.3", directive);
        let found = remarks(&m);
        assert!(found.len() == 1 && found[0].0 == Certainty::Remark && found[0].1.contains("ignored (HRCDRHCDIR3T"), "{directive}: {found:?}");
        assert!(told(&m.programs[0]).is_empty(), "{directive}: {:?}", told(&m.programs[0]));
        assert!(remarks(&at("MF:VC-3.0", directive)).is_empty(), "{directive}");
    }
    let m = at("MF:VC-2.1", "INTLEVEL\"4\"");
    assert!(remarks(&m).is_empty());
    assert!(told(&m.programs[0]).iter().any(|(_, t)| t.starts_with("not supported: the option INTLEVEL\"4\", in the source, as its page does not let it be in $SET")), "{:?}", told(&m.programs[0]));
}

/// ARITHMETIC in `$SET`, which its page does not let be there (cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1,
/// HRCDRHCDIR1A of Enterprise Developer 2.2): MF, the default, is taken with the remark PRT003, and a value which changes
/// something is refused. At 2.3, whose page lets it be there, there is neither.
#[test]
fn arithmetic_in_set_cyadir_hrcdrhcdir1a() {
    let at = |syntax: &str, directive: &str| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&format!("      $SET {directive}\n{}", program("A", "01 B PIC 9 COMP.", "DISPLAY B")));
        analyze(&results.tree.unwrap(), Options { rules: Rules::of(Dialect::MicroFocus).with_syntax(syntax), ..Options::of(Dialect::MicroFocus) })
    };
    let remarks = |m: &Model| m.programs[0].issues.iter().filter(|i| i.id == remarks::NOT_IN_SET).map(|i| (i.certainty, i.text.clone())).collect::<Vec<_>>();
    for syntax in ["MF:OC-4.1", "MF:SX-4.0-SP2", "MF:VC-2.2"] {
        let m = at(syntax, "ARITHMETIC\"MF\"");
        let found = remarks(&m);
        assert!(found.len() == 1 && found[0].0 == Certainty::Remark, "{syntax}: {:?}", m.programs[0].issues);
        assert!(found[0].1.starts_with("the directive ARITHMETIC\"MF\" in the source is taken here, but its page does not let it be in $SET (HRCDRHCDIR1A"), "{found:?}");
        assert!(told(&m.programs[0]).is_empty(), "{syntax}: {:?}", told(&m.programs[0]));
        let m = at(syntax, "ARITHMETIC\"OSVS\"");
        assert!(remarks(&m).is_empty(), "{syntax}");
        assert!(told(&m.programs[0]).iter().any(|(_, t)| t.starts_with("not supported: the option ARITHMETIC\"OSVS\", in the source, as its page does not let it be in $SET")), "{syntax}: {:?}", told(&m.programs[0]));
    }
    assert!(remarks(&at("MF:VC-2.3", "ARITHMETIC\"MF\"")).is_empty());
}

/// ASSIGN TO a word which the program neither declares nor has elsewhere: the name of the file by HRCDRHCDIR1D of 2.3 Update 1,
/// 2.3 Update 2 and 6.0, which the remark PRT004 names, saying that other versions differ. No remark in other versions, for a word
/// which the program sets, with EXTERNAL or DYNAMIC, or for the work file of SORT.
#[test]
fn a_word_which_only_assign_has_is_prt004_hrcdrhcdir1d() {
    let remarks = |syntax: &str, to: &str, description: &str, statement: &str| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO {to}.\n\
             DATA DIVISION.\nFILE SECTION.\n{description} F.\n01 R PIC X(4).\nPROCEDURE DIVISION.\n    {statement}\n    STOP RUN.\n"
        );
        let m = analyze(&parser.parse_string(&source).tree.unwrap(), Options { rules: Rules::of(Dialect::MicroFocus).with_syntax(syntax), ..Options::of(Dialect::MicroFocus) });
        m.programs[0].issues.iter().filter(|i| i.id == remarks::ASSIGNED_WORD).map(|i| (i.certainty, i.text.clone())).collect::<Vec<_>>()
    };
    for (syntax, page) in [
        ("MF:VC-2.3-U1", "Enterprise Developer 2.3 Update 1"),
        ("MF:VC-2.3-U2", "Visual COBOL and Enterprise Developer 2.3 Update 2"),
        ("MF:LEVEL-18", "Visual COBOL and Enterprise Developer 2.3 Update 2"),
        ("MF:VC-6.0", "Visual COBOL and Enterprise Developer 6.0"),
    ] {
        for to in ["LISTING", "PRINTER LISTING"] {
            let found = remarks(syntax, to, "FD", "CONTINUE");
            assert!(found.len() == 1 && found[0].0 == Certainty::Remark, "{syntax} {to}: {found:?}");
            assert!(found[0].1.starts_with("LISTING is taken as the name of the file") && found[0].1.contains(&format!("(HRCDRHCDIR1D of {page})")) && found[0].1.contains("in other versions") && found[0].1.contains("write the name as a literal, \"LISTING\", or declare LISTING"), "{found:?}");
        }
        for (to, description, statement) in [("LISTING", "FD", "MOVE 'a' TO LISTING"), ("EXTERNAL LISTING", "FD", "CONTINUE"), ("DYNAMIC LISTING", "FD", "CONTINUE"), ("LISTING", "SD", "CONTINUE"), ("F", "FD", "CONTINUE")] {
            assert!(remarks(syntax, to, description, statement).is_empty(), "{syntax} {to} {description} {statement}");
        }
    }
    for syntax in ["MF", "MF:VC-2.3", "MF:VC-3.0", "MF:VC-5.0", "MF:VC-7.0", "MF:LEVEL-21", "MF:VC-12.0"] {
        assert!(remarks(syntax, "LISTING", "FD", "CONTINUE").is_empty(), "{syntax}");
    }
}

/// It is not certain that this matters; but a refusal which is a point of the registry of behaviour no manual settles,
/// as NUMCHECK(ABD), which checks binary items too (UDI009: SC27-8714-03, pp. 388-392), is certain, as `check` gives it
/// as an error of kind `unspecified` (ledger T0361).
#[test]
fn what_is_not_supported() {
    let m = model(Dialect::Ibm, &format!("       CBL NUMCHECK(ABD)\n{}", program("A", "01 X PIC X.", "DISPLAY X")));
    let text = "not supported: the option NUMCHECK(ABD), as the manual does not tell which uses of binary items it checks";
    let all = told(&m.programs[0]);
    assert!(all.len() == 1 && all[0].0 == Certainty::Sure && all[0].1.starts_with(text) && all[0].1.contains("(UDI009 "), "{all:?}");
    // Nothing is known of their options.
    assert_eq!(told(&model(Dialect::Hitachi, &format!("       CBL NOZWB\n{}", program("A", "01 X PIC X.", "DISPLAY X"))).programs[0]), []);
}


/// Measured with cobc 3.2: with COMP1"BINARY" COMP-1 is BINARY-SHORT SIGNED, without its
/// picture. The last such directive counts for the whole file, wherever it is.
#[test]
fn comp_1_of_gnucobol() {
    let a = program("A", "01 F COMP-1.\n01 B PIC 9(9)V99 COMP-1.\n01 N COMP-9.", "DISPLAY F");
    let sizes = |source: &str| {
        let m = model(Dialect::GnuCobol, source);
        ["F", "B", "N"].map(|n| size(&m.programs[0], n))
    };
    assert_eq!(sizes(&a), [4, 4, 4]);
    let binary = "      $SET COMP1\"BINARY\"\n";
    assert_eq!(sizes(&format!("{binary}{a}")), [2, 2, 4]);
    assert_eq!(sizes(&format!("{binary}{a}      $SET COMP1\"FLOAT\"\n")), [4, 4, 4]);
    assert_eq!(sizes(&format!("{a}{binary}")), [2, 2, 4]);
    let m = model(Dialect::GnuCobol, &format!("{a}{binary}"));
    let b = &m.programs[0].items[1];
    assert_eq!((&b.usage, b.picture.is_none()), (&Usage::Other("BINARY-SHORT SIGNED".into()), true));
    // Micro Focus: as S9(4) COMP (GUID-45C29E5B).
    let m = model(Dialect::MicroFocus, &format!("{binary}{a}"));
    assert_eq!(["F", "B"].map(|n| size(&m.programs[0], n)), [2, 2]);
    let b = &m.programs[0].items[1];
    assert_eq!((&b.usage, b.picture.as_ref().map(|p| (p.digits, p.signed))), (&Usage::Binary, Some((4, true))));
}

#[test]
fn national_or_dbcs() {
    let usage = |option: &str| model(Dialect::Ibm, &format!("{option}{}", program("A", "01 N PIC N(4).", "DISPLAY N"))).programs.remove(0).items.remove(0).usage;
    assert_eq!((usage(""), usage("       CBL NSYMBOL(DBCS)\n")), (Usage::National, Usage::Display1));
}

/// The example of "QUALIFY" in the Programming Guide of 6.4: `C OF A` and `A` are unique
/// only with `QUALIFY(EXTEND)`, `C OF B` by the rules of the standard as well.
#[test]
fn qualifiers() {
    let data = "01 A.\n  02 B.\n    03 C PIC X.\n    03 A PIC X.\n  02 C PIC X.";
    let ambiguous = |option: &str, procedure: &str| -> Vec<String> {
        let m = model(Dialect::Ibm, &format!("{option}{}", program("T", data, procedure)));
        told(&m.programs[0]).into_iter().map(|(_, t)| t.to_string()).collect()
    };
    assert_eq!(ambiguous("", "MOVE SPACE TO C OF A"), ["C OF A is ambiguous: it has 2 definitions"]);
    assert_eq!(ambiguous("       CBL QUALIFY(COMPAT)\n", "MOVE SPACE TO C OF A"), ["C OF A is ambiguous: it has 2 definitions"]);
    assert_eq!(ambiguous("       CBL QUALIFY(EXTEND)\n", "MOVE SPACE TO C OF A"), Vec::<String>::new());
    assert_eq!(ambiguous("", "MOVE SPACE TO A"), ["A is ambiguous: it has 2 definitions"]);
    assert_eq!(ambiguous("       CBL QUALIFY(EXTEND)\n", "MOVE SPACE TO A"), Vec::<String>::new());
    assert_eq!(ambiguous("", "MOVE SPACE TO C OF B C OF B OF A"), Vec::<String>::new());
    // cobc 3.2 says "'C IN A' is ambiguous; needs qualification", with any -std.
    let m = model(Dialect::GnuCobol, &program("T", data, "MOVE SPACE TO C OF A A"));
    let told: Vec<String> = told(&m.programs[0]).into_iter().map(|(_, t)| t.to_string()).collect();
    assert_eq!(told, ["C OF A is ambiguous: it has 2 definitions", "A is ambiguous: it has 2 definitions"]);
}

/// The test "ASSIGN directive" of cobc 3.2, which it compiles. A name in ASSIGN is made an item if it is
/// not declared, but not after ASSIGN"EXTERNAL", measured with cobc 3.2.
#[test]
fn assign_of_gnucobol() {
    let source = |first: &str, second: &str| {
        let text = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. prog.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{first}\n    SELECT f ASSIGN whatever\n        ORGANIZATION LINE SEQUENTIAL.\n{second}\n    SELECT g ASSIGN whatever\n        ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD  f.\n01  f-rec PIC XXX.\nFD  g.\n01  g-rec PIC XXX.\nPROCEDURE DIVISION.\n    MOVE \"out.txt\" TO whatever\n    OPEN OUTPUT f\n    CLOSE f.\nEND PROGRAM prog."
        );
        text.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect::<String>()
    };
    let issues = |text: String| model(Dialect::GnuCobol, &text).programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>();
    assert_eq!(issues(source("", "$SET ASSIGN \"EXTERNAL\"")), [""; 0]);
    let undefined = issues(source("$SET ASSIGN \"EXTERNAL\"", ""));
    assert!(undefined.iter().any(|i| i == "WHATEVER is not defined"), "{undefined:?}");
}

/// TRUNCINC is "$SET: Initial" (BRiMJM_KwBhc0QKOTiep9A of Visual COBOL 12.0; Initial:
/// lEF4ca4sYyeWktZC6C4gow): a `$SET TRUNCINC` or `NOTRUNCINC` in a program or between programs
/// refuses the program, through the options of the source; before the first line it is taken.
#[test]
fn late_truncinc_refused_bri_mjm() {
    let a = program("A", "01 B PIC 9.", "DISPLAY B");
    let b = program("B", "01 B PIC 9.", "DISPLAY B");
    let refused = |source: &str| {
        let m = model(Dialect::MicroFocus, source);
        m.programs.iter().flat_map(|p| p.refused.iter().map(|(_, why)| why.clone())).collect::<Vec<_>>()
    };
    let late = "which is not before the first line of COBOL code (BRiMJM_KwBhc0QKOTiep9A; Initial: lEF4ca4sYyeWktZC6C4gow)";
    for set in ["TRUNCINC\"12\"", "NOTRUNCINC"] {
        assert_eq!(refused(&format!("      $SET {set}\n{a}")), Vec::<String>::new(), "{set}");
        let (first, rest) = a.split_once('\n').unwrap();
        for source in [format!("{first}\n      $SET {set}\n{rest}"), format!("{a}      $SET {set}\n{b}")] {
            let why = refused(&source);
            assert!(why.len() == 1 && why[0].contains(set) && why[0].contains(late), "{source}\n{why:?}");
        }
    }
}

/// NOBWZSTAR (HRCDRHCDIR1L): BLANK WHEN ZERO of a picture with `*` is an error of `check`, `check.data.bwz-star`, at
/// the clause; with BWZSTAR, the default, it is none, nor without `*`.
#[test]
fn blank_when_zero_with_star_hrcdrhcdir1l() {
    let data = "01 E PIC ***9 BLANK WHEN ZERO.\n01 F PIC ZZZ9 BLANK WHEN ZERO.";
    let of = |set: &str| {
        let m = model(Dialect::MicroFocus, &format!("{set}{}", program("A", data, "DISPLAY E F")));
        m.programs[0].issues.iter().filter(|i| i.id == ids::DATA_BWZ_STAR).map(|i| (i.certainty, i.text.clone(), text_of(&i.node))).collect::<Vec<_>>()
    };
    let issues = of("      $SET NOBWZSTAR\n");
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert_eq!(issues[0].0, Certainty::Sure);
    assert_eq!(issues[0].1, "BLANK WHEN ZERO cannot be given for the picture ***9, which has *, with NOBWZSTAR (HRCDRHCDIR1L)");
    assert!(issues[0].2.to_uppercase().starts_with("BLANK"), "{:?}", issues[0].2);
    assert!(of("").is_empty());
    assert!(of("      $SET BWZSTAR\n").is_empty());
}
