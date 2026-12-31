//! What the options of the translator of CICS do to a program: LINKAGE and NOLINKAGE in `CBL XOPTS(...)` of CICS TS
//! (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 89, 91) and LINKAGE=YES|NO of `CICSECM(...)` of
//! Enterprise Developer 11.0 (HRCORHCPRE04); DLI and EXECDLI with EXEC DLI. Which options are taken and which refused
//! is in cobaltite-rules/tests/cics_translator.rs.

use std::cell::Cell;
use std::path::Path;
use std::sync::Arc;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Directives, Options, Rules};

const IBM: Dialect = Dialect::Ibm;
const MF: Dialect = Dialect::MicroFocus;

thread_local! {
    /// Whether the program is lowered for Pro*COBOL, as with `--sql oracle`.
    static PRO_COBOL: Cell<bool> = const { Cell::new(false) };
}

/// With the directives of Micro Focus from outside the source, if there are any.
fn lowered(dialect: Dialect, outside: &[&str], source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_by(Rules::of(dialect), dialect, outside, source)
}

fn lowered_by(rules: Arc<Rules>, dialect: Dialect, outside: &[&str], source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let directives = Arc::new(Directives { outside: outside.iter().map(|d| d.to_string()).collect(), ..Default::default() });
    let options = Options { rules, directives, pro_cobol: PRO_COBOL.with(Cell::get), ..Options::of(dialect) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// A program in fixed format, with a line before it (a CBL card), `CICS{...}` and `DLI{...}` for commands.
fn program(before: &str, data: &str, linkage: &str, using: &str, procedure: &str) -> String {
    let procedure = procedure.replace("CICS{", "EXEC CICS ").replace("DLI{", "EXEC DLI ").replace('}', " END-EXEC");
    let text = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nLINKAGE SECTION.\n{linkage}\n\
         PROCEDURE DIVISION{using}.\n{procedure}"
    );
    let lines: String = text.lines().map(|l| format!("       {}\n", l.trim())).collect();
    match before {
        "" => lines,
        // $SET from column 7.
        _ if before.starts_with('$') => format!("      {before}\n{lines}"),
        _ => format!("       {before}\n{lines}"),
    }
}

/// What comes out, or why it ended early, and the description.
fn outcome(dialect: Dialect, outside: &[&str], toml: &str, source: &str) -> (String, Result<i32, String>, Described) {
    let toml = format!("format = 1\n{toml}");
    let description = Description::parse(&toml, "in.toml", Path::new("")).unwrap_or_else(|e| panic!("{e}\n{toml}"));
    let mut d = Described::new(description);
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    let programs = lowered(dialect, outside, source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let result = run_in(&programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8(out).unwrap(), result, d)
}

#[track_caller]
fn shows(dialect: Dialect, outside: &[&str], toml: &str, source: &str, expected: &str) {
    let (out, result, d) = outcome(dialect, outside, toml, source);
    let trimmed: String = out.lines().map(|l| format!("{}\n", l.trim_end())).collect();
    assert_eq!((trimmed.as_str(), result), (expected, Ok(0)), "{source}");
    assert_eq!(d.unused(), Vec::<String>::new());
}

#[track_caller]
fn refused(dialect: Dialect, outside: &[&str], source: &str, expected: &str) {
    let errors = lowered(dialect, outside, source).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}\n{source}");
}

const TASK: &str = "[cics]\ntransaction = 'CU01'\ncommarea = { value = 'wxyz' }";

/// With NOLINKAGE the program declares the EIB and the COMMAREA itself and reaches them with ADDRESS ("The NOLINKAGE
/// option means that you can provide COBOL copybooks to define a COMMAREA and use the EXEC CICS ADDRESS command").
fn addressed(before: &str) -> String {
    program(
        before,
        "01 PE POINTER.\n01 PC POINTER.",
        "01 DFHEIBLK.\n05 FILLER PIC X(8).\n05 EIBTRNID PIC X(4).\n01 DFHCOMMAREA.\n05 CA PIC X(4).",
        "",
        "CICS{ADDRESS EIB(PE) COMMAREA(PC)}.\nSET ADDRESS OF DFHEIBLK TO PE.\nSET ADDRESS OF DFHCOMMAREA TO PC.\n\
         DISPLAY EIBTRNID ' ' CA.\nCICS{RETURN}.",
    )
}

/// With LINKAGE, the default, the translator declares the EIB and makes DFHCOMMAREA the parameter (p. 89).
fn inserted(before: &str) -> String {
    program(before, "", "01 DFHCOMMAREA.\n05 CA PIC X(4).", "", "DISPLAY EIBTRNID ' ' CA.\nCICS{RETURN}.")
}

/// CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 89 (LINKAGE) and p. 91 (NOLINKAGE).
#[test]
fn xopts_nolinkage_apg_pages_89_91() {
    shows(IBM, &[], TASK, &inserted(""), "CU01 wxyz\n");
    shows(IBM, &[], TASK, &inserted("CBL XOPTS(LINKAGE)"), "CU01 wxyz\n");
    shows(IBM, &[], TASK, &addressed("CBL XOPTS(NOLINKAGE)"), "CU01 wxyz\n");
    shows(IBM, &[], TASK, &addressed("CBL RENT,CICS('NOLINKAGE')"), "CU01 wxyz\n");
    // What it names of the EIB in its own record has to be known, as when the translator declares it.
    let (_, result, _) = outcome(IBM, &[], "[cics]\ncommarea = { value = 'wxyz' }", &addressed("CBL XOPTS(NOLINKAGE)"));
    assert!(result.as_ref().unwrap_err().contains("P uses EIBTRNID, so the description of the input needs `cics.transaction`"), "{result:?}");
    // The translator does not declare the EIB, so a name of it which the program does not declare is refused.
    refused(IBM, &[], &inserted("CBL XOPTS(NOLINKAGE)"), "not supported: EIBTRNID, which the program does not declare, as with NOLINKAGE or LINKAGE=NO the translator of CICS does not declare the EIB (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91; HRCORHCPRE04)");
    // CICS passes the EIB and the COMMAREA as the first two parameters, which is not done here: refused when CICS
    // starts it.
    let using = program("CBL XOPTS(NOLINKAGE)", "", "01 DFHEIBLK PIC X(85).\n01 DFHCOMMAREA PIC X(4).", " USING DFHEIBLK DFHCOMMAREA", "DISPLAY DFHCOMMAREA.\nCICS{RETURN}.");
    let (out, result, _) = outcome(IBM, &[], TASK, &using);
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains(ENTERED), "{result:?}");
}

const ENTERED: &str = "not supported: P has parameters, and CICS enters it after the translator with NOLINKAGE or LINKAGE=NO: CICS passes the EIB and the COMMAREA as its first two parameters then (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 89, 91; HRCORHCPRE04)";

/// Two programs, P and then Q, in fixed format.
fn two(main: &str, sub: &str) -> String {
    format!("{main}       END PROGRAM P.\n{}       END PROGRAM Q.\n", sub.replace("PROGRAM-ID. P.", "PROGRAM-ID. Q."))
}

/// With NOLINKAGE a program reached by CALL takes the arguments of its caller as they are, as the translator put
/// nothing into its USING phrase (p. 91); one which CICS enters by LINK or XCTL cannot have parameters here
/// (pp. 89, 91; HRCORHCPRE04).
#[test]
fn nolinkage_call_and_link_apg_pages_89_91() {
    let main = |procedure: &str| program("", "01 A PIC X(4) VALUE 'in'.", "", "", procedure);
    let sub = program(
        "",
        "01 PE POINTER.",
        "01 X PIC X(4).\n01 MY-EIB.\n05 FILLER PIC X(8).\n05 MY-TRNID PIC X(4).",
        " USING X",
        "CICS{ADDRESS EIB(PE)}.\nSET ADDRESS OF MY-EIB TO PE.\nDISPLAY X ' ' MY-TRNID.\nMOVE 'done' TO X.\nGOBACK.",
    );
    let outside = ["CICSECM(LINKAGE=NO)"];
    shows(MF, &outside, TASK, &two(&main("CALL 'Q' USING A.\nDISPLAY A.\nCICS{RETURN}."), &sub), "in   CU01\ndone\n");
    let (_, result, _) = outcome(MF, &outside, TASK, &two(&main("CICS{LINK PROGRAM('Q') COMMAREA(A)}.\nCICS{RETURN}."), &sub));
    assert!(result.as_ref().unwrap_err().contains(&ENTERED.replace("P has", "Q has")), "{result:?}");
    let (_, result, _) = outcome(MF, &outside, TASK, &two(&main("CICS{XCTL PROGRAM('Q') COMMAREA(A)}."), &sub));
    assert!(result.as_ref().unwrap_err().contains(&ENTERED.replace("P has", "Q has")), "{result:?}");
}

/// What a program reads of the EIB through a record of its own, which gets the address of the EIB with ADDRESS EIB
/// (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39), is told by where it is in the EIB, not
/// by its name, with LINKAGE as with NOLINKAGE (APG p. 91); what cannot be told is refused.
#[test]
fn eib_through_own_records_apr_pages_38_39() {
    let own = |procedure: &str| program("", "01 PE POINTER.\n01 PX POINTER.\n01 W PIC X(85).", "01 MY-EIB.\n05 FILLER PIC X(8).\n05 MY-TRNID PIC X(4).", "", procedure);
    let direct = own("CICS{ADDRESS EIB(ADDRESS OF MY-EIB)}.\nDISPLAY MY-TRNID.\nCICS{RETURN}.");
    let by_pointer = own("CICS{ADDRESS EIB(PE)}.\nSET ADDRESS OF MY-EIB TO PE.\nDISPLAY MY-TRNID.\nCICS{RETURN}.");
    // A qualifier reads nothing itself.
    let qualified = own("CICS{ADDRESS EIB(ADDRESS OF MY-EIB)}.\nDISPLAY MY-TRNID OF MY-EIB.\nCICS{RETURN}.");
    for (outside, source) in [(&[][..], &direct), (&["CICSECM(LINKAGE=NO)"][..], &direct), (&[][..], &by_pointer), (&[][..], &qualified)] {
        shows(MF, outside, TASK, source, "CU01\n");
        let (_, result, _) = outcome(MF, outside, "[cics]\ncommarea = { value = 'wxyz' }", source);
        assert!(result.as_ref().unwrap_err().contains("P uses EIBTRNID, so the description of the input needs `cics.transaction`"), "{result:?}");
    }
    // [MF] A coercion, which can be behind the pointer or ADDRESS OF, tells only the type (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0). MOVE does what
    // SET does (HRLHLHPDFA02 of Enterprise Developer 2.1).
    for name in ["TYPE2", "KIND2"] {
        let statements = [
            "SET ADDRESS OF MY-EIB TO PE AS T", "SET ADDRESS OF MY-EIB AS T TO PE", "SET ADDRESS OF MY-EIB TO PE OF G AS T",
            "MOVE PE TO ADDRESS OF MY-EIB", "MOVE PE AS T TO ADDRESS OF MY-EIB", "MOVE PE TO ADDRESS OF MY-EIB AS T", "MOVE PE OF G AS T TO ADDRESS OF MY-EIB",
        ];
        for set in statements {
            let pointer = if set.contains("OF G") { "01 G.\n05 PE POINTER." } else { "01 PE POINTER." };
            let data = format!("01 {name} TYPEDEF PIC X(12).\n{pointer}");
            let set = set.replace(" AS T", &format!(" AS {name}"));
            let coerced = program("", &data, "01 MY-EIB.\n05 FILLER PIC X(8).\n05 MY-TRNID PIC X(4).", "", &format!("CICS{{ADDRESS EIB(PE)}}.\n{set}.\nDISPLAY MY-TRNID.\nCICS{{RETURN}}."));
            shows(MF, &[], TASK, &coerced, "CU01\n");
        }
    }
    // The pointer, or ADDRESS OF the record, used otherwise.
    for copies in ["SET PX TO PE", "MOVE PE TO PX"] {
        refused(MF, &[], &own(&format!("CICS{{ADDRESS EIB(PE)}}.\n{copies}.\nCICS{{RETURN}}.")), "not supported: PE, which has the address of the EIB from ADDRESS EIB");
    }
    refused(MF, &[], &own("CICS{ADDRESS EIB(PE)}.\nSET ADDRESS OF MY-EIB TO PE.\nSET PX TO ADDRESS OF MY-EIB.\nCICS{RETURN}."), "not supported: ADDRESS OF MY-EIB, which has the address of the EIB");
    // DFHEIBLK of the translator as a whole.
    refused(MF, &[], &own("MOVE DFHEIBLK TO W.\nCICS{RETURN}."), "not supported: DFHEIBLK as a whole, other than as an argument which CALL passes BY REFERENCE");
    // A pointer which redefines the one which has the address of the EIB.
    let aliased = program("", "01 PE POINTER.\n01 PE-X REDEFINES PE USAGE POINTER.", "01 R2.\n05 FILLER PIC X(8).\n05 T2 PIC X(4).", "", "CICS{ADDRESS EIB(PE)}.\nSET ADDRESS OF R2 TO PE-X.\nDISPLAY T2.\nCICS{RETURN}.");
    refused(MF, &[], &aliased, "not supported: PE-X, which has the address of the EIB from ADDRESS EIB, or is part of what has it or redefines it");
}

/// An item in a record which gets the address of the EIB with ADDRESS EIB (dfhp4_address), where it is in the
/// record is not known (after an item with DYNAMIC LENGTH): which fields of the EIB it reads cannot be told, a point
/// which no manual settles (UCI052, docs/unspecified-behaviour.md), which no level accepts.
#[test]
fn item_not_placed_in_a_record_of_the_eib_dfhp4_address() {
    let source = program("", "01 PE POINTER.", "01 MY-EIB.\n05 D PIC X DYNAMIC LENGTH.\n05 MY-TRNID PIC X(4).", "", "CICS{ADDRESS EIB(ADDRESS OF MY-EIB)}.\nDISPLAY MY-TRNID.\nCICS{RETURN}.");
    let errors = lowered(IBM, &[], &source).map(|p| p[0].to_string()).unwrap_err();
    let error = errors.iter().find(|e| e.contains("not supported: MY-TRNID, in a record which has the address of the EIB, as where it is in the record is not known"));
    assert!(error.is_some_and(|e| e.contains(" (UCI052 unspecified.cics.") && e.contains("; no level accepts it)")), "{errors:?}");
}

/// NOCICSECM, the default (HRCDRHCDIR9K), after CICSECM(LINKAGE=NO): LINKAGE again.
#[test]
fn nocicsecm_after_linkage_no_hrcdrhcdir9k() {
    shows(MF, &["CICSECM(LINKAGE=NO)", "NOCICSECM"], TASK, &inserted(""), "CU01 wxyz\n");
}

/// LINKAGE=NO and LINKAGE=YES, the default, of CICSECM (HRCORHCPRE04), which only comes from outside the source
/// (HRCDRHCDIR9K).
#[test]
fn cicsecm_linkage_hrcorhcpre04_hrcdrhcdir9k() {
    shows(MF, &[], TASK, &inserted(""), "CU01 wxyz\n");
    shows(MF, &["CICSECM(LINKAGE=YES)"], TASK, &inserted(""), "CU01 wxyz\n");
    shows(MF, &["CICSECM(LINKAGE=NO)"], TASK, &addressed(""), "CU01 wxyz\n");
    refused(MF, &["CICSECM(LINK=N)"], &inserted(""), "not supported: EIBTRNID, which the program does not declare");
    refused(MF, &[], &addressed("$SET CICSECM(LINKAGE=NO)"), "not supported: the option CICSECM(LINKAGE=NO), in the source, as its page does not let it be in $SET (HRCDRHCDIR9K)");
}

const SHOP: &str = r#"[ims]
[[ims.pcbs]]
type = "io"
[[ims.pcbs]]
type = "db"
name = "SHOP"
database = "SHOPDB"
procopt = "AP"
[[ims.databases]]
name = "SHOPDB"
organization = "HIDAM"
segments = [{ name = "CUST", length = 10, key = { name = "CUSTNO", start = 1, length = 3 } }]
records = [["CUST", "001ALICE  "]]
"#;

/// EXEC DLI with XOPTS(DLI) ("You must specify it with the XOPTS option", APG p. 87) and with CICSECM(EXECDLI)
/// (GUID-32A6B455): executed as without them.
#[test]
fn exec_dli_with_dli_apg_page_87_and_execdli_guid_32a6b455() {
    let dli = |before: &str| program(before, "01 AREA PIC X(10).", "", "", "DLI{GU USING PCB(2) SEGMENT(CUST) INTO(AREA)}.\nDISPLAY DIBSTAT '|' AREA.");
    shows(IBM, &[], SHOP, &dli(""), "  |001ALICE\n");
    shows(IBM, &[], SHOP, &dli("CBL XOPTS(DLI)"), "  |001ALICE\n");
    shows(MF, &["CICSECM(EXECDLI)"], SHOP, &dli(""), "  |001ALICE\n");
}

/// The EIB passed by CALL BY REFERENCE: what the program called reads of it through its parameter, by where it is
/// in the EIB (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39), has to be known, whether it
/// is a program for CICS with NOLINKAGE and a DFHEIBLK of its own (APG p. 91) or no program for CICS.
#[test]
fn eib_passed_by_call_apr_pages_38_39() {
    let (told, untold) = ("[cics]\ntransaction = 'CU01'", "[cics]");
    let needs = "Q uses EIBTRNID, so the description of the input needs `cics.transaction`";
    // NOLINKAGE: P passes its record over the EIB, Q has DFHEIBLK of its own.
    let main = program("", "01 PE POINTER.", "01 MY-EIB PIC X(85).", "", "CICS{ADDRESS EIB(PE)}.\nSET ADDRESS OF MY-EIB TO PE.\nCALL 'Q' USING MY-EIB.\nCICS{RETURN}.");
    let sub = program("", "01 PQ POINTER.", "01 DFHEIBLK.\n05 FILLER PIC X(8).\n05 EIBTRNID PIC X(4).", " USING DFHEIBLK", "CICS{ADDRESS EIB(PQ)}.\nDISPLAY EIBTRNID.\nGOBACK.");
    let nolinkage = ["CICSECM(LINKAGE=NO)"];
    shows(MF, &nolinkage, told, &two(&main, &sub), "CU01\n");
    let (_, result, _) = outcome(MF, &nolinkage, untold, &two(&main, &sub));
    assert!(result.as_ref().unwrap_err().contains(needs), "{result:?}");
    // LINKAGE: P passes DFHEIBLK of the translator to Q, which is no program for CICS.
    let main = program("", "", "", "", "CALL 'Q' USING DFHEIBLK.\nCICS{RETURN}.");
    let sub = program("", "", "01 E.\n05 FILLER PIC X(8).\n05 TR PIC X(4).", " USING E", "DISPLAY TR.\nGOBACK.");
    shows(MF, &[], told, &two(&main, &sub), "CU01\n");
    let (out, result, _) = outcome(MF, &[], untold, &two(&main, &sub));
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains(needs), "{result:?}");
    // BY CONTENT passes a copy, which is not checked: refused.
    refused(MF, &[], &program("", "", "", "", "CALL 'Q' USING BY CONTENT DFHEIBLK.\nCICS{RETURN}."), "not supported: DFHEIBLK as a whole, other than as an argument which CALL passes BY REFERENCE");
}

/// A whole field of the EIB passed by CALL BY REFERENCE, `CALL 'Q' USING EIBTRNID`, or a part of the EIB which
/// starts at a field, `DFHEIBLK(9:4)`: what the program called reads through its parameter is checked from that
/// field on, by where the fields are in the EIB (CICS TS 5.3 Application Programming Reference SC34-7402-00,
/// pp. 38-39).
#[test]
fn eib_field_passed_by_call_apr_pages_38_39() {
    let told = "[cics]\ntransaction = 'CU01'";
    let sub = program("", "", "01 T PIC X(4).", " USING T", "DISPLAY T.\nGOBACK.");
    for argument in ["EIBTRNID", "DFHEIBLK(9:4)", "MY-EIB(9:4)"] {
        let main = program("", "", "01 MY-EIB PIC X(85).", "", &format!("CICS{{ADDRESS EIB(ADDRESS OF MY-EIB)}}.\nCALL 'Q' USING {argument}.\nCICS{{RETURN}}."));
        shows(MF, &[], told, &two(&main, &sub), "CU01\n");
    }
    // Q reads past EIBTRNID, the next 4 bytes: EIBTASKN.
    let main = program("", "", "", "", "CALL 'Q' USING EIBTRNID.\nCICS{RETURN}.");
    let past = program("", "", "01 T.\n05 FILLER PIC X(4).\n05 N PIC X(4).", " USING T", "DISPLAY N.\nGOBACK.");
    let (out, result, _) = outcome(MF, &[], told, &two(&main, &past));
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains("Q uses EIBTASKN, so the description of the input needs `cics.task`"), "{result:?}");
    // What Q does not read is not needed: EIBTRNID only, though EIBTASKN is not told.
    let first = program("", "", "01 T.\n05 F PIC X(4).\n05 N PIC X(4).", " USING T", "DISPLAY F.\nGOBACK.");
    shows(MF, &[], told, &two(&main, &first), "CU01\n");
}

/// A field of the EIB passed by CALL to a program which takes the address of its parameter: from there it reaches
/// the fields before it too (SET ... DOWN BY 8 from EIBTRNID is EIBTIME), so all fields of the EIB have to be known
/// (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39). Subscripts and reference modification
/// do not reach before it, as they are always checked.
#[test]
fn eib_field_and_bytes_before_it_apr_pages_38_39() {
    let told = "[cics]\ntransaction = 'CU01'";
    let main = program("", "", "", "", "CALL 'Q' USING EIBTRNID.\nCICS{RETURN}.");
    let down = program("", "01 PQ POINTER.", "01 T PIC X(4).\n01 X PIC X(12).", " USING T", "SET PQ TO ADDRESS OF T.\nSET PQ DOWN BY 8.\nSET ADDRESS OF X TO PQ.\nDISPLAY X.\nGOBACK.");
    let (out, result, _) = outcome(MF, &[], told, &two(&main, &down));
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains("Q uses EIBTIME, so the description of the input needs `now`"), "{result:?}");
    // Reference modification and a subscript from 0.
    for (linkage, display, why) in [("01 T PIC X(4).", "T(K:4)", "T(0:4) is not within its 4 characters"), ("01 T.\n05 E PIC X(2) OCCURS 2.", "E(K)", "is 0, and has to be from 1 to 2")] {
        let before = program("", "01 K PIC 9 VALUE 0.", linkage, " USING T", &format!("DISPLAY {display}.\nGOBACK."));
        let (out, result, _) = outcome(MF, &[], told, &two(&main, &before));
        assert_eq!(out, "", "{display}");
        assert!(result.as_ref().unwrap_err().contains(why), "{display}: {result:?}");
    }
}

/// Where what the program called reads of the EIB cannot be told from its parameter, it is refused when the EIB is
/// passed (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39): a part of the EIB which does not
/// start at one of its fields, and a GLOBAL parameter, which programs that it contains read.
#[test]
fn eib_passed_by_call_refused_apr_pages_38_39() {
    let told = "[cics]\ntransaction = 'CU01'";
    let sub = program("", "", "01 T PIC X(4).", " USING T", "DISPLAY T.\nGOBACK.");
    for argument in ["DFHEIBLK(10:3)", "MY-EIB(10:3)", "EIBTRNID(2:3)"] {
        let main = program("", "", "01 MY-EIB PIC X(85).", "", &format!("CICS{{ADDRESS EIB(ADDRESS OF MY-EIB)}}.\nCALL 'Q' USING {argument}.\nCICS{{RETURN}}."));
        let (out, result, _) = outcome(MF, &[], told, &two(&main, &sub));
        assert_eq!(out, "", "{argument}");
        assert!(result.as_ref().unwrap_err().contains("not supported: Q gets as an argument a part of the EIB which does not start at one of its fields"), "{argument}: {result:?}");
    }
    // Q has a GLOBAL parameter, which the program R in it reads: all fields are needed, also EIBTIME.
    let nested: String = [
        "IDENTIFICATION DIVISION.", "PROGRAM-ID. Q.", "DATA DIVISION.", "LINKAGE SECTION.", "01 E GLOBAL.", "05 FILLER PIC X(8).", "05 TR PIC X(4).",
        "PROCEDURE DIVISION USING E.", "CALL 'R'.", "GOBACK.", "IDENTIFICATION DIVISION.", "PROGRAM-ID. R.", "PROCEDURE DIVISION.", "DISPLAY TR.",
        "GOBACK.", "END PROGRAM R.", "END PROGRAM Q.",
    ]
    .iter()
    .map(|l| format!("       {l}\n"))
    .collect();
    let main = program("", "", "", "", "CALL 'Q' USING DFHEIBLK.\nCICS{RETURN}.");
    let source = format!("{main}       END PROGRAM P.\n{nested}");
    let (out, result, _) = outcome(MF, &[], told, &source);
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains("Q uses EIBTIME, so the description of the input needs `now`"), "{result:?}");
}

/// The EIB, or a part of it, passed BY REFERENCE by CALL to a routine which is not a program of this run (of DL/I,
/// of the SQLLIB, of unit tests), or by INVOKE to a method: what is read of it there cannot be told, so all the
/// fields of the EIB have to be known, and some never are (ADDRESS EIB, CICS TS 5.3 Application Programming Reference
/// SC34-7402-00, pp. 38-39). The whole EIB, a field, a part, a record which has its address, a parameter which has
/// it, by a name in an item: all refused. BY CONTENT and BY VALUE the caller reads the bytes, which is checked as its
/// own use; a CALL of a name which is nothing reads nothing; a run without CICS is as before.
#[test]
fn eib_passed_outside_the_run_apr_pages_38_39() {
    let told = "[cics]\ntransaction = 'CU01'\n[ims]";
    let refusal = "not supported: CALL of CBLTDLI, which is not a program of this run, passes the EIB, or a part of it, BY REFERENCE: what is read of it there cannot be told here, so all the fields of the EIB have to be known, and";
    let page = "(ADDRESS EIB, CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39)";
    let (data, linkage) = ("01 NM PIC X(8) VALUE 'CBLTDLI'.", "01 MY-EIB PIC X(85).");
    for argument in ["DFHEIBLK", "EIBTRNID", "BY REFERENCE EIBCALEN", "DFHEIBLK(9:4)", "DFHEIBLK(10:3)", "MY-EIB", "MY-EIB(9:4)"] {
        for called in ["'CBLTDLI'", "NM"] {
            let main = program("", data, linkage, "", &format!("CICS{{ADDRESS EIB(ADDRESS OF MY-EIB)}}.\nDISPLAY 'before'.\nCALL {called} USING {argument}.\nDISPLAY 'no'.\nCICS{{RETURN}}."));
            let (out, result, _) = outcome(MF, &[], told, &main);
            assert_eq!(out, "before\n", "{called} {argument}");
            let text = result.unwrap_err();
            assert!(text.contains(refusal) && text.contains(page), "{called} {argument}: {text}");
        }
    }
    // A program of the run which gets the EIB and passes its parameter on to CBLTDLI.
    let main = program("", "", "", "", "CALL 'Q' USING DFHEIBLK.\nCICS{RETURN}.");
    let on = program("", "", "01 T PIC X(85).", " USING T", "CALL 'CBLTDLI' USING T.\nGOBACK.");
    let (out, result, _) = outcome(MF, &[], told, &two(&main, &on));
    assert_eq!(out, "");
    assert!(result.unwrap_err().contains(refusal));
    // A unit test routine, and a routine of the SQLLIB of Pro*COBOL.
    for (routine, pro_cobol) in [("MFU_ASSERT_FAIL_Z", false), ("SQLGLM", true)] {
        let main = program("", "01 L PIC S9(9) COMP.", "", "", &format!("CALL '{routine}' USING EIBTRNID L L.\nCICS{{RETURN}}."));
        let (_, result, _) = PRO_COBOL.with(|p| {
            p.set(pro_cobol);
            let o = outcome(MF, &[], "[cics]\ntransaction = 'CU01'", &main);
            p.set(false);
            o
        });
        let text = result.unwrap_err();
        assert!(text.contains(&format!("not supported: CALL of {routine}, which is not a program of this run, passes the EIB")), "{text}");
    }
    // BY CONTENT and BY VALUE: the copy is not the EIB; the caller reads EIBTRNID and EIBCALEN, which are known.
    let extr = "[cics]\ntransaction = 'CU01'\n[[calls]]\nprogram = 'EXTR'\nrepeat = true";
    let main = program("", "", "", "", "CALL 'EXTR' USING BY CONTENT EIBTRNID BY VALUE EIBCALEN.\nDISPLAY 'after'.\nCICS{RETURN}.");
    shows(MF, &[], extr, &main, "after\n");
    // A name which is nothing: ON EXCEPTION, nothing is read.
    let gone = "[cics]\ntransaction = 'CU01'\n[[calls]]\nprogram = 'GONE'\nmissing = true";
    let main = program("", "", "", "", "CALL 'GONE' USING DFHEIBLK\nON EXCEPTION DISPLAY 'nothing'\nEND-CALL.\nCICS{RETURN}.");
    shows(MF, &[], gone, &main, "nothing\n");
    // Without CICS there is no EIB.
    let main = program("", "01 X PIC X(4) VALUE 'abcd'.", "", "", "CALL 'EXTR' USING X.\nDISPLAY X.");
    shows(MF, &[], "[[calls]]\nprogram = 'EXTR'", &main, "abcd\n");
    // INVOKE: the method is not looked for.
    let main = program("", "01 A USAGE OBJECT REFERENCE.", "", "", "DISPLAY 'before'.\nINVOKE A 'balance' USING EIBTRNID.\nCICS{RETURN}.");
    let (out, result, _) = outcome(MF, &[], "[cics]\ntransaction = 'CU01'", &main);
    assert_eq!(out, "before\n");
    let text = result.unwrap_err();
    assert!(text.contains("not supported: INVOKE of the method \"balance\" passes the EIB, or a part of it, BY REFERENCE") && text.contains(page), "{text}");
    // Refused before the run: the whole EIB other than to CALL BY REFERENCE, and an address of the EIB passed as a
    // value (`whole_eib` and `eib_overlays` in cobaltite-ir).
    let data = "01 A USAGE OBJECT REFERENCE.\n01 PE POINTER.";
    for (statement, why) in [
        ("INVOKE A 'balance' USING DFHEIBLK", "not supported: DFHEIBLK as a whole, other than as an argument which CALL passes BY REFERENCE"),
        ("CALL 'EXTR' USING BY CONTENT DFHEIBLK", "not supported: DFHEIBLK as a whole, other than as an argument which CALL passes BY REFERENCE"),
        ("CALL 'EXTR' USING BY VALUE ADDRESS OF EIBTRNID", "not supported: ADDRESS OF EIBTRNID, a field of the EIB"),
        ("CALL 'EXTR' USING BY REFERENCE ADDRESS OF EIBTRNID", "not supported: ADDRESS OF EIBTRNID, a field of the EIB"),
        ("CICS{ADDRESS EIB(PE)}.\nCALL 'EXTR' USING PE", "PE, which has the address of the EIB from ADDRESS EIB"),
        ("CICS{ADDRESS EIB(PE)}.\nCALL 'EXTR' USING BY VALUE PE", "PE, which has the address of the EIB from ADDRESS EIB"),
        ("CICS{ADDRESS EIB(ADDRESS OF MY-EIB)}.\nCALL 'EXTR' USING BY VALUE ADDRESS OF MY-EIB", "ADDRESS OF MY-EIB, which has the address of the EIB"),
    ] {
        let main = program("", data, linkage, "", &format!("{statement}.\nCICS{{RETURN}}."));
        refused(MF, &[], &main, why);
    }
}

/// A routine which the description of the input tells of only sets items and reads none of its arguments, so it
/// needs no field of the EIB which it gets, by CALL as by LINK and XCTL (CICS TS 5.3 Application Programming
/// Reference SC34-7402-00, pp. 38-39): the stand-in of `CALL 'SUB' USING DFHEIBLK DFHCOMMAREA` runs.
#[test]
fn eib_to_a_described_routine_apr_pages_38_39() {
    let toml = format!("{TASK}\n[[calls]]\nprogram = 'SUB'\nrepeat = true\n[calls.sets]\nDFHCOMMAREA = 'abcd'");
    let main = program("", "", "01 DFHCOMMAREA PIC X(4).", "", "CALL 'SUB' USING DFHEIBLK DFHCOMMAREA.\nDISPLAY DFHCOMMAREA.\nCICS{RETURN}.");
    shows(MF, &[], &toml, &main, "abcd\n");
    let toml = "[cics]\ntransaction = 'CU01'\n[[calls]]\nprogram = 'SUB'\nrepeat = true";
    for command in ["LINK", "XCTL"] {
        let main = program("", "", "", "", &format!("CICS{{{command} PROGRAM('SUB') COMMAREA(EIBTRNID)}}.\nDISPLAY 'back'.\nCICS{{RETURN}}."));
        let expected = if command == "LINK" { "back\n" } else { "" };
        shows(MF, &[], toml, &main, expected);
    }
    // A record over the EIB as the COMMAREA is read by the program which links, as a COMMAREA is: all its fields.
    let main = program("", "", "01 MY-EIB PIC X(85).", "", "CICS{ADDRESS EIB(ADDRESS OF MY-EIB)}.\nCICS{LINK PROGRAM('SUB') COMMAREA(MY-EIB)}.\nCICS{RETURN}.");
    let (out, result, _) = outcome(MF, &[], toml, &main);
    assert_eq!((out.as_str(), result), ("", Err("P uses EIBTIME, so the description of the input needs `now`".to_string())));
}

/// For GnuCOBOL an item of the LINKAGE SECTION without an address is passed as none, also in a run with CICS
/// (`parameters_for`); it is not taken for the EIB.
#[test]
fn gnucobol_unaddressed_argument_with_cics() {
    let main = program("", "01 PN POINTER.", "01 L PIC X(4).", "", "SET ADDRESS OF L TO PN.\nCALL 'Q' USING L.\nCICS{RETURN}.");
    let sub = program("", "", "01 X PIC X(4).", " USING X", "IF ADDRESS OF X = NULL\nDISPLAY 'null'\nEND-IF.\nGOBACK.");
    shows(Dialect::GnuCobol, &[], "[cics]", &two(&main, &sub), "null\n");
}

const EBCDIC: &str = "$SET CHARSET\"EBCDIC\"";

/// The first task of the EBCDIC program below.
const IN_EBCDIC: &str = "now = 2024-12-31T08:30:05+01:00\n[cics]\ntransaction = 'CU01'\nterminal = 'T1'\naid = 'PF3'\n[cics.assign]\nAPPLID = 'PROD'";

/// CHARSET"EBCDIC" (HRCDRHCDIR1T), which DIALECT"ENTCOBOL" sets (HRCDRHCDIRB5): EXEC CICS is executed as on CICS TS,
/// which runs in EBCDIC, and as in an Enterprise Server region whose programs have it (HCOMCMJCLOS027 of Enterprise
/// Developer 11.0). The text fields of the EIB, EIBAID and what ASSIGN and FORMATTIME set are EBCDIC; EIBDATE and
/// EIBTIME are packed and EIBCALEN binary, as in ASCII (EIB fields, CICS TS 5.3 Application Programming Reference
/// SC34-7402-00, Appendix A); names are converted to ASCII to be found. EIBAID has the byte of DFHAID on the
/// mainframe: X'F3' for PF3, X'7D' for ENTER.
#[test]
fn charset_ebcdic_eib_hcomcmjclos027_apr_appendix_a() {
    let data = "01 B PIC X(8).\n01 D PIC X(8).\n01 D10 PIC X(10).\n01 TM PIC S9(15) COMP-3.";
    let checks = "IF EIBTRNID = 'CU01' AND EIBTRMID = 'T1' DISPLAY 'NAMES'.\n\
        IF EIBDATE = 124366 AND EIBTIME = 83005\nAND EIBCALEN = 0 DISPLAY 'NUMBERS'.\n\
        DISPLAY EIBTRNID ' ' EIBTRMID '|'.\n\
        CICS{ASSIGN PROGRAM(B) APPLID(D)}.\n\
        IF B = 'P' DISPLAY 'PROGRAM ' B D.\n\
        CICS{ASKTIME ABSTIME(TM)}.\n\
        CICS{FORMATTIME ABSTIME(TM) YYYYMMDD(D10) DATESEP}.\n\
        IF D10 = '2024/12/31' DISPLAY D10.\n";
    let same = "NAMES\nNUMBERS\nCU01 T1  |\nPROGRAM P       PROD\n2024/12/31\n";
    // The same program gives the same with ASCII and with EBCDIC.
    for before in ["", EBCDIC] {
        shows(MF, &[], IN_EBCDIC, &program(before, data, "", "", &format!("{checks}CICS{{RETURN}}.")), same);
    }
    // The bytes are those of EBCDIC.
    let bytes = "IF EIBTRNID(1:1) = X'C3' AND EIBTRMID(3:1) = X'40'\nDISPLAY 'EIB EBCDIC'.\n\
        IF EIBAID = X'F3' DISPLAY 'PF3 F3'.\n\
        CICS{ASSIGN PROGRAM(B) APPLID(D)}.\n\
        IF B(1:2) = X'D740' AND D(1:1) = X'D7' AND D(8:1) = X'40'\nDISPLAY 'ASSIGN EBCDIC'.\n\
        CICS{ASKTIME ABSTIME(TM)}.\n\
        CICS{FORMATTIME ABSTIME(TM) YYYYMMDD(D10) DATESEP}.\n\
        IF D10(1:1) = X'F2' AND D10(5:1) = X'61'\nDISPLAY 'FORMATTIME EBCDIC'.\n\
        CICS{RETURN}.";
    shows(MF, &[], IN_EBCDIC, &program(EBCDIC, data, "", "", bytes), "EIB EBCDIC\nPF3 F3\nASSIGN EBCDIC\nFORMATTIME EBCDIC\n");
    shows(MF, &[], "[cics]\naid = 'ENTER'", &program(EBCDIC, "", "", "", "IF EIBAID = X'7D' DISPLAY 'ENTER 7D'.\nCICS{RETURN}."), "ENTER 7D\n");
    // A name in EBCDIC is found: ABEND with its code, shown in ASCII.
    let (out, result, _) = outcome(MF, &[], "[cics]", &program(EBCDIC, "", "", "", "CICS{ABEND ABCODE('OOPS')}.\nDISPLAY 'not after'."));
    let (ascii_out, ascii_result, _) = outcome(MF, &[], "[cics]", &program("", "", "", "", "CICS{ABEND ABCODE('OOPS')}.\nDISPLAY 'not after'."));
    assert_eq!((out, result), (ascii_out, ascii_result));
}

/// What is not converted between ASCII and EBCDIC is refused with CHARSET"EBCDIC", and nothing is executed: the
/// commands of EXEC CICS which read data of the description of the input or write to the output, `cics.commarea`, EXEC DLI and `ims` (CALL 'CBLTDLI', GUID-32A6B455).
#[test]
fn charset_ebcdic_refused_hrcdrhcdir1t() {
    let data = "01 A PIC X(4).\n01 PC POINTER.";
    for (command, what) in [
        ("READ FILE('F') INTO(A) RIDFLD(A)", "READ"),
        ("WRITEQ TS QUEUE('Q') FROM(A)", "WRITEQ TS"),
        ("SEND TEXT FROM(A)", "SEND TEXT"),
        ("RETRIEVE INTO(A)", "RETRIEVE"),
        ("ADDRESS TCTUA(PC)", "ADDRESS TCTUA"),
    ] {
        let source = program(EBCDIC, data, "", "", &format!("CICS{{{command}}}.\nCICS{{RETURN}}."));
        refused(MF, &[], &source, &format!("not supported: EXEC CICS {what} with CHARSET\"EBCDIC\", as what it reads from the description of the input or writes to the output is not converted between ASCII and EBCDIC here"));
    }
    let dli = program(EBCDIC, "01 AREA PIC X(10).", "", "", "DLI{GU USING PCB(2) SEGMENT(CUST) INTO(AREA)}.");
    refused(MF, &["CICSECM(EXECDLI)"], &dli, "not supported: EXEC DLI with CHARSET\"EBCDIC\"");
    let (out, result, _) = outcome(MF, &[], SHOP, &program(EBCDIC, "", "", "", "DISPLAY 'started'.\nSTOP RUN."));
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains("not supported: `ims` of the description of the input with CHARSET\"EBCDIC\""), "{result:?}");
    let (out, result, _) = outcome(MF, &[], TASK, &program(EBCDIC, "", "01 DFHCOMMAREA.\n05 CA PIC X(4).", "", "DISPLAY 'started'.\nCICS{RETURN}."));
    assert_eq!(out, "");
    assert!(result.as_ref().unwrap_err().contains("not supported: `cics.commarea` with CHARSET\"EBCDIC\""), "{result:?}");
}

/// Each command which runs with CHARSET"EBCDIC" does the same as with ASCII (HRCDRHCDIR1T, HCOMCMJCLOS027): what it
/// shows, also what RETURN with options writes to the output, which is ASCII, and the separators of FORMATTIME, which
/// it reads from the program in EBCDIC and puts back in EBCDIC (FORMATTIME, CICS TS 5.3 Application Programming
/// Reference SC34-7402-00).
#[test]
fn charset_ebcdic_commands_as_in_ascii_hrcdrhcdir1t() {
    let data = "01 A PIC X(4).\n01 D10 PIC X(10).\n01 D8 PIC X(8).\n01 TM PIC S9(15) COMP-3.\n01 PC POINTER.\n01 Z PIC X VALUE 'Z'.";
    let linkage = "01 DFHCOMMAREA PIC X(4).\n01 L PIC X(4).";
    let now = "now = 2024-12-31T08:30:05+01:00\n[cics]";
    let cases: &[(&str, &str, &str, &str)] = &[
        ("[cics]", "MOVE 'abcd' TO A.\nCICS{XCTL PROGRAM('Q') COMMAREA(A)}.\nDISPLAY 'no'.",
            "IF EIBCALEN = 4 AND DFHCOMMAREA = 'abcd'\nDISPLAY 'XCTL ' DFHCOMMAREA.\nCICS{ASSIGN PROGRAM(D8)}.\nDISPLAY D8 '|'.\nCICS{RETURN}.",
            "XCTL abcd\nQ       |\n"),
        ("[cics]", "CICS{HANDLE ABEND LABEL(L1)}.\nCICS{ABEND ABCODE('OOPS')}.\nGOBACK.\nL1.\nCICS{ASSIGN ABCODE(A)}.\nIF A = 'OOPS' DISPLAY 'ABEND ' A.\nCICS{RETURN}.",
            "", "ABEND OOPS\n"),
        ("[cics]", "CICS{HANDLE CONDITION LENGERR(L1)}.\nCICS{ENQ RESOURCE(A) LENGTH(4)}.\nCICS{DEQ RESOURCE(A) LENGTH(4)}.\nCICS{ENQ RESOURCE(A) LENGTH(0)}.\nDISPLAY 'no'.\nL1.\nDISPLAY 'LENGERR'.\nCICS{RETURN}.",
            "", "LENGERR\n"),
        ("[cics]", "CICS{HANDLE CONDITION LENGERR(L1)}.\nCICS{PUSH HANDLE}.\nCICS{POP HANDLE}.\nCICS{ENQ RESOURCE(A) LENGTH(0)}.\nDISPLAY 'no'.\nL1.\nDISPLAY 'POPPED'.\nCICS{RETURN}.",
            "", "POPPED\n"),
        (now, "CICS{DELAY INTERVAL(10)}.\nCICS{ASKTIME}.\nIF EIBTIME = 83015 DISPLAY 'DELAYED'.\nCICS{RETURN}.", "", "DELAYED\n"),
        ("[cics]", "CICS{GETMAIN SET(PC) LENGTH(4) INITIMG(Z)}.\nSET ADDRESS OF L TO PC.\nIF L = 'ZZZZ' DISPLAY 'GETMAIN ' L.\nCICS{FREEMAIN DATAPOINTER(PC)}.\nCICS{RETURN}.",
            "", "GETMAIN ZZZZ\n"),
        ("[cics]", "CICS{SYNCPOINT}.\nDISPLAY 'SYNCED'.\nCICS{RETURN}.", "", "EXEC CICS SYNCPOINT\nSYNCED\n"),
        ("[cics]", "MOVE 'wxyz' TO A.\nCICS{RETURN TRANSID('CU02') COMMAREA(A)}.", "", "EXEC CICS RETURN TRANSID('CU02') COMMAREA('wxyz')\n"),
        (now, "CICS{ASKTIME ABSTIME(TM)}.\nCICS{FORMATTIME ABSTIME(TM) YYYYMMDD(D10)\nDATESEP('-') TIME(D8) TIMESEP(':')}.\nDISPLAY D10 ' ' D8.\nCICS{RETURN}.",
            "", "2024-12-31 08:30:05\n"),
    ];
    for &(toml, main, sub, expected) in cases {
        for before in ["", EBCDIC] {
            let p = program(before, data, linkage, "", main);
            let source = if sub.is_empty() { p } else { two(&p, &program("", data, linkage, "", sub)) };
            let (out, result, _) = outcome(MF, &[], toml, &source);
            let trimmed: String = out.lines().map(|l| format!("{}\n", l.trim_end())).collect();
            assert_eq!((trimmed.as_str(), result), (expected, Ok(0)), "{before}\n{source}");
        }
    }
    // The separators are EBCDIC in the item: '-' X'60' and ':' X'7A'.
    let bytes = "CICS{ASKTIME ABSTIME(TM)}.\nCICS{FORMATTIME ABSTIME(TM) YYYYMMDD(D10)\nDATESEP('-') TIME(D8) TIMESEP(':')}.\n\
        IF D10(5:1) = X'60' AND D8(3:1) = X'7A' DISPLAY 'EBCDIC'.\nCICS{RETURN}.";
    shows(MF, &[], now, &program(EBCDIC, data, linkage, "", bytes), "EBCDIC\n");
}

/// A number of `cics.assign` is put with CHARSET"EBCDIC" as by a MOVE: into a binary item as it is, into a zoned
/// one with the digits X'F0' to X'F9' (HRCDRHCDIR1T; HRLHLHCLANU933). The keys PF22 and CLRPARTN, whose
/// characters in DFHAID are not ASCII, are refused also then.
#[test]
fn charset_ebcdic_assign_numbers_and_keys_hrcdrhcdir1t() {
    let toml = "[cics]\n[cics.assign]\nTCTUALENG = 4";
    let binary = program(EBCDIC, "01 H PIC S9(4) COMP.", "", "", "CICS{ASSIGN TCTUALENG(H)}.\nIF H = 4 DISPLAY 'BINARY'.\nCICS{RETURN}.");
    shows(MF, &[], toml, &binary, "BINARY\n");
    let display = program(EBCDIC, "01 N PIC 9(4).\n01 X REDEFINES N PIC X(4).", "", "", "CICS{ASSIGN TCTUALENG(N)}.\nIF X = X'F0F0F0F4' DISPLAY 'ZONED'.\nDISPLAY N.\nCICS{RETURN}.");
    shows(MF, &[], toml, &display, "ZONED\n0004\n");
    for key in ["PF22", "CLRPARTN"] {
        let error = Description::parse(&format!("format = 1\n[cics]\naid = '{key}'"), "in.toml", Path::new("")).err().expect("refused").to_string();
        assert!(error.contains(&format!("not supported: the key {key}, as its character is not in ASCII, and its byte in EBCDIC is not taken either")), "{error}");
    }
}

/// LINK and XCTL to a program which only the description tells of run with CHARSET"EBCDIC" (HRCDRHCDIR1T): what it
/// sets in the COMMAREA is EBCDIC as all data (texts converted, zoned digits X'F0' to X'F9' with the sign of IBM,
/// packed numbers as they are), control comes back after LINK, and a missing one is PGMIDERR as with ASCII (CICS TS
/// 5.3 Application Programming Reference SC34-7402-00, LINK and XCTL).
#[test]
fn charset_ebcdic_link_and_xctl_to_described_hrcdrhcdir1t() {
    let data = "01 CA.\n05 CT PIC X(4).\n05 CN PIC S9(3).\n05 CP PIC S9(3) COMP-3.\n01 CX REDEFINES CA PIC X(9).\n01 R PIC S9(8) COMP.";
    let procedure = "CICS{LINK PROGRAM('ELSEPGM') COMMAREA(CA)}.\nIF CX = X'C1C24040F0F1D2012D' DISPLAY 'LINKED'.\nDISPLAY CT.\n\
                     CICS{LINK PROGRAM('GONE') RESP(R)}.\nIF R = 27 DISPLAY 'PGMIDERR'.\nCICS{XCTL PROGRAM('OTHER') COMMAREA(CA)}.\nDISPLAY 'not after'.";
    let toml = "[cics]\n[[calls]]\nprogram = 'ELSEPGM'\n[calls.sets]\nCT = 'AB'\nCN = -12\nCP = -12\n[[calls]]\nprogram = 'GONE'\nmissing = true\n\
                [[calls]]\nprogram = 'OTHER'\n[calls.sets]\nCT = 'CD'";
    shows(MF, &[], toml, &program(EBCDIC, data, "", "", procedure), "LINKED\nAB\nPGMIDERR\n");
}

/// NOLENGTH: the translator makes no length for a command which leaves out LENGTH but has a data area (CICS TS 5.3
/// Application Programming Guide SC34-7401-00, p. 91), so that LENGTH "must be specified" as in C (Application
/// Programming Reference SC34-7402-00, p. 10): such a command is refused, as CICS would get no length. One with the
/// length option of its data area (FROMLENGTH of WEB SEND, VALUELENGTH of WEB WRITE HTTPHEADER), or without a data
/// area, is done as with LENGTH, the default (p. 89); TEXT of SEND TEXT is a word, not a data area; RESOURCE of ENQ and
/// DEQ without LENGTH is the address of the area, whose length is not made (APR p. 200). FLENGTH of the commands of
/// containers, and LENGTH of SEND MAP without FROM, which takes the record of the map (APR, SEND MAP), are refused as
/// well, as no page says whether NOLENGTH keeps the translator from making them.
#[test]
fn nolength_apg_page_91_apr_page_10() {
    let commarea = "01 DFHCOMMAREA.\n05 CA PIC X(4).";
    let data = "01 A PIC X(4) VALUE 'abcd'.\n01 N PIC S9(8) COMP VALUE 4.";
    let enq = "CICS{ENQ RESOURCE(A)}.\nCICS{DEQ RESOURCE(A)}.\nDISPLAY EIBTRNID ' ' CA.\nCICS{RETURN}.";
    for before in ["CBL XOPTS(NOLENGTH)", "CBL RENT,CICS('NOLENGTH')", "CBL XOPTS(NOLENGTH LENGTH)", ""] {
        shows(IBM, &[], TASK, &program(before, data, commarea, "", enq), "CU01 wxyz\n");
    }
    let with_length = [
        "CICS{XCTL PROGRAM('Q') COMMAREA(A)\nLENGTH(4)}.",
        "CICS{RETURN TRANSID('T1') COMMAREA(A)\nLENGTH(4)}.",
        "CICS{PUT CONTAINER('C1')\nCHANNEL('H1') FROM(A) FLENGTH(4)}.\nCICS{RETURN}.",
        "CICS{RETURN TRANSID('T1')}.",
        "CICS{WEB SEND FROM(A) FROMLENGTH(N)}.\nCICS{RETURN}.",
        "CICS{WEB WRITE HTTPHEADER(A)\nNAMELENGTH(N) VALUE(A) VALUELENGTH(N)}.\nCICS{RETURN}.",
        "CICS{READQ TS\nQUEUE('Q1') INTO(A) LENGTH(N) ITEM(1)}.\nCICS{RETURN}.",
        "CICS{SEND TEXT FROM(A) LENGTH(4)}.\nCICS{RETURN}.",
        "CICS{SEND MAP('M1') MAPSET('S1') MAPONLY}.\nCICS{RETURN}.",
    ];
    for procedure in with_length {
        let source = program("CBL XOPTS(NOLENGTH)", data, "", "", procedure);
        assert!(lowered(IBM, &[], &source).is_ok(), "{:?}\n{source}", lowered(IBM, &[], &source).err());
    }
    let pages = "(CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91; Application Programming Reference SC34-7402-00, p. 10)";
    let without = [
        ("CICS{XCTL PROGRAM('Q') COMMAREA(A)}.", "XCTL", "LENGTH", "COMMAREA"),
        ("CICS{RETURN TRANSID('T1') COMMAREA(A)}.", "RETURN", "LENGTH", "COMMAREA"),
        ("CICS{LINK PROGRAM('Q') COMMAREA(A)}.\nCICS{RETURN}.", "LINK", "LENGTH", "COMMAREA"),
        ("CICS{WRITEQ TS QUEUE('Q1') FROM(A)}.\nCICS{RETURN}.", "WRITEQ", "LENGTH", "FROM"),
        ("CICS{READQ TS\nQUEUE('Q1') INTO(A) ITEM(1)}.\nCICS{RETURN}.", "READQ", "LENGTH", "INTO"),
        ("CICS{SEND TEXT FROM(A)}.\nCICS{RETURN}.", "SEND TEXT", "LENGTH", "FROM"),
        ("CICS{WEB SEND FROM(A)}.\nCICS{RETURN}.", "WEB SEND", "FROMLENGTH", "FROM"),
    ];
    for (procedure, name, length, area) in without {
        let source = program("CBL XOPTS(NOLENGTH)", data, "", "", procedure);
        refused(IBM, &[], &source, &format!("not supported: EXEC CICS {name} without {length}, as with NOLENGTH the translator of CICS makes no length for {area}, which then has to be given {pages}"));
    }
    let container = "CICS{PUT CONTAINER('C1')\nCHANNEL('H1') FROM(A)}.\nCICS{RETURN}.";
    assert!(lowered(IBM, &[], &program("", data, "", "", container)).is_ok());
    refused(IBM, &[], &program("CBL XOPTS(NOLENGTH)", data, "", "", container), &format!("not supported: EXEC CICS PUT CONTAINER without FLENGTH, as with NOLENGTH the translator of CICS makes no LENGTH, and no page tells whether it makes FLENGTH then {pages}"));
    let map = "CICS{SEND MAP('M1') MAPSET('S1')}.\nCICS{RETURN}.";
    refused(IBM, &[], &program("CBL XOPTS(NOLENGTH)", "01 M1O PIC X(20).", "", "", map), &format!("not supported: EXEC CICS SEND MAP without FROM and LENGTH, as with NOLENGTH the translator of CICS makes no length, and no page tells whether it makes one for the record of the map which it takes for FROM {pages}"));
}

/// FUNCTION of CICSECM (HRCORHCPRE02): a command which the preprocessor of Enterprise Developer 11.0 does not support
/// ("command not supported" on its page, such as ROUTE, HRRHCAPIAR0Q, and DELETE COUNTER, HRRHCAPIAD0C) is a comment
/// with NOOP, and so does nothing; with ABEND it abends when it is executed, with the abend code FUNC (HCOMCMDEVES009);
/// without FUNCTION it is an error of the compiler, and refused. A command which Enterprise Developer supports but
/// which is not executed here, such as INQUIRE FILE (HRRHCAPISI0R), stays refused with NOOP. COBEC0016W and COBEC0017W
/// say that such a command becomes "an Unsupported Function abend call or a 'no-op' call".
#[test]
fn cicsecm_function_hrcorhcpre02_hcomcmdeves009() {
    let source = |commands: &str| program("", "", "01 DFHCOMMAREA.\n05 CA PIC X(4).", "", &format!("DISPLAY 'before'.\n{commands}\nDISPLAY EIBTRNID ' ' CA.\nCICS{{RETURN}}."));
    let unsupported = source("CICS{ROUTE}.\nCICS{DELETE COUNTER('C1') NOHANDLE}.");
    shows(MF, &["CICSECM(FUNCTION=NOOP)"], TASK, &unsupported, "before\nCU01 wxyz\n");
    shows(MF, &["CICSECM(FUNCTION=ABEND)", "CICSECM(FUNCTION=NOOP)"], TASK, &unsupported, "before\nCU01 wxyz\n");
    for commands in ["CICS{ROUTE}.", "CICS{DELETE COUNTER('C1') NOHANDLE}."] {
        let (out, result, _) = outcome(MF, &["CICSECM(FUNCTION=ABEND)"], TASK, &source(commands));
        assert_eq!(out, "before\n", "{commands}");
        assert!(result.as_ref().unwrap_err().contains("the task ends with the abend FUNC"), "{commands}: {result:?}");
    }
    refused(MF, &[], &unsupported, "not supported: EXEC CICS ROUTE");
    refused(MF, &["CICSECM(FUNCTION=NOOP)", "NOCICSECM"], &unsupported, "not supported: EXEC CICS ROUTE");
    refused(MF, &["CICSECM(FUNCTION=NOOP)"], &source("CICS{INQUIRE FILE('F1')}."), "not supported: EXEC CICS INQUIRE");
}

/// Options of the API reference of CICS which the pages of the commands in Enterprise Developer 11.0 do not list (UOW
/// of DEQ, HRRHCAPIAD0K; BYTEOFFSET of GET CONTAINER, HRRHCAPIAG0F; EXECUTABLE of GETMAIN, HRRHCAPIAG0I; NOSUSPEND of
/// READNEXT, READPREV and REWRITE, HRRHCAPIAR02, HRRHCAPIAR03, HRRHCAPIAR0P) are refused for Micro Focus, with or
/// without CICSECM(OPTION=...): its preprocessor makes an option which is not valid an error (COBEC1210E), and one which
/// it does not support an error without OPTION, and a comment or an abend with it (COBEC1213E, HRCORHCPRE05), and no
/// page tells which of the two these are. IBM takes them as the API reference has them; an option which Enterprise
/// Developer lists, such as LENGTH of DEQ, is executed with OPTION as without it. The same messages of the other
/// module are COBEC0021E and COBEC0020W; options which it ignores, COBEC0019I and COBEC1214I, are comments with or
/// without OPTION.
#[test]
fn unlisted_options_cobec1210_cobec1213_hrcorhcpre05() {
    let data = "01 A PIC X(4) VALUE 'abcd'.\n01 B PIC X(4).\n01 R PIC S9(8) COMP.\n01 P POINTER.";
    let why = |option: &str, name: &str, page: &str| {
        format!(
            "not supported: the option {option} of EXEC CICS {name} for Micro Focus, as {page} of Enterprise Developer does not list it, \
             and no page tells whether its preprocessor takes it as an option which is not valid (COBEC1210E), or as one which it \
             does not support, an error without CICSECM(OPTION=...) and with it a comment or an abend (COBEC1213E, HRCORHCPRE05)"
        )
    };
    let commands = [
        ("CICS{DEQ RESOURCE(A) LENGTH(4) UOW}.", "UOW", "DEQ", "HRRHCAPIAD0K"),
        ("CICS{GET CONTAINER('C1')\nCHANNEL('H1') INTO(B) BYTEOFFSET(2)}.", "BYTEOFFSET", "GET CONTAINER", "HRRHCAPIAG0F"),
        ("CICS{GETMAIN SET(P) FLENGTH(8) EXECUTABLE}.", "EXECUTABLE", "GETMAIN", "HRRHCAPIAG0I"),
        ("CICS{READNEXT FILE('F1')\nINTO(B) RIDFLD(A) NOSUSPEND}.", "NOSUSPEND", "READNEXT", "HRRHCAPIAR02"),
        ("CICS{READPREV FILE('F1')\nINTO(B) RIDFLD(A) NOSUSPEND}.", "NOSUSPEND", "READPREV", "HRRHCAPIAR03"),
        ("CICS{REWRITE FILE('F1') FROM(B) NOSUSPEND}.", "NOSUSPEND", "REWRITE", "HRRHCAPIAR0P"),
    ];
    for (command, option, name, page) in commands {
        let source = program("", data, "", "", &format!("{command}\nCICS{{RETURN}}."));
        for outside in [&[][..], &["CICSECM(OPTION=NOOP)"][..], &["CICSECM(OPTION=IGNORE)"][..], &["CICSECM(OPTION=ABEND)"][..]] {
            refused(MF, outside, &source, &why(option, name, page));
        }
        assert!(lowered(IBM, &[], &source).is_ok(), "{:?}\n{source}", lowered(IBM, &[], &source).err());
    }
    let listed = program("", data, "01 DFHCOMMAREA.\n05 CA PIC X(4).", "", "CICS{ENQ RESOURCE(A) LENGTH(4)}.\nCICS{DEQ RESOURCE(A) LENGTH(4)}.\nDISPLAY EIBTRNID ' ' CA.\nCICS{RETURN}.");
    for outside in [&[][..], &["CICSECM(OPTION=NOOP)"][..], &["CICSECM(OPTION=IGNORE)"][..], &["CICSECM(OPTION=ABEND)"][..]] {
        shows(MF, outside, TASK, &listed, "CU01 wxyz\n");
    }
}

/// A group with OCCURS UNBOUNDED and the number of its occurrences in it, into which a command puts something: for Micro Focus no page
/// tells its length (HRLHLHPDF40F), which is the point URR069. IBM has it (Enterprise COBOL 6.5 Language Reference, p. 210).
#[test]
fn unbounded_groups_which_commands_fill_hrlhlhpdf40f() {
    let linkage = "01 L.\n03 N PIC 9.\n03 E PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON N.";
    let source = |command: &str| {
        let procedure = format!("SET ADDRESS OF L TO ADDRESS OF R.\nCICS{{{command}}}.\nCICS{{RETURN}}.");
        program("", "01 R PIC X(12) VALUE '3ABCDE'.\n01 B PIC X(4).", linkage, "", &procedure)
    };
    let mut accepted = (*Rules::of(MF)).clone();
    accepted.unspecified.take("URR069=unguaranteed").unwrap();
    let accepted = Arc::new(accepted);
    for command in ["READQ TS QUEUE('Q') INTO(L) ITEM(1)", "ASSIGN USERID(L)", "READNEXT FILE('F1')\nINTO(B) RIDFLD(L)"] {
        let source = source(command);
        refused(MF, &[], &source, "changing L, which has OCCURS UNBOUNDED and the number of its occurrences in it (URR069 ");
        for lowered in [lowered_by(accepted.clone(), MF, &[], &source), lowered(IBM, &[], &source)] {
            assert!(lowered.is_ok(), "{:?}\n{source}", lowered.err());
        }
    }
    // Nothing is put into these.
    for command in ["WRITEQ TS QUEUE('Q') FROM(L)", "READ FILE('F1') INTO(B) RIDFLD(L)"] {
        let source = source(command);
        assert!(lowered(MF, &[], &source).is_ok(), "{:?}\n{source}", lowered(MF, &[], &source).err());
    }
}

/// The address of the COMMAREA, or of a record which redefines it, is NULL where the program gets none (CICS TS 5.3 Application Programming Guide
/// SC34-7401-00, pp. 34, 89; Enterprise COBOL 6.4 Language Reference, pp. 225, 443; HRLHLHPDF40K). CALLS-1173; with a COMMAREA it is the program
/// cics-call-address-ibm.cbl of cobaltite-cli.
#[test]
fn address_of_a_commarea_which_is_not_there_apg_pages_34_89() {
    let linkage = "01 DFHCOMMAREA PIC X(4).\n01 A REDEFINES DFHCOMMAREA PIC X(4).";
    let procedure = |item: &str| format!("SET Q TO ADDRESS OF {item}.\nIF Q = NULL DISPLAY 'null' ELSE DISPLAY 'there' END-IF.\nCICS{{RETURN}}.");
    for dialect in [IBM, MF] {
        for using in ["", " USING DFHCOMMAREA"] {
            for item in ["DFHCOMMAREA", "A"] {
                let source = program("", "01 Q POINTER.", linkage, using, &procedure(item));
                shows(dialect, &[], "[cics]\ntransaction = 'CU01'", &source, "null\n");
                shows(dialect, &[], TASK, &source, "there\n");
            }
        }
    }
}
