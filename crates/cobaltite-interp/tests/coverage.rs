//! What coverage counts, and what it needs of the intermediate representation: the place in the
//! source of every statement and procedure, also in copybooks, with the COPY statements which
//! brought them in (docs/todo.md, "Coverage and debugging").

use cobaltite_ir::{Position, Program};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

/// The programs of a source in FREE format, with these copybooks in a folder of their own.
fn lowered(name: &str, source: &str, copybooks: &[(&str, &str)]) -> Vec<Program> {
    let folder = std::env::temp_dir().join(format!("cobaltite-coverage-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for (file, text) in copybooks {
        std::fs::write(folder.join(file), text).unwrap();
    }
    let config = ParserConfig { format: SourceFormat::FREE, preprocessing: true, copybook_paths: vec![folder.clone()], ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Default::default());
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>()).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    programs
}

/// A position as `file:line:column`, the file by its name alone ("-" for the source itself), and
/// after `<` each COPY statement which brought it in.
fn shown(p: &Position) -> String {
    let file = p.file.as_deref().map_or("-".to_string(), |f| std::path::Path::new(f).file_name().unwrap().to_string_lossy().into_owned());
    let at = format!("{file}:{}:{}", p.line, p.column);
    match &p.copied_at {
        Some(c) => format!("{at} < {}", shown(c)),
        None => at,
    }
}

/// Every statement, also those which execute nothing, and every procedure header have their
/// place, and so have the operations of statements in copybooks, with the COPY statements which
/// brought them in: OUTER in the program, INNER in OUTER.
#[test]
fn places_of_statements_and_procedures() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN SECTION.\nP1.\n    CONTINUE\n    COPY OUTER.\n    DISPLAY 'm'.\nP2.\n    STOP RUN.\n";
    let copybooks = [("OUTER.cpy", "DISPLAY 'o'\nCOPY INNER.\nCONTINUE\n"), ("INNER.cpy", "DISPLAY 'i'\n")];
    let programs = lowered("places", source, &copybooks);
    let p = &programs[0];
    let statements: Vec<String> = p.statements.iter().map(|s| format!("{} {} {:?}", s.kind, shown(&s.position), s.procedure.map(|i| &p.procedures[i]))).collect();
    assert_eq!(
        statements,
        [
            format!("continueStatement -:6:5 Some(\"P1\")"),
            format!("displayStatement OUTER.cpy:1:1 < -:7:5 Some(\"P1\")"),
            format!("displayStatement INNER.cpy:1:1 < OUTER.cpy:2:1 < -:7:5 Some(\"P1\")"),
            format!("continueStatement OUTER.cpy:3:1 < -:7:5 Some(\"P1\")"),
            format!("displayStatement -:8:5 Some(\"P1\")"),
            format!("stopStatement -:10:5 Some(\"P2\")"),
        ]
    );
    let headers: Vec<String> = p.procedure_positions.iter().map(shown).collect();
    assert_eq!(headers, ["-:4:1".to_string(), "-:5:1".to_string(), "-:9:1".to_string()]);
    // The operations of the DISPLAY of INNER carry the same place.
    let inner: Vec<String> = p.blocks.iter().flat_map(|b| &b.operations).map(|(_, at)| shown(at)).filter(|s| s.starts_with("INNER")).collect();
    assert!(!inner.is_empty() && inner.iter().all(|s| s == &"INNER.cpy:1:1 < OUTER.cpy:2:1 < -:7:5".to_string()), "{inner:?}");
}
