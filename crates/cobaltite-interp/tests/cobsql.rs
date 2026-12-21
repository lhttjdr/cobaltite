//! Programs with `PREPROCESS(cobsql)` of Micro Focus (qfm1742952511753). The directive is read and its options
//! are checked (cobaltite-rules/tests/cobsql.rs), but such a program is refused until the precompiler of Oracle is
//! chosen by it before the source is parsed, its options reach Pro*COBOL, and COMP items become COMP-5 as COBSQL
//! makes them (fcx1742952535182): see docs/todo.md.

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
