//! Micro Focus: b"" literals which are numbers, by BINLIT"NUMERIC", its default (GUID-9B910ADC), and the special register CURRENT-DATE
//! (HRLHLHCLANU020) with the directive of that name (HRCDRHCDIR2C).

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

type Lowered = Result<Vec<cobaltite_ir::Program>, Vec<String>>;

fn lowered(syntax: &str, level: &str, set: &str, data: &str, procedure: &str) -> Lowered {
    let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
    let source = format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n");
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    rules.unspecified.take(level).unwrap();
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn shown(data: &str, procedure: &str) -> String {
    let mut out = Vec::new();
    match run(&lowered("MF", "UDI083=refuse", "", data, procedure).unwrap_or_else(|e| panic!("{procedure}: {e:?}")), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// Refused at every level, before anything is shown.
fn refused(syntax: &str, code: &str, set: &str, data: &str, procedure: &str) {
    for level in ["refuse", "measured", "unguaranteed"] {
        let errors = lowered(syntax, &format!("{code}={level}"), set, data, &format!("DISPLAY 'BEFORE'\n{procedure}")).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: ") && e.contains(&format!("({code} unspecified.directives."))), "{level} {procedure}: {errors:?}");
    }
}

/// Where a number is taken the literal is one (GUID-9B910ADC): the arithmetic statements, reference modification, SET, a condition-name, a
/// constant of level 78 and the argument of a function; and what it is moved to has a number.
#[test]
fn a_number_where_one_is_taken_guid_9b910adc() {
    let data = "78 K VALUE b\"110\".\n01 N PIC S9(4) VALUE 7.\n  88 FIVE VALUE b\"101\" FALSE b\"110\".\n01 E PIC ZZ9.\n  88 EDITED VALUE b\"101\" FALSE b\"11\".\n01 P PIC S9(5) COMP-3.\n01 X PIC X(3) VALUE 'abc'.\n01 T.\n  05 C PIC X OCCURS 3 INDEXED BY I.";
    for (procedure, wanted) in [
        ("SUBTRACT b\"10\" FROM N\nDISPLAY N", "0005+\n"),
        ("MULTIPLY b\"11\" BY N\nDISPLAY N", "0021+\n"),
        ("DIVIDE b\"10\" INTO N\nDISPLAY N", "0003+\n"),
        ("COMPUTE N = (b\"10\" + K) * 2\nDISPLAY N", "0016+\n"),
        ("MOVE b\"101\" TO N E P\nDISPLAY N E\nIF FIVE DISPLAY 'T' END-IF\nIF P = b\"101\" DISPLAY 'P' END-IF", "0005+  5\nT\nP\n"),
        ("IF N > b\"110\" AND < b\"1000\" DISPLAY 'T' END-IF", "T\n"),
        ("SET FIVE TO TRUE\nDISPLAY N", "0005+\n"),
        ("SET FIVE TO FALSE\nDISPLAY N", "0006+\n"),
        ("SET EDITED TO TRUE\nDISPLAY E\nIF EDITED DISPLAY 'T' END-IF\nSET EDITED TO FALSE\nDISPLAY E", "  5\nT\n  3\n"),
        ("EVALUATE K WHEN 6 DISPLAY 'S' WHEN OTHER DISPLAY 'O' END-EVALUATE", "S\n"),
        ("MOVE 6 TO N\nEVALUATE N WHEN K DISPLAY 'S' WHEN OTHER DISPLAY 'O' END-EVALUATE", "S\n"),
        ("INITIALIZE N E REPLACING NUMERIC DATA BY b\"101\" NUMERIC-EDITED DATA BY b\"11\"\nDISPLAY N E", "0005+  3\n"),
        ("DISPLAY X(b\"10\":b\"1\")", "b\n"),
        ("MOVE X TO T\nSET I TO b\"10\"\nDISPLAY C(I)", "b\n"),
        ("COMPUTE N = FUNCTION MAX(b\"11\" 2)\nDISPLAY N", "0003+\n"),
    ] {
        assert_eq!(shown(data, procedure), wanted, "{procedure}");
    }
    // Not yet as a subscript, which the grammar reads as a function without its keyword, and before TIMES, which it does not read.
    for (procedure, wanted) in [("DISPLAY C(b\"11\")", "not supported: C(b\"11\")"), ("PERFORM b\"11\" TIMES DISPLAY 'R' END-PERFORM", "not understood: b\"11\" TIMES")] {
        let errors = lowered("MF", "UDI083=refuse", "", data, &format!("DISPLAY 'BEFORE'\n{procedure}")).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == wanted), "{errors:?}");
    }
}

/// Where the size of the number counts, or it has more than 64 digits, the point UDI083 (GUID-9B910ADC is silent; HRLHLHCLANU014F002).
#[test]
fn a_number_whose_size_counts_guid_9b910adc() {
    let data = "01 N PIC 9(4).\n01 X PIC X(4).\n01 G.\n  05 Y PIC X(4).";
    let long = format!("MOVE b\"{}\" TO N", "0".repeat(65));
    for procedure in [
        "DISPLAY b\"101\"", "MOVE b\"101\" TO X", "MOVE b\"101\" TO G", "MOVE b\"101\" TO N X", "MOVE LENGTH OF b\"101\" TO N", "IF X = b\"101\" DISPLAY 'T' END-IF",
        "CALL 'SUB' USING BY CONTENT b\"101\"", "STRING b\"101\" DELIMITED BY SIZE INTO X",
        "INITIALIZE X REPLACING ALPHANUMERIC DATA BY b\"101\"", long.as_str(),
    ] {
        refused("MF", "UDI083", "BINLIT\"NUMERIC\"", data, procedure);
    }
    refused("MF", "UDI083", "", "01 X PIC X(4) VALUE b\"101\".", "CONTINUE");
    let errors = lowered("MF", "UDI083=refuse", "", data, "DISPLAY b\"101\"").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("as a number here, as its size counts, and no page tells how many digits the number has")), "{errors:?}");
    // Not a digit of base 2.
    let errors = lowered("MF", "UDI083=refuse", "", data, "MOVE b\"12\" TO N").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("is no binary literal, which has only the digits 0 and 1 (GUID-9B910ADC)")), "{errors:?}");
}

/// "valid only as the sending area of a MOVE statement" (HRLHLHCLANU020), so nothing runs where the register is elsewhere.
#[test]
fn current_date_elsewhere_hrlhlhclanu020() {
    let data = "01 X PIC X(8).\n01 Y PIC X(20).";
    for procedure in [
        "DISPLAY CURRENT-DATE", "IF CURRENT-DATE = X DISPLAY 'T' END-IF", "STRING CURRENT-DATE DELIMITED BY SIZE INTO Y", "CALL 'SUB' USING CURRENT-DATE",
        "MOVE X TO CURRENT-DATE", "MOVE CURRENT-DATE(1:2) TO X", "MOVE FUNCTION REVERSE(CURRENT-DATE) TO X",
    ] {
        let errors = lowered("MF", "UDI082=refuse", "", data, &format!("DISPLAY 'BEFORE'\n{procedure}")).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("valid only as the sending area of a MOVE statement") && e.contains("HRLHLHCLANU020")), "{procedure}: {errors:?}");
    }
}

/// Server Express 2.0 to 5.1 have CURRENT-DATE"MMDDYYYY" and "DDMMYYYY" (cyadir), and the register has 8 characters all the same: the
/// point UDI082, only where the register is moved. In 2.0 and 2.2 the former is the default, and "MMDDYY" and "DDMMYY" (HRCDRHCDIR2C) are
/// no values; from 4.0 on they are, and "MMDDYY" is the default, as DIALECT"MF" has it (rhcdirb7 of the online help).
#[test]
fn current_date_with_long_years_hrcdrhcdir2c() {
    let data = "01 X PIC X(8).";
    for syntax in ["MF:SX-2.0", "MF:SX-4.0-SP2", "MF:SX-5.0"] {
        for set in ["CURRENT-DATE\"MMDDYYYY\"", "CURRENT-DATE\"ddmmyyyy\""] {
            refused(syntax, "UDI082", set, data, "MOVE CURRENT-DATE TO X");
        }
        assert!(lowered(syntax, "UDI082=refuse", "CURRENT-DATE\"DDMMYYYY\"", data, "MOVE FUNCTION CURRENT-DATE TO X").is_ok(), "{syntax}");
    }
    for syntax in ["MF:SX-2.0", "MF:SX-2.2"] {
        refused(syntax, "UDI082", "", data, "MOVE CURRENT-DATE TO X");
        for set in ["CURRENT-DATE\"MMDDYY\"", "CURRENT-DATE\"DDMMYY\""] {
            let errors = lowered(syntax, "UDI082=refuse", set, data, "CONTINUE").map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("its value is DDMMYYYY or MMDDYYYY in Server Express 2.0 and 2.2")), "{syntax} {set}: {errors:?}");
        }
    }
    for syntax in ["MF", "MF:VC-2.1", "MF:OC-4.1", "MF:SX-4.0-SP2", "MF:SX-5.0"] {
        for set in ["", "CURRENT-DATE\"DDMMYY\""] {
            assert!(lowered(syntax, "UDI082=refuse", set, data, "MOVE CURRENT-DATE TO X").is_ok(), "{syntax} {set}");
        }
    }
}
