//! The directives from outside the sources are kept by the platform of the rules (src/cache.rs): `$COBDIR/etc/cobopt`
//! counts on UNIX alone (GUID-BC811861 of Visual COBOL 8.0), so a rule file rewritten in place with another
//! `platform` gives other directives on the next call. Its own test binary, as it sets COBDIR for the process.

use std::path::Path;
use std::time::{Duration, SystemTime};

use cobaltite_api::{Dialect, ParserSettings};
use cobaltite_project::outside_directives;

fn write(path: &Path, text: &str, long_ago: bool) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    if long_ago {
        let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(3600)).unwrap();
    }
}

#[test]
fn rule_file_rewritten_with_another_platform_gives_other_directives_guid_bc811861() {
    let root = std::env::temp_dir().join(format!("cobaltite-platform-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let cobdir = root.join("cobdir");
    write(&cobdir.join("etc").join("cobopt"), "-C OSVS\n", true);
    std::env::set_var("COBDIR", &cobdir);
    std::env::remove_var("COBOPT");
    let rules = root.join("r.toml");
    let with_platform = |platform: &str| format!("format = 1\nname = \"r\"\nextends = [\"MF\"]\n{platform}");
    write(&rules, &with_platform("platform = \"windows\"\n"), true);
    let s = ParserSettings {
        dialect: Dialect::Mf,
        directives_folder: root.to_string_lossy().into_owned(),
        rules: vec![rules.to_string_lossy().into_owned()],
        ..ParserSettings::default()
    };
    assert_eq!(outside_directives(&s).unwrap().outside, Vec::<String>::new());
    // Kept: the same again.
    assert_eq!(outside_directives(&s).unwrap().outside, Vec::<String>::new());
    write(&rules, &with_platform("platform = \"unix\"\n"), false);
    assert_eq!(outside_directives(&s).unwrap().outside, ["OSVS"]);
    write(&rules, &with_platform(""), false);
    let error = outside_directives(&s).unwrap_err();
    assert!(error.contains("cobopt") && error.contains("platform"), "{error}");
    write(&rules, &with_platform("platform = \"windows\"\n"), false);
    assert_eq!(outside_directives(&s).unwrap().outside, Vec::<String>::new());
    let _ = std::fs::remove_dir_all(&root);
}
