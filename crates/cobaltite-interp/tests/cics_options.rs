//! What the options of the translator of CICS do to a program: LINKAGE and NOLINKAGE in `CBL XOPTS(...)` of CICS TS
//! (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 89, 91) and LINKAGE=YES|NO of `CICSECM(...)` of
//! Enterprise Developer 11.0 (HRCORHCPRE04); DLI and EXECDLI with EXEC DLI. Which options are taken and which refused
//! is in cobaltite-rules/tests/cics_translator.rs.

use std::path::Path;
use std::sync::Arc;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Directives, Options, Rules};

const IBM: Dialect = Dialect::Ibm;
const MF: Dialect = Dialect::MicroFocus;

/// With the directives of Micro Focus from outside the source, if there are any.
fn lowered(dialect: Dialect, outside: &[&str], source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let directives = Arc::new(Directives { outside: outside.iter().map(|d| d.to_string()).collect(), folders: Vec::new() });
    let options = Options { rules: Rules::of(dialect), directives, ..Options::of(dialect) };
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
    // CICS passes the EIB and the COMMAREA first, which parameters would get.
    let using = program("CBL XOPTS(NOLINKAGE)", "", "01 DFHEIBLK PIC X(85).\n01 DFHCOMMAREA PIC X(4).", " USING DFHEIBLK DFHCOMMAREA", "DISPLAY DFHCOMMAREA.\nCICS{RETURN}.");
    refused(IBM, &[], &using, "not supported: parameters of a program for CICS with NOLINKAGE or LINKAGE=NO, which get the EIB and the COMMAREA first");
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
