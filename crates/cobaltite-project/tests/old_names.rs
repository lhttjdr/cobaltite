//! The syntax of settings which were not read from a file, as those of the desktop application: an old name of a version of
//! Micro Focus is refused with the new one (docs/using/versions.md).

use cobaltite_api::{Dialect, ParserSettings};
use cobaltite_project::syntax_of;

#[test]
fn syntax_of_settings_with_an_old_name() {
    let error = |syntax: &str| syntax_of(&ParserSettings { dialect: Dialect::Mf, syntax: syntax.into(), ..ParserSettings::default() }).map(|d| d.version).unwrap_err();
    assert_eq!(error("MF:2.3U2"), "Unknown dialect: MF:2.3U2. It is now called MF:VC-2.3-U2.");
    assert_eq!(error("MF:12"), "Unknown dialect: MF:12. It is now called MF:LEVEL-12.");
    // There never was one.
    assert_eq!(error("MF:2.4"), "Unknown dialect: MF:2.4");
    let settings = ParserSettings { dialect: Dialect::Mf, syntax: "MF:VC-2.3-U2".into(), ..ParserSettings::default() };
    assert_eq!(syntax_of(&settings).unwrap().version, Some("VC-2.3-U2"));
}
