//! Copybooks which come with us, in a project with other extensions.

use cobaltite_cobol::copybooks::locate_by_name;
use cobaltite_cobol::sources::locate_sql_include_in_order;
use cobaltite_cobol::{locate_in_order, CobolFiles, Extensions, FirstFolder, Later, NameCase};
use cobaltite_copybooks::{folders, DialogSystem, Precompiler};

#[test]
fn found_whatever_the_extensions_are() {
    let paths = folders(Some(Precompiler::Db2), DialogSystem::ByNames);
    CobolFiles::set_thread_copybook_extensions(Some(&["inc"]));
    let found = locate_by_name("sqlca", None, None, &paths).unwrap();
    assert!(found.ends_with("db2/SQLCA.cpy"), "{}", found.display());
    // Only for ours.
    let own = std::env::temp_dir().join(format!("cobaltite-extensions-{}", std::process::id()));
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("OWN.cpy"), "").unwrap();
    let found = locate_by_name("OWN", None, None, &[own.clone()]);
    std::fs::remove_dir_all(&own).unwrap();
    assert_eq!(found, None);
}

/// The SQLCA of OpenESQL is found as `include sqlca` of the examples has it (GUID-0BEAA445 of Visual COBOL 9.0, rfw1742951802437 of
/// Enterprise Developer 12.0) where names have their case (UNIX), where not (Windows), and where the platform is not known. An own
/// sqlca.cpy comes first; an own SQLCA.cpy is another file on UNIX, so that it is an error where the platform is not known.
#[test]
fn sqlca_of_openesql_in_lower_case_guid_0beaa445_rfw1742951802437() {
    let list = |all: &[&str]| all.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let unix = list(&["", "cbl", "cpy"]);
    let windows = list(&["CBL", "CPY"]);
    let known = [Extensions::Only(windows.clone(), NameCase::Ignored), Extensions::Only(unix.clone(), NameCase::Exact), Extensions::EitherOf { windows, unix }];
    let ours = folders(Some(Precompiler::OpenEsql), DialogSystem::ByNames);
    let locate = |name: &str, paths: &[std::path::PathBuf], extensions: &Extensions| locate_sql_include_in_order(name, None, FirstFolder::OfSource, None, Some(paths), extensions, &Later::default());
    for extensions in &known {
        for name in ["sqlca", "SQLCA"] {
            let found = locate(name, &ours, extensions);
            assert!(matches!(&found, Ok(Some(f)) if f.ends_with("openesql/SQLCA.cpy")), "{name}, {extensions:?}: {found:?}");
        }
        assert!(!matches!(locate("sqlda1", &ours, extensions), Ok(Some(_))));
    }
    let own = std::env::temp_dir().join(format!("cobaltite-own-sqlca-{}", std::process::id()));
    std::fs::create_dir_all(&own).unwrap();
    let paths = [vec![own.clone()], ours].concat();
    std::fs::write(own.join("sqlca.cpy"), "").unwrap();
    let lower: Vec<_> = known.iter().map(|e| locate("sqlca", &paths, e)).collect();
    std::fs::remove_file(own.join("sqlca.cpy")).unwrap();
    std::fs::write(own.join("SQLCA.cpy"), "").unwrap();
    let upper: Vec<_> = known.iter().map(|e| locate("sqlca", &paths, e)).collect();
    std::fs::remove_dir_all(&own).unwrap();
    assert!(lower.iter().all(|f| matches!(f, Ok(Some(f)) if f.starts_with(&own))), "{lower:?}");
    assert!(matches!(&upper[0], Ok(Some(f)) if f.starts_with(&own)), "{upper:?}");
    if !cfg!(windows) {
        assert!(matches!(&upper[1], Ok(Some(f)) if f.ends_with("openesql/SQLCA.cpy")) && upper[2].is_err(), "{upper:?}");
    }
}

/// Folders of COBCPY which are not told (`Later::untold`) come before ours (10.2.2.1.2 of cycobc, Server Express 4.0 SP2; HHBUCHCOMP0D): one of the
/// program's own folder is taken, ours is not, as COBCPY may have another.
#[test]
fn not_before_folders_which_are_not_told_cycobc() {
    let paths = folders(None, DialogSystem::ByNames);
    let own = std::env::temp_dir().join(format!("cobaltite-untold-{}", std::process::id()));
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("OWN.cpy"), "").unwrap();
    let main = own.join("MAIN.cbl");
    let locate = |name: &str, later: &Later| locate_in_order(name, None, Some(&main), FirstFolder::OfSource, None, &paths, &Extensions::Any, later);
    let untold = Later { untold: Some("not told".to_string()), ..Later::default() };
    let found = [locate("OWN", &untold), locate("DFHAID", &untold), locate("NOSUCH", &untold), locate("DFHAID", &Later::default())];
    std::fs::remove_dir_all(&own).unwrap();
    assert!(matches!(&found[0], Ok(Some(f)) if f.ends_with("OWN.cpy")), "{found:?}");
    assert_eq!(found[1..3], [Err("not told".to_string()), Err("not told".to_string())]);
    assert!(matches!(&found[3], Ok(Some(f)) if f.ends_with("DFHAID.cpy")), "{found:?}");
}
