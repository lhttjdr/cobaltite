//! Programs with `PREPROCESS(cobsql)` of Micro Focus (qfm1742952511753). The directive is read and its options
//! are checked (cobaltite-rules/tests/cobsql.rs), and it chooses Pro*COBOL before the source is parsed
//! (cobaltite-cli tests/input.rs, cobaltite-project), but such a program is refused until COMP items become COMP-5
//! as COBSQL makes them (fcx1742952535182) and the programs which COBSQL does not take are refused: see docs/todo.md.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options};

fn errors(source: &str, format: SourceFormat, pro_cobol: bool) -> Vec<String> {
    let parser = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { pro_cobol, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| Vec::new()).unwrap_or_else(|e| e.into_iter().map(|e| e.text).collect())
}

const PROGRAM: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'A'\n    STOP RUN.";

/// In fixed format (the `$SET` in column 7) and in free format, with and without ENDP and with options for
/// Pro*COBOL; also with Pro*COBOL chosen from outside, as `--sql oracle` does. Without the directive the same
/// program runs.
#[test]
fn cobsql_programs_are_refused_yet() {
    for set in ["P(cobsql) CSQLT=ORA MAKESYN END-C XREF=YES MODE=ANSI ENDP LIST()", "PREPROCESS(cobsql) END-C", "P\"cobsql\" ENDP"] {
        let fixed = format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let free = format!("$SET {set}\n{PROGRAM}\n");
        for (source, format) in [(fixed, SourceFormat::FIXED), (free, SourceFormat::FREE)] {
            for pro_cobol in [false, true] {
                let errors = errors(&source, format, pro_cobol);
                assert!(errors.iter().any(|e| e.contains("a program with PREPROCESS(cobsql)")), "{set} {pro_cobol}: {errors:?}");
            }
        }
    }
    let plain = PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
    assert_eq!(errors(&plain, SourceFormat::FIXED, false), [""; 0]);
}

/// `NAME=value` in a `$SET` is read, so that what is wrong in it is told and not left out: a COBSQLTYPE of another
/// precompiler (pbg1742952534367), and `NAME=value` where no PREPROCESS(cobsql) is, which is no directive of the
/// compiler.
#[test]
fn cobsql_options_with_values_are_read() {
    let fixed = |set: &str| format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let sybase = errors(&fixed("P(cobsql) CSQLT=SYBASE END-C ENDP"), SourceFormat::FIXED, true);
    assert!(sybase.iter().any(|e| e.contains("COBSQLTYPE=SYBASE")), "{sybase:?}");
    let alone = errors(&fixed("CSQLT=ORA"), SourceFormat::FIXED, false);
    assert!(alone.iter().any(|e| e.contains("not understood as options")), "{alone:?}");
}

/// Values and names of more than one token reach the directive and do not drop the line: COBSQLTYPE=ORACLE8 and
/// ORA8 (pbg1742952534367), Pro*COBOL options with `_` such as DECLARE_SECTION and HOLD_CURSOR between END-C and
/// ENDP (qfm1742952511753), and XAID=XAR1 (rsu1742952535713), which is refused.
#[test]
fn cobsql_values_of_more_tokens() {
    let fixed = |set: &str| format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
    for set in [
        "P(cobsql) CSQLT=ORACLE8 END-C ENDP",
        "P(cobsql) CSQLT=ORA8 END-C ENDP",
        "P(cobsql) END-C DECLARE_SECTION=YES HOLD_CURSOR=YES ENDP",
        "P(cobsql) XAID=XAR1 END-C ENDP",
        "P(cobsql) END-C MODE=ANSI END_OF_FETCH=100 ENDP NOSEG",
    ] {
        let found = errors(&fixed(set), SourceFormat::FIXED, true);
        assert!(found.iter().any(|e| e.contains("a program with PREPROCESS(cobsql)")), "{set}: {found:?}");
    }
    let xaid = errors(&fixed("P(cobsql) XAID=XAR1 END-C ENDP"), SourceFormat::FIXED, true);
    assert!(xaid.iter().any(|e| e.contains("XAID=XAR1") && e.contains("Enterprise Server")), "{xaid:?}");
}

/// A `$SET` which the grammar cannot read is refused, not left out: what is after `$SET` goes to the options of
/// Micro Focus as text, which refuse what they do not understand (HHBUCHCOMP08 of Visual COBOL 11.0 for `$SET`).
#[test]
fn unreadable_set_is_refused() {
    for set in ["NOSEG ) X", "NOSEG =", "= X"] {
        let source = format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let found = errors(&source, SourceFormat::FIXED, false);
        assert!(found.iter().any(|e| e.contains("not understood as options")), "{set}: {found:?}");
    }
}

/// GnuCOBOL: cobc 3.2 rejects `$SET X=1` and `$SET CSQLT=ORA NOSEG` with "syntax error, unexpected =", with
/// -std=default and -std=mf alike (measured 2026-12-22, docs/evidence.md), so such a program is refused.
#[test]
fn name_equals_value_in_set_of_gnucobol() {
    for set in ["X=1", "CSQLT=ORA NOSEG"] {
        let source = format!("      $SET {set}\n") + &PROGRAM.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
        let results = parser.parse_string(&source);
        assert!(results.valid, "{:?}", results.errors);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::GnuCobol));
        let found = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| Vec::new()).unwrap_or_else(|e| e.into_iter().map(|e| e.text).collect());
        assert!(found.iter().any(|e| e.contains("not understood as options")), "{set}: {found:?}");
    }
}
