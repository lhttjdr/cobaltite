//! Which one counts in each release of Micro Focus: a directive, or the entry of the same name in the file handler configuration file.

use cobaltite_rules::{releases, Dialect, HandlerEntries, Rules};

/// Server Express has the file win (mgdirs, "IDXFORMAT and File Handler Configuration"), and so has Net Express, whose page of 5.1 is the same; Object
/// COBOL 4.1 the directive if it is not 0 (the same page); Enterprise Developer and Visual COBOL the directive (HRCDRHCDIR3N, HRFLRHEXFH15). Of the
/// others no page tells it: UFI050.
#[test]
fn every_release_has_its_order_of_directive_and_handler_file() {
    let mut seen = 0;
    for name in releases::micro_focus().versions() {
        let expected = match *name {
            "OC-4.1" => HandlerEntries::AfterDirectivesButZero,
            n if n.starts_with("SX-") || n.starts_with("NE-") => HandlerEntries::BeforeDirectives,
            n if n.starts_with("VC-") => HandlerEntries::AfterDirectives,
            _ => HandlerEntries::Untold,
        };
        assert_eq!(of(&format!("MF:{name}")), expected, "{name}");
        seen += 1;
    }
    assert!(seen > 20, "{seen}");
    // A level alone is the release for which it stands.
    let levels = [("LEVEL-9", HandlerEntries::Untold), ("LEVEL-10", HandlerEntries::AfterDirectivesButZero), ("LEVEL-11", HandlerEntries::BeforeDirectives), ("LEVEL-12", HandlerEntries::BeforeDirectives), ("LEVEL-13", HandlerEntries::Untold), ("LEVEL-14", HandlerEntries::Untold), ("LEVEL-15", HandlerEntries::Untold), ("LEVEL-16", HandlerEntries::AfterDirectives), ("LEVEL-18", HandlerEntries::AfterDirectives)];
    for (level, expected) in levels {
        assert_eq!(of(&format!("MF:{level}")), expected, "{level}");
    }
    // Without a version it is the last release.
    assert_eq!(of("MF"), HandlerEntries::AfterDirectives);
}

fn of(syntax: &str) -> HandlerEntries {
    Rules::of(Dialect::MicroFocus).with_syntax(syntax).mf_handler_entries()
}
