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

/// With NSYMBOL"NATIONAL" (HRCDRHCDIR8A) PIC N is of class national, which the rules of prototypes do not name (HRLHLHCLANU034, UCA034),
/// if it is not described as the parameter; for an alphanumeric parameter it is of the wrong class (UCA030, HRLHLHDPF602). With
/// NSYMBOL"DBCS", the default, it is a DBCS item, of class alphanumeric.
#[test]
fn national_items_and_literals_hrcdrhcdir8a_hrlhlhclanu034() {
    let codes = |set: &str, parameter: &str, argument: &str| {
        let source = format!(
            "$SET {set}\nPROGRAM-ID. S IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L {parameter}.\nPROCEDURE DIVISION USING L.\nEND PROGRAM S.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N4 PIC N(4).\n01 N2 PIC N(2).\n01 X4 PIC X(4).\nPROCEDURE DIVISION.\n    CALL 'S' USING {argument}\n    STOP RUN.\nEND PROGRAM M.\n"
        );
        let refused = analyzed(&source, &[]).programs[1].refused.iter().map(|(_, why)| ["UCA030", "UCA034"].into_iter().find(|c| why.contains(&format!("({c} "))).unwrap_or(why.as_str()).to_string()).collect::<Vec<_>>();
        refused.join(" ")
    };
    for (parameter, argument, national, dbcs) in [
        ("PIC N(4)", "N4", "", ""),
        ("PIC N(2)", "N2", "", ""),
        ("PIC N(2)", "N4", "UCA034", ""),
        ("PIC N(2)", "N4(1:2)", "UCA034", ""),
        ("PIC N(2)", "X4", "UCA034", ""),
        ("PIC N(2)", "N\"ab\"", "UCA034", ""),
        ("PIC X(4)", "N4", "UCA030", ""),
        ("PIC X(4)", "N\"ab\"", "UCA030", ""),
        ("PIC N(4)", "N2", "UCA034", "UCA030"),
    ] {
        assert_eq!(codes("NSYMBOL\"NATIONAL\"", parameter, argument), national, "{parameter} {argument}");
        assert_eq!(codes("NSYMBOL\"DBCS\"", parameter, argument), dbcs, "{parameter} {argument}");
    }
}

/// A bit group is of class boolean (HRLHLHPDF40V), not alphanumeric as other groups (HRLHLHCLANU034), so it needs a parameter which is
/// described alike; a group with the same items is not.
#[test]
fn bit_groups_as_arguments_hrlhlhpdf40v_hrlhlhclanu034() {
    let codes = |parameter: &str, argument: &str| {
        let source = format!(
            "PROGRAM-ID. S IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L {parameter}.\nPROCEDURE DIVISION USING L.\nEND PROGRAM S.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 BITS GROUP-USAGE BIT.\n 05 B1 PIC 1(8).\n01 HOLDS.\n 05 H1 PIC 1(8) BIT.\n\
             PROCEDURE DIVISION.\n    CALL 'S' USING {argument}\n    STOP RUN.\nEND PROGRAM M.\n"
        );
        let refused = analyzed(&source, &[]).programs[1].refused.iter().map(|(_, why)| ["UCA030", "UCA034"].into_iter().find(|c| why.contains(&format!("({c} "))).unwrap_or(why.as_str()).to_string()).collect::<Vec<_>>();
        refused.join(" ")
    };
    for (parameter, argument, expected) in [
        ("GROUP-USAGE BIT.\n 05 L1 PIC 1(8)", "BITS", ""),
        ("GROUP-USAGE BIT.\n 05 L1 PIC 1(8)", "HOLDS", "UCA034"),
        ("PIC X", "BITS", "UCA030"),
        ("PIC X", "HOLDS", ""),
        ("\n.\n 05 L1 PIC 1(8) BIT", "BITS", "UCA030"),
    ] {
        assert_eq!(codes(parameter, argument), expected, "{parameter} {argument}");
    }
}

/// CALL ... AS (HRLHLHPDF804): what it takes from the header of the program prototype, the program which it calls (HRLHLHPDFX02), and what
/// a parameter is which gets an argument BY CONTENT that is described otherwise (HRLHLHPDF620S005).
#[test]
fn what_call_as_takes_hrlhlhpdf804_hrlhlhpdfx02_hrlhlhpdf620s005() {
    let source = |statements: &str| {
        format!(
            "PROGRAM-ID. PY AS 'PX' IS PROTOTYPE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L1 PIC 9(4) COMP-5.\n01 L2 PIC X(3).\nPROCEDURE DIVISION USING BY VALUE L1 BY REFERENCE L2.\nEND PROGRAM PY.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    PROGRAM PY.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(4) COMP-5 VALUE 1.\n01 B PIC X(3) VALUE 'b'.\n01 W PIC X(5) VALUE 'w'.\n01 D PIC N(3).\n\
             PROCEDURE DIVISION.\n{statements}\n    STOP RUN.\nEND PROGRAM M.\n"
        )
    };
    for (call, program) in [("CALL PY USING A B", Some("PX")), ("CALL 'PX' AS PY USING A B", None)] {
        let model = analyzed(&source(&format!("    {call}")), &[]);
        assert!(model.programs[1].refused.is_empty(), "{:?}", model.programs[1].refused);
        let p = taken(&model);
        assert_eq!((p.name.as_str(), p.program.as_deref(), p.returning_is_first), ("PX", program, false));
        assert_eq!(p.arguments.iter().map(|d| d.passing).collect::<Vec<_>>(), [Passing::Value, Passing::Reference]);
        assert!(p.arguments.iter().all(|d| d.converted.is_none() && d.size.is_none()), "{p:?}");
        assert_eq!(model.programs[1].calls[0].to, ["PX"], "{call}");
    }
    let p = taken(&analyzed(&source("    CALL PY USING 9 BY CONTENT W"), &[]));
    assert_eq!((p.arguments[0].size, p.arguments[1].passing), (Some(2), Passing::Content));
    assert_eq!(p.arguments[1].converted.as_ref().map(|f| (f.size, f.justified)), Some((3, false)));
    // A group is as alphanumeric characters (HRLHLHPDF620S002), but not a bit group (HRLHLHPDF40V).
    for (description, fits) in [("01 E.\n 05 F PIC X(3).", true), ("01 E GROUP-USAGE BIT.\n 05 F PIC 1(24).", false)] {
        let source = source("    CALL PY USING 9 E").replacen("01 D PIC N(3).", description, 1);
        let model = analyzed(&source, &["unguaranteed"]);
        let refused: Vec<&str> = model.programs[1].refused.iter().map(|(_, why)| why.as_str()).collect();
        assert!(if fits { refused.is_empty() } else { matches!(refused[..], [why] if why.contains("where one of the two is a group, the other has to be a group or an elementary alphanumeric item (HRLHLHPDF620S002)")) }, "{description}: {refused:?}");
    }
    let model = analyzed(&source("    CALL PY USING 9 BY CONTENT D"), &["unguaranteed"]);
    let refused: Vec<&str> = model.programs[1].refused.iter().map(|(_, why)| why.as_str()).collect();
    assert_eq!(refused, ["not supported: D for the parameter L2 in a CALL of PX by its header, as one of the two has national or DBCS characters, and they are not described alike"]);
}

/// sjz1742952238557: which programs have a prototype with the convention 1024 in the source, one with EXTERNAL or one with PROTOTYPE.
#[test]
fn programs_with_a_prototype_of_1024_sjz1742952238557() {
    let source = |set: &str, kind: &str| {
        let unit = |kind: &str| format!("PROGRAM-ID. S{kind}.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L PIC X(3).\nPROCEDURE DIVISION RETURNING L.\n");
        format!("{set}{}END PROGRAM S.\nIDENTIFICATION DIVISION.\n{}    GOBACK.\nEND PROGRAM S.\n", unit(kind), unit(""))
    };
    for kind in [" IS EXTERNAL", " IS PROTOTYPE"] {
        for (set, expected) in [("$SET DEFAULTCALLS\"1024\"\n", true), ("", false)] {
            let model = analyzed(&source(set, kind), &[]);
            assert_eq!(model.programs.iter().map(|p| p.has_first_prototype).collect::<Vec<_>>(), [false, expected], "{kind} {set}");
        }
    }
}

/// HRLHLHPDF620S008: the item after RETURNING of CALL ... AS gets that of the header as by SET (HRLHLHPDFC03, format 9): of FACTORY, ONLY and
/// interfaces too. What is not followed is told.
#[test]
fn object_references_after_returning_of_call_as_hrlhlhpdf620s008_hrlhlhpdfc03() {
    let refused = |header: &str, item: &str| {
        let names = |dog: &str| format!("CLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    {dog} IS CLASS \"dog\"\n    Far IS CLASS \"far\".\nDATA DIVISION.\n");
        let source = format!(
            "PROGRAM-ID. PX IS PROTOTYPE.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    INTERFACE Barks.\nOBJECT SECTION.\n{}LINKAGE SECTION.\n01 L OBJECT REFERENCE {header}.\nPROCEDURE DIVISION RETURNING L.\nEND PROGRAM PX.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n    PROGRAM PX\n    INTERFACE Barks.\nOBJECT SECTION.\n{}WORKING-STORAGE SECTION.\n01 O OBJECT REFERENCE {item}.\n\
             PROCEDURE DIVISION.\n    CALL PX RETURNING O\n    STOP RUN.\nEND PROGRAM M.\n\
             CLASS-ID. Dog INHERITS FROM Animal.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Dog IS CLASS \"dog\"\n    Animal IS CLASS \"animal\".\nOBJECT.\nEND OBJECT.\nEND CLASS Dog.\n\
             CLASS-ID. Animal INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    Base IS CLASS \"base\".\nOBJECT.\nEND OBJECT.\nEND CLASS Animal.\n",
            names("Dog"),
            names("Hound")
        );
        let model = analyzed(&source, &["unguaranteed"]);
        model.programs[1].refused.iter().map(|(_, why)| why.clone()).collect::<Vec<_>>()
    };
    // Hound is the name of the class Dog in the program: the file tells which class it is.
    for (header, item) in [
        ("Dog", "Hound"), ("Dog", "Animal"), ("Dog", ""), ("Dog ONLY", "Hound"), ("Dog ONLY", "Hound ONLY"), ("FACTORY OF Dog", "FACTORY OF Animal"), ("Barks", "Barks"), ("Barks", ""),
        // The source of Far is not here: the object is checked when it comes back.
        ("Far", "Animal"),
    ] {
        assert_eq!(refused(header, item), Vec::<String>::new(), "{header} {item}");
    }
    let place = "RETURNING O of the CALL of PX does not conform to L after RETURNING in the header of its program prototype (HRLHLHPDF620S007, HRLHLHPDF620S008)";
    for (header, item) in [("Animal", "Hound"), ("Animal", "Far"), ("", "Hound"), ("Dog", "Hound ONLY"), ("Dog ONLY", "Animal ONLY"), ("Dog", "FACTORY OF Hound"), ("FACTORY OF Dog", "Hound"), ("Barks", "Hound")] {
        assert_eq!(refused(header, item), [place], "{header} {item}");
    }
    for (header, item, why) in [
        ("Dog", "Barks", "whether DOG implements or inherits from the interface BARKS is not followed"),
        ("FACTORY OF Far", "FACTORY OF Animal", "this source does not tell whether FAR inherits from ANIMAL"),
        ("Dog", "ACTIVE-CLASS", "one of the two is described with ACTIVE-CLASS"),
        ("Nowhere", "Animal", "the CLASS-CONTROL paragraph does not have NOWHERE or ANIMAL"),
    ] {
        assert_eq!(refused(header, item), [format!("not supported: RETURNING O of the CALL of PX, as {why} (HRLHLHPDF620S008, HRLHLHPDFC03)")], "{header} {item}");
    }
}
