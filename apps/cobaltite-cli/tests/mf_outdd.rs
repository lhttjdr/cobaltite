//! DISPLAY with OUTDD of Micro Focus (HRCDRHCDIR4Z): one without UPON or upon SYSOUT is a WRITE to an external file. Each program runs with
//! `cobaltite run` and compiled, which have to do the same. What Java does is in crates/cobaltite-java/tests/micro_focus.rs;
//! design/cases/mf-outdd.tsv has all cases.

mod both_ways;
mod native;

use both_ways::*;
use std::process::Command;

/// What the program leaves in the file `name`, for each way to run it: it is there with `before`, or not at all.
#[track_caller]
fn writes(f: &Folder, programs: &[String], options: &[&str], env: &[(&str, &str)], name: &str, before: Option<&[u8]>, terminal: &str, expected: &[u8]) {
    let path = f.0.join(name);
    each_way(f, programs, options, env, |way, start| {
        let _ = std::fs::remove_file(&path);
        if let Some(bytes) = before {
            std::fs::write(&path, bytes).unwrap();
        }
        assert_eq!(start(), (terminal.to_string(), String::new(), Some(0)), "{way}");
        assert_eq!(String::from_utf8_lossy(&std::fs::read(&path).unwrap()), String::from_utf8_lossy(expected), "{way}");
    });
}

fn end(procedure: &str) -> String {
    format!("{procedure}\n    STOP RUN.")
}

/// HRCDRHCDIR4Z: DISPLAY without UPON, upon SYSOUT and by its mnemonic-name write a line each; the defaults are SYSOUT, 132 and L. Other devices
/// and NOOUTDD do not use the file.
#[test]
fn each_display_writes_a_line_hrcdrhcdir4z() {
    let f = Folder::new("lines");
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    SYSOUT IS OUT-IT.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC S9(3) VALUE -12.\nPROCEDURE DIVISION.\n    DISPLAY 'one ' N\n    DISPLAY 'two' UPON SYSOUT\n    DISPLAY 'on the terminal' UPON CONSOLE\n    DISPLAY SPACE\n    DISPLAY 'three  ' UPON OUT-IT\n    STOP RUN.";
    let lines = b"one 012-\ntwo\n\nthree\n";
    for (set, name) in [("OUTDD", "SYSOUT"), ("OUTDD\"list\"", "list"), ("OUTDD\"list 132\"", "list"), ("OUTDD\"list 80 L\"", "list"), ("OUTDD(list)", "list")] {
        writes(&f, &[whole(set, text)], &[], &[], name, None, "on the terminal\n", lines);
    }
    let _ = std::fs::remove_file(f.0.join("SYSOUT"));
    shows(&f, &[whole("OUTDD NOOUTDD", text)], &[], &[], "one 012-\ntwo\non the terminal\n \nthree  \n");
    shows(&f, &[program("P", "OUTDD", "01 N PIC 9.", &end("    DISPLAY 'a' UPON CONSOLE\n    DISPLAY 'b' UPON SYSLIST"))], &[], &[], "a\nb\n");
    assert!(!f.0.join("SYSOUT").exists());
}

/// A text longer than the record goes on in the following ones (HRLHLHPDF80D), and is not cut; one which just fills it makes no line more.
#[test]
fn long_text_goes_on_in_the_next_lines_hrlhlhpdf80d() {
    let f = Folder::new("long");
    let shown = |set: &str, size: usize| program("P", set, &format!("01 T PIC X({size}) VALUE ALL '1234567890'."), &end("    DISPLAY T\n    DISPLAY 'x' T"));
    writes(&f, &[shown("OUTDD\"list 10\"", 10)], &[], &[], "list", None, "", b"1234567890\nx123456789\n0\n");
    writes(&f, &[shown("OUTDD\"list 10\"", 24)], &[], &[], "list", None, "", b"1234567890\n1234567890\n1234\nx123456789\n0123456789\n01234\n");
    let long = "1234567890".repeat(14);
    let expected = format!("{}\n{}\nx{}\n{}\n", &long[..132], &long[132..], &long[..131], &long[131..]);
    writes(&f, &[shown("OUTDD\"list\"", 140)], &[], &[], "list", None, "", expected.as_bytes());
}

/// WITH NO ADVANCING: the text of the next DISPLAY follows in the same line (HRLHLHPDF80D), also that of a called program.
#[test]
fn no_advancing_goes_on_in_the_line_hrlhlhpdf80d() {
    let f = Folder::new("part");
    let main = end("    DISPLAY 'ab' WITH NO ADVANCING\n    DISPLAY 'here' UPON CONSOLE\n    CALL 'S'\n    DISPLAY 'ef'\n    DISPLAY 'last'");
    let called = "    DISPLAY 'cd' WITH NO ADVANCING\n    EXIT PROGRAM.";
    let one = "01 X PIC X.";
    writes(&f, &[program("P", "OUTDD\"list\"", one, &main), program("S", "OUTDD\"list\"", one, called)], &[], &[], "list", None, "here\n", b"abcdef\nlast\n");
    writes(&f, &[program("P", "OUTDD\"list 4\"", one, &main), program("S", "OUTDD\"list 4\"", one, called)], &[], &[], "list", None, "here\n", b"abcd\nef\nlast\n");
}

/// EXHIBIT writes its line to the file as DISPLAY does (HRCDRHCDIR4Z names both), also with CHANGED, whose line is made of parts, and behind the text
/// of a DISPLAY WITH NO ADVANCING. EXHIBIT CHANGED NAMED without a change writes no line (HRLHLHPDF906).
#[test]
fn exhibit_writes_a_line_hrcdrhcdir4z_hrlhlhpdf906() {
    let f = Folder::new("exhibit");
    let data = "01 N PIC 9 VALUE 7.\n01 X PIC X(3) VALUE 'ab'.\n01 I PIC 9 VALUE 0.";
    let shown = "    EXHIBIT NAMED N X\n    DISPLAY 'on the terminal' UPON CONSOLE\n    DISPLAY 'and ' WITH NO ADVANCING\n    EXHIBIT N X\n    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3\n        EXHIBIT CHANGED NAMED N X\n        IF I = 1 MOVE 8 TO N END-IF\n    END-PERFORM";
    writes(&f, &[program("P", "OUTDD\"list\"", data, &end(shown))], &[], &[], "list", None, "on the terminal\n", b"N = 7 X = ab\nand 7 ab\nN = 7 X = ab\nN = 8\n");
}

/// UDI079: the run ends after a DISPLAY WITH NO ADVANCING, and no page tells what becomes of its text: told and refused by default and
/// where values are measured, after the lines before it are written; with `unguaranteed` it is a last line.
#[test]
fn an_unended_line_at_the_end_of_the_run_hrcdrhcdir4z_udi079() {
    let f = Folder::new("unended");
    let source = program("P", "OUTDD\"list\"", "01 X PIC X.", &end("    DISPLAY 'one'\n    DISPLAY 'two' WITH NO ADVANCING"));
    let refused = "not supported: the end of the run after a DISPLAY WITH NO ADVANCING to the file list of OUTDD (HRCDRHCDIR4Z), whose text \"two\" is not written (UDI079 ";
    for level in [&[][..], &["--unspecified", "measured"]] {
        each_way(&f, std::slice::from_ref(&source), level, &[], |way, start| {
            let _ = std::fs::remove_file(f.0.join("list"));
            let (out, errors, code) = start();
            assert!(out.is_empty() && errors.contains(refused) && errors.lines().count() == 1 && code != Some(0), "{way}: {code:?} {errors}");
            assert_eq!(std::fs::read(f.0.join("list")).unwrap(), b"one\n", "{way}");
        });
    }
    writes(&f, &[source], &["--unspecified", "UDI079=unguaranteed"], &[], "list", None, "", b"one\ntwo\n");
}

/// The file is written behind what is there (article 10431 of community.rocketsoftware.com), by all programs of the run unit, also a
/// nested one and one which was cancelled. With another length it is not the same file, as other EXTERNAL files (HRLHLHPDF409).
#[test]
fn programs_of_a_run_unit_write_behind_what_is_there_hrcdrhcdir4z_hrlhlhpdf409() {
    let f = Folder::new("shared");
    let one = "01 X PIC X.";
    let main = "    DISPLAY 'P1'\n    CALL 'S'\n    CANCEL 'S'\n    CALL 'S'\n    DISPLAY 'P2'\n    STOP RUN.";
    let sub = "    DISPLAY 'S' UPON SYSOUT\n    EXIT PROGRAM.";
    let first = program("P", "OUTDD\"list\"", one, main);
    writes(&f, &[first.clone(), program("S", "OUTDD\"list\"", one, sub)], &[], &[], "list", Some(b"old\n"), "", b"old\nP1\nS\nS\nP2\n");
    let nested = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{one}\nPROCEDURE DIVISION.\n{main}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\n{sub}\nEND PROGRAM S.\nEND PROGRAM P.");
    writes(&f, &[whole("OUTDD\"list\"", &nested)], &[], &[], "list", Some(b"old\n"), "", b"old\nP1\nS\nS\nP2\n");
    stops(&f, &[first.clone(), program("S", "OUTDD\"list 80\"", one, sub)], &[], "", "the length of its records is not the same for the EXTERNAL file list in P and in S");
    // A program without OUTDD goes on using the terminal.
    writes(&f, &[first, program("S", "NOOUTDD", one, sub)], &[], &[], "list", None, "S\nS\n", b"P1\nP2\n");
}

/// The name is mapped as other external names (BKFHFHNAMEU002), and taken at the first DISPLAY (article 4989 of community.rocketsoftware.com).
#[test]
fn the_name_is_mapped_hrcdrhcdir4z_bkfhfhnameu002() {
    let f = Folder::new("mapped");
    let shown = |before: &str| program("P", "OUTDD", "01 X PIC X.", &end(&format!("{before}    DISPLAY 'one'")));
    for name in ["dd_SYSOUT", "DD_SYSOUT", "SYSOUT"] {
        writes(&f, &[shown("")], &[], &[(name, "mapped")], "mapped", None, "", b"one\n");
    }
    let set = |path: &str| format!("    DISPLAY 'dd_SYSOUT' UPON ENVIRONMENT-NAME\n    DISPLAY '{path}' UPON ENVIRONMENT-VALUE\n");
    writes(&f, &[shown(&set("mapped"))], &[], &[], "mapped", None, "", b"one\n");
    writes(&f, &[shown(&format!("{}    DISPLAY 'zero'\n{}", set("mapped"), set("other")))], &[], &[], "mapped", None, "", b"zero\none\n");
    assert!(!f.0.join("other").exists());
}

/// A file with a SELECT on the same path, open for OUTPUT, keeps DISPLAY out (BKFHFHSHAFS012), and so does a folder which is not there: the run
/// stops, as the file has no FILE STATUS.
#[test]
fn a_file_which_cannot_be_opened_stops_the_run_bkfhfhshafs012() {
    let f = Folder::new("select");
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT G ASSIGN TO 'list'\n    ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD G.\n01 R PIC X.\nPROCEDURE DIVISION.\n    OPEN OUTPUT G\n    DISPLAY 'BEFORE' UPON CONSOLE\n    DISPLAY 'X'\n    DISPLAY 'AFTER' UPON CONSOLE\n    STOP RUN.";
    stops(&f, &[whole("OUTDD\"list\"", text)], &[], "BEFORE\n", "9/065");
    stops(&f, &[program("P", "OUTDD\"none/list\"", "01 X PIC X.", &end("    DISPLAY 'X'\n    DISPLAY 'AFTER' UPON CONSOLE"))], &[], "", "opening none/list");
}

/// Lines end by the platform, and without it none is written (BKFHFHORGSS005), as by WRITE.
#[test]
fn lines_need_the_platform_hrcdrhcdir4z() {
    let f = Folder::new("platform");
    std::fs::write(f.0.join("p.cbl"), program("P", "OUTDD\"list\"", "01 X PIC X.", &end("    DISPLAY 'BEFORE' UPON CONSOLE\n    DISPLAY 'X'\n    DISPLAY 'AFTER' UPON CONSOLE"))).unwrap();
    let (out, errors, code) = ended(&cobaltite().args(["run", "--dialect", "MF", "p.cbl"]).current_dir(&f.0).output().unwrap());
    assert!(out == "BEFORE\n" && errors.contains("the rules do not tell the platform") && code != Some(0), "{out} {errors}");
}

/// With EBCDIC data the lines are ASCII, as in other line sequential files (HRCDRHCDIR1Q).
#[test]
fn lines_of_programs_with_ebcdic_data_hrcdrhcdir4z_hrcdrhcdir1q() {
    let f = Folder::new("ebcdic");
    let shown = |set: &str| program("P", set, "01 T PIC X(3) VALUE 'AB1'.", &end("    DISPLAY T ' x'"));
    writes(&f, &[shown("CHARSET\"EBCDIC\" OUTDD\"list 4\"")], &[], &[], "list", None, "", b"AB1\nx\n");
    writes(&f, &[shown("DIALECT\"ENTCOBOL\" OUTDD\"SYSOUT 132 L\"")], &[], &[], "SYSOUT", None, "", b"AB1 x\n");
}

/// UDI030: no page lays out a record of R. Refused before anything runs, by default and where values are measured; with `unguaranteed` a
/// record of 121 has 120 characters of the text (article 11694 of community.rocketsoftware.com), one of another length all it can.
#[test]
fn records_of_r_hrcdrhcdir4z_udi030() {
    let f = Folder::new("records");
    let shown = |set: &str| program("P", set, "01 T PIC X(122) VALUE ALL '1234567890'.", &end("    DISPLAY 'BEFORE' UPON CONSOLE\n    DISPLAY T\n    DISPLAY 'x'"));
    let taken = ["--unspecified", "UDI030=unguaranteed"];
    for level in [&[][..], &["--unspecified", "measured"]] {
        let mut c = cobaltite();
        std::fs::write(f.0.join("r.cbl"), shown("OUTDD\"list 121 R\"")).unwrap();
        let o = c.args(["run", "--dialect", "MF"]).args(level).arg("r.cbl").current_dir(&f.0).output().unwrap();
        let (out, errors, code) = ended(&o);
        assert!(out.is_empty() && errors.contains("not supported: DISPLAY without UPON with OUTDD\"list 121 R\"") && errors.contains("UDI030") && code != Some(0), "{out} {errors}");
        assert!(!f.0.join("list").exists());
    }
    let text = "1234567890".repeat(13);
    let record = |text: &str, size: usize| format!("{text:<size$}");
    let expected = [record(&text[..120], 121), record("12", 121), record("x", 121)].concat();
    writes(&f, &[shown("OUTDD\"list 121 R\"")], &taken, &[], "list", None, "BEFORE\n", expected.as_bytes());
    let expected = [record(&text[..122], 132), record("x", 132)].concat();
    writes(&f, &[shown("OUTDD\"list 132 R\"")], &taken, &[], "list", None, "BEFORE\n", expected.as_bytes());
    // The bytes of EBCDIC, as in other record sequential files.
    let mut ebcdic = vec![0x40; 121];
    ebcdic[..3].copy_from_slice(b"\xC1\xC2\xF1");
    let source = program("P", "DIALECT\"ENTCOBOL\"", "01 T PIC X(3) VALUE 'AB1'.", &end("    DISPLAY T"));
    writes(&f, &[source], &taken, &[], "SYSOUT", None, "", &ebcdic);
}

/// INDD and OUTDD are two files. With one name they are on one path, so the DISPLAY finds it open, as a second run does which writes at the same
/// time (BKFHFHSHAFS012), with SHARE-OUTDD too (HRCDRHCDIR82).
#[test]
fn input_and_output_and_two_runs_hrcdrhcdir4z_hrcdrhcdir3o_hrcdrhcdir82() {
    let f = Folder::new("two");
    f.write("in", b"a\nb\n");
    let copy = program("P", "INDD\"in\" OUTDD\"out\"", "01 X PIC X.", &end("    ACCEPT X\n    DISPLAY X\n    ACCEPT X\n    DISPLAY X"));
    writes(&f, &[copy], &[], &[], "out", None, "", b"a\nb\n");
    // One name for both.
    let both = program("P", "INDD\"one\" OUTDD\"one\"", "01 X PIC X.", &end("    ACCEPT X\n    DISPLAY X UPON CONSOLE"));
    writes(&f, &[both], &[], &[], "one", Some(b"a\nb\n"), "a\n", b"a\nb\n");
    let both = program("P", "INDD\"one\" OUTDD\"one\"", "01 X PIC X.", &end("    ACCEPT X\n    DISPLAY 'READ' UPON CONSOLE\n    DISPLAY X"));
    f.write("one", b"a\nb\n");
    stops(&f, &[both], &[], "READ\n", "9/065");
    assert_eq!(std::fs::read(f.0.join("one")).unwrap(), b"a\nb\n");
    // With SHARE-OUTDD, which is for the threads of one run (HRCDRHCDIR82), the file is not shared with another run either.
    for set in ["OUTDD\"list\"", "OUTDD\"list\" SHARE-OUTDD"] {
        let _ = std::fs::remove_file(f.0.join("list"));
        f.write("q.cbl", program("Q", set, "01 X PIC X.", &end("    DISPLAY 'first'\n    DISPLAY 'ready' UPON CONSOLE\n    ACCEPT X FROM CONSOLE\n    DISPLAY 'last'")).as_bytes());
        let run = || {
            let mut c: Command = cobaltite();
            c.args(["run", "--dialect", "MF", "--rules", "unix.toml", "q.cbl"]).current_dir(&f.0).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
            c.spawn().unwrap()
        };
        let mut one = run();
        let mut ready = [0; 6];
        std::io::Read::read_exact(one.stdout.as_mut().unwrap(), &mut ready).unwrap();
        let (out, errors, code) = ended(&run().wait_with_output().unwrap());
        assert!(out.is_empty() && errors.contains("9/065") && code != Some(0), "{out} {errors}");
        std::io::Write::write_all(&mut one.stdin.take().unwrap(), b"go\n").unwrap();
        assert_eq!(one.wait_with_output().unwrap().status.code(), Some(0));
        assert_eq!(std::fs::read(f.0.join("list")).unwrap(), b"first\nlast\n");
    }
}

/// cyadir of Object COBOL 4.1: the default settings of OUTDD are those of SYSIN, for whose files "larger records are truncated to these maximums": what
/// is longer than a record is dropped, that of several DISPLAY WITH NO ADVANCING too. The pages of Net Express 3.0 and Server Express 2.0 and
/// later do not say so, and the text goes on in the next lines (HRLHLHPDF80D).
#[test]
fn long_text_is_cut_in_object_cobol_4_1_cyadir_hrlhlhpdf80d() {
    let f = Folder::new("cut");
    let long = |set: &str| program("P", set, "01 T PIC X(140) VALUE ALL '1234567890'.", &end("    DISPLAY T\n    DISPLAY 'x'"));
    let shown = program("P", "OUTDD\"list 10 L\"", "01 X PIC X.", &end("    DISPLAY 'abcdefgh' 'ijklmn'\n    DISPLAY 'opqrstuv' WITH NO ADVANCING\n    DISPLAY 'wxyz'\n    DISPLAY '1234567890'"));
    let text = "1234567890".repeat(14);
    f.release("MF:OC-4.1");
    writes(&f, &[long("OUTDD")], &[], &[], "SYSOUT", None, "", format!("{}\nx\n", &text[..132]).as_bytes());
    writes(&f, std::slice::from_ref(&shown), &[], &[], "list", None, "", b"abcdefghij\nopqrstuvwx\n1234567890\n");
    for syntax in ["MF:NE-3.0", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.3-U2", "MF:VC-12.0"] {
        f.release(syntax);
        writes(&f, &[long("OUTDD")], &[], &[], "SYSOUT", None, "", format!("{}\n{}\nx\n", &text[..132], &text[132..]).as_bytes());
        writes(&f, std::slice::from_ref(&shown), &[], &[], "list", None, "", b"abcdefghij\nklmn\nopqrstuvwx\nyz\n1234567890\n");
    }
}

/// COBOL 3.2 and the levels before it have no OUTDD: the list of its directives has only SYSIN (system-reference-2-30 and system-reference-2-44 of
/// COBOL for UNIX, MPE/iX 5.0), and Object COBOL 4.1 is the first with it (cyadir). Refused before anything runs, and so is NOOUTDD.
#[test]
fn no_outdd_before_object_cobol_4_1_cyadir_system_reference_2_44() {
    let f = Folder::new("before");
    for syntax in ["MF:COBOL-3.2", "MF:LEVEL-9", "MF:LEVEL-1"] {
        f.release(syntax);
        for set in ["OUTDD\"list\"", "NOOUTDD"] {
            refuses(&f, &[program("P", set, "01 X PIC X.", "    DISPLAY 'BEFORE'\n    STOP RUN.")], &[], "which came with Object COBOL 4.1: the list of the directives of COBOL 3.2");
        }
    }
}

/// UDI079 after a run-time error: the text of a DISPLAY WITH NO ADVANCING which was not written is told before the error, by default and where
/// values are measured; with `unguaranteed` it is a last line, and only the error is told.
#[test]
fn an_unended_line_before_an_error_is_told_hrcdrhcdir4z_udi079() {
    let f = Folder::new("error");
    let source = program("P", "OUTDD\"list\"", "01 X PIC X.", &end("    DISPLAY 'one'\n    DISPLAY 'two' WITH NO ADVANCING\n    CALL 'NOWHERE'"));
    let lost = "not supported: the end of the run after a DISPLAY WITH NO ADVANCING to the file list of OUTDD (HRCDRHCDIR4Z), whose text \"two\" is not written (UDI079 ";
    for (level, is_written) in [(&[][..], false), (&["--unspecified", "measured"], false), (&["--unspecified", "UDI079=unguaranteed"], true)] {
        each_way(&f, std::slice::from_ref(&source), level, &[], |way, start| {
            let _ = std::fs::remove_file(f.0.join("list"));
            let (out, errors, code) = start();
            let lines: Vec<&str> = errors.lines().collect();
            assert!(out.is_empty() && code != Some(0) && lines.last().is_some_and(|l| l.contains("NOWHERE")), "{way}: {code:?} {errors}");
            assert_eq!(lines.len(), if is_written { 1 } else { 2 }, "{way}: {errors}");
            assert!(is_written || lines[0].starts_with(lost), "{way}: {errors}");
            assert_eq!(std::fs::read(f.0.join("list")).unwrap(), if is_written { b"one\ntwo\n".as_slice() } else { b"one\n" }, "{way}");
        });
    }
}

/// With RM an EXIT PROGRAM closes the files of the program (HRCDRHCDIR5R), and no page tells whether it closes external ones, as that of OUTDD (HRCDRHCDIR4Z) is.
#[test]
fn exit_program_with_rm_is_refused_hrcdrhcdir4z() {
    let f = Folder::new("rm");
    let one = "01 X PIC X.";
    let main = |set: &str| program("P", &format!("{set} OUTDD\"list\""), one, &end("    DISPLAY 'P1' UPON SYSOUT\n    CALL 'S'\n    DISPLAY 'P2' UPON SYSOUT"));
    let sub = |set: &str| program("S", &format!("{set} OUTDD\"list\""), one, "    DISPLAY 'S' UPON SYSOUT\n    EXIT PROGRAM.");
    refuses(&f, &[main("RM"), sub("RM")], &[], "not supported: EXIT PROGRAM with RM in a program whose ACCEPT or DISPLAY uses the file of INDD or OUTDD");
    assert!(!f.0.join("list").exists());
    writes(&f, &[main(""), sub("")], &[], &[], "list", None, "", b"P1\nS\nP2\n");
}
