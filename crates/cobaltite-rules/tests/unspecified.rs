//! The registry of behaviour no manual settles and the resolver (docs/unspecified-behaviour.md).

use std::path::Path;

use cobaltite_rules::unspecified::{is_code, registry, Class, Decision, Level, Notices, Policy, Registry, Why, AREAS, SCOPES, SOURCES};

/// The folder of the workspace.
fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Whether `test`, `<file>::<name>` from the folder of the workspace, is a test which is there.
fn test_exists(test: &str) -> bool {
    let Some((file, name)) = test.rsplit_once("::") else { return false };
    let text = std::fs::read_to_string(root().join(file)).unwrap_or_default();
    text.contains(&format!("fn {name}("))
}

fn policy(arguments: &[&str]) -> Policy {
    let mut p = Policy::default();
    for a in arguments {
        p.take(a).unwrap();
    }
    p
}

fn refused(d: Decision) -> cobaltite_rules::unspecified::Refusal {
    match d {
        Decision::Refuse(r) => r,
        other => panic!("accepted: {other:?}"),
    }
}

/// The codes asked for nowhere yet: the points registered by the task of the module (ledger T0359)
/// to prove the path, which the tasks of their areas connect. The list only shrinks.
const NOT_YET_ASKED: &[&str] = &["UMQ001", "URR035"];

/// The files which ask for points as examples, not as places of a back end.
const ASKING_EVERY_POINT: &[&str] = &["crates/cobaltite-rules/src/unspecified.rs", "crates/cobaltite-rules/tests/unspecified.rs", "apps/cobaltite-cli/src/unspecified.rs"];

/// Codes unique and well formed, of the area of their file, none retired and used; names unique
/// and of their area; every point with a class, a scope, a search record, and values which hold
/// its choice and its measurements, each pinned by a test which is there.
#[test]
fn registry_is_well_formed() {
    let all = registry();
    let mut names = std::collections::HashSet::new();
    for p in all.points() {
        assert!(is_code(&p.code), "{}", p.code);
        let area = AREAS.iter().find(|a| p.code.starts_with(a.0)).unwrap_or_else(|| panic!("{}: no area", p.code));
        assert!(p.name.starts_with(&format!("unspecified.{}.", area.1)), "{}: {}", p.code, p.name);
        assert!(names.insert(p.name.clone()), "{} twice", p.name);
        assert!(!all.retired.contains_key(&p.code), "{} is retired", p.code);
        assert!(p.scopes().all(|s| SCOPES.contains(&s)), "{}: {}", p.code, p.scope);
        assert!(!p.what.is_empty() && !p.searched.is_empty(), "{}", p.code);
        if p.unguaranteed.is_some() || !p.measured.is_empty() {
            assert!(!p.values.is_empty(), "{}", p.code);
        }
        for m in &p.measured {
            assert!(test_exists(&m.test), "{}: the test {} of the measurement on {} {} is not there", p.code, m.test, m.source, m.version);
        }
    }
    for code in all.retired.keys() {
        assert!(is_code(code), "{code}");
    }
    for (name, code) in &all.retired_names {
        assert!(all.retired.contains_key(code) && !names.contains(name), "{name}: {code}");
    }
}

/// A setting with the long name of a point which went away is told so as one with its code is, in a file too.
#[test]
fn old_names_of_retired_points_are_told() {
    let all = registry();
    assert_eq!(all.retired_names.len(), 10);
    for (name, code) in &all.retired_names {
        let why = cobaltite_rules::unspecified::Policy::default().take(&format!("{name}=unguaranteed")).unwrap_err().to_string();
        assert!(why.contains(&format!("{name} is no longer a point, so remove this setting: {}", all.retired[code])), "{why}");
    }
    // T0955: a page settles the cut of a name of Method 4; USQ160 covers the length of a cut name.
    assert_eq!(all.retired_names["unspecified.sql.describe-name-too-long"], "USQ030");
    for (argument, written) in [("USQ030=unguaranteed", "USQ030"), ("unspecified.sql.describe-name-too-long=unguaranteed", "unspecified.sql.describe-name-too-long")] {
        let why = cobaltite_rules::unspecified::Policy::default().take(argument).unwrap_err().to_string();
        assert!(why.contains(&format!("{written} is no longer a point, so remove this setting: a page settles it:")), "{argument}: {why}");
    }
    let name = "unspecified.run.declaratives-after-close-mf";
    assert_eq!(all.retired_names[name], "URR014");
    // MLB-020: the buffer after CBL_READ_FILE with flags 128 (HRCLRHCALL3K).
    assert_eq!(all.retired_names["unspecified.calls.buffer-after-size-of-file-mf"], "UCA052");
    let why = cobaltite_rules::unspecified::Policy::default().take("UCA052=unguaranteed").unwrap_err().to_string();
    assert!(why.contains("UCA052 is no longer a point, so remove this setting: ") && why.contains("HRCLRHCALL3K"), "{why}");
}

/// The area prefixes are U + 2 letters, and no two areas share one.
#[test]
fn areas_have_codes_of_their_own() {
    let mut seen = std::collections::HashSet::new();
    for (prefix, file, _) in AREAS {
        assert!(prefix.len() == 3 && prefix.starts_with('U') && prefix.bytes().all(|b| b.is_ascii_uppercase()), "{prefix}");
        assert!(seen.insert(prefix), "{prefix}");
        assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("unspecified/{file}.toml")).is_file(), "{file}");
    }
}

/// The allowed sources: GnuCOBOL for GC only, Oracle Database Free for what the database answers,
/// the IBM MQ developer queue manager for MQ. No compiler of IBM, Micro Focus, Fujitsu or Hitachi.
#[test]
fn sources_are_only_the_allowed_ones() {
    let scopes: Vec<(&str, &[&str])> = SOURCES.iter().map(|(s, _, scopes)| (*s, *scopes)).collect();
    assert_eq!(scopes, vec![("cobc", &["GC"][..]), ("oracle-free", &["ORACLE", "PLSQL"][..]), ("ibm-mq", &["MQ"][..])]);
}

/// The folders whose files are tests, not product code: `tests` of a crate, `test` of a Java tree,
/// and the folders no source of Cobaltite is in.
const NOT_PRODUCT_FOLDERS: &[&str] = &["tests", "test", "benches", "target", "node_modules", ".git"];

/// The end of the string, character or comment which starts at `i` of `b`, or `None` when none
/// starts there. Raw strings (`r"…"`, `r#"…"#`) and nested block comments are known; a quote which
/// is a lifetime (`'a`) starts nothing.
fn skip_literal(b: &[u8], i: usize) -> Option<usize> {
    let at = |j: usize| b.get(j).copied().unwrap_or(0);
    match at(i) {
        b'/' if at(i + 1) == b'/' => Some(b[i..].iter().position(|&c| c == b'\n').map_or(b.len(), |n| i + n)),
        b'/' if at(i + 1) == b'*' => {
            let (mut j, mut depth) = (i + 2, 1);
            while j < b.len() && depth > 0 {
                if at(j) == b'/' && at(j + 1) == b'*' {
                    depth += 1;
                    j += 2;
                } else if at(j) == b'*' && at(j + 1) == b'/' {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            Some(j)
        }
        b'r' if (at(i + 1) == b'"' || at(i + 1) == b'#') && !(i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) => {
            let hashes = b[i + 1..].iter().take_while(|&&c| c == b'#').count();
            if at(i + 1 + hashes) != b'"' {
                return None;
            }
            let close: Vec<u8> = std::iter::once(b'"').chain(std::iter::repeat(b'#').take(hashes)).collect();
            let from = i + 2 + hashes;
            Some(b[from..].windows(close.len()).position(|w| w == close.as_slice()).map_or(b.len(), |n| from + n + close.len()))
        }
        b'"' => {
            let mut j = i + 1;
            while j < b.len() && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            Some((j + 1).min(b.len()))
        }
        b'\'' if at(i + 1) == b'\\' => Some(b[i + 2..].iter().position(|&c| c == b'\'').map_or(b.len(), |n| i + 3 + n)),
        b'\'' if at(i + 2) == b'\'' => Some(i + 3),
        _ => None,
    }
}

/// `text` without the items marked `#[cfg(test)]`: from the attribute to the `;` or the closing
/// brace of the item, strings and comments skipped when the braces are counted.
fn without_test_items(text: &str) -> String {
    const MARK: &str = "#[cfg(test)]";
    let b = text.as_bytes();
    let mut kept = String::new();
    let mut from = 0;
    while let Some(n) = text[from..].find(MARK) {
        let start = from + n;
        kept.push_str(&text[from..start]);
        let mut i = start + MARK.len();
        let mut depth = 0usize;
        while i < b.len() {
            if let Some(end) = skip_literal(b, i) {
                i = end;
                continue;
            }
            match b[i] {
                b'{' | b'[' | b'(' => depth += 1,
                b'}' | b']' | b')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 && b[i] == b'}' {
                        i += 1;
                        break;
                    }
                }
                b';' if depth == 0 => {
                    i += 1;
                    break;
                }
                _ => {}
            }
            i += 1;
        }
        from = i.min(b.len());
    }
    kept.push_str(&text[from..]);
    kept
}

/// `text` without its comments; strings are kept as they are.
fn without_comments(text: &str) -> String {
    let b = text.as_bytes();
    let (mut kept, mut from, mut i) = (String::new(), 0, 0);
    while i < b.len() {
        match skip_literal(b, i) {
            Some(end) if b[i] == b'/' => {
                kept.push_str(&text[from..i]);
                (from, i) = (end, end);
            }
            Some(end) => i = end,
            None => i += 1,
        }
    }
    kept.push_str(&text[from.min(b.len())..]);
    kept
}

/// The codes which product code `text` asks `decide` for, literally: `decide("CODE"` or
/// `decide_at("CODE"`, called on its own, as a method or as a closure (`self.decide("USQ058")`,
/// `let decide = |code| …; decide("USQ056")`), outside comments and items marked `#[cfg(test)]`.
fn codes_asked_in(text: &str) -> Vec<String> {
    let text = without_comments(&without_test_items(text));
    let mut codes = Vec::new();
    // The last four are of the routines for files of Micro Focus: a point which no level accepts, and the marks of what is asked for where a
    // program uses it (in Java the number and the bytes of a buffer, in Rust the status which is not told).
    for name in ["decide(\"", "decide_at(\"", "never(\"", "fails(number, \"", "leavesBuffer(\"", "Some((\""] {
        for (i, _) in text.match_indices(name) {
            if text[..i].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let start = i + name.len();
            let code = text.get(start..start + 6).unwrap_or("");
            if is_code(code) && text[start + 6..].starts_with('"') {
                codes.push(code.to_string());
            }
        }
    }
    codes
}

/// The codes which a file of directives (`directives/*.toml` of cobaltite-rules) names for `decide`: `point = "CODE"` of a
/// form which no page tells, or `unsettled = "CODE"` of what it does, by itself or in a `since`, outside comments.
fn codes_named_in(text: &str) -> Vec<String> {
    codes_of_keys_in(text, &["point = \"", "unsettled = \""])
}

/// Those which `keys` name there.
fn codes_of_keys_in(text: &str, keys: &[&str]) -> Vec<String> {
    let mut codes = Vec::new();
    for l in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
        for key in keys {
            for rest in l.split(key).skip(1) {
                if let Some(code) = rest.split('"').next() {
                    if is_code(code) {
                        codes.push(code.to_string());
                    }
                }
            }
        }
    }
    codes
}

#[test]
fn codes_of_the_files_of_directives_count_outside_comments() {
    let text = "[[A.form]]\nvalue = \"2\"\npoint = \"UDI073\"\nunsettled = \"UDI014\"\nunsettled-why = \"x\"\n# point = \"UDI001\"\nsince.\"VC-3.0\" = { point = \"UDI074\", why = \"x\" }\nsince.\"VC-5.0\" = { unsettled = \"UDI015\", unsettled-why = \"y\" }\n";
    assert_eq!(codes_named_in(text), ["UDI073", "UDI014", "UDI074", "UDI015"]);
}

/// The scan of [`every_point_is_asked_for_and_every_code_asked_is_registered`] on a fixture: the
/// styles of a place count; a test module, a test function, a lookalike name, a comment and an
/// escaped string do not (ledger T0515).
#[test]
fn the_scan_counts_only_literal_decides_of_product_code() {
    let fixture = r##"
fn place(&self) {
    match self.decide("USQ058") { _ => {} }
    let decide = |code| registry().decide(code, &policy);
    decide("USQ056");
    decide_at("USQ055", &levels);
    registry().decide("UDI006", &p);
    // decide("UCM001") in a comment
    let s = "decide(\"UCM002\")";
    undecide("UCM003");
    decided("UCM004");
    decide("UCM00");
}
#[cfg(any(feature = "oracle", test))]
fn kept() { decide("UOR001"); }
#[cfg(test)]
fn a_test() { let c = '}'; let r = r#"}"#; decide("UCM005"); }
#[cfg(test)]
use something::decide;
#[cfg(test)]
mod tests {
    fn inner() { if x { decide("UCM006"); } /* } */ }
    #[test]
    fn t() { decide("UCM007"); }
}
fn after() { decide("UDI007"); }
"##;
    let mut codes = codes_asked_in(fixture);
    codes.sort();
    assert_eq!(codes, ["UDI006", "UDI007", "UOR001", "USQ055", "USQ056", "USQ058"]);
}

/// Every code which the product code of Cobaltite asks `decide` for is in the registry, and every
/// point is asked for at a place of the product code, except those of [`NOT_YET_ASKED`]. Tests
/// (folders of [`NOT_PRODUCT_FOLDERS`], items marked `#[cfg(test)]`) do not count, so a point whose
/// place was removed or renamed fails here (ledger T0515). [`ASKING_EVERY_POINT`] are left out: the
/// module, its JSON and their tests, which ask for points as examples.
#[test]
fn every_point_is_asked_for_and_every_code_asked_is_registered() {
    let root = root();
    let left_out: Vec<std::path::PathBuf> = ASKING_EVERY_POINT.iter().map(|p| root.join(p)).collect();
    let mut asked = std::collections::BTreeSet::new();
    let mut folders = vec![root.join("crates"), root.join("apps")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if !NOT_PRODUCT_FOLDERS.contains(&name.as_str()) {
                    folders.push(path);
                }
            } else if (name.ends_with(".rs") || name.ends_with(".java")) && name != "tests.rs" && !left_out.contains(&path) {
                asked.extend(codes_asked_in(&std::fs::read_to_string(&path).unwrap_or_default()));
            } else if name.ends_with(".toml") && folder.ends_with("cobaltite-rules/directives") {
                asked.extend(codes_named_in(&std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    // The points of run-time rules without a value, which Run::for_programs asks for from its table.
    asked.extend(cobaltite_rules::POINTS.iter().map(|(_, _, code)| code.to_string()));
    for code in &asked {
        assert!(registry().point(code).is_some(), "{code} is asked for and not in the registry");
        assert!(!NOT_YET_ASKED.contains(&code.as_str()), "{code} is asked for now: take it out of NOT_YET_ASKED");
    }
    for p in registry().points() {
        assert!(asked.contains(&p.code) || NOT_YET_ASKED.contains(&p.code.as_str()), "{} is asked for nowhere", p.code);
    }
}

/// UDI006: DBSPACE"MIXED" with CHARSET"EBCDIC" is undefined (HRCDRHCDIR2J of Visual COBOL). It has
/// neither a source nor a choice, so every level refuses, and the text says that none accepts it.
#[test]
fn undefined_point_without_a_choice_is_always_refused_hrcdrhcdir2j() {
    for level in Level::ALL {
        let r = refused(registry().decide("UDI006", &policy(&[level.name()])));
        assert_eq!((r.level, r.class, r.levels.clone()), (level, Some(Class::Undefined), vec![]));
        assert!(r.text.contains("HRCDRHCDIR2J") && r.text.ends_with("; no level accepts it"), "{}", r.text);
    }
    let r = refused(registry().decide("UDI006", &Policy::default()));
    assert_eq!(r.why, Why::Refused);
    assert_eq!(r.with("the option DBSPACE\"MIXED\""), format!("the option DBSPACE\"MIXED\" ({})", r.text));
}

/// URR035: the byte order of Micro Focus, the order of the machine (HRLHLHCLANU944; pracmp and
/// prwrit of Server Express 4.0 SP2), which no setting names. Refused by default; unguaranteed takes
/// the recorded choice, little-endian; measured refuses, as nothing may be measured for MF.
#[test]
fn unguaranteed_takes_the_recorded_choice_hrlhlhclanu944() {
    let r = refused(registry().decide("URR035", &Policy::default()));
    assert_eq!((r.why, r.levels.clone()), (Why::Refused, vec![Level::Unguaranteed]));
    assert!(r.text.contains("--unspecified URR035=<level> accepts it with unguaranteed"), "{}", r.text);
    let Decision::Accept { value, notice } = registry().decide("URR035", &policy(&["URR035=unguaranteed"])) else { panic!() };
    assert_eq!((value, notice.level, notice.source.clone()), ("little-endian", Level::Unguaranteed, None));
    assert!(notice.text.ends_with("little-endian is used, which no manual guarantees (the order of x86 and x86-64, which MF-run.toml assumes)"), "{}", notice.text);
    let r = refused(registry().decide("URR035", &policy(&["measured"])));
    assert_eq!(r.why, Why::NoSource);
    assert!(r.text.contains("measured was asked, but no source may be measured for MF"), "{}", r.text);
}

/// UMQ001: the IBM MQ developer queue manager is an allowed source, but nothing is measured yet,
/// so measured still refuses, and says so.
#[test]
fn measured_without_a_recorded_value_is_refused() {
    let r = refused(registry().decide("UMQ001", &policy(&["UMQ=measured"])));
    assert_eq!((r.level, r.why), (Level::Measured, Why::NotMeasured));
    let r = refused(registry().decide("UMQ001", &policy(&["unguaranteed"])));
    assert_eq!(r.why, Why::NoChoice);
}

/// A registry of a test: measured values, that they must agree, and that only allowed sources count.
#[test]
fn measured_takes_the_value_of_an_allowed_source() {
    let mut r = Registry::default();
    let text = r#"
[UMQ900]
name = "unspecified.mq.test"
class = "unknown"
scope = "MQ"
what = "a test"
searched = "nowhere"
values = ["a", "b"]

[[UMQ900.measured]]
source = "ibm-mq"
version = "9.4"
value = "a"
test = "here"

[UMQ901]
name = "unspecified.mq.test-disagree"
class = "unknown"
scope = "MQ"
what = "a test"
searched = "nowhere"
values = ["a", "b"]

[[UMQ901.measured]]
source = "ibm-mq"
version = "9.3"
value = "a"
test = "here"

[[UMQ901.measured]]
source = "ibm-mq"
version = "9.4"
value = "b"
test = "here"
"#;
    r.add("mq", text).unwrap();
    let measured = Policy::all(Level::Measured);
    let Decision::Accept { value, notice } = r.decide("UMQ900", &measured) else { panic!() };
    assert_eq!(value, "a");
    assert_eq!(notice.source.as_ref().map(|s| (s.name.as_str(), s.version.as_str())), Some(("ibm-mq", "9.4")));
    assert!(notice.text.ends_with(": the value a measured on the IBM MQ developer queue manager with its C client 9.4 is used"), "{}", notice.text);
    assert_eq!(refused(r.decide("UMQ901", &measured)).why, Why::Disagree);
    // A measurement on a source which is not allowed for the scope of the point is a mistake of the file:
    // GnuCOBOL is no evidence for MQ.
    let other = "[UMQ902]\nname = \"unspecified.mq.test-other-source\"\nclass = \"unknown\"\nscope = \"MQ\"\nwhat = \"a test\"\nsearched = \"nowhere\"\nvalues = [\"a\"]\n\n[[UMQ902.measured]]\nsource = \"cobc\"\nversion = \"3.2\"\nvalue = \"a\"\ntest = \"here\"\n";
    assert_eq!(Registry::default().add("mq", other).unwrap_err().0, "UMQ902: measured: cobc is no source for MQ");
    assert_eq!(refused(r.decide("UMQ900", &Policy::default())).levels, vec![Level::Measured]);
}

/// What the files of the registry may not have.
#[test]
fn mistakes_in_a_file_are_found() {
    let base = "name = \"unspecified.mq.x\"\nclass = \"unknown\"\nscope = \"MQ\"\nwhat = \"w\"\nsearched = \"s\"\n";
    let wrong = [
        format!("[UCI001]\n{base}"),
        format!("[UMQ01]\n{base}"),
        format!("[UMQ001]\n{}", base.replace("unknown", "odd")),
        format!("[UMQ001]\n{}", base.replace("\"MQ\"", "\"XX\"")),
        format!("[UMQ001]\n{}", base.replace("\"MQ\"", "\"MQ, XX\"")),
        format!("[UMQ001]\n{}", base.replace("\"MQ\"", "\"MQ, MQ\"")),
        format!("[UMQ001]\n{}", base.replace("\"MQ\"", "\"MQ,MF\"")),
        // A source which is allowed for one of two scopes only.
        format!("[UMQ001]\n{}values = [\"a\"]\n[[UMQ001.measured]]\nsource = \"ibm-mq\"\nversion = \"1\"\nvalue = \"a\"\ntest = \"t\"\n", base.replace("\"MQ\"", "\"MQ, MF\"")),
        format!("[UMQ001]\n{}", base.replace("unspecified.mq.x", "unspecified.cics.x")),
        format!("[UMQ001]\n{base}colour = \"red\"\n"),
        format!("[UMQ001]\n{base}values = [\"a\"]\n[UMQ001.unguaranteed]\nvalue = \"b\"\nwhy = \"w\"\n"),
        // A default which is no choice, or is `refuse`, which every point without the key has.
        format!("[UMQ001]\n{base}default = \"unguaranteed\"\n"),
        format!("[UMQ001]\n{base}default = \"refuse\"\nvalues = [\"a\"]\n[UMQ001.unguaranteed]\nvalue = \"a\"\nwhy = \"w\"\n"),
        format!("[UMQ001]\n{base}default = \"measured\"\nvalues = [\"a\"]\n[UMQ001.unguaranteed]\nvalue = \"a\"\nwhy = \"w\"\n"),
        format!("[UMQ001]\n{base}values = [\"a\"]\n[[UMQ001.measured]]\nsource = \"mf\"\nversion = \"1\"\nvalue = \"a\"\ntest = \"t\"\n"),
    ];
    for text in wrong {
        assert!(Registry::default().add("mq", &text).is_err(), "{text}");
    }
}

/// A point which two dialects share, as URR061 (HRLHLHDPF60RU031; pp. 326 and 327 of the Language Reference of Enterprise COBOL 6.4): it is one for
/// each of them and for no other, and no source may be measured for it.
#[test]
fn a_point_of_two_dialects_hrlhlhdpf60ru031() {
    let p = registry().point("URR061").unwrap();
    assert_eq!((p.scopes().collect::<Vec<_>>(), p.allowed_sources()), (vec!["MF", "IBM"], vec![]));
    for (dialect, has) in [("MF", true), ("MF:LEVEL-12", true), ("IBM", true), ("GC", false), ("RM", false)] {
        let rules = cobaltite_rules::Rules { syntax: Some(dialect.to_string()), ..Default::default() };
        assert_eq!(rules.has_point("URR061"), has, "{dialect}");
    }
}

/// The order of the policy: default, classes, prefixes (the longer wins), codes and names; and a
/// later policy replaces what an earlier one set for the same key.
#[test]
fn policy_takes_the_most_specific_level() {
    let mut p = policy(&["unguaranteed", "unknown=measured", "URR=refuse", "URR0=unguaranteed"]);
    let urr035 = registry().point("URR035");
    assert_eq!(p.level_of("URR035", urr035), Level::Unguaranteed);
    assert_eq!(p.level_of("UMQ001", registry().point("UMQ001")), Level::Measured);
    assert_eq!(p.level_of("UDI006", registry().point("UDI006")), Level::Unguaranteed);
    p.take("unspecified.run.byte-order-mf=refuse").unwrap();
    assert_eq!(p.command.rules.get("URR035"), Some(&Level::Refuse));
    assert_eq!(p.level_of("URR035", urr035), Level::Refuse);
    let mut later = Policy::default();
    later.take("URR035=measured").unwrap();
    p.merge(&later);
    assert_eq!(p.level_of("URR035", urr035), Level::Measured);
    assert_eq!(Policy::default().level_of("URR035", urr035), Level::Refuse);
    let resolved = policy(&["UDI=unguaranteed"]).resolved();
    assert!(resolved.contains(&("UDI006", Level::Unguaranteed)) && resolved.contains(&("UMQ001", Level::Refuse)), "{resolved:?}");
}

/// The command line wins over the project (docs/unspecified-behaviour.md, "Configuration"): `--unspecified
/// LEVEL` gives every point that level, whatever the project set for its code, prefix or class, and
/// `--unspecified KEY=LEVEL` that key.
#[test]
fn command_line_wins_over_the_project() {
    let mut p = Policy::default();
    p.set("default", "unguaranteed").unwrap();
    p.set("URR035", "refuse").unwrap();
    p.set("undefined", "measured").unwrap();
    let (urr035, udi006) = (registry().point("URR035"), registry().point("UDI006"));
    assert_eq!((p.level_of("URR035", urr035), p.level_of("UDI006", udi006), p.level_of("UMQ001", registry().point("UMQ001"))), (Level::Refuse, Level::Measured, Level::Unguaranteed));
    p.take("unguaranteed").unwrap();
    assert_eq!((p.level_of("URR035", urr035), p.level_of("UDI006", udi006)), (Level::Unguaranteed, Level::Unguaranteed));
    p.take("URR=refuse").unwrap();
    assert_eq!((p.level_of("URR035", urr035), p.level_of("UDI006", udi006)), (Level::Refuse, Level::Unguaranteed));
    assert_eq!(Policy::all(Level::Measured).level_of("URR035", urr035), Level::Measured);
}

/// A point with `default = "unguaranteed"` goes on with its choice and a warning where nobody says anything; whatever is said, also the
/// `default` of the project, comes before that, so `refuse` refuses, by each key and in each layer.
#[test]
fn a_point_whose_default_goes_on_is_refused_when_refuse_is_chosen() {
    let mut r = Registry::default();
    let text = "name = \"unspecified.mq.test-NUMBER\"\nclass = \"unknown\"\nscope = \"MQ\"\nwhat = \"w\"\nsearched = \"s\"\nvalues = [\"a\"]\n";
    let choice = |code: &str| format!("[{code}.unguaranteed]\nvalue = \"a\"\nwhy = \"y\"\n");
    r.add("mq", &format!("[UMQ900]\ndefault = \"unguaranteed\"\n{}{}[UMQ901]\n{}{}", text.replace("NUMBER", "900"), choice("UMQ900"), text.replace("NUMBER", "901"), choice("UMQ901"))).unwrap();
    let Decision::Accept { value, notice } = r.decide("UMQ900", &Policy::default()) else { panic!("refused") };
    assert_eq!((value, notice.level), ("a", Level::Unguaranteed));
    assert!(notice.text.ends_with(": w: a is used, which no manual guarantees (y)"), "{}", notice.text);
    // One like it without the key is refused as ever.
    assert_eq!(refused(r.decide("UMQ901", &Policy::default())).why, Why::Refused);
    let project = |key: &str| {
        let mut p = Policy::default();
        p.set(key, "refuse").unwrap();
        p
    };
    for chosen in [project("default"), project("unknown"), project("UMQ"), policy(&["refuse"]), policy(&["unknown=refuse"]), policy(&["UMQ=refuse"]), Policy::all(Level::Refuse)] {
        let refusal = refused(r.decide("UMQ900", &chosen));
        assert_eq!((refusal.level, refusal.why), (Level::Refuse, Why::Refused), "{chosen:?}");
        assert!(refusal.text.ends_with("accepts it with unguaranteed"), "{}", refusal.text);
    }
    assert_eq!(refused(r.decide("UMQ900", &policy(&["measured"]))).why, Why::NotMeasured);
}

/// A key or a level which is not one is a mistake (exit code 2 for cobaltite.toml and --unspecified).
#[test]
fn policy_refuses_what_is_not_one() {
    let mut p = Policy::default();
    for wrong in ["sometimes", "URR035=maybe", "UZZ=refuse", "URR999=refuse", "lint.flow.x=refuse", "unspecified.run.nothing=refuse", "U=refuse", "URRX=refuse"] {
        assert!(p.take(wrong).is_err(), "{wrong}");
    }
    for right in ["refuse", "undefined=unguaranteed", "UCI=measured", "UDI00=refuse", "UDI006=refuse"] {
        p.take(right).unwrap();
    }
}

#[test]
fn notices_count_each_point_once() {
    let Decision::Accept { notice, .. } = registry().decide("URR035", &policy(&["unguaranteed"])) else { panic!() };
    let mut n = Notices::default();
    n.record(&notice, || "first");
    n.record(&notice, || "second");
    assert_eq!((n.reached.len(), n.reached[0].position, n.reached[0].count), (1, "first", 2));
}

/// The rows of the table of points in docs/unspecified-behaviour.md (and zh, ja) are those of the registry. A default other than
/// `refuse` is marked.
#[test]
fn docs_list_the_points_of_the_registry() {
    let mut table = String::new();
    for p in registry().points() {
        let levels: Vec<&str> = std::iter::once("refuse").chain(p.levels().iter().map(|l| if *l == p.default { "unguaranteed (default)" } else { l.name() })).collect();
        table.push_str(&format!("| `{}` | `{}` | {} | {} | {} |\n", p.code, p.name, p.class, p.scope, levels.join(", ")));
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for doc in ["unspecified-behaviour.md", "zh/unspecified-behaviour.md", "ja/unspecified-behaviour.md"] {
        let text = std::fs::read_to_string(root.join(doc)).unwrap().replace("\r\n", "\n");
        assert!(text.contains(&table), "{doc} has not the table of the registry:\n{table}");
    }
}

/// docs/unspecified-behaviour.md (and zh, ja) names each point with a measured value, and no other, in the line of its inventory
/// which lists them, and has no total of the rows, which nobody would bring up to date.
#[test]
fn docs_name_the_measured_points_of_the_registry() {
    let measured: std::collections::BTreeSet<&str> = registry().points().filter(|p| p.levels().contains(&Level::Measured)).map(|p| p.code.as_str()).collect();
    for (doc, start) in [("", "- Points of the registry with a measured value: "), ("zh/", "- 登记表中有实测值的点："), ("ja/", "- 登録簿で測った値を持つ点：")] {
        let text = std::fs::read_to_string(root().join("docs").join(doc).join("unspecified-behaviour.md")).unwrap();
        let line = text.lines().find_map(|l| l.strip_prefix(start)).unwrap_or_else(|| panic!("{doc}: no line of the measured points"));
        assert_eq!(line.split('`').filter(|c| is_code(c)).collect::<std::collections::BTreeSet<_>>(), measured, "{doc}");
        let total = |l: &&str| l.strip_prefix("| `U").and_then(|l| l.split(" | ").nth(1)).is_some_and(|n| n.parse::<usize>().is_ok());
        assert_eq!(text.lines().find(total), None, "{doc}");
    }
}

/// The rules of `dialect` with these levels of `--unspecified`.
fn rules_with(names: &[&str], levels: &[&str]) -> cobaltite_rules::Rules {
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    let mut rules = cobaltite_rules::Rules::load(&names, Path::new("")).unwrap();
    rules.unspecified = policy(levels);
    rules
}

/// Each point of a run-time rule without a value (`POINTS` of run.rs) is in the registry, of the area run, for
/// the scope of its dialect, with values, of which the first is what the rule has while the point is refused.
#[test]
fn points_of_run_rules_are_registered() {
    for (scope, key, code) in cobaltite_rules::POINTS {
        let p = registry().point(code).unwrap_or_else(|| panic!("{code} of {key} is not in the registry"));
        assert_eq!((p.scope.as_str(), p.name.starts_with("unspecified.run."), p.values.is_empty()), (*scope, true, false), "{code}");
        assert!(p.what.contains(key), "{code}: what does not name {key}");
        assert_eq!(cobaltite_rules::point_of(scope, key), Some(*code));
    }
    let scopes = [("MF", "MF"), ("MF:LEVEL-12", "MF"), ("IBM", "IBM"), ("GC", "GC"), ("RM", "RM"), ("ISO:1985", "ISO"), ("FUJITSU", "FJ"), ("HITACHI", "HI")];
    for (syntax, scope) in scopes {
        let rules = cobaltite_rules::Rules { syntax: Some(syntax.into()), ..Default::default() };
        assert_eq!(rules.scope(), Some(scope), "{syntax}");
    }
    assert_eq!(cobaltite_rules::Rules::default().scope(), None);
}

/// URR020: the manuals of Micro Focus checked do not tell run.sort.sort-return (HRLHLHCLANU020). Refused by default, with how to
/// accept it; still not known. X3.23-1985 settles URR014 (VII-51) and URR015 (X-34), which are retired.
#[test]
fn run_rules_no_manual_settles_are_refused_by_default_hrlhlhclanu020() {
    let decided = rules_with(&["MF"], &[]).for_programs().unwrap();
    let refused: Vec<(&str, &str)> = decided.refused.iter().map(|(k, r)| (*k, r.code.as_str())).collect();
    assert_eq!(refused, [("run.sort.sort-return", "URR020")]);
    assert_eq!(decided.unknown, ["run.sort.sort-return"]);
    for (code, page) in [("URR014", "VII-51"), ("URR015", "X-34")] {
        assert!(registry().point(code).is_none() && registry().retired.get(code).is_some_and(|why| why.contains(page)), "{code}");
        // A setting which has it is told so.
        let why = cobaltite_rules::unspecified::Policy::default().take(&format!("{code}=unguaranteed")).unwrap_err().to_string();
        assert!(why.contains(&format!("{code} is no longer a point, so remove this setting: a page settles it: X3.23-1985, {page}")), "{why}");
    }
    assert!(decided.notices.is_empty());
    let r = decided.refusal("run.sort.sort-return").unwrap();
    assert_eq!((r.why, r.levels.clone()), (Why::Refused, vec![Level::Unguaranteed]));
    assert!(r.text.contains("HRLHLHCLANU020") && r.text.ends_with("--unspecified URR020=<level> accepts it with unguaranteed"), "{}", r.text);
    // measured refuses: nothing may be measured for Micro Focus.
    let decided = rules_with(&["MF"], &["measured"]).for_programs().unwrap();
    assert!(decided.refused.iter().all(|(_, r)| r.why == Why::NoSource), "{:?}", decided.refused);
}

/// The same with unguaranteed: the recorded choices, each with its warning, and the rules are known.
#[test]
fn run_rules_no_manual_settles_take_the_recorded_choice_hrlhlhclanu020() {
    let decided = rules_with(&["MF"], &["URR=unguaranteed"]).for_programs().unwrap();
    assert!(decided.unknown.is_empty() && decided.refused.is_empty(), "{:?}", decided.unknown);
    let r = decided.rules;
    assert_eq!((r.closed_files_have_modes, r.finds_files_before_modes, r.shares_sort_return), (false, false, false));
    let notices: Vec<(&str, &str, Level)> = decided.notices.iter().map(|n| (n.code.as_str(), n.value.as_str(), n.level)).collect();
    assert_eq!(notices, [("URR020", "own", Level::Unguaranteed)]);
    assert!(decided.notices[0].text.ends_with("own is used, which no manual guarantees (the value of GC-run.toml; IBM-run.toml has shared)"), "{}", decided.notices[0].text);
}

/// URR041, URR042: RM/COBOL tells neither how many decimals a quotient keeps (LRM p. 201, UG p. 448) nor whether
/// the case of a name counts for CALL (UG p. 240). No choice is recorded and nothing may be measured: every level
/// refuses, and the text says so. The rules which RM/COBOL does not have or tells no value of are not points.
#[test]
fn run_rules_of_rm_no_level_accepts_lrm_p201_ug_p240() {
    for level in Level::ALL {
        let decided = rules_with(&["RM"], &[level.name()]).for_programs().unwrap();
        let refused: Vec<&str> = decided.refused.iter().map(|(_, r)| r.code.as_str()).collect();
        assert_eq!(refused, ["URR041", "URR042"], "{level}");
        assert!(decided.refused.iter().all(|(_, r)| r.levels.is_empty() && r.text.ends_with("; no level accepts it")));
        assert!(decided.unknown.contains(&"run.arithmetic") && decided.unknown.contains(&"run.files.status"));
    }
}

/// URR040: the probe could not measure run.accept with -std=acu and -std=rm of cobc 3.2. Refused by default;
/// unguaranteed takes what cobc 3.2 does with -std=default.
#[test]
fn accept_of_gnucobol_acu_and_rm_is_a_point_until_measured() {
    for name in ["GC+ACU", "GC+RM"] {
        let decided = rules_with(&["GC", name], &[]).for_programs().unwrap();
        assert_eq!((decided.unknown.clone(), decided.refused[0].1.code.as_str()), (vec!["run.accept"], "URR040"), "{name}");
        let decided = rules_with(&["GC", name], &["URR040=unguaranteed"]).for_programs().unwrap();
        assert!(decided.unknown.is_empty() && decided.rules.accepts_numbers, "{name}");
        assert_eq!(decided.notices[0].code, "URR040");
        // measured refuses: GnuCOBOL is an allowed source for GC, but nothing is measured yet.
        let decided = rules_with(&["GC", name], &["URR040=measured"]).for_programs().unwrap();
        assert_eq!(decided.unknown, ["run.accept"], "{name}");
        let r = decided.refusal("run.accept").unwrap();
        assert_eq!((r.code.as_str(), r.level, r.why), ("URR040", Level::Measured, Why::NotMeasured), "{name}");
        assert!(decided.notices.is_empty(), "{name}");
    }
}

/// The places which take a point with no value a program could take, and so treat an accepted one as unreachable
/// (`unsettled`/`unsettled_why` in cobaltite-rules options.rs, `refused_point` in cobaltite-ir, the command line of
/// cobaltite-description given.rs, the run-time configuration and the indexed files of cobaltite-runtime): each asks with a literal code on the line of the call, and every point so asked
/// has no value, no measurement and no recorded choice, so that the refuse, measured and unguaranteed levels all
/// refuse it (ledger T0361). A value added to one of them would make that place panic; this test fails first.
#[test]
fn points_without_values_are_refused_at_every_level() {
    let places: &[(&str, &[&str])] = &[
        ("crates/cobaltite-rules/src/options", &["unsettled(", "unsettled_why("]),
        ("crates/cobaltite-ir/src", &["refused_point("]),
        ("crates/cobaltite-description/src/given.rs", &["decide(\"UDI001\""]),
        // The run-time configuration file of Micro Focus (URR043 to URR053), and OPEN of an indexed file whose keys are
        // not checked (URR054, URR055).
        ("crates/cobaltite-runtime/src/configuration.rs", &["decide(\"URR"]),
        ("crates/cobaltite-runtime/src/keyed.rs", &["decide(\"URR"]),
    ];
    let mut codes = std::collections::BTreeSet::new();
    // The points of the files of directives, which a form names with `unsettled`.
    for entry in std::fs::read_dir(root().join("crates/cobaltite-rules/directives")).unwrap().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "toml") {
            let text = std::fs::read_to_string(&path).unwrap();
            codes.extend(codes_of_keys_in(&text, &["unsettled = \""]));
        }
    }
    for (place, calls) in places {
        let path = root().join(place);
        let files: Vec<std::path::PathBuf> = if path.is_dir() {
            std::fs::read_dir(&path).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "rs")).collect()
        } else {
            vec![path]
        };
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            // Items for tests alone are no places, and more of the file can come after them.
            let text = without_test_items(&text);
            for line in text.lines().filter(|l| calls.iter().any(|c| l.contains(c)) && !l.trim_start().starts_with("fn ") && !l.trim_start().starts_with("pub(crate) fn ")) {
                if line.contains("Effect::Unsettled(unsettled_why(decision") {
                    continue;
                }
                let code = line.split("decide(\"").nth(1).and_then(|rest| rest.split('"').next());
                let code = code.unwrap_or_else(|| panic!("{}: a call without a literal code: {line}", file.display()));
                codes.insert(code.to_string());
            }
        }
    }
    // One of each place: options (its modules and the files of directives), cobaltite-ir, the command line, the run-time
    // configuration and the indexed files. A place whose codes are not found would be left unchecked.
    for code in ["UDI009", "UDI013", "UDI015", "UDI059", "UDI063", "UDI065", "UDI014", "UDI068", "UDI001", "URR053", "URR055"] {
        assert!(codes.contains(code), "{code} is not found: {codes:?}");
    }
    assert!(codes.len() >= 70, "{}: {codes:?}", codes.len());
    for code in &codes {
        let point = registry().point(code).unwrap_or_else(|| panic!("{code} is not registered"));
        assert!(point.values.is_empty() && point.measured.is_empty() && point.unguaranteed.is_none(), "{code} has a value");
        for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
            let r = refused(registry().decide(code, &Policy::all(level)));
            assert_eq!((r.level, r.levels.len()), (level, 0), "{code}");
        }
    }
}
