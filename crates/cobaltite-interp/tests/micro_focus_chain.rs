//! [MF] CHAIN and the CHAINING header (HRLHLHPDF806, HRLHLHPDF805, HRLHLHDPF602): the D1 move into the new run unit,
//! the sizes of the target parameters, cancel-all, EXIT PROGRAM in the new main program, and CHAINING only for Micro Focus.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered_in(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Rules::of(dialect), ..Options::of(dialect) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn run_of(source: &str) -> Result<String, String> {
    let programs = lowered_in(source, Dialect::MicroFocus).unwrap();
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Ok(_) => Ok(String::from_utf8(out).unwrap()),
        Err(Failure::Program { text, .. }) => Err(format!("{}{text}", String::from_utf8(out).unwrap())),
        Err(Failure::Input(text)) => Err(text),
        Err(Failure::Output(e)) => Err(e.to_string()),
    }
}

const MOVE_RULES: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(5) VALUE \"abcde\".\n01 Y PIC 9(3)V99 VALUE 12.34.\nPROCEDURE DIVISION.\n\
    CHAIN \"S\" USING X Y.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(3).\n01 B PIC 9(3).\n\
    PROCEDURE DIVISION USING A B.\n    DISPLAY \"[\" A \"][\" B \"]\".\n    EXIT PROGRAM.\n    DISPLAY \"after\".\n    GOBACK.\nEND PROGRAM S.\n";

/// D1: USING moves with the rules of a COBOL MOVE (X(5) into X(3) is cut, 12.34 into 9(3) is 012), and EXIT PROGRAM has no
/// effect in the new main program.
#[test]
fn d1_moves_by_move_rules_and_exit_program_has_no_effect() {
    assert_eq!(run_of(MOVE_RULES).unwrap(), "[abc][012]\nafter\n");
}

/// D1: the size of a parameter which is copied into WORKING-STORAGE is the size of its place; a parameter with OCCURS
/// UNBOUNDED has no fixed size, and CHAIN refuses a value for it.
#[test]
fn sizes_of_working_storage_and_unbounded_parameters() {
    let ws = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3) VALUE \"abc\".\nPROCEDURE DIVISION.\n    CHAIN \"S\" USING X.\nEND PROGRAM M.\n\
              IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(3).\nPROCEDURE DIVISION CHAINING A.\n    DISPLAY A.\n    GOBACK.\nEND PROGRAM S.\n";
    let programs = lowered_in(ws, Dialect::MicroFocus).unwrap();
    let s = &programs[1];
    assert_eq!(s.chain_parameter_size(0), Some(3));
    assert_eq!(s.parameter_places[0].as_ref().map(|p| p.place.size), Some(3));
    assert_eq!(run_of(ws).unwrap(), "abc\n");
    let unbounded = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X VALUE \"x\".\nPROCEDURE DIVISION.\n    CHAIN \"S\" USING X.\nEND PROGRAM M.\n\
                     IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 I PIC 9 VALUE 1.\nLINKAGE SECTION.\n01 A.\n 05 T PIC X OCCURS 1 TO UNBOUNDED DEPENDING ON I.\n\
                     PROCEDURE DIVISION USING A.\n    GOBACK.\nEND PROGRAM S.\n";
    let programs = lowered_in(unbounded, Dialect::MicroFocus).unwrap();
    assert_eq!(programs[1].chain_parameter_size(0), None);
    let error = run_of(unbounded).unwrap_err();
    assert!(error.contains("CHAIN cannot give a value to parameter A of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F)"), "{error}");
}

/// HRLHLHPDF805: CHAIN cancels every program, including the one which it called and the programs inside it: their data is
/// at its first values when they run again. CHAINING is accepted only for Micro Focus.
#[test]
fn cancel_all_resets_called_programs_and_chaining_is_micro_focus_only() {
    let cancelled = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nPROCEDURE DIVISION.\n    CALL \"S\".\n    DISPLAY \" \" NO ADVANCING.\n    CHAIN \"S\".\nEND PROGRAM M.\n\
                     IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n    ADD 1 TO N.\n    DISPLAY N NO ADVANCING.\n    GOBACK.\nEND PROGRAM S.\n";
    assert_eq!(run_of(cancelled).unwrap(), "1 1");
    let error = lowered_in("identification division.\nprogram-id. S.\ndata division.\nworking-storage section.\n01 A PIC X.\nprocedure division chaining A.\n    DISPLAY A.\n    GOBACK.\nend program S.\n", Dialect::GnuCobol).unwrap_err();
    assert!(error.iter().any(|e| e.contains("not supported: procedure division chaining")), "{error:?}");
}
