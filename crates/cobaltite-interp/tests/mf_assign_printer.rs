//! ASSIGN TO PRINTER of Micro Focus and ASSIGN-PRINTER: without the name of a file in the clause the file has the name which
//! the directive gives, or with its empty value (T0604) that of its SELECT (HRCDRHCDIR1E of Enterprise Developer 2.1 to 11.0, sej1742953123279 of 12.0),
//! with the extension of PRINT-EXT (HRCDRHCDIR58), and the filename mapping applies to it (BKCGCGRMCIS002F004 of Visual
//! COBOL 8.0 and Enterprise Developer 11.0). Without ASSIGN-PRINTER() it is the file LPT1 on UNIX, which dd_LPT1 maps
//! (BKCGCGRMCIS002F004; T0638), and that of PRINTER-1 is LPT2 (15.2.3 of prdevc; T0640). The file is printer sequential (BKFHFHORGSS006, HHFLCHFILE0F). What no page
//! tells are the points UFI016 to UFI018, UFI023, UFI026, UFI029 and, for a word which the program does not declare, UFI027 and UFI032. The programs set COBDATA (HRENRHENVV01) to a folder of their own, so that the
//! names of the files can be seen.

mod unix_names;

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

/// The programs of `source` (free format) on UNIX under the syntax `syntax`, with the levels of `--unspecified`.
fn lowered_at(source: &str, syntax: &str, levels: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_in(source, syntax, levels, true, Some(Platform::Unix))
}

/// [`lowered_at`] for a platform, with the names in the encoding of this thread unless `utf8`.
fn lowered_in(source: &str, syntax: &str, levels: &[&str], utf8: bool, platform: Option<Platform>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = platform;
    rules.syntax = Some(syntax.to_string());
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_at(source, "MF", &[])
}

/// A folder of its own, empty.
fn folder(name: &str) -> std::path::PathBuf {
    let dir = unix_names::folder(&format!("cobaltite-mf-printer-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs the programs, which must end well, and gives the files in `dir`, with what they have; then removes `dir`.
#[track_caller]
fn files(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>, dir: &std::path::Path) -> Vec<(String, String)> {
    match run(&programs.unwrap(), &mut Vec::new(), &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => panic!("{text}"),
        other => other.map(|_| ()).unwrap(),
    }
    let read = |e: std::fs::DirEntry| (e.file_name().into_string().unwrap(), std::fs::read_to_string(e.path()).unwrap());
    let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| read(e.unwrap())).collect();
    all.sort();
    let _ = std::fs::remove_dir_all(dir);
    all
}

/// The source of a program with the lines `head` before it and `clauses` in FILE-CONTROL, for the files `names`, which
/// first sets the environment variable `variable` to `value` and then writes "AB" to each file.
fn writes(head: &str, clauses: &str, names: &[&str], variable: &str, value: &str) -> String {
    let descriptions: String = names.iter().enumerate().map(|(i, n)| format!("FD {n}.\n01 R{i} PIC X(4).\n")).collect();
    let writes: String = names.iter().enumerate().map(|(i, n)| format!("    OPEN OUTPUT {n} MOVE 'AB' TO R{i} WRITE R{i} CLOSE {n}\n")).collect();
    format!(
        "{head}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{clauses}\n\
         DATA DIVISION.\nFILE SECTION.\n{descriptions}WORKING-STORAGE SECTION.\n01 W PIC X(20) VALUE 'byitem.txt'.\n01 S PIC XX.\n\
         PROCEDURE DIVISION.\n    DISPLAY '{variable}' UPON ENVIRONMENT-NAME\n    DISPLAY '{value}' UPON ENVIRONMENT-VALUE\n{writes}    STOP RUN.\n"
    )
}

/// What a printer sequential file has after OPEN and WRITE of "AB": a carriage return, and the record after a line feed,
/// without its spaces and with a carriage return (fhorgs of Net Express 3.1; BKFHFHORGSS006).
const PRINTED: &str = "\r\nAB\r";

/// The files, each written once, by their names.
fn printed(names: &[&str]) -> Vec<(String, String)> {
    names.iter().map(|n| (n.to_string(), PRINTED.to_string())).collect()
}

/// Refused before anything runs, with `expected` among the errors.
#[track_caller]
fn refused(programs: Result<Vec<cobaltite_ir::Program>, Vec<String>>, expected: &[&str]) {
    let errors = programs.map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| expected.iter().all(|x| e.contains(x))), "{expected:?}: {errors:?}");
}

/// HRCDRHCDIR1E, sej1742953123279: "ASSIGN-PRINTER() results in the same behavior as including `select filename-1 assign to
/// printer filename-1`": the file has the name of the SELECT, without an extension, whatever other clauses there are.
#[test]
fn the_file_has_the_name_of_its_select_hrcdrhcdir1e_sej1742953123279() {
    for (i, (set, clause, name)) in [
        ("$SET ASSIGN-PRINTER()", "ASSIGN TO PRINTER", "PRTOUT"),
        ("$SET ASSIGN-PRINTER\"\"", "ASSIGN TO PRINTER", "PRTOUT"),
        ("$SET ASSIGN-PRINTER()", "ASSIGN PRINTER", "PRTOUT"),
        ("$SET ASSIGN-PRINTER()", "ASSIGN TO PRINTER ORGANIZATION SEQUENTIAL FILE STATUS S", "PRT-OUT"),
        ("$SET ASSIGN\"EXTERNAL\" ASSIGN-PRINTER()", "ASSIGN TO PRINTER", "PRTOUT"),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = folder(&format!("select{i}"));
        let source = writes(set, &format!("    SELECT {name} {clause}."), &[name], "COBDATA", &dir.display().to_string());
        assert_eq!(files(lowered(&source), &dir), printed(&[name]), "{set} {clause}");
        // The same as with the name in the clause.
        let source = writes("", &format!("    SELECT {name} ASSIGN TO PRINTER {name}."), &[name], "COBDATA", &dir.display().to_string());
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(files(lowered(&source), &dir), printed(&[name]), "{clause}");
    }
}

/// The spelling by version: `ASSIGN-PRINTER()` in the diagrams of cyadir (Object COBOL 4.1, Server Express 1.0 to 5.1), of
/// the COBOL System Reference of 1994 (COBOL 3.2) and of HRCDRHCDIR1E of Enterprise Developer 2.1 to 2.3, and in the
/// comments of every later one; `ASSIGN-PRINTER""` from 2.3 Update 1 on.
#[test]
fn spellings_of_the_empty_value_by_version_hrcdrhcdir1e() {
    let program = |set: &str, dir: &std::path::Path| {
        let to = dir.join("printed");
        writes(&format!("$SET {set}"), "    SELECT PRTOUT ASSIGN TO PRINTER.", &["PRTOUT"], "dd_PRTOUT", &to.display().to_string())
    };
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-11.0", "MF:VC-12.0"] {
        let dir = folder(&format!("spelling-{}", syntax.replace([':', '.'], "")));
        assert_eq!(files(lowered_at(&program("ASSIGN-PRINTER()", &dir), syntax, &[]), &dir), printed(&["printed"]), "{syntax}");
    }
    for syntax in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-11.0", "MF:VC-12.0"] {
        let dir = folder(&format!("quotes-{}", syntax.replace([':', '.'], "")));
        assert_eq!(files(lowered_at(&program("ASSIGN-PRINTER\"\"", &dir), syntax, &[]), &dir), printed(&["printed"]), "{syntax}");
    }
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.3"] {
        let source = program("ASSIGN-PRINTER\"\"", std::path::Path::new("nowhere"));
        refused(lowered_at(&source, syntax, &[]), &["not supported: the option ASSIGN-PRINTER\"\", which came with Visual COBOL and Enterprise Developer 2.3 Update 1"]);
    }
}

/// BKCGCGRMCIS002F004 (Visual COBOL 8.0, Enterprise Developer 11.0): a file which ASSIGN-PRINTER"" names after its SELECT is
/// redirected by the environment variable dd_ and that name; so can "the output from an ASSIGN TO PRINTER" with a name in
/// the clause (the changes of COBOL 3.2). With PRINT-EXT the extension belongs to the name of the file (HRCDRHCDIR58), and
/// the whole element is mapped (BKFHFHNAMEU002), so the variable has it too, and the one without it does nothing.
#[test]
fn the_filename_mapping_applies_bkcgcgrmcis002f004_hrcdrhcdir58_bkfhfhnameu002() {
    for (i, (set, clause, variable)) in [
        ("$SET ASSIGN-PRINTER\"\"", "ASSIGN TO PRINTER", "dd_PRTOUT"),
        ("$SET ASSIGN-PRINTER\"\"", "ASSIGN TO PRINTER", "DD_PRTOUT"),
        ("$SET ASSIGN-PRINTER\"\" PRINT-EXT\"PRN\"", "ASSIGN TO PRINTER", "dd_PRTOUT.PRN"),
        ("", "ASSIGN TO PRINTER 'LISTING'", "dd_LISTING"),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = folder(&format!("mapping{i}"));
        let to = dir.join("redirected.txt").display().to_string();
        let source = writes(set, &format!("    SELECT PRTOUT {clause}."), &["PRTOUT"], variable, &to);
        assert_eq!(files(lowered(&source), &dir), printed(&["redirected.txt"]), "{set} {clause} {variable}");
    }
    let dir = folder("mapping-without-extension");
    let source = writes("$SET ASSIGN-PRINTER\"\" PRINT-EXT\"PRN\"", "    SELECT PRTOUT ASSIGN TO PRINTER.", &["PRTOUT"], "dd_PRTOUT", &dir.join("redirected.txt").display().to_string());
    // A second variable puts the file into the folder of the test.
    let source = also_sets(&source, "COBDATA", &dir.display().to_string());
    assert_eq!(files(lowered(&source), &dir), printed(&["PRTOUT.PRN"]));
}

/// "This directive has no effect if you specify a filename as part of the ASSIGN TO PRINTER clause" (HRCDRHCDIR1E,
/// sej1742953123279), nor has PRINT-EXT then (HRCDRHCDIR58): the name is that of the clause, which is as after ASSIGN TO, as
/// PRINTER "is ignored" then (HRLHLHPDF209): a literal, as in `select prseq assign to printer "prseq.dat"` (HHFLCHFILE0F),
/// an item, or a word which names none, for which the compiler makes an item that the program sets (HRLHLHPDF209;
/// BKFHFHNAMES005). The file is printer sequential all the same.
#[test]
fn a_name_in_the_clause_wins_hrcdrhcdir1e_hrlhlhpdf209_hhflchfile0f() {
    for (i, set) in ["", "$SET NOASSIGN-PRINTER", "$SET ASSIGN-PRINTER() PRINT-EXT\"PRN\""].into_iter().enumerate() {
        for (to, name) in [("'prseq.dat'", "prseq.dat"), ("W", "byitem.txt"), ("LISTING", "set.txt")] {
            let dir = folder(&format!("wins{i}{name}"));
            let source = writes(set, &format!("    SELECT PRTOUT ASSIGN TO PRINTER {to}."), &["PRTOUT"], "COBDATA", &dir.display().to_string());
            let source = if to == "LISTING" { sets_listing(&source) } else { source };
            assert_eq!(files(lowered(&source), &dir), printed(&[name]), "{set} {to}");
        }
    }
    // With ASSIGN"EXTERNAL" a word is the name for the operating system, also where an item has it (HRCDRHCDIR1D).
    let dir = folder("external");
    let source = writes("$SET ASSIGN\"EXTERNAL\"", "    SELECT PRTOUT ASSIGN TO PRINTER W.", &["PRTOUT"], "COBDATA", &dir.display().to_string());
    assert_eq!(files(lowered(&source), &dir), printed(&["W"]));
}

/// PRINT-EXT (HRCDRHCDIR58): "the extension to be added" to the name, as it is written; NOPRINT-EXT, the default, adds
/// none. A name with it may have as many bytes as the operating system allows, 255.
#[test]
fn print_ext_adds_the_extension_hrcdrhcdir58() {
    let (long, extension) = ("L".repeat(120), "E".repeat(134));
    let (longest, set_longest) = (format!("{long}.{extension}"), format!("PRINT-EXT\"{extension}\""));
    for (i, (set, name, file)) in [
        ("PRINT-EXT\"PRN\"", "PRTOUT", "PRTOUT.PRN"),
        ("PRINT-EXT(lst)", "PRT-OUT", "PRT-OUT.lst"),
        ("PRINT-EXT\"PRN\" NOPRINT-EXT", "PRTOUT", "PRTOUT"),
        (set_longest.as_str(), long.as_str(), longest.as_str()),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = folder(&format!("extension{i}"));
        let source = writes(&format!("$SET ASSIGN-PRINTER() {set}"), &format!("    SELECT {name}\n        ASSIGN TO PRINTER."), &[name], "COBDATA", &dir.display().to_string());
        assert_eq!(files(lowered(&source), &dir), printed(&[file]), "{set}");
    }
}

/// Both pages: "$SET: Any". A directive between two SELECTs counts for those after it (HHBUCHCOMP08 of Enterprise Developer
/// 2.3), and in the programs after it.
#[test]
fn directives_between_selects_count_from_there_hrcdrhcdir1e_hrcdrhcdir58() {
    let dir = folder("between");
    let clauses = "    SELECT PRTA ASSIGN TO PRINTER.\n$SET PRINT-EXT\"LST\"\n    SELECT PRTB ASSIGN TO PRINTER.\n$SET NOPRINT-EXT\n    SELECT PRTC ASSIGN TO PRINTER.";
    let source = writes("$SET ASSIGN-PRINTER()", clauses, &["PRTA", "PRTB", "PRTC"], "COBDATA", &dir.display().to_string());
    assert_eq!(files(lowered(&source), &dir), printed(&["PRTA", "PRTB.LST", "PRTC"]));
    let dir = folder("later");
    let clauses = "    SELECT PRTA ASSIGN TO PRINTER 'a'.\n$SET ASSIGN-PRINTER()\n    SELECT PRTB ASSIGN TO PRINTER.";
    let source = writes("", clauses, &["PRTA", "PRTB"], "COBDATA", &dir.display().to_string());
    assert_eq!(files(lowered(&source), &dir), printed(&["PRTB", "a"]));
    // Back to the default, the file LPT1: mapped by dd_LPT1, while the file before it has its own name.
    let dir = folder("back");
    let clauses = "    SELECT PRTA ASSIGN TO PRINTER.\n$SET NOASSIGN-PRINTER\n    SELECT PRTB ASSIGN TO PRINTER.";
    let source = also_sets(&writes("$SET ASSIGN-PRINTER()", clauses, &["PRTA", "PRTB"], "COBDATA", &dir.display().to_string()), "dd_LPT1", &dir.join("spool.txt").display().to_string());
    assert_eq!(files(lowered(&source), &dir), printed(&["PRTA", "spool.txt"]));
}

/// The source of [`writes`], which sets this environment variable, too, before the first OPEN.
fn also_sets(source: &str, variable: &str, value: &str) -> String {
    source.replacen("    OPEN OUTPUT", &format!("    DISPLAY '{variable}' UPON ENVIRONMENT-NAME\n    DISPLAY '{value}' UPON ENVIRONMENT-VALUE\n    OPEN OUTPUT"), 1)
}

/// Sets LISTING, which the program does not declare, before the first OPEN.
fn sets_listing(source: &str) -> String {
    source.replacen("    OPEN OUTPUT", "    MOVE 'set.txt' TO LISTING OPEN OUTPUT", 1)
}

/// "Data-name-1 can be declared ... If it is not explicitly declared within the source element, your COBOL system declares it
/// implicitly as an alphanumeric data item" (HRLHLHPDF209): PIC X(255), and "before the OPEN statement for the file is executed,
/// the program must give a value to the data item" (BKFHFHNAMES005; fhname of Net Express 3.0 to 5.1 and Server Express 1.0 to
/// 5.1). ASSIGN"DYNAMIC", the default (HRCDRHCDIR1D), is as DYNAMIC. So it is in every version, also in those whose HRCDRHCDIR1D
/// has an external file reference with DYNAMIC, as the program sets the item.
#[test]
fn an_undeclared_word_is_an_item_which_the_program_sets_hrlhlhpdf209_bkfhfhnames005_hrcdrhcdir1d() {
    for (i, set) in ["", "$SET ASSIGN\"DYNAMIC\""].into_iter().enumerate() {
        for (syntax, size) in [("MF", 255), ("MF:VC-12.0", 255), ("MF:VC-6.0", 255), ("MF:VC-2.3-U1", 255), ("MF:VC-2.3-U2", 255), ("MF:SX-4.0-SP2", 255), ("MF:SX-2.0", 255)] {
            for (j, to) in ["LISTING", "UT-S-LISTING", "DYNAMIC LISTING", "PRINTER LISTING", "LISTING 'other.txt'"].into_iter().enumerate() {
                let dir = folder(&format!("undeclared{i}{j}{}", syntax.replace([':', '.'], "")));
                let organization = if to.starts_with("PRINTER") { "" } else { " ORGANIZATION LINE SEQUENTIAL" };
                let source = writes(set, &format!("    SELECT DATAF ASSIGN TO {to}{organization}."), &["DATAF"], &format!("dd_{size:03}"), &dir.join("made").display().to_string());
                let word = if to.starts_with("UT-S") { "UT-S-LISTING" } else { "LISTING" };
                // The name is the length of the item, which the variable maps, so that it is seen.
                let source = source.replace("01 S PIC XX.", "01 S PIC XX.\n01 L PIC 999.").replacen(
                    "    OPEN OUTPUT",
                    &format!("    MOVE LENGTH OF {word} TO L MOVE L TO {word} OPEN OUTPUT"),
                    1,
                );
                let written = if organization.is_empty() { PRINTED } else { "AB\n" };
                assert_eq!(files(lowered_at(&source, syntax, &[]), &dir), [("made".to_string(), written.to_string())], "{syntax} {set} {to}");
            }
        }
    }
    // Each OPEN takes the value which the item has then.
    let dir = folder("undeclared-twice");
    let source = writes("", "    SELECT DATAF ASSIGN TO LISTING ORGANIZATION LINE SEQUENTIAL.", &["DATAF"], "COBDATA", &dir.display().to_string());
    let source = sets_listing(&source).replace("    STOP RUN.", "    MOVE 'more.txt' TO LISTING OPEN OUTPUT DATAF MOVE 'AB' TO R0 WRITE R0 CLOSE DATAF\n    STOP RUN.");
    assert_eq!(files(lowered(&source), &dir), [("more.txt".to_string(), "AB\n".to_string()), ("set.txt".to_string(), "AB\n".to_string())]);
}

/// The size of the item which the compiler makes, with DYNAMIC and without: "an implicit definition of pic x(65)" in COBOL 3.2
/// (Dynamic File Assignment, System Reference Vol 1, B2433-90044) and Object COBOL 4.1 (2.2.2 of fhname), which are level 10; PIC X(255) from Net Express 3.0 and Server Express 1.0 on (fhname,
/// BKFHFHNAMES005).
#[test]
fn the_size_of_the_item_by_version_b2433_90044_fhname_bkfhfhnames005() {
    for (syntax, size) in [
        ("MF:COBOL-3.2", 65), ("MF:OC-4.1", 65), ("MF:LEVEL-10", 65), ("MF:NE-3.0", 255), ("MF:SX-2.0", 255), ("MF:LEVEL-11", 255), ("MF:SX-4.0-SP2", 255),
        ("MF:VC-2.3-U2", 255), ("MF:VC-6.0", 255), ("MF", 255),
    ] {
        for to in ["LISTING", "DYNAMIC LISTING", "PRINTER LISTING"] {
            let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &[], "COBDATA", "x")
                .replace("FILE SECTION.\n", "FILE SECTION.\nFD DATAF.\n01 R0 PIC X(4).\n")
                .replace("    STOP RUN.", "    DISPLAY LENGTH OF LISTING\n    STOP RUN.");
            let programs = lowered_at(&source, syntax, &[]).unwrap();
            assert!(programs[0].unspecified_notices.is_empty(), "{syntax} {to}");
            let mut out = Vec::new();
            run(&programs, &mut out, &mut Vec::new()).map(|_| ()).unwrap();
            let shown: u32 = String::from_utf8(out).unwrap().trim().parse().unwrap();
            assert_eq!(shown, size, "{syntax} {to}");
        }
    }
}

/// The levels before 10: LEVEL II COBOL, level 1, defines the item implicitly, without a size (pp. 5-11 and 7-13 of its Language
/// Reference, 09-01991-08), and the oldest pages with one are those of level 10 (B2433-90044; 2.2.2 of fhname). It is the point
/// UFI032, refused before anything runs, also with `measured`; `unguaranteed` takes PIC X(65) with a warning. It is not asked for a
/// declared item, for a literal, nor for a word which only ASSIGN has, which is UFI027.
#[test]
fn the_size_of_the_item_before_level_10_is_ufi032_b2433_90044_fhname() {
    let shows = |to: &str, declared: &str| {
        writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &[], "COBDATA", "x")
            .replace("FILE SECTION.\n", "FILE SECTION.\nFD DATAF.\n01 R0 PIC X(4).\n")
            .replace("01 S PIC XX.", &format!("01 S PIC XX.\n{declared}"))
            .replace("    STOP RUN.", "    DISPLAY LENGTH OF LISTING\n    STOP RUN.")
    };
    for to in ["LISTING", "DYNAMIC LISTING", "PRINTER LISTING"] {
        for syntax in ["MF:LEVEL-1", "MF:LEVEL-9"] {
            for levels in [&[][..], &["UFI032=refuse"][..], &["UFI032=measured"][..]] {
                let expected = ["not supported: a file assigned to LISTING, which the program does not declare, ", "declare LISTING", "(UFI032 unspecified.files.assigned-item-size, unknown: "];
                refused(lowered_at(&shows(to, ""), syntax, levels), &expected);
            }
        }
        let programs = lowered_at(&shows(to, ""), "MF:LEVEL-9", &["UFI032=unguaranteed"]).unwrap();
        assert_eq!(programs[0].unspecified_notices.iter().map(|n| n.code.as_str()).collect::<Vec<_>>(), ["UFI032"], "{to}");
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).map(|_| ()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap().trim().parse::<u32>().unwrap(), 65, "{to}");
    }
    for to in ["LISTING", "'a.txt'"] {
        let programs = lowered_at(&shows(to, "01 LISTING PIC X(20)."), "MF:LEVEL-9", &[]).unwrap();
        assert!(programs[0].unspecified_notices.is_empty(), "{to}");
    }
    let only = writes("", "    SELECT DATAF ASSIGN TO LISTING.", &["DATAF"], "COBDATA", "x");
    let errors = lowered_at(&only, "MF:LEVEL-9", &[]).map(|_| ()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("(UFI027 ")) && !errors.iter().any(|e| e.contains("UFI032")), "{errors:?}");
}

/// What to write for a word which only ASSIGN has, with a hyphen and in lower case (docs/using/input/README.md, ASSIGN). The literal
/// is the file of the word as 2.3 Update 2 (HRCDRHCDIR1D) and `UFI027=unguaranteed` have it, and so is a declared item with that value
/// (BKFHFHNAMES005). EXTERNAL and ASSIGN"EXTERNAL" take what follows the last hyphen, in upper case, which is another file
/// (HRLHLHPDF209, HRCDRHCDIR1D); ASSIGN"EXTERNAL" also takes the name of a declared item in another SELECT as that of its file.
#[test]
fn what_to_write_for_a_word_with_a_hyphen_hrlhlhpdf209_hrcdrhcdir1d() {
    let external = "$SET ASSIGN\"EXTERNAL\"";
    let taken: &[&str] = &["UFI027=unguaranteed"];
    // PRINTER stays before the literal: without it the file is not printer sequential and has other bytes.
    for (i, (syntax, levels, to)) in [("MF", taken, "PRINTER OUT-FILE"), ("MF:VC-2.3-U2", &[][..], "PRINTER OUT-FILE"), ("MF", &[][..], "PRINTER \"OUT-FILE\"")].into_iter().enumerate() {
        let dir = folder(&format!("hyphen-printer{i}"));
        let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], "COBDATA", &dir.display().to_string());
        assert_eq!(files(lowered_at(&source, syntax, levels), &dir), printed(&["OUT-FILE"]), "{syntax} {to}");
    }
    // Level 10 does not tell which file a word with a hyphen is after EXTERNAL when nothing maps it (p. 51 of B2433-90044; 2.3.2
    // of fhname): OPEN refuses it. A word without one is in upper case there too, and later versions cut at the hyphen.
    for (i, syntax) in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:NE-3.0", "MF:SX-2.0"].into_iter().enumerate() {
        for (to, name) in [("EXTERNAL OUT-FILE", "FILE"), ("EXTERNAL listing", "LISTING")] {
            let dir = folder(&format!("hyphen-old{i}{name}"));
            // The folder is given by the variable of the name, as COBDATA has other rules in these versions.
            let refused = i < 3 && name == "FILE";
            let variable = if refused { "UNRELATED".to_string() } else { format!("dd_{name}") };
            let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], &variable, &dir.join("made").display().to_string());
            let programs = lowered_at(&source, syntax, &[]);
            if refused {
                let Err(Failure::Program { text, .. }) = run(&programs.unwrap(), &mut Vec::new(), &mut Vec::new()).map(|_| ()) else { panic!("{syntax} {to}: not refused") };
                assert!(text.contains("not supported: the file OUT-FILE"), "{syntax} {to}: {text}");
                let _ = std::fs::remove_dir_all(&dir);
            } else {
                assert_eq!(files(programs, &dir), [("made".to_string(), "AB  ".to_string())], "{syntax} {to}");
            }
        }
    }
    for (i, (syntax, levels, set, to, name)) in [
        ("MF", &[][..], "", "\"OUT-FILE\"", "OUT-FILE"),
        ("MF:VC-2.3-U2", &[][..], "", "\"OUT-FILE\"", "OUT-FILE"),
        ("MF:VC-2.3-U2", &[][..], "", "OUT-FILE", "OUT-FILE"),
        ("MF", taken, "", "OUT-FILE", "OUT-FILE"),
        ("MF", &[][..], "", "EXTERNAL OUT-FILE", "FILE"),
        ("MF:VC-2.3-U2", &[][..], "", "EXTERNAL OUT-FILE", "FILE"),
        ("MF", &[][..], external, "OUT-FILE", "FILE"),
        ("MF", &[][..], "", "\"listing\"", "listing"),
        ("MF:VC-2.3-U2", &[][..], "", "listing", "listing"),
        ("MF", taken, "", "listing", "listing"),
        ("MF", &[][..], "", "EXTERNAL listing", "LISTING"),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = folder(&format!("hyphen{i}"));
        let source = writes(set, &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], "COBDATA", &dir.display().to_string());
        assert_eq!(files(lowered_at(&source, syntax, levels), &dir), [(name.to_string(), "AB  ".to_string())], "{syntax} {set} {to}");
    }
    // Declared, and the name moved to it before OPEN.
    let dir = folder("hyphen-declared");
    let source = writes("", "    SELECT DATAF ASSIGN TO OUT-FILE.", &["DATAF"], "COBDATA", &dir.display().to_string())
        .replace("01 S PIC XX.", "01 S PIC XX.\n01 OUT-FILE PIC X(255).")
        .replacen("    OPEN OUTPUT", "    MOVE \"OUT-FILE\" TO OUT-FILE OPEN OUTPUT", 1);
    assert_eq!(files(lowered(&source), &dir), [("OUT-FILE".to_string(), "AB  ".to_string())]);
    // Another SELECT with a declared item, W: its value is the name, but not with ASSIGN"EXTERNAL".
    for (i, (set, to, names)) in [("", "\"OUT-FILE\"", ["OUT-FILE", "byitem.txt"]), (external, "OUT-FILE", ["FILE", "W"])].into_iter().enumerate() {
        let dir = folder(&format!("hyphen-two{i}"));
        let clauses = format!("    SELECT DATAF ASSIGN TO {to}.\n    SELECT MOREF ASSIGN TO W.");
        let source = writes(set, &clauses, &["DATAF", "MOREF"], "COBDATA", &dir.display().to_string());
        assert_eq!(files(lowered(&source), &dir), names.map(|n| (n.to_string(), "AB  ".to_string())), "{set} {to}");
    }
}

/// A word which only ASSIGN has, so that the program could never set it, where HRCDRHCDIR1D has a data name with DYNAMIC (or, up
/// to 2.2 Update 1 and before, does not tell): the point UFI027, refused before anything runs, also with `measured`;
/// `unguaranteed` opens the file of the word with a warning. The message says to write a literal in place of the
/// word, so that PRINTER before it stays, or to declare the word.
#[test]
fn a_word_which_only_assign_has_is_ufi027_hrcdrhcdir1d_hrlhlhpdf209() {
    for (i, syntax) in ["MF", "MF:VC-12.0", "MF:VC-7.0", "MF:LEVEL-21", "MF:VC-5.0", "MF:VC-3.0", "MF:VC-2.3", "MF:VC-2.1", "MF:SX-4.0-SP2", "MF:OC-4.1", "MF:COBOL-3.2"].into_iter().enumerate() {
        for (j, (to, word)) in [("LISTING", "LISTING"), ("UT-S-LISTING", "UT-S-LISTING"), ("PRINTER LISTING", "LISTING"), ("LISTING 'other.txt'", "LISTING")].into_iter().enumerate() {
            let dir = folder(&format!("only-assigned{i}{j}"));
            let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], &format!("dd_{word}"), &dir.join("made").display().to_string());
            for levels in [&[][..], &["UFI027=refuse"][..], &["UFI027=measured"][..]] {
                let literal = format!("if {word} is the name, write the literal \"{word}\" in place of the word, else declare {word} and move the name to it");
                refused(lowered_at(&source, syntax, levels), &[&format!("not supported: a file assigned to {word}, "), &literal, "(UFI027 unspecified.files.assigned-word-only, unknown: "]);
            }
            let programs = lowered_at(&source, syntax, &["UFI027=unguaranteed"]).unwrap();
            assert_eq!(programs[0].unspecified_notices.iter().map(|n| n.code.as_str()).collect::<Vec<_>>(), ["UFI027"], "{syntax} {to}");
            let written = if to.starts_with("PRINTER") { PRINTED } else { "AB  " };
            assert_eq!(files(Ok(programs), &dir), [("made".to_string(), written.to_string())], "{syntax} {to}");
        }
    }
}

/// HRCDRHCDIR1D of 2.3 Update 1, 2.3 Update 2 and 6.0 has an external file reference in the clause with ASSIGN"DYNAMIC", the
/// default: a word which only ASSIGN has is the name of the file there, as it is written. The remark is tested in
/// crates/cobaltite-semantics/tests/options.rs.
#[test]
fn a_word_which_only_assign_has_is_the_file_in_2_3_u1_2_3_u2_and_6_0_hrcdrhcdir1d() {
    for (i, syntax) in ["MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-6.0"].into_iter().enumerate() {
        for (j, (to, word)) in [("listing", "listing"), ("UT-S-LISTING", "UT-S-LISTING"), ("PRINTER LISTING", "LISTING")].into_iter().enumerate() {
            let dir = folder(&format!("word-is-file{i}{j}"));
            let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], &format!("dd_{word}"), &dir.join("made").display().to_string());
            let programs = lowered_at(&source, syntax, &[]).unwrap();
            assert!(programs[0].unspecified_notices.is_empty(), "{syntax} {to}");
            let written = if to.starts_with("PRINTER") { PRINTED } else { "AB  " };
            assert_eq!(files(Ok(programs), &dir), [("made".to_string(), written.to_string())], "{syntax} {to}");
        }
    }
}

/// Where a word counts as one which the program could set (HRLHLHPDF209, BKFHFHNAMES005): any statement, and SOURCE of a report,
/// which reads it; DYNAMIC in another SELECT, which makes it an item. Not so another SELECT with the word, nor a contained
/// program, which cannot refer to the item, as that is not GLOBAL: its item of that name is another one. An item which a program
/// around declares GLOBAL is that item.
#[test]
fn what_makes_an_undeclared_word_an_item_hrlhlhpdf209_bkfhfhnames005() {
    let ufi027 = ["not supported: a file assigned to LISTING, ", "(UFI027 "];
    let one = |extra: &str| writes("", "    SELECT DATAF ASSIGN TO LISTING.", &["DATAF"], "COBDATA", "x").replace("    STOP RUN.", &format!("    {extra}\n    STOP RUN."));
    refused(lowered(&one("CONTINUE")), &ufi027);
    for used in [
        "MOVE 'a' TO LISTING", "ACCEPT LISTING", "STRING 'a' DELIMITED BY SIZE INTO LISTING", "INSPECT LISTING REPLACING ALL ' ' BY 'a'", "CALL 'X' USING LISTING",
        "INITIALIZE LISTING", "DISPLAY LISTING",
    ] {
        let programs = lowered(&one(used)).unwrap_or_else(|e| panic!("{used}: {e:?}"));
        assert!(programs[0].unspecified_notices.is_empty(), "{used}");
    }
    let two = |second: &str| writes("", &format!("    SELECT DATAF ASSIGN TO LISTING.\n    SELECT MOREF ASSIGN TO {second}."), &["DATAF", "MOREF"], "COBDATA", "x");
    refused(lowered(&two("LISTING")), &ufi027);
    lowered(&two("DYNAMIC LISTING")).unwrap();
    // Reports: the word in SOURCE is a use, the file of the report alone is not.
    let report = |source: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT PRTOUT ASSIGN TO LISTING.\n\
             DATA DIVISION.\nFILE SECTION.\nFD PRTOUT REPORT IS SALES.\nWORKING-STORAGE SECTION.\n01 W PIC X(4).\nREPORT SECTION.\n\
             RD SALES PAGE LIMIT IS 12 LINES HEADING 1 FIRST DETAIL 3 LAST DETAIL 9 FOOTING 10.\n\
             01 ONE-SALE TYPE IS DETAIL.\n   05 LINE PLUS 1.\n      10 COLUMN 3 PIC X(4) SOURCE {source}.\n\
             PROCEDURE DIVISION.\n    OPEN OUTPUT PRTOUT INITIATE SALES GENERATE ONE-SALE TERMINATE SALES CLOSE PRTOUT STOP RUN.\n"
        )
    };
    refused(lowered(&report("W")), &ufi027);
    lowered(&report("LISTING")).unwrap();
    // Contained programs.
    let contained = |outer: &str, select: &str, data: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}\n\
             DATA DIVISION.\nFILE SECTION.\nFD DATAF.\n01 R0 PIC X(4).\nWORKING-STORAGE SECTION.\n{outer}\nPROCEDURE DIVISION.\n    CALL 'INNER' STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\n{data}\nEND PROGRAM INNER.\nEND PROGRAM OUTER.\n"
        )
    };
    let own = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 LISTING PIC X(20).\nPROCEDURE DIVISION.\n    MOVE 'a' TO LISTING.";
    refused(lowered(&contained("01 W PIC X.", "    SELECT DATAF ASSIGN TO LISTING.", own)), &ufi027);
    let selects = |to: &str| {
        format!(
            "ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT INF ASSIGN TO {to}.\nDATA DIVISION.\nFILE SECTION.\nFD INF.\n01 R1 PIC X(4).\n\
             PROCEDURE DIVISION.\n    OPEN INPUT INF CLOSE INF."
        )
    };
    lowered(&contained("01 LISTING PIC X(20) GLOBAL.", "    SELECT DATAF ASSIGN TO 'a'.", &selects("LISTING"))).unwrap();
    refused(lowered(&contained("01 LISTING PIC X(20).", "    SELECT DATAF ASSIGN TO 'a'.", &selects("LISTING"))), &ufi027);
}

/// The work file of SORT is not opened by the name in its ASSIGN, which so stands for nothing (HRLHLHPDF209: the format for sort
/// files): a word which only ASSIGN has is not refused there, in any version.
#[test]
fn the_word_of_a_sort_file_is_not_refused_hrlhlhpdf209() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT W ASSIGN TO SORTWK.\n\
        DATA DIVISION.\nFILE SECTION.\nSD W.\n01 WR PIC X(2).\nWORKING-STORAGE SECTION.\n01 E PIC X VALUE 'N'.\nPROCEDURE DIVISION.\n\
        MAIN SECTION.\n    SORT W ON ASCENDING KEY WR INPUT PROCEDURE P-IN OUTPUT PROCEDURE P-OUT\n    STOP RUN.\n\
        P-IN SECTION.\n    MOVE 'B' TO WR RELEASE WR MOVE 'A' TO WR RELEASE WR.\n\
        P-OUT SECTION.\n    PERFORM UNTIL E = 'Y' RETURN W AT END MOVE 'Y' TO E NOT AT END DISPLAY WR END-RETURN END-PERFORM.\n";
    for syntax in ["MF", "MF:VC-2.3-U2", "MF:SX-4.0-SP2"] {
        let programs = lowered_at(source, syntax, &[]).unwrap();
        assert!(programs[0].unspecified_notices.is_empty(), "{syntax}");
        let mut out = Vec::new();
        run(&programs, &mut out, &mut Vec::new()).map(|_| ()).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "A \nB \n", "{syntax}");
    }
}

/// The item which the compiler makes has no value until the program gives it one ("the program must give a value to the data
/// item", BKFHFHNAMES005): OPEN before that has only spaces as the name, and no page tells what is done then, so the run ends
/// there (UFI010), also with COBDATA (HRENRHENVV01), whose folder is not opened in its place. No file with the name of the word
/// is made, in no version: the program has the item, here after OPEN, or the clause has DYNAMIC.
#[test]
fn an_undeclared_word_which_is_not_set_names_no_file_bkfhfhnames005() {
    let clauses = [("MF", "LISTING"), ("MF", "PRINTER LISTING"), ("MF", "DYNAMIC LISTING"), ("MF:VC-2.3-U2", "LISTING"), ("MF:VC-2.3-U2", "DYNAMIC LISTING"), ("MF:VC-6.0", "LISTING")];
    for (i, (syntax, to, variable)) in clauses.into_iter().flat_map(|(s, t)| [(s, t, "dd_LISTING"), (s, t, "COBDATA")]).enumerate() {
        let dir = folder(&format!("unset{i}"));
        let value = if variable == "COBDATA" { dir.clone() } else { dir.join("made") };
        let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], variable, &value.display().to_string());
        let source = if to.starts_with("DYNAMIC") { source } else { source.replace("    STOP RUN.", "    DISPLAY LISTING\n    STOP RUN.") };
        let Err(Failure::Program { text, .. }) = run(&lowered_at(&source, syntax, &[]).unwrap(), &mut Vec::new(), &mut Vec::new()).map(|_| ()) else {
            panic!("{syntax} {to} {variable}: no failure of the program")
        };
        assert!(text.contains("its name is only spaces"), "{syntax} {to} {variable}: {text}");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "{syntax} {to} {variable}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// An item with only spaces, and the literal of two quotes (HRRTRHRTCF11), name no file, with COBDATA (HRENRHENVV01) and
/// without it: the same message (UFI010, BKFHFHNAMES005), and FILE STATUS gets no value to go on with. On Windows before 2.3
/// too, where COBDATA is reserved (HRENRHENVV01 of 2.2 Update 2), without a platform, and for a relative file.
#[test]
fn only_spaces_name_no_file_with_cobdata_hrenrhenvv01_bkfhfhnames005() {
    let (unix, windows) = (Some(Platform::Unix), Some(Platform::Windows));
    let cases = [("MF", unix, "N"), ("MF", None, "N"), ("MF:VC-2.3-U2", unix, "N"), ("MF:VC-2.2-U2", windows, "N"), ("MF", unix, "N ORGANIZATION RELATIVE"), ("MF", unix, "'\"\"'")];
    for (i, (syntax, platform, to)) in cases.into_iter().enumerate() {
        let dir = folder(&format!("spaces{i}"));
        let texts = ["COBDATA", "OTHER"].map(|variable| {
            let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to} FILE STATUS S."), &["DATAF"], variable, &dir.display().to_string());
            let source = source.replace("01 S PIC XX.", "01 S PIC XX.\n01 N PIC X(20) VALUE SPACES.");
            let mut out = Vec::new();
            let Err(Failure::Program { text, .. }) = run(&lowered_in(&source, syntax, &[], true, platform).unwrap(), &mut out, &mut Vec::new()).map(|_| ()) else {
                panic!("{syntax} {to} {variable}: no failure of the program")
            };
            text
        });
        assert!(texts[0].contains("its name is only spaces"), "{syntax} {to}: {}", texts[0]);
        assert_eq!(texts[0], texts[1], "{syntax} {to}");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "{syntax} {to}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// What is no item: the file-name of the SELECT itself, which is the name of the file as it is written ("the filename used in
/// your COBOL program is also used as the filename for your output", HRCDRHCDIR1E, for `select filename-1 assign to printer
/// filename-1`, where PRINTER is ignored, HRLHLHPDF209); a word with ASSIGN"EXTERNAL" (HRCDRHCDIR1D); and the name of another
/// file, which is no data item: refused before anything runs.
#[test]
fn words_which_are_no_item_hrcdrhcdir1e_hrcdrhcdir1d_hrlhlhpdf209() {
    for (i, (set, to, name)) in [("", "DATAF", "DATAF"), ("", "PRINTER DATAF", "DATAF"), ("$SET ASSIGN\"EXTERNAL\"", "UT-S-LISTING", "LISTING")].into_iter().enumerate() {
        let dir = folder(&format!("no-item{i}"));
        let source = writes(set, &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], "COBDATA", &dir.display().to_string());
        let written = if to.starts_with("PRINTER") { PRINTED } else { "AB  " };
        assert_eq!(files(lowered(&source), &dir), [(name.to_string(), written.to_string())], "{set} {to}");
    }
    for to in ["OTHERF", "PRINTER OTHERF"] {
        let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}.\n    SELECT OTHERF ASSIGN TO 'other.txt'."), &["DATAF", "OTHERF"], "COBDATA", "x");
        refused(lowered(&source), &["OTHERF is not a data item, which has the name of a file (HRLHLHPDF209)"]);
    }
}

/// The directives which leave NOASSIGN-PRINTER, the default, on: PRINT-EXT is for ASSIGN-PRINTER() only (HRCDRHCDIR58).
const DEFAULTS: [&str; 5] = ["", "$SET NOASSIGN-PRINTER", "$SET ASSIGN-PRINTER() NOASSIGN-PRINTER", "$SET PRINT-EXT\"PRN\"", "$SET ASSIGN\"EXTERNAL\""];

/// On UNIX the output goes to the file LPT1, which dd_LPT1 maps: "By default, this COBOL system writes all output intended for
/// a printer to disk", mapped "using the dd_LPT1 environment variable" (cgrmci of Server Express 4.0 SP2; the same in
/// BKCGCGRMCIS002F004 of Visual COBOL 8.0 and Enterprise Developer 11.0). The books of COBOL 3.2 (cbl_main), Object COBOL
/// 4.1 (cyadir, 2.3 of fhname) and Server Express 2.0 (15.2.3 of prdevc) say the same. For the versions without such a page,
/// 12.0 included, it is inferred from these.
#[test]
fn on_unix_the_default_is_lpt1_mapped_by_dd_lpt1_bkcgcgrmcis002f004() {
    let source = |set: &str, clause: &str, dir: &std::path::Path| writes(set, &format!("    SELECT PRTOUT {clause}."), &["PRTOUT"], "dd_LPT1", &dir.join("spool.txt").display().to_string());
    for (i, set) in DEFAULTS.into_iter().enumerate() {
        for clause in ["ASSIGN TO PRINTER", "ASSIGN PRINTER"] {
            let dir = folder(&format!("lpt1-{i}"));
            assert_eq!(files(lowered(&source(set, clause, &dir)), &dir), printed(&["spool.txt"]), "{set} {clause}");
        }
    }
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:LEVEL-10", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-8.0", "MF:VC-11.0", "MF:VC-12.0"] {
        let dir = folder(&format!("lpt1-{}", syntax.replace([':', '.'], "")));
        assert_eq!(files(lowered_at(&source("", "ASSIGN TO PRINTER", &dir), syntax, &[]), &dir), printed(&["spool.txt"]), "{syntax}");
    }
}

/// WRITE with ADVANCING to a printer file, with a name in the clause and without: the bytes of SEQUENTIAL"ADVANCING"
/// (HRCDRHCDIR5X), as ASSIGN TO PRINTER is "equivalent to specifying LINE ADVANCING" (15.2.3 of prdevc, Server Express 2.0;
/// HRLHLHPDF209): line feeds or a form feed before the record for AFTER, and after it for BEFORE.
#[test]
fn advancing_and_page_have_the_bytes_of_sequential_advancing_hrcdrhcdir5x() {
    let lines = "WRITE R0 MOVE 'C' TO R0 WRITE R0 AFTER ADVANCING 2 LINES MOVE 'D' TO R0 WRITE R0 BEFORE ADVANCING 1 LINE\n    \
                 MOVE 'E' TO R0 WRITE R0 AFTER ADVANCING PAGE WRITE R0 BEFORE ADVANCING PAGE CLOSE";
    for (i, (set, to, variable)) in [
        ("$SET SEQUENTIAL\"ADVANCING\"", "'LISTING'", "dd_LISTING"),
        ("", "PRINTER 'LISTING'", "dd_LISTING"),
        ("$SET ASSIGN-PRINTER()", "PRINTER", "dd_PRTOUT"),
        ("", "PRINTER", "dd_LPT1"),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = folder(&format!("advancing{i}"));
        let source = writes(set, &format!("    SELECT PRTOUT ASSIGN TO {to}."), &["PRTOUT"], variable, &dir.join("spool.txt").display().to_string());
        let written = files(lowered(&source.replace("WRITE R0 CLOSE", lines)), &dir);
        assert_eq!(written, [("spool.txt".to_string(), "\r\nAB\r\n\nC\rD\r\n\x0CE\rE\r\x0C".to_string())], "{set} {to}");
    }
}

/// Two files without a name are both LPT1 (15.2.3 of prdevc, Server Express 2.0): opened one after the other, OPEN OUTPUT of
/// the second replaces what the first wrote, and OPEN EXTEND adds to it.
#[test]
fn two_files_without_a_name_are_the_same_lpt1_prdevc() {
    for (mode, expected) in [("OUTPUT", "\r\nCD\r"), ("EXTEND", "\r\nAB\r\r\nCD\r")] {
        let dir = folder(&format!("two-{mode}"));
        let clauses = "    SELECT PRTA ASSIGN TO PRINTER.\n    SELECT PRTB ASSIGN TO PRINTER.";
        let source = writes("", clauses, &["PRTA", "PRTB"], "dd_LPT1", &dir.join("spool.txt").display().to_string());
        let source = source.replace("OPEN OUTPUT PRTB MOVE 'AB'", &format!("OPEN {mode} PRTB MOVE 'CD'"));
        assert_eq!(files(lowered(&source), &dir), [("spool.txt".to_string(), expected.to_string())], "{mode}");
    }
}

/// "A disk file named LPT1 ... in the current directory" (15.2.3 of prdevc, Server Express 2.0 and 4.0 SP2; 16.2.1 of Object
/// COBOL 4.1), here in the folder of COBDATA (HRENRHENVV01), whatever the SELECT is called. COBPRINTER does nothing for it: it
/// is the process for DISPLAY UPON PRINTER (cyaenv of Server Express 4.0 SP2; GUID-F0C24B4E of Visual COBOL 2.3 Update 2). Only where the system of the test is UNIX,
/// as LPT1 is a device of Windows.
#[cfg(unix)]
#[test]
fn on_unix_the_file_is_named_lpt1_prdevc() {
    for (i, set) in DEFAULTS.into_iter().enumerate() {
        let dir = folder(&format!("named-lpt1-{i}"));
        let source = writes(set, "    SELECT PRTOUT ASSIGN TO PRINTER.", &["PRTOUT"], "COBDATA", &dir.display().to_string());
        assert_eq!(files(lowered(&also_sets(&source, "COBPRINTER", "false")), &dir), printed(&["LPT1"]), "{set}");
    }
}

/// `dd_LPT1=">lp"` sends the output to the spooler (BKCGCGRMCIS002F004, BKFHFHNAMES012), here to another command, which gets the
/// bytes of a printer file; so does dd_LPT2 for PRINTER-1. The commands are those of a UNIX system.
#[cfg(unix)]
#[test]
fn a_pipe_in_dd_lpt1_gets_the_output_bkcgcgrmcis002f004_bkfhfhnames012() {
    for syntax in ["MF", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-8.0", "MF:VC-11.0"] {
        for (printer, variable) in [("PRINTER", "dd_LPT1"), ("PRINTER-1", "dd_LPT2")] {
            let dir = folder(&format!("pipe-{}-{printer}", syntax.replace([':', '.'], "")));
            let source = writes("", &format!("    SELECT PRTOUT ASSIGN TO {printer}."), &["PRTOUT"], variable, &format!(">cat > {}/spool.txt", dir.display()));
            assert_eq!(files(lowered_at(&source, syntax, &[]), &dir), printed(&["spool.txt"]), "{syntax} {printer}");
        }
    }
}

/// The pipes of Object COBOL 4.1 (2.3.6.1 of fhname) and COBOL 3.2 (p. 51 of B2433-90044) are not done here: OPEN refuses one in
/// dd_LPT1 and makes no file.
#[test]
fn a_pipe_in_dd_lpt1_is_refused_in_older_versions_b2433_90044() {
    for syntax in ["MF:OC-4.1", "MF:COBOL-3.2"] {
        let dir = folder(&format!("pipe-{}", syntax.replace([':', '.'], "")));
        let source = also_sets(&writes("", "    SELECT PRTOUT ASSIGN TO PRINTER.", &["PRTOUT"], "COBDATA", &dir.display().to_string()), "dd_LPT1", ">lp");
        match run(&lowered_at(&source, syntax, &[]).unwrap(), &mut Vec::new(), &mut Vec::new()) {
            Err(Failure::Program { text, .. }) => assert!(text.contains("not supported: the file LPT1, ") && text.contains("sets up a pipe"), "{syntax}: {text}"),
            other => panic!("{syntax}: {:?}", other.map(|_| ())),
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "{syntax}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// PRINTER-1 is the second printer (HRLHLHPDF209), whose file is LPT2 on UNIX, "a filename of LPT1 or LPT2 is assumed" (15.2.3
/// of prdevc, Server Express 2.0 and 4.0 SP2): dd_LPT2 maps it, and it is another file than that of PRINTER.
#[test]
fn printer_1_is_lpt2_on_unix_prdevc_hrlhlhpdf209() {
    for (i, set) in DEFAULTS.into_iter().enumerate() {
        let dir = folder(&format!("lpt2-{i}"));
        let clauses = "    SELECT PRTA ASSIGN TO PRINTER.\n    SELECT PRTB ASSIGN TO PRINTER-1.";
        let source = writes(set, clauses, &["PRTA", "PRTB"], "dd_LPT1", &dir.join("first.txt").display().to_string());
        let source = also_sets(&source, "dd_LPT2", &dir.join("second.txt").display().to_string()).replace("OPEN OUTPUT PRTB MOVE 'AB'", "OPEN OUTPUT PRTB MOVE 'CD'");
        assert_eq!(files(lowered(&source), &dir), [("first.txt".to_string(), PRINTED.to_string()), ("second.txt".to_string(), "\r\nCD\r".to_string())], "{set}");
    }
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-11.0", "MF:VC-12.0"] {
        let dir = folder(&format!("lpt2-{}", syntax.replace([':', '.'], "")));
        let source = writes("", "    SELECT PRTOUT ASSIGN TO PRINTER-1.", &["PRTOUT"], "dd_LPT2", &dir.join("spool.txt").display().to_string());
        assert_eq!(files(lowered_at(&source, syntax, &[]), &dir), printed(&["spool.txt"]), "{syntax}");
    }
}

/// Without dd_LPT2 it is the disk file LPT2 (15.2.3 of prdevc), where the system of the test is UNIX.
#[cfg(unix)]
#[test]
fn on_unix_the_file_of_printer_1_is_named_lpt2_prdevc() {
    let dir = folder("named-lpt2");
    let source = writes("", "    SELECT PRTOUT ASSIGN TO PRINTER-1.", &["PRTOUT"], "COBDATA", &dir.display().to_string());
    assert_eq!(files(lowered(&source), &dir), printed(&["LPT2"]));
}

/// With the name of a file PRINTER-1 is ignored for the name, as PRINTER is (HRLHLHPDF209), also with ASSIGN-PRINTER(). There
/// is no PRINTER-2: that is a name as any other, whose file is not one of a printer.
#[test]
fn a_name_after_printer_1_wins_and_printer_2_is_a_name_hrlhlhpdf209() {
    for (i, set) in ["", "$SET ASSIGN-PRINTER()"].into_iter().enumerate() {
        for (to, name) in [("'prseq.dat'", "prseq.dat"), ("W", "byitem.txt"), ("LISTING", "set.txt")] {
            let dir = folder(&format!("second-wins{i}{name}"));
            let source = writes(set, &format!("    SELECT PRTOUT ASSIGN TO PRINTER-1 {to}."), &["PRTOUT"], "COBDATA", &dir.display().to_string());
            let source = if to == "LISTING" { sets_listing(&source) } else { source };
            assert_eq!(files(lowered(&source), &dir), printed(&[name]), "{set} {to}");
        }
    }
    let dir = folder("printer-2");
    let source = writes("", "    SELECT PRTOUT ASSIGN TO PRINTER-2.", &["PRTOUT"], "COBDATA", &dir.display().to_string());
    let source = source.replace("    OPEN OUTPUT", "    MOVE 'third.txt' TO PRINTER-2 OPEN OUTPUT");
    assert_eq!(files(lowered(&source), &dir), [("third.txt".to_string(), "AB  ".to_string())]);
}

/// On Windows PRINTER-1 without a name is the printer LPT2 (15.2.3 of prdevc), which is not done here: refused, as where the
/// platform is not known.
#[test]
fn on_windows_or_unknown_printer_1_is_refused_prdevc() {
    let place = "not supported: ASSIGN TO PRINTER-1 without the name of a file, whose output goes to the device LPT2 on Windows (15.2.3 of prdevc)";
    let source = writes("", "    SELECT PRTOUT ASSIGN TO PRINTER-1.", &["PRTOUT"], "COBDATA", "x");
    refused(lowered_in(&source, "MF", &[], true, Some(Platform::Windows)), &[place, ", a printer, which is not done here; name the file after PRINTER-1"]);
    refused(lowered_in(&source, "MF", &[], true, None), &[place, " and to the file LPT2 on UNIX (15.2.3 of prdevc), and the platform is not known: ", Platform::HOW_TO_SET]);
}

/// UFI023: the pages of ASSIGN-PRINTER() tell only of ASSIGN TO PRINTER (HRCDRHCDIR1E, sej1742953123279), not whether it names
/// the file of PRINTER-1 too. Refused at the default and with `measured`, before anything runs; `unguaranteed` takes it as PRINTER.
#[test]
fn assign_printer_for_printer_1_ufi023_hrcdrhcdir1e() {
    let source = |dir: &str| writes("$SET ASSIGN-PRINTER()", "    SELECT PRTOUT ASSIGN TO PRINTER-1.", &["PRTOUT"], "COBDATA", dir);
    let place = "not supported: ASSIGN TO PRINTER-1 for PRTOUT without the name of a file, which ASSIGN-PRINTER() names after its SELECT, as its pages tell only of ASSIGN TO PRINTER (HRCDRHCDIR1E)";
    for levels in [&[][..], &["UFI023=refuse"][..], &["UFI023=measured"][..]] {
        refused(lowered_at(&source("x"), "MF", levels), &[place, "(UFI023 unspecified.files.assign-printer-second, unknown:", "accepts it with unguaranteed"]);
    }
    for level in ["UFI023=unguaranteed", "unguaranteed"] {
        let dir = folder(&format!("second-{level}"));
        let programs = lowered_at(&source(&dir.display().to_string()), "MF", &[level]).unwrap();
        let noticed: Vec<&str> = programs.iter().flat_map(|p| &p.unspecified_notices).map(|n| n.code.as_str()).filter(|c| c.starts_with("UFI")).collect();
        assert_eq!(noticed, ["UFI023"], "{level}");
        assert_eq!(files(Ok(programs), &dir), printed(&["PRTOUT"]), "{level}");
    }
}

/// On Windows the output goes to the device LST: (HRCDRHCDIR1E: "Windows environments only"), a printer, which is not done here:
/// refused. Where the rules do not tell the platform, it is refused, too, with how to tell it.
#[test]
fn on_windows_or_unknown_the_default_is_refused_hrcdrhcdir1e() {
    let place = "not supported: ASSIGN TO PRINTER without the name of a file, whose output NOASSIGN-PRINTER, the default, sends to the device LST: on Windows (HRCDRHCDIR1E)";
    for set in DEFAULTS {
        let source = writes(set, "    SELECT PRTOUT ASSIGN TO PRINTER.", &["PRTOUT"], "COBDATA", "x");
        for syntax in ["MF", "MF:VC-12.0", "MF:OC-4.1"] {
            refused(lowered_in(&source, syntax, &[], true, Some(Platform::Windows)), &[place, ", a printer, which is not done here; ASSIGN-PRINTER() names a file after its SELECT"]);
            refused(lowered_in(&source, syntax, &[], true, None), &[place, " and to the file LPT1 on UNIX (BKCGCGRMCIS002F004), and the platform is not known: ", Platform::HOW_TO_SET]);
        }
    }
}

/// "The first assignment takes effect. Subsequent assignments within any one ASSIGN clause are documentary only" (General Rules
/// of HRLHLHPDF209 of Enterprise Developer 2.1; lrpdf2 of Object COBOL 4.1, lhpdf209 of Server Express 4.0 SP2): of several
/// names after PRINTER or PRINTER-1 the first is that of the file, and nothing is written to the others.
#[test]
fn the_first_of_several_names_after_printer_counts_hrlhlhpdf209() {
    let group = |source: &str| source.replace("01 S PIC XX.", "01 S PIC XX.\n01 G.\n  05 N PIC X(20) VALUE 'n.txt'.");
    for (i, (to, name)) in [
        ("PRINTER 'a.prt' 'b.prt'", "a.prt"),
        ("PRINTER 'a.prt' W", "a.prt"),
        ("PRINTER W 'b.prt' LISTING", "byitem.txt"),
        ("PRINTER LISTING SPOOLED W", "set.txt"),
        ("PRINTER 'a.prt' N OF G", "a.prt"),
        ("PRINTER-1 'a.prt' 'b.prt'", "a.prt"),
    ]
    .into_iter()
    .enumerate()
    {
        for (j, set) in ["", "$SET ASSIGN-PRINTER()", "$SET ASSIGN-PRINTER\"other.prt\""].into_iter().enumerate() {
            let dir = folder(&format!("several{i}{j}"));
            let source = group(&writes(set, &format!("    SELECT PRTOUT ASSIGN TO {to}."), &["PRTOUT"], "COBDATA", &dir.display().to_string()));
            let source = if name == "set.txt" { sets_listing(&source) } else { source };
            assert_eq!(files(lowered(&source), &dir), printed(&[name]), "{set} {to}");
        }
    }
    for syntax in ["MF:OC-4.1", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.3-U2", "MF:VC-12.0"] {
        let dir = folder(&format!("several-{}", syntax.replace([':', '.'], "")));
        let source = writes("", "    SELECT PRTOUT ASSIGN TO PRINTER 'PRTA' 'PRTB'.", &["PRTOUT"], "dd_PRTA", &dir.join("first.txt").display().to_string());
        assert_eq!(files(lowered_at(&source, syntax, &[]), &dir), printed(&["first.txt"]), "{syntax}");
    }
}

/// "All data-names can be qualified" (HRLHLHPDF209): N of two groups after PRINTER and PRINTER-1. With ASSIGN"EXTERNAL"
/// (HRCDRHCDIR1D) no page tells what the qualifier does: the point UFI026, refused at every level.
#[test]
fn a_qualified_name_after_printer_is_an_item_hrlhlhpdf209() {
    let groups = |source: &str| {
        source.replace(
            "01 S PIC XX.",
            "01 S PIC XX.\n01 G.\n  05 N PIC X(20) VALUE 'n.txt'.\n    88 Z VALUE 'z.txt'.\n01 H.\n  05 M.\n    10 N PIC X(20) VALUE 'h.txt'.\n  05 K PIC 9(4) COMP.",
        )
    };
    let source = |set: &str, to: &str, folder: &str| groups(&writes(set, &format!("    SELECT PRTOUT ASSIGN TO {to}."), &["PRTOUT"], "COBDATA", folder));
    for (i, (to, name)) in [("PRINTER N OF G", "n.txt"), ("PRINTER N IN M OF H 'b.prt'", "h.txt"), ("PRINTER-1 N OF H N OF G", "h.txt"), ("PRINTER W N OF G", "byitem.txt"), ("PRINTER LISTING N OF G", "set.txt")]
        .into_iter()
        .enumerate()
    {
        for (j, set) in ["", "$SET ASSIGN-PRINTER()"].into_iter().enumerate() {
            let dir = folder(&format!("qualified{i}{j}"));
            let source = source(set, to, &dir.display().to_string());
            let source = if name == "set.txt" { sets_listing(&source) } else { source };
            assert_eq!(files(lowered(&source), &dir), printed(&[name]), "{set} {to}");
        }
    }
    let external = source("$SET ASSIGN\"EXTERNAL\"", "PRINTER N OF G", "x");
    for levels in [&[][..], &["UFI026=measured"][..], &["UFI026=unguaranteed"][..], &["unguaranteed"][..]] {
        refused(
            lowered_at(&external, "MF", levels),
            &["not supported: a file assigned to N OF G with ASSIGN\"EXTERNAL\", which makes the name one for the operating system (HRCDRHCDIR1D), as no page tells what its qualifier does there", "(UFI026 unspecified.files.assign-qualified-external, unknown:", "; no level accepts it)"],
        );
    }
    refused(lowered(&source("", "PRINTER K OF H", "x")), &["not supported: a file assigned to K OF H, which is not alphanumeric"]);
    refused(lowered(&source("", "PRINTER Z OF G", "x")), &["Z OF G is not a data item, which has the name of a file (HRLHLHPDF209)"]);
    refused(lowered(&source("", "PRINTER PRTOUT OF G", "x")), &["PRTOUT"]);
}

/// The same rule of HRLHLHPDF209 for a clause without PRINTER: of several names the first counts, a literal, an item (also one which the compiler makes of a word) or a word,
/// also after EXTERNAL and DYNAMIC, in every version; the others can be names which nothing declares or which are ambiguous.
#[test]
fn the_first_of_several_names_counts_without_printer_hrlhlhpdf209() {
    let more = |source: &str| source.replace("01 S PIC XX.", "01 S PIC XX.\n01 G.\n  05 D PIC X.\n01 H.\n  05 D PIC X.");
    for (i, (set, to, name)) in [
        ("", "'a.txt' 'b.txt'", "a.txt"),
        ("", "'a.txt' W", "a.txt"),
        ("", "W 'b.txt' SPOOLED", "byitem.txt"),
        ("", "'a.txt' D", "a.txt"),
        ("", "LISTING W", "set.txt"),
        ("$SET ASSIGN\"EXTERNAL\"", "SYS-ONE W", "ONE"),
        ("", "EXTERNAL SYS-ONE SYS-TWO", "ONE"),
        ("", "DYNAMIC W 'b.txt'", "byitem.txt"),
    ]
    .into_iter()
    .enumerate()
    {
        for syntax in ["MF", "MF:SX-2.0", "MF:VC-2.3-U2"] {
            let dir = folder(&format!("plain{i}{}", syntax.replace([':', '.'], "")));
            let source = more(&writes(set, &format!("    SELECT DATAF ASSIGN TO {to} ORGANIZATION LINE SEQUENTIAL."), &["DATAF"], "COBDATA", &dir.display().to_string()));
            let source = if name == "set.txt" { sets_listing(&source) } else { source };
            assert_eq!(files(lowered_at(&source, syntax, &[]), &dir), [(name.to_string(), "AB\n".to_string())], "{syntax} {set} {to}");
        }
    }
    // A literal is not allowed after DYNAMIC, also before a name (HRLHLHPDF209).
    let source = writes("", "    SELECT DATAF ASSIGN TO DYNAMIC 'a.txt' W ORGANIZATION LINE SEQUENTIAL.", &["DATAF"], "COBDATA", "x");
    refused(lowered(&source), &["ASSIGN TO DYNAMIC has a data item, not a literal (HRLHLHPDF209)"]);
}

/// ASSIGN-PRINTER"filename" "causes the output to be directed to the filename specified. The filename can be fully specified,
/// including a path-name, base-name, and extension" (HRCDRHCDIR1E, sej1742953123279; cyadir): the name as it is written, on
/// every platform, without the extension of PRINT-EXT, which is for ASSIGN-PRINTER() (HRCDRHCDIR58), and whatever ASSIGN is.
#[test]
fn assign_printer_with_the_name_of_a_file_hrcdrhcdir1e_sej1742953123279() {
    for (i, (set, name)) in [
        ("ASSIGN-PRINTER\"Out.prt\"", "Out.prt"),
        ("ASSIGN-PRINTER(Out.prt)", "Out.prt"),
        ("ASSIGN-PRINTER\"Out\" PRINT-EXT\"PRN\"", "Out"),
        ("ASSIGN\"EXTERNAL\" ASSIGN-PRINTER\"my-out.prt\"", "my-out.prt"),
        ("ASSIGN-PRINTER() ASSIGN-PRINTER\"Out\"", "Out"),
        ("ASSIGN-PRINTER\"Out\" ASSIGN-PRINTER()", "PRTOUT"),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = folder(&format!("given{i}"));
        let source = writes(&format!("$SET {set}"), "    SELECT PRTOUT ASSIGN TO PRINTER.", &["PRTOUT"], "COBDATA", &dir.display().to_string());
        for platform in [Some(Platform::Windows), None] {
            assert!(lowered_in(&source, "MF", &[], true, platform).is_ok(), "{set} {platform:?}");
        }
        assert_eq!(files(lowered(&source), &dir), printed(&[name]), "{set}");
    }
    // With its path; and mapped as any other name (BKCGCGRMCIS002F004), in every version.
    let dir = folder("given-path");
    let source = writes(&format!("$SET ASSIGN-PRINTER\"{}\"", dir.join("Full.prt").display()), "    SELECT PRTOUT ASSIGN TO PRINTER.", &["PRTOUT"], "dd_NONE", "nowhere");
    assert_eq!(files(lowered(&source), &dir), printed(&["Full.prt"]));
    for syntax in ["MF:COBOL-3.2", "MF:OC-4.1", "MF:SX-2.0", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-2.3", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-11.0", "MF:VC-12.0"] {
        let dir = folder(&format!("given-{}", syntax.replace([':', '.'], "")));
        let source = writes("$SET ASSIGN-PRINTER\"PRTFILE\"", "    SELECT PRTOUT ASSIGN TO PRINTER.", &["PRTOUT"], "dd_PRTFILE", &dir.join("mapped.txt").display().to_string());
        assert_eq!(files(lowered_at(&source, syntax, &[]), &dir), printed(&["mapped.txt"]), "{syntax}");
    }
}

/// ASSIGN-PRINTER"filename" "has no effect if you specify a filename as part of the ASSIGN TO PRINTER clause" (HRCDRHCDIR1E). It
/// counts from its $SET on ("$SET: Any"). Two files without a name are the same file: opened one after the other, OPEN OUTPUT
/// of the second writes it anew.
#[test]
fn a_name_in_the_clause_wins_over_assign_printer_with_a_name_hrcdrhcdir1e() {
    let dir = folder("given-clauses");
    let clauses = "    SELECT PRTA ASSIGN TO PRINTER 'a.prt'.\n    SELECT PRTB ASSIGN TO PRINTER.\n$SET ASSIGN-PRINTER\"two.prt\"\n    SELECT PRTC ASSIGN TO PRINTER.\n    SELECT PRTD ASSIGN TO PRINTER.";
    let source = writes("$SET ASSIGN-PRINTER\"one.prt\"", clauses, &["PRTA", "PRTB", "PRTC", "PRTD"], "COBDATA", &dir.display().to_string());
    assert_eq!(files(lowered(&source), &dir), printed(&["a.prt", "one.prt", "two.prt"]));
}

/// UFI023 with the name of a file in the directive, whose page tells only of ASSIGN TO PRINTER (HRCDRHCDIR1E): PRINTER-1 without a
/// name is refused at the default and with `measured`, before anything runs; `unguaranteed` gives it that name.
#[test]
fn assign_printer_with_a_name_for_printer_1_ufi023_hrcdrhcdir1e() {
    let source = |dir: &str| writes("$SET ASSIGN-PRINTER\"Out.prt\"", "    SELECT PRTOUT ASSIGN TO PRINTER-1.", &["PRTOUT"], "COBDATA", dir);
    let place = "not supported: ASSIGN TO PRINTER-1 for PRTOUT without the name of a file, which ASSIGN-PRINTER\"Out.prt\" gives, as its pages tell only of ASSIGN TO PRINTER (HRCDRHCDIR1E)";
    for levels in [&[][..], &["UFI023=measured"][..]] {
        refused(lowered_at(&source("x"), "MF", levels), &[place, "(UFI023 unspecified.files.assign-printer-second, unknown:", "accepts it with unguaranteed"]);
    }
    let dir = folder("given-second");
    let programs = lowered_at(&source(&dir.display().to_string()), "MF", &["UFI023=unguaranteed"]).unwrap();
    assert!(programs.iter().flat_map(|p| &p.unspecified_notices).any(|n| n.code == "UFI023"));
    assert_eq!(files(Ok(programs), &dir), printed(&["Out.prt"]));
}

/// ASSIGN TO PRINTER makes a printer sequential file, a kind of record sequential file for output only (BKFHFHORGSS006 of
/// Visual COBOL 8.0): for other files, and with what no page tells for such a file, the program is refused before it runs,
/// with a name in the clause and without.
#[test]
fn only_for_record_sequential_files_bkfhfhorgss006() {
    for to in ["PRINTER", "PRINTER 'p.txt'"] {
        let source = |head: &str, clauses: &str| writes(&format!("$SET ASSIGN-PRINTER() {head}"), &format!("    SELECT PRTOUT ASSIGN TO {to}{clauses}."), &["PRTOUT"], "COBDATA", "x");
        let other = "not supported: ASSIGN TO PRINTER for PRTOUT, which is not a record sequential file";
        for (head, clauses) in [("", " ORGANIZATION LINE SEQUENTIAL"), ("SEQUENTIAL\"LINE\"", ""), ("", " ORGANIZATION INDEXED RECORD KEY R0"), ("", " ORGANIZATION RELATIVE")] {
            refused(lowered(&source(head, clauses)), &[other]);
        }
        refused(lowered(&source("", "").replace("FD PRTOUT.", "SD PRTOUT.")), &[other]);
        refused(lowered(&source("", "").replace("FD PRTOUT.", "FD PRTOUT LINAGE 10.")), &["not supported: LINAGE for PRTOUT, which ASSIGN TO PRINTER makes a line advancing file"]);
        refused(lowered(&source("", "").replace("OPEN OUTPUT PRTOUT", "OPEN INPUT PRTOUT")), &["not supported: reading a line advancing file, which is for a printer"]);
    }
}

/// ADV and NOADV do nothing for a printer file: they have "no effect" unless FILETYPE"11" is set (HRCDRHCDIR7J), which is
/// refused (HRCDRHCDIR37). So do they for a file which SEQUENTIAL"ADVANCING" makes line advancing (HRCDRHCDIR5X).
#[test]
fn adv_has_no_effect_hrcdrhcdir7j() {
    for (i, (set, to)) in [("ASSIGN-PRINTER()", "PRINTER"), ("ASSIGN-PRINTER()", "PRINTER 'PRTOUT'"), ("SEQUENTIAL\"ADVANCING\"", "'PRTOUT'")].into_iter().enumerate() {
        for adv in ["ADV", "NOADV"] {
            let dir = folder(&format!("{adv}{i}"));
            let source = writes(&format!("$SET {set} {adv}"), &format!("    SELECT PRTOUT ASSIGN TO {to}."), &["PRTOUT"], "COBDATA", &dir.display().to_string());
            assert_eq!(files(lowered(&source), &dir), printed(&["PRTOUT"]), "{set} {adv} {to}");
        }
    }
}

/// UFI016: no page tells the case of the letters of the name when the SELECT has lower-case ones (HRCDRHCDIR1E says only that
/// "the filename used in your COBOL program is also used"). Refused at the default, and with `measured`, as nothing may be
/// measured for MF; `unguaranteed` takes them as the same word in the clause has them, with a warning.
#[test]
fn letter_case_of_the_name_ufi016_hrcdrhcdir1e() {
    let source = |set: &str, dir: &str| writes(&format!("$SET ASSIGN-PRINTER() {set}"), "    SELECT PrtOut ASSIGN TO PRINTER.", &["PrtOut"], "COBDATA", dir);
    let point = "(UFI016 unspecified.files.assign-printer-letter-case, unknown:";
    let place = "not supported: ASSIGN TO PRINTER for PrtOut without the name of a file, which ASSIGN-PRINTER() names after its SELECT, as no page tells the case of the letters";
    for levels in [&[][..], &["UFI016=refuse"][..], &["UFI016=measured"][..], &["measured"][..]] {
        refused(lowered_at(&source("", "x"), "MF", levels), &[place, point, "--unspecified UFI016=<level> accepts it with unguaranteed"]);
    }
    for levels in [&["UFI016=unguaranteed"][..], &["unguaranteed"][..]] {
        for (set, file) in [("", "PrtOut"), ("PRINT-EXT\"Prn\"", "PrtOut.Prn"), ("ASSIGN\"EXTERNAL\"", "PRTOUT")] {
            let dir = folder(&format!("case-{file}-{}", levels[0]));
            let programs = lowered_at(&source(set, &dir.display().to_string()), "MF", levels).unwrap();
            let noticed: Vec<&str> = programs.iter().flat_map(|p| &p.unspecified_notices).map(|n| n.code.as_str()).filter(|c| c.starts_with("UFI")).collect();
            assert_eq!(noticed, ["UFI016"], "{set} {levels:?}");
            assert_eq!(files(Ok(programs), &dir), printed(&[file]), "{set} {levels:?}");
        }
    }
    // In capitals it is no point.
    let programs = lowered_at(&source("", "x").replace("PrtOut", "PRTOUT"), "MF", &["UFI016=unguaranteed"]).unwrap();
    assert!(programs.iter().flat_map(|p| &p.unspecified_notices).all(|n| n.code != "UFI016"));
}

/// "If any of the keywords DISK, KEYBOARD, DISPLAY, PRINTER or PRINTER-1 are followed by external-file-reference, data-name-1 or
/// literal-1, that keyword is ignored" (HRLHLHPDF209), also after EXTERNAL and DYNAMIC and with several names. The file is
/// as without the word, by its ORGANIZATION clause and SEQUENTIAL (HRCDRHCDIR5X). Items can be qualified.
#[test]
fn a_name_after_a_device_is_that_of_the_file_hrlhlhpdf209() {
    let (record, line, external) = ("AB  ", "AB\n", "$SET ASSIGN\"EXTERNAL\"");
    let groups = |source: &str| source.replace("01 S PIC XX.", "01 S PIC XX.\n01 G.\n  05 N PIC X(20) VALUE 'n.txt'.\n01 H.\n  05 N PIC X(20) VALUE 'h.txt'.");
    for (i, (set, to, name, bytes)) in [
        ("", "DISK 'a.txt'", "a.txt", record),
        ("", "DISK W", "byitem.txt", record),
        ("", "DISK LISTING", "set.txt", record),
        ("", "DISK LISTING, 'b.txt' W", "set.txt", record),
        ("", "DISK N OF G 'b.txt'", "n.txt", record),
        ("", "DISK 'a.txt' ORGANIZATION LINE SEQUENTIAL", "a.txt", line),
        ("", "DISK FILE 'a.txt'", "a.txt", record),
        ("", "FILE W", "byitem.txt", record),
        ("", "KEYBOARD 'a.txt'", "a.txt", record),
        ("", "KEYBOARD 'a.txt' ORGANIZATION LINE SEQUENTIAL", "a.txt", line),
        ("", "DISPLAY W 'b.txt'", "byitem.txt", record),
        ("", "DISPLAY N OF H ORGANIZATION SEQUENTIAL", "h.txt", record),
        ("$SET SEQUENTIAL\"ADVANCING\"", "DISPLAY 'a.txt'", "a.txt", PRINTED),
        ("$SET SEQUENTIAL\"LINE\"", "DISPLAY 'a.txt'", "a.txt", line),
        (external, "DISK SYS-ONE W", "ONE", record),
        (external, "DISK W", "W", record),
        ("", "EXTERNAL DISK SYS-ONE 'b.txt'", "ONE", record),
        ("", "EXTERNAL DISPLAY SYS-ONE", "ONE", record),
        ("", "EXTERNAL PRINTER SYS-ONE", "ONE", PRINTED),
        ("", "DYNAMIC DISK W LISTING", "byitem.txt", record),
        (external, "DYNAMIC DISK W", "byitem.txt", record),
        (external, "DYNAMIC KEYBOARD N OF G", "n.txt", record),
        ("", "DYNAMIC PRINTER W", "byitem.txt", PRINTED),
        // The same without a device.
        ("", "N OF G", "n.txt", record),
        ("", "N IN H 'b.txt' N OF G", "h.txt", record),
        ("", "'a.txt' N OF G", "a.txt", record),
        (external, "DYNAMIC N OF G", "n.txt", record),
    ]
    .into_iter()
    .enumerate()
    {
        let is_console = to.contains("KEYBOARD") || to.contains("DISPLAY");
        for syntax in ["MF", "MF:SX-2.0", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-12.0"] {
            // The pages of Server Express disagree on it: UFI029, tested below.
            if is_console && bytes != line && syntax == "MF:SX-2.0" {
                continue;
            }
            let dir = folder(&format!("device{i}{}", syntax.replace([':', '.'], "")));
            let source = groups(&writes(set, &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], "COBDATA", &dir.display().to_string()));
            let source = if name == "set.txt" { sets_listing(&source) } else { source };
            assert_eq!(files(lowered_at(&source, syntax, &[]), &dir), [(name.to_string(), bytes.to_string())], "{syntax} {set} {to}");
        }
    }
    // The oldest versions, whose language reference has the same sentence, by a variable.
    for (syntax, to) in [("MF:COBOL-3.2", "DISK DATAF"), ("MF:COBOL-3.2", "DISPLAY DATAF"), ("MF:OC-4.1", "DISK DATAF")] {
        let dir = folder(&format!("device-old-{}{}", &to[..4], syntax.replace([':', '.'], "")));
        let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], "dd_DATAF", &dir.join("mapped").display().to_string());
        assert_eq!(files(lowered_at(&source, syntax, &[]), &dir), [("mapped".to_string(), record.to_string())], "{syntax} {to}");
    }
}

/// UFI029: KEYBOARD or DISPLAY before the name of a file. In Object COBOL 4.1 and Server Express 2.0 to 5.1 the chapter on devices
/// makes the file line sequential (prdevc) and the language reference ignores the word (lrpdf2, lhpdf209): refused by default and
/// with `measured`, before anything runs, and line sequential with `unguaranteed`. Where both give the same nothing is asked, and
/// in the other versions the word is ignored (HRLHLHPDF209).
#[test]
fn keyboard_and_display_with_a_name_ufi029_prdevc_hrlhlhpdf209() {
    let place = "not supported: ASSIGN TO KEYBOARD or DISPLAY with the name of a file for DATAF, which the language reference of this version ignores (lrpdf2, lhpdf209) and its chapter on devices makes line sequential (prdevc)";
    let written = |syntax: &str, set: &str, to: &str, levels: &[&str]| {
        let dir = folder(&format!("console{}", syntax.replace([':', '.'], "")));
        let source = writes(set, &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], "dd_DATAF", &dir.join("mapped").display().to_string());
        let programs = lowered_at(&source, syntax, levels)?;
        let noticed = programs.iter().flat_map(|p| &p.unspecified_notices).any(|n| n.code == "UFI029");
        let all = files(Ok(programs), &dir);
        assert!(all.len() == 1 && all[0].0 == "mapped", "{syntax} {set} {to}: {all:?}");
        Ok::<_, Vec<String>>((all[0].1.clone(), noticed))
    };
    let clauses = [("", "KEYBOARD DATAF"), ("", "DISPLAY DATAF ORGANIZATION SEQUENTIAL"), ("$SET SEQUENTIAL\"ADVANCING\"", "EXTERNAL DISPLAY DATAF")];
    let lines = [("", "KEYBOARD DATAF ORGANIZATION LINE SEQUENTIAL"), ("$SET SEQUENTIAL\"LINE\"", "DISPLAY DATAF")];
    for syntax in ["MF:OC-4.1", "MF:LEVEL-10", "MF:SX-2.0", "MF:SX-2.2", "MF:LEVEL-11", "MF:SX-4.0-SP1", "MF:SX-4.0-SP2", "MF:SX-5.0"] {
        for (set, to) in clauses {
            for levels in [&[][..], &["UFI029=measured"][..]] {
                let errors = written(syntax, set, to, levels).unwrap_err();
                let expected = [place, "(UFI029 unspecified.files.assign-console-with-name, unknown:", "accepts it with unguaranteed"];
                assert!(errors.iter().any(|e| expected.iter().all(|x| e.contains(x))), "{syntax} {set} {to}: {errors:?}");
            }
            assert_eq!(written(syntax, set, to, &["UFI029=unguaranteed"]).unwrap(), ("AB\n".to_string(), true), "{syntax} {set} {to}");
        }
        for (set, to) in lines {
            assert_eq!(written(syntax, set, to, &[]).unwrap(), ("AB\n".to_string(), false), "{syntax} {set} {to}");
        }
    }
    for syntax in ["MF:LEVEL-9", "MF:COBOL-3.2", "MF:NE-3.1", "MF:NE-4.0", "MF:NE-5.1", "MF:LEVEL-12", "MF:LEVEL-14", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:VC-11.0", "MF"] {
        assert_eq!(written(syntax, "", "KEYBOARD DATAF", &[]).unwrap(), ("AB  ".to_string(), false), "{syntax}");
    }
}

/// The item of ASSIGN TO DYNAMIC which the program does not declare is made by the compiler (BKFHFHNAMES005), also after DISK,
/// which is ignored (HRLHLHPDF209). After DISK a relative file has the name too, as its format has only that word.
#[test]
fn disk_for_undeclared_items_and_relative_files_bkfhfhnames005_hrlhlhpdf209() {
    let dir = folder("disk-dynamic");
    let source = writes("", "    SELECT DATAF ASSIGN TO DYNAMIC DISK FNAME.", &["DATAF"], "COBDATA", &dir.display().to_string());
    let source = source.replace("PROCEDURE DIVISION.\n", "PROCEDURE DIVISION.\n    MOVE 'd.txt' TO FNAME\n");
    assert_eq!(files(lowered(&source), &dir), [("d.txt".to_string(), "AB  ".to_string())]);
    let bytes = |to: &str| {
        let dir = folder("disk-relative");
        let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to} ORGANIZATION RELATIVE."), &["DATAF"], "COBDATA", &dir.display().to_string());
        assert!(run(&lowered(&source).unwrap(), &mut Vec::new(), &mut Vec::new()).is_ok(), "{to}");
        let bytes = std::fs::read(dir.join("r.dat")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        bytes
    };
    assert_eq!(bytes("DISK 'r.dat'"), bytes("'r.dat'"));
}

/// What stays refused of the devices: KEYBOARD, DISPLAY and FILE for a relative or indexed file, whose formats 3 and 4 have only DISK
/// (HRLHLHPDF208IMG, HRLHLHPDF209IMG), and any for a sort file, whose format 5 has names alone after TO (HRLHLHPDF210IMG: the
/// drawings of HRLHLHPDF209); a qualifier after EXTERNAL (BKFHFHNAMES006: a COBOL word) or with ASSIGN"EXTERNAL" (UFI026), a literal after
/// DYNAMIC, and a device without a name, but DISK, also with EXTERNAL or DYNAMIC (HRLHLHPDF209; FILES-224, 994, 995).
#[test]
fn devices_which_are_refused_hrlhlhpdf209_bkfhfhnames006() {
    let groups = |source: &str| source.replace("01 S PIC XX.", "01 S PIC XX.\n01 G.\n  05 N PIC X(20) VALUE 'n.txt'.");
    let source = |set: &str, to: &str| groups(&writes(set, &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], "COBDATA", "x"));
    for (to, what) in [("KEYBOARD 'a'", "KEYBOARD or DISPLAY"), ("DISPLAY 'a'", "KEYBOARD or DISPLAY"), ("DISK FILE 'a'", "DISK FILE")] {
        let expected = format!("not supported: ASSIGN TO {what} for DATAF, as the format for a relative or indexed file does not have it (HRLHLHPDF209)");
        refused(lowered(&source("", &format!("{to} ORGANIZATION RELATIVE"))), &[expected.as_str()]);
    }
    let sort = source("", "'a.txt'").replace("FILE-CONTROL.\n", "FILE-CONTROL.\n    SELECT SORTF ASSIGN TO DISK 's.txt'.\n").replace("FILE SECTION.\n", "FILE SECTION.\nSD SORTF.\n01 SR PIC X(4).\n");
    refused(lowered(&sort), &["not supported: ASSIGN TO DISK for SORTF, as the format for a sort file does not have it (HRLHLHPDF209)"]);
    refused(lowered(&source("", "EXTERNAL DISK N OF G")), &["ASSIGN TO EXTERNAL N OF G, where a COBOL word names the file, not a data item with a qualifier (HRLHLHPDF209, BKFHFHNAMES006)"]);
    refused(lowered(&source("", "EXTERNAL N OF G")), &["ASSIGN TO EXTERNAL N OF G, where a COBOL word names the file"]);
    refused(lowered(&source("", "DYNAMIC DISK 'a.txt' W")), &["ASSIGN TO DYNAMIC has a data item, not a literal (HRLHLHPDF209)"]);
    for to in ["N OF G", "DISK N OF G"] {
        for levels in [&[][..], &["UFI026=unguaranteed"][..]] {
            refused(lowered_at(&source("$SET ASSIGN\"EXTERNAL\"", to), "MF", levels), &["not supported: a file assigned to N OF G with ASSIGN\"EXTERNAL\"", "(UFI026 ", "; no level accepts it)"]);
        }
    }
    for to in ["KEYBOARD", "DISPLAY"] {
        refused(lowered(&source("", to)), &["not supported: ASSIGN TO"]);
    }
    refused(lowered(&source("", "DISK FILE")), &["not understood: SELECT DATAF ASSIGN TO DISK FILE"]);
}

/// UFI017: with ASSIGN"EXTERNAL" only what is after the last hyphen of a word counts (HRLHLHPDF209), but ASSIGN-PRINTER()
/// takes the name used in the program (HRCDRHCDIR1E); no page tells which holds for a name with a hyphen. No level accepts it,
/// and it is refused before the program starts also in COBOL 3.2, Object COBOL 4.1 and level 10, whose mapping takes the
/// whole word (cyadir of 4.1 has the sentence of HRCDRHCDIR1E).
#[test]
fn hyphens_with_external_ufi017_hrlhlhpdf209() {
    let source = writes("$SET ASSIGN-PRINTER() ASSIGN\"EXTERNAL\"", "    SELECT PRT-OUT ASSIGN TO PRINTER.", &["PRT-OUT"], "COBDATA", "x");
    for syntax in ["MF", "MF:VC-12.0", "MF:SX-4.0-SP2", "MF:OC-4.1", "MF:COBOL-3.2", "MF:LEVEL-10"] {
        for levels in [&[][..], &["UFI017=unguaranteed"][..], &["unguaranteed"][..], &["measured"][..]] {
            refused(
                lowered_at(&source, syntax, levels),
                &["not supported: ASSIGN TO PRINTER for PRT-OUT without the name of a file", "(UFI017 unspecified.files.assign-printer-external-hyphen, unknown:", "; no level accepts it)"],
            );
        }
    }
    // With the name in the clause it is told: what is after the last hyphen.
    let dir = folder("hyphen");
    let source = writes("$SET ASSIGN\"EXTERNAL\"", "    SELECT PRTOUT ASSIGN TO PRINTER MY-LIST.", &["PRTOUT"], "COBDATA", &dir.display().to_string());
    assert_eq!(files(lowered(&source), &dir), printed(&["LIST"]));
}

/// UFI018: HRCDRHCDIR58 has only "the extension to be added", and HRCDRHCDIR1E tells only that the name of the program is
/// cut when it is too long: not what an extension with a period, a separator, a colon or a space gives, nor one which
/// makes the name longer than 255 bytes. No level accepts it.
#[test]
fn extensions_which_no_page_tells_ufi018_hrcdrhcdir58() {
    let (long, extension) = ("L".repeat(120), "E".repeat(135));
    for (extension, name) in [(".PRN", "PRTOUT"), ("a.b", "PRTOUT"), ("a/b", "PRTOUT"), ("a\\b", "PRTOUT"), ("a:b", "PRTOUT"), ("a b", "PRTOUT"), (extension.as_str(), long.as_str())] {
        let source = writes(&format!("$SET ASSIGN-PRINTER() PRINT-EXT\"{extension}\""), &format!("    SELECT {name}\n        ASSIGN TO PRINTER."), &[name], "COBDATA", "x");
        for levels in [&[][..], &["UFI018=unguaranteed"][..], &["unguaranteed"][..]] {
            refused(
                lowered_at(&source, "MF", levels),
                &[
                    &format!("as no page tells what the name is with PRINT-EXT\"{extension}\" (HRCDRHCDIR58)"),
                    "(UFI018 unspecified.files.assign-printer-print-ext, unknown:",
                    "; no level accepts it)",
                ],
            );
        }
        // It does nothing where the clause has a name.
        assert!(lowered(&source.replace("ASSIGN TO PRINTER.", "ASSIGN TO PRINTER 'a'.")).is_ok(), "{extension}");
    }
}

/// "If the internal filename is too long for your operating system to handle, it is truncated" (HRCDRHCDIR1E): in UTF-8 a name
/// of COBOL is never so long. The longest one, of 128 bytes, is used whole, and a longer one is refused by IDENTIFIERLEN
/// (GUID-E0DE015B).
#[test]
fn the_longest_name_is_not_cut_hrcdrhcdir1e_guid_e0de015b() {
    let source = |name: &str, dir: &str| writes("$SET ASSIGN-PRINTER()", &format!("    SELECT {name}\n        ASSIGN TO PRINTER."), &[name], "COBDATA", dir);
    let (longest, longer) = ("L".repeat(128), "L".repeat(129));
    let dir = folder("longest");
    assert_eq!(files(lowered(&source(&longest, &dir.display().to_string())), &dir), printed(&[&longest]));
    refused(lowered(&source(&longer, "x")), &["which has more than 128 bytes, of which only so many count with IDENTIFIERLEN\"128\""]);
}

/// The cut of HRCDRHCDIR1E is reached where the encoding of the source needs more bytes than UTF-8, in which IDENTIFIERLEN
/// (GUID-E0DE015B) counts: 32 times a kanji and a letter are 128 bytes there, but 288 in ISO-2022-JP, with an escape
/// sequence before and after each kanji (WHATWG Encoding Standard 12.2.2). It is not done: refused, with PRINT-EXT and
/// without. In Shift_JIS the same name has 96 bytes and is taken.
#[test]
fn a_name_too_long_in_iso_2022_jp_is_refused_hrcdrhcdir1e_whatwg_12_2_2() {
    let name = "漢A".repeat(32);
    let in_encoding = |set: &str, encoding: &str| {
        let source = writes(&format!("$SET ASSIGN-PRINTER() {set}"), &format!("    SELECT {name}\n        ASSIGN TO PRINTER."), &[&name], "COBDATA", "x");
        cobaltite_core::util::set_thread_source_encoding(Some(encoding)).unwrap();
        let programs = lowered_in(&source, "MF", &[], false, Some(Platform::Unix));
        cobaltite_core::util::set_thread_source_encoding(None).unwrap();
        programs
    };
    for set in ["", "PRINT-EXT\"PRN\""] {
        refused(in_encoding(set, "ISO-2022-JP"), &["not supported: ASSIGN TO PRINTER for 漢A", "has 288 bytes in ISO-2022-JP, the encoding of the source, and one longer than the 255 of the operating system is truncated (HRCDRHCDIR1E), which is not done here"]);
        assert!(in_encoding(set, "Shift_JIS").is_ok(), "{set}");
    }
}

/// A word which only ASSIGN has at 9.0 (and LEVEL-22): the message says that the compiler makes an item of PIC X(255)
/// which the program must set before OPEN, and names the literal, the declared item and EXTERNAL, with the registry
/// suffix (UFI027; eci1743705375553, HRLHLHPDF209; design/mf-9-names.md, text 4; RAD-123, RAD-125 to RAD-130).
#[test]
fn a_word_which_only_assign_has_at_9_0_says_pic_x_255_eci1743705375553_hrlhlhpdf209() {
    let text = |word: &str| format!(
        "not supported: a file assigned to {word}, which the program neither declares nor has anywhere else: at 9.0 the compiler makes an item of PIC X(255) for it, and the program must set it before OPEN (eci1743705375553, HRLHLHPDF209). Write the literal \"{word}\" in place of the word, declare {word} and move the name to it before OPEN, or write EXTERNAL before {word} (HRLHLHPDF209)"
    );
    let old = |word: &str| format!(
        "not supported: a file assigned to {word}, which the program neither declares nor has anywhere else, so that it never gets the name of a file: if {word} is the name, write the literal \"{word}\" in place of the word, else declare {word} and move the name to it before OPEN (HRCDRHCDIR1D, HRLHLHPDF209)"
    );
    for (i, syntax) in ["MF:VC-9.0", "MF:LEVEL-22"].into_iter().enumerate() {
        for (j, (to, word)) in [("MYFILE", "MYFILE"), ("UT-S-MYFILE", "UT-S-MYFILE"), ("PRINTER MYFILE", "MYFILE"), ("MYFILE 'other.txt'", "MYFILE")].into_iter().enumerate() {
            let dir = folder(&format!("only-assigned-9-{i}{j}"));
            let source = writes("", &format!("    SELECT DATAF ASSIGN TO {to}."), &["DATAF"], &format!("dd_{word}"), &dir.join("made").display().to_string());
            for levels in [&[][..], &["UFI027=refuse"][..], &["UFI027=measured"][..]] {
                refused(lowered_at(&source, syntax, levels), &[&text(word), "(UFI027 unspecified.files.assigned-word-only, unknown: "]);
            }
            // With unguaranteed it opens the file of the word with the warning, as today (RAD-129).
            let programs = lowered_at(&source, syntax, &["UFI027=unguaranteed"]).unwrap();
            assert_eq!(programs[0].unspecified_notices.iter().map(|n| n.code.as_str()).collect::<Vec<_>>(), ["UFI027"], "{syntax} {to}");
            let written = if to.starts_with("PRINTER") { PRINTED } else { "AB  " };
            assert_eq!(files(Ok(programs), &dir), [("made".to_string(), written.to_string())], "{syntax} {to}");
            // RAD-125 and RAD-126: the ways out of the literal and the declared item.
            if word == "MYFILE" {
                let dir_literal = folder(&format!("only-assigned-9-{i}{j}-literal"));
                let literal = writes("", "    SELECT DATAF ASSIGN TO \"MYFILE\".", &["DATAF"], "COBDATA", &dir_literal.display().to_string());
                assert_eq!(files(lowered_at(&literal, syntax, &[]), &dir_literal), [("MYFILE".to_string(), "AB  ".to_string())], "{syntax} literal");
                let dir_declared = folder(&format!("only-assigned-9-{i}{j}-declared"));
                let declared = writes("", "    SELECT DATAF ASSIGN TO MYFILE.", &["DATAF"], "COBDATA", &dir_declared.display().to_string())
                    .replace("01 S PIC XX.", "01 S PIC XX.\n01 MYFILE PIC X(255).")
                    .replacen("    OPEN OUTPUT", "    MOVE \"MYFILE\" TO MYFILE OPEN OUTPUT", 1);
                assert_eq!(files(lowered_at(&declared, syntax, &[]), &dir_declared), [("MYFILE".to_string(), "AB  ".to_string())], "{syntax} declared");
            }
        }
    }
    for (i, (set, clause)) in [("", "    SELECT DATAF ASSIGN TO EXTERNAL MYFILE."), ("$SET ASSIGN\"EXTERNAL\"", "    SELECT DATAF ASSIGN TO MYFILE.")].into_iter().enumerate() {
        let dir = folder(&format!("only-assigned-9-external{i}"));
        let source = writes(set, clause, &["DATAF"], "COBDATA", &dir.display().to_string());
        assert_eq!(files(lowered_at(&source, "MF:VC-9.0", &[]), &dir), [("MYFILE".to_string(), "AB  ".to_string())], "{set} {clause}");
    }
    // RAD-130: the other releases which refuse UFI027 keep the message of today.
    for (i, syntax) in ["MF:VC-3.0", "MF:VC-5.0", "MF:VC-7.0", "MF:VC-8.0", "MF:VC-10.0", "MF:VC-12.0", "MF"].into_iter().enumerate() {
        let dir = folder(&format!("only-assigned-old{i}"));
        let source = writes("", "    SELECT DATAF ASSIGN TO MYFILE.", &["DATAF"], "dd_MYFILE", &dir.join("made").display().to_string());
        refused(lowered_at(&source, syntax, &[]), &[&old("MYFILE"), "(UFI027 unspecified.files.assigned-word-only, unknown: "]);
    }
}
