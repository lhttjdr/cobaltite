//! Rule files of users which add to the built-in data: releases, values by release and directives, with the keys of the
//! built-in files (docs/using/rule-files.md). The cases are those of design/cases/user-rule-files.tsv.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_rules::options::{Line, Place, Settings};
use cobaltite_rules::{Evidence, RuleError, Rules, SizeErrors};

/// A folder of its own for each test, with these files.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let folder = std::env::temp_dir().join(format!("cobaltite-user-rules-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for (file, text) in files {
            std::fs::write(folder.join(file), text).unwrap();
        }
        Folder(folder)
    }

    fn load(&self, names: &[&str]) -> Result<Arc<Rules>, RuleError> {
        Rules::load(&names.iter().map(|n| n.to_string()).collect::<Vec<_>>(), &self.0).map(Arc::new)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const HEAD: &str = "format = 1\nname = 'our'\nextends = ['MF']\nvendor = 'MF'\n";
const OURS: &str = "[release.'VC-2.3-U2-OURS']\nparent = 'VC-2.3-U2'\ntitle = 'Visual COBOL 2.3 Update 2 as we run it'\n";

/// One file after [`HEAD`], loaded.
fn load(name: &str, text: &str) -> Result<Arc<Rules>, (String, Option<u32>)> {
    Folder::new(name, &[("our.toml", &format!("{HEAD}{text}"))]).load(&["our.toml"]).map_err(|e| (e.message, e.line))
}

fn address(rules: &Rules) -> Option<u64> {
    rules.storage.address.map(|a| a as u64)
}

/// A release of the user is that from which it comes, but for what the files of users say of it.
#[test]
fn a_release_of_the_user() {
    let rules = load("release", &format!("{OURS}[release.'VC-2.3-U2-LATER']\nparent = 'VC-2.3-U2-OURS'\n[release.'VC-2.3-U2-OTHER']\nparent = 'VC-2.3-U2'\n[since.'VC-2.3-U2-OURS'.storage]\naddress = 8\n")).unwrap();
    // Without a version these are the last release, which does not come from it.
    assert_eq!((rules.syntax.as_deref(), rules.own_release.as_deref(), address(&rules)), (Some("MF"), None, Some(4)));
    for (name, own, wanted) in [("mf:vc-2.3-u2-ours", Some("VC-2.3-U2-OURS"), 8), ("MF:VC-2.3-U2-LATER", Some("VC-2.3-U2-LATER"), 8), ("MF:VC-2.3-U2-OTHER", Some("VC-2.3-U2-OTHER"), 4), ("MF:VC-2.3-U2", None, 4), ("MF:VC-3.0", None, 4), ("MF:LEVEL-18", None, 4)] {
        let there = rules.with_syntax(name);
        assert_eq!((there.own_release.as_deref(), address(&there)), (own, Some(wanted)), "{name}");
        // All else is as at the release from which it comes.
        if own.is_some() {
            assert_eq!((there.syntax.as_deref(), there.level_of_micro_focus()), (Some("MF:VC-2.3-U2"), Some(18)), "{name}");
            assert_eq!(there.assigned_word_is_file(), Some("Visual COBOL and Enterprise Developer 2.3 Update 2"), "{name}");
        }
        // And back: the values of one release do not stay at another.
        assert_eq!(address(&there.with_syntax("MF:VC-2.3-U1")), Some(4), "{name}");
        assert_eq!(address(&there.with_syntax("MF:VC-2.3-U2-OURS")), Some(8), "{name}");
    }
    assert_eq!(rules.with_syntax("MF:VC-2.3-U2-OURS").full_release().as_deref(), Some("MF:VC-2.3-U2-OURS"));
    // A file can name its own release as its syntax.
    let rules = load("release-syntax", &format!("syntax = 'MF:VC-2.3-U2-OURS'\n{OURS}[since.'VC-2.3-U2-OURS'.storage]\naddress = 8\n")).unwrap();
    assert_eq!((rules.syntax.as_deref(), rules.own_release.as_deref(), address(&rules)), (Some("MF:VC-2.3-U2"), Some("VC-2.3-U2-OURS"), Some(8)));
    assert_eq!(address(&rules.with_syntax("MF:VC-2.3-U2")), Some(4));
    // No other rules know it.
    assert!(Rules::of(cobaltite_rules::Dialect::MicroFocus).named_release("MF:VC-2.3-U2-OURS").is_none());
}

#[test]
fn mistakes_in_a_release() {
    for (text, message, line) in [
        ("[release.X]\n", "the release X must have a parent", Some(5)),
        ("[release.X]\nparent = 'VC-99'\n", "the parent of X is VC-99, which is no release of MF before it", Some(5)),
        ("[release.X]\nparent = 'Y'\n[release.Y]\nparent = 'VC-3.0'\n", "the parent of X is Y, which is no release of MF before it", Some(5)),
        ("[release.X]\nparent = 'LEVEL-18'\n", "the parent of X is LEVEL-18, which is no release of MF before it", Some(5)),
        ("[release.'vc-3.0']\nparent = 'VC-2.3-U2'\n", "the release vc-3.0 is there already: MF has it", Some(5)),
        ("[release.LEVEL-18]\nparent = 'VC-2.3-U2'\n", "the release LEVEL-18 is there already: MF has it", Some(5)),
        ("[release.X]\nparent = 'VC-3.0'\n[release.x]\nparent = 'VC-3.0'\n", "the release x is there twice", Some(7)),
        ("[release.X]\nparent = 'VC-3.0'\nlevel = 19\n", "a release of a rule file cannot have level: it has that of its parent", Some(7)),
        ("[release.X]\nparent = 'VC-3.0'\nwords = '3.0'\n", "a release of a rule file cannot have words: it has that of its parent", Some(7)),
        ("[release.X]\nstands-for = 'VC-3.0'\n", "a release of a rule file cannot have stands-for: only the built-in files have other names for a release", Some(6)),
        ("[release.X]\nparent = 'VC-3.0'\nwas = '3'\n", "a release of a rule file cannot have was: only the built-in files have other names for a release", Some(7)),
        ("[release.X]\nparent = 'VC-3.0'\nchecked = { storage = 'x' }\n", "a release of a rule file cannot have checked: the rules of a file hold at every release", Some(7)),
        ("[release.X]\nparents = 'VC-3.0'\n", "a release has no parents", Some(6)),
        ("[release.X]\nparent = 3\n", "parent of X must be a text", Some(6)),
        ("[release.'A:B']\nparent = 'VC-3.0'\n", "the name of a release has letters, digits, hyphens and periods: \"A:B\"", Some(5)),
        ("release = 3\n", "release must be a table", Some(5)),
    ] {
        assert_eq!(load("release-mistakes", text).unwrap_err(), (message.to_string(), line), "{text}");
    }
    // An old name (`was`) is not free for another release.
    let e = load("release-old-name", "[release.'12']\nparent = 'VC-3.0'\n").unwrap_err();
    assert!(e.0.starts_with("12 is the old name of MF:") && e.1 == Some(5), "{e:?}");
}

/// `since` of a user holds from its release on, over the built-in values and those of the file itself.
#[test]
fn values_by_release_of_the_user() {
    let at = |rules: &Arc<Rules>, release: &str| rules.with_syntax(&format!("MF:{release}"));
    // The rule has no value of its own before: what is built in holds there (e_tGrNvvqQi1SuyfwFUsHw: NE-3.0 to NE-4.0 differ).
    let rules = load("since", "[since.'VC-3.0'.run]\nsize-error-bytes = 'cut'\n[since.'VC-5.0'.run]\nsize-error-bytes = 'undefined'\n").unwrap();
    for (release, wanted) in [("NE-3.1", SizeErrors::NotruncCut), ("VC-2.3-U2", SizeErrors::Undefined), ("VC-3.0", SizeErrors::Cut), ("LEVEL-19", SizeErrors::Cut), ("VC-5.0", SizeErrors::Undefined), ("VC-12.0", SizeErrors::Undefined)] {
        assert_eq!(at(&rules, release).run.bytes_size_errors, Some(wanted), "{release}");
    }
    // With one, that holds before, also where it is what is built in for the last release.
    let rules = load("since-first", "[run]\nsize-error-bytes = 'undefined'\n[since.'level 19'.run]\nsize-error-bytes = 'cut'\n").unwrap();
    for (release, wanted) in [("NE-3.1", SizeErrors::Undefined), ("VC-2.3-U2", SizeErrors::Undefined), ("VC-4.0", SizeErrors::Cut), ("VC-12.0", SizeErrors::Cut)] {
        assert_eq!(at(&rules, release).run.bytes_size_errors, Some(wanted), "{release}");
    }
    assert_eq!(rules.run.bytes_size_errors, Some(SizeErrors::Cut));
    // "unknown" takes a value back.
    let rules = load("since-unknown", "[since.'VC-3.0'.storage]\naddress = 'unknown'\n").unwrap();
    assert_eq!((address(&rules), address(&at(&rules, "VC-2.3"))), (None, Some(4)));
    assert!(rules.missing().contains(&"storage.address") && !at(&rules, "VC-2.3").missing().contains(&"storage.address"));
}

/// One rule is one rule, in whichever way each part of the file spells it: a usage with COMP or COMPUTATIONAL, and the two
/// kinds of `compare` in either order.
#[test]
fn one_rule_in_two_spellings() {
    for (section, a, b, key, values) in [("storage.usage", "COMPUTATIONAL-N", "COMP-N", "storage.usage.COMP-N", ["8", "5", "6"]), ("compare", "index.alphabetic", "alphabetic.index", "compare.alphabetic.index", ["true", "false", "true"])] {
        for (first, second, third) in [(a, b, a), (b, a, b), (a, a, b)] {
            let text = format!("[{section}]\n{first} = {}\n[since.'VC-3.0'.{section}]\n{second} = {}\n[since.'VC-5.0'.{section}]\n{third} = {}\n", values[0], values[1], values[2]);
            let rules = load("spellings", &text).unwrap();
            for (release, value) in ["VC-2.3", "VC-3.0", "VC-5.0"].iter().zip(values) {
                assert_eq!(rules.with_syntax(&format!("MF:{release}")).known[key].value, value, "{release}: {text}");
            }
        }
        let twice = format!("[since.'VC-3.0'.{section}]\n{a} = {}\n{b} = {}\n", values[0], values[1]);
        assert_eq!(load("spelled-twice", &twice).unwrap_err(), (format!("{section}.{b} is there twice, also as {section}.{a}"), Some(7)));
        // Outside `since` too, with and without another value under it.
        for since in [String::new(), format!("[since.'VC-3.0'.{section}]\n{a} = {}\n", values[2])] {
            let twice = format!("[{section}]\n{a} = {}\n{b} = {}\n{since}", values[0], values[1]);
            // Without `vendor`, which a file has for `since` only.
            let head = if since.is_empty() { HEAD.replace("vendor = 'MF'\n", "") } else { HEAD.to_string() };
            let e = Folder::new("spelled-outside", &[("our.toml", &format!("{head}{twice}"))]).load(&["our.toml"]).unwrap_err();
            assert_eq!((e.message, e.line), (format!("{section}.{b} is there twice, also as {section}.{a}"), Some(if since.is_empty() { 6 } else { 7 })), "{twice}");
        }
    }
}

#[test]
fn mistakes_in_values_by_release() {
    for (text, message, line) in [
        ("[since.'VC-99'.run]\nquote = 'x'\n", "since of the file names VC-99, which is no release of MF", Some(5)),
        ("[since.LEVEL-18.storage]\naddress = 8\n", "since of the file names LEVEL-18, which only stands for a release: give that release, or \"level 18\"", Some(5)),
        ("[since.'level 99'.storage]\naddress = 8\n", "since of the file names \"level 99\", which no release has", Some(5)),
        ("[since.'VC-3.0'.storage]\naddress = 8\n[since.'VC-2.3'.storage]\naddress = 6\n", "since of the file must be in the order of the releases, but VC-2.3 is not after the one before it", Some(7)),
        ("[since.'VC-3.0'.storage]\nadress = 8\n", "storage.adress is not a rule", Some(6)),
        ("[since.'VC-3.0'.storage]\naddress = 'x'\n", "storage.address must be a number of bytes", Some(6)),
        ("[since.'VC-3.0']\nplatform = 'unix'\n", "platform cannot differ by release", Some(6)),
        ("", "a file has vendor only for since, release and directive", Some(4)),
        ("[why]\na = 'x'\n", "a file has vendor only for since, release and directive", Some(4)),
    ] {
        assert_eq!(load("since-mistakes", text).unwrap_err(), (message.to_string(), line), "{text}");
    }
    let whole = |name: &str, text: &str| Folder::new(name, &[("our.toml", text)]).load(&["our.toml"]).unwrap_err();
    for (text, message, line) in [
        ("format = 1\nname = 'x'\nextends = ['MF']\n[since.'VC-3.0'.storage]\naddress = 8\n", "a file with since must have vendor, whose releases it names", Some(4)),
        ("format = 1\nname = 'x'\n[release.X]\nparent = 'VC-3.0'\n", "a file with release must have vendor, whose releases it names", Some(3)),
        ("format = 1\nname = 'x'\n[directive.X]\npage = 'x'\n", "a file with directive must have vendor, whose releases it names", Some(3)),
        ("format = 1\nname = 'x'\nvendor = 'GC'\n[since.'3.2'.storage]\naddress = 8\n", "vendor must be one of FUJITSU, IBM, ISO, MF", Some(3)),
        ("", "a rule file must say which format it has: format = 1", None),
        ("format = 1\n", "a rule file must have a name", None),
        ("format = 2\n", "this file has format 2, for which a newer version of Cobaltite is needed", Some(1)),
    ] {
        let e = whole("whole-mistakes", text);
        assert_eq!((e.message.as_str(), e.line), (message, line), "{text}");
    }
    assert_eq!(whole("no-toml", "format = 1\nname = \n").line, Some(2));
    // The syntax tells which release is meant, so the vendor must be that of the syntax.
    let e = whole("no-syntax", "format = 1\nname = 'x'\nvendor = 'MF'\n[since.'VC-3.0'.storage]\naddress = 8\n");
    assert!(e.message.ends_with("our.toml names releases of MF, but these rules have no syntax: extend MF, or give syntax = \"MF\""), "{e}");
    let e = whole("other-syntax", "format = 1\nname = 'x'\nextends = ['GC']\nvendor = 'MF'\n[since.'VC-3.0'.storage]\naddress = 8\n");
    assert!(e.message.ends_with("our.toml names releases of MF, but the syntax of these rules is GC"), "{e}");
}

/// Several files: the later one counts, and can name the releases of those before it.
#[test]
fn several_files() {
    let a = format!("{HEAD}{OURS}[since.'VC-2.3-U2-OURS'.storage]\naddress = 8\n");
    let b = "format = 1\nname = 'b'\nvendor = 'MF'\n[since.'VC-2.3-U2-OURS'.storage]\naddress = 6\n";
    let folder = Folder::new(
        "several",
        &[
            ("a.toml", &a),
            ("b.toml", b),
            ("same.toml", &format!("format = 1\nname = 'same'\nvendor = 'MF'\n{OURS}")),
            ("one.toml", "format = 1\nname = 'one'\nextends = ['a.toml']\n"),
            ("two.toml", "format = 1\nname = 'two'\nextends = ['a.toml']\n"),
            ("ibm.toml", "format = 1\nname = 'ibm'\nvendor = 'IBM'\n[since.'6.3'.storage]\naddress = 4\n"),
            ("circle.toml", "format = 1\nname = 'circle'\nextends = ['circle.toml']\n"),
        ],
    );
    let at = |names: &[&str]| address(&folder.load(names).unwrap().with_syntax("MF:VC-2.3-U2-OURS"));
    assert_eq!((at(&["a.toml"]), at(&["a.toml", "b.toml"]), at(&["one.toml", "two.toml"])), (Some(8), Some(6), Some(8)));
    let error = |names: &[&str]| folder.load(names).unwrap_err();
    // Before the file which adds the release there is none.
    let e = error(&["b.toml", "a.toml"]);
    assert_eq!((e.message.as_str(), e.line), ("since of the file names VC-2.3-U2-OURS, which is no release of MF", Some(4)));
    let e = error(&["a.toml", "same.toml"]);
    assert!(e.message.starts_with("the release VC-2.3-U2-OURS is there already, in ") && e.message.ends_with("a.toml") && e.line == Some(4), "{e}");
    let e = error(&["a.toml", "ibm.toml"]);
    assert!(e.message.starts_with("vendor is IBM, but ") && e.message.ends_with("a.toml, which is read with this file, has MF") && e.line == Some(3), "{e}");
    assert!(error(&["circle.toml"]).message.ends_with("circle.toml extends itself"));
    assert!(folder.load(&["not-there.toml"]).is_err());
}

/// A later file which extends MF brings the built-in values once more, over those of the file before it; without `extends` it
/// says only what is in it (docs/using/rule-files.md).
#[test]
fn a_later_file_with_and_without_extends() {
    let folder = Folder::new(
        "extends",
        &[
            ("a.toml", "format = 1\nname = 'a'\nextends = ['MF']\n[run]\nquote = 'apostrophe'\n"),
            ("with.toml", "format = 1\nname = 'with'\nextends = ['MF']\n[storage]\naddress = 8\n"),
            ("without.toml", "format = 1\nname = 'without'\n[storage]\naddress = 8\n"),
        ],
    );
    for (later, quote) in [("with.toml", "\"quotation-mark\""), ("without.toml", "\"apostrophe\"")] {
        let rules = folder.load(&["a.toml", later]).unwrap();
        assert_eq!((rules.known["run.quote"].value.as_str(), address(&rules)), (quote, Some(8)), "{later}");
    }
}

/// A file which is not UTF-8 is named, and nothing of it counts.
#[test]
fn a_file_which_is_not_utf_8() {
    let folder = Folder::new("bytes", &[]);
    std::fs::write(folder.0.join("our.toml"), b"format = 1\nname = '\x83\x4b'\n").unwrap();
    let e = folder.load(&["our.toml"]).unwrap_err();
    assert!(e.to_string().contains("our.toml: stream did not contain valid UTF-8"), "{e}");
}

/// What a file which has none of these keys means: the values which it gives hold at every release, and its own `syntax` gives
/// the others those of that release.
#[test]
fn files_without_releases() {
    let folder = Folder::new(
        "plain",
        &[
            ("bit.toml", "format = 1\nname = 'bit'\nextends = ['MF']\n[storage]\nbit = 'packed'\n"),
            ("old.toml", "format = 1\nname = 'old'\nextends = ['MF']\nsyntax = 'MF:NE-3.0'\n"),
        ],
    );
    // The value of the last release, given by a file, is no longer taken for the built-in one.
    let bit = folder.load(&["bit.toml"]).unwrap().with_syntax("MF:SX-2.2");
    assert_eq!(bit.known["storage.bit"].value, "\"packed\"");
    assert!(bit.storage.bit.is_some() && bit.storage.signed_binary.as_ref().unwrap().get(19).is_none());
    let old = folder.load(&["old.toml"]).unwrap();
    assert_eq!(*old, Rules { name: "old".into(), layers: old.layers.clone(), ..(*Rules::of(cobaltite_rules::Dialect::MicroFocus).with_syntax("MF:NE-3.0")).clone() });
    assert_eq!((old.run.bytes_size_errors, old.storage.bit.is_none()), (Some(SizeErrors::NotruncCut), true));
}

/// A patch which is not listed is the release before it, with a warning (`patches` in releases/MF.toml).
#[test]
fn patches_which_are_not_listed() {
    let mf = Rules::of(cobaltite_rules::Dialect::MicroFocus);
    for (name, wanted) in [("MF:NE-5.1-WP7", "MF:NE-5.1"), ("mf:vc-2.3-u2-hf07", "MF:VC-2.3-U2"), ("MF:VC-8.0-PU3-HF1", "MF:VC-8.0")] {
        let named = mf.named_release(name).unwrap();
        assert_eq!((named.syntax.as_str(), named.own.as_deref()), (wanted, None), "{name}");
        assert_eq!(named.warning.unwrap(), format!("{name} is a patch which is not listed: it is taken as {wanted}, the release before it. A rule file can add it with [release] and say what differs."));
        assert_eq!(mf.with_syntax(name).syntax.as_deref(), Some(wanted));
    }
    for name in ["MF:VC-2.3-U9", "MF:VC-2.3-U9-HF1", "MF:LEVEL-18-HF1", "MF:VC-2.3-HF", "MF:VC-2.3-HFX", "MF:HF1", "IBM:6.4-HF1", "GC:3.2"] {
        assert!(mf.named_release(name).is_none(), "{name}");
    }
    let rules = load("patch-listed", "syntax = 'MF:VC-2.3-U2-HF07'\n[release.'VC-2.3-U2-HF07']\nparent = 'VC-2.3-U2'\n").unwrap();
    assert_eq!((rules.own_release.as_deref(), rules.syntax_warning()), (Some("VC-2.3-U2-HF07"), None));
    let rules = load("patch-syntax", "syntax = 'MF:VC-2.3-U2-HF07'\n[since.'VC-3.0'.storage]\naddress = 8\n").unwrap();
    assert_eq!((rules.syntax.as_deref(), rules.own_release.as_deref()), (Some("MF:VC-2.3-U2"), None));
    assert!(rules.syntax_warning().unwrap().starts_with("MF:VC-2.3-U2-HF07 is a patch"));
}

fn given(rules: &Arc<Rules>, line: &str, place: Place) -> (Settings, Vec<String>) {
    let mut settings = Settings::new(rules.clone());
    let refused = settings.apply_in_source(&Line::Set(line.into()), place).0;
    (settings, refused)
}

/// A directive which Cobaltite does not know does what the file says, by release; one which it knows is there where the file
/// says so, and does what it always does.
#[test]
fn directives_of_the_user() {
    let text = format!(
        "{OURS}[why]\nours = 'which only our release has'\nacos = 'which our release lost'\n\
         [directive.OUR-MODE]\npage = 'our handbook, 3'\nhas = false\nwhy = 'ours'\nsince.'VC-2.3-U2-OURS' = {{ has = true }}\n\
         [[directive.OUR-MODE.form]]\nplain = true\nrules = {{ 'run.division-by-zero' = 'dividend' }}\n\
         [[directive.OUR-MODE.form]]\nno = true\nnothing = true\n\
         [[directive.OUR-MODE.form]]\nvalue = ['FAST', 'SLOW']\nrefused = 'as no program here has it'\n\
         [[directive.OUR-MODE.form]]\nvalue = 'OUTSIDE'\noutside-only = 'in the source, by our handbook'\n\
         [directive.TRUNC-INC]\nhas = false\nwhy = 'acos'\n\
         [[directive.CHECKDIV.form]]\nvalue = 'ACOS'\nsince.'VC-2.3-U2-OURS' = {{ has = true }}\n"
    );
    let rules = load("directives", &text).unwrap();
    let ours = rules.with_syntax("MF:VC-2.3-U2-OURS");
    for line in ["OUR-MODE", "OURMODE"] {
        for place in [Place::Outside, Place::BeforeAll] {
            let (settings, refused) = given(&ours, line, place);
            assert_eq!((refused, settings.rules.known["run.division-by-zero"].value.as_str()), (vec![], "\"dividend\""), "{line}");
            assert_eq!(settings.rules.known["run.division-by-zero"].evidence, Some(Evidence::Manual));
        }
    }
    let refused = |rules: &Arc<Rules>, line: &str, place: Place| given(rules, line, place).1;
    assert!(refused(&ours, "NOOUR-MODE", Place::BeforeAll).is_empty());
    assert_eq!(refused(&ours, "OUR-MODE\"FAST\"", Place::BeforeAll), ["not supported: the option OUR-MODE\"FAST\", as no program here has it"]);
    assert!(refused(&ours, "OUR-MODE\"OUTSIDE\"", Place::Outside).is_empty());
    assert!(refused(&ours, "OUR-MODE\"OUTSIDE\"", Place::BeforeAll)[0].contains("by our handbook"));
    // A form of which the file says nothing.
    assert_eq!(refused(&ours, "OUR-MODE\"MORE\"", Place::BeforeAll), ["not supported: the option OUR-MODE\"MORE\""]);
    // Other releases do not have it, nor do other rules know it.
    for release in ["MF:VC-2.3-U2", "MF:VC-3.0"] {
        assert_eq!(refused(&rules.with_syntax(release), "OUR-MODE", Place::BeforeAll), ["not supported: the option OUR-MODE, which only our release has"], "{release}");
    }
    let plain = Rules::of(cobaltite_rules::Dialect::MicroFocus);
    assert_eq!(refused(&plain, "OUR-MODE", Place::BeforeAll), ["not supported: the option OUR-MODE"]);

    // CHECKDIV"ACOS" came with 4.0 (HRCDRHCDIR1U); the file has it at our release already, and leaves the others as they are.
    assert_eq!(given(&ours, "CHECKDIV\"ACOS\"", Place::BeforeAll).0.rules.run.division_by_zero, given(&plain, "CHECKDIV\"ACOS\"", Place::BeforeAll).0.rules.run.division_by_zero);
    assert!(refused(&ours, "CHECKDIV\"ACOS\"", Place::BeforeAll).is_empty());
    assert_eq!(refused(&rules.with_syntax("MF:VC-2.3-U2"), "CHECKDIV\"ACOS\"", Place::BeforeAll), refused(&plain.with_syntax("MF:VC-2.3-U2"), "CHECKDIV\"ACOS\"", Place::BeforeAll));
    assert_eq!(refused(&ours, "TRUNC-INC\"8\"", Place::Outside), ["not supported: the option TRUNC-INC\"8\", which our release lost"]);
}

/// `set = 'never'` in a file of the user: in the source a form which changes nothing is taken with a warning, and one which changes something is
/// refused, as for the directives whose pages say so (HRCDRHCDIR0X); from outside the source both are taken.
#[test]
fn a_directive_of_the_user_which_cannot_be_in_the_source() {
    let of = |place: &str| {
        let text = format!(
            "[directive.OUR-MODE]\npage = 'our handbook, 3'\n{place}\n[[directive.OUR-MODE.form]]\nplain = true\nrules = {{ 'run.division-by-zero' = 'dividend' }}\n[[directive.OUR-MODE.form]]\nno = true\nnothing = true\n"
        );
        load("directive-never", &format!("{OURS}{text}")).unwrap()
    };
    let rules = of("set = 'never'");
    let given = |line: &str, place: Place| Settings::new(rules.clone()).apply_in_source(&Line::Set(line.into()), place);
    for place in [Place::BeforeAll, Place::BetweenPrograms, Place::InProgram] {
        assert_eq!(given("OUR-MODE", place), (vec!["not supported: the option OUR-MODE, in the source, as its page does not let it be in $SET (our handbook, 3), and it changes what the program does: give it outside the source, as with --directives".to_string()], vec![]));
        assert_eq!(given("NOOUR-MODE", place), (vec![], vec!["the directive NOOUR-MODE in the source is taken here, but its page does not let it be in $SET (our handbook, 3): leave it out, or give it with --directives".to_string()]));
    }
    assert_eq!([given("OUR-MODE", Place::Outside), given("NOOUR-MODE", Place::Outside)], [(vec![], vec![]), (vec![], vec![])]);
}

/// `set` on a form in a file of the user holds for that form, of a directive of its own and of a built-in one (LIST, HRCDRHCDIR43).
#[test]
fn a_form_of_the_user_with_a_place_of_its_own_hrcdrhcdir43() {
    let text = "[directive.OUR-MODE]\npage = 'our handbook, 3'\n\
        [[directive.OUR-MODE.form]]\nplain = true\nnothing = true\n\
        [[directive.OUR-MODE.form]]\nno = true\nnothing = true\nset = 'never'\n\
        [[directive.LIST.form]]\nany = true\nset = 'any'\n";
    let rules = load("directive-form-set", &format!("{OURS}{text}")).unwrap();
    let given = |line: &str| Settings::new(rules.clone()).apply_in_source(&Line::Set(line.into()), Place::BeforeAll);
    assert_eq!(given("NOOUR-MODE"), (vec![], vec!["the directive NOOUR-MODE in the source is taken here, but its page does not let it be in $SET (our handbook, 3): leave it out, or give it with --directives".to_string()]));
    assert_eq!(given("OUR-MODE"), (vec![], vec![]));
    assert_eq!(given("LIST\"a.lst\""), (vec![], vec![]));
}

/// FLAGCD is in the books up to level 12 only (HRCDRHCDIR01 has none), and does there what it does also where the file of a
/// user says that a later release has it.
#[test]
fn a_directive_of_old_books_which_a_file_brings_back() {
    let plain = Rules::of(cobaltite_rules::Dialect::MicroFocus);
    let old = given(&plain.with_syntax("MF:LEVEL-12"), "FLAGCD\"S\"", Place::Outside);
    assert_eq!((old.0.flag_cd, old.1), (Some(Some('S')), vec![]));
    let text = "[directive.FLAGCD]\nsince.'VC-3.0' = { has = true }\n";
    let rules = load("flagcd", text).unwrap();
    for (release, is_there) in [("VC-2.3-U2", false), ("VC-3.0", true), ("VC-12.0", true)] {
        let (settings, refused) = given(&rules.with_syntax(&format!("MF:{release}")), "FLAGCD\"S\"", Place::Outside);
        assert_eq!((settings.flag_cd, refused.is_empty()), (is_there.then_some(Some('S')), is_there), "{release}: {refused:?}");
    }
    // Without a version too, and not where no file says it.
    assert!(given(&rules, "FLAGCD\"S\"", Place::Outside).1.is_empty());
    assert!(given(&plain, "FLAGCD\"S\"", Place::Outside).1[0].contains("HRCDRHCDIR01"));
}

#[test]
fn mistakes_in_a_directive() {
    let only_built_in = |key: &str| format!("X cannot have {key} in a rule file: only the built-in files name what is in the code");
    let known = |name: &str, key: &str| format!("{name} cannot have {key}: Cobaltite knows this directive, and a rule file can only say which releases have it; give the rules themselves instead");
    for (text, message, line) in [
        ("[directive.X]\ndefault = 'X'\n".to_string(), only_built_in("default"), Some(6)),
        ("[[directive.X.form]]\nplain = true\ncode = 'dialect'\n".to_string(), only_built_in("code"), Some(7)),
        ("[[directive.X.form]]\nplain = true\nsetting = { acu = true }\n".to_string(), only_built_in("setting"), Some(7)),
        ("[[directive.X.form]]\nplain = true\npoint = 'UDI073'\n".to_string(), only_built_in("point"), Some(7)),
        ("[[directive.X.form]]\nplain = true\nsince.'VC-3.0' = { unsettled = 'UDI073' }\n".to_string(), only_built_in("unsettled"), Some(7)),
        ("[[directive.X.form]]\nplain = true\nrules = { 'run.no-such' = 1 }\n".to_string(), "X: run.no-such is not a rule".to_string(), Some(5)),
        ("[[directive.X.form]]\nvalue = 'small'\nnothing = true\n".to_string(), "value of a form of X must be in capitals: small".to_string(), Some(6)),
        ("[[directive.X.form]]\nplain = true\nwith = 1\n".to_string(), "a form of X has no with".to_string(), Some(7)),
        ("[directive.X]\nhas = false\n".to_string(), "X must say why where it is missing".to_string(), Some(5)),
        ("[directive.X]\nhas = false\nwhy = 'gone'\n".to_string(), "why of X must be a key of [why]".to_string(), Some(7)),
        ("[directive.X]\nhas = true\n[why]\ngone = 'x'\n".to_string(), "no directive uses the text gone of why".to_string(), Some(8)),
        ("[directive.X]\nhas = true\n[directive.NOX]\nhas = true\n".to_string(), "NOX is there already, as X".to_string(), Some(7)),
        ("[directive.x]\nhas = true\n".to_string(), "the name of a directive is in capitals: x".to_string(), Some(5)),
        ("[[directive.CHECKDIV.form]]\nvalue = 'OURS'\nnothing = true\n".to_string(), known("CHECKDIV", "nothing"), Some(7)),
        ("[directive.NOCHECKDIV]\nhas = true\n".to_string(), "NOCHECKDIV is the form with NO of CHECKDIV: use that name, and no = true for this form".to_string(), Some(5)),
        ("[directive.BS2000-OFFLOAD]\nhas = true\n".to_string(), "BS2000-OFFLOAD counts when the source is read, so a rule file cannot say anything of it".to_string(), Some(5)),
        ("[directive.SOURCE-FORMAT]\nhas = true\n".to_string(), "SOURCE-FORMAT counts when the source is read, so a rule file cannot say anything of it".to_string(), Some(5)),
    ] {
        assert_eq!(load("directive-mistakes", &text).unwrap_err(), (message, line), "{text}");
    }
    let folder = Folder::new("directive-ibm", &[("our.toml", "format = 1\nname = 'x'\nextends = ['IBM']\nvendor = 'IBM'\n[directive.X]\nhas = true\n")]);
    assert_eq!(folder.load(&["our.toml"]).unwrap_err().message, "the directives of IBM are no data yet, so a rule file cannot add any");
}

/// Where a value is from: file, line, release and the comment beside it, and what is under it.
#[test]
fn origins_of_values() {
    let rules = load("origins", "[since.'VC-3.0'.run]\n# Our handbook, page 7.\nsize-error-bytes = 'cut' # and page 8\n").unwrap();
    let of = |release: &str| {
        let rules = rules.with_syntax(&format!("MF:{release}"));
        let all = rules.origins("run.size-error-bytes");
        assert_eq!(all[0].value, rules.known["run.size-error-bytes"].value, "{release}");
        all.into_iter().map(|o| (o.value, o.since, o.comment, Path::new(&o.file).file_name().unwrap().to_str().unwrap().to_string())).collect::<Vec<_>>()
    };
    let text = |s: &str| s.to_string();
    let built_in = |value: &str, since: Option<&str>| (text(value), since.map(text), String::new(), text("MF-run"));
    assert_eq!(of("VC-3.0"), [(text("\"cut\""), Some(text("VC-3.0")), text("Our handbook, page 7. and page 8"), text("our.toml")), built_in("\"undefined\"", Some("NE-5.0"))]);
    assert_eq!(of("NE-3.1"), [built_in("\"notrunc-cut\"", Some("NE-3.0"))]);
    assert_eq!(of("SX-2.2"), [built_in("\"undefined\"", None)]);
    assert_eq!(rules.origins("run.size-error-bytes")[0].line, 7);
    assert!(rules.origins("run.no-such").is_empty() && rules.keys_in_files().contains("run.quote"));
}

/// How a value is known goes with the value: that of a built-in file keeps its own evidence at the releases where it holds, also
/// where the file of a user says another value and its evidence for one release only.
#[test]
fn evidence_goes_with_the_value() {
    let key = "run.size-error-bytes";
    let built_in = Rules::of(cobaltite_rules::Dialect::MicroFocus);
    let how = |rules: &Arc<Rules>, release: &str| rules.with_syntax(&format!("MF:{release}")).known.get(key).and_then(|k| k.evidence);
    assert!(built_in.known[key].evidence.is_some_and(|e| e != Evidence::Measured));
    for (evidence, ours) in [("", None), ("[evidence]\n'run.size-error-bytes' = 'measured'\n", Some(Evidence::Measured))] {
        let rules = load("evidence", &format!("{OURS}{evidence}[since.'VC-2.3-U2-OURS'.run]\nsize-error-bytes = 'cut'\n")).unwrap();
        assert_eq!(how(&rules, "VC-2.3-U2-OURS"), ours);
        for release in ["NE-3.0", "VC-2.3-U2", "VC-3.0", "VC-11.0"] {
            assert_eq!(how(&rules, release), how(&built_in, release), "{release} {evidence}");
        }
        // As loaded, without another release.
        assert_eq!(rules.known[key].evidence, built_in.known[key].evidence, "{evidence}");
    }
    // Of a value which the file only inherits it tells how that is known.
    let rules = load("evidence-inherited", "[since.'VC-3.0'.run]\nquote = 'apostrophe'\n[evidence]\n'run.size-error-bytes' = 'measured'\n").unwrap();
    assert_eq!((how(&rules, "NE-3.0"), how(&rules, "VC-3.0")), (Some(Evidence::Measured), Some(Evidence::Measured)));
}

/// Of two files the later one tells the syntax as a whole: neither the release nor the warning of the earlier one stays.
#[test]
fn a_later_syntax_replaces_the_release() {
    let listed = format!("{HEAD}syntax = 'MF:VC-2.3-U2-OURS'\n{OURS}[since.'VC-2.3-U2-OURS'.run]\nquote = 'apostrophe'\n");
    let patch = "format = 1\nname = 'a'\nextends = ['MF']\nsyntax = 'MF:VC-2.3-U2-HF07'\n";
    let folder = Folder::new("later-syntax", &[("a.toml", &listed), ("hf.toml", patch), ("b.toml", "format = 1\nname = 'b'\nextends = ['MF']\n")]);
    let ours = folder.load(&["a.toml"]).unwrap();
    assert_eq!((ours.own_release.as_deref(), ours.known["run.quote"].value.as_str()), (Some("VC-2.3-U2-OURS"), "\"apostrophe\""));
    assert!(folder.load(&["hf.toml"]).unwrap().syntax_warning().is_some());
    for first in ["a.toml", "hf.toml"] {
        let both = folder.load(&[first, "b.toml"]).unwrap();
        let plain = folder.load(&["b.toml"]).unwrap();
        assert_eq!((&both.syntax, &both.own_release, both.syntax_warning()), (&plain.syntax, &None, None), "{first}");
        assert_eq!(both.known["run.quote"].value, plain.known["run.quote"].value, "{first}");
    }
}
