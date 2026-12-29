//! ACCEPT with INDD of Micro Focus (HRCDRHCDIR3O): one without FROM or from SYSIN is a READ of an external file. Each program runs with
//! `cobaltite run` and compiled, which have to do the same, and as the page or the page of READ and ACCEPT (HRLHLHPDF801) has it. What
//! Java does is in crates/cobaltite-java/tests/micro_focus.rs; design/cases/mf-indd.tsv has all cases.

mod both_ways;
mod native;

use both_ways::*;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const THREE: &str = "01 A PIC X(5) VALUE '-----'.\n01 B PIC X(5) VALUE '-----'.\n01 C PIC X(5) VALUE '-----'.";
const SHOW: &str = "    DISPLAY '<' A '><' B '><' C '>'";

/// HRCDRHCDIR3O: ACCEPT without FROM, from SYSIN and from its mnemonic-name read the next record each; the defaults are SYSIN, 80 and L.
/// The first characters go into a shorter item, and the rest of the record is dropped (HRLHLHPDF801); a short line has spaces after it.
#[test]
fn each_accept_reads_a_record_hrcdrhcdir3o_hrlhlhpdf801() {
    let f = Folder::new("records");
    let lines = b"first record\nsec\n\nfourth\n";
    f.write("SYSIN", lines);
    f.write("cards", lines);
    let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    SYSIN IS INN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{THREE}\nPROCEDURE DIVISION.\n    ACCEPT A\n    ACCEPT B FROM SYSIN\n    ACCEPT C FROM INN\n{SHOW}\n    ACCEPT A\n{SHOW}\n    STOP RUN.");
    for set in ["INDD", "INDD\"SYSIN\"", "INDD\"cards\"", "INDD\"cards 80\"", "INDD\"cards 80 L\"", "INDD(cards)"] {
        shows(&f, &[whole(set, &text)], &[], &[], "<first><sec  ><     >\n<fourt><sec  ><     >\n");
    }
    // R: records of the length told, without anything between them.
    f.write("cards", b"AAAAaaaaBBBBbbbbCCCCccccDDDDdddd");
    shows(&f, &[whole("INDD\"cards 8 R\"", &text)], &[], &[], "<AAAAa><BBBBb><CCCCc>\n<DDDDd><BBBBb><CCCCc>\n");
    // Other devices, and NOINDD, do not use the file.
    let typed = |set: &str, from: &str| program("P", set, THREE, &format!("    ACCEPT A {from}\n    DISPLAY A\n    STOP RUN."));
    for from in ["FROM CONSOLE", "FROM SYSIPT"] {
        shows(&f, &[typed("INDD", from)], &[], &[], "typed\n");
    }
    shows(&f, &[typed("INDD NOINDD", "")], &[], &[], "typed\n");
}

/// HRLHLHPDF801: an item longer than the data gets more of it, here from the next records, and the rest of the last one is dropped.
#[test]
fn a_long_item_takes_more_records_hrlhlhpdf801() {
    let f = Folder::new("long");
    let read = |set: &str| program("P", set, "01 L PIC X(10).\n01 S PIC X(4).", "    ACCEPT L\n    ACCEPT S\n    DISPLAY '<' L '><' S '>'\n    STOP RUN.");
    f.write("in", b"ab\ncdef\nghij\nklmn\n");
    shows(&f, &[read("INDD\"in 4 L\"")], &[], &[], "<ab  cdefgh><klmn>\n");
    f.write("in", b"abcdefghijklmnop");
    shows(&f, &[read("INDD\"in 4 R\"")], &[], &[], "<abcdefghij><mnop>\n");
}

/// A line longer than the record, which is refused there, a last line without its end, and a last record of R which is not complete, for which READ
/// is not successful with 9/018 (RT018, emrunt of Server Express 2.0): as READ of a file with these records has them.
#[test]
fn records_of_other_lengths_are_as_read_has_them_hrcdrhcdir3o() {
    let f = Folder::new("lengths");
    let with_read = |kind: &str| {
        whole("SOURCEFORMAT\"FIXED\"", &format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'in'\n    ORGANIZATION {kind} SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\nPROCEDURE DIVISION.\n    OPEN INPUT F\n    PERFORM 3 TIMES\n    READ F\n    DISPLAY '<' R '>'\n    END-PERFORM\n    STOP RUN."))
    };
    let with_accept = |kind: &str| program("P", &format!("INDD\"in 4 {kind}\""), "01 R PIC X(4).", "    PERFORM 3 TIMES\n    ACCEPT R\n    DISPLAY '<' R '>'\n    END-PERFORM\n    STOP RUN.");
    f.write("in", b"ab\nabcdefg\n");
    for program in [with_read("LINE"), with_accept("L")] {
        stops(&f, &[program], &[], "<ab  >\n", "as it is not known what Micro Focus does with a line which is longer than the record");
    }
    f.write("in", b"abcd\n\nhi");
    for program in [with_read("LINE"), with_accept("L")] {
        shows(&f, &[program], &[], &[], "<abcd>\n<    >\n<hi  >\n");
    }
    // The guide has the message.
    let told = "failed with the status 9/018";
    for language in ["", "zh/", "ja/"] {
        let page = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/{language}using/file-statuses.md"));
        assert!(std::fs::read_to_string(&page).unwrap().contains(&format!("`{told}`")), "{}", page.display());
    }
    f.write("in", b"abcdefghij");
    for program in [with_read(""), with_accept("R")] {
        // It is no end of the file, which UDI078 would accept.
        for options in [&[][..], &["--unspecified", "UDI078=unguaranteed"]] {
            stops(&f, std::slice::from_ref(&program), options, "<abcd>\n<efgh>\n", told);
        }
    }
}

/// No file: OPEN has the status 35, and the program has no FILE STATUS for this file, nor does a declarative for INPUT count for it.
#[test]
fn a_missing_file_stops_the_program_hrcdrhcdir3o() {
    let f = Folder::new("missing");
    stops(&f, &[program("P", "INDD\"none\"", THREE, "    DISPLAY 'BEFORE'\n    ACCEPT A\n    DISPLAY 'AFTER'\n    STOP RUN.")], &[], "BEFORE\n", "opening none");
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'other'.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION.\nDECLARATIVES.\nD SECTION.\n    USE AFTER ERROR PROCEDURE ON INPUT.\n    DISPLAY 'DECLARED'.\nEND DECLARATIVES.\nM SECTION.\n    ACCEPT A\n    DISPLAY 'AFTER'\n    STOP RUN.";
    stops(&f, &[whole("INDD\"none\"", text)], &[], "", "opening none");
}

/// UDI078: the end of the file, which no page tells: refused where ACCEPT meets it, by default and where values are measured; with
/// `unguaranteed`, what no record gave keeps its value.
#[test]
fn the_end_of_the_file_hrcdrhcdir3o_udi078() {
    let f = Folder::new("end");
    let two = program("P", "INDD\"in 4\"", "01 A PIC X(4) VALUE '----'.\n01 L PIC X(6) VALUE '++++++'.", "    ACCEPT A\n    DISPLAY A\n    ACCEPT L\n    DISPLAY L\n    ACCEPT A\n    DISPLAY A\n    ACCEPT L\n    DISPLAY L\n    STOP RUN.");
    let taken = ["--unspecified", "UDI078=unguaranteed"];
    for (bytes, before, item, kept) in [
        (b"".as_slice(), "", "A", "----\n++++++\n----\n++++++\n"),
        (b"abcd\n", "abcd\n", "L", "abcd\n++++++\nabcd\n++++++\n"),
        (b"abcd\nef\n", "abcd\n", "L", "abcd\nef  ++\nabcd\nef  ++\n"),
    ] {
        f.write("in", bytes);
        for level in [&[][..], &["--unspecified", "measured"]] {
            stops(&f, std::slice::from_ref(&two), level, before, &format!("not supported: ACCEPT {item} at the end of the file in, which it reads by INDD (HRCDRHCDIR3O) (UDI078 "));
        }
        shows(&f, std::slice::from_ref(&two), &taken, &[], kept);
    }
}

/// HRCDRHCDIR3O: an external file, so all programs of the run unit read the same one, also a nested program and one which was cancelled. With
/// another length it is not the same file, as for other EXTERNAL files (HRLHLHPDF409).
#[test]
fn programs_of_a_run_unit_share_the_file_hrcdrhcdir3o_hrlhlhpdf409() {
    let f = Folder::new("called");
    f.write("in", b"1\n2\n3\n4\n5\n");
    let one = "01 X PIC X.";
    let main = "    ACCEPT X\n    DISPLAY 'P' X\n    CALL 'S'\n    CANCEL 'S'\n    CALL 'S'\n    ACCEPT X\n    DISPLAY 'P' X\n    STOP RUN.";
    let sub = "    ACCEPT X FROM SYSIN\n    DISPLAY 'S' X\n    EXIT PROGRAM.";
    let (first, second) = (program("P", "INDD\"in\"", one, main), program("S", "INDD\"in\"", one, sub));
    shows(&f, &[first.clone(), second], &[], &[], "P1\nS2\nS3\nP4\n");
    stops(&f, &[first.clone(), program("S", "INDD\"in 72\"", one, sub)], &[], "P1\n", "the length of its records is not the same for the EXTERNAL file in in P and in S");
    stops(&f, &[first, program("S", "INDD\"in 80 R\"", one, sub)], &[], "P1\n", "its organization is not the same for the EXTERNAL file in in P and in S");
    let nested = format!("{}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{one}\nPROCEDURE DIVISION.\n{sub}\nEND PROGRAM S.\nEND PROGRAM P.", format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{one}\nPROCEDURE DIVISION.\n{main}"));
    shows(&f, &[whole("INDD\"in\"", &nested)], &[], &[], "P1\nS2\nS3\nP4\n");
}

/// The file which ACCEPT reads and one with a SELECT on the same path are two: each reads all of it, and one which is open for OUTPUT keeps the
/// other out (BKFHFHSHAFS012). An EXTERNAL file with the name of INDD in the program is another one, too.
#[test]
fn a_file_of_the_program_is_another_one_bkfhfhshafs012() {
    let f = Folder::new("select");
    f.write("in", b"1\n2\n");
    f.write("other", b"9\n");
    let with = |name: &str, path: &str, procedure: &str| {
        whole("INDD\"in\"", &format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT {name} ASSIGN TO '{path}'\n    ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD {name} IS EXTERNAL.\n01 R PIC X.\nWORKING-STORAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."))
    };
    let read = |name: &str| format!("    OPEN INPUT {name}\n    ACCEPT X\n    READ {name}\n    DISPLAY X R\n    ACCEPT X\n    DISPLAY X\n    CLOSE {name}");
    shows(&f, &[with("G", "in", &read("G"))], &[], &[], "11\n2\n");
    shows(&f, &[with("IN", "other", &read("IN"))], &[], &[], "19\n2\n");
    f.write("in", b"1\n2\n");
    let (out, errors, code) = both(&f, &[with("G", "in", "    OPEN OUTPUT G\n    ACCEPT X\n    DISPLAY X")], &[], &[]);
    assert!(out.is_empty() && errors.contains("opening in") && errors.contains("9/065") && code != Some(0), "{out} {errors}");
}

/// The name is mapped as other external names: by dd_, DD_ and the name itself in the environment (BKFHFHNAMEU002), also where the program sets it.
#[test]
fn the_name_is_mapped_hrcdrhcdir3o_bkfhfhnameu002() {
    let f = Folder::new("mapped");
    f.write("SYSIN", b"0\n");
    f.write("mapped", b"1\n");
    let read = |before: &str| program("P", "INDD", "01 X PIC X.", &format!("{before}    ACCEPT X\n    DISPLAY X\n    STOP RUN."));
    shows(&f, &[read("")], &[], &[], "0\n");
    for name in ["dd_SYSIN", "DD_SYSIN", "SYSIN"] {
        shows(&f, &[read("")], &[], &[(name, "mapped")], "1\n");
    }
    shows(&f, &[read("    DISPLAY 'dd_SYSIN' UPON ENVIRONMENT-NAME\n    DISPLAY 'mapped' UPON ENVIRONMENT-VALUE\n")], &[], &[], "1\n");
}

/// HRLHLHPDF801: the characters go into items of USAGE DISPLAY as they are.
#[test]
fn items_get_the_characters_as_they_are_hrlhlhpdf801() {
    let f = Folder::new("items");
    f.write("in", b"0042\n12.50\nab12\nXY\nq\n");
    let data = "01 N PIC 9(4).\n01 E PIC ZZ.ZZ.\n01 G.\n   02 G1 PIC XX.\n   02 G2 PIC 99.\n01 T PIC X(6) VALUE '------'.\n01 O.\n   02 I PIC X OCCURS 3 VALUE '.'.\n01 K PIC 9 VALUE 2.";
    let procedure = "    ACCEPT N\n    ADD 1 TO N\n    ACCEPT E\n    ACCEPT G\n    ADD 1 TO G2\n    ACCEPT T(3:2)\n    ACCEPT I(K)\n    DISPLAY N ' ' E ' ' G ' ' T ' ' O\n    STOP RUN.";
    shows(&f, &[program("P", "INDD\"in\"", data, procedure)], &[], &[], "0043 12.50 ab13 --XY-- .q.\n");
}

/// With EBCDIC data a line sequential file is ASCII and is converted, and a record sequential one has the bytes of the data.
#[test]
fn files_of_programs_with_ebcdic_data_hrcdrhcdir3o_hrcdrhcdir1q() {
    let f = Folder::new("ebcdic");
    let read = |file: &str| program("P", &format!("CHARSET\"EBCDIC\" INDD\"{file}\""), "01 X PIC X(3).", "    ACCEPT X\n    IF X = 'AB1' AND X < '1' DISPLAY X UPON CONSOLE END-IF\n    STOP RUN.");
    f.write("in", b"AB1\n");
    shows(&f, &[read("in 3 L")], &[], &[], "AB1\n");
    f.write("in", b"\xC1\xC2\xF1");
    shows(&f, &[read("in 3 R")], &[], &[], "AB1\n");
}

/// Two runs at once read the file each on its own.
#[test]
fn two_runs_read_the_file_at_once_hrcdrhcdir3o() {
    let f = Folder::new("two");
    f.write("in", b"1\n2\n");
    f.write("p.cbl", program("P", "INDD\"in\"", "01 X PIC X.", "    ACCEPT X\n    DISPLAY X\n    ACCEPT X FROM CONSOLE\n    ACCEPT X\n    DISPLAY X\n    STOP RUN.").as_bytes());
    let source = [f.0.join("p.cbl")];
    let executable = native::options().ok().map(|n| compiled(&f, &source, n, &[]));
    let start = |is_compiled: bool| {
        let mut c = match (&executable, is_compiled) {
            (Some(e), true) => Command::new(e),
            _ => {
                let mut c = cobaltite();
                c.args(["run", "--dialect", "MF", "--rules"]).arg(f.0.join("unix.toml")).arg(&source[0]);
                c
            }
        };
        c.current_dir(&f.0).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
    };
    // All wait at the console, with the file open or about to be, until the last has started.
    let mut all = [start(false), start(true), start(false), start(true)];
    for child in &mut all {
        child.stdin.take().unwrap().write_all(b"go\n").unwrap();
    }
    for child in all {
        assert_eq!(ended(&child.wait_with_output().unwrap()), ("1\n2\n".to_string(), String::new(), Some(0)));
    }
    assert_eq!(std::fs::read(Path::new(&f.0).join("in")).unwrap(), b"1\n2\n");
}

/// cyadir of Object COBOL 4.1: the default settings of INDD are those of SYSIN, for whose files "larger records are truncated to these maximums": the
/// rest of a longer line is dropped, also of one with a tab or a last one without its end. The pages of Net Express 3.0 and Server Express 2.0
/// and later do not say so, and there such a line is refused as by READ (HRCDRHCDIR3O).
#[test]
fn a_longer_line_is_cut_in_object_cobol_4_1_cyadir_hrcdrhcdir3o() {
    let f = Folder::new("cut");
    let read = program("P", "INDD\"in 4 L\"", "01 R PIC X(4).\n01 L PIC X(6).", "    ACCEPT R\n    DISPLAY '<' R '>'\n    ACCEPT R\n    DISPLAY '<' R '>'\n    ACCEPT L\n    DISPLAY '<' L '>'\n    STOP RUN.");
    f.write("in", b"abcdefg\nh\tij\nklmnop\nqrstuv");
    f.release("MF:OC-4.1");
    shows(&f, std::slice::from_ref(&read), &[], &[], "<abcd>\n<h   >\n<klmnqr>\n");
    for syntax in ["MF:NE-3.0", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.3-U2", "MF:VC-12.0"] {
        f.release(syntax);
        stops(&f, std::slice::from_ref(&read), &[], "", "as it is not known what Micro Focus does with a line which is longer than the record");
    }
    // A file of the program with a SELECT has what READ does with such a line, also there.
    let with_read = whole("SOURCEFORMAT\"FIXED\"", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'in'\n    ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(4).\nPROCEDURE DIVISION.\n    OPEN INPUT F\n    READ F\n    DISPLAY R\n    STOP RUN.");
    f.release("MF:OC-4.1");
    stops(&f, &[with_read], &[], "", "as it is not known what Micro Focus does with a line which is longer than the record");
}

/// COBOL 3.2 and the levels before it have no INDD: the list of its directives has only SYSIN (system-reference-2-30 and system-reference-2-44 of
/// COBOL for UNIX, MPE/iX 5.0), and Object COBOL 4.1 is the first with it (cyadir). Refused before anything runs, and so is NOINDD.
#[test]
fn no_indd_before_object_cobol_4_1_cyadir_system_reference_2_44() {
    let f = Folder::new("before");
    f.write("in", b"1\n");
    for syntax in ["MF:COBOL-3.2", "MF:LEVEL-9", "MF:LEVEL-1"] {
        f.release(syntax);
        for set in ["INDD\"in\"", "NOINDD"] {
            refuses(&f, &[program("P", set, "01 X PIC X.", "    DISPLAY 'BEFORE'\n    ACCEPT X\n    STOP RUN.")], &[], "which came with Object COBOL 4.1: the list of the directives of COBOL 3.2");
        }
    }
}

/// Pointers, references to objects and bits do not get characters: refused before anything runs, where the statement is not reached too.
#[test]
fn items_which_have_no_characters_are_refused_hrcdrhcdir3o() {
    let f = Folder::new("pointer");
    f.write("in", b"abcdefgh\n");
    let (pointer, object) = ("P is a pointer, and cannot be used here", "P is an object reference, which only SET, INVOKE and conditions can have");
    let bits = "not supported: P here, as it has USAGE BIT (HRLHLHPDF40Q)";
    for (item, procedure, why) in [
        ("01 P USAGE POINTER.", "    DISPLAY 'BEFORE'\n    ACCEPT P", pointer),
        ("01 P USAGE PROCEDURE-POINTER.", "    DISPLAY 'BEFORE'\n    ACCEPT P FROM SYSIN", pointer),
        ("01 P USAGE POINTER.", "    DISPLAY 'BEFORE'\n    STOP RUN.\nNEVER.\n    ACCEPT P", pointer),
        ("01 P USAGE OBJECT REFERENCE.", "    DISPLAY 'BEFORE'\n    ACCEPT P", object),
        ("01 P PIC 1(4) BIT.", "    DISPLAY 'BEFORE'\n    ACCEPT P", bits),
    ] {
        refuses(&f, &[program("P", "INDD\"in\"", item, &format!("{procedure}\n    STOP RUN."))], &[], why);
    }
}

/// With RM an EXIT PROGRAM closes the files of the program (HRCDRHCDIR5R), and no page tells whether it closes external ones, as that of INDD (HRCDRHCDIR3O) is:
/// refused before anything runs, where the ACCEPT comes after the EXIT PROGRAM too. Without RM, or without an EXIT PROGRAM, it runs.
#[test]
fn exit_program_with_rm_is_refused_hrcdrhcdir3o_hrcdrhcdir5r() {
    let f = Folder::new("rm");
    f.write("in", b"1\n2\n3\n");
    let one = "01 X PIC X.";
    let main = |set: &str| program("P", &format!("{set} INDD\"in\""), one, "    ACCEPT X\n    DISPLAY X UPON CONSOLE\n    CALL 'S'\n    ACCEPT X\n    DISPLAY X UPON CONSOLE\n    STOP RUN.");
    let why = "not supported: EXIT PROGRAM with RM in a program whose ACCEPT or DISPLAY uses the file of INDD or OUTDD";
    for sub in ["    ACCEPT X\n    DISPLAY X UPON CONSOLE\n    EXIT PROGRAM.", "    IF X = '9' EXIT PROGRAM END-IF.\n    ACCEPT X\n    DISPLAY X UPON CONSOLE\n    GOBACK."] {
        refuses(&f, &[main("RM"), program("S", "RM INDD\"in\"", one, sub)], &[], why);
        shows(&f, &[main(""), program("S", "INDD\"in\"", one, sub)], &[], &[], "1\n2\n3\n");
    }
    shows(&f, &[main("RM"), program("S", "RM INDD\"in\"", one, "    ACCEPT X\n    DISPLAY X UPON CONSOLE\n    GOBACK.")], &[], &[], "1\n2\n3\n");
    shows(&f, &[main("RM"), program("S", "RM INDD\"in\"", one, "    DISPLAY 'S' UPON CONSOLE\n    EXIT PROGRAM.")], &[], &[], "1\nS\n2\n");
}
