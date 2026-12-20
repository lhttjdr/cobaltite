//! `cobaltite format` (docs/formatter.md): what it refuses, and the checks every result has to
//! pass, the same tree (but for layout) and the same result when formatted again.
//!
//! The cobol85 test suite (CCVS85, by NIST) is taken from the Java project, found via
//! `KOOPA_JAVA` or as a `koopa` folder next to one of this crate's ancestors. By default every
//! tenth file is formatted; `COBALTITE_GOLDEN=full` formats all.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_cli::format::{difference, format_bytes, format_text, shape, Refusal};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

fn java_root() -> PathBuf {
    if let Ok(base) = std::env::var("KOOPA_JAVA") {
        return PathBuf::from(base);
    }
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for dir in here.ancestors() {
        let candidate = dir.join("koopa");
        if candidate.join("testsuite").is_dir() && candidate.join("src").is_dir() {
            return candidate;
        }
    }
    panic!("cannot find the Java koopa project; set KOOPA_JAVA");
}

fn full() -> bool {
    std::env::var("COBALTITE_GOLDEN").map(|v| v == "full").unwrap_or(false)
}

fn parser(config: ParserConfig) -> CobolParser {
    CobolParser::with_grammars(config, Arc::new(cobaltite_grammars::build_grammars().0)).unwrap()
}

fn fixed() -> CobolParser {
    parser(ParserConfig::default())
}

/// In fixed format, with the sequence numbers and the identification area.
fn program(procedure: &[&str]) -> String {
    program_with(&[], procedure)
}

/// With an ENVIRONMENT DIVISION of these lines.
fn program_with(environment: &[&str], procedure: &[&str]) -> String {
    let mut lines = vec!["       IDENTIFICATION DIVISION.", "       PROGRAM-ID. FMT."];
    lines.extend(environment);
    lines.extend([
        "       DATA DIVISION.",
        "       WORKING-STORAGE SECTION.",
        "       01  A PIC X(4).",
        "       01  B PIC X(4).",
        "      *A COMMENT LINE",
        "       PROCEDURE DIVISION.",
    ]);
    lines.extend(procedure);
    let lines: Vec<String> =
        lines.iter().enumerate().map(|(i, l)| format!("{:06}{:<66}FMT", (i + 1) * 100, &l[6..])).collect();
    lines.join("\r\n") + "\r\n"
}

/// Every token stays as it was for now (step 2), so the result is the file itself.
#[test]
fn the_round_trip_keeps_every_byte() {
    let parser = fixed();
    let text = program(&["       MOVE A TO B.", "       DISPLAY B.", "       STOP RUN."]);
    assert_eq!(format_text(&parser, None, &text).as_deref(), Ok(text.as_str()));
    // A byte order mark, and Ctrl-Z at the end, stay where they are.
    for (before, after) in [(&b"\xEF\xBB\xBF"[..], &b""[..]), (b"", b"\x1A"), (b"\xEF\xBB\xBF", b"\x1A\r\n\x1A")] {
        let bytes = [before, text.as_bytes(), after].concat();
        assert_eq!(format_bytes(&parser, None, &bytes, None, true), Ok(bytes.clone()));
    }
}

/// A file of Shift_JIS is written back in Shift_JIS, its bytes as they were.
#[test]
fn shift_jis_stays_shift_jis() {
    let parser = fixed();
    let text = program(&["       DISPLAY \"\u{3042}\u{3044}\".", "       STOP RUN."]);
    let bytes = cobaltite_core::util::encode_with(&text, Some("Shift_JIS")).unwrap();
    assert_ne!(bytes, text.as_bytes());
    assert_eq!(format_bytes(&parser, None, &bytes, Some("Shift_JIS"), true), Ok(bytes.clone()));
    // Bytes which are no characters of the encoding cannot be written back as they were.
    let mut broken = text.into_bytes();
    let at = broken.iter().position(|&b| b == b'"').unwrap() + 1;
    broken.insert(at, 0xFF);
    assert!(matches!(format_bytes(&parser, None, &broken, None, true), Err(Refusal::NotEncoded(_))));
}

/// What cannot be parsed, and what the parser did not understand, is not formatted
/// (docs/formatter.md, "Guarantees").
#[test]
fn what_is_not_understood_is_refused() {
    let parser = fixed();
    let broken = "000100 IDENTIFICATION DIVISION.\r\n000200 PROGRAM-ID FMT FMT FMT.\r\n000300 (((\r\n";
    let refusal = format_text(&parser, None, broken).unwrap_err();
    assert!(matches!(refusal, Refusal::NotParsed(_) | Refusal::NotUnderstood(_)), "{refusal}");
    let unknown = program(&["       FROBNICATE A WITH B.", "       STOP RUN."]);
    let refusal = format_text(&parser, None, &unknown).unwrap_err();
    assert!(matches!(refusal, Refusal::NotParsed(ref why) if why.starts_with("9:")), "{refusal}");
    // Skipped text, as in RL302M of the cobol85 suite.
    let skipped = unknown_entry();
    match format_text(&parser, None, &skipped) {
        Err(Refusal::NotUnderstood(places)) => assert_eq!(places, ["6:12 \"FROBNICATE\""]),
        other => panic!("{other:?}"),
    }
}

/// A program with an entry of the I-O-CONTROL paragraph which the parser does not know.
fn unknown_entry() -> String {
    program_with(
        &["       ENVIRONMENT DIVISION.", "       INPUT-OUTPUT SECTION.", "       I-O-CONTROL.", "           FROBNICATE."],
        &["           STOP RUN."],
    )
}

/// The comparison of the trees finds a change of what the program says, but not one of layout.
#[test]
fn the_comparison_finds_changes() {
    let parser = fixed();
    let shape_of = |text: &str| shape(parser.parse_text(None, text).tree.as_ref().unwrap());
    let one = shape_of(&program(&["       MOVE A TO B.", "       STOP RUN."]));
    // Lines split or joined are a matter of steps to come: the identification area is in it.
    let layout = shape_of(&program(&["           MOVE    A  TO B.", "               STOP RUN."]));
    assert_eq!(difference(&one, &layout), None);
    let swapped = shape_of(&program(&["       MOVE B TO A.", "       STOP RUN."]));
    let how = difference(&one, &swapped).unwrap();
    assert!(how.contains("\"A\" became \"B\""), "{how}");
    // A comment is part of it, so that none gets lost.
    let commented = shape_of(&program(&["       MOVE A TO B.", "      *ANOTHER COMMENT", "       STOP RUN."]));
    assert!(difference(&one, &commented).is_some());
    // The sequence numbers are not: renumbering them is an option (step 3).
    let renumbered = shape_of(&program(&["       MOVE A TO B.", "       STOP RUN."]).replace("000900", "123456"));
    assert_eq!(difference(&one, &renumbered), None);
}

/// Every program of the suite is formatted, or refused because it cannot be parsed or was not
/// understood; a result is the same tree, and formatting it again gives it again.
#[test]
fn cobol85() {
    let folder = java_root().join("testsuite/cobol85");
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(&folder).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_file() && is_source(p)).collect();
    files.sort();
    if !full() {
        files = files.into_iter().step_by(10).collect();
    }
    let parser = parser(ParserConfig { format: SourceFormat::FIXED, ..ParserConfig::default() });
    let (mut formatted, mut refused, mut failures) = (0, Vec::new(), Vec::new());
    for file in &files {
        let bytes = std::fs::read(file).unwrap();
        match format_bytes(&parser, Some(file), &bytes, None, true) {
            Ok(out) => {
                formatted += 1;
                if out != bytes {
                    failures.push(format!("{}: the round trip changed it", file.display()));
                }
                match format_bytes(&parser, Some(file), &out, None, true) {
                    Ok(again) if again == out => {}
                    Ok(_) => failures.push(format!("{}: not idempotent", file.display())),
                    Err(e) => failures.push(format!("{}: the result is refused: {e}", file.display())),
                }
            }
            Err(e @ (Refusal::NotParsed(_) | Refusal::NotUnderstood(_))) => {
                refused.push(format!("{}: {e}", file.display()))
            }
            Err(e) => failures.push(format!("{}: {e}", file.display())),
        }
    }
    eprintln!("{} files: {} formatted, {} refused", files.len(), formatted, refused.len());
    for r in &refused {
        eprintln!("  {r}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(formatted * 10 >= files.len() * 9, "too many refused: {}", refused.len());
}

/// The command itself: --check changes nothing, and fails for a file which would change;
/// a file which is refused is left as it is.
#[test]
fn the_command() {
    let dir = std::env::temp_dir().join(format!("cobaltite-format-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("GOOD.cbl");
    let bad = dir.join("BAD.cbl");
    let text = program(&["       MOVE A TO B.", "       STOP RUN."]);
    let unknown = unknown_entry();
    std::fs::write(&good, &text).unwrap();
    std::fs::write(&bad, &unknown).unwrap();
    let run = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).output().unwrap()
    };
    let out = run(&["format", "--check", good.to_str().unwrap()]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.stdout.is_empty());
    let out = run(&["format", good.to_str().unwrap(), bad.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("BAD.cbl: not formatted") && err.contains("FROBNICATE"), "{err}");
    assert_eq!(std::fs::read_to_string(&good).unwrap(), text);
    assert_eq!(std::fs::read_to_string(&bad).unwrap(), unknown);
    let out = run(&["format", "--preprocess", good.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The programs and copybooks of the suite, not its data and its README.
fn is_source(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_uppercase().as_str(), "CBL" | "CPY"))
}
