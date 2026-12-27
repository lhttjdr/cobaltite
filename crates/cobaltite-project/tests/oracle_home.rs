//! The system configuration file of Pro*COBOL below ORACLE_HOME counts in a project, by the release of `pro-cobol`:
//! `precomp/admin/pcbcfg.cfg` (Programmer's Guide 26, 14.4.3; Getting Started for Windows 10.2, 2-2), and for 1.8
//! `procob/pcccob.cfg` (Precompilers 1.8, Table 6-2), read in the encoding of the sources. Its own test binary, as it sets
//! ORACLE_HOME for the process.

use cobaltite_api::ParserSettings;
use cobaltite_project::{Config, Project};

#[test]
fn system_configuration_file_of_pro_cobol_14_4_3() {
    let root = std::env::temp_dir().join(format!("cobaltite-oracle-home-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let home = root.join("home");
    std::fs::create_dir_all(home.join("precomp").join("admin")).unwrap();
    std::fs::create_dir_all(home.join("procob")).unwrap();
    // 表 is X'955C' in Shift_JIS.
    std::fs::write(home.join("precomp").join("admin").join("pcbcfg.cfg"), b"INCLUDE=\x95\x5C\nEND_OF_FETCH=100\n").unwrap();
    std::fs::write(home.join("procob").join("pcccob.cfg"), b"END_OF_FETCH=100\n").unwrap();
    std::env::set_var("ORACLE_HOME", &home);
    let settings = |text: &str| -> ParserSettings { Project::new(&root, Config::parse(text).unwrap()).unwrap().settings_for(&root.join("a.cbl")) };
    let options = |s: &ParserSettings| -> Vec<Vec<String>> { s.precompiler_options.iter().filter(|l| !l.is_empty()).cloned().collect() };
    let s = settings("[source]\nsql = \"oracle\"\nencoding = \"Shift_JIS\"\nprecompiler-options = [\"FIPS=YES\"]\n");
    assert_eq!(options(&s), [vec!["INCLUDE=表".to_string(), "END_OF_FETCH=100".to_string()], vec!["FIPS=YES".to_string()]]);
    assert!(s.refused.is_empty(), "{:?}", s.refused);
    let s = settings("[source]\nsql = \"oracle\"\nencoding = \"UTF-8\"\n");
    assert!(s.refused.len() == 1 && s.refused[0].contains("pcbcfg.cfg of Pro*COBOL: bytes X'95"), "{:?}", s.refused);
    let s = settings("[source]\nsql = \"oracle\"\npro-cobol = \"1.8\"\nencoding = \"UTF-8\"\n");
    assert_eq!((options(&s), s.refused.len()), (vec![vec!["END_OF_FETCH=100".to_string()]], 0));
    // Not for another precompiler.
    let s = settings("[source]\nsql = \"db2\"\nencoding = \"UTF-8\"\n");
    assert!(options(&s).is_empty() && s.refused.is_empty(), "{:?}", s.refused);
    std::env::remove_var("ORACLE_HOME");
    let s = settings("[source]\nsql = \"oracle\"\nencoding = \"UTF-8\"\n");
    assert!(options(&s).is_empty() && s.refused.is_empty(), "{:?}", s.refused);
    let _ = std::fs::remove_dir_all(&root);
}
