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
    for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17"] {
        assert_eq!(shown(at(&fixed("", data, xml), syntax)), upper, "{syntax}");
        assert_eq!(shown(at(&fixed("PRESERVECASE", data, xml), syntax)), plain, "{syntax}");
        refused(at(&fixed("", "01 Fred PIC 9 PROPERTY.", "    DISPLAY Fred"), syntax), "not supported: PROPERTY with NOPRESERVECASE");
        let with = at(&fixed("PRESERVECASE", "01 Fred PIC 9 PROPERTY.", "    DISPLAY Fred"), syntax).err().unwrap_or_default();
        assert!(with.iter().all(|e| !e.contains("PROPERTY with NOPRESERVECASE")), "{syntax}: {with:?}");
    }
    // The names with DIALECT"ENTCOBOL" at 2.1 to 2.3, and with another dialect of the mainframe; UPON CONSOLE, as OUTDD is set.
    let upon = xml.replace("DISPLAY D", "DISPLAY D UPON CONSOLE");
    for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.3"] {
        for (set, kept) in [("DIALECT\"ENTCOBOL\"", true), ("DIALECT\"ENTCOBOL\" NOPRESERVECASE", false), ("NOPRESERVECASE DIALECT\"ENTCOBOL\"", false), ("DIALECT\"OS390\"", false)] {
            assert_eq!(shown(at(&fixed(&format!("{set} CHARSET\"ASCII\""), data, &upon), syntax)), *if kept { &plain } else { &upper }, "{syntax} {set}");
        }
    }
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-11.0"] {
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
    for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-18", "MF:LEVEL-12"] {
        assert_eq!(shown(at(&fixed("", data, procedure), syntax)), standard, "{syntax}");
    }
    for syntax in ["MF:VC-2.1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
        assert_eq!(shown(at(&fixed("FASTINIT", data, procedure), syntax)), fast, "{syntax}");
    }
    for syntax in ["MF:VC-3.0", "MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:VC-11.0", "MF"] {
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
    for syntax in ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:LEVEL-16", "MF:LEVEL-17"] {
        refused(at(&program("$SET RUNTIME-ENCODING\"ANSI\"\n"), syntax), converts);
        assert_eq!(shown(at(&program("$SET RUNTIME-ENCODING\"OEM\"\n"), syntax)), "é\n", "{syntax}");
        assert_eq!(shown(lowered(&program("$SET RUNTIME-ENCODING\"ANSI\"\n"), syntax, &["SOURCE-ENCODING\"ANSI\""], &[])), "é\n", "{syntax}");
    }
    for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF"] {
        assert_eq!(shown(at(&program("$SET RUNTIME-ENCODING\"ANSI\"\n"), syntax)), "é\n", "{syntax}");
        refused(at(&program("$SET RUNTIME-ENCODING\"OEM\"\n"), syntax), converts);
    }
}

/// "$SET: No" for ARITHMETIC in cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1, rhcdir1a of REUZE Developer 6.0d
/// (level 14) and HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1 (level 15), "$SET: 不可" in HRCDRHCDIR1A of
/// Enterprise Developer 2.2 and 2.2 Update 1 (levels 16 and 17 alone), "初期" in 2.1 and 2.2 Update 2 to 4.0: a value which
/// changes how expressions are evaluated is refused there before anything runs, and MF, the default, is taken. From outside
/// the source each is taken.
#[test]
fn arithmetic_not_in_set_up_to_2_2_update_1_cyadir_hrcdrhcdir1a() {
    let data = "01 N PIC 9(3) VALUE 7.";
    let procedure = "    DISPLAY N";
    let page = "its page does not let it be in $SET (HRCDRHCDIR1A of Studio Enterprise Edition 6.0 SP1 and of Enterprise Developer 2.2 and 2.2 Update 1, rhcdir1a of REUZE Developer 6.0d, cyadir of Object COBOL 4.1 and Server Express 1.0 to 5.1)";
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:SX-2.0", "MF:SX-2.2", "MF:NE-4.0", "MF:SX-4.0-SP2", "MF:SX-5.0", "MF:NE-5.1", "MF:LEVEL-14", "MF:LEVEL-15", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:LEVEL-16", "MF:LEVEL-17"] {
        for value in ["ARITHMETIC\"OSVS\"", "ARITHMETIC\"VSC2\""] {
            let not_in_set = format!("not supported: the option {value}, in the source, as {page}, and it changes how arithmetic expressions are evaluated: give it outside the source");
            refused(at(&fixed(value, data, procedure), syntax), &not_in_set);
            assert_eq!(shown(lowered(&fixed("", data, procedure), syntax, &[value], &[])), "007\n", "{syntax}");
        }
        assert_eq!(shown(at(&fixed("ARITHMETIC\"MF\"", data, procedure), syntax)), "007\n", "{syntax}");
    }
    for syntax in ["MF:VC-2.1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF"] {
        for value in ["ARITHMETIC\"MF\"", "ARITHMETIC\"OSVS\""] {
            assert_eq!(shown(at(&fixed(value, data, procedure), syntax)), "007\n", "{syntax}");
        }
    }
}

/// GUID-874F9C72 of Enterprise Developer 2.3 turns on the check of the bounds of reference modification but does not
/// tell what a failed check does: the point UDI008 of the registry, refused before anything runs, at the default and at
/// the other levels of the policy, as it has no value to take.
#[test]
fn checkrefmod_of_2_3_is_udi008_guid_874f9c72() {
    let source = fixed("CHECKREFMOD", "01 X PIC X(3) VALUE 'abc'.", "    DISPLAY X(2:1)");
    let point = "(UDI008 unspecified.directives.checkrefmod-failure-2x, unknown: ";
    for syntax in ["MF:VC-2.2", "MF:VC-2.3", "MF:LEVEL-17"] {
        for levels in [&[][..], &["UDI008=unguaranteed"], &["unguaranteed"], &["measured"]] {
            let errors = lowered(&source, syntax, &[], levels).map(|_| ()).unwrap_err();
            let why = "not supported: the option CHECKREFMOD, as the page of CHECKREFMOD of 2.3 (GUID-874F9C72 of Enterprise Developer 2.3) turns on the check of the bounds of reference modification but does not tell what a failed check does";
            assert!(errors.iter().any(|e| e.contains(why) && e.contains(point) && e.contains("no level accepts it")), "{syntax} {levels:?}: {errors:?}");
        }
    }
    for syntax in ["MF:VC-2.3-U1", "MF:LEVEL-18"] {
        let errors = at(&source, syntax).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("supported only for managed COBOL")) && errors.iter().all(|e| !e.contains("UDI008")), "{syntax}: {errors:?}");
    }
}

/// The directives of Micro Focus whose behaviour their pages do not tell, each a point of the registry of behaviour no
/// manual settles with no value to take (crates/cobaltite-rules/unspecified/directives.toml, ledger T0361): a program
/// which gives one in `$SET` is refused before anything runs, with the text it had and the code of the point, at the
/// default level and at every other level of the policy. The pages searched, by code: UDI003 HRCDRHCDIR39, HRCDRHCDIR3A,
/// HRLHLHNOTN; UDI004 GUID-E09B1605; UDI005 HRCDRHCDIR3F, HRCDRHCDIR1R; UDI010 HRDBRHSQLO0K; UDI011 HRDBRHSQLO0C,
/// HRDBRHSQLO0S; UDI013 GUID-9EF40673; UDI014 HRCDRHCDIR8Z; UDI015 HRCDRHCDIR2B,
/// UzGKIpm87v9hkZzljl_NVA; UDI017 and UDI018 HRCDRHCDIR35; UDI019 HRCDRHCDIR5R; UDI020 to UDI027
/// the cyadir of Object COBOL 4.1 and the directives of Server Express (at level 12, where they are); UDI028 GUID-E8684D0C;
/// UDI029 GUID-F509BF2B; UDI030 HRCDRHCDIR4Z; UDI031 HRCDRHCDIR90; UDI032 HRCDRHCDIR8K; UDI034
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
        ("MF", "SQL(NOSAVE-RETURN-CODE)", "UDI013", "what RETURN-CODE then gets"),
        ("MF", "ODOOSVS", "UDI014", "the option ODOOSVS, as no manual tells which changes of the object of OCCURS DEPENDING ON count"),
        ("MF", "CURRENCY-SIGN\"102\"", "UDI015", "as it is a lower-case letter"),
        ("MF", "FDCLEAR\"2\"", "UDI017", "whether the first OPEN is that of the file or of the run"),
        ("MF", "FDCLEAR\"3\"", "UDI018", "which files are print files"),
        ("MF", "RM\"BEEP\"", "UDI019", "whether it sets RM\"ANSI\" as well"),
        ("MF:LEVEL-12", "CICSOPTIMIZE", "UDI020", "BLL cells of CICS"),
        ("MF:LEVEL-12", "BADSIGNS", "UDI021", "what a sign which is not valid gives"),
        ("MF:LEVEL-12", "CALLMCS", "UDI022", "how the program which it names is called"),
        ("MF:LEVEL-12", "OBJLITE", "UDI023", "when CANCEL does not give the data its first values again"),
        ("MF:LEVEL-12", "ISO2000", "UDI024", "which behaviours it changes"),
        ("MF:LEVEL-12", "OLDSTRSUB", "UDI025", "each subscript is evaluated"),
        ("MF:LEVEL-12", "SYSIN", "UDI026", "at the end of the file SYSIN, nor what becomes of a line of SYSOUT which no DISPLAY ended"),
        ("MF:LEVEL-12", "EARLY-RELEASE", "UDI027", "which syntax it adds"),
        ("MF", "RM-FILE-ERRORS", "UDI028", "what it does without a number"),
        ("MF", "SORTTYPE\"SYNCSORT\"", "UDI029", "what differs from DFSORT"),
        ("MF", "OLDCOPY", "UDI031", "which rules of the standard of 1968 COPY then follows (HRCDRHCDIR90)"),
        ("MF", "CMPR2", "UDI032", "what VS COBOL II release 2 does otherwise (HRCDRHCDIR8K)"),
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

/// DE-EDIT"1" "ignores the PICTURE clause of the sending field" (HRCDRHCDIR2K): with contents which are all digits they are the
/// number. What it does with others is the point UDI033, which has no value to take. So a picture which always has another
/// character is refused before anything runs, and the MOVE of other contents stops the run, at every level of the policy. No
/// number is made of more than 38 characters, and an item after GIVING is moved where it is used.
#[test]
fn de_edit_1_with_other_characters_udi033_hrcdrhcdir2k() {
    let point = cobaltite_rules::unspecified::registry().point("UDI033").unwrap();
    assert!(point.values.is_empty() && point.unguaranteed.is_none() && point.measured.is_empty());
    let set = "DE-EDIT\"1\"";
    let levels = [&[][..], &["refuse"], &["unguaranteed"], &["UDI033=unguaranteed"], &["UDI=measured"]];
    let always = "as its picture always has a character which is no digit (UDI033 unspecified.directives.de-edit, unknown: ";
    let mut before = Vec::new();
    for picture in ["ZZ9.99", "Z,ZZ9", "99/99", "99B99", "+99", "99-", "---9", "99CR", "99DB", "$99", "$$9"] {
        before.push((format!("01 E PIC {picture}.\n01 N PIC 9(5)."), "MOVE E TO N", format!("moving E with DE-EDIT\"1\", {always}")));
    }
    before.push(("01 E PIC 9(38)0.\n01 N PIC 9(5).".into(), "MOVE E TO N", "moving E with DE-EDIT\"1\", as it has more than 38 digits (UDI033 ".into()));
    before.push(("01 E PIC Z(4).\n01 N PIC 9(5).".into(), "GOBACK GIVING E", "E after GIVING with DE-EDIT\"1\", as it is an edited item (UDI033 ".into()));
    for levels in levels {
        for (data, statement, place) in &before {
            let errors = lowered(&fixed(set, data, &format!("    DISPLAY 'NOT HERE'\n    {statement}")), "MF", &[], levels).map(|_| ()).unwrap_err();
            let error = errors.iter().find(|e| e.contains(place)).unwrap_or_else(|| panic!("{data} {levels:?}: {errors:?}"));
            assert!(error.starts_with("not supported: ") && error.ends_with("; no level accepts it)"), "{error}");
        }
        // At the MOVE, after what ran before it.
        let data = "01 E PIC Z(5).\n01 X PIC X(5) VALUE 'KEPT'.\n01 N PIC 9(5) VALUE 7.";
        let out = shown(lowered(&fixed(set, data, "    MOVE 12345 TO E MOVE E TO N DISPLAY N\n    MOVE 123 TO E MOVE E TO X N\n    DISPLAY 'NOT HERE'"), "MF", &[], levels));
        let start = "12345\nnot supported: moving E with DE-EDIT\"1\", as its characters are not all digits (UDI033 unspecified.directives.de-edit, unknown: ";
        assert!(out.starts_with(start) && !out.contains("NOT HERE"), "{levels:?}: {out}");
    }
    // An item which is not numeric gets the characters, and with DE-EDIT"2" the picture counts.
    let data = "01 E PIC ZZ9.99.\n01 X PIC X(6).\n01 N PIC 9(3)V99.";
    assert_eq!(shown(lowered(&fixed(set, data, "    MOVE 1.5 TO E MOVE E TO X DISPLAY X"), "MF", &[], &[])), "  1.50\n");
    assert_eq!(shown(lowered(&fixed("DE-EDIT\"2\"", data, "    MOVE 1.5 TO E MOVE E TO N DISPLAY N"), "MF", &[], &[])), "00150\n");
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

/// COMP"UNPACKED" (T0603): from 2.3 Update 2 on a COMP item has the bytes of COMP of RM/COBOL 12, one digit a byte, 00h
/// to 09h, and for a signed item a trailing sign byte, 0Dh minus and 0Ch plus; an unsigned one has none. The pages:
/// zms1742952256573 (COMP of Enterprise Developer 12.0) and HRCDRHCDIR1Z (2.3 Update 2 to 11.0), "one decimal digit per
/// byte with a trailing sign byte"; ldo1742952238637 and BKCGCGRMDF, the data types of DIALECT"RM", "as in RM/COBOL";
/// the RM/COBOL User's Guide 12, Appendix C, pp. 461-462, whose -731.24 in S9(3)V99 is 07 03 01 02 04 0D
/// (docs/evidence/micro-focus.md#mf-comp-unpacked-assign-printer). COMP"BINARY" gives the binary item back. DISPLAY of a
/// signed one is refused, as what is shown of it is not known; an unsigned one shows the digits of its picture, as COMP.
#[test]
fn comp_unpacked_bytes_zms1742952256573_ldo1742952238637_bkcgcgrmdf() {
    let data = "01 G.\n   05 S PIC S9(3)V99 COMP VALUE -731.24.\n   05 P PIC S9(3)V9(4) COMP VALUE +123.4567.\n\
                \x20  05 U PIC 9(3) COMP VALUE 12.\n01 L PIC 99.\n01 D PIC -9(3).99.\n01 E PIC -9(3).9(4).";
    let procedure = "    MOVE LENGTH OF G TO L\n    DISPLAY L\n\
                     \x20   IF G(1:6) = X\"07030102040D\" DISPLAY 'S RM' END-IF\n\
                     \x20   IF G(7:8) = X\"010203040506070C\" DISPLAY 'P RM' END-IF\n\
                     \x20   IF G(15:3) = X\"000102\" DISPLAY 'U RM' END-IF\n\
                     \x20   ADD 1.5 TO S\n    MOVE S TO D\n    DISPLAY D\n\
                     \x20   IF G(1:6) = X\"07020907040D\" DISPLAY 'S AFTER' END-IF\n\
                     \x20   SUBTRACT 1000 FROM P\n    MOVE P TO E\n    DISPLAY E\n\
                     \x20   IF G(7:8) = X\"080706050403030D\" DISPLAY 'P AFTER' END-IF\n\
                     \x20   COMPUTE U = U * 10 + 3\n    DISPLAY U\n\
                     \x20   IF G(15:3) = X\"010203\" DISPLAY 'U AFTER' END-IF";
    let expected = "17\nS RM\nP RM\nU RM\n-729.74\nS AFTER\n-876.5433\nP AFTER\n123\nU AFTER\n";
    for syntax in ["MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-4.0", "MF"] {
        assert_eq!(shown(at(&fixed("COMP\"UNPACKED\"", data, procedure), syntax)), expected, "{syntax}");
    }
    let length = "    MOVE LENGTH OF G TO L\n    DISPLAY L";
    assert_eq!(shown(at(&fixed("COMP\"UNPACKED\"", data, length), "MF")), "17\n");
    assert_ne!(shown(at(&fixed("COMP\"UNPACKED\" COMP\"BINARY\"", data, length), "MF")), "17\n");
}

/// UDT049: DISPLAY of a signed COMP item with COMP"UNPACKED" is refused at every level before anything runs. General
/// rule 1 of HRLHLHPDF80D converts it "to USAGE DISPLAY with separate sign", and no page tells where that sign goes
/// (docs/evidence/micro-focus.md#mf-comp-unpacked-assign-printer). An unsigned one is shown.
#[test]
fn display_of_signed_comp_unpacked_is_refused_udt049_hrlhlhpdf80d() {
    let point = cobaltite_rules::unspecified::registry().point("UDT049").unwrap();
    assert!(point.values.is_empty() && point.unguaranteed.is_none() && point.measured.is_empty());
    let data = "01 S PIC S9(3) COMP VALUE 5.\n01 T.\n   05 E PIC S9(3)V9 COMP OCCURS 2.\n01 U PIC 9(3) COMP VALUE 5.";
    for (statement, name) in [("DISPLAY S", "S"), ("DISPLAY 'A' U S", "S"), ("DISPLAY E(2) UPON CONSOLE", "E")] {
        let source = fixed("COMP\"UNPACKED\"", data, &format!("    DISPLAY 'BEFORE'\n    {statement}"));
        for levels in [&[][..], &["refuse"], &["unguaranteed"], &["UDT049=unguaranteed"], &["UDT=measured"]] {
            let errors = lowered(&source, "MF", &[], levels).map(|_| ()).unwrap_err();
            let [error] = &errors[..] else { panic!("{statement} {levels:?}: {errors:?}") };
            let place = format!("not supported: DISPLAY of {name}, as it is not known what is shown of COMP with COMP\"UNPACKED\" and a sign");
            assert!(error.starts_with(&place), "{statement} {levels:?}: {error}");
            assert!(error.contains("(UDT049 unspecified.data.display-signed-comp-unpacked-mf, unknown: ") && error.ends_with("; no level accepts it)"), "{error}");
            let unguaranteed = levels.iter().any(|l| l.ends_with("unguaranteed"));
            assert_eq!(error.contains("; unguaranteed was asked, but no choice is recorded;"), unguaranteed, "{levels:?}: {error}");
            assert_eq!(error.contains("; measured was asked, but no source may be measured for MF;"), levels == ["UDT=measured"], "{levels:?}: {error}");
        }
    }
    assert_eq!(shown(at(&fixed("COMP\"UNPACKED\"", data, "    DISPLAY U"), "MF")), "005\n");
}

/// DISPLAY on the screen (format 3): "Elementary data items in identifier-1 must be of USAGE DISPLAY" (HRLHLHPDF80D), so
/// a COMP item with COMP"UNPACKED", by itself or in a group, is refused there before anything runs, signed or not, at
/// every level, as this is a rule of the manual and no point.
#[test]
fn comp_unpacked_is_not_shown_on_the_screen_hrlhlhpdf80d() {
    let data = "01 U PIC 9(3) COMP VALUE 5.\n01 S PIC S9(3) COMP VALUE 5.\n01 G.\n   05 A PIC X.\n   05 H.\n      10 B PIC 9(3) COMP.\n01 K PIC 9(4).";
    for (statement, name) in [
        ("DISPLAY U AT 0101", "U"),
        ("DISPLAY S AT 0101", "S"),
        ("DISPLAY U UPON CRT", "U"),
        ("DISPLAY G AT 0101", "B"),
        ("DISPLAY G AT 0101 MODE IS BLOCK", "B"),
    ] {
        let source = fixed("COMP\"UNPACKED\"", data, &format!("    DISPLAY 'BEFORE'\n    {statement}"));
        for levels in [&[][..], &["unguaranteed"]] {
            let expected = format!("not supported: DISPLAY of {name} on the screen, as it is a COMP item with COMP\"UNPACKED\" and the elementary items shown there must be of USAGE DISPLAY (HRLHLHPDF80D)");
            assert_eq!(lowered(&source, "MF", &[], levels).map(|_| ()).unwrap_err(), [expected], "{statement} {levels:?}");
        }
    }
    // A part of one is refused too, as reference modification needs an item of USAGE DISPLAY.
    for (statement, name) in [("DISPLAY U(1:3) AT 0101", "U"), ("DISPLAY S(2:1) AT 0101", "S"), ("DISPLAY B(1:1) UPON CRT", "B"), ("DISPLAY U(1:3)", "U")] {
        let source = fixed("COMP\"UNPACKED\"", data, &format!("    DISPLAY 'BEFORE'\n    {statement}"));
        for levels in [&[][..], &["unguaranteed"]] {
            assert_eq!(lowered(&source, "MF", &[], levels).map(|_| ()).unwrap_err(), [format!("{name} has no characters to take a part of")], "{statement} {levels:?}");
        }
    }
    // Items of USAGE DISPLAY are taken, with the directive too, and parts of them.
    assert!(at(&fixed("COMP\"UNPACKED\"", data, "    DISPLAY K(1:2) AT 0101"), "MF").is_ok());
    assert!(at(&fixed("COMP\"UNPACKED\"", data, "    DISPLAY K AT 0101\n    DISPLAY A AT 0101"), "MF").is_ok());
}

/// REDEFINES of a COMP item with COMP"UNPACKED" sees the bytes of RM/COBOL (zms1742952256573; RM/COBOL User's Guide 12,
/// Appendix C, pp. 461-462), in both directions; bytes which are none of its digits and signs are refused when read (UDI016).
#[test]
fn comp_unpacked_redefined_zms1742952256573() {
    let data = "01 X PIC X(4) VALUE X\"0102030D\".\n01 S REDEFINES X PIC S9(3) COMP.\n01 U PIC 9(3) COMP VALUE 45.\n01 Y REDEFINES U PIC X(3).\n01 D PIC -9(3).";
    let procedure = "    MOVE S TO D\n    DISPLAY D\n    ADD 124 TO S\n    IF X = X\"0000010C\" DISPLAY 'S' END-IF\n\
                     \x20   IF Y = X\"000405\" DISPLAY 'U' END-IF\n    MOVE X\"070809\" TO Y\n    DISPLAY U\n\
                     \x20   MOVE '123C' TO X\n    MOVE S TO D\n    DISPLAY 'AFTER'";
    let out = shown(at(&fixed("COMP\"UNPACKED\"", data, procedure), "MF"));
    assert!(out.starts_with("-123\nS\nU\n789\nnot supported: reading a COMP item with COMP\"UNPACKED\" of Micro Focus which has the byte X\"31\""), "{out}");
    assert!(out.contains("(UDI016 ") && !out.contains("AFTER"), "{out}");
}

/// UDI016: reading a COMP item with COMP"UNPACKED" which has a digit byte above 09h, or a sign byte other than 0Ch and
/// 0Dh, is refused where it happens, by arithmetic and by MOVE, at the default level and at the others: the pages give
/// the bytes such an item has, not what other bytes give (zms1742952256573, ldo1742952238637, BKCGCGRMDF; RM/COBOL
/// User's Guide 12, Appendix C). What came before runs; nothing after it.
#[test]
fn comp_unpacked_bytes_not_valid_are_refused_udi016_zms1742952256573() {
    let point = cobaltite_rules::unspecified::registry().point("UDI016").unwrap();
    assert!(point.values.is_empty() && point.unguaranteed.is_none() && point.measured.is_empty());
    let data = "01 G.\n   05 S PIC S9(3) COMP VALUE 12.\n01 D PIC -9(3).";
    for (bytes, byte) in [("X\"0102030E\"", "0E"), ("X\"01020300\"", "00"), ("X\"010A030C\"", "0A")] {
        for statement in ["    ADD 1 TO S", "    MOVE S TO D"] {
            let procedure = format!("    MOVE {bytes} TO G\n    DISPLAY 'BEFORE'\n{statement}\n    DISPLAY 'AFTER'");
            let source = fixed("COMP\"UNPACKED\"", data, &procedure);
            for levels in [&[][..], &["unguaranteed"], &["UDI016=unguaranteed"], &["UDI=measured"]] {
                let out = shown(lowered(&source, "MF", &[], levels));
                let place = format!(
                    "BEFORE\nnot supported: reading a COMP item with COMP\"UNPACKED\" of Micro Focus which has the byte X\"{byte}\", \
                     neither a digit, 00h to 09h, nor its sign, 0Ch or 0Dh"
                );
                assert!(out.starts_with(&place) && !out.contains("AFTER"), "{bytes} {statement} {levels:?}: {out}");
                assert!(out.contains("(UDI016 unspecified.directives.comp-unpacked, unknown: ") && out.ends_with("; no level accepts it)"), "{out}");
                let unguaranteed = levels.iter().any(|l| l.ends_with("unguaranteed"));
                assert_eq!(out.contains("; unguaranteed was asked, but no choice is recorded;"), unguaranteed, "{levels:?}: {out}");
                assert_eq!(out.contains("; measured was asked, but no source may be measured for MF;"), levels == ["UDI=measured"], "{levels:?}: {out}");
            }
        }
    }
    // Every other way to read one: a comparison, DISPLAY of an unsigned one, a subscript, an argument of a function, the
    // key of SORT of a table, the POINTER of STRING and XML GENERATE.
    let data = "01 G.\n   05 S PIC S9(3) COMP VALUE 1.\n01 H.\n   05 U PIC 9(3) COMP VALUE 1.\n01 T.\n   05 E OCCURS 2 ASCENDING KEY K.\n\
                \x20     10 K PIC 9(3) COMP.\n01 X PIC X(80).\n01 D PIC -9(3).";
    for (statement, byte) in [
        ("    IF S = 1 DISPLAY 'YES' END-IF", "0E"),
        ("    DISPLAY U", "1F"),
        ("    DISPLAY K(U)", "1F"),
        ("    MOVE FUNCTION MAX(U 1) TO D", "1F"),
        ("    MOVE H TO E(1)\n    MOVE X\"000001\" TO E(2)\n    SORT E", "1F"),
        ("    STRING 'A' DELIMITED BY SIZE INTO X POINTER U", "1F"),
        ("    XML GENERATE X FROM G", "0E"),
    ] {
        let procedure = format!("    MOVE X\"0000010E\" TO G\n    MOVE X\"00001F\" TO H\n    DISPLAY 'BEFORE'\n{statement}\n    DISPLAY 'AFTER'");
        for levels in [&[][..], &["unguaranteed"]] {
            let out = shown(lowered(&fixed("COMP\"UNPACKED\"", data, &procedure), "MF", &[], levels));
            assert!(out.starts_with(&format!("BEFORE\nnot supported: reading a COMP item with COMP\"UNPACKED\" of Micro Focus which has the byte X\"{byte}\"")), "{statement}: {out}");
            assert!(out.contains("(UDI016 ") && !out.contains("AFTER"), "{statement}: {out}");
        }
    }
    // The class condition NUMERIC asks for valid digits and a valid sign (HRLHLHPDF60H), so it tells them apart and reads
    // none. RM/COBOL 12, Language Reference, p. 219: "each character position contains an unpacked decimal digit" and
    // "the rightmost character position must contain a valid sign", D for minus and, "depending on configured sign
    // representation", C, B or F for plus: C, the default (User's Guide 12, pp. 318, 462), so 0Bh and 0Fh are none.
    let data = "01 G.\n   05 S PIC S9(3) COMP VALUE 12.";
    for (bytes, is) in [("X\"0102030C\"", true), ("X\"0102030D\"", true), ("X\"0102030B\"", false), ("X\"0102030F\"", false), ("X\"0102030E\"", false), ("X\"010A030C\"", false)] {
        let procedure = format!("    MOVE {bytes} TO G\n    IF S NUMERIC DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF");
        assert_eq!(shown(at(&fixed("COMP\"UNPACKED\"", data, &procedure), "MF")), if is { "YES\n" } else { "NO\n" }, "{bytes}");
    }
    let data = "01 G.\n   05 S PIC S9(3) COMP VALUE 12.\n01 D PIC -9(3).";
    // The valid bytes are read.
    let valid = fixed("COMP\"UNPACKED\"", data, "    MOVE X\"0102030D\" TO G\n    MOVE S TO D\n    DISPLAY D");
    assert_eq!(shown(at(&valid, "MF")), "-123\n");
}
