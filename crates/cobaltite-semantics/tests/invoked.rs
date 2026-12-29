//! [MF] The INVOKED phrase of the PROCEDURE DIVISION header (HRLHLHOOXT08): the point UCA017 of a call prototype, and
//! the verb-signatures of a method interface definition. See `cobaltite_semantics::invoked`.

use std::sync::Arc;

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

/// The model of `source` with these levels of `--unspecified`, and the points accepted while it was analysed.
fn analyzed(source: &str, levels: &[&str]) -> (Model, Vec<String>) {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    for level in levels {
        rules.unspecified.take(level).unwrap();
    }
    cobaltite_rules::unspecified::take_reached();
    let model = analyze(&results.tree.unwrap(), Options { rules: Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
    let noticed = cobaltite_rules::unspecified::take_reached().into_iter().map(|(n, _)| n.text).collect();
    (model, noticed)
}

/// What was refused, as (the text of the node, the text of the refusal).
fn refused(model: &Model) -> Vec<(String, String)> {
    model.programs.iter().flat_map(|p| &p.refused).map(|(node, why)| (text_of(node), why.clone())).collect()
}

/// The errors of the verb-signatures, as (the text of the node, the text of the error).
fn signatures(model: &Model) -> Vec<(String, String)> {
    let issues = model.programs.iter().flat_map(|p| &p.issues).filter(|i| i.id == ids::OBJECTS_INVOKED);
    issues.map(|i| (text_of(&i.node), i.text.clone())).collect()
}

/// A call prototype with INVOKED, as the copybook DSLANG.CPY of Dialog System has them, and a program after it.
const PROTOTYPE: &str = "PROGRAM-ID. PROTO IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC 9(8) COMP-X.\n01 B PIC X(255).\n\
                         PROCEDURE DIVISION USING A B\n    INVOKED AS ==SHOW-BOX <a> <b>== OR FUNCTION ==BOX-OF <a>==.\nEND PROGRAM PROTO.\n\
                         IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    DISPLAY 'T'\n    STOP RUN.\nEND PROGRAM T.\n";

/// HRLHLHOOXT08 puts INVOKED only in a method interface definition nested within an external class, and the header of
/// a call prototype, format 2, has none (HRLHLHDPF602, HRLHLHPDF604IMG). So INVOKED in a call prototype is the point
/// UCA017: refused by default at the phrase, with both pages; accepted with `unguaranteed`, by code, name or prefix,
/// with a warning naming HRLHLHOOXT08 and no refusal; `measured` stays refused, as no source may be measured for MF.
#[test]
fn invoked_in_a_call_prototype_is_uca017_hrlhlhooxt08_hrlhlhpdf604img() {
    let place = "INVOKED in the PROCEDURE DIVISION header of the call prototype PROTO, which no page of Micro Focus defines: INVOKED \
                 is in a method interface definition, nested within an external class, with one of <OBJECT>, <SELF> and <THIS> in \
                 each verb-signature (HRLHLHOOXT08), and the header of a call prototype has no INVOKED (HRLHLHDPF602, HRLHLHPDF604IMG)";
    let point = "(UCA017 unspecified.calls.invoked-in-call-prototype-mf, unknown: INVOKED in the PROCEDURE DIVISION header of a call prototype";
    let (model, noticed) = analyzed(PROTOTYPE, &[]);
    let found = refused(&model);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].0.starts_with("INVOKED AS"), "{found:?}");
    assert!(found[0].1.starts_with(place) && found[0].1.contains(point), "{found:?}");
    assert!(found[0].1.ends_with("--unspecified UCA017=<level> accepts it with unguaranteed)"), "{found:?}");
    assert!(noticed.is_empty(), "{noticed:?}");
    // check tells it as not supported, at the phrase.
    let issues: Vec<&Issue> = model.programs.iter().flat_map(|p| &p.issues).filter(|i| i.id == ids::UNSUPPORTED).collect();
    assert!(issues.iter().any(|i| i.text.contains(point) && text_of(&i.node).starts_with("INVOKED AS")), "{issues:?}");
    // The same with INVOKE, and without AS (HRLHLHOOXT08IMG).
    for other in ["INVOKE AS ==SHOW-BOX", "INVOKED ==SHOW-BOX"] {
        let (model, _) = analyzed(&PROTOTYPE.replace("INVOKED AS ==SHOW-BOX", other), &[]);
        assert!(refused(&model).iter().any(|(_, why)| why.contains(point)), "{other}");
    }

    for levels in [&["UCA017=unguaranteed"][..], &["unspecified.calls.invoked-in-call-prototype-mf=unguaranteed"], &["UCA=unguaranteed"], &["unguaranteed"]] {
        let (model, noticed) = analyzed(PROTOTYPE, levels);
        assert_eq!(refused(&model), Vec::<(String, String)>::new(), "{levels:?}");
        assert_eq!(noticed.len(), 1, "{levels:?}: {noticed:?}");
        assert!(noticed[0].starts_with("UCA017 unspecified.calls.invoked-in-call-prototype-mf, unknown: ") && noticed[0].contains("as-written is used, which no manual guarantees (the phrase is taken as it is written") && noticed[0].contains("(HRLHLHOOXT08)"), "{levels:?}: {noticed:?}");
        // The signatures of a prototype have no object, and are not checked for one.
        assert_eq!(signatures(&model), Vec::<(String, String)>::new(), "{levels:?}");
    }
    let (model, noticed) = analyzed(PROTOTYPE, &["measured"]);
    let found = refused(&model);
    assert!(found.len() == 1 && found[0].1.contains(point) && found[0].1.contains("; measured was asked, but no source may be measured for MF"), "{found:?}");
    assert!(noticed.is_empty(), "{noticed:?}");

    // Without INVOKED a prototype reaches no point.
    let (model, noticed) = analyzed(&PROTOTYPE.replace("\n    INVOKED AS ==SHOW-BOX <a> <b>== OR FUNCTION ==BOX-OF <a>==", ""), &[]);
    assert_eq!((refused(&model), noticed), (Vec::new(), Vec::new()));
}

/// HRLHLHOOXT08: "The words <OBJECT>, <SELF> and <THIS> are equivalent. One of them must be present once and only once
/// in each verb-signature." A verb-signature of a method interface definition with none of them, or with two, is an
/// error, with FUNCTION too; one with one of them, in any case, is not. No point is reached in a method.
#[test]
fn verb_signatures_of_a_method_interface_hrlhlhooxt08() {
    let class = |phrase: &str| {
        format!(
            "CLASS-ID. C1 IS EXTERNAL.\nOBJECT.\nMETHOD-ID. \"M1\".\nDATA DIVISION.\nLINKAGE SECTION.\n01 L1 PIC X.\n01 R1 PIC X.\n\
             PROCEDURE DIVISION USING L1 RETURNING R1\n    {phrase}.\nEND METHOD \"M1\".\nEND OBJECT.\nEND CLASS C1.\n"
        )
    };
    let rule = "which are equivalent: one of them must be present once and only once in each verb-signature (HRLHLHOOXT08)";
    for phrase in ["INVOKED AS ==ADDIT <SELF> <L1>==", "INVOKED ==ADDIT <object> TO <L1>== OR FUNCTION ==ADD2 <THIS> <L1>=="] {
        let (model, noticed) = analyzed(&class(phrase), &[]);
        assert_eq!((signatures(&model), refused(&model), noticed), (Vec::new(), Vec::new(), Vec::new()), "{phrase}");
    }
    let (model, _) = analyzed(&class("INVOKED AS ==ADDIT <SELF> <L1>== OR AS FUNCTION ==ADD2 <L1>=="), &[]);
    let found = signatures(&model);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].1, format!("the verb-signature {} has none of <OBJECT>, <SELF> and <THIS>, {rule}", found[0].0.trim()), "{found:?}");
    assert!(found[0].0.contains("ADD2"), "{found:?}");
    let (model, _) = analyzed(&class("INVOKED ==TWICE <SELF> TO <THIS>=="), &[]);
    let found = signatures(&model);
    assert!(found.len() == 1 && found[0].1.contains(" has 2 of <OBJECT>, <SELF> and <THIS>, ") && found[0].1.ends_with(rule), "{found:?}");
    // An error of the program: check counts it, and run lowers nothing of it.
    let issue = model.programs.iter().flat_map(|p| &p.issues).find(|i| i.id == ids::OBJECTS_INVOKED).unwrap();
    assert_eq!(issue.certainty, Certainty::Sure);
}

/// The errors of INVOKED where it is in no format, as (the text of the node, the text of the error, its certainty).
fn elsewhere(model: &Model) -> Vec<(String, String, Certainty)> {
    let issues = model.programs.iter().flat_map(|p| &p.issues).filter(|i| i.id == ids::OBJECTS_INVOKED_PLACE);
    issues.map(|i| (text_of(&i.node), i.text.clone(), i.certainty)).collect()
}

/// HRLHLHOOXT08: "A method interface definition must be nested within an external class", and the INVOKED phrase is in
/// its header; no other format has it (HRLHLHDPF602, HRLHLHPDF604IMG). So INVOKED in an ordinary program, in a program
/// prototype with IS PROTOTYPE and in a method of a class which is not external is an error of the program, at the phrase,
/// at every level of `--unspecified` (it is no point), and without the check of the verb-signatures of a method
/// interface: a signature with <SELF> in a method of a class which is not external is still an error, one without is
/// not told twice.
#[test]
fn invoked_outside_a_method_of_an_external_class_is_an_error_hrlhlhooxt08() {
    let rule = ": the INVOKED phrase is in the header of a method interface definition, and \"a method interface definition must be \
                nested within an external class\" (HRLHLHOOXT08)";
    let program = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X.\n\
                   PROCEDURE DIVISION USING A\n    INVOKED AS ==SHOW-BOX <a>==.\n    DISPLAY 'T'\n    GOBACK.\nEND PROGRAM T.\n";
    let prototype = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PP IS PROTOTYPE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X.\n\
                     PROCEDURE DIVISION USING A\n    INVOKED AS ==SHOW-BOX <a>==.\nEND PROGRAM PP.\n";
    let class = |phrase: &str| {
        format!(
            "CLASS-ID. C1.\nOBJECT.\nMETHOD-ID. M1.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L1 PIC X.\n\
             PROCEDURE DIVISION USING L1\n    {phrase}.\nEND METHOD M1.\nEND OBJECT.\nEND CLASS C1.\n"
        )
    };
    let cases = [
        (program.to_string(), "INVOKED in the PROCEDURE DIVISION header of the program T"),
        (prototype.to_string(), "INVOKED in the PROCEDURE DIVISION header of the program prototype PP (IS PROTOTYPE)"),
        (class("INVOKED AS ==ADDIT <SELF> <L1>=="), "INVOKED in the PROCEDURE DIVISION header of the method M1 of the class C1, which is not external"),
        (class("INVOKED ==ADD2 <L1>=="), "INVOKED in the PROCEDURE DIVISION header of the method M1 of the class C1, which is not external"),
    ];
    // The name of the class is whole, however CLASS-ID goes on.
    let named = |head: &str| class("INVOKED ==ADD2 <L1>==").replace("CLASS-ID. C1.", &format!("CLASS-ID {head}.")).replace("END CLASS C1.", "END CLASS Acc-1B.");
    let whole = "INVOKED in the PROCEDURE DIVISION header of the method M1 of the class ACC-1B, which is not external";
    let cases = cases.into_iter().chain([(named("Acc-1B AS \"x.y\""), whole), (named("Acc-1B INHERITS FROM Base"), whole)]).collect::<Vec<_>>();
    for (source, unit) in &cases {
        for levels in [&[][..], &["unguaranteed"], &["measured"]] {
            let (model, noticed) = analyzed(source, levels);
            let found = elsewhere(&model);
            assert_eq!(found.len(), 1, "{unit} {levels:?}: {found:?}");
            assert!(found[0].0.starts_with("INVOKED"), "{found:?}");
            assert_eq!(found[0].1.trim_start_matches('"'), format!("{unit}{rule}").trim_start_matches('"'), "{found:?}");
            assert_eq!(found[0].2, Certainty::Sure, "{found:?}");
            assert_eq!((signatures(&model), refused(&model), noticed), (Vec::new(), Vec::new(), Vec::new()), "{unit} {levels:?}");
        }
    }
    // The method of the same class with IS EXTERNAL is a method interface definition: no such error.
    let (model, _) = analyzed(&class("INVOKED AS ==ADDIT <SELF> <L1>==").replace("CLASS-ID. C1.", "CLASS-ID. C1 IS EXTERNAL."), &[]);
    assert_eq!((elsewhere(&model), signatures(&model)), (Vec::new(), Vec::new()));
    // Without INVOKED none of them is told anything of it.
    let (model, _) = analyzed(&program.replace("\n    INVOKED AS ==SHOW-BOX <a>==", ""), &[]);
    assert_eq!(elsewhere(&model), Vec::new());
}
