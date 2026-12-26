//! The licence of the built-in copybooks (docs/evidence/README.md#nist-suite-and-copybooks-licence).
//!
//! Each copybook names its source in the comments it starts with. Only mq/CMQV.cpy is cleared for
//! publishing: its values are those of mq-mqi-nodejs, under the Apache License 2.0. The 7 of our
//! own text take their names from the lists of IBM, the pages of Micro Focus and X/Open, and the other 36
//! reproduce declarations printed by a vendor, under no licence that was found: whether those 43
//! may be published is an open legal question (T0583).

use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// Our own text, with names from the lists of the vendor; pending.
    Own,
    /// Under the Apache License 2.0, with `LICENSE-APACHE` next to it; cleared.
    Apache,
    /// Declarations as a vendor prints them; no licence found; pending.
    Vendor,
}
use Class::*;

/// Every built-in copybook: its path under `builtin`, its class, and words of its header which
/// name its source.
const COPYBOOKS: &[(&str, Class, &str)] = &[
    ("cics/DFHAID.cpy", Own, "\"Attention identifier constants, DFHAID\""),
    ("cics/DFHBMSCA.cpy", Own, "\"BMS-related constants\""),
    ("db2/SQLCA.cpy", Vendor, "\"The included SQLCA\" in the SQL Reference"),
    ("db2/SQLDA.cpy", Vendor, "\"The included SQLDA\" in the SQL Reference"),
    ("dialog/DS-CNTRL.MF", Vendor, "the listing of a program in a newsgroup"),
    ("dialog-character/DS-CNTRL.ANS", Vendor, "section 10.1.1.4 of its manual for Net Express 3.0"),
    ("dialog-character/DS-CNTRL.MF", Vendor, "section 10.1.1.4 of its manual for Net Express 3.0"),
    ("hirdb/SQLCA.cpy", Vendor, "appendix A.2 of the HiRDB Version 10 UAP Development Guide"),
    ("hirdb/SQLCSNA.cpy", Vendor, "appendix E.2 of the HiRDB Version 10 UAP Development Guide"),
    ("hirdb/SQLCSNA64.cpy", Vendor, "appendix E.2 of the HiRDB Version 10 UAP Development Guide"),
    ("hirdb/SQLDA.cpy", Vendor, "appendix B.2 of the HiRDB Version 10 UAP Development Guide"),
    ("hirdb/SQLDA64.cpy", Vendor, "appendix B.2 of the HiRDB Version 10 UAP Development Guide"),
    ("le/CEEIGZCT.cpy", Own, "Language Environment Run-Time Messages (SA22-7566)"),
    ("le/IGZIGZCT.cpy", Own, "Language Environment Run-Time Messages (SA22-7566)"),
    ("mfunit/mfunit.cpy", Own, "the pages of Visual COBOL 11.0"),
    ("mfunit/mfunit_prototypes.cpy", Own, "GUID-338FFB06 of Visual COBOL 11.0"),
    ("mq/CMQDLHL.cpy", Vendor, "\"MQDLH\" of the Application Programming Reference"),
    ("mq/CMQDLHV.cpy", Vendor, "\"MQDLH\" of the Application Programming Reference"),
    ("mq/CMQGMOL.cpy", Vendor, "\"MQGMO\" of the Application Programming Reference"),
    ("mq/CMQGMOV.cpy", Vendor, "\"MQGMO\" of the Application Programming Reference"),
    ("mq/CMQMDL.cpy", Vendor, "\"MQMD\" of the Application Programming Reference"),
    ("mq/CMQMDV.cpy", Vendor, "\"MQMD\" of the Application Programming Reference"),
    ("mq/CMQODL.cpy", Vendor, "\"MQOD\" of the Application Programming Reference"),
    ("mq/CMQODV.cpy", Vendor, "\"MQOD\" of the Application Programming Reference"),
    ("mq/CMQPMOL.cpy", Vendor, "\"MQPMO\" of the Application Programming Reference"),
    ("mq/CMQPMOV.cpy", Vendor, "\"MQPMO\" of the Application Programming Reference"),
    ("mq/CMQTMC2L.cpy", Vendor, "\"MQTMC2\" of the Application Programming Reference"),
    ("mq/CMQTMC2V.cpy", Vendor, "\"MQTMC2\" of the Application Programming Reference"),
    ("mq/CMQTML.cpy", Vendor, "\"MQTM\" of the Application Programming Reference"),
    ("mq/CMQTMV.cpy", Vendor, "\"MQTM\" of the Application Programming Reference"),
    ("mq/CMQV.cpy", Apache, "mq-mqi-nodejs, Copyright (c) IBM Corporation 1993,2026, under the Apache License, Version 2.0"),
    ("openesql/SQLCA.cpy", Vendor, "the SQLCA data structure (HRDBRHESQL15) of Visual COBOL 11.0"),
    ("oracle/ORACA.cpy", Vendor, "figure 8-3 of the Pro*COBOL Developer's Guide"),
    ("oracle/ORACA5.cpy", Vendor, "figure 8-3 of the Pro*COBOL Developer's Guide"),
    ("oracle/SQLCA.ANX", Vendor, "figure 8-2 of the Pro*COBOL Developer's Guide"),
    ("oracle/SQLCA.cpy", Vendor, "figure 8-2 of the Pro*COBOL Developer's Guide"),
    ("oracle/SQLCA5.cpy", Vendor, "figure 8-2 of the Pro*COBOL Developer's Guide"),
    ("xopen/TPRETURN.cpy", Own, "TPRETURN of the XATMI specification of X/Open"),
    ("xopen/TPSTATUS.cpy", Vendor, "TPINTRO of the XATMI specification of X/Open"),
    ("xopen/TPSVCDEF.cpy", Vendor, "TPINTRO of the XATMI specification of X/Open"),
    ("xopen/TPSVCRET.cpy", Vendor, "TPINTRO of the XATMI specification of X/Open"),
    ("xopen/TPTYPE.cpy", Vendor, "TPINTRO of the XATMI specification of X/Open"),
    ("xopen/TXINFDEF.cpy", Vendor, "TXINTRO of the TX specification of X/Open"),
    ("xopen/TXSTATUS.cpy", Vendor, "TXINTRO of the TX specification of X/Open"),
];

fn builtin() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/builtin"))
}

/// All files under `builtin`, as paths relative to it with `/`.
fn files(folder: &Path, all: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, all);
        } else {
            let relative = path.strip_prefix(builtin()).unwrap();
            all.push(relative.components().map(|c| c.as_os_str().to_str().unwrap()).collect::<Vec<_>>().join("/"));
        }
    }
}

/// The comment lines a copybook starts with, joined by spaces, without `*>`.
fn header(path: &str) -> String {
    let text = fs::read_to_string(builtin().join(path)).unwrap();
    let lines = text.lines().map_while(|l| l.trim_start().strip_prefix("*>")).map(str::trim);
    lines.collect::<Vec<_>>().join(" ")
}

/// docs/evidence/README.md#nist-suite-and-copybooks-licence: the table above has every copybook, and
/// nothing else is under `builtin` but the licence of CMQV.cpy.
#[test]
fn every_builtin_copybook_is_classed() {
    let mut all = Vec::new();
    files(builtin(), &mut all);
    all.sort();
    let mut expected: Vec<String> = COPYBOOKS.iter().map(|(p, _, _)| p.to_string()).collect();
    expected.push("mq/LICENSE-APACHE".to_string());
    expected.sort();
    assert_eq!(all, expected);
}

/// docs/evidence/README.md#nist-suite-and-copybooks-licence: each header says that the copybook comes
/// with Cobaltite and names its source.
#[test]
fn every_builtin_copybook_names_its_source() {
    for (path, _, source) in COPYBOOKS {
        let header = header(path);
        assert!(header.contains("Comes with Cobaltite"), "{path}: {header}");
        assert!(header.contains(source), "{path} does not name its source ({source}): {header}");
    }
}

/// docs/evidence/README.md#nist-suite-and-copybooks-licence: exactly 1 copybook is cleared for
/// publishing, CMQV.cpy, whose licence is next to it and in the licence field of the crate. The 7
/// of our own text and the 36 vendor-derived ones are pending.
#[test]
fn builtin_copybooks_allowed_for_publishing() {
    let of = |class: Class| -> Vec<&str> { COPYBOOKS.iter().filter(|(_, c, _)| *c == class).map(|(p, _, _)| *p).collect() };
    assert_eq!(of(Apache), ["mq/CMQV.cpy"]);
    assert_eq!(
        of(Own),
        [
            "cics/DFHAID.cpy",
            "cics/DFHBMSCA.cpy",
            "le/CEEIGZCT.cpy",
            "le/IGZIGZCT.cpy",
            "mfunit/mfunit.cpy",
            "mfunit/mfunit_prototypes.cpy",
            "xopen/TPRETURN.cpy",
        ]
    );
    assert_eq!(of(Vendor).len(), 36);
    let licence = fs::read_to_string(builtin().join("mq/LICENSE-APACHE")).unwrap();
    assert!(licence.contains("Apache License") && licence.contains("Version 2.0, January 2004"));
    assert_eq!(env!("CARGO_PKG_LICENSE"), "BSD-3-Clause AND Apache-2.0");
}
