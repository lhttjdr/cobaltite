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
    std::fs::remove_dir_all(&folder).unwrap();
}
