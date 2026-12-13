//! `--rules`: the rules of a compiler from files.

use std::process::Command;

#[test]
fn rules_from_files() {
    let folder = std::env::temp_dir().join(format!("cobaltite-own-rules-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write("p.cob", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(3) COMP.\n01 B POINTER.\n");
    write("our.toml", "name = 'our'\nextends = ['MF']\n[storage]\naddress = 8\n[storage.binary]\nunsigned = { 9 = 4 }\n");
    write("wrong.toml", "name = 'wrong'\n[storage]\nadress = 8\n");
    let run = |command: &str, options: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .args([command, "--format", "FREE"])
            .args(options)
            .arg("p.cob")
            .current_dir(&folder)
            .output()
            .unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    let sizes = |options: &[&str]| {
        let (out, err) = run("layout", options);
        let of = |name: &str| {
            let line = out.lines().find(|l| l.split_whitespace().any(|w| w == name)).unwrap_or_else(|| panic!("{out}{err}"));
            line.split_whitespace().filter_map(|w| w.parse::<u64>().ok()).nth(1)
        };
        (of("A").unwrap(), of("B").unwrap())
    };
    assert_eq!(sizes(&[]), (2, 4));
    assert_eq!(sizes(&["--rules", "our.toml"]), (4, 8));
    assert_eq!(sizes(&["--rules", "our.toml,GC"]), (2, 8));
    let (_, error) = run("layout", &["--rules", "wrong.toml"]);
    assert!(error.contains("wrong.toml, line 3: storage.adress is not a rule"), "{error}");
    // It does not say how programs behave.
    let (_, error) = run("run", &["--rules", "our.toml"]);
    assert!(error.contains("not known how our executes programs"), "{error}");
    write("p.cob", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T PIC X(2) VALUE 'AB'.\nPROCEDURE DIVISION.\n    INSPECT T REPLACING ALL 'A' BY 'X' ALL 'B' BY 'A'.\n    DISPLAY T.\n    STOP RUN.\n");
    write("missing.toml", "name = 'missing'\nextends = ['GC']\n[run]\ninspect = 'unknown'\n");
    let (_, error) = run("run", &["--rules", "missing.toml"]);
    assert!(error.contains("not known how missing executes programs: there is no rule for run.inspect"), "{error}");
    let (out, error) = run("run", &["--rules", "MF,IBM-run"]);
    assert_eq!(out.trim(), "XA", "{error}");
    std::fs::remove_dir_all(&folder).unwrap();
}
