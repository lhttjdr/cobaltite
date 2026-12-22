//! Pro*COBOL: what EXEC SQL VAR ... IS RAW and IS ROWID send, with the answers of a description of the input. RAW
//! sends the bytes as they are (Pro*COBOL Programmer's Guide 10.2, 4-6); the answers compare texts, so bytes which
//! are no text of UTF-8, as those of Japanese characters of a source in Shift_JIS or EUC-JP, are refused, naming
//! them, rather than read as U+FFFD, which another value is too. A ROWID holds the text which a statement put into
//! it (4-7, Table 4-7 on 4-14), which is ASCII; other bytes are refused.
//!
//! Not in `sql/cases.rs`, which the Java translation runs too: its runtime still reads them as the interpreter did
//! before (see the task T0262 in the ledger).

use std::path::Path;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::oracle::OracleOptions;

const SQLCA: &str = "01 SQLCA. 05 SQLCAID PIC X(8). 05 SQLCABC PIC S9(9) COMP-5. 05 SQLCODE PIC S9(9) COMP-5.
    05 SQLERRM. 49 SQLERRML PIC S9(4) COMP-5. 49 SQLERRMC PIC X(70). 05 SQLERRP PIC X(8).
    05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5. 05 SQLWARN. 10 SQLWARN0 PIC X. 10 SQLWARN1 PIC X. 10 SQLWARN2 PIC X.
    10 SQLWARN3 PIC X. 10 SQLWARN4 PIC X. 10 SQLWARN5 PIC X. 10 SQLWARN6 PIC X. 10 SQLWARN7 PIC X. 05 SQLEXT PIC X(8).";

/// What the program displays, and why it ended early, with its source read in `encoding` (None: UTF-8).
fn run(toml: &str, declarations: &str, procedure: &str, encoding: Option<&str>) -> (String, Result<i32, String>) {
    let procedure = procedure.replace("SQL{", "EXEC SQL ").replace('}', " END-EXEC");
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{SQLCA}\n{declarations}\nPROCEDURE DIVISION.\n{procedure}\n"
    );
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    cobaltite_core::util::set_thread_source_encoding(encoding).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*cobaltite_semantics::Rules::of(Default::default())).clone();
    rules.run.shown = Some(cobaltite_rules::Shown::Readable);
    let options = cobaltite_semantics::Options { rules: rules.into(), pro_cobol: true, oracle: OracleOptions::default(), ..Default::default() };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: encoding.is_none(), coverage: false });
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let programs = lowered.unwrap_or_else(|e| panic!("{:?}\n{source}", e.into_iter().map(|e| e.text).collect::<Vec<_>>()));
    let toml = format!("format = 1\n{toml}");
    let mut d = Described::new(Description::parse(&toml, "in.toml", Path::new("")).unwrap_or_else(|e| panic!("{e}\n{toml}")));
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut d), terminal: None };
    let result = run_in(&programs, world).map_err(|e| match e {
        Failure::Program { text, .. } | Failure::Input(text) => text,
        e => panic!("{e}"),
    });
    (String::from_utf8(out).unwrap(), result)
}

/// RAW sends the bytes as they are (G 4-6): those of a text of UTF-8 match the text of `with`; those of Japanese
/// characters of a source in Shift_JIS or EUC-JP, which are no text of UTF-8, are refused with their bytes, before
/// an answer is looked for.
#[test]
fn raw_bytes_which_are_no_text_are_refused_g_4_6() {
    let toml = "[[sql]]\nstatement = \"UPDATE T SET A = :VB\"\nwith = { VB = \"AB\" }\nsqlcode = 0\n";
    let procedure = "SQL{UPDATE T SET A = :VB}. DISPLAY SQLCODE.";
    let declarations = "01 VB PIC X(2) VALUE \"AB\". EXEC SQL VAR VB IS RAW(2) END-EXEC.";
    assert_eq!(run(toml, declarations, procedure, None), ("+0000000000\n".to_string(), Ok(0)));
    for (encoding, hex) in [("Shift_JIS", "93FA"), ("EUC-JP", "C6FC")] {
        let declarations = "01 VB PIC X(2) VALUE \"日\". EXEC SQL VAR VB IS RAW(2) END-EXEC.";
        let (_, result) = run(toml, declarations, procedure, Some(encoding));
        let error = result.unwrap_err();
        assert!(error.contains(&format!("not supported: VB of RAW has the bytes X'{hex}', which are no text of UTF-8")), "{encoding}: {error}");
    }
}

/// A ROWID holds the text of a ROWID, which a statement put into it (G 4-7; Table 4-7 on 4-14, note 6), in ASCII:
/// bytes which are not ASCII are refused, naming them.
#[test]
fn rowid_bytes_which_are_not_ascii_are_refused_g_4_7() {
    let toml = "[[sql]]\nstatement = \"DELETE FROM T WHERE ROWID = :RID\"\nwith = { RID = \"AAAR3sAAEAAAACXAAA\" }\nsqlcode = 0\n";
    let procedure = "SQL{DELETE FROM T WHERE ROWID = :RID}. DISPLAY SQLCODE.";
    let declarations = "01 RID PIC X(20) VALUE \"AAAR3sAAEAAAACXAAA\". EXEC SQL VAR RID IS ROWID END-EXEC.";
    assert_eq!(run(toml, declarations, procedure, None), ("+0000000000\n".to_string(), Ok(0)));
    for (encoding, hex) in [("Shift_JIS", "93FA"), ("EUC-JP", "C6FC")] {
        let declarations = "01 RID PIC X(20) VALUE \"日\". EXEC SQL VAR RID IS ROWID END-EXEC.";
        let (_, result) = run(toml, declarations, procedure, Some(encoding));
        let error = result.unwrap_err();
        assert!(error.contains(&format!("not supported: RID of ROWID has the bytes X'{hex}20")), "{encoding}: {error}");
    }
}
