//! Rule files from what the programs of `probe` displayed with cobc 3.2.

use std::path::Path;

use cobaltite_rules::{probe, Rules};

const MEASURED: [(&str, &str, &[&str]); 3] = [
    ("default", include_str!("probe/cobc-3.2-default.txt"), &["GC"]),
    ("ibm", include_str!("probe/cobc-3.2-ibm.txt"), &["GC", "GC+IBM"]),
    ("mf", include_str!("probe/cobc-3.2-mf.txt"), &["GC", "GC+MF"]),
];

fn load(names: &[String]) -> Rules {
    Rules::load(names, Path::new("")).unwrap()
}

fn file(output: &str, extends: &[String]) -> String {
    probe::rules(output, "new", &load(extends), extends).unwrap()
}

fn is_all_the_same(file: &str) -> bool {
    !file.contains("\n[") && !file.contains("Not measured")
}

#[test]
fn agrees_with_the_built_in_rules() {
    for (name, output, built_in) in MEASURED {
        let names: Vec<String> = built_in.iter().map(|n| n.to_string()).collect();
        let text = file(output, &names);
        assert!(is_all_the_same(&text), "{name}: {text}");

        // From any others, the new file makes all what was measured.
        for base in ["IBM", "HITACHI"] {
            let text = file(output, &[base.into()]);
            assert!(!is_all_the_same(&text), "{text}");
            let path = std::env::temp_dir().join(format!("cobaltite-probe-{}-{name}-{base}.toml", std::process::id()));
            std::fs::write(&path, &text).unwrap();
            let again = file(output, &[path.display().to_string()]);
            std::fs::remove_file(&path).unwrap();
            assert!(is_all_the_same(&again), "{name}: {text}\n{again}");
        }
    }
}

#[test]
fn output_which_cannot_be_right() {
    let of = |output: &str| probe::rules(output, "new", &load(&["IBM".into()]), &["IBM".into()]).unwrap_err();
    assert!(of("hello").contains("no line has RULE in it"));
    assert!(of("RULE INDEX 01 0004\nRULE INDEX 01 0008").contains("two results for INDEX 1"));
    assert!(of("RULE COMP-S 01 0002").contains("the output for COMP-S is not complete"));
    assert!(of("RULE ADDRESS 01 0060").contains("could not measure ADDRESS 1"));
    // There can be more on each line.
    let log = "12.01.07 JOB1 RULE INDEX 01 0008 ";
    assert!(probe::rules(log, "new", &load(&["IBM".into()]), &[]).unwrap().contains("[storage]\nindex = 8\n"));
}

/// In fixed format, the text ends in column 72.
#[test]
fn programs_fit_in_the_lines() {
    for (name, text) in probe::programs() {
        assert!(text.lines().all(|l| l.len() <= 72 && l.is_ascii()), "{name}");
        assert!(text.contains(&format!("PROGRAM-ID. {name}.")));
    }
}
