//! The command for the tests with a database. The client of Oracle may need the ORACLE_HOME of the machine, so it stays;
//! but Pro*COBOL takes options from the system configuration file there (Programmer's Guide 26, 14.4.3; 10.2, 14-6), with
//! which the programs of the tests would do something else.

use std::path::Path;
use std::process::Command;

/// `cobaltite`. Stops the test where ORACLE_HOME has a system configuration file.
pub fn cobaltite() -> Command {
    if let Some(why) = std::env::var_os("ORACLE_HOME").filter(|h| !h.is_empty()).and_then(|h| refused(Path::new(&h))) {
        panic!("{why}");
    }
    Command::new(env!("CARGO_BIN_EXE_cobaltite"))
}

/// Why the tests cannot run with this ORACLE_HOME, if they cannot.
fn refused(oracle_home: &Path) -> Option<String> {
    // The names are those before 8.0 and from it on.
    let mut files = [108, 800].into_iter().flat_map(|release| cobaltite_rules::oracle_config::system_files(oracle_home, release));
    let file = files.find(|f| f.is_file())?;
    Some(format!(
        "ORACLE_HOME has the system configuration file {} of Pro*COBOL, whose options would count for the programs of this test: move it away, or set ORACLE_HOME to a client without one",
        file.display()
    ))
}

#[test]
fn a_system_configuration_file_stops_the_tests_14_4_3() {
    let home = std::env::temp_dir().join(format!("cobaltite-oracle-home-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(home.join("precomp/admin")).unwrap();
    assert_eq!(refused(&home), None);
    for name in ["pcbcfg.cfg", "pcccob.cfg"] {
        let file = home.join("precomp").join("admin").join(name);
        std::fs::write(&file, "MODE=ANSI\n").unwrap();
        let why = refused(&home).unwrap();
        assert!(why.contains(&file.display().to_string()) && why.contains("move it away"), "{why}");
        std::fs::remove_file(&file).unwrap();
    }
    let _ = std::fs::remove_dir_all(&home);
}
