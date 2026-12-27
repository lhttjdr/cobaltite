//! The names which the versions of Micro Focus had before (`was` of releases/MF.toml): no name of a release, only what
//! the message on one goes by (docs/using/versions.md).

use cobaltite_rules::releases::{micro_focus, renamed, syntax};

/// Every release has one, and it is taken nowhere: the error names the release.
#[test]
fn old_names_are_errors_with_the_new_name() {
    for release in micro_focus().releases() {
        let was = release.was.unwrap_or_else(|| panic!("{}", release.name));
        let (old, now) = (format!("MF:{was}"), format!("MF:{}", release.name));
        assert!(micro_focus().find(was).is_none() && micro_focus().meant(was).is_none(), "{was}");
        assert_eq!(renamed(&old), Some(now.clone()));
        assert_eq!(renamed(&old.to_lowercase()), Some(now.clone()));
        assert_eq!(syntax(&old), Err(format!("is {old}, which is now called {now}")));
        assert_eq!(syntax(&now), Ok(now.clone()));
        assert_eq!(renamed(&now), None);
    }
    for (old, now) in [("MF:2.3U2", "MF:VC-2.3-U2"), ("mf:sx4.0sp2", "MF:SX-4.0-SP2"), ("MF:3.2", "MF:COBOL-3.2"), ("MF:3", "MF:LEVEL-3"), ("MF:3.0", "MF:VC-3.0")] {
        assert_eq!(renamed(old).as_deref(), Some(now), "{old}");
    }
    // Never a name, or of another dialect.
    for none in ["MF", "MF:", "MF:2.4", "MF:25", "IBM:6.2", "IBM:3.2", "GC:3.2", "ISO:2002", "2.3U2"] {
        assert_eq!(renamed(none), None, "{none}");
    }
}
