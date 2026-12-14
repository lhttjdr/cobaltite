//! Copybooks which come with us, in a project with other extensions.

use cobaltite_cobol::copybooks::locate_by_name;
use cobaltite_cobol::CobolFiles;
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
