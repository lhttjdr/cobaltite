//! `--grammars` with only what a user adds: a statement of their own.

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
