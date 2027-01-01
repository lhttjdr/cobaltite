//! What programs do by the rules of Micro Focus. All of it is from the manual of
//! Visual COBOL, and not compared with its compiler.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_source(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    ))
}

fn lowered_source(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_as(source, SourceFormat::FREE, None)
}

/// With `address`, addresses have so many bytes.
fn lowered_as(source: &str, format: SourceFormat, address: Option<u64>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, ParserConfig { format, ..Default::default() }, address)
}

/// Addresses of 4 bytes, as a rule file tells them: without that and without a platform, what depends on their size is refused, which
/// micro_focus_p64.rs tests.
fn tell_four_bytes(rules: &mut Rules) {
    rules.known.get_mut("storage.address").unwrap().file = "four-bytes.toml".into();
}

/// Parsed with `config`, as with `--dialect MF` when it has the dialect.
fn lowered_with(source: &str, config: ParserConfig, address: Option<u64>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(config).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    tell_four_bytes(&mut rules);
    if address.is_some() {
        rules.storage.address = address;
    }
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// As [`lowered_as`], on UNIX (`platform = "unix"` of the rules), for programs with line sequential files: their
/// lines end by the platform, and are not read or written without it (BKFHFHORGSS005).
fn lowered_unix(source: &str, format: SourceFormat) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_rules::Platform::Unix);
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// In fixed format, with the syntax of a level of Micro Focus, as `--dialect MF:LEVEL-16`.
fn lowered_at(source: &str, syntax: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    tell_four_bytes(&mut rules);
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// In fixed format, with these levels of the policy for behaviour no manual settles (`--unspecified`).
fn lowered_policy(source: &str, levels: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    tell_four_bytes(&mut rules);
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// The codes of the points of the area data (UDT) which the policy accepted in the programs, with a warning each; with
/// `unguaranteed` for all points the run-time rule which MF-run.toml leaves open (URR020) is accepted too.
fn noticed(programs: &[cobaltite_ir::Program]) -> Vec<&str> {
    programs.iter().flat_map(|p| &p.unspecified_notices).map(|n| n.code.as_str()).filter(|c| c.starts_with("UDT")).collect()
}

/// What the programs show, or how they fail.
fn shown(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>) -> String {
    let mut out = Vec::new();
    match run(&programs.unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// A program in fixed format, after a line with `$SET` if there are `options`.
fn fixed(options: &str, data: &str, procedure: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    set + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."))
}

#[track_caller]
fn check(data: &str, procedure: &str, expected: &str) {
    let mut out = Vec::new();
    match run(&lowered(data, procedure).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    assert_eq!(String::from_utf8(out).unwrap(), expected, "{procedure}");
}

#[track_caller]
fn refused(data: &str, procedure: &str, expected: &str) {
    let errors = lowered(data, procedure).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

/// The manual: intermediate results have 40 digits, and what is more is cut off.
#[test]
fn intermediate_results() {
    let data = "01 N PIC 9(3) VALUE 0.\n01 M PIC S9(3)V99 VALUE 0.\n01 X PIC -9(3).99.\n01 L PIC 9V9(37) VALUE 0.\n01 H PIC 9(38) VALUE 0.";
    // The quotient is not cut off after the decimals of N, as for IBM.
    check(data, "COMPUTE N = 10 / 4 * 4 DISPLAY N.", "010\n");
    // But it does not become 1 again either.
    check(data, "COMPUTE N = 1 / 3 * 3 DISPLAY N.", "000\n");
    check(data, "COMPUTE N ROUNDED = 1 / 3 * 3 DISPLAY N.", "001\n");
    check(data, "COMPUTE L = 2 / 3 DISPLAY L.", &format!("0{}\n", "6".repeat(37)));
    // 10 ** 41 + 1 has more than 40 digits.
    check(data, "COMPUTE N = 10 ** 39 + 1 - 10 ** 39 DISPLAY N.", "001\n");
    check(data, "COMPUTE N = 10 ** 41 + 1 - 10 ** 41 DISPLAY N.", "000\n");
    // From left to right.
    check(data, "COMPUTE N = 2 ** 3 ** 2 DISPLAY N.", "064\n");
    check(data, "COMPUTE M = 2 ** -2 MOVE M TO X DISPLAY X.", " 000.25\n");
    check(data, "IF 10 / 3 * 3 < 10 DISPLAY 'LESS' END-IF.", "LESS\n");
    check(data, "DIVIDE 7 BY 2 GIVING N ROUNDED REMAINDER M MOVE M TO X DISPLAY N X.", "004 001.00\n");
    check(data, "COMPUTE N = FUNCTION MOD(17 5) + FUNCTION MAX(1 4 2) DISPLAY N.", "006\n");
    // The product has 76 digits, and the last of them are lost.
    check(data, "COMPUTE H = (10 ** 38 - 1) * (10 ** 38 - 1) / (10 ** 38 - 1) DISPLAY H.", &format!("{}8\n", "9".repeat(37)));
}

#[test]
fn size_errors() {
    let data = "01 N PIC 9(3) VALUE 5.\n01 M PIC 9(3) VALUE 6.\n01 Z PIC 9 VALUE 0.";
    for wrong in ["1 / Z", "Z ** Z", "Z ** -1", "999 + 1"] {
        check(data, &format!("COMPUTE N = {wrong} ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY N."), "SE\n005\n");
    }
    check(data, "DIVIDE 2000 BY 1 GIVING N REMAINDER M ON SIZE ERROR DISPLAY 'SE' END-DIVIDE DISPLAY N M.", "SE\n005006\n");
    // CHECKDIV"ANSI": division by zero without ON SIZE ERROR, whose result is undefined, is refused: see
    // division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a.
}

/// CHECKDIV, CHECKDIV"ANSI", "ISO2002" (the default) and NOCHECKDIV: "the program continues with an undefined result
/// if it tries to divide by zero", and with NOCHECKDIV "the behavior is undefined" (Z6vC1BSsRIsd7rmAXRBZ4A of Visual
/// COBOL 12.0, HRCDRHCDIR1U of 11.0). So a division by zero without ON SIZE ERROR is refused when it happens, after
/// what came before; the directive "has no effect" on statements with ON SIZE ERROR, and a division by a divisor which
/// is not zero is done.
#[test]
fn division_by_zero_is_undefined_z6vc1bssrisd7rmaxrbz4a() {
    let data = "01 N PIC 9(3) VALUE 5.\n01 M PIC 9(3) VALUE 6.\n01 Z PIC 9 VALUE 0.\n01 T PIC 9 VALUE 2.";
    let refusal = "not supported: division by zero without ON SIZE ERROR, whose result is undefined with this CHECKDIV or NOCHECKDIV of Micro Focus (Z6vC1BSsRIsd7rmAXRBZ4A, HRCDRHCDIR1U)";
    for set in ["", "CHECKDIV", "CHECKDIV\"ANSI\"", "CHECKDIV\"ISO2002\"", "NOCHECKDIV"] {
        for statement in ["DIVIDE 1 BY Z GIVING N", "COMPUTE N = 1 / Z", "DIVIDE Z INTO N", "DIVIDE 7 BY Z GIVING N REMAINDER M"] {
            let procedure = format!("    DISPLAY \"BEFORE\"\n    {statement}\n    DISPLAY \"AFTER\".");
            let out = shown(lowered_as(&fixed(set, data, &procedure), SourceFormat::FIXED, None));
            assert!(out.starts_with("BEFORE\n") && !out.contains("AFTER") && out.contains(refusal), "{set} {statement}: {out}");
        }
        let fine = "    DIVIDE 1 BY Z GIVING N ON SIZE ERROR DISPLAY \"SE\" END-DIVIDE\n    DIVIDE 4 BY T GIVING N\n    DISPLAY N.";
        assert_eq!(shown(lowered_as(&fixed(set, data, fine), SourceFormat::FIXED, None)), "SE\n002\n", "{set}");
    }
}

/// The beginning of the message for a size error without ON SIZE ERROR after which the value is undefined.
const UNDEFINED: &str = "not supported: a size error without ON SIZE ERROR, ";

/// HOSTARITHMETIC (HRCDRHCDIR8C of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2): without ON SIZE ERROR
/// ADD, SUBTRACT, MULTIPLY, DIVIDE and COMPUTE cut the high-order decimal digits of a result too large for a DISPLAY or
/// COMP-3 target; with ON SIZE ERROR it is executed and the target is unchanged. Without the directive, and with
/// NOHOSTARITHMETIC, its default, "the value of those resultant-identifier(s) affected is undefined"
/// (yaGIFm~isanvDJYFRzN45g of Visual COBOL 11.0, HRLHLHPDF60TU902), so the program ends at the first size error, before
/// it shows anything. A $SET anywhere counts for the whole program, here for the whole source, the last one counting.
/// COMP-6 items, with ADDRSV"COMP-6", are the third kind of target of the page.
#[test]
fn host_arithmetic_hrcdrhcdir8c() {
    let data = "01 D PIC 9(3) VALUE 999.\n01 S PIC S9(3) VALUE -999.\n01 P PIC 9(3) COMP-3 VALUE 999.\n\
                01 Q PIC S9(3)V9 COMP-3 VALUE 0.\n01 E PIC -9(3).9.";
    let procedure = [
        // 1001, -1001, 998001, 12345.6 and 123457 lose their high-order digits.
        "    ADD 2 TO D DISPLAY D",
        "    SUBTRACT 2 FROM S DISPLAY S",
        "    MULTIPLY 999 BY P DISPLAY P",
        "    DIVIDE 0.001 INTO 12.3456 GIVING Q MOVE Q TO E DISPLAY E",
        "    COMPUTE D = 123456 + 1 DISPLAY D",
        // With ON SIZE ERROR the targets keep 5 and 1. Fixed format: each line ends at column 72.
        "    MOVE 5 TO D ADD 999 TO D ON SIZE ERROR DISPLAY 'SE'",
        "    END-ADD DISPLAY D",
        "    COMPUTE P = 1000 * 3 ON SIZE ERROR DISPLAY 'SE'",
        "    END-COMPUTE DISPLAY P",
    ]
    .join("\n");
    let expected = "001\n001-\n001\n 345.6\n457\nSE\n005\nSE\n001\n";
    let execute = |source: &str| shown(lowered_as(source, SourceFormat::FIXED, None));
    assert_eq!(execute(&fixed("HOSTARITHMETIC", data, &procedure)), expected);
    let undefined = format!("{UNDEFINED}after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined (Micro Focus without \
                             HOSTARITHMETIC: yaGIFm~isanvDJYFRzN45g, HRCDRHCDIR8C; RM/COBOL: LRM p. 202; COBOL 85: VI-68)");
    assert_eq!(execute(&fixed("", data, &procedure)), undefined);
    assert_eq!(execute(&fixed("NOHOSTARITHMETIC", data, &procedure)), undefined);
    assert_eq!(execute(&fixed("HOSTARITHMETIC NOHOSTARITHMETIC", data, &procedure)), undefined);
    // "$SET: 可能": also after the start of the program, for all of it.
    let late = fixed("", data, &procedure).replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\n      $SET HOSTARITHMETIC\n");
    assert!(late.contains("$SET HOSTARITHMETIC"), "{late}");
    assert_eq!(execute(&late), expected);
    let late = fixed("HOSTARITHMETIC", data, &procedure).replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\n      $SET NOHOSTARITHMETIC\n");
    assert_eq!(execute(&late), undefined);
    // NOT ON SIZE ERROR alone: as without a phrase, which a size error skips (yaGIFm~isanvDJYFRzN45g).
    let alone = "    ADD 2 TO D NOT ON SIZE ERROR DISPLAY 'NOT'\n    END-ADD DISPLAY D";
    assert_eq!(execute(&fixed("HOSTARITHMETIC", data, alone)), "001\n");
    let comp_6 = |set: &str| execute(&fixed(&format!("ADDRSV\"COMP-6\" {set}"), "01 C PIC 9(3) COMP-6 VALUE 999.", "    ADD 2 TO C DISPLAY C"));
    assert_eq!(comp_6("HOSTARITHMETIC"), "001\n");
    assert_eq!(comp_6(""), undefined);
}

/// HOSTARITHMETIC cuts only "when no source item is in floating point, no exponentiation or intrinsic function is
/// used, and neither composite nor intermediate results have more than 31 decimal digits" (HRCDRHCDIR8C); otherwise the
/// value is undefined as without it (yaGIFm~isanvDJYFRzN45g), and the program ends at the size error. Where there is
/// no size error the statement is executed.
#[test]
fn host_arithmetic_uncovered_hrcdrhcdir8c() {
    // Floating point is not here: computing with COMP-1 and COMP-2 is refused for Micro Focus by default (UAR001), and
    // `floating_items_unguaranteed_limits_uar001_hrcdrhcdir8r_hrlhlhdpf60r_hrlhlhclanu038_hrcdrhcdir8c` has it with HOSTARITHMETIC.
    let data = "01 D PIC 9(3) VALUE 999.\n01 L PIC 9(32) VALUE 1.";
    let execute = |procedure: &str| shown(lowered_as(&fixed("HOSTARITHMETIC", data, procedure), SourceFormat::FIXED, None));
    let undefined = format!("{UNDEFINED}after which the value of the target is undefined, as HOSTARITHMETIC cuts its high-order digits \
                             only without floating point, ** and intrinsic functions, and with no more than 31 digits (Micro Focus: \
                             HRCDRHCDIR8C, yaGIFm~isanvDJYFRzN45g)");
    for wrong in ["D ** 1 + 2", "FUNCTION MAX(D 2) + 2", "L + 999"] {
        assert_eq!(execute(&format!("    COMPUTE D = {wrong} DISPLAY D")), undefined, "{wrong}");
    }
    for right in ["D ** 1 - 1", "FUNCTION MIN(D 2) + 2", "L + 2"] {
        assert!(!execute(&format!("    COMPUTE D = {right} DISPLAY D")).contains(UNDEFINED), "{right}");
    }
    // The 31 digits of the page: M + 999 has 31, and is cut; M * M has 60, and is not.
    let data = "01 D PIC 9(3) VALUE 999.\n01 M PIC 9(30) VALUE 1.";
    let execute = |procedure: &str| shown(lowered_as(&fixed("HOSTARITHMETIC", data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("    COMPUTE D = M + 999 DISPLAY D"), "000\n");
    assert_eq!(execute("    COMPUTE D = M * M + 999 DISPLAY D"), undefined);
    // Digits before and after the point are counted apart: A + B has 21 and 20, 41 in all; A / B has 20 + 15
    // integer digits. Both are more than 31, though the forms of the results are capped below that.
    let data = "01 D PIC 9(3) VALUE 999.\n01 A PIC 9(20) VALUE 1000.\n01 B PIC V9(20) VALUE .5.\n01 C PIC V9(15) VALUE .5.";
    let execute = |procedure: &str| shown(lowered_as(&fixed("HOSTARITHMETIC", data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("    COMPUTE D = A + B DISPLAY D"), undefined);
    assert_eq!(execute("    COMPUTE D = A / C DISPLAY D"), undefined);
    let data = "01 D PIC 9(3) VALUE 999.\n01 A PIC 9(10) VALUE 1000.\n01 B PIC V9(10) VALUE .5.";
    let execute = |procedure: &str| shown(lowered_as(&fixed("HOSTARITHMETIC", data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("    COMPUTE D = A + B DISPLAY D"), "000\n");
    assert_eq!(execute("    COMPUTE D = A / B DISPLAY D"), "000\n");
}

/// Without HOSTARITHMETIC "When a size error condition occurs, the value of those resultant-identifier(s) affected is
/// undefined. Any subsequent use of the resultant-identifier(s) affected is also unpredictable in effect"
/// (yaGIFm~isanvDJYFRzN45g of Visual COBOL 11.0, HRLHLHPDF60TU902; the same since Net Express 3.0): DISPLAY and COMP-3
/// targets end the program at the size error, and so do numeric-edited ones, which HRCDRHCDIR8C does not name; with ON
/// SIZE ERROR the target is unchanged (X~izEPBZ_fizqEGvwTzZCw, HRLHLHPDF60TU903), and without a size error the
/// statement is executed. The remainder of DIVIDE is a resultant identifier too.
#[test]
fn size_error_undefined_yagifm() {
    let data = "01 D PIC 99 VALUE 13.\n01 P PIC 99 COMP-3 VALUE 13.\n01 E PIC Z9.\n01 Q PIC 99.\n01 R PIC 9.";
    let decimal = format!("{UNDEFINED}after which the value of a DISPLAY, COMP-3 or COMP-6 target is undefined (Micro Focus without \
                           HOSTARITHMETIC: yaGIFm~isanvDJYFRzN45g, HRCDRHCDIR8C; RM/COBOL: LRM p. 202; COBOL 85: VI-68)");
    let edited = format!("{UNDEFINED}after which the value of a numeric-edited or national target is undefined (Micro Focus: \
                          yaGIFm~isanvDJYFRzN45g; HOSTARITHMETIC does not name such targets, HRCDRHCDIR8C; RM/COBOL: LRM p. 202; COBOL 85: VI-68)");
    check(data, "DISPLAY 'A' ADD 150 TO D DISPLAY D.", &format!("A\n{decimal}"));
    check(data, "SUBTRACT 150 FROM P DISPLAY P.", &decimal);
    check(data, "MULTIPLY 10 BY D DISPLAY D.", &decimal);
    check(data, "DIVIDE 0.1 INTO D DISPLAY D.", &decimal);
    check(data, "COMPUTE E = 13 + 150 DISPLAY E.", &edited);
    check(data, "DIVIDE 100 BY 7 GIVING Q REMAINDER R DISPLAY Q R.", "142\n");
    check(data, "DIVIDE 100 BY 3 GIVING D REMAINDER R DISPLAY D R.", "331\n");
    check(data, "DIVIDE 1000 BY 11 GIVING Q REMAINDER R DISPLAY Q R.", &decimal);
    check(data, "ADD 86 TO D DISPLAY D COMPUTE E = D - 90 DISPLAY E.", "99\n 9\n");
    check(data, "ADD 150 TO D ON SIZE ERROR DISPLAY 'SE' END-ADD DISPLAY D.", "SE\n13\n");
    check(data, "COMPUTE E = 13 + 150 ON SIZE ERROR DISPLAY 'SE' END-COMPUTE DISPLAY 'E'.", "SE\nE\n");
    // A MOVE is no arithmetic statement: it cuts as before.
    check(data, "MOVE 163 TO D DISPLAY D.", "63\n");
}

/// TRUNC (HRCDRHCDIR73: "COMP、BINARY、および COMP-4 項目に格納されているすべてのデータを、PICTURE 句に指定された桁数まで 10 進単位で
/// 切り捨てます"): the table of e_tGrNvvqQi1SuyfwFUsHw (Visual COBOL 11.0, HRLHLHCLANU940 in Japanese) has PIC 99 COMP,
/// "MOVE 13 TO A", "ADD 150 TO A" giving 63, and "ADD 250 TO A" 63 as well. With TRUNC"ANSI", the default, "the results
/// are unpredictable" for an arithmetic statement without ON SIZE ERROR (HRCDRHCDIR73; "undefined results" in the
/// table), so the program ends then.
#[test]
fn trunc_decimal_cut_and_ansi_undefined_e_tgrnvvqqi1suyfwfushw_hrcdrhcdir73() {
    let data = "01 B PIC 99 COMP VALUE 13.\n01 N PIC 9(3).";
    let procedure = "    ADD 150 TO B MOVE B TO N DISPLAY N\n    MOVE 13 TO B ADD 250 TO B MOVE B TO N DISPLAY N";
    let execute = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("TRUNC"), "063\n063\n");
    let undefined = format!("{UNDEFINED}after which the value of a binary target which holds the digits of its picture is undefined \
                             (Micro Focus with TRUNC\"ANSI\": HRCDRHCDIR73, e_tGrNvvqQi1SuyfwFUsHw; COBOL 85: VI-68)");
    assert_eq!(execute(""), undefined);
    assert_eq!(execute("TRUNC\"ANSI\""), undefined);
    assert_eq!(execute("TRUNC TRUNC\"ANSI\""), undefined);
    // With ON SIZE ERROR it is a size error with any of them.
    let checked = "    ADD 150 TO B ON SIZE ERROR DISPLAY 'SE' END-ADD\n    MOVE B TO N DISPLAY N";
    for set in ["", "TRUNC"] {
        assert_eq!(shown(lowered_as(&fixed(set, data, checked), SourceFormat::FIXED, None)), "SE\n013\n", "{set}");
    }
}

/// NOTRUNC: the table of e_tGrNvvqQi1SuyfwFUsHw (HRLHLHCLANU940) gives 163 for "ADD 150 TO A" with PIC 99 COMP, which
/// is stored whole as it fits the byte of A, and "undefined results" for "ADD 250 TO A", whose 263 does not fit it (from
/// Net Express 5.0 on; older manuals showed 7, and the later ones win). The program ends then.
#[test]
fn notrunc_binary_e_tgrnvvqqi1suyfwfushw() {
    let data = "01 B PIC 99 COMP VALUE 13.\n01 N PIC 9(3).";
    let execute = |procedure: &str| shown(lowered_as(&fixed("NOTRUNC", data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("    ADD 150 TO B MOVE B TO N DISPLAY N"), "163\n");
    let undefined = format!("{UNDEFINED}where the result does not fit the bytes of the target, whose value is then undefined (Micro \
                             Focus: e_tGrNvvqQi1SuyfwFUsHw, gor1gbCfj_mv7KpGDb7mTQ, yaGIFm~isanvDJYFRzN45g; COBOL 85: VI-68)");
    assert_eq!(execute("    ADD 250 TO B MOVE B TO N DISPLAY N"), undefined);
}

/// COMP-X and COMP-5: "The value that can be stored is limited to the largest binary number for which the allocated
/// storage has space", TRUNC does not apply (gor1gbCfj_mv7KpGDb7mTQ of Visual COBOL 11.0, HRLHLHCLANU943), and the 9s
/// decide a size error only with ON SIZE ERROR or NOT ON SIZE ERROR. So PIC 99 in one byte gets 163 without the phrase,
/// and keeps its value with it; 263, which does not fit the byte, is undefined (yaGIFm~isanvDJYFRzN45g), and so is 163
/// in a byte with a sign, whose largest number is 127. It replaced the wrapping of run.comp-5 = "wraps" there.
#[test]
fn comp_x_comp_5_capacity_gor1gbcfj() {
    let data = "01 X PIC 99 COMP-X VALUE 13.\n01 C PIC 99 COMP-5 VALUE 13.\n01 S PIC S99 COMP-5 VALUE 13.\n01 N PIC 9(3).";
    let undefined = format!("{UNDEFINED}where the result does not fit the bytes of the target, whose value is then undefined (Micro \
                             Focus: e_tGrNvvqQi1SuyfwFUsHw, gor1gbCfj_mv7KpGDb7mTQ, yaGIFm~isanvDJYFRzN45g; COBOL 85: VI-68)");
    for item in ["X", "C"] {
        check(data, &format!("ADD 150 TO {item} MOVE {item} TO N DISPLAY N."), "163\n");
        check(data, &format!("ADD 150 TO {item} ON SIZE ERROR DISPLAY 'SE' END-ADD MOVE {item} TO N DISPLAY N."), "SE\n013\n");
        check(data, &format!("ADD 250 TO {item} DISPLAY 'NOT HERE'."), &undefined);
    }
    check(data, "ADD 100 TO S MOVE S TO N DISPLAY N.", "113\n");
    check(data, "ADD 150 TO S DISPLAY 'NOT HERE'.", &undefined);
}

/// A floating-point target whose number does not fit: no page tells the value (searched in the Language Reference of
/// every version, the messages of Object COBOL 4.1 and Server Express 2.0, and cyadir; docs/evidence/README.md). Computing
/// with COMP-1 and COMP-2 is refused for Micro Focus before that, as its conversions are not known.
#[test]
fn float_arithmetic_refused_before_size_errors() {
    let data = "01 B COMP-2 VALUE 7.\n01 F COMP-2 VALUE 7.";
    refused(data, "COMPUTE F = B * B.", "not supported: computing with B, as it is not known how Micro Focus converts COMP-1 and COMP-2");
}

/// The COMP directive gives "defined (but nonstandard) behavior on overflow" (cyadir of Object COBOL 4.1; HRCDRHCDIR1Z
/// of Visual COBOL 11.0: "ANSI 規格ではない方法で動作します"), which no page describes. The option is accepted, and a
/// number which does not fit a binary item is refused when it is stored, also with ON SIZE ERROR, before the size error
/// rules of T0211 count; the other stores are in tests/mf_run_time_directives.rs (T0216).
#[test]
fn comp_directive_overflow_hrcdrhcdir1z() {
    let programs = lowered_as(&fixed("COMP", "01 B PIC 99 COMP VALUE 13.", "    ADD 150 TO B ON SIZE ERROR DISPLAY 'SE' END-ADD"), SourceFormat::FIXED, None).unwrap();
    let mut out = Vec::new();
    let text = match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => text,
        other => panic!("{other:?}"),
    };
    assert!(out.is_empty(), "{}", String::from_utf8_lossy(&out));
    assert!(text.contains("not supported: a number which does not fit B, a binary item, with the directive COMP without a value of Micro Focus"), "{text}");
    assert!(text.contains("(HRCDRHCDIR1Z)"), "{text}");
}

/// The content of a file which is written with records of 3 and 6 bytes, and
/// what is read from it again.
fn written(name: &str, description: &str) -> (Vec<u8>, String) {
    written_with("", name, description)
}

/// The same after a line with `$SET` if there are `options`.
fn written_with(options: &str, name: &str, description: &str) -> (Vec<u8>, String) {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-{name}", std::process::id()));
    let set = if options.is_empty() { String::new() } else { format!("$SET {options}\n") };
    let source = set + &format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '{}' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F {description}.\n\
         01 A PIC X(3).\n01 B PIC X(6).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
         PROCEDURE DIVISION.\n\
         OPEN OUTPUT F MOVE 'UVWXYZ' TO B WRITE B MOVE 'ABC' TO A WRITE A CLOSE F\n\
         OPEN INPUT F READ F DISPLAY S B READ F DISPLAY S B READ F DISPLAY S CLOSE F.\n",
        path.display()
    );
    let mut out = Vec::new();
    run(&lowered_source(&source).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
    let content = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    (content, String::from_utf8(out).unwrap())
}

/// The manual: RECMODE"F" is the default, so only some clauses make records of
/// different lengths.
#[test]
fn lengths_of_records() {
    for (i, clause) in ["", "RECORD CONTAINS 3 TO 6 CHARACTERS", "RECORDING MODE F"].iter().enumerate() {
        let (content, read) = written(&format!("fixed-{i}"), clause);
        assert_eq!((content.len(), &content[..9]), (12, &b"UVWXYZABC"[..]), "{clause}");
        assert!(read.starts_with("00UVWXYZ\n00ABC"), "{clause}: {read}");
    }
    // RECMODE"V" (HRCDRHCDIR5H): all are variable, unless RECORDING MODE F says otherwise.
    let (content, _) = written_with("RECMODE\"V\"", "fixed-v", "RECORDING MODE F");
    assert_eq!(content.len(), 12);
    let all = [("", "RECORD VARYING FROM 3 TO 6"), ("", "RECORD VARYING"), ("", "RECORDING MODE V"), ("RECMODE\"V\"", ""), ("RECMODE\"RMCOBOL\"", "")];
    for (i, (set, clause)) in all.iter().enumerate() {
        let (content, read) = written_with(set, &format!("varying-{i}"), clause);
        assert_eq!(content[..4], [0x30, 0x7E, 0, 0], "{clause}");
        assert_eq!(content[54..62], [0, 0, 0, 6, 0, 0, 0, 3], "{clause}");
        assert_eq!(&content[128..], b"\x40\x06UVWXYZ\x40\x03ABC   ", "{clause}");
        assert_eq!(read, "00UVWXYZ\n00ABC   \n10\n", "{clause}");
    }
    // RECMODE"RMCOBOL": a range in RECORD CONTAINS makes records of the same length variable, not with "OSVS".
    let one = |set: &str| {
        let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-range", std::process::id()));
        let source = format!(
            "$SET {set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}'.\nDATA DIVISION.\nFILE SECTION.\nFD F RECORD CONTAINS 2 TO 4 CHARACTERS.\n01 R PIC X(4).\n\
             PROCEDURE DIVISION.\nOPEN OUTPUT F MOVE 'ABCD' TO R WRITE R CLOSE F STOP RUN.\n",
            path.display()
        );
        run(&lowered_source(&source).unwrap(), &mut Vec::new(), &mut Vec::new()).map(|_| ()).unwrap();
        let content = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        content
    };
    assert_eq!(one("RECMODE\"OSVS\""), b"ABCD");
    assert_eq!(&one("RECMODE\"RMCOBOL\"")[128..], b"\x40\x04ABCD  ");
}

/// As seen in the vendor's forum, and the positive COMP-5 as in an example of the manual: see
/// MF-run.toml.
#[test]
fn binary_numbers_shown() {
    // The example "パラメーター化セクション (例)" of Visual COBOL 9.0: BINARY-LONG is S9(9) COMP-5.
    check("01 L BINARY-LONG VALUE 4.", "DISPLAY L.", "+0000000004\n");
    let data = "01 A PIC S9(9) COMP VALUE 512.\n01 B PIC 9(7) COMP VALUE 7754589.\n01 C PIC S9(9) COMP-5 VALUE -19703.\n\
                01 D PIC 9(15) COMP-5 VALUE 57592656942123.\n01 E PIC S9(15) COMP-5 VALUE -1380985813.\n\
                01 G PIC S9(3)V99 COMP VALUE -1.5.\n01 H PIC S9(4) COMP-5 VALUE 7.";
    check(data, "DISPLAY A '/' B '/' C.", "+000000512/7754589/-0000019703\n");
    check(data, "DISPLAY D '/' E.", "0057592656942123/-0000001380985813\n");
    check(data, "DISPLAY G '/' H.", "-00150/+00007\n");
    // The manual: it is PIC S9(9) COMP.
    check("", "DISPLAY RETURN-CODE.", "+000000000\n");
    // All that fits the bytes, of which the first digit is lost.
    let data = "01 X PIC X(8) VALUE X'2BD4AFADFFFFFF00'.\n01 D REDEFINES X PIC 9(15) COMP-5.";
    check(data, "DISPLAY D.", "2057592656942123\n");
}

/// The run-time rules which a program uses in a part that no page settles (`Program::unsettled`), which the run then tells as only
/// assumed. Settled: DISPLAY of USAGE DISPLAY (gwe1742953112886_2, HRLHLHPDF80D), of S9(4) COMP-5 (prh2cp of Object COBOL 4.1) and
/// of S9(9) COMP-5 (kft1742952402734, vlkfnvUf_D5mIsajCK~khA), file status and names (lnq1742953084718, fhname 3.2.2). The machine is
/// assumed for every item in its byte order (bhx1742953021833), and the platform for the names which CALL finds (HRCDRHCDIR1R).
#[test]
fn unsettled_parts_of_the_run_rules() {
    const ORDER: &str = "run.byte-order";
    const NAMES: &str = "run.program-names";
    const COMP_5: &str = "run.display-comp-5";
    const NUMBERS: &str = "run.display-numbers";
    let used = |programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>| programs.map(|p| p[0].unsettled.iter().copied().collect::<Vec<_>>());
    // All which differ are told together.
    let mut wrong = Vec::new();
    for (data, procedure, expected) in [
        ("01 A PIC X(3) VALUE \"AB\".", "DISPLAY A.", &[][..]),
        ("01 A PIC 9(3)V9 VALUE 5.", "DISPLAY A.", &[]),
        ("01 A PIC S9(3) VALUE -5.", "DISPLAY A.", &[]),
        ("01 A PIC S9(3) SIGN LEADING SEPARATE VALUE -5.", "DISPLAY A.", &[]),
        ("01 A PIC S9(3) SIGN LEADING VALUE -5.", "DISPLAY A.", &[]),
        // The place of the sign of COMP-3 is no page's; COMP-X of one byte is printed by one (mzy1742953323607), and longer ones go by COMP-5.
        ("01 A PIC S9(3) COMP-3 VALUE -5.", "DISPLAY A.", &[NUMBERS]),
        ("01 A PIC X COMP-X VALUE 13.", "DISPLAY A.", &[]),
        ("01 A PIC 99 COMP-X VALUE 13.", "DISPLAY A.", &[]),
        ("01 A PIC X(4) COMP-X VALUE 13.", "DISPLAY A.", &[COMP_5]),
        ("01 A PIC 9V9 COMP-X VALUE 1.3.", "DISPLAY A.", &[COMP_5]),
        // Not shown, so nothing depends on how it would be.
        ("01 A PIC S9(4) COMP VALUE 1. 01 B PIC S9(4) COMP-3 VALUE 1.", "ADD A TO B.", &[]),
        ("01 A PIC X.", "DISPLAY RETURN-CODE.", &[NUMBERS]),
        ("01 A PIC X.", "MOVE 4 TO RETURN-CODE.", &[]),
        ("01 A PIC S9(4) COMP-5 VALUE 1.", "DISPLAY A.", &[ORDER]),
        ("01 A PIC S9(9) COMP-5 VALUE 1.", "DISPLAY A.", &[ORDER]),
        ("01 A BINARY-LONG VALUE 1.", "DISPLAY A.", &[ORDER]),
        ("01 A PIC 9(4) COMP-5 VALUE 1.", "DISPLAY A.", &[ORDER, COMP_5]),
        ("01 A PIC S9(5) COMP-5 VALUE 1.", "DISPLAY A.", &[ORDER, COMP_5]),
        ("01 A PIC S9(2)V99 COMP-5 VALUE 1.", "DISPLAY A.", &[ORDER, COMP_5]),
        ("01 A PIC X(2) COMP-5 VALUE 1.", "DISPLAY A.", &[ORDER, COMP_5]),
        ("01 A PIC S9(4) COMP VALUE 1.", "DISPLAY A.", &[NUMBERS]),
        ("01 A PIC 9(4) COMP-3 VALUE 1.", "DISPLAY A.", &[NUMBERS]),
        ("01 A COMP-1 VALUE 1.", "DISPLAY A.", &[NUMBERS]),
        // Every other usage of a number, and the special registers which are COMP (HRLHLHCLANU020).
        ("01 A PIC 9(4) COMP VALUE 1.", "DISPLAY A.", &[NUMBERS]),
        ("01 A PIC S9(4) COMP-4 VALUE 1.", "DISPLAY A.", &[NUMBERS]),
        ("01 A PIC S9(4) BINARY (4) VALUE 1.", "DISPLAY A.", &[NUMBERS]),
        ("01 A PIC 9(4) COMP-6 VALUE 1.", "DISPLAY A.", &[NUMBERS]),
        ("01 A COMP-2 VALUE 1.", "DISPLAY A.", &[NUMBERS]),
        ("01 A PIC X.", "DISPLAY JSON-CODE.", &[NUMBERS]),
        ("01 A PIC X.", "DISPLAY SORT-RETURN.", &[NUMBERS]),
        ("01 A PIC S9(4) COMP VALUE 1.", "EXHIBIT A.", &[NUMBERS]),
        // The page has LENGTH OF as 9(9), without a usage (HRLHLHCLANU020).
        ("01 A PIC X(5).", "DISPLAY LENGTH OF A.", &[]),
        // Every other item in the order of the machine.
        ("01 A BINARY-SHORT VALUE 1.", "DISPLAY A.", &[ORDER]),
        ("01 A BINARY-LONG UNSIGNED VALUE 1.", "DISPLAY A.", &[ORDER, COMP_5]),
        ("01 A PIC S9(4) COMP-5 (4) VALUE 1.", "DISPLAY A.", &[ORDER]),
        ("01 A PIC X(4) COMP-X VALUE 1.", "ADD 1 TO A.", &[]),
        ("01 A INDEX.", "SET A TO A.", &[ORDER]),
        ("01 A POINTER.", "SET A TO NULL.", &[ORDER]),
        ("01 A PIC X.", "CALL \"S\".", &[NAMES]),
        ("01 A PIC X.", "CANCEL \"S\".", &[NAMES]),
        ("01 A PIC X.", "CALL \"S\" USING BY VALUE 1.", &[ORDER, NAMES]),
        ("01 A PROCEDURE-POINTER.", "SET A TO ADDRESS OF PROGRAM \"S\".", &[ORDER, NAMES]),
        ("01 A PIC S9(4) COMP.", "CALL \"S\" GIVING A.", &[ORDER, NAMES]),
        ("01 A PIC S9(4) COMP.", "CALL \"S\" RETURNING A.", &[ORDER, NAMES]),
        // An address as an argument: the program gets its bytes (HRLHLHPDF804). SET of the register shows them to nobody.
        ("01 A PIC X(4).", "CALL \"S\" USING ADDRESS OF A.", &[ORDER, NAMES]),
        ("01 A PIC X(4).", "CALL \"S\" USING BY CONTENT ADDRESS OF A.", &[ORDER, NAMES]),
        ("LINKAGE SECTION. 01 L PIC X(4).", "CALL \"S\" USING BY REFERENCE ADDRESS OF L.", &[ORDER, NAMES]),
        ("LINKAGE SECTION. 01 L PIC X(4).", "SET ADDRESS OF L TO NULL.", &[]),
        // The highest byte first, whatever the machine, and no bytes at all.
        ("01 A PIC X(4).", "CALL \"S\" USING BY CONTENT LENGTH OF A.", &[NAMES]),
        ("01 A PIC X(4).", "CALL \"S\" USING LENGTH OF A.", &[NAMES]),
        ("01 A PIC X(4).", "CALL \"S\" USING BY VALUE LENGTH OF A.", &[ORDER, NAMES]),
        ("01 A PIC X(4).", "CALL \"S\" USING BY REFERENCE OMITTED.", &[NAMES]),
        ("01 A PIC X(4).", "CALL \"S\" USING RETURN-CODE.", &[NAMES]),
        ("01 A PIC X.", "GOBACK GIVING 4.", &[ORDER]),
        ("01 A PIC X.", "GOBACK RETURNING 4.", &[ORDER]),
        ("01 A PIC X.", "EXIT PROGRAM GIVING 4.", &[ORDER]),
        ("01 A PIC X.", "EXIT PROGRAM RETURNING 4.", &[ORDER]),
        ("01 A PIC X.", "STOP RUN GIVING 4.", &[ORDER]),
        ("01 A PIC X.", "STOP RUN RETURNING 4.", &[ORDER]),
        ("01 A PIC X. LINKAGE SECTION. 01 L PIC X.", "ENTRY \"E\" USING BY VALUE L.", &[ORDER]),
        // The class library has hash values and passes numbers in the order of the machine.
        ("01 A OBJECT REFERENCE.", "SET A TO NULL.", &[ORDER]),
        ("01 A PIC X.", "EXEC CICS LINK PROGRAM('S') END-EXEC.", &[NAMES]),
        ("01 A PIC X.", "EXEC CICS XCTL PROGRAM('S') END-EXEC.", &[NAMES]),
        ("01 A PIC X.", "EXEC CICS RETURN END-EXEC.", &[]),
        ("01 A PROCEDURE-POINTER.", "SET A TO ENTRY \"S\".", &[ORDER, NAMES]),
    ] {
        let mut expected = expected.to_vec();
        expected.sort();
        let found = used(lowered(data, procedure));
        if found.as_ref() != Ok(&expected) {
            wrong.push(format!("{data} {procedure}: {found:?}, not {expected:?}"));
        }
    }
    // A dialect of the mainframe: before 3.0 no book tells the place of a sign in a digit, at 3.0 the release notes do (2879364).
    for (syntax, item, expected) in [("MF:VC-2.2", "", &[NUMBERS][..]), ("MF:VC-3.0", "", &[]), ("MF:VC-3.0", " COMP", &[NUMBERS]), ("MF:VC-3.0", " SIGN LEADING", &[])] {
        let source = fixed("DIALECT\"ENTCOBOL\" NOOUTDD", &format!("01 A PIC S9(3){item} VALUE -5."), "    DISPLAY A");
        let found = used(lowered_at(&source, syntax));
        if found.as_deref() != Ok(expected) {
            wrong.push(format!("{syntax}{item}: {found:?}, not {expected:?}"));
        }
    }
    // The header, classes, and an entryCallback, whose "invoke" calls a program by its name (clentr08).
    let head = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n";
    let linkage = "DATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X.\n";
    let classes = |class: &str| format!("ENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    C IS CLASS \"{class}\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    INVOKE C \"new\" USING \"show\" RETURNING E\n    STOP RUN.\n");
    for (source, expected) in [
        (format!("{head}{linkage}PROCEDURE DIVISION USING L.\n    GOBACK.\n"), &[][..]),
        (format!("{head}{linkage}PROCEDURE DIVISION USING BY VALUE L.\n    GOBACK.\n"), &[ORDER]),
        (format!("{head}{linkage}PROCEDURE DIVISION RETURNING L.\n    GOBACK.\n"), &[ORDER]),
        (format!("{head}{}", classes("entrycll")), &[ORDER, NAMES]),
        (format!("{head}{}", classes("other")), &[ORDER]),
    ] {
        let found = used(lowered_source(&source));
        if found.as_deref() != Ok(expected) {
            wrong.push(format!("{source}: {found:?}, not {expected:?}"));
        }
    }
    // RETURN-CODE is COMP, with the highest byte first, and with RTNCODE-TYPE"COMP5" an item in the order of the machine (GUID-A34A0AD2).
    for (procedure, expected) in [
        ("DISPLAY A", &[][..]),
        ("MOVE RETURN-CODE TO G", &[ORDER]),
        ("CALL 'S' USING RETURN-CODE", &[ORDER, NAMES]),
        ("CALL 'S' USING BY CONTENT RETURN-CODE", &[ORDER, NAMES]),
    ] {
        let source = format!("      $SET RTNCODE-TYPE\"COMP5\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X.\n       01 G.\n         05 H PIC X(4).\n       PROCEDURE DIVISION.\n           {procedure}.\n           STOP RUN.\n");
        let found = used(lowered_at(&source, "MF"));
        if found.as_deref() != Ok(expected) {
            wrong.push(format!("RTNCODE-TYPE\"COMP5\" {procedure}: {found:?}, not {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The place of a sign in a digit is told from 11.0 on (its release notes, p. 9). Without a sign and with a separate one nothing depends on it.
    let at = |syntax: &str, item: &str| -> Vec<&str> {
        let source = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC {item}.\n       PROCEDURE DIVISION.\n           DISPLAY A.\n           STOP RUN.\n");
        lowered_at(&source, syntax).unwrap_or_else(|e| panic!("{syntax} {item}: {e:?}"))[0].unsettled.iter().copied().collect()
    };
    for (syntax, item, expected) in [
        ("MF:VC-12.0", "S9(3) VALUE -5", &[][..]),
        ("MF:VC-11.0", "S9(3) VALUE -5", &[]),
        ("MF:LEVEL-24", "S9(3) VALUE -5", &[]),
        ("MF:VC-10.0", "S9(3) VALUE -5", &[NUMBERS]),
        ("MF:LEVEL-23", "S9(3) VALUE -5", &[NUMBERS]),
        ("MF:OC-4.1", "S9(3) VALUE -5", &[NUMBERS]),
        ("MF:VC-10.0", "S9(3) SIGN TRAILING SEPARATE VALUE -5", &[]),
        ("MF:VC-10.0", "9(3) VALUE 5", &[]),
        ("MF:VC-10.0", "S9(4) COMP-5 VALUE 5", &[ORDER]),
    ] {
        assert_eq!(at(syntax, item), expected, "{syntax} {item}");
    }
    // A file with an undeclared word after ASSIGN and a status: nothing is left to assume.
    let file = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO WHERE-IT-IS FILE STATUS IS S.\n\
                DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(5).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n    MOVE \"no-such\" TO WHERE-IT-IS.\n    OPEN INPUT F.\n    DISPLAY S.\n    STOP RUN.\n";
    let programs = lowered_source(file).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(programs[0].unsettled.is_empty(), "{:?}", programs[0].unsettled);
}

/// The negative one was seen in the vendor's forum. The manual: the sign becomes a separate one.
#[test]
fn zoned_numbers_shown() {
    let data = "01 A PIC S9(3)V99 VALUE -123.45.\n01 B PIC S9(3)V99 VALUE 123.45.\n01 C PIC S9(3) VALUE 0.\n\
                01 D PIC S9(3) SIGN LEADING SEPARATE VALUE 7.\n01 E PIC S9(3) SIGN TRAILING SEPARATE VALUE -7.";
    check(data, "DISPLAY A '/' B '/' C '/' D '/' E.", "12345-/12345+/000+/+007/007-\n");
    check(data, "SUBTRACT 200 FROM B DISPLAY B.", "07655-\n");
}

/// The manual: as with PICTURE -.9(8)E-99 and -.9(18)E-99.
#[test]
fn floating_point_shown() {
    let data = "01 F COMP-1 VALUE 1.5.\n01 G COMP-2 VALUE -0.015625.\n01 Z COMP-1 VALUE 0.";
    check(data, "DISPLAY F '/' G '/' Z.", " .15000000E 01/-.156250000000000000E-01/ .00000000E 00\n");
}

/// Rules which are not known only matter for programs which need them.
#[test]
fn unknown_rules() {
    let data = "01 N PIC 9(5)V99 VALUE 13.5.\n01 P PIC 9(4) COMP-3 VALUE 7.\n01 S PIC S9(3) SIGN LEADING VALUE 1.\n\
                01 Q PIC S9(3) COMP-3 VALUE 1.\n01 X PIC 9(4) COMP-X VALUE 1.\n01 E PIC -9(3).9 VALUE '-001.5'.";
    check(data, "DISPLAY N '/' P '/' E '/' 12.", "0001350/0007/-001.5/12\n");
    // SIGN LEADING has it in front (gwe1742953112886), COMP-3 too (printed runs, docs/evidence/micro-focus.md#mf-display-signs), and COMP-X is
    // shown as COMP-5 without a sign (HRLHLHCLANU943).
    check(data, "DISPLAY S '/' Q '/' X.", "+001/+001/00001\n");
    refused(data, "DISPLAY -1.5.", "DISPLAY of a literal");
    // The DISPLAY does not have this phrase.
    check(data, "CALL 'NONE' ON EXCEPTION DISPLAY 'NO' NOT ON EXCEPTION DISPLAY 'YES' END-CALL.", "NO\n");
    // SORT-RETURN is S9(4) COMP (HRLHLHCLANU020), which is shown as other COMP items are.
    check(data, "DISPLAY SORT-RETURN.", "+0000\n");
}

/// Not guessed.
#[test]
fn what_the_manual_does_not_tell() {
    let data = "01 N PIC 9(3)V9.\n01 F COMP-2.";
    refused(data, "COMPUTE N = 2 ** 0.5.", "an exponent which may not be an integer");
    refused(data, "COMPUTE N = 2 ** N.", "an exponent which may not be an integer");
    refused(data, "COMPUTE N = 2 ** (1 / 2).", "an exponent which may not be an integer");
    refused(data, "COMPUTE N = FUNCTION SQRT(2).", "not supported: SQRT");
    refused(data, "COMPUTE N = F + 1.", "computing with F");
    refused(data, "IF F > 1 DISPLAY 'X' END-IF.", "computing with F");
    refused(data, "ADD 1 TO F.", "computing with F");
}

/// The manual: with the run-time switch N, which is on, a NUL is written before a control
/// character. Lines can be opened I-O and replaced by lines as long on disk.
#[test]
fn lines_of_micro_focus() {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-lines", std::process::id()));
    let source = |procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{procedure}\n",
            path.display()
        )
    };
    let execute = |procedure: &str| {
        let mut out = Vec::new();
        match run(&lowered_unix(&source(procedure), SourceFormat::FREE).unwrap(), &mut out, &mut Vec::new()) {
            Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
            other => other.map(|_| ()).unwrap(),
        }
        String::from_utf8(out).unwrap()
    };
    let end = "\n";
    let written = execute("OPEN OUTPUT F MOVE 'ABCD' TO R WRITE R MOVE X'41094243' TO R WRITE R CLOSE F.");
    assert_eq!(written, "");
    assert_eq!(std::fs::read(&path).unwrap(), format!("ABCD{end}A\0\tBC{end}").into_bytes());
    let replaced = execute("OPEN I-O F READ F MOVE 'WXYZ' TO R REWRITE R DISPLAY S READ F MOVE X'09090909' TO R REWRITE R DISPLAY S CLOSE F.");
    assert_eq!(replaced, "00\n44\n");
    assert_eq!(std::fs::read(&path).unwrap(), format!("WXYZ{end}A\0\tBC{end}").into_bytes());
    let shorter = execute("OPEN I-O F READ F MOVE 'Q' TO R REWRITE R.");
    assert!(shorter.contains("not supported: REWRITE by a shorter one of the line of the file F which was read last (UFI009 "), "{shorter}");
    let _ = std::fs::remove_file(&path);
}

/// Lines end with x"0D0A" on Windows and with x"0A" on UNIX (BKFHFHORGSS005): by `platform` of the rules,
/// whichever machine runs the test. A line read on UNIX which ends with x"0D0A" has a control character
/// without a NUL before it, which is not known (HRRTRHRTSW0N).
#[test]
fn line_ends_by_the_platform_bkfhfhorgss005() {
    use cobaltite_rules::Platform;
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-line-ends", std::process::id()));
    let source = |procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{procedure}\n",
            path.display()
        )
    };
    let execute = |platform: Platform, procedure: &str| {
        let mut out = Vec::new();
        match run(&lowered_on(&source(procedure), Some(platform)).unwrap(), &mut out, &mut Vec::new()) {
            Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
            other => other.map(|_| ()).unwrap(),
        }
        String::from_utf8(out).unwrap()
    };
    let write = "OPEN OUTPUT F MOVE 'AB' TO R WRITE R MOVE 'C' TO R WRITE R CLOSE F.";
    let read = "OPEN INPUT F READ F DISPLAY R '|' S READ F DISPLAY R '|' S CLOSE F.";
    assert_eq!(execute(Platform::Windows, write), "");
    assert_eq!(std::fs::read(&path).unwrap(), b"AB\r\nC\r\n");
    assert_eq!(execute(Platform::Windows, read), "AB  |00\nC   |00\n");
    let unix = execute(Platform::Unix, read);
    assert!(unix.contains("not supported: reading F, as it is not known what Micro Focus does with a control character without a NUL"), "{unix}");
    assert_eq!(execute(Platform::Unix, write), "");
    assert_eq!(std::fs::read(&path).unwrap(), b"AB\nC\n");
    assert_eq!(execute(Platform::Unix, read), "AB  |00\nC   |00\n");
    // A line which ends with x"0A" alone is read on Windows too.
    assert_eq!(execute(Platform::Windows, read), "AB  |00\nC   |00\n");
    let _ = std::fs::remove_file(&path);
}

/// Where the rules do not tell the platform, a line sequential file of Micro Focus is neither written nor read,
/// whichever machine runs the test: its lines end by the platform (BKFHFHORGSS005). The program ends, and the text
/// tells how to set `platform`. Nothing is written.
#[test]
fn lines_without_platform_refused_bkfhfhorgss005() {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-no-platform", std::process::id()));
    let source = |procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{procedure}\n",
            path.display()
        )
    };
    let why = "as Micro Focus ends lines with x\"0D0A\" on Windows and with x\"0A\" on UNIX (BKFHFHORGSS005), and the rules do not tell the platform";
    let _ = std::fs::remove_file(&path);
    let written = shown(lowered_on(&source("OPEN OUTPUT F MOVE 'AB' TO R WRITE R DISPLAY 'NOT HERE' CLOSE F."), None));
    assert!(written.contains(&format!("not supported: writing F, {why}")), "{written}");
    assert!(written.contains(cobaltite_rules::Platform::HOW_TO_SET) && !written.contains("NOT HERE"), "{written}");
    assert_eq!(std::fs::read(&path).unwrap_or_default(), b"");
    std::fs::write(&path, b"AB\n").unwrap();
    let read = shown(lowered_on(&source("OPEN INPUT F READ F DISPLAY 'NOT HERE' CLOSE F."), None));
    assert!(read.contains(&format!("not supported: reading F, {why}")) && !read.contains("NOT HERE"), "{read}");
    let _ = std::fs::remove_file(&path);
}

/// OPTIONAL-FILE, the default (HRCDRHCDIR4W): OPEN I-O and EXTEND make a file which is not
/// there, as if it were OPTIONAL, with 05; not with NOT OPTIONAL (HRLHLHPDFA07). With
/// NOOPTIONAL-FILE both are an error (BKCGCGRMCIS002F015 of Enterprise Developer 2.3 Update 1).
#[test]
fn optional_files() {
    let folder = std::env::temp_dir().join(format!("cobaltite-mf-{}-optional", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    // `ASSIGN TO 'path'` in fixed format, continued over lines where the literal does not end
    // before column 72. The temp folder of Windows makes the path long enough to need that.
    let assign = |name: &str| {
        let path = folder.join(name).display().to_string();
        // The clause begins in column 12, so the text of the literal begins in column 23 and
        // 50 columns are left; a continuation begins its text in column 13, with 60 left.
        let (first, next) = (72 - 23 + 1, 72 - 13 + 1);
        if path.len() < first {
            return format!("           ASSIGN TO '{path}'\n");
        }
        let (head, mut rest) = path.split_at(first);
        let mut out = format!("           ASSIGN TO '{head}\n");
        while rest.len() >= next {
            let (part, tail) = rest.split_at(next);
            out += &format!("      -    '{part}\n");
            rest = tail;
        }
        out + &format!("      -    '{rest}'\n")
    };
    let source = |set: &str, optional: &str, procedure: &str| {
        let lines = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT {optional} F\n@ASSIGN F@\n    FILE STATUS S.\n\
             SELECT {optional} K\n@ASSIGN K@\n    ORGANIZATION INDEXED RECORD KEY KR FILE STATUS S.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\nFD K.\n01 KR PIC X(4).\n\
             WORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.",
        );
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        let lines = lines.lines().map(|l| format!("       {l}\n")).collect::<String>();
        set + &lines.replace("       @ASSIGN F@\n", &assign("F")).replace("       @ASSIGN K@\n", &assign("K"))
    };
    let execute = |set: &str, optional: &str, procedure: &str| {
        for name in ["F", "K"] {
            let _ = std::fs::remove_file(folder.join(name));
        }
        lowered_as(&source(set, optional, procedure), SourceFormat::FIXED, None).map(|p| shown(Ok(p)))
    };
    let opened = "    OPEN I-O F DISPLAY S CLOSE F\n    OPEN EXTEND F DISPLAY S CLOSE F\n    OPEN I-O K DISPLAY S CLOSE K";
    let each = "    OPEN I-O F DISPLAY S CLOSE F\n    OPEN I-O K DISPLAY S CLOSE K";
    assert_eq!(execute("", "", opened).unwrap(), "05\n00\n05\n");
    assert!(folder.join("F").exists() && folder.join("K").exists());
    assert_eq!(execute("", "", "    OPEN EXTEND F DISPLAY S CLOSE F").unwrap(), "05\n");
    assert_eq!(execute("", "NOT OPTIONAL", each).unwrap(), "35\n35\n");
    assert_eq!(execute("", "OPTIONAL", "    OPEN INPUT F DISPLAY S CLOSE F").unwrap(), "05\n");
    // OPTIONAL-FILE is not for INPUT.
    assert_eq!(execute("", "", "    OPEN INPUT F DISPLAY S").unwrap(), "35\n");
    assert_eq!(execute("NOOPTIONALFILE", "", each).unwrap(), "35\n35\n");
    assert_eq!(execute("NOOPTIONAL-FILE", "OPTIONAL", each).unwrap(), "05\n05\n");
    assert_eq!(execute("NOOPTIONALFILE", "", "    OPEN EXTEND F DISPLAY S").unwrap(), "35\n");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The manual (HRLHLHPDF20A): SAME AREA shares all the storage of its files, whatever their
/// organization, and so their records as well.
#[test]
fn same_area() {
    let source = |clause: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO 'F'.\nSELECT G ASSIGN TO 'G' ORGANIZATION LINE SEQUENTIAL.\n\
             SELECT X ASSIGN TO 'X' ORGANIZATION INDEXED RECORD KEY X-K.\nI-O-CONTROL.\n{clause}.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n01 F-R PIC XX.\nFD G.\n01 G-R PIC X(4).\nFD X.\n01 X-R. 02 X-K PIC XX.\n\
             PROCEDURE DIVISION.\nMOVE 'abcd' TO G-R MOVE '--' TO X-R MOVE 'AB' TO F-R DISPLAY G-R X-R.\n"
        )
    };
    let execute = |clause: &str| {
        let mut out = Vec::new();
        run(&lowered_source(&source(clause)).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
        String::from_utf8(out).unwrap()
    };
    assert_eq!(execute("SAME AREA FOR F G"), "ABcd--\n");
    assert_eq!(execute("SAME AREA FOR F G X"), "ABcdAB\n");
    assert_eq!(execute("SAME RECORD AREA FOR F G X"), "ABcdAB\n");
}

/// The manual (HRLHLHCLANU005): without a literal, the external name of an EXTERNAL file is
/// its name in upper case.
#[test]
fn external_names() {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-external", std::process::id()));
    let program = |id: &str, name: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT {name} ASSIGN TO '{}'.\nDATA DIVISION.\nFILE SECTION.\nFD {name} EXTERNAL.\n01 R-{id} PIC X(4).\n\
             PROCEDURE DIVISION.\n{procedure}\nEND PROGRAM {id}.\n",
            path.display()
        )
    };
    let source = program("T", "ext-f", "MOVE 'abcd' TO R-T CALL 'S' STOP RUN.") + &program("S", "EXT-F", "DISPLAY R-S.");
    let mut out = Vec::new();
    run(&lowered_source(&source).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "abcd\n");
}

/// `run.external-record-names` (HRLHLHCLANU005): the letters of the literal of an EXTERNAL record count, and a name without one is in
/// capitals.
#[test]
fn letters_of_external_records_hrlhlhclanu005() {
    let program = |id: &str, entry: &str, procedure: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {id}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 {entry}.\n    05 {id}X PIC X.\nPROCEDURE DIVISION.\n{procedure}\nEND PROGRAM {id}.\n")
    };
    for (first, second, is_one) in [
        ("R EXTERNAL AS \"rec\"", "Q EXTERNAL AS \"rec\"", true),
        ("R EXTERNAL AS \"rec\"", "Q EXTERNAL AS \"REC\"", false),
        ("REC EXTERNAL", "Q EXTERNAL AS \"rec\"", false),
        ("rec EXTERNAL", "Q EXTERNAL AS \"REC\"", true),
        ("rec EXTERNAL", "REC EXTERNAL", true),
    ] {
        let source = program("T", first, "MOVE 'a' TO TX CALL 'S' STOP RUN.") + &program("S", second, "DISPLAY '[' SX ']'.");
        assert_eq!(shown(lowered_source(&source)), if is_one { "[a]\n" } else { "[ ]\n" }, "{first} {second}");
    }
}

/// HRLHLHPDF40R: integers, all operators alike from left to right, logical
/// operators on each bit.
#[test]
fn constant_expressions() {
    let data = "78 K1 VALUE 'A'.\n78 K2 VALUE 1 + 2 * 3.\n78 K3 VALUE 5 - 2.\n78 K4 VALUE 10 - (2 * 3).\n\
                78 K5 VALUE 6 AND 3.\n78 K6 VALUE 6 AND NOT 3.\n78 K7 VALUE 6 EXCLUSIVE OR 3.\n78 K8 VALUE K2 * 2.\n\
                78 K9 VALUE LENGTH OF \"AB\" + LENGTH OF 12.5 + SIZE OF ZERO.\n78 K10 VALUE 7 / 2.";
    check(data, "DISPLAY K1 ' ' K2 ' ' K3 ' ' K4 ' ' K5 ' ' K6 ' ' K7 ' ' K8 ' ' K9 ' ' K10.", "A 9 3 4 2 4 5 18 6 3\n");
    // OR after EXCLUSIVE is not underlined, so it can be left out (GUID-B76959B4 of HRLHLHPDF40R).
    check("78 X1 VALUE 6 EXCLUSIVE 3.", "DISPLAY X1.", "5\n");
    // The items have to be described before; LENGTH and SIZE are the bytes they take.
    let data = "01 G.\n 05 A PIC X(3).\n 05 B PIC 9(4) COMP.\n01 G9 PIC X.\n78 L1 VALUE LENGTH OF G.\n78 L2 VALUE SIZE OF A + L1 * 2.\n\
                78 L3 VALUE LENGTH OF \"ABC\".\n01 T.\n 05 E PIC X OCCURS 3.\n01 T9 PIC X.\n78 L4 VALUE LENGTH OF T.\n78 L5 VALUE LENGTH OF E.";
    check(data, "DISPLAY L1 ' ' L2 ' ' L3 ' ' L4.", "5 16 3 3\n");
    // Whether it is one occurrence or all of them: the point UDT048.
    refused(data, "DISPLAY L5.", "not supported: L5, a level 78 constant with LENGTH OF an item with OCCURS");
}

/// Constants K1, K2, ... with these values, shown one after the other, in fixed format, at the version `syntax`.
#[track_caller]
fn constants_at(syntax: &str, options: &str, values: &[&str]) -> String {
    let data: Vec<String> = values.iter().enumerate().map(|(i, v)| format!("78 K{} VALUE {v}.", i + 1)).collect();
    let show: Vec<String> = (1..=values.len()).map(|i| format!("DISPLAY K{i} ' ' NO ADVANCING.")).collect();
    let programs = lowered_at(&fixed(options, &data.join("\n"), &show.join("\n")), syntax).unwrap_or_else(|e| panic!("{syntax} {options} {values:?}: {e:?}"));
    shown(Ok(programs)).trim_end().to_string()
}

/// "The PICTURE clause may be omitted for an elementary item when an alphanumeric or national literal is specified in a format 1
/// VALUE clause" (HRLHLHPDF402 of Enterprise Developer 2.1, lrpdf4 of Net Express 4.0, level 12). Before, it "must be specified
/// for every elementary item" (lrpdf4 of Server Express 2.2 SP1 and Net Express 3.1). Not with a number.
#[test]
fn picture_implied_by_value_hrlhlhpdf402() {
    let source = |value: &str| fixed("", &format!("01 A VALUE {value}."), "DISPLAY A.");
    let errors = |syntax: &str, value: &str| lowered_at(&source(value), syntax).map(|_| ()).unwrap_err();
    for syntax in ["MF:LEVEL-12", "MF:VC-2.1", "MF:VC-12.0"] {
        assert!(lowered_at(&source("\"ABC\""), syntax).is_ok(), "{syntax}");
    }
    let before = errors("MF:LEVEL-11", "\"ABC\"");
    assert!(before.iter().any(|e| e.contains("the length of A is not known: no PICTURE")), "{before:?}");
    let number = errors("MF:VC-12.0", "12");
    assert!(number.iter().any(|e| e.contains("the length of A is not known: no PICTURE")), "{number:?}");
}

/// "A 66 level entry may rename another 66 level entry" (HRLHLHPDF40L, lrpdf4 of Server Express 2.0.11 SP1 and 2.2 SP1, level 11);
/// lrpdf4 of Object COBOL 4.1, Net Express 3.0 and 3.1 and Server Express 2.0 has "cannot rename another 66 level entry" alone.
#[test]
fn renames_of_level_66_hrlhlhpdf40l() {
    let source = fixed("", "01 G.\n 02 A PIC X.\n 02 B PIC X.\n66 R RENAMES A.\n66 S RENAMES R.", "DISPLAY S.");
    for syntax in ["MF:SX-2.2", "MF:LEVEL-11", "MF:NE-4.0", "MF:VC-12.0"] {
        assert!(lowered_at(&source, syntax).is_ok(), "{syntax}");
    }
    for syntax in ["MF:LEVEL-10", "MF:NE-3.0", "MF:NE-3.1", "MF:SX-2.0"] {
        let errors = lowered_at(&source, syntax).map(|_| ()).unwrap_err();
        let told = "R is a level 66 itself, which another one cannot rename here (HRLHLHPDF40L, rule types.renames-of-renames)";
        assert!(errors.iter().any(|e| e == told), "{syntax}: {errors:?}");
    }
}

/// LENGTH OF a floating-point literal in a level 78 counts "the digits of the mantissa and exponent (excluding leading zeroes)"
/// (HRLHLHPDF40R of 7.0): whether an exponent of zeros has a digit is not told, so the constant has no value.
#[test]
fn length_of_floating_literals_hrlhlhpdf40r() {
    let lengths = "78 A VALUE LENGTH OF 1.5E2.\n78 B VALUE LENGTH OF -0.25E-12.\n78 C VALUE LENGTH OF +10.0E+02.";
    let shown = shown(lowered_as(&fixed("", lengths, "DISPLAY A \" \" B \" \" C."), SourceFormat::FIXED, None));
    assert_eq!(shown, "7 8 8\n");
    refused("78 A VALUE LENGTH OF 1.5E0.", "DISPLAY A.", "not supported: A");
}

/// NOLEVEL78-PREC is the default: "strictly from left to right", what is in parentheses first (chq1747658133654 of Visual
/// COBOL 11.0; HRLHLHPDF40R), at every version, also where the directive is not there yet.
#[test]
fn level_78_from_left_to_right_at_every_version_chq1747658133654() {
    let values = ["1 + 2 * 3", "10 - 2 * 3 + 1", "10 - (2 + 1 * 3)", "20 / 2 * 5", "7 / 2 * 2", "6 AND 3 + 1", "1 + 6 AND NOT 3"];
    for syntax in ["MF:COBOL-3.2", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-10.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
        assert_eq!(constants_at(syntax, "", &values), "9 25 1 50 6 3 4", "{syntax}");
    }
    for syntax in ["MF:VC-11.0", "MF:VC-12.0", "MF"] {
        assert_eq!(constants_at(syntax, "NOLEVEL78-PREC", &values), "9 25 1 50 6 3 4", "{syntax}");
        assert_eq!(constants_at(syntax, "LEVEL78-PREC NOLEVEL78-PREC", &values), "9 25 1 50 6 3 4", "{syntax}");
    }
}

/// LEVEL78-PREC: "normal arithmetic rules (BODMAS)" (chq1747658133654, x8Z6XLzodKj7q_Fs5M9XZQ of Visual COBOL 11.0), in the
/// order of arithmetic expressions, those alike from left to right (3vJulV6IiNNG6rwOOvyK~w); the numbers stay integers.
/// Hyphens in the name do not count (HRCDRHCDIR0X).
#[test]
fn level_78_in_normal_order_chq1747658133654() {
    for syntax in ["MF:VC-11.0", "MF:VC-12.0", "MF"] {
        for name in ["LEVEL78-PREC", "LEVEL78PREC", "level78-prec"] {
            let shown = constants_at(syntax, name, &["1 + 2 * 3", "10 - 2 * 3 + 1", "10 - (2 + 1 * 3)", "(1 + 2) * 3", "20 / 2 * 5", "10 - 3 - 2", "7 / 2 * 2", "10 - 2 * 3"]);
            assert_eq!(shown, "7 5 5 9 50 5 6 4", "{syntax} {name}");
        }
    }
}

/// `**`, B-AND, B-XOR and B-OR are operators of the VALUE of a level 78 from Visual COBOL 11.0 on (x8Z6XLzodKj7q_Fs5M9XZQ);
/// with LEVEL78-PREC in the order of 3vJulV6IiNNG6rwOOvyK~w, `**` from left to right. Before 11.0 they are refused where the
/// constant is used, and 0 ** 0 is at all versions.
#[test]
fn level_78_powers_and_bits_x8z6xlzodkj7q_fs5m9xzq() {
    let values = ["2 + 3 ** 2", "2 ** 3 ** 2", "6 B-AND 3 + 1", "1 B-OR 6 B-AND 3", "4 B-OR 6 B-XOR 2", "12 B-XOR 6 B-AND 5"];
    assert_eq!(constants_at("MF:VC-11.0", "", &values), "25 64 3 3 4 0");
    assert_eq!(constants_at("MF:VC-11.0", "LEVEL78-PREC", &values), "11 64 4 3 4 8");
    for value in ["2 ** 3", "6 B-AND 3", "6 B-OR 3", "6 B-XOR 3"] {
        let errors = lowered_at(&fixed("", &format!("78 K VALUE {value}."), "DISPLAY K."), "MF:VC-10.0").map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("not supported: K")), "{value}: {errors:?}");
    }
    for options in ["", "LEVEL78-PREC"] {
        for value in ["0 ** 0", "2 ** (1 - 3)", "2 ** 64", "6 B-NOT 3"] {
            let errors = lowered_at(&fixed(options, &format!("78 K VALUE {value}."), "DISPLAY K."), "MF:VC-11.0").map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("not supported: K")), "{options} {value}: {errors:?}");
        }
    }
}

/// A constant which uses another has its value first; LENGTH OF, SIZE OF, START OF and NEXT are operands; the value is the
/// same in PICTURE, OCCURS, VALUE, a reference modification and a statement (x8Z6XLzodKj7q_Fs5M9XZQ, chq1747658133654).
#[test]
fn level_78_in_normal_order_where_it_is_used_chq1747658133654() {
    let data = "01 A PIC X(3).\n78 K VALUE 1 + 2 * 3.\n78 K2 VALUE 1 + K * 2.\n78 L VALUE LENGTH OF A + 2 * 3.\n78 S VALUE 1 + SIZE OF A * 2.\n\
                01 P PIC X(K).\n01 T.\n    05 E PIC X OCCURS K.\n01 V PIC 99 VALUE K.\n01 R PIC X(9) VALUE 'abcdefghi'.\n\
                01 X EXTERNAL.\n    05 X1 PIC X(2).\n    78 N VALUE 1 + NEXT * 3.\n    05 X2 PIC X.\n78 O VALUE 1 + START OF X2 * 3.";
    let show = "DISPLAY K ' ' K2 ' ' L ' ' S ' ' N ' ' O\nDISPLAY LENGTH OF P ' ' LENGTH OF T ' ' V ' ' R(K:1)";
    let at = |options: &str| shown(lowered_at(&fixed(options, data, show), "MF:VC-11.0"));
    let in_order = at("LEVEL78-PREC");
    let mut lines = in_order.lines();
    assert_eq!(lines.next(), Some("7 15 9 7 7 7"));
    assert_eq!(lines.next().map(|l| l.split_whitespace().map(|w| w.trim_start_matches('0')).collect::<Vec<_>>()), Some(vec!["7", "7", "7", "g"]));
    assert_eq!(at("").lines().next(), Some("9 20 15 8 9 9"));
}

/// "$SET: Any" (chq1747658133654): each level 78 after a $SET has its setting (HHBUCHCOMP08), also those of the programs
/// after it.
#[test]
fn level_78_prec_between_the_constants_chq1747658133654() {
    let in_column_7 = |s: String| s.replace("       $SET", "      $SET");
    let data = "78 A VALUE 1 + 2 * 3.\n$SET LEVEL78-PREC\n78 B VALUE 1 + 2 * 3.\n$SET NOLEVEL78-PREC\n78 C VALUE 1 + 2 * 3.\n$SET LEVEL78-PREC\n78 D VALUE 1 + A * 3.";
    let first = in_column_7(fixed("", data, "DISPLAY A ' ' B ' ' C ' ' D.\nCALL 'S'."));
    assert_eq!(shown(lowered_at(&(first.clone() + "       END PROGRAM T.\n" + &fixed("", "78 E VALUE 1 + 2 * 3.", "DISPLAY E.").replace("PROGRAM-ID. T", "PROGRAM-ID. S")), "MF:VC-11.0")), "9 7 9 28\n7\n");
}

/// The point UDT059: with LEVEL78-PREC, AND, OR, EXCLUSIVE OR or NOT beside another operator is refused at every level where the
/// constant is used, as no page ranks them (chq1747658133654, 3vJulV6IiNNG6rwOOvyK~w); so is a constant which names it, and one with
/// an operator after the operand of NOT, which can be that of all what follows. Alone or in parentheses they are taken, and without the directive they go from left to right.
#[test]
fn level_78_logical_operators_in_normal_order_are_the_point_udt059_chq1747658133654() {
    let taken = ["6 AND 3 AND 2", "6 AND NOT 3", "4 OR 2 OR 1", "6 EXCLUSIVE OR 3 EXCLUSIVE OR 1", "(6 AND 3) + 1", "6 AND (3 + 1)", "20 + NOT 3", "(6 AND NOT 3) AND 5"];
    for options in ["", "LEVEL78-PREC"] {
        assert_eq!(constants_at("MF:VC-11.0", options, &taken), "2 4 7 4 3 4 16 4", "{options}");
    }
    let after_not = ["20 + NOT 3 + 2", "20 - NOT 3 - 2", "6 AND NOT 3 AND 5"];
    assert_eq!(constants_at("MF:VC-11.0", "", &after_not), "18 22 4");
    // The picture has a constant-expression in the parentheses (GUID-B76959B4).
    let inside = ["(NEXT + 1) * 2", "(6 AND 3) * (5 OR 2)", "1 + (6 AND NOT 3)", "((6 EXCLUSIVE OR 3) + 1) * 2", "(START OF B + 1) * 2"];
    for options in ["", "LEVEL78-PREC"] {
        let data: Vec<String> = inside.iter().enumerate().map(|(i, v)| format!("78 K{i} VALUE {v}.")).collect();
        let source = fixed(options, &format!("01 X EXTERNAL.\n    05 A PIC X(3).\n    05 B PIC X.\n{}", data.join("\n")), "DISPLAY K0 ' ' K1 ' ' K2 ' ' K3 ' ' K4.");
        assert_eq!(shown(lowered_at(&source, "MF:VC-11.0")), "10 14 5 12 8\n", "{options}");
    }
    let mixed = ["6 AND 3 + 1", "1 + 6 OR 3", "6 AND 3 OR 1", "6 EXCLUSIVE OR 3 AND 1", "1 + NOT 3 * 2", "2 * (6 AND 3 + 1)", "6 B-AND 3 AND 2"];
    let mixed: Vec<&str> = mixed.into_iter().chain(after_not).collect();
    let point = "(UDT059 unspecified.data.constant-logical-order-mf, unknown:";
    for levels in [&[][..], &["unguaranteed"], &["measured"]] {
        for value in &mixed {
            for (more, use_, name, clause) in [
                ("", "DISPLAY K.", "K", ""),
                ("78 K2 VALUE K + 1.", "DISPLAY K2.", "K2", ""),
                ("01 H PIC X(K).", "DISPLAY 'X'.", "K", "PICTURE clause of H"),
                ("01 U.\n    05 F PIC X OCCURS K TIMES.", "DISPLAY 'X'.", "K", "OCCURS clause of F"),
                ("01 V PIC 9(3) VALUE K.", "DISPLAY 'X'.", "K", "VALUE clause of V"),
            ] {
                let source = fixed("LEVEL78-PREC", &format!("78 K VALUE {value}.\n{more}"), use_);
                let errors = lowered_policy(&source, levels).map(|_| ()).unwrap_err();
                let place = format!("not supported: {name}, a level 78 constant with AND, OR, EXCLUSIVE OR or NOT beside another operator under LEVEL78-PREC");
                assert!(
                    errors.iter().any(|e| e.starts_with(&place) && e.contains(": put parentheses around the part which comes first, and around NOT with the operator before it, as in (a AND NOT b) AND c") && e.contains(clause) && e.contains(point) && e.ends_with("no level accepts it)")),
                    "{levels:?} {value} {more}: {errors:?}"
                );
            }
        }
    }
}

/// "If an intermediate result is less than zero, the result is undefined" (HRLHLHPDF40R): where only one order has one, only
/// that order refuses the constant (chq1747658133654).
#[test]
fn level_78_below_zero_in_one_order_only_chq1747658133654() {
    let in_order = |options: &str, value: &str| lowered_at(&fixed(options, &format!("78 K VALUE {value}."), "DISPLAY K."), "MF:VC-11.0").map(|p| shown(Ok(p)));
    for (value, left_to_right, normal) in [("2 - 5 + 9 * 1", None, None), ("3 - 1 * 4 + 2", Some("10\n"), None), ("10 + -2 * 3", Some("24\n"), None)] {
        for (options, expected) in [("", left_to_right), ("LEVEL78-PREC", normal)] {
            match (in_order(options, value), expected) {
                (Ok(shown), Some(expected)) => assert_eq!(shown, expected, "{options} {value}"),
                (Err(errors), None) => assert!(errors.iter().any(|e| e.contains("not supported: K")), "{errors:?}"),
                (other, _) => panic!("{options} {value}: {other:?}"),
            }
        }
    }
}

/// "a nonnumeric literal can be null-terminated (i.e. have a null byte x"00" at the end of the
/// lietral) by expressing it as: Z"string"" (lhclan of Server Express 5.1, Net Express 5.0 WS3 and
/// 6.0), so its length counts the null, which `strlen` of C does not (prenvi of Server Express 2.0
/// and 4.0 SP2), in a VALUE, a MOVE and a constant.
#[test]
fn null_terminated_literals() {
    let data = "01 S PIC X(6) VALUE z\"abc\".\n78 K VALUE LENGTH OF z\"abc\".\n78 Z1 VALUE Z'it''s'.";
    check(
        data,
        "IF S(4:1) = X\"00\" DISPLAY 'null' END-IF. DISPLAY S(1:3) ' ' K. MOVE Z1 TO S. IF S(5:1) = LOW-VALUE DISPLAY S(1:4) END-IF.",
        "null\nabc 4\nit's\n",
    );
}

/// Control literals, `C"string"` (8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0): each escape sequence of Table 1 is one
/// character. The first DISPLAY and the MOVE are the example of the page.
#[test]
fn control_literals_8kfo6_dgq24rhrnihkkfrg() {
    let example = "\nAfter \t\tnew x\u{8}line\\";
    let data = "01 X1 PIC X(32).";
    let procedure = r#"DISPLAY c"\nAfter \t\tnew x\bline\\". MOVE c"\nAfter \t\tnew x\bline\\" TO X1. DISPLAY X1. DISPLAY C'\\' "|"."#;
    check(data, procedure, &format!("{example}\n{example:<32}\n\\|\n"));
    // The codes of the table, one after the other, and both delimiters in both kinds of quotes.
    let codes = "01 T PIC X(11) VALUE C\"\\'\\\"\\\\\\0\\a\\b\\f\\n\\r\\t\\v\".\n01 U PIC X(11) VALUE c'\\'\\\"\\\\\\0\\a\\b\\f\\n\\r\\t\\v'.";
    check(codes, "IF T = X\"27225C0007080C0A0D090B\" AND U = T DISPLAY 'same' ELSE DISPLAY 'other' END-IF.", "same\n");
    // Two delimiters are one, `*>` in it is no comment, and it can be in a concatenation, after ALL and in a constant.
    check(
        "78 K VALUE c\"a\\tb\".\n78 L VALUE LENGTH OF c\"\\n\\\\ab\".\n01 A PIC X(4) VALUE ALL c\"\\\\-\".",
        "DISPLAY c\"a\"\"b\" ' ' c\"\\\"*>\\\"\" ' ' L ' ' A. IF K = 'a' & X\"09\" & c\"b\" DISPLAY 'same' END-IF.",
        "a\"b \"*>\" 4 \\-\\-\nsame\n",
    );
    // In an ordinary literal a backslash is itself.
    check("", "DISPLAY \"a\\\" 'b\\n'.", "a\\b\\n\n");
}

/// "The escape sequences are case sensitive", and only those of the table are there (8kfo6_Dgq24rHRNIhKKfRg).
#[test]
fn control_literals_refused_8kfo6_dgq24rhrnihkkfrg() {
    for (literal, why) in [
        ("c\"a\\N\"", "\\N is no escape sequence"),
        ("c\"\\x41\"", "\\x is no escape sequence"),
        ("C'\\1'", "\\1 is no escape sequence"),
    ] {
        refused("", &format!("DISPLAY 'started'. DISPLAY {literal}."), why);
        refused(&format!("01 X PIC X(9) VALUE {literal}."), "DISPLAY X.", why);
    }
    // The codes on the page are those of ASCII: the point UDT062. No level accepts them.
    for levels in [&[][..], &["unguaranteed"], &["measured"], &["UDT062=unguaranteed"]] {
        for (options, literal, point) in [
            ("CHARSET\"EBCDIC\"", "c\"a\\n\"", "the control literal c\"a\\n\" with CHARSET\"EBCDIC\" (UDT062 unspecified.data.control-literal-ebcdic-mf, unknown:"),
        ] {
            let errors = lowered_policy(&fixed(options, "", &format!("    DISPLAY {literal}")), levels).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.starts_with(&format!("not supported: {point}")) && e.contains("8kfo6_Dgq24rHRNIhKKfRg") && e.ends_with("no level accepts it)")), "{levels:?}: {errors:?}");
        }
    }
    assert_eq!(shown(lowered_as(&fixed("CHARSET\"EBCDIC\"", "", "    DISPLAY c\"ab\""), SourceFormat::FIXED, None)), "ab\n");
}

/// "Nonnumeric literal has length of zero. One SPACE assumed" (message 1010, emsynt of Server Express 4.0 SP2; COBCH1010), "the literal is
/// converted to a single character space" (COBCH1178, son1742953227627 of Visual COBOL 12.0). A control literal is an alphanumeric literal
/// as well. For the other dialects it is refused.
#[test]
fn literals_without_a_character_son1742953227627() {
    check(
        r#"01 X PIC X(3) VALUE "".
01 V PIC X(3) VALUE ALL "".
01 T PIC X(5) VALUE "abcab".
78 K VALUE LENGTH OF "".
78 L VALUE LENGTH OF c"".
78 M VALUE "a" & "" & "b".
"#,
        r#"DISPLAY "[" "" "|" c"" "|" '' "|" X "|" V "|" M "]"
MOVE "" TO T(2:1) DISPLAY "[" T "]"
MOVE c"" TO X IF X = "" AND X = SPACES DISPLAY "same" END-IF
MOVE "abcab" TO T INSPECT T REPLACING ALL "b" BY "" DISPLAY "[" T "]"
MOVE SPACES TO T STRING "x" "" "y" DELIMITED BY SIZE INTO T DISPLAY "[" T "]"
DISPLAY K L.
"#,
        "[ | | |   |   |a b]\n[a cab]\nsame\n[a ca ]\n[x y  ]\n11\n",
    );
    for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
        let errors = refused_by(dialect, &fixed("", "", "    DISPLAY \"started\"\n    DISPLAY \"\""));
        assert!(errors.iter().any(|e| e.contains("the literal \"\"")), "{errors:?}");
    }
}

/// "The number of hexadecimal digits may be odd", with the box MF (HRLHLHCLANU014F001 of Enterprise Developer 2.1; lrclan
/// from Object COBOL 4.1 on): one zero is taken before them (message 1080, emsynt of Server Express 4.0 SP2). A concatenation
/// with x"0" ends a string for C (prcblr of Object COBOL 4.1).
#[test]
fn odd_hexadecimal_literals_hrlhlhclanu014f001() {
    let data = "01 X PIC XX VALUE x\"142\".\n01 F PIC X(4).\n78 K VALUE LENGTH OF x\"0\".\n78 M VALUE X'5'.\n78 S VALUE LENGTH OF x\"14142\".";
    check(
        data,
        "IF X = X\"0142\" DISPLAY 'value' END-IF. MOVE \"bmp\" & x\"0\" TO F. IF F(4:1) = LOW-VALUE DISPLAY 'null' END-IF. \
         IF M = X\"05\" DISPLAY 'constant' END-IF. DISPLAY K ' ' S. MOVE ALL x\"0\" TO F. IF F = LOW-VALUES DISPLAY 'all' END-IF.",
        "value\nnull\nconstant\n1 3\nall\n",
    );
    refused("", "DISPLAY X\"0G\".", "X\"0G\" is not a hexadecimal literal");
    refused("", "DISPLAY X\"\".", "X\"\" is not a hexadecimal literal");
    // A numeric one has an even number of them (HRLHLHCLANU014F002).
    refused("01 N PIC 9(4).", "MOVE H\"123\" TO N.", "H\"123\" is no hexadecimal numeric literal");
}

/// With DIALECT"ACU" "the low-order 4 bits of the last character are treated as zeros" (iCfMDn2pcNIdSX2dqfx_6w of
/// ACUCOBOL-GT 9.2.5; BKRFRFSTRCRF2.1.2.2 of Enterprise Developer 10.0).
#[test]
fn odd_hexadecimal_literals_with_acu_bkrfrfstrcrf2_1_2_2() {
    let source = fixed("DIALECT\"ACU\" DISPLAY\"CONSOLE\"", "01 X PIC XX.", "    MOVE X\"414\" TO X\n    DISPLAY X\n    MOVE h'425' TO X\n    DISPLAY X");
    assert_eq!(shown(lowered_as(&source, SourceFormat::FIXED, None)), "A@\nBP\n");
}

/// `if t-status < > 0`, with a space, in the examples of FS_STATUS (fhfsha of Object COBOL 4.1.20): as `<>`.
#[test]
fn not_equal_with_a_space_fhfsha() {
    let data = "01 T-STATUS PIC 9(4) VALUE 5.\n01 N PIC 9 VALUE 0.";
    check(
        data,
        "if t-status < > 0 DISPLAY 'failed' end-if. if t-status < > 5 DISPLAY 'wrong' end-if. IF 1 = 2 OR T-STATUS IS < > 4 AND < > 6 DISPLAY 'both' END-IF. \
         PERFORM UNTIL N < > 0 ADD 1 TO N END-PERFORM. DISPLAY N. EVALUATE TRUE WHEN N < > 1 DISPLAY 'wrong' WHEN N < 2 DISPLAY 'less' END-EVALUATE.",
        "failed\nboth\n1\nless\n",
    );
}

/// `o"52"`, "octal", is only on the pages which compare managed COBOL with C# and Java (Nskd_n6eAYpo1iRdMHiGag of Visual
/// COBOL 12.0, GUID-B2EFD991 of Enterprise Developer 2.1), and not on the page of numeric literals (HRLHLHCLANU014F002).
#[test]
fn octal_literals_refused_nskd_n6eaypo1irdmhigag() {
    for (data, procedure) in [("01 O1 BINARY-CHAR UNSIGNED VALUE o\"52\".", "DISPLAY O1."), ("01 N PIC 99.", "DISPLAY 'started'. MOVE O'52' TO N.")] {
        refused(data, procedure, "not supported: the octal literal");
        // The point UDT064, which no level accepts.
        for levels in [&[][..], &["unguaranteed"], &["measured"], &["UDT064=unguaranteed"]] {
            let errors = lowered_policy(&fixed("", data, procedure), levels).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("(UDT064 unspecified.data.octal-literal-mf, unknown:") && e.contains("Nskd_n6eAYpo1iRdMHiGag") && e.ends_with("no level accepts it)")), "{levels:?}: {errors:?}");
        }
    }
    // The number which the pages give next to it, and a word O is still a name.
    check("01 O PIC 99.", "MOVE h\"2a\" TO O. DISPLAY O.", "42\n");
}

/// The example of docs/using/literals.md, the same in the three languages: a data item O right before a literal is read as the
/// octal literal of Nskd_n6eAYpo1iRdMHiGag and refused, and with a space between them the program runs.
#[test]
fn item_o_before_a_literal_is_told_in_the_guide_nskd_n6eaypo1irdmhigag() {
    for guide in [include_str!("../../../docs/using/literals.md"), include_str!("../../../docs/zh/using/literals.md"), include_str!("../../../docs/ja/using/literals.md")] {
        // A checkout on Windows can have CR LF.
        let guide = guide.replace("\r\n", "\n");
        let program = guide.split("```cobol\n").nth(1).unwrap().split("```").next().unwrap();
        let why = lowered_policy(program, &[]).map(|_| ()).unwrap_err();
        assert!(why.iter().any(|e| e.starts_with("not supported: the octal literal O\"52\"") && e.contains("(UDT064 ")) && guide.contains("`UDT064`"), "{why:?}");
        let remedy = guide.split("```cobol\n").nth(2).unwrap().split("```").next().unwrap();
        let right = program.replace("           DISPLAY O\"52\"\n", remedy);
        assert_ne!(right, program);
        assert_eq!(shown(lowered_policy(&right, &[])), "252\n");
    }
}

/// HRLHLHPDF40R and the example HRLHLHEXAM0B: NEXT is the offset of the byte after the entry
/// before it, after the first element of a table, and where the first item of a group starts;
/// START OF is the offset of the item. For the LINKAGE SECTION and EXTERNAL records they count
/// from the start of the level 01 item. Elsewhere from the start of the DATA DIVISION, and where
/// its records are is not told, so those are the point UDT047.
#[test]
fn constants_with_offsets() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                  01 W PIC X(5).\n78 W1 VALUE NEXT.\n78 W2 VALUE START OF W.\n\
                  LINKAGE SECTION.\n01 L.\n 05 A PIC X(3).\n 78 N1 VALUE NEXT.\n 05 T OCCURS 4.\n 78 N2 VALUE NEXT.\n\
                  \x20 10 E PIC XX.\n 78 N3 VALUE NEXT.\n 05 Z PIC X.\n78 S1 VALUE START OF Z + 1.\n78 S2 VALUE START OF L.\n\
                  PROCEDURE DIVISION.\n";
    let run = |procedure: &str| lowered_source(&format!("{source}{procedure}\n")).map(|p| shown(Ok(p)));
    assert_eq!(run("DISPLAY N1 ' ' N2 ' ' N3 ' ' S1 ' ' S2.").unwrap(), "3 3 5 12 0\n");
    for name in ["W1", "W2"] {
        let e = run(&format!("DISPLAY {name}.")).unwrap_err();
        assert!(e.iter().any(|e| e.contains(&format!("not supported: {name}, a level 78 constant with NEXT or START OF"))), "{e:?}");
    }
}

/// A level 78 constant is used only when its value is known. Those of other
/// expressions, and BINARY with its number of bytes, are not yet supported, and
/// must not be taken for something else.
#[test]
fn not_yet_supported() {
    // Below zero the value is not defined.
    let data = "78 K1 VALUE 2 - 5 + 4.\n78 K2 VALUE NEXT + 1.\n78 K3 VALUE 1 / 0.";
    refused(data, "DISPLAY K1.", "not supported: K1");
    refused(data, "DISPLAY K2.", "not supported: K2");
    refused(data, "DISPLAY K3.", "not supported: K3");
    refused("01 N PIC 9(5) COMP(2).", "MOVE 1 TO N.", "not supported: N has USAGE COMP(2), with fewer bytes than its picture needs");
}

/// HRLHLHPDF40R of Visual COBOL 5.0 to 11.0: DATE-COMPILED in a constant is "an integer value representing the
/// date the compilation started, in the format YYYYMMDD". The compilation is the analysis, so it is the date of this
/// computer then; it is a number as any other in an expression.
#[test]
fn date_compiled_in_a_constant_hrlhlhpdf40r() {
    // SOURCE_DATE_EPOCH fixes the date, as for reproducible builds: 1735084800 is 2024-12-25 00:00 in UTC.
    std::env::set_var("SOURCE_DATE_EPOCH", "1735084800");
    let data = "78 D VALUE DATE-COMPILED.\n78 Y VALUE DATE-COMPILED / 10000.\n01 N PIC 9(8).";
    let (programs, read) = cobaltite_core::inputs::recorded(|| lowered(data, "MOVE D TO N DISPLAY N ' ' Y."));
    assert_eq!(shown(programs), "20241225 2024\n");
    // The analysis says that it read the date, so that the index cache keys the unit by it; without DATE-COMPILED not.
    assert!(read.variables.contains("SOURCE_DATE_EPOCH"), "{:?}", read.variables);
    assert!(read.variables.contains("DATE-COMPILED=20241225"), "the date used: {:?}", read.variables);
    let (_, read) = cobaltite_core::inputs::recorded(|| lowered("78 D VALUE 7.\n01 N PIC 9(8).", "MOVE D TO N DISPLAY N."));
    assert!(!read.variables.contains("SOURCE_DATE_EPOCH"), "{:?}", read.variables);
    // A SOURCE_DATE_EPOCH which is not a number is told, not taken for today.
    std::env::set_var("SOURCE_DATE_EPOCH", "tomorrow");
    let errors = lowered(data, "DISPLAY D.").map(|_| ()).unwrap_err();
    std::env::set_var("SOURCE_DATE_EPOCH", "1735084800");
    let told = "SOURCE_DATE_EPOCH is \"tomorrow\", not a number of seconds since 1970-01-01 00:00 UTC, so DATE-COMPILED has no date for the constant D (HRLHLHPDF40R)";
    assert!(errors.iter().any(|e| e == told), "{errors:?}");
}

/// HRLHLHPDF40R: LENGTH OF and SIZE OF an item in a constant are "the size of the storage allocated for" it. Such a
/// constant is worked out where a PICTURE after it needs it, from the items described before, as `PIC X(L)`, also
/// inside a group, of an item of it which is complete.
#[test]
fn length_of_an_item_in_a_picture_hrlhlhpdf40r() {
    let data = "01 G.\n 05 A PIC X(3).\n 05 B PIC 9(4) COMP.\n01 G9 PIC X.\n78 L VALUE LENGTH OF G.\n78 L2 VALUE SIZE OF A * 2.\n\
                01 H PIC X(L).\n01 K PIC X(L2).\n01 R.\n 05 C PIC X(2).\n 78 LC VALUE LENGTH OF C + 1.\n 05 D PIC X(LC).";
    check(data, "DISPLAY LENGTH OF H ' ' LENGTH OF K ' ' LENGTH OF D ' ' L ' ' LC.", "000000005 000000006 000000003 5 3\n");
}

/// HRERRHSERRN6 (message COBCH1113 of Enterprise Developer 2.3 and 11.0): an ELSE or WHEN OTHER without
/// statements is taken as CONTINUE, before END-IF, END-EVALUATE or the period. HRLHLHPDF60A of 2.3 Update 2
/// and 11.0: "THEN may be used instead of THAN", which the compiler names (COBCH0676, HRERRHSERRHC).
#[test]
fn empty_else_and_when_other_and_then_for_than_hrerrhserrn6_hrlhlhpdf60a() {
    let data = "01 A PIC 9 VALUE 2.";
    check(data, "IF A = 1 DISPLAY 'ONE' ELSE END-IF DISPLAY 'AFTER'.", "AFTER\n");
    check(data, "IF A = 2 DISPLAY 'TWO' ELSE.\nDISPLAY 'AFTER'.", "TWO\nAFTER\n");
    check(data, "IF A = 1 DISPLAY 'ONE' ELSE.\nDISPLAY 'AFTER'.", "AFTER\n");
    check(data, "EVALUATE A WHEN 1 DISPLAY 'ONE' WHEN OTHER END-EVALUATE DISPLAY 'AFTER'.", "AFTER\n");
    check(data, "EVALUATE A WHEN 2 DISPLAY 'TWO' WHEN OTHER.\nDISPLAY 'AFTER'.", "TWO\nAFTER\n");
    check(data, "IF A GREATER THEN 1 DISPLAY 'G' END-IF IF A LESS THEN 3 DISPLAY 'L' END-IF IF A LESS THEN 2 DISPLAY 'X' END-IF.", "G\nL\n");
}

/// HRLHLHEDBC0N, HRLHLHEDBC0O: with USAGE NCHAR or JAPANESE, N, B, / and 0 are
/// characters of two bytes, and SYNCHRONIZED is ignored. Without the directive NCHAR the
/// items themselves are refused, as it turns these extensions on (HRLHLHEDBC01, HRCDRHCDIR4J);
/// with it they run, see `nchar2_usage_nchar_hrlhlhedbc0o` in `micro_focus_dbcs.rs`.
#[test]
fn nchar_items() {
    let data = "01 G.\n 05 A PIC X VALUE 'A'.\n 05 N PIC N(3) USAGE NCHAR SYNC.\n 05 J PIC N/N USAGE JAPANESE.\n\
                05 B PIC X VALUE 'B'.\n01 H PIC X(3) VALUE 'xyz'.";
    check(data, "DISPLAY LENGTH OF G. MOVE H TO G. DISPLAY G.", "000000014\nxyz           \n");
    refused(data, "MOVE N TO H.", "not supported: N has USAGE NCHAR, of the Micro Focus extensions for DBCS, which the directive NCHAR or JAPANESE turns on (HRLHLHEDBC01, HRCDRHCDIR4J)");
    refused(data, "MOVE 'A' TO J.", "not supported: J has USAGE JAPANESE");
    // THREAD-POINTER holds a thread handle, a cblt-pointer of the library routines (mtcblr of Server
    // Express 2.2, BKMTMTWRITS014 of Visual COBOL 8.0): 4 bytes, as an address.
    check("01 G.\n 05 T USAGE THREAD-POINTER.\n 05 X PIC X.", "DISPLAY LENGTH OF G.", "000000005\n");
    // No manual tells the size of EVENT-POINTER, nor of FUNCTION-POINTER, which is only in an example
    // of JSON GENERATE which redefines a PIC S9(9) COMP-5 with one (GUID-7D25F3CC).
    // Nor of MONITOR-POINTER, MUTEX-POINTER and SEMAPHORE-POINTER, which no example passes to a library
    // routine (mtsync of Server Express 2.2; searched on the web too, 2026-12-17). Searched again on
    // 2026-12-18: the pages of the synchronization primitives (BKMTMTSYNCS007 to S011) and of their
    // routines (HRCLRHCALL36, 38, 46 and 48, whose handles are USAGE POINTER) give no size; nor do the
    // pages on pointers in 64-bit programs (HHMXCHMIXL16 and GUID-8A3FBCAA of 5.0, 8.0 and 11.0), which
    // give only that of POINTER and PROCEDURE-POINTER, nor the Language Reference of 12.0 (MOVE,
    // HRLHLHPDFA02; SET, HRLHLHPDFC03). So they are refused in every version.
    refused("01 E USAGE EVENT-POINTER.", "DISPLAY 'A'.", "do not tell the size of USAGE EVENT-POINTER");
    refused("01 M USAGE MONITOR-POINTER.", "DISPLAY 'A'.", "do not tell the size of USAGE MONITOR-POINTER");
    refused("01 X USAGE MUTEX-POINTER.", "DISPLAY 'A'.", "the length of X is not known: the rules of MF do not tell the size of USAGE MUTEX-POINTER");
    refused("01 S USAGE SEMAPHORE-POINTER.", "DISPLAY 'A'.", "do not tell the size of USAGE SEMAPHORE-POINTER");
    refused("01 F USAGE FUNCTION-POINTER.", "DISPLAY 'A'.", "do not tell the size of USAGE FUNCTION-POINTER");
    let fixed = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 X USAGE MUTEX-POINTER.\n       PROCEDURE DIVISION.\n           DISPLAY 'A'.\n";
    for syntax in ["MF:VC-2.2-U1", "MF:VC-2.3", "MF:VC-11.0", "MF:VC-12.0"] {
        let errors = lowered_at(fixed, syntax).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("the length of X is not known")), "{syntax}: {errors:?}");
    }
}

/// HRLHLHPDF40Q: BINARY (n) takes n bytes, and those of a group are for its
/// binary items which do not give theirs. Where the bytes hold every value of the picture it
/// is a binary item as any other; no page tells what happens to a number which does not fit.
#[test]
fn binary_with_bytes() {
    let data = "01 G USAGE COMP(2).\n 05 A PIC 9(9).\n 05 B PIC 9 COMP.\n 05 C PIC 9(4) BINARY(3).\n 05 D PIC X(5) DISPLAY.";
    check(data, "DISPLAY LENGTH OF G.", "000000012\n");
    let data = "01 C PIC S9(4) BINARY(3).\n01 X REDEFINES C PIC X(3).\n01 N PIC 9(2) COMP-5(4).\n01 E PIC -9(4).";
    check(data, "MOVE -1234 TO C ADD 1 TO C MOVE C TO E DISPLAY E.", "-1233\n");
    // Big-endian, as BINARY is, in its three bytes.
    check(data, "MOVE 258 TO C IF X = X'000102' DISPLAY 'BE' END-IF.", "BE\n");
    check(data, "MOVE 42 TO N MOVE N TO E DISPLAY E.", " 0042\n");
    // TRUNC"ANSI": the digits of the picture.
    check(data, "MOVE 12345 TO C MOVE C TO E DISPLAY E.", " 2345\n");
    refused("01 N PIC 9(3) BINARY(1).", "MOVE 1 TO N.", "the manual does not tell what happens to numbers which do not fit");
}

/// BINARY (16) and COMP-5 (16) without a sign (HRLHLHPDF40Q) have numbers up to 2 ** 128 - 1, "the largest binary number for
/// which the allocated storage has space" (HRLHLHCLANU943). One of 2 ** 127 or more is stored, but refused where it is read,
/// also with ON SIZE ERROR: it was a negative number (T0655).
#[test]
fn sixteen_bytes_without_a_sign_hrlhlhpdf40q() {
    let data = "01 N PIC 9(4) BINARY(16).\n01 NX REDEFINES N PIC X(16).\n01 C PIC 9(9) COMP-5(16) VALUE 0.\n01 CX REDEFINES C PIC X(16).\n\
                01 S PIC S9(4) BINARY(16).\n01 SX REDEFINES S PIC X(16).\n01 W PIC 9(38) VALUE 99999999999999999999999999999999999999.\n\
                01 X PIC X(40).\n01 E PIC -9(4).\n01 T.\n 05 O PIC X OCCURS 3.";
    check(data, "MOVE HIGH-VALUES TO NX SX MOVE X'7F' TO NX(1:1) IF N > W DISPLAY 'LARGE' END-IF MOVE S TO E DISPLAY E.", "LARGE\n-0001\n");
    // Stored as the complement of two, and as the sum of the two, 2 * 10 ** 38 - 2, whose highest byte is 150.
    check(data, "MOVE -1 TO C IF CX = HIGH-VALUES DISPLAY 'ALL' END-IF.", "ALL\n");
    check(data, "COMPUTE C = W + W IF CX(1:1) = X'96' OR CX(16:1) = X'96' DISPLAY 'SUM' END-IF.", "SUM\n");
    let statements = [
        "DISPLAY N",
        "MOVE N TO E",
        "MOVE N TO X",
        "IF N > 0 DISPLAY 'POS' ELSE DISPLAY 'NEG' END-IF",
        "ADD 1 TO N",
        "COMPUTE E = N / 10 ON SIZE ERROR DISPLAY 'SE' END-COMPUTE",
        "MOVE -1 TO C MOVE C TO E",
        "COMPUTE C = W + W DISPLAY C",
        "MOVE FUNCTION MAX(N 1) TO E",
        "DISPLAY O(N)",
    ];
    for s in statements {
        let out = shown(lowered(data, &format!("MOVE HIGH-VALUES TO NX DISPLAY 'BEFORE' {s} DISPLAY 'AFTER'.")));
        assert!(out.starts_with("BEFORE\n") && out.contains(cobaltite_runtime::HIGHEST_BIT) && out.lines().count() == 2, "{s}: {out}");
    }
    // A CALL only passes the bytes, and SORT reads its keys.
    let called = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 C PIC 9(9) COMP-5(16) VALUE 0.\n\
                  PROCEDURE DIVISION.\nMOVE -1 TO C CALL 'S' USING C DISPLAY 'BACK' DISPLAY C STOP RUN.\nEND PROGRAM T.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC X(16).\nPROCEDURE DIVISION USING P.\n\
                  IF P = HIGH-VALUES DISPLAY 'ALL' END-IF GOBACK.\nEND PROGRAM S.\n";
    let out = shown(lowered_source(called));
    assert!(out.starts_with("ALL\nBACK\n") && out.contains(cobaltite_runtime::HIGHEST_BIT) && out.lines().count() == 3, "{out}");
    let sorted = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT W ASSIGN TO 'W'.\n\
                  DATA DIVISION.\nFILE SECTION.\nSD W.\n01 WR.\n 05 WK PIC 9(9) COMP-5(16).\nPROCEDURE DIVISION.\nMAIN-LINE.\n\
                  SORT W ASCENDING WK INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE. STOP RUN.\n\
                  GIVE.\nMOVE -1 TO WK. RELEASE WR. MOVE 1 TO WK. RELEASE WR. DISPLAY 'GIVEN'.\n\
                  TAKE.\nDISPLAY 'NOT'. RETURN W AT END DISPLAY 'END' END-RETURN.\n";
    let out = shown(lowered_source(sorted));
    assert!(out.starts_with("GIVEN\n") && out.contains(cobaltite_runtime::HIGHEST_BIT) && out.lines().count() == 2, "{out}");
    // Such an item gets neither to INSPECT, which takes USAGE DISPLAY, nor BY VALUE, where it has more bytes than the
    // system area (HRLHLHPDF804).
    refused(data, "INSPECT C REPLACING ALL '1' BY '2'.", "C has to be an integer with USAGE DISPLAY here");
    refused(data, "CALL 'S' USING BY VALUE C.", "C cannot be passed BY VALUE, as it has more than 4 bytes");
}

/// COMP, COMP-5 and COMP-X of 19 to 38 digits, and X(9) to X(16) of COMP-5 and COMP-X (HRLHLHCLANU935, HRLHLHPDF40Q of 4.0 on;
/// HRLHLHCLANU943: "either thirty-eight 9s or sixteen x's"): COMP-X and COMP have the highest byte first, COMP-5 the lowest.
/// COMP is cut to its PICTURE; COMP-5 and COMP-X hold what their bytes hold, and the 9s only decide ON SIZE ERROR.
#[test]
fn binaries_of_19_to_38_digits_hrlhlhclanu935_hrlhlhclanu943() {
    let data = "01 A PIC 9(38) COMP-X VALUE 0.\n01 AX REDEFINES A PIC X(16).\n01 B PIC 9(20) COMP-5 VALUE 0.\n01 BX REDEFINES B PIC X(9).\n\
                01 C PIC S9(21) COMP VALUE 0.\n01 CX REDEFINES C PIC X(9).\n01 D PIC X(9) COMP-X.\n01 DX REDEFINES D PIC X(9).\n\
                01 F PIC S9(38) COMP-5 VALUE -99999999999999999999999999999999999999.\n01 G PIC X(9) COMP-5 VALUE 4722366482869645213695.\n\
                01 S PIC S9(19)V99 COMP-5 VALUE 0.\n01 W PIC 9(38) VALUE 12345678901234567890123456789012345678.\n01 N PIC 9(38).";
    check(data, "MOVE W TO A MOVE A TO N DISPLAY N.", "12345678901234567890123456789012345678\n");
    check(data, "MOVE W TO A ADD 1 TO A MOVE A TO N DISPLAY N.", "12345678901234567890123456789012345679\n");
    check(data, "MOVE 258 TO A B C IF AX(15:2) = X'0102' AND BX(1:2) = X'0201' AND CX(8:2) = X'0102' DISPLAY 'ORDER' END-IF.", "ORDER\n");
    // DISPLAY has one digit more than the PICTURE for COMP-5, and for X(9) than the 21 digits which it is the same as.
    check(data, "MOVE 258 TO B DISPLAY B DISPLAY F DISPLAY G.", "000000000000000000258\n-099999999999999999999999999999999999999\n4722366482869645213695\n");
    check(data, "MOVE 258 TO A DISPLAY A.", "000000000000000000000000000000000000258\n");
    // The bytes and the 9s.
    check(data, "MOVE 99999999999999999999 TO B ADD 1 TO B MOVE B TO N DISPLAY N.", "00000000000000000100000000000000000000\n");
    check(data, "MOVE 99999999999999999999 TO B ADD 1 TO B ON SIZE ERROR DISPLAY 'SE' END-ADD MOVE B TO N DISPLAY N.", "SE\n00000000000000000099999999999999999999\n");
    check(data, "MOVE 99999999999999999999999999999999999999 TO A ADD 1 TO A ON SIZE ERROR DISPLAY 'SE' END-ADD.", "SE\n");
    check(data, "MOVE HIGH-VALUES TO DX MOVE D TO N DISPLAY N.", "00000000000000004722366482869645213695\n");
    check(data, "MOVE 1234567890123456789012 TO C MOVE C TO N DISPLAY N.", "00000000000000000234567890123456789012\n");
    check(data, "COMPUTE S = 12345678901234567.89 * -100 COMPUTE N = S * -1 DISPLAY N.", "00000000000000000001234567890123456789\n");
    // NOTRUNC (HRCDRHCDIR73) keeps what the 9 bytes hold.
    let notrunc = "    MOVE 1234567890123456789012 TO C\n    MOVE C TO N\n    DISPLAY N";
    let numbers = "01 C PIC S9(21) COMP.\n01 N PIC 9(38).";
    assert_eq!(shown(lowered_at(&fixed("NOTRUNC", numbers, notrunc), "MF:VC-11.0")), "00000000000000001234567890123456789012\n");
    // A VALUE is limited by the bytes; 2 ** 127 and more has no room for its 39 digits, and is refused where it is read (T0655).
    refused("01 X PIC X(9) COMP-5 VALUE 4722366482869645213696.", "GOBACK.", "the VALUE does not fit the 9 bytes of the COMP-5 or COMP-X item (HRLHLHCLANU943)");
    let sixteen = "01 X PIC X(16) COMP-X.\n01 XX REDEFINES X PIC X(16).\n01 Y PIC 9(37) COMP-5.\n01 YX REDEFINES Y PIC X(16).\n01 N PIC 9(38).";
    for item in ["X", "Y"] {
        let out = shown(lowered(sixteen, &format!("MOVE HIGH-VALUES TO XX YX DISPLAY 'BEFORE' MOVE {item} TO N DISPLAY 'AFTER'.")));
        assert!(out.starts_with("BEFORE\n") && out.contains(cobaltite_runtime::HIGHEST_BIT) && out.lines().count() == 2, "{item}: {out}");
        check(sixteen, &format!("MOVE 7 TO {item} ADD 1 TO {item} MOVE {item} TO N DISPLAY N."), "00000000000000000000000000000000000008\n");
    }
    refused(data, "CALL 'S' USING BY VALUE B.", "B cannot be passed BY VALUE, as it has more than 4 bytes");
    // Up to 2.2 Update 1 they need INTLEVEL"4"; at 2.3 Update 2 they run.
    let source = fixed("", "01 B PIC 9(20) COMP-5.", "    MOVE 1 TO B\n    DISPLAY B");
    let errors = lowered_at(&source, "MF:VC-2.1").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("need INTLEVEL\"4\"")), "{errors:?}");
    assert_eq!(shown(lowered_at(&source, "MF:VC-2.3-U2")), "000000000000000000001\n");
}

/// `source` in fixed format for another dialect.
fn lowered_by(dialect: Dialect, source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(dialect));
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn refused_by(dialect: Dialect, source: &str) -> Vec<String> {
    lowered_by(dialect, source).map(|_| ()).unwrap_err()
}

/// `run.fractional-position`: a start or length with decimals is cut in fixed point and rounded in floating point
/// (HRLHLHCLANU045F005). ISO 1985 demands an integer (X3.23-1985, IV-23, general rule 4), and cobc 3.2 cuts each.
#[test]
fn positions_with_decimals_hrlhlhclanu045f005() {
    let source = fixed("", "01 A PIC X(6) VALUE 'ABCDEF'.\n01 N PIC 9V9 VALUE 2.6.\n01 F COMP-2.", "MOVE N TO F.\nDISPLAY A(N:1).\nDISPLAY A(1:N).");
    assert_eq!(shown(lowered_policy(&source, &[])), "B\nAB\n");
    assert_eq!(shown(lowered_policy(&source.replace("(N:1)", "(F:1)").replace("(1:N)", "(1:F)"), &[])), "C\nABC\n");
    let floating = source.replace("(N:1)", "(F:1)").replace("(1:N)", "(1:F)");
    assert_eq!(shown(lowered_by(Dialect::GnuCobol, &source)), "B\nAB\n");
    assert_eq!(shown(lowered_by(Dialect::GnuCobol, &floating)), "B\nAB\n");
    let standard = Dialect::Iso1985;
    for source in [&source, &floating] {
        assert!(shown(lowered_by(standard, source)).contains("is 2.6, and has to be an integer (ANSI X3.23-1985, IV-23, general rule 4)"));
    }
}

/// `run.unstring`: a piece goes into a number of any USAGE (HRLHLHPDFC0B), and a function which gives characters can be taken
/// apart (HRLHLHPDF792); IBM takes the function and refuses the number (SC27-8713-03, pp. 498, 466), and cobc 3.2 takes both.
#[test]
fn unstring_into_any_usage_hrlhlhpdfc0b_hrlhlhpdf792() {
    let data = "01 S PIC X(5) VALUE 'ab,12'.\n01 A PIC X(2).\n01 N PIC 9(3) COMP-3.\n01 D PIC 9(3).";
    let number = fixed("", data, "UNSTRING S DELIMITED BY ',' INTO A N.\nMOVE N TO D.\nDISPLAY A D.");
    let function = fixed("", data, "UNSTRING FUNCTION UPPER-CASE(S) DELIMITED BY ',' INTO A D.\nDISPLAY A D.");
    assert_eq!(shown(lowered_policy(&number, &[])), "ab012\n");
    assert_eq!(shown(lowered_policy(&function, &[])), "AB012\n");
    assert_eq!(refused_by(Dialect::Ibm, &number), ["N has to have USAGE DISPLAY here"]);
    assert_eq!(shown(lowered_by(Dialect::Ibm, &function)), "AB012\n");
    assert_eq!(shown(lowered_by(Dialect::GnuCobol, &number)), "ab012\n");
    assert_eq!(shown(lowered_by(Dialect::GnuCobol, &function)), "AB012\n");
}

/// `run.numval-comma`: with DECIMAL-POINT IS COMMA the comma is the point (HRLHLHPDF710, HRLHLHPDF711, GUID-5166B535), for
/// IBM (SC27-8713-03, pp. 605, 608, 609) and cobc 3.2 too; RM/COBOL has no functions.
#[test]
fn numval_with_decimal_comma_hrlhlhpdf710_hrlhlhpdf711_guid_5166b535() {
    let source = |call: &str| fixed("", "01 D PIC 9(4)V9.", &format!("COMPUTE D = FUNCTION {call}.\nDISPLAY D."))
        .replacen("DATA DIVISION.", "ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\n       DATA DIVISION.", 1);
    for (call, expected) in [("NUMVAL('1,5')", "00015"), ("NUMVAL-C('1.234,5')", "12345"), ("NUMVAL-F('1,5E+1')", "00150")] {
        assert_eq!(shown(lowered_policy(&source(call), &[])).trim_end(), expected, "{call}");
        for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
            // cobc 3.2 shows the comma, which Micro Focus and IBM do not.
            let shows = if dialect == Dialect::GnuCobol { format!("{},{}", &expected[..4], &expected[4..]) } else { expected.to_string() };
            assert_eq!(shown(lowered_by(dialect, &source(call))).trim_end(), shows, "{dialect:?} {call}");
        }
        assert!(!refused_by(Dialect::Rm, &source(call)).is_empty(), "{call}");
    }
}

/// `run.string-operands`: operands which the pages forbid are errors of the check (HRLHLHPDFC07, HRLHLHPDFC0B, HRLHLHPDF71A). A group
/// as the target of STRING is one for Micro Focus alone (SC27-8713-03, pp. 459, 467, 627), and cobc 3.2 takes all.
#[test]
fn string_operands_hrlhlhpdfc07_hrlhlhpdfc0b_hrlhlhpdf71a() {
    let data = "01 G.\n 02 A PIC X(2).\n01 S PIC X(4) VALUE 'ABCD'.\n01 N PIC 9(3).";
    for (procedure, id, ibm) in [("STRING S DELIMITED BY SIZE INTO G.", "check.string.receiver", 0), ("UNSTRING S INTO A COUNT IN N.", "check.string.delimited", 1),
        ("DISPLAY FUNCTION REVERSE(N).", "check.string.argument", 1)] {
        let source = fixed("", data, procedure);
        for (dialect, count) in [(Dialect::MicroFocus, 1), (Dialect::Ibm, ibm), (Dialect::GnuCobol, 0)] {
            let results = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&source);
            let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(dialect));
            assert_eq!(model.programs[0].issues.iter().filter(|i| i.id == id).count(), count, "{dialect:?} {procedure}");
        }
    }
}

/// The point UAR019 (HRLHLHPDFC0B): UNSTRING without DELIMITED BY into a number whose USAGE is not DISPLAY is refused at every
/// level, as no page tells how many characters it takes; with DELIMITED BY, and into a number of USAGE DISPLAY, it runs.
#[test]
fn unstring_without_delimited_by_into_comp_3_uar019_hrlhlhpdfc0b() {
    for usage in ["COMP-3", "COMP", "COMP-5"] {
        let data = format!("01 S PIC X(5) VALUE '12345'.\n01 N PIC 9(5) {usage}.\n01 D PIC 9(3).");
        for levels in [&[][..], &["unguaranteed"], &["measured"]] {
            let errors = lowered_policy(&fixed("", &data, "UNSTRING S INTO N."), levels).map(|_| ()).unwrap_err();
            let point = "(UAR019 unspecified.arithmetic.unstring-size-of-number-mf, unknown:";
            assert!(errors.iter().any(|e| e.starts_with("not supported: UNSTRING into N without DELIMITED BY") && e.contains(point) && e.ends_with("no level accepts it)")), "{levels:?}: {errors:?}");
        }
        assert_eq!(shown(lowered_policy(&fixed("", &data, "UNSTRING S DELIMITED BY ',' INTO N.\nMOVE N TO D.\nDISPLAY D.\nUNSTRING S INTO D.\nDISPLAY D."), &[])), "345\n123\n", "{usage}");
    }
}

/// The point UDT046 (HRLHLHPDF40Q): BINARY (n) with fewer bytes than its picture needs is refused at every level, as
/// no page tells what a number which does not fit becomes and no value is recorded; the refusal names the point.
#[test]
fn binary_with_fewer_bytes_than_its_picture_is_the_point_udt046_hrlhlhpdf40q() {
    for levels in [&[][..], &["unguaranteed"], &["measured"]] {
        for (name, usage, picture) in [("N", "BINARY(1)", "9(3)"), ("M", "COMP-5(2)", "S9(5)")] {
            let source = fixed("", &format!("01 {name} PIC {picture} {usage}."), &format!("MOVE 1 TO {name}."));
            let errors = lowered_policy(&source, levels).map(|_| ()).unwrap_err();
            let place = format!("not supported: {name} has USAGE {usage}, with fewer bytes than its picture needs");
            let point = "(UDT046 unspecified.data.binary-bytes-fewer-than-picture-mf, unknown:";
            assert!(errors.iter().any(|e| e.starts_with(&place) && e.contains(point) && e.ends_with("no level accepts it)")), "{levels:?}: {errors:?}");
        }
    }
}

/// VALUE with FROM for the elements of a table, format 4 of HRLHLHPDF40R: a subscript for each OCCURS, each an integer up to its
/// number of occurrences, TO not before FROM. Without TO it goes to the last element, and the last part for an element holds.
#[test]
fn value_from_subscripts_of_a_table_hrlhlhpdf40r() {
    let show = |table: &str| shown(lowered_policy(&fixed("", &format!("01 G.\n 05 R OCCURS 2.\n  10 T PIC 9 OCCURS 3 {table}."), "DISPLAY G."), &[]));
    assert_eq!(show("VALUES 1 2 3 4 FROM (1 1)"), "123412\n");
    assert_eq!(show("VALUES 1 FROM (1 1) 5 6 FROM (1 3) TO (2 2)"), "115651\n");
    for (table, told) in [
        ("VALUES 1 FROM (1)", "FROM needs a subscript for each OCCURS of the item, which are 2 (HRLHLHPDF40R)"),
        ("VALUES 1 FROM (1 1) TO (2)", "TO needs a subscript for each OCCURS of the item, which are 2 (HRLHLHPDF40R)"),
        ("VALUES 1 FROM (1 4)", "the subscript 4 of FROM is not an integer from 1 to 3, as OCCURS has it (HRLHLHPDF40R)"),
        ("VALUES 1 FROM (1 1) TO (3 1)", "the subscript 3 of TO is not an integer from 1 to 2, as OCCURS has it (HRLHLHPDF40R)"),
        ("VALUES 1 FROM (2 1) TO (1 3)", "the occurrence of TO is before that of FROM (HRLHLHPDF40R)"),
        ("VALUES 1 12 FROM (1 1)", "the VALUE does not fit the PICTURE"),
    ] {
        let source = fixed("", &format!("01 G.\n 05 R OCCURS 2.\n  10 T PIC 9 OCCURS 3 {table}."), "DISPLAY G.");
        let errors = lowered_policy(&source, &[]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(told)), "{table}: {errors:?}");
    }
    let errors = lowered_policy(&fixed("", "01 T PIC 9 VALUE 1 FROM (1).", "DISPLAY T."), &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("VALUE with FROM is for an item with OCCURS or in one (HRLHLHPDF40R)")), "{errors:?}");
}

/// The Thread-Local-Storage Section "behaves exactly as working storage" with one thread: its items keep what they have from one
/// call to the next; "The EXTERNAL clause is not allowed" there (HRLHLHPDF304).
#[test]
fn thread_local_storage_is_as_working_storage_hrlhlhpdf304() {
    let source = |item: &str| {
        fixed("", &format!("01 I PIC 9.\nTHREAD-LOCAL-STORAGE SECTION.\n01 V PIC 9 {item}."), "PERFORM 2 TIMES CALL 'S' END-PERFORM.")
            + "       END PROGRAM T.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. S.\n       DATA DIVISION.\n       THREAD-LOCAL-STORAGE SECTION.\n       01 V PIC 9 VALUE 4.\n       PROCEDURE DIVISION.\n           ADD 1 TO V DISPLAY V GOBACK.\n       END PROGRAM S.\n"
    };
    assert_eq!(shown(lowered_policy(&source("VALUE 1"), &[])), "5\n6\n");
    let errors = lowered_policy(&source("EXTERNAL"), &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("EXTERNAL cannot be given in the THREAD-LOCAL-STORAGE SECTION (HRLHLHPDF304)")), "{errors:?}");
}

/// Intrinsic functions without the word FUNCTION, by the REPOSITORY paragraph (HRLHLHPDF206): their arguments can be names and
/// literals, and a part of the result can be taken. Without the paragraph, or for a function which it does not name, the program is
/// refused; so is one in which such a function is "a user-defined word".
#[test]
fn functions_by_the_repository_hrlhlhpdf206() {
    let source_with = |entry: &str, more: &str, procedure: &str| {
        let head = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n";
        let data = "       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC X(3) VALUE 'abc'.\n       01 N PIC 9(3) VALUE 7.\n";
        format!("{head}{entry}{data}{more}       PROCEDURE DIVISION.\n           {procedure}\n           STOP RUN.\n")
    };
    let source = |entry: &str, procedure: &str| source_with(entry, "", procedure);
    let all = "       REPOSITORY. FUNCTION ALL INTRINSIC.\n";
    for (procedure, expected) in [
        ("DISPLAY UPPER-CASE(A)", "ABC\n"),
        ("DISPLAY UPPER-CASE(\"xyz\")(2:1)", "Y\n"),
        ("COMPUTE N = MAX(N 12) DISPLAY N", "012\n"),
    ] {
        assert_eq!(shown(lowered_policy(&source(all, procedure), &[])), expected, "{procedure}");
    }
    let one = "       REPOSITORY. FUNCTION UPPER-CASE INTRINSIC.\n";
    assert_eq!(shown(lowered_policy(&source(one, "DISPLAY UPPER-CASE(A)"), &[])), "ABC\n");
    for entry in ["", one] {
        assert!(lowered_policy(&source(entry, "DISPLAY LOWER-CASE(\"X\")"), &[]).is_err(), "{entry}");
    }
    let min = "       01 MIN PIC X VALUE 'M'.\n";
    let errors = lowered_policy(&source_with(all, min, "DISPLAY MIN"), &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("MIN cannot be a name of the program, as the REPOSITORY paragraph has it as an intrinsic function (HRLHLHPDF206)")), "{errors:?}");
    assert_eq!(shown(lowered_policy(&source_with(one, min, "DISPLAY MIN"), &[])), "M\n");
    // "Declaration of intrinsic-function-names that may be used without specifying the word FUNCTION" is in lrpdf2 from Net Express 3.1 and
    // Server Express 2.0 on. Net Express 3.0 does not have it: the name is no function there, and is free for the program.
    for syntax in ["MF:NE-3.1", "MF:SX-2.0", "MF:SX-2.2", "MF:NE-4.0"] {
        assert_eq!(shown(lowered_at(&source(all, "DISPLAY UPPER-CASE(A)"), syntax)), "ABC\n", "{syntax}");
        assert!(lowered_at(&source_with(all, min, "DISPLAY MIN"), syntax).is_err(), "{syntax}");
    }
    assert!(lowered_at(&source(all, "DISPLAY UPPER-CASE(A)"), "MF:NE-3.0").is_err());
    assert_eq!(shown(lowered_at(&source_with(all, min, "DISPLAY MIN"), "MF:NE-3.0")), "M\n");
}

/// "Intrinsic-function-name-1 must not be specified as a user-defined word" (HRLHLHPDF206): each kind of name is refused, and so is a
/// name of a program contained in the one with the paragraph.
#[test]
fn every_kind_of_name_of_a_function_is_refused_hrlhlhpdf206() {
    let source = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CONSOLE IS FACTORIAL
           ALPHABET ANNUITY IS NATIVE
           CLASS MAX IS 'A'.
       REPOSITORY. FUNCTION ALL INTRINSIC.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT VARIANCE ASSIGN 'x.dat'.
       DATA DIVISION.
       FILE SECTION.
       FD VARIANCE.
       01 REC PIC X.
       WORKING-STORAGE SECTION.
       01 A PIC 9 VALUE 1.
        88 MEDIAN VALUE 1.
       78 PI VALUE 5.
       01 G.
        05 T PIC X OCCURS 3 INDEXED BY MEAN.
       PROCEDURE DIVISION.
           DISPLAY 'A' UPON FACTORIAL.
       RANGE.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. N.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 MIN PIC X.
       PROCEDURE DIVISION.
           GOBACK.
       END PROGRAM N.
       END PROGRAM T.
";
    let errors = lowered_policy(source, &[]).map(|_| ()).unwrap_err();
    for name in ["FACTORIAL", "ANNUITY", "MAX", "VARIANCE", "MEDIAN", "PI", "MEAN", "RANGE", "MIN"] {
        let told = format!("{name} cannot be a name of the program, as the REPOSITORY paragraph has it as an intrinsic function (HRLHLHPDF206)");
        assert_eq!(errors.iter().filter(|e| **e == told).count(), 1, "{name}: {errors:?}");
    }
    assert_eq!(errors.len(), 9, "{errors:?}");
    // Without the paragraph they are names as any other.
    assert_eq!(shown(lowered_policy(&source.replace("       REPOSITORY. FUNCTION ALL INTRINSIC.\n", ""), &[])), "A\n");
}

/// Only "the names of the intrinsic functions" of Micro Focus at the version set (HRLHLHPDF206, HRLHLHPDF795): CURRENCY-SYMBOL and
/// SUBSTITUTE are functions of ISO and GnuCOBOL, ULENGTH came with level 18 (GUID-B1074B5A), and of level 13 it is not known
/// whether it has the two functions of boolean items, which level 14 has (lhpdf910, lhpdf911).
#[test]
fn names_of_functions_which_the_version_does_not_have_hrlhlhpdf206() {
    let source = |item: &str, procedure: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       \
             REPOSITORY. FUNCTION ALL INTRINSIC.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 {item} PIC X VALUE 'E'.\n       \
             PROCEDURE DIVISION.\n           {procedure}\n           STOP RUN.\n"
        )
    };
    for name in ["CURRENCY-SYMBOL", "SUBSTITUTE", "CONCAT", "MODULE-NAME", "LOCALE-DATE", "EXCEPTION-STATUS"] {
        assert_eq!(shown(lowered_policy(&source(name, &format!("DISPLAY {name}")), &[])), "E\n", "{name}");
    }
    let ulength = source("ULENGTH", "DISPLAY ULENGTH");
    for syntax in ["MF:LEVEL-12", "MF:LEVEL-13", "MF:LEVEL-15", "MF:LEVEL-17"] {
        assert_eq!(shown(lowered_at(&ulength, syntax)), "E\n", "{syntax}");
    }
    let errors = |source: &str, syntax: &str| lowered_at(source, syntax).map(|_| ()).unwrap_err();
    for syntax in ["MF:LEVEL-18", "MF:VC-12.0"] {
        let told = errors(&ulength, syntax);
        assert!(told.iter().any(|e| e.starts_with("ULENGTH cannot be a name of the program")), "{syntax}: {told:?}");
    }
    let boolean = source("INTEGER-OF-BOOLEAN", "DISPLAY INTEGER-OF-BOOLEAN");
    let told = errors(&boolean, "MF:LEVEL-13");
    assert!(told.iter().any(|e| e.contains("whether the version set has INTEGER-OF-BOOLEAN as one is not known")), "{told:?}");
    let told = errors(&boolean, "MF:LEVEL-14");
    assert!(told.iter().any(|e| e.starts_with("INTEGER-OF-BOOLEAN cannot be a name of the program")), "{told:?}");
    assert_eq!(shown(lowered_at(&boolean, "MF:LEVEL-12")), "E\n");
    for syntax in ["MF:LEVEL-13", "MF:LEVEL-15"] {
        // One of level 12 is known there, and so is one which no version has.
        let told = errors(&source("MIN", "DISPLAY MIN"), syntax);
        assert!(told.iter().any(|e| e.starts_with("MIN cannot be a name of the program")), "{syntax}: {told:?}");
        assert_eq!(shown(lowered_at(&source("SUBSTITUTE", "DISPLAY SUBSTITUTE"), syntax)), "E\n", "{syntax}");
    }
    // A symbolic character and a mnemonic name of such a name are no functions either.
    let special = |names: &str, procedure: &str| {
        let clause = format!("       SPECIAL-NAMES.\n           {names}.\n       REPOSITORY.");
        source("A", procedure).replace("       REPOSITORY.", &clause)
    };
    let symbolic = special("SYMBOLIC CHARACTERS SUBSTITUTE IS 66", "DISPLAY SUBSTITUTE");
    assert_eq!(shown(lowered_at(&symbolic, "MF:VC-12.0")), "A\n");
    let mnemonic = special("CONSOLE IS SUBSTITUTE", "DISPLAY A UPON SUBSTITUTE");
    assert_eq!(shown(lowered_at(&mnemonic, "MF:VC-12.0")), "E\n");
    // Nothing declares it, and Micro Focus does not have it.
    let told = errors(&source("A", "DISPLAY SUBSTITUTE(A 'E' 'F')"), "MF:VC-12.0");
    assert!(told.iter().any(|e| e.contains("FUNCTION SUBSTITUTE, which Micro Focus")), "{told:?}");
}

/// The example of docs/using/strings-functions.md, the same in the three languages: an item with the name of a function which the
/// REPOSITORY paragraph has (HRLHLHPDF206) is refused with the message of the page, and the remedy there shows 007.
#[test]
fn name_of_a_function_is_told_in_the_guide_hrlhlhpdf206() {
    for guide in [
        include_str!("../../../docs/using/strings-functions.md"),
        include_str!("../../../docs/zh/using/strings-functions.md"),
        include_str!("../../../docs/ja/using/strings-functions.md"),
    ] {
        let section = guide.split("<a id=\"names-of-functions\"></a>").nth(1).unwrap();
        let block = |kind: &str, n: usize| section.split(&format!("```{kind}\n")).nth(n).unwrap().split("```").next().unwrap().to_string();
        let (program, remedy) = (block("cobol", 1), block("cobol", 2));
        let why = lowered_policy(&program, &[]).map(|_| ()).unwrap_err();
        assert_eq!(why, [block("text", 1).trim_end()]);
        let right = program.replace("       REPOSITORY.\n           FUNCTION ALL INTRINSIC.\n", &remedy);
        assert_ne!(right, program);
        assert_eq!(shown(lowered_policy(&right, &[])), "007\n");
    }
}

/// With NOODOSLIDE a group which has items after a table with OCCURS DEPENDING ON is "considered as always having the maximum
/// number of occurrences" (HRLHLHPDF40F) in each statement which uses it as a whole, as a sender, a receiver and in a relation.
/// A table with DEPENDING ON in another one needs ODOSLIDE (GUID-C0AA0079).
#[test]
fn group_with_items_after_a_variable_table_has_all_occurrences_hrlhlhpdf40f() {
    let data = "01 N PIC 9 VALUE 5.\n01 G.\n 05 T PIC X OCCURS 1 TO 5 DEPENDING ON N.\n 05 Z PIC X.\n01 B PIC X(9).";
    for (procedure, expected) in [
        ("MOVE '12345Z' TO G MOVE 2 TO N MOVE G TO B DISPLAY B(6:1)\n    IF LENGTH OF G = 6 DISPLAY 'SIX'.", "Z\nSIX\n"),
        ("MOVE 2 TO N MOVE 'ABCDEFGHI' TO B MOVE B TO G DISPLAY T(2) Z.", "BF\n"),
        // With the two occurrences alone, or with Z behind them, it would be another text.
        ("MOVE 'ABCDEF' TO G MOVE 'ABCDEF' TO B MOVE 2 TO N\n    IF G = B DISPLAY 'SAME' ELSE DISPLAY 'OTHER'.", "SAME\n"),
        ("MOVE 'Z' TO Z MOVE 'A' TO T(2) MOVE 2 TO N DISPLAY T(2) Z.", "AZ\n"),
    ] {
        assert_eq!(shown(lowered_policy(&fixed("", data, procedure), &[])), expected, "{procedure}");
    }
    let nested = "01 N PIC 9 VALUE 3.\n01 K PIC 9 VALUE 4.\n01 G.\n 05 T OCCURS 1 TO 3 DEPENDING ON N.\n  10 U PIC X OCCURS 1 TO 4 DEPENDING ON K.";
    let errors = lowered_policy(&fixed("", nested, "DISPLAY G."), &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("G, as an OCCURS DEPENDING ON is in another one, which needs ODOSLIDE (GUID-C0AA0079")), "{errors:?}");
}

/// The points UDT047 and UDT048 (HRLHLHPDF40R, HRLHLHCLANU020): a level 78 constant with NEXT or START OF an item
/// outside the LINKAGE SECTION and EXTERNAL records, which count from a place no page tells, and one with LENGTH OF
/// an item with OCCURS, which no page tells to be one occurrence or all, are refused where they are used, at every
/// level, as no value is recorded; so is a constant which names them. The refusal names the point.
#[test]
fn constants_with_offsets_outside_linkage_and_lengths_of_tables_are_points_udt047_udt048_hrlhlhpdf40r() {
    let data = "01 W PIC X(5).\n78 W1 VALUE NEXT.\n78 W2 VALUE START OF W.\n78 W3 VALUE W2 + 1.\n\
                01 T.\n 05 E PIC X OCCURS 3.\n78 L1 VALUE LENGTH OF E.\n78 L2 VALUE L1 * 2.";
    let offset = ("(UDT047 unspecified.data.constant-offset-outside-linkage-mf, unknown:", "a level 78 constant with NEXT or START OF an item outside");
    let table = ("(UDT048 unspecified.data.constant-length-of-table-mf, unknown:", "a level 78 constant with LENGTH OF an item with OCCURS");
    for levels in [&[][..], &["unguaranteed"], &["measured"]] {
        for (name, (point, what)) in [("W1", offset), ("W2", offset), ("W3", offset), ("L1", table), ("L2", table)] {
            let source = fixed("", data, &format!("DISPLAY {name}."));
            let errors = lowered_policy(&source, levels).map(|_| ()).unwrap_err();
            let place = format!("not supported: {name}, {what}");
            assert!(errors.iter().any(|e| e.starts_with(&place) && e.contains(point) && e.ends_with("no level accepts it)")), "{levels:?}: {errors:?}");
        }
        // Where the data division uses them: in a PICTURE, in OCCURS and in VALUE; the refusal names the clause and
        // the item.
        for (more, name, (point, what), clause) in [
            ("01 H PIC X(W1).", "W1", offset, "PICTURE clause of H"),
            ("01 H PIC X(L2).", "L2", table, "PICTURE clause of H"),
            ("01 U.\n 05 F PIC X OCCURS L1 TIMES.", "L1", table, "OCCURS clause of F"),
            ("01 V PIC 9(3) VALUE W3.", "W3", offset, "VALUE clause of V"),
        ] {
            let source = fixed("", &format!("{data}\n{more}"), "DISPLAY 'X'.");
            let errors = lowered_policy(&source, levels).map(|_| ()).unwrap_err();
            let place = format!("not supported: {name}, {what}");
            assert!(
                errors.iter().any(|e| e.starts_with(&place) && e.contains(&format!("(HRLHLHPDF40R), in the {clause} (")) && e.contains(point) && e.ends_with("no level accepts it)")),
                "{levels:?} {more}: {errors:?}"
            );
        }
    }
    // A literal which looks like the name of such a constant does not use it.
    for more in ["01 V PIC X(2) VALUE \"W1\".", "01 V PIC X(2) VALUE 'L1'.", "01 V PIC X(2).\n 88 C VALUE 'L1'.", "01 V PIC X(2) VALUE X\"5731\".", "01 V PIC X(2) VALUE C'W1'."] {
        let source = fixed("", &format!("{data}\n{more}"), "DISPLAY V.");
        let program = lowered_policy(&source, &[]).unwrap_or_else(|e| panic!("{more}: {e:?}"));
        assert!(shown(Ok(program)).len() == 3, "{more}");
    }
    // Nor does a control literal, in which an escaped delimiter does not end it (8kfo6_Dgq24rHRNIhKKfRg), in capitals or not.
    for (value, expected) in [(r#"c"\"W1\"""#, "\"W1\"\n"), (r#"C"\"L1\"""#, "\"L1\"\n"), (r#"c"\\W1.""#, "\\W1.\n")] {
        let source = fixed("", &format!("{data}\n01 V PIC X(4) VALUE {value}."), "DISPLAY V.");
        let program = lowered_policy(&source, &[]).unwrap_or_else(|e| panic!("{value}: {e:?}"));
        assert_eq!(shown(Ok(program)), expected, "{value}");
    }
}

/// The manual: BY VALUE passes numbers in the system area, and GIVING of GOBACK and EXIT
/// PROGRAM puts something there, which the program which calls gets.
#[test]
fn by_value_and_giving() {
    let main_data = "01 B PIC S9(4) COMP VALUE 300.\n01 C PIC X(3) VALUE 'abc'.\n01 P PIC 9(3) COMP-3 VALUE 12.\n\
                     01 R PIC S9(9) COMP-5.\n01 S PIC S9(4) COMP-5.\n01 F COMP-2.\n01 T PIC X(5).";
    let source = |main: &str, linkage: &str, header: &str, sub: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{main_data}\n01 E PIC -9(4).\n\
             PROCEDURE DIVISION.\n{main}\nSTOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E PIC -9(4).\n\
             LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION {header}.\n{sub}\nEND PROGRAM SUB.\n"
        )
    };
    let execute = |source: String| {
        let mut out = Vec::new();
        match run(&lowered_source(&source).unwrap(), &mut out, &mut Vec::new()) {
            Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
            other => other.map(|_| ()).unwrap(),
        }
        String::from_utf8(out).unwrap()
    };
    let linkage = "01 L PIC S9(9) COMP-5.\n01 X PIC S9(4) COMP-5.\n01 Y PIC X(3).\n01 Z PIC 9(3) COMP-3.";
    let header = "USING BY VALUE L X Y Z";
    let shows = "MOVE L TO E DISPLAY E MOVE X TO E DISPLAY E DISPLAY Y MOVE Z TO E DISPLAY E";
    // A literal is COMP-5 of 4 bytes; B becomes COMP-5, which X has; C and P are as they are.
    // With RETURNING the CALL does not change RETURN-CODE.
    let main = "CALL 'SUB' USING BY VALUE -5 B C P RETURNING R MOVE R TO E DISPLAY E MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'SUB' USING BY VALUE 7 B C P MOVE RETURN-CODE TO E DISPLAY E";
    let sub = format!("{shows} ADD 1 TO L GOBACK GIVING L.");
    assert_eq!(execute(source(main, linkage, header, &sub)), "-0005\n 0300\nabc\n 0012\n-0004\n 0000\n 0007\n 0300\nabc\n 0012\n 0008\n");
    // EXIT PROGRAM in the program which runs first does nothing, also not to RETURN-CODE.
    let main = "MOVE 3 TO RETURN-CODE EXIT PROGRAM GIVING 5 MOVE RETURN-CODE TO E DISPLAY E \
                CALL 'SUB' USING BY VALUE ZERO MOVE RETURN-CODE TO E DISPLAY E";
    assert_eq!(execute(source(main, "01 L PIC X(4) COMP-X.", "USING BY VALUE L", "EXIT PROGRAM GIVING 42.")), " 0003\n 0042\n");
    // Nor in a program which was called: its RETURN-CODE, which the program it is in shares,
    // stays as it was. The CALL with RETURNING does not change it either.
    let nested = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC S9(9) COMP-5.\n01 E PIC -9(4).\n\
                  PROCEDURE DIVISION.\nMOVE 3 TO RETURN-CODE CALL 'SUB' RETURNING R MOVE R TO E DISPLAY E MOVE RETURN-CODE TO E DISPLAY E\nSTOP RUN.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION.\nGOBACK GIVING 42.\nEND PROGRAM SUB.\nEND PROGRAM M.\n";
    assert_eq!(execute(nested.into()), " 0042\n 0003\n");
    // In the program which runs first it gives that to the system, and not RETURN-CODE.
    let first = source("MOVE 3 TO RETURN-CODE GOBACK GIVING 7", "01 L PIC S9(9) COMP-5.", "USING BY VALUE L", "GOBACK.");
    assert_eq!(run(&lowered_source(&first).unwrap(), &mut Vec::new(), &mut Vec::new()).unwrap(), 7);

    let wrong = "01 L PIC S9(9) COMP-5.\n01 X PIC S9(5) COMP-5.\n01 Y PIC X(3).\n01 Z PIC 9(3) COMP-3.";
    let main = "CALL 'SUB' USING BY VALUE 1 B C P";
    assert_eq!(execute(source(main, wrong, header, "GOBACK.")), "B is passed BY VALUE, but is not described as the parameter X");
    let main = "CALL 'SUB' USING BY VALUE 1 B C P RETURNING S";
    assert_eq!(execute(source(main, linkage, header, "GOBACK.")), "SUB gives back 4 bytes, but S after RETURNING has 2");

    let refused = |main: &str, linkage: &str, header: &str, sub: &str, expected: &str| {
        let errors = lowered_source(&source(main, linkage, header, sub)).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    let (one, by_one) = ("01 L PIC S9(9) COMP-5.", "USING BY VALUE L");
    refused("CALL 'SUB' USING BY VALUE 1.5E0", one, by_one, "GOBACK.", "a number in floating point cannot be passed BY VALUE");
    refused("CALL 'SUB' USING BY VALUE F", one, by_one, "GOBACK.", "F cannot be passed BY VALUE, as it is in floating point");
    refused("CALL 'SUB' USING BY VALUE 5000000000", one, by_one, "GOBACK.", "5000000000 does not fit in the 4 bytes in which it is passed BY VALUE");
    refused("CALL 'SUB' USING BY VALUE -3000000000", one, by_one, "GOBACK.", "-3000000000 does not fit in the 4 bytes in which it is passed BY VALUE");
    refused("CALL 'SUB' USING BY VALUE T", one, by_one, "GOBACK.", "T cannot be passed BY VALUE, as it has more than 4 bytes");
    refused("CALL 'SUB' USING BY VALUE 'abcde'", one, by_one, "GOBACK.", "'abcde' cannot be passed BY VALUE, as it has more than 4 bytes");
    refused("CALL 'SUB' USING BY VALUE T", "01 L PIC X(5).", by_one, "GOBACK.", "the parameter L is BY VALUE, and so has to have at most 4 bytes");
    refused("CALL 'SUB' USING BY VALUE 1", one, by_one, "GOBACK GIVING E.", "E after GIVING has to have the 4 bytes of the system area");
    // "identifier-1 must describe the same number of character positions" as the system area (HRLHLHPDF907), also with reference modification,
    // and is no literal but ZERO (HRLHLHCLANU014F004).
    for statement in ["GOBACK", "EXIT PROGRAM"] {
        for (operand, text) in [
            ("E(1:3)", "E(1:3) after GIVING has to have the 4 bytes of the system area"),
            ("E(1:5)", "E(1:5) after GIVING has to have the 4 bytes of the system area"),
            ("E(3:)", "E(3:) after GIVING has to have the 4 bytes of the system area"),
            ("L(1:4)", "L has no characters to take a part of"),
            ("SPACE", "SPACE after GIVING is neither an identifier nor an integer"),
            ("'abcd'", "'abcd' after GIVING is neither an identifier nor an integer"),
            ("ALL 'a'", "ALL 'a' after GIVING is neither an identifier nor an integer"),
            ("1.5", "1.5 after GIVING is neither an identifier nor an integer"),
            ("3000000000", "3000000000 does not fit in the 4 bytes of the system area"),
            ("NULL", "not supported"),
        ] {
            refused("CALL 'SUB' USING BY VALUE 1", one, by_one, &format!("{statement} GIVING {operand}."), text);
        }
    }
    // Up to the end of an item whose length changes (HRLHLHPDF907 tells of one number of character positions).
    let varies = "01 VN PIC 9.\n01 V.\n   05 VT PIC X OCCURS 1 TO 8 DEPENDING ON VN.";
    refused("CALL 'SUB' USING BY VALUE 1", varies, "USING V VN", "GOBACK GIVING V(3:).", "not supported: V(3:) after GIVING, whose length depends on an OCCURS DEPENDING ON");
    // As every national item of Micro Focus.
    let national = "01 U PIC N(4) USAGE NATIONAL.";
    refused("CALL 'SUB' USING BY VALUE 1", national, "USING U", "GOBACK GIVING U(1:2).", "not supported: U, and other items with USAGE NATIONAL or DISPLAY-1, as they are only for IBM");
    let gives = "01 L PIC S9(9) COMP-5.\n01 R2 PIC S9(9) COMP-5.";
    refused("CALL 'SUB' USING BY VALUE 1", gives, "USING BY VALUE L RETURNING R2", "GOBACK GIVING 1.", "a program with RETURNING in its header cannot give back anything else");

    // SIZE: a literal is COMP-5 of so many bytes, at most those of the system area.
    let main = "CALL 'SUB' USING BY VALUE -5 SIZE 4 300 SIZE IS 2 C P";
    assert_eq!(execute(source(main, linkage, header, &format!("{shows} GOBACK."))), "-0005\n 0300\nabc\n 0012\n");
    let main = "CALL 'SUB' USING BY VALUE 1 SIZE 2 B C P";
    assert_eq!(execute(source(main, linkage, header, "GOBACK.")), "1 is passed BY VALUE, but is not described as the parameter L");
    refused("CALL 'SUB' USING BY VALUE 5 SIZE 8", one, by_one, "GOBACK.", "5 cannot be passed BY VALUE in 8 bytes: it has to be from 1 to 4");
    refused("CALL 'SUB' USING BY VALUE 300 SIZE 1", one, by_one, "GOBACK.", "300 does not fit in the 1 byte in which it is passed BY VALUE");
    refused("CALL 'SUB' USING BY VALUE B SIZE 2", one, by_one, "GOBACK.", "SIZE can only follow a numeric literal, and not B");
    refused("CALL 'SUB' USING BY VALUE 'ab' SIZE 2", one, by_one, "GOBACK.", "SIZE can only follow a numeric literal, and not 'ab'");
    refused("CALL 'SUB' USING BY REFERENCE C SIZE 2", one, "USING L", "GOBACK.", "not supported");
}

/// A section used as a function (GUID-7241BE36) in what EXIT PROGRAM, GOBACK and STOP RUN give back.
#[test]
fn giving_of_a_section_as_a_function_refused_guid_7241be36() {
    let section = "SF SECTION (I1 AS BINARY-LONG) RETURNING R1 AS BINARY-LONG.\nCOMPUTE R1 = I1 + 1.";
    for (statement, verb) in [("EXIT PROGRAM", "EXIT"), ("GOBACK", "GOBACK"), ("STOP RUN", "STOP")] {
        for operand in ["SF(1)", "T(SF(1))"] {
            let text = format!("not supported: the section SF as a function in {verb}, which can take its value more than once or not at all");
            refused("01 G.\n   05 T PIC S9(9) COMP-5 OCCURS 3.", &format!("{statement} GIVING {operand}.\n{section}"), &text);
        }
    }
}

/// HRLHLHPDFC06: what follows GIVING of STOP RUN has the size of the status, which RTNCODE-SIZE gives (4 bytes by default, HRCDRHCDIR5S), and
/// the type and usage which the system expects, "typically" S9(9) COMP-5. What the system gets of another usage is UCA041, see
/// `micro_focus_conventions.rs`; what no MOVE sends to a number is refused at every level. What SIZE does no rule tells, only the picture
/// has it (HRLHLHPDFC20IMG).
#[test]
fn stop_run_giving_refused_hrlhlhpdfc06() {
    let data = "01 X PIC X(4).\n01 D PIC S9(4).\n01 B PIC S9(9) COMP.\n01 P PIC S9(7) COMP-3.\n01 A USAGE POINTER.\n01 S PIC S9(4) COMP-5.\n01 W PIC X(9).";
    let status = "after GIVING as the status of the run, as it is not COMP-5";
    let size = "after GIVING has to have the 4 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)";
    for (operand, text) in [
        ("X", format!("X {status} (UCA041 ")),
        ("X(1:4)", format!("X(1:4) {status} (UCA041 ")),
        ("D", format!("D {status} (UCA041 ")),
        ("B", format!("B {status} (UCA041 ")),
        ("P", format!("P {status} (UCA041 ")),
        ("A", format!("A {status} and cannot be moved to a number")),
        ("ADDRESS OF X", format!("ADDRESS OF X {status} and cannot be moved to a number")),
        ("S", format!("S {size}")),
        ("W", format!("W {size}")),
        ("SPACE", "SPACE after GIVING is neither an identifier nor an integer".into()),
        ("'abcd'", "'abcd' after GIVING is neither an identifier nor an integer".into()),
        ("1.5", "1.5 after GIVING is neither an identifier nor an integer".into()),
        ("3000000000", "3000000000 does not fit in the 4 bytes of the status of the run, which RTNCODE-SIZE gives".into()),
        ("7 SIZE 2", "not supported: STOP RUN GIVING 7 SIZE 2".into()),
        ("NULL", "not supported".into()),
    ] {
        refused(data, &format!("DISPLAY 'A' STOP RUN GIVING {operand}."), &text);
        refused(data, &format!("DISPLAY 'A' STOP RUN RETURNING {operand}."), &text.replace("STOP RUN GIVING", "STOP RUN RETURNING"));
    }
}

/// HRLHLHPDF804: a numeric literal BY VALUE is COMP-5 of its bytes, those of SIZE or of the system area, and is not converted.
/// A program which describes the parameter without a sign gets the number of all bits, also a large one for a negative
/// literal; one which describes it with a sign can take the highest bit as the sign.
#[test]
fn literals_by_value_fill_their_bytes_hrlhlhpdf804() {
    let source = |literal: &str, parameter: &str, sub: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nCALL 'SUB' USING BY VALUE {literal}\nSTOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L {parameter}.\n\
             PROCEDURE DIVISION USING BY VALUE L.\n{sub}\nGOBACK.\nEND PROGRAM SUB.\n"
        )
    };
    for (literal, parameter, value) in [
        ("127 SIZE 1", "PIC X COMP-5", "127"),
        ("128 SIZE 1", "PIC X COMP-5", "128"),
        ("255 SIZE 1", "PIC X COMP-X", "255"),
        ("-1 SIZE 1", "PIC X COMP-5", "255"),
        ("-128 SIZE 1", "PIC X COMP-5", "128"),
        ("40000 SIZE 2", "PIC X(2) COMP-5", "40000"),
        ("65535 SIZE 2", "PIC X(2) COMP-X", "65535"),
        ("3000000000", "PIC X(4) COMP-5", "3000000000"),
        ("4294967295 SIZE 4", "PIC X(4) COMP-5", "4294967295"),
        ("-1", "PIC X(4) COMP-5", "4294967295"),
        // With a sign: the same bits less 2 to the number of them.
        ("40000 SIZE 2", "PIC S9(4) COMP-5", "-25536"),
        ("4294967295", "PIC S9(9) COMP-5", "-1"),
    ] {
        let sub = format!("IF L = {value} DISPLAY 'same' ELSE DISPLAY 'other' END-IF");
        assert_eq!(shown(lowered_source(&source(literal, parameter, &sub))), "same\n", "{literal}, {parameter}");
    }
    for (literal, bytes) in [("256 SIZE 1", "1 byte"), ("-129 SIZE 1", "1 byte"), ("65536 SIZE 2", "2 bytes"), ("4294967296", "4 bytes")] {
        let errors = lowered_source(&source(literal, "PIC X(4) COMP-5", "")).map(|p| p[0].to_string()).unwrap_err();
        let number = literal.split(' ').next().unwrap();
        assert!(errors.iter().any(|e| e.contains(&format!("{number} does not fit in the {bytes} in which it is passed BY VALUE"))), "{literal}: {errors:?}");
    }
}

/// HRLHLHPDF804, HRLHLHPDF907: GIVING ADDRESS OF of a CALL sets the address of a record to what
/// is in the system area, which GIVING ADDRESS OF of GOBACK put there. The item after GIVING
/// needs the type and usage of what the program gave back: COMP-5 for a number or RETURN-CODE,
/// USAGE POINTER for an address, else those of the item after GIVING of GOBACK, which need not be a number.
#[test]
fn giving_by_type() {
    let source = |main: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 R PIC S9(9) COMP-5.\n01 B PIC S9(9) BINARY.\n01 P USAGE POINTER.\n01 T PIC X(4).\n01 W PIC X(4).\n01 E PIC -9(4).\n\
             LINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION.\n{main}\nSTOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. GIVEADDR.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'abcd'.\n\
             PROCEDURE DIVISION.\nGOBACK GIVING ADDRESS OF W.\nEND PROGRAM GIVEADDR.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. GIVETEXT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X(4) VALUE 'wxyz'.\n\
             PROCEDURE DIVISION.\nGOBACK GIVING K.\nEND PROGRAM GIVETEXT.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. GIVENUM.\nPROCEDURE DIVISION.\nGOBACK GIVING 5.\nEND PROGRAM GIVENUM.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. GIVERC.\nPROCEDURE DIVISION.\nMOVE 6 TO RETURN-CODE GOBACK.\nEND PROGRAM GIVERC.\n"
        )
    };
    let execute = |main: &str| {
        let mut out = Vec::new();
        match run(&lowered_source(&source(main)).unwrap(), &mut out, &mut Vec::new()) {
            Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
            other => other.map(|_| ()).unwrap(),
        }
        String::from_utf8(out).unwrap()
    };
    let main = "CALL 'GIVEADDR' GIVING ADDRESS OF L DISPLAY L MOVE 'efgh' TO L \
                CALL 'GIVEADDR' RETURNING INTO P SET ADDRESS OF L TO P DISPLAY L \
                CALL 'GIVENUM' GIVING R MOVE R TO E DISPLAY E CALL 'GIVERC' RETURNING R MOVE R TO E DISPLAY E";
    assert_eq!(execute(main), "abcd\nefgh\n 0005\n 0006\n");
    assert_eq!(execute("CALL 'GIVEADDR' GIVING R"), "GIVEADDR gives back ADDRESS OF W, but R after RETURNING does not have its type and usage");
    assert_eq!(execute("CALL 'GIVENUM' GIVING ADDRESS OF L"), "GIVENUM gives back 5, but ADDRESS OF L after RETURNING does not have its type and usage");
    assert_eq!(execute("CALL 'GIVENUM' GIVING B"), "GIVENUM gives back 5, but B after RETURNING does not have its type and usage");
    assert_eq!(execute("CALL 'GIVETEXT' GIVING R"), "GIVETEXT gives back K, but R after RETURNING does not have its type and usage");

    let errors = lowered_source(&source("CALL 'GIVEADDR' GIVING ADDRESS OF W")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the address of W cannot be set")), "{errors:?}");
    // An item which is not a number gets the bytes of one of the same type and usage. That it has to be a number tells
    // only the page on moving from RM/COBOL (sjz1742952238557, GUID-DE0AF376).
    assert_eq!(execute("CALL 'GIVETEXT' GIVING INTO T DISPLAY T"), "wxyz\n");
    assert_eq!(execute("CALL 'GIVENUM' GIVING T"), "GIVENUM gives back 5, but T after RETURNING does not have its type and usage");
    assert_eq!(execute("CALL 'GIVEADDR' GIVING T"), "GIVEADDR gives back ADDRESS OF W, but T after RETURNING does not have its type and usage");
    assert!(execute("CALL 'GIVERC' GIVING T").ends_with("but T after RETURNING does not have its type and usage"));
}

/// HRLHLHPDF804, HRLHLHPDF907: the system area has the size of an address, here 8 bytes, and
/// not that of RETURN-CODE. Without GIVING a program puts its RETURN-CODE there as a MOVE to
/// COMP-5 of that size would, and the program which called gets it so in its RETURN-CODE.
#[test]
fn system_area_of_addresses() {
    let source = |main: &str, sub: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 R PIC S9(9) COMP-5.\n01 D PIC S9(18) COMP-5.\n01 E PIC -9(4).\n\
             LINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION.\n{main}\nSTOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. GIVEADDR.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 W PIC X(4) VALUE 'abcd'.\n\
             PROCEDURE DIVISION.\nGOBACK GIVING ADDRESS OF W.\nEND PROGRAM GIVEADDR.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC X(8) VALUE 'abcdefgh'.\n01 H PIC X(4).\n\
             PROCEDURE DIVISION.\n{sub}\nEND PROGRAM SUB.\n"
        )
    };
    let execute = |main: &str, sub: &str| shown(lowered_as(&source(main, sub), SourceFormat::FREE, Some(8)));
    let main = "CALL 'GIVEADDR' GIVING ADDRESS OF L DISPLAY L \
                CALL 'SUB' GIVING D MOVE D TO E DISPLAY E CALL 'SUB' MOVE RETURN-CODE TO E DISPLAY E";
    assert_eq!(execute(main, "MOVE -6 TO RETURN-CODE GOBACK."), "abcd\n-0006\n-0006\n");
    assert_eq!(execute("CALL 'SUB' MOVE RETURN-CODE TO E DISPLAY E", "GOBACK GIVING 42."), " 0042\n");
    assert_eq!(execute("CALL 'SUB' GIVING R", "GOBACK."), "SUB gives back 8 bytes, but R after RETURNING has 4");
    // The program which runs first gives the system the area as a number.
    let first = source("GOBACK GIVING 7", "GOBACK.");
    assert_eq!(run(&lowered_as(&first, SourceFormat::FREE, Some(8)).unwrap(), &mut Vec::new(), &mut Vec::new()).unwrap(), 7);

    // An alphanumeric item can have fewer bytes than the area (HRLHLHPDF907, HRLHLHEXAM03), but not for a CALL without GIVING.
    let short = execute("CALL 'SUB'", "GOBACK GIVING H.");
    assert!(short.contains("which gives back H with 4 of the 8 bytes of the system area") && short.contains("(UCA050 "), "{short}");
    let errors = lowered_as(&source("CALL 'SUB'", "GOBACK GIVING K."), SourceFormat::FREE, Some(8)).map(|_| ());
    assert!(errors.is_ok(), "{errors:?}");
    // A text of 8 bytes, which is more than the area of 4 has (UCA022, HRLHLHDPF602).
    let text = |address| lowered_as(&source("CALL 'SUB' GIVING T DISPLAY T", "GOBACK GIVING K.").replace("01 D PIC", "01 T PIC X(8).\n01 D PIC"), SourceFormat::FREE, address);
    assert_eq!(shown(text(Some(8))), "abcdefgh\n");
    let errors = text(None).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("T after RETURNING, which is not a number and has 8 bytes, more than the 4") && e.contains("(UCA022 ")), "{errors:?}");

    // The same for a part of an item, by the size of the part, which may only be known when the CALL is executed.
    let part_of = |part: &str, sub: &str, address| {
        let main = format!("MOVE ALL '-' TO T MOVE 8 TO R CALL 'SUB' GIVING T{part} DISPLAY T");
        lowered_as(&source(&main, sub).replace("01 D PIC", "01 T PIC X(12).\n01 D PIC"), SourceFormat::FREE, address)
    };
    let part = |part: &str, address| part_of(part, "GOBACK GIVING K.", address);
    assert_eq!(shown(part("(3:8)", Some(8))), "--abcdefgh--\n");
    let errors = part("(3:8)", None).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("T after RETURNING, which is not a number and has 8 bytes, more than the 4") && e.contains("(UCA022 ")), "{errors:?}");
    assert_eq!(shown(part("(3:R)", Some(8))), "--abcdefgh--\n");
    assert_eq!(shown(part("(R - 3:)", Some(8))), "----abcdefgh\n");
    assert_eq!(shown(part("(R:)", Some(8))), "SUB gives back 8 bytes, but T after RETURNING has 5");
    // K itself is refused after GIVING there, so the program gives back its RETURN-CODE.
    let beyond = shown(part_of("(3:R)", "GOBACK.", None));
    assert!(beyond.starts_with("not supported: T after RETURNING, which is not a number and has 8 bytes, more than the 4") && beyond.contains("(UCA022 "), "{beyond}");
}

/// HRLHLHPDF90B: REPLACING DATA-POINTER and PROGRAM-POINTER is a SET of each such item; the
/// directive NOINITPTR leaves pointers as they are (its page). With FASTINIT, the default, the
/// first element of a table of groups gives its FILLER items and pointers to the others (the
/// page FASTINIT).
#[test]
fn initialize_of_micro_focus() {
    let data = "01 G.\n  05 GP USAGE POINTER.\n  05 GX PIC XX.\n01 P USAGE POINTER.\n01 Q USAGE POINTER.\n01 R PIC X(4).\n\
                01 T.\n  05 TE OCCURS 3.\n    10 FILLER PIC X.\n    10 TX PIC X.\n01 TV REDEFINES T PIC X(6).\n\
                01 N.\n  05 NO OCCURS 2.\n    10 FILLER PIC X.\n    10 NI OCCURS 2.\n      15 FILLER PIC X.\n      15 NX PIC X.\n\
                01 NV REDEFINES N PIC X(10).\n\
                01 U.\n  05 UE OCCURS 2.\n    10 UPT USAGE POINTER.\n    10 UX PIC X.\n\
                01 VN PIC X(8) VALUE 'NOPE_311'.\n\
                01 M1 PIC X(6) VALUE 'aBcDeF'.\n01 M REDEFINES M1.\n  05 ME OCCURS 3.\n    10 FILLER PIC X.\n    10 MV PIC X.\n\
                01 N1 PIC X(6) VALUE 'a1b2c3'.\n01 NM REDEFINES N1.\n  05 NE OCCURS 3.\n    10 FILLER PIC X.\n    10 NN PIC 9.\n\
                01 K1 PIC X(10) VALUE '0123456789'.\n01 K REDEFINES K1.\n  05 KO OCCURS 2.\n    10 FILLER PIC X.\n\
                  10 KI OCCURS 2.\n      15 FILLER PIC X.\n      15 KV PIC X.";
    // Each statement on a line of its own, in area B.
    let execute = |options: &str, statements: &[&str]| {
        let procedure: Vec<String> = statements.iter().map(|s| format!("    {s}")).collect();
        shown(lowered_as(&fixed(options, data, &procedure.join("\n")), SourceFormat::FIXED, None))
    };
    let replacing = [
        "SET P TO ADDRESS OF R",
        "MOVE 'qq' TO GX",
        "INITIALIZE G REPLACING DATA-POINTER BY P",
        "IF GP = ADDRESS OF R DISPLAY GX END-IF",
        "INITIALIZE G Q REPLACING ALPHANUMERIC BY 'zz'",
        "    DATA-POINTER BY P",
        "IF GP = ADDRESS OF R AND Q = P DISPLAY GX END-IF",
    ];
    assert_eq!(execute("", &replacing), "qq\nzz\n");
    let left = ["SET GP Q TO ADDRESS OF R", "MOVE 'qq' TO GX", "INITIALIZE G Q", "IF GP = ADDRESS OF R AND Q = ADDRESS OF R", "    DISPLAY '[' GX ']'", "END-IF"];
    assert_eq!(execute("NOINITPTR", &left), "[  ]\n");
    assert_eq!(execute("", &left), "");
    let tables = ["MOVE 'abcdef' TO TV", "INITIALIZE T", "DISPLAY TV", "MOVE 'abcdefghij' TO NV", "INITIALIZE N", "DISPLAY NV"];
    assert_eq!(execute("", &tables), "a a a \nab b ab b \n");
    assert_eq!(execute("NOFASTINIT", &tables), "a c e \nab d fg i \n");
    // The pointer which NOINITPTR leaves in the first element is given to the second as well.
    let pointers = ["SET UPT(1) TO ADDRESS OF R", "INITIALIZE U", "IF UPT(2) = ADDRESS OF R DISPLAY 'COPIED' END-IF"];
    assert_eq!(execute("NOINITPTR", &pointers), "COPIED\n");
    assert_eq!(execute("NOINITPTR NOFASTINIT", &pointers), "");
    // FASTINIT copies the FILLER items of the first element with the marks of undefined bytes, also those of ACCEPT ... FROM
    // ENVIRONMENT: what the first has undefined is so in all, and only the named items are used without a word (CHK-267, 268;
    // HRLHLHPDF90B). The marks go through the copies of a nested table (CHK-270), and through REPLACING, which fills the numbers
    // (CHK-271).
    let undefined = ["ACCEPT M1 FROM ENVIRONMENT VN", "INITIALIZE M", "DISPLAY '[' M ']'"];
    assert_eq!(execute("", &undefined), "[a a a ]\n");
    assert_eq!(execute("NOFASTINIT", &undefined), "[a c e ]\n");
    let named = ["ACCEPT M1 FROM ENVIRONMENT VN", "INITIALIZE M", "DISPLAY '[' MV(1) MV(2) MV(3) ']'"];
    assert_eq!(execute("", &named), "[   ]\n");
    let nested = ["ACCEPT K1 FROM ENVIRONMENT VN", "INITIALIZE K", "DISPLAY '[' K ']'"];
    assert_eq!(execute("", &nested), "[01 1 01 1 ]\n");
    let replacing = ["ACCEPT N1 FROM ENVIRONMENT VN", "INITIALIZE NM REPLACING NUMERIC DATA BY 7", "DISPLAY '[' NM ']'"];
    assert_eq!(execute("", &replacing), "[a7a7a7]\n");

    let refused = |statement: &str, expected: &str| {
        let errors = lowered_as(&fixed("", data, &format!("    {statement}")), SourceFormat::FIXED, None).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("INITIALIZE G REPLACING DATA-POINTER BY GX", "GX is not a pointer, which REPLACING DATA-POINTER needs");
    refused("INITIALIZE G REPLACING PROGRAM-POINTER BY P", "an item of the category PROGRAM-POINTER cannot be set to P");
}

/// The manual: pointers go up and down within a record, are only equal or not, are made NULL
/// by INITIALIZE without REPLACING, and cannot be in MOVE or DISPLAY.
#[test]
fn pointers() {
    let source = |procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 R.\n 05 A PIC X(4) VALUE 'abcd'.\n 05 B PIC X(4) VALUE 'efgh'.\n01 P USAGE POINTER.\n01 Q USAGE POINTER.\n\
             01 G.\n 05 GP USAGE POINTER.\n 05 GX PIC XX.\n01 H.\n 05 HP USAGE PROGRAM-POINTER.\n 05 HX PIC X.\n01 N PIC 99.\n\
             LINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION.\n{procedure}\n"
        )
    };
    let execute = |procedure: &str| {
        let mut out = Vec::new();
        match run(&lowered_source(&source(procedure)).unwrap(), &mut out, &mut Vec::new()) {
            Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
            other => other.map(|_| ()).unwrap(),
        }
        String::from_utf8(out).unwrap()
    };
    let code = "SET P TO ADDRESS OF R SET P UP BY 4 SET ADDRESS OF L TO P DISPLAY L \
                SET P DOWN BY 2 SET ADDRESS OF L TO P DISPLAY L \
                SET Q TO P INITIALIZE P IF P = NULL DISPLAY 'NULL' END-IF SET P TO Q \
                SET P UP BY 6 SET P DOWN BY 6 SET P UP BY 7.";
    assert_eq!(execute(code), "efgh\ncdef\nNULL\nP would point outside the record which it points into");
    assert_eq!(execute("SET P UP BY 1."), "P would point outside the record which it points into");
    // In a group: REPLACING leaves the pointer as it is, as it names no category of pointers.
    let code = "SET GP TO ADDRESS OF R INITIALIZE G REPLACING ALPHANUMERIC BY 'yy' \
                IF GP = ADDRESS OF R DISPLAY GX END-IF INITIALIZE G REPLACING ALPHANUMERIC BY A \
                IF GP = ADDRESS OF R DISPLAY GX END-IF INITIALIZE G IF GP = NULL DISPLAY '[' GX ']' END-IF.";
    assert_eq!(execute(code), "yy\nab\n[  ]\n");
    // MOVE does what SET does (HRLHLHPDFA02).
    assert_eq!(execute("SET P TO ADDRESS OF R MOVE P TO Q IF Q = ADDRESS OF R DISPLAY 'MOVED' END-IF."), "MOVED\n");
    // HRLHLHPDF40Q: PROGRAM-POINTER is a procedure-pointer, of 4 bytes.
    assert_eq!(execute("MOVE LENGTH OF H TO N DISPLAY N."), "05\n");

    let refused = |procedure: &str, expected: &str| {
        let errors = lowered_source(&source(procedure)).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("DISPLAY P.", "P is a pointer, which can only be in SET, a condition, CALL or USING, not in DISPLAY");
    refused("INITIALIZE G REPLACING OBJECT-REFERENCE BY P.", "P is not an object reference, which REPLACING OBJECT-REFERENCE needs");
    // HRLHLHPDFC03: other sections are only for the dialect OS390.
    refused("SET ADDRESS OF R TO NULL.", "the address of R cannot be set: it has to be a whole record, one of the LINKAGE SECTION");
    refused("IF P < Q DISPLAY 'LESS'.", "addresses can only be equal or not");
}

/// CALLS-1197 (Enterprise COBOL 6.4 Language Reference, p. 443; HRLHLHPDFC03, ED 2.1 en): an item with REDEFINES outside the
/// LINKAGE SECTION gets the whole-record message of SET ADDRESS OF, as a plain item.
#[test]
fn address_of_a_redefining_item_outside_linkage_p443() {
    let source = |item: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 W PIC X(4) VALUE 'WXYZ'.\n01 A PIC X(4).\n01 B {item}.\n01 P USAGE POINTER.\n\
        PROCEDURE DIVISION.\nSET ADDRESS OF B TO ADDRESS OF W.\nDISPLAY B.\n");
    let expected = "the address of B cannot be set: it has to be a whole record, one of the LINKAGE SECTION";
    for item in ["REDEFINES A PIC X(4)", "PIC X(4)"] {
        let errors = lowered_source(&source(item)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)) && !errors.iter().any(|e| e.contains("has REDEFINES")), "{item}: {errors:?}");
    }
}

/// HRLHLHCLANU020: ADDRESS OF can be of an item of the FILE SECTION, at any level.
#[test]
fn pointers_into_records_of_files() {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-pointers", std::process::id()));
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '{}' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
         FD F.\n01 R.\n 05 R1 PIC XX.\n 05 R2 PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n01 P USAGE POINTER.\n\
         LINKAGE SECTION.\n01 L PIC X(4).\nPROCEDURE DIVISION.\n\
         OPEN OUTPUT F MOVE 'abcdef' TO R WRITE R CLOSE F OPEN INPUT F READ F\n\
         SET P TO ADDRESS OF R2 SET ADDRESS OF L TO P DISPLAY L\n\
         SET P DOWN BY 2 SET ADDRESS OF L TO P DISPLAY L SET P UP BY 7 CLOSE F.\n",
        path.display()
    );
    let mut out = Vec::new();
    match run(&lowered_source(&source).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    let _ = std::fs::remove_file(&path);
    assert_eq!(String::from_utf8(out).unwrap(), "cdef\nabcd\nP would point outside the record which it points into");
}

/// A program with a LOCAL-STORAGE SECTION is recursive, also without RECURSIVE (HRLHLHPDFX02,
/// HRLHLHPDF306), and each call has its own; WORKING-STORAGE is shared.
#[test]
fn recursion_by_local_storage() {
    let program = |heading: &str, local: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 N PIC 9(2) VALUE 4.\n01 R PIC 9(4).\nPROCEDURE DIVISION.\n\
             CALL 'F' USING N R\nDISPLAY R\nSTOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. {heading}.\nDATA DIVISION.\n\
             WORKING-STORAGE SECTION.\n01 CALLS PIC 9(2) VALUE 0.\n{local}\
             LINKAGE SECTION.\n01 K PIC 9(2).\n01 V PIC 9(4).\n\
             PROCEDURE DIVISION USING K V.\nADD 1 TO CALLS\n\
             IF K = 1\n  MOVE 1 TO V\n  DISPLAY CALLS\nELSE\n  \
             MOVE K TO L\n  SUBTRACT 1 FROM L GIVING L1\n  CALL 'F' USING L1 V\n  \
             MULTIPLY L BY V\nEND-IF\nGOBACK.\nEND PROGRAM F.\n"
        )
    };
    let local = "LOCAL-STORAGE SECTION.\n01 L PIC 9(2).\n01 L1 PIC 9(2).\n";
    assert_eq!(shown(lowered_source(&program("F", local))), "04\n0024\n");
    // With RECURSIVE but without a LOCAL-STORAGE SECTION the pages do not agree.
    let shared = program("F IS RECURSIVE", "01 L PIC 9(2).\n01 L1 PIC 9(2).\n");
    let e = lowered_source(&shared).unwrap_err();
    assert!(e.iter().any(|e| e.contains("RECURSIVE without a LOCAL-STORAGE SECTION")), "{e:?}");
}

/// TRUNCCALLNAME (HRCDRHCDIR99): the name of the program which CALL calls is cut to so many
/// characters. The manual does not tell whether the names of the programs in the same source are
/// cut as well, and of CANCEL and ENTRY it tells nothing.
#[test]
fn call_names_cut() {
    let source = |set: &str, other: &str, procedure: &str| {
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        set + &lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 N PIC X(12) VALUE \"ABCDEFGHIJ\".\n01 M PIC X(12) VALUE \"ABCDEFGH\".\n\
             PROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n{other}"
        ))
    };
    let short = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ABCDEFGH.\nPROCEDURE DIVISION.\n    DISPLAY \"CALLED\".\n";
    let long = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ABCDEFGHIJ.\nPROCEDURE DIVISION.\n    DISPLAY \"LONG\".\n";
    let run = |set: &str, other: &str, procedure: &str| lowered_as(&source(set, other, procedure), SourceFormat::FIXED, None).map(|p| shown(Ok(p)));
    assert_eq!(run("", short, "    CALL \"ABCDEFGHIJ\"").unwrap(), "there is no program \"ABCDEFGHIJ\"");
    assert_eq!(run("TRUNCCALLNAME\"8\"", short, "    CALL \"ABCDEFGHIJ\"").unwrap(), "CALLED\n");
    assert_eq!(run("TRUNCCALLNAME\"8\"", short, "    CALL N").unwrap(), "CALLED\n");
    assert_eq!(run("TRUNCCALLNAME\"8\"", short, "    MOVE \"ABCDEFGH\" TO N\n    CALL N").unwrap(), "CALLED\n");
    assert_eq!(run("TRUNCCALLNAME\"10\"", short, "    CALL \"ABCDEFGHIJ\"").unwrap(), "there is no program \"ABCDEFGHIJ\"");
    assert_eq!(run("TRUNCCALLNAME\"8\" NOTRUNCCALLNAME", short, "    CALL \"ABCDEFGHIJ\"").unwrap(), "there is no program \"ABCDEFGHIJ\"");
    // The program of the same source has the name which another is cut to.
    let same = "not known whether the names of programs in the same source are cut as well";
    for procedure in ["    CALL \"ABCDEFGHIJ\"", "    CALL \"ABCDEFGH\"", "    CALL N", "    CALL N(1:8)"] {
        let e = run("TRUNCCALLNAME\"8\"", long, procedure).unwrap_err();
        assert!(e.iter().any(|e| e.contains(same)), "{procedure}: {e:?}");
    }
    let e = run("TRUNCCALLNAME\"8\"", short, "    CANCEL \"ABCDEFGHIJ\"").unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: CANCEL with a name of more than 8 characters with TRUNCCALLNAME")), "{e:?}");
    let e = run("TRUNCCALLNAME\"8\"", short, "    CANCEL N").unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: CANCEL with a name of more than 8 characters with TRUNCCALLNAME")), "{e:?}");
    // FOLD-CALL-NAME"UPPER" (HRCDRHCDIR3F): the names are in upper case, as they are anyway
    // without CASE.
    assert_eq!(run("FOLDCALLNAME\"UPPER\"", short, "    CALL \"abcdefgh\"").unwrap(), "CALLED\n");
    assert_eq!(run("FOLDCALLNAME\"UPPER\"", short, "    MOVE \"abcdefgh\" TO N\n    CALL N(1:8)").unwrap(), "CALLED\n");
    // FOLD-CALL-NAME"LOWER": all of them in lower case, PROGRAM-ID as well.
    assert_eq!(run("FOLDCALLNAME\"LOWER\"", short, "    CALL \"AbcdefGH\"").unwrap(), "CALLED\n");
    assert_eq!(run("FOLD-CALL-NAME\"LOWER\"", short, "    MOVE \"ABCDEFGH\" TO N\n    CALL N(1:8)").unwrap(), "CALLED\n");
}

/// ZEROLENGTHFALSE (HRCDRHCDIR7G): all comparisons between two groups of length 0, and between
/// an item of length 0 and a figurative constant, are false, whatever the relation.
#[test]
fn zero_length_false() {
    let data = "01 N PIC 9 VALUE {n}.\n01 A.\n   05 F PIC X OCCURS 0 TO 3 TIMES DEPENDING ON N.\n\
                01 B.\n   05 G PIC X OCCURS 0 TO 3 TIMES DEPENDING ON N.";
    let run = |set: &str, n: u8, relation: &str| {
        let source = fixed(set, &data.replace("{n}", &n.to_string()), &format!("    IF A {relation} B DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF\n    IF A {relation} SPACES DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF"));
        shown(Ok(lowered_as(&source, SourceFormat::FIXED, None).unwrap()))
    };
    for relation in ["=", "<>", "<", ">", "<=", ">="] {
        let is_true = matches!(relation, "=" | "<=" | ">=");
        let (first, second) = if is_true { ("Y", "Y") } else { ("N", "N") };
        assert_eq!(run("", 0, relation), format!("{first}\n{second}\n"), "without, N = 0, {relation}");
        assert_eq!(run("ZEROLENGTHFALSE", 0, relation), "N\nN\n", "with, N = 0, {relation}");
        assert_eq!(run("ZEROLENGTHFALSE", 2, relation), format!("{first}\n{second}\n"), "with, N = 2, {relation}");
        assert_eq!(run("ZEROLENGTHFALSE NOZEROLENGTHFALSE", 0, relation), format!("{first}\n{second}\n"), "without again, N = 0, {relation}");
    }
    // Not for items which cannot have the length 0.
    let source = fixed("ZEROLENGTHFALSE", "01 A PIC XX VALUE \"  \".\n01 B PIC XX VALUE \"  \".", "    IF A = B DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF");
    assert_eq!(shown(Ok(lowered_as(&source, SourceFormat::FIXED, None).unwrap())), "Y\n");
}

/// SYNCHRONIZED is documentary only with NOIBMCOMP, the default (HRLHLHPDF40N), and with IBMCOMP puts
/// COMP items on the boundary of their size of 2, 4 or 8 bytes (lhclan of Server Express 4.0 SP2,
/// HRLHLHCLANU936). Pointers with SYNC under IBMCOMP are refused: "padding bytes can be generated"
/// (HRLHLHCLANU944), and no page tells how many.
#[test]
fn synchronized_items() {
    let data = "01 G.\n   05 A PIC X.\n   05 B PIC S9(5) COMP SYNC.\n   05 C PIC X.\n   05 P POINTER SYNC.";
    let length = |options: &str| {
        let source = fixed(options, data, "    MOVE -12345 TO B\n    DISPLAY LENGTH OF G \" \" B");
        shown(Ok(lowered_as(&source, SourceFormat::FIXED, None).unwrap()))
    };
    assert_eq!(length(""), "000000009 -12345\n");
    let source = fixed("IBMCOMP", data, "    DISPLAY LENGTH OF G");
    let errors = lowered_as(&source, SourceFormat::FIXED, None).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the length of G is not known")), "{errors:?}");
    let data = "01 G.\n   05 A PIC X.\n   05 B PIC S9(5) COMP SYNC.\n   05 C PIC X.";
    let source = fixed("", data, "    MOVE -12345 TO B\n    DISPLAY LENGTH OF G \" \" B");
    assert_eq!(shown(Ok(lowered_as(&source, SourceFormat::FIXED, None).unwrap())), "000000005 -12345\n");
    let source = fixed("IBMCOMP", data, "    MOVE -12345 TO B\n    DISPLAY LENGTH OF G \" \" B");
    assert_eq!(shown(Ok(lowered_as(&source, SourceFormat::FIXED, None).unwrap())), "000000009 -12345\n");
}

/// NOMF (HRCDRHCDIR4E): with LANGLEVEL"10" and below data names are cut to 30 characters, and
/// the page does not tell which level NOLANGLEVEL is.
#[test]
fn no_mf_names() {
    let of = |length: usize| "A".repeat(length);
    let source = |set: &str, length: usize| fixed(set, &format!("01 {} PIC X.", of(length)), "    DISPLAY \"OK\"");
    assert_eq!(shown(Ok(lowered_as(&source("NOMF", 30), SourceFormat::FIXED, None).unwrap())), "OK\n");
    let e = lowered_as(&source("NOMF", 31), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: the name AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA, which has more than 30 characters, with NOMF")), "{e:?}");
    assert_eq!(shown(Ok(lowered_as(&source("", 31), SourceFormat::FIXED, None).unwrap())), "OK\n");
    assert_eq!(shown(Ok(lowered_as(&source("NOMF MF", 31), SourceFormat::FIXED, None).unwrap())), "OK\n");
}

/// MF"n", MFLEVEL"n" and LANGLEVEL"n" (HRCDRHCDIR4E): every level runs. Up to 10 data names are cut to 30 characters, so
/// a longer one is refused, also that of a condition, an index and a constant; not the name of a paragraph.
#[test]
fn levels_of_micro_focus_hrcdrhcdir4e() {
    let of = |length: usize| "A".repeat(length);
    let source = |set: &str, data: &str| fixed(set, data, "    DISPLAY \"OK\"");
    let run = |set: &str, data: &str| lowered_as(&source(set, data), SourceFormat::FIXED, None).map(|p| shown(Ok(p)));
    for name in ["MF", "MFLEVEL", "LANGLEVEL"] {
        for level in 1..=24 {
            assert_eq!(run(&format!("{name}\"{level}\""), &format!("01 {} PIC X.", of(30))).unwrap(), "OK\n", "{name} {level}");
        }
        assert_eq!(run(&format!("{name}\"11\""), &format!("01 {} PIC X.", of(31))).unwrap(), "OK\n", "{name}");
        for data in ["01 {} PIC X.", "01 B PIC X.\n   88 {} VALUE \"A\".", "01 T.\n   05 E PIC X OCCURS 2\n      INDEXED BY {}.", "78 {} VALUE 1."] {
            let e = run(&format!("{name}\"10\""), &data.replace("{}", &of(31))).unwrap_err();
            let expected = format!("not supported: the name {}, which has more than 30 characters, of which only so many count with MF, MFLEVEL or LANGLEVEL \"10\" and below (HRCDRHCDIR4E)", of(31));
            assert!(e.iter().any(|e| e.contains(&expected)), "{name} {data}: {e:?}");
        }
        // Above the level of the release or no level at all nothing runs.
        for level in ["0", "25", "X"] {
            assert!(run(&format!("{name}\"{level}\""), "01 A PIC X.").is_err(), "{name} {level}");
        }
    }
    let paragraph = fixed("MF\"10\"", "01 A PIC X.", &format!("    PERFORM P-{0}\n    STOP RUN.\nP-{0}.\n    DISPLAY \"P\"", of(29)));
    assert_eq!(lowered_as(&paragraph, SourceFormat::FIXED, None).map(|p| shown(Ok(p))).unwrap(), "P\n");
}

/// DPC-IN-SUBSCRIPT (HRCDRHCDIRCG): with DECIMAL-POINT IS COMMA, a comma between digits in a
/// subscript is a decimal point.
#[test]
fn decimal_point_in_subscripts() {
    let source = |set: &str, subscript: &str| {
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        set + &lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
             SPECIAL-NAMES. DECIMAL-POINT IS COMMA.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 T.\n   05 E OCCURS 3.\n      10 F PIC X OCCURS 3.\nPROCEDURE DIVISION.\n\
             MOVE \"ABCDEF\" TO T\n    DISPLAY F({subscript})\n    STOP RUN."
        ))
    };
    let run = |set: &str, subscript: &str| lowered_as(&source(set, subscript), SourceFormat::FIXED, None).map(|p| shown(Ok(p)));
    assert_eq!(run("", "1,2").unwrap(), "B\n");
    assert_eq!(run("DPCINSUBSCRIPT", "1, 2").unwrap(), "B\n");
    assert_eq!(run("DPCINSUBSCRIPT", "1 ,2").unwrap(), "B\n");
    let e = run("DPCINSUBSCRIPT", "1,2").unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: a comma between digits in subscripts with DPC-IN-SUBSCRIPT")), "{e:?}");
    // Without DECIMAL-POINT IS COMMA the directive does nothing.
    let source = fixed("DPCINSUBSCRIPT", "01 T.\n   05 E OCCURS 3.\n      10 F PIC X OCCURS 3.", "    MOVE \"ABCDEF\" TO T\n    DISPLAY F(1,2)");
    assert_eq!(shown(Ok(lowered_as(&source, SourceFormat::FIXED, None).unwrap())), "B\n");
}

/// Without the platform in the rules, or the code page of the source, DBCS items and literals are
/// refused, as the default of DBCS is DBCS"3" on Windows and NODBCS on UNIX (HRCDRHCDIR2I), and the
/// DBCS space and the bytes of literals come from the code page (HRLHLHEDBC0N); with NODBCS, as no page
/// tells what they are then. What they do when both are known is in `micro_focus_dbcs.rs`.
#[test]
fn dbcs_needs_the_platform_and_code_page() {
    let data = "01 N PIC N(2).\n01 G PIC G(2) USAGE DISPLAY-1.\n01 X PIC X(4).";
    for set in ["", "NODBCS", "NODBCHECK", "NODBSPACE", "NODBCS NODBCHECK NODBSPACE", "DBCS\"3\"", "DIALECT\"MF\"", "DIALECT\"ANS85\""] {
        for procedure in ["    MOVE SPACES TO N", "    MOVE SPACES TO G", "    DISPLAY N\"ab\"", "    DISPLAY G\"ab\"", "    MOVE N\"ab\" TO X"] {
            let e = lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None).unwrap_err();
            let reasons = ["the rules do not tell the platform", "NODBCS is in effect", "the code page of DBCS characters is not known", "only in VALUE, MOVE"];
            assert!(e.iter().any(|e| reasons.iter().any(|r| e.contains(r))), "{set} / {procedure}: {e:?}");
        }
    }
}

/// National items of Micro Focus are refused, whatever NATIONAL and NSYMBOL say. The manuals tell
/// the national figurative constants (HRLHLHCLANU014F004), the padding of justified items with
/// NX"0020" (HRLHLHPDF40B), and that NATIONAL"2" allows numbers and edited items with USAGE
/// NATIONAL, "1" being the default (GUID-485FD903); but not how they are compared (HRLHLHPDF60C)
/// or converted, and USAGE and HRLHLHCLANU950 do not agree on what PIC N is. PIC N without USAGE is DBCS
/// with NSYMBOL"DBCS", the default (HRCDRHCDIR8A), see `dbcs_needs_the_platform_and_code_page`.
#[test]
fn national_items_are_refused() {
    let items = ["01 N PIC N(4) USAGE NATIONAL.", "01 N PIC N(4) USAGE NATIONAL JUSTIFIED.", "01 N PIC N(4).", "01 N PIC 9(4) USAGE NATIONAL."];
    for set in ["", "NATIONAL\"1\"", "NATIONAL\"2\"", "NSYMBOL\"NATIONAL\"", "NSYMBOL\"DBCS\""] {
        for data in items {
            for procedure in ["    MOVE SPACES TO N", "    MOVE \"AB\" TO N", "    IF N = SPACES DISPLAY \"S\" END-IF"] {
                let e = lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None).unwrap_err();
                let is_dbcs = data == "01 N PIC N(4)." && !set.starts_with("NSYMBOL\"NATIONAL");
                let reason = if is_dbcs { "the rules do not tell the platform" } else { "only for IBM" };
                assert!(e.iter().any(|e| e.contains(reason)), "{set} / {data} / {procedure}: {e:?}");
            }
        }
    }
}

/// TYPEDEF and USAGE with the name of a type, as the manual of Visual COBOL 11.0 has them
/// (HRLHLHPDF40P, HRLHLHPDF40Q, and the example of HRLHLHEXAM0G).
#[test]
fn types_of_micro_focus() {
    let data = "01 STRUCT-1 TYPEDEF.\n   05 PART-1 PIC X(20).\n   05 PART-2 PIC X(10).\n\
                01 USHORT PIC 9(4) COMP-5 TYPEDEF.\n\
                01 A.\n   05 B STRUCT-1.\n   05 X USHORT.";
    let run = |data: &str, procedure: &str| lowered_as(&fixed("", data, procedure), SourceFormat::FIXED, None).map(|p| shown(Ok(p)));
    assert_eq!(run(data, "    MOVE \"Hello\" TO PART-1 OF B\n    MOVE 42 TO X\n    DISPLAY PART-1 OF B\n    DISPLAY PART-2 OF B\n    DISPLAY X").unwrap(), "Hello               \n          \n00042\n");
    // The type itself is not a data item.
    let e = run(data, "    DISPLAY STRUCT-1").unwrap_err();
    assert!(e.iter().any(|e| e.contains("STRUCT-1 is a type, which is not a data item")), "{e:?}");
    // VALUE is not for the items in a type, and not beside USAGE with the name of a type.
    let e = run("01 S TYPEDEF.\n   05 A PIC X(5) VALUE \"brown\".\n01 X USAGE S.", "    DISPLAY A OF X").unwrap_err();
    assert!(e.iter().any(|e| e.contains("VALUE cannot be given in A, which is in a type")), "{e:?}");
    let e = run("01 S TYPEDEF.\n   05 A PIC X(5).\n01 X USAGE S VALUE \"brown\".", "    DISPLAY A OF X").unwrap_err();
    assert!(e.iter().any(|e| e.contains("VALUE cannot be given beside USAGE S")), "{e:?}");
}

/// TYPEDEF at level 77 on an elementary item, as at level 01: the example of call prototypes has "Level 77's that
/// map all the basic C data types to COBOL typedefs" (HRLHLHEXAM02, HRLHLHEXAM01), and h2cpy writes them so
/// (prh2cp); only the syntax rule of HRLHLHPDF40P says level 01 (T0549, T0550). A level-05 TYPEDEF is not run.
#[test]
fn typedef_at_level_77_hrlhlhexam02() {
    let data = "77 USHORT PIC 9(4) COMP-5 TYPEDEF.\n77 INT PIC S9(9) COMP-5 IS TYPEDEF.\n\
                01 A.\n   05 X USHORT.\n   05 N USAGE INT.\n77 Y USAGE USHORT.";
    let run = |data: &str, procedure: &str| lowered_as(&fixed("", data, procedure), SourceFormat::FIXED, None).map(|p| shown(Ok(p)));
    let procedure = "    MOVE 42 TO X\n    MOVE 7 TO Y\n    MOVE -5 TO N\n    DISPLAY X\n    DISPLAY Y";
    assert_eq!(run(data, procedure).unwrap(), "00042\n00007\n");
    let e = run(data, "    DISPLAY USHORT").unwrap_err();
    assert!(e.iter().any(|e| e.contains("USHORT is a type, which is not a data item")), "{e:?}");
    let e = run("01 G.\n   05 S PIC 9 TYPEDEF.\n01 X PIC 9.", "    DISPLAY X").unwrap_err();
    assert!(e.iter().any(|e| e.contains("TYPEDEF is only for an item of level 01 or 77, not of level 05")), "{e:?}");
    // A level-77 TYPEDEF stays elementary: an item of level 05 after it has no level 01 item, as after any level 77 item.
    let e = run("77 T IS TYPEDEF.\n   05 A PIC 9.\n01 X USAGE T.", "    DISPLAY A OF X").unwrap_err();
    assert!(e.iter().any(|e| e.contains("level 05 item without a level 01 item")), "{e:?}");
}

/// A numeric literal which CALL passes BY REFERENCE or BY CONTENT: an integer of 32 bits, in
/// COMP-X if it is not negative and in COMP if it is, without the decimal point (HRLHLHPDF804 of
/// Visual COBOL 6.0 to 11.0).
#[test]
fn numeric_literals_passed() {
    let source = |sub: &str, call: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    {call}\n    STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 D PIC 9(10).\n\
             LINKAGE SECTION.\n{sub}\nPROCEDURE DIVISION USING P.\n    {}\n",
            if sub.contains("COMP-X") { "MOVE P TO D\n    DISPLAY D" } else { "DISPLAY P" }
        ))
    };
    let run = |sub: &str, call: &str| lowered_as(&source(sub, call), SourceFormat::FIXED, None).map(|p| shown(Ok(p)));
    let signed = "01 P PIC S9(9) COMP.";
    // Of COMP-X nothing is shown: the number is moved to an item of 10 digits.
    let unsigned = "01 P PIC 9(9) COMP-X.";
    assert_eq!(run(signed, "CALL \"S\" USING 42").unwrap(), "+000000042\n");
    assert_eq!(run(signed, "CALL \"S\" USING BY CONTENT 42").unwrap(), "+000000042\n");
    // The decimal point is ignored.
    assert_eq!(run(signed, "CALL \"S\" USING 1.5").unwrap(), "+000000015\n");
    assert_eq!(run(signed, "CALL \"S\" USING BY CONTENT -1.5").unwrap(), "-000000015\n");
    assert_eq!(run(unsigned, "CALL \"S\" USING 42").unwrap(), "0000000042\n");
    // A negative one is in COMP, which an item without a sign takes for a large number.
    assert_eq!(run(unsigned, "CALL \"S\" USING -1").unwrap(), "4294967295\n");
    let e = run(signed, "CALL \"S\" USING 12345678901").unwrap_err();
    assert!(e.iter().any(|e| e.contains("does not fit in the 32 bits")), "{e:?}");
    // Also with addresses of 8 bytes: the sentence of 804 has no condition, unlike that on BY VALUE.
    let wide = |sub: &str, call: &str| lowered_as(&source(sub, call), SourceFormat::FIXED, Some(8)).map(|p| shown(Ok(p)));
    assert_eq!(wide(signed, "CALL \"S\" USING 42").unwrap(), "+000000042\n");
}

/// BACK and FORE in place of BACKGROUND-COLOR and FOREGROUND-COLOR are in no manual, so a
/// program with them is not executed; BACKGROUND-COLOR is (HRLHLHDMSO01U909, U910).
#[test]
fn short_colours_are_refused() {
    let source = |display: &str| {
        format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n{display}\nSTOP RUN.\n")
    };
    let errors = lowered_source(&source("DISPLAY (1, 1) SPACES WITH BACK 1 FORE 7.")).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: BACK, which is in no manual")), "{errors:?}");
    assert!(lowered_source(&source("DISPLAY (1, 1) SPACES WITH BACKGROUND-COLOR 1 FOREGROUND-COLOR 7.")).is_ok());
}

/// The Programmer's Guide of Object COBOL 4.1 (prdevc.htm, Function Names and Printer
/// Channels): on DOS, Windows and OS/2, a WRITE which references C01 to C12, S01 to S05 or
/// CSP acts as if the AFTER 1 phrase had been specified, also where it says BEFORE.
#[test]
fn names_for_channels() {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-channels", std::process::id()));
    let source = |advancing: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
             SPECIAL-NAMES.\n C01 IS CH1 C12 IS CH12 S05 IS POCKET CSP IS SAME.\n\
             INPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO '{}'.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R PIC X.\nPROCEDURE DIVISION.\n\
             OPEN OUTPUT F WRITE R FROM 'a' AFTER 1 WRITE R FROM 'b' {advancing} CLOSE F.\n",
            path.display()
        )
    };
    let execute = |advancing: &str| {
        let _ = std::fs::remove_file(&path);
        let mut out = Vec::new();
        run(&lowered_source(&source(advancing)).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        content
    };
    for advancing in [
        "AFTER ADVANCING CH1", "BEFORE ADVANCING CH1", "AFTER ADVANCING CH12", "BEFORE ADVANCING CH12",
        "AFTER ADVANCING POCKET", "BEFORE ADVANCING POCKET", "AFTER ADVANCING SAME", "BEFORE ADVANCING SAME",
    ] {
        assert_eq!(execute(advancing), "\na\nb\n", "{advancing}");
    }
}

/// A concatenation expression of managed COBOL is refused with the reason: what ToString or
/// toString gives for an item or a number no manual tells (GUID-CF8F85BD of Visual COBOL 8.0).
#[test]
fn concatenation_of_managed_cobol() {
    let data = "01 T.\n    05 C PIC X(5) OCCURS 2.\n01 I PIC 9 VALUE 1.\n01 S PIC X(9).";
    let why = "a concatenation expression of managed COBOL, as the manuals do not tell what ToString or toString gives for its operands";
    refused(data, "DISPLAY C(I) & \": \".", &format!("not supported: C(I) & \": \", {why}"));
    refused(data, "SET S TO C(1) & C(2).", why);
}

/// A concatenation expression of literals and constants is one literal with their values one
/// after the other; a figurative constant is one character of the class of the others, and none
/// is a number or has ALL; at most 160 characters (HRLHLHCLANU014F006).
#[test]
fn concatenation_of_literals() {
    let data = "78 K VALUE \"KL\".\n78 NUM VALUE 5.\n01 A PIC X(6).";
    check(data, "DISPLAY \"AB\" & \"CD\".", "ABCD\n");
    check(data, "MOVE \"X\" & SPACE & \"Y\" TO A DISPLAY A \"|\".", "X Y   |\n");
    check(data, "DISPLAY \"A\" & K & \"B\".", "AKLB\n");
    check(data, "DISPLAY K & \"M\".", "KLM\n");
    check(data, "DISPLAY QUOTE & \"Q\" & QUOTE.", "\"Q\"\n");
    check(data, "DISPLAY ZERO & ZERO.", "00\n");
    check(data, "IF \"AB\" & \"C\" = \"ABC\" DISPLAY \"YES\".", "YES\n");
    refused(data, "DISPLAY \"A\" & ALL \"B\".", "a figurative constant with ALL");
    refused(data, "DISPLAY \"A\" & NUM.", "is a number");
    let long = format!("\"{}\"", "A".repeat(80));
    refused(data, &format!("DISPLAY {long} &\n {long} & \"A\"."), "it can have 160 at most");
}

/// H"nn" is a numeric literal of the binary value of its hexadecimal digits, 2 to 16 of them, an even
/// number (HRLHLHCLANU014F002; lrclan of Object COBOL 4.1 to Net Express 6.0). What DISPLAY shows of
/// it the page does not tell.
#[test]
fn hexadecimal_numeric_literals() {
    let data = "01 B PIC 9(5) COMP-5 VALUE H\"8AE9\".\n01 N PIC 9(20).\n78 K VALUE H\"FF\".";
    check(data, "DISPLAY B.", "035561\n");
    check(data, "MOVE H\"FFFFFFFFFFFFFFFF\" TO N DISPLAY N.", "18446744073709551615\n");
    check(data, "COMPUTE N = H\"0A\" + K DISPLAY N.", "00000000000000000265\n");
    check(data, "IF B = H\"8AE9\" DISPLAY \"YES\".", "YES\n");
    refused(data, "MOVE H\"ABC\" TO N.", "HRLHLHCLANU014F002");
    refused(data, "MOVE H\"001122334455667788\" TO N.", "HRLHLHCLANU014F002");
    refused(data, "MOVE H\"0G\" TO N.", "HRLHLHCLANU014F002");
    refused(data, "DISPLAY H\"0A\".", "DISPLAY of a hexadecimal numeric literal");
}

/// A VALUE on COMP-5 is limited by the bytes, not the 9s: "the value that can be stored is limited
/// to the largest binary number for which the allocated storage has space" (HRLHLHCLANU943), and
/// the VALUE is in "the range of values indicated by the PICTURE clause or the USAGE clause"
/// (HRLHLHPDF40R). H"8AE9" is the number 35561 (HRLHLHCLANU014F002), stored in the order of
/// COMP-5, little-endian on Windows on Intel (byte-order in MF-run.toml).
#[test]
fn mf_comp5_value_above_picture_fits_storage_hrlhlhclanu943() {
    let data = "01 N PIC 9(4) COMP-5 VALUE H\"8AE9\".\n01 R REDEFINES N PIC X(2).";
    check(data, "DISPLAY N.", "35561\n");
    check(data, "IF R = X\"E98A\" DISPLAY \"E98A\" END-IF.", "E98A\n");
    // An alphanumeric picture: two bytes, whatever its digits are taken to be.
    check("01 X PIC X(2) COMP-5 VALUE 65535.\n01 R REDEFINES X PIC X(2).", "IF R = X\"FFFF\" DISPLAY \"FFFF\" END-IF.", "FFFF\n");
    refused("01 X PIC X(2) COMP-5 VALUE 70000.", "GOBACK.", "the VALUE does not fit the 2 bytes of the COMP-5 or COMP-X item (HRLHLHCLANU943)");
}

/// HRLHLHCLANU943: a decimal VALUE is limited by the same bytes, 0 to 65535 in two.
#[test]
fn mf_comp5_value_decimal_above_picture_hrlhlhclanu943() {
    check("01 N PIC 9(4) COMP-5 VALUE 65535.", "DISPLAY N.", "65535\n");
    refused("01 N PIC 9(4) COMP-5 VALUE 65536.", "DISPLAY N.", "the VALUE does not fit the 2 bytes of the COMP-5 or COMP-X item (HRLHLHCLANU943)");
    refused("01 N PIC 9(2) COMP-5 VALUE 256.", "DISPLAY N.", "the VALUE does not fit the 1 byte of");
    // Signed: two's complement in the bytes, down to -32768.
    check("01 N PIC S9(4) COMP-5 VALUE -32768.\n01 R REDEFINES N PIC X(2).", "IF R = X\"0080\" DISPLAY \"0080\" END-IF.", "0080\n");
}

/// HRLHLHCLANU943 with a sign: a signed item of two bytes holds -32768 to 32767, so 35561 is too
/// large. HRLHLHPDF40R: no negative VALUE without a sign, and no non-zero digit truncated.
#[test]
fn mf_comp5_signed_value_beyond_storage_refused_hrlhlhclanu943() {
    refused("01 N PIC S9(4) COMP-5 VALUE H\"8AE9\".", "DISPLAY N.", "the VALUE does not fit the 2 bytes of the COMP-5 or COMP-X item (HRLHLHCLANU943)");
    refused("01 N PIC S9(4) COMP-5 VALUE 32768.", "DISPLAY N.", "(HRLHLHCLANU943)");
    refused("01 N PIC 9(4) COMP-5 VALUE -1.", "DISPLAY N.", "the VALUE is negative, and the PICTURE has no sign (HRLHLHPDF40R)");
    refused("01 N PIC 9(2)V9 COMP-5 VALUE 1.25.", "DISPLAY N.", "they are not zeros (HRLHLHPDF40R)");
    // Zeros after the decimal places of the picture are no loss.
    check("01 N PIC 9(2)V9 COMP-5 VALUE 1.50.\n01 E PIC 9(2).9.", "MOVE N TO E DISPLAY E.", "01.5\n");
}

/// COMP-X is under the same rule (HRLHLHCLANU943); the manuals' own examples have VALUEs above
/// the 9s: `05 row-number pic 99 comp-x value 255.` (uisckb.htm, Server Express 4.0 SP2) and
/// `03 filler pic 9(2) comp-x value 126.` (uiadis.htm). COMP-X is big-endian.
#[test]
fn mf_compx_value_above_picture_uisckb() {
    let data = "01 X PIC 99 COMP-X VALUE 255.\n01 R REDEFINES X PIC X.\n01 Y PIC 9(2) COMP-X VALUE 126.\n\
                01 Z PIC 9(4) COMP-X VALUE H\"8AE9\".\n01 S REDEFINES Z PIC X(2).\n01 D PIC 9(5).";
    check(data, "MOVE X TO D DISPLAY D.", "00255\n");
    check(data, "IF R = X\"FF\" DISPLAY \"FF\" END-IF.", "FF\n");
    check(data, "MOVE Y TO D DISPLAY D.", "00126\n");
    check(data, "IF S = X\"8AE9\" DISPLAY \"8AE9\" END-IF.", "8AE9\n");
    refused("01 X PIC 99 COMP-X VALUE 256.", "GOBACK.", "the VALUE does not fit the 1 byte of the COMP-5 or COMP-X item (HRLHLHCLANU943)");
}

/// COMP (TRUNC"ANSI", the default, HRCDRHCDIR73) keeps the limit of the picture for its VALUE
/// (HRLHLHPDF40R): only COMP-5 and COMP-X hold what their bytes hold.
#[test]
fn mf_comp_value_above_picture_still_refused_hrlhlhpdf40r() {
    refused("01 N PIC 9(4) COMP VALUE H\"8AE9\".", "DISPLAY N.", "the VALUE does not fit the PICTURE");
    refused("01 N PIC 9(4) BINARY VALUE 10000.", "DISPLAY N.", "the VALUE does not fit the PICTURE");
    refused("01 N PIC 9(4) COMP-3 VALUE 10000.", "DISPLAY N.", "the VALUE does not fit the PICTURE");
    refused("01 N PIC 9(4) VALUE 10000.", "DISPLAY N.", "the VALUE does not fit the PICTURE");
}

/// In VALUE, also of a constant of level 78 (HRLHLHCLANU014F006: wherever a literal of its class can be).
#[test]
fn concatenation_of_literals_in_value() {
    check("01 A PIC X(6) VALUE \"AB\" & \"CD\".", "DISPLAY A \"|\".", "ABCD  |\n");
    check("78 K VALUE \"A\" & \"B\".\n01 A PIC X(4).", "MOVE K TO A DISPLAY A \"|\" K.", "AB  |AB\n");
}

/// SIGN"EBCDIC" (HRCDRHCDIR61): the sign in a digit is a character of the table of
/// HRLHLHCLANU933, also for positive numbers. Without it, the digit of a positive number is as
/// it is, and that of a negative one has the bit 0x40.
#[test]
fn signs_of_ibm() {
    let data = "01 N PIC S9(3).\n01 X REDEFINES N PIC X(3).\n01 L PIC S9(3) SIGN LEADING.\n01 Y REDEFINES L PIC X(3).\n01 E PIC -9(3).";
    let procedure = "    MOVE -125 TO N MOVE 125 TO L DISPLAY X ' ' Y\n    MOVE N TO E DISPLAY E\n    MOVE '12C' TO X MOVE N TO E DISPLAY E\n\
                     \x20   IF N NUMERIC DISPLAY 'NUMERIC' END-IF\n    MOVE '123' TO X IF N NOT NUMERIC DISPLAY 'NOT NUMERIC' END-IF";
    let execute = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("SIGN\"EBCDIC\""), "12N A25\n-125\n 123\nNUMERIC\nNOT NUMERIC\n");
    // Without it, C is no sign, and the program ends (run.invalid-zoned).
    let ended = "12u 125\n-125\nN does not have a valid number in it, but X\"313243\" (error 163, COBRT163: the characters of a numeric item do not agree with its picture)";
    assert_eq!(execute(""), ended);
    // CHARSET"ASCII" sets SIGN"ASCII" again.
    assert_eq!(execute("SIGN\"EBCDIC\" CHARSET\"ASCII\""), ended);
}

/// The other values of SIGN (HRCDRHCDIR61): the characters of acu, mbp and realia are those of
/// the table of the Reference Manual of ACUCOBOL-GT 8.1.3 (5-69, 5-70), whose options -Dca, -Dcb
/// and -Dcr the page names in the same words, as its packed signs for acu. ncr has B for positive
/// packed numbers, vax C for those without a sign.
#[test]
fn other_signs() {
    let data = "01 N PIC S9(3).\n01 X REDEFINES N PIC X(3).\n01 P PIC S9(3) COMP-3.\n01 Q REDEFINES P PIC X(2).\n\
                01 U PIC 9(3) COMP-3.\n01 V REDEFINES U PIC X(2).\n01 E PIC -9(3).";
    let procedure = "    MOVE -125 TO N DISPLAY X MOVE N TO E DISPLAY E\n    MOVE 125 TO P DISPLAY FUNCTION HEX-OF(Q)\n\
                     \x20   MOVE 125 TO U DISPLAY FUNCTION HEX-OF(V)\n    MOVE -125 TO P DISPLAY FUNCTION HEX-OF(Q)";
    let execute = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("SIGN\"ACU\""), "12N\n-125\n125F\n125F\n125D\n");
    assert_eq!(execute("SIGN\"MBP\""), "12E\n-125\n125C\n125F\n125D\n");
    assert_eq!(execute("SIGN\"REALIA\""), "12%\n-125\n125C\n125F\n125D\n");
    assert_eq!(execute("SIGN\"NCR\""), "12N\n-125\n125B\n125F\n125D\n");
    assert_eq!(execute("SIGN\"VAX\""), "12N\n-125\n125C\n125C\n125D\n");
}

/// Where the sign is without a SIGN clause: by NUMERIC SIGN (HRLHLHPDF205), or else by the
/// directive SIGN (HRCDRHCDIR61).
#[test]
fn numeric_sign() {
    let data = "01 G.\n    05 A PIC S99 VALUE -12.\n    05 B PIC S99 SIGN LEADING VALUE -12.";
    let source = |set: &str, names: &str| {
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        let names = if names.is_empty() { String::new() } else { format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    {names}.\n") };
        let lines = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{names}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n    DISPLAY G.");
        set + &lines.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let execute = |set: &str, names: &str| shown(lowered_as(&source(set, names), SourceFormat::FIXED, None));
    assert_eq!(execute("", ""), "1rq2\n");
    assert_eq!(execute("", "NUMERIC SIGN IS TRAILING SEPARATE"), "12-q2\n");
    assert_eq!(execute("", "NUMERIC SIGN LEADING SEPARATE CHARACTER"), "-12q2\n");
    assert_eq!(execute("SIGN\"LEADING\"", ""), "q2q2\n");
    assert_eq!(execute("SIGN\"TRAILING-SEPARATE\"", ""), "12-q2\n");
    assert_eq!(execute("SIGN\"LEADING-SEPARATE\"", "NUMERIC SIGN TRAILING"), "1rq2\n");
}

/// FDCLEAR (HRCDRHCDIR35): after each WRITE the record area has the value of DEFAULTBYTE, also
/// after one for a closed file; not for a file with SAME RECORD AREA, nor after REWRITE.
#[test]
fn record_cleared_after_write() {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-fdclear", std::process::id()));
    let source = |set: &str, same: &str, procedure: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\n\
             SELECT G ASSIGN TO 'unused' ORGANIZATION LINE SEQUENTIAL.\n{same}DATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R PIC X(4).\n01 Q PIC X(2).\nFD G.\n01 RG PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
             PROCEDURE DIVISION.\n{procedure}\n",
            path.display()
        )
    };
    let execute = |set: &str, same: &str| {
        let procedure = "OPEN OUTPUT F MOVE 'ABCD' TO R WRITE R DISPLAY '[' R ']' MOVE 'XY' TO Q WRITE Q DISPLAY '[' R ']' \
                         CLOSE F WRITE R DISPLAY S '[' R ']' STOP RUN.";
        shown(lowered_unix(&source(set, same, procedure), SourceFormat::FREE))
    };
    assert_eq!(execute("", ""), "[ABCD]\n[XYCD]\n48[XYCD]\n");
    assert_eq!(execute("$SET FDCLEAR\n", ""), "[    ]\n[    ]\n48[    ]\n");
    assert_eq!(execute("$SET FDCLEAR\"1\" DEFAULTBYTE\"0\"\n", ""), "[\0\0\0\0]\n[\0\0\0\0]\n48[\0\0\0\0]\n");
    assert_eq!(execute("$SET FDCLEAR\n", "I-O-CONTROL.\nSAME RECORD AREA FOR F G.\n"), "[ABCD]\n[XYCD]\n48[XYCD]\n");
    assert_eq!(execute("$SET FDCLEAR NOFDCLEAR\n", ""), "[ABCD]\n[XYCD]\n48[XYCD]\n");
    let _ = std::fs::remove_file(&path);
    for (set, why) in [
        ("$SET FDCLEAR\"2\"\n", "not supported: the option FDCLEAR\"2\", as the manual does not tell whether"),
        ("$SET FDCLEAR\"3\"\n", "not supported: the option FDCLEAR\"3\", as the manual does not tell which files are print files"),
    ] {
        let errors = lowered_source(&source(set, "", "STOP RUN.")).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    }
}

/// Parameterized sections, with the examples of GUID-B798A606 of Visual COBOL 9.0 and the
/// output it gives for them. Example 2 there shows "i0 =" for "i1 =", and example 6 one digit
/// less than BINARY-LONG has. Example 4 writes `b(a(8,9 + c(5)))`, where `8,9` is a decimal, as a
/// comma is a separator only with a space after it (HRLHLHCLANU904); its output is for two arguments.
#[test]
fn parameterized_sections() {
    let one = "declare i0 as binary-long perform m2(3) returning i0 display \"i0 = \" i0\n\
               declare i1 as binary-long = m2(4) display \"i1 = \" i1 goback.\n\
               m2 section (i1 as binary-long) returning ret as binary-long.\ncompute ret = i1 + 1.";
    check("", one, "i0 = +0000000004\ni1 = +0000000005\n");
    let two = "declare i1 as binary-long = m1() display \"i1 = \" i1\n\
               declare i2 as binary-long = m2(4) display \"i2 = \" i2 goback.\n\
               m1 section() returning ret as binary-long.\nmove 103 to ret.\n\
               m2 section(i1 as binary-long) returning ret as binary-long.\nadd 1 to i1 giving ret.";
    check("", two, "i1 = +0000000103\ni2 = +0000000005\n");
    let three = "display a(b(3)) goback.\na section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 + 2.\n\
                 b section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 * 3.";
    check("", three, "+0000000011\n");
    let four = "display a(b(3), b(5)) display a(b(3), c(5)) display a(b(3), 7) display a(8, c(5))\n\
                display a(8, 9 + c(5)) display b(a(8, 9 + c(5))) goback.\n\
                a section(i1 as binary-long, i2 as binary-long) returning ret as binary-long.\ncompute ret = i1 + i2.\n\
                b section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 * 3.\n\
                c section(i1 as binary-long) returning i2 as binary-long.\ncompute i2 = i1 * 4.";
    check("", four, "+0000000024\n+0000000029\n+0000000016\n+0000000028\n+0000000037\n+0000000111\n");
    let five = "declare i1 as binary-long = m2(4) display \"i1 = \" i1\n\
                compute i1 = m2() display \"i1 using optional param = \" i1 goback.\n\
                m2 section(i1 as binary-long = 998) returning ret as binary-long.\ncompute ret =i1 + 1.";
    check("", five, "i1 = +0000000005\ni1 using optional param = +0000000999\n");
    let six = "perform a(reference n1) display \"Value on exit = \" n1 goback.\n\
               a section(reference i1 as binary-long).\ndisplay \"value on entry = \" i1 move 999 to i1.";
    check("01 n1 binary-long value 2.", six, "value on entry = +0000000002\nValue on exit = +0000000999\n");
    let td = "01 td typedef.\n03 pic x.\n03 n1 pic 9(4).\n03 pic x.\n03 x1 pic x(40).\n01 g1 td.";
    let seven = "move 1234 to n1 of g1. display \"value before = \" n1 of g1.\nperform a(reference g1).\n\
                 display \"value on exit = \" n1 of g1. goback.\n\
                 a section (reference g2 as td).\ndisplay \"value on entry = \" n1 of g2 move 999 to n1 of g2.";
    check(td, seven, "value before = 1234\nvalue on entry = 1234\nvalue on exit = 0999\n");
}

/// A section can perform itself (GUID-5F718DAC of Visual COBOL 9.0), each time with its own
/// parameters and locals; BY CONTENT gives a copy (GUID-FF194F09); control does not fall into
/// a parameterized section (HRLHLHPDF601).
#[test]
fn parameterized_sections_performed_again() {
    let fibonacci = "display fib(10) goback.\n\
                     fib section (n as binary-long) returning r as binary-long.\n\
                     declare k as binary-long = n\n\
                     if n < 2 move n to r exit section end-if\n\
                     compute r = fib(n - 1) + fib(n - 2)\n\
                     if k not = n display \"changed\" end-if.";
    check("", fibonacci, "+0000000055\n");
    let content = "perform a(content n1) display n1 goback.\na section(reference i1 as binary-long).\nmove 5 to i1 display i1.";
    check("01 n1 binary-long value 2.", content, "+0000000005\n+0000000002\n");
    let into = "display \"before\".\na section(i1 as binary-long).\ndisplay i1.";
    check("", into, "before\ncontrol went on into the parameterized section A, which only PERFORM can run");
    refused("", "perform a thru b goback.\na section(i1 as binary-long = 1).\ndisplay i1.\nb section.\ndisplay 1.", "without THRU");
    refused("", "perform a 2 times goback.\na section(i1 as binary-long = 1).\ndisplay i1.", "only be performed alone");
    refused("", "perform until a(1) > 2 end-perform goback.\na section(i1 as binary-long) returning r as binary-long.\nmove i1 to r.", "as a function in PERFORM");
}

/// ADDRESS OF a parameter of a parameterized section is the address of the argument BY
/// REFERENCE, and of the copy BY CONTENT, which has storage of its own.
#[test]
fn addresses_of_parameters_of_sections() {
    let data = "01 g pic x(4) value 'abcd'.\n01 h pic x(4) value 'efgh'.\n01 pp pointer.\n01 pn redefines pp pic 9(9) comp-5.\n01 t4 typedef pic x(4).";
    let procedure = "set pp to address of g display pn perform a(reference g) perform a(content h) perform a(reference h) goback.\n\
                     a section(reference k as t4).\nset pp to address of k display pn ' ' k.";
    check(data, procedure, "0000065536\n0000065536 abcd\n0000065568 efgh\n0000065600 efgh\n");
}

/// TRUNC"ACU": a MOVE to COMP-5 cuts in decimal (the notes of Visual COBOL 12.0), and COMP is
/// as with TRUNC"ANSI", the truncation of ACUCOBOL-GT without options.
#[test]
fn truncation_of_acu() {
    let data = "01 C PIC 9(3) COMP-5.\n01 S PIC S9(3) COMP-5.\n01 B PIC 9(3) COMP.\n01 E PIC -9(5).\n\
                01 GA.\n  05 G1 PIC 9(3) COMP-5.\n  05 G2 PIC 9(3) COMP-5.\n01 HA.\n  05 G1 PIC 9(5).";
    let procedure = "    MOVE 12345 TO C MOVE C TO E DISPLAY E\n    MOVE -12345 TO S MOVE S TO E DISPLAY E\n\
                     \x20   MOVE 12345 TO B MOVE B TO E DISPLAY E\n    MOVE FUNCTION ABS(-12345) TO C\n    MOVE C TO E DISPLAY E\n\
                     \x20   MOVE 12345 TO G1 OF HA\n    MOVE CORRESPONDING HA TO GA\n    MOVE G1 OF GA TO E DISPLAY E";
    let execute = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("TRUNC\"ACU\""), " 00345\n-00345\n 00345\n 00345\n 00345\n");
    assert_eq!(execute(""), " 12345\n-12345\n 00345\n 12345\n 12345\n");
    let source = fixed("TRUNC\"ACU\"", data, "    MOVE 1 TO G1 OF GA G2");
    let errors = lowered_as(&source, SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: moving to G1 and to what is in the same record")), "{errors:?}");
}

/// COMP1"BINARY": as S9(4) COMP, whatever the picture (GUID-45C29E5B).
#[test]
fn comp_1_as_binary() {
    let data = "01 A COMP-1 VALUE -123.\n01 B PIC 9 COMP-1.\n01 E PIC -9(5).";
    let procedure = "    MOVE A TO E DISPLAY E DISPLAY LENGTH OF A\n    MOVE 123456 TO B MOVE B TO E DISPLAY E";
    let execute = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute("COMP1\"BINARY\""), "-00123\n000000002\n 03456\n");
    assert_eq!(execute("COMP1\"BINARY\" NOTRUNC"), "-00123\n000000002\n-07616\n");
}

/// Items in a COMP-1 group with DIALECT"ACU", which sets COMP1"BINARY" (GUID-04C1CFF2, GUID-45C29E5B): S9(4) COMP of two bytes,
/// with or without a PICTURE, as the usage of a group is that of its items (RM/COBOL Language Reference 12, p. 141).
#[test]
fn comp_1_group_with_dialect_acu_guid_45c29e5b() {
    let data = "01 G COMP-1.\n   05 A PIC 9(8) VALUE 1234.\n   05 B VALUE 7.\n01 X REDEFINES G PIC X(4).\n01 E PIC -9(5).";
    let procedure = "    DISPLAY LENGTH OF G\n    IF X = X\"04D20007\" DISPLAY 'BYTES' END-IF\n    \
                     MOVE -5 TO A SUBTRACT 10 FROM B\n    MOVE A TO E DISPLAY E\n    MOVE B TO E DISPLAY E\n    \
                     IF X = X\"FFFBFFFD\" DISPLAY 'SIGNED' END-IF";
    let set = "DIALECT\"ACU\" DISPLAY\"CONSOLE\"";
    assert_eq!(shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None)), "000000004\nBYTES\n-00005\n-00003\nSIGNED\n");
}

/// COMP2"DECIMAL": a digit in each byte, and a byte for the sign after them, D if negative, and
/// if positive C, or B with SIGN"ACU" (GUID-01D331BD, and 5-70 of the Reference Manual of
/// ACUCOBOL-GT 8.1.3). With COMP2"FLOAT", the default, it is a floating-point item.
#[test]
fn comp_2_as_decimal() {
    let execute = |set: &str, data: &str, procedure: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    let float = "01 A COMP-2 VALUE 1.5.\n01 E PIC -9.9.";
    assert_eq!(execute("COMP2\"FLOAT\"", float, "    MOVE A TO E DISPLAY E"), " 1.5\n");
    let data = "01 U PIC 9(3) COMP-2 VALUE 123.\n01 UR REDEFINES U PIC X(3).\n01 S PIC S9V9 COMP-2 VALUE -1.5.\n\
                01 SR REDEFINES S PIC X(3).\n01 E PIC -9(3).9.";
    let procedure = "    DISPLAY LENGTH OF U ' ' LENGTH OF S\n    IF UR = X\"010203\" DISPLAY 'U' END-IF\n    \
                     IF SR = X\"01050D\" DISPLAY 'S-' END-IF\n    MOVE S TO E DISPLAY E\n    ADD 3 TO S\n    \
                     IF SR = X\"01050C\" DISPLAY 'S+C' END-IF\n    IF SR = X\"01050B\" DISPLAY 'S+B' END-IF\n    \
                     MOVE S TO E DISPLAY E\n    ADD 1 TO U MOVE U TO E DISPLAY E";
    let shown_after = |sign: &str| format!("000000003 000000003\nU\nS-\n-001.5\nS+{sign}\n 001.5\n 124.0\n");
    assert_eq!(execute("COMP2\"DECIMAL\"", data, procedure), shown_after("C"));
    assert_eq!(execute("COMP2\"DECIMAL\" SIGN\"ACU\"", data, procedure), shown_after("B"));
    let errors = lowered_as(&fixed("COMP2\"DECIMAL\" SIGN\"VAX\"", data, procedure), SourceFormat::FIXED, None).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("SIGN\"VAX\", whose signs no manual tells")), "{errors:?}");
}

/// The extensions of ACUCOBOL-GT which ACU allows (GUID-E09B1605): LENGTH OF a table
/// without its subscript is the whole table, H"..." is X"..." (BKRFRFSTRCRF2.1.2.2 of ACUCOBOL-GT), and B#, O#, X# and H#
/// write numbers. Floating-point literals, which it keeps as USAGE DOUBLE, are refused.
#[test]
fn acu_extensions() {
    let lower = |set: &str, data: &str, procedure: &str| lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None);
    let data = "01 MY-DATA.\n   03 MY-TABLE OCCURS 20 TIMES.\n      05 MY-ELEMENT-1 PIC X(10).\n      05 MY-ELEMENT-2 PIC 99.\n\
                01 DATA-SIZE PIC 9(4).\n01 HX PIC XX.\n01 N PIC 9(10).\n78 WHOLE VALUE LENGTH OF MY-TABLE.";
    let procedure = "    MOVE LENGTH OF MY-ELEMENT-1 TO DATA-SIZE DISPLAY DATA-SIZE\n    \
                     MOVE LENGTH OF MY-TABLE TO DATA-SIZE DISPLAY DATA-SIZE\n    \
                     MOVE LENGTH OF MY-TABLE(1) TO DATA-SIZE DISPLAY DATA-SIZE\n    \
                     MOVE WHOLE TO DATA-SIZE DISPLAY DATA-SIZE\n    MOVE H\"4142\" TO HX DISPLAY HX\n    \
                     MOVE B#11111111 TO N DISPLAY N\n    MOVE O#377 TO N DISPLAY N\n    MOVE X#00FF TO N DISPLAY N\n    DISPLAY H#FF";
    let wanted = "0010\n0240\n0012\n0240\nAB\n0000000255\n0000000255\n0000000255\n255\n";
    // ACU sets DISPLAY"CRT", which needs a screen.
    for set in ["ACU DISPLAY\"CONSOLE\"", "DIALECT\"ACU\" DISPLAY\"CONSOLE\""] {
        assert_eq!(shown(lower(set, data, procedure)), wanted, "{set}");
    }
    let refused = |set: &str, procedure: &str, expected: &str| {
        let errors = lower(set, data, procedure).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    refused("ACU", "    MOVE 0.3E0 TO N", "a floating-point literal with ACU");
    refused("ACU", "    MOVE X#100000000 TO N", "more than 4294967295");
    refused("ACU", "    MOVE X#FG TO N", "not a number in base 16");
    refused("MFSYNC", "    MOVE LENGTH OF MY-TABLE TO DATA-SIZE", "needs 1 subscripts, not 0");
    // Without ACU, H"4142" is a number of Micro Focus (HRLHLHCLANU014F002).
    assert_eq!(shown(lower("MFSYNC", data, "    MOVE H\"4142\" TO N DISPLAY N")), "0000016706\n");
}

/// MS (HRLHLHDMSO01 of Visual COBOL 3.0 to 11.0): COMP is DISPLAY, COMP-0 is S9(4) COMP up to
/// 4 digits and DISPLAY above, and with MS"2" LOCKING, OPEN LOCKING and the WAIT and LOCK of
/// READ and START are taken, and do nothing. See tests/screens.rs for the screen.
#[test]
fn microsoft() {
    let lower = |set: &str, data: &str, procedure: &str| lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None);
    let data = "01 A PIC 9(3) COMP VALUE 12.\n01 AR REDEFINES A PIC X(3).\n01 B PIC 99 COMP-0 VALUE -5.\n\
                01 C PIC 9(6) COMP-0 VALUE 7.\n01 G COMP.\n   05 G1 PIC 99 VALUE 34.";
    let procedure = "    DISPLAY LENGTH OF A ' ' LENGTH OF B\n    DISPLAY LENGTH OF C ' ' LENGTH OF G\n    \
                     DISPLAY AR ' ' C ' ' G1\n    ADD 1 TO A SUBTRACT 9 FROM B\n    DISPLAY A ' ' B";
    assert_eq!(shown(lower("MS", data, procedure)), "000000003 000000002\n000000006 000000002\n012 000007 34\n013 -0014\n");
    // Without MS COMP is binary, and COMP-0 not known.
    assert!(lower("", "01 A PIC 9(3) COMP VALUE 12.", "    DISPLAY LENGTH OF A").is_ok_and(|p| shown(Ok(p)) == "000000002\n"));
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-ms-locks", std::process::id()));
    let source = |locking: &str| {
        format!(
            "$SET MS\"2\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}' {locking}.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n 05 K PIC X(4).\n\
             PROCEDURE DIVISION.\nOPEN LOCKING IS EXCLUSIVE OUTPUT F MOVE 'AAAA' TO K WRITE R CLOSE F\n\
             OPEN NO LOCKING I-O F MOVE 'AAAA' TO K READ F WAIT DISPLAY R CLOSE F.\n",
            path.display()
        )
    };
    let indexed = source("ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K LOCKING IS MANUAL");
    let indexed = indexed.replace("READ F WAIT", "START F LOCK WAIT KEY = K READ F NEXT RECORD WAIT");
    // UNLOCK frees the locks of MANUAL (atamso of Server Express 4.0 SP2): only the status changes.
    let indexed = indexed.replace("DISPLAY R CLOSE F.", "DISPLAY R UNLOCK F DISPLAY R CLOSE F.");
    for (source, shown) in [(source("LOCKING IS EXCLUSIVE"), "AAAA\n"), (indexed.clone(), "AAAA\nAAAA\n")] {
        let mut out = Vec::new();
        run(&lowered_source(&source).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), shown, "{source}");
        let _ = std::fs::remove_file(&path);
    }
    // The file has to be open (HRLHLHPDFC0A); otherwise it is not told what happens.
    let closed = indexed.replace("DISPLAY R UNLOCK F DISPLAY R CLOSE F.", "CLOSE F UNLOCK F.");
    let failed = run(&lowered_source(&closed).unwrap(), &mut Vec::new(), &mut Vec::new()).map(|_| ()).unwrap_err().to_string();
    assert!(failed.contains("unlocking F, as it is not open"), "{failed}");
    let _ = std::fs::remove_file(&path);
    // Without MS too, as the page of UNLOCK is that of Micro Focus.
    let plain = source("").replace("$SET MS\"2\"\n", "").replace("OPEN LOCKING IS EXCLUSIVE OUTPUT", "OPEN OUTPUT");
    let plain = plain.replace("OPEN NO LOCKING I-O F MOVE 'AAAA' TO K READ F WAIT DISPLAY R", "OPEN INPUT F READ F UNLOCK F DISPLAY R");
    let mut out = Vec::new();
    run(&lowered_source(&plain).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "AAAA\n", "{plain}");
    let _ = std::fs::remove_file(&path);
    let errors = lowered_source(&source("LOCKING IS MANUAL")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("a sequential file can only have LOCKING IS EXCLUSIVE")), "{errors:?}");
}

/// DEFINE in `$SET` (GUID-57C303C9 of Visual COBOL 11.0) gives the value which `>>DEFINE name AS
/// PARAMETER` takes; a slash may come before a directive (HRCDRHCDIR0X).
#[test]
fn defines_in_set() {
    let source = |set: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        format!("      $SET {set}\n")
            + &lines(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n>>DEFINE Y AS PARAMETER\n\
                 >>IF Y IS DEFINED\n>>IF Y = 5\n    DISPLAY \"FIVE\"\n>>ELSE\n    DISPLAY \"OTHER\"\n>>END-IF\n\
                 >>ELSE\n    DISPLAY \"NONE\"\n>>END-IF\n    STOP RUN.",
            )
    };
    let mf = cobaltite_parser::Dialect::from_name("MF").unwrap();
    let run = |set: &str| shown(lowered_with(&source(set), ParserConfig { format: SourceFormat::FIXED, dialect: Some(mf), ..Default::default() }, None));
    assert_eq!(run("DEFINE Y (5)"), "FIVE\n");
    assert_eq!(run("/DEFINE Y (6) /NOTRUNC"), "OTHER\n");
    assert_eq!(run("DEFINE Z (5)"), "NONE\n");
}

/// HOST-NUMMOVE (HRCDRHCDIR8U) and HOST-NUMCOMPARE (HRCDRHCDIR8T) are like the mainframe for "a
/// subset" of the moves and comparisons of numeric items of USAGE DISPLAY whose characters are
/// not valid: such an item stops the program there. Valid ones are as without them.
#[test]
fn host_numbers() {
    let data = "01 X PIC X(3) VALUE \"{x}\".\n01 N REDEFINES X PIC 9(3).\n01 T PIC X(3).\n01 M PIC 9(3).";
    let run = |set: &str, x: &str, procedure: &str| shown(Ok(lowered_as(&fixed(set, &data.replace("{x}", x), procedure), SourceFormat::FIXED, None).unwrap()));
    let moves = "    MOVE N TO T\n    MOVE N TO M\n    DISPLAY T \" \" M";
    let moved = "not supported: moving N with HOST-NUMMOVE, as its characters are not a valid number";
    // Without them the program ends with error 163, as intermediate code does (run.invalid-zoned).
    let ended = "N does not have a valid number in it, but X\"413142\" (error 163, COBRT163: the characters of a numeric item do not agree with its picture)";
    assert_eq!(run("", "A1B", moves), ended);
    assert_eq!(run("HOSTNUMMOVE", "123", moves), "123 123\n");
    assert_eq!(run("HOST-NUMMOVE", "A1B", moves), moved);
    assert_eq!(run("HOSTNUMMOVE NOHOSTNUMMOVE", "A1B", moves), ended);
    assert_eq!(run("HOSTNUMMOVE", "A1B", "    MOVE X TO T\n    DISPLAY T"), "A1B\n");
    let compares = "    IF N = \"A1B\" DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF\n    IF N > 5 DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF";
    let compared = "not supported: comparing N with HOST-NUMCOMPARE, as its characters are not a valid number";
    assert_eq!(run("HOSTNUMCOMPARE", "012", compares), "N\nY\n");
    assert_eq!(run("HOST-NUMCOMPARE", "A1B", compares), compared);
    assert_eq!(run("HOSTNUMCOMPARE", "A1B", "    IF 1 < N + 1 DISPLAY \"Y\" END-IF"), compared);
    assert_eq!(run("HOSTNUMMOVE", "A1B", "    IF N = \"A1B\" DISPLAY \"Y\" END-IF"), "Y\n");
    assert_eq!(run("", "A1B", "    IF N = \"A1B\" DISPLAY \"Y\" END-IF"), "Y\n");
    // Only where the comparison is made.
    assert_eq!(run("HOSTNUMCOMPARE", "A1B", "    IF N IS NUMERIC AND N > 5 DISPLAY \"Y\" ELSE DISPLAY \"N\" END-IF"), "N\n");
}

/// PERFORM-TYPE (HRCDRHCDIR53): with "OSVS" and those like it, and "RM", the end of a procedure
/// comes back from any PERFORM which ends there, the last one first; with "MF", the default, only
/// from the innermost one. Where the manuals do not tell what happens the program stops.
#[test]
fn perform_types() {
    let run = |set: &str, data: &str, procedure: &str| shown(Ok(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None).unwrap()));
    // A GO TO out of an inner PERFORM to the end of the outer one.
    let out = "    PERFORM A THRU A-EXIT\n    DISPLAY \"BACK\"\n    STOP RUN.\nA.\n    PERFORM B THRU B-EXIT.\n    DISPLAY \"AFTER B\".\n\
               A-EXIT.\n    DISPLAY \"A-EXIT\".\nB.\n    ADD 1 TO N\n    IF N = 1 GO TO A-EXIT.\n    DISPLAY \"B \" N.\nB-EXIT.\n    DISPLAY \"B-EXIT\".\nZ.";
    let n = "01 N PIC 9 VALUE 0.";
    let mf = "A-EXIT\nB 2\nB-EXIT\nAFTER B\nA-EXIT\nBACK\n";
    assert_eq!(run("", n, out), mf);
    assert_eq!(run("PERFORM-TYPE\"MF\"", n, out), mf);
    for dialect in ["OSVS", "VSC2", "COBOL370", "ENTCOBOL", "OS390", "RM"] {
        assert_eq!(run(&format!("PERFORM-TYPE\"{dialect}\""), n, out), "A-EXIT\nBACK\n", "{dialect}");
    }
    // Two which end at the same place, but not three, or two with "RM".
    let same = "    PERFORM A THRU C\n    STOP RUN.\nA.\n    PERFORM B THRU C.\nB.\n    ADD 1 TO N\n    IF N < 3 PERFORM C.\nC.\n    DISPLAY \"C \" N.\nZ.";
    assert_eq!(run("", n, same), "C 1\nC 1\nC 2\nC 2\n");
    let deeper = "not supported: more PERFORMs which end at the same place than the 2 which PERFORM-TYPE lets come back";
    assert_eq!(run("PERFORM-TYPE\"OSVS\"", n, same), deeper);
    let two = "    PERFORM A THRU C\n    STOP RUN.\nA.\n    PERFORM B THRU C\n    DISPLAY \"BACK\".\nB.\n    DISPLAY \"B\".\nC.\n    DISPLAY \"C\".\nZ.";
    assert_eq!(run("PERFORM-TYPE\"OSVS\"", n, two), "B\nC\nBACK\nB\nC\n");
    assert_eq!(run("PERFORM-TYPE\"RM\"", n, two), deeper.replace("the 2", "the 1"));
    // Executed again before it came back.
    let again = "X.\n    PERFORM P\n    STOP RUN.\nP.\n    ADD 1 TO N\n    IF N < 2 GO TO X.\n    DISPLAY \"P \" N.\nZ.";
    assert_eq!(run("", n, again), "P 2\n");
    assert!(run("PERFORM-TYPE\"VSC2\"", n, again).starts_with("not supported: a PERFORM which is executed again before it came back"));
    // A section and its last paragraph, whose ends are separate places, see perform_type_ends_of_sections_hrcdrhcdir53 of
    // micro_focus_dialects.rs.
    let section = "M SECTION.\n    PERFORM S\n    STOP RUN.\nS SECTION.\nS1.\n    PERFORM S2.\nS2.\n    DISPLAY \"S2\".\nZ SECTION.\nZ1.";
    assert_eq!(run("", n, section), "S2\nS2\n");
    assert_eq!(run("PERFORM-TYPE\"OSVS\"", n, section), "S2\nS2\n");
    assert_eq!(run("PERFORM-TYPE\"RM\"", n, section), "S2\nS2\n");
    let e = lowered_as(&fixed("PERFORM-TYPE\"MVS\"", n, "    DISPLAY N"), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: the option PERFORM-TYPE\"MVS\", as no page tells what it does (HRCDRHCDIRB8, HRCDRHCDIR53) (UDI061 ")), "{e:?}");
}

/// STICKY-PERFORM (HRCDRHCDIR6T): with PERFORM-TYPE"OSVS" or "RM", what a program had not come
/// back to when it came back is there in the next call, until CANCEL.
#[test]
fn sticky_perform() {
    let source = |set: &str, cancel: bool| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let cancel = if cancel { "    CANCEL \"S\"\n" } else { "" };
        format!("      $SET {set}\n")
            + &lines(&format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL \"S\"\n{cancel}    CALL \"S\"\n    STOP RUN.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n\
                 \x20   ADD 1 TO K\n    IF K = 1\n        PERFORM P\n        DISPLAY \"AFTER P\"\n        GOBACK\n    END-IF.\nP.\n    DISPLAY \"P \" K\n    IF K = 1 GOBACK.\n\
                 Q.\n    DISPLAY \"Q\"\n    GOBACK.\nEND PROGRAM S.\nEND PROGRAM T."
            ))
    };
    let run = |set: &str, cancel: bool| shown(Ok(lowered_as(&source(set, cancel), SourceFormat::FIXED, None).unwrap()));
    assert_eq!(run("PERFORM-TYPE\"OSVS\" STICKY-PERFORM", false), "P 1\nP 2\nAFTER P\n");
    assert_eq!(run("PERFORM-TYPE\"OSVS\"", false), "P 1\nP 2\nQ\n");
    assert_eq!(run("STICKY-PERFORM", false), "P 1\nP 2\nQ\n");
    // CANCEL clears them, and the next call starts it anew.
    assert_eq!(run("PERFORM-TYPE\"OSVS\" STICKY-PERFORM", true), "P 1\nP 1\n");
}

/// AREACHECK (HRCDRHCDIR8F): a word of the procedure division in area A is taken for the name of a
/// paragraph or section, whatever is before it. Without it sentences can start there as well.
#[test]
fn area_check() {
    let run = |set: &str, procedure: &str| lowered_as(&fixed(set, "01 N PIC 9 VALUE 1.", procedure), SourceFormat::FIXED, None).map(|p| shown(Ok(p)));
    let fine = "    PERFORM P\n    STOP RUN.\nP.\n    DISPLAY N.\nS SECTION.\nQ.\n    DISPLAY N.";
    assert_eq!(run("AREACHECK", fine).unwrap(), "1\n");
    let in_area_a = "    PERFORM P\n    STOP RUN.\nP.\nDISPLAY N.";
    assert_eq!(run("", in_area_a).unwrap(), "1\n");
    assert_eq!(run("NOAREACHECK", in_area_a).unwrap(), "1\n");
    let e = run("AREACHECK", in_area_a).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: DISPLAY in area A with AREACHECK, which takes it for the name of a paragraph or section")), "{e:?}");
    // Without the period before it the grammar takes it for a word of the sentence.
    let e = run("AREACHECK", "    PERFORM P\n    STOP RUN\nP.\n    DISPLAY N.").unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: P in area A with AREACHECK, which takes it for the name of a paragraph or section")), "{e:?}");
}

/// STICKY-LINKAGE (HRCDRHCDIR6S): without it each call unlinks all records of the LINKAGE SECTION
/// before it links the parameters; with STICKY-LINKAGE"1" only the parameters of the entry point
/// which is called, so that the others keep what SET ADDRESS gave them.
#[test]
fn sticky_linkage() {
    let source = |set: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PARAM PIC X VALUE \"a\".\n\
             PROCEDURE DIVISION.\n    CALL \"S\" USING PARAM\n    CALL \"S\" USING PARAM\n    STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\n\
             LINKAGE SECTION.\n01 LINK-1 PIC X.\n01 LINK-2 PIC X.\nPROCEDURE DIVISION USING LINK-1.\n    ADD 1 TO K\n\
             \x20   IF K = 1 SET ADDRESS OF LINK-2 TO ADDRESS OF LINK-1 END-IF\n    DISPLAY LINK-1 LINK-2\n    EXIT PROGRAM.\n\
             END PROGRAM S.\nEND PROGRAM T.",
        )
    };
    let run = |set: &str| shown(Ok(lowered_as(&source(set), SourceFormat::FIXED, None).unwrap()));
    assert_eq!(run("STICKY-LINKAGE\"1\""), "aa\naa\n");
    for set in ["", "NOSTICKY-LINKAGE", "STICKY-LINKAGE\"1\" NOSTICKY-LINKAGE"] {
        let out = run(set);
        assert!(out.starts_with("aa\n") && out != "aa\naa\n" && out.contains("LINK-2"), "{set}: {out}");
    }
    // STICKY-LINKAGE"2" keeps all links (T0216): see sticky_linkage_2_hrcdrhcdir6s in mf_run_time_directives.rs.
    assert_eq!(run("STICKY-LINKAGE\"2\""), "aa\naa\n");
}

/// In a recursive program each call has its own items of DECLARE and of parameterized
/// sections: DECLARE"2", the default, allocates them each time the block is entered, and
/// DECLARE"1" puts them in LOCAL-STORAGE (GUID-E7356F19).
#[test]
fn declare_in_recursive_programs() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. RMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                  01 N PIC 9 VALUE 2.\nPROCEDURE DIVISION.\nCALL 'RSUB' USING N\nSTOP RUN.\nEND PROGRAM RMAIN.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. RSUB.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 M PIC 9.\n\
                  LINKAGE SECTION.\n01 K PIC 9.\nPROCEDURE DIVISION USING K.\n\
                  declare t as binary-long = K * 2\ndisplay step(K) ' ' t\ngoback.\n\
                  step section (i as binary-long) returning r as binary-long.\n\
                  if i > 0 compute M = i - 1 call 'RSUB' using M end-if\ncompute r = i.\n\
                  END PROGRAM RSUB.\n";
    assert_eq!(shown(lowered_source(source)), "+0000000000 +0000000000\n+0000000001 +0000000002\n+0000000002 +0000000004\n");
}

/// REMAINDER"1", the default, computes the remainder with the quotient as its item has it, by
/// the algorithm of ANSI 85 (HRCDRHCDIR96, HRLHLHPDF80E): without a sign if it has none, cut to its
/// digits, and also so where it is edited or ROUNDED. REMAINDER"2" with all digits and a sign. With HOSTARITHMETIC,
/// which cuts the high-order digits of a DISPLAY quotient (HRCDRHCDIR8C): without it they are undefined
/// (yaGIFm~isanvDJYFRzN45g), and the program ends.
#[test]
fn remainders() {
    let data = "01 Q PIC 9.\n01 QS PIC S9.\n01 QE PIC Z.\n01 R PIC S999.\n01 C PIC 9(4) COMP-5.";
    let procedure = [
        "    DIVIDE -7 BY 2 GIVING Q REMAINDER R DISPLAY Q ' ' R",
        "    DIVIDE 100 BY 3 GIVING Q REMAINDER R DISPLAY Q ' ' R",
        "    DIVIDE -100 BY 3 GIVING QS REMAINDER R DISPLAY QS ' ' R",
        "    DIVIDE 10 BY 3 GIVING QE REMAINDER R DISPLAY QE ' ' R",
        "    DIVIDE 20 BY 3 GIVING Q ROUNDED REMAINDER R DISPLAY Q ' ' R",
        "    DIVIDE 100 BY 3 GIVING C ROUNDED REMAINDER R DISPLAY C ' ' R",
    ]
    .join("\n");
    let execute = |set: &str| shown(lowered_as(&fixed(&format!("HOSTARITHMETIC {set}"), data, &procedure), SourceFormat::FIXED, None));
    assert_eq!(execute(""), "3 013-\n3 091+\n3- 091-\n3 001+\n7 002+\n00033 001+\n");
    assert_eq!(execute("REMAINDER\"1\""), execute(""));
    assert_eq!(execute("REMAINDER\"2\""), "3 001-\n3 001+\n3- 001-\n3 001+\n7 002+\n00033 001+\n");
    // What such an item has can have more digits than its picture.
    let refused = lowered_as(&fixed("", data, "    DIVIDE 100 BY 3 GIVING C REMAINDER R"), SourceFormat::FIXED, None).unwrap_err();
    assert!(refused[0].contains("REMAINDER with the quotient C, as the remainder is computed with the quotient as its item has it"), "{refused:?}");
    assert!(lowered_as(&fixed("REMAINDER\"2\"", data, "    DIVIDE 100 BY 3 GIVING C REMAINDER R"), SourceFormat::FIXED, None).is_ok());
}

/// IDENTIFIERLEN (GUID-E0DE015B): only so much of a name counts, 128 bytes by default. The parser cuts longer words, if it knows
/// the dialect; what comes here longer is refused, as with the releases before 2.1, which do not have the directive.
#[test]
fn identifier_length() {
    let of = |length: usize| "A".repeat(length);
    let source = |set: &str, length: usize| fixed(set, &format!("01 {} PIC X.", of(length)), &format!("{}.\n    DISPLAY \"OK\"", of(length + 1)));
    let lowered = |set: &str, length: usize| lowered_as(&source(set, length), SourceFormat::VARIABLE, None);
    assert_eq!(shown(Ok(lowered("IDENTIFIERLEN\"62\"", 61).unwrap())), "OK\n");
    let e = lowered("IDENTIFIERLEN\"62\"", 62).unwrap_err();
    let long = |n: usize, what: &str| format!("not supported: the name {}, which has more than 62 {what}", of(n));
    assert!(e.iter().any(|e| e.contains(&long(63, "bytes"))), "{e:?}");
    assert!(!e.iter().any(|e| e.contains(&long(62, "bytes"))), "{e:?}");
    let e = lowered("IDENTIFIERLEN\"30\"", 30).unwrap_err();
    assert!(e.iter().any(|e| e.contains(&format!("the name {}, which has more than 30 characters", of(31)))), "{e:?}");
    // 128 bytes by default, beyond what the parser once took.
    assert_eq!(shown(Ok(lowered("", 99).unwrap())), "OK\n");
    assert_eq!(shown(Ok(lowered("", 127).unwrap())), "OK\n");
    let e = lowered("", 128).unwrap_err();
    assert!(e.iter().any(|e| e.contains(&format!("not supported: the name {}, which has more than 128 bytes", of(129)))), "{e:?}");
    let config = || ParserConfig { format: SourceFormat::VARIABLE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    for (set, length) in [("IDENTIFIERLEN\"30\"", 30), ("IDENTIFIERLEN\"62\"", 62), ("", 128)] {
        assert_eq!(shown(lowered_with(&source(set, length), config(), None)), "OK\n", "{set}");
    }
    let e = lowered("IDENTIFIERLEN\"40\"", 1).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: the option IDENTIFIERLEN\"40\"")), "{e:?}");
}

/// FP-ROUNDING (HRCDRHCDIR8R): with a sending item in floating point, as a floating-point literal,
/// all receivers are rounded; not with NOFP-ROUNDING, the default, nor with FP-ROUNDING"ISO2002".
#[test]
fn rounding_after_floating_point() {
    let data = "01 N PIC 999.\n01 M PIC 9V9.\n01 R PIC 9.";
    let procedure = "    COMPUTE N = +7.6E0 DISPLAY N\n    COMPUTE N M = 7.66 * 1.0E0 DISPLAY N ' ' M\n    COMPUTE N = 7.7 + 1 DISPLAY N\n    \
                     MOVE 1 TO N ADD 1.5E0 TO N DISPLAY N\n    COMPUTE N = 7.6 ON SIZE ERROR COMPUTE N = 1.5E0\n    END-COMPUTE END-COMPUTE DISPLAY N";
    let execute = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(execute(""), "007\n007 76\n008\n002\n007\n");
    for set in ["NOFP-ROUNDING", "FP-ROUNDING\"ISO2002\"", "FPROUNDING\"VSC2\" NOFPROUNDING"] {
        assert_eq!(execute(set), execute(""), "{set}");
    }
    for set in ["FP-ROUNDING\"VSC2\"", "FP-ROUNDING\"OSVS\"", "FP-ROUNDING\"ENTCOBOL\"", "FP-ROUNDING\"OS390\"", "FPROUNDING\"COBOL370\""] {
        assert_eq!(execute(set), "008\n008 77\n008\n003\n007\n", "{set}");
    }
    let e = lowered_as(&fixed("FP-ROUNDING\"VSC2\"", data, "    DIVIDE 7.5E0 BY 2 GIVING N REMAINDER R"), SourceFormat::FIXED, None).unwrap_err();
    assert!(e[0].contains("REMAINDER with FP-ROUNDING and a floating-point literal"), "{e:?}");
}

/// RTNCODE-SIZE"2" (HRCDRHCDIR5S): RETURN-CODE is PIC S9(4) COMP, so with TRUNC it holds 4
/// digits, and without TRUNC what 2 bytes do. Two programs whose RETURN-CODE differ in size are
/// not called, as bytes are then undefined or lost.
#[test]
fn size_of_return_code() {
    let procedure = "    MOVE 12345 TO RETURN-CODE\n    ADD 1 TO RETURN-CODE\n    IF RETURN-CODE = 12346 DISPLAY 'ALL'\n    ELSE DISPLAY 'CUT' END-IF\n    MOVE 0 TO RETURN-CODE";
    let execute = |set: &str| shown(lowered_as(&fixed(set, "01 X PIC X.", procedure), SourceFormat::FIXED, None));
    assert_eq!(execute(""), "ALL\n");
    assert_eq!(execute("RTNCODESIZE\"4\""), "ALL\n");
    assert_eq!(execute("RTNCODESIZE\"2\""), "CUT\n");
    assert_eq!(execute("RTNCODESIZE\"2\" RTNCODESIZE\"4\""), "ALL\n");
    assert_eq!(execute("RTNCODESIZE\"2\" NOTRUNC"), "ALL\n");
    // XOPEN sets RTNCODE-SIZE"4" at once (HRCDRHCDIR7E).
    assert_eq!(execute("RTNCODESIZE\"2\" XOPEN"), "ALL\n");
    assert_eq!(execute("XOPEN RTNCODESIZE\"2\""), "CUT\n");
    // RTNCODE-TYPE"COMP5" (GUID-A34A0AD2): COMP-5 holds what its 2 bytes do, before or after the size.
    assert_eq!(execute("RTNCODESIZE\"2\" RTNCODETYPE\"COMP5\""), "ALL\n");
    assert_eq!(execute("RTNCODE-TYPE\"COMP5\" RTNCODESIZE\"2\""), "ALL\n");
    assert_eq!(execute("RTNCODETYPE\"COMP5\" RTNCODETYPE\"COMP\" RTNCODESIZE\"2\""), "CUT\n");
    assert_eq!(execute("RTNCODETYPE\"COMP5\""), "ALL\n");
    // 32768 is more than S9(4) COMP holds in 2 bytes.
    let more = "    MOVE 32767 TO RETURN-CODE\n    ADD 1 TO RETURN-CODE ON SIZE ERROR DISPLAY 'SIZE' END-ADD\n    MOVE 0 TO RETURN-CODE";
    assert_eq!(shown(lowered_as(&fixed("RTNCODESIZE\"2\" NOTRUNC", "01 X PIC X.", more), SourceFormat::FIXED, None)), "SIZE\n");
    // Each program with a size of its own.
    let program = |set: &str, name: &str, procedure: &str| {
        let lines = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\n{procedure}\n    GOBACK.");
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let run = |called: &str| {
        let mut all = lowered_as(&program("", "MAIN", "    CALL 'SUB'\n    DISPLAY 'BACK'"), SourceFormat::FIXED, None).unwrap();
        all.extend(lowered_as(&program(called, "SUB", "    MOVE 7 TO RETURN-CODE"), SourceFormat::FIXED, None).unwrap());
        shown(Ok(all))
    };
    assert_eq!(run(""), "BACK\n");
    assert!(run("RTNCODESIZE\"2\"").contains("MAIN calls SUB, whose RETURN-CODE has 2 bytes and its own 4"), "{}", run("RTNCODESIZE\"2\""));
}

/// SORT-RETURN is S9(4) COMP (HRLHLHCLANU020, lrclan of Net Express 3.0): with TRUNC it holds 4
/// digits, without TRUNC what its 2 bytes do. Note 5 of the page, on XOPEN, RTNCODE-SIZE and
/// RTNCODE-TYPE, is on RETURN-CODE alone, so these do not change it.
#[test]
fn sort_return_is_s9_4_comp_hrlhlhclanu020() {
    let procedure = "    MOVE 12345 TO SORT-RETURN RETURN-CODE\n    ADD 1 TO SORT-RETURN RETURN-CODE\n    DISPLAY SORT-RETURN\n    \
                     IF SORT-RETURN = 12346 DISPLAY 'ALL'\n    ELSE DISPLAY 'CUT' END-IF\n    DISPLAY RETURN-CODE\n    MOVE 0 TO RETURN-CODE";
    let execute = |set: &str| shown(lowered_as(&fixed(set, "01 X PIC X.", procedure), SourceFormat::FIXED, None));
    assert_eq!(execute(""), "+2346\nCUT\n+000012346\n");
    assert_eq!(execute("RTNCODESIZE\"4\""), "+2346\nCUT\n+000012346\n");
    assert_eq!(execute("RTNCODESIZE\"8\""), "+2346\nCUT\n+000000000000012346\n");
    assert_eq!(execute("XOPEN"), "+2346\nCUT\n+000012346\n");
    assert_eq!(execute("RTNCODETYPE\"COMP5\""), "+2346\nCUT\n+000012346\n");
    // Without TRUNC: what 2 bytes hold.
    assert_eq!(execute("NOTRUNC"), "+12346\nALL\n+000012346\n");
}

/// RTNCODE-SIZE"8" (HRCDRHCDIR5S of Visual COBOL 5.0 to 11.0): RETURN-CODE is PIC S9(18) COMP in 8 bytes. P64
/// sets it at once (HRCDRHCDIR92), on UNIX alone (HRCDRHCDIR5S): on Windows, where the two pages disagree, and
/// without the platform, RETURN-CODE is not known and the program is not run.
#[test]
fn return_code_of_eight_bytes_hrcdrhcdir5s() {
    use cobaltite_rules::Platform;
    let source = |set: &str, name: &str, procedure: &str| {
        format!("$SET {set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\n{procedure}\nGOBACK.\nEND PROGRAM {name}.\n")
    };
    let holds = "MOVE 123456789012345678 TO RETURN-CODE ADD 1 TO RETURN-CODE\n\
                 IF RETURN-CODE = 123456789012345679 DISPLAY 'ALL' ELSE DISPLAY 'CUT' END-IF\nMOVE 0 TO RETURN-CODE";
    let execute = |set: &str, platform: Option<Platform>| shown(lowered_on(&source(set, "T", holds), platform));
    assert_eq!(execute("P64", Some(Platform::Unix)), "ALL\n");
    assert_eq!(execute("RTNCODE-SIZE\"8\"", None), "ALL\n");
    assert_eq!(execute("RTNCODE-SIZE\"8\"", Some(Platform::Windows)), "ALL\n");
    assert_eq!(execute("RTNCODE-SIZE\"4\"", None), "CUT\n");
    assert_eq!(execute("P64 RTNCODE-SIZE\"4\"", Some(Platform::Unix)), "CUT\n");
    assert_eq!(execute("P64 NOP64", Some(Platform::Unix)), "CUT\n");
    let programs = lowered_on(&source("P64", "T", holds), Some(Platform::Unix)).unwrap();
    assert_eq!(programs[0].return_code.size, 8);
    // The message names P64, the two pages, and what to do.
    for (platform, what) in [(None, "the rules do not tell the platform: set `platform"), (Some(Platform::Windows), "disagree on Windows")] {
        let errors = lowered_on(&source("P64", "T", holds), platform).map(|_| ()).unwrap_err();
        let is_told = |e: &String| e.contains("run.return-code") && e.contains(": P64 sets RTNCODE-SIZE\"8\"") && e.contains("HRCDRHCDIR92");
        assert!(errors.iter().any(|e| is_told(e) && e.contains("HRCDRHCDIR5S") && e.contains(what)), "{platform:?}: {errors:?}");
    }
    // The run gives RETURN-CODE to the system, as with 4 bytes.
    let stops = |procedure: &str| run(&lowered_on(&source("P64", "T", procedure), Some(Platform::Unix)).unwrap(), &mut Vec::new(), &mut Vec::new()).unwrap();
    assert_eq!(stops("MOVE 7 TO RETURN-CODE"), 7);
    assert_eq!(stops("MOVE -2 TO RETURN-CODE STOP RUN"), -2);
    // A program which is called gives its 8 bytes back through the system area, which with P64 has 8 bytes too
    // (HRLHLHPDF804); with RETURN-CODE of another size the CALL is refused, as with 2 and 4.
    let main = "CALL 'SUB'\nIF RETURN-CODE = 5000000000 DISPLAY 'ALL' ELSE DISPLAY 'CUT' END-IF\nMOVE 0 TO RETURN-CODE";
    let called = |set: &str| {
        let mut all = lowered_on(&source("P64", "MAIN", main), Some(Platform::Unix)).unwrap();
        all.extend(lowered_on(&source(set, "SUB", "MOVE 5000000000 TO RETURN-CODE"), Some(Platform::Unix)).unwrap());
        shown(Ok(all))
    };
    assert_eq!(called("P64"), "ALL\n");
    // Without P64 the system area has 4 bytes, as addresses: the RETURN-CODE of 8 comes back as a MOVE to COMP-5 of
    // 4 bytes (HRLHLHPDF804), with its high bytes cut.
    let shows = "CALL 'SUB'\nIF RETURN-CODE = 705032704 DISPLAY 'LOW' ELSE DISPLAY 'ALL' END-IF\nMOVE 0 TO RETURN-CODE";
    let mut both = lowered_on(&source("NOP64 RTNCODE-SIZE\"8\"", "MAIN", shows), None).unwrap();
    both.extend(lowered_on(&source("NOP64 RTNCODE-SIZE\"8\"", "SUB", "MOVE 5000000000 TO RETURN-CODE"), None).unwrap());
    assert_eq!(shown(Ok(both)), "LOW\n");
    assert!(called("P64 RTNCODE-SIZE\"4\"").contains("MAIN calls SUB, whose RETURN-CODE has 4 bytes and its own 8"), "{}", called("P64 RTNCODE-SIZE\"4\""));
}

/// BYTE-MODE-MOVE (HRCDRHCDIR8G): a MOVE of characters to an item which starts within the source
/// moves one byte after the other, so that what was moved is moved again. Without it several bytes
/// are moved at once, how many depends on the system, so such a MOVE ends the program.
#[test]
fn byte_mode_move() {
    let data = "01 G.\n    05 X PIC X(6) VALUE \"ABCDEF\".\n    05 Y PIC X(2) VALUE \"YZ\".\n01 H.\n    05 H1 PIC X(2) VALUE \"AB\".\n    05 H2 PIC X(3) JUSTIFIED.";
    let run = |set: &str, procedure: &str| shown(Ok(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None).unwrap()));
    assert_eq!(run("BYTE-MODE-MOVE", "    MOVE X(1:5) TO X(2:5)\n    DISPLAY X"), "AAAAAA\n");
    assert_eq!(run("BYTEMODEMOVE", "    MOVE X(1:4) TO X(3:4)\n    DISPLAY X"), "ABABAB\n");
    // A longer target is filled with spaces after what was moved.
    assert_eq!(run("BYTE-MODE-MOVE", "    MOVE X(1:2) TO G(2:5)\n    DISPLAY G"), "AAA   YZ\n");
    // The other way round, and without overlapping, as without it.
    for set in ["BYTE-MODE-MOVE", ""] {
        assert_eq!(run(set, "    MOVE X(2:5) TO X(1:5)\n    DISPLAY X"), "BCDEFF\n", "{set}");
        assert_eq!(run(set, "    MOVE X(1:2) TO Y\n    DISPLAY G"), "ABCDEFAB\n", "{set}");
    }
    let without = "to an item which starts within it, without BYTE-MODE-MOVE";
    for set in ["", "NOBYTE-MODE-MOVE", "BYTE-MODE-MOVE NOBYTEMODEMOVE"] {
        let out = run(set, "    MOVE X(1:5) TO X(2:5)\n    DISPLAY X");
        assert!(out.starts_with("not supported: a MOVE from X") && out.contains(without), "{set}: {out}");
    }
    // Whether the targets after it get what the source was or what it is then.
    let out = run("BYTE-MODE-MOVE", "    MOVE X(1:3) TO X(2:3) Y\n    DISPLAY G");
    assert!(out.starts_with("not supported: a MOVE from X") && out.contains("to more items after one which starts within it"), "{out}");
    assert_eq!(run("BYTE-MODE-MOVE", "    MOVE X(1:3) TO Y X(2:3)\n    DISPLAY G"), "AAAAEFAB\n");
    // To a justified item.
    let out = run("BYTE-MODE-MOVE", "    MOVE H TO H2\n    DISPLAY H");
    assert!(out.starts_with("not supported: a MOVE from H to a justified item which starts within it"), "{out}");
}

/// NODYNAM (HRCDRHCDIR8O): CANCEL does nothing, whether the program was called with a literal or
/// an item.
#[test]
fn no_dynam() {
    let source = |set: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 NAME PIC X VALUE \"S\".\n\
             PROCEDURE DIVISION.\n    CALL \"S\"\n    CANCEL \"S\"\n    CALL NAME\n    CANCEL NAME\n    CALL \"S\"\n    STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\n\
             PROCEDURE DIVISION.\n    ADD 1 TO K\n    DISPLAY K\n    EXIT PROGRAM.\nEND PROGRAM S.\nEND PROGRAM T.",
        )
    };
    let run = |set: &str| shown(Ok(lowered_as(&source(set), SourceFormat::FIXED, None).unwrap()));
    assert_eq!(run(""), "1\n1\n1\n");
    assert_eq!(run("NODYNAM"), "1\n2\n3\n");
    assert_eq!(run("NODYNAM DYNAM"), "1\n1\n1\n");
}

/// MAPNAME (HRCDRHCDIR8X): the names of the outermost programs and of CALL with a literal are cut to
/// 8 characters, a digit at the start is made a letter and each hyphen 0.
#[test]
fn map_names() {
    let source = |set: &str, called: &str, cancel: bool, inner: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        let cancel = if cancel { format!("    CANCEL \"{called}\"\n") } else { String::new() };
        set + &lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL \"{called}\"\n{cancel}    STOP RUN.\nEND PROGRAM T.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. 1ST-PROGRAM.\nPROCEDURE DIVISION.\n    DISPLAY \"S\"\n    CALL \"{inner}\"\n    EXIT PROGRAM.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. {inner}.\nPROCEDURE DIVISION.\n    DISPLAY \"IN\"\n    EXIT PROGRAM.\nEND PROGRAM {inner}.\nEND PROGRAM 1ST-PROGRAM."
        ))
    };
    let lowered = |set: &str, called: &str, cancel: bool, inner: &str| lowered_as(&source(set, called, cancel, inner), SourceFormat::FIXED, None);
    let run = |set: &str, called: &str| shown(Ok(lowered(set, called, false, "INNER").unwrap()));
    assert_eq!(run("MAPNAME", "1ST-PROGRAM-OF-ALL"), "S\nIN\n");
    assert_eq!(run("MAPNAME", "AST0PROG"), "S\nIN\n");
    assert_eq!(run("", "1ST-PROGRAM"), "S\nIN\n");
    assert!(!run("", "1ST-PROGRAM-OF-ALL").starts_with('S'));
    // Those of the programs in others are not changed.
    let e = lowered("MAPNAME", "1ST-PROGRAM", false, "IN-IT").unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: CALL of IN-IT, which MAPNAME makes IN0IT")), "{e:?}");
    // Of CANCEL the page tells nothing.
    let e = lowered("MAPNAME", "1ST-PROGRAM", true, "INNER").unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: CANCEL of 1ST-PROGRAM with MAPNAME")), "{e:?}");
    assert_eq!(shown(Ok(lowered("MAPNAME NODYNAM", "1ST-PROGRAM", true, "INNER").unwrap())), "S\nIN\n");
}

/// HOSTCONTZERO (HRCDRHCDIRCT): with RECORD CONTAINS 0 the length of the records is that of the
/// catalog of Enterprise Server. RDW (HRCDRHCDIR95): the 4 bytes before the record area have the
/// length of the record, which is not kept, so pointers cannot go up or down.
#[test]
fn host_files() {
    let source = |set: &str, contains: &str, procedure: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f.dat\".\n\
             DATA DIVISION.\nFILE SECTION.\nFD F{contains}.\n01 R PIC X(10).\nWORKING-STORAGE SECTION.\n01 P USAGE POINTER.\n\
             PROCEDURE DIVISION.\n{procedure}\n    DISPLAY \"OK\"\n    STOP RUN."
        ))
    };
    let lowered = |set: &str, contains: &str, procedure: &str| lowered_as(&source(set, contains, procedure), SourceFormat::FIXED, None);
    let pointer = "    SET P TO ADDRESS OF R\n    SET P UP BY 1";
    assert!(lowered("", " RECORD CONTAINS 0", "").is_ok());
    let e = lowered("HOSTCONTZERO", " RECORD CONTAINS 0", "").unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: RECORD CONTAINS 0 with HOSTCONTZERO")), "{e:?}");
    assert!(lowered("HOSTCONTZERO", " RECORD CONTAINS 10", "").is_ok());
    assert!(lowered("HOSTCONTZERO NOHOSTCONTZERO", " RECORD CONTAINS 0", "").is_ok());
    assert!(lowered("", "", pointer).is_ok());
    let e = lowered("RDW", "", pointer).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: a pointer which goes up or down with RDW")), "{e:?}");
    assert!(lowered("RDW NORDW", "", pointer).is_ok());
}

/// ARITHMETIC"VSC2", "ENTCOBOL" and "OS390" (HRLHLPDF603S005): the intermediate results of the
/// mainframe, but Micro Focus stops cutting them at 18 digits before or after the point, and in floating
/// point, so that those are refused.
#[test]
fn host_arithmetic() {
    let data = "01 A PIC 9(10) VALUE 3.\n01 B PIC 9(10) VALUE 4.\n01 C PIC 9(4) VALUE 5.\n01 X PIC 9(18).";
    let lowered = |set: &str, procedure: &str| lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None);
    let small = "    COMPUTE X = C * C + C\n    DISPLAY X";
    for set in ["", "ARITHMETIC\"VSC2\"", "ARITHMETIC\"ENTCOBOL\"", "ARITHMETIC\"OS390\""] {
        assert_eq!(shown(lowered(set, small)), "000000000000000030\n", "{set}");
    }
    let large = "    COMPUTE X = A * B\n    DISPLAY X";
    assert_eq!(shown(lowered("", large)), "000000000000000012\n");
    for set in ["ARITHMETIC\"VSC2\"", "ARITHMETIC\"ENTCOBOL\""] {
        let e = lowered(set, large).unwrap_err();
        assert!(e.iter().any(|e| e.contains("not supported: an intermediate result with 20 digits before the point")), "{set} {e:?}");
    }
    assert_eq!(shown(lowered("ARITHMETIC\"VSC2\" ARITHMETIC\"MF\"", large)), "000000000000000012\n");
}

/// ARITHMETIC"OSVS" (HRLHLPDF603S005, which points to "appendices of the IBM VS COBOL for OS/VS manual"):
/// Appendix D "Intermediate Results" of GC26-3857-3 (1983), pp. 419-421, with Figure 105 on p. 421. What the
/// appendix leaves open is refused, and so is what Micro Focus does not cut, as with "VSC2".
#[test]
fn os_vs_arithmetic() {
    let data = "01 A PIC 9V99 VALUE 1.11.\n01 B PIC 9V99 VALUE 1.11.\n01 C PIC 9 VALUE 3.\n01 D PIC 9 VALUE 2.\n\
                01 X PIC 99V99.\n01 Y PIC 9V99.\n01 L PIC 9(18) VALUE 123456789012345678.\n01 Z PIC 9(18).\n\
                01 G PIC 9(9)V9(9) VALUE 0.000000001.\n01 H PIC 9(4)V9(9) VALUE 0.000000001.\n01 S PIC V9(18).\n\
                01 N PIC 9(4) COMP-5 VALUE 1.\n01 F COMP-2.";
    let lowered = |set: &str, procedure: &str| lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None);
    let os_vs = "ARITHMETIC\"OSVS\"";
    let refused = |procedure: &str, why: &str| {
        let e = lowered(os_vs, procedure).unwrap_err();
        assert!(e.iter().any(|e| e.contains(why)), "{procedure}: {e:?}");
    };
    // p. 420: a quotient has dmax decimals, here the 2 of X, A and B, where VS COBOL II keeps d1 - d2, the 4
    // of A * B; the last operation stores into X itself (the example on p. 420).
    let quotient = "    COMPUTE X = A * B / C * 100\n    DISPLAY X";
    assert_eq!(shown(lowered(os_vs, quotient)), "4100\n");
    assert_eq!(shown(lowered("ARITHMETIC\"VSC2\"", quotient)), "4107\n");
    assert_eq!(shown(lowered("", quotient)), "4107\n");
    // p. 420: a literal counts with its value, so that L * 1 has 18 places before the point, not the 19 of
    // VS COBOL II, which Micro Focus does not cut (HRLHLPDF603S005).
    let literal = "    COMPUTE Z = L * 1\n    DISPLAY Z";
    assert_eq!(shown(lowered(os_vs, literal)), "123456789012345678\n");
    let e = lowered("ARITHMETIC\"VSC2\"", literal).unwrap_err();
    assert!(e.iter().any(|e| e.contains("an intermediate result with 19 digits before the point")), "{e:?}");
    // Figure 105 (p. 421): G * H has 13 places before the point and 18 after it, more than 30, with more
    // decimals than dmax (9), so that it keeps 30 - 13 = 17 of them, and its 1E-18 is 0.
    let cut = "    IF G * H = 0\n        DISPLAY \"CUT\"\n    ELSE\n        DISPLAY \"KEPT\"\n    END-IF";
    assert_eq!(shown(lowered(os_vs, cut)), "CUT\n");
    assert_eq!(shown(lowered("", cut)), "KEPT\n");
    // With 18 decimals in dmax it would keep 30 - 18 = 12 places before the point of the 13: what becomes of
    // the digits cut off is not told.
    refused("    IF G * H = S\n        DISPLAY \"X\"\n    END-IF", "leaves it fewer places before the point");
    // The largest value of a difference: the sum of those of the operands (14 places) or the largest that it
    // can take (13). Figure 105 keeps 30 less these decimals.
    refused("    IF G * H - G * H = 0\n        DISPLAY \"X\"\n    END-IF", "which can be 13 or 14");
    // ROUNDED: dmax with the 2 decimals of Y or 3 gives the quotient other decimals (p. 419). With one
    // operation there is no intermediate result.
    let rounded = "    COMPUTE Y ROUNDED = D / C\n    DISPLAY Y";
    assert_eq!(shown(lowered(os_vs, rounded)), "067\n");
    refused("    COMPUTE Y ROUNDED = D / C + 0\n    DISPLAY Y", "whether ROUNDED counts in dmax");
    assert_eq!(shown(lowered(os_vs, "    COMPUTE Y = D / C + 0\n    DISPLAY Y")), "066\n");
    // p. 420: ** by an integral literal has d1 * op2 decimals; how other exponents are computed is not told.
    assert_eq!(shown(lowered(os_vs, "    COMPUTE X = A ** 2 + 1\n    DISPLAY X")), "0223\n");
    refused("    COMPUTE X = A ** D + 1", "an exponent which is not an integral literal");
    // Pictures, functions and floating point.
    refused("    COMPUTE X = N + 1", "N with ARITHMETIC\"OSVS\", as it can hold more digits than its picture");
    refused("    COMPUTE X = FUNCTION MAX(A B) + 1", "an intrinsic function in an arithmetic expression");
    refused("    COMPUTE F = A + 1", "for a floating-point receiver");
    assert_eq!(shown(lowered(&format!("{os_vs} ARITHMETIC\"MF\""), quotient)), "4107\n");
}

/// ARITHMETIC"OSVS", GC26-3857-3 (1983) p. 419: "In the case of an arithmetic statement containing only a single
/// pair of operands, no intermediate results are generated, except when the TRUNC option is specified for
/// COMPUTATIONAL items." TRUNC cuts what goes into a COMPUTATIONAL receiving field to its picture (p. 67), as
/// TRUNC"ANSI", the default of Micro Focus, does for COMP. Without an intermediate result Figure 105 (p. 421) does
/// not count (the example "ADD ir5 TO ir1 yielding Y" on p. 420).
#[test]
fn os_vs_single_pair() {
    let data = "01 C PIC 9 VALUE 3.\n01 D PIC 9 VALUE 2.\n01 Y PIC 9V99.\n01 CB PIC 9 COMP VALUE 3.\n01 DB PIC 9 COMP VALUE 2.\n\
                01 YB PIC 9V99 COMP VALUE 0.\n01 RB PIC 9V99 COMP VALUE 0.\n01 L PIC 9(18) VALUE 123456789012345678.\n01 Z PIC 9(18).\n\
                01 G PIC 9(9)V9(9) VALUE 0.000000001.\n01 H PIC 9(4)V9(9) VALUE 0.000000001.\n01 S PIC V9(18).\n\
                01 F COMP-2 VALUE 1.5E0.\n01 AB PIC 9V999 COMP VALUE 2.\n01 QB PIC 9V9 COMP.\n\
                01 DP PIC 9V9(8) COMP VALUE 1.\n01 DQ PIC 9V9(5) COMP VALUE 1.5.\n01 YP PIC 9(2)V9(16) COMP.";
    let lowered = |procedure: &str| lowered_as(&fixed("ARITHMETIC\"OSVS\"", data, procedure), SourceFormat::FIXED, None);
    let refused = |procedure: &str, why: &[&str]| {
        let e = lowered(procedure).unwrap_err();
        assert!(e.iter().any(|e| why.iter().all(|w| e.contains(w))), "{procedure}: {e:?}");
    };
    // p. 419: into a COMP item the single pair gives an intermediate result, whose quotient has dmax decimals,
    // 2 or 3 as ROUNDED counts in dmax or not, which the appendix does not tell. Into a DISPLAY item it is
    // stored itself, rounded from the exact quotient.
    refused("    COMPUTE YB ROUNDED = DB / CB", &["whether ROUNDED counts in dmax", "single pair of operands into a COMPUTATIONAL item under TRUNC (GC26-3857-3, p. 419)"]);
    assert_eq!(shown(lowered("    COMPUTE Y ROUNDED = D / C\n    DISPLAY Y")), "067\n");
    assert_eq!(shown(lowered("    COMPUTE YB = DB / CB\n    DISPLAY YB")), "066\n");
    assert_eq!(shown(lowered("    ADD DB TO YB\n    DISPLAY YB")), "200\n");
    // Whether TRUNC counts for a COMP operand into another receiver p. 419 does not tell: refused where that
    // changes the result, as here, and done where it does not.
    refused("    COMPUTE Y ROUNDED = DB / CB", &["does not tell whether that counts for an operand", "whether ROUNDED counts in dmax"]);
    assert_eq!(shown(lowered("    COMPUTE Y = DB / CB\n    DISPLAY Y")), "066\n");
    // DIVIDE with REMAINDER computes the quotient for its receiver, so an intermediate result with other
    // decimals is refused.
    refused("    DIVIDE DB BY CB GIVING YB ROUNDED REMAINDER RB", &["DIVIDE with REMAINDER into a COMPUTATIONAL quotient"]);
    // p. 170: the remainder is the dividend less the quotient times the divisor, with the quotient truncated to
    // its receiver, "the quotient (identifier-3)" (HRLHLHPDF80E): also where the intermediate result has more
    // decimals, as that of AB / CB, which has the 3 of AB, and QB one.
    assert_eq!(shown(lowered("    DIVIDE DB BY CB GIVING YB REMAINDER RB\n    DISPLAY YB \" \" RB")), "066 002\n");
    assert_eq!(shown(lowered("    DIVIDE AB BY CB GIVING QB REMAINDER RB\n    DISPLAY QB \" \" RB")), "06 020\n");
    // p. 419 counts the pairs of the statement: DP ** 3 is one, which TRUNC makes an intermediate result,
    // although it is computed as DP * DP * DP; DP * DP * DP itself stores its last product into YP (p. 420).
    // Either way its 24 decimals are more than the 18 of Micro Focus (HRLHLPDF603S005).
    refused("    COMPUTE YP = DP ** 3", &["an intermediate result which can have", "single pair of operands into a COMPUTATIONAL item under TRUNC"]);
    refused("    COMPUTE YP = DP * DP * DP", &["an operation which stores into the receiver"]);
    assert_eq!(shown(lowered("    COMPUTE YP = DQ ** 3\n    DISPLAY YP")), "033750000000000000\n");
    // Stored into the receiver itself: neither Figure 105 nor its 30 digits count. G * H has 13 places before
    // the point and 18 after it, and as an intermediate result it would keep 17 decimals (os_vs_arithmetic).
    assert_eq!(shown(lowered("    COMPUTE S = G * H\n    DISPLAY S")), "000000000000000001\n");
    // More than 18 places are not told for Micro Focus (HRLHLPDF603S005), but that is no intermediate result.
    refused("    COMPUTE Z = L * 10", &["an operation which stores into the receiver and can have 19 digits before the point"]);
    // Floating point with its own reason (an item which is not a number is refused before, by the semantics).
    refused("    COMPUTE F = D + 1", &["for a floating-point receiver"]);
    refused("    COMPUTE Y = F * 2 + 1", &["floating-point item F"]);
    refused("    COMPUTE Y = D ** C + 1", &["known only when the statement runs (a data-name)"]);
}

/// NOSEG (HRCDRHCDIR5V): all segments are 0, so that none is as at first each time control comes to it.
#[test]
fn no_segments() {
    let procedure = "M SECTION.\nM1.\n    PERFORM S50\n    PERFORM S50\n    STOP RUN.\nS50 SECTION 50.\nP.\n    GO TO A.\n\
                     A.\n    DISPLAY \"A\"\n    ALTER P TO PROCEED TO B\n    GO TO E.\nB.\n    DISPLAY \"B\".\nE.\n    EXIT.";
    let source = |set: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n{procedure}"))
    };
    let run = |set: &str| shown(lowered_as(&source(set), SourceFormat::FIXED, None));
    assert_eq!(run(""), "A\nA\n");
    assert_eq!(run("NOSEG"), "A\nB\n");
    assert_eq!(run("NOSEG SEG"), "A\nA\n");
}

/// TRACE (HRCDRHCDIR71): with NOTRACE, the default, READY TRACE and RESET TRACE do nothing; with TRACE
/// they show the names of paragraphs in a way which is not told.
#[test]
fn trace() {
    let lowered = |set: &str| lowered_as(&fixed(set, "", "    READY TRACE\n    DISPLAY \"X\"\n    RESET TRACE"), SourceFormat::FIXED, None);
    assert_eq!(shown(lowered("")), "X\n");
    assert_eq!(shown(lowered("TRACE NOTRACE")), "X\n");
    assert!(lowered("TRACE").is_err());
}

/// REPORT-LINE (HRCDRHCDIR5M): how long a line of a report can be, 256 by default. What happens to
/// longer ones is not told.
#[test]
fn report_line() {
    let source = |set: &str, column: usize| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f.txt\".\n\
             DATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R.\nREPORT SECTION.\nRD R.\n01 D TYPE DE LINE PLUS 1.\n    03 COLUMN {column} PIC XX VALUE \"AB\".\n\
             PROCEDURE DIVISION.\n    STOP RUN."
        ))
    };
    let lowered = |set: &str, column: usize| lowered_as(&source(set, column), SourceFormat::FIXED, None);
    assert!(lowered("", 255).is_ok());
    let e = lowered("", 256).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: a line of 257 characters, longer than the 256 of REPORT-LINE")), "{e:?}");
    let e = lowered("REPORTLINE\"132\"", 132).unwrap_err();
    assert!(e.iter().any(|e| e.contains("longer than the 132 of REPORT-LINE")), "{e:?}");
    assert!(lowered("REPORTLINE\"300\"", 256).is_ok());
}

/// RECMODE"OSVS" (HRCDRHCDIR5H): a file has records of one length only if all are described with it;
/// RECORD CONTAINS does not make them so, as it does with RECMODE"F" and "COBOL370".
#[test]
fn record_mode_osvs() {
    let source = |set: &str, records: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f.dat\".\n\
             DATA DIVISION.\nFILE SECTION.\nFD F RECORD CONTAINS 20 CHARACTERS.\n{records}\nPROCEDURE DIVISION.\n    STOP RUN."
        ))
    };
    let fixed = |set: &str, records: &str| {
        let programs = lowered_as(&source(set, records), SourceFormat::FIXED, None).unwrap();
        programs[0].files[0].organization == cobaltite_runtime::files::Organization::Fixed
    };
    let different = "01 R1 PIC X(10).\n01 R2 PIC X(20).";
    assert!(fixed("", different));
    assert!(fixed("RECMODE\"COBOL370\"", different));
    assert!(!fixed("RECMODE\"OSVS\"", different));
    assert!(!fixed("RECMODE\"VSC21\"", different));
    assert!(fixed("RECMODE\"OSVS\"", "01 R1 PIC X(10).\n01 R2 PIC X(10)."));
}

/// RM (HRCDRHCDIR5R) sets SEQUENTIAL"LINE", OLDINDEX, DISPLAY"CRT" and the sign trailing separate,
/// RM"ANSI" the same without DISPLAY"CRT" and with the sign trailing included; with both characters go to
/// a numeric item as to one justified right (HRLHLHDRMF01U917), and with RM EXIT PROGRAM closes the
/// files of the program (HRLHLHDRMF01U912); subscripts are not checked (HRLHLHDRMF01U913), which
/// changes nothing. The chapter on the dialect RM is HRLHLHDRMF01 of Visual COBOL 11.0.
#[test]
fn rm() {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let data = "01 N PIC S9(3) VALUE -12.\n01 I USAGE INDEX.\n01 M PIC 9(5).\n01 L1 PIC 9.\n01 L2 PIC 9.\n\
                01 T.\n    03 E PIC X OCCURS 3 INDEXED BY X.";
    let procedure = "    MOVE \"AB\" TO M\n    MOVE LENGTH OF N TO L1\n    MOVE LENGTH OF I TO L2\n\
                         \x20   DISPLAY L1 L2 M \"|\" UPON CONSOLE\n    MOVE \"Q\" TO E(3)\n    SET X TO 3\n    SET I TO X\n\
                         \x20   SET X TO 1\n    SET X TO I\n    IF E(X) = \"Q\" DISPLAY \"found\" UPON CONSOLE.";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    // Without RM "AB" is no integer, so zero is moved (HRLHLHPDFA02).
    assert_eq!(run(""), "3400000|\nfound\n");
    assert_eq!(run("RM"), "42   AB|\nfound\n");
    assert_eq!(run("RM\"ANSI\""), "32   AB|\nfound\n");
    assert_eq!(run("RM NORM"), "3400000|\nfound\n");
    // A subscript out of range ends the program in any case.
    let out_of_range = |set: &str| shown(lowered_as(&fixed(set, "01 T.\n    03 E PIC X OCCURS 3.\n01 J PIC 9 VALUE 4.", "    DISPLAY E(J) UPON CONSOLE"), SourceFormat::FIXED, None));
    assert_eq!(out_of_range("RM"), out_of_range(""));
    assert!(!out_of_range("").is_empty());
    // Line sequential with RM, told so or not, but not with RM"ANSI".
    let file = |set: &str, organization: &str| {
        let source = lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             \x20   SELECT F ASSIGN TO \"f.dat\"{organization}.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\n\
             PROCEDURE DIVISION.\n    STOP RUN."
        ));
        let programs = lowered_as(&format!("      $SET {set}\n{source}"), SourceFormat::FIXED, None).unwrap();
        programs[0].files[0].organization
    };
    use cobaltite_runtime::files::Organization;
    assert_eq!(file("RM", ""), Organization::Lines);
    assert_eq!(file("RM", " ORGANIZATION SEQUENTIAL"), Organization::Lines);
    assert_eq!(file("SEQUENTIAL\"LINE\"", ""), Organization::Lines);
    assert_eq!(file("RM\"ANSI\"", ""), Organization::Fixed);
    assert_eq!(file("RM SEQUENTIAL\"RECORD\"", ""), Organization::Fixed);
    // FILE STATUS with RM: up to 2.2 Update 2 the statuses are mapped onto those of RM/COBOL, which no page lists
    // (lhdrmf01 of Net Express 5.0, HRLHLHDRMF01U923 of Enterprise Developer 2.1 and 2.2 Update 2), so it is refused there. From
    // 2.3 (level 18) on, only FILETYPE"21", which DIALECT"RM" sets, gives them, and another dialect only through
    // COBFSTATCONV or CONVERTSTATUS (HRLHLHDRMF01U923, BKCGCGRMSCS003 of 2.3 Update 1 to 11.0): with RM alone a missing
    // file gives 35, as RM"ANSI" sets NOOPTIONAL-FILE (and RM DISPLAY"CRT", which needs a screen).
    let status = lines(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         \x20   SELECT F ASSIGN TO \"nf.dat\" FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
         FD F.\n01 R PIC X(4).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n    OPEN INPUT F\n\
         \x20   DISPLAY S\n    STOP RUN.",
    );
    let with_rm = format!("      $SET RM\"ANSI\"\n{status}");
    assert_eq!(shown(lowered_as(&with_rm, SourceFormat::FIXED, None)), "35\n");
    assert_eq!(shown(lowered_at(&with_rm, "MF:LEVEL-19")), "35\n");
    assert_eq!(shown(lowered_at(&with_rm, "MF:LEVEL-18")), "35\n");
    for level in ["MF:VC-2.2-U2", "MF:LEVEL-17", "MF:LEVEL-16", "MF:LEVEL-12"] {
        let e = lowered_at(&with_rm, level).unwrap_err();
        assert!(e.iter().any(|e| e.contains("not supported: FILE STATUS with RM up to 2.2 Update 2") && e.contains("HRLHLHDRMF01U923")), "{level}: {e:?}");
    }
    // Characters to a binary item are refused with RM, and tables of more than 65535 with an index with OLDINDEX.
    let e = lowered_as(&fixed("RM", "01 B PIC 9(4) COMP.", "    MOVE \"AB\" TO B"), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: moving characters to B with RM")), "{e:?}");
    let e = lowered_as(&fixed("OLDINDEX", "01 T.\n    03 E PIC X OCCURS 70000 INDEXED BY X.", ""), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: the index X of a table of more than 65535")), "{e:?}");
    // The second call opens the file again, which EXIT PROGRAM closed with RM, and writes it anew.
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-rm", std::process::id()));
    let calls = |set: &str| {
        let top = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TOP.\nPROCEDURE DIVISION.\n    CALL \"SUB\" USING \"A\"\n\
                   \x20   CALL \"SUB\" USING \"B\"\n    STOP RUN.\nEND PROGRAM TOP.\n";
        let sub = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             \x20   SELECT F ASSIGN TO \"{}\".\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nLINKAGE SECTION.\n\
             01 L PIC X.\nPROCEDURE DIVISION USING L.\n    OPEN OUTPUT F\n    WRITE R FROM L\n    EXIT PROGRAM.\nEND PROGRAM SUB.",
            path.display()
        );
        // On UNIX: RM makes F line sequential, whose lines end by the platform (BKFHFHORGSS005). The path may be long.
        let out = shown(lowered_unix(&format!("      $SET SOURCEFORMAT\"VARIABLE\" {set}\n{}", lines(&format!("{top}{sub}"))), SourceFormat::FIXED));
        let content = std::fs::read(&path).unwrap_or_default();
        let _ = std::fs::remove_file(&path);
        (out, content)
    };
    let end = "\n";
    assert_eq!(calls("RM"), (String::new(), format!("B{end}").into_bytes()));
    let (out, _) = calls("RM\"ANSI\"");
    assert!(!out.is_empty(), "{out}");
}

/// HRLHLHDRMF01U922 and RM/COBOL Language Reference 12, p. 424: STOP RUN with an integer data item or an integer literal
/// sets RETURN-CODE from it and ends the run. DIALECT"RM" sets RM"ANSI" (HRCDRHCDIR5R), and RM and RM"ANSI" take this the
/// same way here; RM/COBOL itself has it in rm_cobol.rs.
#[test]
fn stop_run_with_an_integer_hrlhlhdrmf01u922() {
    let returns = |set: &str, data: &str, procedure: &str| {
        let programs = lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None).unwrap();
        let mut out = Vec::new();
        let mut err = Vec::new();
        match run(&programs, &mut out, &mut err) {
            Ok(code) => (code, String::from_utf8(out).unwrap()),
            Err(f) => panic!("{f:?}"),
        }
    };
    let data = "01 N PIC 9(3) VALUE 5.";
    assert_eq!(returns("RM\"ANSI\"", data, "    STOP RUN 7."), (7, String::new()));
    assert_eq!(returns("RM\"ANSI\"", data, "    STOP RUN N."), (5, String::new()));
    assert_eq!(returns("RM\"ANSI\"", data, "    STOP RUN N\n    DISPLAY \"NO\"."), (5, String::new()));
    assert_eq!(returns("RM", data, "    STOP RUN 4."), (4, String::new()));
    for procedure in ["    STOP RUN \"AB\".", "    STOP RUN X."] {
        let d = format!("{data}\n01 X PIC X(2) VALUE \"AB\".");
        let errors = lowered_as(&fixed("RM\"ANSI\"", &d, procedure), SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("is not an integer data item or an integer literal") && e.contains("HRLHLHDRMF01U922")), "{procedure}: {errors:?}");
    }
}

/// EXITPROGRAM (GUID-4C982429): with "GOBACK" EXIT PROGRAM is as GOBACK, which ends the run in the
/// main program; in a called program it goes back with both, as GOBACK does (HRLHLHPDF908).
#[test]
fn exit_program() {
    let main = |set: &str, exit: &str| shown(lowered_as(&fixed(set, "", &format!("    DISPLAY \"a\"\n    {exit}\n    DISPLAY \"b\"")), SourceFormat::FIXED, None));
    for exit in ["EXIT PROGRAM", "EXIT PROGRAM RETURNING 3"] {
        assert_eq!(main("", exit), "a\nb\n");
        assert_eq!(main("EXITPROGRAM\"ANSI\"", exit), "a\nb\n");
        assert_eq!(main("EXITPROGRAM\"GOBACK\"", exit), "a\n");
        assert_eq!(main("EXITPROGRAM\"GOBACK\" EXITPROGRAM\"ANSI\"", exit), "a\nb\n");
    }
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let called = |set: &str| {
        let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. TOP.\nPROCEDURE DIVISION.\n    CALL \"SUB\"\n    DISPLAY \"back\"\n\
                      \x20   STOP RUN.\nEND PROGRAM TOP.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION.\n\
                      \x20   DISPLAY \"in\"\n    EXIT PROGRAM\n    DISPLAY \"after\".\nEND PROGRAM SUB.";
        shown(lowered_as(&format!("      $SET {set}\n{}", lines(source)), SourceFormat::FIXED, None))
    };
    assert_eq!(called("EXITPROGRAM\"ANSI\""), "in\nback\n");
    assert_eq!(called("EXITPROGRAM\"GOBACK\""), "in\nback\n");
}

/// RESTRICT-GOTO (GUID-52D8FC04): a GO TO out of the section it is in is an error; within it, it goes.
#[test]
fn restrict_go_to() {
    let procedure = |go: &str| format!("A SECTION.\nA1.\n    DISPLAY \"a\"\n    GO TO {go}.\nA2.\n    DISPLAY \"a2\"\n    STOP RUN.\nB SECTION.\nB1.\n    DISPLAY \"b\"\n    STOP RUN.");
    let lowered = |set: &str, go: &str| lowered_as(&fixed(set, "", &procedure(go)), SourceFormat::FIXED, None);
    assert_eq!(shown(lowered("RESTRICT-GOTO", "A2")), "a\na2\n");
    assert_eq!(shown(lowered("", "B1")), "a\nb\n");
    assert_eq!(shown(lowered("RESTRICT-GOTO NORESTRICT-GOTO", "B")), "a\nb\n");
    for go in ["B1", "B"] {
        let e = lowered("RESTRICT-GOTO", go).unwrap_err();
        assert!(e.iter().any(|e| e.contains(&format!("GO TO {go} goes out of the section it is in, which RESTRICT-GOTO does not allow"))), "{e:?}");
    }
}

/// INIT-BY-TYPE (GUID-FC6FFD2F): what the items of the WORKING-STORAGE SECTION without a VALUE have,
/// by their type; numeric edited items are zero with OSVS. Not those with a VALUE, nor in a REDEFINES.
#[test]
fn init_by_type() {
    let data = "01 R.\n    03 X PIC X(2).\n    03 N PIC 9(3).\n    03 E PIC ZZ9.\n    03 V PIC 9(2) VALUE 7.\n\
                01 S REDEFINES R PIC X(10).\n01 P POINTER.\n01 T.\n    03 C PIC X OCCURS 3 INDEXED BY K.\n01 I PIC 9.";
    let procedure = "    SET I TO K\n    DISPLAY \"[\" R \"]\" I\n    IF P = NULL DISPLAY \"null\".";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(run("INIT-BY-TYPE"), "[  000   07]1\nnull\n");
    assert_eq!(run("INIT-BY-TYPE OSVS"), "[  000  007]1\nnull\n");
    let e = lowered_as(&fixed("INIT-BY-TYPE", "01 J USAGE INDEX.", ""), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: J, a USAGE INDEX item without a VALUE with INIT-BY-TYPE")), "{e:?}");
    assert!(lowered_as(&fixed("INIT-BY-TYPE NOINIT-BY-TYPE", "01 J USAGE INDEX.", ""), SourceFormat::FIXED, None).is_ok());
}

/// RM-FILE-ERRORS (GUID-E8684D0C): "1" ends the run at a status greater than 2 despite FILE STATUS, "2" at an
/// invalid key too; a declarative, and for "2" an INVALID KEY phrase, comes first.
#[test]
fn rm_file_errors() {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-rmfe", std::process::id()));
    let source = |set: &str, declaratives: &str, procedure: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}' ORGANIZATION INDEXED ACCESS RANDOM RECORD KEY K FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F.\n01 R.\n    03 K PIC X(2).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{declaratives}\
             {procedure}\n",
            path.display()
        )
    };
    let execute = |set: &str, declaratives: &str, procedure: &str| shown(lowered_source(&source(set, declaratives, procedure)));
    let missing = "OPEN INPUT F DISPLAY S STOP RUN.";
    let declared = "DECLARATIVES.\nUF SECTION. USE AFTER ERROR PROCEDURE ON F.\nU1. DISPLAY 'D' S.\nEND DECLARATIVES.\nMAIN SECTION.\nM1.\n";
    let _ = std::fs::remove_file(&path);
    assert_eq!(execute("", "", missing), "35\n");
    assert_eq!(execute("$SET RM-FILE-ERRORS\"1\" NORM-FILE-ERRORS\n", "", missing), "35\n");
    let failed = execute("$SET RM-FILE-ERRORS\"1\"\n", "", missing);
    assert!(failed.starts_with("opening F (") && failed.ends_with("failed with the status 35"), "{failed}");
    assert_eq!(execute("$SET RM-FILE-ERRORS\"1\"\n", declared, missing), "D35\n35\n");
    let key = "OPEN OUTPUT F MOVE 'AB' TO K WRITE R CLOSE F OPEN INPUT F MOVE 'XY' TO K";
    let read = |set: &str, phrase: &str| execute(set, "", &format!("{key} READ F {phrase} DISPLAY S CLOSE F STOP RUN."));
    assert_eq!(read("$SET RM-FILE-ERRORS\"1\"\n", ""), "23\n");
    let failed = read("$SET RM-FILE-ERRORS\"2\"\n", "");
    assert!(failed.contains(" F (") && failed.ends_with("failed with the status 23"), "{failed}");
    assert_eq!(read("$SET RM-FILE-ERRORS\"2\"\n", "INVALID KEY DISPLAY 'I' END-READ"), "I\n23\n");
    let twice = |set: &str, declaratives: &str, phrase: &str| {
        execute(set, declaratives, &format!("OPEN OUTPUT F MOVE 'AB' TO K WRITE R WRITE R {phrase} DISPLAY S CLOSE F STOP RUN."))
    };
    assert_eq!(twice("$SET RM-FILE-ERRORS\"2\"\n", "", "INVALID KEY DISPLAY 'I' END-WRITE"), "I\n22\n");
    assert!(twice("$SET RM-FILE-ERRORS\"2\"\n", "", "").ends_with("failed with the status 22"));
    assert_eq!(twice("$SET RM-FILE-ERRORS\"2\"\n", declared, ""), "D22\n22\n");
    let _ = std::fs::remove_file(&path);
    let errors = lowered_source(&source("$SET RM-FILE-ERRORS\n", "", "STOP RUN.")).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("RM-FILE-ERRORS, as its page does not tell what it does without a number")), "{errors:?}");
}

/// PIC X(n) COMP-X and COMP-5 hold all that their bytes hold, as a PIC X COMP-X item gets the
/// statuses 254 and 255 (pracon of Server Express 2.0); DISPLAY shows them with the digits of the
/// integer item which the USAGE clause makes them the same as (HRLHLHPDF40Q), and one more.
#[test]
fn alphanumeric_binaries_hold_their_bytes() {
    check(
        "01 X1 PIC X COMP-X VALUE 250.\n01 X2 PIC X(2) COMP-5 VALUE 65535.\n01 N PIC 9(5).",
        "MOVE X1 TO N\nDISPLAY N\nADD 5 TO X1\nMOVE X1 TO N\nDISPLAY N\nDISPLAY X2\nSTOP RUN.",
        "00250\n00255\n65535\n",
    );
}

/// IGNOREEXEC makes the EXEC statements of the procedure division comments (GUID-BD48A3B0).
#[test]
fn exec_statements_as_comments() {
    let config = || ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let source = |set: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDISPLAY \"A\"\n\
             EXEC CICS RETURN END-EXEC\nEXEC SQL COMMIT END-EXEC\nDISPLAY \"B\"\nSTOP RUN.\n"
        )
    };
    assert_eq!(shown(lowered_with(&source("$SET IGNOREEXEC\n"), config(), None)), "A\nB\n");
    // Else EXEC CICS needs what it is to give.
    assert!(shown(lowered_with(&source(""), config(), None)).starts_with("EXEC CICS is only executed with"));
}

/// SIGNDISCARD (GUID-FC4EC52A): MOVE of a signed numeric item of USAGE DISPLAY to a group is as to an alphanumeric
/// item, so the sign is left out; without it the bytes are moved as they are.
#[test]
fn sign_discard() {
    let data = "01 G.\n    03 G1 PIC X(3).\n    03 G2 PIC X(3).\n01 N PIC S9(3) VALUE -12.\n\
                01 L PIC S9(3) SIGN LEADING SEPARATE VALUE -12.\n01 U PIC 9(3) VALUE 12.";
    let procedure = "    MOVE N TO G DISPLAY \"[\" G \"]\"\n    MOVE L TO G DISPLAY \"[\" G \"]\"\n    MOVE U TO G DISPLAY \"[\" G \"]\".";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(run(""), "[01r   ]\n[-012  ]\n[012   ]\n");
    assert_eq!(run("SIGNDISCARD"), "[012   ]\n[012   ]\n[012   ]\n");
    assert_eq!(run("SIGNDISCARD NOSIGNDISCARD"), "[01r   ]\n[-012  ]\n[012   ]\n");
    let d = lowered_as(&fixed("SIGNDISCARD", "01 G.\n    03 G1 PIC X(3).\n01 D PIC S9V9 VALUE -1.5.", "    MOVE D TO G DISPLAY \"[\" G \"]\"."), SourceFormat::FIXED, None);
    assert!(d.unwrap_err().iter().any(|e| e.contains("G cannot receive a number with decimals")));
}

/// DISPLAY-AT (GUID-3EEF8A6D): the colours of DISPLAY and ACCEPT with AT which tell none.
#[test]
fn display_at() {
    let colours = |set: &str, procedure: &str| {
        let text = format!("{:?}", lowered_as(&fixed(set, "01 X PIC X(2).", procedure), SourceFormat::FIXED, None).unwrap());
        text.split("colours: ").skip(1).map(|c| c.split(", blank:").next().unwrap().to_string()).collect::<Vec<_>>()
    };
    let told = colours("", "    DISPLAY X AT 0101 WITH FOREGROUND-COLOR 2 BACKGROUND-COLOR 1\n    ACCEPT X AT 0201 WITH FOREGROUND-COLOR 2 BACKGROUND-COLOR 1.");
    assert_eq!(told.len(), 2);
    assert_eq!(colours("DISPLAY-AT\"2 1\"", "    DISPLAY X AT 0101\n    ACCEPT X AT 0201."), told);
    // Those which are told stay, and without AT nothing changes.
    let other = "    DISPLAY X AT 0101 WITH FOREGROUND-COLOR 3 BACKGROUND-COLOR 4\n    ACCEPT X AT 0201 WITH FOREGROUND-COLOR 3 BACKGROUND-COLOR 4.";
    assert_eq!(colours("DISPLAY-AT\"2 1\"", other), colours("", other));
    assert_eq!(colours("DISPLAY-AT\"2 1\"", "    DISPLAY X UPON CRT."), colours("", "    DISPLAY X UPON CRT."));
    assert_eq!(colours("DISPLAY-AT\"2 1\" NODISPLAY-AT", "    DISPLAY X AT 0101."), colours("", "    DISPLAY X AT 0101."));
    let e = lowered_as(&fixed("DISPLAY-AT\"2 1\"", "01 X PIC X(2).", "    DISPLAY X AT 0101 WITH FOREGROUND-COLOR 3."), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("only one of FOREGROUND-COLOR and BACKGROUND-COLOR with DISPLAY-AT")), "{e:?}");
    let e = lowered_as(&fixed("DISPLAY-AT\"2 16\"", "01 X PIC X(2).", "    DISPLAY X AT 0101."), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("as its value has to be two colours from 0 to 15")), "{e:?}");
}

/// ALPHA-LIT-CONT (GUID-134D0D5E): with "margin", the default, a literal which goes on on the next
/// line has the spaces through column 72; with "CR" it ends at the end of the line. `$SET` with it
/// can be anywhere; with "CR" text after the right margin is refused, as the page does not tell
/// what it does.
#[test]
fn literals_continued_to_the_end_of_the_line() {
    let source = |set: &str, after: &str| {
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        format!(
            "{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n\
             \x20          DISPLAY \"[AB{after}\n      -    \"CD]\"\n           STOP RUN.\n"
        )
    };
    let config = || ParserConfig { format: SourceFormat::FIXED, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let run = |set: &str, after: &str| shown(lowered_with(&source(set, after), config(), None));
    let padded = format!("[AB{}CD]\n", " ".repeat(49));
    assert_eq!(run("", ""), padded);
    assert_eq!(run("ALPHA-LIT-CONT\"margin\"", ""), padded);
    assert_eq!(run("ALPHA-LIT-CONT\"CR\"", ""), "[ABCD]\n");
    // The spaces which are on the line stay.
    assert_eq!(run("ALPHA-LIT-CONT\"CR\"", "  "), "[AB  CD]\n");
    assert_eq!(run("ALPHA-LIT-CONT\"CR\" ALPHA-LIT-CONT\"margin\"", ""), padded);
    let long = format!("{}X", " ".repeat(52));
    assert_eq!(run("", &long), padded);
    let errors = lowered_with(&source("ALPHA-LIT-CONT\"CR\"", &long), config(), None).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("with ALPHA-LIT-CONT\"CR\" and text after the right margin")), "{errors:?}");
}

/// ALPHA-LIT-CONT"margin" (GUID-134D0D5E) with tabs padded to their stops by SOURCETABSTOP"8"
/// (HRCDRHCDIRCE): the spaces go from the column after the last character through 72, counted in the
/// columns of the stops. Two tabs take columns 1 to 16 and `"[AB` ends in column 32, so 40 spaces
/// follow; before T0218 the place after it in the line (19) was taken as its column, which gave 54.
#[test]
fn literals_continued_after_tabs_hrcdrhcdirce() {
    let source = |set: &str, line: &str| {
        format!(
            "      $SET {set}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n\
             {line}\n      -    \"CD]\"\n           STOP RUN.\n"
        )
    };
    let config = || ParserConfig { format: SourceFormat::FIXED, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let run = |set: &str, line: &str| shown(lowered_with(&source(set, line), config(), None));
    let padded = format!("[AB{}CD]\n", " ".repeat(40));
    assert_eq!(run("SOURCETABSTOP\"8\"", "\t\t    DISPLAY \"[AB"), padded);
    // The same columns written with spaces.
    assert_eq!(run("SOURCETABSTOP\"8\"", &format!("{}DISPLAY \"[AB", " ".repeat(20))), padded);
}

/// BINLIT (GUID-9B910ADC) tells whether b"" literals are numbers, the default, or booleans, which cannot be
/// moved to a numeric item (HRLHLHPDFA02). More of it: micro_focus_binlit.rs, and with items of PICTURE 1 micro_focus_bits.rs.
#[test]
fn binary_literals_with_binlit() {
    let moved = |set: &str| lowered_as(&fixed(set, "01 N PIC 9(3).", "    MOVE B\"101\" TO N\n    DISPLAY N."), SourceFormat::FIXED, None);
    for set in ["", "BINLIT\"NUMERIC\""] {
        assert_eq!(shown(moved(set)), "005\n", "{set}");
    }
    let errors = moved("BINLIT\"BOOLEAN\"").unwrap_err();
    assert!(errors.iter().any(|e| e.contains("a boolean item cannot be moved to N")), "{errors:?}");
}

/// SOURCE-ENCODING (GUID-8D8BB85B) and RUNTIME-ENCODING (GUID-12D27CD2): alphanumeric data is
/// encoded as the source, ANSI by default or UTF with a byte order mark, unless RUNTIME-ENCODING
/// tells another encoding. Then characters other than ASCII would be converted between code pages
/// of the system, which are not known here, so that they are refused; ASCII is the same in all.
/// SOURCE-ENCODING cannot be in `$SET`.
#[test]
fn source_and_runtime_encodings() {
    let run_with = |mark: Option<bool>, outside: &[&str], source: &str| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}", results.errors);
        let lines: Vec<String> = outside.iter().map(|l| l.to_string()).collect();
        let directives = std::sync::Arc::new(cobaltite_semantics::Directives::gather(&std::env::temp_dir(), None, None, &lines).unwrap());
        let options = Options { directives, byte_order_mark: mark, ..Options::of(Dialect::MicroFocus) };
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
        let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>());
        match programs {
            Ok(_) => shown(programs),
            Err(e) => e.join("\n"),
        }
    };
    let run = |outside: &[&str], source: &str| run_with(Some(false), outside, source);
    let program = |set: &str, text: &str| {
        format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nDISPLAY \"{text}\"\nSTOP RUN.\n")
    };
    let refused = "characters other than ASCII in alphanumeric literals when RUNTIME-ENCODING is not the encoding of the source";
    // As the source, ANSI without a byte order mark: the bytes as they are.
    assert_eq!(run(&[], &program("", "é")), "é\n");
    assert_eq!(run(&[], &program("$SET RUNTIME-ENCODING\"ANSI\"\n", "é")), "é\n");
    assert!(run(&[], &program("$SET RUNTIME-ENCODING\"UTF8\"\n", "é")).contains(refused));
    assert!(run(&[], &program("$SET RUNTIME-ENCODING\"OEM\"\n", "é")).contains(refused));
    assert_eq!(run(&[], &program("$SET RUNTIME-ENCODING\"UTF8\"\n", "e")), "e\n");
    // A byte order mark makes the source UTF; the reader takes it away, so the options tell it.
    assert_eq!(run_with(Some(true), &[], &program("$SET RUNTIME-ENCODING\"UTF8\"\n", "é")), "é\n");
    assert!(run_with(Some(true), &[], &program("$SET RUNTIME-ENCODING\"ANSI\"\n", "é")).contains(refused));
    // Where it is not known, the encoding of the source is not, unless it is UTF anyway.
    assert!(run_with(None, &[], &program("$SET RUNTIME-ENCODING\"ANSI\"\n", "é")).contains(refused));
    assert_eq!(run_with(None, &[], &program("", "é")), "é\n");
    assert_eq!(run_with(None, &["SOURCE-ENCODING\"UTF8\""], &program("$SET RUNTIME-ENCODING\"UTF8\"\n", "é")), "é\n");
    // SOURCE-ENCODING from outside the source.
    assert_eq!(run(&["SOURCE-ENCODING\"UTF8\""], &program("$SET RUNTIME-ENCODING\"UTF8\"\n", "é")), "é\n");
    assert_eq!(run(&["SOURCE-ENCODING\"OEM\" RUNTIME-ENCODING\"OEM\""], &program("", "é")), "é\n");
    assert!(run(&["SOURCE-ENCODING\"UTF16\""], &program("$SET RUNTIME-ENCODING\"ANSI\"\n", "é")).contains(refused));
    assert!(run(&[], &program("$SET SOURCE-ENCODING\"UTF8\"\n", "e")).contains("as it can only be given outside it"));
}

/// DEFAULTBYTE (HRCDRHCDIR2L): each byte of the WORKING-STORAGE SECTION without a VALUE has this byte, as it is.
#[test]
fn default_byte() {
    let data = "01 R.\n    03 X PIC X(2).\n    03 N PIC 9(2) COMP.\n    03 V PIC X VALUE 'v'.\n01 I PIC X(2) VALUE 'ii'.\n\
                01 T.\n    03 C PIC X OCCURS 2 INDEXED BY K.\n01 S REDEFINES T PIC X(2).";
    let procedure = "    DISPLAY \"[\" R \"]\" I \"[\" S \"]\"\n    SET K UP BY 0.";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(run("DEFAULTBYTE\"65\""), "[AAAv]ii[AA]\n");
    assert_eq!(run("DEFAULTBYTE\"0\""), "[\0\0\0v]ii[\0\0]\n");
    assert_eq!(run("DEFAULTBYTE\"32\""), "[   v]ii[  ]\n");
}

/// A pointer without a VALUE: "USAGE POINTER initialized to NULL" is what ISO2002"2" adds (HRCDRHCDIR3V), and the rule of
/// HRLHLHPDF40R has the mark of ISO2002, so by default it has the bytes of DEFAULTBYTE as other items (HRCDRHCDIR2L).
#[test]
fn pointers_without_a_value_hrcdrhcdir3v_hrlhlhpdf40r() {
    let data = "01 P USAGE POINTER.\n01 Q USAGE POINTER VALUE NULL.";
    let procedure = "    IF P = NULL DISPLAY \"P\" ELSE DISPLAY \"-\" END-IF\n    IF Q = NULL DISPLAY \"Q\" ELSE DISPLAY \"-\" END-IF";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(run(""), "-\nQ\n");
    assert_eq!(run("DEFAULTBYTE\"0\""), "P\nQ\n");
}

/// CHECKDIV"ACOS" (HRCDRHCDIR1U): by zero the quotient and the remainder of DIVIDE get the dividend. ON SIZE ERROR
/// still comes first, and other divisions are refused, as the page does not tell what they give.
#[test]
fn division_by_zero_of_acos() {
    let data = "01 A PIC 9(3) VALUE 125.\n01 Z PIC 9 VALUE 0.\n01 T PIC 9 VALUE 2.\n01 Q PIC 9(3).\n01 R PIC 9(3).\n01 B PIC 9(3) VALUE 7.";
    let procedure = "    DIVIDE A BY Z GIVING Q REMAINDER R\n    DISPLAY Q \" \" R\n    DIVIDE Z INTO A GIVING Q ROUNDED\n    DISPLAY Q\n\
                     \x20   DIVIDE Z INTO B\n    DISPLAY B\n    DIVIDE T INTO B\n    DISPLAY B\n\
                     \x20   DIVIDE Z INTO A GIVING Q\n      ON SIZE ERROR DISPLAY \"SE\" END-DIVIDE\n    DISPLAY Q\n    COMPUTE Q = A / 5\n    DISPLAY Q.";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(run("CHECKDIV\"ACOS\""), "125 125\n125\n007\n003\nSE\n125\n025\n");
    let e = lowered_as(&fixed("CHECKDIV\"ACOS\"", data, "    COMPUTE Q = A / T."), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("not supported: a division outside DIVIDE without ON SIZE ERROR with CHECKDIV\"ACOS\"")), "{e:?}");
    assert!(lowered_as(&fixed("CHECKDIV\"ACOS\"", data, "    COMPUTE Q = A / T ON SIZE ERROR CONTINUE END-COMPUTE."), SourceFormat::FIXED, None).is_ok());
}

/// COMMAND-LINE-LINKAGE (GUID-5C6BEF2F, HRRTRHRTCF05): the first program gets the command line as its parameter,
/// the length in two bytes and then the text.
#[test]
fn command_line_linkage() {
    let source = |set: &str, linkage: &str, procedure: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION{procedure}\n    STOP RUN.");
        format!("      $SET {set}\n") + &lines(&text)
    };
    let run_with = |source: &str, toml: Option<&str>, arguments: &[&str]| {
        let programs = lowered_as(source, SourceFormat::FIXED, None).unwrap();
        let description = toml.map(|t| cobaltite_interp::description::Description::parse(&format!("format = 1\n{t}"), "in.toml", std::path::Path::new("")).unwrap());
        let mut described = description.map(cobaltite_interp::Described::new);
        let mut out = Vec::new();
        let world = cobaltite_interp::World {
            input: &mut std::io::empty(),
            out: &mut out,
            errors: &mut Vec::new(),
            now: &cobaltite_interp::now,
            switches: Vec::new(),
            arguments: arguments.iter().map(|a| a.to_string()).collect(),
            debugging: false,
            mcs: None,
            described: described.as_mut(),
            terminal: None,
        };
        match cobaltite_interp::run_in(&programs, world) {
            Ok(_) => String::from_utf8(out).unwrap(),
            Err(Failure::Program { text, .. } | Failure::Input(text)) => text,
            Err(e) => panic!("{e}"),
        }
    };
    let p = "01 P.\n    03 P-LEN PIC 9(4) COMP.\n    03 P-TEXT PIC X(256).";
    let show = " USING P.\n    DISPLAY P-LEN \"[\" P-TEXT(1:P-LEN) \"]\"";
    let linked = source("COMMAND-LINE-LINKAGE", p, show);
    assert_eq!(run_with(&linked, None, &["one", "two 2"]), "0009[one two 2]\n");
    assert_eq!(run_with(&linked, Some("arguments = [\"x\"]"), &[]), "0001[x]\n");
    // The same without a parameter, and as the parameter would be after NOCOMMAND-LINE-LINKAGE.
    assert_eq!(run_with(&source("COMMAND-LINE-LINKAGE", p, ".\n    DISPLAY \"none\""), None, &["one"]), "none\n");
    let unlinked = source("COMMAND-LINE-LINKAGE NOCOMMAND-LINE-LINKAGE", p, show);
    assert_eq!(run_with(&unlinked, Some("parm = \"A\""), &[]), "0001[A]\n");
    let given = run_with(&linked, Some("parm = \"A\""), &[]);
    assert_eq!(given, "T gets the command line with COMMAND-LINE-LINKAGE, so the description of the input has no `parm` or `parameters`");
    let two = source("COMMAND-LINE-LINKAGE", &format!("{p}\n01 Q PIC X."), " USING P Q.\n    DISPLAY Q");
    assert_eq!(run_with(&two, None, &[]), "T gets the command line with COMMAND-LINE-LINKAGE, so it has one parameter, not 2");
}

/// An XD of the XML syntax has no TYPEDEF, EXTERNAL, THREAD-LOCAL, VALUE or ANY LENGTH
/// (BKDIDIXMLES004 of Visual COBOL and Enterprise Developer 3.0 to 11.0).
#[test]
fn an_xd_has_not_all_clauses() {
    let program = |record: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let source = "      $SET PREPROCESS(PREXML) ENDP\n".to_string()
            + &lines(&format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN \"out.xml\" ORGANIZATION IS XML.\nDATA DIVISION.\nFILE SECTION.\nXD F.\n{record}\n\
                 WORKING-STORAGE SECTION.\n01 W PIC X VALUE 'a'.\nPROCEDURE DIVISION.\n    STOP RUN."
            ));
        lowered_as(&source, SourceFormat::FIXED, None).map(|p| p[0].to_string()).unwrap_err()
    };
    for (record, word) in [("01 R PIC X VALUE 'a'.", "VALUE"), ("01 R PIC X IS EXTERNAL.", "EXTERNAL"), ("01 R PIC X IS THREAD-LOCAL.", "THREAD-LOCAL")] {
        let errors = program(record);
        assert!(errors.iter().any(|e| e.contains(&format!("{word} is not for an item of an XD"))), "{errors:?}");
    }
    // The VALUE of the WORKING-STORAGE is not in the XD.
    assert!(!program("01 R PIC X.").iter().any(|e| e.contains("of an XD")));
}

/// The errors of a source with the XML syntax of Micro Focus: two XML files F and X, and a line sequential file G.
fn xml_errors(xd: &str, storage: &str, procedure: &str) -> Vec<String> {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let source = "      $SET PREPROCESS(PREXML) ENDP\n".to_string()
        + &lines(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN \"f.xml\" ORGANIZATION IS XML.\nSELECT X ASSIGN \"x.xml\" ORGANIZATION IS XML.\n\
             SELECT G ASSIGN \"g.txt\" ORGANIZATION IS LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\n\
             FD G.\n01 GR PIC X.\nXD F.\n{xd}\nXD X.\n01 XR PIC X.\nWORKING-STORAGE SECTION.\n{storage}\n\
             PROCEDURE DIVISION.\n{procedure}\n    STOP RUN."
        ));
    lowered_as(&source, SourceFormat::FIXED, None).map(|p| p[0].to_string()).unwrap_err()
}

/// "XML Preprocessor Restrictions" (HRLHLHXMLS16 of Visual COBOL and Enterprise Developer 3.0 to 11.0, and of
/// Enterprise Developer 2.1): a level 78 used in an XD is described in that XD, and one of an XD is used only in that
/// XD and in the procedure division, not in another section of the data division.
#[test]
fn level_78_of_an_xd_stays_in_it() {
    let has = |errors: &[String], text: &str| errors.iter().any(|e| e.contains(text));
    const IN_XD: &str = "78 N VALUE 3.\n01 R.\n    03 E PIC X OCCURS N.";
    let fine = xml_errors(IN_XD, "01 W PIC X.", "    DISPLAY N");
    assert!(!has(&fine, "level 78"), "{fine:?}");
    // N of the XD in the WORKING-STORAGE SECTION.
    let outside = xml_errors(IN_XD, "01 W PIC X OCCURS N.", "    DISPLAY N");
    assert!(has(&outside, "the level 78 N of an XD is only for that XD and the procedure division"), "{outside:?}");
    // M of the WORKING-STORAGE SECTION in the XD.
    let from_storage = xml_errors("01 R.\n    03 E PIC X OCCURS M.", "78 M VALUE 2.\n01 W PIC X.", "    DISPLAY M");
    assert!(has(&from_storage, "the level 78 M is used in an XD, so it has to be described in that XD"), "{from_storage:?}");
    // The same in the value of another level 78 (HRLHLHXMLS16): N of the XD in a level 78 of the WORKING-STORAGE
    // SECTION, and M of the WORKING-STORAGE SECTION in a level 78 of the XD.
    let in_value = xml_errors(IN_XD, "78 L VALUE N.\n01 W PIC X.", "    DISPLAY L");
    assert!(has(&in_value, "the level 78 N of an XD is only for that XD and the procedure division"), "{in_value:?}");
    let into_xd = xml_errors("78 K VALUE M.\n01 R PIC X.", "78 M VALUE 2.\n01 W PIC X.", "    DISPLAY K");
    assert!(has(&into_xd, "the level 78 M is used in an XD, so it has to be described in that XD"), "{into_xd:?}");
    // That it comes later is not told besides: before the FILE SECTION it would be refused as well.
    assert!(!has(&from_storage, "before it has been described") && !has(&into_xd, "before it has been described"), "{from_storage:?} {into_xd:?}");
    // Another name in the same value is told.
    let both = xml_errors("78 K VALUE J + M.\n78 J VALUE 1.\n01 R PIC X.", "78 M VALUE 2.\n01 W PIC X.", "    DISPLAY K");
    assert!(has(&both, "the level 78 M is used in an XD") && has(&both, "J is used before it has been described"), "{both:?}");
    // A level 78 of the XD in the value of another one of the same XD is in its scope.
    let same = xml_errors("78 N VALUE 3.\n78 K VALUE N.\n01 R PIC X.", "01 W PIC X.", "    DISPLAY K");
    assert!(!has(&same, "level 78"), "{same:?}");
}

/// HRLHLHXMLS16: READ and WRITE of an XML file have no AT END or INVALID KEY phrase; the status of the file is used
/// instead. NOT AT END and NOT INVALID KEY, which the page does not name, are refused. A file of another organization
/// keeps its phrases: a reading of "Use the XML FILE status variable instead", not words of the page.
#[test]
fn xml_files_have_no_at_end_or_invalid_key() {
    let has = |errors: &[String], text: &str| errors.iter().any(|e| e.contains(text));
    let read = xml_errors("01 R PIC X.", "01 W PIC X.", "    OPEN INPUT F\n    READ F AT END DISPLAY 'E' END-READ");
    assert!(has(&read, "READ of an XML file has no AT END phrase"), "{read:?}");
    let write = xml_errors("01 R PIC X.", "01 W PIC X.", "    OPEN OUTPUT F\n    WRITE R INVALID KEY DISPLAY 'E' END-WRITE");
    assert!(has(&write, "WRITE of an XML file has no INVALID KEY phrase"), "{write:?}");
    let not = xml_errors("01 R PIC X.", "01 W PIC X.", "    OPEN INPUT F\n    READ F NOT AT END DISPLAY 'R' END-READ");
    assert!(has(&not, "NOT AT END in a READ of an XML file"), "{not:?}");
    assert!(!has(&not, "has no AT END phrase"), "{not:?}");
    let other = xml_errors("01 R PIC X.", "01 W PIC X.", "    OPEN INPUT G\n    READ G AT END DISPLAY 'E' END-READ");
    assert!(!has(&other, "of an XML file"), "{other:?}");
}

/// HRLHLHXMLS16: all names with the prefix `PREXML--` are kept for the preprocessor.
#[test]
fn prexml_names_are_kept_for_the_preprocessor() {
    let has = |errors: &[String], text: &str| errors.iter().any(|e| e.contains(text));
    let kept = xml_errors("01 R PIC X.", "01 PREXML--W PIC X.\n78 PREXML--N VALUE 1.\n01 V PIC X.\n    88 PREXML--C VALUE 'A'.", "    DISPLAY V");
    for name in ["PREXML--W", "PREXML--N", "PREXML--C"] {
        assert!(has(&kept, &format!("{name}: names beginning PREXML-- are kept for the XML preprocessor")), "{kept:?}");
    }
    let other = xml_errors("01 R PIC X.", "01 PREXML-W PIC X.", "    DISPLAY PREXML-W");
    assert!(!has(&other, "PREXML--"), "{other:?}");
    // The page is of "applications using the XML Preprocessor": PREPROCESS(PREXML) without an XML file too, but not a
    // program without it.
    let program = |set: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let source = set.to_string()
            + &lines("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PREXML--W PIC X VALUE 'a'.\nPROCEDURE DIVISION.\n    DISPLAY PREXML--W\n    STOP RUN.");
        match lowered_as(&source, SourceFormat::FIXED, None) {
            Ok(_) => Vec::new(),
            Err(errors) => errors,
        }
    };
    let set = program("      $SET PREPROCESS(PREXML) ENDP\n");
    assert!(has(&set, "PREXML--W: names beginning PREXML-- are kept for the XML preprocessor"), "{set:?}");
    let plain = program("");
    assert!(!has(&plain, "PREXML--"), "{plain:?}");
}

/// The XML syntax of Micro Focus (HRLHLHXMLS01 to HRLHLHXMLS17, and the guide, BKDIDIXMLES002 to
/// 009) is parsed, but its programs are refused: the examples (BKDIDIXMLES006) do not tell signs,
/// decimal points, escaped characters, declarations or the encoding, which the status of a WRITE
/// would need exact. The XML Extensions (GUID-94C902E2) are no syntax of the compiler but a
/// copybook which turns them into calls of the library xmlif by REPLACE (GUID-A1EA9089,
/// GUID-5C5BE432); neither the copybooks (of lixmldef.cpy only its item XML-data-group, GUID-889B3758; only
/// lixmltrm.cpy and lixmldsp.cpy in full, GUID-4119B965, GUID-AAA1CAEE, which hold XML statements, not the CALLs) nor the
/// model files of XMLGEN are told (GUID-8813ACAB, GUID-F39B1215), so a program with them stops at the copybook,
/// which is not found.
#[test]
fn xml_of_micro_focus_is_refused() {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let xml = "      $SET PREPROCESS(PREXML) ENDP\n".to_string()
        + &lines("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN \"out.xml\" ORGANIZATION IS XML.\nDATA DIVISION.\nFILE SECTION.\nXD F.\n01 R PIC X(5).\n\
                 PROCEDURE DIVISION.\n    OPEN OUTPUT F WRITE R CLOSE F STOP RUN.");
    assert!(!lowered_as(&xml, SourceFormat::FIXED, None).unwrap_err().is_empty());
    let extensions = lines("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY \"lixmlall.cpy\".\n\
                 PROCEDURE DIVISION.\n    XML INITIALIZE.\n    STOP RUN.");
    let errors = lowered_as(&extensions, SourceFormat::FIXED, None).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("COPY \"lixmlall.cpy\"")), "{errors:?}");
}

/// DECLARE"1" (GUID-7A717371, GUID-E7356F19): an item of DECLARE is in the LOCAL-STORAGE SECTION and keeps what it has
/// from one PERFORM of its section to the next. With DECLARE"2", the default, it is allocated anew, so what it has
/// then is undefined.
#[test]
fn declare_directive() {
    let procedure = "M SECTION.\n    PERFORM S\n    PERFORM S\n    STOP RUN.\nS SECTION.\n    DECLARE X AS BINARY-LONG\n    \
                     ADD 1 TO N\n    IF N = 2\n        DISPLAY X\n    END-IF\n    MOVE 7 TO X.";
    let source = |set: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\nPROCEDURE DIVISION.\n{procedure}"))
    };
    let run = |set: &str| shown(lowered_as(&source(set), SourceFormat::FIXED, None));
    assert_eq!(run("DECLARE\"1\""), "+0000000007\n");
    assert_ne!(run(""), "+0000000007\n");
    assert_eq!(run("DECLARE\"1\" DECLARE\"2\""), run(""));
    let parameterized = "M SECTION.\n    PERFORM P(1)\n    STOP RUN.\nP SECTION (A AS BINARY-LONG).\n    DECLARE X AS BINARY-LONG = A\n    DISPLAY X.";
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let with = |set: &str| format!("      $SET {set}\n") + &lines(&format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n{parameterized}"));
    let errors = lowered_as(&with("DECLARE\"1\""), SourceFormat::FIXED, None).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: DECLARE\"1\" in a program with parameterized sections")), "{errors:?}");
    assert_eq!(shown(lowered_as(&with("DECLARE\"2\""), SourceFormat::FIXED, None)), "+0000000001\n");
}

/// SOURCETABSTOP (HRCDRHCDIRCE): a tab goes to the next stop, every 8 columns by default (that of
/// the command line), which decides the areas in fixed format, and it is padded with spaces, also
/// in a literal. NO-SOURCETABSTOP keeps it, x"09", which the page has it for.
#[test]
fn tab_stops() {
    let config = || ParserConfig { format: SourceFormat::FIXED, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let source = |set: &str, line: &str| {
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n{line}\n           STOP RUN.\n")
    };
    // Five spaces and a tab: with stops every 2 columns the star is in column 7, a comment line.
    let star = "     \t* NOT A STATEMENT\n           DISPLAY \"A\"";
    assert_eq!(shown(lowered_with(&source("SOURCETABSTOP\"2\"", star), config(), None)), "A\n");
    let parser = CobolParser::new(config()).unwrap();
    assert!(!parser.parse_string(&source("", star)).valid);
    assert!(!parser.parse_string(&source("SOURCETABSTOP\"8\"", star)).valid);
    // In a literal: the tab is in column 22, the next stop of 8 is 24, of 2 it is 22.
    let literal = "           DISPLAY \"A\tB\"";
    assert_eq!(shown(lowered_with(&source("", literal), config(), None)), "A   B\n");
    assert_eq!(shown(lowered_with(&source("SOURCETABSTOP\"2\"", literal), config(), None)), "A B\n");
    assert_eq!(shown(lowered_with(&source("NO-SOURCETABSTOP", literal), config(), None)), "A\tB\n");
    // With NO-SOURCETABSTOP a tab is one column: the star after five spaces and a tab is in column 7.
    assert_eq!(shown(lowered_with(&source("NO-SOURCETABSTOP", star), config(), None)), "A\n");
}

/// CONVSPACE (HRCDRHCDIR26 of Visual COBOL 8.0 and 11.0; cyadir of Object COBOL 4.1, Server Express 2.0
/// and 4.0 SP2, all the same): it "converts double-byte space characters in COBOL source files to
/// single-byte spaces on input", is the default, and "only has an effect when the DBSPACE Compiler
/// directive is off". Each becomes two, the double-byte space of NODBSPACE, "two ASCII space characters
/// (x"2020")" (HRCDRHCDIR2J; cyadir of Server Express 2.0): here in Shift_JIS, where it is x"8140". On
/// input: in a literal as anywhere else. DBSPACE is the default above MF"7", and can be anywhere
/// (HRCDRHCDIR2J). In a source in UTF-8 U+3000 has three bytes, and no page tells how many single-byte
/// spaces it becomes: refused where it would be converted (T0218, docs/evidence/README.md convspace-utf8; the same
/// text in Enterprise Developer 12.0, flt1742953116941_1 and scz1742953135728_1).
#[test]
fn double_byte_spaces_of_the_source() {
    let config = |dialect: &str| ParserConfig { format: SourceFormat::FIXED, dialect: cobaltite_parser::Dialect::from_name(dialect), ..Default::default() };
    let source = |sets: &[&str], line: &str| {
        let sets: String = sets.iter().map(|s| format!("      $SET {s}\n")).collect();
        format!("{sets}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n{line}\n           STOP RUN.\n")
    };
    let in_sjis = |f: &dyn Fn() -> String| {
        cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
        let out = f();
        cobaltite_core::util::set_thread_source_encoding(None).unwrap();
        out
    };
    let literal = "           DISPLAY \"A\u{3000}B\"";
    let run = |dialect: &str, sets: &[&str]| shown(lowered_with(&source(sets, literal), config(dialect), None));
    let run_sjis = |dialect: &str, sets: &[&str]| in_sjis(&|| run(dialect, sets));
    // DBSPACE, the default: CONVSPACE does nothing.
    assert_eq!(run("MF", &[]), "A\u{3000}B\n");
    assert_eq!(run("MF", &["DBSPACE"]), "A\u{3000}B\n");
    // NODBSPACE: two single-byte spaces, unless NOCONVSPACE.
    assert_eq!(run_sjis("MF", &["NODBSPACE"]), "A  B\n");
    assert_eq!(run_sjis("MF", &["NODBSPACE CONVSPACE"]), "A  B\n");
    assert_eq!(run("MF", &["NODBSPACE NOCONVSPACE"]), "A\u{3000}B\n");
    // Up to MF"7" NODBSPACE is the default; MF"8" and the directives which set DBSPACE turn it on. A product of level 8 starts with NODBSPACE too (help of
    // Microsoft COBOL 5.0), and one of level 9, release 3.1, with DBSPACE (changes.1 of COBOL 3.2); MF"n" changes neither.
    // CONVSPACE came with level 9 (system-reference-2-34; the list of directives of that help has none), so up to level 8 the source stays as it is, with
    // NODBSPACE too.
    for (dialect, sets) in [("MF:LEVEL-6", &[][..]), ("MF:LEVEL-7", &[]), ("MF:LEVEL-7", &["NODBSPACE"]), ("MF:LEVEL-8", &[]), ("MF:LEVEL-8", &["MF\"8\""]), ("MF:LEVEL-8", &["NODBSPACE"]), ("MF:LEVEL-8", &["VSC2\"1\""])] {
        assert_eq!(run(dialect, sets), "A\u{3000}B\n", "{dialect} {sets:?}");
        assert_eq!(run_sjis(dialect, sets), "A\u{3000}B\n", "{dialect} {sets:?}");
    }
    // The mainframe dialects set DBSPACE (HRCDRHCDIR9D, HRCDRHCDIR91, HRCDRHCDIR8Y).
    for set in ["ENTCOBOL", "OS390", "MVS"] {
        for dialect in ["MF", "MF:SX-4.0-SP2"] {
            assert_eq!(run(dialect, &[&format!("NODBSPACE {set}")]), "A\u{3000}B\n", "{dialect} {set}");
        }
        assert_eq!(run_sjis("MF", &[&format!("{set} NODBSPACE")]), "A  B\n", "{set}");
    }
    // VSC2 above 1, or without a value, and COBOL370 set DBSPACE (HRCDRHCDIR76, HRCDRHCDIR8L; system-reference-2-33 and 2-44).
    for (dialect, set) in [("MF", "VSC2"), ("MF", "VSC2\"4\""), ("MF", "COBOL370\"1\""), ("MF:LEVEL-9", "VSC2"), ("MF:OC-4.1", "VSC2\"4\"")] {
        assert_eq!(run(dialect, &[&format!("NODBSPACE {set}")]), "A\u{3000}B\n", "{dialect} {set}");
    }
    assert_eq!(run_sjis("MF", &["NODBSPACE VSC2\"1\""]), "A  B\n");
    for set in ["DBSPACE", "DBSPACE MF\"8\"", "DBCS\"2\"", "SAA", "VSC2", "VSC2\"2\"", "VSC2\"4\"", "COBOL370", "COBOL370\"1\""] {
        assert_eq!(run("MF:LEVEL-8", &[set]), "A\u{3000}B\n", "{set}");
    }
    assert_eq!(run("MF:LEVEL-9", &[]), "A\u{3000}B\n");
    assert_eq!(run("MF:LEVEL-9", &["MF\"7\""]), "A\u{3000}B\n");
    assert_eq!(run_sjis("MF:LEVEL-9", &["NODBSPACE MF\"9\""]), "A  B\n");
    // So with the directive (HRCDRHCDIR4E), unless another one tells DBSPACE, before it or after it.
    for name in ["MF", "MFLEVEL", "LANGLEVEL"] {
        assert_eq!(run_sjis("MF", &[&format!("{name}\"7\"")]), "A  B\n", "{name}");
        assert_eq!(run("MF", &[&format!("{name}\"8\"")]), "A\u{3000}B\n", "{name}");
        assert_eq!(run("MF", &[&format!("DBSPACE {name}\"7\"")]), "A\u{3000}B\n", "{name}");
        assert_eq!(run("MF", &[&format!("{name}\"7\" DBSPACE")]), "A\u{3000}B\n", "{name}");
        assert_eq!(run("MF:LEVEL-7", &["NODBSPACE", &format!("{name}\"7\" DBSPACE")]), "A\u{3000}B\n", "{name}");
    }
    assert_eq!(run("MF:LEVEL-7", &["DBSPACE"]), "A\u{3000}B\n");
    assert_eq!(run("MF", &["NODBSPACE", "DBSPACE"]), "A\u{3000}B\n");
    // Outside a literal too: the line is read with two single-byte spaces in place of each.
    let parser = CobolParser::new(config("MF")).unwrap();
    let outside = "\u{3000}\u{3000}\u{3000}\u{3000}\u{3000}DISPLAY\u{3000}\"A\"";
    let has_wide = |sets: &[&str]| {
        cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
        let r = parser.parse_string(&source(sets, outside));
        cobaltite_core::util::set_thread_source_encoding(None).unwrap();
        assert!(r.valid, "{:?}", r.errors);
        r.tree.unwrap().tokens().iter().any(|t| t.text().contains('\u{3000}'))
    };
    // Without a level it is MF"10" with the products of level 11 (cyadir), and else that of the release where the settings take it
    // (UDI070): both set DBSPACE.
    for (dialect, sets, expected) in [
        ("MF:SX-2.2", "NODBSPACE", false), ("MF:SX-2.2", "NODBSPACE MF", true), ("MF:SX-2.2", "NODBSPACE LANGLEVEL", true), ("MF:SX-2.2", "MF NODBSPACE", false),
        ("MF", "NODBSPACE MF", true), ("MF", "NODBSPACE MFLEVEL", true), ("MF", "MF NODBSPACE", false), ("MF:LEVEL-7", "MF", true),
    ] {
        let parser = CobolParser::new(config(dialect)).unwrap();
        let wide = in_sjis(&|| {
            let r = parser.parse_string(&source(&[sets], outside));
            assert!(r.valid, "{dialect} {sets}: {:?}", r.errors);
            r.tree.unwrap().tokens().iter().filter(|t| t.text().contains('\u{3000}')).count().to_string()
        });
        assert_eq!(wide != "0", expected, "{dialect} {sets}");
    }
    assert!(!has_wide(&["NODBSPACE"]));
    assert!(has_wide(&["NODBSPACE NOCONVSPACE"]));
    assert!(has_wide(&[]));
    assert_eq!(in_sjis(&|| shown(lowered_with(&source(&["NODBSPACE"], outside), config("MF"), None))), "A\n");
    // In UTF-8 it would be converted: refused where the number of spaces matters, here in a literal, and kept
    // as it is, once for each line.
    let why = "in a source in UTF-8 with CONVSPACE and NODBSPACE";
    let executing = |dialect: &str| ParserConfig { executing: true, ..config(dialect) };
    let converted: [(&str, &[&str]); 3] = [("MF", &["NODBSPACE"]), ("MF", &["NODBSPACE CONVSPACE"]), ("MF:LEVEL-9", &["NODBSPACE"])];
    for (dialect, sets) in converted {
        let r = CobolParser::new(executing(dialect)).unwrap().parse_string(&source(sets, literal));
        assert!(!r.valid);
        let errors: Vec<String> = r.errors.iter().map(|e| e.text.clone()).collect();
        assert_eq!(errors.iter().filter(|e| e.contains(why) && e.contains("HRCDRHCDIR26") && e.contains("HRCDRHCDIR2J")).count(), 1, "{errors:?}");
    }
    let r = parser.parse_string(&source(&["NODBSPACE"], outside));
    assert!(r.valid && r.tree.unwrap().tokens().iter().any(|t| t.text().contains('\u{3000}')));
    assert!(r.warnings.iter().any(|w| w.text.contains(why)), "{:?}", r.warnings);
    // Not refused where nothing is converted.
    let kept: [(&str, &[&str]); 6] = [("MF", &[]), ("MF", &["NODBSPACE NOCONVSPACE"]), ("MF:LEVEL-7", &[]), ("MF:LEVEL-8", &[]), ("MF:LEVEL-8", &["NODBSPACE"]), ("MF:LEVEL-9", &[])];
    for (dialect, sets) in kept {
        assert!(CobolParser::new(executing(dialect)).unwrap().parse_string(&source(sets, literal)).valid);
    }
    // Where the rest of the line is comment or not read, the number changes nothing: not refused. Where text
    // follows it, or it moves the indicator, it is.
    let refusal = |line: &str| {
        let r = CobolParser::new(executing("MF")).unwrap().parse_string(&source(&["NODBSPACE CONVSPACE"], line));
        let errors: Vec<String> = r.errors.iter().map(|e| e.text.clone()).filter(|e| e.contains(why)).collect();
        assert_eq!(r.valid, errors.is_empty(), "{:?}", r.errors);
        errors.first().map(|e| e.split(", in a source").next().unwrap_or_default().to_string())
    };
    let at = |column: i32, place: &str| Some(format!("line 5: not supported: the double-byte space U+3000 in column {column}, {place}"));
    // A comment line, after a floating comment, only blanks after it, the identification area (column 73
    // on), and text there beyond the two columns which could move into the program text.
    assert_eq!(refusal("      *A\u{3000}B COMMENT"), None);
    assert_eq!(refusal("           DISPLAY \"A\" *> X\u{3000}Y"), None);
    assert_eq!(refusal("           DISPLAY \"A\"\u{3000}"), None);
    assert_eq!(refusal("           DISPLAY \"A\"\u{3000} *> X"), None);
    assert_eq!(refusal(&format!("           DISPLAY \"A\"{}X\u{3000}", " ".repeat(50))), None);
    assert_eq!(refusal(&format!("           DISPLAY \"A\"\u{3000}{}X", " ".repeat(49))), None);
    // Program text after it, text in column 73, a literal, the sequence number area.
    assert_eq!(refusal("           DISPLAY\u{3000}\"A\""), at(19, "before other text of the line"));
    assert_eq!(refusal(&format!("           DISPLAY \"A\"\u{3000}{}X", " ".repeat(47))), at(23, "before other text of the line"));
    assert_eq!(refusal("           DISPLAY \"A\u{3000}B\""), at(22, "in a literal"));
    assert_eq!(refusal("\u{3000}   *A COMMENT"), at(1, "in the sequence number or indicator area"));
    // A directive too, whose text is parsed before the areas are taken out: in the value of $SET CONSTANT,
    // under NODBSPACE from outside the source, on the first line. Not after its text.
    let outside = cobaltite_rules::directives::Directives { outside: vec!["NODBSPACE".into()], ..Default::default() };
    let with_nodbspace = || cobaltite_parser::Dialect::from_name("MF").map(|d| d.with_outside(&outside).unwrap());
    let in_directive = |set: &str| {
        let r = CobolParser::new(ParserConfig { dialect: with_nodbspace(), ..executing("MF") }).unwrap().parse_string(&source(&[set], "           DISPLAY \"X\""));
        r.errors.iter().map(|e| e.text.clone()).filter(|e| e.contains(why)).collect::<Vec<_>>()
    };
    let errors = in_directive("CONSTANT GREETING \"A\u{3000}B\"");
    assert!(errors.len() == 1 && errors[0].starts_with("line 1: not supported: the double-byte space U+3000 in column 32"), "{errors:?}");
    assert_eq!(in_directive("CONSTANT GREETING \"AB\"\u{3000}"), Vec::<String>::new());
    // Text after it which starts in column 74 would move into the program text; in 75 it would not. The
    // space is in columns 34 to 36.
    let errors = in_directive(&format!("CONSTANT GREETING \"AB\"\u{3000}{}X", " ".repeat(37)));
    assert!(errors.len() == 1 && errors[0].starts_with("line 1: not supported: the double-byte space U+3000 in column 34, before other text"), "{errors:?}");
    assert_eq!(in_directive(&format!("CONSTANT GREETING \"AB\"\u{3000}{}X", " ".repeat(38))), Vec::<String>::new());
    // Free format has no areas: between two words of a directive it is not refused, in a literal it is.
    let in_free = |set: &str| {
        let config = ParserConfig { format: SourceFormat::FREE, executing: true, dialect: with_nodbspace(), ..config("MF") };
        let source = format!("$SET {set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY \"X\"\n    STOP RUN.\n");
        let r = CobolParser::new(config).unwrap().parse_string(&source);
        r.errors.iter().map(|e| e.text.clone()).filter(|e| e.contains(why)).collect::<Vec<_>>()
    };
    assert_eq!(in_free("CONSTANT GREETING\u{3000}\"AB\""), Vec::<String>::new());
    assert_eq!(in_free("CONSTANT GREETING \"A\u{3000}B\"").len(), 1);
    // What is not refused runs, with the spaces as they are.
    let comments = "      *A\u{3000}B\n           DISPLAY \"A\" *> \u{3000}";
    assert_eq!(shown(lowered_with(&source(&["NODBSPACE"], comments), executing("MF"), None)), "A\n");
}

/// SEQUENTIAL"ADVANCING" (HRCDRHCDIR5X): a sequential file is a line advancing file (LINE ADVANCING FILE in
/// HRLHLHPDF209), as fhorgs of Net Express 3.1 has it: a carriage return when it is opened, each record without its
/// spaces at the end and with a carriage return after it, line feeds or a form feed before or after, by default AFTER
/// ADVANCING 1 LINE. It cannot be read. SEQUENTIAL"ANSI" is refused, as no page tells more than its name.
#[test]
fn sequential_advancing() {
    let path = std::env::temp_dir().join(format!("cobaltite-mf-{}-advancing", std::process::id()));
    let source = |set: &str, procedure: &str| {
        format!(
            "$SET {set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}' ORGANIZATION SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\n\
             PROCEDURE DIVISION.\n{procedure}\n",
            path.display()
        )
    };
    let write = "OPEN OUTPUT F MOVE 'AB' TO R WRITE R MOVE 'C' TO R WRITE R AFTER 2 MOVE ' D' TO R WRITE R BEFORE 1\n\
                 MOVE 'E' TO R WRITE R AFTER PAGE WRITE R BEFORE PAGE WRITE R AFTER 0 CLOSE F\n\
                 OPEN EXTEND F MOVE 'F' TO R WRITE R CLOSE F.";
    run(&lowered_source(&source("SEQUENTIAL\"ADVANCING\"", write)).unwrap(), &mut Vec::new(), &mut Vec::new()).map(|_| ()).unwrap();
    let content = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(content, b"\r\nAB\r\n\nC\r D\r\n\x0CE\rE\r\x0CE\r\r\nF\r");
    // SEQUENTIAL"LINE" and SEQUENTIAL"RECORD" after it count.
    run(&lowered_source(&source("SEQUENTIAL\"ADVANCING\" SEQUENTIAL\"RECORD\"", "OPEN OUTPUT F MOVE 'AB' TO R WRITE R CLOSE F.")).unwrap(), &mut Vec::new(), &mut Vec::new())
        .map(|_| ())
        .unwrap();
    let content = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(content, b"AB  ");
    for (procedure, why) in [
        ("OPEN INPUT F CLOSE F.", "not supported: reading a line advancing file, which is for a printer"),
        ("OPEN I-O F CLOSE F.", "not supported: reading a line advancing file, which is for a printer"),
    ] {
        let errors = lowered_source(&source("SEQUENTIAL\"ADVANCING\"", procedure)).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{errors:?}");
    }
    let linage = source("SEQUENTIAL\"ADVANCING\"", "OPEN OUTPUT F CLOSE F.").replace("FD F.", "FD F LINAGE 10.");
    let errors = lowered_source(&linage).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: LINAGE for F, which SEQUENTIAL\"ADVANCING\" makes a line advancing file")), "{errors:?}");
    // Not for a file which is told to be another.
    let lines = source("SEQUENTIAL\"ADVANCING\"", "OPEN OUTPUT F MOVE 'AB' TO R WRITE R CLOSE F.").replace("ORGANIZATION SEQUENTIAL", "ORGANIZATION LINE SEQUENTIAL");
    run(&lowered_unix(&lines, SourceFormat::FREE).unwrap(), &mut Vec::new(), &mut Vec::new()).map(|_| ()).unwrap();
    let content = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(content, b"AB\n");
}

/// HRLHLHPDFC0E: ADVANCING of a file which is LINE SEQUENTIAL. What UFI042 names is refused
/// before anything is executed.
#[test]
fn advancing_of_line_sequential_files_hrlhlhpdfc0e() {
    let source = |phrase: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO 'f' ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\n\
             PROCEDURE DIVISION.\nOPEN OUTPUT F WRITE R {phrase} CLOSE F STOP RUN."
        )
    };
    let refused = |phrase: &str, why: &str| {
        let errors = lowered_source(&source(phrase)).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why)), "{phrase}: {errors:?}");
    };
    assert!(lowered_source(&source("BEFORE 2 LINES")).is_ok());
    for (phrase, what) in [
        ("AFTER 2 LINES", "AFTER ADVANCING"),
        ("AFTER PAGE", "AFTER ADVANCING PAGE"),
        ("BEFORE PAGE", "BEFORE ADVANCING PAGE"),
        ("BEFORE 0 LINES", "BEFORE ADVANCING 0 LINES"),
    ] {
        refused(phrase, &format!("not supported: WRITE {what} for the file F, which is LINE SEQUENTIAL (UFI042 "));
    }
    // On Windows no page tells the bytes of an empty line (system-reference-2-54 has x"0D0A" for the end of a record, fhorgs x"0A" for a
    // line of a printer file).
    let on_windows = |phrase: &str, level: &str| {
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source(phrase));
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = Some(cobaltite_rules::Platform::Windows);
        rules.unspecified.take(level).unwrap();
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(drop).map_err(|e| e[0].text.clone())
    };
    assert_eq!(on_windows("BEFORE 1 LINE", "UFI042=refuse"), Ok(()));
    assert!(on_windows("BEFORE 2 LINES", "UFI042=refuse").unwrap_err().contains("not supported: WRITE BEFORE ADVANCING 2 LINES for the file F, which is LINE SEQUENTIAL (UFI042 "));
    assert_eq!(on_windows("BEFORE 2 LINES", "UFI042=unguaranteed"), Ok(()));
    // "must not use the BEFORE or AFTER clause in the WRITE statement" (file.1 of COBOL 3.2); from Object COBOL 4.1 on it may (lrpdfc).
    for (version, may) in [("MF:LEVEL-5", false), ("MF:COBOL-3.2", false), ("MF:OC-4.1", true), ("MF:SX-2.0", true), ("MF:VC-11.0", true)] {
        let rules = Rules::of(Dialect::MicroFocus).with_syntax(version);
        assert_eq!(rules.mf_line_sequential_may_advance(), may, "{version}");
    }
}

/// Directive pages which docs/dialects/compatibility/README.md cites. SPZERO is no default (HRCDRHCDIR64): without it spaces in a
/// numeric item end the program as other wrong characters do; with it see the `spzero_*` tests.
/// PROGID-COMMENT (HRCDRHCDIR94): a comment entry after the program name is taken with it (the
/// parser reports it without, see `flags_of_micro_focus_on_comment_after_program_name`). XOPEN (HRCDRHCDIR7E) and UNICODE"PORTABLE" (HRCDRHCDIR8B) are executed; DG
/// (HRCDRHCDIR2O) is refused, as what it changes (HRLHLHDDGI01) is not done here.
#[test]
fn directive_pages() {
    let data = "01 X PIC X(3) VALUE \"1 2\".\n01 N REDEFINES X PIC 9(3).\n01 M PIC 9(3).";
    let numbers = |set: &str| lowered_as(&fixed(set, data, "    MOVE N TO M\n    DISPLAY M"), SourceFormat::FIXED, None);
    let ended = "N does not have a valid number in it, but X\"312032\" (error 163, COBRT163: the characters of a numeric item do not agree with its picture)";
    assert_eq!(shown(numbers("")), ended);
    assert_eq!(shown(numbers("NOSPZERO")), ended);
    assert_eq!(shown(numbers("SPZERO NOSPZERO")), ended);
    assert_eq!(shown(numbers("SPZERO")), "102\n");
    let commented = |set: &str| {
        let source = fixed(set, "01 A PIC X VALUE \"A\".", "    DISPLAY A").replace("PROGRAM-ID. T.", "PROGRAM-ID. T. THIS IS A COMMENT.");
        lowered_as(&source, SourceFormat::FIXED, None)
    };
    for set in ["", " XOPEN", " XOPEN\"3\"", " UNICODE\"PORTABLE\""] {
        assert_eq!(shown(commented(&format!("PROGID-COMMENT{set}"))), "A\n", "{set}");
    }
    assert!(commented("PROGID-COMMENT DG").unwrap_err()[0].contains("(HRLHLHDDGI01), is not done here"));
}

/// SPZERO: a program in fixed format, whose `procedure` may have lines `$SET ...`, which go to column 7.
fn spzero_program(options: &str, data: &str, procedure: &str) -> String {
    let all = format!("01 X PIC X(3) VALUE SPACES.\n01 N REDEFINES X PIC 9(3).\n01 M PIC 9(3).\n{data}");
    fixed(options, &all, procedure).replace("       $SET", "      $SET")
}

fn spzero_shown(options: &str, data: &str, procedure: &str) -> String {
    shown(lowered_as(&spzero_program(options, data, procedure), SourceFormat::FIXED, None))
}

/// What ends a program with SPZERO where no page tells what it does (HRCDRHCDIR64; old KB 3871 names IF statements,
/// MOVEs and calculations).
fn spzero_refused(how: &str) -> String {
    format!("not supported: a numeric item of USAGE DISPLAY with spaces in it, {how}, with SPZERO of Micro Focus, as no manual says what SPZERO does then (HRCDRHCDIR64; old KB 3871 names IF statements, MOVEs and calculations)")
}

/// SPZERO (HRCDRHCDIR64): an item of spaces is 0 in arithmetic; Micro Focus COBOL for UNIX, User Guide chapter 15
/// ("Initialization"): arithmetic on such an item is error 163 with checking, unless SPZERO is used.
#[test]
fn spzero_all_spaces_add_is_zero() {
    let procedure = "    ADD 1 TO N\n    DISPLAY N\n    MOVE SPACES TO X\n    COMPUTE M = N + 5\n    DISPLAY M X";
    assert_eq!(spzero_shown("SPZERO", "", procedure), "001\n005   \n");
    assert!(spzero_shown("", "", procedure).contains("(error 163, COBRT163"));
}

/// SPZERO: a numeric comparison with ZERO is true for an item of spaces (COBOL 4.0.5 and Object COBOL 4.1.10 for DG/UX,
/// changes.html: "comparing uninitialized numeric items with zero").
#[test]
fn spzero_if_equal_zero_true() {
    let procedure = "    IF N = ZERO DISPLAY 'Z' END-IF\n    IF N = 0 DISPLAY '0' END-IF\n    IF N < 1 DISPLAY '<' END-IF";
    assert_eq!(spzero_shown("SPZERO", "", procedure), "Z\n0\n<\n");
}

/// SPZERO: a MOVE to a numeric or numeric-edited item takes the spaces as zeros (old KB 3871, "MOVEs").
#[test]
fn spzero_move_to_numeric_gives_zero() {
    assert_eq!(spzero_shown("SPZERO", "01 E PIC ZZ9.", "    MOVE N TO M\n    MOVE N TO E\n    DISPLAY M '[' E ']'"), "000[  0]\n");
}

/// SPZERO: the bytes stay spaces, so DISPLAY and STRING show them (old KB 3871: "Perform a literal move to the data item
/// to be able to STRING and DISPLAY the zeroes"); a group MOVE copies them.
#[test]
fn spzero_display_string_show_spaces() {
    let data = "01 T PIC X(5) VALUE ALL '*'.\n01 G.\n    05 GN PIC 9(3).";
    let procedure = "    DISPLAY '[' N ']'\n    STRING N DELIMITED BY SIZE INTO T\n    DISPLAY T\n    MOVE X TO G\n    DISPLAY '[' GN ']'";
    assert_eq!(spzero_shown("SPZERO", data, procedure), "[   ]\n   **\n[   ]\n");
}

/// SPZERO: each space among digits is the digit 0, as "space characters in numeric data items" of Visual COBOL 8.0
/// (HRCDRHCDIR64) has it, not only an item of all spaces as Server Express 2.0.11 SP1 to 5.1 (cyadir) has it.
#[test]
fn spzero_space_among_digits_is_zero_digit() {
    let procedure = "    MOVE '1 2' TO X\n    MOVE N TO M\n    ADD N TO M\n    DISPLAY M X\n    MOVE ' 3 ' TO X\n    IF N = 30 DISPLAY 'T' END-IF";
    assert_eq!(spzero_shown("SPZERO", "", procedure), "2041 2\nT\n");
}

/// SPZERO is for USAGE DISPLAY only (HRCDRHCDIR64); for any other usage the results are unpredictable (User Guide
/// chapter 15), so a packed item of spaces still ends the program with error 163 (run.invalid-zoned).
#[test]
fn spzero_comp3_spaces_still_163() {
    let data = "01 Y PIC X(2) VALUE SPACES.\n01 P REDEFINES Y PIC 9(3) COMP-3.";
    let shown = spzero_shown("SPZERO", data, "    ADD 1 TO P\n    DISPLAY P");
    assert!(shown.contains("(error 163, COBRT163"), "{shown}");
}

/// SPZERO is "$SET: Any" with Phase Both (HRCDRHCDIR64; the legend of cyadir of Object COBOL 4.1): each statement after
/// a $SET in the program has its setting, by its place in the source and not by when it runs.
#[test]
fn spzero_set_mid_program_from_that_statement() {
    let procedure = "    PERFORM P-ON\n    MOVE N TO M\n    STOP RUN.\n$SET SPZERO\nP-ON.\n    MOVE N TO M\n    DISPLAY 'ON ' M.\n$SET NOSPZERO\nP-OFF.";
    let source = spzero_program("", "", procedure);
    assert!(source.contains("\n      $SET SPZERO\n"), "{source}");
    let shown = spzero_shown("", "", procedure);
    assert!(shown.starts_with("ON 000\nN does not have a valid number in it, but X\"202020\" (error 163"), "{shown}");
    // From the start, and set off before the second MOVE.
    let procedure = "    MOVE N TO M\n    DISPLAY M\n$SET NOSPZERO\n    MOVE N TO M";
    assert!(spzero_shown("SPZERO", "", procedure).starts_with("000\nN does not have a valid number in it"));
}

/// SPZERO in a run unit of programs with different settings: a statement compiled without it keeps run.invalid-zoned,
/// also for data passed from a program with it. No page tells of such run units; this follows from Phase Both and
/// "$SET: Any" (HRCDRHCDIR64; the legend of cyadir of Object COBOL 4.1).
#[test]
fn spzero_mixed_run_unit_callee_nospzero_163() {
    let lines = |text: &str| text.lines().map(|l| if l.starts_with('$') { format!("      {l}\n") } else { format!("       {l}\n") }).collect::<String>();
    let source = lines(
        "$SET SPZERO\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 X PIC X(3) VALUE SPACES.\n01 N REDEFINES X PIC 9(3).\n01 M PIC 9(3).\nPROCEDURE DIVISION.\n    COMPUTE M = N + 1\n\
         \x20   DISPLAY M\n    CALL 'S' USING N\n    STOP RUN.\nEND PROGRAM T.\n\
         $SET NOSPZERO\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(3).\n\
         LINKAGE SECTION.\n01 L PIC 9(3).\nPROCEDURE DIVISION USING L.\n    MOVE L TO K\n    DISPLAY K\n    GOBACK.\nEND PROGRAM S.",
    );
    let shown = shown(lowered_as(&source, SourceFormat::FIXED, None));
    assert!(shown.starts_with("001\nL does not have a valid number in it, but X\"202020\" (error 163"), "{shown}");
}

/// SPZERO: no page tells what it does with spaces where the value is not used as a number: a MOVE to an item which is
/// not numeric, a comparison with characters or a figurative constant, the class NUMERIC, a space where the sign is a
/// character of its own (HRCDRHCDIR64; old KB 3871 names IF statements, MOVEs and calculations). These end the program
/// when they meet spaces, and are as without SPZERO otherwise.
#[test]
fn spzero_uncovered_uses_refused() {
    let data = "01 A PIC X(3).";
    for (procedure, how) in [
        ("    MOVE N TO A", "moved to an item which is not numeric"),
        ("    IF N = SPACES DISPLAY 'S' END-IF", "compared with characters or a figurative constant"),
        ("    IF N = '000' DISPLAY 'S' END-IF", "compared with characters or a figurative constant"),
        ("    IF N NUMERIC DISPLAY 'S' END-IF", "tested for the class NUMERIC"),
    ] {
        let shown = spzero_shown("SPZERO", data, procedure);
        assert!(shown.contains(&spzero_refused(how)), "{procedure}: {shown}");
        let digits = format!("    MOVE '012' TO X\n{procedure}\n    DISPLAY 'D'");
        assert!(spzero_shown("SPZERO", data, &digits).ends_with("D\n"), "{procedure}");
    }
    let data = "01 Y PIC X(4) VALUE '123 '.\n01 S REDEFINES Y PIC S9(3) SIGN TRAILING SEPARATE.";
    let shown = spzero_shown("SPZERO", data, "    ADD 1 TO S");
    assert!(shown.contains(&spzero_refused("with a space where its sign is, a character of its own")), "{shown}");
    // With HOST-NUMMOVE (HRCDRHCDIR8U) or HOST-NUMCOMPARE (HRCDRHCDIR8T) neither page tells which of the two counts.
    let shown = spzero_shown("SPZERO HOST-NUMMOVE", "", "    MOVE N TO M");
    assert!(shown.contains("not supported: moving N with spaces in it, with HOST-NUMMOVE and SPZERO of Micro Focus, as no page tells which of the two counts then (HRCDRHCDIR8U, HRCDRHCDIR64)"), "{shown}");
    let shown = spzero_shown("SPZERO HOST-NUMCOMPARE", "", "    IF N = 0 DISPLAY 'Z' END-IF");
    assert!(shown.contains("not supported: comparing N with spaces in it, with HOST-NUMCOMPARE and SPZERO of Micro Focus, as no page tells which of the two counts then (HRCDRHCDIR8T, HRCDRHCDIR64)"), "{shown}");
    assert_eq!(spzero_shown("SPZERO HOST-NUMMOVE HOST-NUMCOMPARE", "", "    MOVE '007' TO X\n    MOVE N TO M\n    IF N = 7 DISPLAY M END-IF"), "007\n");
}

/// COMP-5 (HRLHLHCLANU943; HRCDRHCDIR20 with COMP-5"2", the default) holds what its bytes hold:
/// a negative number in an unsigned one is kept as the complement of two, and the size error is
/// by the digits of the picture (the rule run.comp-5 = "wraps" of MF-run.toml).
#[test]
fn comp_5_wraps() {
    let data = "01 C PIC 9(2) COMP-5 VALUE 99.\n01 X REDEFINES C PIC X.";
    check(data, "ADD 1 TO C ON SIZE ERROR DISPLAY 'SE' END-ADD DISPLAY C.", "SE\n099\n");
    check(data, "COMPUTE C = 0 - 1 IF X = X'FF' DISPLAY 'FF' END-IF.", "FF\n");
}

/// A MOVE to COMP-5 stores the number as other statements do (the rule run.comp-5-moves =
/// "as-others" of MF-run.toml): TRUNC"ANSI", the default (HRCDRHCDIR73), is not for COMP-5
/// (HRLHLHCLANU943); only TRUNC"ACU" cuts it to its picture, see `truncation_of_acu`.
#[test]
fn comp_5_moves() {
    let data = "01 C PIC 9(2) COMP-5 VALUE 0.";
    check(data, "MOVE 123 TO C DISPLAY C.", "123\n");
    check(data, "COMPUTE C = 123 DISPLAY C.", "123\n");
}

/// The figurative constant QUOTE is a quotation mark (the rule run.quote = "quotation-mark" of
/// MF-run.toml): DIALECT"MF" has QUOTE (HRCDRHCDIRB7, HRCDRHCDIR5E; cyadir of Server Express 4.0
/// SP2: NOAPOST and QUOTE); APOST makes it an apostrophe (HRCDRHCDIR19).
#[test]
fn quote_of_micro_focus() {
    check("", "DISPLAY QUOTE.", "\"\n");
    let apost = shown(lowered_as(&fixed("APOST", "", "DISPLAY QUOTE"), SourceFormat::FIXED, None));
    assert_eq!(apost, "'\n");
}

/// INTDATE"ANSI", the default (HRCDRHCDIR3S): day 1 of INTEGER-OF-DATE is 1 January 1601 (the rule
/// run.integer-dates = "ansi" of MF-run.toml); INTDATE"LILIAN" makes it 15 October 1582, so 1 January 1601
/// is day 6654 then. 未定: whether the argument can then be before 1601, which INTEGER-OF-DATE does not
/// allow (HRLHLHPDF70L: "YYYY ... 1601 以上"), while HRCDRHCDIR3S gives day 1 in 1582; such an argument
/// ends the program, as it does without INTDATE"LILIAN".
#[test]
fn integer_dates() {
    let data = "01 N PIC 9(7).";
    check(data, "COMPUTE N = FUNCTION INTEGER-OF-DATE(16010101) DISPLAY N.", "0000001\n");
    let lilian = |date: &str| {
        let procedure = format!("COMPUTE N = FUNCTION INTEGER-OF-DATE({date}) DISPLAY N");
        shown(lowered_as(&fixed("INTDATE\"LILIAN\"", data, &procedure), SourceFormat::FIXED, None))
    };
    assert_eq!(lilian("16010101"), "0006654\n");
    assert_eq!(lilian("15821015"), "15821015 is not a valid argument of the function");
}

/// NOCOMS85, the default (HRCDRHCDIRB7): there is no communication module, which Visual COBOL 8.0
/// does not support any more (COBCH1895), so a program with a CD is not executed (the rule
/// run.communication = "none" of MF-run.toml).
#[test]
fn no_communication() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nCOMMUNICATION SECTION.\nCD CI FOR INPUT.\n\
                  01 CI-REC PIC X(87).\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    let errors = lowered_source(source).unwrap_err();
    assert!(!errors.is_empty());
}

/// ALIGN"n" only puts items of levels 01 and 77 on boundaries in memory (HRCDRHCDIR14), so it
/// changes no offset in a record, with SYNC and IBMCOMP or without.
#[test]
fn align_changes_no_offset() {
    let data = "01 R.\n    03 A PIC X.\n    03 B PIC S9(4) COMP SYNC.\n    03 C PIC X.\n    03 D PIC S9(9) COMP SYNC.\n01 L PIC 9(3).";
    let procedure = "    MOVE LENGTH OF R TO L\n    DISPLAY L\n    MOVE ALL \"x\" TO R\n    MOVE 1 TO B D\n    DISPLAY C";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    for base in ["", "IBMCOMP"] {
        let without = run(base);
        assert!(without.ends_with("x\n"), "{base}: {without}");
        for align in ["ALIGN\"2\"", "ALIGN\"4\"", "ALIGN\"16\""] {
            assert_eq!(run(&format!("{base} {align}").trim().to_string()), without, "{base} {align}");
        }
    }
}

/// OLDNEXTSENTENCE: NEXT SENTENCE does what CONTINUE does (HRCDRHCDIR4Q). ALPHASTART"0": the numbers in an ALPHABET
/// clause count the characters from 0, so 66 is B, not A, and from 2 with ALPHASTART"2" (HRCDRHCDIR15); not those of a
/// CLASS clause (HRLHLHPDF205).
#[test]
fn directives_of_older_compilers() {
    let next = |set: &str| shown(lowered_as(&fixed(set, "01 X PIC X VALUE 'A'.", "    IF X = 'A' NEXT SENTENCE END-IF\n    DISPLAY 'AFTER'.\n    DISPLAY 'NEXT'"), SourceFormat::FIXED, None));
    assert_eq!(next(""), "NEXT\n");
    assert_eq!(next("OLDNEXTSENTENCE"), "AFTER\nNEXT\n");
    assert_eq!(next("OLDNEXTSENTENCE NOOLDNEXTSENTENCE"), "NEXT\n");
    let order = |set: &str| {
        let program: String = String::from(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nOBJECT-COMPUTER. X\n\
             \x20   PROGRAM COLLATING SEQUENCE IS A1.\nSPECIAL-NAMES.\n    ALPHABET A1 IS 66, 67.\nDATA DIVISION.\n\
             WORKING-STORAGE SECTION.\n01 X PIC X VALUE 'A'.\n01 Y PIC X VALUE 'B'.\nPROCEDURE DIVISION.\n\
             \x20   IF Y < X DISPLAY 'B FIRST' ELSE DISPLAY 'A FIRST' END-IF\n    STOP RUN.",
        ).lines().map(|l| format!("       {l}\n")).collect();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        shown(lowered_as(&format!("{set}{program}"), SourceFormat::FIXED, None))
    };
    // 66 and 67 are A and B, or B and C with ALPHASTART"0", before the others.
    assert_eq!(order(""), "A FIRST\n");
    assert_eq!(order("ALPHASTART\"0\""), "B FIRST\n");
    assert_eq!(order("ALPHASTART\"1\""), "A FIRST\n");
    // HRCDRHCDIR15: "integer: the number to be used" (cyadir of Object COBOL 4.1 and Server Express 4.0 SP2 the same),
    // so with ALPHASTART"2" 66 is @ (T0507); a number below it is no character; above 255 is refused, a limit of
    // Cobaltite. The numbers of a CLASS clause count from 1 whatever ALPHASTART is (HRLHLHPDF205).
    let first = |set: &str, alphabet: &str| {
        let program: String = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nOBJECT-COMPUTER. X\n\
             \x20   PROGRAM COLLATING SEQUENCE IS A1.\nSPECIAL-NAMES.\n    ALPHABET A1 IS {alphabet}\n    CLASS C1 IS 66 THRU 67.\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P PIC X VALUE '@'.\n01 A PIC X VALUE 'A'.\n01 B PIC X VALUE 'B'.\n\
             PROCEDURE DIVISION.\n    IF P < A AND P < B DISPLAY '@' END-IF\n    IF A < P AND A < B DISPLAY 'A' END-IF\n\
             \x20   IF B < P AND B < A DISPLAY 'B' END-IF\n    IF P IS C1 DISPLAY '@ C1' END-IF\n    IF A IS C1 DISPLAY 'A C1' END-IF\n\
             \x20   IF B IS C1 DISPLAY 'B C1' END-IF\n    STOP RUN.",
        )
        .lines()
        .map(|l| format!("       {l}\n"))
        .collect();
        lowered_as(&format!("      $SET {set}\n{program}"), SourceFormat::FIXED, None)
    };
    assert_eq!(shown(first("ALPHASTART\"1\"", "66")), "A\nA C1\nB C1\n");
    assert_eq!(shown(first("ALPHASTART\"0\"", "66")), "B\nA C1\nB C1\n");
    assert_eq!(shown(first("ALPHASTART\"2\"", "66")), "@\nA C1\nB C1\n");
    assert_eq!(shown(first("ALPHASTART\"3\"", "68 THRU 67")), "A\nA C1\nB C1\n");
    let e = first("ALPHASTART\"2\"", "1").unwrap_err();
    assert!(e.iter().any(|e| e.contains("there is no character with the number 1")), "{e:?}");
    let e = first("ALPHASTART\"256\"", "66").unwrap_err();
    assert!(e.iter().any(|e| e.starts_with("not supported: the option ALPHASTART\"256\", as a number above 255 is not supported here")), "{e:?}");
    // SYMBSTART"0" numbers symbolic characters from 0, so 67 is "C"; "2" from 2, so 67 is "A" (HRCDRHCDIR6W, T0205, T0496);
    // above 255 is refused, a limit of Cobaltite.
    let symbolic: String = String::from(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n\
         \x20   SYMBOLIC CHARACTERS SB IS 67.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION.\n\
         \x20   MOVE SB TO X\n    DISPLAY X\n    STOP RUN.",
    )
    .lines()
    .map(|l| format!("       {l}\n"))
    .collect();
    assert_eq!(shown(lowered_as(&symbolic, SourceFormat::FIXED, None)), "B\n");
    assert_eq!(shown(lowered_as(&format!("      $SET SYMBSTART\"0\"\n{symbolic}"), SourceFormat::FIXED, None)), "C\n");
    assert_eq!(shown(lowered_as(&format!("      $SET SYMBSTART\"2\"\n{symbolic}"), SourceFormat::FIXED, None)), "A\n");
    let e = lowered_as(&format!("      $SET SYMBSTART\"256\"\n{symbolic}"), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.starts_with("not supported: the option SYMBSTART\"256\", as a number above 255 is not supported here")), "{e:?}");
}

/// Directives which only the books up to level 12 have (cyadir of Object COBOL 4.1 and Server Express 1.0 to 4.0
/// SP2), and which change what a program does.
#[test]
fn directives_up_to_level_12() {
    let fixed_lines = |set: &str, text: &str| -> String {
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &text.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    // EXTINDEX (OC 0107): the index of a table of an EXTERNAL record is the same in both programs.
    let program = |name: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R EXTERNAL.\n\
             \x20   05 E PIC X OCCURS 9 INDEXED BY IX.\n01 N PIC 9.\nPROCEDURE DIVISION.\n{procedure}\nEND PROGRAM {name}.\n"
        )
    };
    let both = program("T", "    SET IX TO 3\n    CALL 'S'\n    SET N TO IX\n    DISPLAY N\n    STOP RUN.")
        + &program("S", "    SET N TO IX\n    DISPLAY N\n    SET IX TO 5\n    EXIT PROGRAM.");
    assert_eq!(shown(lowered_at(&fixed_lines("EXTINDEX", &both), "MF:LEVEL-12")), "3\n5\n");
    let own = shown(lowered_at(&fixed_lines("NOEXTINDEX", &both), "MF:LEVEL-12"));
    assert!(own.ends_with("\n3\n"), "{own}");
    // One which nothing has set has the byte of DEFAULTBYTE (HRCDRHCDIR2L), as the EXTERNAL record of its table.
    let unset = program("T", "    IF IX = 1 DISPLAY 'ONE' ELSE DISPLAY 'NOT SET' END-IF\n    IF R = LOW-VALUES DISPLAY 'LOW' END-IF\n    STOP RUN.");
    assert_eq!(shown(lowered_at(&fixed_lines("EXTINDEX", &unset), "MF:LEVEL-12")), "NOT SET\n");
    // From level 13 on no book has it.
    let e = lowered_at(&fixed_lines("EXTINDEX", &both), "MF").unwrap_err();
    assert!(e.iter().any(|e| e.contains("430 pages")), "{e:?}");
    // TRUNCALLNAME (SE 0172a) cuts the names which CALL calls, as TRUNCCALLNAME does later.
    let call = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL 'SUBX'\n    STOP RUN.\nEND PROGRAM T.\n\
                IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION.\n    DISPLAY 'SUB'\n    EXIT PROGRAM.\nEND PROGRAM SUB.\n";
    assert_eq!(shown(lowered_at(&fixed_lines("TRUNCALLNAME\"3\"", call), "MF:LEVEL-12")), "SUB\n");
    let mut out = Vec::new();
    let uncut = run(&lowered_at(&fixed_lines("", call), "MF:LEVEL-12").unwrap(), &mut out, &mut Vec::new());
    assert!(uncut.is_err() && out.is_empty(), "{out:?}");
}

/// Pointer dereferencing with `DATA ... AT`, `name AT` and `::`, which came with 10.0, level 23
/// ("improvements have been made in the ability to dereference pointers", Cumulative Changes 12.0,
/// p. 32): the two formats of Pointer Dereferencing (6fVuN8Enwj7ZJXsKAYELdw of the English pages of
/// Visual COBOL 12.0, WoWFAJ7zUmUivFsBpzWUHQ of 11.0, la9sNSuv1cVrJ577_SFSKA of 10.0), the storage
/// of the TYPEDEF of the pointer at its address, run with the programs of Pointer Examples
/// (qqNOPpe~Z704NBM_GMmKGw of 12.0, SxqxYvQ3NfNo9YB4zwNvCw of 10.0). Its first one moves "abcde" to
/// `n1::array1(2)(2:5)`, which is past the five characters of ARRAY1 and refused here, so this one
/// moves it to `(2:4)`. A typed pointer, USAGE POINTER [TO] typedef-name-1, and the coercion with
/// AS, without which the types of SET must match (USAGE, orn0QZ4XgkL2ETAB_kfGIw of 10.0).
#[test]
fn pointer_dereferencing() {
    let examples = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 type1 typedef.\n 03 array1 pic x(5) occurs 3.\n 03 buff1 pic x(10).\n01 n1 type1.\n01 p1 pointer type1.\n\
        PROCEDURE DIVISION.\n    move \"abcde\" to n1::array1(1)\n    move \"abcde\" to n1::array1(2)(2:4)\n\
        move \"abcdef\" to buff1 of n1\n    set p1 to address of n1\n\
        display p1::array1(2)(2:1)\n    display p1::buff1(3:2)\n    display p1::data(8:3)\n\
        display array1(2)(1:3) at p1\n    display array1(2) at p1\n    display buff1(3:2) at p1\n\
        display data(8:3) at p1\n    STOP RUN.\n";
    assert_eq!(shown(lowered_source(examples)), "a\ncd\nbcd\n ab\n abcd\ncd\nbcd\n");
    let coercion = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 type1 typedef.\n 03 component-1 pic x(10).\n 03 component-2 pic xxxx comp-5.\n\
        01 type2 typedef.\n 03 component-1 pic x(10).\n 03 component-2 pic xxxx comp-5.\n\
        01 p1 pointer type1.\n01 p2 pointer to type2.\n01 grp1 type1.\n01 grp2 type2.\n\
        PROCEDURE DIVISION.\n    move \"0123456789\" to component-1 of grp2\n\
        set p1 as type2 to address of grp2\n    set p2 to p1 as type2\n\
        move p1 as type2::component-1 to grp1::component-1\n    display component-1 of grp1\n\
        move spaces to grp1\n    move component-1 at p1 as type2 to component-1 of grp1\n\
        display component-1 of grp1\n    move \"9876543210\" to data at p2\n    display grp2::component-1\n    STOP RUN.\n";
    assert_eq!(shown(lowered_source(coercion)), "0123456789\n0123456789\n9876543210\n");
    // A typedef of any name, and before level 23 no coercion.
    assert_eq!(shown(lowered_source(&coercion.replace("type2", "kind2"))), "0123456789\n0123456789\n9876543210\n");
    for name in ["TYPE2", "KIND2"] {
        let source = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 {name} TYPEDEF.\n          03 C1 PIC X.\n\
             \x20      01 G USAGE {name}.\n       01 P POINTER.\n       PROCEDURE DIVISION.\n           SET P TO ADDRESS OF G AS {name}\n           DISPLAY 'ran'\n           STOP RUN.\n"
        );
        assert_eq!(shown(lowered_at(&source, "MF:LEVEL-23")), "ran\n");
        let errors = lowered_at(&source, "MF:LEVEL-22").unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&format!("not supported: G AS {name}"))), "{errors:?}");
    }
    // "The following would produce syntax errors without the AS."
    for (from, to, wanted) in [
        ("set p1 as type2 to address of grp2", "set p1 to address of grp2", "P1 is a pointer to TYPE1, and ADDRESS OF GRP2 is of TYPE2"),
        ("set p2 to p1 as type2", "set p2 to p1", "P2 is a pointer to TYPE2, and P1 is of TYPE1"),
    ] {
        let errors = lowered_source(&coercion.replace(from, to)).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(wanted) && e.contains("orn0QZ4XgkL2ETAB_kfGIw")), "{to}: {errors:?}");
    }
    // A name which is not in the TYPEDEF.
    let errors = lowered_source(&examples.replace("display p1::buff1(3:2)", "display p1::component-1")).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("COMPONENT-1 is not defined") || e.contains("is not in TYPE1")), "{errors:?}");
    // An untyped pointer: only DATA with a reference modification, whose bytes have no TYPEDEF.
    let untyped = |procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T1 TYPEDEF.\n 05 C1 PIC X(8).\n\
             01 P1 POINTER.\n01 S PIC X(8).\nPROCEDURE DIVISION.\n{procedure}\n"
        );
        lowered_source(&source)
    };
    for procedure in ["MOVE P1::C1 TO S.", "MOVE DATA AT P1 TO S.", "MOVE C1 AT P1 TO S."] {
        let errors = untyped(procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("P1 is no typed pointer") && e.contains("la9sNSuv1cVrJ577_SFSKA")), "{procedure}: {errors:?}");
    }
    for procedure in ["MOVE DATA(1:2) AT P1 TO S.", "MOVE P1::DATA(1:2) TO S."] {
        let errors = untyped(procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("not supported") && e.contains("untyped pointer")), "{procedure}: {errors:?}");
    }
    // AS gives an untyped pointer a TYPEDEF.
    assert!(untyped("MOVE P1 AS T1::C1 TO S.\nMOVE DATA AT P1 AS T1 TO S.\nSTOP RUN.").is_ok());
    // PERFORM tests its condition again, after the pointer may have changed.
    let perform = examples.replace("display data(8:3) at p1", "perform until p1::buff1(1:1) = 'a'\n move 'a' to buff1 of n1\n end-perform");
    let errors = lowered_source(&perform).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported") && e.contains("in PERFORM")), "{errors:?}");
    // Level 23, and boxed MF.
    let fixed: String = examples.lines().map(|l| format!("       {}\n", l.trim_start())).collect();
    assert_eq!(shown(lowered_at(&fixed, "MF:LEVEL-23")), "a\ncd\nbcd\n ab\n abcd\ncd\nbcd\n");
    assert!(lowered_at(&fixed, "MF:LEVEL-22").is_err());
    let errors = lowered_at(&format!("      $SET FLAG\"ISO2002\" FLAGAS\"S\"\n{fixed}"), "MF").unwrap_err();
    assert!(errors.iter().any(|e| e.contains("does not take pointer dereferencing") && e.contains("la9sNSuv1cVrJ577_SFSKA")), "{errors:?}");
}

/// [MF] Format 5 of qualification, `data-name-2 :: data-name-1`, the same as `data-name-1 OF
/// data-name-2`, the outermost name first: 9.0 (HRLHLHCLANU045F001 of 9.0; Cumulative Changes
/// 10.0, p. 22), reported before, at 8.0 too, which has the level of 9.0.
#[test]
fn qualification_with_colons() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 G1.\n 05 A1.\n  10 N1 PIC X(2).\n 05 A2.\n  10 N1 PIC X(2).\n01 G2.\n 05 N1 PIC X(2).\n\
        PROCEDURE DIVISION.\n    MOVE 'AB' TO G1::A1::N1\n    MOVE 'CD' TO G1::A2::N1\n    MOVE 'EF' TO G2::N1\n\
        DISPLAY N1 OF A1 OF G1 N1 OF A2 N1 OF G2\n    DISPLAY A2::N1 G1::A1::N1\n    STOP RUN.\n";
    assert_eq!(shown(lowered_source(source)), "ABCDEF\nCDAB\n");
    // N1::A1 has the names the wrong way round.
    let wrong = source.replace("DISPLAY A2::N1 G1::A1::N1", "DISPLAY N1::A1");
    assert!(lowered_source(&wrong).is_err());
    let fixed: String = source.lines().map(|l| format!("       {}\n", l.trim_start())).collect();
    assert_eq!(shown(lowered_at(&fixed, "MF:LEVEL-22")), "ABCDEF\nCDAB\n");
    for before in ["MF:LEVEL-21", "MF:VC-8.0"] {
        let errors = lowered_at(&fixed, before).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("came with 9.0, level 22")), "{before}: {errors:?}");
    }
    // [Fujitsu] The same words are the in-line method invocation, of an object (12.3.4.2, p. 572 of
    // NetCOBOL V12.2), never a qualification: refused, not read as N1 OF A1 OF G1.
    let tree = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap().parse_string(&fixed).tree.unwrap();
    let model = cobaltite_semantics::analyze(&tree, Options::of(Dialect::Fujitsu));
    // The interpreter has no rules to run Fujitsu programs, so the analysis is what tells it.
    let errors: Vec<String> = model.programs[0].issues.iter().map(|i| i.text.clone()).collect();
    assert!(errors.iter().any(|e| e.contains("an in-line method invocation (12.3.4.2, p. 572")), "{errors:?}");
}

/// [MF] Format 5 of qualification with subscripts, each name with its own, given from the highest
/// name down (General Rules for Format 5 of Qualification, MINrWe_o30Xc_kMAiR6GUg of the English
/// pages of Visual COBOL 10.0, with `x0(2)::x1(2)`; of Uniqueness of Reference, rdKjEpNx2UUJISRjn3bDAA
/// of 12.0, with `table1::grp1::x1(2)`, `table2::grp1(2)::grp2(2)::x1` and `table2::grp1::grp2::x2(2,2)`,
/// taken here). The parser reads these words as the access of members of managed COBOL, and the
/// analysis resolves them. They came with 10.0, level 23, as format 5 of 9.0 (GUID-CC7AE3C9) has no
/// subscripts; a subscript needs an OCCURS on its name or above it; FLAG reports them for every
/// dialect but MF, as the page boxes format 5 ROCKET only.
#[test]
fn qualification_with_colons_and_subscripts() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 TABLE1.\n 03 GRP1 OCCURS 2.\n  05 X1 PIC X.\n\
        01 TABLE2.\n 03 GRP1 OCCURS 3.\n  05 GRP2 OCCURS 3.\n   07 X1 PIC X(3).\n   07 X2 PIC X(3).\n\
        01 I PIC 9 VALUE 1.\n\
        PROCEDURE DIVISION.\n    MOVE '1' TO TABLE1::GRP1::X1(2)\n    MOVE '456' TO TABLE2::GRP1(2)::GRP2(2)::X1\n\
        MOVE '789' TO TABLE2::GRP1::GRP2::X2(2, 2)\n    MOVE 'ABC' TO TABLE2::GRP1(I + 2)::GRP2(I)::X2\n\
        DISPLAY X1 OF TABLE1(2) X1 OF TABLE2(2, 2) X2 OF TABLE2(2 2)\n    X2 OF TABLE2(3, 1)\n\
        DISPLAY TABLE2::GRP1(3)::X2(1) TABLE1::GRP1(2)::X1\n    STOP RUN.\n";
    assert_eq!(shown(lowered_source(source)), "1456789ABC\nABC1\n");
    // TABLE1 has no OCCURS, nor is it in an item which has one.
    let wrong = source.replace("MOVE '1' TO TABLE1::GRP1::X1(2)", "MOVE '1' TO TABLE1(1)::GRP1::X1");
    let errors = lowered_source(&wrong).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("TABLE1 has 1 subscripts up to it, but 0 OCCURS") && e.contains("MINrWe_o30Xc_kMAiR6GUg")), "{errors:?}");
    let fixed: String = source.lines().map(|l| format!("       {}\n", l.trim_start())).collect();
    assert_eq!(shown(lowered_at(&fixed, "MF:LEVEL-23")), "1456789ABC\nABC1\n");
    let errors = lowered_at(&fixed, "MF:LEVEL-22").unwrap_err();
    assert!(errors.iter().any(|e| e.contains("came with 10.0, level 23") && e.contains("GUID-CC7AE3C9")), "{errors:?}");
    let flagged = |flag: &str| lowered_at(&format!("      $SET FLAG\"{flag}\" FLAGAS\"S\"\n{fixed}"), "MF");
    let errors = flagged("ISO2002").unwrap_err();
    assert!(
        errors.iter().any(|e| e.contains("FLAG\"ISO2002\" and FLAGAS\"S\" does not take this qualification with :: and subscripts") && e.contains("rdKjEpNx2UUJISRjn3bDAA")),
        "{errors:?}"
    );
    assert_eq!(shown(flagged("MF")), "1456789ABC\nABC1\n");
}

/// The statements which take a data name take format 5 of qualification with subscripts too (MINrWe_o30Xc_kMAiR6GUg), from
/// 10.0 on, and what a pointer points to (la9sNSuv1cVrJ577_SFSKA). What they do with it: apps/cobaltite-cli/tests/table_cases.txt.
#[test]
fn statements_with_colons_and_subscripts_minrwe_o30xc_kmair6gug() {
    let program = |statement: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN \"F\".\n\
             DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\nWORKING-STORAGE SECTION.\n01 G.\n    02 TT OCCURS 3.\n        03 E PIC 9(4) OCCURS 3.\n\
             01 K PIC 9(4) VALUE 3.\nPROCEDURE DIVISION.\n    {statement}.\n    STOP RUN.\n"
        );
        source.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    for statement in [
        "MULTIPLY K BY #", "MULTIPLY K BY K GIVING #", "DIVIDE K INTO #", "DIVIDE K INTO K GIVING #", "DIVIDE K BY K GIVING #",
        "DIVIDE K INTO K GIVING K REMAINDER #", "DIVIDE K INTO K GIVING # REMAINDER K", "COMPUTE # = 1", "INSPECT K TALLYING # FOR ALL '1'",
        "READ F INTO #", "READ F NEXT RECORD INTO #", "ACCEPT # FROM DATE", "ACCEPT # FROM TIME",
    ] {
        let source = program(&statement.replace('#', "TT(1)::E(2)"));
        lowered_at(&source, "MF:LEVEL-23").unwrap_or_else(|e| panic!("{statement}: {e:?}"));
        let errors = lowered_at(&source, "MF:LEVEL-22").unwrap_err();
        assert!(errors.iter().any(|e| e.contains("came with 10.0, level 23") && e.contains("GUID-CC7AE3C9")), "{statement}: {errors:?}");
    }
    let pointed = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 TYPE1 TYPEDEF.\n    03 N PIC 9(4).\n\
        01 R1 TYPE1.\n01 P POINTER TYPE1.\nPROCEDURE DIVISION.\n    MOVE 5 TO N OF R1\n    SET P TO ADDRESS OF R1\n\
        MULTIPLY 2 BY P AS TYPE1::N\n    DISPLAY N OF R1\n    DIVIDE 5 INTO N AT P\n    DISPLAY N OF R1\n    STOP RUN.\n";
    assert_eq!(shown(lowered_source(pointed)), "0010\n0002\n");
}

/// A program which runs is native code: of what Micro Focus defines from 9.0 on for conditional
/// compilation (`__dotnet`, `__jvm` or `__native`; the page of $IF of Visual COBOL and Enterprise
/// Developer 9.0, HRLHLHCOMP0N), it has `__native`.
#[test]
fn compiled_as_native_code() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n\
                  $IF __native DEFINED\nDISPLAY \"native\"\n$ELSE\nDISPLAY \"other\"\n$END\nSTOP RUN.\n";
    let at = |syntax: &str| {
        let dialect = cobaltite_parser::Dialect::from_name(syntax);
        shown(lowered_with(source, ParserConfig { format: SourceFormat::FREE, dialect, ..Default::default() }, None))
    };
    assert_eq!(at("MF"), "native\n");
    assert_eq!(at("MF:VC-9.0"), "native\n");
    assert_eq!(at("MF:VC-8.0"), "other\n");
}

/// The run-time configuration file of Micro Focus, which COBCONFIG names (HRRTRHRTCF01; without it
/// $COBDIR/etc/cobconfig on UNIX, 14.2 of cyconf, Server Express 4.0 SP2), with the tuners of HRRTRHRTCF02:
/// `current_year` and the others set the date and the time which ACCEPT gets (HRRTRHRTCF0V, HRRTRHRTCF0U,
/// HRRTRHRTCF0T, HRRTRHRTCF1A, HRRTRHRTCF1B, HRRTRHRTCF1C); `setenv` sets an environment variable on UNIX, which maps
/// a file (HRRTRHRTCF01S001); a wrong value stops the run with COBRT079 (HRERRHRERR1T), unless
/// `cobconfig_error_report` is FALSE (HRRTRHRTCF04); a tuner which changes what is not done is refused unless it is
/// set to its default (`arguments_are_initial`, HRRTRHRTCF0P); one which changes only the speed or the memory takes
/// any value (`default_cancel_mode`, HRRTRHRTCF0Y; `memory_strategy`, HRRTRHRTCF0O). `mainframe_floating_point`
/// TRUE asks for the hexadecimal floating point of IBM, which is refused, unless the environment variable
/// MAINFRAME_FLOATING_POINT, which wins over it, is other than `true` (HRRTRHRTCF1I, HCOMCMFLTPRUNNING,
/// HCOMCMFLTPS007). Each file is read by a run of its own, which [`configuration_run`] is, as the configuration is
/// read once when the run starts.
#[test]
fn run_time_configuration() {
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-{}-configuration", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mapped = dir.join("mapped");
    let run_with = |text: &str, floating: Option<&str>| {
        let file = dir.join("cobconfig");
        std::fs::write(&file, text).unwrap();
        let _ = std::fs::remove_file(&mapped);
        let _ = std::fs::remove_file(dir.join("CFGFILE"));
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "configuration_run", "--ignored", "--nocapture", "--test-threads=1"])
            .current_dir(&dir)
            .env("COBCONFIG", &file)
            .env_remove("COBDIR")
            .env_remove("dd_CFGFILE")
            .env_remove("CFGFILE")
            .env_remove("MAINFRAME_FLOATING_POINT");
        if let Some(value) = floating {
            command.env("MAINFRAME_FLOATING_POINT", value);
        }
        let out = command.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let shown = text.split_once("[[").and_then(|(_, rest)| rest.split_once("]]")).map(|(s, _)| s.to_string());
        let written = if mapped.exists() { "mapped" } else if dir.join("CFGFILE").exists() { "CFGFILE" } else { "none" };
        (shown.unwrap_or_else(|| panic!("{text}\n{}", String::from_utf8_lossy(&out.stderr))), written)
    };
    let run = |text: &str| run_with(text, None);
    let date = "set current_year=2001\nset current_month=2\nset current_day=03\nset current_hour=4\nset current_minute=5\nset current_second=6\n";
    assert_eq!(run(date), ("20010203 040506 00".to_string(), "CFGFILE"));
    // A leading 0 makes the number octal (14.3 of cyconf): 010 is 8.
    assert_eq!(run(&format!("{date}set current_month=010\n")).0, "20010803 040506 00");
    assert_eq!(run("# a comment\nsetenv dd_CFGFILE mapped\n").1, "mapped");
    let wrong = run("set current_month=13\n").0;
    assert!(wrong.starts_with("error 079 (COBRT079, HRERRHRERR1T): the line \"set current_month=13\""), "{wrong}");
    assert!(wrong.contains("HRRTRHRTCF0U"), "{wrong}");
    assert_eq!(run("set cobconfig_error_report=FALSE\nset current_month=13\nset current_year=2001\nset current_day=3\n").0.get(..4), Some("2001"));
    assert_eq!(run("set mainframe_floating_point=FALSE\n").1, "CFGFILE");
    let refused = run("set mainframe_floating_point=TRUE\n").0;
    assert!(refused.starts_with("not supported: the run-time tuner mainframe_floating_point is TRUE"), "{refused}");
    assert!(refused.contains("HRRTRHRTCF1I"), "{refused}");
    let refused = run("set arguments_are_initial=TRUE\n").0;
    assert!(refused.starts_with("not supported: the line \"set arguments_are_initial=TRUE\""), "{refused}");
    // MAINFRAME_FLOATING_POINT wins over the tuner (HRRTRHRTCF1I): any value other than true is IEEE (HCOMCMFLTPS007).
    assert_eq!(run_with("set mainframe_floating_point=TRUE\n", Some("false")).1, "CFGFILE");
    let refused = run_with("set mainframe_floating_point=FALSE\n", Some("true")).0;
    assert!(refused.starts_with("not supported: the environment variable MAINFRAME_FLOATING_POINT is true"), "{refused}");
    assert!(refused.contains("HCOMCMFLTPEVAR"), "{refused}");
    // One which changes only how CANCEL frees memory, which "プログラムの動作については ... 変わりはありません"
    // (default_cancel_mode, HRRTRHRTCF0Y), with any value which its page allows.
    assert_eq!(run("set default_cancel_mode=0\nset memory_strategy=0x80000001\n").1, "CFGFILE");
    // A name which is no tuner is not told of (cobconfig_error_report in 14.4 of cyconf).
    assert_eq!(run("set no_such_tuner=1\n").1, "CFGFILE");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The tuners of 11.0 whose other value no page tells the effect of (ledger T0528): command_line_linkage
/// (HRRTRHRTCF05), entry_point_mapper (HRRTRHRTCF1E), error_on_duplicate_entry_point (HRRTRHRTCF1T),
/// intra_process_record_locking (HRRTRHRTCF0S), strict_file_locking (GUID-0DC41FD2) and filename_quote_char NUL
/// (HRRTRHRTCF11), the points URR045 to URR050, and (ledger T0543) arguments_are_initial TRUE (HRRTRHRTCF0P), screen_cols
/// (HRRTRHRTCF0F) and screen_lines (HRRTRHRTCF0G), URR051 to URR053: the run is refused when it starts, before the
/// program does anything,
/// at the default level and at one which would take a value, which none records.
#[test]
fn tuners_no_manual_settles_when_run_hrrtrhrtcf05_hrrtrhrtcf1e_hrrtrhrtcf1t_hrrtrhrtcf0s_hrrtrhrtcf11() {
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-{}-configuration-points", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let run = |text: &str, level: Option<&str>| {
        let file = dir.join("cobconfig");
        std::fs::write(&file, text).unwrap();
        let _ = std::fs::remove_file(dir.join("CFGFILE"));
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "configuration_run", "--ignored", "--nocapture", "--test-threads=1"])
            .current_dir(&dir)
            .env("COBCONFIG", &file)
            .env_remove("COBDIR")
            .env_remove("dd_CFGFILE")
            .env_remove("CFGFILE")
            .env_remove("MAINFRAME_FLOATING_POINT")
            .env_remove("COBALTITE_LEVEL");
        if let Some(level) = level {
            command.env("COBALTITE_LEVEL", level);
        }
        let out = command.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let shown = text.split_once("[[").and_then(|(_, rest)| rest.split_once("]]")).map(|(s, _)| s.to_string());
        (shown.unwrap_or_else(|| panic!("{text}\n{}", String::from_utf8_lossy(&out.stderr))), dir.join("CFGFILE").exists())
    };
    for (text, code) in [
        ("set command_line_linkage=FALSE", "URR045"),
        ("set entry_point_mapper=TRUE", "URR046"),
        ("set error_on_duplicate_entry_point=TRUE", "URR047"),
        ("set intra_process_record_locking=FALSE", "URR048"),
        ("set strict_file_locking=FALSE", "URR049"),
        ("set filename_quote_char=\"\\0\"", "URR050"),
        ("set arguments_are_initial=TRUE", "URR051"),
        ("set screen_cols=80", "URR052"),
        ("set screen_lines=0", "URR053"),
    ] {
        for level in [None, Some("measured"), Some("unguaranteed")] {
            let (refused, written) = run(&format!("{text}\n"), level);
            assert!(refused.starts_with(&format!("not supported: the line {text:?}")) && refused.contains(code), "{text} {level:?}: {refused}");
            // The text of the level asked, which only a policy which reached the place gives.
            let said = match level {
                None => None,
                Some("measured") => Some("measured was asked, but no source may be measured for MF; no level accepts it"),
                Some(_) => Some("unguaranteed was asked, but no choice is recorded; no level accepts it"),
            };
            assert!(said.map_or(!refused.contains(" was asked, but "), |s| refused.contains(s)), "{text} {level:?}: {refused}");
            assert!(!written, "{text}");
        }
    }
    // acu_library (GUID-DD639017) and ansi_input_mode (HRRTRHRTCF03) are not done here: plain refusals, at any level.
    for text in ["set acu_library=TRUE", "set ansi_input_mode=TRUE"] {
        let (refused, written) = run(&format!("{text}\n"), Some("unguaranteed"));
        assert!(refused.starts_with(&format!("not supported: the line {text:?}")) && refused.contains("not done here") && !refused.contains("URR0"), "{text}: {refused}");
        assert!(!written, "{text}");
    }
    // Their defaults are taken, and the program runs.
    assert!(run("set command_line_linkage=TRUE\nset strict_file_locking=TRUE\nset arguments_are_initial=FALSE\n", None).1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run of [`run_time_configuration`], with the COBCONFIG which it gives; between `[[` and `]]` what the program
/// displays, or the error which stops it.
#[test]
#[ignore]
fn configuration_run() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT F ASSIGN TO 'CFGFILE' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 A PIC X(3).\n\
                  WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 D PIC 9(8).\n01 T PIC 9(8).\nPROCEDURE DIVISION.\n\
                  ACCEPT D FROM DATE YYYYMMDD ACCEPT T FROM TIME\n\
                  OPEN OUTPUT F WRITE A FROM 'cfg' CLOSE F\n\
                  DISPLAY D ' ' T(1:6) ' ' S.\n";
    let mut out = Vec::new();
    let mut programs = lowered_on(source, Some(cobaltite_rules::Platform::Unix)).unwrap();
    // The policy of COBALTITE_LEVEL for all points, if it is set.
    if let Ok(level) = std::env::var("COBALTITE_LEVEL") {
        for p in &mut programs {
            p.unspecified = cobaltite_rules::unspecified::Policy::all(cobaltite_rules::unspecified::Level::of(&level).unwrap());
        }
    }
    let shown = match run(&programs, &mut out, &mut Vec::new()) {
        Ok(_) => String::from_utf8(out).unwrap().trim_end().to_string(),
        Err(e) => e.to_string(),
    };
    println!("[[{shown}]]");
}

/// NATIVE-FLOATING-POINT (HRCDRHCDIRBD; default NONATIVE-FLOATING-POINT): COMP-1 and COMP-2 are IEEE "MAINFRAME_FLOATING_POINT
/// 環境変数の設定に関係なく" (HCOMCMFLTPS002), as the directive overrides the variable (HCOMCMFLTPS007), which wins over
/// the tuner mainframe_floating_point (HRRTRHRTCF1I). So a run of programs which all have it starts whatever these say;
/// one without it is refused when they ask for the hexadecimal format, also among programs which have it. Each case is
/// a run of its own, [`native_floating_point_run`], as the configuration is read once when the run starts.
#[test]
fn native_floating_point_hrcdrhcdirbd() {
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-{}-native-floats", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let run = |case: &str, tuner: Option<&str>, variable: Option<&str>| {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "native_floating_point_run", "--ignored", "--nocapture", "--test-threads=1"])
            .current_dir(&dir)
            .env("COBALTITE_CASE", case)
            .env_remove("COBCONFIG")
            .env_remove("COBDIR")
            .env_remove("MAINFRAME_FLOATING_POINT");
        if let Some(tuner) = tuner {
            let file = dir.join(format!("cobconfig-{tuner}"));
            std::fs::write(&file, format!("set mainframe_floating_point={tuner}\n")).unwrap();
            command.env("COBCONFIG", file);
        }
        if let Some(value) = variable {
            command.env("MAINFRAME_FLOATING_POINT", value);
        }
        let out = command.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let shown = text.split_once("[[").and_then(|(_, rest)| rest.split_once("]]")).map(|(s, _)| s.to_string());
        shown.unwrap_or_else(|| panic!("{text}\n{}", String::from_utf8_lossy(&out.stderr)))
    };
    // All programs with it: the variable and the tuner do not count.
    assert_eq!(run("native", None, Some("true")), "T");
    assert_eq!(run("native", Some("TRUE"), None), "T");
    assert_eq!(run("native", None, Some("TRUE")), "T");
    assert_eq!(run("both-native", None, Some("true")), "T");
    // Without it, refused as before (see `run_time_configuration`).
    let refused = run("plain", None, Some("true"));
    assert!(refused.contains("not supported: the environment variable MAINFRAME_FLOATING_POINT is true"), "{refused}");
    assert_eq!(run("plain", None, Some("false")), "T");
    // A run with one program without it is refused, and says so.
    for (tuner, variable) in [(None, Some("true")), (Some("TRUE"), None)] {
        let refused = run("mixed", tuner, variable);
        assert!(refused.contains("not supported: the"), "{refused}");
        assert!(refused.contains("compiled without NATIVE-FLOATING-POINT (HRCDRHCDIRBD)"), "{refused}");
    }
    assert_eq!(run("mixed", None, Some("false")), "T");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run of [`native_floating_point_hrcdrhcdirbd`], for the case in COBALTITE_CASE: between `[[` and `]]` what the
/// programs display, or the error which stops them. Both programs have a COMP-2 item; the second is U.
#[test]
#[ignore]
fn native_floating_point_run() {
    let program = |set: &str, name: &str| {
        let source = fixed(set, "01 F COMP-2 VALUE 1.5.", &format!("    DISPLAY '{name}'")).replace("PROGRAM-ID. T.", &format!("PROGRAM-ID. {name}."));
        lowered_as(&source, SourceFormat::FIXED, None).unwrap()
    };
    let native = || program("NATIVE-FLOATING-POINT", "T");
    let programs = match std::env::var("COBALTITE_CASE").unwrap_or_default().as_str() {
        "native" => native(),
        "both-native" => cobaltite_ir::join(vec![native(), program("NATIVE-FLOATING-POINT", "U")]),
        "plain" => program("", "T"),
        "mixed" => cobaltite_ir::join(vec![native(), program("", "U")]),
        other => panic!("no case {other}"),
    };
    assert_eq!(programs[0].native_floating_point, std::env::var("COBALTITE_CASE").unwrap() != "plain");
    let mut out = Vec::new();
    let shown = match run(&programs, &mut out, &mut Vec::new()) {
        Ok(_) => String::from_utf8(out).unwrap().trim_end().to_string(),
        Err(e) => e.to_string(),
    };
    println!("[[{shown}]]");
}

/// COBFSTATCONV (HRCDRHCDIR1W; default NOCOBFSTATCONV): the module which the environment variable COBFSTATCONV names converts
/// the file statuses, and is not called here. So a run with a program compiled with it is refused before its first statement
/// where the variable is set, also by `setenv` of the run-time configuration file (HRRTRHRTCF01) or by `environment` of the
/// description of the input, and when a program sets it
/// (fhstat 4.6.1 of Object COBOL 4.1: it can be set at run time); without the variable the statuses are those there are. The
/// option CONVERTSTATUS of extfh.cfg is refused with and without the directive (HRFLRHEXFH0V, BKFHFHFSTAS007). Each case is a run
/// of its own, [`file_status_conversion_run`].
#[test]
fn file_status_conversion_hrcdrhcdir1w_bkfhfhfstas007() {
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-{}-status-conversion", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let run = |case: &str, variable: Option<&str>, files: &[(&str, &str, &str)]| {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "file_status_conversion_run", "--ignored", "--nocapture", "--test-threads=1"])
            .current_dir(&dir)
            .env("COBALTITE_CASE", case)
            .env_remove("COBCONFIG")
            .env_remove("COBDIR")
            .env_remove("EXTFH")
            .env_remove("COBFSTATCONV");
        for (variable, name, text) in files {
            let file = dir.join(name);
            std::fs::write(&file, text).unwrap();
            command.env(variable, file);
        }
        if let Some(value) = variable {
            command.env("COBFSTATCONV", value);
        }
        let out = command.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let shown = text.split_once("[[").and_then(|(_, rest)| rest.split_once("]]")).map(|(s, _)| s.to_string());
        shown.unwrap_or_else(|| panic!("{text}\n{}", String::from_utf8_lossy(&out.stderr)))
    };
    // The status of OPEN INPUT of a file which is not there.
    assert_eq!(run("with", None, &[]), "T 35");
    assert_eq!(run("without", None, &[]), "T 35");
    assert_eq!(run("without", Some("hoststat"), &[]), "T 35");
    let refused = |shown: String, program: &str| {
        let told = format!("not supported: the environment variable COBFSTATCONV is hoststat, and {program} was compiled with the directive COBFSTATCONV: ");
        assert!(shown.contains(&told) && shown.contains("HRCDRHCDIR1W") && !shown.contains("T 35"), "{shown}");
    };
    refused(run("with", Some("hoststat"), &[]), "T");
    // Also where only another program of the run has it.
    refused(run("other", Some("hoststat"), &[]), "U");
    assert_eq!(run("other", None, &[]), "T 35");
    refused(run("on-unix", None, &[("COBCONFIG", "cobconfig", "setenv COBFSTATCONV hoststat\n")]), "T");
    refused(run("described", None, &[]), "T");
    assert_eq!(run("described-unset", None, &[]), "T 35");
    // What was displayed before the program sets the variable stays.
    let set = run("sets", None, &[]);
    assert!(set.starts_with("before") && set.contains("the environment variable COBFSTATCONV is hoststat, and T was compiled with") && !set.contains("after"), "{set}");
    assert_eq!(run("sets-without", None, &[]), "before\nafter");
    for case in ["with", "without"] {
        let shown = run(case, None, &[("EXTFH", "status.cfg", "[XFH-DEFAULT]\nCONVERTSTATUS=hoststat\n")]);
        assert!(shown.contains("not supported: the line \"CONVERTSTATUS=hoststat\" of the file handler configuration file"), "{shown}");
        assert!(shown.contains("(HRFLRHEXFH0V)") && !shown.contains("T 35"), "{shown}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run of [`file_status_conversion_hrcdrhcdir1w_bkfhfhfstas007`], for the case in COBALTITE_CASE: between `[[` and `]]` what
/// the programs display, and the error which stops them.
#[test]
#[ignore]
fn file_status_conversion_run() {
    let program = |set: &str, name: &str, body: &str| {
        let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        let source = set
            + &lines(&format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"none.dat\" FILE STATUS S.\n\
                 DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(10).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{body}\n    STOP RUN."
            ));
        lowered_as(&source, SourceFormat::FIXED, None).unwrap()
    };
    let opens = "    OPEN INPUT F\n    DISPLAY 'T ' S";
    let sets = "    DISPLAY 'before'\n    DISPLAY 'COBFSTATCONV' UPON ENVIRONMENT-NAME\n    DISPLAY 'hoststat' UPON ENVIRONMENT-VALUE\n    DISPLAY 'after'";
    let programs = match std::env::var("COBALTITE_CASE").unwrap_or_default().as_str() {
        "with" | "described" | "described-unset" => program("COBFSTATCONV", "T", opens),
        "without" => program("", "T", opens),
        // `setenv` is only taken on UNIX.
        "on-unix" => {
            let mut all = program("COBFSTATCONV", "T", opens);
            all[0].windows = Some(false);
            all
        }
        "other" => cobaltite_ir::join(vec![program("", "T", opens), program("COBFSTATCONV", "U", opens)]),
        "sets" => program("COBFSTATCONV", "T", sets),
        "sets-without" => program("NOCOBFSTATCONV", "T", sets),
        other => panic!("no case {other}"),
    };
    let mut out = Vec::new();
    let described = match std::env::var("COBALTITE_CASE").unwrap_or_default().as_str() {
        "described" => Some("\"hoststat\""),
        "described-unset" => Some("false"),
        _ => None,
    };
    let ended = match described {
        None => run(&programs, &mut out, &mut Vec::new()),
        Some(value) => {
            let toml = format!("format = 1\nother-files = \"environment\"\nenvironment = {{ COBFSTATCONV = {value} }}\n");
            let description = cobaltite_description::Description::parse(&toml, "in.toml", std::path::Path::new("")).unwrap();
            let mut described = cobaltite_interp::Described::new(description);
            let now = || panic!("the time of the computer is not asked for");
            let world = cobaltite_interp::World {
                input: &mut &b""[..],
                out: &mut out,
                errors: &mut Vec::new(),
                now: &now,
                switches: Vec::new(),
                arguments: Vec::new(),
                debugging: false,
                mcs: None,
                described: Some(&mut described),
                terminal: None,
            };
            cobaltite_interp::run_in(&programs, world)
        }
    };
    let mut shown = String::from_utf8(out).unwrap().trim_end().to_string();
    if let Err(e) = ended {
        shown += &format!("\n{e}");
    }
    println!("[[{shown}]]");
}

/// `device_name_detection` (HRRTRHRTCF1S): TRUE, the default, makes stdout the standard output; FALSE makes it a file
/// of that name. Each configuration is read by a run of its own, [`device_detection_run`].
#[test]
fn device_name_detection() {
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-{}-devices", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let run = |text: &str| {
        let file = dir.join("cobconfig");
        std::fs::write(&file, text).unwrap();
        let _ = std::fs::remove_file(dir.join("stdout"));
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "device_detection_run", "--ignored", "--nocapture", "--test-threads=1"])
            .current_dir(&dir)
            .env("COBCONFIG", &file)
            .env_remove("COBDIR")
            .env_remove("dd_stdout")
            .env_remove("DD_stdout")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let shown = text.split_once("[[").and_then(|(_, rest)| rest.split_once("]]")).map(|(s, _)| s.replace("\r\n", "\n"));
        let written = std::fs::read_to_string(dir.join("stdout")).ok().map(|s| s.replace("\r\n", "\n"));
        (shown.unwrap_or_else(|| panic!("{text}\n{}", String::from_utf8_lossy(&out.stderr))), written)
    };
    assert_eq!(run(""), ("dev\nshown".to_string(), None));
    assert_eq!(run("set device_name_detection=TRUE\n"), ("dev\nshown".to_string(), None));
    assert_eq!(run("set device_name_detection=FALSE\n"), ("shown".to_string(), Some("dev\n".to_string())));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run of [`device_name_detection`]: between `[[` and `]]` what the program writes to the standard output.
#[test]
#[ignore]
fn device_detection_run() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT F ASSIGN TO 'stdout' ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
                  01 A PIC X(3).\nPROCEDURE DIVISION.\nOPEN OUTPUT F WRITE A FROM 'dev' CLOSE F DISPLAY 'shown'.\n";
    let mut out = Vec::new();
    let shown = match run(&lowered_on(source, Some(cobaltite_rules::Platform::Unix)).unwrap(), &mut out, &mut Vec::new()) {
        Ok(_) => String::from_utf8(out).unwrap().trim_end().to_string(),
        Err(e) => e.to_string(),
    };
    println!("[[{shown}]]");
}

/// `command_line_accept` (HRRTRHRTCF0R) TRUE: the first ACCEPT behaves as ACCEPT FROM COMMAND-LINE and those after it
/// of the same program read the input; a line sequential file on :CI: gets the command line at its first READ and
/// the input after it (Passing the Command Line, Micro Focus COBOL for UNIX, MPE/iX 5.0). Where the pages do not
/// agree it is refused: an ACCEPT of another program, a READ after an ACCEPT has taken the command line, and the other
/// way. FALSE, the default, reads the input. Each case is a run of its own, [`command_line_accept_run`].
#[test]
fn command_line_accept() {
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-{}-command-line", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let run = |text: &str, case: &str| {
        let file = dir.join("cobconfig");
        std::fs::write(&file, text).unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "command_line_accept_run", "--ignored", "--nocapture", "--test-threads=1"])
            .current_dir(&dir)
            .env("COBCONFIG", &file)
            .env("COBALTITE_CASE", case)
            .env_remove("COBDIR")
            .env_remove("MAINFRAME_FLOATING_POINT")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let shown = text.split_once("[[").and_then(|(_, rest)| rest.split_once("]]")).map(|(s, _)| s.replace("\r\n", "\n"));
        shown.unwrap_or_else(|| panic!("{text}\n{}", String::from_utf8_lossy(&out.stderr)))
    };
    let on = "set command_line_accept=TRUE\n";
    assert_eq!(run("", "accept"), "in1  |in2");
    assert_eq!(run("set command_line_accept=FALSE\n", "accept"), "in1  |in2");
    assert_eq!(run(on, "accept"), "x y  |in1");
    assert_eq!(run(on, "read"), "x y  |in1");
    // What it puts into memory of CBL_ALLOC_MEM is known (HRCLRHCALL1B).
    assert_eq!(run(on, "memory"), "x y  |x y");
    assert_eq!(run("", "read"), "in1  |in2");
    for (case, why) in [
        ("numeric", "takes only an alphanumeric item"),
        ("called", "an ACCEPT of another program"),
        ("read-accept", "an ACCEPT after a READ"),
        ("accept-read", "a READ of the standard input after an ACCEPT"),
    ] {
        let refused = run(on, case);
        assert!(refused.contains("not supported: with command_line_accept TRUE (HRRTRHRTCF0R)") && refused.contains(why), "{case}: {refused}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run of [`command_line_accept`], with the arguments `x` and `y` and the input `in1`, `in2`: between `[[` and
/// `]]` what the program displays, or the error which stops it.
#[test]
#[ignore]
fn command_line_accept_run() {
    let case = std::env::var("COBALTITE_CASE").unwrap();
    let procedure = match case.as_str() {
        "accept" => "ACCEPT A ACCEPT B",
        "read" => "OPEN INPUT F READ F INTO A READ F INTO B CLOSE F",
        "numeric" => "ACCEPT N",
        "memory" => "CALL 'CBL_ALLOC_MEM' USING P BY VALUE 5 0 SET ADDRESS OF G TO P ACCEPT G MOVE G TO A B",
        "called" => "ACCEPT A CALL 'U'",
        "read-accept" => "OPEN INPUT F READ F INTO A ACCEPT B",
        "accept-read" => "ACCEPT A OPEN INPUT F READ F INTO B",
        _ => unreachable!("{case}"),
    };
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO ':CI:' ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(5).\n\
         WORKING-STORAGE SECTION.\n01 A PIC X(5).\n01 B PIC X(5).\n01 N PIC 9(3).\n01 P POINTER.\nLINKAGE SECTION.\n01 G PIC X(5).\nPROCEDURE DIVISION.\n{procedure}\n\
         DISPLAY A '|' B.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. U.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 C PIC X(5).\nPROCEDURE DIVISION.\nACCEPT C.\nEND PROGRAM U.\nEND PROGRAM T.\n"
    );
    let programs = lowered_on(&source, Some(cobaltite_rules::Platform::Unix)).unwrap();
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let mut input = "in1\nin2\n".as_bytes();
    let world = cobaltite_interp::World {
        input: &mut input,
        out: &mut out,
        errors: &mut errors,
        now: &cobaltite_interp::now,
        switches: Vec::new(),
        arguments: vec!["x".into(), "y".into()],
        debugging: false,
        mcs: None,
        described: None,
        terminal: None,
    };
    let shown = match cobaltite_interp::run_in(&programs, world) {
        Ok(_) => String::from_utf8(out).unwrap().trim_end().to_string(),
        Err(e) => e.to_string(),
    };
    println!("[[{shown}]]");
}

/// Free format with the rules of Micro Focus on a platform (`platform` of the rules).
fn lowered_on(source: &str, platform: Option<cobaltite_rules::Platform>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = platform;
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// Micro Focus maps the name of a file by the environment variable dd_ and it, then DD_ and it, and by the name
/// alone only for ASSIGN TO EXTERNAL or a name with $ before it ("Filename Mapping" of mgfile, Server Express 4.0
/// SP2, Examples 1 and 2; ファイル名マッピング, BKFHFHNAMEU002 of Enterprise Developer 11.0). So a literal is not
/// mapped by the name alone, and OPEN INPUT of the file, which is not there, gives 35. The variable holds the
/// path, whatever it is: the options PATH and DSN of IBM are not read, so `PATH(...)` is a name in a folder `PATH(`
/// which is not there, and OPEN OUTPUT gives 9/009 (HRERRHRERR0B; emrunt of Server Express 2.0). Of ASSIGN TO EXTERNAL only what is after the last hyphen counts
/// (HRLHLHPDF209). Each element of the name before a separator, / on UNIX, is mapped, and the rest kept
/// (BKFHFHNAMEU002).
#[test]
fn variables_hold_paths_for_micro_focus() {
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let (path, external, element) =
        (dir.join(format!("cobaltite-mf-{pid}-variable")), dir.join(format!("cobaltite-mf-{pid}-external")), format!("cobaltite-mf-{pid}-element"));
    std::env::set_var("dd_MFVARPATH1", &path);
    std::env::set_var("DD_MFVARPATH2", format!("PATH({})", path.display()));
    std::env::set_var("MFVARPATH3", &path);
    std::env::set_var("MFVARPATH4", &external);
    std::env::set_var("dd_MFVARDIR", &dir);
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO 'MFVARPATH1' FILE STATUS S.\nSELECT G ASSIGN TO 'MFVARPATH2' FILE STATUS S.\n\
         SELECT H ASSIGN TO 'MFVARPATH3' FILE STATUS S.\nSELECT E ASSIGN TO EXTERNAL UT-MFVARPATH4 FILE STATUS S.\n\
         SELECT D ASSIGN TO 'MFVARDIR/{element}' FILE STATUS S.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 A PIC X(3).\nFD G.\n01 B PIC X(3).\nFD H.\n01 C PIC X(3).\nFD E.\n01 X PIC X(3).\n\
         FD D.\n01 Y PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
         PROCEDURE DIVISION.\nOPEN OUTPUT F DISPLAY S WRITE A FROM 'abc' CLOSE F OPEN OUTPUT G DISPLAY S\n\
         OPEN INPUT H DISPLAY S OPEN OUTPUT E DISPLAY S WRITE X FROM 'ext' CLOSE E\n\
         OPEN OUTPUT D DISPLAY S WRITE Y FROM 'elt' CLOSE D.\n"
    );
    let mut out = Vec::new();
    run(&lowered_on(&source, Some(cobaltite_rules::Platform::Unix)).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
    let read = |p: &std::path::Path| {
        let content = std::fs::read(p).ok();
        let _ = std::fs::remove_file(p);
        content
    };
    let (content, by_external, by_element) = (read(&path), read(&external), read(&dir.join(&element)));
    assert_eq!(String::from_utf8(out).unwrap(), "00\n9\t\n35\n00\n00\n");
    assert_eq!(content.as_deref(), Some(&b"abc"[..]));
    assert_eq!(by_external.as_deref(), Some(&b"ext"[..]));
    assert_eq!(by_element.as_deref(), Some(&b"elt"[..]));
    // Where the separator matters, the platform has to be known (BKFHFHNAMEU002: \ on Windows, / on UNIX).
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT D ASSIGN TO 'MFVARDIR/x' FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD D.\n01 Y PIC X(3).\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\nOPEN INPUT D DISPLAY S.\n";
    let shown = shown(lowered_on(source, None));
    assert!(shown.contains("not supported: the file MFVARDIR/x, which is MFVARDIR/x on Windows and"), "{shown}");
    assert!(shown.contains(cobaltite_rules::Platform::HOW_TO_SET), "{shown}");
}

/// A program with files of `select` and `fd`, run on a platform with `input`: what it writes to the standard output,
/// and to the standard error, or the error which stops it, after the output.
fn on_devices(platform: Option<cobaltite_rules::Platform>, select: &str, fd: &str, procedure: &str, input: &str) -> (String, String) {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}\n\
         DATA DIVISION.\nFILE SECTION.\n{fd}\nWORKING-STORAGE SECTION.\n01 A PIC X(5).\n01 S PIC XX.\nPROCEDURE DIVISION.\n{procedure}\n"
    );
    let programs = lowered_on(&source, platform).unwrap();
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let mut input = input.as_bytes();
    let world = cobaltite_interp::World {
        input: &mut input,
        out: &mut out,
        errors: &mut errors,
        now: &cobaltite_interp::now,
        switches: Vec::new(),
        arguments: Vec::new(),
        debugging: false,
        mcs: None,
        described: None,
        terminal: None,
    };
    if let Err(Failure::Program { text, .. }) = cobaltite_interp::run_in(&programs, world) {
        out.extend(text.bytes());
    }
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap().replace("\r\n", "\n");
    (text(out), text(errors))
}

/// Device names of Micro Focus, with `device_name_detection` TRUE, its default (HRRTRHRTCF1S). On UNIX :CI: and stdin
/// are the standard input, :CO: and stdout the standard output, :CE: and stderr the standard error, in their case
/// (15.2.1 of prdevc, Server Express 4.0 SP2); on Windows also RDR, :CO, ERR, CON for the console, NUL and :BB to
/// discard, in any case (Table 14-1 of prdevc, Object COBOL 4.1; デバイス名の割り当て, BKFHFHNAMES011;
/// HHFLCHNAME05). Sequential and
/// line sequential files can be on them (16.2.2 of prdevc). Records are read from what ACCEPT reads, a line at a
/// time, so that ACCEPT gets the next one, and written in order with what DISPLAY writes. Printers and ports are
/// refused, as no page tells what they do.
#[test]
fn devices_of_micro_focus() {
    let unix = Some(cobaltite_rules::Platform::Unix);
    let windows = Some(cobaltite_rules::Platform::Windows);
    let lines = |name: &str, file: &str| format!("SELECT {file} ASSIGN TO '{name}' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.");
    let select = [lines(":CI:", "I"), lines("stdout", "O"), lines(":CE:", "E")].join("\n");
    let fd = "FD I.\n01 R PIC X(5).\nFD O.\n01 P PIC X(5).\nFD E.\n01 T PIC X(5).";
    let procedure = "OPEN INPUT I OUTPUT O E READ I ACCEPT A DISPLAY 'D1' WRITE P FROM R DISPLAY A WRITE T FROM 'err'\n\
                     READ I AT END DISPLAY 'END' END-READ CLOSE I O E DISPLAY S.";
    assert_eq!(on_devices(unix, &select, fd, procedure, "abc\ndef\n"), ("D1\nabc\ndef  \nEND\n00\n".into(), "err\n".into()));
    // The same names in another case are refused on UNIX, as 11.0 names them for no platform (HRRTRHRTCF1S).
    let (shown, _) = on_devices(unix, &lines("STDOUT", "O"), "FD O.\n01 P PIC X(5).", "OPEN OUTPUT O.", "");
    assert!(shown.starts_with("not supported: the file STDOUT, a device by device_name_detection (HRRTRHRTCF1S)"), "{shown}");
    // LPT1 is a file on UNIX, as PRINTER has it (15.2.3 of prdevc; BKCGCGRMCIS002F004): OPEN INPUT of one not there.
    let (shown, _) = on_devices(unix, &lines("LPT1", "O"), "FD O.\n01 P PIC X(5).", "OPEN INPUT O DISPLAY S.", "");
    assert_eq!(shown, "35\n");
    // Windows: in any case, CON by the mode, NUL discards.
    let select = [lines("con", "I"), lines("CON:", "O"), lines("err:", "E"), lines("nul", "N")].join("\n");
    let fd = "FD I.\n01 R PIC X(5).\nFD O.\n01 P PIC X(5).\nFD E.\n01 T PIC X(5).\nFD N.\n01 Q PIC X(5).";
    let procedure = "OPEN INPUT I OUTPUT O E N READ I WRITE P FROM R WRITE Q FROM 'gone' WRITE T FROM 'e' CLOSE I O E N.";
    assert_eq!(on_devices(windows, &select, fd, procedure, "xy\n"), ("xy\n".into(), "e\n".into()));
    for (name, page) in [("LPT1", "printer"), ("prn", "printer"), ("COM1:", "communications port"), ("AUX", "communications port"), ("PUN", "auxiliary")] {
        let (shown, _) = on_devices(windows, &lines(name, "O"), "FD O.\n01 P PIC X(5).", "OPEN OUTPUT O.", "");
        assert!(shown.starts_with(&format!("not supported: the file {name}, ")) && shown.contains(page), "{shown}");
    }
    // Records of the same length, as they are; on the standard input as many bytes as the record has.
    let select = "SELECT I ASSIGN TO ':CI:' FILE STATUS S.\nSELECT O ASSIGN TO ':CO:' FILE STATUS S.";
    let fd = "FD I.\n01 R PIC X(3).\nFD O.\n01 P PIC X(3).";
    let procedure = "OPEN INPUT I OUTPUT O READ I WRITE P FROM R READ I WRITE P FROM R CLOSE I O.";
    assert_eq!(on_devices(unix, select, fd, procedure, "abcdef"), ("abcdef".into(), String::new()));
    // What no page tells: I-O, reading the output, files which are not sequential, and headers of records.
    let refused = |select: &str, fd: &str, procedure: &str, what: &str| {
        let (shown, _) = on_devices(windows, select, fd, procedure, "");
        assert!(shown.starts_with("not supported: the file F, ") && shown.contains(what), "{shown}");
    };
    refused(&lines("CON", "F"), "FD F.\n01 P PIC X(5).", "OPEN I-O F.", "OPEN I-O of a device");
    refused(&lines(":CO:", "F"), "FD F.\n01 P PIC X(5).", "OPEN INPUT F.", "reading the standard output");
    refused(&lines("NUL", "F"), "FD F.\n01 P PIC X(5).", "OPEN INPUT F.", "reading NUL");
    refused(&lines(":CI:", "F"), "FD F.\n01 P PIC X(5).", "OPEN OUTPUT F.", "writing the standard input");
    refused(
        "SELECT F ASSIGN TO ':CO:' ORGANIZATION INDEXED RECORD KEY P FILE STATUS S.",
        "FD F.\n01 P PIC X(5).",
        "OPEN OUTPUT F.",
        "relative or indexed",
    );
    refused(
        "SELECT F ASSIGN TO ':CO:' ORGANIZATION SEQUENTIAL FILE STATUS S.",
        "FD F RECORD VARYING FROM 1 TO 5.\n01 P PIC X(5).",
        "OPEN OUTPUT F.",
        "varying length",
    );
    // Where the platform is not known, a name which means something else on the other is refused.
    let (shown, _) = on_devices(None, &lines("NUL", "O"), "FD O.\n01 P PIC X(5).", "OPEN OUTPUT O.", "");
    assert!(shown.contains(cobaltite_rules::Platform::HOW_TO_SET), "{shown}");
    // One which means the same on both is opened; a line on it is then not written, as its end is that of the
    // platform (BKFHFHORGSS005).
    let (shown, _) = on_devices(None, &lines(":CO:", "O"), "FD O.\n01 P PIC X(5).", "OPEN OUTPUT O DISPLAY S WRITE P FROM 'same' CLOSE O.", "");
    assert!(shown.starts_with("00\n") && shown.contains("not supported: writing O, as Micro Focus ends lines"), "{shown}");
    // SORT: USING the standard input, GIVING the standard output.
    let select = format!("{}\n{}\nSELECT W ASSIGN TO 'work'.", lines(":CI:", "I"), lines(":CO:", "O"));
    let fd = "FD I.\n01 R PIC X(5).\nFD O.\n01 P PIC X(5).\nSD W.\n01 K PIC X(5).";
    assert_eq!(on_devices(unix, &select, fd, "SORT W ON ASCENDING KEY K USING I GIVING O.", "b\nc\na\n").0, "a\nb\nc\n");
}

/// `__windows` and `__unix`, which Micro Focus defines by the platform which compiles (HRLHLHCOMP0N, HRLHLHCOMP0K of
/// 9.0): when the platform is not known, a condition with them is refused, telling how to give it; with it, the
/// branch of the platform is taken.
#[test]
fn platform_constants_not_known() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n\
                  $IF __windows DEFINED\nDISPLAY 'W'\n$ELSE\nDISPLAY 'U'\n$END\nSTOP RUN.\n";
    let on = |platform: Option<cobaltite_rules::Platform>| {
        let dialect = cobaltite_parser::Dialect::from_name("MF").map(|d| cobaltite_parser::Dialect { platform, ..d });
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}", results.errors);
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = platform;
        let rules = std::sync::Arc::new(rules);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<String>>())
    };
    let refused = on(None).map(|p| p[0].to_string()).unwrap_err().join("\n");
    assert!(refused.contains("not supported: $IF __windows DEFINED, as Micro Focus defines __windows or __unix"), "{refused}");
    assert!(refused.contains(cobaltite_rules::Platform::HOW_TO_SET), "{refused}");
    assert_eq!(shown(on(Some(cobaltite_rules::Platform::Windows))), "W\n");
    assert_eq!(shown(on(Some(cobaltite_rules::Platform::Unix))), "U\n");
}

/// ASSIGN TO DYNAMIC of Micro Focus: the value of the data item is the name of the file (HRLHLHPDF209;
/// ファイル名の動的割り当て, BKFHFHNAMES005; HHFLCHNAME02), mapped as the contents of a data item, by `dd_` and `DD_`
/// but not by the name alone ("Filename Mapping" of mgfile, Server Express 4.0 SP2, Example 2; BKFHFHNAMEU002). An
/// item which is not declared, which the compiler makes PIC X(255) (BKFHFHNAMES005), is refused, and so is a
/// literal (HRLHLHPDF209).
#[test]
fn assign_to_dynamic() {
    let dir = std::env::temp_dir();
    let pid = std::process::id();
    let (direct, mapped) = (dir.join(format!("cobaltite-mf-{pid}-dynamic")), dir.join(format!("cobaltite-mf-{pid}-dynamic-mapped")));
    std::env::set_var("dd_MFDYN1", &mapped);
    std::env::set_var("MFDYN2", &mapped);
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO DYNAMIC WS-NAME FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 A PIC X(3).\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 WS-NAME PIC X(200).\nPROCEDURE DIVISION.\n\
         MOVE '{}' TO WS-NAME OPEN OUTPUT F DISPLAY S WRITE A FROM 'abc' CLOSE F\n\
         MOVE 'MFDYN1' TO WS-NAME OPEN OUTPUT F DISPLAY S WRITE A FROM 'map' CLOSE F\n\
         MOVE 'MFDYN2' TO WS-NAME OPEN INPUT F DISPLAY S.\n",
        direct.display()
    );
    let mut out = Vec::new();
    run(&lowered_on(&source, Some(cobaltite_rules::Platform::Unix)).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
    let read = |p: &std::path::Path| {
        let content = std::fs::read(p).ok();
        let _ = std::fs::remove_file(p);
        content
    };
    assert_eq!(String::from_utf8(out).unwrap(), "00\n00\n35\n");
    assert_eq!(read(&direct).as_deref(), Some(&b"abc"[..]));
    assert_eq!(read(&mapped).as_deref(), Some(&b"map"[..]));
    // Not declared: the compiler makes it PIC X(255) (BKFHFHNAMES005), and the program gives it its value.
    let made = dir.join(format!("cobaltite-mf-{pid}-dynamic-made"));
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO DYNAMIC WS-MADE FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 A PIC X(3).\n\
         WORKING-STORAGE SECTION.\n01 S PIC XX.\n01 L PIC 999.\nPROCEDURE DIVISION.\n\
         MOVE FUNCTION LENGTH(WS-MADE) TO L DISPLAY L MOVE '{}' TO WS-MADE OPEN OUTPUT F DISPLAY S WRITE A FROM 'new' CLOSE F.\n",
        made.display()
    );
    let mut out = Vec::new();
    run(&lowered_on(&source, Some(cobaltite_rules::Platform::Unix)).unwrap(), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "255\n00\n");
    assert_eq!(read(&made).as_deref(), Some(&b"new"[..]));
}

/// STRING (HRLHLHPDFC07): identifier-3 "must represent an elementary alphanumeric data item without
/// editing symbols or the JUSTIFIED clause" (also VC 12.0 hTLo1dF188xJCHq_aJW34Q, and Level II COBOL of 1985, p. 3-113). No
/// version under reference/micro-focus and no icon allows a numeric receiving item, nor does a directive
/// (docs/dialects/compatibility-notes/README.md, Note 22), and no page tells what the compiler does with such a program: the
/// books of messages give no severity, as it depends on directives (HRERRHSERR01), and none names it. So a number of USAGE
/// DISPLAY there is the point UDT043: refused by default, before anything runs, with OSVS and VSC2 too; with `unguaranteed`
/// the characters are moved as ISO and IBM move them (as from alphanumeric to alphanumeric, the rest kept), with a warning;
/// `measured` stays refused, as no source may be measured for MF. Edited and JUSTIFIED receivers stay refused at every level.
#[test]
fn string_into_a_number_is_refused() {
    let data = "01 X PIC X(4) VALUE 'AB'.\n01 N PIC 9(4) VALUE 0.";
    let procedure = "    DISPLAY 'STARTED'\n    STRING X DELIMITED BY SPACE INTO N\n    DISPLAY N";
    let rule = "N cannot be the target of STRING: identifier-3 must be an elementary alphanumeric data item without editing symbols or the JUSTIFIED clause (HRLHLHPDFC07)";
    for set in ["", "OSVS", "VSC2"] {
        let errors = lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(rule) && e.contains("(UDT043 unspecified.data.string-into-number-mf, undefined:")), "{set}: {errors:?}");
    }
    for levels in [&["UDT043=unguaranteed"][..], &["unguaranteed"]] {
        let programs = lowered_policy(&fixed("", data, procedure), levels).unwrap();
        assert_eq!(noticed(&programs), ["UDT043"], "{levels:?}");
        assert_eq!(shown(Ok(programs)), "STARTED\nAB00\n", "{levels:?}");
    }
    let errors = lowered_policy(&fixed("", data, procedure), &["UDT043=measured"]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("UDT043") && e.contains("measured was asked, but no source may be measured for MF")), "{errors:?}");
    for receiver in ["01 N PIC Z(3)9.", "01 N PIC X(4) JUSTIFIED RIGHT."] {
        let errors = lowered_policy(&fixed("", &format!("01 X PIC X(4) VALUE 'AB'.\n{receiver}"), procedure), &["unguaranteed"]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(rule) && !e.contains("UDT043")), "{receiver}: {errors:?}");
    }
}

/// INVOKED in a call prototype, which no page defines: HRLHLHOOXT08 puts it only in a method interface definition nested
/// within an external class, and the header of a call prototype has none (HRLHLHDPF602, HRLHLHPDF604IMG). It is the
/// point UCA017 (crates/cobaltite-semantics/tests/invoked.rs). `run` refuses the source before anything runs: by default
/// with the refusal of the point at the phrase, although the prototype itself is never executed (HRLHLHPDF601); with
/// `unguaranteed` the warning of the point is given, and the program after the prototype runs.
#[test]
fn invoked_in_a_call_prototype_is_refused_before_running_uca017_hrlhlhooxt08_hrlhlhpdf604img() {
    let source = "PROGRAM-ID. PROTO IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC 9(8) COMP-X.\n01 B PIC X(255).\n\
                  PROCEDURE DIVISION USING A B\n    INVOKED AS ==SHOW-BOX <a> <b>==.\nEND PROGRAM PROTO.\n\
                  IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'T'\n    STOP RUN.\nEND PROGRAM T.\n";
    let lowered = |levels: &[&str]| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}", results.errors);
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        for level in levels {
            rules.unspecified.take(level).unwrap();
        }
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
        let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>());
        let noticed: Vec<String> = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.code).collect();
        (lowered, noticed)
    };
    let point = "(UCA017 unspecified.calls.invoked-in-call-prototype-mf, unknown:";
    cobaltite_rules::unspecified::take_reached();
    let (errors, noticed) = lowered(&[]);
    let errors = errors.map(|_| ()).unwrap_err();
    let is_point = |e: &String| e.starts_with("INVOKED in the PROCEDURE DIVISION header of the call prototype PROTO") && e.contains("(HRLHLHOOXT08)") && e.contains("HRLHLHPDF604IMG") && e.contains(point);
    assert!(errors.len() == 1 && is_point(&errors[0]), "{errors:?}");
    assert!(noticed.is_empty(), "{noticed:?}");
    let (programs, noticed) = lowered(&["UCA017=unguaranteed"]);
    assert_eq!(noticed, ["UCA017"]);
    assert_eq!(shown(programs), "T\n");
}

/// INVOKED in the header of an ordinary program, or of a method of a class which is not external: "A method interface
/// definition must be nested within an external class" (HRLHLHOOXT08), and no other format has the phrase. `run`
/// refuses the source before anything runs, at every level of `--unspecified`, as it is an error, not a point
/// (crates/cobaltite-semantics/tests/invoked.rs); the same source without INVOKED runs.
#[test]
fn invoked_outside_a_method_of_an_external_class_is_refused_before_running_hrlhlhooxt08() {
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION\n    INVOKED AS ==SHOW-BOX <SELF>==.\n    DISPLAY 'T'\n    STOP RUN.\nEND PROGRAM T.\n";
    let method = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'T'\n    STOP RUN.\nEND PROGRAM T.\n\
                  CLASS-ID. C1.\nOBJECT.\nMETHOD-ID. M1.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L1 PIC X.\n\
                  PROCEDURE DIVISION USING L1\n    INVOKED AS ==ADDIT <SELF> <L1>==.\n    EXIT METHOD.\nEND METHOD M1.\nEND OBJECT.\nEND CLASS C1.\n";
    let lowered = |source: &str, levels: &[&str]| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}", results.errors);
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        for level in levels {
            rules.unspecified.take(level).unwrap();
        }
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map(|_| ()).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    };
    let rule = "the INVOKED phrase is in the header of a method interface definition, and \"a method interface definition must be nested \
                within an external class\" (HRLHLHOOXT08)";
    for (source, unit) in [(program, "the program T"), (method, "the method M1 of the class C1, which is not external")] {
        for levels in [&[][..], &["unguaranteed"]] {
            let errors = lowered(source, levels).unwrap_err();
            let error = format!("INVOKED in the PROCEDURE DIVISION header of {unit}: {rule}");
            assert!(errors.contains(&error), "{unit} {levels:?}: {errors:?}");
        }
    }
    cobaltite_rules::unspecified::take_reached();
    assert_eq!(shown(lowered_source(&program.replace("\n    INVOKED AS ==SHOW-BOX <SELF>==", ""))), "T\n");
}

/// The relation condition (HRLHLHPDF60A) allows in parentheses only a nonnumeric literal, under OSVS and
/// VSC2 and never MF; an identifier in parentheses is an arithmetic expression, whose identifiers "must
/// represent either numeric elementary items or numeric literals" (HRLHLPDF603), and parentheses enclose
/// only subscripts, arguments, reference modifiers, arithmetic expressions and conditions
/// (HRLHLHCLANU904). No version, icon or directive allows an alphanumeric item there (Note 22). The same sentences
/// are in VC 12.0 (vhwR3haDc2wyc8Tsy9uNTA, q0PTTUfJimHFzCIkocBJFw). No page tells what the compiler does with such a
/// program: the books of messages give no severity, as it depends on directives (HRERRHSERR01), and none names it. So it
/// is the point UDT042: refused by default at the operand, on either side, with both pages, before anything runs; with
/// `unguaranteed` the items are compared as without the parentheses, with a warning; `measured` stays refused.
#[test]
fn alphanumeric_items_in_parentheses_are_refused() {
    let data = "01 X PIC X(4) VALUE 'AB'.\n01 Y PIC X(4) VALUE 'AB'.\n01 R.\n    05 A PIC X VALUE 'A'.\n    05 B PIC X VALUE 'B'.\n01 N PIC 9 VALUE 1.";
    let pages = "an identifier in an arithmetic expression must be a numeric elementary item (HRLHLPDF603), and of the operands of a \
                 relation condition only a nonnumeric literal may be enclosed in parentheses (HRLHLHPDF60A)";
    let x = format!("(X) is an arithmetic expression, as an operand in parentheses is one, and X is not numeric: {pages}");
    let a = format!("(A OF R) is an arithmetic expression, as an operand in parentheses is one, and A OF R is not numeric: {pages}");
    let y = format!("(Y) is an arithmetic expression, as an operand in parentheses is one, and Y is not numeric: {pages}");
    let point = "(UDT042 unspecified.data.parenthesized-nonnumeric-operand-mf, undefined:";
    let cases = [
        ("    IF (X) NOT = (Y) DISPLAY 'NE' END-IF", x.as_str()),
        ("    IF (A OF R) NOT = (B OF R) DISPLAY 'NE' END-IF", a.as_str()),
        ("    IF N = 1 AND X NOT = ((Y)) DISPLAY 'NE' END-IF", y.as_str()),
    ];
    for set in ["", "OSVS", "VSC2"] {
        for (procedure, expected) in cases {
            let errors = lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(expected) && e.contains(point)), "{set}: {procedure}: {errors:?}");
        }
    }
    let procedure = "    IF (A OF R) NOT = (B OF R) DISPLAY 'NE' END-IF\n    IF (X) = ((Y)) DISPLAY 'EQ' END-IF\n\
                     \x20   IF (A OF R) < 'B' DISPLAY 'LT' END-IF";
    for levels in [&["UDT042=unguaranteed"][..], &["UDT=unguaranteed"], &["unguaranteed"]] {
        let programs = lowered_policy(&fixed("", data, procedure), levels).unwrap();
        assert_eq!(noticed(&programs), ["UDT042"], "{levels:?}");
        assert_eq!(shown(Ok(programs)), "NE\nEQ\nLT\n", "{levels:?}");
    }
    let errors = lowered_policy(&fixed("", data, procedure), &["measured"]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(point) && e.contains("measured was asked, but no source may be measured for MF")), "{errors:?}");
    // A numeric item in parentheses is an arithmetic expression which may be there, and reaches no point.
    let programs = lowered_policy(&fixed("", data, "    IF (N) = 1 AND 1 = ((N)) DISPLAY 'EQ' END-IF"), &["unguaranteed"]).unwrap();
    assert!(noticed(&programs).is_empty());
    assert_eq!(shown(Ok(programs)), "EQ\n");
}

/// In EVALUATE a selection subject or object in parentheses is an arithmetic expression, which must be a valid operand
/// for comparison as in a relation condition (HRLHLHPDF903, syntax rule 6a) and is assigned the value of an arithmetic
/// expression (general rule 1c), whose identifiers must be numeric (HRLHLPDF603). So an alphanumeric item there reaches
/// the point UDT042 as in IF: as a subject, as an object, after NOT, nested, and in a range, refused by default at the
/// operand with both pages before anything runs; `unguaranteed` compares as without the parentheses (as cobc 3.2 does
/// with every -std, measured 2026-12-25), with a warning; `measured` stays refused. A numeric item in parentheses is an
/// arithmetic expression which may be there, and reaches no point.
#[test]
fn alphanumeric_items_in_parentheses_in_evaluate_hrlhlhpdf903() {
    let data = "01 X PIC X(4) VALUE 'AB'.\n01 Y PIC X(4) VALUE 'AB'.\n01 R.\n    05 A PIC X VALUE 'A'.\n    05 B PIC X VALUE 'B'.\n01 N PIC 9 VALUE 1.";
    let pages = "an identifier in an arithmetic expression must be a numeric elementary item (HRLHLPDF603), and of the operands of a \
                 relation condition only a nonnumeric literal may be enclosed in parentheses (HRLHLHPDF60A)";
    let refused = |name: &str| format!("({name}) is an arithmetic expression, as an operand in parentheses is one, and {name} is not numeric: {pages}");
    let point = "(UDT042 unspecified.data.parenthesized-nonnumeric-operand-mf, undefined:";
    let cases = [
        ("    EVALUATE (X) WHEN 'AB' DISPLAY 'S' END-EVALUATE", refused("X")),
        ("    EVALUATE X WHEN (Y) DISPLAY 'O' END-EVALUATE", refused("Y")),
        ("    EVALUATE ((A OF R)) WHEN 'A' DISPLAY 'S' END-EVALUATE", refused("A OF R")),
        ("    EVALUATE A OF R WHEN NOT ((B OF R)) DISPLAY 'O' END-EVALUATE", refused("B OF R")),
        ("    EVALUATE A WHEN (A OF R) THRU 'C' DISPLAY 'O' END-EVALUATE", refused("A OF R")),
        ("    EVALUATE A WHEN 'A' THRU (B OF R) DISPLAY 'O' END-EVALUATE", refused("B OF R")),
        ("    EVALUATE N ALSO X\n      WHEN 1 ALSO (Y) DISPLAY 'O' END-EVALUATE", refused("Y")),
    ];
    for set in ["", "OSVS"] {
        for (procedure, expected) in &cases {
            let procedure = format!("    DISPLAY 'STARTED'\n{procedure}");
            let errors = lowered_as(&fixed(set, data, &procedure), SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(expected.as_str()) && e.contains(point)), "{set}: {procedure}: {errors:?}");
        }
    }
    let procedure = "    EVALUATE (X) WHEN 'AB' DISPLAY 'S-LIT'\n      WHEN OTHER DISPLAY 'S-OTHER' END-EVALUATE\n\
                     \x20   EVALUATE X WHEN (Y) DISPLAY 'O-PAD'\n      WHEN OTHER DISPLAY 'O-OTHER' END-EVALUATE\n\
                     \x20   EVALUATE (A OF R) WHEN (B OF R) DISPLAY 'AB-EQ'\n      WHEN NOT (B OF R) DISPLAY 'AB-NOT' END-EVALUATE\n\
                     \x20   EVALUATE A WHEN (A OF R) THRU (B OF R) DISPLAY 'RANGE'\n      WHEN OTHER DISPLAY 'NORANGE' END-EVALUATE";
    for levels in [&["UDT042=unguaranteed"][..], &["UDT=unguaranteed"], &["unguaranteed"]] {
        let programs = lowered_policy(&fixed("", data, procedure), levels).unwrap();
        assert!(!noticed(&programs).is_empty() && noticed(&programs).iter().all(|c| *c == "UDT042"), "{levels:?}");
        assert_eq!(shown(Ok(programs)), "S-LIT\nO-PAD\nAB-NOT\nRANGE\n", "{levels:?}");
    }
    let errors = lowered_policy(&fixed("", data, procedure), &["measured"]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(point) && e.contains("measured was asked, but no source may be measured for MF")), "{errors:?}");
    // A numeric item in parentheses, as a subject, an object and in a range.
    let procedure = "    EVALUATE (N) WHEN 1 DISPLAY 'S-1' END-EVALUATE\n    EVALUATE N WHEN ((N)) DISPLAY 'O-N' END-EVALUATE\n\
                     \x20   EVALUATE N WHEN (N) THRU 2 DISPLAY 'RANGE' END-EVALUATE";
    let programs = lowered_policy(&fixed("", data, procedure), &["unguaranteed"]).unwrap();
    assert!(noticed(&programs).is_empty());
    assert_eq!(shown(Ok(programs)), "S-1\nO-N\nRANGE\n");
}

/// The contains-expression of managed COBOL (GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16) is refused where it is read, with
/// its page, before anything runs. The instance-of condition (HRLHLHPDF60M) is executed: `micro_focus_instance_of_hrlhlhpdf60m`
/// in tests/objects.rs.
#[test]
fn contains_is_refused_guid_cf8f85bd() {
    let at = |data: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    CLASS C AS \"c\".\n\
             DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n    DISPLAY 'STARTED'\n{procedure}\n    STOP RUN.\n"
        );
        lowered_as(&source, SourceFormat::FREE, None).map(|_| ()).unwrap_err()
    };
    let errors = at("01 X PIC X(4) VALUE 'AB'.", "    IF X CONTAINS 'A' DISPLAY 'C' END-IF");
    let contains = "not supported: X CONTAINS 'A', a contains-expression of managed COBOL (GUID-CF8F85BD-C0EF-4A90-AEDD-A99D60AE3F16), as \
                    Cobaltite does not execute managed COBOL";
    assert!(errors.iter().any(|e| e == contains), "{errors:?}");
}

/// A nonnumeric literal in parentheses on either side of a relation condition (HRLHLHPDF60A, boxed
/// OSVS VSC2) is compared as the literal, with and without OSVS.
#[test]
fn literals_in_parentheses_are_compared() {
    let data = "01 X PIC X(4) VALUE 'A'.";
    let procedure = "    IF X = ('A') DISPLAY 'EQ' END-IF\n    IF ('A') = X DISPLAY 'EQ' END-IF\n    IF ('B') NOT = X DISPLAY 'NE' END-IF";
    for set in ["", "OSVS"] {
        assert_eq!(shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None)), "EQ\nEQ\nNE\n", "{set}");
    }
}

/// The source of `switches_of_each_program`: A sets no switch and calls B twice, B shows its switch and sets it,
/// A shows its own, sets it, cancels B and calls it again.
const SWITCHES: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
    SPECIAL-NAMES. SWITCH-1 IS S1 ON IS S1-ON.\nPROCEDURE DIVISION.\n    CALL 'B'\n    CALL 'B'\n\
    IF S1-ON DISPLAY 'A ON' ELSE DISPLAY 'A OFF' END-IF\n    SET S1 TO ON\n    CANCEL 'B'\n    CALL 'B'\n    STOP RUN.\n\
    END PROGRAM A.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. B.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
    SPECIAL-NAMES. SWITCH-1 IS S1 ON IS S1-ON.\nPROCEDURE DIVISION.\n\
    IF S1-ON DISPLAY 'B ON' ELSE DISPLAY 'B OFF' END-IF\n    SET S1 TO ON\n    EXIT PROGRAM.\nEND PROGRAM B.\n";

/// SWITCH-TYPE"1", the default (HRCDRHCDIR6V): each program has its own switches. B starts with them as the run
/// did, not as A set them; what B sets it has at its next call, until a CANCEL; A does not see it.
#[test]
fn switches_of_each_program() {
    assert_eq!(shown(lowered_source(SWITCHES)), "B OFF\nB ON\nA OFF\nB OFF\n");
}

/// NOALTER (HRCDRHCDIR16): "specify NOALTER if the program has no ALTER"; one is refused, as the page tells nothing
/// more.
#[test]
fn no_alter() {
    let procedure = "P1. GO TO P2.\nP2. ALTER P1 TO PROCEED TO P3. GO TO P1.\nP3. DISPLAY 'P3'.";
    assert_eq!(shown(lowered_as(&fixed("", "01 X PIC X.", procedure), SourceFormat::FIXED, None)), "P3\n");
    let errors = lowered_as(&fixed("NOALTER", "01 X PIC X.", procedure), SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("ALTER with NOALTER") && e.contains("(HRCDRHCDIR16)")), "{errors:?}");
}

/// BWZSTAR, the default, and NOBWZSTAR (HRCDRHCDIR1L): with BWZSTAR BLANK WHEN ZERO counts for a picture with `*`;
/// with NOBWZSTAR "PIC*フィールドに関連するBLANK WHEN ZERO句は使用できない" (HRCDRHCDIR1L of Enterprise Developer
/// 2.3), "is rejected" (cyadir of Server Express 2.0): the program is refused before anything runs, at the clause,
/// while BLANK WHEN ZERO of a picture without `*` is still executed.
#[test]
fn no_bwz_star() {
    let data = "01 E PIC **9 BLANK WHEN ZERO.\n01 F PIC ZZ9 BLANK WHEN ZERO.";
    let procedure = "MOVE 0 TO E F DISPLAY '[' E '][' F ']'";
    assert_eq!(shown(lowered_as(&fixed("", data, procedure), SourceFormat::FIXED, None)), "[   ][   ]\n");
    assert_eq!(shown(lowered_as(&fixed("BWZSTAR", data, procedure), SourceFormat::FIXED, None)), "[   ][   ]\n");
    let errors = lowered_as(&fixed("NOBWZSTAR", data, procedure), SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
    let expected = "BLANK WHEN ZERO cannot be given for the picture **9, which has *, with NOBWZSTAR (HRCDRHCDIR1L)";
    assert_eq!(errors.iter().filter(|e| e.contains(expected)).count(), 1, "{errors:?}");
    assert!(!errors.iter().any(|e| e.contains("ZZ9")), "{errors:?}");
    let data = "01 F PIC ZZ9 BLANK WHEN ZERO.";
    assert_eq!(shown(lowered_as(&fixed("NOBWZSTAR", data, "MOVE 0 TO F DISPLAY '[' F ']'"), SourceFormat::FIXED, None)), "[   ]\n");
}

/// Up to level 11 NOBWZSTAR is the default (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1), from level 12 on
/// BWZSTAR (rhcdir1l of Server Express 4.0 to 5.1): what neither form is given for is refused, and executed, by the release.
#[test]
fn bwz_star_by_release() {
    let data = "01 E PIC **9 BLANK WHEN ZERO.";
    let procedure = "MOVE 0 TO E DISPLAY '[' E ']'";
    for syntax in ["MF:OC-4.1", "MF:NE-3.0", "MF:SX-2.0", "MF:LEVEL-11"] {
        let errors = lowered_at(&fixed("", data, procedure), syntax).map(|_| ()).unwrap_err();
        let expected = "BLANK WHEN ZERO cannot be given for the picture **9, which has *, with NOBWZSTAR, the default up to level 11 (BWZSTAR, cyadir)";
        assert_eq!(errors.iter().filter(|e| e.contains(expected)).count(), 1, "{syntax} {errors:?}");
    }
    for syntax in ["MF:NE-3.0", "MF:SX-2.0", "MF:LEVEL-11"] {
        assert_eq!(shown(lowered_at(&fixed("BWZSTAR", data, procedure), syntax)), "[   ]\n", "{syntax}");
    }
    for syntax in ["MF:NE-4.0", "MF:SX-4.0-SP1", "MF:LEVEL-12", "MF:VC-2.1"] {
        assert_eq!(shown(lowered_at(&fixed("", data, procedure), syntax)), "[   ]\n", "{syntax}");
    }
    let errors = lowered_at(&fixed("BWZSTAR", data, procedure), "MF:OC-4.1").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("BWZSTAR, as it needs EARLY-RELEASE")), "{errors:?}");
}

/// NOBWZSTAR (HRCDRHCDIR1L) also rejects BLANK WHEN ZERO with `*` in the screen section, which is in the data
/// division.
#[test]
fn no_bwz_star_in_screens() {
    let source = "      $SET NOBWZSTAR\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n\
                  \x20      WORKING-STORAGE SECTION.\n       01 N PIC 9(3) VALUE 0.\n       SCREEN SECTION.\n\
                  \x20      01 S.\n         05 LINE 1 COLUMN 1 PIC **9 FROM N BLANK WHEN ZERO.\n\
                  \x20      PROCEDURE DIVISION.\n           DISPLAY S\n           STOP RUN.\n";
    let errors = lowered_as(source, SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the picture **9, which has *, with NOBWZSTAR (HRCDRHCDIR1L)")), "{errors:?}");
}

/// CURRENCY-SIGN (HRCDRHCDIR2B of Enterprise Developer 2.3): by default "CURRENCY-SIGN"36" (すなわち "$")", so `\`
/// is no currency symbol of a picture then, and with CURRENCY-SIGN"92" it is one, and `$` is not.
#[test]
fn currency_sign_default() {
    let shown_by = |options: &str, picture: &str| {
        let source = fixed(options, &format!("01 E PIC {picture}."), "MOVE 12 TO E DISPLAY '[' E ']'");
        lowered_as(&source, SourceFormat::FIXED, None).map(|p| shown(Ok(p)))
    };
    assert_eq!(shown_by("", "$$$9"), Ok("[ $12]\n".to_string()));
    let refused = |options: &str, picture: &str, symbol: char, rule: &str| {
        let errors = shown_by(options, picture).unwrap_err();
        let why = format!("the length of E is not known: unsupported symbol {symbol} in picture {picture}, which is no currency symbol {rule} (HRCDRHCDIR2B)");
        assert!(errors.iter().any(|e| e == &why), "{errors:?}");
    };
    let default = "without CURRENCY-SIGN, whose default is \"36\", that is $";
    refused("", r"\\\9", '\\', default);
    refused("", "¥¥¥9", '¥', default);
    assert_eq!(shown_by(r#"CURRENCY-SIGN"92""#, r"\\\9"), Ok("[ \\12]\n".to_string()));
    refused(r#"CURRENCY-SIGN"92""#, "$$$9", '$', r#"with CURRENCY-SIGN"92", that is \ alone"#);
}

/// NOIOCONV (HRCDRHCDIR3U): READ INTO and WRITE FROM are moves of groups, not moves by the rules of MOVE.
#[test]
fn no_io_conv() {
    let program = |set: &str, path: &std::path::Path| {
        let lines = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{}'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC 9(4).\nWORKING-STORAGE SECTION.\n\
             01 N PIC 9(6) VALUE 12.\n01 M PIC 9(6).\nPROCEDURE DIVISION.\n    OPEN OUTPUT F WRITE R FROM N CLOSE F\n\
                 OPEN INPUT F READ F INTO M DISPLAY R '[' M ']' CLOSE F\n    STOP RUN.",
            path.display()
        );
        // The path may go beyond column 72.
        let set = format!("      $SET SOURCEFORMAT\"VARIABLE\" {set}\n");
        set + &lines.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    for (set, wanted) in [("", "0012[000012]\n"), ("NOIOCONV", "0000[0000  ]\n")] {
        let path = std::env::temp_dir().join(format!("cobaltite-ioconv-{}-{}", std::process::id(), set.len()));
        let out = shown(lowered_as(&program(set, &path), SourceFormat::FIXED, None));
        let _ = std::fs::remove_file(&path);
        assert_eq!(out, wanted, "{set}");
    }
}

/// NOQUAL and NOQUALPROC (HRCDRHCDIR5B, 5C): the source has no qualified names, or no qualified procedure names; one
/// is refused, as the pages tell nothing more.
#[test]
fn no_qualified_names() {
    let data = "01 G.\n    03 X PIC X VALUE 'A'.";
    let procedure = "S1 SECTION.\nP1. DISPLAY X OF G PERFORM P2 OF S1.\nP2. DISPLAY 'B'.";
    let run_with = |set: &str| lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None);
    assert_eq!(shown(run_with("")), "A\nB\n");
    let errors = run_with("NOQUAL").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the qualified name X OF G, with NOQUAL")), "{errors:?}");
    assert!(errors.iter().any(|e| e.contains("the qualified name P2 OF S1, with NOQUAL")), "{errors:?}");
    let errors = run_with("NOQUALPROC").map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("the qualified name P2 OF S1, with NOQUALPROC")), "{errors:?}");
    assert!(!errors.iter().any(|e| e.contains("X OF G")), "{errors:?}");
}

/// HRCDRHCDIR47: LITVAL-SIZE"1" to "3" passes a numeric literal BY VALUE without SIZE in so many bytes, as SIZE does;
/// SIZE still counts. With addresses of 8 bytes it is refused, as the literal then fills the system area of 8 bytes
/// (HRLHLHPDF804) and neither page tells which counts (T0204).
#[test]
fn literal_value_size_hrcdrhcdir47() {
    let source = |set: &str, main: &str| {
        format!(
            "{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n{main}\nSTOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E PIC -9(4).\n\
             LINKAGE SECTION.\n01 X PIC S9(4) COMP-5.\nPROCEDURE DIVISION USING BY VALUE X.\nMOVE X TO E DISPLAY E GOBACK.\nEND PROGRAM SUB.\n"
        )
    };
    let two = "$SET LITVAL-SIZE\"2\"\n";
    assert_eq!(shown(lowered_source(&source(two, "CALL 'SUB' USING BY VALUE 5 CALL 'SUB' USING BY VALUE 300"))), " 0005\n 0300\n");
    assert_eq!(shown(lowered_source(&source(two, "CALL 'SUB' USING BY VALUE 5 SIZE 4"))), "5 is passed BY VALUE, but is not described as the parameter X");
    // "4", the default, and none: the 4 bytes of the system area.
    for set in ["", "$SET LITVAL-SIZE\"4\"\n", "$SET LITVAL-SIZE\"2\" LITVAL-SIZE\"4\"\n"] {
        assert_eq!(shown(lowered_source(&source(set, "CALL 'SUB' USING BY VALUE 5"))), "5 is passed BY VALUE, but is not described as the parameter X", "{set}");
    }
    let errors = lowered_source(&source("$SET LITVAL-SIZE\"1\"\n", "CALL 'SUB' USING BY VALUE 300")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("300 does not fit in the 1 byte in which it is passed BY VALUE")), "{errors:?}");
    // Addresses of 8 bytes: the directive is refused. (Where P64 comes after it, cobaltite-ir refuses the literal; P64
    // in $SET leaves rules of the run unknown here, so such a program is refused before that.)
    let errors = lowered_as(&source(two, "CALL 'SUB' USING BY VALUE 5"), SourceFormat::FREE, Some(8)).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("(HRCDRHCDIR47, HRLHLHPDF804)")), "{errors:?}");
}

/// HRCDRHCDIR1Z: with COMP"DISPLAY" a COMP item is in the display representation of its number, as DISPLAY; COMP"BINARY",
/// the default, gives the binary item back (T0204).
#[test]
fn comp_display_hrcdrhcdir1z() {
    let data = "01 G.\n   05 U PIC 9(3) COMP VALUE 7.\n   05 S PIC S9(2) COMP VALUE 12.\n01 L PIC 9.";
    let procedure = "    MOVE LENGTH OF G TO L\n    ADD 1 TO U\n    DISPLAY U ' ' L\n    IF G(1:3) = '008' DISPLAY 'TEXT' ELSE DISPLAY 'OTHER' END-IF";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(run("COMP\"DISPLAY\""), "008 5\nTEXT\n");
    assert_eq!(run("COMP\"DISPLAY\" COMP\"BINARY\""), "008 3\nOTHER\n");
}

/// HRCDRHCDIR6W: SYMBSTART"1", the default, numbers the characters of SYMBOLIC CHARACTERS from 1, so `bee is 67` is B;
/// with SYMBSTART"0", for older products, from 0, so it is C, as the example of the page has it (T0205). The parameter is
/// "the number to use" (HRCDRHCDIR6W; cyadir of Object COBOL 4.1): with SYMBSTART"2" the first character is 2, so 67 is A
/// and 1 is no character (T0496).
#[test]
fn symbolic_characters_from_zero_hrcdrhcdir6w() {
    let source = |set: &str| {
        let lines = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n\
                     \x20   SYMBOLIC CHARACTERS BEE IS 67 ONE IS 1.\nPROCEDURE DIVISION.\n    DISPLAY BEE \"[\" ONE \"]\"\n    STOP RUN.";
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &lines.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let run = |set: &str| shown(lowered_as(&source(set), SourceFormat::FIXED, None));
    assert_eq!(run(""), "B[\u{0}]\n");
    assert_eq!(run("SYMBSTART\"1\""), "B[\u{0}]\n");
    assert_eq!(run("SYMBSTART\"0\""), "C[\u{1}]\n");
    let e = lowered_as(&source("SYMBSTART\"2\""), SourceFormat::FIXED, None).unwrap_err();
    assert!(e.iter().any(|e| e.contains("there is no character with the number 1")), "{e:?}");
}

/// HRCDRHCDIR51: PARAMCOUNTCHECK, the default (no DIALECT sets NOPARAMCOUNTCHECK; DIALECT"RM" sets PARAMCOUNTCHECK), lets
/// a program be called with fewer parameters than its USING has, and be the main program with a LINKAGE SECTION. With
/// NOPARAMCOUNTCHECK a call with fewer arguments is refused when it happens, after what came before it, and a main
/// program before anything runs, but only where parameters of its USING get no storage: those which COMMAND-LINE-LINKAGE
/// or `parm` of the description give, a LINKAGE SECTION without USING, and a program for CICS, whose EIB and COMMAREA
/// the run gives, are as with PARAMCOUNTCHECK (T0205).
#[test]
fn parameter_count_check_hrcdrhcdir51() {
    let lines = |set: &str, text: &str| {
        let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
        set + &text.lines().map(|l| format!("       {l}\n")).collect::<String>()
    };
    let calls = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PMAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X VALUE 'X'.\n\
                 01 Y PIC X VALUE 'Y'.\nPROCEDURE DIVISION.\n    CALL 'SUB' USING X Y\n    CALL 'SUB' USING X\n    DISPLAY 'BACK'\n\
                 \x20   STOP RUN.\nEND PROGRAM PMAIN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n\
                 01 A PIC X.\n01 B PIC X.\nPROCEDURE DIVISION USING A B.\n    DISPLAY A\n    GOBACK.\nEND PROGRAM SUB.";
    let run = |set: &str, text: &str| shown(lowered_as(&lines(set, text), SourceFormat::FIXED, None));
    assert_eq!(run("", calls), "X\nX\nBACK\n");
    assert_eq!(run("PARAMCOUNTCHECK", calls), "X\nX\nBACK\n");
    let refused = run("NOPARAMCOUNTCHECK", calls);
    assert!(refused.starts_with("X\nnot supported: SUB is called with 1 of the 2 parameters of its USING, which it needs all of with NOPARAMCOUNTCHECK (HRCDRHCDIR51)"), "{refused}");
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PMAIN.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X.\n\
                PROCEDURE DIVISION USING A.\n    DISPLAY 'RAN'\n    STOP RUN.";
    assert_eq!(run("", main), "RAN\n");
    let refused = run("NOPARAMCOUNTCHECK", main);
    assert!(refused.starts_with("not supported: PMAIN as the main program, as 1 of the 1 parameters of its USING get no storage, which needs PARAMCOUNTCHECK"), "{refused}");
    // Allowed: a LINKAGE SECTION without USING; parameters which COMMAND-LINE-LINKAGE or `parm` gives; CICS.
    let without_using = main.replace("PROCEDURE DIVISION USING A.", "PROCEDURE DIVISION.");
    assert_eq!(run("NOPARAMCOUNTCHECK", &without_using), "RAN\n");
    let run_with = |source: &str, config: ParserConfig, toml: Option<&str>, arguments: &[&str]| {
        let programs = lowered_with(source, config, None).unwrap();
        let description = toml.map(|t| cobaltite_interp::description::Description::parse(&format!("format = 1\n{t}"), "in.toml", std::path::Path::new("")).unwrap());
        let mut described = description.map(cobaltite_interp::Described::new);
        let mut out = Vec::new();
        let world = cobaltite_interp::World {
            input: &mut std::io::empty(),
            out: &mut out,
            errors: &mut Vec::new(),
            now: &cobaltite_interp::now,
            switches: Vec::new(),
            arguments: arguments.iter().map(|a| a.to_string()).collect(),
            debugging: false,
            mcs: None,
            described: described.as_mut(),
            terminal: None,
        };
        match cobaltite_interp::run_in(&programs, world) {
            Ok(_) => String::from_utf8(out).unwrap(),
            Err(Failure::Program { text, .. } | Failure::Input(text)) => text,
            Err(e) => panic!("{e}"),
        }
    };
    let fixed_format = || ParserConfig { format: SourceFormat::FIXED, ..Default::default() };
    let given = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PMAIN.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P.\n    03 P-LEN PIC 9(4) COMP.\n\
                 \x20   03 P-TEXT PIC X(20).\nPROCEDURE DIVISION USING P.\n    DISPLAY P-LEN \"[\" P-TEXT(1:P-LEN) \"]\"\n    STOP RUN.";
    let line = lines("NOPARAMCOUNTCHECK COMMAND-LINE-LINKAGE", given);
    assert_eq!(run_with(&line, fixed_format(), None, &["one"]), "0003[one]\n");
    assert_eq!(run_with(&lines("NOPARAMCOUNTCHECK", given), fixed_format(), Some("parm = \"A\""), &[]), "0001[A]\n");
    assert!(run_with(&lines("NOPARAMCOUNTCHECK", given), fixed_format(), None, &[]).contains("get no storage"));
    let mf = || ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() };
    let cics = "$SET NOPARAMCOUNTCHECK\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nLINKAGE SECTION.\n\
                01 DFHCOMMAREA.\n    05 CA PIC X(4).\nPROCEDURE DIVISION.\nDISPLAY \"CICS\"\nEXEC CICS RETURN END-EXEC.\n";
    assert_eq!(run_with(cics, mf(), Some("[cics]"), &[]), "CICS\n");
}

/// HRCDRHCDIR1Z: with COMP"PACKED" a signed COMP item is packed decimal, two digits a byte and a sign nibble after them,
/// as COMP-3; COMP"BINARY" gives the binary item back. An unsigned one has no sign nibble, the form of COMP-6, which is
/// not done for COMP, so it is refused, also USAGE COMP of a group (T0205).
#[test]
fn comp_packed_hrcdrhcdir1z() {
    let data = "01 G.\n   05 S PIC S9(3) COMP VALUE -12.\n   05 T PIC S9(4) COMP VALUE 5.\n01 L PIC 9.";
    let procedure = "    MOVE LENGTH OF G TO L\n    ADD 1 TO S\n    DISPLAY L\n    IF G(1:2) = X\"011D\" DISPLAY 'PACKED'\n    ELSE DISPLAY 'OTHER' END-IF";
    let run = |set: &str| shown(lowered_as(&fixed(set, data, procedure), SourceFormat::FIXED, None));
    assert_eq!(run("COMP\"PACKED\""), "5\nPACKED\n");
    assert_eq!(run("COMP\"PACKED\" COMP\"BINARY\""), "4\nOTHER\n");
    for (data, what) in [("01 U PIC 9(3) COMP.", "an unsigned COMP item"), ("01 H COMP.\n   05 V PIC S9(3).", "USAGE COMP of a group")] {
        let errors = lowered_as(&fixed("COMP\"PACKED\"", data, "    DISPLAY 'X'"), SourceFormat::FIXED, None).map(|_| ()).unwrap_err();
        let expected = format!("not supported: {what} with COMP\"PACKED\": an unsigned packed item has no sign nibble");
        assert!(errors.iter().any(|e| e.contains(&expected)), "{errors:?}");
    }
}

/// HRCDRHCDIR47 with HRLHLHPDF804: where P64 comes after LITVAL-SIZE (RTNCODE-SIZE"4" makes the run rules known again),
/// cobaltite-ir refuses the numeric literal BY VALUE without SIZE, as the options refuse LITVAL-SIZE after P64; a
/// given "4" too, so that both orders are refused (T0204).
#[test]
fn literal_value_size_then_p64_hrcdrhcdir47() {
    let source = |set: &str| {
        format!(
            "{set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nCALL 'SUB' USING BY VALUE 5\nSTOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC S9(4) COMP-5.\n\
             PROCEDURE DIVISION USING BY VALUE X.\nGOBACK.\nEND PROGRAM SUB.\n"
        )
    };
    for size in ["2", "4"] {
        let set = format!("$SET LITVAL-SIZE\"{size}\" P64 RTNCODE-SIZE\"4\"");
        let errors = lowered_source(&source(&set)).map(|p| p[0].to_string()).unwrap_err();
        let why = "5 BY VALUE without SIZE with LITVAL-SIZE, as the page of LITVAL-SIZE does not tell whether it or the system area of 8 bytes counts (HRCDRHCDIR47, HRLHLHPDF804)";
        assert!(errors.iter().any(|e| e.contains(why) && e.contains("(UDI038 unspecified.directives.litval-size-p64, unknown: ")), "{set}: {errors:?}");
        // The point UDI038, which no level accepts (ledger T0361).
        let errors = lowered_free_under(&["unguaranteed"], &source(&set)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(why) && e.contains("unguaranteed was asked, but no choice is recorded; no level accepts it")), "{set}: {errors:?}");
        let set = format!("$SET P64 RTNCODE-SIZE\"4\" LITVAL-SIZE\"{size}\"");
        let errors = lowered_source(&source(&set)).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("LITVAL-SIZE") && e.contains("(HRCDRHCDIR47, HRLHLHPDF804)")), "{set}: {errors:?}");
    }
}

/// GUID-757FB533: with INITIAL"1", the default, the WORKING-STORAGE of an IS INITIAL program is filled with DEFAULTBYTE
/// (HRCDRHCDIR2L) and the items with VALUE get their values at each entry; a program without IS INITIAL keeps them (T0204).
#[test]
fn initial_one_refills_default_byte_guid_757fb533() {
    let source = |set: &str, initial: &str| {
        format!(
            "{set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\nCALL 'SUB' CALL 'SUB'\nSTOP RUN.\nEND PROGRAM M.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB{initial}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3).\n\
             01 V PIC X VALUE 'v'.\nPROCEDURE DIVISION.\nDISPLAY '[' X V ']'\nMOVE 'abc' TO X MOVE 'w' TO V\nGOBACK.\nEND PROGRAM SUB.\n"
        )
    };
    for set in ["$SET DEFAULTBYTE\"65\"", "$SET DEFAULTBYTE\"65\" INITIAL\"1\""] {
        assert_eq!(shown(lowered_source(&source(set, " IS INITIAL"))), "[AAAv]\n[AAAv]\n", "{set}");
    }
    assert_eq!(shown(lowered_source(&source("$SET DEFAULTBYTE\"65\"", ""))), "[AAAv]\n[abcw]\n");
}

/// HRLHLHPDF903 (the EVALUATE statement): an object which is a data-name stands for the value of the
/// item, and the subject is compared with it for equality; `NOT` before it selects where they differ.
/// With an alphanumeric subject the shorter value is padded with spaces, as in any comparison
/// (IBM LR 6.4 pp. 340-342 says the same; NIST NC225A runs it).
#[test]
fn evaluate_when_data_name_compares_for_equality_hrlhlhpdf903() {
    let data = "01 S PIC X(3) VALUE 'AB'.\n01 A PIC X(2) VALUE 'AB'.\n01 B PIC X(3) VALUE 'ABC'.\n\
                01 N PIC 9(3) VALUE 12.\n01 M PIC S99V9 VALUE +12.0.";
    let procedure = "EVALUATE S WHEN B DISPLAY 'B' WHEN A DISPLAY 'A' WHEN OTHER DISPLAY 'O' END-EVALUATE\n\
                     EVALUATE S WHEN NOT A DISPLAY 'not A' WHEN OTHER DISPLAY 'same as A' END-EVALUATE\n\
                     EVALUATE S ALSO N WHEN A ALSO M DISPLAY 'A and M' WHEN OTHER DISPLAY 'O' END-EVALUATE\n\
                     MOVE 'ABC' TO S\n\
                     EVALUATE S WHEN A DISPLAY 'A' WHEN B DISPLAY 'B' END-EVALUATE\n\
                     STOP RUN.";
    assert_eq!(shown(lowered(data, procedure)), "A\nsame as A\nA and M\nB\n");
}

/// A program in fixed format (see [`fixed`]), lowered with the levels of `--unspecified` in `levels`.
fn lowered_under(levels: &[&str], options: &str, data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_source_under(levels, &fixed(options, data, procedure))
}

/// `source` in fixed format, lowered with the levels of `--unspecified` in `levels`.
fn lowered_source_under(levels: &[&str], source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    tell_four_bytes(&mut rules);
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

const UAR001_DATA: &str = "01 F COMP-2 VALUE 0.1.\n01 G COMP-1 VALUE 1.5.\n01 D COMP-2.\n01 N PIC 9(3)V9(4).\n01 I PIC 9.";

/// UAR001 (docs/unspecified-behaviour.md): COMP-1 and COMP-2 in arithmetic and comparisons with ARITHMETIC"MF". Every
/// intermediate result is in a register of 40 decimal digits (HRLHLPDF603S005), and the items are IEEE single and double
/// format (HRLHLHCLANU941), but no page tells which digits an item gives the register or how a result is stored into one
/// ("Floating-point results are, by their nature, inexact", HRLHLPDF603S005; HRLHLPDF603 of ED 2.3). So it is refused by
/// default, with the code and what can accept it, before anything runs; `measured` has no source for Micro Focus.
#[test]
fn floating_items_refused_by_default_uar001_hrlhlpdf603s005() {
    let place = "not supported: computing with G, as it is not known how Micro Focus converts COMP-1 and COMP-2 (UAR001 \
                 unspecified.arithmetic.floating-items-mf, unknown: how COMP-1 and COMP-2 items take part in operations with other operands and in comparisons";
    let accepts = "--unspecified UAR001=<level> accepts it with unguaranteed)";
    for procedure in ["    DISPLAY 'NOT HERE'. COMPUTE N = G * 3.", "    DISPLAY 'NOT HERE'. IF G > 1 DISPLAY 'X' END-IF.", "    DISPLAY 'NOT HERE'. ADD 1 TO G."] {
        for levels in [&[][..], &["refuse"][..], &["UAR001=measured"][..]] {
            let errors = lowered_under(levels, "", UAR001_DATA, procedure).unwrap_err();
            let error = errors.iter().find(|e| e.contains("UAR001")).unwrap_or_else(|| panic!("{errors:?}"));
            assert!(error.starts_with(place) && error.ends_with(accepts), "{levels:?}: {error}");
            let measured = "; measured was asked, but no source may be measured for MF;";
            assert_eq!(error.contains(measured), levels == ["UAR001=measured"], "{error}");
        }
    }
}

/// UAR001 at `unguaranteed`: the register of 40 digits of ARITHMETIC"MF" (HRLHLPDF603S005), which a COMP-1 or COMP-2 item
/// enters with its exact binary value cut to 40 digits; a COMP-1 or COMP-2 receiver gets the nearest binary number, as "the
/// result of a floating-point operation is always rounded" (HRLHLHDPF60R), also without ROUNDED; DISPLAY as with -.9(8)E-99 and -.9(18)E-99 (HRLHLHPDF402). Fixed-point receivers are cut
/// without ROUNDED (NOFP-ROUNDING, HRCDRHCDIR8R). The program gets one warning with the code. Not IEEE arithmetic: 0.1 in
/// a COMP-2 (0.10000000000000000555...) times 3 is 0.3000000000000000166533453693773481063544 in the register, a little below
/// the middle between two doubles, and its nearest is 0.29999999999999998889... (0.299999999999999989 in 18 digits), where
/// IEEE multiplication gives 0.30000000000000004.
#[test]
fn floating_items_unguaranteed_uar001_hrlhlpdf603s005() {
    let procedure = "    COMPUTE N = G * 3 + 0.25 DISPLAY N.\n    IF G > 1.4 DISPLAY 'GT' END-IF.\n    IF F > 0.1 DISPLAY 'ABOVE'.\n    \
                     ADD 1 TO G DISPLAY G.\n    COMPUTE D = F * 3 DISPLAY D.\n    COMPUTE D = 1 / 4 DISPLAY D.\n    \
                     COMPUTE I = G * 3 DISPLAY I.\n    EVALUATE G WHEN 2.5 DISPLAY 'TWO AND A HALF' END-EVALUATE.";
    let expected = "0047500\nGT\nABOVE\n .25000000E 01\n .299999999999999989E 00\n .250000000000000000E 00\n7\nTWO AND A HALF\n";
    for levels in [&["unguaranteed"][..], &["UAR001=unguaranteed"][..], &["UAR=unguaranteed"][..]] {
        let programs = lowered_under(levels, "", UAR001_DATA, procedure).unwrap();
        let notices: Vec<&str> = programs[0].unspecified_notices.iter().filter(|n| n.code == "UAR001").map(|n| n.text.as_str()).collect();
        assert_eq!(notices.len(), 1, "{notices:?}");
        assert!(notices[0].starts_with("UAR001 unspecified.arithmetic.floating-items-mf, unknown: ") && notices[0].contains(": 40-digits is used, which no manual guarantees (the register of 40 decimal digits"), "{}", notices[0]);
        assert_eq!(shown(Ok(programs)), expected, "{levels:?}");
    }
    // As an exponent it may not be an integer (HRLHLHCLANU941), so it is the point UAR004, which no level accepts; as a base it runs.
    for power in ["4 ** F", "4 ** G", "4 ** (- G)", "4 ** (G + 1)", "2 ** (G ** 2)", "2 ** (I ** G)"] {
        let errors = lowered_under(&["unguaranteed"], "", UAR001_DATA, &format!("    DISPLAY 'NOT HERE'. COMPUTE N = {power}.")).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("an exponent which may not be an integer") && e.contains("(UAR004 ")), "{power}: {errors:?}");
    }
    assert_eq!(shown(lowered_under(&["unguaranteed"], "", UAR001_DATA, "    COMPUTE N = G ** 2 DISPLAY N.")), "0022500\n");
    // Without such an item there is no warning.
    let programs = lowered_under(&["unguaranteed"], "", UAR001_DATA, "    MOVE G TO N DISPLAY N.").unwrap();
    assert!(programs[0].unspecified_notices.iter().all(|n| n.code != "UAR001"));
}

/// UAR001 at `unguaranteed` with what the pages tell besides its register: FP-ROUNDING but "ISO2002" rounds the receivers
/// if a sending item is in floating point (HRCDRHCDIR8R), so a fixed-point one is rounded; a floating-point one is rounded in
/// any case, ROUNDED being documentary (HRLHLHDPF60R; HRLHLHPDF60S of ED 2.1). A function with a COMP-2 argument is COMP-2
/// (HRLHLHCLANU038), which the register does not give it, so it is refused. HOSTARITHMETIC does not cut with a floating-point
/// source (HRCDRHCDIR8C).
#[test]
fn floating_items_unguaranteed_limits_uar001_hrcdrhcdir8r_hrlhlhdpf60r_hrlhlhclanu038_hrcdrhcdir8c() {
    let at = |options: &str, procedure: &str| match lowered_under(&["UAR001=unguaranteed"], options, UAR001_DATA, procedure) {
        Ok(programs) => shown(Ok(programs)),
        Err(errors) => errors.join("\n"),
    };
    assert_eq!(at("", "    COMPUTE I = G DISPLAY I."), "1\n");
    assert_eq!(at("FP-ROUNDING\"VSC2\"", "    COMPUTE I = G DISPLAY I."), "2\n");
    assert_eq!(at("FP-ROUNDING\"ISO2002\"", "    COMPUTE I = G DISPLAY I."), "1\n");
    // "OSVS" keeps the first rule: a floating-point sending item rounds the receivers.
    assert_eq!(at("FP-ROUNDING\"OSVS\"", "    COMPUTE I = G DISPLAY I."), "2\n");
    // "OSVS" keeps the first rule, a floating-point sending item rounds the receivers.
    assert_eq!(at("FP-ROUNDING\"OSVS\"", "    COMPUTE I = G DISPLAY I."), "2\n");
    // A floating-point receiver is rounded in any case (HRLHLHDPF60R), and ROUNDED is documentary.
    assert_eq!(at("FP-ROUNDING\"VSC2\"", "    COMPUTE D = G DISPLAY D."), " .150000000000000000E 01\n");
    assert_eq!(at("", "    COMPUTE D ROUNDED = F * 3 DISPLAY D."), " .299999999999999989E 00\n");
    // HOSTARITHMETIC cuts only "when no source item is in floating point" (HRCDRHCDIR8C): otherwise the size error is undefined.
    let host = at("HOSTARITHMETIC", "    COMPUTE N = G + 999 DISPLAY 'NOT HERE'.");
    assert!(host.contains("as HOSTARITHMETIC cuts its high-order digits only without floating point") && !host.contains("NOT HERE"), "{host}");
    let function = "not supported: a function of MAX with a COMP-1 or COMP-2 argument: such a function is COMP-2 if an argument is COMP-2 and it is not defined to return an integer (HRLHLHCLANU038)";
    assert!(at("", "    DISPLAY 'NOT HERE'. COMPUTE N = FUNCTION MAX(F 1).").contains(function));
    assert!(at("", "    DISPLAY 'NOT HERE'. COMPUTE N = FUNCTION MAX(1 G + 1).").contains(function));
    // SIN, SQRT and MEAN with a COMP-2 argument stay refused as before, and no function gives COMP-2 (UAR-047).
    for name in ["SIN", "SQRT", "MEAN"] {
        let procedure = format!("    DISPLAY 'NOT HERE'. COMPUTE N = FUNCTION {name}(F).");
        let expected = format!("not supported: a function of {name} with a COMP-1 or COMP-2 argument: such a function is COMP-2 if an argument is COMP-2 and it is not defined to return an integer (HRLHLHCLANU038)");
        assert!(at("", &procedure).contains(&expected), "{name}");
        let errors = lowered_under(&[], "", UAR001_DATA, &procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("UAR001")), "{name}: {errors:?}");
    }
    // SIN(1) into COMP-2 is refused at every level: its result is COMP-2 (pzm1742953020927, HRLHLHCLANU038).
    for levels in [&[][..], &["UAR012=unguaranteed"][..], &["UAR001=unguaranteed"][..]] {
        let errors = lowered_under(levels, "", UAR001_DATA, "    COMPUTE D = FUNCTION SIN(1).").unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: SIN, whose result for Micro Focus is COMP-2")), "{levels:?}: {errors:?}");
    }
}

/// FP-ROUNDING (HRCDRHCDIR8R), its second rule: if one of the receivers is in floating point, all are rounded, with every
/// value but "ISO2002" and "OSVS". The example of the page, `compute numeric-field floating-field = 7.7 + 1` with a PIC 999
/// and a COMP-1, gives 9 with "VSC2" and "COBOL370", 8 with NOFP-ROUNDING, "ISO2002" and "OSVS". ADD CORRESPONDING rounds all
/// pairs alike; its COMP-1 receiver is a sender too, the point UAR001, so this is at `unguaranteed`.
#[test]
fn floating_receiver_rounds_all_receivers_uar001_hrcdrhcdir8r() {
    let data = "01 NF PIC 999.\n01 FF COMP-1.\n01 S.\n    05 P PIC 9V9 VALUE 7.7.\n    05 C PIC 9 VALUE 1.\n\
                01 R.\n    05 P PIC 999 VALUE 1.\n    05 C COMP-1 VALUE 0.";
    let procedure = "    COMPUTE NF FF = 7.7 + 1 DISPLAY NF.\n    ADD CORRESPONDING S TO R DISPLAY P OF R.";
    let at = |options: &str| match lowered_under(&["UAR001=unguaranteed"], options, data, procedure) {
        Ok(programs) => shown(Ok(programs)),
        Err(errors) => errors.join("\n"),
    };
    for options in ["FP-ROUNDING\"VSC2\"", "FP-ROUNDING\"COBOL370\"", "FP-ROUNDING\"ENTCOBOL\"", "FP-ROUNDING\"MVS\"", "FP-ROUNDING\"OS390\""] {
        assert_eq!(at(options), "009\n009\n", "{options}");
    }
    for options in ["", "NOFP-ROUNDING", "FP-ROUNDING\"ISO2002\"", "FP-ROUNDING\"OSVS\""] {
        assert_eq!(at(options), "008\n008\n", "{options}");
    }
    // Without a floating-point receiver nor sending item nothing is rounded.
    let fixed_only = lowered_under(&[], "FP-ROUNDING\"VSC2\"", data, "    COMPUTE NF = 7.7 + 1 DISPLAY NF.");
    assert_eq!(shown(fixed_only), "008\n");
}

/// UAR001 is not asked for a COMP-1 or COMP-2 receiver where it makes no difference whether the nearest number is stored or the
/// cut one, as in the example of HRCDRHCDIR8R: constants whose two numbers are the same, integers which the format holds
/// exactly (HRLHLHCLANU941), and values with decimals in an item which the program only moves to integers. No warning then.
#[test]
fn floating_receivers_which_store_alike_hrcdrhcdir8r_hrlhlhclanu941() {
    let data = "01 F COMP-1.\n01 D COMP-2.\n01 A PIC 9V99 VALUE 1.10.\n01 B PIC S9(3) COMP-3 VALUE -999.\n01 C PIC 9(7) VALUE 9999999.\n\
                01 I PIC S9(7) SIGN TRAILING SEPARATE.\n01 N PIC 9(3).\n01 K-22 COMP-1.";
    for (procedure, expected) in [
        ("COMPUTE F = 7.7 + 1 DISPLAY F", " .86999998E 01\n"),
        ("COMPUTE F = - 7.7 DISPLAY F", "-.76999998E 01\n"),
        ("COMPUTE F ROUNDED = 2.5 ** 2 DISPLAY F", " .62500000E 01\n"),
        ("COMPUTE D = 1 / 4 DISPLAY D", " .250000000000000000E 00\n"),
        ("COMPUTE N F = 7.7 + 1 DISPLAY N", "008\n"),
        ("COMPUTE F = B * B DISPLAY F", " .99800100E 06\n"),
        ("COMPUTE F = C DISPLAY F", " .99999990E 07\n"),
        ("MULTIPLY B BY C GIVING D DISPLAY D", "-.998999900100000000E 10\n"),
        ("ADD A 5.5 GIVING F MOVE F TO I DISPLAY I", "0000006+\n"),
        ("COMPUTE F = A * B MOVE F TO I DISPLAY I", "0001098-\n"),
        ("COMPUTE K-22 = A * B MOVE K-22 TO I DISPLAY I", "0001098-\n"),
        ("INITIALIZE F COMPUTE F = A * 1 MOVE F TO I N\n    MOVE 3 TO F DISPLAY N", "001\n"),
    ] {
        let programs = lowered_under(&[], "", data, &format!("    {procedure}")).unwrap_or_else(|e| panic!("{procedure}: {e:?}"));
        assert!(programs[0].unspecified_notices.iter().all(|n| n.code != "UAR001"), "{procedure}");
        assert_eq!(shown(Ok(programs)), expected, "{procedure}");
    }
}

/// Where the nearest number and the cut one can be told apart, a COMP-1 or COMP-2 receiver is the point UAR001, before anything
/// runs (HRLHLPDF603S005 does not tell how a result is stored into one): a constant, whatever is done with the item; a value
/// with decimals in an item of which the program shows more than an integer; more digits than the format holds; and values
/// of no such form.
#[test]
fn floating_receivers_which_can_differ_uar001_hrlhlpdf603s005() {
    let data = "01 F COMP-1.\n01 D COMP-2.\n01 A PIC 9V99 VALUE 1.10.\n01 B PIC 9(3) VALUE 7.\n01 C PIC 9(8) VALUE 1.\n01 L PIC 9(5)V99 VALUE 1.\n\
                01 M PIC 9V9.\n01 I PIC 9(3).\n01 X PIC X(20).\n01 E COMP-1 EXTERNAL.\n01 W COMP-1 GLOBAL.\n01 G1.\n    05 H COMP-1.\n    05 R REDEFINES H PIC X(4).\n\
                01 G2.\n    05 J COMP-1.\n01 K-1 COMP-1.\n01 K22 COMP-1.";
    let refused = |name: &str, procedure: &str| {
        let errors = lowered_under(&[], "", data, &format!("    DISPLAY 'NOT HERE'\n    {procedure}")).map(|_| ()).expect_err(procedure);
        let place = format!("not supported: computing with {name}, as it is not known how Micro Focus converts COMP-1 and COMP-2 (UAR001 ");
        assert!(errors.iter().any(|e| e.starts_with(&place)), "{procedure}: {errors:?}");
        let programs = lowered_under(&["UAR001=unguaranteed"], "", data, &format!("    {procedure}")).unwrap_or_else(|e| panic!("{procedure}: {e:?}"));
        assert!(programs[0].unspecified_notices.iter().any(|n| n.code == "UAR001"), "{procedure}");
    };
    // Constants: 1.2 is above its cut number in COMP-1, 7.7 in COMP-2.
    refused("F", "COMPUTE I F = 0.2 + 1");
    refused("F", "COMPUTE F = 0.2 + 1 MOVE F TO I");
    refused("D", "COMPUTE D = 7.7");
    // Uses of a value with decimals, which show it.
    refused("F", "COMPUTE F = A * 1 MOVE F TO M");
    refused("F", "COMPUTE F = A * 1 MOVE F TO I M");
    refused("F", "COMPUTE F = A * 1 DISPLAY F");
    refused("F", "COMPUTE F = A * 1 MOVE F TO D");
    refused("F", "COMPUTE F = A * 1 CALL 'S' USING F");
    refused("J", "COMPUTE J = A * 1 MOVE G2 TO X");
    // Names of several tokens: a digit at the end, and a hyphen.
    refused("K-1", "COMPUTE K-1 = A * 1 DISPLAY K-1");
    refused("K22", "COMPUTE K22 = A * 1 MOVE K22 TO I M");
    refused("H", "COMPUTE H = A * 1 MOVE H TO I");
    refused("E", "COMPUTE E = A * 1 MOVE E TO I");
    refused("W", "COMPUTE W = A * 1 MOVE W TO I");
    refused("F", "COMPUTE F = A * 1 IF F = 1 DISPLAY 'ONE' END-IF");
    // More digits than are exact.
    refused("F", "COMPUTE F = C");
    refused("D", "COMPUTE D = C * C");
    refused("F", "COMPUTE F = L MOVE F TO I");
    // No such form: divided, a power, a literal in floating point, and an item which is changed by its own value.
    refused("F", "COMPUTE F = B / 7");
    refused("F", "COMPUTE F = B ** 2");
    refused("F", "COMPUTE F = FUNCTION MAX(A B)");
    refused("F", "COMPUTE F = 2.5E0");
    refused("F", "ADD 1 TO F");
    refused("F", "MULTIPLY 2 BY F");
    // A parameter: its caller can show it.
    let source = fixed("", "01 A PIC 9V99 VALUE 1.10.\n01 I PIC 9(3).\nLINKAGE SECTION.\n01 P COMP-1.", "    COMPUTE P = A * 1 MOVE P TO I");
    let with_parameter = source.replace("PROCEDURE DIVISION.", "PROCEDURE DIVISION USING P.");
    assert_ne!(source, with_parameter);
    let errors = lowered_source_under(&[], &with_parameter).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.starts_with("not supported: computing with P, as it is not known") && e.contains("(UAR001 ")), "{errors:?}");
}

/// UAR001 where a COMP-1 item is a sender, or the control of PERFORM VARYING: with every value of FP-ROUNDING, which tells what
/// is rounded and not the digits which the item brings (HRCDRHCDIR8R); and as the receiver of ADD CORRESPONDING, where it is a
/// sender too.
#[test]
fn floating_senders_with_fp_rounding_uar001_hrcdrhcdir8r() {
    let data = "01 G COMP-1 VALUE 1.5.\n01 N PIC 9(3).\n01 S.\n    05 C PIC 9 VALUE 1.\n01 R.\n    05 C COMP-1.";
    for set in ["NOFP-ROUNDING", "FP-ROUNDING\"VSC2\"", "FP-ROUNDING\"OSVS\"", "FP-ROUNDING\"ISO2002\"", "FP-ROUNDING\"COBOL370\"", "FP-ROUNDING\"ENTCOBOL\"", "FP-ROUNDING\"MVS\"", "FP-ROUNDING\"OS390\""] {
        for procedure in ["COMPUTE N = G * 3", "ADD 1 TO G", "PERFORM VARYING G FROM 1 BY 1 UNTIL G > 3 END-PERFORM", "ADD CORRESPONDING S TO R"] {
            let errors = lowered_under(&[], set, data, &format!("    DISPLAY 'NOT HERE'\n    {procedure}")).map(|_| ()).unwrap_err();
            assert!(errors.iter().any(|e| e.contains("(UAR001 ")), "{set} {procedure}: {errors:?}");
        }
    }
}

/// FP-ROUNDING (HRCDRHCDIR8R) with ARITHMETIC"OSVS": Micro Focus stops cutting intermediate results where an expression
/// has floating point (HRLHLPDF603S005), which is refused before anything runs whatever FP-ROUNDING says, for a literal as
/// for a COMP-1 item (not point UAR001 there); without floating point FP-ROUNDING changes nothing.
#[test]
fn rounding_after_floating_point_with_os_vs_arithmetic_hrcdrhcdir8r() {
    let data = "01 N PIC 999.\n01 G COMP-1 VALUE 1.5E0.";
    let lowered = |set: &str, procedure: &str| lowered_as(&fixed(&format!("ARITHMETIC\"OSVS\" {set}"), data, procedure), SourceFormat::FIXED, None);
    let literal = "not supported: a floating-point literal with ARITHMETIC\"OSVS\", which Micro Focus computes in floating point (HRLHLPDF603S005)";
    let expression = "not supported: floating point in an expression with the ARITHMETIC of the mainframe, where Micro Focus stops cutting intermediate results";
    for set in ["NOFP-ROUNDING", "FP-ROUNDING\"ISO2002\"", "FP-ROUNDING\"VSC2\"", "FP-ROUNDING\"OSVS\""] {
        for (procedure, why) in [("COMPUTE N = +7.6E0", expression), ("COMPUTE N = 7.66 * 1.0E0", literal), ("COMPUTE N = G", expression)] {
            let e = lowered(set, &format!("    DISPLAY 'NOT HERE' {procedure}")).unwrap_err();
            assert!(e.iter().any(|e| e.contains(why)), "{set} {procedure}: {e:?}");
        }
        assert_eq!(shown(lowered(set, "    COMPUTE N = 7.7 + 1 DISPLAY N")), "008\n", "{set}");
    }
}

/// UAR001 does not reach where an integer is required: COMP-1 and COMP-2 items "cannot be used where integer data items are
/// required unless explicitly allowed by the rules for a specific COBOL verb" (HRLHLHCLANU941). So PERFORM TIMES, GO TO
/// DEPENDING, SET UP BY of an index and of a pointer, DISPLAY UPON ARGUMENT-NUMBER, WRITE ADVANCING, the counts of EXEC
/// CICS, SET of a COMP-1 item UP BY and the integer arguments of functions (CHAR, the days of FORMATTED-DATE) refuse such an
/// item at every level, before anything runs. Other places outside arithmetic and comparisons (PERFORM VARYING, of such an
/// item or from it; the seconds of FORMATTED-TIME, which need not be whole) are not chosen by the point either: refused
/// by it by default, and at `unguaranteed` too.
#[test]
fn floating_items_where_an_integer_is_required_uar001_hrlhlhclanu941() {
    let data = format!("{UAR001_DATA}\n01 T.\n    05 E PIC X OCCURS 3 INDEXED BY X1.\n01 PT POINTER.");
    let integer = "not supported: G here, as a COMP-1 or COMP-2 item cannot be used where an integer is required (HRLHLHCLANU941)";
    let write = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    \
                 SELECT PR ASSIGN TO 'pr.txt'.\nDATA DIVISION.\nFILE SECTION.\nFD PR.\n01 L PIC X(4).\nWORKING-STORAGE SECTION.\n\
                 01 G COMP-1 VALUE 1.5.\nPROCEDURE DIVISION.\n    DISPLAY 'NOT HERE'. WRITE L AFTER ADVANCING G LINES.\n    STOP RUN.";
    let write: String = write.lines().map(|l| format!("       {l}\n")).collect();
    for levels in [&[][..], &["UAR001=unguaranteed"][..]] {
        for procedure in [
            "    DISPLAY 'NOT HERE'. PERFORM G TIMES DISPLAY 'X' END-PERFORM.",
            "    DISPLAY 'NOT HERE'. GO TO P1 DEPENDING ON G.\nP1.\n    DISPLAY 'P1'.",
            "    DISPLAY 'NOT HERE'. SET X1 UP BY G.",
            "    DISPLAY 'NOT HERE'. SET PT UP BY G.",
            "    DISPLAY 'NOT HERE'. DISPLAY G UPON ARGUMENT-NUMBER.",
            "    DISPLAY 'NOT HERE'. EXEC CICS DELAY INTERVAL(G) END-EXEC.",
            "    DISPLAY 'NOT HERE'. SET G UP BY 1.",
            "    DISPLAY 'NOT HERE'.\n    DISPLAY FUNCTION CHAR(G).",
            "    DISPLAY 'NOT HERE'.\n    DISPLAY FUNCTION FORMATTED-DATE('YYYYMMDD' G).",
        ] {
            let errors = lowered_under(levels, "", &data, procedure).unwrap_err();
            assert!(errors.iter().any(|e| e.contains(integer)), "{levels:?} {procedure}: {errors:?}");
        }
        let errors = lowered_source_under(levels, &write).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(integer)), "{levels:?} WRITE: {errors:?}");
    }
    let point = "not supported: G here, as it is not known how Micro Focus converts COMP-1 and COMP-2 (UAR001";
    let only = "not supported: G here, as it is not known how Micro Focus converts COMP-1 and COMP-2, and point UAR001 covers them \
                only in arithmetic expressions, arithmetic statements and comparisons";
    for procedure in [
        "    DISPLAY 'NOT HERE'.\n    PERFORM VARYING N FROM G BY 1 UNTIL N > 3 END-PERFORM.",
        "    DISPLAY 'NOT HERE'.\n    PERFORM VARYING G FROM 1 BY 1 UNTIL G > 3 END-PERFORM.",
        "    DISPLAY 'NOT HERE'.\n    DISPLAY FUNCTION FORMATTED-TIME('hhmmss' G).",
    ] {
        let errors = lowered_under(&[], "", &data, procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(point)), "{procedure}: {errors:?}");
        let errors = lowered_under(&["UAR001=unguaranteed"], "", &data, procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(only)), "{procedure}: {errors:?}");
    }
}

/// UAR001 for the receivers of ADD CORRESPONDING (HRLHLPDF603S005): a COMP-1 receiver is refused by default before anything
/// runs, and at `unguaranteed` gets the sum of the register, rounded to the nearest number (HRLHLHDPF60R), with the warning.
#[test]
fn floating_corresponding_receivers_uar001_hrlhlpdf603s005() {
    let data = "01 S.\n    05 C PIC 9V9 VALUE 1.5.\n01 R.\n    05 C COMP-1 VALUE 0.";
    let procedure = "    DISPLAY 'NOT HERE'.\n    ADD CORRESPONDING S TO R DISPLAY C OF R.\n    ADD CORRESPONDING S TO R DISPLAY C OF R.";
    let refused = "not supported: computing with C, as it is not known how Micro Focus converts COMP-1 and COMP-2 (UAR001";
    for levels in [&[][..], &["refuse"][..]] {
        let errors = lowered_under(levels, "", data, procedure).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with(refused)), "{levels:?}: {errors:?}");
    }
    let programs = lowered_under(&["UAR001=unguaranteed"], "", data, procedure).unwrap();
    assert!(programs[0].unspecified_notices.iter().any(|n| n.code == "UAR001"));
    assert_eq!(shown(Ok(programs)), "NOT HERE\n .15000000E 01\n .30000000E 01\n");
}

/// A parenthesized numeric item is an arithmetic expression (HRLHLPDF603), and a numeric operand compared with characters
/// "must be an integer data item or an integer literal" (HRLHLHPDF60C of ED 2.1-2.3 and VC 3.0-11.0, ja body HRLHLHDPF608
/// of ED 2.3, ijW50SIhwvZIpfrdytckiQ of VC 12.0). So `(N) = Z` is refused, with the page, while `N = Z` is compared.
#[test]
fn arithmetic_expression_compared_with_characters_refused_hrlhlhpdf60c() {
    let data = "01 N PIC 9(3) VALUE 12.\n01 Z PIC X(3) VALUE '012'.";
    let refusal = "an arithmetic expression cannot be compared with characters: a numeric operand compared with characters must be \
                   an integer data item or an integer literal (Micro Focus HRLHLHPDF60C; ANSI X3.23-1985 6.3.1.1.2; \
                   ISO/IEC FCD 1989:2001 8.8.4.1.1.4; IBM Enterprise COBOL 4.2 Language Reference, Table 24, p. 282)";
    for procedure in [
        "    IF (N) = Z DISPLAY 'EQ' END-IF",
        "    IF Z = (N + 1) DISPLAY 'EQ' END-IF",
        "    EVALUATE (N) WHEN Z DISPLAY 'EQ' END-EVALUATE",
    ] {
        refused(data, procedure, refusal);
    }
    check(data, "    IF N = Z DISPLAY 'EQ' END-IF", "EQ\n");
}

/// The places of arithmetic and DISPLAY of Micro Focus whose results no page tells, each a point of the registry of
/// behaviour no manual settles with no value to take (crates/cobaltite-rules/unspecified/arithmetic.toml, ledger T0361):
/// the program is refused when it is lowered, before anything runs, with the text the place had and the code, at the
/// default level and at the others. The pages searched, by code: UAR002 HRLHLHPDF402 (DISPLAY) and HRLHLHCLANU014F002 (numeric literals);
/// UAR003 GUID-01D331BD (COMP2) and 5-70 of the Reference Manual of ACUCOBOL-GT 8.1.3; UAR004
/// HRLHLPDF603S005 (Intermediate Results); UAR014 HRLHLHPDFA02 (MOVE); UAR015 HRLHLHCLANU014F004 (figurative constants); UAR006 HRCDRHCDIR8R (FP-ROUNDING); UAR007 HRCDRHCDIR1U (CHECKDIV).
#[test]
fn arithmetic_no_page_tells_is_refused_at_every_level_uar_hrlhlpdf603s005_hrcdrhcdir8r_hrcdrhcdir1u() {
    let cases = [
        ("", "", "    DISPLAY 1.5", "UAR002", "not supported: DISPLAY of a literal which is not only digits, as it is not known what is shown"),
        ("COMP2\"DECIMAL\" SIGN\"VAX\"", "01 S PIC S9V9 COMP-2 VALUE -1.5.", "    DISPLAY 'NOT HERE'", "UAR003", "has USAGE COMP-2 with COMP2\"DECIMAL\" and SIGN\"VAX\", whose signs no manual tells"),
        ("", "01 N PIC 9(4)V99.\n01 Y PIC 9V9 VALUE 1.5.", "    DISPLAY 'NOT HERE'\n    COMPUTE N = 2 ** Y", "UAR004", "not supported: an exponent which may not be an integer, as it is not known which digits the power has for Micro Focus"),
        ("FP-ROUNDING\"VSC2\"", "01 N PIC 999.\n01 R PIC 9.", "    DISPLAY 'NOT HERE'\n    DIVIDE 7.5E0 BY 2 GIVING N REMAINDER R", "UAR006", "not supported: REMAINDER with FP-ROUNDING and a floating-point literal, as the manual does not tell whether the remainder is rounded"),
        ("CHECKDIV\"ACOS\"", "01 N PIC 99 VALUE 0.\n01 Q PIC 99.", "    DISPLAY 'NOT HERE'\n    DIVIDE 5 BY N GIVING Q NOT ON SIZE ERROR DISPLAY 'OK' END-DIVIDE", "UAR007", "not supported: NOT ON SIZE ERROR without ON SIZE ERROR with CHECKDIV\"ACOS\", as its page does not tell whether division by zero is then a size error (HRCDRHCDIR1U)"),
        ("", "01 N PIC S9(3).", "    DISPLAY 'NOT HERE'\n    MOVE '-5' TO N", "UAR014", "not supported: moving '-5' to N, as no page tells whether digits with a sign or with spaces represent an integer (HRLHLHPDFA02)"),
        ("", "01 N PIC 9(3) COMP-3.", "    DISPLAY 'NOT HERE'\n    MOVE ALL '1' TO N", "UAR015", "not supported: MOVE ALL to N, as no page tells how many character positions a number has which is not of USAGE DISPLAY or NATIONAL (HRLHLHCLANU014F004)"),
    ];
    for (set, data, procedure, code, place) in cases {
        let point = cobaltite_rules::unspecified::registry().point(code).unwrap_or_else(|| panic!("{code}"));
        assert!(point.values.is_empty() && point.unguaranteed.is_none() && point.measured.is_empty(), "{code}");
        let named = format!("{place} ({code} {}, {}: ", point.name, point.class.name());
        for levels in [&[][..], &["unguaranteed"], &[&format!("{code}=unguaranteed")[..]][..], &["UAR=measured"]] {
            let errors = lowered_under(levels, set, data, procedure).map(|_| ()).unwrap_err();
            let error = errors.iter().find(|e| e.contains(&named)).unwrap_or_else(|| panic!("{code} {levels:?}: {errors:?}"));
            assert!(error.ends_with("; no level accepts it)"), "{code} {levels:?}: {error}");
            let unguaranteed = levels.iter().any(|l| l.ends_with("unguaranteed"));
            assert_eq!(error.contains("; unguaranteed was asked, but no choice is recorded;"), unguaranteed, "{code} {levels:?}: {error}");
            assert_eq!(error.contains("; measured was asked, but no source may be measured for MF;"), levels == ["UAR=measured"], "{code} {levels:?}: {error}");
        }
    }
}

/// The operands of B-AND, B-OR, B-XOR and B-NOT whose bits no page tells (HRLHLPDF603S002, UAR016 to UAR018) are refused
/// before the run at every level; a computed one is refused when it is below zero, which the case NUM-348 of
/// design/cases/move-arithmetic.tsv runs.
#[test]
fn bitwise_operands_no_page_tells_uar016_uar017_uar018_hrlhlpdf603s002() {
    let data = "01 N PIC XX COMP-5 VALUE 2.\n01 S PIC S9(4) COMP-5 VALUE 4.\n01 V PIC 9(3)V9 COMP-5 VALUE 4.\n01 Q PIC 9P COMP-5 VALUE 10.\n01 R PIC 9(9).";
    let cases = [
        ("UAR016", &["N B-AND S", "S B-OR N", "N B-XOR -1", "N B-AND - N", "B-NOT S"][..]),
        ("UAR017", &["B-NOT 3", "B-NOT (N + 1)", "N B-AND B-NOT (N B-OR N + 1)", "B-NOT (1 B-OR 2)", "B-NOT (N B-AND 70000)", "N B-OR 70000", "70000 B-XOR N", "N B-OR (1 B-OR 70000)"]),
        ("UAR018", &["N B-AND V", "N B-AND 1.5", "N B-OR N / 2", "N B-OR 2 ** (N - 1)", "B-NOT V", "N B-AND Q"]),
    ];
    for (code, expressions) in cases {
        let point = cobaltite_rules::unspecified::registry().point(code).unwrap_or_else(|| panic!("{code}"));
        assert!(point.values.is_empty() && point.unguaranteed.is_none() && point.measured.is_empty(), "{code}");
        for e in expressions {
            for levels in [&[][..], &["unguaranteed"], &["UAR=measured"]] {
                let errors = lowered_under(levels, "", data, &format!("    DISPLAY 'NOT HERE'\n    COMPUTE R = {e}")).map(|_| ()).unwrap_err();
                assert!(errors.iter().any(|x| x.contains(&format!(" ({code} ")) && x.ends_with("; no level accepts it)")), "{e} {levels:?}: {errors:?}");
            }
        }
    }
}

/// Only COMP-5 and COMP-X items and numeric literals are operands of the bitwise operators (HRLHLPDF603S002), and a unary operator
/// cannot follow another one (HRLHLPDF603S003). With ARITHMETIC"OSVS" the operators are refused.
#[test]
fn bitwise_operands_which_are_errors_hrlhlpdf603s002_hrlhlpdf603s003() {
    let data = "01 N PIC XX COMP-5 VALUE 2.\n01 D PIC 9(4).\n01 B PIC 9(4) COMP.\n01 P PIC 9(4) COMP-3.\n01 F COMP-1.\n01 G COMP-2.\n01 L PIC X(9) COMP-X.\n01 R PIC 9(9).";
    let error = |set: &str, e: &str| lowered_under(&["UAR001=unguaranteed"], set, data, &format!("    DISPLAY 'NOT HERE'\n    COMPUTE R = {e}")).map(|_| ()).unwrap_err();
    for (e, usage) in [("N B-AND D", "DISPLAY"), ("B B-OR N", "COMP"), ("N B-XOR P", "COMP-3"), ("B-NOT F", "COMP-1"), ("N B-EXOR G", "COMP-2"), ("N B-AND (D + 1)", "DISPLAY")] {
        let errors = error("", e);
        let expected = format!(", of USAGE {usage}, is an operand of a bitwise operator, which takes only COMP-5 and COMP-X items and numeric literals (HRLHLPDF603S002)");
        assert!(errors.iter().any(|x| x.contains(&expected)), "{e}: {errors:?}");
    }
    let errors = error("", "N B-AND FUNCTION MOD(N 2)");
    assert!(errors.iter().any(|x| x.contains(", a function, is an operand of a bitwise operator")), "{errors:?}");
    for e in ["B-NOT - N", "B-NOT B-NOT N", "- B-NOT N", "+ B-NOT N"] {
        let errors = error("", e);
        assert!(errors.iter().any(|x| x.contains("a unary operator cannot follow another one (HRLHLPDF603S003)")), "{e}: {errors:?}");
    }
    let errors = error("", "L B-AND 1");
    assert!(errors.iter().any(|x| x.contains("an item of 9 bytes, as an operand of a bitwise operator")), "{errors:?}");
    let errors = error("ARITHMETIC\"OSVS\"", "N B-AND 1");
    assert!(errors.iter().any(|x| x.contains("not supported: a bitwise operator with ARITHMETIC\"OSVS\"")), "{errors:?}");
}

/// UAR012 (arithmetic.toml): the ten functions whose accuracy or numbers no page tells with ARITHMETIC"MF" are refused by
/// default and at `measured`, before anything runs, by their names; RANDOM has its own words; at `unguaranteed` each gives
/// 39 digits with one warning naming `39-digits` (HRLHLHCLANU038, pzm1742953020927; HRLHLPDF603S005, zqh1742953045959).
/// MEAN, MEDIAN and MIDRANGE are defined by their pages (smh1742952184402, fzh1742952184503, alv1742952184588); the six
/// trigonometric functions are refused at every level, as their result is COMP-2 (HRLHLHCLANU038, pzm1742953020927).
/// E and PI are on their pages (xjn1742952182451, jaz1742952185536) and need no level.
#[test]
fn approximate_functions_uar012_hrlhlpdf603s005_hrlhlhpdf70f_hrlhlhpdf715() {
    let data = "01 N PIC 9V9(17).";
    // The ten functions whose accuracy or numbers no page tells: UAR012 refused by default and at measured, and at
    // unguaranteed one warning naming 39-digits.
    let untold = [
        ("ANNUITY", "(0.1 2)"), ("EXP", "(1)"), ("EXP10", "(0.5)"), ("LOG", "(2)"), ("LOG10", "(2)"),
        ("PRESENT-VALUE", "(0.1 1)"), ("SQRT", "(2)"), ("STANDARD-DEVIATION", "(1 2)"), ("VARIANCE", "(1 2)"),
    ];
    for (name, arguments) in untold {
        let procedure = format!("    DISPLAY 'NOT HERE'\n    COMPUTE N = FUNCTION {name}{arguments}");
        for levels in [&[][..], &["UAR012=refuse"], &["UAR012=measured"]] {
            let errors = lowered_under(levels, "", data, &procedure).map(|_| ()).unwrap_err();
            let expected = format!("not supported: {name}, as no page tells how many of its 39 digits are right for Micro Focus (UAR012 ");
            assert!(errors.iter().any(|e| e.starts_with(&expected)), "{levels:?}: {errors:?}");
        }
        for level in ["unguaranteed", "UAR012=unguaranteed"] {
            let programs = lowered_under(&[level], "", data, &procedure).unwrap();
            let notices: Vec<_> = programs[0].unspecified_notices.iter().filter(|n| n.code == "UAR012").collect();
            assert_eq!(notices.len(), 1, "{name}");
            assert_eq!(notices[0].value, "39-digits", "{name}");
            assert!(notices[0].text.contains("39-digits"), "{name}: {}", notices[0].text);
        }
    }
    // RANDOM has its own words, and its own warning at unguaranteed.
    let random = "    DISPLAY 'NOT HERE'\n    COMPUTE N = FUNCTION RANDOM(1)";
    for levels in [&[][..], &["UAR012=refuse"], &["UAR012=measured"]] {
        let errors = lowered_under(levels, "", data, random).map(|_| ()).unwrap_err();
        let expected = "not supported: RANDOM, as no page tells which numbers it gives for Micro Focus (UAR012 ";
        assert!(errors.iter().any(|e| e.starts_with(expected)), "{levels:?}: {errors:?}");
    }
    let programs = lowered_under(&["UAR012=unguaranteed"], "", data, "    COMPUTE N = FUNCTION RANDOM DISPLAY N").unwrap();
    let notices: Vec<_> = programs[0].unspecified_notices.iter().filter(|n| n.code == "UAR012").collect();
    assert_eq!((notices.len(), notices[0].value.as_str()), (1, "39-digits"));
    assert!(notices[0].text.contains("39-digits"));
    // The six trigonometric functions are refused at every level: their result is COMP-2 (pzm1742953020927, HRLHLHCLANU038).
    for (name, arguments) in [("ACOS", "(1)"), ("ASIN", "(1)"), ("ATAN", "(1)"), ("COS", "(1)"), ("SIN", "(1)"), ("TAN", "(1)")] {
        let procedure = format!("    DISPLAY 'NOT HERE'\n    COMPUTE N = FUNCTION {name}{arguments}");
        let expected = format!("not supported: {name}, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet");
        for levels in [&[][..], &["refuse"][..], &["UAR012=measured"][..], &["unguaranteed"][..], &["UAR012=unguaranteed"][..]] {
            let errors = lowered_under(levels, "", data, &procedure).map(|_| ()).unwrap_err();
            assert_eq!(errors, [expected.clone()], "{levels:?}: {errors:?}");
        }
    }
    // MEAN, MEDIAN and MIDRANGE are settled by their pages (smh1742952184402, fzh1742952184503, alv1742952184588).
    for (name, arguments) in [("MEAN", "(1 2)"), ("MEDIAN", "(1 2)"), ("MIDRANGE", "(1 2)")] {
        let procedure = format!("    COMPUTE N = FUNCTION {name}{arguments} DISPLAY N");
        for level in [&[][..], &["UAR012=unguaranteed"][..]] {
            let programs = lowered_under(level, "", data, &procedure).unwrap();
            assert!(programs[0].unspecified_notices.iter().all(|n| n.code != "UAR012"), "{name} {level:?}");
        }
    }
    let root = "    COMPUTE N = FUNCTION SQRT(2) DISPLAY N\n    COMPUTE N = FUNCTION MEAN(1 2) DISPLAY N";
    assert_eq!(shown(lowered_under(&["UAR012=unguaranteed"], "", data, root)), "141421356237309504\n150000000000000000\n");
    // E and PI are not points: their pages give the number (xjn1742952182451, jaz1742952185536).
    let programs = lowered_under(&[], "", data, "    COMPUTE N = FUNCTION PI DISPLAY N\n    COMPUTE N = FUNCTION E DISPLAY N").unwrap();
    assert!(programs[0].unspecified_notices.iter().all(|n| n.code != "UAR012"));
    assert_eq!(shown(Ok(programs)), "314159265358979323\n271828182845904523\n");
    // With ARITHMETIC"VSC2" or "OSVS" the precision is not Forty: no UAR012 decision, no trig refusal and no 39-digit
    // cut; such functions meet the refusal of floating point in an expression with the ARITHMETIC of the mainframe, as before.
    for options in ["ARITHMETIC\"VSC2\"", "ARITHMETIC\"OSVS\""] {
        for call in ["MEAN(1 2 4)", "SQRT(2)", "SIN(1)"] {
            let procedure = format!("    COMPUTE N = FUNCTION {call} DISPLAY N");
            for levels in [&[][..], &["UAR012=unguaranteed"][..]] {
                let errors = lowered_under(levels, options, data, &procedure).map(|_| ()).unwrap_err();
                assert!(errors.iter().any(|e| e.contains("floating point in an expression with the ARITHMETIC of the mainframe")), "{options} {call} {levels:?}: {errors:?}");
                assert!(errors.iter().all(|e| !e.contains("UAR012") && !e.contains("39 digits") && !e.contains("COMP-2 (pzm")), "{options} {call} {levels:?}: {errors:?}");
            }
        }
    }
}

/// Exact numeric functions whose result has more than 39 digits are not changed in this slice: the representation page
/// reaches every integer and numeric function (HRLHLHCLANU038, pzm1742953020927), but no page tells the cut or a size
/// error above 39 digits. FUNCTION SUM of eleven 38-digit items divided by 11 keeps the 38 nines.
#[test]
fn exact_functions_over_39_digits_are_unchanged() {
    let data = "01 T.\n    05 V PIC 9(38) OCCURS 11.\n01 N PIC 9(38).\n01 I PIC 99.";
    let procedure = concat!(
        "    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 11\n",
        "        MOVE ALL \"9\" TO V(I)\n",
        "    END-PERFORM\n",
        "    COMPUTE N = FUNCTION SUM(V(ALL)) / 11\n",
        "    DISPLAY N",
    );
    for levels in [&[][..], &["UAR012=unguaranteed"][..]] {
        let programs = lowered_under(levels, "", data, procedure).unwrap();
        assert!(programs[0].unspecified_notices.iter().all(|n| n.code != "UAR012"), "{levels:?}");
        assert_eq!(shown(Ok(programs)), format!("{}\n", "9".repeat(38)), "{levels:?}");
    }
}

/// The representation of an integer or numeric function with ARITHMETIC"MF" is PIC SV9(39)ES9(4), computed in the
/// register of 40 digits and cut at the 39th digit, not rounded (HRLHLHCLANU038, pzm1742953020927; HRLHLPDF603S005,
/// zqh1742953045959). MEAN, MEDIAN and MIDRANGE are settled by their pages (smh1742952184402, fzh1742952184503,
/// alv1742952184588). The predicates of positions and of IBM and GnuCOBOL are not narrowed (HRLHLHCLANU045F005).
#[test]
fn mean_median_midrange_39_digits_pzm1742953020927_hrlhlhclanu038() {
    let data = "01 E PIC -(5)9.9(4).\n01 N PIC 9V9(4).\n01 K PIC 9.\n01 A PIC X(4) VALUE \"ABCD\".";
    let procedure = concat!(
        "    COMPUTE E ROUNDED = FUNCTION MEAN(1 2)\n    DISPLAY E\n",
        "    COMPUTE E ROUNDED = FUNCTION MEDIAN(5 1 3)\n    DISPLAY E\n",
        "    COMPUTE E ROUNDED = FUNCTION MEDIAN(1 10 2 5)\n    DISPLAY E\n",
        "    COMPUTE E ROUNDED = FUNCTION MIDRANGE(1 9 2)\n    DISPLAY E\n",
        "    COMPUTE E ROUNDED = FUNCTION MEAN(1 2 4)\n    DISPLAY E\n",
        "    COMPUTE N = (1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38\n    DISPLAY N\n",
        "    COMPUTE K = FUNCTION MEAN(1 2 5) * 3\n    DISPLAY K\n",
        "    COMPUTE K ROUNDED = FUNCTION MEAN(1 2 5) * 3\n    DISPLAY K\n",
        "    DISPLAY A(FUNCTION MEAN(1 2):1)",
    );
    let expected = "     1.5000\n     3.0000\n     3.5000\n     5.0000\n     2.3333\n01000\n7\n8\nB\n";
    for levels in [&[][..], &["UAR012=unguaranteed"][..]] {
        let programs = lowered_under(levels, "", data, procedure).unwrap();
        assert!(programs[0].unspecified_notices.iter().all(|n| n.code != "UAR012"), "{levels:?}");
        assert_eq!(shown(Ok(programs)), expected, "{levels:?}");
    }
}

/// `source` in free format, lowered with the levels of `--unspecified` in `levels`.
fn lowered_free_under(levels: &[&str], source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    tell_four_bytes(&mut rules);
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// Each PERFORM stays on the stack until the end of its range is reached as the innermost one, also where it is executed
/// again within itself or after a GO TO out of it (HRLHLHPDFB01, HRLHLHDRMF01U919; run.performs-left). The rows of
/// design/cases/control-flow.tsv have the same for compiled programs and Java.
#[test]
fn performs_stay_active_hrlhlhpdfb01() {
    let run = |procedure: &str| shown(Ok(lowered_source(&fixed("", "01 I PIC 9(2) VALUE 0.\n01 J PIC 9(2) VALUE 0.", procedure)).unwrap()));
    assert_eq!(run("M.\n    PERFORM P\n    DISPLAY 'BACK'\n    STOP RUN.\nP.\n    ADD 1 TO I\n    DISPLAY 'A' I\n    IF I < 3 PERFORM P END-IF\n    DISPLAY 'B' I.\nQ.\n    DISPLAY 'Q'."), "A01\nA02\nA03\nB03\nB03\nB03\nBACK\n");
    // Left by GO TO, performed again, and then fallen into: the first one comes back.
    let left = "M.\n    ADD 1 TO I\n    PERFORM P\n    DISPLAY 'M'\n    IF I = 2 GO TO P END-IF\n    STOP RUN.\nP.\n    DISPLAY 'P'\n    IF I = 1 GO TO M END-IF.\nQ.\n    DISPLAY 'Q'\n    STOP RUN.";
    assert_eq!(run(left), "P\nP\nM\nP\nM\nP\nQ\n");
}

/// The run-time error 154, "PERFORM nested too deeply", "usually results if you have used GO TO to jump out of the range of a
/// PERFORM" (emrunt of Server Express 2.0).
#[test]
fn performs_left_without_end_error_154() {
    let source = fixed("", "01 I PIC 9 VALUE 0.", "M.\n    PERFORM P\n    STOP RUN.\nP.\n    GO TO M.");
    let text = shown(lowered_source(&source));
    assert!(text.starts_with("PERFORM nested too deeply: 10000000 of them have not come back") && text.ends_with("(error 154)"), "{text}");
}

/// The examples, the messages and the setting of docs/using/control-flow.md, the same in the three languages (HRLHLHPDFB01,
/// HRLHLHPDF60Q, HRLHLHPDF40R).
#[test]
fn examples_of_the_user_guide_on_control_flow_hrlhlhpdfb01_hrlhlhpdf60q_hrlhlhpdf40r() {
    let pages = [
        include_str!("../../../docs/using/control-flow.md"),
        include_str!("../../../docs/zh/using/control-flow.md"),
        include_str!("../../../docs/ja/using/control-flow.md"),
    ]
    .map(|p| p.replace("\r\n", "\n"));
    let examples = |page: &str| -> Vec<String> { page.split("```cobol\n").skip(1).map(|b| b.split("```").next().unwrap().to_string()).collect() };
    let english = examples(&pages[0]);
    assert!(pages.iter().all(|p| examples(p) == english));
    assert_eq!(english.len(), 6);
    let shows: Vec<String> = english[..4].iter().map(|e| shown(lowered_source(e))).collect();
    assert_eq!(shows, ["OK\nCHECKED\nBACK\n", "BACK\n", "O\nN\n", "O\nBACK\n"]);
    // The program which IBM refuses is RECURSIVE: Micro Focus takes RECURSIVE only with a LOCAL-STORAGE SECTION
    // (HRLHLHPDF306); the program with GO TO ... DEPENDING ON and W in LOCAL-STORAGE runs (CTL-442).
    let errors = lowered_source(&english[4]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("R is RECURSIVE without a LOCAL-STORAGE SECTION")), "{errors:?}");
    assert_eq!(shown(lowered_source(&english[5])), "P2\n");
    // The two conditions with what they mean, for each digit.
    for (written, means) in [("A = 9 OR NOT >= 5 OR 3", "A = 9 OR NOT (A >= 5) OR A >= 3"), ("A NOT >= 5 OR 3", "NOT (A >= 5) OR A >= 3"), ("A = 9 OR NOT EXCEEDS 4 OR 3", "A = 9 OR NOT (A > 4) OR A > 3"), ("A = 9 OR NOT > 5 OR 3", "A = 9 OR NOT (A > 5) OR NOT (A > 3)")] {
        assert!(pages.iter().all(|p| p.contains(&format!("| `{written}` | `{means}` |"))), "{written}");
        let of = |condition: &str| shown(lowered_source(&fixed("", "01 A PIC 9.", &format!("    PERFORM VARYING A FROM 0 BY 1 UNTIL A = 9\n    IF {condition}\n    DISPLAY A\n    END-IF\n    END-PERFORM"))));
        assert_eq!(of(written), of(means));
    }
    // The start of each message, whose tests are those beside this one.
    for message in [
        "`PERFORM nested too deeply: 10000000 of them have not come back; …`",
        "`not supported: SET of a condition-name of …, which has BLANK WHEN ZERO, with the numeric literal 0 (UDT061 …`",
        "`not supported: a class condition for …, a group which has the length 0 (UDT060 …`",
        "`PERFORM or CALL nested too deeply: …`",
        "--unspecified UDT061=unguaranteed",
        "rules = { UDT061 = \"unguaranteed\" }",
        "`N cannot have this class condition`",
        "`not supported: … tested for the class NUMERIC, with a value which its PICTURE cannot have (UDT068 …`",
        "`--unspecified UDT068=unguaranteed`",
        "`not supported: a class condition for the function which is the subject of this WHEN`",
        "`YES has no FALSE phrase in its VALUE clause, and cannot be set to FALSE`",
        // Those of Java are in the tests of PERFORM-TYPE of cobaltite-java.
        "`not supported in Java: a PERFORM which comes back after the one it was executed in, with PERFORM-TYPE other than \"MF\"`",
        "`not supported in Java yet: PERFORM-TYPE other than \"MF\" in a program with …`",
        // That of IBM: the statement is refused in a program with RECURSIVE and in a method (Enterprise COBOL 6.4 Language Reference, p. 317).
        "`not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF`",
    ] {
        assert!(pages.iter().all(|p| p.contains(message)), "{message}");
    }
    // The table of what changed: what each program gives now. The other dialects and the refusals are in the tests of the rules.
    let results = |row: &str, result: &str| assert!(pages.iter().all(|p| p.lines().any(|l| l.contains(row) && l.contains(result))), "{row} {result}");
    let now = |data: &str, procedure: &str| shown(lowered_source(&fixed("", data, procedure)));
    let three = "M.\n    PERFORM P\n    STOP RUN.\nP.\n    ADD 1 TO I\n    IF I < 3 PERFORM P END-IF\n    DISPLAY 'B'.\nQ.\n    DISPLAY 'Q'.";
    assert_eq!(now("01 I PIC 9 VALUE 0.", three), "B\nB\nB\n");
    let left = "M.\n    ADD 1 TO I\n    PERFORM P\n    DISPLAY 'M' I\n    IF I = 2 ADD 1 TO I GO TO P END-IF\n    STOP RUN.\nP.\n    IF I = 1 GO TO M END-IF.\nQ.\n    DISPLAY 'Q'.";
    assert_eq!(now("01 I PIC 9 VALUE 0.", left), "M2\nM3\n");
    results("10,000,000", "154");
    for (condition, row) in [
        ("A = 9 OR NOT >= 5 OR 3", "`IF A = 9 OR NOT >= 5 OR 3`"),
        ("A NOT >= 5 OR 3", "`IF A NOT >= 5 OR 3`"),
        ("A = 9 OR NOT EXCEEDS 4 OR 3", "`IF A = 9 OR NOT EXCEEDS 4 OR 3`"),
        ("A = 9 OR NOT EQUALS 5 OR 5", "`NOT EQUALS 5 OR 5`"),
        ("A = 9 OR NOT UNEQUAL TO 7 OR 3", "`NOT UNEQUAL TO 7 OR 3`"),
        ("A = 9 OR NOT <> 7 OR 3", "`NOT <> 7 OR 3`"),
    ] {
        results(row, "MF, IBM");
        assert_eq!(now("01 A PIC 9 VALUE 5.", &format!("    IF {condition} DISPLAY 'T' ELSE DISPLAY 'F' END-IF")), "T\n", "{condition}");
    }
    let items = "01 X PIC X(3) JUSTIFIED.\n   88 XA VALUE \"A\".\n01 E PIC ZZ9.\n   88 E7 VALUE \"7\".\n   88 EZ VALUE ZERO.\n   88 EF VALUE 5 FALSE ZERO.";
    assert_eq!(now(items, "    SET EZ TO TRUE\n    DISPLAY '[' E ']'\n    IF EZ DISPLAY 'T' END-IF\n    SET EF TO TRUE\n    SET EF TO FALSE\n    DISPLAY '[' E ']'"), "[000]\nT\n[000]\n");
    results("`SET EZ TO TRUE`", "| `[000]`");
    results("`SET EF TO FALSE`", "| `[000]`");
    for (set, item, result) in [("SET XA TO TRUE", "X", "[A  ]"), ("SET E7 TO TRUE", "E", "[7  ]")] {
        assert_eq!(now(items, &format!("    {set}\n    DISPLAY '[' {item} ']'")), format!("{result}\n"));
        results(&format!("`{set}`"), &format!("| `{result}` |"));
    }
    assert_eq!(now(items, "    MOVE \"A\" TO X\n    DISPLAY '[' X ']'"), "[  A]\n");
    results("`SET E0 TO TRUE`", "`UDT061`");
    results("`IF G ALPHABETIC`", "`UDT060`");
    results("`$SET OLDNEXTSENTENCE`", "`CONTINUE`");
    let next = "    IF I = 0 NEXT SENTENCE END-IF DISPLAY 'A'.\n$SET OLDNEXTSENTENCE\n    IF I = 0 NEXT SENTENCE END-IF DISPLAY 'B'.";
    let next = fixed("", "01 I PIC 9 VALUE 0.", next).replace("       $SET", "$SET");
    assert_eq!(shown(lowered_source(&next)), "B\n");
    // Class conditions and SET TO FALSE: what is refused before the program runs, and what runs.
    let special = |data: &str, procedure: &str| fixed("", data, procedure).replace("       DATA DIVISION.", "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES.\n           CLASS HEX IS '0' THRU '9' 'A' THRU 'F'.\n       DATA DIVISION.");
    for (row, data, condition) in [("`IF N NUMERIC`", "01 N PIC A(2) VALUE 'AB'.", "N NUMERIC"), ("`IF N IS HEX`", "01 N PIC 9(2) VALUE 12.", "N IS HEX")] {
        results(row, "HRLHLHPDF60H");
        let errors = lowered_source(&special(data, &format!("    IF {condition} DISPLAY 'T' END-IF"))).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("N cannot have this class condition")), "{condition}: {errors:?}");
    }
    assert_eq!(now("01 N PIC A(2) VALUE 'AB'.", "    IF N(1:2) NUMERIC DISPLAY 'T' ELSE DISPLAY 'F' END-IF"), "F\n");
    results("`IF B NUMERIC`", "`UDT068`");
    assert_eq!(now("01 B PIC 9(4) COMP-5 VALUE 9999.", "    IF B NUMERIC DISPLAY 'T' ELSE DISPLAY 'F' END-IF"), "T\n");
    results("`WHEN NUMERIC`", "`EVALUATE`");
    for (value, when) in [("12", "NUMERIC"), ("1A", "NOT ALPHABETIC"), ("1A", "IS HEX")] {
        let source = special(&format!("01 X PIC X(2) VALUE '{value}'."), &format!("    EVALUATE X\n    WHEN {when} DISPLAY 'T'\n    WHEN OTHER DISPLAY 'F'\n    END-EVALUATE"));
        assert_eq!(shown(lowered_source(&source)), "T\n", "{when}");
    }
    // The remedy for a function, and the classes which are not executed, as after IF (HRLHLHDBCS0ZU903).
    let when = |subject: &str, class: &str| fixed("", "01 X PIC X(4) VALUE '12'.\n01 Y PIC X(2).", &format!("    MOVE FUNCTION TRIM(X) TO Y\n    EVALUATE {subject}\n    WHEN {class} DISPLAY 'T'\n    WHEN OTHER DISPLAY 'F'\n    END-EVALUATE"));
    assert_eq!(shown(lowered_source(&when("Y", "NUMERIC"))), "T\n");
    for (subject, class, text) in [
        ("FUNCTION TRIM(X)", "NUMERIC", "not supported: a class condition for the function which is the subject of this WHEN"),
        ("X", "DBCS", "not supported: DBCS"),
        ("X", "NOT KANJI", "not supported: NOT KANJI"),
        ("X", "JAPANESE", "not supported: JAPANESE"),
    ] {
        let errors = lowered_source(&when(subject, class)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(text)), "{subject} {class}: {errors:?}");
    }
    // An item with the name of such a class, which is reserved (HRLHLHARES01U005); for IBM the control cases CTL-281 and CTL-282.
    results("`WHEN KANJI`", "HRLHLHARES01U005");
    results("`WHEN KANJI`", "| MF, IBM |");
    results("`WHEN JAPANESE`", "HRLHLHARES01U005");
    for name in ["KANJI", "DBCS", "JAPANESE"] {
        let source = |item: &str| fixed("", &format!("01 X PIC X VALUE 'Y'.\n01 {item} PIC X VALUE 'Y'."), &format!("    EVALUATE X\n    WHEN {item} DISPLAY 'T'\n    WHEN OTHER DISPLAY 'F'\n    END-EVALUATE"));
        let errors = lowered_source(&source(name)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(&format!("not supported: {name}"))), "{name}: {errors:?}");
        assert_eq!(shown(lowered_source(&source(&format!("{name}-1")))), "T\n", "{name}");
    }
    results("`SET YES TO FALSE`", "| `N` |");
    let flag = |phrase: &str| fixed("", &format!("01 F PIC X VALUE \"Y\".\n   88 YES VALUE \"Y\"{phrase}."), "    SET YES TO FALSE\n    DISPLAY F");
    assert_eq!(shown(lowered_source(&flag(" FALSE \"N\""))), "N\n");
    let errors = lowered_source(&flag("")).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("YES has no FALSE phrase in its VALUE clause, and cannot be set to FALSE")), "{errors:?}");
    // The remedies: the length tested first, and MOVE 0.
    let empty = fixed("", "01 N PIC 9 VALUE 0.\n01 G.\n   05 T PIC X OCCURS 0 TO 5 DEPENDING ON N.", "    IF N > 0 AND G ALPHABETIC DISPLAY 'T' ELSE DISPLAY 'F' END-IF");
    assert_eq!(shown(lowered_source(&empty)), "F\n");
    let moved = fixed("", "01 E PIC ZZ9 BLANK WHEN ZERO.\n   88 C VALUE 0.", "    MOVE 0 TO E\n    DISPLAY '[' E ']'");
    assert_eq!(shown(lowered_source(&moved)), "[   ]\n");
}

/// The point UDT060: a class condition of a group of length 0 is refused at every level, where the program comes to it, as
/// HRLHLHPDF60H and HRCDRHCDIR7G contradict each other; with a length it is tested.
#[test]
fn class_of_an_empty_group_udt060() {
    let data = "01 N PIC 9 VALUE 0.\n01 G.\n   05 T PIC X OCCURS 0 TO 5 DEPENDING ON N.";
    for level in ["refuse", "measured", "unguaranteed"] {
        for set in ["", "ZEROLENGTHFALSE"] {
            for condition in ["G ALPHABETIC", "G NOT NUMERIC"] {
                let source = |n: u8| fixed(set, data, &format!("    MOVE {n} TO N\n    DISPLAY 'BEFORE'\n    IF {condition} DISPLAY 'T' ELSE DISPLAY 'F' END-IF"));
                let text = shown(lowered_policy(&source(0), &[&format!("UDT060={level}")]));
                assert!(text.starts_with("BEFORE\nnot supported: a class condition for G, a group which has the length 0 (UDT060 "), "{level} {set} {condition}: {text}");
                assert!(!shown(lowered_policy(&source(2), &[&format!("UDT060={level}")])).contains("UDT060"), "{level} {set} {condition}");
            }
        }
    }
}

/// The point UDT068: NUMERIC of a binary item (HRLHLHPDF60H names COMP, COMP-X and COMP-5) is refused where the program comes to it
/// with a value which the PICTURE cannot have. With the others the item is numeric at every level.
#[test]
fn numeric_class_of_binary_udt068() {
    let test = "    DISPLAY 'BEFORE'\n    IF B NUMERIC DISPLAY 'T' ELSE DISPLAY 'F' END-IF";
    for (item, within, beyond) in [("PIC S9(4) COMP-5", "-9999", "20000"), ("PIC S9(4) COMP-5", "9999", "-10000"), ("PIC 9(2) COMP-X", "99", "100"), ("PIC 9(2)V9 COMP-5", "99.9", "100")] {
        let source = |value: &str| fixed("NOTRUNC", &format!("01 B {item}."), &format!("    COMPUTE B = {value}\n{test}"));
        for level in ["refuse", "measured"] {
            let policy = [&*format!("UDT068={level}")];
            let text = shown(lowered_policy(&source(beyond), &policy));
            assert!(text.starts_with("BEFORE\nnot supported: B tested for the class NUMERIC, with a value which its PICTURE cannot have (UDT068 "), "{level} {item} {beyond}: {text}");
            assert_eq!(shown(lowered_policy(&source(within), &policy)), "BEFORE\nT\n", "{item} {within}");
        }
        let programs = lowered_policy(&source(beyond), &["UDT068=unguaranteed"]).unwrap();
        assert_eq!(noticed(&programs), ["UDT068"]);
        assert_eq!(shown(Ok(programs)), "BEFORE\nT\n", "{item} {beyond}");
    }
}

/// The point UDT061: SET TO TRUE with the numeric literal 0 for an item with BLANK WHEN ZERO, "as if moved" and "independent
/// of any BLANK WHEN ZERO" (HRLHLHPDF40R). Not for other literals, nor for items without the clause.
#[test]
fn set_zero_with_blank_when_zero_udt061() {
    let source = |clause: &str, value: &str| fixed("", &format!("01 E PIC ZZ9{clause}.\n   88 C VALUE {value}."), "    DISPLAY 'BEFORE'\n    SET C TO TRUE\n    DISPLAY '[' E ']'");
    let blank = source(" BLANK WHEN ZERO", "0");
    for level in ["refuse", "measured"] {
        let errors = lowered_policy(&blank, &[&format!("UDT061={level}")]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: SET of a condition-name of E, which has BLANK WHEN ZERO, with the numeric literal 0 (UDT061 ")), "{level}: {errors:?}");
    }
    let programs = lowered_policy(&blank, &["UDT061=unguaranteed"]).unwrap();
    assert_eq!(noticed(&programs), ["UDT061"]);
    assert_eq!(shown(Ok(programs)), "BEFORE\n[   ]\n");
    assert_eq!(shown(lowered_source(&source(" BLANK WHEN ZERO", "5"))), "BEFORE\n[  5]\n");
    assert_eq!(shown(lowered_source(&source("", "0"))), "BEFORE\n[  0]\n");
    // TO FALSE places the literal of the FALSE phrase as TO TRUE does that of VALUE (HRLHLHPDFC03).
    let to_false = blank.replace("VALUE 0.", "VALUE 5 FALSE 0.").replace("SET C TO TRUE", "SET C TO FALSE");
    for level in ["refuse", "measured"] {
        let errors = lowered_policy(&to_false, &[&format!("UDT061={level}")]).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.starts_with("not supported: SET of a condition-name of E, which has BLANK WHEN ZERO, with the numeric literal 0 (UDT061 ")), "{level}: {errors:?}");
    }
    let programs = lowered_policy(&to_false, &["UDT061=unguaranteed"]).unwrap();
    assert_eq!(noticed(&programs), ["UDT061"]);
    assert_eq!(shown(Ok(programs)), "BEFORE\n[   ]\n");
}

/// [MF] An undefined name which is one of the eight words that 9.0 reserves and 2.3 Update 2 does not says so, with
/// the remedies of ppu1743704978514 (design/mf-9-names.md, text 2): DISPLAY JSON, END-JSON, DECLARE and POINTER-32,
/// MOVE X TO JSON, FREE JSON, JSON OF G, and X OF JSON without a hint (RAD-109 to RAD-115, RAD-118, RAD-138, RAD-139).
#[test]
fn undefined_names_reserved_newly_in_9_ppu1743704978514_hrlhlhares01u005() {
    let hint = |word: &str, title: &str| format!(
        "{word} is not defined: {word} is a reserved word of {title}. Give it another name, or declare it and put $SET REMOVE\"{word}\" or $SET MFLEVEL\"18\" at the start of the source (ppu1743704978514)."
    );
    let title9 = "Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22)";
    let errors = |data: &str, procedure: &str, syntax: &str| lowered_at(&fixed("", data, procedure), syntax).map(|_| ()).unwrap_err();
    // RAD-109 to RAD-112: the four words which reach an undefined-name issue at 9.0.
    for word in ["JSON", "END-JSON", "DECLARE", "POINTER-32"] {
        assert_eq!(errors("01 X PIC X(4).", &format!("DISPLAY {word}."), "MF:VC-9.0"), [hint(word, title9)], "{word}");
    }
    // RAD-113: MOVE X TO JSON and FREE JSON.
    for procedure in ["MOVE X TO JSON.", "FREE JSON."] {
        assert_eq!(errors("01 X PIC X(4).", procedure, "MF:VC-9.0"), [hint("JSON", title9)], "{procedure}");
    }
    // RAD-138: JSON OF G has the hint on the qualified name of the analysis and on the bare name of the lowering.
    let suffix = format!("JSON is a reserved word of {title9}. Give it another name, or declare it and put $SET REMOVE\"JSON\" or $SET MFLEVEL\"18\" at the start of the source (ppu1743704978514).");
    assert_eq!(errors("01 G PIC X(4).", "DISPLAY JSON OF G.", "MF:VC-9.0"), [format!("JSON OF G is not defined: {suffix}"), hint("JSON", title9)]);
    // RAD-139: X OF JSON has X undefined, and JSON as a qualifier gives no hint.
    assert_eq!(errors("", "DISPLAY X OF JSON.", "MF:VC-9.0"), ["X OF JSON is not defined", "X is not defined"]);
    // RAD-114: 2.3 Update 2, IBM:6.4 and GC have the plain message, without the hint.
    assert_eq!(errors("01 X PIC X(4).", "DISPLAY JSON.", "MF:VC-2.3-U2"), ["JSON is not defined"]);
    for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
        assert_eq!(refused_by(dialect, &fixed("", "01 X PIC X(4).", "DISPLAY JSON.")), ["JSON is not defined"], "{dialect:?}");
    }
    // RAD-115: REMOVE"JSON" or MFLEVEL"18" without a declaration leaves the plain message.
    for options in ["REMOVE\"JSON\"", "MFLEVEL\"18\""] {
        let e = lowered_at(&fixed(options, "01 X PIC X(4).", "DISPLAY JSON."), "MF:VC-9.0").map(|_| ()).unwrap_err();
        assert_eq!(e, ["JSON is not defined"], "{options}");
    }
    // RAD-118: the hint comes only where the table of the version reserves the word, with the title of that version.
    let json_titles = [
        ("MF:VC-2.3-U2", None),
        ("MF:LEVEL-18", None),
        ("MF:VC-3.0", Some("Micro Focus Visual COBOL and Enterprise Developer 3.0 (MFLEVEL 19)")),
        ("MF:VC-5.0", Some("Micro Focus Visual COBOL and Enterprise Developer 5.0 (MFLEVEL 20)")),
        ("MF:VC-6.0", Some("Micro Focus Visual COBOL and Enterprise Developer 6.0 (MFLEVEL 21)")),
        ("MF:VC-8.0", Some("Micro Focus Visual COBOL and Enterprise Developer 8.0 (MFLEVEL 22)")),
        ("MF:VC-9.0", Some(title9)),
        ("MF:LEVEL-22", Some(title9)),
        ("MF:VC-10.0", Some("Micro Focus Visual COBOL and Enterprise Developer 10.0 (MFLEVEL 23)")),
        ("MF:VC-12.0", Some("Micro Focus Visual COBOL and Enterprise Developer 12.0 (MFLEVEL 24)")),
        ("MF", Some("Micro Focus Visual COBOL and Enterprise Developer 12.0 (MFLEVEL 24)")),
    ];
    for (syntax, title) in json_titles {
        let expected = title.map_or_else(|| "JSON is not defined".to_string(), |t| hint("JSON", t));
        assert_eq!(errors("01 X PIC X(4).", "DISPLAY JSON.", syntax), [expected], "{syntax}");
    }
    // DECLARE is reserved from 6.0 on, POINTER-32 from 8.0 on.
    assert_eq!(errors("01 X PIC X(4).", "DISPLAY DECLARE.", "MF:VC-5.0"), ["DECLARE is not defined"]);
    assert_eq!(errors("01 X PIC X(4).", "DISPLAY DECLARE.", "MF:VC-6.0"), [hint("DECLARE", "Micro Focus Visual COBOL and Enterprise Developer 6.0 (MFLEVEL 21)")]);
    assert_eq!(errors("01 X PIC X(4).", "DISPLAY POINTER-32.", "MF:VC-7.0"), ["POINTER-32 is not defined"]);
    assert_eq!(errors("01 X PIC X(4).", "DISPLAY POINTER-32.", "MF:VC-8.0"), [hint("POINTER-32", "Micro Focus Visual COBOL and Enterprise Developer 8.0 (MFLEVEL 22)")]);
    // JSON-CODE and JSON-STATUS are registers: no hint, and they run (RAD-108, RAD-118).
    assert_eq!(shown(lowered_at(&fixed("", "", "DISPLAY JSON-CODE \" \" JSON-STATUS"), "MF:VC-9.0")), "+000000000 +000000000\n");
}

/// [MF] `MOVE FREE TO X` and `ADD FREE TO X` at 9.0 read `FREE TO X` as a FREE statement, so TO is the undefined
/// name of its operand: the message names FREE and the verb before it, and the boundary programs keep their messages
/// (design/mf-9-names.md, text 3; ppu1743704978514; RAD-115 to RAD-117, RAD-147 to RAD-149).
#[test]
fn free_after_a_bare_verb_names_free_ppu1743704978514() {
    // As `--dialect MF:VC-9.0` parses it: the directive `REMOVE"FREE"` and the declared name FREE take FREE out of the
    // grammar of the 9.0 FREE statement, which the parser decides by the dialect and the names.
    let lowered_mf9 = |source: &str, syntax: &str| -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, dialect: cobaltite_parser::Dialect::from_name(syntax), ..Default::default() }).unwrap();
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
        tell_four_bytes(&mut rules);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
        cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
    };
    let title9 = "Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22)";
    let free_hint = |verb: &str| format!(
        "TO is not defined: FREE is a reserved word of {title9} and starts a FREE statement, so {verb} has no operand. To use FREE as a name, give it another name, or declare FREE and put $SET REMOVE\"FREE\" at the start of the source (ppu1743704978514)."
    );
    let errors = |source: &str, syntax: &str| lowered_at(source, syntax).map(|_| ()).unwrap_err();
    for verb in ["MOVE", "ADD"] {
        let e = errors(&fixed("", "01 X PIC X(4).", &format!("{verb} FREE TO X.")), "MF:VC-9.0");
        assert_eq!(e, [free_hint(verb), format!("not supported: {verb}")], "{verb}");
    }
    // The boundaries keep their messages (RAD-117).
    assert_eq!(errors(&fixed("", "01 X PIC X.", "FREE P1."), "MF:VC-9.0"), ["P1 is not defined"]);
    assert_eq!(errors(&fixed("", "01 X PIC X.", "FREE TO X."), "MF:VC-9.0"), ["TO is not defined"]);
    let e = errors(&fixed("", "01 X PIC X(4).", "MOVE ALLOCATE TO X."), "MF:VC-9.0");
    assert!(e.iter().any(|m| m == "not understood: TO X") && e.iter().any(|m| m == "not supported: MOVE") && e.iter().any(|m| m == "not supported: ALLOCATE"), "{e:?}");
    assert!(e.iter().all(|m| !m.contains("reserved word")), "{e:?}");
    let e = errors(&fixed("", "01 X PIC X(4).", "DISPLAY FREE."), "MF:VC-9.0");
    assert!(e.iter().any(|m| m == "not supported: DISPLAY") && e.iter().any(|m| m == "not supported: FREE") && e.iter().all(|m| !m.contains("reserved word")), "{e:?}");
    let e = errors(&fixed("", "", "PERFORM JSON."), "MF:VC-9.0");
    assert!(e.iter().any(|m| m == "JSON is not defined") && e.iter().all(|m| !m.contains("reserved word")), "{e:?}");
    // At 2.3 Update 2, IBM and GC the plain message stands.
    assert_eq!(errors(&fixed("", "01 X PIC X(4).", "MOVE FREE TO X."), "MF:VC-2.3-U2"), ["TO is not defined", "not supported: MOVE"]);
    for dialect in [Dialect::Ibm, Dialect::GnuCobol] {
        let e = refused_by(dialect, &fixed("", "01 X PIC X(4).", "MOVE FREE TO X."));
        assert!(e.iter().any(|m| m == "TO is not defined") && e.iter().all(|m| !m.contains("reserved word")), "{dialect:?}: {e:?}");
    }
    // After REMOVE"FREE" or MFLEVEL"18" FREE is no reserved word: no hint; REMOVE alone does not declare it (RAD-148).
    for options in ["REMOVE\"FREE\"", "MFLEVEL\"18\""] {
        assert_eq!(errors(&fixed(options, "01 X PIC X(4).", "MOVE FREE TO X."), "MF:VC-9.0"), ["TO is not defined", "not supported: MOVE"], "{options}");
    }
    // The remedies tried as written (RAD-148, RAD-149): 01 FREE with REMOVE"FREE" runs; MFLEVEL"18" with 01 FREE still splits.
    let move_free = fixed("REMOVE\"FREE\"", "01 FREE PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE FREE TO X.\nDISPLAY X.");
    assert_eq!(shown(lowered_mf9(&move_free, "MF:VC-9.0")), "ABCD\n");
    let add_free = fixed("REMOVE\"FREE\"", "01 FREE PIC 9(2) VALUE 3.\n01 X PIC 9(2) VALUE 0.", "ADD FREE TO X.\nDISPLAY X.");
    assert_eq!(shown(lowered_mf9(&add_free, "MF:VC-9.0")), "03\n");
    let split = fixed("MFLEVEL\"18\"", "01 FREE PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE FREE TO X.");
    assert_eq!(errors(&split, "MF:VC-9.0"), ["TO is not defined", "not supported: MOVE"]);
    let alloc = fixed("REMOVE\"ALLOCATE\"", "01 ALLOCATE PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "MOVE ALLOCATE TO X.\nDISPLAY X.");
    assert_eq!(shown(lowered_mf9(&alloc, "MF:VC-9.0")), "ABCD\n");
    // RAD-147: DISPLAY JSON with 01 JSON and REMOVE"JSON" or MFLEVEL"18" runs, and the qualified name with REMOVE.
    for options in ["REMOVE\"JSON\"", "MFLEVEL\"18\""] {
        let source = fixed(options, "01 JSON PIC X(4) VALUE \"ABCD\".\n01 X PIC X(4).", "DISPLAY JSON.");
        assert_eq!(shown(lowered_mf9(&source, "MF:VC-9.0")), "ABCD\n", "{options}");
    }
    let qualified = fixed("REMOVE\"JSON\"", "01 G.\n05 JSON PIC X(4) VALUE \"ABCD\".", "DISPLAY JSON OF G.");
    assert_eq!(shown(lowered_mf9(&qualified, "MF:VC-9.0")), "ABCD\n");
}

/// [MF] The message of pointer dereferencing below 10.0 cites What's New 9.0, which names `::` when dereferencing
/// pointers, but says that no page of 9.0 gives its form (GUID-66AAEFB6; Cumulative Changes 12.0, pp. 32 and 36;
/// RAD-132 to RAD-136). `DATA AT P1` at 9.0 runs, and the messages of qualification stay.
#[test]
fn pointer_dereferencing_message_at_9_0_guid_66aaefb6() {
    let reason = "pointer dereferencing came with 10.0, level 23 (Cumulative Changes 12.0, p. 32); What's New 9.0 (GUID-66AAEFB6) names :: as a qualifier for data names and when dereferencing pointers, but no page of 9.0 gives its form";
    let data = "01 T1 TYPEDEF.\n05 C1 PIC X(8).\n01 P1 POINTER T1.\n01 G1 T1.";
    let p1 = fixed("", &data, "SET P1 TO ADDRESS OF G1\nMOVE \"AB\" TO P1::C1\nDISPLAY P1::C1.");
    let at_data = "01 T1 TYPEDEF.\n05 ARRAY1 PIC X(5) OCCURS 3.\n01 P1 POINTER T1.\n01 G1 T1.";
    let at = fixed("", at_data, "SET P1 TO ADDRESS OF G1\nDISPLAY ARRAY1(2) AT P1.");
    let subs_data = "01 T1 TYPEDEF.\n05 ARRAY1 PIC X(5) OCCURS 3.\n01 P1 POINTER T1.\n01 G1 T1.";
    let subs = fixed("", subs_data, "SET P1 TO ADDRESS OF G1\nMOVE \"abcd\" TO P1::ARRAY1(2)(2:4)\nDISPLAY P1::ARRAY1(2)(2:1).");
    // RAD-132, RAD-133, RAD-134 at 9.0.
    let e = lowered_at(&p1, "MF:VC-9.0").map(|_| ()).unwrap_err();
    assert_eq!(e, [format!("P1::C1: {reason}"), format!("P1::C1: {reason}")]);
    let e = lowered_at(&at, "MF:VC-9.0").map(|_| ()).unwrap_err();
    assert_eq!(e, [format!("ARRAY1(2): {reason}")]);
    let e = lowered_at(&subs, "MF:VC-9.0").map(|_| ()).unwrap_err();
    assert_eq!(e, [format!("P1::ARRAY1(2)(2:4): {reason}"), format!("P1::ARRAY1(2)(2:1): {reason}")]);
    // RAD-135: the same text and no level or title at 8.0, LEVEL-21 and 2.3 Update 2.
    for syntax in ["MF:VC-8.0", "MF:LEVEL-21", "MF:VC-2.3-U2"] {
        let e = lowered_at(&p1, syntax).map(|_| ()).unwrap_err();
        assert_eq!(e.iter().filter(|m| m.as_str() == format!("P1::C1: {reason}")).count(), 2, "{syntax}: {e:?}");
        let e = lowered_at(&at, syntax).map(|_| ()).unwrap_err();
        assert_eq!(e, [format!("ARRAY1(2): {reason}")], "{syntax}");
        let e = lowered_at(&subs, syntax).map(|_| ()).unwrap_err();
        assert_eq!(e, [format!("P1::ARRAY1(2)(2:4): {reason}"), format!("P1::ARRAY1(2)(2:1): {reason}")], "{syntax}");
    }
    // RAD-136: at 10.0 the forms run, and at 9.0 DATA AT P1 runs.
    assert_eq!(shown(lowered_at(&p1, "MF:VC-10.0")), "AB      \n");
    assert!(lowered_at(&at, "MF:VC-10.0").is_ok());
    assert!(lowered_at(&subs, "MF:VC-10.0").is_ok());
    let data_at = "01 T1 TYPEDEF.\n05 C1 PIC X(10).\n01 P1 POINTER T1.\n01 G1 T1.";
    let data_at = fixed("", data_at, "MOVE \"abcdefghij\" TO G1\nSET P1 TO ADDRESS OF G1\nDISPLAY DATA(4:3) AT P1.");
    assert_eq!(shown(lowered_at(&data_at, "MF:VC-9.0")), "def\n");
    // RAD-137: `::` with subscripts keeps its message at 9.0, 8.0 and 2.3 Update 2.
    let table_data = "01 TABLE1.\n03 GRP1 OCCURS 2.\n05 X1 PIC X.";
    let table = fixed("", table_data, "MOVE \"1\" TO TABLE1::GRP1::X1(2).");
    for syntax in ["MF:VC-9.0", "MF:VC-8.0", "MF:VC-2.3-U2"] {
        let e = lowered_at(&table, syntax).map(|_| ()).unwrap_err();
        assert!(e.iter().any(|m| m.contains("qualification with :: and subscripts came with 10.0, level 23") && m.contains("GUID-CC7AE3C9")), "{syntax}: {e:?}");
    }
    // A data-name qualification with :: at 9.0 runs (LEVEL-22 is 9.0).
    let qual = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
        01 G1.\n 05 A1.\n  10 N1 PIC X(2).\n 05 A2.\n  10 N1 PIC X(2).\n01 G2.\n 05 N1 PIC X(2).\n\
        PROCEDURE DIVISION.\n    MOVE 'AB' TO G1::A1::N1\n    MOVE 'CD' TO G1::A2::N1\n    MOVE 'EF' TO G2::N1\n\
        DISPLAY A1::N1 G1::A2::N1\n    STOP RUN.\n";
    let fixed_qual: String = qual.lines().map(|l| format!("       {}\n", l.trim_start())).collect();
    assert_eq!(shown(lowered_at(&fixed_qual, "MF:LEVEL-22")), "ABCD\n");
}
