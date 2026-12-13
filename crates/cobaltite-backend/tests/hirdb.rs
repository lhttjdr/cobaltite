//! What the preprocessor of HiRDB brings.

use cobaltite_api::*;
use cobaltite_backend::CobaltiteBackend;

fn analysed(name: &str, program: &str, sql: SqlPrecompiler, dialect: Dialect) -> Semantics {
    let file = std::env::temp_dir().join(format!("cobaltite-hirdb-{name}-{}.cbl", std::process::id()));
    std::fs::write(&file, program).unwrap();
    let b = CobaltiteBackend::new();
    let settings = ParserSettings { preprocessing: true, sql, ..Default::default() };
    let r = b.parse(&ParseRequest { path: file.to_string_lossy().into_owned(), settings }).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(r.valid_input && r.messages.is_empty(), "{:?}", r.messages);
    b.semantics(r.parse_id, &ParserSettings { dialect, ..Default::default() }).unwrap()
}

fn sizes(s: &Semantics) -> Vec<(&str, Option<u64>)> {
    s.layouts[0].rows.iter().filter(|r| r.depth == 0).map(|r| (r.name.as_str(), r.size.map(|n| n as u64))).collect()
}

const PROGRAM: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. HI.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY SQLDA REPLACING 256 BY 2.
           COPY SQLCSNA REPLACING 256 BY 2
               ==OCCURS 1 == BY ==OCCURS 3 ==.
       PROCEDURE DIVISION.
       MAIN-PARA.
           COMPUTE USQLDABC = 48.
           COMPUTE USQLDATA(1) = FUNCTION ADDR(USQLCSNC(3)).
           EXEC SQL
               EXECUTE ST1 USING DESCRIPTOR :USQLDA
           END-EXEC.
           IF SQLCODE OF SQLCA < 0 OR SQLWARNF OF SQLEXT = 'W'
               DISPLAY SQLERRMC SQLERRD(3).
           GOBACK.
";

/// There is no COPY or INCLUDE for the SQLCA.
#[test]
fn names_and_descriptor_areas() {
    let s = analysed("a", PROGRAM, SqlPrecompiler::HiRdb, Dialect::Hitachi);
    assert!(s.messages.is_empty(), "{:?}", s.messages);
    // 16 bytes and 16 a variable; 32, 2 a variable and 64 a character set.
    assert_eq!(sizes(&s), [("USQLDA", Some(48)), ("USQLCSNA", Some(228))]);
    let about: Vec<_> = s.uses.iter().filter_map(|u| u.built_in.as_deref()).collect();
    assert!(about.contains(&"HiRDB") && about.contains(&"HiRDB: PIC S9(9) COMP"), "{about:?}");

    let bits64 = PROGRAM.replace("COPY SQLDA", "COPY SQLDA64").replace("COPY SQLCSNA", "COPY SQLCSNA64");
    let s = analysed("b", &bits64, SqlPrecompiler::HiRdb, Dialect::Hitachi64);
    assert!(s.messages.is_empty(), "{:?}", s.messages);
    assert_eq!(sizes(&s), [("USQLDA", Some(72)), ("USQLCSNA", Some(232))]);
}

#[test]
fn an_sqlca_of_its_own_comes_first() {
    let copies = PROGRAM.replace("           COPY SQLDA ", "           EXEC SQL INCLUDE SQLCA END-EXEC.\n           COPY SQLDA ");
    let s = analysed("c", &copies, SqlPrecompiler::HiRdb, Dialect::Hitachi);
    assert!(s.messages.is_empty() && s.uses.iter().all(|u| u.built_in.is_none()), "{:?}", s.messages);
    assert_eq!(sizes(&s)[0], ("SQLCA", Some(336)));
}

#[test]
fn only_for_hirdb_and_programs_with_sql() {
    let plain = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. HI.
       PROCEDURE DIVISION.
       MAIN-PARA.
           EXEC SQL COMMIT END-EXEC.
           DISPLAY SQLCODE.
           GOBACK.
";
    let without = plain.replace("           EXEC SQL COMMIT END-EXEC.\n", "");
    let count = |name, text: &str, sql| analysed(name, text, sql, Dialect::Hitachi).messages.len();
    assert_eq!(count("d", plain, SqlPrecompiler::HiRdb), 0);
    assert_eq!(count("e", plain, SqlPrecompiler::None), 1);
    assert_eq!(count("f", &without, SqlPrecompiler::HiRdb), 1);
}

/// The names which are known are those of the copybook, as it describes them.
#[test]
fn names_are_those_of_the_copybook() {
    let text = include_str!("../../cobaltite-copybooks/builtin/hirdb/SQLCA.cpy");
    let mut n = 0;
    for line in text.lines().filter(|l| !l.contains("*>") && !l.contains("FILLER")) {
        let line = line.trim().trim_end_matches('.').split_once(' ').unwrap().1;
        let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
        let picture = if rest.contains("PIC") { rest.trim() } else { "" };
        assert_eq!(cobaltite_semantics::hirdb::description(name), Some(picture), "{name}");
        n += 1;
    }
    assert_eq!(n, 31);
}
