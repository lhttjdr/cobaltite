//! `--grammars` with only what a user adds: a statement of their own.

use std::collections::BTreeSet;
use std::process::Command;

#[test]
fn statement_of_a_user() {
    let folder = std::env::temp_dir().join(format!("cobaltite-own-grammar-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("kg")).unwrap();
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write(
        "kg/Our.kg",
        "grammar Our extends Cobol.

extend def statement = fetchRateStatement end
extend def verb = FETCH-RATE end

def fetchRateStatement =
    FETCH-RATE ( identifier | literal ) INTO identifier
end
",
    );
    write(
        "p.cob",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(3).\n01 B PIC 9(5).\n\
         PROCEDURE DIVISION.\nMOVE 'EUR' TO A\nFETCH-RATE A INTO B\nFETCH-RATE A INTO NOWHERE\nDISPLAY B.\nSTOP RUN.\n",
    );
    let run = |command: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(command).args(["--format", "FREE", "p.cob"]).current_dir(&folder).output().unwrap();
        String::from_utf8(out.stdout).unwrap() + &String::from_utf8(out.stderr).unwrap()
    };
    let count = run(&["query", "count(//fetchRateStatement)", "--grammars", "kg"]);
    assert!(count.contains('2'), "{count}");
    // The one before it ends where this one starts.
    let moved = run(&["query", "count(//moveStatement/identifier)", "--grammars", "kg"]);
    assert!(moved.contains('1'), "{moved}");
    assert!(!run(&["unknown"]).is_empty());
    assert_eq!(run(&["unknown", "--grammars", "kg"]).matches("FETCH-RATE").count(), 0);
    // Names in it are looked up as everywhere else.
    let found = run(&["check", "--grammars", "kg"]);
    assert!(found.contains("NOWHERE is not defined") && !found.contains("B is"), "{found}");
    // What is done with them is not known, unless the grammar says it.
    assert!(run(&["uses", "--grammars", "kg"]).contains("set or used: 9 10"));
    write(
        "kg/Our.kg",
        "grammar Our extends Cobol.

extend def statement = fetchRateStatement end
extend def verb = FETCH-RATE end

def fetchRateStatement =
    FETCH-RATE ( %read identifier | literal ) INTO ( %write identifier ) [ COUNT ( %update identifier ) ]
    [ ON ERROR (statement)+ ]
end
",
    );
    write(
        "p.cob",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(3).\n\
         01 T.\n 05 B PIC 9(5) OCCURS 9.\n01 I PIC 9 VALUE 1.\n01 C PIC 9 VALUE 0.\n01 D PIC 9.\n\
         PROCEDURE DIVISION.\nFETCH-RATE A INTO B(I) COUNT C ON ERROR\nMOVE A TO D.\nDISPLAY B(LENGTH OF D).\nSTOP RUN.\n",
    );
    let uses: Vec<String> =
        run(&["uses", "--grammars", "kg"]).lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    for line in ["01 A used: 12 13", "05 B set: 12 used: 14", "01 I used: 12", "01 C set: 12", "01 D set: 13 length used: 14"] {
        assert!(uses.iter().any(|u| u == line), "{line} in {uses:#?}");
    }
    // It is told what is wrong with the program then.
    let found = run(&["check", "--grammars", "kg"]);
    assert!(found.contains("A is used, but never given a value") && found.contains("C is given a value, but it is never used"), "{found}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The graph of the program `p.cbl` of a project with the grammars of `kg`, and what `lint` tells of it. A statement is told by
/// its line.
struct Told {
    records: Vec<serde_json::Value>,
    lint: String,
}

impl Told {
    fn statement(&self, line: u64) -> &str {
        let at = |v: &&serde_json::Value| v["type"] == "node" && v["labels"][0] == "Statement" && v["properties"]["line"] == line;
        self.records.iter().find(at).unwrap_or_else(|| panic!("no statement on line {line}"))["id"].as_str().unwrap()
    }

    /// `letter:NAME` of each item which the statement of the line uses.
    fn uses(&self, line: u64) -> BTreeSet<String> {
        let of = self.statement(line);
        self.records
            .iter()
            .filter(|v| v["label"] == "USES" && v["start"]["id"] == of)
            .map(|v| format!("{}:{}", &v["properties"]["access"].as_str().unwrap()[..1], v["end"]["id"].as_str().unwrap().rsplit(['.', '/']).next().unwrap()))
            .collect()
    }

    /// The lines of the statements whose values of the item reach the statement of the line.
    fn reaches(&self, line: u64, item: &str) -> BTreeSet<u64> {
        let to = self.statement(line);
        let node = |id: &serde_json::Value| self.records.iter().find(|v| v["type"] == "node" && v["id"] == *id);
        self.records
            .iter()
            .filter(|v| v["label"] == "REACHES" && v["end"]["id"] == to)
            .filter_map(|v| node(&v["start"]["id"]))
            .filter(|d| d["properties"]["item"].as_str().is_some_and(|i| i.rsplit(['.', '/']).next() == Some(item)))
            .flat_map(|d| self.records.iter().filter(|e| e["label"] == "DEFINES_INTO" && e["end"]["id"] == d["id"]))
            .filter_map(|e| node(&e["start"]["id"])?["properties"]["line"].as_u64())
            .collect()
    }
}

/// A statement `FETCH-RATE` with `operands`, and the program which has `data` and `procedure`.
fn told(name: &str, operands: &str, data: &str, procedure: &str) -> Told {
    let folder = std::env::temp_dir().join(format!("cobaltite-own-marks-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("kg")).unwrap();
    std::fs::create_dir_all(folder.join("src")).unwrap();
    let write = |file: &str, text: String| std::fs::write(folder.join(file), text).unwrap();
    write("kg/Our.kg", format!("grammar Our extends Cobol.\n\nextend def statement = fetchRateStatement end\nextend def verb = FETCH-RATE end\n\ndef fetchRateStatement =\n    FETCH-RATE {operands}\nend\n"));
    write("cobaltite.toml", "[project]\nname = \"p\"\nsources = [\"src\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\n[parser]\ngrammars = \"kg\"\n".into());
    write("src/p.cbl", format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"));
    let run = |arguments: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&folder).output().unwrap();
    let analyzed = run(&["analyze", "--compress", "none", "--project", ".", "-o", "out"]);
    assert!(analyzed.status.success(), "{}", String::from_utf8_lossy(&analyzed.stderr));
    let records = std::fs::read_to_string(folder.join("out/graph.ndjson")).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let lint = run(&["lint", "--project", ".", "src"]);
    let lint = String::from_utf8_lossy(&lint.stdout).into_owned() + &String::from_utf8_lossy(&lint.stderr);
    std::fs::remove_dir_all(&folder).unwrap();
    Told { records, lint }
}

fn set(of: &[&str]) -> BTreeSet<String> {
    of.iter().map(|s| s.to_string()).collect()
}

/// `%read`: the value is used, also of an item of a table, whose subscript is read (docs/execution/semantic-rules.md, "Marks in
/// grammars").
#[test]
fn dfl_1118_read_mark_of_a_users_grammar() {
    let data = "01 T.\n 05 A PIC X OCCURS 9.\n01 I PIC 9 VALUE 1.";
    let g = told("read", "( %read identifier )", data, "MOVE \"a\" TO A(1).\nFETCH-RATE A(I).\nSTOP RUN.");
    assert_eq!(g.uses(10), set(&["r:A", "r:I"]));
    assert_eq!(g.reaches(10, "A"), BTreeSet::from([9]));
    assert!(!g.lint.contains("A is given a value, but it is never used"), "{}", g.lint);
    let g = told("read-alone", "( %read identifier )", "01 X PIC X.", "FETCH-RATE X.\nSTOP RUN.");
    assert_eq!(g.uses(7), set(&["r:X"]));
    assert!(g.lint.contains("X is used, but never given a value"), "{}", g.lint);
}

/// `%write`: a value is given which does not depend on the old one; the subscript of a marked name is read.
#[test]
fn dfl_1119_write_mark_of_a_users_grammar() {
    let data = "01 T.\n 05 B PIC 9 OCCURS 9.\n01 J PIC 9 VALUE 1.\n01 Y PIC 9.";
    let g = told("write", "( %write identifier ) ( %write identifier )", data, "MOVE 1 TO Y.\nFETCH-RATE B(J) Y.\nDISPLAY Y.\nSTOP RUN.");
    assert_eq!(g.uses(11), set(&["w:B", "r:J", "w:Y"]));
    // Nothing tells that the statement always gives the value, so the MOVE still reaches the DISPLAY.
    assert_eq!(g.reaches(12, "Y"), BTreeSet::from([10, 11]));
    assert_eq!(g.reaches(11, "Y"), BTreeSet::new());
    assert!(g.lint.contains("B is given a value, but it is never used"), "{}", g.lint);
    assert!(!g.lint.contains("J is given a value"), "{}", g.lint);
}

/// `%update`: the new value depends on the old one; the subscript of a marked name is read.
#[test]
fn dfl_1120_update_mark_of_a_users_grammar() {
    let data = "01 T.\n 05 C PIC 9 OCCURS 9.\n01 K PIC 9 VALUE 1.\n01 Z PIC 9.";
    let g = told("update", "( %update identifier ) ( %update identifier )", data, "MOVE 1 TO Z.\nFETCH-RATE C(K) Z.\nDISPLAY Z.\nSTOP RUN.");
    assert_eq!(g.uses(11), set(&["u:C", "r:K", "u:Z"]));
    assert_eq!(g.reaches(11, "Z"), BTreeSet::from([10]));
    assert_eq!(g.reaches(12, "Z"), BTreeSet::from([10, 11]));
    assert!(!g.lint.contains("Z is given a value, but it is never used"), "{}", g.lint);
}
