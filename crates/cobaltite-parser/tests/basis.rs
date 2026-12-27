//! [MF] The BASIS mechanism (T0484, docs/using/input/README.md#the-basis-mechanism): the edit control file, whose first
//! line BASIS names the subject program, which its INSERT and DELETE statements edit by the sequence numbers of its
//! lines (HRLHLHCOMP0C to 0F of Enterprise Developer 2.1 to 11.0; VXx5lDb2L5_aJr7hhpO9UQ, vTyNVv4vLDFqVfCDM8LkGA,
//! XgQvFVBOD_q4sctJW7NFmA and Eyib1hIrzBjB2zK04Q40MQ of Visual COBOL 12.0; HRLHLHCPRO01U979), and the points of
//! behaviour no manual settles which it meets (USR003 to USR010, UDI069), each at its place, at the default level
//! and at another.

use std::path::{Path, PathBuf};

use cobaltite_parser::{CobolParser, Dialect, Directives, ParseResults, ParserConfig, SourceFormat};
use cobaltite_rules::unspecified::Policy;

/// The subject program: numbered lines, a COPY statement among them.
const SUBJECT: &str = "\
000100 IDENTIFICATION DIVISION.
000200 PROGRAM-ID. SUBJ.
000300 DATA DIVISION.
000400 WORKING-STORAGE SECTION.
000500 01 OLD-ITEM PIC X.
000600 01 KEPT-ITEM PIC X.
000700 COPY CB1.
000800 PROCEDURE DIVISION.
000900     DISPLAY \"OLD\".
001000     STOP RUN.
";

/// A folder of its own with the subject program, `SUBJ.cbl` and `SUBJ` (the file of the text-name), and the
/// copybook `CB1.cpy`.
fn folder(name: &str) -> PathBuf {
    // Short, as the BASIS statement with the path ends in column 72; `name` tells who made it.
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("b{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SUBJ.cbl"), SUBJECT).unwrap();
    std::fs::write(dir.join("SUBJ"), SUBJECT).unwrap();
    std::fs::write(dir.join("test"), name).unwrap();
    std::fs::write(dir.join("CB1.cpy"), "       01 COPIED-ITEM PIC X.\n").unwrap();
    dir
}

/// Micro Focus at `version` (`MF` for the latest) with these directives from outside the source and `--unspecified`.
fn dialect(version: &str, outside: &[&str], unspecified: &[&str]) -> Dialect {
    let directives = Directives { outside: outside.iter().map(|l| l.to_string()).collect(), ..Default::default() };
    let mut policy = Policy::default();
    for u in unspecified {
        policy.take(u).unwrap();
    }
    Dialect::from_name(version).unwrap().with_outside(&directives).unwrap().with_unspecified(&policy)
}

/// Parses `text` as the file `EDIT.cbl` of `dir`, preprocessed, in strict mode of `dialect`.
fn parse_in(dir: &Path, text: &str, dialect: Dialect) -> ParseResults {
    let file = dir.join("EDIT.cbl");
    std::fs::write(&file, text).unwrap();
    let config = ParserConfig {
        preprocessing: true,
        copybook_paths: vec![dir.to_path_buf()],
        working_folder: Some(dir.to_path_buf()),
        strict: Some(dialect),
        dialect: Some(dialect),
        ..Default::default()
    };
    CobolParser::new(config).unwrap().parse_file(&file).unwrap()
}

fn text(r: &ParseResults) -> String {
    r.tree.as_ref().map(|t| t.all_text()).unwrap_or_default()
}

fn errors(r: &ParseResults) -> Vec<String> {
    r.errors.iter().map(|e| e.text.clone()).collect()
}

/// The edit was refused or wrong: one error which contains all of `parts`, and nothing of either file compiled.
fn assert_refused(r: &ParseResults, parts: &[&str]) {
    let errors = errors(r);
    assert!(!r.valid && errors.len() == 1 && parts.iter().all(|p| errors[0].contains(p)), "{parts:?}: {errors:?}");
    let text = text(r);
    assert!(!text.contains("PROGRAM-ID") && !text.contains("KEPT-ITEM"), "{text}");
}

/// The control file of the example: BASIS names `subject`, INSERT adds AUTHOR after line 000200, DELETE puts NEW-ITEM in
/// place of 000500 and DISPLAY "NEW" in place of 000900.
fn control(subject: &str) -> String {
    format!(
        "       BASIS {subject}\n\
         000150 INSERT 000200\n\
         \x20      AUTHOR. ME.\n\
         \x20      DELETE 000500\n\
         \x20      01 NEW-ITEM PIC X.\n\
         000170 DELETE 000900\n\
         \x20          DISPLAY \"NEW\".\n"
    )
}

/// The edited program, as the pages describe it (HRLHLHCOMP0C to 0F): the subject program less the lines which DELETE
/// omits, with the lines after INSERT after the line it names and those after DELETE in place of the last line omitted;
/// COPY acts on the result; each line keeps its file and its line.
fn assert_edited(r: &ParseResults) {
    assert!(r.valid && r.errors.is_empty(), "{:?}", errors(r));
    let text = text(r);
    for kept in ["SUBJ.", "AUTHOR", "NEW-ITEM", "KEPT-ITEM", "COPIED-ITEM", "\"NEW\"", "STOP RUN"] {
        assert!(text.contains(kept), "{kept}: {text}");
    }
    for omitted in ["OLD-ITEM", "\"OLD\"", "BASIS", "INSERT", "DELETE"] {
        assert!(!text.contains(omitted), "{omitted}: {text}");
    }
    let order: Vec<usize> = ["PROGRAM-ID", "AUTHOR", "NEW-ITEM", "KEPT-ITEM", "\"NEW\"", "STOP"].iter().map(|w| text.find(w).unwrap()).collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}: {text}");
    let tokens = r.tree.as_ref().unwrap().tokens();
    let at = |word: &str| {
        let t = tokens.iter().find(|t| t.text() == word).unwrap_or_else(|| panic!("{word}"));
        (Path::new(t.start().resource_name().unwrap_or_default()).file_name().unwrap().to_string_lossy().into_owned(), t.start().linenumber)
    };
    // SUBJ.cbl, or SUBJ, the file of the text-name.
    let (file, line) = at("KEPT-ITEM");
    assert!(file.starts_with("SUBJ") && line == 6, "{file}:{line}");
    assert_eq!(at("NEW-ITEM"), ("EDIT.cbl".to_string(), 5));
    assert_eq!(at("AUTHOR"), ("EDIT.cbl".to_string(), 3));
}

/// BASIS with a literal which names the file with its folder, INSERT and DELETE in areas A and B, with and without a
/// sequence number in columns 1 to 6 (HRLHLHCOMP0D, 0E, 0F; vTyNVv4vLDFqVfCDM8LkGA of Visual COBOL 12.0), from 5.0 on
/// with PREPROCESS(BASIS) (VXx5lDb2L5_aJr7hhpO9UQ): edited, no warning.
#[test]
fn edit_control_file_inserts_and_deletes_vxx5ldb2l5() {
    let dir = folder("edit");
    let subject = format!("\"{}\"", dir.join("SUBJ.cbl").display());
    for version in ["MF", "MF:VC-5.0", "MF:VC-12.0"] {
        for outside in ["P(BASIS) ENDP", "PREPROCESS(BASIS)"] {
            let r = parse_in(&dir, &control(&subject), dialect(version, &[outside], &[]));
            assert_edited(&r);
            assert!(r.preprocessing_problems.is_empty(), "{version}: {:?}", r.preprocessing_problems);
        }
    }
    // Only BASIS: the subject program as it is, with no need of numbers.
    let r = parse_in(&dir, &format!("       BASIS {subject}\n"), dialect("MF", &["P(BASIS) ENDP"], &[]));
    assert!(r.valid && text(&r).contains("OLD-ITEM") && text(&r).contains("\"OLD\""), "{:?}", errors(&r));
    // A DELETE in area B which no valid subject-sequence follows is a COBOL DELETE (HRLHLHCOMP0C).
    let cobol = format!("       BASIS {subject}\n       DELETE 000900\n           DELETE MYFILE RECORD.\n");
    let r = parse_in(&dir, &cobol, dialect("MF", &["P(BASIS) ENDP"], &[]));
    assert!(r.valid && text(&r).contains("DELETE MYFILE RECORD") && !text(&r).contains("\"OLD\""), "{:?}: {}", errors(&r), text(&r));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Without PREPROCESS(BASIS) from outside the source the file is no edit control file: from 5.0 on its BASIS is not
/// taken, and the preprocessing says why (VXx5lDb2L5_aJr7hhpO9UQ); before 5.0, where no page names the directive
/// (UDI069), refused with the code by default, and with `unguaranteed` the same as at 5.0. A BASIS which is not the first
/// line under the directive is not taken either (HRLHLHCOMP0D).
#[test]
fn basis_without_the_directive_vxx5ldb2l5_udi069() {
    let dir = folder("without");
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       BASIS SUBJ\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let problems = |d: Dialect| parse_in(&dir, program, d).preprocessing_problems;
    let p = problems(dialect("MF", &[], &[]));
    assert!(p.len() == 1 && p[0].contains("BASIS SUBJ, as the BASIS mechanism needs PREPROCESS(BASIS)") && !p[0].contains("UDI069"), "{p:?}");
    let p = problems(dialect("MF:VC-4.0", &[], &[]));
    assert!(p.len() == 1 && p[0].contains("at MFLEVEL 19, before 5.0 (UDI069 unspecified.directives.basis-before-5"), "{p:?}");
    let p = problems(dialect("MF:VC-4.0", &[], &["UDI069=unguaranteed"]));
    assert!(p.len() == 1 && p[0].contains("needs PREPROCESS(BASIS)") && p[0].contains("UDI069 unspecified.directives.basis-before-5") && p[0].contains("as-5.0 is used"), "{p:?}");
    // Under the directive (USR010 accepted, as the first line is no BASIS): BASIS on the third line.
    let p = problems(dialect("MF", &["P(BASIS) ENDP"], &["USR010=unguaranteed"]));
    assert!(p.iter().any(|p| p.contains("statements of the edit control file")), "{p:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Before 5.0 (MFLEVEL below 20) PREPROCESS(BASIS) is the point UDI069: refused by default, before anything is read;
/// with `unguaranteed` the edit is made as at 5.0, with the warning of the point.
#[test]
fn basis_before_5_is_a_point_udi069() {
    let dir = folder("level");
    let subject = format!("\"{}\"", dir.join("SUBJ.cbl").display());
    for version in ["MF:VC-4.0", "MF:VC-2.3-U2", "MF:VC-2.1", "MF:SX-4.0-SP2"] {
        let r = parse_in(&dir, &control(&subject), dialect(version, &["P(BASIS) ENDP"], &[]));
        assert_refused(&r, &["not supported: the BASIS mechanism with PREPROCESS(BASIS) at MFLEVEL", "(UDI069 unspecified.directives.basis-before-5"]);
        let r = parse_in(&dir, &control(&subject), dialect(version, &["P(BASIS) ENDP"], &["UDI069=unguaranteed"]));
        assert_edited(&r);
        assert!(r.preprocessing_problems.len() == 1 && r.preprocessing_problems[0].contains("UDI069 unspecified.directives.basis-before-5"), "{:?}", r.preprocessing_problems);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The file of a text-name (USR004) and of a literal without a folder (USR003): refused by default, nothing read; with
/// `unguaranteed` the name in upper case, without an extension, and the literal, in the working folder (HRLHLHCOMP0D).
#[test]
fn file_of_a_text_name_or_relative_literal_usr003_usr004_hrlhlhcomp0d() {
    let dir = folder("names");
    let mf = |unspecified: &[&str]| dialect("MF", &["P(BASIS) ENDP"], unspecified);
    let r = parse_in(&dir, &control("subj"), mf(&[]));
    assert_refused(&r, &["not supported: BASIS subj, a text-name, whose file is SUBJ", "(USR004 unspecified.source.basis-text-name"]);
    let r = parse_in(&dir, &control("subj"), mf(&["USR004=unguaranteed"]));
    assert_edited(&r);
    assert!(r.preprocessing_problems.len() == 1 && r.preprocessing_problems[0].contains("USR004 unspecified.source.basis-text-name"), "{:?}", r.preprocessing_problems);
    let r = parse_in(&dir, &control("\"SUBJ.cbl\""), mf(&[]));
    assert_refused(&r, &["not supported: BASIS \"SUBJ.cbl\", a file name without a folder", "(USR003 unspecified.source.basis-relative-literal"]);
    let r = parse_in(&dir, &control("\"SUBJ.cbl\""), mf(&["USR003=unguaranteed"]));
    assert_edited(&r);
    assert!(r.preprocessing_problems.len() == 1 && r.preprocessing_problems[0].contains("USR003 "), "{:?}", r.preprocessing_problems);
    // A file which is not there.
    let r = parse_in(&dir, &control("\"NOT-THERE.cbl\""), mf(&["USR003=unguaranteed"]));
    assert_refused(&r, &["the subject program of BASIS", "NOT-THERE.cbl"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A number which no line of the subject program has (USR005): refused by default; with `unguaranteed` the lines go
/// after the last line with a lower number (XgQvFVBOD_q4sctJW7NFmA, Eyib1hIrzBjB2zK04Q40MQ).
#[test]
fn number_not_in_the_subject_usr005_eyib1hirzbjb2zk04q40mq() {
    let dir = folder("missing");
    let subject = format!("\"{}\"", dir.join("SUBJ.cbl").display());
    let edit = format!("       BASIS {subject}\n       INSERT 000250\n       AUTHOR. ME.\n       DELETE 000500-000550, 000560\n       01 NEW-ITEM PIC X.\n");
    let r = parse_in(&dir, &edit, dialect("MF", &["P(BASIS) ENDP"], &[]));
    assert_refused(&r, &["not supported: INSERT 000250, whose number 000250 no line of the subject program has", "(USR005 "]);
    let r = parse_in(&dir, &edit, dialect("MF", &["P(BASIS) ENDP"], &["USR005=unguaranteed"]));
    assert!(r.valid, "{:?}", errors(&r));
    let text = text(&r);
    assert!(text.find("SUBJ.").unwrap() < text.find("AUTHOR").unwrap() && text.find("AUTHOR").unwrap() < text.find("DATA").unwrap(), "{text}");
    assert!(!text.contains("OLD-ITEM") && text.find("NEW-ITEM").unwrap() < text.find("KEPT-ITEM").unwrap(), "{text}");
    assert!(r.preprocessing_problems.len() == 1 && r.preprocessing_problems[0].contains("USR005 "), "{:?}", r.preprocessing_problems);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A subject program, edited by INSERT or DELETE, whose sequence field is not numeric and ascending, which the pages
/// require (HRLHLHCOMP0C, HRLHLHCPRO01U979): the point USR006, which no level accepts.
#[test]
fn subject_out_of_order_usr006_hrlhlhcpro01u979() {
    let dir = folder("order");
    std::fs::write(dir.join("BAD.cbl"), SUBJECT.replace("000600 01 KEPT", "000450 01 KEPT")).unwrap();
    std::fs::write(dir.join("BLANK.cbl"), SUBJECT.replace("000600 01 KEPT", "       01 KEPT")).unwrap();
    for file in ["BAD.cbl", "BLANK.cbl"] {
        let subject = format!("\"{}\"", dir.join(file).display());
        for level in [&[][..], &["USR006=unguaranteed"], &["USR006=measured"]] {
            let r = parse_in(&dir, &control(&subject), dialect("MF", &["P(BASIS) ENDP"], level));
            assert_refused(&r, &["the subject program, whose line has", "(USR006 unspecified.source.basis-subject-out-of-order"]);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Lines between BASIS and the first INSERT or DELETE (USR007): refused by default; with `unguaranteed` before the
/// first line of the subject program.
#[test]
fn lines_before_the_first_edit_usr007() {
    let dir = folder("before");
    let subject = format!("\"{}\"", dir.join("SUBJ.cbl").display());
    let edit = format!("       BASIS {subject}\n      * A COMMENT FIRST\n       DELETE 000900\n           DISPLAY \"NEW\".\n");
    let r = parse_in(&dir, &edit, dialect("MF", &["P(BASIS) ENDP"], &[]));
    assert_refused(&r, &["not supported: lines between BASIS and the first INSERT or DELETE", "(USR007 "]);
    let r = parse_in(&dir, &edit, dialect("MF", &["P(BASIS) ENDP"], &["USR007=unguaranteed"]));
    assert!(r.valid && text(&r).find("A COMMENT FIRST").unwrap() < text(&r).find("IDENTIFICATION").unwrap(), "{:?}", errors(&r));
    assert!(r.preprocessing_problems.len() == 1 && r.preprocessing_problems[0].contains("USR007 "), "{:?}", r.preprocessing_problems);
    let _ = std::fs::remove_dir_all(&dir);
}

/// PREPROCESS(BASIS) with another preprocessor (USR008): refused by default; with `unguaranteed` the edit first.
#[test]
fn basis_with_another_preprocessor_usr008() {
    let dir = folder("other");
    let subject = format!("\"{}\"", dir.join("SUBJ.cbl").display());
    let outside = ["P(BASIS) ENDP", "P(PREXML) ENDP"];
    let r = parse_in(&dir, &control(&subject), dialect("MF", &outside, &[]));
    assert_refused(&r, &["not supported: PREPROCESS(BASIS) with the preprocessor PREXML", "(USR008 "]);
    let r = parse_in(&dir, &control(&subject), dialect("MF", &outside, &["USR008=unguaranteed"]));
    assert_edited(&r);
    assert!(r.preprocessing_problems.len() == 1 && r.preprocessing_problems[0].contains("USR008 "), "{:?}", r.preprocessing_problems);
    // DIALECT"MF" does not have PREPROCESS (HRCDRHCDIR56) in its list (HRCDRHCDIRB7): it ends neither of the two.
    let r = parse_in(&dir, &control(&subject), dialect("MF", &["P(BASIS) ENDP", "P(PREXML) ENDP", "DIALECT\"MF\""], &[]));
    assert_refused(&r, &["not supported: PREPROCESS(BASIS) with the preprocessor PREXML", "(USR008 "]);
    // COPYEXT for the copybook of the subject: DIALECT"MF" sets "cbl,CPY,", which finds a .cpy only on Windows (HRCDRHCDIR27).
    let r = parse_in(&dir, &control(&subject), dialect("MF", &["P(BASIS) ENDP DIALECT\"MF\" COPYEXT\"cpy\""], &[]));
    assert_edited(&r);
    assert!(r.preprocessing_problems.is_empty(), "{:?}", r.preprocessing_problems);
    // NOPREPROCESS ends the other one.
    let r = parse_in(&dir, &control(&subject), dialect("MF", &["P(PREXML) ENDP NOPREPROCESS P(BASIS) ENDP"], &[]));
    assert_edited(&r);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Numbers of INSERT and DELETE not in ascending order, within one DELETE or across the file: COBCH0019
/// (puk1742953141611; HRERRHSERR0Y), whose severity no page gives (USR009), so nothing is compiled at any level.
#[test]
fn sequence_error_cobch0019_usr009() {
    let dir = folder("sequence");
    let subject = format!("\"{}\"", dir.join("SUBJ.cbl").display());
    let within = format!("       BASIS {subject}\n       DELETE 000600-000500\n       01 NEW-ITEM PIC X.\n");
    let across = format!("       BASIS {subject}\n       INSERT 000600\n       01 NEW-ITEM PIC X.\n       DELETE 000500\n       01 OTHER PIC X.\n");
    for (edit, statement) in [(within, "DELETE 000600-000500"), (across, "DELETE 000500")] {
        for level in [&[][..], &["USR009=unguaranteed"]] {
            let r = parse_in(&dir, &edit, dialect("MF", &["P(BASIS) ENDP"], level));
            assert_refused(&r, &[&format!("COBCH0019 BASIS line number sequencing error (puk1742953141611 of the Visual COBOL 12.0 messages; HRERRHSERR0Y of 11.0): {statement}"), "(USR009 "]);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A source compiled with PREPROCESS(BASIS) whose first line is no BASIS statement (USR010): refused by default;
/// with `unguaranteed` compiled as it is.
#[test]
fn source_without_basis_statement_usr010() {
    let dir = folder("plain");
    let r = parse_in(&dir, SUBJECT, dialect("MF", &["P(BASIS) ENDP"], &[]));
    assert_refused(&r, &["not supported: a source compiled with PREPROCESS(BASIS) whose first line is no BASIS statement", "(USR010 "]);
    let r = parse_in(&dir, SUBJECT, dialect("MF", &["P(BASIS) ENDP"], &["USR010=unguaranteed"]));
    assert!(r.valid && text(&r).contains("OLD-ITEM"), "{:?}", errors(&r));
    assert!(r.preprocessing_problems.len() == 1 && r.preprocessing_problems[0].contains("USR010 "), "{:?}", r.preprocessing_problems);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the pages require of the statements, each an error at its line which leaves nothing compiled: upper case and
/// fixed format (HRLHLHCOMP0C; VXx5lDb2L5_aJr7hhpO9UQ), BASIS only as the first line, one statement, its literal in
/// quotation marks, not apostrophes, which the manual has as another character (HRLHLHCLANU002, HRLHLHCLANU014F001),
/// its text-name a user-defined word (HRLHLHCOMP0D; vTyNVv4vLDFqVfCDM8LkGA), DELETE's numbers of 6
/// digits with commas (HRLHLHCOMP0E; XgQvFVBOD_q4sctJW7NFmA), INSERT's a positive integer, followed by a line of COBOL
/// (HRLHLHCOMP0F; Eyib1hIrzBjB2zK04Q40MQ).
#[test]
fn errors_of_the_statements_hrlhlhcomp0c_0d_0e_0f() {
    let dir = folder("errors");
    let path = dir.join("SUBJ.cbl").display().to_string();
    let mf = dialect("MF", &["P(BASIS) ENDP"], &[]);
    let cases: &[(String, &str)] = &[
        (format!("       basis \"{path}\"\n"), "the BASIS statement must be in upper case (HRLHLHCOMP0C"),
        (format!("       BASIS \"{path}\"\n       insert 000200\n       AUTHOR. ME.\n"), "the INSERT statement must be in upper case (HRLHLHCOMP0C"),
        (format!("       BASIS \"{path}\"\n           delete 000500\n       01 X PIC X.\n"), "the DELETE statement must be in upper case (HRLHLHCOMP0C"),
        (format!("       BASIS \"{path}\"\n       BASIS \"{path}\"\n"), "BASIS is the first line of the edit control file, and only that (HRLHLHCOMP0D"),
        // Without its extension the path leaves room for MORE before column 73.
        (format!("       BASIS \"{}\" MORE\n", dir.join("SUBJ").display()), "the BASIS statement has MORE after its file"),
        (format!("       BASIS '{path}'\n"), "in apostrophes, where the page has it \"enclosed in quotation marks\" (HRLHLHCOMP0D"),
        (format!("       BASIS '{path}'\n"), "as two characters, delimiting nonnumeric literals by \"quotation marks or apostrophes\" (HRLHLHCLANU002, HRLHLHCLANU014F001)"),
        (format!("       BASIS \"{path}\n"), "no closing quotation mark"),
        ("       BASIS\n".to_string(), "the BASIS statement names no subject program (HRLHLHCOMP0D"),
        ("       BASIS -SUBJ\n".to_string(), "does not conform to the rules for user-defined words (HRLHLHCOMP0D"),
        (format!("       BASIS \"{path}\"\n       DELETE 500\n       01 X PIC X.\n"), "DELETE with 500, which is not a positive integer of 6 digits (HRLHLHCOMP0E"),
        (format!("       BASIS \"{path}\"\n       DELETE 000500 000600\n"), "where the comma between subject-sequences is mandatory (HRLHLHCOMP0E"),
        (format!("       BASIS \"{path}\"\n       INSERT 0\n       AUTHOR. ME.\n"), "INSERT is followed by 0, where it takes a positive integer (HRLHLHCOMP0F"),
        (format!("       BASIS \"{path}\"\n       INSERT 000200\n       DELETE 000500\n       01 X PIC X.\n"), "INSERT 200 is not followed by a line of COBOL, where at least one must immediately follow it (HRLHLHCOMP0F"),
    ];
    for (edit, error) in cases {
        let r = parse_in(&dir, edit, mf);
        assert_refused(&r, &[error]);
    }
    // Fixed format only.
    for format in ["SOURCEFORMAT\"FREE\"", "SOURCEFORMAT\"VARIABLE\""] {
        let r = parse_in(&dir, &control(&format!("\"{path}\"")), dialect("MF", &["P(BASIS) ENDP", format], &[]));
        assert_refused(&r, &["the BASIS mechanism (PREPROCESS(BASIS)) is valid for fixed-format source only"]);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The format of the project counts where the directives from outside the source set none: in FREE the mechanism is
/// refused (HRLHLHCOMP0C).
#[test]
fn format_of_the_project_counts_too_hrlhlhcomp0c() {
    let dir = folder("project-format");
    let path = dir.join("SUBJ.cbl").display().to_string();
    let file = dir.join("EDIT.cbl");
    std::fs::write(&file, control(&format!("\"{path}\""))).unwrap();
    let mf = dialect("MF", &["P(BASIS) ENDP"], &[]);
    let config = ParserConfig { format: SourceFormat::FREE, preprocessing: true, copybook_paths: vec![dir.clone()], dialect: Some(mf), ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_file(&file).unwrap();
    assert_refused(&r, &["valid for fixed-format source only", "FREE"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Columns are bytes of the source in fixed format, as Micro Focus counts them (`column_rule` of cobaltite-cobol;
/// HRCDRHCDIRCH, HRLHLHINTR01U999), also for the statements of the mechanism (columns 1 to 6, 66 and 72 of
/// HRLHLHCOMP0D, 0E, 0F): in Shift_JIS a sequence number of three double-byte characters fills columns 1 to 6, and the
/// ABC after it which characters would put in columns 70 to 72 is in the identification area, columns 73 to 75, on the
/// BASIS line and on a DELETE line. The double-byte text of a line of COBOL after DELETE is compiled.
#[test]
fn statement_columns_are_bytes_of_shift_jis_hrlhlhcomp0d() {
    const SEQ: &[u8] = b"\x82\x50\x82\x51\x82\x52"; // １２３
    let dir = folder("sjis");
    let basis = format!(" BASIS \"{}\"", dir.join("SUBJ.cbl").display());
    let mut text = Vec::new();
    for statement in [basis.as_str(), " DELETE 000500"] {
        let pad = 72 - SEQ.len() - statement.len();
        text.extend_from_slice(SEQ);
        text.extend_from_slice(statement.as_bytes());
        text.extend(vec![b' '; pad]);
        text.extend_from_slice(b"ABC\n");
    }
    text.extend_from_slice(b"       01 NEW-ITEM PIC X(4) VALUE \"\x8a\xbf\x8e\x9a\".\n"); // 漢字
    let file = dir.join("EDIT.cbl");
    std::fs::write(&file, &text).unwrap();
    let mf = dialect("MF", &["P(BASIS) ENDP"], &[]);
    let config = ParserConfig {
        preprocessing: true,
        copybook_paths: vec![dir.clone()],
        working_folder: Some(dir.clone()),
        strict: Some(mf),
        dialect: Some(mf),
        ..Default::default()
    };
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let r = CobolParser::new(config).unwrap().parse_file(&file);
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    let r = r.unwrap();
    assert!(r.valid && r.errors.is_empty(), "{:?}", errors(&r));
    let text = self::text(&r);
    for kept in ["NEW-ITEM", "\"漢字\"", "KEPT-ITEM", "STOP RUN"] {
        assert!(text.contains(kept), "{kept}: {text}");
    }
    assert!(!text.contains("OLD-ITEM") && !text.contains("ABC"), "{text}");
}
