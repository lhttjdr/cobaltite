//! `cobaltite export` and `cobaltite find`: what the index of a project knows.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A project with copybooks, calls with a literal and with items, and EXEC SQL.
fn project() -> PathBuf {
    let root = std::env::temp_dir().join(format!("cobaltite-project-{}", std::process::id()));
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
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).arg("--project").arg(root).output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
}

fn find(root: &Path, args: &[&str]) -> String {
    let (out, errors, code) = cobaltite(root, &[&["find"], args].concat());
    assert_eq!(code, Some(0), "{args:?}: {errors}");
    out
}

#[test]
fn export_and_find() {
    let root = project();
    let to = root.join("out");
    let (_, errors, code) = cobaltite(&root, &["export", "-o", to.to_str().unwrap()]);
    assert_eq!(code, Some(0), "{errors}");
    let read = |name: &str| std::fs::read_to_string(to.join(name)).unwrap();

    let calls = read("calls.csv");
    let expected = "file,line,caller,callee,kind,name,found,unknown,known\n\
        src/MAIN.cbl,9,MAIN,BILLING,static,'BILLING',src/BILLING.cbl,,yes\n\
        src/MAIN.cbl,10,MAIN,ORDERS,dynamic,PGM,src/ORDERS.cbl,,yes\n\
        src/MAIN.cbl,12,MAIN,,dynamic,WS-NAME,,WS-NAME is set by ACCEPT,no\n\
        src/MAIN.cbl,13,MAIN,PRINTER,static,'PRINTER',,,yes\n\
        src/MAIN.cbl,14,MAIN,BILLING,dynamic,WS-PART,src/BILLING.cbl,WS-PART is set by ACCEPT,partly\n";
    let sorted = |text: &str| {
        let mut lines: Vec<&str> = text.lines().collect();
        lines[1..].sort();
        lines.join("\n")
    };
    let billing = "src/BILLING.cbl,11,BILLING,ORDERS,static,'ORDERS',src/ORDERS.cbl,,yes";
    assert_eq!(sorted(&calls), sorted(&format!("{expected}{billing}\n")));
    // MAIN calls BILLING twice, once by an item of which BILLING is only a candidate.
    assert_eq!(read("call-graph.csv"), "caller,callee,calls,known\nBILLING,ORDERS,1,yes\nMAIN,BILLING,2,yes\nMAIN,ORDERS,1,yes\nMAIN,PRINTER,1,yes\n");
    assert_eq!(read("external.csv"), "program,caller,file,line\nPRINTER,MAIN,src/MAIN.cbl,13\n");
    assert_eq!(read("missing-copybooks.csv"), "copybook,library,file,programs,copied in,line\nGONE,,src/TOTALS.cbl,TOTALS,src/TOTALS.cbl,5\n");
    let copybooks = read("copybooks.csv");
    assert!(copybooks.contains("CUST,copy/CUST.cpy,src/MAIN.cbl,MAIN,src/MAIN.cbl,5\n"), "{copybooks}");
    assert!(copybooks.contains("CUST,copy/CUST.cpy,src/BILLING.cbl,BILLING,src/BILLING.cbl,7\n"), "{copybooks}");

    let callers = find(&root, &["callers", "orders"]);
    assert_eq!(callers.lines().count(), 3, "{callers}");
    assert!(callers.contains("src/MAIN.cbl,10,MAIN,ORDERS,dynamic,PGM") && callers.contains("src/BILLING.cbl,11,BILLING,ORDERS"), "{callers}");
    let callees = find(&root, &["callees", "BILLING"]);
    assert_eq!(callees, format!("file,line,caller,callee,kind,name,found,unknown,known\n{billing}\n"));
    // The call of which no program is known, and the one of which only some are (at least BILLING).
    let unresolved = find(&root, &["unresolved"]);
    let expected = "file,line,caller,callee,kind,name,found,unknown,known\n\
        src/MAIN.cbl,12,MAIN,,dynamic,WS-NAME,,WS-NAME is set by ACCEPT,no\n\
        src/MAIN.cbl,14,MAIN,BILLING,dynamic,WS-PART,src/BILLING.cbl,WS-PART is set by ACCEPT,partly";
    assert_eq!(sorted(&unresolved), sorted(expected));
    // find callers marks it as known only in part.
    assert!(find(&root, &["callers", "BILLING"]).contains("WS-PART is set by ACCEPT,partly"));
    // MAIN calls ORDERS itself.
    assert_eq!(find(&root, &["path", "MAIN", "ORDERS"]), "step,program,file,line\n1,MAIN,src/MAIN.cbl,10\n2,ORDERS,,\n");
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
