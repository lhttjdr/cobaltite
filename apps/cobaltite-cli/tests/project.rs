//! `cobaltite export` and `cobaltite find`: what the index of a project knows.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A project with copybooks, calls with a literal and with items, and EXEC SQL.
fn project(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cobaltite-project-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let write = |name: &str, text: &str| {
        let file = root.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
    };
    write(
        "cobaltite.toml",
        "[project]\nname = \"shop\"\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\nsql = \"oracle\"\n\n\
         [copybooks]\npaths = [\"copy\"]\nextensions = [\"cpy\"]\n",
    );
    write("copy/CUST.cpy", "01 CUST-REC.\n   05 CUST-ID PIC 9(4).\n   05 CUST-NAME PIC X(20).\n");
    write(
        "src/MAIN.cbl",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY CUST.\n\
         01 PGM PIC X(8) VALUE 'ORDERS'.\n01 WS-NAME PIC X(8). 01 WS-PART PIC X(8) VALUE 'BILLING'.\nPROCEDURE DIVISION.\n\
         CALL 'BILLING' USING CUST-REC.\nCALL PGM.\nACCEPT WS-NAME.\nCALL WS-NAME.\nCALL 'PRINTER'.\nACCEPT WS-PART CALL WS-PART.\nSTOP RUN.\n",
    );
    write(
        "src/BILLING.cbl",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. BILLING.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         EXEC SQL INCLUDE SQLCA END-EXEC.\nLINKAGE SECTION.\nCOPY CUST.\nPROCEDURE DIVISION USING CUST-REC.\n\
         EXEC SQL SELECT NAME INTO :CUST-NAME FROM SHOP.CUSTOMER WHERE ID = :CUST-ID END-EXEC.\n\
         EXEC SQL UPDATE INVOICE SET PAID = 1 WHERE ID = :CUST-ID END-EXEC.\nCALL 'ORDERS'.\nGOBACK.\n",
    );
    // A copybook which is not there leaves a gap, so no call of TOTALS with an item would be known.
    write(
        "src/TOTALS.cbl",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. TOTALS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY GONE.\nPROCEDURE DIVISION.\nGOBACK.\n",
    );
    write(
        "src/ORDERS.cbl",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. ORDERS.\nPROCEDURE DIVISION.\n\
         EXEC SQL INSERT INTO INVOICE (ID) SELECT ID FROM SHOP.CUSTOMER END-EXEC.\nGOBACK.\n",
    );
    root
}

fn cobaltite(root: &Path, args: &[&str]) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(args).arg("--project").arg(root).output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
}

/// As [`find`], with these environment variables.
fn find_with(root: &Path, args: &[&str], variables: &[(&str, &str)]) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").envs(variables.iter().copied()).arg("find").args(args).arg("--project").arg(root).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{args:?}, {variables:?}: {}", String::from_utf8_lossy(&out.stderr));
}

fn find(root: &Path, args: &[&str]) -> String {
    let (out, errors, code) = cobaltite(root, &[&["find"], args].concat());
    assert_eq!(code, Some(0), "{args:?}: {errors}");
    out
}

#[test]
fn export_and_find() {
    let root = project("export");
    let to = root.join("out");
    let (_, errors, code) = cobaltite(&root, &["export", "-o", to.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{errors}");
    let read = |name: &str| std::fs::read_to_string(to.join(name)).unwrap();

    let calls = read("calls.csv");
    let expected = "file,line,caller,callee,kind,name,found,unknown,known,within,caller within\n\
        src/MAIN.cbl,9,MAIN,BILLING,static,'BILLING',src/BILLING.cbl,,yes,,\n\
        src/MAIN.cbl,10,MAIN,ORDERS,dynamic,PGM,src/ORDERS.cbl,,yes,,\n\
        src/MAIN.cbl,12,MAIN,,dynamic,WS-NAME,,WS-NAME is set by ACCEPT,no,,\n\
        src/MAIN.cbl,13,MAIN,PRINTER,static,'PRINTER',,,yes,,\n\
        src/MAIN.cbl,14,MAIN,BILLING,dynamic,WS-PART,src/BILLING.cbl,WS-PART is set by ACCEPT,partly,,\n";
    let sorted = |text: &str| {
        let mut lines: Vec<&str> = text.lines().collect();
        lines[1..].sort();
        lines.join("\n")
    };
    let billing = "src/BILLING.cbl,11,BILLING,ORDERS,static,'ORDERS',src/ORDERS.cbl,,yes,,";
    assert_eq!(sorted(&calls), sorted(&format!("{expected}{billing}\n")));
    // MAIN calls BILLING twice, once by an item of which BILLING is only a candidate.
    assert_eq!(read("call-graph.csv"), "caller,callee,calls,known,within,caller within\nBILLING,ORDERS,1,yes,,\nMAIN,BILLING,2,yes,,\nMAIN,ORDERS,1,yes,,\nMAIN,PRINTER,1,yes,,\n");
    assert_eq!(read("external.csv"), "program,caller,file,line\nPRINTER,MAIN,src/MAIN.cbl,13\n");
    assert_eq!(read("missing-copybooks.csv"), "copybook,library,file,programs,copied in,line\nGONE,,src/TOTALS.cbl,TOTALS,src/TOTALS.cbl,5\n");
    let copybooks = read("copybooks.csv");
    assert!(copybooks.contains("CUST,copy/CUST.cpy,src/MAIN.cbl,MAIN,src/MAIN.cbl,5\n"), "{copybooks}");
    assert!(copybooks.contains("CUST,copy/CUST.cpy,src/BILLING.cbl,BILLING,src/BILLING.cbl,7\n"), "{copybooks}");

    let callers = find(&root, &["callers", "orders"]);
    assert_eq!(callers.lines().count(), 3, "{callers}");
    assert!(callers.contains("src/MAIN.cbl,10,MAIN,ORDERS,dynamic,PGM") && callers.contains("src/BILLING.cbl,11,BILLING,ORDERS"), "{callers}");
    let callees = find(&root, &["callees", "BILLING"]);
    assert_eq!(callees, format!("file,line,caller,callee,kind,name,found,unknown,known,within,caller within\n{billing}\n"));
    // The call of which no program is known, and the one of which only some are (at least BILLING).
    let unresolved = find(&root, &["unresolved"]);
    let expected = "file,line,caller,callee,kind,name,found,unknown,known,within,caller within\n\
        src/MAIN.cbl,12,MAIN,,dynamic,WS-NAME,,WS-NAME is set by ACCEPT,no,,\n\
        src/MAIN.cbl,14,MAIN,BILLING,dynamic,WS-PART,src/BILLING.cbl,WS-PART is set by ACCEPT,partly,,";
    assert_eq!(sorted(&unresolved), sorted(expected));
    // find callers marks it as known only in part.
    assert!(find(&root, &["callers", "BILLING"]).contains("WS-PART is set by ACCEPT,partly"));
    // MAIN calls ORDERS itself.
    assert_eq!(find(&root, &["path", "MAIN", "ORDERS"]), "step,program,file,line,within\n1,MAIN,src/MAIN.cbl,10,\n2,ORDERS,,,\n");
    let (_, errors, code) = cobaltite(&root, &["find", "path", "ORDERS", "MAIN"]);
    assert_eq!((errors.trim(), code), ("No calls which are known lead from ORDERS to MAIN.", Some(1)));

    let header = "program,table,operation,file,line\n";
    let customer = find(&root, &["table", "CUSTOMER"]);
    assert_eq!(customer, format!("{header}BILLING,SHOP.CUSTOMER,SELECT,src/BILLING.cbl,9\nORDERS,SHOP.CUSTOMER,SELECT,src/ORDERS.cbl,4\n"));
    let invoice = find(&root, &["table", "INVOICE", "UPDATE"]);
    assert_eq!(invoice, format!("{header}BILLING,INVOICE,UPDATE,src/BILLING.cbl,10\n"));
    assert_eq!(find(&root, &["table", "INVOICE", "INSERT"]), format!("{header}ORDERS,INVOICE,INSERT,src/ORDERS.cbl,4\n"));

    let copies = find(&root, &["copies", "cust"]);
    assert_eq!(copies.lines().count(), 3, "{copies}");
    // The other way round, also a copybook which was not found.
    let header = "copybook,path,file,programs,copied in,line\n";
    assert_eq!(find(&root, &["copybooks", "MAIN"]), format!("{header}CUST,copy/CUST.cpy,src/MAIN.cbl,MAIN,src/MAIN.cbl,5\n"));
    assert_eq!(find(&root, &["copybooks", "totals"]), format!("{header}GONE,,src/TOTALS.cbl,TOTALS,src/TOTALS.cbl,5\n"));
    assert_eq!(cobaltite(&root, &["find", "callers"]).2, Some(2));
    std::fs::remove_dir_all(&root).unwrap();
}

/// The runs so far, and the files (by name) which the last one indexed again, from what `export` and
/// `find` keep in `.cobaltite/index.json`.
fn indexed_again(root: &Path) -> Vec<String> {
    let kept: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join(".cobaltite/index.json")).unwrap()).unwrap();
    let runs = kept["runs"].as_u64().unwrap();
    let files = kept["files"].as_object().unwrap();
    let mut again: Vec<String> = files
        .iter()
        .filter(|(_, f)| f["indexed_in"].as_u64() == Some(runs))
        .map(|(name, _)| Path::new(name).file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    again.sort();
    again
}

/// The index is kept between runs, and a file is indexed again only if something which it
/// depends on changed: itself, a copybook it copies, a copybook which now comes before the one
/// it found or one which was missing, its settings. What cannot be read is indexed again.
#[test]
fn index_kept_between_runs() {
    let root = project("kept");
    let all = ["BILLING.cbl", "MAIN.cbl", "ORDERS.cbl", "TOTALS.cbl"];
    let callers = find(&root, &["callers", "ORDERS"]);
    assert_eq!(indexed_again(&root), all);
    // Nothing changed.
    assert_eq!(find(&root, &["callers", "ORDERS"]), callers);
    assert_eq!(indexed_again(&root), Vec::<String>::new());
    // A copybook changed: the files which copy it.
    std::fs::write(root.join("copy/CUST.cpy"), "01 CUST-REC.\n   05 CUST-ID PIC 9(4).\n   05 CUST-NAME PIC X(30).\n").unwrap();
    find(&root, &["callers", "ORDERS"]);
    assert_eq!(indexed_again(&root), ["BILLING.cbl", "MAIN.cbl"]);
    // One next to the sources, where IBM, the dialect of the project, does not look: it looks in the
    // current folder, the project root, then in the copybook paths ("Copy member search order",
    // rlcdscopc of Enterprise COBOL 6.1). Only TOTALS, whose GONE is missing, and BILLING, whose SQLCA
    // is the built-in one, looked there, to tell whether a file next to the program is not taken; the
    // others still copy copy/CUST.cpy.
    let cust = "01 CUST-REC.\n   05 CUST-ID PIC 9(4).\n   05 CUST-NAME PIC X(20).\n";
    std::fs::write(root.join("src/CUST.cpy"), cust).unwrap();
    let copies = find(&root, &["copies", "CUST"]);
    assert_eq!(indexed_again(&root), ["BILLING.cbl", "TOTALS.cbl"]);
    assert!(copies.contains("CUST,copy/CUST.cpy,src/MAIN.cbl") && !copies.contains("src/CUST.cpy"), "{copies}");
    // One which comes first, in the project root: those which looked there. The index, kept in the
    // root too, is not taken as a change of it.
    std::fs::remove_file(root.join("src/CUST.cpy")).unwrap();
    std::fs::write(root.join("CUST.cpy"), cust).unwrap();
    let copies = find(&root, &["copies", "CUST"]);
    assert_eq!(indexed_again(&root), ["BILLING.cbl", "MAIN.cbl", "TOTALS.cbl"]);
    assert!(copies.contains("CUST,CUST.cpy,src/MAIN.cbl") && !copies.contains("copy/CUST.cpy"), "{copies}");
    // One which was missing is there now. BILLING looked in that folder for SQLCA, which could have been
    // the new file, so it is indexed again too; MAIN found CUST before it got there.
    std::fs::write(root.join("copy/GONE.cpy"), "01 GONE-REC PIC X.\n").unwrap();
    assert!(find(&root, &["copybooks", "TOTALS"]).contains("GONE,copy/GONE.cpy"));
    assert_eq!(indexed_again(&root), ["BILLING.cbl", "TOTALS.cbl"]);
    // The settings changed: all.
    let toml = std::fs::read_to_string(root.join("cobaltite.toml")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), toml.replace("sql = \"oracle\"\n", "sql = \"oracle\"\nstrict = true\n")).unwrap();
    find(&root, &["callers", "ORDERS"]);
    assert_eq!(indexed_again(&root), all);
    // A cache which is not one: a warning, and all again, with the same answer.
    std::fs::write(root.join(".cobaltite/index.json"), "{ not json").unwrap();
    let (out, errors, code) = cobaltite(&root, &["find", "callers", "ORDERS"]);
    assert_eq!((out.as_str(), code), (callers.as_str(), Some(0)));
    assert!(errors.contains("not an index which this program wrote; all files are indexed again."), "{errors}");
    assert_eq!(indexed_again(&root), all);
    // Elsewhere, or not at all.
    let elsewhere = root.join("kept.json");
    let (_, errors, code) = cobaltite(&root, &["find", "callers", "ORDERS", "--index", elsewhere.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{errors}");
    assert!(elsewhere.is_file());
    let none = root.join("none.json");
    let (_, errors, code) = cobaltite(&root, &["find", "callers", "ORDERS", "--no-cache", "--index", none.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{errors}");
    assert!(!none.exists());
    std::fs::remove_dir_all(&root).unwrap();
}

/// The key of the kept index has what the settings of Micro Focus are read from besides the cobaltite.toml:
/// cobol.dir (HHBUCHCOMP09), a file of directives which it names with USE (HHBUCHCOMP0A), and the rule files
/// with those they extend. A change of any is a change for all files; nothing changed, none (T0219).
#[test]
fn index_key_has_cobol_dir_and_rule_files() {
    let root = std::env::temp_dir().join(format!("cobaltite-project-mf-key-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    let write = |name: &str, text: &str| std::fs::write(root.join(name), text).unwrap();
    write("cobaltite.toml", "[project]\nsources = [\"src\"]\n\n[source]\ndialect = \"mf\"\nrules = [\"mine.toml\"]\n");
    write("base.toml", "format = 1\nname = \"base\"\nextends = [\"MF\"]\n");
    write("mine.toml", "format = 1\nname = \"mine\"\nextends = [\"base.toml\"]\n");
    write("cobol.dir", "USE\"more\"\n");
    write("more.dir", "SOURCETABSTOP\"4\"\n");
    for name in ["A", "B"] {
        write(&format!("src/{name}.cbl"), &format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       PROCEDURE DIVISION.\n           CALL 'C'.\n"));
    }
    let all = ["A.cbl", "B.cbl"];
    find(&root, &["callers", "C"]);
    assert_eq!(indexed_again(&root), all);
    find(&root, &["callers", "C"]);
    assert_eq!(indexed_again(&root), Vec::<String>::new());
    for (file, text) in [
        ("cobol.dir", "USE\"more\" NOOSVS\n"),
        ("more.dir", "SOURCETABSTOP\"3\"\n"),
        ("base.toml", "format = 1\nname = \"base\"\nextends = [\"MF\"]\n# changed\n"),
        ("mine.toml", "format = 1\nname = \"mine2\"\nextends = [\"base.toml\"]\n"),
    ] {
        write(file, text);
        find(&root, &["callers", "C"]);
        assert_eq!(indexed_again(&root), all, "{file}");
        find(&root, &["callers", "C"]);
        assert_eq!(indexed_again(&root), Vec::<String>::new(), "{file}");
    }
    std::fs::remove_dir_all(&root).unwrap();
}

/// So has it the other places where files of directives are looked for: `cobol.dir` and `cobopt` in COBDIR itself (HHBUCHCOMP09 of 2.1,
/// system-reference-1-39 of COBOL for UNIX), the file which COBOPT names (cyaenv) and `directives.mf` in the folder of the project and above
/// (GUID-10EA0775 of 9.0), also one which gives a directive, and `directives.CONFIG.mf` with MFCROW_CONFIG (pby1745568686328 of 12.0).
#[test]
fn index_key_has_cobopt_and_directives_mf_guid_10ea0775_pby1745568686328() {
    let top = std::env::temp_dir().join(format!("cobaltite-project-mf-places-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    let root = top.join("project");
    for folder in ["project/src", "project/temp", "system/etc"] {
        std::fs::create_dir_all(top.join(folder)).unwrap();
    }
    let write = |name: &str, text: &str| std::fs::write(top.join(name), text).unwrap();
    write("project/cobaltite.toml", "[project]\nsources = [\"src\"]\n\n[source]\ndialect = \"mf\"\nrules = [\"unix.toml\"]\n");
    write("project/unix.toml", "format = 1\nname = \"unix\"\nextends = [\"MF\"]\nplatform = \"unix\"\n");
    write("project/temp/options", "-C TRUNC\n");
    write("project/src/A.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           CALL 'C'.\n");
    let system = top.join("system");
    let variables = [("COBDIR", system.to_str().unwrap()), ("COBOPT", "temp/options")];
    let again = || {
        find_with(&root, &["callers", "C"], &variables);
        indexed_again(&root)
    };
    assert_eq!(again(), ["A.cbl"]);
    assert_eq!(again(), Vec::<String>::new());
    for (file, text) in [
        ("project/temp/options", "-C NOTRUNC\n"),
        ("system/cobol.dir", "& none\n"),
        ("system/cobopt", "set COBPATH=/a\n"),
        ("directives.mf", "@root\n"),
        ("project/directives.mf", "[*.psb]\nNOLIST\n"),
        ("project/directives.mf", "[*.psb]\nNOLIST\n[*.cbl]\nSOURCETABSTOP(4)\n"),
    ] {
        write(file, text);
        assert_eq!(again(), ["A.cbl"], "{file}");
        assert_eq!(again(), Vec::<String>::new(), "{file}");
    }
    let debug = [variables[0], variables[1], ("MFCROW_CONFIG", "debug")];
    let again = || {
        find_with(&root, &["callers", "C"], &debug);
        indexed_again(&root)
    };
    for text in [None, Some("[*.cbl]\nSOURCETABSTOP(3)\n"), Some("[*.cbl]\nSOURCETABSTOP(2)\n")] {
        text.iter().for_each(|t| write("project/directives.debug.mf", t));
        assert_eq!(again(), ["A.cbl"], "{text:?}");
        assert_eq!(again(), Vec::<String>::new(), "{text:?}");
    }
    std::fs::remove_dir_all(&top).unwrap();
}

/// The folders of INCLUDE= of Pro*COBOL are in the key as those of copybooks are, `.cob` members included,
/// its default extension (19c, 2.3.3.1; 14.7.24, GUID-FEDE115B): a member added to a folder of INCLUDE=
/// which comes before the one where it was found indexes the file which includes it again.
#[test]
fn index_key_has_include_folders() {
    let root = std::env::temp_dir().join(format!("cobaltite-project-include-key-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let write = |name: &str, text: &str| {
        let file = root.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
    };
    write(
        "cobaltite.toml",
        "[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\nsql = \"oracle\"\nprecompiler-options = [\"INCLUDE=inc1\", \"INCLUDE=inc2\"]\n",
    );
    write("inc1/README.txt", "members\n");
    write("inc2/WHO.cob", "01 WHO PIC X(4).\n");
    write("src/P.cbl", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE WHO END-EXEC.\nPROCEDURE DIVISION.\nCALL 'C'.\n");
    write("src/Q.cbl", "IDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nPROCEDURE DIVISION.\nCALL 'C'.\n");
    let copybooks = find(&root, &["copybooks", "P"]);
    assert!(copybooks.contains("inc2/WHO.cob"), "{copybooks}");
    assert_eq!(indexed_again(&root), ["P.cbl", "Q.cbl"]);
    find(&root, &["copybooks", "P"]);
    assert_eq!(indexed_again(&root), Vec::<String>::new());
    // inc1 comes first: P, which looked there, is indexed again and includes that member now.
    write("inc1/WHO.cob", "01 WHO PIC X(8).\n");
    let copybooks = find(&root, &["copybooks", "P"]);
    assert!(copybooks.contains("inc1/WHO.cob") && !copybooks.contains("inc2/WHO.cob"), "{copybooks}");
    assert_eq!(indexed_again(&root), ["P.cbl"]);
    std::fs::remove_dir_all(&root).unwrap();
}

/// The options of a configuration file of Pro*COBOL (Programmer's Guide 26, 14.8.8) are in the key of the index: an edited
/// file indexes the programs again. `export`, `find` and `analyze` take `--precompiler-option` too, so CONFIG= of the
/// command line counts there, and one which cannot be read is told for each program.
#[test]
fn index_key_has_the_configuration_file_of_pro_cobol_14_8_8() {
    let root = std::env::temp_dir().join(format!("cobaltite-project-config-key-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), "[project]\nsources = [\"src\"]\n\n[source]\nformat = \"free\"\nsql = \"oracle\"\nprecompiler-options = [\"CONFIG=my.cfg\"]\n").unwrap();
    std::fs::write(root.join("my.cfg"), "MODE=ANSI\n").unwrap();
    std::fs::write(root.join("other.cfg"), "MODE=ANSI\n").unwrap();
    std::fs::write(root.join("src/P.cbl"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\nCALL 'C'.\n").unwrap();
    let callers: &[&str] = &["callers", "C"];
    find(&root, callers);
    assert_eq!(indexed_again(&root), ["P.cbl"]);
    find(&root, callers);
    assert_eq!(indexed_again(&root), Vec::<String>::new());
    std::fs::write(root.join("my.cfg"), "MODE=ORACLE\n").unwrap();
    find(&root, callers);
    assert_eq!(indexed_again(&root), ["P.cbl"]);
    // So are those of the command line, whose CONFIG= counts instead.
    find(&root, &["callers", "C", "--precompiler-option", "CONFIG=other.cfg"]);
    assert_eq!(indexed_again(&root), ["P.cbl"]);
    std::fs::remove_dir_all(&root).unwrap();
}

/// CONFIG= of `--precompiler-option` with `--project` (Programmer's Guide 26, 14.8.8), see
/// [`index_key_has_the_configuration_file_of_pro_cobol_14_8_8`].
fn a_configuration_file_which_is_not_there(name: &str, arguments: &[&str]) {
    let root = project(name);
    let made = root.join("graph");
    let output: &[&str] = if arguments[0] != "find" { &["-o", made.to_str().unwrap()] } else { &[] };
    let (_, errors, _) = cobaltite(&root, &[arguments, output].concat());
    assert!(!errors.contains("none.cfg"), "{errors}");
    let (out, errors, _) = cobaltite(&root, &[arguments, output, &["--precompiler-option", "CONFIG=none.cfg"]].concat());
    assert!(errors.contains("none.cfg of Pro*COBOL: "), "{out}{errors}");
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn export_takes_precompiler_options_14_8_8() {
    a_configuration_file_which_is_not_there("config-export", &["export"]);
}

#[test]
fn find_takes_precompiler_options_14_8_8() {
    a_configuration_file_which_is_not_there("config-find", &["find", "callers", "BILLING"]);
}

#[test]
fn analyze_takes_precompiler_options_14_8_8() {
    a_configuration_file_which_is_not_there("config-analyze", &["analyze"]);
}

/// `sql = "oracle:8.0.5"` in a cobaltite.toml is `--sql oracle:8.0.5` (T0187): strict mode reports
/// the joins of SQL99, which came with 11.1 (14-13 of the Programmer's Guide 11.1), as for
/// `pro-cobol = "8.0.5"`; one which disagrees with pro-cobol is refused.
#[test]
fn sql_with_a_version_in_the_project() {
    let root = std::env::temp_dir().join(format!("cobaltite-project-sql-version-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let program = root.join("p.cob");
    std::fs::write(
        &program,
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(5).\nPROCEDURE DIVISION.\n\
         \x20   EXEC SQL SELECT A INTO :X FROM T JOIN U ON T.K = U.K END-EXEC.\n",
    )
    .unwrap();
    let check = |toml: &str| {
        std::fs::write(root.join("cobaltite.toml"), format!("[source]\nformat = \"free\"\nstrict = true\n{toml}")).unwrap();
        let (out, errors, code) = cobaltite(&root, &["check", program.to_str().unwrap()]);
        (format!("{out}{errors}"), code)
    };
    let old = "does not have the joins of SQL99, which came with 11.1";
    let (versioned, _) = check("sql = \"oracle:8.0.5\"\n");
    assert!(versioned.contains(old), "{versioned}");
    let (split, _) = check("sql = \"oracle\"\npro-cobol = \"8.0.5\"\n");
    assert_eq!(versioned, split);
    let (latest, _) = check("sql = \"oracle:26\"\n");
    assert!(!latest.contains(old), "{latest}");
    let (wrong, code) = check("sql = \"oracle:8.0.5\"\npro-cobol = \"26\"\n");
    assert_ne!(code, Some(0));
    assert!(wrong.contains("sql = \"oracle:8.0.5\" and pro-cobol = \"26\" disagree"), "{wrong}");
    let (unknown, code) = check("sql = \"oracle:8.2\"\n");
    assert_ne!(code, Some(0));
    assert!(unknown.contains("unknown version of Pro*COBOL in sql = \"oracle:8.2\"") && unknown.contains("8.0.5, 8.1.5"), "{unknown}");
    std::fs::remove_dir_all(&root).unwrap();
}

/// The message names each command which takes --project, `test` too, and nothing is done.
#[test]
fn project_option_names_its_commands() {
    let root = project("option");
    let (out, errors, code) = cobaltite(&root, &["parse", "src/MAIN.cbl"]);
    let message = "--project is only for check, lint, format, run, test, ir, sql, java, compile, export, find, analyze and rules.";
    assert_eq!((out.as_str(), errors.trim_end(), code), ("", message, Some(2)));
    let _ = std::fs::remove_dir_all(&root);
}

/// The index of `export` and `find` has the preprocessing problems in the key of an entry, as the manifest
/// of `analyze` has: a unit with a missing copybook has `PREPROCESSING-PROBLEMS=<hash>` in
/// `entry.read.variables` and another key once the copybook is there, and a unit without a problem has none
/// (docs/ai/graph-export/units.md, "Units, keys and the manifest").
#[test]
fn index_key_has_preprocessing_problems() {
    let root = project("index-problems");
    let out = root.parent().unwrap().join(format!("{}-out", root.file_name().unwrap().to_string_lossy()));
    let entries = || -> std::collections::BTreeMap<String, serde_json::Value> {
        let kept: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join(".cobaltite/index.json")).unwrap()).unwrap();
        kept["files"].as_object().unwrap().iter().map(|(f, e)| (Path::new(f).file_name().unwrap().to_string_lossy().into_owned(), e.clone())).collect()
    };
    let problems = |entry: &serde_json::Value| entry["entry"]["read"]["variables"].as_array().unwrap().iter().filter_map(|v| v.as_str()).filter(|v| v.starts_with("PREPROCESSING-PROBLEMS=")).map(str::to_string).collect::<Vec<_>>();
    let (_, errors, code) = cobaltite(&root, &["export", "-o", out.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{errors}");
    let first = entries();
    let found = problems(&first["TOTALS.cbl"]);
    assert_eq!(found.len(), 1, "{}", first["TOTALS.cbl"]);
    assert!(problems(&first["MAIN.cbl"]).is_empty(), "{}", first["MAIN.cbl"]);
    let changed = |entry: &serde_json::Value| entry["key"].as_str().map(str::to_string);
    // The missing copybook is there: the hash is gone and the key is another.
    std::fs::write(root.join("copy/GONE.cpy"), "01 GONE-REC PIC X.\n").unwrap();
    let _ = std::fs::remove_dir_all(&out);
    let (_, errors, code) = cobaltite(&root, &["export", "-o", out.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{errors}");
    let second = entries();
    assert!(problems(&second["TOTALS.cbl"]).is_empty(), "{}", second["TOTALS.cbl"]);
    assert!(changed(&second["TOTALS.cbl"]) != changed(&first["TOTALS.cbl"]), "{}", second["TOTALS.cbl"]);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&out);
}

/// `analyze`, `export` and `find` read a project: sources, and options which tell how to read them, would have no effect, so they
/// are refused and nothing is written.
#[test]
fn what_a_project_tells_is_refused_beside_it() {
    let root = project("beside");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).env_remove("ORACLE_HOME").args(args).current_dir(&root).output().unwrap();
        (out.status.code(), String::from_utf8(out.stderr).unwrap())
    };
    for command in ["analyze", "export"] {
        let (code, told) = run(&[command, "--dialect", "MF", "-o", "made"]);
        assert!(code == Some(2) && told.contains(&format!("--dialect is not for {command}, which reads the sources as the cobaltite.toml of the project tells")), "{told}");
        let (code, told) = run(&[command, "src/ORDERS.cbl", "-o", "made"]);
        assert!(code == Some(2) && told.contains(&format!("{command} takes no sources, but the folder of a project with --project")) && told.contains("src/ORDERS.cbl"), "{told}");
        assert!(!root.join("made").exists());
        let (code, told) = run(&[command, "-o", &format!("{command}-made")]);
        assert!(code == Some(0) && root.join(format!("{command}-made")).exists(), "{told}");
    }
    let (code, told) = run(&["find", "callers", "ORDERS", "--encoding", "GBK"]);
    assert!(code == Some(2) && told.contains("--encoding is not for find"), "{told}");
}

/// The name after AS in PROGRAM-ID is the one which other files call (HRLHLHPDFX02): in the graph and in the index.
#[test]
fn programs_with_a_name_after_as_hrlhlhpdfx02() {
    let root = project("outside-name");
    let settings = std::fs::read_to_string(root.join("cobaltite.toml")).unwrap();
    std::fs::write(root.join("cobaltite.toml"), settings.replace("format = \"free\"\n", "format = \"free\"\ndialect = \"mf\"\n")).unwrap();
    let unit = |id: &str, statement: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {id}.\n       PROCEDURE DIVISION.\n           {statement}\n           GOBACK.\n");
    std::fs::write(root.join("src/CALLER.cbl"), unit("CALLER", "CALL \"OUTER\"")).unwrap();
    std::fs::write(root.join("src/INSIDE.cbl"), unit("INSIDE AS \"OUTER\"", "CALL \"LAST\"\n           EXEC SQL DELETE FROM NOTES END-EXEC")).unwrap();
    std::fs::write(root.join("src/LAST.cbl"), unit("LAST", "CONTINUE")).unwrap();
    assert!(find(&root, &["path", "CALLER", "OUTER"]).contains("OUTER"));
    assert!(!find(&root, &["unresolved"]).contains("CALLER"));
    // What it calls and the tables which it uses are those of the program with that name.
    let path = find(&root, &["path", "CALLER", "LAST"]);
    assert!(path.contains("OUTER") && path.contains("LAST"), "{path}");
    assert!(find(&root, &["callees", "OUTER"]).contains("LAST"));
    let callers = find(&root, &["callers", "LAST"]);
    assert!(callers.contains("OUTER"), "{callers}");
    let notes = find(&root, &["table", "NOTES"]);
    assert!(notes.contains("OUTER") && !notes.lines().any(|l| l.starts_with("INSIDE")), "{notes}");
    let made = root.join("graph");
    let (_, errors, code) = cobaltite(&root, &["analyze", "--compress", "none", "-o", made.to_str().unwrap()]);
    assert!(made.join("graph.ndjson").exists(), "{code:?} {errors}");
    let graph = std::fs::read_to_string(made.join("graph.ndjson")).unwrap();
    let calls: Vec<&str> = graph.lines().filter(|l| l.contains("\"label\":\"CALLS\"") && l.contains("CALLER")).collect();
    assert!(calls.len() == 1 && calls[0].contains("\"id\":\"program:INSIDE\""), "{calls:?}");
}
