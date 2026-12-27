//! Copybooks which come with us, in a project with other extensions.

use cobaltite_cobol::copybooks::locate_by_name;
use cobaltite_cobol::{locate_in_order, CobolFiles, Extensions, FirstFolder, Later};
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
