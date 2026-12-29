//! DBCS items and literals of Micro Focus with the DBCS directive, by the chapter "DBCS Support" of the
//! manual of Visual COBOL (HRLHLHDBCS01), and not compared with its compiler. NCHAR and JAPANESE, which
//! turn on the other chapter of DBCS (HRLHLHEDBC01), are in `micro_focus.rs`.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

/// A program in fixed format, after a line with `$SET` if there are `options`.
fn source(options: &str, environment: &str, data: &str, procedure: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let environment = if environment.is_empty() { String::new() } else { format!("ENVIRONMENT DIVISION.\n{environment}\n") };
    set + &lines(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{environment}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n    STOP RUN."
    ))
}

/// Lowered by the rules of Micro Focus on `platform`, with the source in `encoding`.
fn lowered(source: &str, platform: Option<Platform>, encoding: Option<&str>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, platform, encoding, true, None)
}

/// As [`lowered`], with alphanumeric literals in Shift JIS, as `cobaltite run --encoding Shift_JIS` has them, and
/// not in UTF-8.
fn lowered_sjis(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, Some(Platform::Unix), Some(SJIS), false, None)
}

/// What [`lowered_sjis`] shows when it runs, or how it fails.
#[track_caller]
fn shown_sjis(source: &str) -> Vec<u8> {
    let programs = lowered_sjis(source).unwrap();
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    out
}

fn lowered_with(source: &str, platform: Option<Platform>, encoding: Option<&str>, utf8: bool, syntax: Option<&str>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with_policy(source, platform, encoding, utf8, syntax, &[])
}

/// As [`lowered_with`], with these levels of `--unspecified` (docs/unspecified-behaviour.md).
fn lowered_with_policy(source: &str, platform: Option<Platform>, encoding: Option<&str>, utf8: bool, syntax: Option<&str>, levels: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    cobaltite_core::util::set_thread_source_encoding(encoding).unwrap();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let of = Rules::of(Dialect::MicroFocus);
    let mut rules = (*syntax.map_or(of.clone(), |s| of.with_syntax(s))).clone();
    rules.platform = platform;
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    lowered
}

/// A part of a DBCS item as an argument of a CALL with a call prototype counts characters of 2 bytes, as the parameter has
/// (HRLHLHCLANU045F005): `D(1:2)` has the 4 bytes of PIC G(2), "at least as long as the parameter" (HRLHLHDPF602), and
/// `D(1:1)` has 2.
#[test]
fn dbcs_part_and_call_prototype_hrlhlhdpf602_hrlhlhclanu045f005() {
    let sub = |external: &str, body: &str| {
        format!(
            "       PROGRAM-ID. SUB{external}.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 L PIC G(2) USAGE DISPLAY-1.\n       PROCEDURE DIVISION USING L.\n{body}       END PROGRAM SUB.\n"
        )
    };
    let whole = |part: &str| {
        let main = source("", "", "01 D PIC G(4) USAGE DISPLAY-1.", &format!("    CALL 'SUB' USING {part}"));
        format!("      $SET DBCS\"3\"\n{}{main}       END PROGRAM T.\n{}", sub(" IS EXTERNAL", ""), sub("", "           DISPLAY 'called'\n           GOBACK.\n"))
    };
    for part in ["D(1:2)", "D(3:2)", "D(3:)", "D(2:)", "D"] {
        assert_eq!(shown(&whole(part), SJIS), b"called\n", "{part}");
    }
    for (part, bytes) in [("D(1:1)", 2), ("D(4:)", 2)] {
        let errors = lowered(&whole(part), Some(Platform::Windows), Some(SJIS)).map(|_| ()).unwrap_err();
        let expected = format!("{part} has {bytes} bytes, fewer than the 4 of the parameter L of its prototype");
        assert!(errors.iter().any(|e| e.contains(&expected)), "{part}: {errors:?}");
    }
}

/// PIC N is of USAGE DISPLAY-1 with NSYMBOL"DBCS", the default (HRCDRHCDIR8A), and so of class alphanumeric as PIC G (HRLHLHCLANU034): an
/// item, a part of it or a DBCS literal, which can be where an alphanumeric one can (HRLHLHDBCS01S014), fits a parameter if it is at
/// least as long (HRLHLHDPF602), each character having 2 bytes.
#[test]
fn pic_n_and_dbcs_literals_and_call_prototype_hrlhlhdpf602_hrcdrhcdir8a_hrlhlhdbcs01s014() {
    let whole = |parameter: &str, argument: &str| {
        let sub = |external: &str, body: &str| {
            format!("       PROGRAM-ID. SUB{external}.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 L {parameter}.\n       PROCEDURE DIVISION USING L.\n{body}       END PROGRAM SUB.\n")
        };
        let data = "01 D PIC N(4) VALUE N\"日あ本日\".\n01 X PIC X(4) VALUE \"abcd\".";
        let main = source("", "", data, &format!("    CALL 'SUB' USING {argument}"));
        format!("      $SET DBCS\"3\"\n{}{main}       END PROGRAM T.\n{}", sub(" IS EXTERNAL", ""), sub("", "           DISPLAY L\n           GOBACK.\n"))
    };
    let (first, second) = (bytes(&[&NICHI, &A, b"\n"]), bytes(&[&A, &HON, b"\n"]));
    for parameter in ["PIC N(2)", "PIC G(2) USAGE DISPLAY-1", "PIC X(4)"] {
        for argument in ["D", "D(1:2)", "D(1:3)", "N\"日あ\"", "N\"日あ本\"", "G\"日あ\""] {
            assert_eq!(shown(&whole(parameter, argument), SJIS), first, "{parameter} {argument}");
        }
        for argument in ["D(2:2)", "D(2:)"] {
            assert_eq!(shown(&whole(parameter, argument), SJIS), second, "{parameter} {argument}");
        }
        assert_eq!(shown(&whole(parameter, "X"), SJIS), b"abcd\n", "{parameter}");
        for argument in ["D(4:)", "D(1:1)", "N\"日\"", "G\"日\""] {
            let expected = format!("{argument} has 2 bytes, fewer than the 4 of the parameter L of its prototype");
            refused(&whole(parameter, argument), Some(Platform::Windows), Some(SJIS), &expected);
        }
        refused(&whole(parameter, "NX\"93FA82A0\""), Some(Platform::Windows), Some(SJIS), "what it is described as is not known here, to compare it with the parameter L");
    }
}

/// The bytes the program shows, or how it fails.
#[track_caller]
fn shown(source: &str, encoding: &str) -> Vec<u8> {
    let programs = lowered(source, Some(Platform::Windows), Some(encoding)).unwrap();
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    out
}

/// Why it is refused on `platform` with the source in `encoding`, which must have `expected`.
#[track_caller]
fn refused(source: &str, platform: Option<Platform>, encoding: Option<&str>, expected: &str) {
    let e = lowered(source, platform, encoding).unwrap_err();
    assert!(e.iter().any(|e| e.contains(expected)), "{expected}: {e:?}");
}

const SJIS: &str = "Shift_JIS";
/// 日, あ and 本 in Shift JIS, and the DBCS space of it, X"8140" (HRLHLHEDBC0N).
const NICHI: [u8; 2] = [0x93, 0xFA];
const A: [u8; 2] = [0x82, 0xA0];
const HON: [u8; 2] = [0x96, 0x7B];
const SPACE: [u8; 2] = [0x81, 0x40];

fn bytes(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// DBCS"3", the default on Windows (HRCDRHCDIR2I), allows PIC N, PIC G and N and G literals; PIC N is
/// DISPLAY-1 with NSYMBOL"DBCS", the default (HRCDRHCDIR8A, HRLHLHDBCS0T, HRLHLHDBCS0W). A VALUE is a DBCS
/// literal or SPACE (HRLHLHDBCS0X, HRLHLHDBCS01U777); what is shorter is padded with the DBCS space of
/// the code page, X"8140" in Shift JIS, with DBSPACE, the default (HRCDRHCDIR2J, HRLHLHEDBC0N).
#[test]
fn values() {
    let data = "01 R.\n   05 N PIC N(3) VALUE N\"日\".\n   05 G PIC G(2) USAGE DISPLAY-1 VALUE G\"あ本\".\n   05 S PIC N(1) VALUE SPACE.";
    assert_eq!(shown(&source("", "", data, "    DISPLAY R"), SJIS), bytes(&[&NICHI, &SPACE, &SPACE, &A, &HON, &SPACE, b"\n"]));
    // The same with DBCS"3" in the program, and on UNIX when the program gives it.
    let set = source("DBCS\"3\"", "", data, "    DISPLAY R");
    assert!(lowered(&set, Some(Platform::Unix), Some(SJIS)).is_ok());
}

/// MOVE: DBCS items mix with alphanumeric and alphabetic ones, their bytes as they are, and what is
/// moved to a DBCS item is padded with DBCS spaces (HRLHLHDBCS16). A DBCS item can be where an alphanumeric
/// one can (HRLHLHDBCS01S010), so DISPLAY shows its bytes; INITIALIZE fills it with DBCS spaces (HRLHLHDBCS14).
#[test]
fn moves() {
    let data = "01 R.\n   05 N PIC N(3).\n01 X PIC X(6).\n01 A4 PIC A(4) VALUE \"abcd\".\n01 X2 PIC X(2).";
    let procedure = "    MOVE N\"日\" TO N\n    DISPLAY R\n    MOVE \"ab\" TO X\n    MOVE X TO N\n    DISPLAY R\n\
                     \x20   MOVE A4 TO N\n    DISPLAY R\n    MOVE N\"あ本日\" TO N\n    MOVE N TO X\n    DISPLAY X\n\
                     \x20   MOVE N TO X2\n    DISPLAY X2\n    MOVE SPACES TO N\n    DISPLAY R\n    MOVE N\"本\" TO N\n    DISPLAY N\n\
                     \x20   INITIALIZE N\n    DISPLAY R";
    let expected = bytes(&[
        &NICHI, &SPACE, &SPACE, b"\n",
        b"ab    \n",
        b"abcd", &SPACE, b"\n",
        &A, &HON, &NICHI, b"\n",
        &A, b"\n",
        &SPACE, &SPACE, &SPACE, b"\n",
        &HON, &SPACE, &SPACE, b"\n",
        &SPACE, &SPACE, &SPACE, b"\n",
    ]);
    assert_eq!(shown(&source("", "", data, procedure), SJIS), expected);
}

/// NODBSPACE: the space of DBCS items is x"2020" (HRCDRHCDIR2J).
#[test]
fn nodbspace() {
    let data = "01 R.\n   05 N PIC N(3) VALUE N\"日\".";
    assert_eq!(shown(&source("NODBSPACE", "", data, "    DISPLAY R"), SJIS), bytes(&[&NICHI, b"    \n"]));
    // DBSPACE"MIXED" is a form of DBSPACE, which makes the DBCS space that of the system (HRCDRHCDIR2J).
    assert_eq!(shown(&source("DBSPACE\"MIXED\"", "", data, "    DISPLAY R"), SJIS), bytes(&[&NICHI, &SPACE, &SPACE, b"\n"]));
}

/// DBSPACE"MIXED" (HRCDRHCDIR2J): in IF, EVALUATE and PERFORM UNTIL a PIC G or N item is equal to SPACE if each pair
/// of bytes is a DBCS space or two spaces of one byte, an alphanumeric item if it has spaces of one byte and DBCS
/// spaces mixed, these anywhere but within it, and of two data items of different lengths without a difference
/// within the shorter the rest of the longer is compared with SPACE so. Not equal is the opposite.
#[test]
fn dbspace_mixed_comparisons_hrcdrhcdir2j() {
    let data = "01 X PIC X(6).\n01 Y PIC X(4) VALUE \"AB\".\n01 N PIC N(2).\n01 I PIC 9 VALUE 0.\n01 S2 PIC X(2) VALUE SPACES.";
    let procedure = "    MOVE X\"208140208140\" TO X\n\
                     \x20   IF X = SPACE DISPLAY \"1\" END-IF\n\
                     \x20   IF X NOT = SPACES DISPLAY \"NO\" END-IF\n\
                     \x20   EVALUATE X WHEN SPACE DISPLAY \"2\" END-EVALUATE\n\
                     \x20   EVALUATE TRUE WHEN X = SPACE DISPLAY \"3\" END-EVALUATE\n\
                     \x20   PERFORM UNTIL X = SPACE OR I = 5 ADD 1 TO I END-PERFORM\n\
                     \x20   DISPLAY I\n\
                     \x20   MOVE X\"414220208140\" TO X\n\
                     \x20   IF X = Y DISPLAY \"5\" END-IF\n\
                     \x20   IF Y NOT = X DISPLAY \"NO\" END-IF\n\
                     \x20   MOVE S2 TO N\n\
                     \x20   IF N = SPACE DISPLAY \"6\" END-IF\n\
                     \x20   MOVE X\"208140204120\" TO X\n\
                     \x20   IF X = SPACE DISPLAY \"NO\" ELSE DISPLAY \"7\" END-IF";
    assert_eq!(shown(&source("DBSPACE\"MIXED\"", "", data, procedure), SJIS), b"1\n2\n3\n0\n5\n6\n7\n");
    // With DBSPACE they are not equal, by the general rule.
    let procedure = "    MOVE X\"208140208140\" TO X\n    IF X = SPACE DISPLAY \"NO\" ELSE DISPLAY \"1\" END-IF\n\
                     \x20   MOVE S2 TO N\n    IF N = SPACE DISPLAY \"NO\" ELSE DISPLAY \"2\" END-IF";
    assert_eq!(shown(&source("DBSPACE", "", data, procedure), SJIS), b"1\n2\n");
    // The order of DBSPACE and NODBSPACE after it counts: they turn MIXED off.
    assert_eq!(shown(&source("DBSPACE\"MIXED\" DBSPACE", "", data, procedure), SJIS), b"1\n2\n");
}

/// DBSPACE"MIXED" defines only the comparisons for equal or not equal in IF, EVALUATE and PERFORM UNTIL of data items
/// with SPACE or with each other (HRCDRHCDIR2J). Others, with a literal, of a level 88, of SEARCH, or for an order, are
/// by the general rule where the relation holds or fails by it as it would of equal operands, and stop the program where
/// it does not: `X >= SPACE` and `SPACE <= X` go on with DBCS spaces in X, `X > SPACE` and `X <= SPACE` stop.
/// CHARSET"EBCDIC" with it
/// is undefined, a directive which sets DBSPACE after it is not told, and its DBCS space needs the code page.
#[test]
fn dbspace_mixed_refusals_hrcdrhcdir2j() {
    let data = "01 X PIC X(6).\n   88 EMPTY VALUE SPACE.\n01 Y PIC X(4) VALUE \"AB\".";
    let set = "DBSPACE\"MIXED\"";
    let refusal = cobaltite_runtime::MIXED_SPACES;
    for statement in ["IF X > SPACE DISPLAY \"GT\" END-IF", "IF X <= SPACE DISPLAY \"LE\" END-IF", "IF EMPTY DISPLAY \"EMPTY\" END-IF"] {
        let procedure = format!("    MOVE X\"208140208140\" TO X\n    {statement}");
        let shown = String::from_utf8_lossy(&shown(&source(set, "", data, &procedure), SJIS)).into_owned();
        assert!(shown.contains(refusal), "{statement}: {shown}");
    }
    let procedure = "    MOVE X\"414220208140\" TO X\n    IF X = \"AB\" DISPLAY \"AB\" END-IF";
    let shown_ab = String::from_utf8_lossy(&shown(&source(set, "", data, procedure), SJIS)).into_owned();
    assert!(shown_ab.contains(refusal), "{shown_ab}");
    // Where both rules give the same, it goes on.
    let procedure = "    MOVE \"AB\" TO X\n    IF X = \"AB\" DISPLAY \"AB\" END-IF\n    IF X > SPACE DISPLAY \"GT\" END-IF\n\
                     \x20   MOVE SPACES TO X\n    IF EMPTY DISPLAY \"EMPTY\" END-IF";
    assert_eq!(shown(&source(set, "", data, procedure), SJIS), b"AB\nGT\nEMPTY\n");
    let procedure = "    MOVE X\"208140208140\" TO X\n    IF X >= SPACE DISPLAY \"GE\" END-IF\n\
                     \x20   IF SPACE <= X DISPLAY \"LE\" END-IF\n\
                     \x20   EVALUATE X WHEN SPACE THRU \"Z\" DISPLAY \"IN\" END-EVALUATE";
    assert_eq!(shown(&source(set, "", data, procedure), SJIS), b"GE\nLE\nIN\n");
    // SEARCH and SEARCH ALL, whose WHEN the page does not name: the same, also for the order by which SEARCH ALL
    // halves the table.
    let table = "01 T.\n   05 E OCCURS 3 ASCENDING KEY K INDEXED BY I.\n      10 K PIC X(4).";
    let all = "    SEARCH ALL E AT END DISPLAY \"NONE\"\n      WHEN K(I) = \"AB\" DISPLAY \"FOUND\" END-SEARCH";
    let serial = "    SET I TO 1\n    SEARCH E AT END DISPLAY \"NONE\"\n      WHEN K(I) = SPACE DISPLAY \"SP\" END-SEARCH";
    let run = |keys: &str, statement: &str| {
        let procedure = format!("    MOVE X\"{keys}\" TO T\n{statement}");
        String::from_utf8_lossy(&shown(&source(set, "", table, &procedure), SJIS)).into_owned()
    };
    assert_eq!(run("414120204142202041432020", all), "FOUND\n");
    assert_eq!(run("414120204142202020202020", serial), "SP\n");
    assert_eq!(run("414120204143202041442020", all), "NONE\n");
    for (keys, statement) in [("414120204142814041432020", all), ("414120202081402041432020", serial)] {
        let shown = run(keys, statement);
        assert!(shown.contains(refusal), "{keys}: {shown}");
    }
    let win = Some(Platform::Windows);
    let procedure = "    IF X = SPACE DISPLAY \"S\" END-IF";
    refused(&source("DBSPACE\"MIXED\" CHARSET\"EBCDIC\"", "", data, procedure), win, Some(SJIS), "HRCDRHCDIR2J");
    refused(&source("CHARSET\"EBCDIC\" DBSPACE\"MIXED\"", "", data, procedure), win, Some(SJIS), "HRCDRHCDIR2J");
    // The point UDI006 of the registry (HRCDRHCDIR2J calls the behaviour undefined): no level accepts it (T0361).
    for set in ["DBSPACE\"MIXED\" CHARSET\"EBCDIC\"", "CHARSET\"EBCDIC\" DBSPACE\"MIXED\""] {
        for levels in [&[][..], &["UDI006=unguaranteed"], &["measured"], &["undefined=unguaranteed"]] {
            let e = lowered_with_policy(&source(set, "", data, procedure), win, Some(SJIS), true, None, levels).unwrap_err();
            let point = "together what a program does is undefined (HRCDRHCDIR2J) (UDI006 unspecified.directives.dbspace-mixed-ebcdic, undefined: ";
            assert!(e.iter().any(|e| e.starts_with("not supported: the option ") && e.contains(point) && e.ends_with("; no level accepts it)")), "{set} {levels:?}: {e:?}");
        }
    }
    refused(&source("DBSPACE\"MIXED\" NCHAR\"2\"", "", data, procedure), win, Some(SJIS), "no page tells whether the rules of MIXED");
    refused(&source(set, "", data, procedure), win, None, "give the encoding of the source");
}

/// DBSPACE"MIXED" came with 2.3 Update 1: the page of DBSPACE of Enterprise Developer 2.3 has only DBSPACE and NODBSPACE,
/// that of 2.3 Update 1 has MIXED (HRCDRHCDIR2J of ED23 and ED23U1). A program with it is refused under `MF:VC-2.3` and
/// before, and runs under `MF:VC-2.3-U1` and `MF:VC-2.3-U2`.
#[test]
fn dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j() {
    let program = source("DBSPACE\"MIXED\"", "", "01 X PIC X(4).", "    MOVE X\"20208140\" TO X\n    IF X = SPACE DISPLAY \"S\" END-IF");
    let win = Some(Platform::Windows);
    for syntax in ["MF:VC-2.3", "MF:VC-2.2-U2", "MF:VC-2.1"] {
        let e = lowered_with(&program, win, Some(SJIS), true, Some(syntax)).unwrap_err();
        let why = "not supported: the option DBSPACE\"MIXED\", which came with Visual COBOL and Enterprise Developer 2.3 Update 1: the page of DBSPACE of 2.3 (HRCDRHCDIR2J of Enterprise Developer 2.3)";
        assert!(e.iter().any(|e| e.contains(why)), "{syntax}: {e:?}");
    }
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2"] {
        let programs = lowered_with(&program, win, Some(SJIS), true, Some(syntax)).unwrap();
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        assert_eq!(out, b"S\n", "{syntax}");
    }
}

/// The pages of DBCS of 2.1 to 4.0 give NODBCS as the default with no platform (HRCDRHCDIR2I of ED23, ED23U1, VC23U2 and
/// the others), while DIALECT"MF", their default dialect, sets DBCS"3" (HRCDRHCDIR2P, HRCDRHCDIRB7): with these versions a
/// PIC N item without DBCS or NODBCS is refused on Windows too, where 5.0 and later give DBCS"3". This is the point
/// UDI007 of the registry: refused by default, before anything runs; with `unguaranteed` the program runs with
/// DBCS"3", what DIALECT"MF" sets, and a warning; `measured` stays refused, as no source may be measured for MF.
#[test]
fn dbcs_default_of_2_3_hrcdrhcdir2i() {
    let data = "01 N PIC N(2).";
    let moved = "    MOVE SPACES TO N\n    DISPLAY N";
    let win = Some(Platform::Windows);
    for syntax in ["MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-4.0"] {
        let e = lowered_with(&source("", "", data, moved), win, Some(SJIS), true, Some(syntax)).unwrap_err();
        let why = format!("the page of DBCS of {} gives NODBCS as the default on every platform (HRCDRHCDIR2I)", &syntax[3..]);
        assert!(e.iter().any(|e| e.contains(&why) && e.contains("give DBCS or NODBCS in the program") && e.contains("(UDI007 unspecified.directives.dbcs-default-2x")), "{syntax}: {e:?}");
        let programs = lowered_with(&source("DBCS\"3\"", "", data, moved), win, Some(SJIS), true, Some(syntax)).unwrap();
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        assert_eq!(out, bytes(&[&SPACE, &SPACE, b"\n"]), "{syntax}");
    }
    assert!(lowered_with(&source("", "", data, moved), win, Some(SJIS), true, Some("MF:VC-5.0")).is_ok());
    let unix = Some(Platform::Unix);
    for levels in [&["UDI007=unguaranteed"][..], &["unguaranteed"]] {
        let programs = lowered_with_policy(&source("", "", data, moved), unix, Some(SJIS), true, Some("MF:VC-2.3"), levels).unwrap();
        let notices: Vec<&str> = programs[0].unspecified_notices.iter().map(|n| n.code.as_str()).collect();
        assert_eq!(notices.iter().filter(|c| **c == "UDI007").count(), 1, "{levels:?}: {notices:?}");
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        assert_eq!(out, bytes(&[&SPACE, &SPACE, b"\n"]), "{levels:?}");
    }
    let e = lowered_with_policy(&source("", "", data, moved), unix, Some(SJIS), true, Some("MF:VC-2.3-U2"), &["UDI007=measured"]).unwrap_err();
    assert!(e.iter().any(|e| e.contains("UDI007") && e.contains("measured was asked, but no source may be measured for MF")), "{e:?}");
    // A program which uses no DBCS item does not reach the point, and gets no warning.
    let programs = lowered_with_policy(&source("", "", "01 X PIC X.", "    DISPLAY X"), unix, Some(SJIS), true, Some("MF:VC-2.3"), &["unguaranteed"]).unwrap();
    assert!(programs[0].unspecified_notices.iter().all(|n| n.code != "UDI007"));
}

/// The point UDI007 on UNIX, with the products from level 12 on which are not 2.1 to 4.0: the page of DBCS gives NODBCS there
/// (rhcdir2i of Server Express 4.0 to 5.1 WrapPack 2, HRCDRHCDIR2I from 5.0 on), while DIALECT"MF", the default dialect, sets
/// DBCS"3" (rhcdirb7, HRCDRHCDIRB7). Refused by default, before anything runs; with `unguaranteed` the program runs with DBCS"3"
/// and one warning. A program which has DBCS or NODBCS, or no DBCS item, does not meet the point.
#[test]
fn dbcs_default_on_unix_udi007_rhcdir2i_hrcdrhcdir2i_hrcdrhcdirb7() {
    let data = "01 N PIC N(2).";
    let moved = "    MOVE SPACES TO N\n    DISPLAY N";
    let shown = bytes(&[&SPACE, &SPACE, b"\n"]);
    let on_unix = |set: &str, syntax: Option<&str>, levels: &[&str]| lowered_with_policy(&source(set, "", data, moved), Some(Platform::Unix), Some(SJIS), true, syntax, levels);
    let output = |programs: &[cobaltite_ir::Program]| {
        let mut out = Vec::new();
        run(programs, &mut out, &mut Vec::new()).unwrap();
        out
    };
    let noticed = |programs: &[cobaltite_ir::Program]| programs[0].unspecified_notices.iter().filter(|n| n.code == "UDI007").count();
    for syntax in [Some("MF:LEVEL-12"), Some("MF:SX-4.0-SP2"), Some("MF:LEVEL-14"), Some("MF:VC-5.0"), Some("MF:VC-11.0"), None] {
        for levels in [&[][..], &["UDI007=measured"]] {
            let e = on_unix("", syntax, levels).unwrap_err();
            let why = "as on UNIX the page of DBCS gives NODBCS as the default (HRCDRHCDIR2I), but DIALECT\"MF\", the default dialect, sets DBCS\"3\"";
            let how = "give DBCS or NODBCS in the program, DBCS\"3\" if it is to have PIC N, PIC G and DBCS literals (UDI007 unspecified.directives.dbcs-default-2x";
            assert!(e.iter().any(|e| e.contains(why) && e.contains(how)), "{syntax:?} {levels:?}: {e:?}");
        }
        for levels in [&["UDI007=unguaranteed"][..], &["unguaranteed"]] {
            let programs = on_unix("", syntax, levels).unwrap();
            assert_eq!((noticed(&programs), output(&programs)), (1, shown.clone()), "{syntax:?} {levels:?}");
            // With the directive the question does not come up, whatever the policy says: the one runs, and with the other
            // no page tells what PIC N is.
            let programs = on_unix("DBCS\"3\"", syntax, levels).unwrap();
            assert_eq!((noticed(&programs), output(&programs)), (0, shown.clone()), "{syntax:?} {levels:?}");
            let e = on_unix("NODBCS", syntax, levels).unwrap_err();
            assert!(e.iter().any(|e| e.contains("NODBCS is in effect")) && e.iter().all(|e| !e.contains("UDI007")), "{syntax:?}: {e:?}");
        }
        let programs = on_unix("DBCS\"3\"", syntax, &[]).unwrap();
        assert_eq!((noticed(&programs), output(&programs)), (0, shown.clone()), "{syntax:?}");
        // On Windows the pages of these products give DBCS"3".
        let programs = lowered_with(&source("", "", data, moved), Some(Platform::Windows), Some(SJIS), true, syntax).unwrap();
        assert_eq!((noticed(&programs), output(&programs)), (0, shown.clone()), "{syntax:?}");
    }
    let plain = lowered_with(&source("", "", "01 X PIC X VALUE \"a\".", "    DISPLAY X"), Some(Platform::Unix), Some(SJIS), true, Some("MF:LEVEL-12")).unwrap();
    assert_eq!((noticed(&plain), output(&plain)), (0, b"a\n".to_vec()));
}

/// DBCS not given before level 12. Level 11 on UNIX: the page of DBCS and that of DIALECT, whose default ANS85 has NODBCS and NOMF,
/// agree on NODBCS (cyadir of Server Express 1.0 to 2.2 SP1), so PIC N is refused as with NODBCS in the program. Levels 8 to 10 have
/// no DIALECT, and the default of MF sets DBCS"3" against the page of DBCS (System Reference Volume 2, B2433-90046; cyadir of Object
/// COBOL 4.1): the point UDI007 on every platform. Level 11 on Windows has their defaults (mcdire of Net Express 3.0 and 3.1): the point
/// too. Up to level 7 no level of the policy accepts it, as MF"7" sets DBCS"2" by the same pages. Without a platform level 11 is
/// told to give DBCS"3", which runs in all.
#[test]
fn dbcs_default_before_level_12_cyadir_dbcs_dialect_mf_b2433_90046_mcdire() {
    let program = source("", "", "01 N PIC N(1) VALUE N\"日\".", "    DISPLAY N");
    let given = format!("      $SET DBCS\"3\"\n{program}");
    let (unix, windows) = (Some(Platform::Unix), Some(Platform::Windows));
    let on = |platform: Option<Platform>, text: &str, syntax: &str, levels: &[&str]| lowered_with_policy(text, platform, Some(SJIS), true, Some(syntax), levels);
    let ran = |programs: Vec<cobaltite_ir::Program>| {
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        (programs[0].unspecified_notices.iter().filter(|n| n.code == "UDI007").count(), out)
    };
    let shown = bytes(&[&NICHI, b"\n"]);
    for syntax in ["MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11"] {
        for levels in [&[][..], &["unguaranteed"]] {
            let e = on(unix, &program, syntax, levels).unwrap_err();
            let why = "NODBCS is in effect, the default on UNIX at level 11 (DBCS and DIALECT\"ANS85\" of cyadir";
            assert!(e.iter().any(|e| e.contains(why) && e.contains("give DBCS\"3\" in the program")) && e.iter().all(|e| !e.contains("UDI007")), "{syntax}: {e:?}");
        }
    }
    let old = ["MF:LEVEL-8", "MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1"].into_iter().flat_map(|s| [(unix, s), (windows, s), (None, s)]);
    for (platform, syntax) in old.chain(["MF:NE-3.0", "MF:NE-3.1", "MF:LEVEL-11"].map(|s| (windows, s))) {
        for levels in [&[][..], &["UDI007=measured"]] {
            let e = on(platform, &program, syntax, levels).unwrap_err();
            assert!(e.iter().any(|e| e.contains("the default of MF, above 7, sets DBCS\"3\"") && e.contains("(UDI007 unspecified.directives.dbcs-default-2x")), "{syntax} {platform:?}: {e:?}");
        }
        assert_eq!(ran(on(platform, &program, syntax, &["UDI007=unguaranteed"]).unwrap()), (1, shown.clone()), "{syntax} {platform:?}");
    }
    for (platform, syntax) in ["MF:LEVEL-5", "MF:LEVEL-7"].into_iter().flat_map(|s| [(unix, s), (windows, s), (None, s)]) {
        let e = on(platform, &program, syntax, &["unguaranteed"]).unwrap_err();
        assert!(e.iter().any(|e| e.contains("MF\"7\" set DBCS\"2\"") && e.contains("give DBCS or NODBCS in the program, DBCS\"3\" if it is to have PIC N, PIC G and DBCS literals") && !e.contains("UDI007")), "{syntax} {platform:?}: {e:?}");
    }
    for syntax in ["MF:SX-2.2", "MF:NE-3.1", "MF:LEVEL-11"] {
        let e = on(None, &program, syntax, &["unguaranteed"]).unwrap_err();
        assert!(e.iter().any(|e| e.contains("do not tell the platform: give DBCS\"3\" in the program")) && e.iter().all(|e| !e.contains("DBCS\"3\" on Windows")), "{syntax}: {e:?}");
    }
    for syntax in ["MF:LEVEL-7", "MF:LEVEL-8", "MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1", "MF:SX-2.2", "MF:NE-3.1", "MF:LEVEL-11"] {
        for platform in [unix, windows, None] {
            assert_eq!(ran(on(platform, &given, syntax, &[]).unwrap()), (0, shown.clone()), "{syntax} {platform:?}");
        }
    }
}

/// A program without PIC N, PIC G and DBCS literals does not ask for the default of DBCS: at the old levels it runs on Windows
/// at the default policy, with no warning, also with DBCS characters in a quoted literal, which is alphanumeric
/// (HRLHLHDBCS01S015; DBCS and MF of B2433-90046, mcdire).
#[test]
fn plain_program_on_windows_before_level_12_does_not_ask_for_dbcs_b2433_90046_mcdire() {
    let data = "01 X PIC X(4) VALUE \"日\".\n01 L PIC 99 VALUE 7.";
    let program = source("", "", data, "    DISPLAY X \"|\"\n    MOVE SPACES TO X\n    MOVE \"ab\" TO X\n    DISPLAY X \"|\" L");
    for syntax in ["MF:LEVEL-5", "MF:LEVEL-7", "MF:LEVEL-8", "MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1", "MF:NE-3.0", "MF:NE-3.1", "MF:LEVEL-11"] {
        let programs = lowered_with_policy(&program, Some(Platform::Windows), Some(SJIS), false, Some(syntax), &[]).unwrap_or_else(|e| panic!("{syntax}: {e:?}"));
        assert!(programs[0].unspecified_notices.iter().all(|n| n.code != "UDI007"), "{syntax}");
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        assert_eq!(out, bytes(&[&NICHI, b"  |\nab  |07\n"]), "{syntax}");
    }
}

/// The VALUE of a DBCS item is a DBCS literal (HRLHLHDBCS0X, VC 11.0 en 6Tlwicy59myjFRX_0OWDvA) or SPACE
/// (HRLHLHDBCS01U777). A quoted literal is alphanumeric, "not DBCS, regardless of whether it includes DBCS
/// characters" (HRLHLHDBCS01S015, VC 11.0 en FuJ~ooc9Kph9kw~JYp22Bw), so it is refused, with DBCS characters
/// too; only NCHAR, which excludes DBCS (HRCDRHCDIR4J), has quoted NCHAR literals.
#[test]
fn dbcs_value_quoted_literal_is_alphanumeric_refused() {
    let win = Some(Platform::Windows);
    for value in ["\"ab\"", "\"日本\"", "'日本'"] {
        let data = format!("01 N PIC N(2) VALUE {value}.");
        refused(&source("", "", &data, "    DISPLAY N"), win, Some(SJIS), "HRLHLHDBCS0X");
    }
    for value in ["N\"日本\"", "G\"日本\"", "SPACE"] {
        let data = format!("01 N PIC N(2) VALUE {value}.");
        assert!(lowered(&source("", "", &data, "    DISPLAY N"), win, Some(SJIS)).is_ok(), "{value}");
    }
}

/// MOVE of a DBCS item to a longer alphanumeric one with NODBSPACE: a DBCS space is then x"2020", two
/// single-byte spaces (HRCDRHCDIR2J), so the DBCS spaces which MOVE (DBCS) pads with (HRLHLHDBCS16) and the
/// single-byte spaces of an alphanumeric item with DBCS characters (Mixed Data Items, VC 11.0 en
/// 40QTXoFe5w1Rp8oV1~mJeQ) are the same bytes: it is padded with x"20". An odd number of them would be
/// half a DBCS space, which no page tells.
#[test]
fn dbcs_move_to_longer_alphanumeric_nodbspace_pads_sbcs() {
    let data = "01 N PIC N(2) VALUE N\"日本\".\n01 M PIC N(2) VALUE N\"日\".\n01 X6 PIC X(6).\n01 X8 PIC X(8).\n01 X5 PIC X(5).";
    let procedure = "    MOVE N TO X6\n    DISPLAY X6 \"|\"\n    MOVE N TO X8\n    DISPLAY X8 \"|\"\n    MOVE M TO X8\n    DISPLAY X8 \"|\"";
    let expected = bytes(&[&NICHI, &HON, b"  |\n", &NICHI, &HON, b"    |\n", &NICHI, b"      |\n"]);
    assert_eq!(shown(&source("NODBSPACE", "", data, procedure), SJIS), expected);
    refused(&source("NODBSPACE", "", data, "    MOVE N TO X5"), Some(Platform::Windows), Some(SJIS), "half a DBCS space");
    // With CHARSET"EBCDIC" (HRCDRHCDIR1T), whose space is not x"20", DBCS items are refused before the MOVE.
    refused(&source("NODBSPACE CHARSET\"EBCDIC\"", "", data, "    MOVE N TO X6"), Some(Platform::Windows), Some(SJIS), "DBCS items with CHARSET\"EBCDIC\"");
    // A sending or receiving item without a fixed length could need padding of any parity.
    let win = Some(Platform::Windows);
    refused(&source("NODBSPACE", "", data, "    MOVE N(1:1) TO X6"), win, Some(SJIS), "as the sending item");
    refused(&source("NODBSPACE", "", data, "    MOVE N TO X6(1:5)"), win, Some(SJIS), "as the receiving item");
}

/// DBCHECK, the default, makes a DBCS literal with an invalid 16-bit character syntax error 1048; with
/// NODBCHECK it is not checked, and no page tells what bytes it then has, so it is refused (HRCDRHCDIR2H).
#[test]
fn dbcs_literal_check() {
    let data = "01 N PIC N(2).";
    let win = Some(Platform::Windows);
    let e = lowered(&source("", "", data, "    MOVE N\"a\" TO N"), win, Some(SJIS)).unwrap_err();
    assert!(e.iter().any(|e| e.contains("is not a DBCS literal") && e.contains("error 1048 (HRCDRHCDIR2H)")), "{e:?}");
    for set in ["NODBCHECK", "DBCHECK NODBCHECK"] {
        refused(&source(set, "", data, "    MOVE N\"a\" TO N"), win, Some(SJIS), "with NODBCHECK");
    }
    refused(&source("NODBCHECK DBCHECK", "", data, "    MOVE N\"a\" TO N"), win, Some(SJIS), "error 1048");
    // Valid DBCS characters are taken with either.
    assert!(lowered(&source("NODBCHECK", "", data, "    MOVE N\"日\" TO N"), win, Some(SJIS)).is_ok());
}

/// With DBSPACE, the default above MF"7" (HRCDRHCDIR2J), the pages conflict on a DBCS item moved to a
/// longer alphanumeric one: padded with DBCS spaces (MOVE (DBCS), HRLHLHDBCS16), an alphanumeric item has
/// single-byte spaces (Mixed Data Items, VC 11.0 en 40QTXoFe5w1Rp8oV1~mJeQ), and the general MOVE allows no
/// such MOVE (VC 11.0 en coCjRdkXPXzYULBDaoBD8g). It is refused, and the message names all three and
/// NODBSPACE. An equal or shorter receiver needs no padding and is moved.
#[test]
fn dbcs_move_to_longer_alphanumeric_dbspace_refused() {
    let data = "01 N PIC N(2) VALUE N\"日本\".\n01 X4 PIC X(4).\n01 X6 PIC X(6).";
    let win = Some(Platform::Windows);
    for set in ["", "DBSPACE"] {
        let e = lowered(&source(set, "", data, "    MOVE N TO X6"), win, Some(SJIS)).unwrap_err();
        for page in ["HRLHLHDBCS16", "40QTXoFe5w1Rp8oV1~mJeQ", "coCjRdkXPXzYULBDaoBD8g", "NODBSPACE"] {
            assert!(e.iter().any(|e| e.contains(page)), "{set} {page}: {e:?}");
        }
    }
    assert_eq!(shown(&source("DBSPACE", "", data, "    MOVE N TO X4\n    DISPLAY X4"), SJIS), bytes(&[&NICHI, &HON, b"\n"]));
}

/// A DBCS item compared with an alphanumeric item or a quoted literal is refused: each operand is a group
/// or of class DBCS (HRLHLHDBCS0ZU902), SPACE is the only figurative constant which is a DBCS literal
/// (HRLHLHDBCS01U777), and a quoted literal is alphanumeric even with DBCS characters (HRLHLHDBCS01S015).
#[test]
fn dbcs_compare_with_alphanumeric_refused() {
    let data = "01 N PIC N(2).\n01 X PIC X(4).";
    let win = Some(Platform::Windows);
    for condition in ["N = X", "N = \"ab\"", "N = \"日本\"", "X = N"] {
        let procedure = format!("    IF {condition} DISPLAY \"Y\" END-IF");
        let e = lowered(&source("", "", data, &procedure), win, Some(SJIS)).unwrap_err();
        for page in ["HRLHLHDBCS0ZU902", "HRLHLHDBCS01U777", "HRLHLHDBCS01S015"] {
            assert!(e.iter().any(|e| e.contains(page)), "{condition} {page}: {e:?}");
        }
    }
    // SPACE is compared; DBSPACE"MIXED" only widens what is equal to it (HRCDRHCDIR2J, `dbspace_mixed_comparisons_hrcdrhcdir2j`).
    assert!(lowered(&source("", "", data, "    IF N = SPACE DISPLAY \"Y\" END-IF"), win, Some(SJIS)).is_ok());
}

/// In EUC the DBCS space is X"A1A1" (HRLHLHEDBC0N).
#[test]
fn euc() {
    let data = "01 R.\n   05 N PIC N(2) VALUE N\"日\".";
    assert_eq!(shown(&source("", "", data, "    DISPLAY R"), "EUC-JP"), bytes(&[&[0xC6, 0xFC], &[0xA1, 0xA1], b"\n"]));
}

/// Comparisons are of the bytes: PROGRAM COLLATING SEQUENCE is ignored, and the shorter operand is padded
/// with DBCS spaces. Each operand is a DBCS item, a group, a DBCS literal or SPACE (HRLHLHDBCS0ZU902,
/// HRLHLHDBCS01U777).
#[test]
fn comparisons() {
    // The sequence has 日 before あ by their first bytes, X"93" and X"82", the 148th and 131st characters.
    let environment = "CONFIGURATION SECTION.\nOBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS S.\nSPECIAL-NAMES.\n    ALPHABET S IS 148, 131.";
    let data = "01 R.\n   05 N PIC N(2) VALUE N\"あ\".\n01 M PIC N(1) VALUE N\"日\".";
    let procedure = "    IF N = N\"あ\" DISPLAY \"EQ\" END-IF\n    IF N < N\"日\" DISPLAY \"LT\" END-IF\n\
                     \x20   IF N < M DISPLAY \"LT\" END-IF\n    IF R = N DISPLAY \"GROUP\" END-IF\n\
                     \x20   MOVE SPACE TO N\n    IF N = SPACE DISPLAY \"SPACE\" END-IF\n    IF M > N DISPLAY \"GT\" END-IF";
    assert_eq!(shown(&source("", environment, data, procedure), SJIS), b"EQ\nLT\nLT\nGROUP\nSPACE\nGT\n");
    let data = "01 N PIC N(2).\n01 X PIC X(4).";
    let refusal = "HRLHLHDBCS0ZU902";
    refused(&source("", "", data, "    IF N = \"ab\" DISPLAY \"Y\" END-IF"), Some(Platform::Windows), Some(SJIS), refusal);
    refused(&source("", "", data, "    IF N = X DISPLAY \"Y\" END-IF"), Some(Platform::Windows), Some(SJIS), refusal);
    refused(&source("", "", data, "    IF X = N\"日\" DISPLAY \"Y\" END-IF"), Some(Platform::Windows), Some(SJIS), refusal);
}

/// SORT by a DBCS key compares as relation conditions do (HRLHLHPDFC04, HRLHLHDBCS0ZU902): by the bytes,
/// whatever the collating sequence.
#[test]
fn sort_by_dbcs_keys() {
    let environment = "CONFIGURATION SECTION.\nOBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS S.\nSPECIAL-NAMES.\n    ALPHABET S IS 148, 131.";
    let data = "01 T.\n   05 E OCCURS 3.\n      10 K PIC N(1).";
    let procedure = "    MOVE N\"日\" TO K(1)\n    MOVE N\"本\" TO K(2)\n    MOVE N\"あ\" TO K(3)\n\
                     \x20   SORT E ON ASCENDING KEY K\n    DISPLAY T\n    SORT E ON DESCENDING KEY K\n    DISPLAY T";
    let expected = bytes(&[&A, &NICHI, &HON, b"\n", &HON, &NICHI, &A, b"\n"]);
    assert_eq!(shown(&source("", environment, data, procedure), SJIS), expected);
}

/// "$SET: 任意" (HRCDRHCDIR8M of Visual COBOL 11.0): DBCSSOSI within a program counts for the literals after it (HHBUCHCOMP08 of
/// Enterprise Developer 2.3).
#[test]
fn dbcssosi_within_a_program_hrcdrhcdir8m() {
    let source = |statements: &str| source("", "", "01 G PIC G(2) USAGE DISPLAY-1.", statements).replace("       $SET", "      $SET");
    let win = Some(Platform::Windows);
    let result = lowered(&source("    MOVE G\"日\" TO G\n$SET DBCSSOSI\n    DISPLAY \"A\""), win, Some(SJIS));
    assert!(result.is_ok(), "{:?}", result.err());
    refused(&source("    DISPLAY \"A\"\n$SET DBCSSOSI\n    MOVE G\"日\" TO G"), win, Some(SJIS), "with DBCSSOSI, whose shift-out and shift-in characters are not taken here (HRCDRHCDIR8M)");
}

/// Where the directive or the code page is not known, and what the manuals do not tell.
#[test]
fn refusals() {
    let data = "01 N PIC N(2).\n01 G PIC G(2) USAGE DISPLAY-1.\n01 X PIC X(4).\n01 X3 PIC X(3).\n01 X6 PIC X(6).";
    let win = Some(Platform::Windows);
    let refused_in = |set: &str, procedure: &str, expected: &str| refused(&source(set, "", data, procedure), win, Some(SJIS), expected);
    let moved = "    MOVE SPACES TO N";
    // DBCS"3" on Windows and NODBCS on UNIX are the defaults (HRCDRHCDIR2I), but DIALECT"MF" sets
    // DBCS"3" (HRCDRHCDIR2P, HRCDRHCDIRB7).
    let how = format!("the rules do not tell the platform: {}", Platform::HOW_TO_SET);
    refused(&source("", "", data, moved), None, Some(SJIS), &how);
    refused(&source("", "", data, moved), Some(Platform::Unix), Some(SJIS), "give DBCS or NODBCS in the program");
    // The code page comes from the encoding of the source.
    refused(&source("", "", data, moved), win, None, "the code page of DBCS characters is not known");
    refused_in("NODBCS", moved, "NODBCS is in effect");
    refused_in("DBCS\"1\"", moved, "DBCS\"1\" is that of older versions");
    refused_in("DBCS\"2\"", moved, "PIC N and N literals of DBCS come with DBCS\"3\"");
    // DBCS"2" allows PIC G (HRCDRHCDIR2I).
    assert!(lowered(&source("DBCS\"2\"", "", "01 G PIC G(2) USAGE DISPLAY-1.", "    MOVE G\"日\" TO G"), win, Some(SJIS)).is_ok());
    refused(&source("DBCSSOSI", "", "01 G PIC G(2) USAGE DISPLAY-1.", "    MOVE G\"日\" TO G"), win, Some(SJIS), "HRCDRHCDIR8M");
    // Class conditions call the operating system (HRLHLHDBCS0ZU903), and ACCEPT does not tell its padding
    // (HRLHLHDBCS11).
    refused_in("", "    IF N IS DBCS DISPLAY \"Y\" END-IF", "HRLHLHDBCS0ZU903");
    refused_in("", "    ACCEPT N", "HRLHLHDBCS11");
    // INIT-BY-TYPE does not list DBCS items (GUID-FC6FFD2F).
    refused_in("INIT-BY-TYPE", "    DISPLAY X", "GUID-FC6FFD2F");
    // DBCS literals only where the manual tells what is done with them.
    refused_in("", "    INSPECT N REPLACING ALL ZERO BY SPACE", "HRLHLHDBCS01U777");
    refused_in("", "    MOVE N\"日\" TO X", "HRLHLHDBCS16");
    refused_in("", "    MOVE 1 TO N", "HRLHLHDBCS16");
    // With DBSPACE, the default, the pages conflict on what pads an alphanumeric receiver: see
    // `dbcs_move_to_longer_alphanumeric_dbspace_refused`.
    refused_in("", "    MOVE N TO X6", "HRLHLHDBCS16");
    // Three bytes moved to four would need half a DBCS space.
    refused_in("", "    MOVE X3 TO N", "half a DBCS space");
    refused(&source("", "", "01 N PIC N(2) VALUE \"ab\".", "    DISPLAY \"A\""), win, Some(SJIS), "HRLHLHDBCS0X");
}

/// STRING, UNSTRING and INSPECT: if one item or literal is of class DBCS all are, but the pointers and
/// counts, which are in DBCS characters (HRLHLHDBCS19, HRLHLHDBCS1A, HRLHLHDBCS15). A DBCS item can be
/// where an alphanumeric one can (HRLHLHDBCS01S010), and a DBCS literal where an alphanumeric literal can
/// (HRLHLHDBCS01S014); SPACE is a DBCS literal there (HRLHLHDBCS01U777). The pieces of UNSTRING are moved
/// as by MOVE (HRLHLHDBCS10), padded with DBCS spaces.
#[test]
fn strings() {
    let data = "01 R.\n   05 N PIC N(4).\n01 AB PIC N(2) VALUE N\"日本\".\n01 B PIC N(1) VALUE N\"あ\".\n\
                01 P PIC 99.\n01 C PIC 99.\n01 T PIC 99 VALUE 0.\n01 U1 PIC N(2).\n01 U2 PIC N(2).";
    let procedure = "    MOVE SPACES TO N\n    MOVE 1 TO P\n    STRING AB DELIMITED SIZE B DELIMITED SIZE\n    INTO N WITH POINTER P\n\
                     \x20   DISPLAY R\n    DISPLAY P\n    MOVE SPACES TO N\n    STRING N\"日本あ\" DELIMITED BY N\"あ\" INTO N\n    DISPLAY R\n\
                     \x20   MOVE N\"日あ本\" TO N\n    UNSTRING N DELIMITED BY N\"あ\"\n    INTO U1 COUNT IN C U2 TALLYING IN T\n\
                     \x20   DISPLAY U1 U2\n    DISPLAY C T\n";
    let inspecting = "    MOVE N\"日日本\" TO N\n    MOVE 0 TO T\n    INSPECT N TALLYING T FOR ALL N\"日\"\n    DISPLAY T\n\
                      \x20   INSPECT N REPLACING ALL N\"日\" BY N\"あ\"\n    DISPLAY R\n    INSPECT N REPLACING ALL SPACE BY N\"本\"\n    DISPLAY R\n\
                      \x20   INSPECT N CONVERTING N\"あ\" TO N\"日\"\n    DISPLAY R";
    let expected = bytes(&[
        &NICHI, &HON, &A, &SPACE, b"\n04\n",
        &NICHI, &HON, &SPACE, &SPACE, b"\n",
        &NICHI, &SPACE, &HON, &SPACE, b"\n01", b"02\n",
        b"02\n",
        &A, &A, &HON, &SPACE, b"\n",
        &A, &A, &HON, &HON, b"\n",
        &NICHI, &NICHI, &HON, &HON, b"\n",
    ]);
    assert_eq!(shown(&source("", "", data, &format!("{procedure}{inspecting}")), SJIS), expected);
    let data = "01 N PIC N(2).\n01 X PIC X(4).\n01 T PIC 99.";
    let refused_in = |procedure: &str, expected: &str| refused(&source("", "", data, procedure), Some(Platform::Windows), Some(SJIS), expected);
    refused_in("    STRING \"ab\" DELIMITED SIZE INTO N", "HRLHLHDBCS19");
    refused_in("    STRING N DELIMITED SIZE INTO X", "HRLHLHDBCS19");
    refused_in("    INSPECT X TALLYING T FOR ALL N\"日\"", "HRLHLHDBCS15");
    refused_in("    INSPECT N TALLYING T FOR ALL \"a\"", "HRLHLHDBCS15");
    refused_in("    UNSTRING N DELIMITED BY \"a\" INTO N", "HRLHLHDBCS1A");
    refused_in("    UNSTRING N DELIMITED BY N\"あ\" INTO X", "one is of class DBCS and the other not");
    refused_in("    UNSTRING X DELIMITED BY \"a\" INTO N", "one is of class DBCS and the other not");
}

/// A level 88 of an item of class DBCS has DBCS literals, and only it has them (HRLHLHDBCS0X); SPACE is
/// one (HRLHLHDBCS01U777). The condition compares as relation conditions do (HRLHLHDBCS0ZU902).
#[test]
fn level_88() {
    let data = "01 R.\n   05 N PIC N(2).\n      88 IS-NICHI VALUE N\"日\".\n      88 IS-EMPTY VALUE SPACE.\n      88 IN-RANGE VALUE N\"あ\" THRU N\"日\".";
    let procedure = "    MOVE N\"日\" TO N\n    IF IS-NICHI DISPLAY \"N\" END-IF\n    IF IN-RANGE DISPLAY \"R\" END-IF\n\
                     \x20   SET IS-EMPTY TO TRUE\n    IF IS-EMPTY DISPLAY \"E\" END-IF\n    IF NOT IS-NICHI DISPLAY \"-\" END-IF\n\
                     \x20   SET IS-NICHI TO TRUE\n    DISPLAY R";
    assert_eq!(shown(&source("", "", data, procedure), SJIS), bytes(&[b"N\nR\nE\n-\n", &NICHI, &SPACE, b"\n"]));
    let win = Some(Platform::Windows);
    let program = |data: &str| source("", "", data, "    IF B DISPLAY \"B\" END-IF");
    refused(&program("01 N PIC N(2).\n   88 B VALUE \"ab\"."), win, Some(SJIS), "HRLHLHDBCS0X");
    refused(&program("01 X PIC X(4).\n   88 B VALUE N\"日\"."), win, Some(SJIS), "HRLHLHDBCS0X");
}

/// INITIALIZE: REPLACING DBCS, NATIONAL or NATIONAL-EDITED is for items of class DBCS (HRLHLHDBCS14),
/// which get a DBCS literal or SPACE as by MOVE (HRLHLHDBCS16, HRLHLHDBCS01U777).
#[test]
fn initialize() {
    let data = "01 G.\n   05 N PIC N(2).\n   05 X PIC X(2) VALUE \"ab\".\n01 Y PIC N(1) VALUE N\"あ\".";
    let procedure = "    INITIALIZE G REPLACING DBCS BY N\"日\"\n    DISPLAY G\n    INITIALIZE G REPLACING NATIONAL BY N\"本\"\n    DISPLAY G\n\
                     \x20   INITIALIZE G REPLACING NATIONAL-EDITED BY SPACE\n    DISPLAY G\n    INITIALIZE G REPLACING DBCS BY Y\n    DISPLAY G\n\
                     \x20   INITIALIZE G\n    DISPLAY G";
    let expected = bytes(&[
        &NICHI, &SPACE, b"ab\n",
        &HON, &SPACE, b"ab\n",
        &SPACE, &SPACE, b"ab\n",
        &A, &SPACE, b"ab\n",
        &SPACE, &SPACE, b"  \n",
    ]);
    assert_eq!(shown(&source("", "", data, procedure), SJIS), expected);
    let win = Some(Platform::Windows);
    let refused_in = |procedure: &str, expected: &str| refused(&source("", "", data, procedure), win, Some(SJIS), expected);
    refused_in("    INITIALIZE G REPLACING ALPHANUMERIC BY N\"日\"", "HRLHLHDBCS16");
    refused_in("    INITIALIZE G REPLACING DBCS BY \"ab\"", "HRLHLHDBCS16");
    refused_in("    INITIALIZE G REPLACING DBCS BY N\"日\" NATIONAL BY N\"本\"", "HRLHLHDBCS14");
}

/// A DBCS literal can be where an alphanumeric one can (HRLHLHDBCS01S014): DISPLAY shows its bytes. With
/// ALL it is a figurative constant (HRLHLHDBCS01S012), here in MOVE.
#[test]
fn display_of_literals() {
    assert_eq!(shown(&source("", "", "01 X PIC X.", "    DISPLAY N\"日\" G\"あ\""), SJIS), bytes(&[&NICHI, &A, b"\n"]));
    let data = "01 R.\n   05 N PIC N(3).";
    assert_eq!(shown(&source("", "", data, "    MOVE ALL N\"日あ\" TO N\n    DISPLAY R"), SJIS), bytes(&[&NICHI, &A, &NICHI, b"\n"]));
}

/// A DBCS literal can be where an alphanumeric literal can (HRLHLHDBCS01S014): in EVALUATE as in relation
/// conditions (HRLHLHDBCS0ZU902), with ALL as a figurative constant (HRLHLHDBCS01S012), after STOP
/// (HRLHLHDBCS18), passed BY CONTENT, and in the VALUE of a table.
#[test]
fn literals_where_alphanumeric_ones_go() {
    let data = "01 N PIC N(2) VALUE N\"日\".\n01 T.\n   05 E PIC N(1) OCCURS 3 VALUE N\"本\".";
    let procedure = "    EVALUATE N\n    WHEN N\"あ\" DISPLAY \"A\"\n    WHEN N\"日\" DISPLAY \"N\"\n    END-EVALUATE\n\
                     \x20   EVALUATE N\"日\"\n    WHEN N DISPLAY \"S\"\n    END-EVALUATE\n\
                     \x20   EVALUATE N\n    WHEN N\"あ\" THRU N\"日\" DISPLAY \"R\"\n    END-EVALUATE\n\
                     \x20   MOVE ALL N\"日\" TO N\n    IF N = ALL N\"日\" DISPLAY \"L\" END-IF\n\
                     \x20   IF N NOT = ALL N\"あ\" DISPLAY \"M\" END-IF\n    STOP G\"日\"\n    DISPLAY T";
    let expected = bytes(&[b"N\nS\nR\nL\nM\n", &NICHI, b"\n", &HON, &HON, &HON, b"\n"]);
    assert_eq!(shown(&source("", "", data, procedure), SJIS), expected);
    // BY CONTENT to a program in it, whose parameter is of class DBCS (HRLHLHDBCS12).
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let calling = lines(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL \"S\" USING BY CONTENT N\"日本\"\n    STOP RUN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC N(2).\n\
         PROCEDURE DIVISION USING L.\n    DISPLAY L\n    GOBACK.\nEND PROGRAM S.\nEND PROGRAM T.",
    );
    assert_eq!(shown(&calling, SJIS), bytes(&[&NICHI, &HON, b"\n"]));
}

/// A DBCS literal as the subject of EVALUATE (HRLHLHDBCS01S014) stays one in a partial expression of a WHEN
/// (HRLHLHPDF903), which is compared as the relation condition it abbreviates (HRLHLHDBCS0ZU902): before T0410 it was
/// taken there for an alphanumeric literal and the comparison with the DBCS item refused.
#[test]
fn dbcs_literal_subject_in_a_partial_expression_hrlhlhpdf903() {
    let data = "01 N PIC N(2) VALUE N\"日\".";
    let procedure = "    EVALUATE N\"日\"\n    WHEN = N DISPLAY \"E\"\n    END-EVALUATE\n\
                     \x20   EVALUATE N\"あ\"\n    WHEN NOT = N DISPLAY \"D\"\n    END-EVALUATE\n\
                     \x20   EVALUATE N\"あ\"\n    WHEN > N DISPLAY \"G\"\n    WHEN < N DISPLAY \"L\"\n    END-EVALUATE";
    assert_eq!(shown(&source("", "", data, procedure), SJIS), b"E\nD\nL\n");
}

/// Where a DBCS literal cannot be: in CURRENCY SIGN, ALPHABET and CLASS (HRLHLHDBCS0P).
#[test]
fn literals_which_special_names_refuse() {
    let win = Some(Platform::Windows);
    let cases = [
        ("OBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS K.\nSPECIAL-NAMES.\n    ALPHABET K IS G\"日\".", "    DISPLAY X"),
        ("SPECIAL-NAMES.\n    CLASS K IS G\"日\".", "    IF X IS K DISPLAY X END-IF"),
        ("SPECIAL-NAMES.\n    CURRENCY SIGN IS G\"日\".", "    DISPLAY X"),
    ];
    for (names, procedure) in cases {
        let environment = format!("CONFIGURATION SECTION.\n{names}");
        refused(&source("", &environment, "01 X PIC X.", procedure), win, Some(SJIS), "HRLHLHDBCS0P");
    }
}

/// JUSTIFIED applies to DBCS items too (HRLHLHDBCS0S): what is moved is put on the right, padded with
/// DBCS spaces on the left, and cut on the left, as for an alphanumeric item. A VALUE is not justified.
#[test]
fn justified() {
    let data = "01 N PIC N(3) JUSTIFIED.\n01 G PIC G(2) USAGE DISPLAY-1 JUST RIGHT VALUE G\"日\".";
    let procedure = "    DISPLAY G\n    MOVE N\"日\" TO N\n    DISPLAY N\n    MOVE N\"日あ本日\" TO N\n    DISPLAY N\n\
                     \x20   MOVE G\"あ\" TO G\n    DISPLAY G";
    let expected = bytes(&[&NICHI, &SPACE, b"\n", &SPACE, &SPACE, &NICHI, b"\n", &A, &HON, &NICHI, b"\n", &SPACE, &A, b"\n"]);
    assert_eq!(shown(&source("", "", data, procedure), SJIS), expected);
    // STRING needs a receiving item which is not justified.
    let string = source("", "", "01 N PIC N(3) JUSTIFIED.", "    STRING N\"日\" DELIMITED SIZE INTO N");
    refused(&string, Some(Platform::Windows), Some(SJIS), "cannot be the target of STRING");
}

/// DBCS-edited items: G and B in any order, B a DBCS space put in by simple insertion, and each a
/// character of two bytes (HRLHLHDBCS0T). Edited items are not justified, and N cannot be with B, nor
/// anything but G, B and N in the picture of a DBCS item.
#[test]
fn edited() {
    let data = "01 E PIC GBG USAGE DISPLAY-1.\n01 F PIC G(2)BG USAGE DISPLAY-1 VALUE G\"日あ本日\".";
    let procedure = "    DISPLAY F\n    MOVE G\"日本\" TO E\n    DISPLAY E\n    MOVE G\"あ\" TO E\n    DISPLAY E\n\
                     \x20   MOVE G\"日本あ\" TO F\n    DISPLAY F\n    MOVE SPACE TO E\n    DISPLAY E\n    MOVE ALL G\"本\" TO E\n    DISPLAY E";
    let expected = bytes(&[
        &NICHI, &A, &HON, &NICHI, b"\n", // The VALUE as it is.
        &NICHI, &SPACE, &HON, b"\n",
        &A, &SPACE, &SPACE, b"\n",
        &NICHI, &HON, &SPACE, &A, b"\n",
        &SPACE, &SPACE, &SPACE, b"\n",
        &HON, &SPACE, &HON, b"\n",
    ]);
    assert_eq!(shown(&source("", "", data, procedure), SJIS), expected);
    let win = Some(Platform::Windows);
    refused(&source("", "", "01 E PIC GBG USAGE DISPLAY-1 JUSTIFIED.", "    MOVE SPACE TO E"), win, Some(SJIS), "is edited, and cannot be JUSTIFIED");
    refused(&source("", "", "01 E PIC NBN USAGE DISPLAY-1.", "    MOVE SPACE TO E"), win, Some(SJIS), "B with N, which only G can have (HRLHLHDBCS0T)");
    refused(&source("", "", "01 E PIC GX USAGE DISPLAY-1.", "    MOVE SPACE TO E"), win, Some(SJIS), "can only have G, B and N (HRLHLHDBCS0T)");
    let unstring = source("", "", "01 E PIC GBG USAGE DISPLAY-1.\n01 G PIC G(2) USAGE DISPLAY-1.", "    UNSTRING G INTO E");
    refused(&unstring, win, Some(SJIS), "UNSTRING into the edited E");
}

/// A DBCS literal is the name of a program in CALL and CANCEL, as MF no longer forbids it, nor names of
/// programs of DBCS characters (HRLHLHDBCS12, HRLHLHDBCS13, and HRLHLHDBCS0L for the PROGRAM-ID). That
/// of an item of class DBCS is not taken, as the page does not tell whether its DBCS spaces at the end
/// belong to the name.
#[test]
fn names_of_programs() {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let calling = lines(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL G\"日本\"\n    CALL \"日本\"\n\
         \x20   CANCEL G\"日本\"\n    DISPLAY \"A\"\n    STOP RUN.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. 日本.\nPROCEDURE DIVISION.\n    DISPLAY \"B\"\n    GOBACK.\nEND PROGRAM 日本.\nEND PROGRAM T.",
    );
    assert_eq!(shown(&calling, SJIS), b"B\nB\nA\n");
    let named = source("", "", "01 X PIC X.", "    DISPLAY \"A\"").replace("PROGRAM-ID. T.", "PROGRAM-ID. 日本.");
    assert_eq!(shown(&named, SJIS), b"A\n");
    let item = source("", "", "01 G PIC G(2) USAGE DISPLAY-1 VALUE G\"日本\".", "    CALL G");
    refused(&item, Some(Platform::Windows), Some(SJIS), "which is of class DBCS, as HRLHLHDBCS12 does not tell");
}

/// ASSIGN can have a DBCS literal, as MF no longer forbids it (HRLHLHDBCS0Q): the name of the file is
/// that of its characters, as with an alphanumeric literal of them.
#[test]
fn names_of_files() {
    let file = |to: &str| {
        source("", &format!("INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO {to}."), "01 X PIC X.", "    DISPLAY \"A\"")
            .replace("WORKING-STORAGE SECTION.", "FILE SECTION.\n       FD F.\n       01 R PIC X.\n       WORKING-STORAGE SECTION.")
    };
    let assigned = |to: &str| {
        let programs = lowered(&file(to), Some(Platform::Windows), Some(SJIS)).unwrap();
        match &programs[0].files[0].assigned {
            cobaltite_ir::Operand::Text(t) => t.clone(),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(assigned("G\"日本\""), assigned("\"日本\""));
    // Not the bytes of the DBCS literal in Shift JIS, but those of its characters, here in UTF-8.
    assert_eq!(assigned("G\"日本\""), "日本".as_bytes());
    assert_ne!(assigned("G\"日本\""), bytes(&[&NICHI, &HON]));
}

/// LENGTH of a DBCS item counts its characters: "the length of the data item for all purposes is the number of" its G
/// and B (lhdbcs01.htm of Net Express 5.1 WP1, HRLHLHDBCS01S010), as AMC white paper 074 (MFWPV3-2402-00MFB) counts
/// "２バイト文字項目" in characters; PIC N DISPLAY-1 too. BYTE-LENGTH gives the bytes of a DBCS literal
/// (HRLHLHDBCS01S014) or item. LENGTH of a DBCS literal is the point UNC020 (`dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`).
/// Other functions do not take DBCS literals, as their pages do not tell whether they take the characters by one byte
/// or by two, as REVERSE and UPPER-CASE would have to.
#[test]
fn lengths() {
    let data = "01 G PIC G(3) USAGE DISPLAY-1.\n01 N PIC N(3) USAGE DISPLAY-1.\n01 L PIC 99.";
    let procedure = "    MOVE FUNCTION LENGTH(G) TO L\n    DISPLAY L\n    MOVE FUNCTION LENGTH(N) TO L\n    DISPLAY L\n\
                     \x20   MOVE FUNCTION LENGTH(G(2:2)) TO L\n    DISPLAY L\n\
                     \x20   MOVE FUNCTION BYTE-LENGTH(G\"日\") TO L\n    DISPLAY L\n    MOVE FUNCTION BYTE-LENGTH(G) TO L\n    DISPLAY L";
    assert_eq!(shown(&source("", "", data, procedure), SJIS), b"03\n03\n02\n02\n06\n");
    // A reference modification with a variable length is measured when the program runs (NationalLength of the runtime):
    // characters too, 2 of G(2:K) with K = 2, and 3 of G(1:K) after K = 3.
    let varying = "    MOVE FUNCTION LENGTH(G(2:K)) TO L\n    DISPLAY L\n    MOVE 3 TO K\n    MOVE FUNCTION LENGTH(G(1:K)) TO L\n    DISPLAY L";
    assert_eq!(shown(&source("", "", &format!("{data}\n01 K PIC 9 VALUE 2."), varying), SJIS), b"02\n03\n");
    let reverse = source("", "", "01 X PIC X(4).", "    MOVE FUNCTION REVERSE(G\"日本\") TO X");
    refused(&reverse, Some(Platform::Windows), Some(SJIS), "only in VALUE, MOVE, relation conditions");
}

/// The VALUE of a DBCS item is a DBCS literal or SPACE (HRLHLHDBCS0X, HRLHLHDBCS01U777). A quoted literal is
/// alphanumeric, also with DBCS characters in it (HRLHLHDBCS01S015), and quoted NCHAR literals need the
/// directive NCHAR, which excludes DBCS (HRCDRHCDIR4J): the refusal says so and names G"..." and N"...".
#[test]
fn dbcs_value_quoted_literal_message_hrlhlhdbcs01s015() {
    let data = "01 N PIC N(2) VALUE \"日本\".";
    let e = lowered(&source("", "", data, "    DISPLAY N"), Some(Platform::Windows), Some(SJIS)).unwrap_err();
    let expected = "an item of class DBCS needs a DBCS literal (G\"...\" or N\"...\") or SPACE as its VALUE (HRLHLHDBCS0X, \
                    HRLHLHDBCS01U777): a quoted literal is alphanumeric even with DBCS characters (HRLHLHDBCS01S015), and \
                    quoted NCHAR literals need the directive NCHAR, which excludes DBCS (HRCDRHCDIR4J)";
    assert!(e.iter().any(|e| e.contains(expected)), "{e:?}");
    let alphanumeric = "01 G PIC G(2) USAGE DISPLAY-1 VALUE 'ab'.";
    refused(&source("", "", alphanumeric, "    DISPLAY G"), Some(Platform::Windows), Some(SJIS), "HRLHLHDBCS01S015");
}

/// NCHAR"2", NCHAR and JAPANESE are accepted (HRCDRHCDIR4J, HRCDRHCDIR8V): PIC N is of class NCHAR, two bytes
/// a character, whatever DBCS is, and NCHAR"2" sets DBSPACE, so the DBCS space is that of the code set, X"8140"
/// in Shift JIS and X"A1A1" in EUC (HRCDRHCDIR2J, HRLHLHEDBC0N). A VALUE is an NCHAR literal or SPACE
/// (HRLHLHEDBC0P); a program without PIC N runs as without the directive.
#[test]
fn nchar2_option_accepted_sets_dbspace() {
    let data = "01 R.\n   05 N PIC N(3) VALUE N\"日\".";
    for set in ["NCHAR\"2\"", "NCHAR", "JAPANESE", "NODBSPACE NCHAR\"2\""] {
        // On UNIX too, where the level of DBCS is not known without DBCS in the program.
        let programs = lowered(&source(set, "", data, "    DISPLAY R"), Some(Platform::Unix), Some(SJIS)).unwrap();
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        assert_eq!(out, bytes(&[&NICHI, &SPACE, &SPACE, b"\n"]), "{set}");
    }
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, "    DISPLAY R"), "EUC-JP"), bytes(&[&[0xC6, 0xFC], &[0xA1, 0xA1], &[0xA1, 0xA1], b"\n"]));
    let plain = source("NCHAR\"2\"", "", "01 X PIC X(3) VALUE 'abc'.", "    DISPLAY X");
    assert_eq!(shown(&plain, SJIS), b"abc\n");
    // NCHAR"1" is for compatibility with earlier Nihongo products, whose rules no page describes (HRCDRHCDIR4J).
    refused(&source("NCHAR\"1\"", "", data, "    DISPLAY R"), Some(Platform::Windows), Some(SJIS), "HRCDRHCDIR4J");
    // HRLHLHEDBC0P: the VALUE of an NCHAR item is an NCHAR literal, which an alphanumeric literal is not.
    let expected = "N is of class NCHAR, and its VALUE has to be an NCHAR literal, such as N\"...\", or SPACE (HRLHLHEDBC0P)";
    refused(&source("NCHAR\"2\"", "", "01 N PIC N(2) VALUE 'ab'.", "    DISPLAY N"), Some(Platform::Windows), Some(SJIS), expected);
}

/// NCHAR"2": the VALUE of an item of class NCHAR is an NCHAR literal (HRLHLHEDBC0P), with its own message, not
/// that of the directive DBCS. A quoted literal of DBCS characters only is one by Net Express 5.1 WP1
/// (lhedbc01.htm "NCHAR Literals") but alphanumeric by the DBCS chapter, to which Visual COBOL sends the literals of
/// the NCHAR chapter (HRLHLHEDBC01S010, HRLHLHDBCS01S015); ZERO, HIGH-VALUE, LOW-VALUE and QUOTE are NCHAR literals
/// by Net Express 5.1 WP1 ("Figurative Constants") but only SPACE by the DBCS chapter (HRLHLHDBCS01U777): refused for
/// `MF`, the last version, as from 3.0 (see `nchar2_value_by_version_hrlhlhedbc01_s012` for 2.3 Update 2 and before).
#[test]
fn nchar2_value_needs_nchar_literal_hrlhlhedbc0p() {
    let win = Some(Platform::Windows);
    let value = |v: &str| source("NCHAR\"2\"", "", &format!("01 N PIC N(2) VALUE {v}."), "    DISPLAY N");
    let quoted = "not supported: a quoted literal as the VALUE of N, which is of class NCHAR and needs an NCHAR literal (HRLHLHEDBC0P)";
    // The literal in Shift JIS, as the source has it.
    let e = lowered_sjis(&value("\"日本\"")).unwrap_err();
    assert!(e.iter().any(|e| e.contains(quoted)), "{e:?}");
    assert!(e.iter().any(|e| e.contains("(HRLHLHEDBC01S010), where a quoted literal is alphanumeric even with DBCS characters only (HRLHLHDBCS01S015)")), "{e:?}");
    assert!(!e.iter().any(|e| e.contains("need the directive NCHAR")), "{e:?}");
    for figurative in ["ZERO", "HIGH-VALUE", "LOW-VALUE", "QUOTE"] {
        let expected = format!("not supported: {figurative} as the VALUE of N, which is of class NCHAR and needs an NCHAR literal (HRLHLHEDBC0P)");
        refused(&value(figurative), win, Some(SJIS), &expected);
    }
    assert_eq!(shown(&value("N\"日本\""), SJIS), bytes(&[&NICHI, &HON, b"\n"]));
    assert_eq!(shown(&value("SPACE"), SJIS), bytes(&[&SPACE, &SPACE, b"\n"]));
}

/// NCHAR"2" by the version: up to level 15, the products before Visual COBOL, a quoted literal of DBCS characters only is
/// an NCHAR literal (MF COBOL 3.2, Server Express 4.0 SP2, Net Express 5.0 and 5.1 WP1, "NCHAR Literals"), so it is the
/// VALUE of an NCHAR item (s030), padded with DBCS spaces and not longer than the item. From Visual COBOL 2.1, level 16,
/// it is alphanumeric: the old reading is "a defect fixed in Visual COBOL" (AMC white paper "Visual COBOL アプリケーション
/// 互換性ガイド", 2025-12, section 6.1 item 2), which corrects the Japanese HRLHLHEDBC01 of 2.1 to 2.3 Update 2 ("NCHAR
/// 定数", s012, s013), so it is refused from 2.1. Up to level 18 ZERO, HIGH-VALUE, LOW-VALUE and QUOTE are NCHAR
/// literals with the values of the table "表意定数の値" (s015, s016), of which the white paper says nothing: X"824F",
/// X"FFFF", X"0000", X"818D" in Shift JIS, X"A3B0" and X"A1ED" for ZERO and QUOTE in EUC. Refused: QUOTE with APOST and HIGH-VALUE with a PROGRAM COLLATING
/// SEQUENCE, for which the table gives no value, ALL with a literal, a literal with characters of one byte, and, as s012
/// defines an NCHAR literal by its form, a hexadecimal literal, a concatenation expression and a symbolic character. From
/// 3.0 the Japanese HRLHLHEDBC01S010 sends the literals to the DBCS chapter, where a quoted literal is alphanumeric
/// (HRLHLHDBCS01S015) and only SPACE is a DBCS literal (HRLHLHDBCS01U777): refused at 3.0 and 12.0. Under the directive
/// DBCS a quoted literal stays alphanumeric in every version (HRLHLHDBCS01S015, HRCDRHCDIR4J).
/// The manuals disagree at 2.1: the English Enterprise Developer 2.1 has already put HRLHLHEDBC01S010 "Literals" under
/// the DBCS chapter (HRLHLHDBCS01), and only cross-references it, without defining an NCHAR literal. The explicit text of
/// the Japanese 2.x pages, with which Net Express 5.1 WP1 and the English manuals before agree, decides up to level 18
/// for the figurative constants (PM decision, T0390); for the quoted literal the white paper decides (T0428). MF:VC-2.3-U1
/// and VC-2.3-U2 follow by their level.
#[test]
fn nchar2_value_by_version_hrlhlhedbc01_s012() {
    let win = Some(Platform::Windows);
    let program = |set: &str, data: &str| source(set, "", data, "    DISPLAY N");
    let value = |v: &str| program("NCHAR\"2\"", &format!("01 N PIC N(3) VALUE {v}."));
    let run_at = |syntax: &str, source: &str, encoding: &str| -> Vec<u8> {
        let programs = lowered_with(source, win, Some(encoding), false, Some(syntax)).unwrap_or_else(|e| panic!("{syntax}: {e:?}"));
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        out
    };
    let refused_at = |syntax: &str, source: &str, expected: &str| {
        let e = lowered_with(source, win, Some(SJIS), false, Some(syntax)).unwrap_err();
        assert!(e.iter().any(|e| e.contains(expected)), "{syntax}: {expected}: {e:?}");
    };
    // The quoted literal: an NCHAR literal for the products before Visual COBOL (levels up to 15; white paper 6.1-2).
    for syntax in ["MF:NE-5.1", "MF:SX-4.0-SP2", "MF:COBOL-3.2", "MF:LEVEL-12", "MF:LEVEL-15"] {
        assert_eq!(run_at(syntax, &value("\"日本\""), SJIS), bytes(&[&NICHI, &HON, &SPACE, b"\n"]), "{syntax}");
    }
    // From Visual COBOL 2.1 (level 16) alphanumeric (white paper 6.1-2), so refused, with the white paper named.
    for syntax in ["MF:VC-2.1", "MF:LEVEL-16", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0", "MF:VC-12.0"] {
        let expected = "a defect fixed in Visual COBOL, where it is alphanumeric (AMC white paper \"Visual COBOL アプリケーション互換性ガイド\", 6.1 item 2; by item 1 `PIC G(10) VALUE \"あいう\"` then has an alphanumeric literal";
        refused_at(syntax, &value("\"日本\""), expected);
    }
    // ZERO: an NCHAR literal at 2.1 to 2.3 Update 2 (levels 16 to 18), and by the English manuals before (levels up to 12).
    for syntax in ["MF:VC-2.1", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-18", "MF:NE-5.1", "MF:SX-4.0-SP2", "MF:COBOL-3.2"] {
        assert_eq!(run_at(syntax, &value("ZERO"), SJIS), bytes(&[&[0x82, 0x4F], &[0x82, 0x4F], &[0x82, 0x4F], b"\n"]), "{syntax}");
    }
    let ff = [0xFF, 0xFF];
    let zz = [0x00, 0x00];
    let q = [0x81, 0x8D];
    assert_eq!(run_at("MF:VC-2.3", &value("HIGH-VALUE"), SJIS), bytes(&[&ff, &ff, &ff, b"\n"]));
    assert_eq!(run_at("MF:VC-2.3", &value("LOW-VALUES"), SJIS), bytes(&[&zz, &zz, &zz, b"\n"]));
    assert_eq!(run_at("MF:VC-2.3", &value("QUOTE"), SJIS), bytes(&[&q, &q, &q, b"\n"]));
    // EUC: the literal in EUC (an NCHAR literal up to level 15), and the EUC values of ZERO and QUOTE.
    assert_eq!(run_at("MF:NE-5.1", &value("\"日\""), "EUC-JP"), bytes(&[&[0xC6, 0xFC], &[0xA1, 0xA1], &[0xA1, 0xA1], b"\n"]));
    assert_eq!(run_at("MF:VC-2.3", &value("ZERO"), "EUC-JP"), bytes(&[&[0xA3, 0xB0], &[0xA3, 0xB0], &[0xA3, 0xB0], b"\n"]));
    assert_eq!(run_at("MF:VC-2.3", &value("QUOTE"), "EUC-JP"), bytes(&[&[0xA1, 0xED], &[0xA1, 0xED], &[0xA1, 0xED], b"\n"]));
    // s030: not longer than the item.
    refused_at("MF:NE-5.1", &program("NCHAR\"2\"", "01 N PIC N(1) VALUE \"日本\"."), "the VALUE is longer than the item");
    // Refused at 2.3 too: what the table gives no value for, ALL, and characters of one byte.
    refused_at("MF:VC-2.3", &program("NCHAR\"2\" APOST", "01 N PIC N(2) VALUE QUOTE."), "not supported: QUOTE with APOST as the VALUE of N, which is of class NCHAR");
    let sequence = source(
        "NCHAR\"2\"",
        "CONFIGURATION SECTION.\nOBJECT-COMPUTER. X PROGRAM COLLATING SEQUENCE IS S.\nSPECIAL-NAMES.\n    ALPHABET S IS 148, 131.",
        "01 N PIC N(2) VALUE HIGH-VALUE.",
        "    DISPLAY N",
    );
    refused_at("MF:VC-2.3", &sequence, "in a program with a PROGRAM COLLATING SEQUENCE: HIGH-VALUE and LOW-VALUE are then the highest and lowest character");
    refused_at("MF:VC-2.3", &value("ALL \"日\""), "not supported: ALL with a literal as the VALUE of N, which is of class NCHAR");
    refused_at("MF:VC-2.3", &value("\"a日\""), "N is of class NCHAR, and its VALUE has to be an NCHAR literal, such as N\"...\", or SPACE (HRLHLHEDBC0P)");
    // s012 defines an NCHAR literal by its form, a quoted string: a hexadecimal literal of DBCS bytes, and a
    // concatenation expression (HRLHLHCLANU014F006), also with an X part, are not one, at 5.1 WP1, 2.3 nor 3.0.
    for syntax in ["MF:NE-5.1", "MF:VC-2.3", "MF:VC-3.0"] {
        let hex = "not supported: X\"93FA967B\" as the VALUE of N, which is of class NCHAR and needs an NCHAR literal (HRLHLHEDBC0P): a \
                   hexadecimal literal is alphanumeric whatever its bytes; an NCHAR literal is a string of DBCS characters between quotation \
                   marks or apostrophes (the Japanese HRLHLHEDBC01 of Enterprise Developer 2.1 to 2.3 Update 2, \"NCHAR 定数\", s012)";
        refused_at(syntax, &value("X\"93FA967B\""), hex);
        for joined in ["\"日\" & \"本\"", "\"日\" & X\"967B\""] {
            refused_at(syntax, &value(joined), "a concatenation expression joins alphanumeric or national operands (HRLHLHCLANU014F006)");
        }
    }
    // A constant-name stands for the literal of its VALUE (GUID-286A88B5); whose form is not traced, so refused.
    let constant = program("NCHAR\"2\"", "78 K VALUE \"日本\".\n01 N PIC N(2) VALUE K.");
    refused_at("MF:VC-2.3", &constant, "not supported: K as the VALUE of N, which is of class NCHAR and needs an NCHAR literal (HRLHLHEDBC0P): a constant-name stands for the literal of its VALUE (GUID-286A88B5), which is not traced here");
    // A symbolic character is no NCHAR literal, with its own message (not that of QUOTE).
    let symbolic = source("NCHAR\"2\"", "CONFIGURATION SECTION.\nSPECIAL-NAMES.\n    SYMBOLIC CHARACTERS SQ IS 40.", "01 N PIC N(2) VALUE SQ.", "    DISPLAY N");
    for syntax in ["MF:VC-2.3", "MF:VC-12.0"] {
        let e = lowered_with(&symbolic, win, Some(SJIS), false, Some(syntax)).unwrap_err();
        assert!(e.iter().any(|e| e.contains("not supported: SQ as the VALUE of N") && e.contains("a symbolic character is a character of one byte")), "{syntax}: {e:?}");
        assert!(!e.iter().any(|e| e.contains("QUOTE with APOST")), "{syntax}: {e:?}");
    }
    // From 3.0 refused, also at 12.0.
    for syntax in ["MF:VC-3.0", "MF:VC-12.0", "MF:LEVEL-19"] {
        refused_at(syntax, &value("\"日本\""), "from 3.0 the literals of the NCHAR chapter are those of the DBCS chapter (HRLHLHEDBC01S010)");
        refused_at(syntax, &value("ZERO"), "not supported: ZERO as the VALUE of N, which is of class NCHAR and needs an NCHAR literal (HRLHLHEDBC0P)");
    }
    // Under DBCS, in every version, a quoted literal is alphanumeric.
    let dbcs = program("DBCS\"3\"", "01 N PIC N(2) VALUE \"日本\".");
    for syntax in ["MF:VC-2.3", "MF:VC-12.0"] {
        refused_at(syntax, &dbcs, "a quoted literal is alphanumeric even with DBCS characters (HRLHLHDBCS01S015)");
    }
}

/// NCHAR"2", outside VALUE: a quoted literal of DBCS characters only is alphanumeric from Visual COBOL 2.1, level 16, and
/// an NCHAR literal in the products before (AMC white paper "Visual COBOL アプリケーション互換性ガイド", 2025-12, section
/// 6.1 item 2; Net Express 5.1 WP1 lhedbc01.htm "NCHAR Literals"). The example of the white paper, `IF A-WK = "あいう"`
/// after `MOVE "あいう" TO A-WK` with A-WK PIC X(08), is true in Visual COBOL, as the literal is padded with spaces of one
/// byte; in the old products it is false, the literal padded with DBCS spaces. That is one case, not the rule for NCHAR
/// literals compared with alphanumeric items, which no page gives (HRLHLHEDBC0T pads only DBCS operands): refused up to
/// level 15, as N"あいう" is. Where it is an NCHAR literal it is compared with an NCHAR item (HRLHLHEDBC0T) and moved to a
/// JUSTIFIED one (HRLHLHEDBC0Y S2); from 2.1 neither. Without NCHAR it is alphanumeric in every version.
#[test]
fn nchar2_quoted_dbcs_literal_white_paper_6_1_2() {
    let win = Some(Platform::Windows);
    let run_at = |syntax: Option<&str>, source: &str| -> Vec<u8> {
        let programs = lowered_with(source, win, Some(SJIS), false, syntax).unwrap_or_else(|e| panic!("{syntax:?}: {e:?}"));
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        out
    };
    let refused_at = |syntax: &str, source: &str, expected: &str| {
        let e = lowered_with(source, win, Some(SJIS), false, Some(syntax)).unwrap_err();
        assert!(e.iter().any(|e| e.contains(expected)), "{syntax}: {expected}: {e:?}");
    };
    let example = "    MOVE \"あいう\" TO A-WK\n    IF A-WK = \"あいう\"\n        DISPLAY \"TRUE\"\n    ELSE\n        DISPLAY \"FALSE\"\n    END-IF";
    let white_paper = |set: &str| source(set, "", "01 A-WK PIC X(08).", example);
    // Visual COBOL: true.
    for syntax in [Some("MF:VC-2.1"), Some("MF:LEVEL-16"), Some("MF:VC-2.3-U2"), Some("MF:VC-3.0"), Some("MF:VC-12.0"), None] {
        assert_eq!(run_at(syntax, &white_paper("NCHAR\"2\"")), b"TRUE\n", "{syntax:?}");
    }
    // The products before: an NCHAR literal compared with an alphanumeric item, refused with the white paper named.
    let expected = "comparing a DBCS literal with what is not an item of class DBCS (HRLHLHDBCS0ZU902): with NCHAR, up to level 15 a quoted \
                    literal of DBCS characters only is an NCHAR literal too, as the products before Visual COBOL took it (AMC white paper \
                    \"Visual COBOL アプリケーション互換性ガイド\", 6.1 item 2)";
    for syntax in ["MF:NE-5.1", "MF:SX-4.0-SP2", "MF:COBOL-3.2", "MF:LEVEL-15"] {
        refused_at(syntax, &white_paper("NCHAR\"2\""), expected);
    }
    // Without NCHAR it is alphanumeric, also at 5.1 WP1.
    assert_eq!(run_at(Some("MF:NE-5.1"), &white_paper("")), b"TRUE\n");
    // With an NCHAR item: compared, padded with DBCS spaces, and moved to a JUSTIFIED item, up to level 15.
    let data = "01 N PIC N(2) VALUE N\"日\".\n01 J PIC N(3) JUSTIFIED.";
    let procedure = "    IF N = \"日\" DISPLAY \"EQ\" END-IF\n    MOVE \"日\" TO J\n    DISPLAY J\n    DISPLAY \"あいう\"";
    let nchar = source("NCHAR\"2\"", "", data, procedure);
    let expected = bytes(&[b"EQ\n", &SPACE, &SPACE, &NICHI, b"\n", &A, &[0x82, 0xA2], &[0x82, 0xA4], b"\n"]);
    for syntax in ["MF:NE-5.1", "MF:COBOL-3.2"] {
        assert_eq!(run_at(Some(syntax), &nchar), expected, "{syntax}");
    }
    // ALL with it is ALL with an NCHAR literal, as ALL N"日" is.
    for value in ["ALL \"日\"", "ALL N\"日\""] {
        let all = source("NCHAR\"2\"", "", &format!("01 N PIC N(3) VALUE {value}."), "    DISPLAY N");
        assert_eq!(run_at(Some("MF:NE-5.1"), &all), bytes(&[&NICHI, &NICHI, &NICHI, b"\n"]), "{value}");
    }
    // HRLHLHEDBC0Y G2: moved to an alphanumeric item it keeps its bytes, padded with spaces of one byte, at 5.1 WP1 as at 2.1.
    let moved = source("NCHAR\"2\"", "", "01 A-WK PIC X(08).", "    MOVE \"あいう\" TO A-WK\n    DISPLAY A-WK \"|\"");
    for syntax in ["MF:NE-5.1", "MF:VC-2.1"] {
        assert_eq!(run_at(Some(syntax), &moved), bytes(&[&A, &[0x82, 0xA2], &[0x82, 0xA4], b"  |\n"]), "{syntax}");
    }
    // The value of a level 88 whose item is not of class NCHAR is an alphanumeric literal (Net Express 5.1 WP1
    // lhedbc0s.htm "Condition-name"; the Japanese HRLHLHEDBC01 of 2.3 Update 2).
    let named = source(
        "NCHAR\"2\"",
        "",
        "01 X PIC X(4).\n   88 C VALUE \"日本\".",
        "    MOVE \"日本\" TO X\n    IF C DISPLAY \"C\" END-IF\n    MOVE SPACES TO X\n    SET C TO TRUE\n    DISPLAY X",
    );
    for syntax in ["MF:NE-5.1", "MF:VC-2.1"] {
        assert_eq!(run_at(Some(syntax), &named), bytes(&[b"C\n", &NICHI, &HON, b"\n"]), "{syntax}");
    }
    // STRING, UNSTRING and INSPECT: all operands are NCHAR if one is (HRLHLHEDBC0X, HRLHLHEDBC10, HRLHLHEDBC11), so
    // with alphanumeric items refused up to level 15, and alphanumeric from 2.1.
    let strings = "01 X PIC X(4) VALUE X\"93FA967B\".\n01 Y PIC X(4).\n01 K PIC 9(2) VALUE 0.";
    let statements = [
        ("    STRING \"日\" X DELIMITED BY SIZE INTO Y\n    DISPLAY Y", bytes(&[&NICHI, &NICHI, b"\n"])),
        ("    UNSTRING X DELIMITED BY \"本\" INTO Y\n    DISPLAY Y", bytes(&[&NICHI, b"  \n"])),
        ("    INSPECT X TALLYING K FOR ALL \"日\"\n    DISPLAY K", b"01\n".to_vec()),
    ];
    for (statement, shown) in statements {
        let program = source("NCHAR\"2\"", "", strings, statement);
        refused_at("MF:NE-5.1", &program, "if one item or literal of this statement is of class DBCS, all are");
        assert_eq!(run_at(Some("MF:VC-2.1"), &program), shown, "{statement}");
    }
    // N"..." compared with an alphanumeric item: refused at every level, without the note on quoted literals.
    let n = source("NCHAR\"2\"", "", "01 A-WK PIC X(08).", "    IF A-WK = N\"あいう\" DISPLAY \"T\" END-IF");
    for syntax in ["MF:NE-5.1", "MF:VC-2.1"] {
        let e = lowered_with(&n, win, Some(SJIS), false, Some(syntax)).unwrap_err();
        assert!(e.iter().any(|e| e.contains("comparing a DBCS literal with what is not an item of class DBCS (HRLHLHDBCS0ZU902)")), "{syntax}: {e:?}");
        assert!(!e.iter().any(|e| e.contains("6.1 item 2")), "{syntax}: {e:?}");
    }
    for syntax in ["MF:VC-2.1", "MF:VC-12.0"] {
        let compared = source("NCHAR\"2\"", "", data, "    IF N = \"日\" DISPLAY \"EQ\" END-IF");
        refused_at(syntax, &compared, "a quoted literal is alphanumeric even with DBCS characters (HRLHLHDBCS01S015)");
        let moved = source("NCHAR\"2\"", "", data, "    MOVE \"日\" TO J");
        refused_at(syntax, &moved, "J is JUSTIFIED and of class NCHAR, so what is moved to it has to be of class NCHAR (HRLHLHEDBC0Y S2)");
    }
}

/// LENGTH and BYTE-LENGTH of a quoted literal of DBCS characters only (AMC white paper "Visual COBOL
/// アプリケーション互換性ガイド", 6.1 item 2). From 2.1 with NCHAR, and at every level without it, it is an alphanumeric
/// literal, a mixed literal of "category alphanumeric" (lhedbc01.htm), whose length LENGTH gives in alphanumeric
/// character positions, bytes (HRLHLHPDF70O, lhpdf70o.htm): 4 for two characters, and 10 for "あいうえお" in Shift JIS as
/// in AMC white paper 074 (MFWPV3-2402-00MFB). Up to level 15 with NCHAR it is an NCHAR literal, the point UNC020
/// (`dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o`). BYTE-LENGTH is not a function of the levels up to 12 and not
/// known for 13 to 15 (it came with 6.0, level 21, GUID-60E2DD1E); from there the literal is alphanumeric.
#[test]
fn nchar2_quoted_dbcs_literal_length_white_paper_6_1_2() {
    let win = Some(Platform::Windows);
    let run_at = |syntax: Option<&str>, source: &str| -> Vec<u8> {
        let programs = lowered_with(source, win, Some(SJIS), false, syntax).unwrap_or_else(|e| panic!("{syntax:?}: {e:?}"));
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        out
    };
    let refused_at = |syntax: &str, source: &str, expected: &str| {
        let e = lowered_with(source, win, Some(SJIS), false, Some(syntax)).unwrap_err();
        assert!(e.iter().any(|e| e.contains(expected)), "{syntax}: {expected}: {e:?}");
    };
    let data = "01 L PIC 99.";
    let lengths = "    MOVE FUNCTION LENGTH(\"日本\") TO L\n    DISPLAY L\n    IF FUNCTION LENGTH(\"日本\") = 4 DISPLAY \"EQ\" END-IF";
    let program = source("NCHAR\"2\"", "", data, lengths);
    for syntax in [Some("MF:VC-2.1"), Some("MF:VC-3.0"), None] {
        assert_eq!(run_at(syntax, &program), b"04\nEQ\n", "{syntax:?}");
    }
    // Without NCHAR a mixed literal, alphanumeric, at every level (HRLHLHDBCS01S015; white paper 074).
    let mixed = source("", "", data, "    MOVE FUNCTION LENGTH(\"日本\") TO L\n    DISPLAY L\n    MOVE FUNCTION LENGTH(\"あいうえお\") TO L\n    DISPLAY L");
    for syntax in [Some("MF:NE-5.1"), Some("MF:LEVEL-15"), Some("MF:VC-2.1"), None] {
        assert_eq!(run_at(syntax, &mixed), b"04\n10\n", "{syntax:?}");
    }
    let byte_length = source("NCHAR\"2\"", "", data, "    MOVE FUNCTION BYTE-LENGTH(\"日本\") TO L\n    DISPLAY L");
    refused_at("MF:NE-5.1", &byte_length, "BYTE-LENGTH");
    refused_at("MF:LEVEL-15", &byte_length, "not supported: FUNCTION BYTE-LENGTH, as whether Micro Focus level 15 has it is not known");
    assert_eq!(run_at(None, &byte_length), b"04\n");
}

/// LENGTH of a DBCS literal (G"...", N"..." under DBCS) or an NCHAR literal (N"..." under NCHAR, and up to level 15 a
/// quoted literal of DBCS characters only) is the point UNC020: the Returned Values of LENGTH name only an "alphanumeric
/// literal" and a "national literal" (HRLHLHPDF70O; lhpdf70o.htm of Net Express 5.1 WP1), and the chapters of DBCS and
/// NCHAR tell only where these literals can be used (HRLHLHDBCS01S014; lhedbc01.htm "Category of NCHAR Literals";
/// docs/evidence/README.md#length-nchar-t0443). Refused by default at the function, before anything runs, up to 15 and
/// from 16; with `unguaranteed` characters, 2 for two, with the warning; `measured` refuses, as MF has no source.
#[test]
fn dbcs_and_nchar_literal_length_unc020_hrlhlhpdf70o() {
    let win = Some(Platform::Windows);
    let point = "(UNC020 unspecified.national.length-of-dbcs-literal-mf, unknown:";
    let place = "not supported: FUNCTION LENGTH of a DBCS or NCHAR literal, as no page tells whether it counts characters or bytes: the \
                 Returned Values of LENGTH name only an \"alphanumeric literal\" and a \"national literal\" (HRLHLHPDF70O";
    let cases = [
        ("NCHAR\"2\"", "N\"日本\"", "MF:NE-5.1"),
        ("NCHAR\"2\"", "\"日本\"", "MF:NE-5.1"),
        ("NCHAR\"2\"", "\"日本\"", "MF:LEVEL-15"),
        ("NCHAR\"2\"", "N\"日本\"", "MF:VC-2.1"),
        ("NCHAR\"2\"", "N\"日本\"", "MF:VC-12.0"),
        ("DBCS\"3\"", "G\"日本\"", "MF:VC-2.1"),
        ("DBCS\"3\"", "N\"日本\"", "MF:VC-12.0"),
    ];
    for (set, literal, syntax) in cases {
        let program = source(set, "", "01 L PIC 99.", &format!("    DISPLAY \"BEFORE\"\n    MOVE FUNCTION LENGTH({literal}) TO L\n    DISPLAY L"));
        let e = lowered_with(&program, win, Some(SJIS), false, Some(syntax)).unwrap_err();
        assert!(e.iter().any(|e| e.contains(place) && e.contains(point)), "{set} {literal} {syntax}: {e:?}");
        for levels in [&["UNC020=unguaranteed"][..], &["UNC=unguaranteed"], &["unguaranteed"]] {
            let programs = lowered_with_policy(&program, win, Some(SJIS), false, Some(syntax), levels).unwrap_or_else(|e| panic!("{levels:?}: {e:?}"));
            let notices: Vec<&str> = programs[0].unspecified_notices.iter().map(|n| n.code.as_str()).collect();
            // `unguaranteed` alone also takes the points of run-time rules (URR...).
            assert!(notices.contains(&"UNC020") && notices.iter().all(|c| *c == "UNC020" || c.starts_with("URR")), "{set} {literal} {syntax} {levels:?}: {notices:?}");
            let mut out = Vec::new();
            run(&programs, &mut out, &mut Vec::new()).unwrap();
            assert_eq!(out, b"BEFORE\n02\n", "{set} {literal} {syntax} {levels:?}");
        }
        let e = lowered_with_policy(&program, win, Some(SJIS), false, Some(syntax), &["measured"]).unwrap_err();
        assert!(e.iter().any(|e| e.contains(point) && e.contains("measured was asked, but no source may be measured for MF")), "{e:?}");
    }
}

/// LENGTH of an item of class NCHAR counts its characters: each N, B, / or 0 is "one 2-byte character position", and
/// "except where otherwise stated, the length of the data item for all purposes is the number of" them (lhedbc01.htm
/// of Net Express 5.1 WP1; HRLHLHEDBC01; COBOL 3.2 additional-topics-45), as AMC white paper 074 (MFWPV3-2402-00MFB)
/// counts "２バイト文字項目" in characters (docs/evidence/README.md#length-nchar-t0443). At every level, with NCHAR"2"
/// and NCHAR without a value; BYTE-LENGTH gives the bytes. Also at COBOL 3.2, whose refusal is only for DBCS.
#[test]
fn nchar_item_length_characters_lhedbc01_white_paper_074() {
    let win = Some(Platform::Windows);
    let data = "01 N PIC N(3).\n01 E PIC NBN.\n01 U PIC N(2) USAGE NCHAR.\n01 L PIC 99.";
    let procedure = "    MOVE FUNCTION LENGTH(N) TO L\n    DISPLAY L\n    MOVE FUNCTION LENGTH(E) TO L\n    DISPLAY L\n\
                     \x20   MOVE FUNCTION LENGTH(U) TO L\n    DISPLAY L\n    IF FUNCTION LENGTH(N) = 3 DISPLAY \"EQ\" END-IF";
    for set in ["NCHAR\"2\"", "NCHAR"] {
        for syntax in [Some("MF:COBOL-3.2"), Some("MF:NE-5.1"), Some("MF:LEVEL-15"), Some("MF:VC-2.1"), None] {
            let programs = lowered_with(&source(set, "", data, procedure), win, Some(SJIS), false, syntax).unwrap_or_else(|e| panic!("{set} {syntax:?}: {e:?}"));
            let mut out = Vec::new();
            run(&programs, &mut out, &mut Vec::new()).unwrap();
            assert_eq!(out, b"03\n03\n02\nEQ\n", "{set} {syntax:?}");
        }
    }
    let bytes = source("NCHAR\"2\"", "", data, "    MOVE FUNCTION BYTE-LENGTH(N) TO L\n    DISPLAY L");
    let programs = lowered_with(&bytes, win, Some(SJIS), false, None).unwrap();
    let mut out = Vec::new();
    run(&programs, &mut out, &mut Vec::new()).unwrap();
    assert_eq!(out, b"06\n");
}

/// COBOL 3.2: the argument of LENGTH "For MF only: It must not be DBCS" (Language Reference, Issue 14, HP MPE/iX 5.0
/// reprint, language-reference-48.htm): an item of class DBCS or a DBCS literal is refused at MF:COBOL-3.2, before anything
/// runs; from NE 3.0 an item counts its characters (`lengths`).
#[test]
fn length_dbcs_refused_mf32_language_reference_48() {
    let win = Some(Platform::Windows);
    let expected = "LENGTH cannot have an item or literal of class DBCS as its argument in Micro Focus COBOL 3.2: \"For MF only: It must \
                    not be DBCS\" (COBOL 3.2 Language Reference, Issue 14, \"LENGTH\", language-reference-48.htm)";
    let data = "01 G PIC G(3) USAGE DISPLAY-1.\n01 L PIC 99.";
    for argument in ["G", "G\"日本\""] {
        let program = source("DBCS\"3\"", "", data, &format!("    DISPLAY \"BEFORE\"\n    MOVE FUNCTION LENGTH({argument}) TO L"));
        let e = lowered_with(&program, win, Some(SJIS), false, Some("MF:COBOL-3.2")).unwrap_err();
        assert!(e.iter().any(|e| e.contains(expected)), "{argument}: {e:?}");
        // Not the point UNC020, which the level does not reach.
        let e = lowered_with_policy(&program, win, Some(SJIS), false, Some("MF:COBOL-3.2"), &["unguaranteed"]).unwrap_err();
        assert!(e.iter().any(|e| e.contains(expected)), "{argument}: {e:?}");
    }
    let program = source("DBCS\"3\"", "", data, "    MOVE FUNCTION LENGTH(G) TO L\n    DISPLAY L");
    let programs = lowered_with(&program, win, Some(SJIS), false, Some("MF:NE-3.0")).unwrap_or_else(|e| panic!("{e:?}"));
    let mut out = Vec::new();
    run(&programs, &mut out, &mut Vec::new()).unwrap();
    assert_eq!(out, b"03\n");
    // An NCHAR literal at 3.2 is not DBCS: it reaches the point UNC020, as at the other levels, not the refusal above.
    let point = "(UNC020 unspecified.national.length-of-dbcs-literal-mf, unknown:";
    for literal in ["N\"日本\"", "\"日本\""] {
        let program = source("NCHAR\"2\"", "", "01 L PIC 99.", &format!("    DISPLAY \"BEFORE\"\n    MOVE FUNCTION LENGTH({literal}) TO L"));
        let e = lowered_with(&program, win, Some(SJIS), false, Some("MF:COBOL-3.2")).unwrap_err();
        assert!(e.iter().any(|e| e.contains(point)) && !e.iter().any(|e| e.contains("For MF only")), "{literal}: {e:?}");
    }
}

/// The note of white paper 6.1 item 2 on a refused comparison is given where an operand of the relation is a quoted
/// literal which `old_nchar_literal` took, not where the condition only has one elsewhere: in `A-WK = N"あいう" OR "日本"`
/// the first relation compares the N literal, and is refused without the note; with the two the other way round the
/// first relation compares the quoted one, and its refusal names the white paper (HRLHLHDBCS0ZU902).
#[test]
fn nchar2_quoted_dbcs_literal_note_by_operand_white_paper_6_1_2() {
    let win = Some(Platform::Windows);
    let base = "comparing a DBCS literal with what is not an item of class DBCS (HRLHLHDBCS0ZU902)";
    let first = |objects: &str| -> String {
        let program = source("NCHAR\"2\"", "", "01 A-WK PIC X(08).", &format!("    IF A-WK = {objects} DISPLAY \"T\" END-IF"));
        let e = lowered_with(&program, win, Some(SJIS), false, Some("MF:NE-5.1")).unwrap_err();
        e.into_iter().find(|e| e.contains(base)).unwrap_or_else(|| panic!("{objects}"))
    };
    assert!(!first("N\"あいう\" OR \"日本\"").contains("6.1 item 2"));
    assert!(first("\"日本\" OR N\"あいう\"").contains("6.1 item 2"));
    // A concatenation expression is no NCHAR literal, nor is a quoted part of one (Net Express 5.1 WP1 lhedbc01.htm "NCHAR
    // Literals"; HRLHLHCLANU014F006): `"日" & "本"` is alphanumeric, so compared with the alphanumeric item it runs, with
    // neither refusal nor note, up to level 15 as from 2.1.
    let joined = source("NCHAR\"2\"", "", "01 A-WK PIC X(08).", "    MOVE X\"93FA967B\" TO A-WK\n    IF A-WK = \"日\" & \"本\" DISPLAY \"T\" END-IF");
    for syntax in ["MF:NE-5.1", "MF:VC-2.1"] {
        let programs = lowered_with(&joined, win, Some(SJIS), false, Some(syntax)).unwrap_or_else(|e| panic!("{syntax}: {e:?}"));
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).unwrap();
        assert_eq!(out, b"T\n", "{syntax}");
    }
}

/// NCHAR"2": NCHAR to NCHAR and to alphanumeric moves the bytes unchanged, NCHAR receivers padded with DBCS spaces,
/// alphanumeric ones with single-byte spaces (HRLHLHEDBC0Y G2, G3); an NCHAR literal moved to an alphanumeric item
/// too (G2). SPACE is the DBCS space (lhedbc01.htm "Figurative Constant Values" of Net Express 5.1 WP1). NCHAR goes
/// only to alphanumeric items without JUSTIFIED and to NCHAR items: the table has no other receivers.
#[test]
fn nchar2_moves() {
    let data = "01 R.\n   05 N PIC N(3).\n01 M PIC N(1) VALUE N\"本\".\n01 X PIC X(4).\n01 L PIC X(5).\n01 RJ PIC X(4) JUSTIFIED.\n01 D PIC 9(4).";
    let procedure = "    MOVE N\"日\" TO N\n    DISPLAY R\n    MOVE M TO N\n    DISPLAY R\n    MOVE N\"あ本日\" TO N\n\
                     \x20   MOVE N TO X\n    DISPLAY X\n    MOVE SPACES TO N\n    DISPLAY R\n    MOVE M TO L\n    DISPLAY L \"|\"\n\
                     \x20   MOVE N\"日\" TO L\n    DISPLAY L \"|\"";
    let expected = bytes(&[
        &NICHI, &SPACE, &SPACE, b"\n", &HON, &SPACE, &SPACE, b"\n", &A, &HON, b"\n", &SPACE, &SPACE, &SPACE, b"\n", &HON, b"   |\n", &NICHI, b"   |\n",
    ]);
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, procedure), SJIS), expected);
    let win = Some(Platform::Windows);
    for (moved, to) in [("    MOVE M TO RJ", "RJ"), ("    MOVE M TO D", "D")] {
        let expected = format!("not supported: moving M, which is of class NCHAR, to {to}, as the table of HRLHLHEDBC0Y moves NCHAR only to alphanumeric items without JUSTIFIED");
        refused(&source("NCHAR\"2\"", "", data, moved), win, Some(SJIS), &expected);
    }
}

/// NCHAR"2": an alphanumeric or alphabetic sender, or a group (the note of the table of HRLHLHEDBC0Y), has its DBCS
/// characters moved unchanged and its single-byte characters "converted into the equivalent double-byte characters"
/// (G1). The only one with a rule is the space, x"20", which becomes one DBCS space (HRCDRHCDIR4J); the receiver is
/// cut or padded with DBCS spaces. Any other character of one byte stops the program when it is moved, as no
/// manual of any edition has the table (docs/evidence/README.md); so does half a DBCS character. An alphanumeric literal,
/// also a hexadecimal one and ALL with one, is converted when the program is lowered, and refused then.
#[test]
fn nchar2_move_alphanumeric_converted_hrlhlhedbc0y() {
    let data = "01 N PIC N(4).\n01 M PIC N(2).\n01 X PIC X(6) VALUE X\"93FA20967B20\".\n01 G.\n   05 GX PIC X(2) VALUE X\"82A0\".\n\
                \x20  05 GY PIC X(2) VALUE SPACES.\n01 B PIC X(2) VALUE \"ab\".\n01 K PIC X(2) VALUE X\"B120\".\n01 H PIC X(2) VALUE X\"9320\".";
    let procedure = "    MOVE X TO N\n    DISPLAY N\n    MOVE G TO M\n    DISPLAY M\n    MOVE X TO M\n    DISPLAY M\n\
                     \x20   MOVE X\"93FA20\" TO N\n    DISPLAY N\n    MOVE ALL X\"967B\" TO M\n    DISPLAY M";
    let expected = bytes(&[&NICHI, &SPACE, &HON, &SPACE, b"\n", &A, &SPACE, b"\n", &NICHI, &SPACE, b"\n", &NICHI, &SPACE, &SPACE, &SPACE, b"\n", &HON, &HON, b"\n"]);
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, procedure), SJIS), expected);
    // The same with EUC: x"20" becomes x"A1A1".
    let euc = "01 M PIC N(2).\n01 X PIC X(3) VALUE X\"C6FC20\".";
    assert_eq!(shown(&source("NCHAR\"2\"", "", euc, "    MOVE X TO M\n    DISPLAY M"), "EUC-JP"), bytes(&[&[0xC6, 0xFC], &[0xA1, 0xA1], b"\n"]));
    // In EUC a half-width katakana is x"8E" and a byte, and x"8F" starts a character of three bytes: each is told
    // with its size, not as a character of one byte.
    let euc = "01 M PIC N(2).\n01 K PIC X(2) VALUE X\"8EB1\".\n01 T PIC X(3) VALUE X\"8FB0A1\".";
    for (sender, text) in [("K", "the EUC character x\"8EB1\", a katakana of half width in two bytes"), ("T", "the EUC character x\"8FB0A1\" of three bytes")] {
        let out = shown(&source("NCHAR\"2\"", "", euc, &format!("    DISPLAY \"before\"\n    MOVE {sender} TO M\n    DISPLAY \"after\"")), "EUC-JP");
        let out = String::from_utf8_lossy(&out);
        assert!(out.starts_with("before\n") && !out.contains("after") && out.contains(text) && !out.contains("of one byte") && out.contains("(HRLHLHEDBC0Y)"), "{sender}: {out}");
    }
    // At run time: "a", a half-width katakana, and the first byte of a DBCS character alone.
    for (sender, text) in [("B", "the character x\"61\" of one byte"), ("K", "the character x\"B1\" of one byte"), ("H", "the first byte of a DBCS character")] {
        let out = shown(&source("NCHAR\"2\"", "", data, &format!("    DISPLAY \"before\"\n    MOVE {sender} TO M\n    DISPLAY \"after\"")), SJIS);
        let out = String::from_utf8_lossy(&out);
        assert!(out.starts_with("before\n") && !out.contains("after") && out.contains(text) && out.contains("(HRLHLHEDBC0Y)"), "{sender}: {out}");
    }
    // A literal, when the program is lowered.
    let win = Some(Platform::Windows);
    let expected = "not supported: moving the character x\"61\" of one byte to an item of class NCHAR, as NCHAR turns it into \"the equivalent double-byte character\" (HRLHLHEDBC0Y)";
    refused(&source("NCHAR\"2\"", "", data, "    MOVE \"ab\" TO N"), win, Some(SJIS), expected);
    refused(&source("NCHAR\"2\"", "", data, "    MOVE ALL \"a\" TO N"), win, Some(SJIS), expected);
    // A quoted literal in Shift JIS, as `cobaltite run --encoding Shift_JIS` has it: its DBCS characters stay.
    assert_eq!(shown_sjis(&source("NCHAR\"2\"", "", data, "    MOVE \"日 \" TO N\n    DISPLAY N")), bytes(&[&NICHI, &SPACE, &SPACE, &SPACE, b"\n"]));
    // What is cut off is not converted.
    assert_eq!(shown_sjis(&source("NCHAR\"2\"", "", data, "    MOVE \"日本ab\" TO M\n    DISPLAY M")), bytes(&[&NICHI, &HON, b"\n"]));
}

/// NCHAR"2": a JUSTIFIED NCHAR item takes only NCHAR (HRLHLHEDBC0Y S2), on the right, padded on the left with DBCS
/// spaces (G5); an NCHAR-EDITED item cannot be the sender (S1). NCHAR-EDITED puts in a DBCS space for B, x"824F" or
/// x"A3B0" for 0, and x"A1BF" for / in EUC (HRLHLHEDBC0N); the / of Shift JIS is printed x"851E" in every edition,
/// which is no character of Shift JIS, and B with NODBSPACE could be x"8140" or x"2020" (HRCDRHCDIR2J): refused.
/// An alphanumeric sender is converted, then edited (G4).
#[test]
fn nchar2_justified_and_edited_hrlhlhedbc0n() {
    let data = "01 J PIC N(3) JUSTIFIED.\n01 M PIC N(1) VALUE N\"本\".\n01 E PIC NBN0.\n01 X PIC X(2) VALUE X\"93FA\".";
    let procedure = "    MOVE M TO J\n    DISPLAY J\n    MOVE N\"日本\" TO E\n    DISPLAY E\n    MOVE X TO E\n    DISPLAY E";
    let zero = [0x82, 0x4F];
    let expected = bytes(&[&SPACE, &SPACE, &HON, b"\n", &NICHI, &SPACE, &HON, &zero, b"\n", &NICHI, &SPACE, &SPACE, &zero, b"\n"]);
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, procedure), SJIS), expected);
    let win = Some(Platform::Windows);
    refused(&source("NCHAR\"2\"", "", data, "    MOVE X TO J"), win, Some(SJIS), "J is JUSTIFIED and of class NCHAR, so what is moved to it has to be of class NCHAR (HRLHLHEDBC0Y S2)");
    refused(&source("NCHAR\"2\"", "", data, "    MOVE E TO M"), win, Some(SJIS), "E is NCHAR-EDITED, which cannot be the sending item of a MOVE (HRLHLHEDBC0Y S1)");
    let slash = "01 F PIC N/N.";
    assert_eq!(shown(&source("NCHAR\"2\"", "", slash, "    MOVE N\"日本\" TO F\n    DISPLAY F"), "EUC-JP"), bytes(&[&[0xC6, 0xFC], &[0xA1, 0xBF], &[0xCB, 0xDC], b"\n"]));
    refused(&source("NCHAR\"2\"", "", slash, "    DISPLAY F"), win, Some(SJIS), "F is NCHAR-EDITED with / in Shift JIS: the slash it puts in is printed x\"851E\" in every edition (HRLHLHEDBC0N)");
    refused(&source("NCHAR\"2\" NODBSPACE", "", data, "    DISPLAY E"), win, Some(SJIS), "E is NCHAR-EDITED with B and NODBSPACE");
}

/// NCHAR"2": MOVE CORRESPONDING moves each pair by the table of HRLHLHEDBC0Y as a MOVE of its own: an alphanumeric
/// item to an item of class NCHAR is converted (G1), and an NCHAR-EDITED sender is an error (S1).
#[test]
fn nchar2_move_corresponding_hrlhlhedbc0y() {
    let data = "01 A.\n   05 X PIC X(3) VALUE X\"93FA20\".\n   05 E PIC NBN0.\n01 B.\n   05 X PIC N(2).\n   05 E PIC N(4).\n\
                01 C.\n   05 X PIC X(3) VALUE X\"93FA20\".\n01 D.\n   05 X PIC N(2).";
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, "    MOVE CORRESPONDING C TO D\n    DISPLAY D"), SJIS), bytes(&[&NICHI, &SPACE, b"\n"]));
    let win = Some(Platform::Windows);
    refused(&source("NCHAR\"2\"", "", data, "    MOVE CORRESPONDING A TO B"), win, Some(SJIS), "E is NCHAR-EDITED, which cannot be the sending item of a MOVE (HRLHLHEDBC0Y S1)");
}

/// NCHAR"2": USAGE NCHAR and USAGE JAPANESE make items of class NCHAR, of N, B, / and 0, SYNCHRONIZED ignored, BLANK
/// WHEN ZERO not allowed (HRLHLHEDBC0O); without the directive NCHAR they are refused, as it turns these extensions on
/// (HRLHLHEDBC01, HRCDRHCDIR4J).
#[test]
fn nchar2_usage_nchar_hrlhlhedbc0o() {
    let data = "01 R.\n   05 U PIC N(2) USAGE NCHAR SYNC.\n   05 V PIC N0 USAGE JAPANESE.";
    let procedure = "    MOVE N\"日\" TO U\n    MOVE N\"本\" TO V\n    DISPLAY R\n    DISPLAY LENGTH OF R";
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, procedure), SJIS), bytes(&[&NICHI, &SPACE, &HON, &[0x82, 0x4F], b"\n000000008\n"]));
    let win = Some(Platform::Windows);
    refused(&source("NCHAR\"2\"", "", "01 W PIC N(2) USAGE NCHAR BLANK WHEN ZERO.", "    DISPLAY W"), win, Some(SJIS), "cannot have BLANK WHEN ZERO (HRLHLHEDBC0O)");
    refused(&source("", "", data, "    DISPLAY U"), win, Some(SJIS), "U has USAGE NCHAR, of the Micro Focus extensions for DBCS, which the directive NCHAR or JAPANESE turns on (HRLHLHEDBC01, HRCDRHCDIR4J)");
}

/// NCHAR"2": the code set of class NCHAR is that of the locale, Shift JIS or EUC, given as the encoding of the
/// source. With a UTF-8 locale a DBCS space comes out as a space of one byte (Rocket white paper MFWPV3-2402-00MFB,
/// p. 4), and no page tells what class NCHAR then is: refused.
#[test]
fn nchar2_utf8_locale_refused_mfwpv3_2402() {
    let program = source("NCHAR\"2\"", "", "01 N PIC N(2).", "    DISPLAY N");
    for encoding in [Some("UTF-8"), None] {
        refused(&program, Some(Platform::Unix), encoding, "with a UTF-8 locale a DBCS space comes out as a space of one byte (Rocket white paper MFWPV3-2402-00MFB, p. 4)");
    }
}

/// NCHAR"2": "data items of class NCHAR initially contain SBCS spaces" (lhedbc01.htm "Spaces" of Net Express
/// 5.1 WP1; atedbc.htm 5.6 of Net Express 3.1).
#[test]
fn nchar2_initial_value_sbcs_spaces() {
    assert_eq!(shown(&source("NCHAR\"2\"", "", "01 E PIC N(2).", "    DISPLAY E"), SJIS), b"    \n");
}

/// NCHAR"2": comparisons take the bytes, the shorter of two DBCS operands padded with DBCS spaces
/// (HRLHLHEDBC0T); a group of the same length is compared byte by byte, one of another length is refused, as
/// the page pads only DBCS operands. In STRING, UNSTRING and INSPECT all operands are NCHAR if one is
/// (HRLHLHEDBC0X, HRLHLHEDBC10, HRLHLHEDBC11), as with DBCS (HRLHLHDBCS19).
#[test]
fn nchar2_comparisons_and_strings() {
    let data = "01 N PIC N(2) VALUE N\"日\".\n01 M PIC N(1) VALUE N\"日\".\n01 G4.\n   05 GX PIC X(2) VALUE X\"93FA\".\n   05 GY PIC X(2) VALUE X\"8140\".\n\
                01 G3.\n   05 G3X PIC X(3).\n01 X PIC X(4).";
    let procedure = "    IF N = M DISPLAY \"EQ\" END-IF\n    IF N = G4 DISPLAY \"G4\" END-IF";
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, procedure), SJIS), b"EQ\nG4\n");
    let win = Some(Platform::Windows);
    refused(&source("NCHAR\"2\"", "", data, "    IF N = G3 DISPLAY \"G3\" END-IF"), win, Some(SJIS), "(HRLHLHEDBC0T)");
    refused(&source("NCHAR\"2\"", "", data, "    STRING N X DELIMITED BY SIZE INTO X"), win, Some(SJIS), "if one item or literal of this statement is of class DBCS, all are");
}

/// NCHAR"2": "NCHAR and DBCS are mutually exclusive directives" (HRCDRHCDIR4J), in either order, so PIC G and G
/// literals, which are of the directive DBCS (HRCDRHCDIR2I), are refused also where DBCS"3" is only the default
/// of Windows. The default LANGLEVEL"24" sets DBCS"3" at once (HRCDRHCDIR4E), so only a DBCS which the program
/// gives excludes NCHAR, and NCHAR"2" alone runs on Windows too. NODBSPACE after NCHAR"2" sets the space x"2020"
/// again, by the order of the directives (HRCDRHCDIR2J).
#[test]
fn nchar2_dbcs_exclusive_and_nodbspace() {
    let data = "01 R.\n   05 N PIC N(3) VALUE N\"日\".";
    let win = Some(Platform::Windows);
    for set in ["DBCS\"3\" NCHAR\"2\"", "NCHAR\"2\" DBCS\"3\"", "JAPANESE DBCS\"2\"", "DBCS\"3\" NODBSPACE NCHAR"] {
        refused(&source(set, "", data, "    DISPLAY R"), win, Some(SJIS), "as NCHAR and DBCS exclude each other (HRCDRHCDIR4J)");
    }
    refused(&source("NCHAR\"2\"", "", "01 G PIC G(2) USAGE DISPLAY-1.", "    DISPLAY G"), win, Some(SJIS), "PIC G and G literals are of the directive DBCS");
    refused(&source("NCHAR\"2\"", "", data, "    MOVE G\"日\" TO N"), win, Some(SJIS), "PIC G and G literals are of the directive DBCS");
    assert_eq!(shown(&source("NCHAR\"2\" NODBSPACE", "", data, "    DISPLAY R"), SJIS), bytes(&[&NICHI, b"    \n"]));
    assert_eq!(shown(&source("DBCS\"3\" NODBCS NCHAR\"2\"", "", data, "    DISPLAY R"), SJIS), bytes(&[&NICHI, &SPACE, &SPACE, b"\n"]));
    // HRCDRHCDIR4E: the default LANGLEVEL"24" sets DBCS"3" itself, which is no DBCS of the program: NCHAR"2"
    // alone runs on Windows.
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, "    DISPLAY R"), SJIS), bytes(&[&NICHI, &SPACE, &SPACE, b"\n"]));
}

/// NCHAR"2": INITIALIZE gives an item of class NCHAR DBCS spaces (lhedbc01.htm "Figurative Constant Values" of
/// Net Express 5.1 WP1); it is of the category NCHAR, which only REPLACING NCHAR or JAPANESE initializes, and
/// these do not go with DBCS or NATIONAL (HRLHLHEDBC0W), so REPLACING DBCS, NATIONAL or NATIONAL-EDITED is
/// refused.
#[test]
fn nchar2_initialize() {
    let data = "01 R.\n   05 N PIC N(3) VALUE N\"日\".\n   05 X PIC X(2) VALUE \"ab\".";
    let expected = bytes(&[&SPACE, &SPACE, &SPACE, b"  \n"]);
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, "    INITIALIZE R\n    DISPLAY R"), SJIS), expected);
    let win = Some(Platform::Windows);
    for category in ["DBCS", "NATIONAL", "NATIONAL-EDITED"] {
        let procedure = format!("    INITIALIZE R REPLACING {category} BY N\"本\"");
        refused(&source("NCHAR\"2\"", "", data, &procedure), win, Some(SJIS), "which only REPLACING NCHAR or JAPANESE initializes (HRLHLHEDBC0W)");
    }
}

/// NCHAR"2": INITIALIZE ... REPLACING NCHAR or JAPANESE "causes data items of category NCHAR to be
/// initialized", and only them (HRLHLHEDBC0W; additional-topics-49.htm of the Additional Topics of COBOL 3.2
/// as HP printed it for MPE/iX 5.0), as by MOVE: an N literal padded with DBCS spaces, an alphanumeric literal
/// converted as HRLHLHEDBC0Y converts it, x"20" to one DBCS space. "NCHAR and JAPANESE may not be specified
/// together or in conjunction with DBCS or NATIONAL" (the same pages).
#[test]
fn nchar2_initialize_replacing_nchar_hrlhlhedbc0w() {
    let data = "01 R.\n   05 N PIC N(3) VALUE N\"日\".\n   05 X PIC X(2) VALUE \"ab\".";
    for category in ["NCHAR", "JAPANESE"] {
        let procedure = format!("    INITIALIZE R REPLACING {category} BY N\"本\"\n    DISPLAY R");
        assert_eq!(shown(&source("NCHAR\"2\"", "", data, &procedure), SJIS), bytes(&[&HON, &SPACE, &SPACE, b"ab\n"]), "{category}");
        let procedure = format!("    INITIALIZE R REPLACING {category} BY \"本 \"\n    DISPLAY R");
        assert_eq!(shown_sjis(&source("NCHAR\"2\"", "", data, &procedure)), bytes(&[&HON, &SPACE, &SPACE, b"ab\n"]), "{category}");
    }
    // With ALPHANUMERIC as well, each item by its own category.
    let procedure = "    INITIALIZE R REPLACING ALPHANUMERIC BY \"cd\" NCHAR BY SPACE\n    DISPLAY R";
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, procedure), SJIS), bytes(&[&SPACE, &SPACE, &SPACE, b"cd\n"]));
    // NATIONAL-EDITED, which the syntax rule allows with NCHAR, names no item of the category NCHAR.
    let procedure = "    INITIALIZE R REPLACING NATIONAL-EDITED BY SPACE\n        NCHAR BY N\"本\"\n    DISPLAY R";
    assert_eq!(shown(&source("NCHAR\"2\"", "", data, procedure), SJIS), bytes(&[&HON, &SPACE, &SPACE, b"ab\n"]));
    let win = Some(Platform::Windows);
    // What comes after BY goes as by MOVE, which refuses these for an item of class NCHAR (HRLHLHEDBC0Y).
    for figurative in ["ZERO", "QUOTE", "HIGH-VALUE"] {
        let procedure = format!("    INITIALIZE R REPLACING NCHAR BY {figurative}");
        refused(&source("NCHAR\"2\"", "", data, &procedure), win, Some(SJIS), &format!("not supported: moving {figurative} to N, which is of class NCHAR"));
    }
    let procedure = "    INITIALIZE R REPLACING JAPANESE BY 12";
    refused(&source("NCHAR\"2\"", "", data, procedure), win, Some(SJIS), "to N, which is of class NCHAR");
    // Without the directive NCHAR no item is of the category NCHAR (HRLHLHEDBC01).
    for category in ["NCHAR", "JAPANESE"] {
        let procedure = format!("    INITIALIZE R REPLACING {category} BY SPACE");
        let plain = "01 R.\n   05 X PIC X(2) VALUE \"ab\".";
        refused(&source("", "", plain, &procedure), win, Some(SJIS), &format!("not supported: INITIALIZE with REPLACING {category} without the directive NCHAR"));
    }
    for pair in ["NCHAR BY N\"本\" JAPANESE BY N\"日\"", "NCHAR BY N\"本\" DBCS BY N\"日\"", "JAPANESE BY N\"本\" NATIONAL BY N\"日\""] {
        let procedure = format!("    INITIALIZE R REPLACING {pair}");
        refused(&source("NCHAR\"2\"", "", data, &procedure), win, Some(SJIS), "REPLACING NCHAR and JAPANESE cannot be given together, nor with DBCS or NATIONAL (HRLHLHEDBC0W)");
    }
}

/// NCHAR"2": what is still refused. ZERO, QUOTE, HIGH-VALUE and LOW-VALUE moved to an item of class NCHAR: as
/// alphanumeric figurative constants their characters would be converted by the table no manual has (HRLHLHEDBC0Y);
/// Net Express 5.1 WP1 gives NCHAR values only where nothing but an NCHAR literal is allowed (lhedbc01.htm
/// "Figurative Constants"), and Visual COBOL makes only SPACE a DBCS literal (HRLHLHDBCS01U777). The class condition
/// IS JAPANESE, as no page tells which pairs of bytes are valid characters, and the editions differ on spaces
/// (lhedbc0u.htm of Net Express 5.1 WP1, HRLHLHEDBC0U). ACCEPT format 1, which does not convert, but whose padding
/// no page tells (HRLHLHEDBC0V), and ACCEPT on the screen, which turns characters of one byte into "their
/// double-byte equivalent" (HRLHLHEDBC0V formats 4 and 5), also into a group typed as one field.
#[test]
fn nchar2_refusals() {
    let data = "01 R.\n   05 N PIC N(3).\n   05 X PIC X(2).";
    let win = Some(Platform::Windows);
    let refused_in = |procedure: &str, expected: &str| refused(&source("NCHAR\"2\"", "", data, procedure), win, Some(SJIS), expected);
    for figurative in ["ZERO", "QUOTE", "HIGH-VALUE", "LOW-VALUE"] {
        refused_in(&format!("    MOVE {figurative} TO N"), &format!("not supported: moving {figurative} to N, which is of class NCHAR"));
    }
    refused_in("    IF N IS JAPANESE DISPLAY \"Y\" END-IF", "which is of class NCHAR, as no page tells which pairs of bytes are valid double-byte characters");
    refused_in("    IF N IS JAPANESE DISPLAY \"Y\" END-IF", "(lhedbc0u.htm, HRLHLHEDBC0U)");
    refused_in("    ACCEPT N", "not supported: ACCEPT for N, which is of class NCHAR: the page says only that characters of one byte typed are not converted (HRLHLHEDBC0V)");
    refused_in("    ACCEPT N AT 0101", "ACCEPT for N on the screen, which is of class NCHAR: characters of one byte typed into it are converted into \"their double-byte equivalent\" (HRLHLHEDBC0V)");
    refused_in("    ACCEPT R AT 0101 MODE IS BLOCK", "as one field with NCHAR, as it holds items of class NCHAR");
}

/// Parsed, read and lowered at the level or product `syntax` of Micro Focus (`MF:VC-2.3`), on Windows, with the source in
/// Shift JIS; then what it shows, or why it is refused.
fn at_level(source: &str, syntax: &str) -> Result<Vec<u8>, Vec<String>> {
    at_level_policy(source, syntax, &[]).map(|(out, _)| out)
}

/// As [`at_level`], with these levels of `--unspecified` (docs/unspecified-behaviour.md), and the codes of the points whose
/// warnings the programs have (of the area UNC, as `unguaranteed` alone accepts the run-time rules too).
fn at_level_policy(source: &str, syntax: &str, levels: &[&str]) -> Result<(Vec<u8>, Vec<String>), Vec<String>> {
    cobaltite_core::util::set_thread_source_encoding(Some(SJIS)).unwrap();
    let config = ParserConfig { format: SourceFormat::FIXED, dialect: cobaltite_parser::Dialect::from_name(syntax), executing: true, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    rules.platform = Some(Platform::Windows);
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let programs = lowered?;
    let noticed = programs.iter().flat_map(|p| &p.unspecified_notices).map(|n| n.code.clone()).filter(|c| c.starts_with("UNC")).collect();
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    Ok((out, noticed))
}

/// The levels and products whose page of DBSPACE has "$SET: 任意" (HRCDRHCDIR2J of Enterprise Developer 2.1 to 2.3; cyadir
/// of Object COBOL 4.1, Server Express 2.2 SP1 and 4.0 SP2), DBSPACE being their default (above MF"7").
const DBSPACE_ANYWHERE: [&str; 9] = ["MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:LEVEL-16", "MF:LEVEL-17", "MF:LEVEL-12", "MF:OC-4.1"];

/// DBSPACE and NODBSPACE in a later $SET, where the page of DBSPACE has "$SET: 任意" (HRCDRHCDIR2J of 2.1 to 2.3): "最初の
/// $SET 以外の $SET に設定した指令は、その指令が設定された $SET 以降のコンパイルで有効になります" (HHBUCHCOMP08 of Enterprise
/// Developer 2.3). So the DBCS space which SPACE stands for and which pads (HRCDRHCDIR2J: x"8140" in Shift JIS with
/// DBSPACE, x"2020" with NODBSPACE) is that of the place of each data description, for its VALUE, and of each statement,
/// for its MOVE; what is compiled before the $SET keeps the setting before it. T0403.
#[test]
fn dbspace_later_set_hhbuchcomp08() {
    let program = "      $SET DBCS\"3\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
                   \x20      01 A PIC N(2) VALUE N\"日\".\n      $SET NODBSPACE\n       01 B PIC N(2) VALUE N\"日\".\n       01 C PIC N(2).\n\
                   \x20      PROCEDURE DIVISION.\n           MOVE N\"日\" TO C\n           DISPLAY A \"|\" B \"|\" C \"|\"\n      $SET DBSPACE\n\
                   \x20          MOVE N\"日\" TO C\n           DISPLAY C \"|\"\n           MOVE SPACE TO C\n           DISPLAY C \"|\"\n\
                   \x20     $SET NODBSPACE\n           MOVE SPACE TO C\n           DISPLAY C \"|\"\n           IF C = SPACE DISPLAY \"S\" END-IF\n           STOP RUN.\n";
    let expected = bytes(&[
        &NICHI, &SPACE, b"|", &NICHI, b"  |", &NICHI, b"  |\n",
        &NICHI, &SPACE, b"|\n",
        &SPACE, &SPACE, b"|\n",
        b"    |\n",
        b"S\n",
    ]);
    for syntax in DBSPACE_ANYWHERE {
        assert_eq!(at_level(program, syntax), Ok(expected.clone()), "{syntax}");
    }
    // Where the page has "初期" (2.3 Update 1 to 4.0) or "最初の行" (from 5.0), a later $SET is refused, before anything runs.
    for (syntax, word) in [("MF:VC-2.3-U1", "初期"), ("MF:LEVEL-18", "初期"), ("MF:VC-4.0", "初期"), ("MF", "最初の行")] {
        let e = at_level(program, syntax).unwrap_err();
        let expected = format!("not supported: the option NODBSPACE, which is not before the first line of COBOL code (HRCDRHCDIR2J: \"$SET: {word}\", Initial, HRCDRHCDIR0X)");
        assert!(e.iter().any(|e| e.contains(&expected)), "{syntax}: {e:?}");
    }
}

/// The MOVE of a DBCS item to a longer alphanumeric one by the setting of DBSPACE at the statement (HHBUCHCOMP08): after a
/// later `$SET NODBSPACE` it is padded with x"20" (as `dbcs_move_to_longer_alphanumeric_nodbspace_pads_sbcs`), after a
/// later `$SET DBSPACE` it is refused at that statement, as the pages conflict there (HRLHLHDBCS16,
/// 40QTXoFe5w1Rp8oV1~mJeQ, coCjRdkXPXzYULBDaoBD8g), and nothing runs. T0403.
#[test]
fn dbspace_later_set_move_to_alphanumeric_hhbuchcomp08() {
    let program = |first: &str, later: &str| {
        format!(
            "      $SET DBCS\"3\" {first}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
             \x20      01 N PIC N(2) VALUE N\"日本\".\n       01 X4 PIC X(4).\n       01 X6 PIC X(6).\n       PROCEDURE DIVISION.\n\
             \x20          MOVE N TO X4\n           DISPLAY X4 \"|\"\n      $SET {later}\n           MOVE N TO X6\n           DISPLAY X6 \"|\"\n           STOP RUN.\n"
        )
    };
    for syntax in DBSPACE_ANYWHERE {
        assert_eq!(at_level(&program("", "NODBSPACE"), syntax), Ok(bytes(&[&NICHI, &HON, b"|\n", &NICHI, &HON, b"  |\n"])), "{syntax}");
        let e = at_level(&program("NODBSPACE", "DBSPACE"), syntax).unwrap_err();
        for page in ["HRLHLHDBCS16", "40QTXoFe5w1Rp8oV1~mJeQ", "coCjRdkXPXzYULBDaoBD8g", "NODBSPACE"] {
            assert!(e.iter().any(|e| e.contains(page) && e.contains("moving N to X6")), "{syntax} {page}: {e:?}");
        }
    }
}

/// CONVSPACE, the default, makes each double-byte space of the source two single-byte spaces "if the DBSPACE Compiler
/// directive is off" (HRCDRHCDIR26); a later `$SET NODBSPACE` or `DBSPACE` counts from its line on (HHBUCHCOMP08), so a
/// literal before it keeps the double-byte space and one after it has two spaces, and back. T0403.
#[test]
fn dbspace_later_set_convspace_hhbuchcomp08() {
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           DISPLAY \"A\u{3000}B\"\n\
                   \x20     $SET NODBSPACE\n           DISPLAY \"A\u{3000}B\"\n      $SET DBSPACE\n           DISPLAY \"A\u{3000}B\"\n           STOP RUN.\n";
    // Alphanumeric literals are shown in UTF-8 here (`utf8` of the options of lowering).
    let wide = "A\u{3000}B\n".as_bytes();
    for syntax in DBSPACE_ANYWHERE {
        assert_eq!(at_level(program, syntax), Ok(bytes(&[wide, b"A  B\n", wide])), "{syntax}");
    }
}

/// NCHAR-EDITED with B under a later `$SET NODBSPACE` (HHBUCHCOMP08): B puts in the DBCS space of the code set
/// (HRLHLHEDBC0N), and with NODBSPACE that space is x"2020" (HRCDRHCDIR2J); which of them B then puts in, no page tells.
/// NCHAR"2" sets DBSPACE, so the statements before the $SET edit with x"8140"; the first statement after it which uses
/// the item is refused, and the program does not run at all (nothing is shown). T0403.
#[test]
fn dbspace_later_set_nchar_edited_b_refused_hhbuchcomp08() {
    let program = |later: &str| {
        format!(
            "      $SET NCHAR\"2\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
             \x20      01 E PIC NBN.\n       PROCEDURE DIVISION.\n           DISPLAY \"BEFORE\"\n           MOVE N\"日本\" TO E\n\
             \x20          DISPLAY E \"|\"\n{later}           DISPLAY E \"|\"\n           STOP RUN.\n"
        )
    };
    let edited = bytes(&[&NICHI, &SPACE, &HON, b"|\n"]);
    for syntax in DBSPACE_ANYWHERE {
        // Without the later $SET it runs, with the DBCS space of DBSPACE.
        assert_eq!(at_level(&program(""), syntax), Ok(bytes(&[b"BEFORE\n", &edited, &edited])), "{syntax}");
        // With it, refused at the statement after it, before anything runs.
        let shown = at_level(&program("      $SET NODBSPACE\n"), syntax);
        let e = shown.expect_err(syntax);
        let why = "E is NCHAR-EDITED with B and NODBSPACE: B puts in the DBCS space x\"8140\" of the code set (HRLHLHEDBC0N), and with NODBSPACE the DBCS space is x\"2020\" (HRCDRHCDIR2J); which of them B puts in, no page tells";
        assert!(e.iter().any(|e| e.contains(why)), "{syntax}: {e:?}");
    }
}

/// A GLOBAL DBCS item of the program around, used in a statement of a nested program after a later `$SET NODBSPACE`,
/// has the setting of that statement (HHBUCHCOMP08): MOVE pads it with x"2020" there, with x"8140" before (HRCDRHCDIR2J).
/// T0403.
#[test]
fn dbspace_later_set_nested_global_hhbuchcomp08() {
    let program = "      $SET DBCS\"3\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. OUTER.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
                   \x20      01 G PIC N(2) GLOBAL.\n       PROCEDURE DIVISION.\n           CALL \"INNER\"\n           DISPLAY G \"|\"\n           STOP RUN.\n\
                   \x20      IDENTIFICATION DIVISION.\n       PROGRAM-ID. INNER.\n       PROCEDURE DIVISION.\n           MOVE N\"日\" TO G\n\
                   \x20          DISPLAY G \"|\"\n      $SET NODBSPACE\n           MOVE N\"日\" TO G\n           DISPLAY G \"|\"\n           EXIT PROGRAM.\n\
                   \x20      END PROGRAM INNER.\n       END PROGRAM OUTER.\n";
    let expected = bytes(&[&NICHI, &SPACE, b"|\n", &NICHI, b"  |\n", &NICHI, b"  |\n"]);
    for syntax in DBSPACE_ANYWHERE {
        assert_eq!(at_level(program, syntax), Ok(expected.clone()), "{syntax}");
    }
}

/// A level 88 of a DBCS item and a statement which uses it with another setting of DBSPACE between them: a later $SET
/// counts for what is compiled after it (HHBUCHCOMP08), and no page tells whether the DBCS space of the values of the
/// level 88 (SPACE here, and the padding of the others) is that of the entry or that of the statement (HRCDRHCDIR2J). So
/// the condition-name is refused there by default, in a condition and in SET TO TRUE, and nothing runs: the point UNC019 of
/// the registry, which `unguaranteed` accepts with the DBCS space of the statement. With the same setting at both it runs,
/// by that setting. USE FOR DEBUGGING on the item, which a condition-name of it mentions, only shows the item. T0403.
#[test]
fn dbspace_later_set_level_88_hhbuchcomp08() {
    let program = |before_data: &str, before_statement: &str, statement: &str| {
        format!(
            "      $SET DBCS\"3\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
             {before_data}       01 C PIC N(2).\n          88 EMPTY VALUE SPACE.\n       PROCEDURE DIVISION.\n           DISPLAY \"BEFORE\"\n\
             \x20          MOVE SPACE TO C\n{before_statement}{statement}\n           DISPLAY C \"|\"\n           STOP RUN.\n"
        )
    };
    let set = "      $SET NODBSPACE\n";
    let is_empty = "           IF EMPTY DISPLAY \"E\" END-IF";
    let to_true = "           MOVE N\"日\" TO C\n           SET EMPTY TO TRUE";
    let why = "not supported: the condition-name EMPTY, whose conditional variable C has DBCS characters, as DBSPACE is not the same at its level 88 entry and at this statement";
    let point = "(UNC019 unspecified.national.dbspace-later-set-level-88, unknown: ";
    let debugged = "      $SET DBCS\"3\"\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n\
                    \x20      SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 C PIC N(2).\n\
                    \x20         88 EMPTY VALUE SPACE.\n       PROCEDURE DIVISION.\n       DECLARATIVES.\n       D SECTION.\n           USE FOR DEBUGGING ON C.\n\
                    \x20      D1.\n           DISPLAY \"DEBUG\".\n       END DECLARATIVES.\n       M SECTION.\n       M1.\n      $SET NODBSPACE\n\
                    \x20          MOVE SPACE TO C\n           IF EMPTY DISPLAY \"E\" END-IF\n           STOP RUN.\n";
    for syntax in DBSPACE_ANYWHERE {
        // The same setting at both: DBSPACE, or NODBSPACE from before the data.
        assert_eq!(at_level(&program("", "", is_empty), syntax), Ok(bytes(&[b"BEFORE\nE\n", &SPACE, &SPACE, b"|\n"])), "{syntax}");
        assert_eq!(at_level(&program(set, "", is_empty), syntax), Ok(b"BEFORE\nE\n    |\n".to_vec()), "{syntax}");
        assert_eq!(at_level(&program(set, "", to_true), syntax), Ok(b"BEFORE\n    |\n".to_vec()), "{syntax}");
        // Another one at the statement: the point UNC019, refused at the default level and with measured (no source may be
        // measured for MF), before anything runs; unguaranteed takes the DBCS space of the statement, with its warning.
        for statement in [is_empty, to_true] {
            let e = at_level(&program("", set, statement), syntax).expect_err(syntax);
            assert!(e.iter().any(|e| e.contains(why) && e.contains(point) && e.contains("HHBUCHCOMP08") && e.contains("HRCDRHCDIR2J")), "{syntax}: {e:?}");
            let e = at_level_policy(&program("", set, statement), syntax, &["measured"]).expect_err(syntax);
            assert!(e.iter().any(|e| e.contains(point) && e.contains("measured was asked, but no source may be measured for MF")), "{syntax}: {e:?}");
        }
        for levels in [&["UNC019=unguaranteed"][..], &["UNC=unguaranteed"], &["unguaranteed"]] {
            // C has the DBCS spaces of the MOVE before the $SET, and SPACE of the IF those of NODBSPACE: not equal.
            let shown = at_level_policy(&program("", set, is_empty), syntax, levels);
            assert_eq!(shown, Ok((bytes(&[b"BEFORE\n", &SPACE, &SPACE, b"|\n"]), vec!["UNC019".to_string()])), "{syntax} {levels:?}");
            let shown = at_level_policy(&program("", set, to_true), syntax, levels);
            assert_eq!(shown, Ok((b"BEFORE\n    |\n".to_vec(), vec!["UNC019".to_string()])), "{syntax} {levels:?}");
        }
        // USE FOR DEBUGGING on C, which the condition-name mentions, only shows the item and does not reach the point: the IF reaches it once,
        // refused by default with one error, and with unguaranteed the program runs with the one warning.
        let e = at_level(debugged, syntax).expect_err(syntax);
        assert_eq!(e.iter().filter(|e| e.contains(point)).count(), 1, "{syntax}: {e:?}");
        let (out, noticed) = at_level_policy(debugged, syntax, &["unguaranteed"]).unwrap();
        assert!(out.ends_with(b"E\n") && noticed == ["UNC019"], "{syntax}: {out:?} {noticed:?}");
    }
}
