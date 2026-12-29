//! What the recorder of a run tells (design/flow-trace.md): which statement read and wrote which bytes of which item,
//! and which statement was the last to write what another one read.

use cobaltite_interp::{run_in, run_recording, Flow, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn world(out: &mut Vec<u8>) -> World<'_> {
    World { input: Box::leak(Box::new(std::io::empty())), out, errors: Box::leak(Box::new(Vec::new())), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None }
}

/// The flows as `writer>reader NAME from..to` by lines, with `later` for what one call left for the next, and the
/// accesses as `line r NAME`, with `count` for what is read only for the length of a table and `below` for those of a
/// called program. Both sorted.
fn recorded(source: &str) -> (Vec<String>, Vec<String>) {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}", results.errors);
    let dialect = Dialect::MicroFocus;
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Rules::of(dialect), ..Options::of(dialect) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap();
    let (mut plain, mut out, mut flow) = (Vec::new(), Vec::new(), Flow::default());
    run_in(&programs, world(&mut plain)).unwrap();
    run_recording(&programs, world(&mut out), Vec::new(), &mut flow).unwrap();
    assert_eq!(plain, out, "the recorder changes nothing");
    assert!(!flow.is_cut);
    let line = |site: usize| flow.sites[site].1.line;
    let mut reaches: Vec<String> = flow
        .reaches
        .iter()
        .map(|r| format!("{}>{} {} {}..{}{}", line(r.writer), line(r.reader), r.named.name, r.named.at.start, r.named.at.end, if r.is_later_call { " later" } else { "" }))
        .collect();
    let mut uses: Vec<String> = flow
        .uses
        .iter()
        .map(|u| format!("{} {} {}{}{}", line(u.site), if u.writes { "w" } else { "r" }, u.named.name, if u.is_count { " count" } else { "" }, if u.is_below { " below" } else { "" }))
        .collect();
    reaches.sort();
    uses.sort();
    (reaches, uses)
}

/// The names only: where an item is in the storage depends on the registers before it.
fn without_bytes(all: &[String]) -> Vec<String> {
    all.iter().map(|r| r.split(' ').enumerate().filter(|(i, _)| *i != 2).map(|(_, w)| w).collect::<Vec<_>>().join(" ")).collect()
}

#[test]
fn a_statement_reads_what_the_last_one_wrote() {
    let (reaches, uses) = recorded(
        "PROGRAM-ID. A.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9 VALUE 1.
01 Y PIC 9.
PROCEDURE DIVISION.
    MOVE 5 TO X
    MOVE 6 TO X
    MOVE X TO Y
    ADD 1 TO Y
    DISPLAY Y
    STOP RUN.
",
    );
    assert_eq!(without_bytes(&reaches), ["10>11 Y", "8>9 X", "9>10 Y"]);
    for expected in ["7 w X", "8 w X", "9 r X", "9 w Y", "10 r Y", "10 w Y", "11 r Y"] {
        assert!(uses.iter().any(|u| u == expected), "{expected}: {uses:?}");
    }
    assert!(!uses.iter().any(|u| u == "7 r X"), "{uses:?}");
}

/// STRING leaves what is after the text (HRLHLHPDFC07).
#[test]
fn a_string_writes_only_what_it_fills() {
    let (reaches, _) = recorded(
        "PROGRAM-ID. A.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(4).
PROCEDURE DIVISION.
    MOVE \"ABCD\" TO X
    STRING \"Z\" DELIMITED BY SIZE INTO X
    DISPLAY X
    STOP RUN.
",
    );
    assert_eq!(without_bytes(&reaches), ["6>8 X", "7>8 X"]);
}

/// In the caller the CALL is the one which reads and writes; in the called program its own statements are. What one
/// call leaves is read by the next, and CANCEL ends it.
#[test]
fn a_call_uses_what_the_called_program_does() {
    let source = |between: &str| {
        format!(
            "PROGRAM-ID. A.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC 9.
PROCEDURE DIVISION.
    MOVE 1 TO X
    CALL \"B\" USING X
    {between}
    CALL \"B\" USING X
    DISPLAY X
    STOP RUN.
END PROGRAM A.
PROGRAM-ID. B.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9 VALUE 0.
LINKAGE SECTION.
01 P PIC 9.
PROCEDURE DIVISION USING P.
    ADD 1 TO N
    ADD N TO P
    GOBACK.
END PROGRAM B.
"
        )
    };
    let (reaches, uses) = recorded(&source("CONTINUE"));
    let reaches = without_bytes(&reaches);
    for expected in ["6>7 X", "7>9 X", "9>10 X", "20>21 N", "20>20 N later"] {
        assert!(reaches.iter().any(|r| r == expected), "{expected}: {reaches:?}");
    }
    for expected in ["7 r X below", "7 w X below", "21 r P", "21 w P"] {
        assert!(uses.iter().any(|u| u == expected), "{expected}: {uses:?}");
    }
    let (reaches, _) = recorded(&source("CANCEL \"B\""));
    assert!(!without_bytes(&reaches).iter().any(|r| r == "20>20 N later"), "{reaches:?}");
}

/// What a table depends on is read for its length by a statement which does not name it.
#[test]
fn the_count_of_a_table_is_read_for_its_length() {
    let (_, uses) = recorded(
        "PROGRAM-ID. A.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9 VALUE 2.
01 T.
   05 E PIC X OCCURS 0 TO 3 DEPENDING ON N.
PROCEDURE DIVISION.
    MOVE \"AB\" TO T
    DISPLAY N
    STOP RUN.
",
    );
    let of_n: Vec<&String> = uses.iter().filter(|u| u.contains(" N")).collect();
    assert_eq!(of_n, ["8 r N count", "9 r N"]);
}

/// A section which performs itself has its locals back as they were, written by the statement which wrote them
/// (Visual COBOL 9.0, GUID-5F718DAC).
#[test]
fn what_a_section_gets_back_has_its_writer() {
    let (reaches, _) = recorded(
        "PROGRAM-ID. A.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 R PIC 9.
PROCEDURE DIVISION.
MAIN SECTION.
    PERFORM DOWN(2)
    GOBACK.
DOWN SECTION (N AS BINARY-LONG).
    DECLARE K AS BINARY-LONG = N
    IF N < 2
        EXIT SECTION
    END-IF
    PERFORM DOWN(1)
    MOVE K TO R
    DISPLAY R.
",
    );
    let reaches = without_bytes(&reaches);
    assert!(reaches.iter().any(|r| r == "10>15 K"), "{reaches:?}");
}
