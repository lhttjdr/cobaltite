//! Rule files of users which add releases, rules by release and directives (docs/using/rule-files.md, whose example is run
//! here), from the command line and from a project, and `cobaltite rules --why`. What a file can say is tested in
//! crates/cobaltite-rules/tests/user_rule_files.rs.

use std::path::PathBuf;
use std::process::Command;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/rule-files.md"),
    include_str!("../../../docs/zh/using/rule-files.md"),
    include_str!("../../../docs/ja/using/rule-files.md"),
];
const PROGRAM: &str = "      $SET OUR-TRACE\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG.\n       PROCEDURE DIVISION.\n           DISPLAY QUOTE.\n           STOP RUN.\n";

/// The parts of a page between ``` with this language.
fn blocks<'a>(page: &'a str, language: &str) -> Vec<&'a str> {
    page.split(&format!("```{language}\n")).skip(1).map(|rest| rest.split("```").next().unwrap()).collect()
}

struct Folder(PathBuf);

impl Folder {
    /// With the rule file of the guide and a program for it.
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("user-rules-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = Folder(dir);
        f.write("our.toml", blocks(PAGES[0], "toml")[0]);
        f.write("PROG.cbl", PROGRAM);
        f
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn command(&self, arguments: &str) -> (Option<i32>, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments.split_whitespace()).current_dir(&self.0).output().unwrap();
        // The rules which are only assumed are not what is tested here.
        let errors = String::from_utf8(out.stderr).unwrap();
        let errors = errors.lines().filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed")).map(|l| format!("{l}\n")).collect();
        (out.status.code(), String::from_utf8(out.stdout).unwrap(), errors)
    }

    /// Its output, and what it told.
    #[track_caller]
    fn passes(&self, arguments: &str) -> (String, String) {
        let (code, out, errors) = self.command(arguments);
        assert_eq!(code, Some(0), "{arguments}: {out}{errors}");
        (out, errors)
    }

    /// Stops with this message, and nothing was executed.
    #[track_caller]
    fn refuses(&self, arguments: &str, message: &str) {
        let (code, out, errors) = self.command(arguments);
        assert!(code != Some(0) && out.is_empty(), "{arguments}: {code:?} {out}");
        assert!(errors.contains(message), "{arguments}: {message}: {errors}");
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The example of the guide, the same in the three languages, does what the guide says.
#[test]
fn the_example_of_the_guide() {
    for language in ["toml", "sh"] {
        assert!(blocks(PAGES[0], language).len() == 2 && PAGES.iter().all(|p| blocks(p, language) == blocks(PAGES[0], language)), "{language}");
    }
    let f = Folder::new("guide");
    let [run, why] = blocks(PAGES[0], "sh")[..] else { panic!() };
    assert_eq!(f.passes(run.trim().strip_prefix("cobaltite ").unwrap()), ("'\n".to_string(), String::new()));
    let (text, _) = f.passes(why.trim().strip_prefix("cobaltite ").unwrap());
    let path = std::fs::canonicalize(f.0.join("our.toml")).unwrap();
    assert!(text.starts_with("For MF:VC-2.3-U2-OURS:\n\nrun.quote = \"apostrophe\"\n  evidence: -\n  from ") && text.contains(&format!("{}:12, from VC-2.3-U2-OURS on\n    Our handbook, page 7.\n", path.display())), "{text}");
    assert!(text.contains("  in place of \"quotation-mark\" from MF-run:"), "{text}");
    // In a project.
    f.write("cobaltite.toml", blocks(PAGES[0], "toml")[1]);
    assert_eq!(f.passes("run --project . PROG.cbl"), ("'\n".to_string(), String::new()));
    // The release from which it comes, with the same file.
    assert_eq!(f.passes("run --rules our.toml --dialect MF:VC-2.3-U2 PROG.cbl").0, "\"\n");
    f.write("PROG.cbl", &PROGRAM.replace("OUR-TRACE", "OUR-TRACE\"FULL\""));
    let why = "not supported: the option OUR-TRACE\"FULL\", as a program which is not here writes the trace";
    f.refuses("run --rules our.toml --dialect MF:VC-2.3-U2-OURS PROG.cbl", why);
    f.refuses("run --project . PROG.cbl", why);
}

/// Wherever a release can be named, and in any order of the options; run, check, and what is compiled and translated to Java
/// take it alike.
#[test]
fn naming_a_release_of_a_rule_file() {
    let f = Folder::new("names");
    for options in ["--dialect MF:VC-2.3-U2-OURS --rules our.toml", "--rules our.toml --dialect mf:vc-2.3-u2-ours"] {
        assert_eq!(f.passes(&format!("run {options} PROG.cbl")), ("'\n".to_string(), String::new()), "{options}");
        f.passes(&format!("check {options} PROG.cbl"));
    }
    // The IR is what compile and java go from.
    let ir = |release: &str| f.passes(&format!("ir --rules our.toml --dialect MF:{release} PROG.cbl")).0;
    assert_ne!(ir("VC-2.3-U2-OURS"), ir("VC-2.3-U2"));
    // As the syntax of the file itself.
    f.write("own.toml", "format = 1\nname = 'own'\nextends = ['our.toml']\nsyntax = 'MF:VC-2.3-U2-OURS'\n");
    assert_eq!(f.passes("run --rules own.toml PROG.cbl"), ("'\n".to_string(), String::new()));
    assert_eq!(f.passes("run --rules own.toml --dialect MF:VC-2.3-U2 PROG.cbl").0, "\"\n");
    // A directive of the file from outside the source.
    f.write("PLAIN.cbl", &PROGRAM.replace("      $SET OUR-TRACE\n", ""));
    f.passes("run --rules our.toml --dialect MF:VC-2.3-U2-OURS --directives OUR-TRACE PLAIN.cbl");
    f.refuses("run --dialect MF:VC-2.3-U2 --directives OUR-TRACE PLAIN.cbl", "not supported: the option OUR-TRACE");
    // Without the file there is no such release; with it, the message has it.
    f.refuses("run --dialect MF:VC-2.3-U2-OURS PROG.cbl", "Unknown dialect: MF:VC-2.3-U2-OURS (use ");
    f.refuses("run --rules MF --dialect MF:VC-2.3-U2-OURS PROG.cbl", "Unknown dialect: MF:VC-2.3-U2-OURS (use ");
    f.refuses("run --rules our.toml --dialect MF:VC-2.3-U9 PROG.cbl", ", MF:VC-2.3-U2-OURS).");

    // In a project: `syntax`, `dialect` and an override.
    for source in ["dialect = 'mf'\nsyntax = 'MF:VC-2.3-U2-OURS'\nrules = ['our.toml']", "dialect = 'mf'\n[[override]]\nfiles = 'PROG.cbl'\ndialect = 'MF:VC-2.3-U2-OURS'\nrules = ['our.toml']"] {
        f.write("cobaltite.toml", &format!("[project]\nsources = ['.']\n[source]\n{source}\n"));
        assert_eq!(f.passes("run --project . PROG.cbl"), ("'\n".to_string(), String::new()), "{source}");
    }
    f.write("cobaltite.toml", "[project]\nsources = ['.']\n[source]\ndialect = 'MF:VC-2.3-U2-THEIRS'\nrules = ['our.toml']\n");
    f.refuses("run --project . PROG.cbl", "Unknown dialect: MF:VC-2.3-U2-THEIRS. The rule files add MF:VC-2.3-U2-OURS.");
    f.write("cobaltite.toml", "[project]\nsources = ['.']\n[source]\ndialect = 'MF:VC-2.3-U2-OURS'\n");
    f.refuses("run --project . PROG.cbl", "unknown version in dialect = \"MF:VC-2.3-U2-OURS\"");
}

/// A patch which is not listed is the release before it, with one warning.
#[test]
fn patches_which_are_not_listed() {
    let f = Folder::new("patches");
    f.write("PLAIN.cbl", &PROGRAM.replace("      $SET OUR-TRACE\n", ""));
    let warning = "warning: MF:VC-2.3-U2-HF07 is a patch which is not listed: it is taken as MF:VC-2.3-U2, the release before it.";
    let warns = |arguments: &str| {
        let (out, errors) = f.passes(arguments);
        assert!(out == "\"\n" && errors.starts_with(warning) && errors.matches("warning").count() == 1, "{arguments}: {out}{errors}");
    };
    warns("run --dialect MF:VC-2.3-U2-HF07 PLAIN.cbl");
    warns("run --rules our.toml --dialect MF:VC-2.3-U2-HF07 PLAIN.cbl");
    f.write("hf.toml", "format = 1\nname = 'hf'\nextends = ['MF']\nsyntax = 'MF:VC-2.3-U2-HF07'\n");
    warns("run --rules hf.toml PLAIN.cbl");
    for source in ["dialect = 'MF:VC-2.3-U2-HF07'", "dialect = 'mf'\nsyntax = 'MF:VC-2.3-U2-HF07'", "dialect = 'mf'\nrules = ['hf.toml']"] {
        f.write("cobaltite.toml", &format!("[project]\nsources = ['.']\n[source]\n{source}\n"));
        warns("run --project . PLAIN.cbl");
    }
    // The storage rules are known where those of the release are.
    f.refuses("run --dialect MF:NE-5.1-WP7 PLAIN.cbl", "The storage rules of Micro Focus Net Express 5.1");
    f.write("cobaltite.toml", "[project]\nsources = ['.']\n[source]\ndialect = 'MF:NE-5.1-WP7'\n");
    f.refuses("run --project . PLAIN.cbl", "The storage rules of Micro Focus Net Express 5.1");
    // Listed by a file: no warning.
    f.write("listed.toml", "format = 1\nname = 'listed'\nextends = ['MF']\nvendor = 'MF'\n[release.'VC-2.3-U2-HF07']\nparent = 'VC-2.3-U2'\n");
    assert_eq!(f.passes("run --rules listed.toml --dialect MF:VC-2.3-U2-HF07 PLAIN.cbl"), ("\"\n".to_string(), String::new()));
    for version in ["VC-2.3-U9", "VC-2.3-U9-HF1"] {
        f.refuses(&format!("run --dialect MF:{version} PLAIN.cbl"), &format!("Unknown dialect: MF:{version} (use "));
    }
}

/// `rules` shows the values of the release: `storage.bit` has one only from level 14 on (releases/MF.toml has no storage pages
/// of those before, so the rules are given), and SIZE ERROR differs in Net Express 3.0 (e_tGrNvvqQi1SuyfwFUsHw).
#[test]
fn rules_of_a_release() {
    let f = Folder::new("release");
    let line = |release: &str, key: &str| {
        let (text, _) = f.passes(&format!("rules --rules MF --dialect {release}"));
        text.lines().find(|l| l.split_whitespace().next() == Some(key)).unwrap().split_whitespace().last().unwrap().to_string()
    };
    for (release, bit, bytes) in [("MF:NE-3.0", "?", "\"notrunc-cut\""), ("MF:LEVEL-13", "?", "\"undefined\""), ("MF:VC-3.0", "\"packed\"", "\"undefined\""), ("MF", "\"packed\"", "\"undefined\"")] {
        assert_eq!((line(release, "storage.bit").as_str(), line(release, "run.size-error-bytes").as_str()), (bit, bytes), "{release}");
    }
}

#[test]
fn where_a_rule_is_from() {
    let f = Folder::new("why");
    let json = |arguments: &str| -> serde_json::Value { serde_json::from_str(&f.passes(&format!("rules --json {arguments}")).0).unwrap() };
    let ours = "--rules our.toml --dialect MF:VC-2.3-U2-OURS";
    let one = json(&format!("{ours} --why run.quote"));
    assert_eq!((&one["release"], &one["command"], &one["exit"]), (&"MF:VC-2.3-U2-OURS".into(), &"rules".into(), &0.into()));
    let rule = &one["why"][0];
    assert_eq!((&rule["key"], &rule["value"], rule["evidence"].is_null()), (&"run.quote".into(), &"\"apostrophe\"".into(), true));
    let from = rule["from"].as_array().unwrap();
    assert_eq!((from.len(), &from[0]["line"], &from[0]["since"], &from[0]["comment"]), (2, &12.into(), &"VC-2.3-U2-OURS".into(), &"Our handbook, page 7.".into()));
    assert_eq!((&from[1]["file"], &from[1]["value"], from[1]["since"].is_null()), (&"MF-run".into(), &"\"quotation-mark\"".into(), true));

    // A section: each of its rules, with those which have no value here.
    let section = json("--rules MF --dialect MF:LEVEL-13 --why storage");
    let all = section["why"].as_array().unwrap();
    assert!(all.len() > 10 && all.iter().all(|r| r["key"].as_str().unwrap().starts_with("storage.")));
    let bit = all.iter().find(|r| r["key"] == "storage.bit").unwrap();
    assert!(bit["value"].is_null() && bit["from"][0]["value"] == "\"unknown\"", "{bit}");
    let (text, _) = f.passes("rules --rules MF --dialect MF:LEVEL-13 --why storage.bit");
    assert!(text.contains("\nstorage.bit: no value\n  from MF:"), "{text}");
    // Whether the pages on storage were read, as `checked` of releases/MF.toml says.
    assert!(text.contains("\nThe pages on storage of this release were not read: no difference is known, and it is not checked.\n"), "{text}");
    assert!(section["storage_checked"] == false && one["storage_checked"].is_null());
    assert_eq!(json(&format!("{ours} --why storage.bit"))["storage_checked"], true);

    // A directive, by the name with NO too, also where the storage rules are not known.
    let directive = json(&format!("{ours} --why our-trace"));
    let from = &directive["why"][0]["from"];
    assert_eq!((&directive["why"][0]["directive"], &from[0]["page"], &from[0]["line"], from.as_array().unwrap().len()), (&"OUR-TRACE".into(), &"our handbook, page 12".into(), &14.into(), 1));
    for (key, dialect) in [("CHECKDIV", "MF:VC-2.3-U2"), ("NOCHECKDIV", "MF:NE-5.1")] {
        let (text, _) = f.passes(&format!("rules --dialect {dialect} --why {key}"));
        assert!(text.contains("\nCHECKDIV\n  from directives/MF.toml:") && text.contains("page: HRCDRHCDIR1U") && text.contains("\"ACOS\": this release does not have it, which came with"), "{text}");
    }
    // PRESERVECASE came with 2.1 (HRCDRHCDIRC9).
    let missing = json("--dialect MF:NE-5.1 --why PRESERVECASE");
    assert_eq!(missing["why"][0]["from"][0]["has"], false);
    assert!(missing["why"][0]["from"][0]["missing"].is_string(), "{missing}");

    for (arguments, message) in [
        ("rules --why run.quot", "--why run.quot: no rule, no section of rules and no directive"),
        ("rules --dialect MF:NE-5.1 --why run.quote", "The storage rules of Micro Focus Net Express 5.1"),
        ("rules --why", "Missing value for --why."),
        ("rules --why run.quote PROG.cbl", "rules --why takes no sources: PROG.cbl"),
        ("rules --why run.quote --project .", "--why cannot be used together with --project"),
        ("check --why run.quote PROG.cbl", "--why is only for rules."),
    ] {
        f.refuses(arguments, message);
        assert_eq!(f.command(arguments).0, Some(2), "{arguments}");
    }
}
