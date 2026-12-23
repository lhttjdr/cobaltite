//! COBALTITE_ENCODING with a label which is no encoding (T0308): a project without a `cobaltite.toml`, which
//! would take it, refuses the settings of its files, naming the variable, and one with a `cobaltite.toml` tells
//! it, never reading it as UTF-8. Alone in its test binary, as it sets the variable of the process.

use std::path::Path;

use cobaltite_project::Project;

#[test]
fn an_unknown_cobaltite_encoding_is_refused_not_utf8() {
    let root = std::env::temp_dir().join(format!("cobaltite-environment-encoding-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let program = root.join("P.cbl");
    std::fs::write(&program, "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n").unwrap();
    // No other thread of this binary reads the environment.
    std::env::set_var("COBALTITE_ENCODING", "bogus");
    let refused = |root: &Path| Project::open(root).unwrap().settings_with(&program, &[]).refused;
    assert_eq!(refused(&root), vec!["Unknown encoding in COBALTITE_ENCODING: bogus".to_string()]);
    // Told once, by the settings: not again as a disagreement.
    assert_eq!(Project::open(&root).unwrap().environment_disagrees(&program), None);
    std::fs::write(root.join("cobaltite.toml"), "[source]\nencoding = \"Shift_JIS\"\n").unwrap();
    let project = Project::open(&root).unwrap();
    assert_eq!(project.settings_with(&program, &[]).encoding, "Shift_JIS");
    assert_eq!(project.environment_disagrees(&program).as_deref(), Some("Unknown encoding in COBALTITE_ENCODING: bogus"));
    // A known one is taken without a cobaltite.toml.
    std::fs::remove_file(root.join("cobaltite.toml")).unwrap();
    std::env::set_var("COBALTITE_ENCODING", "EUC-JP");
    let settings = Project::open(&root).unwrap().settings_with(&program, &[]);
    assert!(settings.refused.is_empty(), "{:?}", settings.refused);
    assert_eq!(settings.encoding, "EUC-JP");
    std::env::remove_var("COBALTITE_ENCODING");
    let _ = std::fs::remove_dir_all(&root);
}
