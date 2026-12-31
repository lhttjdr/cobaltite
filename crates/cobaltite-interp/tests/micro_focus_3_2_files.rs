//! The file-name mapping of COBOL 3.2 by programs run with `MF:COBOL-3.2`, and with `MF:LEVEL-10`, which is 3.2 or Object COBOL
//! 4.1: "Operation" in ch 11, External File-name Mapping, p. 51 of the Micro Focus COBOL System Reference Vol 1 (HP
//! B2433-90044, Issue 2 April 1994: BB243390044.15145/51), COBDATA also in App L, p. 72 of Vol 2 (B2433-90046:
//! BB243390046.15153/72), the run-time configuration file in ch 26, p. 19 of Vol 2 (BB243390046.15153/19). The programs
//! set the variables themselves (DISPLAY UPON ENVIRONMENT-NAME and ENVIRONMENT-VALUE), which the mapping reads as those
//! of the environment.

mod unix_names;

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(source: &str, syntax: &str, platform: Option<Platform>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = platform;
    rules.syntax = Some(syntax.to_string());
    let rules = std::sync::Arc::new(rules);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// A program which sets `variables`, then opens the file assigned to `to` (as written after ASSIGN TO) in `mode`,
/// INPUT or OUTPUT: the status, and what it reads, or the error which stops it.
fn opened_by(to: &str, variables: &[(&str, &str)], mode: &str, syntax: &str, platform: Option<Platform>) -> String {
    let set: String = variables
        .iter()
        .map(|(n, v)| format!("    DISPLAY \"{n}\" UPON ENVIRONMENT-NAME\n    DISPLAY \"{v}\" UPON ENVIRONMENT-VALUE\n"))
        .collect();
    let action = if mode == "INPUT" { "READ F DISPLAY R" } else { "WRITE R FROM \"new\"" };
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         \x20   SELECT F ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n{set}    OPEN {mode} F\n    DISPLAY S\n\
         \x20   IF S = \"00\" {action} CLOSE F END-IF\n    STOP RUN.\n"
    );
    let mut out = Vec::new();
    match run(&lowered(&source, syntax, platform).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

fn opened(to: &str, variables: &[(&str, &str)]) -> String {
    opened_by(to, variables, "INPUT", "MF:COBOL-3.2", Some(Platform::Unix))
}

/// A program which sets `variables`, then runs what is at `%SET%`; the output, or what stopped it.
fn run_with(source: &str, variables: &[(&str, &str)], syntax: &str, platform: Option<Platform>) -> String {
    let set: String = variables
        .iter()
        .map(|(n, v)| format!("    DISPLAY \"{n}\" UPON ENVIRONMENT-NAME\n    DISPLAY \"{v}\" UPON ENVIRONMENT-VALUE\n"))
        .collect();
    let source = source.replace("%SET%", &set);
    let mut out = Vec::new();
    match run(&lowered(&source, syntax, platform).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// A line sequential file `F` assigned to `to`, with records of 3 bytes; `body` is the PROCEDURE DIVISION.
fn line_program(to: &str, body: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         \x20   SELECT F ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
         01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n%SET%{body}\n"
    )
}

/// A folder of its own, with in.txt, which holds "abc".
fn folder(name: &str) -> std::path::PathBuf {
    let dir = unix_names::folder(&format!("cobaltite-mf32-{}-{name}", std::process::id()));
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("in.txt"), "abc\n").unwrap();
    dir
}

/// What the mapping of 3.2 maps (BB243390044.15145/51): the first element by dd_, with `.` written `_`; several paths
/// apart by `:`, looked for in turn, a new file made in the first; ASSIGN TO EXTERNAL by what follows the final hyphen,
/// also by the variable without dd_ (also ch 13, p. 59: BB243390044.15145/59); `$` first forces the mapping, and is
/// "file not found", 35, without it; COBDATA, which begins with a colon, the current directory first
/// (BB243390046.15153/72). Level 10 alone maps a name which both 3.2 and Object COBOL 4.1 map to the same file.
#[test]
fn mapped_by_cobol_3_2_bb243390044_15145_51() {
    let dir = folder("mapped");
    let d = dir.display().to_string();
    let file = format!("{d}/in.txt");
    assert_eq!(opened("\"D32/in.txt\"", &[("dd_D32", &d)]), "00\nabc\n");
    assert_eq!(opened("\"F32.PNT\"", &[("dd_F32_PNT", &file)]), "00\nabc\n");
    assert_eq!(opened("\"L32/in.txt\"", &[("dd_L32", &format!("{d}/none:{d}"))]), "00\nabc\n");
    let written = opened_by("\"L32/out.txt\"", &[("dd_L32", &format!("{d}/sub:{d}"))], "OUTPUT", "MF:COBOL-3.2", Some(Platform::Unix));
    assert_eq!(written, "00\n");
    assert!(dir.join("sub").join("out.txt").exists());
    assert_eq!(opened("EXTERNAL UT-X32", &[("X32", &file)]), "00\nabc\n");
    assert_eq!(opened("EXTERNAL A-B-C-Y32", &[("dd_Y32", &file)]), "00\nabc\n");
    assert_eq!(opened("\"$G32\"", &[("dd_G32", &file)]), "00\nabc\n");
    assert_eq!(opened("\"$G32\"", &[]), "35\n");
    assert_eq!(opened("\"in.txt\"", &[("COBDATA", &format!(":{d}/none:{d}"))]), "00\nabc\n");
    assert_eq!(opened_by("\"D32/in.txt\"", &[("dd_D32", &d)], "INPUT", "MF:LEVEL-10", Some(Platform::Unix)), "00\nabc\n");
    // EXTEND with a path list: looked for in turn, as for any mode ("If the file-name is not found ... the search
    // continues with the next directory", p. 72 of Vol 2: BB243390046.15153/72), so the file of the second path grows.
    std::fs::write(dir.join("ext.txt"), "abc\n").unwrap();
    let extended = opened_by("\"L32/ext.txt\"", &[("dd_L32", &format!("{d}/none:{d}"))], "EXTEND", "MF:COBOL-3.2", Some(Platform::Unix));
    assert_eq!(extended, "00\n");
    assert_eq!(std::fs::read_to_string(dir.join("ext.txt")).unwrap(), "abc\nnew\n");
    // ASSIGN TO EXTERNAL with hyphens, by what follows the final one, in 3.2, Object COBOL 4.1 (2.3.2 of fhname) and
    // level 10 alone, which maps it as both do.
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10"] {
        assert_eq!(opened_by("EXTERNAL UT-S-MASTER", &[("dd_MASTER", &file)], "INPUT", syntax, Some(Platform::Unix)), "00\nabc\n", "{syntax}");
    }
    // MFN-010: $file1 with the variable $file1 set; dd_file1 goes before it.
    assert_eq!(opened("\"$G32\"", &[("$G32", &file)]), "00\nabc\n");
    assert_eq!(opened("\"$G32\"", &[("dd_G32", &file), ("$G32", &format!("{d}/none"))]), "00\nabc\n");
    // MFN-011: EXTERNAL UT-Z32 with $Z32, $Z32 before Z32, dd_Z32 before $Z32.
    assert_eq!(opened("EXTERNAL UT-Z32", &[("$Z32", &file)]), "00\nabc\n");
    assert_eq!(opened("EXTERNAL UT-Z32", &[("$Z32", &file), ("Z32", &format!("{d}/none"))]), "00\nabc\n");
    assert_eq!(opened("EXTERNAL UT-Z32", &[("dd_Z32", &file), ("$Z32", &format!("{d}/none"))]), "00\nabc\n");
    // MFN-009: only a leading $ is special: x/$y maps x alone; x$y is one first element.
    std::fs::write(dir.join("$y"), "abc\n").unwrap();
    assert_eq!(opened("\"X32/$y\"", &[("dd_X32", &d)]), "00\nabc\n");
    assert_eq!(opened("\"X32/$y\"", &[]), "35\n");
    assert_eq!(opened("\"X32$y\"", &[("dd_X32", &d)]), "35\n");
    assert_eq!(opened("\"X32$y\"", &[("dd_X32$y", &file)]), "00\nabc\n");
    // Object COBOL 4.1 (2.3.5, 2.3.1, 2.3.2): $file1, $file1 before file1, $ for level 10; EXTERNAL $Z.
    for syntax in ["MF:OC-4.1", "MF:LEVEL-10"] {
        assert_eq!(opened_by("\"$G32\"", &[("dd_G32", &file)], "INPUT", syntax, Some(Platform::Unix)), "00\nabc\n", "{syntax}");
        assert_eq!(opened_by("\"$G32\"", &[("$G32", &file)], "INPUT", syntax, Some(Platform::Unix)), "00\nabc\n", "{syntax}");
        assert_eq!(opened_by("\"$G32\"", &[], "INPUT", syntax, Some(Platform::Unix)), "35\n", "{syntax}");
        assert_eq!(opened_by("EXTERNAL UT-Z32", &[("$Z32", &file)], "INPUT", syntax, Some(Platform::Unix)), "00\nabc\n", "{syntax}");
    }
    // MFN-007 and MFN-013: Object COBOL 4.1 $ without a variable gives 35 in every mode and makes no file; a list is
    // searched in INPUT, I-O, OUTPUT and EXTEND, and a file in none is made in the first path.
    let a = format!("{d}/a");
    let b = format!("{d}/b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let modes = line_program("\"$NOFILE\"", "    OPEN INPUT F DISPLAY S\n    OPEN OUTPUT F DISPLAY S\n    DELETE FILE F DISPLAY S\n    STOP RUN.");
    assert_eq!(run_with(&modes, &[], "MF:OC-4.1", Some(Platform::Unix)), "353535");
    let delete_missing = line_program("\"$NOFILE\"", "    DELETE FILE F DISPLAY S\n    STOP RUN.");
    assert_eq!(run_with(&delete_missing, &[], "MF:OC-4.1", Some(Platform::Unix)), "35");
    let io_prog = line_program("\"DIR/f.txt\"", "    OPEN INPUT F DISPLAY S\n    OPEN OUTPUT F DISPLAY S\n    OPEN EXTEND F DISPLAY S\n    STOP RUN.");
    let list: String = format!("{a};{b};");
    std::fs::write(dir.join("b").join("f.txt"), "abc\n").unwrap();
    let out = run_with(&io_prog, &[("dd_DIR", &list)], "MF:OC-4.1", Some(Platform::Unix));
    assert!(out.starts_with("00"), "{out}");
    assert!(!dir.join("a").join("f.txt").exists(), "the file in /b is used, not /a");
    // In none: OPEN INPUT 35, then OUTPUT makes it in the first path.
    std::fs::remove_file(dir.join("b").join("f.txt")).unwrap();
    let none = run_with(&io_prog, &[("dd_DIR", &list)], "MF:OC-4.1", Some(Platform::Unix));
    assert!(none.starts_with("35"), "{none}");
    assert!(dir.join("a").join("f.txt").exists(), "OPEN OUTPUT makes the file in the first path");
    // EXTEND alone in none makes it in /a; I-O alone in none makes it in /a.
    for (body, name) in [
        ("    OPEN EXTEND F DISPLAY S\n    STOP RUN.", "ext.txt"),
        ("    OPEN I-O F DISPLAY S\n    STOP RUN.", "io.txt"),
    ] {
        let prog = line_program(&format!("\"D2/{name}\""), body);
        let l2 = format!("{a};{b};");
        let _ = std::fs::remove_file(dir.join("a").join(name));
        let out = run_with(&prog, &[("dd_D2", &l2)], "MF:OC-4.1", Some(Platform::Unix));
        assert!(out.starts_with("00") || out.starts_with("05"), "{name}: {out}");
        assert!(dir.join("a").join(name).exists(), "OPEN of {name} makes it in the first path");
    }
    // An indexed file with $ without a variable: 35, no file made (MFN-007).
    let indexed = "IDENTIFICATION DIVISION.\nPROGRAM-ID. K.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                   SELECT F ASSIGN TO \"$KIDX\" ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY KR FILE STATUS S.\n\
                   DATA DIVISION.\nFILE SECTION.\nFD F.\n01 RKR.\n   03 KR PIC XX.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\n\
                   PROCEDURE DIVISION.\n%SET%    OPEN INPUT F DISPLAY S\n    OPEN OUTPUT F DISPLAY S\n    STOP RUN.\n";
    assert_eq!(run_with(indexed, &[], "MF:OC-4.1", Some(Platform::Unix)), "3535");
    assert!(!dir.join("$KIDX").exists());
    // A routine which names the file: refused, of a name which the mapping of file names gives no place.
    let routine = "IDENTIFICATION DIVISION.\nPROGRAM-ID. C.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 NM PIC X(20) VALUE \"$ROUT\".\n\
                   01 M PIC X COMP-X VALUE 1.\n01 Z PIC X COMP-X VALUE 0.\n01 H PIC X(4) COMP-5.\nPROCEDURE DIVISION.\n%SET%\
                   CALL \"CBL_OPEN_FILE\" USING NM M Z Z H\n    DISPLAY RETURN-CODE\n    STOP RUN.\n";
    let refused = run_with(routine, &[], "MF:OC-4.1", Some(Platform::Unix));
    assert!(refused.contains("of a name which the mapping of file names gives no place, which is no file") && refused.contains("HRCLRHCALL3G"), "{refused}");
    // Levels 1 to 9 keep their rules (MFN-050 to MFN-053).
    for syntax in ["MF:LEVEL-9", "MF:LEVEL-5"] {
        let out = run_with(&line_program("\"$G32\"", "    OPEN INPUT F DISPLAY S\n    STOP RUN."), &[("dd_G32", &file)], syntax, Some(Platform::Unix));
        assert!(out.contains("with $, of which the filename mapping of Object COBOL 4.1 tells nothing (2.3 of fhname)"), "{syntax}: {out}");
        let out = run_with(&line_program("\"DIR/f\"", "    OPEN INPUT F DISPLAY S\n    STOP RUN."), &[("dd_DIR", &format!("{a};{b};"))], syntax, Some(Platform::Unix));
        assert!(out.contains("whose environment variable for DIR has several paths"), "{syntax}: {out}");
        let ext = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                   SELECT F ASSIGN TO EXTERNAL UT-Z ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
                   01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n%SET%    OPEN INPUT F DISPLAY S\n\
                   IF S = \"00\" READ F DISPLAY R END-IF\n    STOP RUN.\n";
        // With $Z only the literal Z is opened (35 if absent); with Z and $Z, Z is mapped (MFN-052, MFN-053).
        let out = run_with(ext, &[("$Z", &file)], syntax, Some(Platform::Unix));
        assert_eq!(out, "35", "{syntax}");
        let out = run_with(ext, &[("Z", &file), ("$Z", &format!("{d}/none"))], syntax, Some(Platform::Unix));
        assert_eq!(out, "00abc", "{syntax}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the mapping of 3.2 refuses, each at the OPEN which reaches it (BB243390044.15145/51; BB243390046.15153/72): what
/// the pages do not tell, and what is not done here.
#[test]
fn refused_by_cobol_3_2_bb243390044_15145_51() {
    let dir = folder("refused");
    let d = dir.display().to_string();
    let has = |shown: String, part: &str| assert!(shown.starts_with("not supported: the file ") && shown.contains(part), "{part:?}: {shown}");
    // Only the book of UNIX is here.
    has(opened_by("\"A32\"", &[], "INPUT", "MF:COBOL-3.2", None), Platform::HOW_TO_SET);
    has(opened_by("\"A32\"", &[], "INPUT", "MF:COBOL-3.2", Some(Platform::Windows)), "that of UNIX");
    // dd_ and DD_ to different paths, which are one variable on Windows; an empty path for a name of one element.
    if !cfg!(windows) {
        has(opened("\"K32\"", &[("dd_K32", "a"), ("DD_K32", "b")]), "both set");
    }
    has(opened("\"E32\"", &[("dd_E32", ":x")]), "empty path");
    // $: a path list or a pipe, the sentence of p. 51; a $ variable which has file1 set is MFN-026.
    has(opened("\"$H32\"", &[("dd_H32", "a:b")]), "directory path list");
    has(opened("\"$H32\"", &[("dd_H32", "<ls")]), "It is not supported to a directory path list, pipes or to split index and data-names");
    has(opened("\"$H32\"", &[("dd_H32", "&/a&/b")]), "split index and data-names");
    has(opened("\"$H32\"", &[("H32", "a")]), "does not search for H32");
    has(opened("\"$H32/x\"", &[]), "no file-name");
    // EXTERNAL with a hyphen which nothing maps, or a $ variable.
    has(opened("EXTERNAL UT-NONE32", &[]), "final hyphen");
    for syntax in ["MF:OC-4.1", "MF:LEVEL-10"] {
        has(opened_by("EXTERNAL UT-S-NONE41", &[], "INPUT", syntax, Some(Platform::Unix)), "final hyphen");
    }
    // Object COBOL 4.1: the MFN-008 sentence for the value of $, MFN-026 for file1 alone, MFN-027 for $ before a path.
    has(opened_by("\"$H32\"", &[("dd_H32", "a;b")], "INPUT", "MF:OC-4.1", Some(Platform::Unix)), "It is not supported to a directory path list, pipes or to split index and data-names");
    has(opened_by("\"$H32\"", &[("H32", "a")], "INPUT", "MF:OC-4.1", Some(Platform::Unix)), "does not search for H32");
    has(opened_by("\"$H32/x\"", &[], "INPUT", "MF:OC-4.1", Some(Platform::Unix)), "no page tells what $ before");
    // Levels 1 to 9 keep the previous refusals with the previous words (MFN-050, MFN-051).
    for syntax in ["MF:LEVEL-9", "MF:LEVEL-5"] {
        has(opened_by("\"$H32\"", &[("dd_H32", "x")], "INPUT", syntax, Some(Platform::Unix)), "with $, of which the filename mapping of Object COBOL 4.1 tells nothing (2.3 of fhname)");
        has(opened_by("\"D32/x\"", &[("dd_D32", "/a;/b;")], "INPUT", syntax, Some(Platform::Unix)), "whose environment variable for D32 has several paths, /a;/b; (BKFHFHNAMES009)");
        has(opened_by("\"D32/x\"", &[("dd_D32", "<ls")], "INPUT", syntax, Some(Platform::Unix)), "sets up a pipe");
    }
    // Not done here.
    has(opened("\"%NLS%P32\"", &[]), "National Language Support");
    has(opened("\"P32\"", &[("dd_P32", "%NLS%p")]), "National Language Support");
    has(opened("\"P32\"", &[("dd_P32", "&/a/data.dat&/b/data.idx")]), "index and the data");
    has(opened("\"P32\"", &[("dd_P32", "<ls -l")]), "pipe");
    // COBDATA: without its colon; after dd_, where the name dd_ gives is only in another directory of COBDATA; with
    // a dd_ path list.
    has(opened("\"in.txt\"", &[("COBDATA", &d)]), "must begin with a colon");
    let only_there = format!("cobaltite-mf32-{}-only.txt", std::process::id());
    std::fs::write(dir.join(&only_there), "xyz\n").unwrap();
    has(opened("\"M32\"", &[("dd_M32", &only_there), ("COBDATA", &format!(":{d}"))]), "does not tell whether COBDATA also applies");
    has(opened("\"N32/in.txt\"", &[("dd_N32", &format!("{d}/none:{d}")), ("COBDATA", &format!(":{d}"))]), "whether COBDATA applies");
    // Level 10 alone, where 3.2 and Object COBOL 4.1 give different files, or one refuses; $ with no variable is 35
    // by both (MFN-010, MFN-011).
    has(opened_by("\"Q32/in.txt\"", &[("dd_Q32", &format!("{d}/none:{d}"))], "INPUT", "MF:LEVEL-10", Some(Platform::Unix)), "name the product, as MF:COBOL-3.2 or MF:OC-4.1");
    assert_eq!(opened_by("\"$G32\"", &[], "INPUT", "MF:LEVEL-10", Some(Platform::Unix)), "35\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run-time configuration file of 3.2 is "$COBDIR/cobconfig if COBCONFIG is undefined" (BB243390046.15153/19), not
/// $COBDIR/etc/cobconfig; its `setenv` maps a file. One which gives a variable another value than the environment has
/// is refused, as those values "override values already set in the environment" (BB243390046.15153/19) while the
/// mapping looks at dd_ environment variables first (BB243390044.15145/51). Level 10 alone, with only the file of 3.2,
/// is refused. The external file mapper, which the configuration of 3.2 cannot turn on (environment_mapper is no
/// tunable of 3.2, BB243390046.15153/19), is refused at the OPEN of a program of 3.2 which a program of a later level
/// calls, whose configuration turned it on. Each case is a run of its own ([`cobconfig_of_cobol_3_2_run`]), as the file
/// is read once.
#[test]
fn cobconfig_of_cobol_3_2_bb243390046_15153_19() {
    let dir = folder("cobconfig");
    // A relative name, as a line of more than 80 characters is refused (URR043).
    std::fs::write(dir.join("cobconfig"), "setenv dd_C32 in.txt\n").unwrap();
    let run = |syntax: &str, environment: Option<&str>| cobconfig_of_cobol_3_2(&dir, syntax, environment, None, None);
    assert_eq!(run("MF:COBOL-3.2", None), "00 abc");
    let refused = run("MF:COBOL-3.2", Some("elsewhere"));
    assert!(refused.starts_with("not supported: the file C32, as dd_C32 is set in the environment") && refused.contains("override values already set"), "{refused}");
    // The same value in both is no conflict.
    assert_eq!(run("MF:COBOL-3.2", Some("in.txt")), "00 abc");
    let refused = run("MF:LEVEL-10", None);
    assert!(refused.contains("name the product, as MF:COBOL-3.2 or MF:OC-4.1"), "{refused}");
    // The external file mapper (HRRTRHRTCF06), turned on by the configuration of the first program of the run, of a
    // later level on Windows, and no page of 3.2 tells of it: refused at the OPEN of the program of 3.2.
    let mapper = cobconfig_of_cobol_3_2(&dir, "MF:COBOL-3.2", None, Some("set environment_mapper=TRUE\n"), Some("MF"));
    assert!(mapper.starts_with("called\nnot supported: the file C32, as the run-time configuration file turns on the external file mapper"), "{mapper}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The run-time tunables of COBOL 3.2 ("Run-time Tunables", ch 26, p. 19 of the System Reference Vol 2, B2433-90046:
/// BB243390046.15153/19) when a program of 3.2 runs: those of the page are taken, a name which is no tunable of 3.2,
/// such as a tuner of later levels, is the point URR043, and a value whose effect the page does not tell is URR044,
/// each refused when the run starts, before anything is shown, at the default level and at one which would take a
/// value (neither point has one). Level 10 alone refuses what 3.2 and Object COBOL 4.1 read otherwise.
#[test]
fn tunables_of_cobol_3_2_when_run_bb243390046_15153_19() {
    let dir = folder("tunables");
    // A relative name, as a line of more than 80 characters is refused (URR043).
    std::fs::write(dir.join("cobconfig"), "setenv dd_C32 in.txt\n").unwrap();
    let run = |syntax: &str, config: &str| cobconfig_of_cobol_3_2(&dir, syntax, None, Some(config), None);
    let config = |text: &str| format!("setenv dd_C32 in.txt\n{text}");
    assert_eq!(run("MF:COBOL-3.2", &config("set lock_mode=2\nset isam_block_size=4096\nset program_search_order=2\nset long_filenames=TRUE\n")), "00 abc");
    // command_line_accept, done as in 11.0: the first ACCEPT would take the command line; this program has none.
    assert_eq!(run("MF:COBOL-3.2", &config("set command_line_accept=FALSE\n")), "00 abc");
    for (text, code) in [
        ("set environment_mapper=FALSE\n", "URR043"),
        ("set current_year=2000\n", "URR043"),
        ("set lock_mode=01\n", "URR043"),
        ("set long_filenames=FALSE\n", "URR044"),
        ("set command_line_linkage=FALSE\n", "URR044"),
    ] {
        let refused = run("MF:COBOL-3.2", &config(text));
        assert!(refused.starts_with(&format!("not supported: the line {:?}", text.trim_end())) && refused.contains(code), "{text}: {refused}");
        let refused = cobconfig_of_cobol_3_2(&dir, "MF:COBOL-3.2", None, Some(&config(text)), Some("unguaranteed"));
        assert!(refused.starts_with("not supported") && refused.contains(code) && refused.contains("no level accepts it"), "{text}: {refused}");
    }
    // A comment of more than 80 characters with its line end, and a line of more than 80 which is none (URR043).
    for text in [format!("#{}\n", "c".repeat(80)), format!("set lock_mode=1 {}\n", " ".repeat(70) + "x")] {
        let refused = run("MF:COBOL-3.2", &config(&text));
        assert!(refused.starts_with("not supported: the line") && refused.contains("URR043") && refused.contains("80 characters"), "{text}: {refused}");
    }
    // same_proc_excl_detection TRUE: settled by the manuals of 3.2 (9/065 as between run units: release notes
    // "Detection of multiple OPENs"; User Guide pp. 35 and 36; Vol 1 p. 30), and not done here.
    let refused = run("MF:COBOL-3.2", &config("set same_proc_excl_detection=TRUE\n"));
    assert!(refused.starts_with("not supported: the line \"set same_proc_excl_detection=TRUE\"") && refused.contains("9/065"), "{refused}");
    // Every line on Windows, of which the book of 3.2 tells nothing, set as well as setenv.
    for text in ["setenv dd_C32 in.txt", "set lock_mode=1"] {
        let refused = cobconfig_of_cobol_3_2(&dir, "MF:COBOL-3.2", None, Some(&format!("{text}\n")), Some("windows"));
        assert!(refused.starts_with(&format!("not supported: the line {text:?}")) && refused.contains("that of UNIX"), "{refused}");
    }
    let refused = run("MF:COBOL-3.2", &config("set skip_on_lock=TRUE\n"));
    assert!(refused.starts_with("not supported: the line \"set skip_on_lock=TRUE\"") && refused.contains("not done here"), "{refused}");
    // A value which the page does not allow is an error, which ends the run, with no number of an error.
    let wrong = run("MF:COBOL-3.2", &config("set lock_mode=3\n"));
    assert!(wrong.starts_with("the line \"set lock_mode=3\"") && wrong.contains("ends the run-time system") && !wrong.contains("COBRT079"), "{wrong}");
    // Level 10: a tuner of 11.0 which 3.2 does not have.
    let refused = run("MF:LEVEL-10", &config("set current_year=2000\n"));
    assert!(refused.starts_with("not supported: the line \"set current_year=2000\"") && refused.contains("name the product, as MF:COBOL-3.2 or MF:OC-4.1"), "{refused}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// isam_open_key_check (BB243390046.15153/19): with TRUE the keys of the program are checked against those of the file
/// when it is opened, and a conflict of these fixed file attributes makes the OPEN unsuccessful (rule 6 of OPEN, p. 58;
/// Fixed File Attributes, p. 85, of the Language Reference, BB243390047.15064) with 39 (p. 80; "ISAM Key Check" in the
/// release notes of 3.2): the file written with the key in its first two bytes, opened with the key in its third,
/// which has the same value twice. With FALSE, the default, "the key descriptions specified in the program" are not
/// verified at OPEN, and no page of 3.2 tells what OPEN and other I/O then do: that OPEN is refused, the point URR054 (T0543), before it shows
/// anything (T0527). Level 10 alone is the same with TRUE, where 3.2 and Object COBOL 4.1 both give 39, and refused
/// with FALSE, asking for the product; later levels give 39 whatever the file has (KEYCHECK, HRCDRHCDIR3Z).
#[test]
fn isam_open_key_check_of_cobol_3_2_language_reference_58_80_85() {
    let dir = folder("keys");
    let run = |syntax: &str, config: Option<&str>| cobconfig_of_cobol_3_2(&dir, syntax, None, config, Some("keys"));
    let (on, off) = (Some("set isam_open_key_check=TRUE\n"), Some("set isam_open_key_check=FALSE\n"));
    assert_eq!(run("MF:COBOL-3.2", on), "39");
    let unchecked = cobaltite_runtime::keyed::unchecked_keys_of_cobol_32_text("B", false);
    // The point URR054, which records no value: refused at the default level, and at the levels which would take a
    // value with the text of the level asked, which only a policy which reached the OPEN gives.
    for refused in [run("MF:COBOL-3.2", off), run("MF:COBOL-3.2", None)] {
        assert!(refused.starts_with(&unchecked) && refused.contains("URR054") && refused.contains("unspecified.run.isam-open-key-check-false-mf"), "{refused}");
        assert!(!refused.contains(" was asked, but "), "{refused}");
    }
    for (level, said) in [
        ("measured", "measured was asked, but no source may be measured for MF; no level accepts it"),
        ("unguaranteed", "unguaranteed was asked, but no choice is recorded; no level accepts it"),
    ] {
        for config in [off, None] {
            let refused = cobconfig_of_cobol_3_2(&dir, "MF:COBOL-3.2", None, config, Some(&format!("keys:{level}")));
            assert!(refused.starts_with(&unchecked) && refused.contains("URR054") && refused.contains(said), "{level}: {refused}");
        }
    }
    assert!(unchecked.contains("isam_open_key_check is FALSE") && unchecked.contains("BB243390046.15153/19"), "{unchecked}");
    assert_eq!(run("MF:LEVEL-10", on), "39");
    let level_10 = cobaltite_runtime::keyed::unchecked_keys_of_cobol_32_text("B", true);
    // Level 10 alone stays a plain refusal, which asks for the product.
    let refused = run("MF:LEVEL-10", off);
    assert!(refused.starts_with(&level_10) && !refused.contains("URR05"), "{refused}");
    assert!(level_10.contains("name the product, as MF:COBOL-3.2 or MF:OC-4.1"), "{level_10}");
    for later in ["MF:OC-4.1", "MF:SX-4.0-SP2", "MF"] {
        assert_eq!(run(later, off), "39", "{later}");
        assert_eq!(run(later, None), "39", "{later}");
    }
    // A run whose first program is of a later level, which reads the file by its rules and has no such tunable: the
    // program of 3.2 does not know what the file sets, TRUE here, so the refusal says so, not "FALSE, its default".
    let mixed = cobconfig_of_cobol_3_2(&dir, "MF:COBOL-3.2", None, on, Some("keys-after:MF"));
    assert!(mixed.starts_with(&format!("called\n{}", cobaltite_runtime::keyed::unchecked_keys_not_read_text("B", false))) && !mixed.contains("URR05"), "{mixed}");
    assert!(!mixed.contains("its default"), "{mixed}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Level 10 alone where the platform is not known, with COBCONFIG set: what is missing for a line which 3.2 and Object
/// COBOL 4.1 may read alike is the platform, as the System Reference of 3.2 here, which reads the file, is of UNIX
/// (ch 26, p. 19 of Vol 2, BB243390046.15153/19), not the product: the refusal says so, before anything runs.
#[test]
fn cobconfig_of_level_10_without_platform_bb243390046_15153_19() {
    let dir = folder("level10-platform");
    let refused = cobconfig_of_cobol_3_2(&dir, "MF:LEVEL-10", None, Some("set lock_mode=2\n"), Some("noplatform"));
    assert!(refused.starts_with("not supported: the line \"set lock_mode=2\"") && refused.contains("that of UNIX, and the platform is not known"), "{refused}");
    assert!(!refused.contains("name the product") && refused.contains("3.2 reads the file only on UNIX"), "{refused}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A run of [`cobconfig_of_cobol_3_2_run`] in `dir`, which is COBDIR, with `syntax`, dd_C32 set to `environment`, and
/// COBCONFIG naming a file with `config`. `first` is the syntax of a program which calls that of 3.2 first, on Windows,
/// `windows` for Windows alone, `noplatform` for no platform, `keys-after:<syntax>` for it called by a first program, `keys` for the program of the keys of
/// [`isam_open_key_check_of_cobol_3_2_language_reference_58_80_85`] (`keys:<level>` with every point at that level),
/// or else a level of `--unspecified` for all points.
fn cobconfig_of_cobol_3_2(dir: &std::path::Path, syntax: &str, environment: Option<&str>, config: Option<&str>, first: Option<&str>) -> String {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "cobconfig_of_cobol_3_2_run", "--ignored", "--nocapture", "--test-threads=1"])
        .current_dir(dir)
        .env("COBALTITE_SYNTAX", syntax)
        .env("COBDIR", dir)
        .env_remove("COBCONFIG")
        .env_remove("COBALTITE_FIRST")
        .env_remove("COBALTITE_LEVEL")
        .env_remove("COBALTITE_KEYS")
        .env_remove("COBALTITE_PLATFORM")
        .env_remove("dd_C32")
        .env_remove("DD_C32")
        .env_remove("COBDATA")
        .env_remove("MAINFRAME_FLOATING_POINT");
    if let Some(text) = config {
        let file = dir.join("own.cfg");
        std::fs::write(&file, text).unwrap();
        command.env("COBCONFIG", file);
    }
    match first {
        // The program of the keys with every point at the level after the colon.
        Some(keys) if keys.starts_with("keys:") => {
            command.env("COBALTITE_KEYS", "1").env("COBALTITE_LEVEL", &keys["keys:".len()..]);
        }
        Some("keys") => {
            command.env("COBALTITE_KEYS", "1");
        }
        // The program of the keys, called by a first program of the syntax after the colon, on UNIX.
        Some(first) if first.starts_with("keys-after:") => {
            command.env("COBALTITE_KEYS", "1").env("COBALTITE_FIRST", &first["keys-after:".len()..]);
        }
        Some("windows") => {
            command.env("COBALTITE_PLATFORM", "windows");
        }
        Some("noplatform") => {
            command.env("COBALTITE_PLATFORM", "none");
        }
        Some(level @ ("refuse" | "measured" | "unguaranteed")) => {
            command.env("COBALTITE_LEVEL", level);
        }
        Some(syntax) => {
            command.env("COBALTITE_FIRST", syntax).env("COBALTITE_PLATFORM", "windows");
        }
        None => {}
    }
    if let Some(value) = environment {
        command.env("dd_C32", value);
    }
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let shown = text.split_once("[[").and_then(|(_, rest)| rest.rsplit_once("]]")).map(|(s, _)| s.to_string());
    shown.unwrap_or_else(|| panic!("{text}\n{}", String::from_utf8_lossy(&out.stderr)))
}

/// The run of [`cobconfig_of_cobol_3_2_bb243390046_15153_19`], with the syntax of COBALTITE_SYNTAX, the policy of
/// COBALTITE_LEVEL, and first a program with the syntax of COBALTITE_FIRST which calls it: between `[[` and `]]` what
/// is shown, the status and what is read, then the error which stops it.
#[test]
#[ignore]
fn cobconfig_of_cobol_3_2_run() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                  SELECT F ASSIGN TO 'C32' ORGANIZATION LINE SEQUENTIAL FILE STATUS S.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n\
                  01 R PIC X(3).\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n\
                  OPEN INPUT F READ F DISPLAY S ' ' R CLOSE F STOP RUN.\n";
    let keys = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                SELECT A ASSIGN TO 'K32' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY KA FILE STATUS S.\n\
                SELECT B ASSIGN TO 'K32' ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY KB FILE STATUS S.\n\
                DATA DIVISION.\nFILE SECTION.\nFD A.\n01 RA.\n05 KA PIC XX.\n05 FILLER PIC X.\nFD B.\n01 RB.\n05 FILLER PIC XX.\n\
                05 KB PIC X.\nWORKING-STORAGE SECTION.\n01 S PIC XX.\nPROCEDURE DIVISION.\n\
                OPEN OUTPUT A WRITE RA FROM 'aaX' WRITE RA FROM 'bbX' CLOSE A OPEN INPUT B DISPLAY S STOP RUN.\n";
    let source = if std::env::var("COBALTITE_KEYS").is_ok() { keys } else { source };
    let syntax = std::env::var("COBALTITE_SYNTAX").unwrap();
    let mut out = Vec::new();
    let platform = match std::env::var("COBALTITE_PLATFORM").as_deref() {
        Ok("windows") => Some(Platform::Windows),
        Ok("none") => None,
        _ => Some(Platform::Unix),
    };
    let mut programs = Vec::new();
    if let Ok(first) = std::env::var("COBALTITE_FIRST") {
        // COBOL 3.2 has a RETURN-CODE of 4 bytes, so that the caller has to have one too (HRCDRHCDIR92).
        let caller = "$SET NOP64\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'called'\n    CALL 'T'\n    STOP RUN.\n";
        programs.extend(lowered(caller, &first, platform).unwrap());
    }
    programs.extend(lowered(source, &syntax, platform).unwrap());
    if let Ok(level) = std::env::var("COBALTITE_LEVEL") {
        for p in &mut programs {
            p.unspecified = cobaltite_rules::unspecified::Policy::all(cobaltite_rules::unspecified::Level::of(&level).unwrap());
        }
    }
    let shown = match run(&programs, &mut out, &mut Vec::new()) {
        Ok(_) => String::from_utf8(out).unwrap().trim_end().to_string(),
        Err(Failure::Program { text, .. }) => format!("{}{text}", String::from_utf8_lossy(&out)),
        Err(e) => format!("{}{e}", String::from_utf8_lossy(&out)),
    };
    println!("[[{shown}]]");
}
