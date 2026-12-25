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

/// The directives of Micro Focus whose behaviour their pages do not tell, each a point of the registry of behaviour no
/// manual settles with no value to take (crates/cobaltite-rules/unspecified/directives.toml, ledger T0361): a program
/// which gives one in `$SET` is refused before anything runs, with the text it had and the code of the point, at the
/// default level and at every other level of the policy. The pages searched, by code: UDI003 HRCDRHCDIR39, HRCDRHCDIR3A,
/// HRLHLHNOTN; UDI004 GUID-E09B1605; UDI005 HRCDRHCDIR3F, HRCDRHCDIR1R; UDI010 HRDBRHSQLO0K; UDI011 HRDBRHSQLO0C,
/// HRDBRHSQLO0S; UDI012 HRDBRHSQLO0P; UDI013 GUID-9EF40673; UDI014 HRCDRHCDIR8Z; UDI015 HRCDRHCDIR2B,
/// UzGKIpm87v9hkZzljl_NVA; UDI016 HRCDRHCDIR1Z; UDI017 and UDI018 HRCDRHCDIR35; UDI019 HRCDRHCDIR5R; UDI020 to UDI027
/// the cyadir of Object COBOL 4.1 and the directives of Server Express (at level 12, where they are); UDI028 GUID-E8684D0C;
/// UDI029 GUID-F509BF2B; UDI030 HRCDRHCDIR3O; UDI031 HRCDRHCDIR90; UDI032 HRCDRHCDIR8K; UDI033 HRCDRHCDIR2K; UDI034
/// HRCDRHCDIR30; UDI035 HRCDRHCDIR3Q; UDI036 GUID-757FB533; UDI037 HRCDRHCDIR0Z; UDI038 HRCDRHCDIR47, HRLHLHPDF804;
/// UDI039 HRCDRHCDIR4R; UDI040 HRCDRHCDIR5A.
#[test]
fn directives_no_page_tells_are_refused_at_every_level_udi_hrcdrhcdir90_hrcdrhcdir35_guid_757fb533() {
    let cases = [
        ("MF", "FLAG\"SAA\" FLAGAS\"E\"", "UDI003", "as what SAA lacks is not known"),
        ("MF", "ACU NOACU", "UDI004", "the option NOACU, after ACU"),
        ("MF", "FOLDCALLNAME\"UPPER\" CASE", "UDI005", "the option CASE, as FOLD-CALL-NAME is not known with CASE"),
        ("MF", "SQL(ESQLVERSION=2.0) SQL(ESQLVERSION=3.0)", "UDI010", "does not tell whether another value takes them back"),
        ("MF", "SQL(CONCAT=124)", "UDI011", "do not tell what the character then becomes"),
        ("MF", "SQL(INIT)", "UDI012", "connects at the start"),
        ("MF", "SQL(NOSAVE-RETURN-CODE)", "UDI013", "what RETURN-CODE then gets"),
        ("MF", "ODOOSVS", "UDI014", "the option ODOOSVS, as no manual tells which changes of the object of OCCURS DEPENDING ON count"),
        ("MF", "CURRENCY-SIGN\"102\"", "UDI015", "as it is a lower-case letter"),
        ("MF", "COMP\"UNPACKED\"", "UDI016", "the bytes of its digits and of its sign are not told"),
        ("MF", "FDCLEAR\"2\"", "UDI017", "whether the first OPEN is that of the file or of the run"),
        ("MF", "FDCLEAR\"3\"", "UDI018", "which files are print files"),
        ("MF", "RM\"BEEP\"", "UDI019", "whether it sets RM\"ANSI\" as well"),
        ("MF:12", "CICSOPTIMIZE", "UDI020", "BLL cells of CICS"),
        ("MF:12", "BADSIGNS", "UDI021", "what a sign which is not valid gives"),
        ("MF:12", "CALLMCS", "UDI022", "how the program which it names is called"),
        ("MF:12", "OBJLITE", "UDI023", "when CANCEL does not give the data its first values again"),
        ("MF:12", "ISO2000", "UDI024", "which behaviours it changes"),
        ("MF:12", "OLDSTRSUB", "UDI025", "each subscript is evaluated"),
        ("MF:12", "SYSIN", "UDI026", "SYSIN and SYSOUT"),
        ("MF:12", "EARLY-RELEASE", "UDI027", "which syntax it adds"),
        ("MF", "RM-FILE-ERRORS", "UDI028", "what it does without a number"),
        ("MF", "SORTTYPE\"SYNCSORT\"", "UDI029", "what differs from DFSORT"),
        ("MF", "INDD", "UDI030", "when the file is opened and closed"),
        ("MF", "OLDCOPY", "UDI031", "which rules of the standard of 1968 COPY then follows (HRCDRHCDIR90)"),
        ("MF", "CMPR2", "UDI032", "what VS COBOL II release 2 does otherwise (HRCDRHCDIR8K)"),
        ("MF", "DE-EDIT\"1\"", "UDI033", "when the picture of the sending item is not followed (HRCDRHCDIR2K)"),
        ("MF", "FASTCALL", "UDI034", "what EXIT PROGRAM does in the program which runs first (HRCDRHCDIR30)"),
        ("MF", "INITCALL\"MOD1\"", "UDI035", "whether the module is called at each entry or at the first (HRCDRHCDIR3Q)"),
        ("MF", "INITIAL\"2\"", "UDI036", "the items without VALUE are undefined (GUID-757FB533)"),
        ("MF", "LINKALIAS\"NONE\"", "UDI037", "what it lets the compiler assume is wrong (HRCDRHCDIR0Z)"),
        ("MF", "P64 RTNCODE-SIZE\"4\" LITVAL-SIZE\"3\"", "UDI038", "the system area of 8 bytes counts then (HRCDRHCDIR47, HRLHLHPDF804)"),
        ("MF", "OLDREADINTO", "UDI039", "the record area after a READ which fails is not told (HRCDRHCDIR4R)"),
        ("MF", "PROTECT-LINKAGE", "UDI040", "the positions of a parameter which the caller does not pass are undefined (HRCDRHCDIR5A)"),
    ];
    refused_at_every_level(&cases);
}

/// More directives of Micro Focus whose behaviour their pages do not tell, which were refused without a point (ledger
/// T0496), each now a point with no value to take, refused before anything runs at every level of the policy as
/// those above. The pages searched, by code: UDI061 HRCDRHCDIR53 and HRCDRHCDIRB8 (only DIALECT"MVS" names
/// PERFORM-TYPE"MVS"); UDI062 HRCDRHCDIR2I; UDI063 and UDI064 HRCDRHCDIR4U; UDI065 HRCDRHCDIR2J; UDI066 BKDIDIXMLEIDBC
/// and BKDIDIXMLES007; UDI067 GUID-BF6AE898 (5.0 to 11.0) and 99GnnfNtS7J6WGS6sbxJ5w (12.0); UDI068 HRCDRHCDIR98.
#[test]
fn more_directives_no_page_tells_are_refused_at_every_level_udi_hrcdrhcdir53_hrcdrhcdir2i_hrcdrhcdir4u_guid_bf6ae898() {
    let cases = [
        ("MF", "PERFORM-TYPE\"MVS\"", "UDI061", "as no page tells what it does (HRCDRHCDIRB8, HRCDRHCDIR53)"),
        ("MF", "DBCS", "UDI062", "which level DBCS without a number is (HRCDRHCDIR2I)"),
        ("MF", "OOCTRL(-F)", "UDI063", "no page tells how a method of COBOL is found then"),
        ("MF", "OOCTRL(+G)", "UDI064", "nor which copy an object of a subclass reaches"),
        ("MF", "DBSPACE\"MIXED\" NCHAR\"2\"", "UDI065", "the option NCHAR\"2\", after DBSPACE\"MIXED\", as it sets DBSPACE, and no page tells whether the rules of MIXED for SPACE stay (HRCDRHCDIR2J)"),
        ("MF", "PREPROCESS(PREXML) WARN ENDP", "UDI066", "the option WARN of PREXML, as its examples have it (BKDIDIXMLEIDBC, BKDIDIXMLES007), but no page tells what it does"),
        ("MF", "NUMPROC\"ACOS\"", "UDI067", "partly as AS/400 or ACOS COBOL (GUID-BF6AE898)"),
        ("MF", "NUMPROC\"AS400\"", "UDI067", "partly as AS/400 or ACOS COBOL (GUID-BF6AE898)"),
        ("MF", "SIGN-FIXUP", "UDI068", "partly as NUMPROC(NOPFD) of the mainframe (HRCDRHCDIR98)"),
    ];
    refused_at_every_level(&cases);
}

/// Each case, (syntax, `$SET` line, code, text of its place), is refused before anything runs with its text and the
/// code of its point, at the default level and at every other level of the policy, as its point has no value.
#[track_caller]
fn refused_at_every_level(cases: &[(&str, &str, &str, &str)]) {
    for &(syntax, set, code, place) in cases {
        let point = cobaltite_rules::unspecified::registry().point(code).unwrap_or_else(|| panic!("{code}"));
        assert!(point.values.is_empty() && point.unguaranteed.is_none() && point.measured.is_empty(), "{code}");
        let source = fixed(set, "01 X PIC X.", "    DISPLAY 'NOT HERE'");
        let named = format!("({code} {}, {}: ", point.name, point.class.name());
        for levels in [&[][..], &["refuse"], &["unguaranteed"], &[&format!("{code}=unguaranteed")[..]][..], &["UDI=measured"]] {
            let errors = lowered(&source, syntax, &[], levels).map(|_| ()).unwrap_err();
            let error = errors.iter().find(|e| e.contains(&named)).unwrap_or_else(|| panic!("{code} {levels:?}: {errors:?}"));
            assert!(error.starts_with("not supported: the option ") && error.contains(place) && error.ends_with("; no level accepts it)"), "{code} {levels:?}: {error}");
            let unguaranteed = levels.iter().any(|l| l.ends_with("unguaranteed"));
            assert_eq!(error.contains("; unguaranteed was asked, but no choice is recorded;"), unguaranteed, "{code} {levels:?}: {error}");
            assert_eq!(error.contains("; measured was asked, but no source may be measured for MF;"), levels == ["UDI=measured"], "{code} {levels:?}: {error}");
        }
    }
}
