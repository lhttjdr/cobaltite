//! ORGANIZATION BINARY SEQUENTIAL and RECORD DELIMITER of Micro Focus by version, and with the other clauses of a sequential file. The programs
//! which run in all ways are in file_cases.txt of cobaltite-cli.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

const RECORDS: &str = "ab  c   ";
const LINES: &str = "ab\nc\n";

/// The programs of `source` (free format) on UNIX under the syntax `syntax`, with the levels of `--unspecified`.
fn lowered(source: &str, syntax: &str, levels: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, dialect: cobaltite_parser::Dialect::from_name("MF"), ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    if !results.valid {
        return Err(results.errors.iter().map(|e| format!("{e:?}")).collect());
    }
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(Platform::Unix);
    rules.syntax = Some(syntax.to_string());
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What the file has after a program wrote the records "ab" and "c" of PIC X(4) to it, or why the program is refused. `clauses` are those of
/// the SELECT behind the name of the file, for which `@` stands, `description` those of the FD, and `set` a line before the program.
fn written(set: &str, clauses: &str, description: &str, syntax: &str, levels: &[&str]) -> Result<String, Vec<String>> {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let number = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = std::env::temp_dir().join(format!("cobaltite-mf-organization-{}-{number}", std::process::id()));
    let clauses = clauses.replace('@', &format!("\"{}\"", file.display()));
    let source = format!(
        "{set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F {clauses}.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F {description}.\n01 R PIC X(4).\nPROCEDURE DIVISION.\n\
         \x20   OPEN OUTPUT F MOVE 'ab' TO R WRITE R MOVE 'c' TO R WRITE R CLOSE F\n    STOP RUN.\n"
    );
    let programs = lowered(&source, syntax, levels)?;
    match run(&programs, &mut Vec::new(), &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => panic!("{text}\n{source}"),
        other => other.map(|_| ()).unwrap(),
    }
    let content = std::fs::read(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    Ok(content.iter().map(|&b| char::from(b)).collect())
}

/// `ORGANIZATION IS BINARY SEQUENTIAL` is as SEQUENTIAL, and with RM"ANSI" as LINE SEQUENTIAL (HRLHLHDRMF01U904; lhdrmf01 of Server Express). It
/// came with language level 2.0 (compatibility-guide-102 of COBOL for UNIX 5.0), which is that of COBOL/2 1.0, so the levels 1 to 3 do not have it
/// (language-reference-81; compatibility-guide-84 and -85).
#[test]
fn binary_sequential_by_version_hrlhlhdrmf01u904() {
    for syntax in ["MF:LEVEL-4", "MF:LEVEL-9", "MF:COBOL-3.2", "MF:OC-4.1", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-5.0", "MF:VC-6.0", "MF"] {
        assert_eq!(written("", "ASSIGN TO @ ORGANIZATION IS BINARY SEQUENTIAL", "", syntax, &[]).unwrap(), RECORDS, "{syntax}");
    }
    for syntax in ["MF:OC-4.1", "MF:SX-4.0-SP2", "MF:VC-2.1", "MF:VC-6.0", "MF"] {
        assert_eq!(written("$SET RM\"ANSI\"", "ASSIGN TO @ ORGANIZATION IS BINARY SEQUENTIAL", "", syntax, &[]).unwrap(), LINES, "{syntax}");
    }
    for syntax in ["MF:LEVEL-1", "MF:LEVEL-2", "MF:LEVEL-3"] {
        let errors = written("", "ASSIGN TO @ ORGANIZATION IS BINARY SEQUENTIAL", "", syntax, &[]).unwrap_err();
        let expected = "not supported: ORGANIZATION BINARY SEQUENTIAL of F, which came with level 4 (language level 2.0: compatibility-guide-102, language-reference-81)";
        assert!(errors.iter().any(|e| e.contains(expected)), "{syntax}: {errors:?}");
    }
    // SEQUENTIAL is there in all of them.
    assert_eq!(written("", "ASSIGN TO @ ORGANIZATION IS SEQUENTIAL", "", "MF:LEVEL-1", &[]).unwrap(), RECORDS);
}

/// With every other clause it does what SEQUENTIAL does, and with RM"ANSI" what LINE SEQUENTIAL does (HRLHLHDRMF01U904): the same file, or the same refusal.
#[test]
fn binary_sequential_with_other_clauses_hrlhlhdrmf01u904() {
    let clauses = [
        ("ASSIGN TO PRINTER @", ""), ("ASSIGN TO LINE ADVANCING FILE @", ""), ("ASSIGN TO DISK @", ""), ("ASSIGN TO KEYBOARD @", ""), ("ASSIGN TO DISPLAY @", ""),
        ("ASSIGN TO @", "RECORD VARYING FROM 1 TO 4"), ("ASSIGN TO @", "RECORDING MODE V"), ("ASSIGN TO @", "RECORDING MODE F"),
        ("ASSIGN TO @ RESERVE 2 AREAS ACCESS MODE SEQUENTIAL", ""), ("ASSIGN TO @ LOCK MODE EXCLUSIVE", ""),
    ];
    for (clause, description) in clauses {
        for syntax in ["MF:SX-2.0", "MF:VC-2.3-U2", "MF"] {
            for (set, as_what) in [("", "SEQUENTIAL"), ("$SET RM\"ANSI\"", "LINE SEQUENTIAL")] {
                let of = |organization: &str| written(set, &format!("{clause} ORGANIZATION {organization}"), description, syntax, &[]);
                let without_name = |e: Vec<String>| e.into_iter().filter(|e| !e.contains("ORGANIZATION")).collect::<Vec<_>>();
                assert_eq!(of("BINARY SEQUENTIAL").map_err(without_name), of(as_what).map_err(without_name), "{syntax} {set} {clause} {description}");
            }
        }
    }
    // A keyed file has no such word (HRLHLHPDF206IMG: only the format of record sequential files).
    for organization in ["BINARY RELATIVE", "BINARY INDEXED RECORD KEY R"] {
        assert!(written("", &format!("ASSIGN TO @ ORGANIZATION {organization}"), "", "MF", &[]).is_err(), "{organization}");
    }
}

/// The records of a file are sorted as those of SEQUENTIAL, whether the work file, the one of USING or that of GIVING has BINARY SEQUENTIAL (HRLHLHDRMF01U904).
#[test]
fn binary_sequential_in_a_sort_hrlhlhdrmf01u904() {
    let base = std::env::temp_dir().join(format!("cobaltite-mf-organization-sort-{}", std::process::id()));
    let [from, to] = ["from", "to"].map(|n| base.with_extension(n));
    for (set, content, sorted) in [("", "c   ab  ", "ab  c   "), ("$SET RM\"ANSI\"", "c\nab\n", "ab\nc\n")] {
        for work in ["", " ORGANIZATION SEQUENTIAL", " ORGANIZATION BINARY SEQUENTIAL"] {
            std::fs::write(&from, content).unwrap();
            let source = format!(
                "{set}\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 \x20   SELECT A ASSIGN TO \"{}\" ORGANIZATION BINARY SEQUENTIAL.\n    SELECT B ASSIGN TO \"{}\" ORGANIZATION BINARY SEQUENTIAL.\n    SELECT W ASSIGN TO \"work\"{work}.\n\
                 DATA DIVISION.\nFILE SECTION.\nFD A.\n01 RA PIC X(4).\nFD B.\n01 RB PIC X(4).\nSD W.\n01 RW PIC X(4).\nPROCEDURE DIVISION.\n\
                 \x20   SORT W ON ASCENDING KEY RW USING A GIVING B\n    STOP RUN.\n",
                from.display(), to.display()
            );
            run(&lowered(&source, "MF", &[]).unwrap(), &mut Vec::new(), &mut Vec::new()).map(|_| ()).unwrap();
            assert_eq!(std::fs::read_to_string(&to).unwrap(), sorted, "{set}{work}");
        }
    }
    for f in [&from, &to] {
        std::fs::remove_file(f).unwrap();
    }
}

/// UFI053: RECORD DELIMITER IS LINE-SEQUENTIAL or BINARY-SEQUENTIAL is documentary up to 3.0 (HRLHLHPDF209 of 2.1 to 3.0, lhpdf209, lrpdf2). From 4.0 on
/// that page has it give the organization, and GUID-C343BC7C only with DIALECT"RM", as GUID-DE0AF376 of 8.0 and 11.0, so it is refused by default where the two differ, for each such file.
#[test]
fn record_delimiter_by_version_ufi053_hrlhlhpdf209_guid_de0af376() {
    let clause = "ASSIGN TO @ ORGANIZATION SEQUENTIAL RECORD DELIMITER IS LINE-SEQUENTIAL";
    for syntax in ["MF:LEVEL-1", "MF:COBOL-3.2", "MF:OC-4.1", "MF:SX-4.0-SP2", "MF:NE-5.1", "MF:VC-2.1", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-3.0"] {
        assert_eq!(written("", clause, "", syntax, &[]).unwrap(), RECORDS, "{syntax}");
    }
    for syntax in ["MF:VC-4.0", "MF:LEVEL-19", "MF:VC-5.0", "MF:VC-11.0", "MF:VC-12.0", "MF"] {
        for levels in [&[][..], &["UFI053=measured"][..]] {
            let errors = written("", clause, "", syntax, levels).unwrap_err();
            let expected = ["not supported: RECORD DELIMITER IS LINE-SEQUENTIAL of F, by which", "(HRLHLHPDF209)", "only with DIALECT\"RM\" (GUID-C343BC7C)", "(UFI053 unspecified.files.record-delimiter-organization, unknown:", "accepts it with unguaranteed"];
            assert!(errors.iter().any(|e| expected.iter().all(|x| e.contains(x))), "{syntax}: {errors:?}");
        }
        assert_eq!(written("", clause, "", syntax, &["UFI053=unguaranteed"]).unwrap(), RECORDS, "{syntax}");
    }
    let two = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
        \x20   SELECT F1 ASSIGN TO \"a\" RECORD DELIMITER IS LINE-SEQUENTIAL.\n    SELECT F2 ASSIGN TO \"b\" RECORD DELIMITER IS LINE-SEQUENTIAL.\n\
        DATA DIVISION.\nFILE SECTION.\nFD F1.\n01 R1 PIC X.\nFD F2.\n01 R2 PIC X.\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    let errors = lowered(two, "MF", &[]).map(|_| ()).unwrap_err();
    assert!(["F1", "F2"].iter().all(|f| errors.iter().any(|e| e.contains(&format!("RECORD DELIMITER IS LINE-SEQUENTIAL of {f}, ")))), "{errors:?}");
}

/// The clause is of sequential files, so it does nothing for a relative, an indexed or a sort file, in each version (HRLHLHPDF209).
#[test]
fn record_delimiter_of_other_files_hrlhlhpdf209() {
    for syntax in ["MF:VC-3.0", "MF:VC-4.0", "MF"] {
        for (level, organization) in [("FD", "ORGANIZATION RELATIVE"), ("FD", "ORGANIZATION INDEXED RECORD KEY K"), ("SD", "")] {
            let source = format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 \x20   SELECT F ASSIGN TO \"f\" {organization} RECORD DELIMITER IS LINE-SEQUENTIAL.\n\
                 DATA DIVISION.\nFILE SECTION.\n{level} F.\n01 R.\n 03 K PIC X(4).\nPROCEDURE DIVISION.\n    DISPLAY 'ok' STOP RUN.\n"
            );
            let mut out = Vec::new();
            run(&lowered(&source, syntax, &[]).unwrap_or_else(|e| panic!("{syntax} {level} {organization}: {e:?}")), &mut out, &mut Vec::new()).map(|_| ()).unwrap();
            assert_eq!(out, b"ok\n", "{syntax} {level} {organization}");
        }
    }
}

/// Why a program with DIALECT"RM" is refused, besides for its dialect, with which none runs (sjz1742952238557). `clauses` are those of the SELECT,
/// `description` those of the FD, and `open` is the OPEN statement.
fn refused_with_dialect_rm(clauses: &str, description: &str, open: &str) -> Vec<String> {
    let source = format!(
        "$SET DIALECT\"RM\" SOURCEFORMAT\"FREE\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n\
         \x20   ALPHABET A IS STANDARD-1\n    ALPHABET B IS STANDARD-2.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"f\" {clauses}.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F {description}.\n01 R PIC X(4).\nPROCEDURE DIVISION.\n    {open} CLOSE F\n    STOP RUN.\n"
    );
    let errors = lowered(&source, "MF", &[]).map(|_| ()).unwrap_err();
    let (dialect, others): (Vec<String>, Vec<String>) = errors.into_iter().partition(|e| e.starts_with("not supported: running a program with DIALECT\"RM\", "));
    assert_eq!(dialect.len(), 1, "{others:?}");
    others
}

/// With DIALECT"RM" RECORD DELIMITER tells the organization of a file with ORGANIZATION SEQUENTIAL or none; with another organization, and with another
/// word, it is ignored (GUID-C343BC7C), so UFI053 is not asked. Only a line sequential
/// file is refused for SHARING in its OPEN (HRLHLHPDFA07), which tells what it is.
#[test]
fn record_delimiter_with_dialect_rm_guid_c343bc7c() {
    let is_lines = "F is line sequential, so its OPEN cannot have SHARING (HRLHLHPDFA07)";
    for (clauses, expected) in [
        ("", false),
        ("RECORD DELIMITER IS LINE-SEQUENTIAL", true),
        ("ORGANIZATION SEQUENTIAL RECORD DELIMITER IS LINE-SEQUENTIAL", true),
        ("RECORD DELIMITER IS BINARY-SEQUENTIAL", false),
        ("ORGANIZATION SEQUENTIAL RECORD DELIMITER IS BINARY-SEQUENTIAL", false),
        ("RECORD DELIMITER IS STANDARD-1", false),
        ("ORGANIZATION RECORD SEQUENTIAL RECORD DELIMITER IS LINE-SEQUENTIAL", false),
        ("ORGANIZATION LINE SEQUENTIAL RECORD DELIMITER IS BINARY-SEQUENTIAL", true),
    ] {
        let refused: &[&str] = if expected { &[is_lines] } else { &[] };
        assert_eq!(refused_with_dialect_rm(clauses, "", "OPEN OUTPUT SHARING WITH NO OTHER F"), refused, "{clauses}");
        assert_eq!(refused_with_dialect_rm(clauses, "", "OPEN OUTPUT F"), [""; 0], "{clauses}");
    }
}

/// With DIALECT"RM" CODE-SET can be in the SELECT, and where the FD has it too both have to name the same alphabet (GUID-B364669E).
#[test]
fn code_set_in_the_select_with_dialect_rm_guid_b364669e() {
    assert_eq!(refused_with_dialect_rm("CODE-SET IS A", "", "OPEN OUTPUT F"), [""; 0]);
    assert_eq!(refused_with_dialect_rm("CODE-SET IS A", "CODE-SET IS A", "OPEN OUTPUT F"), [""; 0]);
    let errors = refused_with_dialect_rm("CODE-SET IS A", "CODE-SET IS B", "OPEN OUTPUT F");
    assert!(errors.len() == 1 && errors[0].ends_with("in its FD: they have to name the same alphabet (GUID-B364669E)"), "{errors:?}");
}
