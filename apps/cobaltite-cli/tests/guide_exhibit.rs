//! The user guide on EXHIBIT (docs/using/exhibit.md; the same programs, commands and settings in the three languages): each is run as it is there, and
//! the messages quoted are those of the program.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PAGES: [&str; 3] =
    [include_str!("../../../docs/using/exhibit.md"), include_str!("../../../docs/zh/using/exhibit.md"), include_str!("../../../docs/ja/using/exhibit.md")];

fn cobaltite(dir: &Path, words: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(dir).output().unwrap()
}

/// Runs a command, which has to show `shown` and end well, with one warning for `code` if there is one.
fn shows(dir: &Path, words: &[&str], shown: &str, code: Option<&str>) {
    let o = cobaltite(dir, words);
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{words:?}: {errors}");
    assert_eq!(String::from_utf8_lossy(&o.stdout), shown, "{words:?}");
    match code {
        Some(code) => assert_eq!(errors.matches(&format!("warning: {code} ")).count(), 1, "{words:?}: {errors}"),
        None => assert!(!errors.contains("warning: U"), "{words:?}: {errors}"),
    }
}

/// Runs a command, which has to show only `shown` and fail with the message.
fn stops(dir: &Path, words: &[&str], shown: &str, message: &str) {
    let o = cobaltite(dir, words);
    let errors = String::from_utf8_lossy(&o.stderr);
    assert!(!o.status.success() && errors.contains(message.trim_end()), "{words:?}: {errors}");
    assert_eq!(String::from_utf8_lossy(&o.stdout), shown, "{words:?}");
}

/// URR065 before the run and URR067 in it (HRLHLHPDF906): the message, what to write, and the setting by the command and by the project.
#[test]
fn the_guide_on_exhibit_urr065_urr067_hrlhlhpdf906() {
    let [english, chinese, japanese] = PAGES.map(|p| p.replace('\r', "").split("```").skip(1).step_by(2).map(str::to_string).collect::<Vec<_>>());
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
    let of = |language: &str| english.iter().filter_map(|b| b.strip_prefix(&format!("{language}\n"))).collect::<Vec<_>>();
    let [prices, qualified, caller] = of("cobol")[..] else { panic!("the programs") };
    let [untold_name, name_shown, after_cancel, kept] = of("text")[..] else { panic!("the texts") };
    let [accept_name, accept_cancel] = of("toml")[..] else { panic!("the settings") };
    let commands: Vec<Vec<&str>> = of("").iter().map(|c| c.split_whitespace().skip(1).collect()).collect();
    assert_eq!(commands.len(), 2);

    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-exhibit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    let project = |settings: &str| write("cobaltite.toml", &format!("[project]\nname = \"job\"\nsources = [\".\"]\n\n[source]\nformat = \"fixed\"\ndialect = \"mf\"\n\n{settings}"));

    write("PRICES.cbl", prices);
    stops(&dir, &["run", "--dialect", "MF", "PRICES.cbl"], "", untold_name);
    shows(&dir, &commands[0], name_shown, Some("URR065"));
    project(accept_name);
    shows(&dir, &["run", "--project", ".", "PRICES.cbl"], name_shown, Some("URR065"));
    std::fs::remove_file(dir.join("cobaltite.toml")).unwrap();
    let written = prices.replace("           EXHIBIT NAMED PRICE\n", qualified);
    assert_ne!(written, prices);
    write("PRICES.cbl", &written);
    shows(&dir, &["run", "--dialect", "MF", "PRICES.cbl"], name_shown, None);
    std::fs::remove_file(dir.join("PRICES.cbl")).unwrap();

    write("CALLER.cbl", caller);
    stops(&dir, &["run", "--dialect", "MF", "CALLER.cbl"], "N = 1\n", after_cancel);
    shows(&dir, &commands[1], kept, Some("URR067"));
    project(accept_cancel);
    shows(&dir, &["run", "--project", ".", "CALLER.cbl"], kept, Some("URR067"));
    std::fs::remove_file(dir.join("cobaltite.toml")).unwrap();
    write("CALLER.cbl", &caller.replace("           CANCEL \"COUNTS\"\n", ""));
    shows(&dir, &["run", "--dialect", "MF", "CALLER.cbl"], kept, None);
    write("CALLER.cbl", &caller.replace("EXHIBIT CHANGED NAMED", "EXHIBIT NAMED"));
    shows(&dir, &["run", "--dialect", "MF", "CALLER.cbl"], "N = 1\nN = 1\nend\n", None);
    std::fs::remove_dir_all(&dir).unwrap();
}
