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

/// `types.sort-registers`: SORT of files reads what the program moved to SORT-CORE-SIZE and the like (Enterprise COBOL 6.4 Language
/// Reference, pp. 21 to 30); for Micro Focus they hold only spaces or zeros (HRLHLHCLANU020). Without the rule the graph tells
/// that what sets and reads them is not known.
#[test]
fn registers_of_sort_by_rule_hrlhlhclanu020() {
    let source: String = "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F1 ASSIGN TO 'F1'.\n    SELECT F2 ASSIGN TO 'F2'.\n    SELECT SF ASSIGN TO 'SF'.\nDATA DIVISION.\nFILE SECTION.\nFD F1.\n01 R1 PIC X.\nFD F2.\n01 R2 PIC X.\nSD SF.\n01 SR.\n  05 SK PIC X.\nPROCEDURE DIVISION.\n    MOVE 9000 TO SORT-CORE-SIZE.\n    SORT SF ON ASCENDING KEY SK USING F1 GIVING F2.\n    GOBACK.\n"
        .lines().map(|l| format!("       {l}\n")).collect();
    let of = |rules: std::sync::Arc<Rules>| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&source);
        assert!(results.valid, "{:?}", results.errors);
        let mut model = analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::Ibm) });
        registers::add_registers(&mut model);
        let p = &model.programs[0];
        let register = p.registers.iter().find(|r| r.name == "SORT-CORE-SIZE").unwrap();
        (register.is_untold, p.uses.iter().filter(|u| u.item == register.item && u.access == Access::Read).count())
    };
    assert_eq!(of(Rules::of(Dialect::Ibm)), (false, 1));
    assert_eq!(of(Rules::of(Dialect::MicroFocus)), (false, 0));
    for dialect in [Dialect::Ibm, Dialect::MicroFocus] {
        assert_eq!(of(std::sync::Arc::new(Rules { sort_registers: None, ..(*Rules::of(dialect)).clone() })), (true, 0));
    }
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
    // P64 sets INTLEVEL"5" (HRCDRHCDIR92): a low INTLEVEL after it takes the items of more than 18 digits away, which are then
    // refused where they are; it is no more than a remark for the others.
    let long = |directives: &str, picture: &str| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&format!("      $SET {directives}\n{}", program("A", &format!("01 B PIC {picture} COMP."), "CONTINUE")));
        analyze(&results.tree.unwrap(), Options { rules: Rules::of(Dialect::MicroFocus).with_syntax("MF:VC-2.1"), ..Options::of(Dialect::MicroFocus) })
    };
    let needs = |m: &Model| m.programs[0].issues.iter().any(|i| i.text.contains("more than 18 digits, or 8 characters, need INTLEVEL\"4\""));
    assert!(!needs(&long("P64", "S9(20)")));
    let m = long("P64 INTLEVEL\"2\"", "S9(20)");
    assert!(needs(&m) && remarks(&m).len() == 1, "{:?}", m.programs[0].issues);
    let m = long("P64 INTLEVEL\"2\"", "S9(18)");
    assert!(!needs(&m) && remarks(&m).len() == 1, "{:?}", m.programs[0].issues);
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

/// BLANK WHEN ZERO is for an elementary item of USAGE DISPLAY which is numeric without S or numeric-edited, and S for a picture of
/// 9, V and P: HRLHLHPDF404, HRLHLHPDF40Q, HRLHLHPDF40G and message 0212 of Micro Focus; SC27-8713-03, pp. 195 and 218; X3.23-1985,
/// VI-22 and VI-30; ISO/IEC FCD 1989:2001, 13.16.8.2 and 13.16.38; RM/COBOL Language Reference 12, pp. 117 and 125; SC09-2539-11,
/// pp. 164 and 188; BKRFRFDATAS048 and BKRFRFDATAS041; B1WD-3304-05, pp. 155 and 167; HPE NonStop COBOL Manual, pp. 206 and 229.
#[test]
fn blank_when_zero_of_no_number_hrlhlhpdf404() {
    use std::sync::Arc;
    type Told = Vec<(Certainty, &'static str, String, String)>;
    const CLAUSE: &str = ids::DATA_BLANK_WHEN_ZERO;
    let parsed = |source: &str, options: Options| -> Told {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let model = analyze(&results.tree.unwrap(), options);
        let of_data = |i: &&Issue| i.id.starts_with("check.data.") || i.id.starts_with("check.types.") || i.id == ids::LAYOUT_LENGTH;
        model.programs.iter().flat_map(|p| &p.issues).filter(of_data).map(|i| (i.certainty, i.id, i.text.clone(), text_of(&i.node).to_uppercase())).collect()
    };
    let by = |rules: &Arc<Rules>, data: &str| parsed(&program("A", data, "CONTINUE"), Options { rules: rules.clone(), ..Options::of(Dialect::Ibm) });
    let of = |dialect: Dialect, data: &str| by(&Rules::of(dialect), data);
    let named = |syntax: Option<&str>| Arc::new(Rules { syntax: syntax.map(String::from), ..(*Rules::of(Dialect::Ibm)).clone() });

    // The orders 3 to 6 and 0, with the page of each dialect.
    let sign_of_rm = "RM/COBOL Language Reference 12, p. 117; not yet: the compile option S, with which the sign is a trailing +";
    let pages = [
        (Rules::of(Dialect::MicroFocus), "HRLHLHPDF404, HRLHLHPDF40Q", "HRLHLHPDF404; message 0212", "HRLHLHPDF40G"),
        (Rules::of(Dialect::Ibm), "SC27-8713-03, p. 195", "SC27-8713-03, p. 195", "SC27-8713-03, p. 218"),
        (Rules::of(Dialect::GnuCobol), "cobc 3.2, measured", "cobc 3.2, measured", "cobc 3.2, measured"),
        (Rules::of(Dialect::Iso1985), "X3.23-1985, VI-22", "UDT072", "X3.23-1985, VI-30"),
        (named(Some("ISO:2002")), "ISO/IEC FCD 1989:2001, 13.16.8.2", "ISO/IEC FCD 1989:2001, 13.16.8.2", "ISO/IEC FCD 1989:2001, 13.16.38"),
        (Rules::of(Dialect::Rm), "RM/COBOL Language Reference 12, p. 117", sign_of_rm, "RM/COBOL Language Reference 12, p. 125"),
        (named(Some("ILE")), "SC09-2539-11, p. 164", "SC09-2539-11, p. 164", "SC09-2539-11, p. 188"),
        (named(Some("ACU")), "BKRFRFDATAS048", "BKRFRFDATAS048", "BKRFRFDATAS041"),
        (Rules::of(Dialect::Fujitsu), "B1WD-3304-05, p. 155", "B1WD-3304-05, p. 155", "B1WD-3304-05, p. 167"),
        (named(Some("TANDEM")), "HPE NonStop COBOL Manual, p. 229", "", "HPE NonStop COBOL Manual, p. 206"),
        (Rules::of(Dialect::Hitachi), "", "", ""),
        (named(None), "", "", ""),
    ];
    let group = "it has items in it, and the clause is only for elementary items: write it at each number in the group";
    let no_number = "its picture X(3) is neither numeric nor numeric-edited: leave the clause out, or write the picture of a number, such as ZZ9";
    let usage = "its USAGE, its own or that of a group around it, is not DISPLAY";
    let shown = format!("{usage}: show the number through an item with an edited picture, such as ZZ9 BLANK WHEN ZERO");
    let left_out = format!("{usage}: leave the clause out");
    let sign = "its picture S99 has the sign S: write a picture which shows the sign, such as -99 or +99";
    let with = |text: String, page: &str| if page.is_empty() { (Certainty::Unsure, text) } else { (Certainty::Sure, format!("{text} ({page})")) };
    for (rules, clause, of_sign, edited) in &pages {
        let syntax = rules.syntax.as_deref().unwrap_or("no dialect");
        let usages = [("01 X PIC 9(3) COMP-3 BLANK WHEN ZERO.", &shown), ("01 X COMP-1 BLANK WHEN ZERO.", &shown), ("01 X INDEX BLANK WHEN ZERO.", &left_out), ("01 X POINTER BLANK WHEN ZERO.", &left_out)];
        let of_clause = [("01 X BLANK WHEN ZERO.\n    05 Y PIC 99.", group), ("01 X PIC X(3) BLANK WHEN ZERO.", no_number)].into_iter().chain(usages.map(|(data, why)| (data, why.as_str())));
        for (data, why) in of_clause {
            let (certainty, text) = with(format!("X cannot have BLANK WHEN ZERO, as {why}"), clause);
            // The size of COMP-1, INDEX and POINTER is not known for each dialect: that is told beside it, and is uncertain.
            let mut found = by(rules, data);
            found.retain(|f| f.1 != ids::LAYOUT_LENGTH || f.0 == Certainty::Sure);
            assert_eq!(found, [(certainty, CLAUSE, text, "BLANK WHEN ZERO".to_string())], "{syntax}: {data}");
        }
        let found = by(rules, "01 X PIC S99 BLANK WHEN ZERO.");
        if *of_sign == "UDT072" {
            assert!(found.len() == 1 && (found[0].0, found[0].1) == (Certainty::Sure, CLAUSE), "{found:?}");
            let start = "not supported: BLANK WHEN ZERO of X, whose picture S99 has the sign S: write a picture which shows the sign, such as -99 or +99 (UDT072 ";
            assert!(found[0].2.starts_with(start) && found[0].2.contains("blank-when-zero-with-sign: X3.23-1985, VI-22 and VI-30"), "{found:?}");
        } else {
            let (certainty, text) = with(format!("X cannot have BLANK WHEN ZERO, as {sign}"), of_sign);
            assert_eq!(found, [(certainty, CLAUSE, text, "BLANK WHEN ZERO".to_string())], "{syntax}");
        }
        let why = "the picture SZZ9 of X has S, which is only for a picture of 9, V and P: write - or + for the sign of an edited number, such as -ZZ9, or leave S out";
        let (certainty, text) = with(why.to_string(), edited);
        // Of two faults the picture is told first.
        for data in ["01 X PIC SZZ9.", "01 X PIC SZZ9 BLANK WHEN ZERO."] {
            assert_eq!(by(rules, data), [(certainty, ids::DATA_PICTURE, text.clone(), "SZZ9".to_string())], "{syntax}");
        }
        // NATIONAL is refused by the pages which have only DISPLAY beside it.
        let national = by(rules, "01 X PIC 99 NATIONAL BLANK WHEN ZERO.").into_iter().filter(|f| f.1 == CLAUSE).map(|f| f.2).collect::<Vec<_>>();
        let expected = if matches!(syntax, "ILE" | "TANDEM") { vec![format!("X cannot have BLANK WHEN ZERO, as {shown} ({clause})")] } else { Vec::new() };
        assert_eq!(national, expected, "{syntax}");
    }

    // Each clause is told once, where it is written.
    let mf = |data: &str| of(Dialect::MicroFocus, data);
    let ids_of = |found: &Told| found.iter().map(|f| f.1).collect::<Vec<_>>();
    assert_eq!(ids_of(&mf("01 T PIC S99 BLANK WHEN ZERO TYPEDEF.\n01 X USAGE T.\n01 Y USAGE T.")), [CLAUSE]);
    assert_eq!(ids_of(&mf("01 T TYPEDEF.\n    05 P PIC S99 BLANK WHEN ZERO.\n01 X USAGE T.\n01 Y USAGE T.")), [CLAUSE]);
    assert_eq!(ids_of(&of(Dialect::GnuCobol, "01 A PIC S99 BLANK WHEN ZERO.\n01 B SAME AS A.")), [CLAUSE]);
    let inner = program("B", "01 X PIC S99 BLANK WHEN ZERO.", "CONTINUE");
    let outer = program("A", "01 Y PIC 99.", "CONTINUE").replace("       END PROGRAM A.\n", &format!("{inner}       END PROGRAM A.\n"));
    assert_eq!(ids_of(&parsed(&outer, Options::of(Dialect::MicroFocus))), [CLAUSE]);

    // Beside a type: with its picture, and in place of the message that no clause can be given there, which stays where the type is right.
    for (dialect, typed) in [(Dialect::MicroFocus, "USAGE"), (Dialect::Ibm, "TYPE"), (Dialect::GnuCobol, "TYPE"), (Dialect::Iso1985, "TYPE")] {
        let beside = |picture: &str| of(dialect, &format!("01 T PIC {picture} TYPEDEF.\n01 X {typed} T BLANK WHEN ZERO."));
        let found = beside("S99");
        assert!(found.len() == 1 && (found[0].0, found[0].1) == (Certainty::Sure, CLAUSE), "{dialect:?} {found:?}");
        assert_eq!(ids_of(&beside("99")), [ids::TYPES_REFUSED], "{dialect:?}");
    }

    // Left to other messages.
    let star = parsed(&format!("      $SET NOBWZSTAR\n{}", program("A", "01 X PIC **9 COMP BLANK WHEN ZERO.", "CONTINUE")), Options::of(Dialect::MicroFocus));
    assert!(ids_of(&star).contains(&ids::DATA_BWZ_STAR) && !ids_of(&star).contains(&CLAUSE), "{star:?}");
    for data in ["01 X PIC SZZ9 COMP.", "01 X PIC X(3) COMP BLANK WHEN ZERO.", "01 X BLANK WHEN ZERO."] {
        let found = of(Dialect::Ibm, data);
        assert!(found.len() == 1 && (found[0].0, found[0].1) == (Certainty::Sure, ids::LAYOUT_LENGTH), "{data} {found:?}");
    }
    let nchar = parsed(&format!("      $SET NCHAR\n{}", program("A", "01 X PIC N USAGE NCHAR BLANK WHEN ZERO.", "CONTINUE")), Options::of(Dialect::MicroFocus));
    assert!(!ids_of(&nchar).contains(&CLAUSE), "{nchar:?}");

    // What Pro*COBOL makes of VARYING is a group.
    let varying = |data: &str| parsed(&program("A", data, "CONTINUE"), Options { pro_cobol: true, ..Options::of(Dialect::MicroFocus) });
    let found = varying("01 X PIC X(5) VARYING BLANK WHEN ZERO.");
    assert!(ids_of(&found) == [CLAUSE] && found[0].2.contains("it has items in it"), "{found:?}");
    let found = varying("01 X PIC SX(5) VARYING.");
    assert!(ids_of(&found) == [ids::DATA_PICTURE] && found[0].2.contains("the picture SX(5) of X has S"), "{found:?}");

    // ISO:1985 has no rule for the sizes, nor for a picture by VALUE: the clause is wrong all the same.
    for data in ["PIC 9(4) COMP", "PIC 9(3) COMP-3", "INDEX", "POINTER", "VALUE \"ABC\""] {
        let found = of(Dialect::Iso1985, &format!("01 X {data} BLANK WHEN ZERO."));
        assert_eq!(found.iter().filter(|f| f.0 == Certainty::Sure).map(|f| f.1).collect::<Vec<_>>(), [CLAUSE], "{data} {found:?}");
    }
    let found = of(Dialect::Iso1985, "01 X USAGE NOSUCH BLANK WHEN ZERO.");
    assert_eq!(found.iter().map(|f| (f.0, f.1)).collect::<Vec<_>>(), [(Certainty::Unsure, ids::LAYOUT_LENGTH)], "{found:?}");

    // With a gap the lost text can be a clause or a level.
    let found = mf("    COPY NOSUCH.\n01 X PIC S99 BLANK WHEN ZERO.");
    assert!(found.iter().any(|f| (f.0, f.1) == (Certainty::Unsure, CLAUSE)), "{found:?}");

    // Entries of reports and screens, which are no items.
    let report = |entry: &str| mf(&format!("01 N PIC 99.\nREPORT SECTION.\nRD R.\n01 D TYPE DETAIL LINE PLUS 1.\n    05 COL 1 {entry}."));
    let screen = |dialect: Dialect, entry: &str| of(dialect, &format!("01 N PIC 99.\nSCREEN SECTION.\n01 S.\n    05 LINE 1 COL 1 {entry}."));
    let in_both = |entry: &str| [report(&format!("{entry} SOURCE N")), screen(Dialect::MicroFocus, &format!("{entry} FROM N")), screen(Dialect::GnuCobol, &format!("{entry} FROM N"))];
    for (entry, id, words) in [
        ("PIC S99 BLANK WHEN ZERO", CLAUSE, "FILLER cannot have BLANK WHEN ZERO, as its picture S99 has the sign S"),
        ("PIC X(3) BLANK WHEN ZERO", CLAUSE, "FILLER cannot have BLANK WHEN ZERO, as its picture X(3) is neither numeric nor numeric-edited"),
        ("PIC SZZ9", ids::DATA_PICTURE, "the picture SZZ9 of FILLER has S, which is only for a picture of 9, V and P"),
    ] {
        for found in in_both(entry) {
            assert!(found.len() == 1 && (found[0].0, found[0].1) == (Certainty::Sure, id) && found[0].2.starts_with(words), "{entry} {found:?}");
        }
    }
    for entry in ["PIC 99 BLANK WHEN ZERO", "PIC -99 BLANK WHEN ZERO", "PIC ZZ9 BLANK WHEN ZERO", "PIC S99"] {
        in_both(entry).iter().for_each(|found| assert!(found.is_empty(), "{entry} {found:?}"));
    }
    let found = mf("01 N PIC 99.\nREPORT SECTION.\nRD R.\n01 D TYPE DETAIL LINE PLUS 1 BLANK WHEN ZERO.\n    05 COL 1 PIC 99 SOURCE N.");
    assert!(ids_of(&found) == [CLAUSE] && found[0].2.starts_with("D cannot have BLANK WHEN ZERO, as it has items in it"), "{found:?}");
    assert!(report("VALUE \"x\" BLANK WHEN ZERO").is_empty());
    let on_group = |dialect: Dialect, below: &str| of(dialect, &format!("01 N PIC 99.\nSCREEN SECTION.\n01 S BLANK WHEN ZERO.\n    05 H.\n        10 LINE 1 COL 1 {below}."));
    let found = on_group(Dialect::GnuCobol, "PIC 99 FROM N");
    assert!(ids_of(&found) == [CLAUSE] && found[0].2.starts_with("S cannot have BLANK WHEN ZERO, as it has items in it"), "{found:?}");
    // [MF] It counts for the items in the group which can have it (HRLHLHPDF501, HRLHLHPDF506), and nothing is wrong with it.
    for below in ["PIC 99 FROM N", "PIC ZZ9 FROM N", "VALUE \"HELLO\"", "PIC XX FROM N", "PIC 99 FROM N BLANK WHEN ZERO", "PIC S99 SIGN TRAILING SEPARATE FROM N"] {
        assert!(on_group(Dialect::MicroFocus, below).is_empty(), "{below}");
    }
    // The rules of Micro Focus for a source of another dialect: the pages are not about it, and the clause is not done.
    let data = "01 N PIC 99.\nSCREEN SECTION.\n01 S BLANK WHEN ZERO.\n    05 LINE 1 COL 1";
    for (syntax, below, count) in [("ACU", "PIC 99 FROM N", 1), ("RM", "PIC 99 FROM N", 1), ("GC", "PIC 99 FROM N", 1), ("ACU", "PIC XX FROM N", 0), ("ACU", "PIC 99 FROM N BLANK WHEN ZERO", 0), ("MF:LEVEL-12", "PIC 99 FROM N", 0)] {
        let rules = cobaltite_semantics::Rules::of(Dialect::MicroFocus).with_syntax(syntax);
        let found = parsed(&program("A", &format!("{data} {below}."), "CONTINUE"), Options { rules, ..Options::of(Dialect::MicroFocus) });
        assert!(found.len() == count && found.iter().all(|f| f.1 == CLAUSE && f.2.starts_with("not yet: BLANK WHEN ZERO of the screen group S")), "{syntax} {below} {found:?}");
    }
    for dialect in [Dialect::MicroFocus, Dialect::GnuCobol] {
        for entry in ["VALUE \"x\" BLANK WHEN ZERO", "BELL BLANK WHEN ZERO", "BLANK WHEN ZERO"] {
            assert!(screen(dialect, entry).is_empty(), "{dialect:?} {entry}");
        }
    }

    // What is right: the clause with 9, V, P and the symbols of an edited number, S with 9, V and P, and a separator comma behind them.
    for picture in ["99", "9V99", "99PP", "+99", "-99", "99DB", "99CR", "$$9", "ZZ9.99", "**9"] {
        assert!(mf(&format!("01 X PIC {picture} BLANK WHEN ZERO.")).is_empty(), "{picture}");
    }
    for data in ["PIC S9(4)V99", "PIC SPP9", "PIC S9PP", "PIC S99, .", "PIC S99, COMP", "PIC 99, BLANK WHEN ZERO"] {
        assert!(mf(&format!("01 X {}.", data.trim_end_matches('.'))).is_empty(), "{data}");
    }
    // Without a space the comma is a symbol of the picture.
    let comma = mf("01 X PIC S99,.");
    assert!(ids_of(&comma) == [ids::DATA_PICTURE] && comma[0].2.starts_with("the picture S99, of X has S"), "{comma:?}");
    assert!(mf("01 G COMP.\n    05 X PIC 9(4) DISPLAY BLANK WHEN ZERO.").is_empty());
    assert!(of(Dialect::Ibm, "01 X PIC 99 NATIONAL BLANK WHEN ZERO.").is_empty());
}

/// The point UDT076: ISO/IEC FCD 1989:2001 wants the period of the entry "immediately" behind a picture which ends with a comma or a
/// period (13.16.38, rule 8, p. 321), and allows spaces there (item 101, p. 837); COBOL2002 of Hitachi (3021-3-605-60) has its functions.
/// Enterprise COBOL 6.4 has the symbol in the picture (Language Reference, p. 794), where the picture is valid with it (pp. 211 and 221).
#[test]
fn a_space_before_the_period_of_a_picture_udt076() {
    use cobaltite_parser::Dialect as Syntax;
    // The issues of the pictures, and the pictures of the items.
    let of = |name: &str, dialect: Dialect, data: &str, accepted: bool| {
        let syntax = Syntax::from_name(name).unwrap();
        let mut rules = (*Rules::of(dialect).with_syntax(&syntax.full_name())).clone();
        if accepted {
            rules.unspecified.take("UDT076=unguaranteed").unwrap();
        }
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: Some(syntax), ..Default::default() }).unwrap();
        let results = parser.parse_string(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n    STOP RUN.\n"));
        assert!(results.valid, "{:?}\n{data}", results.errors);
        let model = analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(dialect) });
        let p = &model.programs[0];
        let told: Vec<_> = p.issues.iter().filter(|i| i.id == ids::DATA_PICTURE).map(|i| (i.certainty, i.text.clone(), text_of(&i.node))).collect();
        let pictures: Vec<String> = p.items.iter().filter_map(|i| i.picture.as_ref()).map(|p| p.text.clone()).collect();
        (told, pictures)
    };
    let words = |picture: &str, what: &str| {
        let without = &picture[..picture.len() - 1];
        format!("not supported: the picture {picture} with a space between its last symbol and the period of the entry: write PIC {picture}. for an item which shows the {what}, or PIC {without}. for one without it (UDT076 ")
    };
    for (name, dialect) in [("ISO:2002", Dialect::Iso1985), ("ISO:2014", Dialect::Iso1985), ("HITACHI", Dialect::Hitachi)] {
        for (picture, what) in [("99,", "comma"), ("99.", "period"), ("9.99,", "comma"), ("--,", "comma"), ("9(N),", "comma"), ("-(N),", "comma"), ("+(N).", "period")] {
            let item = picture.replace('N', "3");
            for (data, item) in [
                (format!("78 N VALUE 3.\n01 X PIC {picture} ."), Some(item.as_str())),
                (format!("01 M PIC 99.\nREPORT SECTION.\nRD R.\n01 D TYPE DETAIL LINE PLUS 1.\n    05 COL 1 SOURCE M PIC {picture} ."), None),
                (format!("01 M PIC 99.\nSCREEN SECTION.\n01 S.\n    05 LINE 1 COL 1 FROM M PIC {picture} ."), None),
            ] {
                if name == "HITACHI" && data.contains("SCREEN") || data.contains("REPORT") && picture.contains('N') || data.contains("SCREEN") && picture.contains('N') {
                    continue;
                }
                let (told, pictures) = of(name, dialect, &data, false);
                assert!(told.len() == 1 && told[0].0 == Certainty::Sure && told[0].1.starts_with(&words(picture, what)) && told[0].2 == picture, "{name} {data}: {told:?}");
                assert_eq!(pictures.last().map(String::as_str), Some(item.unwrap_or("99")), "{name} {data}");
                assert!(of(name, dialect, &data, true).0.is_empty(), "{name} {data}");
            }
        }
        // Valid without the symbol alone, or with the period right behind it: one reading.
        for (data, expected) in [("PIC X(3), .", "X(3)"), ("PIC S99. .", "S99"), ("PIC 9.99. .", "9.99"), ("PIC ZZ9CR, .", "ZZ9CR"), ("PIC ZZ9-. .", "ZZ9-"), ("PIC 99P, .", "99P"), ("PIC PP99. .", "PP99"), ("PIC 99,.", "99,"), ("PIC 99.", "99")] {
            let (told, pictures) = of(name, dialect, &format!("01 X {data}"), false);
            assert!(told.is_empty() && pictures == [expected], "{name} {data}: {told:?} {pictures:?}");
        }
    }
    // The constant has its value: with 1 the sign is a fixed one, with nothing behind it.
    let (told, pictures) = of("ISO:2002", Dialect::Iso1985, "78 N VALUE 1.\n01 X PIC 9-(N), .", false);
    assert!(told.is_empty() && pictures == ["9-(1)"], "{told:?} {pictures:?}");
    let (told, pictures) = of("IBM", Dialect::Ibm, "78 N VALUE 3.\n01 X PIC -(N), .", false);
    assert!(told.is_empty() && pictures == ["-(3),"], "{told:?} {pictures:?}");
    // By the dialect of the source, and not by that of the rules.
    for (name, dialect, is_told) in [("ISO:2002", Dialect::Ibm, true), ("ISO:2002", Dialect::MicroFocus, true), ("HITACHI", Dialect::Ibm, true), ("IBM", Dialect::MicroFocus, false), ("IBM", Dialect::Iso1985, false), ("IBM:6.4", Dialect::MicroFocus, false), ("MF", Dialect::Ibm, false)] {
        let (told, _) = of(name, dialect, "01 X PIC 99, .", false);
        assert_eq!(told.iter().filter(|t| t.1.contains("(UDT076 ")).count(), usize::from(is_told), "{name} {dialect:?}: {told:?}");
    }
    for (name, dialect, expected) in [("IBM", Dialect::Ibm, ["99,", "99.", "-(3),", "PP99,"]), ("MF", Dialect::MicroFocus, ["99", "99", "-(3)", "PP99"]), ("ISO:1985", Dialect::Iso1985, ["99", "99", "-(3)", "PP99"])] {
        let (told, pictures) = of(name, dialect, "01 X PIC 99, .\n01 Y PIC 99. .\n01 Z PIC -(3), .\n01 W PIC PP99, .", false);
        assert!(told.is_empty() && pictures == expected, "{name}: {told:?} {pictures:?}");
    }
}

/// PICTURE "can be specified only at the elementary item level" (HRLHLHPDF40G; Enterprise COBOL 6.4, SC27-8713-03, p. 207): an
/// error at the clause of a group, for every dialect; not of an item with only a level 88 or 66 after it.
#[test]
fn picture_of_a_group_hrlhlhpdf40g() {
    let of = |dialect: Dialect, data: &str| {
        let m = model(dialect, &program("A", data, "CONTINUE"));
        let found = m.programs[0].issues.iter().filter(|i| i.id == ids::DATA_PICTURE);
        found.map(|i| (i.certainty, i.text.clone(), text_of(&i.node))).collect::<Vec<_>>()
    };
    for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol, Dialect::Fujitsu] {
        let found = of(dialect, "01 G.\n    02 H PIC X(3).\n        03 I PIC X.");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, Certainty::Sure);
        assert_eq!(found[0].1, "H cannot have a PICTURE clause, as it has items in it, and the clause is only for elementary items");
        assert!(found[0].2.to_uppercase().starts_with("PIC"), "{found:?}");
        assert!(of(dialect, "01 G.\n    02 H PIC X(3).\n        88 C VALUE \"ABC\".\n    02 I PIC X.\n    66 J RENAMES H THRU I.").is_empty());
    }
}

/// "In the same source element, the externalized name" of an EXTERNAL entry "must not be the same as the externalized name of any
/// other entry that includes the EXTERNAL clause" (HRLHLHPDF409): an error at the clause of the second, `check.data.external-name`.
#[test]
fn external_names_of_a_program_differ_hrlhlhpdf409() {
    let of = |dialect: Dialect, source: &str| {
        let m = model(dialect, source);
        let of_program = |p: &Program| p.issues.iter().filter(|i| i.id == ids::DATA_EXTERNAL_NAME).map(|i| (i.certainty, i.text.clone(), text_of(&i.node))).collect::<Vec<_>>();
        m.programs.iter().map(of_program).collect::<Vec<_>>()
    };
    let one = |data: &str| of(Dialect::MicroFocus, &program("A", data, "CONTINUE")).remove(0);
    let told = |name: &str, external: &str, other: &str| {
        format!("{name} has the external name {external}, as {other} has, but those of a program have to differ (HRLHLHPDF409)")
    };
    let two = one("01 R1 PIC X EXTERNAL AS \"SHARED\".\n01 R2 PIC X EXTERNAL BY \"SHARED\".");
    assert_eq!(two.len(), 1, "{two:?}");
    assert_eq!((two[0].0, two[0].1.as_str()), (Certainty::Sure, told("R2", "SHARED", "R1").as_str()));
    assert!(two[0].2.contains("SHARED"), "{two:?}");
    // The literal of one is the name of the other, which is folded to capitals; the letters of the literal count (HRLHLHCLANU005).
    for (name, literal, external) in [("R1", "\"R1\"", "R1"), ("r1", "\"R1\"", "R1"), ("R1", "X\"5231\"", "R1"), ("R1", "\"R\" & \"1\"", "R1")] {
        let two = one(&format!("01 {name} PIC X EXTERNAL.\n01 R2 PIC X EXTERNAL AS {literal}."));
        assert_eq!(two.iter().map(|i| i.1.clone()).collect::<Vec<_>>(), [told("R2", external, "R1")], "{literal}");
    }
    assert!(one("01 R1 PIC X EXTERNAL.\n01 R2 PIC X EXTERNAL AS \"r1\".").is_empty());
    assert!(one("01 R1 PIC X EXTERNAL AS \"rec\".\n01 R2 PIC X EXTERNAL AS \"REC\".").is_empty());
    assert_eq!(one("01 R PIC X EXTERNAL.\n01 R PIC X EXTERNAL.").len(), 1);
    // Not of an item without the clause, nor of two whose external names differ.
    assert!(one("01 R1 PIC X.\n01 R2 PIC X EXTERNAL AS \"R1\".").is_empty());
    assert!(one("01 R1 PIC X EXTERNAL AS \"X1\".\n01 R2 PIC X EXTERNAL AS \"R1\".").is_empty());
    // Two programs, one in the other too, are two source elements.
    let shared = "01 R1 PIC X EXTERNAL AS \"SHARED\".";
    let apart = program("A", shared, "CONTINUE") + &program("B", shared, "CONTINUE");
    assert!(of(Dialect::MicroFocus, &apart).iter().all(Vec::is_empty));
    let inner = program("B", shared, "CONTINUE");
    let outer = program("A", shared, "CONTINUE").replace("       END PROGRAM A.", &format!("{inner}       END PROGRAM A."));
    let nested = of(Dialect::MicroFocus, &outer);
    assert!(nested.len() == 2 && nested.iter().all(Vec::is_empty), "{nested:?}");
    // A record and a file.
    let file = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN \"F\".\n       DATA DIVISION.\n       FILE SECTION.\n       FD F EXTERNAL.\n       01 FR PIC X.\n       WORKING-STORAGE SECTION.\n       01 R PIC X EXTERNAL AS \"F\".\n       PROCEDURE DIVISION.\n           GOBACK.\n";
    assert_eq!(of(Dialect::MicroFocus, file)[0].iter().map(|i| i.1.clone()).collect::<Vec<_>>(), [told("R", "F", "F")]);
    // The cut of IDENTIFIERLEN is told only where it is the reason: not beside a literal, nor for a name given twice.
    let (long, literal) = ("CUSTOMER-BALANCE-OF-LAST-MONTH-2024", "CUSTOMER-BALANCE-OF-LAST-MONTH");
    let cut = |data: &str| {
        // The parser cuts the words, by its dialect.
        let config = ParserConfig { format: SourceFormat::FIXED, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_string(&format!("      $SET IDENTIFIERLEN\"30\"\n{}", program("A", data, "CONTINUE")));
        let m = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        let found: Vec<_> = m.programs[0].issues.iter().filter(|i| i.id == ids::DATA_EXTERNAL_NAME).map(|i| i.text.clone()).collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("those of a program have to differ (HRLHLHPDF409)"), "{found:?}");
        found[0].contains("cuts their names (GUID-E0DE015B)")
    };
    assert!(cut(&format!("01 {long} PIC X EXTERNAL.\n01 {literal}-X PIC X EXTERNAL.")));
    assert!(cut(&format!("01 {long} PIC X EXTERNAL.\n01 {literal} PIC X EXTERNAL.")) && cut(&format!("01 {literal} PIC X EXTERNAL.\n01 {long} PIC X EXTERNAL.")));
    assert!(!cut(&format!("01 {long} PIC X EXTERNAL.\n01 R PIC X EXTERNAL AS \"{literal}\".")));
    assert!(!cut(&format!("01 R PIC X EXTERNAL AS \"{literal}\".\n01 {long} PIC X EXTERNAL.")));
    assert!(!cut(&format!("01 {long} PIC X EXTERNAL AS \"S\".\n01 {literal}-X PIC X EXTERNAL AS \"S\".")));
    assert!(!cut(&format!("01 {long} PIC X EXTERNAL.\n01 {long} PIC X EXTERNAL.")));
    // The page is of Micro Focus.
    assert!(of(Dialect::GnuCobol, &program("A", "01 R1 PIC X EXTERNAL AS \"S\".\n01 R2 PIC X EXTERNAL AS \"S\".", "CONTINUE"))[0].is_empty());
}

/// `check` tells a name with # after its start once, and not that a part of it is not defined (HRLHLHCLANU002, HRLHLHCLANU005).
#[test]
fn number_sign_within_a_name_hrlhlhclanu002() {
    let of = |data: &str, procedure: &str| {
        let m = model(Dialect::MicroFocus, &program("A", data, procedure));
        m.programs[0].issues.iter().filter(|i| i.id.starts_with("check.names") || i.id.starts_with("check.layout")).map(|i| (i.id, i.certainty, text_of(&i.node))).collect::<Vec<_>>()
    };
    let told = [(ids::NAMES_NUMBER_SIGN, Certainty::Sure, "A".to_string())];
    let upper = |all: Vec<(&'static str, Certainty, String)>| all.into_iter().map(|(id, c, t)| (id, c, t.to_uppercase())).collect::<Vec<_>>();
    assert_eq!(upper(of("01 G.\n  05 a#c PIC 9.", "MOVE 1 TO a#c DISPLAY a#c")), told);
    assert!(of("01 #c PIC 9.\n01 #1st PIC 9.\n01 a PIC X(3) VALUE 'a#c'.", "MOVE #c TO #1st DISPLAY a #c").is_empty());
    // In EXEC SQL the names are those of the database.
    assert!(of("01 a PIC X.", "EXEC SQL SELECT emp#x INTO :a FROM t#u END-EXEC").iter().all(|i| i.0 != ids::NAMES_NUMBER_SIGN));
    // With ACU, B#, O#, X# and H# write numbers (GUID-E09B1605); other names are told as without it.
    let signs = |set: &str, number: &str| {
        let m = model(Dialect::MicroFocus, &format!("{set}{}", program("A", "01 N PIC 9(10).", &format!("MOVE {number} TO N"))));
        m.programs[0].issues.iter().filter(|i| i.id == ids::NAMES_NUMBER_SIGN).count()
    };
    for number in ["B#101", "O#377", "X#00FF", "x#ff", "H#FF"] {
        assert_eq!((signs("      $SET ACU\n", number), signs("", number)), (0, 1), "{number}");
    }
    assert_eq!(signs("      $SET ACU\n", "a#c"), 1);
}

/// With QUALIFY(EXTEND) ("QUALIFY" in the Programming Guide of 6.4, p. 400) a report group needs no qualifier beside an item in a group, but
/// beside one of level 01 or a group of another report it does; `D1 OF R1` (SC26-4301-03, p. 213) is the group with each option.
#[test]
fn qualify_beside_a_report_group_sc26_4301_page_213() {
    let wrong = |option: &str, procedure: &str| -> Vec<String> {
        let data = "01 D1 PIC X.\nREPORT SECTION.\nRD R1 CONTROL IS FINAL.\n01 D1 TYPE DETAIL LINE PLUS 1.\n 02 COLUMN 1 PIC X VALUE 'A'.";
        let m = model(Dialect::Ibm, &format!("{option}{}", program("T", data, procedure)));
        m.programs[0].issues.iter().filter(|i| !i.certainty.is_remark()).map(|i| i.text.clone()).collect()
    };
    for option in ["", "       CBL QUALIFY(EXTEND)\n"] {
        assert_eq!(wrong(option, "GENERATE D1 OF R1"), Vec::<String>::new(), "{option}");
        assert_eq!(wrong(option, "GENERATE D1 OF R2"), ["D1 OF R2 is not defined"], "{option}");
    }
    assert_eq!(wrong("", "MOVE SPACE TO D1"), ["D1 is ambiguous: it has 2 definitions"]);
    assert_eq!(wrong("       CBL QUALIFY(EXTEND)\n", "MOVE SPACE TO D1"), ["D1 is ambiguous: it has 2 definitions"]);
    let of = |data: &str| {
        let m = model(Dialect::Ibm, &format!("       CBL QUALIFY(EXTEND)\n{}", program("T", data, "GENERATE D1")));
        told(&m.programs[0]).len()
    };
    let report = "RD R1 CONTROL IS FINAL.\n01 D1 TYPE DETAIL LINE PLUS 1.\n 02 COLUMN 1 PIC X VALUE 'A'.";
    assert_eq!(of(&format!("01 G.\n 02 D1 PIC X.\nREPORT SECTION.\n{report}")), 0);
    assert_eq!(of(&format!("01 G PIC X.\nREPORT SECTION.\n{report}\n{}", report.replace("R1", "R2"))), 1);
}

/// The names which qualify are references too, each once: `R1` in `D1 OF R1` to the report, `FT` in `S OF FT OF R1` to the group of R1,
/// though R2 has a group of that name (HRLHLHRWRI17, HRLHLHRWRI10, HRLHLHRWRI0Q).
#[test]
fn qualifiers_of_report_names_are_references_hrlhlhrwri17() {
    let report = |n: u32| {
        format!("RD R{n} CONTROL IS FINAL.\n01 D1 TYPE DETAIL LINE PLUS 1.\n 02 COLUMN 1 PIC 9 SOURCE A.\n01 FT TYPE CONTROL FOOTING FINAL LINE PLUS 1.\n 02 S COLUMN 1 PIC 9 SUM A UPON D1 OF R{n}.\n")
    };
    let data = format!("01 A PIC 9.\nREPORT SECTION.\n{}{}", report(1), report(2));
    let m = model(Dialect::MicroFocus, &program("T", data.trim_end(), "GENERATE D1 OF R2 MOVE S OF FT OF R1 TO A"));
    let p = &m.programs[0];
    assert!(told(p).is_empty(), "{:?}", told(p));
    let place = |i: usize| (p.others[i].name.as_str(), p.others[i].in_report.as_ref().map(|r| p.others[r.report].name.as_str()));
    let of = |r: &Reference| if let Outcome::Resolved(Target { definition: Definition::Other(i), .. }) = r.outcome { Some(place(i)) } else { None };
    let mut found: Vec<_> = p.references.iter().filter_map(of).collect();
    found.sort();
    let (r1, r2) = (Some("R1"), Some("R2"));
    // UPON in each report, GENERATE, and MOVE.
    assert_eq!(found, [("D1", r1), ("D1", r2), ("D1", r2), ("FT", r1), ("R1", None), ("R1", None), ("R2", None), ("R2", None), ("S", r1)]);
}
