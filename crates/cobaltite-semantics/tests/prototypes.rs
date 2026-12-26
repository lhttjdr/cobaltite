//! [MF] What a CALL takes from its call prototype in the model (HRLHLHDPF602, HRLHLHPDF804), which `cobaltite_ir`, the data flow
//! and the checks use, and where a CALL which does not fit is refused. What is executed is in
//! crates/cobaltite-interp/tests/micro_focus_prototypes.rs. See `cobaltite_semantics::prototypes`.

use std::sync::Arc;

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::calls::Passing;
use cobaltite_semantics::prototypes::{Delimited, Prototyped};
use cobaltite_semantics::*;

fn analyzed(source: &str, levels: &[&str]) -> Model {
    analyzed_with(ParserConfig { format: SourceFormat::FREE, ..Default::default() }, source, levels)
}

fn analyzed_with(config: ParserConfig, source: &str, levels: &[&str]) -> Model {
    let parser = CobolParser::new(config).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    analyze(&results.tree.unwrap(), Options { rules: Arc::new(rules), ..Options::of(Dialect::MicroFocus) })
}

/// A prototype of S, and a program which calls it.
fn source(statements: &str) -> String {
    format!(
        "PROGRAM-ID. S IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L1 PIC 9(4) COMP-5.\n01 L2 PIC X(3).\n01 L3 PIC 9(3).\n\
         PROCEDURE DIVISION USING BY VALUE L1 BY REFERENCE L2 DELIMITED L3.\nEND PROGRAM S.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(4) COMP-5 VALUE 1.\n01 B PIC X(3) VALUE 'b'.\n\
         01 C PIC 9(3) VALUE 3.\n01 D PIC 9(9) COMP-5 VALUE 4.\nPROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM M.\n"
    )
}

/// What the only CALL of the program takes.
#[track_caller]
fn taken(model: &Model) -> Prototyped {
    let all: Vec<&Prototyped> = model.programs.iter().flat_map(|p| p.prototyped.values()).collect();
    assert_eq!(all.len(), 1, "{all:?}");
    all[0].clone()
}

/// HRLHLHDPF602: which phrase each argument has, the size of a literal (HRLHLHEXAM02), the copy of DELIMITED, and the parameter for
/// a binary item of another size (HRCDRHCDIR7K).
#[test]
fn what_a_call_takes_hrlhlhdpf602_hrlhlhexam02_hrcdrhcdir7k() {
    let model = analyzed(&source("    CALL 'S' USING A B C"), &[]);
    assert!(model.programs[0].is_prototype() && model.programs[0].is_call_prototype() && !model.programs[1].is_prototype());
    let p = taken(&model);
    assert_eq!((p.name.as_str(), p.returning_is_first), ("S", false));
    assert_eq!(p.arguments.iter().map(|d| d.passing).collect::<Vec<_>>(), [Passing::Value, Passing::Reference, Passing::Reference]);
    assert_eq!(p.arguments.iter().map(|d| d.delimited).collect::<Vec<_>>(), [None, Some(Delimited::AfterText), None]);
    assert!(p.arguments.iter().all(|d| d.size.is_none() && d.binary.is_none()), "{p:?}");
    let p = taken(&analyzed(&source("    CALL 'S' USING 9 B BY CONTENT C"), &[]));
    assert_eq!((p.arguments[0].size, p.arguments[2].passing), (Some(2), Passing::Content));
    let p = taken(&analyzed(&source("    CALL 'S' USING D B C"), &[]));
    assert_eq!(p.arguments[0].binary.as_ref().map(|b| (b.size, b.usage.clone())), Some((2, storage::Usage::NativeBinary)));
}

/// Arguments of a copybook which was read count as written in the CALL (HRLHLHDPF602); without it their number is not known, and the
/// CALL is refused.
#[test]
fn arguments_of_a_copybook_hrlhlhdpf602() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("prototype-arguments-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("ARGS.cpy"), "A B C\n").unwrap();
    let config = |folder: &std::path::Path| ParserConfig { format: SourceFormat::FREE, preprocessing: true, copybook_paths: vec![folder.to_path_buf()], ..Default::default() };
    let call = |name: &str| source(&format!("    CALL 'S' USING COPY {name}.\n"));
    let model = analyzed_with(config(&folder), &call("ARGS"), &[]);
    let missing = analyzed_with(config(&folder), &call("NONE"), &[]);
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(model.programs[1].refused.is_empty(), "{:?}", model.programs[1].refused);
    assert_eq!(taken(&model).arguments.iter().map(|d| d.passing).collect::<Vec<_>>(), [Passing::Value, Passing::Reference, Passing::Reference]);
    let refused: Vec<&String> = missing.programs[1].refused.iter().map(|(_, why)| why).collect();
    assert_eq!(refused, ["not supported: COPY among the arguments of a CALL of S, which has a call prototype, as the copybook was not read"]);
}

/// The data flow follows the prototype: C BY REFERENCE can be changed by the program which is called, A BY VALUE and B, of which
/// DELIMITED passes a copy, cannot. A phrase before the first argument is not that of the others (HRLHLHDPF602).
#[test]
fn uses_of_arguments_hrlhlhdpf602() {
    let uses = |statements: &str| {
        let model = analyzed(&source(statements), &[]);
        let p = &model.programs[1];
        let of = |name: &str| {
            let mut all: Vec<Access> = p.uses.iter().filter(|u| p.items[u.item].name.as_deref() == Some(name)).map(|u| u.access).collect();
            all.dedup();
            all
        };
        [of("A"), of("B"), of("C")]
    };
    for call in ["    CALL 'S' USING A B C", "    CALL 'S' USING BY VALUE A B C"] {
        let [a, b, c] = uses(call);
        assert!(a == [Access::Read] && b == [Access::Read], "{call}: {a:?} {b:?}");
        assert!(c != [Access::Read] && !c.is_empty(), "{call}: {c:?}");
    }
}

/// The calls of the model, which the checks of `calls` and the graph use, have the arguments as they are passed.
#[test]
fn arguments_of_calls_hrlhlhdpf602() {
    let model = analyzed(&source("    CALL 'S' USING A B C"), &[]);
    let arguments = model.programs[1].calls[0].arguments.as_ref().unwrap();
    assert_eq!(arguments.iter().map(|a| a.passing).collect::<Vec<_>>(), [Passing::Value, Passing::Content, Passing::Reference]);
}

/// UCA030 (HRLHLHCPRO01U905): `check` has it at the argument, or at the CALL, as an error; with `unguaranteed` the CALL takes nothing.
#[test]
fn a_mismatch_is_at_its_argument_uca030_hrlhlhcpro01u905() {
    for (call, at) in [("CALL 'S' USING A C C", "C"), ("CALL 'S' USING A B", "CALL 'S' USING A B")] {
        let source = source(&format!("    {call}"));
        for levels in [&[][..], &["measured"], &["UCA030=refuse"]] {
            let model = analyzed(&source, levels);
            let refused: Vec<(String, bool)> = model.programs[1].refused.iter().map(|(n, why)| (text_of(n), why.contains("(UCA030 unspecified.calls."))).collect();
            assert_eq!(refused, [(at.to_string(), true)], "{levels:?}");
            let sure = model.programs[1].issues.iter().filter(|i| i.id == ids::UNSUPPORTED && i.certainty == Certainty::Sure);
            assert_eq!(sure.count(), 1, "{levels:?}");
            assert!(model.programs[1].prototyped.values().all(|p| p.name == "S"));
        }
        let model = analyzed(&source, &["UCA030=unguaranteed"]);
        assert!(model.programs[1].refused.is_empty() && model.programs[1].prototyped.is_empty(), "{:?}", model.programs[1].refused);
    }
}

/// HRLHLHPDF804: a CALL by an item, by a procedure-pointer or of another name takes nothing, and nothing is told of it. Other dialects
/// have no such prototypes.
#[test]
fn calls_without_a_prototype_hrlhlhpdf804() {
    for call in ["    CALL B USING C", "    CALL 'OTHER' USING C"] {
        let model = analyzed(&source(call), &[]);
        assert!(model.programs[1].prototyped.is_empty() && model.programs[1].refused.is_empty(), "{call}: {:?}", model.programs[1].refused);
    }
}
