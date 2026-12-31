//! Programs with the communication module. No compiler which is available
//! executes it, so what is expected here is what the standard says, and what
//! docs/execution/communication.md tells of the rest.

use std::path::Path;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Failure, World};
use cobaltite_mcs::{Configuration, Control, From, Local, Names, Started};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::Dialect;

const MCS: &str = "format = 1
queues = [{ name = ['Q', 'A'], key = 'KEY' }, { name = ['Q', 'B'] }]
terminals = [{ name = 'T', key = 'KEY' }]
destinations = [
  { name = 'BACK', queue = ['Q', 'B'], source = 'T' },
  { name = 'OFF', key = 'KEY', enabled = false },
]
";

const IN: &str = "CD I FOR INPUT SYMBOLIC QUEUE IS IQ SYMBOLIC SUB-QUEUE-1 IS IQ1 SYMBOLIC SOURCE IS ISRC\n\
    MESSAGE DATE IS IDATE MESSAGE TIME IS ITIME TEXT LENGTH IS ILEN END KEY IS IEND STATUS KEY IS ISTAT MESSAGE COUNT IS ICNT.\n";
const OUT: &str = "CD O FOR OUTPUT DESTINATION COUNT IS OCNT TEXT LENGTH IS OLEN STATUS KEY IS OSTAT\n\
    DESTINATION TABLE OCCURS 2 TIMES INDEXED BY OI ERROR KEY IS OERR SYMBOLIC DESTINATION IS ODEST.\n";
const BOTH: &str = "CD B FOR I-O MESSAGE DATE IS BDATE MESSAGE TIME IS BTIME SYMBOLIC TERMINAL IS BTERM TEXT LENGTH IS BLEN\n\
    END KEY IS BEND STATUS KEY IS BSTAT.\n";

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, cobaltite_semantics::Options::of(dialect))
}

/// With the rules of Micro Focus of the level in `syntax`, `MF:LEVEL-12`.
fn micro_focus(syntax: &str, source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
    rules.syntax = Some(syntax.to_string());
    lowered_with(source, cobaltite_semantics::Options { rules: rules.into(), ..Default::default() })
}

fn lowered_with(source: &str, options: cobaltite_semantics::Options) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    let options = cobaltite_ir::Options { utf8: true, coverage: false };
    cobaltite_ir::lower(&model, options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn program(cds: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(8).\n01 D PIC 9.\n01 N PIC 9(5).\n\
         COMMUNICATION SECTION.\n{cds}PROCEDURE DIVISION.\n{procedure}\n"
    )
}

/// What it displays, and then why it ended early, if it did.
fn outcome(source: &str, mcs: Option<&mut Local>, described: Option<&mut Described>) -> String {
    let programs = lowered(source, Dialect::GnuCobol).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    outcome_of(&programs, mcs, described)
}

fn outcome_of(programs: &[cobaltite_ir::Program], mcs: Option<&mut Local>, described: Option<&mut Described>) -> String {
    let mut out = Vec::new();
    let now = || cobaltite_runtime::functions::Now { hour: 7, ..cobaltite_interp::now() };
    let mcs = mcs.map(|m| m as &mut dyn Control);
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: true, mcs, described, terminal: None };
    let result = run_in(programs, world);
    let mut text = String::from_utf8(out).unwrap();
    match result {
        Ok(_) => {}
        Err(Failure::Program { text: wrong, .. }) => text += &wrong,
        Err(other) => panic!("{other}"),
    }
    text
}

fn queue(sub: &str) -> From {
    From::Queue(Names::from(["Q", sub, "", ""].map(String::from)))
}

fn local(started: Option<Started>) -> Local {
    Local::new(&Configuration::parse(MCS, "mcs.toml", Path::new("")).unwrap(), Default::default(), started).unwrap()
}

#[track_caller]
fn check(cds: &str, messages: &[(&str, &[&str])], procedure: &str, expected: &str) {
    let mut mcs = local(None);
    for (sub, segments) in messages {
        mcs.put(queue(sub), "T", segments.iter().map(|s| s.as_bytes().to_vec()).collect(), false).unwrap();
    }
    assert_eq!(outcome(&program(cds, procedure), Some(&mut mcs), None), expected, "{procedure}");
}

#[track_caller]
fn refused(cds: &str, procedure: &str, expected: &str) {
    let errors = lowered(&program(cds, procedure), Dialect::GnuCobol).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e == expected), "{errors:?}");
}

#[test]
fn receive() {
    // The rest of the item keeps what is in it.
    check(IN, &[("B", &["abcdefgh", "ij"]), ("A", &["first"])],
        "MOVE ALL '.' TO X. MOVE 'Q' TO IQ. MOVE SPACES TO IQ1. ACCEPT I MESSAGE COUNT. DISPLAY ISTAT ICNT.\n\
         RECEIVE I MESSAGE INTO X. DISPLAY X IQ IQ1 ISRC ILEN IEND ISTAT.\n\
         MOVE ALL '.' TO X. MOVE SPACES TO IQ1. RECEIVE I SEGMENT INTO X(1:5) NO DATA DISPLAY 'NO' WITH DATA DISPLAY X IQ1 ILEN IEND END-RECEIVE.\n\
         RECEIVE I SEGMENT INTO X NO DATA DISPLAY 'NO'. DISPLAY X ILEN IEND.\n\
         RECEIVE I SEGMENT INTO X NO DATA DISPLAY 'NO'. DISPLAY X ILEN IEND.\n\
         MOVE '99' TO ISTAT. RECEIVE I SEGMENT INTO X NO DATA DISPLAY 'NO' ISTAT.",
        "00000002\nfirst...Q           A           T           0005200\nabcde...B           00050\nfghde...00031\nijhde...00022\nNO00\n");
}

#[test]
fn receive_without_a_message() {
    check(IN, &[], "MOVE 'Q' TO IQ. MOVE SPACES TO IQ1. RECEIVE I MESSAGE INTO X.",
        "the program waits for a message, but there is none, and in this process nobody else can send one");
    // A queue which is not known does not wait, and is not NO DATA.
    check(IN, &[], "MOVE 'Z' TO IQ. MOVE SPACES TO IQ1. RECEIVE I MESSAGE INTO X. DISPLAY ISTAT. RECEIVE I MESSAGE INTO X NO DATA DISPLAY 'NO' WITH DATA DISPLAY 'DATA'.",
        "20\nDATA\n");
}

/// A parameter with `rest = 'unknown'` in the description of the input is not known (docs/using/input/README.md, "Parameters"): SEND of
/// another item goes on ("The SEND statement" of the standard), and SEND of the parameter, or with it in the area of the CD, ends the
/// program before the message is sent.
#[test]
fn send_with_a_parameter_which_is_not_known() {
    let run = |procedure: &str| {
        let text = format!("MOVE 1 TO OCNT. MOVE 3 TO OLEN. MOVE 'BACK' TO ODEST(1). MOVE 'abcdefgh' TO X. {procedure}");
        let source = program(OUT, &text)
            .replacen("COMMUNICATION SECTION.", "LINKAGE SECTION.\n01 PRM PIC X(8).\nCOMMUNICATION SECTION.", 1)
            .replacen("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING PRM.", 1);
        let mut described = Described::new(Description::parse("format = 1\nnow = 2026-01-02T03:04:05+00:00\n[[parameters]]\nname = 'PRM'\nrest = 'unknown'", "in.toml", Path::new("")).unwrap());
        outcome(&source, Some(&mut local(None)), Some(&mut described))
    };
    let why = "is used, but what is in it is not known, as it comes from the parameter PRM, of which the description of the input does not tell all";
    assert_eq!(run("SEND O FROM X WITH EMI. DISPLAY OSTAT."), "00\n");
    assert_eq!(run("SEND O FROM PRM WITH EMI. DISPLAY OSTAT."), format!("PRM {why}"));
    let area = run("MOVE PRM TO ODEST(1). SEND O FROM X WITH EMI. DISPLAY OSTAT.");
    assert!(area.ends_with(why), "{area}");
}

#[test]
fn send() {
    let start = "MOVE 1 TO OCNT. MOVE 3 TO OLEN. MOVE 'BACK' TO ODEST(1). MOVE 'OFF' TO ODEST(2). MOVE 'abcdefgh' TO X. MOVE 'Q' TO IQ. MOVE SPACES TO IQ1.\n";
    let both = format!("{IN}{OUT}");
    let check = |procedure: &str, expected: &str| check(&both, &[], &format!("{start}{procedure}"), expected);
    let get = "RECEIVE I SEGMENT INTO X NO DATA DISPLAY 'NO' WITH DATA DISPLAY X(1:ILEN) '/' IEND ' ' ISRC IQ1 END-RECEIVE.\n";
    // Nobody gets it before it is complete.
    check(&format!("SEND O FROM X. {get} MOVE 2 TO OLEN. SEND O FROM X WITH ESI. {get} SEND O WITH EGI. {get}{get}"),
        "NO\nNO\nabcab/3 T           B           \nNO\n");
    check(&format!("MOVE 1 TO D. SEND O FROM X WITH D. MOVE 0 TO D. SEND O FROM X WITH D. MOVE 2 TO D. SEND O FROM X WITH D. {get}{get}"),
        "abc/1 T           B           \nabcabc/2 T           B           \n");
    check("MOVE 2 TO OCNT. SEND O FROM X WITH EMI. DISPLAY OSTAT OERR(1) OERR(2). MOVE 3 TO OCNT. SEND O FROM X WITH EMI. DISPLAY OSTAT.", "1002\n30\n");
    check("MOVE 9 TO OLEN. SEND O FROM X WITH EMI. DISPLAY OSTAT. MOVE 0 TO OLEN. SEND O FROM X. DISPLAY OSTAT.", "50\n60\n");
    check("SEND O FROM X WITH ESI. PURGE O. DISPLAY OSTAT OERR(1). PURGE O. DISPLAY OSTAT OERR(1).", "000\n704\n");
    check("SEND O FROM X WITH EMI AFTER ADVANCING PAGE. SEND O FROM X WITH EMI BEFORE 2 LINES REPLACING LINE. DISPLAY OSTAT.", "00\n");
    check("MOVE 10000 TO N. SEND O FROM X WITH EMI AFTER N LINES.", "SEND can advance by 0 to 9999 lines, and not by what it has here");
}

#[test]
fn enable_and_disable() {
    let start = "MOVE 'Q' TO IQ. MOVE 'A' TO IQ1. MOVE 'T' TO ISRC. MOVE 'KEY' TO X. MOVE 2 TO OCNT. MOVE 'OFF' TO ODEST(1). MOVE 'NONE' TO ODEST(2).\n";
    let both = format!("{IN}{OUT}");
    let check = |procedure: &str, expected: &str| check(&both, &[], &format!("{start}{procedure}"), expected);
    check("DISABLE INPUT I WITH KEY X. DISPLAY ISTAT. DISABLE INPUT I KEY 'OTHER'. DISPLAY ISTAT. DISABLE INPUT I KEY 'KEY'. DISPLAY ISTAT.", "00\n40\n15\n");
    check("DISABLE INPUT TERMINAL I KEY X. DISPLAY ISTAT. MOVE 'U' TO ISRC. DISABLE INPUT TERMINAL I KEY X. DISPLAY ISTAT.", "00\n21\n");
    check("ENABLE OUTPUT O KEY X. DISPLAY OSTAT OERR(1) OERR(2). MOVE 1 TO OCNT. ENABLE OUTPUT O KEY X. DISPLAY OSTAT OERR(1).", "2001\n155\n");
}

#[test]
fn input_and_output() {
    let mut mcs = local(Some(Started::Terminal("T".into())));
    mcs.put(From::Terminal("T".into()), "", vec![b"question".to_vec()], true).unwrap();
    let procedure = "DISPLAY BTERM. RECEIVE B MESSAGE INTO X. DISPLAY X BLEN BEND BSTAT BTERM. SEND B FROM X WITH EMI. DISPLAY BSTAT.\n\
                     DISABLE I-O TERMINAL B KEY 'KEY'. DISPLAY BSTAT. SEND B FROM X WITH EMI. DISPLAY BSTAT.\n\
                     MOVE 'U' TO BTERM. ENABLE I-O TERMINAL B KEY 'KEY'. DISPLAY BSTAT. PURGE B. DISPLAY BSTAT.";
    let text = program(&BOTH.replace("I-O", "INITIAL I-O"), procedure);
    assert_eq!(outcome(&text, Some(&mut mcs), None), "T           \nquestion0008300T           \n00\n00\n10\n21\n20\n");
    assert_eq!(mcs.left(), ["1 message sent to the terminal T, which nobody took"]);
}

#[test]
fn what_the_area_is() {
    // Records are for the same characters, and can have values.
    let cds = "CD I FOR INITIAL INPUT IQ IQ1 FILLER FILLER FILLER FILLER FILLER FILLER FILLER ISTAT ICNT.\n01 IR.\n 02 IR1 PIC X(12).\n 02 FILLER PIC X(75).\n\
               CD O FOR OUTPUT.\n01 OREC.\n 02 A PIC 9(4) VALUE 1.\n 02 B PIC 9(4) VALUE 3.\n 02 C PIC XX.\n 02 E PIC X.\n 02 F PIC X(12) VALUE 'BACK'.\n";
    let text = program(cds, "DISPLAY IQ IR1 IQ1. MOVE 'hello' TO X. SEND O FROM X WITH EMI. DISPLAY C E. MOVE 'B' TO IQ1. RECEIVE I MESSAGE INTO X. DISPLAY X ISTAT.");
    let mut started = local(Some(Started::Queue(Names::from(["Q", "A", "", ""].map(String::from)))));
    assert_eq!(outcome(&text, Some(&mut started), None), "Q           Q           A           \n000\nhello   00\n");
}

/// Micro Focus up to level 12 has the module, with what the standard tells (atcomm of Server Express
/// 4.0 SP2); later levels do not support it (COBCH1895).
#[test]
fn micro_focus_up_to_level_12() {
    let text = program(IN, "MOVE 'Q' TO IQ. MOVE SPACES TO IQ1. RECEIVE I MESSAGE INTO X. DISPLAY X ISTAT.");
    let mut mcs = local(None);
    mcs.put(queue("A"), "T", vec![b"first".to_vec()], false).unwrap();
    let programs = micro_focus("MF:LEVEL-12", &text).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(outcome_of(&programs, Some(&mut mcs), None), "first   00\n");
    let no = "this compiler does not have the communication module of COBOL 85, by the rule run.communication";
    for syntax in ["MF:LEVEL-13", "MF"] {
        let errors = micro_focus(syntax, &text).map(|_| ()).unwrap_err();
        assert!(!errors.is_empty() && errors.iter().all(|e| e == no), "{syntax}: {errors:?}");
    }
}

#[test]
fn what_is_refused() {
    let no = "this compiler does not have the communication module of COBOL 85, by the rule run.communication";
    let errors = lowered(&program(IN, "RECEIVE I MESSAGE INTO X."), Dialect::Ibm).map(|_| ()).unwrap_err();
    assert!(errors.iter().all(|e| e == no) && !errors.is_empty(), "{errors:?}");
    refused(OUT, "RECEIVE O MESSAGE INTO X.", "O is not a CD for INPUT or I-O");
    refused(IN, "SEND I FROM X WITH EMI.", "I is not a CD for OUTPUT or I-O");
    refused(IN, "ENABLE OUTPUT I KEY 'K'.", "I is not a CD for OUTPUT");
    refused(OUT, "SEND O FROM X WITH N.", "N must be an integer of one digit without a sign");
    refused("CD O FOR OUTPUT.\n01 R PIC X(22).\n", "PURGE O.", "the record for O has 22 characters, but must have 23");
    refused("CD O FOR OUTPUT.\n01 R.\n 02 A PIC X(23).\n01 S.\n 02 T PIC X(23) VALUE 'A'.\n", "PURGE O.", "only the first record for O can have a VALUE");
    refused("CD I FOR INPUT.\n", "ACCEPT I COUNT.", "I needs names for its fields, or a record after it");
    let twice = format!("{}{}", IN.replace("FOR", "FOR INITIAL"), BOTH.replace("I-O", "INITIAL I-O"));
    refused(&twice, "PURGE B.", "only one CD of a program can have INITIAL");
    let text = program(IN, "ACCEPT I COUNT.");
    assert_eq!(outcome(&text, None, None), "I needs a message control system: --mcs, or `communication` in the description of the input");
}

/// What cobc 3.2 does not do, though it accepts it.
#[test]
fn sections_for_debugging() {
    let source = |on: &str, data: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSOURCE-COMPUTER. X WITH DEBUGGING MODE.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(8).\n{data}COMMUNICATION SECTION.\n{IN}{OUT}PROCEDURE DIVISION.\nDECLARATIVES.\n\
             DS SECTION. USE FOR DEBUGGING ON {on}.\nDP. DISPLAY '<' DEBUG-NAME (1:1) DEBUG-CONTENTS (1:14) '>'.\nEND DECLARATIVES.\nM SECTION.\n{procedure}\n"
        )
    };
    let data = "01 XS PIC X.\n";
    let run = |on: &str, procedure: &str| {
        let mut mcs = local(None);
        mcs.put(queue("B"), "T", vec![b"ONE".to_vec()], false).unwrap();
        outcome(&source(on, data, procedure), Some(&mut mcs), None).replace('\n', "")
    };
    let receive = "RECEIVE I MESSAGE INTO X NO DATA DISPLAY 'NONE' WITH DATA DISPLAY 'DATA' END-RECEIVE.";
    // What RECEIVE puts there can be seen. With NO DATA there is nothing to tell.
    assert_eq!(run("I", &format!("MOVE 'Q' TO IQ. {receive} {receive}")), "<IQ           B >DATANONE");
    assert_eq!(run("I", "MOVE 'Q' TO IQ. ACCEPT I MESSAGE COUNT. DISABLE INPUT I WITH KEY 'KEY'."), "<IQ             ><IQ             >");
    let send = "MOVE 1 TO OCNT. MOVE 3 TO OLEN. MOVE 'BACK' TO ODEST (1). SEND O FROM X. PURGE O. SEND O FROM X WITH EMI.";
    assert_eq!(run("O", send), "<O00010003000BAC><O00010003000BAC><O00010003000BAC>");
    // Only those which are named.
    assert_eq!(run("I", send), "");
    assert_eq!(run("O I", "MOVE 'Q' TO IQ. ACCEPT I MESSAGE COUNT. MOVE 0 TO OCNT OLEN. PURGE O."), "<IQ             ><O0000000030    >");
    let errors = |on: &str, procedure: &str| lowered(&source(on, "", procedure), Dialect::GnuCobol).map(|_| ()).unwrap_err().join("\n");
    assert!(errors("X", receive).contains("not supported: X here, as there is USE FOR DEBUGGING for it"));
    assert!(errors("I I", receive).contains("there are several USE FOR DEBUGGING for I"));
}

#[test]
fn description_of_the_input() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("communication");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("mcs.toml"), MCS).unwrap();
    let description = |text: &str| Description::parse(&format!("format = 1\n{text}"), "in.toml", &folder);
    let start = "now = 2024-12-31T23:59:58Z\ntick = 1\n[communication]\nconfiguration = 'mcs.toml'\n";
    let d = description(&format!(
        "{start}started-by-queue = ['Q', 'B']\nmessages = [\n{{ queue = ['Q', 'B'], source = 'T', segments = ['a', 'b'], ends-group = true }},\n{{ queue = ['Q', 'B'], text = 'c', times = 2 }}]"
    ));
    let d = d.unwrap();
    let mut mcs = d.communication(&cobaltite_interp::now, None).unwrap();
    let text = program(&IN.replace("FOR", "FOR INITIAL"),
        "RECEIVE I MESSAGE INTO X. DISPLAY X(1:ILEN) IQ1 IEND IDATE ITIME. ACCEPT N FROM TIME. ACCEPT N FROM TIME. ACCEPT X FROM TIME. DISPLAY X. ACCEPT X FROM DATE. DISPLAY X.\n\
         ACCEPT I COUNT. DISPLAY ICNT.");
    assert_eq!(outcome(&text, mcs.as_mut(), Some(&mut Described::new(d))), "abB           324123123595800\n00000000\n250101  \n000002\n");

    let wrong = |text: &str, expected: &str| assert_eq!(description(text).unwrap_err().to_string(), format!("in.toml, {expected}"));
    wrong("now = 'computer'\ntick = 1", "line 3: tick is only possible with a date and time as `now`");
    wrong("tick = 0", "line 2: tick must be a number of seconds from 1 to 86400");
    wrong("communication = { messages = [] }", "line 2: communication needs a configuration");
    let message = |m: &str| format!("{start}messages = [{m}]");
    wrong(&message("{ text = 'a' }"), "line 6: a message must have either a queue or a terminal");
    wrong(&message("{ queue = 'Q' }"), "line 6: a message must have a text or segments");
    wrong(&message("{ queue = 'Q', text = 'a', segments = ['b'] }"), "line 6: a message cannot have both text and segments");
    let failed = |text: &str, expected: &str| {
        let error = description(text).unwrap().communication(&cobaltite_interp::now, None).map(|_| ()).unwrap_err();
        assert_eq!(error, expected);
    };
    failed("communication = { configuration = 'mcs.toml' }", "in.toml: communication needs `now`, as messages have the time when they arrived");
    failed(&message("{ queue = 'R', text = 'a' }"), "in.toml: the message \"a\" cannot be put in: there is no queue R");
}

/// Hitachi's CD, SEND and RECEIVE are the data communication function whose meaning OpenTP1
/// defines, not the communication module of the standard (COBOL2002 言語 拡張仕様編 3021-3-605-60,
/// chapter 8; OpenTP1 V7 プログラム作成リファレンス COBOL 言語編 3000-3-D55-A0, chapter 3, p. 419),
/// and NetCOBOL has no communication module (NetCOBOL V11.1 Language Reference B1WD-3304-05ENZ0,
/// chapter 2): with `run.communication = "none"` a CD never goes to the message control system.
/// Fujitsu's other rules for executing programs are not known, so the whole run is refused first;
/// with those of GnuCOBOL filled in, the CD itself is refused. Hitachi's rules give the communication
/// module itself, so the CD is refused at once.
#[test]
fn hitachi_and_fujitsu_refuse_the_communication_module() {
    let no = "this compiler does not have the communication module of COBOL 85, by the rule run.communication";
    let text = program(IN, "RECEIVE I MESSAGE INTO X. ACCEPT I MESSAGE COUNT.");
    for d in [Dialect::Hitachi, Dialect::Hitachi64] {
        let errors = lowered(&text, d).map(|_| ()).unwrap_err();
        assert!(!errors.is_empty() && errors.iter().all(|e| e == no), "{}: {errors:?}", d.name());
    }
    for d in [Dialect::Fujitsu, Dialect::Fujitsu64] {
        let errors = lowered(&text, d).map(|_| ()).unwrap_err();
        assert!(errors.len() == 1 && errors[0].starts_with(&format!("it is not known how {} executes programs", d.name())), "{errors:?}");
        let mut rules = (*cobaltite_semantics::Rules::of(d)).clone();
        rules.run = rules.run.or(&cobaltite_semantics::Rules::of(Dialect::GnuCobol).run);
        let errors = lowered_with(&text, cobaltite_semantics::Options { rules: rules.into(), ..cobaltite_semantics::Options::of(d) }).map(|_| ()).unwrap_err();
        assert!(!errors.is_empty() && errors.iter().all(|e| e == no), "{}: {errors:?}", d.name());
    }
}

/// [MF] Up to level 12 SEND reaches its ADVANCING, where a COMP-1 item "cannot be used where integer data items are
/// required" (HRLHLHCLANU941): refused at every level of UAR001 (docs/unspecified-behaviour.md), before anything runs.
#[test]
fn micro_focus_advancing_by_floating_item_uar001_hrlhlhclanu941() {
    let text = program(OUT, "DISPLAY 'NOT HERE'. SEND O FROM X WITH EMI AFTER ADVANCING G LINES.").replace("01 N PIC 9(5).\n", "01 N PIC 9(5).\n01 G COMP-1.\n");
    let integer = "not supported: G here, as a COMP-1 or COMP-2 item cannot be used where an integer is required (HRLHLHCLANU941)";
    for level in [None, Some("UAR001=unguaranteed")] {
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.syntax = Some("MF:LEVEL-12".to_string());
        if let Some(level) = level {
            rules.unspecified.take(level).unwrap();
        }
        let errors = lowered_with(&text, cobaltite_semantics::Options { rules: rules.into(), ..Default::default() }).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(integer)), "{level:?}: {errors:?}");
    }
}

/// [MF] RECEIVE sets the greatest length of a group with the number of its occurrences in it, and SEND has the bytes by the number: a
/// text of more bytes than that is the status 50 (HRLHLHPDF40F).
#[test]
fn groups_with_occurs_depending_on_hrlhlhpdf40f() {
    let group = "01 GR.\n 03 G.\n  05 GN PIC 9.\n  05 GE PIC X OCCURS 1 TO 5 DEPENDING ON GN.\n";
    let run = |procedure: &str| {
        let text = format!("MOVE '5zzzzz' TO G. MOVE 2 TO GN. MOVE 1 TO OCNT. MOVE 'BACK' TO ODEST(1). MOVE 'Q' TO IQ.\n{procedure}");
        let source = program(&format!("{IN}{OUT}"), &text).replacen("COMMUNICATION SECTION.", &format!("{group}COMMUNICATION SECTION."), 1);
        let programs = micro_focus("MF:LEVEL-12", &source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
        let mut mcs = local(None);
        mcs.put(queue("B"), "T", vec![b"4ABCDE".to_vec()], false).unwrap();
        outcome_of(&programs, Some(&mut mcs), None)
    };
    assert_eq!(run("MOVE 'B' TO IQ1. RECEIVE I MESSAGE INTO G. MOVE 5 TO GN. DISPLAY G."), "5ABCDE\n");
    assert_eq!(run("MOVE 4 TO OLEN. SEND O FROM G WITH EMI. DISPLAY OSTAT."), "50\n");
    let sent = "MOVE 3 TO OLEN. SEND O FROM G WITH EMI. DISPLAY OSTAT. MOVE 'B' TO IQ1. RECEIVE I MESSAGE INTO X. MOVE SPACES TO X. RECEIVE I MESSAGE INTO X. DISPLAY X(1:3).";
    assert_eq!(run(sent), "00\n2zz\n");
}
