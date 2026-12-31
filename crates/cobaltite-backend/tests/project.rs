//! Opening, indexing and refreshing a project.

use std::path::{Path, PathBuf};

use cobaltite_api::*;
use cobaltite_backend::CobaltiteBackend;
use cobaltite_core::sources::canonical_name;
use cobaltite_project::Workspace;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &[u8])]) -> Folder {
        let root = std::env::temp_dir().join(format!("cobaltite-index-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        // As a project calls it.
        let f = Folder(PathBuf::from(&*canonical_name(&root)));
        for (p, b) in files {
            f.write(p, b);
        }
        f
    }

    fn write(&self, path: &str, bytes: &[u8]) -> String {
        let p = self.path(path);
        std::fs::create_dir_all(Path::new(&p).parent().unwrap()).unwrap();
        std::fs::write(&p, bytes).unwrap();
        p
    }

    fn path(&self, path: &str) -> String {
        path.split('/').fold(self.0.clone(), |p, s| p.join(s)).to_string_lossy().into_owned()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const PAYCALC: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAYCALC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY REC.
       COPY GONE.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 1 TO REC-ID.
           CALL 'Taxes' USING REC-ID.
           CALL REC-NAME.
           EXEC DLI
               STORE LEDGER-ENTRY
               WITH REC-ID
           END-EXEC.
           ENTRY 'PAYALT'.
           GOBACK.
";

const TAXES: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. TAXES.
       PROCEDURE DIVISION.
           MOVE 1 TO NOWHERE.
           GOBACK.
";

const REC: &str = "       01  REC.
           05 REC-ID PIC 9(4).
           05 REC-NAME PIC X(8).
";

const CONFIG: &str = "[project]
sources = [\"src\"]
[copybooks]
paths = [\"copy\", \"not-there\"]
[[override]]
files = \"src/jp/**\"
encoding = \"Shift_JIS\"
[[column]]
title = \"Text\"
xpath = \"//alphanumericLiteral\"
";

fn index(b: &CobaltiteBackend, w: &mut Workspace, files: &[String]) -> usize {
    let mut done = 0;
    let mut entries = Vec::new();
    b.index(
        w.jobs(files),
        &mut |p| {
            done += 1;
            assert_eq!((p.done, p.total), (done, files.len()));
            entries.push(p.entry);
        },
        &CancelFlag::new(),
    );
    entries.into_iter().for_each(|e| w.add(e));
    w.set_between(&b.link(&w.indexed()));
    done
}

fn entry<'a>(w: &'a Workspace, file: &str) -> &'a FileIndex {
    w.index().find(|e| e.row.name == file).unwrap()
}

#[test]
fn calls_between_files() {
    let sub = |length: u32| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SUB.\n       DATA DIVISION.\n       LINKAGE SECTION.\n\
             \x20      01 P PIC X({length}).\n       PROCEDURE DIVISION USING P.\n           DISPLAY P.\n           GOBACK.\n"
        )
    };
    let main = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
         \x20      01 A PIC X(4) VALUE 'A'.\n       PROCEDURE DIVISION.\n           CALL 'SUB' USING A.\n           STOP RUN.\n";
    let f = Folder::new("calls", &[("cobaltite.toml", b""), ("MAIN.CBL", main.as_bytes()), ("SUB.CBL", sub(9).as_bytes())]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let all = w.programs();
    index(&b, &mut w, &all);
    let found = |w: &Workspace| -> Vec<_> {
        entry(w, "MAIN.CBL").between.iter().map(|m| (m.severity, m.line, m.text.clone())).collect()
    };
    assert_eq!(found(&w), [(Severity::Error, Some(7), "SUB uses 9 bytes of P, but A has only 4 bytes".to_string())]);
    assert!(entry(&w, "SUB.CBL").between.is_empty());
    // The other file was corrected, MAIN.CBL itself did not change.
    let stale = w.refresh(&[f.write("SUB.CBL", sub(4).as_bytes())]).unwrap().stale;
    assert_eq!(stale, [f.path("SUB.CBL")]);
    index(&b, &mut w, &stale);
    assert!(found(&w).is_empty());
}

#[test]
fn data_goes_to_programs_in_other_files() {
    let sub = |statement: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SUB.\n       DATA DIVISION.\n       LINKAGE SECTION.\n\
             \x20      01 P PIC X(4).\n       PROCEDURE DIVISION USING P.\n           {statement}\n           GOBACK.\n"
        )
    };
    let main = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
         \x20      01 A PIC X(4) VALUE 'A'.\n       01 Q PIC X(40) VALUE 'DELETE FROM T1'.\n       PROCEDURE DIVISION.\n\
         \x20          CALL 'SUB' USING A.\n           EXEC SQL EXECUTE IMMEDIATE :Q END-EXEC.\n           STOP RUN.\n";
    let f = Folder::new("data", &[("cobaltite.toml", b""), ("MAIN.CBL", main.as_bytes()), ("SUB.CBL", sub("DISPLAY P.").as_bytes())]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let r = b.parse_text(&f.path("MAIN.CBL"), main.to_string(), &ParserSettings::default()).unwrap();
    let ways = || -> Vec<(String, bool, bool, bool)> {
        let flow = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).unwrap().flows.remove(0);
        flow.transfers.iter().map(|t| (flow.stores[t.store].name.clone(), t.reads, t.writes, t.unsure)).collect()
    };
    let table = ("T1".to_string(), false, true, false);
    assert_eq!(ways(), [("SUB".to_string(), true, true, true), table.clone()]);
    let all = w.programs();
    index(&b, &mut w, &all);
    b.link(&w.indexed());
    assert_eq!(ways(), [("SUB".to_string(), false, true, false), table.clone()]);
    let stale = w.refresh(&[f.write("SUB.CBL", sub("MOVE 'B' TO P.").as_bytes())]).unwrap().stale;
    index(&b, &mut w, &stale);
    b.link(&w.indexed());
    assert_eq!(ways(), [("SUB".to_string(), true, false, false), table]);
}

#[test]
fn indexes_and_refreshes() {
    let f = Folder::new(
        "refresh",
        &[
            ("cobaltite.toml", CONFIG.as_bytes()),
            ("src/PAYCALC.CBL", PAYCALC.as_bytes()),
            ("src/TAXES.CBL", TAXES.as_bytes()),
            ("copy/REC.cpy", REC.as_bytes()),
        ],
    );
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    assert_eq!(w.info().missing_folders, ["not-there"]);
    let all = w.programs();
    assert_eq!(index(&b, &mut w, &all), 2);

    let e = entry(&w, "PAYCALC.CBL");
    assert_ne!(e.row.status, FileStatus::Error, "{:?}", e.row.messages);
    // Without those of the copybook.
    assert_eq!(e.lines, PAYCALC.lines().count());
    assert_eq!(e.programs.iter().map(|p| (p.name.as_str(), p.place.line)).collect::<Vec<_>>(), [
        ("PAYCALC", Some(2)),
        ("PAYALT", Some(16))
    ]);
    let calls: Vec<_> = e.calls.iter().map(|c| (c.programs.join(" "), c.text.as_str(), c.place.line)).collect();
    assert_eq!(calls, [("TAXES".into(), "'Taxes'", Some(10)), (String::new(), "REC-NAME", Some(11))]);
    let copies: Vec<_> = e.copies.iter().map(|c| (c.name.as_str(), c.path.clone(), c.place.line)).collect();
    assert_eq!(copies, [("REC", Some(f.path("copy/REC.cpy")), Some(5)), ("GONE", None, Some(6))]);
    let s = &e.skipped[..];
    assert_eq!(s.len(), 1, "{s:?}");
    assert_eq!((s[0].within.as_str(), s[0].words, s[0].lines, s[0].place.line), ("EXEC DLI", 4, 2, Some(13)));
    let skipped: String = PAYCALC.chars().skip(s[0].place.start.unwrap()).collect();
    assert!(skipped.starts_with("STORE LEDGER-ENTRY"));
    let missing: Vec<_> = e.row.messages.iter().map(|m| (m.text.as_str(), m.line)).collect();
    assert_eq!(missing, [("The copybook GONE was not found", Some(6))]);
    assert!(e.names.iter().all(|m| m.severity == Severity::Warning), "{:?}", e.names);
    let t = entry(&w, "TAXES.CBL");
    assert_eq!(t.names.iter().map(|m| (m.severity, m.line)).collect::<Vec<_>>(), [(Severity::Error, Some(4))]);

    // Nothing that matters.
    assert!(w.refresh(&[f.write("notes.txt", b"")]).unwrap().stale.is_empty());
    // A copybook concerns the programs which use it, also if it was missing.
    let program = [f.path("src/PAYCALC.CBL")];
    assert_eq!(w.refresh(&[f.write("copy/REC.cpy", REC.as_bytes())]).unwrap().stale, program);
    assert_eq!(w.refresh(&[f.write("copy/GONE.cpy", b"       01 GONE PIC X.\n")]).unwrap().stale, program);
    index(&b, &mut w, &program);
    assert!(entry(&w, "PAYCALC.CBL").row.messages.is_empty());
    // Programs come and go.
    let new = f.write("src/NEW.CBL", TAXES.as_bytes());
    assert_eq!(w.refresh(&[new.clone()]).unwrap().stale, [new]);
    let taxes = f.path("src/TAXES.CBL");
    std::fs::remove_file(&taxes).unwrap();
    w.refresh(&[taxes]).unwrap();
    assert!(w.index().all(|e| e.row.name != "TAXES.CBL"));
    // Other settings concern them all.
    f.write("cobaltite.toml", CONFIG.replace("[project]", "[source]\ndialect = \"mf\"\n[project]").as_bytes());
    let r = w.refresh(&[]).unwrap();
    assert_eq!((r.stale.len(), r.restart), (2, true));
    f.write("cobaltite.toml", b"[source");
    assert!(w.refresh(&[]).is_err());
}

/// Files with different encodings are read at the same time.
#[test]
fn text_of_copybooks() {
    let f = Folder::new("copied", &[
        ("REC.cpy", b"      * About it\n000200 01  :P:-REC.\n\n           COPY INNER.\n           05 LAST-ONE PIC X.\n"),
        ("INNER.cpy", b"           05 :P:-IN PIC 9."),
        (
            "A.CBL",
            b"       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY REC REPLACING ==:P:== BY ==XX==.
       01 FOO PIC X.
           EXEC SQL INCLUDE
              INNER END-EXEC.
       REPLACE ==FOO== BY ==BAR==.
       01 FOO PIC X.
       PROCEDURE DIVISION.
           GOBACK.
",
        ),
    ]);
    let path = f.path("A.CBL");
    // Run from the folder of the program: IBM, the default, looks for copybooks in the current
    // folder of the compiler ("Copy member search order", rlcdscopc).
    let directives_folder = f.0.to_string_lossy().into_owned();
    let settings = cobaltite_api::ParserSettings { preprocessing: true, directives_folder, ..Default::default() };
    let r = CobaltiteBackend::new().parse(&cobaltite_api::ParseRequest { path, settings }).unwrap();
    let chars: Vec<char> = r.text.chars().collect();
    let shown: Vec<_> = r
        .expansions
        .iter()
        .map(|e| {
            let line = 1 + chars[..e.at].iter().filter(|c| **c == '\n').count();
            let name = |p: &str| std::path::Path::new(p).file_stem().unwrap().to_string_lossy().into_owned();
            let lines: Vec<_> = e
                .lines
                .iter()
                .map(|l| {
                    let text: String = l.tokens.iter().map(|t| t.text.as_str()).collect();
                    format!("{} {}: {}", name(&l.resource), l.line, text.trim())
                })
                .collect();
            (line, name(&e.resource), lines)
        })
        .collect();
    let lines = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(shown, [
        (5, "REC".to_string(), lines(&[
            "REC 1: * About it",
            "REC 2: 000200 01  XX-REC.",
            "REC 3: ",
            "REC 4: COPY INNER.",
            "INNER 1: 05 XX-IN PIC 9.",
            "REC 5: 05 LAST-ONE PIC X."
        ])),
        (8, "INNER".to_string(), lines(&["INNER 1: 05 :P:-IN PIC 9."])),
    ]);
    let replaced = |t: &&cobaltite_api::ExpandedToken| t.replaced;
    assert_eq!(r.expansions[0].lines[1].tokens.iter().filter(replaced).map(|t| t.text.as_str()).collect::<String>(), "XX");
}

/// A file can be asked for by another name than its canonical one, which the
/// parser uses: through a link, or by a short name of Windows.
#[test]
fn files_with_several_names() {
    let f = Folder::new("names", &[
        ("cobaltite.toml", CONFIG.as_bytes()),
        ("src/PAYCALC.CBL", PAYCALC.as_bytes()),
        ("copy/REC.cpy", b"       01 REC.\n          05 REC-ID PIC 9.\n          05 REC-NAME PIC X.\n"),
    ]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0.join("copy").join("..")).unwrap();
    assert_eq!(w.programs(), [f.path("src/PAYCALC.CBL")]);
    let all = w.programs();
    index(&b, &mut w, &all);
    let copies = |c: &[CopyEntry]| c.iter().map(|c| (c.name.clone(), c.path.clone())).collect::<Vec<_>>();
    let expected = [("REC".to_string(), Some(f.path("copy/REC.cpy"))), ("GONE".to_string(), None)];
    assert_eq!(copies(&entry(&w, "PAYCALC.CBL").copies), expected);

    let settings = w.project().settings_for(Path::new(&all[0]));
    let path = f.path("src/../src/PAYCALC.CBL");
    assert_ne!(path, all[0]);
    let r = b.parse(&ParseRequest { path: path.clone(), settings }).unwrap();
    assert_eq!(r.file, path);
    assert!(r.tokens[0].source.is_none() && r.tokens[0].end > 0, "{:?}", r.tokens[0]);
    assert_eq!(r.expansions.iter().map(|e| e.resource.clone()).collect::<Vec<_>>(), [f.path("copy/REC.cpy")]);
    let missing = r.messages.iter().find(|m| m.text.contains("GONE")).unwrap();
    assert_eq!(missing.resource, Some(path));
}

#[test]
fn encodings_do_not_mix() {
    let text = |s: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           DISPLAY '{s}'.\n");
    let jp = text("給与").replace("給与", "@@").into_bytes();
    let at = jp.iter().position(|b| *b == b'@').unwrap();
    let jp = [&jp[..at], b"\x8b\x8b\x97\x5e", &jp[at + 2..]].concat();
    let utf8 = text("工资").into_bytes();
    let names: Vec<String> =
        (0..40).map(|i| if i % 2 == 0 { format!("src/jp/J{i}.cbl") } else { format!("src/U{i}.cbl") }).collect();
    let mut files: Vec<(&str, &[u8])> = vec![("cobaltite.toml", CONFIG.as_bytes())];
    files.extend(names.iter().map(|n| (n.as_str(), if n.contains("/jp/") { &jp[..] } else { &utf8[..] })));
    let f = Folder::new("encodings", &files);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let all = w.programs();
    assert_eq!(index(&b, &mut w, &all), 40);
    for e in w.index() {
        let expected = if e.row.name.starts_with('J') { "'給与'" } else { "'工资'" };
        assert_eq!(e.row.custom, [Some(expected.to_string())], "{}", e.row.name);
    }
}

#[test]
fn oracle_copybooks_unless_the_project_has_its_own() {
    // Not with the configuration file of an Oracle of this machine; no other test here has Pro*COBOL.
    std::env::remove_var("ORACLE_HOME");
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-NAME PIC X(20) VARYING.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL INCLUDE ORACA END-EXEC.
       PROCEDURE DIVISION.
       MAIN-PARA.
           EXEC SQL SELECT NAME INTO :WS-NAME FROM EMP END-EXEC.
           MOVE SQLERRML TO WS-NAME-LEN.
           DISPLAY WS-NAME-ARR WS-NAME-LEN.
           DISPLAY SQLCODE SQLERRD(3) ORASTXTC ORASLNR.
           GOBACK.
";
    let config = "[source]\nsql = \"oracle\"\n[copybooks]\npaths = [\"copy\"]\n";
    let f = Folder::new("oracle", &[("cobaltite.toml", config.as_bytes()), ("src/ORA.PCO", program.as_bytes()), ("copy/X.cpy", b"")]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let all = w.programs();
    index(&b, &mut w, &all);
    let e = entry(&w, "ORA.PCO");
    assert!(e.row.messages.is_empty() && e.names.is_empty(), "{:?} {:?}", e.row.messages, e.names);
    let from: Vec<_> = e.copies.iter().map(|c| (c.name.as_str(), c.path.as_ref().unwrap().contains("cobaltite-builtin"))).collect();
    assert_eq!(from, [("SQLCA", true), ("ORACA", true)]);

    let settings = w.project().settings_for(Path::new(&all[0]));
    let r = b.parse(&ParseRequest { path: all[0].clone(), settings }).unwrap();
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).unwrap();
    let sizes: Vec<_> = s.layouts[0].rows.iter().filter(|r| r.depth == 0).map(|r| (r.name.as_str(), r.size)).collect();
    assert_eq!(sizes, [("WS-NAME", Some(22)), ("SQLCA", Some(136)), ("ORACA", Some(200))]);

    let five = program.replace("INCLUDE SQLCA", "INCLUDE SQLCA5").replace("INCLUDE ORACA", "INCLUDE ORACA5");
    f.write("src/ORA.PCO", five.as_bytes());
    index(&b, &mut w, &all);
    let e = entry(&w, "ORA.PCO");
    assert!(e.row.messages.is_empty() && e.names.is_empty(), "{:?} {:?}", e.row.messages, e.names);
    f.write("src/ORA.PCO", program.as_bytes());
    index(&b, &mut w, &all);

    let own = f.write("copy/SQLCA.cpy", b"       01  SQLCA.\n           05 SQLCODE PIC S9(9) COMP.\n");
    assert_eq!(w.refresh(std::slice::from_ref(&own)).unwrap().stale, all);
    index(&b, &mut w, &all);
    assert_eq!(entry(&w, "ORA.PCO").copies[0].path, Some(own));
}

#[test]
fn cics_names_without_the_files_of_cics() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MENU.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-AREA PIC X(10).
       COPY DFHAID.
       COPY DFHBMSCA.
       PROCEDURE DIVISION.
       MAIN-PARA.
           IF EIBCALEN = 0 MOVE DFHBMPRF TO WS-AREA END-IF.
           IF EIBAID = DFHENTER OR DFHPF24 OF DFHAID
               MOVE DFHCOMMAREA TO WS-AREA
           END-IF.
           EXEC CICS RETURN TRANSID('MENU') COMMAREA(WS-AREA) END-EXEC.
";
    let f = Folder::new("cics", &[("cobaltite.toml", b""), ("MENU.CBL", program.as_bytes())]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let all = w.programs();
    index(&b, &mut w, &all);
    let e = entry(&w, "MENU.CBL");
    assert!(e.row.messages.is_empty() && e.names.is_empty(), "{:?} {:?}", e.row.messages, e.names);
    assert!(e.copies.iter().all(|c| c.path.as_ref().unwrap().contains("cobaltite-builtin")), "{:?}", e.copies);

    let settings = w.project().settings_for(Path::new(&all[0]));
    let r = b.parse(&ParseRequest { path: all[0].clone(), settings }).unwrap();
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).unwrap();
    let built_in: Vec<_> = s.uses.iter().filter_map(|u| u.built_in.as_deref()).collect();
    assert_eq!(built_in, ["CICS: PIC S9(4) COMP", "CICS: PIC X(1)", "CICS"]);
}

#[test]
fn programs_of_transactions() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MENUPGM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  A PIC X(4) VALUE 'A'.
       LINKAGE SECTION.
       01  DFHCOMMAREA PIC X(9).
       PROCEDURE DIVISION.
           DISPLAY DFHCOMMAREA.
           EXEC CICS START TRANSID('ELSE') END-EXEC.
           EXEC CICS RETURN TRANSID('MENU') COMMAREA(A) END-EXEC.
";
    let config = b"[cics.transactions]\nmenu = \"menupgm\"\n";
    let f = Folder::new("transactions", &[("cobaltite.toml", &config[..]), ("M.cbl", program.as_bytes())]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let all = w.programs();
    index(&b, &mut w, &all);
    let e = entry(&w, "M.cbl");
    let calls: Vec<_> = e.calls.iter().map(|c| (c.text.as_str(), c.programs.join(" "))).collect();
    assert_eq!(calls, [("'MENU'", "MENUPGM".into())]);
    let between: Vec<_> = e.between.iter().map(|m| m.text.as_str()).collect();
    assert_eq!(between, ["MENUPGM uses 9 bytes of DFHCOMMAREA, but gets only 4 bytes of A"]);
}

/// What is in an editor counts, not what is on disk.
#[test]
fn calls_between_files_and_unsaved_text() {
    let main = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  A PIC X(4) VALUE 'A'.
       PROCEDURE DIVISION.
           EXEC CICS XCTL PROGRAM('SUB') COMMAREA(A) END-EXEC.
";
    let sub = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01  DFHCOMMAREA PIC X(9).
       PROCEDURE DIVISION.
           DISPLAY DFHCOMMAREA.
           EXEC CICS RETURN END-EXEC.
";
    let files = [("cobaltite.toml", &b""[..]), ("MAIN.cbl", main.as_bytes()), ("SUB.cbl", sub.as_bytes())];
    let f = Folder::new("unsaved", &files);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let all = w.programs();
    index(&b, &mut w, &all);
    let calls: Vec<_> = entry(&w, "MAIN.cbl").calls.iter().map(|c| (c.programs.join(" "), c.place.line)).collect();
    assert_eq!(calls, [("SUB".into(), Some(7))]);
    let found = b.link(&all);
    assert_eq!((found.len(), found[0].0.as_str(), found[0].1[0].line), (1, all[0].as_str(), Some(7)));
    assert_eq!(found[0].1[0].text, "SUB uses 9 bytes of DFHCOMMAREA, but gets only 4 bytes of A");

    let settings = w.project().settings_for(Path::new(&all[1]));
    let r = b.parse_text(&all[1], sub.replace("X(9)", "X(4)"), &settings).unwrap();
    let entry = b.index_parsed(&r, &settings).unwrap();
    assert_eq!((entry.row.file.as_str(), entry.programs[0].name.as_str()), (all[1].as_str(), "SUB"));
    assert_eq!(b.link(&all), []);
}

#[test]
fn db2_copybooks_and_types() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. EMPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-NOTE USAGE IS SQL TYPE IS CLOB(1K).
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL INCLUDE SQLDA END-EXEC.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 3 TO WS-NOTE-LENGTH.
           EXEC SQL INSERT INTO NOTES VALUES(:WS-NOTE) END-EXEC.
           EXEC SQL DESCRIBE TABLE :WS-NOTE INTO :SQLDA END-EXEC.
           IF SQLSTATE = '00000' AND SQLWARNA = SPACE
               MOVE 10 TO SQLN
               DISPLAY SQLNAMEC(1) SQLERRD(3)
           END-IF.
           GOBACK.
";
    let f = Folder::new("db2", &[("cobaltite.toml", b"[source]\nsql = \"db2\"\n"), ("EMPS.CBL", program.as_bytes())]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let all = w.programs();
    index(&b, &mut w, &all);
    let e = entry(&w, "EMPS.CBL");
    assert!(e.row.messages.is_empty() && e.names.is_empty(), "{:?} {:?}", e.row.messages, e.names);
    let settings = w.project().settings_for(Path::new(&all[0]));
    let r = b.parse(&ParseRequest { path: all[0].clone(), settings }).unwrap();
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Ibm, ..Default::default() }).unwrap();
    let sizes: Vec<_> = s.layouts[0].rows.iter().filter(|r| r.depth == 0).map(|r| (r.name.as_str(), r.size)).collect();
    // 16 bytes, and 44 for each of 750 variables.
    assert_eq!(sizes, [("WS-NOTE", Some(1028)), ("SQLCA", Some(136)), ("SQLDA", Some(33016))]);
}

#[test]
fn opentp1_copybooks() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. TP1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  TPSVCDEF-REC.
           COPY TPSVCDEF.
       01  TPTYPE-REC.
           COPY TPTYPE.
       01  TPSTATUS-REC.
           COPY TPSTATUS.
       01  TPSVCRET-REC.
           COPY TPSVCRET.
       01  TX-RETURN-STATUS.
           COPY TXSTATUS.
       01  TX-INFO-AREA.
           COPY TXINFDEF.
           COPY DCTRN.
       PROCEDURE DIVISION.
       MAIN-PARA.
           CALL 'TXBEGIN' USING TX-RETURN-STATUS.
           CALL 'TXINFO' USING TX-INFO-AREA TX-RETURN-STATUS.
           IF NOT TX-OK STOP RUN.
           MOVE 'SVC01' TO SERVICE-NAME.
           SET TPBLOCK TPNOTRAN TPREPLY X-OCTET TO TRUE.
           MOVE 100 TO LEN OF TPTYPE-REC.
           CALL 'TPACALL' USING TPSVCDEF-REC TPTYPE-REC TRN-AREA
               TPSTATUS-REC.
           IF TP-STATUS = 0 AND TX-IN-TRAN SET TPSUCCESS TO TRUE.
           COPY TPRETURN REPLACING DATA-REC BY TRN-AREA.
";
    let f = Folder::new(
        "opentp1",
        &[
            ("cobaltite.toml", b"[copybooks]\npaths = [\"tp1\"]\n"),
            ("TP1.CBL", program.as_bytes()),
            // A template of OpenTP1, which has to come from its own folder.
            ("tp1/DCTRN.cbl", b"       01  TRN-AREA PIC X(8).\n"),
        ],
    );
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let all = w.programs();
    index(&b, &mut w, &all);
    let e = entry(&w, "TP1.CBL");
    assert!(e.row.messages.is_empty() && e.names.is_empty(), "{:?} {:?}", e.row.messages, e.names);
    assert!(e.copies.iter().all(|c| c.path.is_some()), "{:?}", e.copies);
    let path = all.iter().find(|p| p.ends_with("TP1.CBL")).unwrap();
    let settings = w.project().settings_for(Path::new(path));
    let r = b.parse(&ParseRequest { path: path.clone(), settings }).unwrap();
    let s = b.semantics(r.parse_id, &ParserSettings { dialect: Dialect::Hitachi, ..Default::default() }).unwrap();
    let sizes: Vec<_> = s.layouts[0].rows.iter().filter(|r| r.depth == 0).map(|r| r.size.unwrap()).collect();
    assert_eq!(sizes, [55, 32, 12, 8, 4, 160, 8]);
}

#[test]
fn strict_warns_about_the_syntax_of_others() {
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. ST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  PTR POINTER.
       COPY REC.
       CONSTANT SECTION.
       01  C PIC X VALUE 'A'.
       PROCEDURE DIVISION.
       MAIN-PARA.
           GOBACK.
";
    let rec = b"       01  ITEM PIC X BASED ON PTR.\n";
    let f = Folder::new("strict", &[("ST.CBL", program.as_bytes()), ("REC.cpy", rec)]);
    let b = CobaltiteBackend::new();
    let path = f.0.join("ST.CBL").to_string_lossy().into_owned();
    let warnings = |strict, dialect, preprocessing| {
        // From the folder of the program, where IBM looks for REC (rlcdscopc).
        let directives_folder = f.0.to_string_lossy().into_owned();
        let settings = cobaltite_api::ParserSettings { strict, dialect, preprocessing, directives_folder, ..Default::default() };
        let r = b.parse(&ParseRequest { path: path.clone(), settings }).unwrap();
        assert!(r.valid_input);
        // Without preprocessing both parsers of the backend tell that REC was not read (HRLHLHCOMP02), here that of the desktop.
        let is_not_read = |m: &&cobaltite_api::Message| m.text.contains("COPY REC. in line 6 was not read, so what it brings in is not known here");
        assert_eq!(r.messages.iter().filter(is_not_read).count(), usize::from(!preprocessing), "{:?}", r.messages);
        let place = |m: &cobaltite_api::Message| (m.line.unwrap(), m.resource.as_ref().is_some_and(|r| r.ends_with("REC.cpy")));
        r.messages.iter().filter(|m| !is_not_read(m)).map(place).collect::<Vec<_>>()
    };
    assert_eq!(warnings(true, Dialect::Ibm, true), [(1, true), (7, false)]);
    assert_eq!(warnings(true, Dialect::Ibm, false), [(7, false)]);
    assert_eq!(warnings(true, Dialect::Fujitsu64, true), []);
    assert_eq!(warnings(false, Dialect::Ibm, true), []);
}

/// The parser of the desktop without preprocessing, which keeps the statements that IGNOREEXEC makes comments (GUID-BD48A3B0), tells
/// nothing of an EXEC SQL INCLUDE among them.
#[test]
fn an_include_which_is_a_comment_guid_bd48a3b0() {
    let program = |set: &str| format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           EXEC SQL INCLUDE M END-EXEC.\n           GOBACK.\n");
    let b = CobaltiteBackend::new();
    for (set, count) in [("", 1), ("      $SET IGNOREEXEC\n", 0)] {
        let f = Folder::new("ignoreexec", &[("A.CBL", program(set).as_bytes())]);
        let settings = cobaltite_api::ParserSettings { dialect: Dialect::Mf, preprocessing: false, ..Default::default() };
        let r = b.parse(&ParseRequest { path: f.0.join("A.CBL").to_string_lossy().into_owned(), settings }).unwrap();
        assert_eq!(r.messages.iter().filter(|m| m.text.contains("was not read")).count(), count, "{set}: {:?}", r.messages);
    }
}

/// Calls by the name in an item, as far as the program itself tells the name.
#[test]
fn names_of_programs_in_items() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                01 K PIC X(8) VALUE 'one'.\n01 V PIC X(8).\nPROCEDURE DIVISION.\n    IF V = 'A' MOVE 'TWO' TO K.\n    CALL K.\n    ACCEPT V.\n    CALL V.\n    STOP RUN.\n";
    let other = |name: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\n    GOBACK.\n");
    let files = [("ONE", other("ONE")), ("TWO", other("TWO")), ("THREE", other("THREE"))].map(|(n, t)| (format!("{n}.cbl"), t));
    let config = ("cobaltite.toml", "[source]\nformat = \"free\"\ndialect = \"iso:1985\"\n".as_bytes());
    let all: Vec<(&str, &[u8])> = [config, ("MAIN.cbl", main.as_bytes())].into_iter().chain(files.iter().map(|(n, t)| (n.as_str(), t.as_bytes()))).collect();
    let f = Folder::new("items", &all);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    assert_eq!(w.project().config().source.dialect, Dialect::Iso1985);
    let programs = w.programs();
    index(&b, &mut w, &programs);
    let calls: Vec<_> = entry(&w, "MAIN.cbl").calls.iter().map(|c| (c.text.as_str(), c.programs.join(" "))).collect();
    assert_eq!(calls, [("K", "ONE TWO".to_string()), ("V", String::new())]);
    let main = f.path("MAIN.cbl");
    assert_eq!(w.called_from(&main, &[]), [f.path("ONE.cbl"), f.path("TWO.cbl")]);
    assert_eq!(w.called_from(&main, &[f.path("THREE.cbl")]), [f.path("THREE.cbl"), f.path("ONE.cbl"), f.path("TWO.cbl")]);
    assert_eq!(w.unknown_calls(&[main]).iter().map(|(_, c)| c.place.line).collect::<Vec<_>>(), [Some(11)]);
}

/// IDX-025 and 026 (HRLHLHCLANU008, HRLHLHPDF804): the files which the desktop application runs with a program. MAIN gets the file of the separate
/// INNER although OUTER, which is taken too, contains one; for OUTER alone, which calls its own, that file is not taken.
#[test]
fn files_with_a_separate_program_beside_a_contained_one_hrlhlhclanu008() {
    let program = |name: &str, calls: &str, inside: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nPROCEDURE DIVISION.\n{calls}    GOBACK.\n{inside}END PROGRAM {name}.\n");
    let main = program("MAIN", "    CALL 'OUTER'.\n    CALL 'INNER'.\n", "");
    let outer = program("OUTER", "    CALL 'INNER'.\n", &program("INNER", "", ""));
    let inner = program("INNER", "", "");
    let config = "[source]\nformat = \"free\"\ndialect = \"mf\"\n";
    let f = Folder::new("beside", &[("cobaltite.toml", config.as_bytes()), ("MAIN.cbl", main.as_bytes()), ("OUTER.cbl", outer.as_bytes()), ("SEPARATE.cbl", inner.as_bytes())]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let programs = w.programs();
    index(&b, &mut w, &programs);
    let around: Vec<_> = entry(&w, "OUTER.cbl").programs.iter().map(|p| (p.name.as_str(), p.around.join("/"))).collect();
    assert_eq!(around, [("OUTER", String::new()), ("INNER", "OUTER".to_string())]);
    assert_eq!(w.called_from(&f.path("MAIN.cbl"), &[]), [f.path("OUTER.cbl"), f.path("SEPARATE.cbl")]);
    assert_eq!(w.called_from(&f.path("OUTER.cbl"), &[]), Vec::<String>::new());
    // IDX-050: the same where OUTER has the name by an ENTRY in its INNER.
    f.write("MAIN.cbl", program("MAIN", "    CALL 'OUTER'.\n    CALL 'E1'.\n", "").as_bytes());
    f.write("OUTER.cbl", program("OUTER", "    CALL 'E1'.\n", &program("INNER", "    GOBACK.\n    ENTRY 'E1'.\n", "")).as_bytes());
    f.write("SEPARATE.cbl", program("E1", "", "").as_bytes());
    index(&b, &mut w, &programs);
    assert_eq!(w.called_from(&f.path("MAIN.cbl"), &[]), [f.path("OUTER.cbl"), f.path("SEPARATE.cbl")]);
    assert_eq!(w.called_from(&f.path("OUTER.cbl"), &[]), Vec::<String>::new());
}

/// What was seen when a program was executed is in its flow of data.
#[test]
fn executed_sql() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T PIC X(60).\nPROCEDURE DIVISION.\nA.\n    ACCEPT T.\n    COPY EXEC.\n    COPY EXEC.\n    STOP RUN.\n";
    let copied = "EXEC SQL EXECUTE IMMEDIATE :T END-EXEC.\n";
    let f = Folder::new("executed", &[("cobaltite.toml", b"[source]\nformat = \"free\"\n[copybooks]\npaths = [\"copy\"]\n"), ("MAIN.cbl", main.as_bytes()), ("copy/EXEC.cpy", copied.as_bytes())]);
    let b = CobaltiteBackend::new();
    let mut w = Workspace::open(&f.0).unwrap();
    let file = f.path("MAIN.cbl");
    index(&b, &mut w, std::slice::from_ref(&file));
    let settings = w.project().settings_for(Path::new(&file));
    let id = b.parse(&ParseRequest { path: file.clone(), settings: settings.clone() }).unwrap().parse_id;
    let seen = |line: i32, nth: usize, table: &str| ExecutedSql {
        file: file.clone(),
        program: 0,
        resource: f.path("copy/EXEC.cpy"),
        line,
        column: 1,
        nth,
        text: format!("DELETE FROM {table}"),
        input: "a.toml".into(),
    };
    let tables = |w: &Workspace| {
        let flow = b.semantics_with(id, &settings, &w.executed(&file)).unwrap().flows.remove(0);
        let found = flow.transfers.iter().filter(|t| !t.inputs.is_empty());
        found.map(|t| (flow.stores[t.store].name.clone(), t.inputs.join(" "), t.writes, t.texts.join("|"), t.partial)).collect::<Vec<_>>()
    };
    assert!(tables(&w).is_empty());
    // With the text of each statement, and whether the table is only found from part of it.
    let two = "TWO WHERE \u{FFFC}";
    w.set_executed(std::slice::from_ref(&file), vec![seen(1, 0, "ONE"), seen(1, 1, two)]);
    let found = |table: &str, text: &str, partial: bool| (table.to_string(), "a.toml".to_string(), true, format!("DELETE FROM {text}"), partial);
    assert_eq!(tables(&w), [found("ONE", "ONE", false), found("TWO", two, true)]);
    // It is for this text only.
    for wrong in [seen(2, 0, "ONE"), seen(1, 2, "ONE")] {
        let e = b.semantics_with(id, &settings, &[wrong]).unwrap_err();
        assert!(e.message.contains("there is no such SQL statement any more"), "{e}");
    }
    let before = w.changes();
    w.refresh(&[f.write("copy/EXEC.cpy", copied.as_bytes())]).unwrap();
    assert!(w.executed(&file).is_empty() && w.changes() > before);
}

/// The encoding of the text of a program file which was not read from the file, as from an editor whose buffer is not
/// saved, is that of the `[[override]]` of the project which gives the file one, as the parser has it for the file
/// (T0305, cobaltite_backend::convert::program_encoding): eleven kanji of a currency string of Micro Focus are 22 bytes
/// in Shift_JIS, within the 32 which it can have (HRLHLHPDF205), and 33 in UTF-8, the encoding of the project. The
/// same with the settings of the project for the file (`settings_for`, as the LSP and the GUI give them) and with
/// those of the project, which have the override only in `file_encodings`.
#[test]
fn editor_text_honours_an_override_of_the_project_hrlhlhpdf205() {
    let toml = "[source]\ndialect = \"mf\"\nformat = \"fixed\"\nencoding = \"UTF-8\"\n[[override]]\nfiles = \"sjis/**\"\nencoding = \"Shift_JIS\"\n";
    let f = Folder::new("editor-override", &[(cobaltite_project::FILE_NAME, toml.as_bytes())]);
    let w = Workspace::open(&f.0).unwrap();
    let text = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SPECIAL-NAMES.\n           CURRENCY SIGN IS\n               '漢字漢字漢字漢字漢字漢'\n               WITH PICTURE SYMBOL '#'.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    let long = "can only have 32 bytes, by HRLHLHPDF205";
    let b = CobaltiteBackend::new();
    let messages = |path: &str, settings: &ParserSettings| -> Vec<String> {
        let r = b.parse_text(path, text.to_string(), settings).unwrap();
        assert!(r.valid_input, "{path}: {:?}", r.messages);
        b.names(r.parse_id, settings).unwrap().messages.into_iter().map(|m| m.text).collect()
    };
    // Not saved: neither file is there.
    let (sjis, other) = (f.path("sjis/P.cbl"), f.path("P.cbl"));
    assert!(!Path::new(&sjis).exists() && !Path::new(&other).exists());
    let for_file = w.project().settings_for(Path::new(&sjis));
    assert_eq!(for_file.encoding, "Shift_JIS");
    assert_eq!(cobaltite_backend::convert::program_encoding(Path::new(&sjis), &for_file).unwrap(), "Shift_JIS");
    let found = messages(&sjis, &for_file);
    assert!(!found.iter().any(|m| m.contains(long)), "{found:?}");
    let of_project = w.project().settings_for(Path::new(&other));
    assert_eq!(of_project.encoding, "UTF-8");
    assert_eq!(cobaltite_backend::convert::program_encoding(Path::new(&sjis), &of_project).unwrap(), "Shift_JIS");
    let found = messages(&sjis, &of_project);
    assert!(!found.iter().any(|m| m.contains(long)), "{found:?}");
    // Without the override, in UTF-8.
    let found = messages(&other, &of_project);
    assert!(found.iter().any(|m| m.contains(long)), "{found:?}");
    // An empty encoding is UTF-8, by its name; one which is not known is refused.
    let empty = ParserSettings { encoding: String::new(), file_encodings: Vec::new(), ..of_project.clone() };
    assert_eq!(cobaltite_backend::convert::program_encoding(Path::new(&other), &empty).unwrap(), "UTF-8");
    let unknown = ParserSettings { encoding: "no-such-code-set".into(), ..empty };
    assert!(cobaltite_backend::convert::program_encoding(Path::new(&other), &unknown).unwrap_err().message.contains("no-such-code-set"));
}
