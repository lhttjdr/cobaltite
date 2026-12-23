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
const NOT_YET_ASKED: &[&str] = &["UDI006", "UMQ001", "URR035"];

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
        assert!(SCOPES.contains(&p.scope.as_str()));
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

/// Every code which the sources of Cobaltite ask `decide` for is in the registry, and every point
/// is asked for, except those of [`NOT_YET_ASKED`]. [`ASKING_EVERY_POINT`] are left out: the module,
/// its JSON and their tests, which ask for points as examples.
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
                if !matches!(name.as_str(), "target" | "node_modules" | ".git") {
                    folders.push(path);
                }
            } else if (name.ends_with(".rs") || name.ends_with(".java")) && !left_out.contains(&path) {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                for (i, _) in text.match_indices("decide(\"") {
                    let code = &text[i + 8..(i + 14).min(text.len())];
                    if is_code(code) {
                        asked.insert(code.to_string());
                    }
                }
            }
        }
    }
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
    assert!(notice.text.ends_with("little-endian is used, which no manual guarantees (Windows on Intel, which MF-run.toml assumes)"), "{}", notice.text);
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
        format!("[UMQ001]\n{}", base.replace("unspecified.mq.x", "unspecified.cics.x")),
        format!("[UMQ001]\n{base}colour = \"red\"\n"),
        format!("[UMQ001]\n{base}values = [\"a\"]\n[UMQ001.unguaranteed]\nvalue = \"b\"\nwhy = \"w\"\n"),
        format!("[UMQ001]\n{base}values = [\"a\"]\n[[UMQ001.measured]]\nsource = \"mf\"\nversion = \"1\"\nvalue = \"a\"\ntest = \"t\"\n"),
    ];
    for text in wrong {
        assert!(Registry::default().add("mq", &text).is_err(), "{text}");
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

/// The rows of the table of points in docs/unspecified-behaviour.md (and zh, ja) are those of the registry.
#[test]
fn docs_list_the_points_of_the_registry() {
    let mut table = String::new();
    for p in registry().points() {
        let levels: Vec<&str> = std::iter::once("refuse").chain(p.levels().iter().map(|l| l.name())).collect();
        table.push_str(&format!("| `{}` | `{}` | {} | {} | {} |\n", p.code, p.name, p.class, p.scope, levels.join(", ")));
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for doc in ["unspecified-behaviour.md", "zh/unspecified-behaviour.md", "ja/unspecified-behaviour.md"] {
        let text = std::fs::read_to_string(root.join(doc)).unwrap().replace("\r\n", "\n");
        assert!(text.contains(&table), "{doc} has not the table of the registry:\n{table}");
    }
}
