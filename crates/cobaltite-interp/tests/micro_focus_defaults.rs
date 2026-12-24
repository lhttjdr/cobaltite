//! Defaults of the directives of Micro Focus which differ between 2.3, its updates and later versions, driven through
//! programs: PRESERVECASE (HRCDRHCDIRC9), FASTINIT (GUID-4ADDAE29), SOURCE-ENCODING (GUID-8D8BB85B), the placement of
//! ARITHMETIC (HRCDRHCDIR1A) and CHECKREFMOD (GUID-874F9C72, point UDI008). The pages are those of the Japanese
//! Enterprise Developer editions (tools/mf-manuals/ja-23-directive-changes.tsv). T0399.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

/// The programs of `source` (fixed format) under the syntax `syntax`, with `outside` as the directives from outside the
/// source and `levels` taken into the policy of unspecified behaviour.
fn lowered(source: &str, syntax: &str, outside: &[&str], levels: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
    let directives = std::sync::Arc::new(cobaltite_semantics::Directives::gather(&std::env::temp_dir(), None, None, &lines).unwrap());
    let options = Options { rules: std::sync::Arc::new(rules), directives, byte_order_mark: Some(false), ..Options::of(Dialect::MicroFocus) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn at(source: &str, syntax: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered(source, syntax, &[], &[])
}

/// What the programs show, or how they fail.
#[track_caller]
fn shown(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// A program in fixed format, with `$SET options` before it if there are any.
fn fixed(options: &str, data: &str, procedure: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    set + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."))
}

#[track_caller]
fn refused(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>, expected: &str) {
    let errors = programs.map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{expected}: {errors:?}");
}

/// HRCDRHCDIRC9: the default is NOPRESERVECASE, "or PRESERVECASE if the DIALECT"ENTCOBOL" compiler directive is set",
/// on the pages of Enterprise Developer 2.1, 2.2, 2.2 Update 1, 2.2 Update 2 and 2.3; PRESERVECASE from 2.3 Update 1 on.
/// DIALECT"ENTCOBOL" is refused here in any case (it sets COBFSTATCONV).
/// So there the data names of XML GENERATE are upper case unless PRESERVECASE is given, and PROPERTY, refused with
/// NOPRESERVECASE, is refused by default (JSON GENERATE, refused with it too, is no statement before level 19). Levels 16 and 17 are 2.2 and 2.2 Update 1; level 18
/// alone stands for 2.3 Update 2.
#[test]
fn preservecase_default_until_2_3_hrcdrhcdirc9() {
    let data = "01 Grp.\n   05 Ac-No PIC X VALUE 'x'.\n01 D PIC X(80).";
    let xml = "    XML GENERATE D FROM Grp\n    DISPLAY D";
    let plain = shown(at(&fixed("", data, xml), "MF"));
    assert!(plain.contains("<Grp>") && plain.contains("<Ac-No>x</Ac-No>"), "{plain}");
    let upper = plain.replace("Grp", "GRP").replace("Ac-No", "AC-NO");
    for syntax in ["MF:2.1", "MF:2.2", "MF:2.2U1", "MF:2.2U2", "MF:2.3", "MF:16", "MF:17"] {
        assert_eq!(shown(at(&fixed("", data, xml), syntax)), upper, "{syntax}");
        assert_eq!(shown(at(&fixed("PRESERVECASE", data, xml), syntax)), plain, "{syntax}");
        refused(at(&fixed("", "01 Fred PIC 9 PROPERTY.", "    DISPLAY Fred"), syntax), "not supported: PROPERTY with NOPRESERVECASE");
        let with = at(&fixed("PRESERVECASE", "01 Fred PIC 9 PROPERTY.", "    DISPLAY Fred"), syntax).err().unwrap_or_default();
        assert!(with.iter().all(|e| !e.contains("PROPERTY with NOPRESERVECASE")), "{syntax}: {with:?}");
    }
    for syntax in ["MF:2.3U1", "MF:2.3U2", "MF:18", "MF:3.0", "MF:11.0"] {
        assert_eq!(shown(at(&fixed("", data, xml), syntax)), plain, "{syntax}");
        assert_eq!(shown(at(&fixed("NOPRESERVECASE", data, xml), syntax)), upper, "{syntax}");
    }
}

/// GUID-4ADDAE29: NOFASTINIT is the default on the page of FASTINIT of Enterprise Developer 2.1 to 2.3 Update 2 (levels 16
/// to 18), FASTINIT from 3.0 on. With FASTINIT INITIALIZE gives the other elements of a table the FILLER of the first
/// (HRLHLHPDF90B); without it the FILLER items stay as they are. No book before level 16 names FASTINIT.
#[test]
fn fastinit_default_from_3_0_guid_4addae29() {
    let data = "01 T.\n  05 TE OCCURS 3.\n    10 FILLER PIC X.\n    10 TX PIC X.\n01 TV REDEFINES T PIC X(6).";
    let procedure = "    MOVE 'abcdef' TO TV\n    INITIALIZE T\n    DISPLAY '[' TV ']'";
    let (fast, standard) = ("[a a a ]\n", "[a c e ]\n");
    for syntax in ["MF:2.1", "MF:2.2", "MF:2.2U1", "MF:2.2U2", "MF:2.3", "MF:2.3U1", "MF:2.3U2", "MF:16", "MF:17", "MF:18", "MF:12"] {
        assert_eq!(shown(at(&fixed("", data, procedure), syntax)), standard, "{syntax}");
    }
    for syntax in ["MF:2.1", "MF:2.3", "MF:2.3U2", "MF:18"] {
        assert_eq!(shown(at(&fixed("FASTINIT", data, procedure), syntax)), fast, "{syntax}");
    }
    for syntax in ["MF:3.0", "MF:4.0", "MF:19", "MF:5.0", "MF:11.0", "MF"] {
        assert_eq!(shown(at(&fixed("", data, procedure), syntax)), fast, "{syntax}");
        assert_eq!(shown(at(&fixed("NOFASTINIT", data, procedure), syntax)), standard, "{syntax}");
    }
}

/// GUID-8D8BB85B: the default of SOURCE-ENCODING is "OEM" on the pages of Enterprise Developer 2.1 to 2.3 Update 1,
/// "ANSI" from 2.3 Update 2 on (level 18 alone). Without a byte order mark the data is then encoded as OEM, so that
/// RUNTIME-ENCODING"ANSI" converts characters other than ASCII, which is refused (GUID-12D27CD2), and RUNTIME-ENCODING"OEM"
/// does not.
#[test]
fn source_encoding_default_until_2_3_update_1_guid_8d8bb85b() {
    let program = |set: &str| format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY \"é\"\n    STOP RUN.\n")
        .lines()
        .map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") })
        .collect::<String>();
    let converts = "characters other than ASCII in alphanumeric literals when RUNTIME-ENCODING is not the encoding of the source";
    for syntax in ["MF:2.1", "MF:2.2", "MF:2.2U2", "MF:2.3", "MF:2.3U1", "MF:16", "MF:17"] {
        refused(at(&program("$SET RUNTIME-ENCODING\"ANSI\"\n"), syntax), converts);
        assert_eq!(shown(at(&program("$SET RUNTIME-ENCODING\"OEM\"\n"), syntax)), "é\n", "{syntax}");
        assert_eq!(shown(lowered(&program("$SET RUNTIME-ENCODING\"ANSI\"\n"), syntax, &["SOURCE-ENCODING\"ANSI\""], &[])), "é\n", "{syntax}");
    }
    for syntax in ["MF:2.3U2", "MF:18", "MF:3.0", "MF"] {
        assert_eq!(shown(at(&program("$SET RUNTIME-ENCODING\"ANSI\"\n"), syntax)), "é\n", "{syntax}");
        refused(at(&program("$SET RUNTIME-ENCODING\"OEM\"\n"), syntax), converts);
    }
}

/// HRCDRHCDIR1A: "$SET: 不可" on the page of ARITHMETIC of Enterprise Developer 2.2 and 2.2 Update 1 (levels 16 and 17
/// alone), "初期" in 2.1 and 2.2 Update 2 to 4.0. From outside the source it is taken.
#[test]
fn arithmetic_not_in_set_in_2_2_hrcdrhcdir1a() {
    let data = "01 N PIC 9(3) VALUE 7.";
    let procedure = "    DISPLAY N";
    let not_in_set = "not supported: the option ARITHMETIC\"MF\", in the source, as its page of 2.2 and 2.2 Update 1 does not let it be in $SET (HRCDRHCDIR1A of Enterprise Developer 2.2 and 2.2 Update 1: \"$SET: 不可\")";
    for syntax in ["MF:2.2", "MF:2.2U1", "MF:16", "MF:17"] {
        refused(at(&fixed("ARITHMETIC\"MF\"", data, procedure), syntax), not_in_set);
        assert_eq!(shown(lowered(&fixed("", data, procedure), syntax, &["ARITHMETIC\"MF\""], &[])), "007\n", "{syntax}");
    }
    for syntax in ["MF:2.1", "MF:2.2U2", "MF:2.3", "MF:2.3U2", "MF:18", "MF"] {
        assert_eq!(shown(at(&fixed("ARITHMETIC\"MF\"", data, procedure), syntax)), "007\n", "{syntax}");
    }
}

/// GUID-874F9C72 of Enterprise Developer 2.3 turns on the check of the bounds of reference modification but does not
/// tell what a failed check does: the point UDI008 of the registry, refused before anything runs, at the default and at
/// the other levels of the policy, as it has no value to take.
#[test]
fn checkrefmod_of_2_3_is_udi008_guid_874f9c72() {
    let source = fixed("CHECKREFMOD", "01 X PIC X(3) VALUE 'abc'.", "    DISPLAY X(2:1)");
    let point = "(UDI008 unspecified.directives.checkrefmod-failure-2x, unknown: ";
    for syntax in ["MF:2.2", "MF:2.3", "MF:17"] {
        for levels in [&[][..], &["UDI008=unguaranteed"], &["unguaranteed"], &["measured"]] {
            let errors = lowered(&source, syntax, &[], levels).map(|_| ()).unwrap_err();
            let why = "not supported: the option CHECKREFMOD, as the page of CHECKREFMOD of 2.3 (GUID-874F9C72 of Enterprise Developer 2.3) turns on the check of the bounds of reference modification but does not tell what a failed check does";
            assert!(errors.iter().any(|e| e.contains(why) && e.contains(point) && e.contains("no level accepts it")), "{syntax} {levels:?}: {errors:?}");
        }
    }
    for syntax in ["MF:2.3U1", "MF:18"] {
        let errors = at(&source, syntax).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("supported only for managed COBOL")) && errors.iter().all(|e| !e.contains("UDI008")), "{syntax}: {errors:?}");
    }
}
