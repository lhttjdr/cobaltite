//! The directives which set others in `directive-sets/*.toml` (docs/execution/semantic-rules.md): how the file is read, and
//! which book of the dialects each release has. What the lists do is tested in `src/options.rs`.

use cobaltite_rules::directive_sets::{micro_focus, Change, DirectiveSets};
use cobaltite_rules::releases;

const GOOD: &str = r#"format = 1
vendor = "MF"
books = ["SX-2.2", "NE-5.1", "VC-2.1", "VC-3.0", "VC-6.0"]
each-dialect-from = "VC-2.1"
other-directives = ["SOURCEFORMAT"]
[grammars]
without-book = "SX-2.2"
without-list = "VC-2.1"
[directive.NORM]
page = "P1"
sets = 'ALTER TRUNC"1"'
[without-dialect]
rules = { "storage.empty-groups" = "error" }
[dialect.MF]
page = "P2"
also = ["ROCKET"]
sets = 'ADV ALIGN"1 2" BOUND'
[dialect.RM]
page = "P3"
called = { name = "RMC", at = ["VC-3.0"] }
rules = { "storage.empty-groups" = "zero-length" }
instead = { ADV = { "storage.empty-groups" = "error" } }
sets = 'ADV'
[[differs]]
dialects = ["MF"]
at = ["VC-2.1", "VC-3.0"]
remove = 'BOUND'
add = 'DBCS"x y" ECHO'
[[differs]]
dialects = ["MF", "RM"]
at = ["VC-3.0"]
remove = 'ADV'
[[untold]]
dialects = ["MF"]
at = ["NE-5.1"]
why = "no page"
[[list]]
dialects = ["MF"]
at = ["SX-2.2"]
sets = 'NOADV'
[[list]]
dialects = ["GONE"]
at = ["SX-2.2"]
only-grammars = true
sets = 'SOURCEFORMAT"FIXED"'
"#;

fn parse(text: &str) -> Result<DirectiveSets, cobaltite_rules::RuleError> {
    DirectiveSets::parse("directive-sets/MF.toml", text)
}

/// A file with CR LF, as a checkout on Windows has it, gives the same lists as with LF, also where a list has several lines.
#[test]
fn a_file_with_cr_lf_gives_the_same_lists() {
    let lines = GOOD.replace("sets = 'ADV ALIGN\"1 2\" BOUND'", "sets = '''ADV ALIGN\"1 2\"\n    BOUND'''").replace("remove = 'BOUND'", "remove = \"\"\"\nBOUND\n\"\"\"");
    let all = parse(&lines).unwrap();
    assert_eq!(all.dialect("MF").unwrap().sets, "ADV ALIGN\"1 2\"\n    BOUND");
    assert_eq!(parse(&lines.replace('\n', "\r\n")).unwrap(), all);
}

#[test]
fn a_file_of_directive_sets() {
    let all = parse(GOOD).unwrap();
    assert_eq!(all.of_directive("NORM"), r#"ALTER TRUNC"1""#);
    assert_eq!(all.without_dialect, [("storage.empty-groups", r#""error""#)]);
    let name = |d: Option<&cobaltite_rules::directive_sets::Dialect>| d.map(|d| d.name);
    assert_eq!((name(all.dialect("mf")), name(all.dialect("rocket")), name(all.dialect("RMC")), name(all.dialect("GONE"))), (Some("MF"), Some("MF"), None, None));
    // A name in some books only holds for their releases.
    assert_eq!((name(all.called("rmc", "VC-4.0")), name(all.called("rmc", "VC-2.3")), name(all.called("rmc", "VC-6.0")), name(all.called("rmc", "OC-4.1"))), (Some("RM"), None, None, None));
    let rm = all.dialect("RM").unwrap();
    assert_eq!((rm.page, rm.sets, &rm.rules[..]), ("P3", "ADV", &[("storage.empty-groups", r#""zero-length""#)][..]));
    assert_eq!(all.instead("RM", "ADV").unwrap()[..], [("storage.empty-groups", r#""error""#)]);
    assert!(all.instead("RM", "BOUND").is_none() && all.instead("MF", "ADV").is_none());

    // The changes of a book, in the order of the file; blanks in quotation marks are of the item.
    assert_eq!(all.changes("MF", "VC-2.1"), Change { remove: vec!["BOUND"], add: vec![r#"DBCS"x y""#, "ECHO"] });
    assert_eq!(all.changes("MF", "VC-3.0"), Change { remove: vec!["BOUND", "ADV"], add: vec![r#"DBCS"x y""#, "ECHO"] });
    assert_eq!((all.changes("RM", "VC-2.1"), all.changes("RM", "VC-3.0").remove), (Change::default(), vec!["ADV"]));

    // The whole lists: those of the grammars are not for the settings.
    assert!(all.has_lists("MF") && !all.has_lists("GONE") && !all.has_lists("RM"));
    assert_eq!((all.list("MF", "SX-2.2"), all.list("GONE", "SX-2.2"), all.list("MF", "NE-5.1")), (Some("NOADV"), None, None));
    assert_eq!((all.untold("MF", "NE-5.1"), all.untold("MF", "SX-2.2"), all.untold("RM", "NE-5.1")), (Some("no page"), None, None));
    // A release without a book, and one whose list is untold, have that of `without-book`; a dialect without a list `without-list`.
    for release in ["SX-2.2", "NE-5.1", "OC-4.1"] {
        assert_eq!((all.list_for_grammars("MF", release), all.list_for_grammars("GONE", release), all.list_for_grammars("RM", release)), (Ok("NOADV"), Ok(r#"SOURCEFORMAT"FIXED""#), Err("VC-2.1")), "{release}");
    }
}

/// What is wrong with a file is told with its line; nothing in it is passed over.
#[test]
fn mistakes_in_a_file_of_directive_sets() {
    let error = parse("format = 1\nvendor = \"IBM\"\n").unwrap_err();
    assert_eq!((error.file.as_str(), error.line, error.message.as_str()), ("directive-sets/MF.toml", Some(2), "this file is MF.toml, but its vendor is IBM"));
    let none = DirectiveSets::parse("directive-sets/NOBODY.toml", "format = 1\nvendor = \"NOBODY\"\n").unwrap_err();
    assert_eq!((none.line, none.message.as_str()), (Some(2), "NOBODY has no file of releases"));

    let mut wrong = Vec::new();
    for (from, to, message, line) in [
        ("format = 1\n", "", "a file of directive sets must say which format it has: format = 1", None),
        ("format = 1", "format = 2", "this file has format 2, for which a newer version of Cobaltite is needed", Some(1)),
        ("format = 1\n", "format = 1\nmore = 1\n", "a file of directive sets has no more", Some(2)),
        ("\"SX-2.2\", \"NE-5.1\"", "\"SX-9\", \"NE-5.1\"", "books of a file of directive sets has SX-9, which is no release", Some(3)),
        // A level alone only stands for a product.
        ("\"VC-3.0\", \"VC-6.0\"", "\"LEVEL-18\", \"VC-6.0\"", "books of a file of directive sets has LEVEL-18, which is no release", Some(3)),
        ("\"VC-3.0\", \"VC-6.0\"", "\"VC-6.0\", \"VC-3.0\"", "books must be in the order of the releases, but VC-3.0 is not after VC-6.0", Some(3)),
        ("from = \"VC-2.1\"", "from = \"VC-2.2\"", "each-dialect-from is VC-2.2, which is not one of books", Some(4)),
        ("without-book = \"SX-2.2\"", "without-book = \"VC-2.1\"", "without-book of grammars is VC-2.1, which is no book for it", Some(7)),
        ("without-list = \"VC-2.1\"", "without-list = \"NE-5.1\"", "without-list of grammars is NE-5.1, which is no book for it", Some(8)),
        ("page = \"P1\"\n", "", "NORM must have page", None),
        ("rules = { \"storage.empty-groups\" = \"error\" }\n", "", "without-dialect has no storage.empty-groups, which the dialect RM sets", Some(12)),
        ("page = \"P2\"", "pages = \"P2\"", "MF has no pages", Some(15)),
        ("\"ROCKET\"", "\"rm\"", "the dialect RM is there twice", Some(18)),
        ("at = [\"VC-3.0\"] }", "at = [\"VC-4.0\"] }", "at of called of RM has VC-4.0, which is no book", Some(20)),
        ("instead = { ADV =", "instead = { BOUND =", "instead of RM has BOUND, which its list does not have", Some(22)),
        ("remove = 'BOUND'\nadd = 'DBCS\"x y\" ECHO'\n", "", "differs must have remove or add", Some(24)),
        ("dialects = [\"MF\", \"RM\"]", "dialects = [\"MF\", \"RN\"]", "dialects of differs has RN, which is no dialect of this file", Some(30)),
        // The last book is the list itself, and the old ones have whole lists.
        ("at = [\"VC-2.1\", \"VC-3.0\"]", "at = [\"VC-6.0\"]", "at of differs has VC-6.0, which is no book in which it can be", Some(26)),
        ("at = [\"SX-2.2\"]\nsets", "at = [\"VC-2.1\"]\nsets", "at of list has VC-2.1, which is no book in which it can be", Some(39)),
        ("why = \"no page\"\n", "", "untold must have why", Some(33)),
        ("only-grammars = true\n", "", "dialects of list has GONE, which is no dialect of this file", Some(42)),
        ("only-grammars = true", "only-grammars = false", "only-grammars of list can only be true", Some(44)),
        ("dialects = [\"MF\"]\nat = [\"NE-5.1\"]", "dialects = [\"RM\"]\nat = [\"NE-5.1\"]", "MF has neither a list nor untold in NE-5.1", Some(37)),
        ("'ADV ALIGN", "'NOSUCH ALIGN", "NOSUCH is no directive of directives/MF.toml: name it in other-directives if it is one", None),
        ("ECHO'", "NOSUCH'", "NOSUCH is no directive of directives/MF.toml: name it in other-directives if it is one", None),
        ("'NOADV'", "'NONOSUCH'", "NONOSUCH is no directive of directives/MF.toml: name it in other-directives if it is one", None),
        ("[\"SOURCEFORMAT\"]", "[\"SOURCEFORMAT\", \"DBCSOSSI\"]", "other-directives has DBCSOSSI, which no list has", Some(5)),
        ("[\"SOURCEFORMAT\"]", "[\"SOURCEFORMAT\", \"ADV\"]", "other-directives of the file has ADV, which is no directive which directives/ lacks", Some(5)),
        ("\"GONE\"", "\"MF\"", "list is there twice for MF in SX-2.2", None),
    ] {
        assert!(GOOD.contains(from), "{from}");
        let error = parse(&GOOD.replacen(from, to, 1)).expect_err(message);
        if (error.message.as_str(), error.line) != (message, line) {
            wrong.push(format!("{from} -> {to}: {:?} {}", error.line, error.message));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // Rules are those of the rule files, with their values.
    for value in ["{ \"storage.no-such\" = 1 }", "{ \"storage.empty-groups\" = \"never\" }"] {
        let error = parse(&GOOD.replacen("{ \"storage.empty-groups\" = \"zero-length\" }", value, 1)).unwrap_err();
        assert!(error.message.starts_with("rules of RM: storage.") && error.line == Some(21), "{error:?}");
    }
}

/// The book of each release of Micro Focus, written by hand: the products whose pages of the dialects are the same
/// (cyadir of Server Express 2.0 and 2.2; HRCDRHCDIRB0 to BC of the others).
#[test]
fn books_of_micro_focus_hrcdrhcdirb0() {
    let all = micro_focus();
    for release in releases::micro_focus().releases() {
        let name = release.stands_for.unwrap_or(release.name);
        let wanted = match name {
            "NE-3.0" | "NE-3.1" => Some("NE-3.0"),
            "SX-4.0-SP1" | "SX-4.0-SP2" | "SX-5.0" => Some("SX-4.0-SP1"),
            "NE-4.0" | "NE-5.0" => Some("NE-4.0"),
            "NE-5.1" | "LEVEL-13" | "LEVEL-14" | "LEVEL-15" => Some("NE-5.1"),
            "VC-2.1" | "VC-2.2" => Some("VC-2.1"),
            "VC-2.2-U2" | "VC-2.3" => Some("VC-2.2-U2"),
            "VC-2.3-U1" | "VC-2.3-U2" => Some("VC-2.3-U1"),
            "SX-2.0" | "SX-2.2" | "VC-2.2-U1" | "VC-3.0" | "VC-4.0" | "VC-5.0" => Some(name),
            _ if name.starts_with("VC-") => Some("VC-6.0"),
            _ => None,
        };
        assert_eq!(all.book(release.name), wanted, "{}", release.name);
        assert_eq!(all.has_each_dialect(release.name), name.starts_with("VC-"), "{}", release.name);
        assert_eq!(all.changed_book(release.name), wanted.filter(|b| b.starts_with("VC-") && *b != "VC-6.0"), "{}", release.name);
    }
}
