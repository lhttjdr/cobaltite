//! Rule files of users which add releases, rules by release and directives (docs/using/rule-files.md, whose example is run
//! here), from the command line and from a project, and `cobaltite rules --why`. What a file can say is tested in
//! crates/cobaltite-rules/tests/user_rule_files.rs.

use std::path::PathBuf;
use std::process::Command;
use std::sync::LazyLock;

/// The guide in its three languages, with LF also where the checkout has CR LF.
static PAGES: LazyLock<[String; 3]> = LazyLock::new(|| {
    [
        include_str!("../../../docs/using/rule-files.md"),
        include_str!("../../../docs/zh/using/rule-files.md"),
        include_str!("../../../docs/ja/using/rule-files.md"),
    ]
    .map(|page| page.replace("\r\n", "\n"))
});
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
        f.write("our.toml", blocks(&PAGES[0], "toml")[0]);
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
        assert!(blocks(&PAGES[0], language).len() == 2 && PAGES.iter().all(|p| blocks(p, language) == blocks(&PAGES[0], language)), "{language}");
    }
    let f = Folder::new("guide");
    let [run, why] = blocks(&PAGES[0], "sh")[..] else { panic!() };
    assert_eq!(f.passes(run.trim().strip_prefix("cobaltite ").unwrap()), ("'\n".to_string(), String::new()));
    let (text, _) = f.passes(why.trim().strip_prefix("cobaltite ").unwrap());
    let path = std::fs::canonicalize(f.0.join("our.toml")).unwrap();
    // Windows gives the path with \\?\ before it, which no message has.
    let path = path.display().to_string();
    let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
    assert!(text.starts_with("For MF:VC-2.3-U2-OURS:\n\nrun.quote = \"apostrophe\"\n  evidence: -\n  from ") && text.contains(&format!("{}:12, from VC-2.3-U2-OURS on\n    Our handbook, page 7.\n", path)), "{text}");
    assert!(text.contains("  in place of \"quotation-mark\" from MF-run:"), "{text}");
    // In a project.
    f.write("cobaltite.toml", blocks(&PAGES[0], "toml")[1]);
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

/// Words by release count for the release which `--dialect` chooses, as for that of a project: there where the release has
/// them, and nowhere else.
#[test]
fn words_of_a_release() {
    let f = Folder::new("words");
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. W.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 TRACE-ITEM PIC X VALUE 'T'.\n       PROCEDURE DIVISION.\n           DISPLAY TRACE-ITEM.\n           STOP RUN.\n";
    f.write("W.cbl", program);
    let file = |since: &str| format!("format = 1\nname = 'w'\nextends = ['MF']\nvendor = 'MF'\n[release.'VC-2.3-U2-OURS']\nparent = 'VC-2.3-U2'\n[since.'{since}'.names.words]\nTRACE-ITEM = 'reserved'\n");
    for (since, release, is_reserved) in [("VC-2.3-U2-OURS", "VC-2.3-U2-OURS", true), ("VC-2.3-U2-OURS", "VC-2.3-U2", false), ("VC-3.0", "VC-2.3-U2", false), ("VC-3.0", "VC-3.0", true)] {
        f.write("words.toml", &file(since));
        f.write("cobaltite.toml", &format!("[project]\nsources = ['.']\n[source]\ndialect = 'MF:{release}'\nstrict = true\nrules = ['words.toml']\n"));
        for arguments in [format!("check --strict --rules words.toml --dialect MF:{release} W.cbl"), "check --project . W.cbl".to_string()] {
            let (code, out, errors) = f.command(&arguments);
            let is_told = format!("{out}{errors}").contains("5:11: TRACE-ITEM is a reserved word of ");
            assert_eq!((is_told, code), (is_reserved, Some(is_reserved.into())), "{since} {release} {arguments}: {out}{errors}");
        }
    }
}

/// `--why` of a directive tells apart what a release has, what it has not, what no page tells (UDI074, HRCDRHCDIR21,
/// GUID-338E190E), and what the file of a user leaves to the built-in one (CHECKDIV"ACOS", HRCDRHCDIR1U).
#[test]
fn whether_a_release_has_a_directive() {
    let f = Folder::new("has");
    let own = "[directive.OUR-MODE]\n[[directive.OUR-MODE.form]]\nvalue = 'FAST'\nnothing = true\n[[directive.CHECKDIV.form]]\nvalue = 'ACOS'\nsince.'VC-3.0' = { has = true }\n";
    f.write("has.toml", &format!("format = 1\nname = 'h'\nextends = ['MF']\nvendor = 'MF'\n{own}"));
    let text = |arguments: &str| f.passes(&format!("rules {arguments}")).0;
    let value = |arguments: &str, file: usize, value: &str| {
        let all: serde_json::Value = serde_json::from_str(&text(&format!("--json {arguments}"))).unwrap();
        all["why"][0]["from"][file]["values"].as_array().unwrap().iter().find(|v| v["value"] == value).unwrap().clone()
    };
    // Said for 3.0 only: before it the file says nothing, and the built-in one holds.
    let before = "--rules has.toml --dialect MF:VC-2.3-U2 --why CHECKDIV";
    let (ours, built_in) = (value(before, 0, "ACOS"), value(before, 1, "ACOS"));
    assert!(ours["has"].is_null() && ours["missing"].is_null() && ours["point"].is_null(), "{ours}");
    assert!(built_in["has"] == false && built_in["missing"].as_str().unwrap().contains("HRCDRHCDIR1U"), "{built_in}");
    assert!(text(before).contains("\"ACOS\": the file does not say whether this release has it\n"), "{}", text(before));
    assert_eq!(value("--rules has.toml --dialect MF:VC-3.0 --why CHECKDIV", 0, "ACOS")["has"], true);
    // A directive of the file alone is there.
    assert_eq!(value("--rules has.toml --dialect MF:VC-3.0 --why OUR-MODE", 0, "FAST")["has"], true);
    // No page tells it.
    let untold = "--dialect MF:VC-2.2 --why COMP-6";
    let three = value(untold, 0, "3");
    assert!(three["has"].is_null() && three["missing"].is_null() && three["point"] == "UDI074" && three["untold"].as_str().unwrap().contains("HRCDRHCDIR21"), "{three}");
    assert!(text(untold).contains("\"3\": no page tells whether this release has it (UDI074), as the page of COMP-6"), "{}", text(untold));
    assert_eq!(value("--dialect MF:VC-2.2-U2 --why COMP-6", 0, "3")["has"], true);
    // A release without the directive has none of its values: ALPHA-LIT-CONT came with 8.0 (GUID-134D0D5E).
    let (before, there) = ("--dialect MF:VC-5.0 --why ALPHA-LIT-CONT", "--dialect MF:VC-8.0 --why ALPHA-LIT-CONT");
    assert_eq!((&value(before, 0, "MARGIN")["has"], &value(there, 0, "MARGIN")["has"]), (&false.into(), &true.into()));
}

/// The same with two files of the user: where the first says that a directive, or one of its values, is not there, the later
/// one, which names only a value, does not say it, and the first one counts, as when the directive is given.
#[test]
fn whether_a_release_has_a_directive_of_two_files() {
    let f = Folder::new("has-two");
    let head = |name: &str| format!("format = 1\nname = '{name}'\nvendor = 'MF'\n");
    f.write("b.toml", &(head("b") + "[directive.OUR-MODE]\n[[directive.OUR-MODE.form]]\nvalue = 'FAST'\nnothing = true\n"));
    f.write("PLAIN.cbl", &PROGRAM.replace("OUR-TRACE", "OUR-MODE\"FAST\""));
    let of_directive = "[why]\ngone = 'which we took out'\n[directive.OUR-MODE]\nhas = false\nwhy = 'gone'\n";
    let of_value = "[why]\ngone = 'which we took out'\n[directive.OUR-MODE]\n[[directive.OUR-MODE.form]]\nvalue = 'FAST'\nhas = false\nwhy = 'gone'\nnothing = true\n";
    for (first, is_whole) in [(of_directive, true), (of_value, false)] {
        f.write("a.toml", &format!("{}extends = ['MF']\n{first}", head("a")));
        let rules = "--rules a.toml,b.toml --dialect MF:VC-3.0";
        f.refuses(&format!("run {rules} PLAIN.cbl"), "the option OUR-MODE\"FAST\", which we took out");
        let document: serde_json::Value = serde_json::from_str(&f.passes(&format!("rules --json {rules} --why OUR-MODE")).0).unwrap();
        let from = document["why"][0]["from"].as_array().unwrap();
        let fast = |file: usize| from[file]["values"].as_array().unwrap().iter().find(|v| v["value"] == "FAST").cloned();
        assert!(from.len() == 2 && from[0]["file"].as_str().unwrap().ends_with("b.toml"), "{document}");
        assert!(from[0]["has"].is_null() && fast(0).unwrap()["has"].is_null(), "{document}");
        match is_whole {
            true => assert!(from[1]["has"] == false && from[1]["missing"] == "which we took out", "{document}"),
            false => assert!(from[1]["has"] == true && fast(1).unwrap()["has"] == false, "{document}"),
        }
        // Alone, a file has what it names.
        let alone: serde_json::Value = serde_json::from_str(&f.passes("rules --json --rules MF,b.toml --dialect MF:VC-3.0 --why OUR-MODE").0).unwrap();
        assert_eq!(alone["why"][0]["from"][0]["has"], true, "{alone}");
    }
}

/// What is told of the settings is in the documents too, and once, also where a release is given twice: `position` is null, as
/// it is of no file (docs/using/json.md). Standard error has it as without --json.
#[test]
fn what_is_told_of_a_patch_in_json() {
    let f = Folder::new("json");
    f.write("PLAIN.cbl", &PROGRAM.replace("      $SET OUR-TRACE\n", ""));
    let text = "MF:VC-2.3-U2-HF07 is a patch which is not listed: it is taken as MF:VC-2.3-U2, the release before it.";
    f.write("cobaltite.toml", "[project]\nsources = ['.']\n[source]\ndialect = 'MF:VC-2.3-U2-HF07'\n");
    for command in ["check", "lint", "run"] {
        for options in ["--dialect MF:VC-2.3-U2-HF07", "--dialect MF:VC-2.3-U2-HF07 --dialect MF:VC-2.3-U2-HF07", "--project ."] {
            let (out, errors) = f.passes(&format!("{command} --json {options} PLAIN.cbl"));
            let document: serde_json::Value = serde_json::from_str(&out).unwrap();
            let told: Vec<_> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.dialect.patch-unlisted").collect();
            assert_eq!(told.len(), 1, "{command} {options}: {out}");
            assert_eq!((&told[0]["severity"], &told[0]["kind"], &told[0]["position"]), (&"warning".into(), &"uncertain".into(), &serde_json::Value::Null));
            assert!(told[0]["text"].as_str().unwrap().starts_with(text), "{}", told[0]);
            assert_eq!(errors.matches(text).count(), 1, "{command} {options}: {errors}");
            let (out, _) = f.passes(&format!("{command} --json --dialect MF:VC-2.3-U2 PLAIN.cbl"));
            assert!(!out.contains("patch-unlisted"), "{out}");
        }
    }
    // It comes before those of the files, and in lint those of check have their IDs too.
    f.write("WRONG.cbl", &PROGRAM.replace("      $SET OUR-TRACE\n", "").replace("DISPLAY QUOTE", "MOVE 1 TO NOWHERE"));
    for command in ["check", "lint"] {
        let (_, out, errors) = f.command(&format!("{command} --json --dialect MF:VC-2.3-U2-HF07 WRONG.cbl"));
        let document: serde_json::Value = serde_json::from_str(&out).unwrap();
        let ids: Vec<&str> = document["diagnostics"].as_array().unwrap().iter().map(|d| d["id"].as_str().expect("an ID")).collect();
        assert!(ids[0] == "check.dialect.patch-unlisted" && ids[1..].contains(&"check.names.undefined"), "{command}: {ids:?}");
        // Standard error has nothing else.
        assert!(errors.lines().count() == 1 && errors.contains(text), "{command}: {errors}");
    }
}

/// `--why` has one place for a rule at each release, in whichever way each part of the file spells it; a file with both ways
/// at one release is refused, and nothing is shown.
#[test]
fn why_of_a_rule_in_two_spellings() {
    let f = Folder::new("spellings");
    let file = |outside: &str| f.write("two.toml", &format!("format = 1\nname = 't'\nextends = ['MF']\nvendor = 'MF'\n[storage.usage]\n{outside}[since.'VC-3.0'.storage.usage]\nCOMP-N = 6\n"));
    file("COMPUTATIONAL-N = 8\n");
    for (release, value, line) in [("VC-2.3", "8", 6), ("VC-3.0", "6", 8)] {
        let document: serde_json::Value = serde_json::from_str(&f.passes(&format!("rules --json --rules two.toml --dialect MF:{release} --why storage.usage.COMP-N")).0).unwrap();
        let rule = &document["why"][0];
        assert_eq!((&rule["value"], &rule["from"][0]["value"], &rule["from"][0]["line"]), (&value.into(), &value.into(), &line.into()), "{release}: {document}");
    }
    file("COMP-N = 5\nCOMPUTATIONAL-N = 8\n");
    for command in ["rules --why storage.usage.COMP-N", "run PROG.cbl"] {
        f.refuses(&format!("{command} --rules two.toml --dialect MF:VC-2.3"), "two.toml, line 7: storage.usage.COMPUTATIONAL-N is there twice, also as storage.usage.COMP-N");
    }
}

/// A directive of a user counts in `cobol.dir` and in a file which DIRECTIVES names (HHBUCHCOMP09), as in the source.
#[test]
fn a_directive_of_a_user_in_a_directive_file() {
    let f = Folder::new("directive-file");
    f.write("PLAIN.cbl", &PROGRAM.replace("      $SET OUR-TRACE\n", ""));
    let why = "not supported: the option OUR-TRACE\"FULL\", as a program which is not here writes the trace";
    for (file, more) in [("cobol.dir", ""), ("our.dir", "--directives DIRECTIVES\"our.dir\" ")] {
        f.write(file, "OUR-TRACE\n");
        f.passes(&format!("run --rules our.toml --dialect MF:VC-2.3-U2-OURS {more}PLAIN.cbl"));
        f.refuses(&format!("run --dialect MF:VC-2.3-U2 {more}PLAIN.cbl"), "not supported: the option OUR-TRACE");
        f.write(file, "OUR-TRACE\"FULL\"\n");
        f.refuses(&format!("run --rules our.toml --dialect MF:VC-2.3-U2-OURS {more}PLAIN.cbl"), why);
        std::fs::remove_file(f.0.join(file)).unwrap();
    }
}

/// The commands which only read a program take the rule file and its release, from the options and from a project: lint knows
/// its directive, and the release is read as the one from which it comes. Without the file, and with a mistake in it, they stop.
/// `analyze` takes both from its project only, and tells a mistake in the file as the error of each unit.
#[test]
fn lint_flow_analyze_and_format_with_a_rule_file() {
    let f = Folder::new("readers");
    f.write("cobaltite.toml", blocks(&PAGES[0], "toml")[1]);
    f.write("wrong.toml", "format = 1\nname = 'wrong'\nextends = ['MF']\n[run]\nquot = 'x'\n");
    let of_the_guide = blocks(&PAGES[0], "toml")[1];
    for command in ["lint", "flow", "format --check", "analyze --compress none -o graph"] {
        let is_of_project = command.starts_with("analyze");
        // The command with these options, for analyze with a project which has them.
        let with = |dialect: &str, rules: &str| {
            if is_of_project {
                f.write("cobaltite.toml", &format!("[project]\nsources = ['.']\n[source]\ndialect = '{dialect}'\nrules = [{}]\n", if rules.is_empty() { String::new() } else { format!("'{rules}'") }));
                return command.to_string();
            }
            format!("{command}{} --dialect {dialect} PROG.cbl", if rules.is_empty() { String::new() } else { format!(" --rules {rules}") })
        };
        let of_parent = f.passes(&with("MF:VC-2.3-U2", ""));
        // The files of the graph, but for the manifest and what is kept of each unit, which have the options.
        let graph = || -> Vec<(String, Vec<u8>)> {
            let mut left = vec![f.0.join("graph")];
            let mut all = Vec::new();
            while let Some(path) = left.pop().filter(|_| command.starts_with("analyze")) {
                match std::fs::read_dir(&path) {
                    Ok(entries) => left.extend(entries.map(|e| e.unwrap().path())),
                    Err(_) if path.ends_with("manifest.json") || path.parent().is_some_and(|p| p.ends_with("units")) => {}
                    Err(_) => all.push((path.strip_prefix(&f.0).unwrap().to_string_lossy().into_owned(), std::fs::read(&path).unwrap())),
                }
            }
            all.sort();
            all
        };
        let mut graph_of_parent = graph();
        // The program has the directive which its release does not know, and nothing else is different.
        let refused = r#""refused_options":["not supported: the option OUR-TRACE"],"#;
        for (_, bytes) in graph_of_parent.iter_mut().filter(|(name, _)| name.ends_with("graph.ndjson")) {
            let text = String::from_utf8(std::mem::take(bytes)).unwrap();
            assert!(text.contains(refused), "{command}: {text}");
            *bytes = text.replace(refused, "").into_bytes();
        }
        assert_eq!(graph_of_parent.iter().any(|(name, bytes)| name.ends_with("graph.ndjson") && !bytes.is_empty()), command.starts_with("analyze"), "{command}: {:?}", graph_of_parent.iter().map(|(name, _)| name).collect::<Vec<_>>());
        let is_refused = format!("{}{}", of_parent.0, of_parent.1).contains("not supported: the option OUR-TRACE");
        assert_eq!(is_refused, command == "lint", "{command}: {of_parent:?}");
        // flow takes no project.
        for by_project in if command == "flow" { &[false][..] } else { &[false, true] } {
            let options = if *by_project {
                f.write("cobaltite.toml", of_the_guide);
                format!("{command} --project .{}", if is_of_project { "" } else { " PROG.cbl" })
            } else {
                with("MF:VC-2.3-U2-OURS", "our.toml")
            };
            let ours = f.passes(&options);
            assert!(!format!("{}{}", ours.0, ours.1).contains("OUR-TRACE"), "{options}: {ours:?}");
            let differ: Vec<_> = graph().into_iter().filter(|file| !graph_of_parent.contains(file)).map(|(name, bytes)| (name, String::from_utf8_lossy(&bytes).chars().take(2000).collect::<String>())).collect();
            assert!(differ.is_empty(), "{options}: {differ:?}");
            assert!(command == "lint" || ours.0 == of_parent.0, "{options}: {ours:?}, {of_parent:?}");
        }
        let unknown = if is_of_project { "unknown version in dialect = \"MF:VC-2.3-U2-OURS\"" } else { "Unknown dialect: MF:VC-2.3-U2-OURS" };
        f.refuses(&with("MF:VC-2.3-U2-OURS", ""), unknown);
        let (wrong, message) = (with("MF:VC-2.3-U2", "wrong.toml"), "wrong.toml, line 5: run.quot is not a rule");
        if !is_of_project {
            f.refuses(&wrong, message);
            continue;
        }
        // Each unit has the error, here and in the manifest, and nothing of it is in the graph.
        let (_, out, errors) = f.command(&wrong);
        assert!(out.is_empty() && errors.contains(message), "{wrong}: {out}{errors}");
        assert!(std::fs::read_to_string(f.0.join("graph/manifest.json")).unwrap().contains(message));
        assert!(graph().iter().all(|(name, bytes)| !name.ends_with("graph.ndjson") || !String::from_utf8_lossy(bytes).contains("statement:PROG")));
    }
}
