//! `Unspecified.java`, which holds the registry of behaviour no manual settles for Java
//! (docs/unspecified-behaviour.md, "The interpreter, Java and compiled programs"): it is generated
//! here from `cobaltite_rules::unspecified`, and the tests keep the file equal to what it generates
//! and the decisions of Java equal to those of Rust. `COBALTITE_WRITE_UNSPECIFIED=1` writes it.

use std::path::Path;
use std::process::Command;

use cobaltite_rules::unspecified::{registry, Decision, Level, Policy};

/// A Java string literal, with what is not printable ASCII as `\uXXXX`.
fn literal(text: Option<&str>) -> String {
    let Some(text) = text else { return "null".into() };
    let mut out = String::from("\"");
    for u in text.encode_utf16() {
        match u {
            0x22 => out.push_str("\\\""),
            0x5C => out.push_str("\\\\"),
            0x20..=0x7E => out.push(u as u8 as char),
            _ => out.push_str(&format!("\\u{u:04x}")),
        }
    }
    out.push('"');
    out
}

/// The decision of Rust at each point and level.
fn decisions() -> Vec<[Option<String>; 9]> {
    let mut all = Vec::new();
    for p in registry().points() {
        for level in Level::ALL {
            let policy = Policy::all(level);
            all.push(match registry().decide(&p.code, &policy) {
                Decision::Refuse(r) => [Some(r.code), Some(r.name), r.class.map(|c| c.name().into()), Some(level.name().into()), Some("refuse".into()), None, None, None, Some(r.text)],
                Decision::Accept { value, notice } => {
                    let (source, version) = notice.source.map_or((None, None), |s| (Some(s.name), Some(s.version)));
                    [Some(notice.code), Some(notice.name), Some(notice.class.name().into()), Some(level.name().into()), Some("accept".into()), Some(value.into()), source, version, Some(notice.text)]
                }
            });
        }
    }
    all
}

/// The source of `Unspecified.java`. The rows of each prefix, such as USQ, are in a method of their own, as the
/// code of one Java method has a limit of 64 KB, which all of them together reach.
fn generate() -> String {
    let (mut methods, mut calls): (String, Vec<String>) = Default::default();
    let mut last = String::new();
    for d in decisions() {
        let prefix = d[0].as_deref().unwrap()[..3].to_ascii_lowercase();
        if prefix != last {
            if !last.is_empty() {
                methods.push_str("        };\n    }\n\n");
            }
            methods.push_str(&format!("    private static String[][] {prefix}() {{\n        return new String[][] {{\n"));
            calls.push(format!("{prefix}()"));
            last = prefix;
        }
        let fields: Vec<String> = d.iter().map(|f| literal(f.as_deref())).collect();
        methods.push_str(&format!("        {{{}}},\n", fields.join(", ")));
    }
    methods.push_str("        };\n    }");
    let calls = calls.join(", ");
    format!(
        r#"// Generated from crates/cobaltite-rules/unspecified/*.toml by crates/cobaltite-java/tests/unspecified.rs
// (COBALTITE_WRITE_UNSPECIFIED=1). Do not edit. See docs/unspecified-behaviour.md.

/**
 * Behaviour no manual settles: the decision at each point of the registry for each level, with the
 * texts of cobaltite_rules::unspecified. A translated program resolves the policy when it is
 * translated and asks {{@link #decide}} with the level of the point.
 */
final class Unspecified {{
    private Unspecified() {{}}

    /** What was decided: accepted, with the value and the text of the warning, or refused with its text. */
    static final class Decision {{
        final String code, name, kind, level, value, source, version, text;
        final boolean accepted;

        private Decision(String[] d) {{
            code = d[0];
            name = d[1];
            kind = d[2];
            level = d[3];
            accepted = d[4].equals("accept");
            value = d[5];
            source = d[6];
            version = d[7];
            text = d[8];
        }}
    }}

    /** Code, name, class, level, decision, value, source, version of the source, text. */
    private static final String[][] DECISIONS = java.util.stream.Stream.of({calls})
            .flatMap(java.util.Arrays::stream).toArray(String[][]::new);

{methods}

    /** The decision at {{@code code}} for {{@code level}}: refuse, measured or unguaranteed. */
    static Decision decide(String code, String level) {{
        for (String[] d : DECISIONS) {{
            if (d[0].equals(code) && d[3].equals(level)) {{
                return new Decision(d);
            }}
        }}
        throw new IllegalStateException(code + " is not in the registry of behaviour no manual settles, which is a defect of Cobaltite");
    }}

    /** Prints each decision, one field a line, for the test which compares them with those of Rust. Not a
     * main method: the file goes with each translated program, whose own class is the one with main. */
    static void printAll() {{
        for (String[] d : DECISIONS) {{
            Decision x = decide(d[0], d[3]);
            System.out.println(x.code + "|" + x.name + "|" + x.kind + "|" + x.level + "|" + (x.accepted ? "accept" : "refuse") + "|" + x.value + "|" + x.source + "|" + x.version + "|" + x.text);
        }}
    }}
}}
"#
    )
}

fn file() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/Unspecified.java")
}

/// The file is what the registry gives.
#[test]
fn unspecified_java_is_generated_from_the_registry() {
    let made = generate();
    if std::env::var_os("COBALTITE_WRITE_UNSPECIFIED").is_some() {
        std::fs::write(file(), &made).unwrap();
    }
    let had = std::fs::read_to_string(file()).unwrap().replace("\r\n", "\n");
    assert!(had == made, "src/Unspecified.java is not what the registry gives: run this test with COBALTITE_WRITE_UNSPECIFIED=1");
    assert_eq!(cobaltite_java::UNSPECIFIED.replace("\r\n", "\n"), made);
    // It goes with each translated program which uses it, whose own class is the one with main.
    assert!(!made.contains("static void main("), "Unspecified.java must not have a main method");
}

/// Java decides as Rust does, with the same texts, at every point and level. Needs a JDK; without
/// `javac` it says so and passes.
#[test]
fn java_decides_as_rust_does() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("unspecified-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("Unspecified.java"), cobaltite_java::UNSPECIFIED).unwrap();
    std::fs::write(folder.join("UnspecifiedCheck.java"), "public class UnspecifiedCheck { public static void main(String[] a) { Unspecified.printAll(); } }\n").unwrap();
    let Ok(made) = Command::new("javac").args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "Unspecified.java", "UnspecifiedCheck.java"]).current_dir(&folder).output() else {
        eprintln!("Skipped: no javac");
        return;
    };
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let ran = Command::new("java").arg("-XX:-UsePerfData").args(["-Dfile.encoding=UTF-8", "-Dstdout.encoding=UTF-8", "-cp", ".", "UnspecifiedCheck"]).current_dir(&folder).output().unwrap();
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
    let expected: String = decisions().iter().map(|d| d.iter().map(|f| f.as_deref().unwrap_or("null")).collect::<Vec<_>>().join("|") + "\n").collect();
    assert_eq!(String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n"), expected);
    let _ = std::fs::remove_dir_all(&folder);
}
