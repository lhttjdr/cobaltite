//! TYPEDEF, and items which are like others by TYPE, USAGE or SAME AS. The
//! lengths and which names are found are what GnuCOBOL 3.2 says.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

const T: &str = "01 S IS TYPEDEF.\n 05 A PIC 99 VALUE 7.\n  88 C VALUE 7.\n 05 B PIC X(3) OCCURS 4 INDEXED BY IX.\n\
    05 R REDEFINES B PIC X(12).\n77 E PIC 9(4) COMP IS TYPEDEF VALUE 5.\n";

fn model_of(source: &str) -> Model {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    analyze(&results.tree.unwrap(), Options { initialized: true, ..Options::of(Dialect::GnuCobol) })
}

fn model(data: &str, procedure: &str) -> Model {
    model_of(&format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
    ))
}

#[track_caller]
fn check(data: &str, procedure: &str, expected: &[&str]) {
    let m = model(data, procedure);
    let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(found, expected, "{data}\n{procedure}");
}

/// Offset and length of all in a record, with the names of what they are in.
#[track_caller]
fn check_layout(data: &str, record: &str, expected: &[&str]) {
    let m = model(data, "CONTINUE.");
    let p = &m.programs[0];
    let shown = |i: usize| match p.items[i].layout {
        Some(l) => format!("{} {}+{}", p.qualified_name(i), l.offset, l.size),
        None => format!("{} ?", p.qualified_name(i)),
    };
    let is_in = |&(i, _): &(usize, usize)| p.items[p.record_of(i)].name.as_deref() == Some(record);
    let found: Vec<String> = p.outline().into_iter().filter(is_in).map(|(i, _)| shown(i)).collect();
    assert_eq!(found, expected, "{data}");
}

#[test]
fn names_of_a_type_are_those_of_its_copies() {
    check(T, "DISPLAY S. DISPLAY E.", &[]);
    check(T, "DISPLAY A.", &["A is not defined"]);
    check(T, "DISPLAY A OF S.", &["A OF S is not defined"]);
    let one = format!("{T}01 X TYPE S.");
    check(&one, "DISPLAY A. DISPLAY A OF X B(2). IF C DISPLAY 'Y'. SET IX TO 2.", &[]);
    check(&one, "DISPLAY A OF S.", &["A OF S is not defined"]);
    let two = format!("{T}01 X TYPE S.\n01 Y USAGE S.");
    check(&two, "DISPLAY A.", &["A is ambiguous: it has 2 definitions"]);
    check(&two, "DISPLAY A OF Y. IF C OF X DISPLAY 'Y'. SET IX OF Y TO 2.", &[]);
    check("01 S TYPEDEF. 05 A PIC 9. 01 G. 05 X TYPE S. 05 Y TYPE S.", "DISPLAY A OF Y.", &[]);
}

#[test]
fn layouts() {
    let data = format!("{T}01 X TYPE S.");
    check_layout(&data, "X", &["X 0+14", "A OF X 0+2", "B OF X 2+3", "R OF X 2+12"]);
    let data = format!("{T}01 Z.\n 05 X TYPE S OCCURS 3.\n 05 Y USAGE E.");
    check_layout(&data, "Z", &["Z 0+44", "X OF Z 0+14", "A OF X OF Z 0+2", "B OF X OF Z 2+3", "R OF X OF Z 2+12", "Y OF Z 42+2"]);
    let data = format!("{T}01 S2 TYPEDEF. 05 M TYPE S. 05 N TYPE E.\n01 X TYPE S2.");
    check_layout(
        &data,
        "X",
        &["X 0+16", "M OF X 0+14", "A OF M OF X 0+2", "B OF M OF X 2+3", "R OF M OF X 2+12", "N OF X 14+2"],
    );
    check_layout("01 S. 05 A PIC 9(3). 01 X SAME AS S.", "X", &["X 0+3", "A OF X 0+3"]);
    check_layout("01 S TYPEDEF COMP. 05 A PIC 9(4). 01 X TYPE S.", "X", &["X 0+2", "A OF X 0+2"]);
    // Not the USAGE of a group around it, but its SIGN.
    check_layout("01 S TYPEDEF PIC 9(4). 01 X COMP. 05 Y TYPE S.", "X", &["X 0+4", "Y OF X 0+4"]);
    check_layout("01 S TYPEDEF PIC S9(4). 01 X SIGN LEADING SEPARATE. 05 Y TYPE S.", "X", &["X 0+5", "Y OF X 0+5"]);
    let data = "01 S TYPEDEF. 05 A PIC S9(3). 01 X SIGN LEADING SEPARATE. 05 Y TYPE S.";
    check_layout(data, "X", &["X 0+3", "Y OF X 0+3", "A OF Y OF X 0+3"]);
    let data = "01 S TYPEDEF PIC S9(5) COMP SYNC. 01 X. 05 F PIC X. 05 Y TYPE S.";
    check_layout(data, "X", &["X 0+8", "F OF X 0+1", "Y OF X 4+4"]);
    check_layout(
        "01 S TYPEDEF. 05 A PIC 9. 05 B PIC 99. 66 R RENAMES A THRU B.\n01 X TYPE S.",
        "X",
        &["X 0+3", "A OF X 0+1", "B OF X 1+2", "R OF X 0+3"],
    );
}

#[test]
fn values() {
    let m = model(&format!("{T}01 X TYPE E.\n01 Y TYPE S."), "CONTINUE.");
    let p = &m.programs[0];
    let value = |name: &str| p.items.iter().find(|i| i.name.as_deref() == Some(name)).unwrap().value.as_deref();
    assert_eq!((value("X"), value("A")), (Some("5"), Some("7")));
    assert!(p.items.iter().all(|i| i.value.is_some() == i.value_clause.is_some()));
}

#[test]
fn levels() {
    let m = model(&format!("{T}01 Z.\n 49 X TYPE S.\n77 Y TYPE S."), "CONTINUE.");
    let levels: Vec<u32> = m.programs[0].outline().iter().map(|&(i, _)| m.programs[0].items[i].level).collect();
    // S, E, Z, Y, each with what is in them.
    assert_eq!(levels, [1, 5, 5, 5, 77, 1, 49, 49, 49, 49, 77, 5, 5, 5]);
}

#[test]
fn names_within_a_type() {
    let data = "01 S TYPEDEF. 05 N PIC 9. 05 B OCCURS 1 TO 5 DEPENDING ON N ASCENDING KEY K INDEXED BY I. 10 K PIC 9.\n\
        01 X TYPE S.\n01 Y TYPE S.";
    check(data, "SEARCH ALL B OF X WHEN K OF X(I OF X) = 1 CONTINUE. DISPLAY B OF Y(1).", &[]);
    // It is the length of the table.
    check(data, "MOVE 3 TO N OF X.", &[]);
}

#[test]
fn types_of_a_containing_program() {
    let source = |global: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 S IS TYPEDEF {global}.\n 05 A PIC 99.\nPROCEDURE DIVISION.\nCALL 'N'. STOP RUN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X TYPE S.\n\
             PROCEDURE DIVISION.\nDISPLAY A OF X.\nEND PROGRAM N.\nEND PROGRAM M.\n"
        )
    };
    let m = model_of(&source("GLOBAL"));
    assert!(m.programs.iter().all(|p| p.issues.is_empty()), "{:?}", m.programs[1].issues);
    let x = &m.programs[1].items[0];
    assert_eq!((x.layout.unwrap().size, x.type_of), (2, Some((0, 0))));
    let m = model_of(&source(""));
    let texts: Vec<&str> = m.programs[1].issues.iter().map(|i| i.text.as_str()).collect();
    assert_eq!(texts, ["the length of X is not known: there is no TYPEDEF S before it", "A OF X is not defined"]);
}

#[test]
fn types_which_are_not_there() {
    let late = "01 X TYPE S.\n01 S PIC X TYPEDEF.";
    check(late, "CONTINUE.", &["the length of X is not known: there is no TYPEDEF S before it"]);
    check("01 X SAME AS S.", "CONTINUE.", &["the length of X is not known: there is no one item S before it"]);
}

#[test]
fn subscripts() {
    let data = format!("{T}01 Z.\n 05 X TYPE S OCCURS 5.");
    check(&data, "DISPLAY B(5 4) A(5).", &[]);
    check(&data, "DISPLAY B(5 4 1).", &["B needs 2 subscripts, but has 3"]);
    check(&data, "DISPLAY B(6 4).", &["B has no occurrence 6, only 1 to 5"]);
}

#[test]
fn references_to_the_type() {
    let m = model(&format!("{T}01 X TYPE S.\n01 Y USAGE E."), "CONTINUE.");
    let found: Vec<_> = m.programs[0].references.iter().map(|r| (r.name.as_str(), r.outcome.clone())).collect();
    let item = |i| Outcome::Resolved(Target { program: 0, definition: Definition::Item(i) });
    assert!(found.contains(&("S", item(0))) && found.contains(&("E", item(4))), "{found:?}");
}

#[test]
fn same_as_with_qualifiers() {
    let data = "01 R. 05 G. 10 A PIC X(3). 05 H. 10 A PIC X(5).\n01 X SAME AS A OF ";
    let size = |qualifiers: &str| {
        let m = model(&format!("{data}{qualifiers}."), "CONTINUE.");
        assert!(m.programs[0].issues.is_empty(), "{qualifiers}: {:?}", m.programs[0].issues);
        let x = m.programs[0].items.iter().find(|i| i.name.as_deref() == Some("X")).unwrap();
        x.layout.unwrap().size
    };
    assert_eq!((size("G"), size("H"), size("H IN R")), (3, 5, 5));
    let missing = |what: &str| format!("the length of X is not known: there is no one item {what} before it");
    check(&format!("{data}R."), "CONTINUE.", &[&missing("A OF R")]);
    check(&format!("{data}Z."), "CONTINUE.", &[&missing("A OF Z")]);
}

/// cobc does not compile these.
#[test]
fn clauses_and_entries_beside_a_type() {
    let refused = |entry: &str, expected: &str| check(&format!("{T}{entry}"), "CONTINUE.", &[expected]);
    refused("01 X PIC X TYPE S.", "PIC X cannot be given beside TYPE S");
    refused("01 X TYPE S USAGE COMP.", "USAGE COMP cannot be given beside TYPE S");
    refused("01 X PIC 9 USAGE E.", "PIC 9 cannot be given beside USAGE E");
    refused("01 Q PIC 9.\n01 X SAME AS Q SIGN LEADING.", "SIGN LEADING cannot be given beside SAME AS Q");
    refused("01 X TYPE E VALUE 6.", "X already has a VALUE by TYPE E");
    // Once, however many there are.
    refused("01 X TYPE S.\n 05 Y PIC X.\n 05 Z PIC X.", "Y cannot be in X, which gets all that is in it by TYPE S");
    // These are fine.
    check(&format!("{T}01 X.\n 05 Y TYPE E OCCURS 3.\n 05 V REDEFINES Y TYPE E."), "CONTINUE.", &[]);
    check("01 U PIC 9 TYPEDEF.\n01 X TYPE U VALUE 6.", "CONTINUE.", &[]);
}

/// Micro Focus, as the manual of Visual COBOL 11.0 has TYPEDEF and USAGE with the name of a type
/// (HRLHLHPDF40P, HRLHLHPDF40Q). Object COBOL 4.1, Net Express 3.0 to 4.0 and Server Express 2.0
/// have the same rules in English, 8.1.1.22 and 8.1.1.23 of their language reference.
mod micro_focus {
    use super::*;

    const S: &str = "01 S TYPEDEF.\n 05 A PIC 99.\n 05 B PIC X(3) OCCURS 4.\n  88 C VALUE 7.\n";

    fn model_mf(source: &str) -> Model {
        thread_local! {
            static PARSER: CobolParser =
                CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        }
        let results = PARSER.with(|p| p.parse_string(source));
        assert!(results.valid, "{:?}\n{source}", results.errors);
        analyze(&results.tree.unwrap(), Options { initialized: true, ..Options::of(Dialect::MicroFocus) })
    }

    #[track_caller]
    fn check(data: &str, procedure: &str, expected: &[&str]) {
        let m = model_mf(&format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
             PROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n"
        ));
        let found: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(found, expected, "{data}\n{procedure}");
    }

    #[test]
    fn usage_with_the_name_of_a_type() {
        // The example of HRLHLHEXAM0G, without the word USAGE as well.
        check(&format!("{S}01 X USAGE S."), "DISPLAY A OF X. DISPLAY B OF X(2). IF C OF X(2) DISPLAY 'Y'.", &[]);
        check(&format!("{S}01 X S."), "DISPLAY A OF X.", &[]);
        // The clauses which cannot be given beside it.
        let beside = |entry: &str, clause: &str| check(&format!("{S}{entry}"), "CONTINUE.", &[&format!("{clause} cannot be given beside USAGE S")]);
        beside("01 X USAGE S PIC X.", "PIC X");
        beside("01 X USAGE S VALUE 1.", "VALUE");
        beside("01 X USAGE S SIGN LEADING.", "SIGN LEADING");
        beside("01 X USAGE S SYNCHRONIZED.", "SYNCHRONIZED");
        beside("01 X USAGE S JUSTIFIED.", "JUSTIFIED");
        // S is a group, which cannot have it at all (HRLHLHPDF404); beside the type of a number the message is that of the others.
        let of_group = "X cannot have BLANK WHEN ZERO, as it has items in it, and the clause is only for elementary items: write it at each number in the group (HRLHLHPDF404, HRLHLHPDF40Q)";
        check(&format!("{S}01 X USAGE S BLANK WHEN ZERO."), "CONTINUE.", &[of_group]);
        check("01 N PIC 99 TYPEDEF.\n01 X USAGE N BLANK WHEN ZERO.", "CONTINUE.", &["BLANK WHEN ZERO cannot be given beside USAGE N"]);
        beside("01 X USAGE S USAGE COMP.", "USAGE COMP");
        // An explicit USAGE clause at a higher level in the same hierarchy.
        check(&format!("{S}01 G USAGE COMP.\n 05 X USAGE S."), "CONTINUE.", &["USAGE S cannot be given in X, as G has a USAGE clause"]);
        // No subordinate item, 66 and 88 included.
        let in_x = "cannot be in X, which gets all that is in it by USAGE S";
        check(&format!("{S}01 X USAGE S.\n 05 Y PIC X."), "CONTINUE.", &[&format!("Y {in_x}")]);
        check(&format!("{S}01 X USAGE S.\n 88 D VALUE 1."), "CONTINUE.", &[&format!("D {in_x}")]);
        // TYPE is for a type of .NET or JVM in managed COBOL.
        check(
            &format!("{S}01 X TYPE S."),
            "CONTINUE.",
            &[
                "not supported: TYPE S, as Micro Focus has USAGE S for a type of TYPEDEF, and TYPE for a type of .NET or JVM in managed COBOL",
                "the length of X is not known: TYPE S is for a type of .NET or JVM in managed COBOL",
            ],
        );
    }

    #[test]
    fn typedef_clause() {
        let beside = |data: &str, expected: &str| check(data, "CONTINUE.", &[expected]);
        beside("01 S TYPEDEF OCCURS 3.\n 05 A PIC 9.", "OCCURS cannot be given beside TYPEDEF");
        beside("01 T PIC X.\n01 S TYPEDEF REDEFINES T PIC X.", "REDEFINES cannot be given beside TYPEDEF");
        beside("01 S TYPEDEF GLOBAL.\n 05 A PIC 9.", "GLOBAL cannot be given beside TYPEDEF");
        beside("01 S TYPEDEF EXTERNAL.\n 05 A PIC 9.", "EXTERNAL cannot be given beside TYPEDEF");
        // The item has no length either, as that of an item with DYNAMIC LENGTH varies at run time (GUID-281996F7 of
        // Visual COBOL 7.0 to 12.0).
        check(
            "01 S TYPEDEF DYNAMIC LENGTH.\n 05 A PIC X.",
            "CONTINUE.",
            &["DYNAMIC LENGTH cannot be given beside TYPEDEF", "the length of S is not known: it has DYNAMIC LENGTH, so its length varies at run time"],
        );
        beside("01 G.\n 05 S TYPEDEF.\n  10 A PIC 9.", "TYPEDEF is only for an item of level 01 or 77, not of level 05");
        beside("01 FILLER TYPEDEF.\n 05 A PIC 9.", "TYPEDEF needs a name, so it cannot be FILLER");
        // VALUE is for the item with TYPEDEF and for the condition names, not for the other items.
        beside("01 S TYPEDEF. 05 A PIC 99 VALUE 7. 88 C VALUE 7.", "VALUE cannot be given in A, which is in a type");
        check("01 S TYPEDEF VALUE 1. 05 A PIC 99. 05 B REDEFINES A PIC X(2). 05 T OCCURS 3. 10 F PIC X. 88 C VALUE 7.", "CONTINUE.", &[]);
    }

    /// SAME AS is not supported by Micro Focus (GUID-68FB85DA of Visual COBOL 11.0, which shows how to do
    /// without it), and the grammars do not have it for Micro Focus: strict mode reports it, as it does not for
    /// GnuCOBOL, which has it.
    #[test]
    fn same_as_is_not_micro_focus_guid_68fb85da() {
        let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                      01 A PIC X(3).\n01 B SAME AS A.\nPROCEDURE DIVISION.\nSTOP RUN.\n";
        let objections = |dialect: &str| {
            let strict = Some(cobaltite_parser::Dialect::from_name(dialect).unwrap());
            let config = ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() };
            let r = CobolParser::new(config).unwrap().parse_string(source);
            assert!(r.valid, "{dialect}: {:?}", r.errors);
            r.warnings.iter().filter_map(|w| w.token.as_ref().map(|t| t.text().to_ascii_uppercase())).collect::<Vec<_>>()
        };
        assert!(objections("MF").iter().any(|t| t == "SAME"), "{:?}", objections("MF"));
        assert_eq!(objections("GC"), Vec::<String>::new());
    }

    #[test]
    fn names_within_a_type() {
        // The type itself is not a data item.
        check(&format!("{S}01 X USAGE S."), "DISPLAY S. DISPLAY A OF S.", &["S is a type, which is not a data item", "A OF S is not defined"]);
        check(S, "DISPLAY A.", &["A is not defined"]);
        // OCCURS DEPENDING ON in a type names the copy, as if written in the item (HRLHLHPDF40Q).
        check("01 S TYPEDEF. 05 N PIC 9. 05 T PIC X OCCURS 1 TO 5 DEPENDING ON N.\n01 X USAGE S.", "DISPLAY T OF X(1).", &[]);
        check("01 M PIC 9.\n01 S TYPEDEF. 05 T PIC X OCCURS 1 TO 5 DEPENDING ON M.\n01 X USAGE S.", "DISPLAY T OF X(1).", &[]);
    }

    #[test]
    fn types_of_other_programs() {
        let source = |first: &str, second: &str| {
            format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{first}\n\
                 PROCEDURE DIVISION.\nSTOP RUN.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{second}\n\
                 PROCEDURE DIVISION.\nDISPLAY A OF X.\nEND PROGRAM N.\nEND PROGRAM M.\n"
            )
        };
        let issues = |first: &str, second: &str| {
            let m = model_mf(&source(first, second));
            m.programs[1].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
        };
        // Previously defined in the same source file.
        assert_eq!(issues(S, "01 X USAGE S."), Vec::<String>::new());
        assert_eq!(issues("01 S PIC X.", "01 X USAGE S."), ["the length of X is not known: the rules of MF do not tell the size of USAGE S", "A OF X is not defined"]);
        assert_eq!(
            issues("01 S TYPEDEF. 05 A PIC 99.\n01 S TYPEDEF. 05 A PIC 9.", "01 X USAGE S."),
            ["there are several types S before this", "the length of X is not known: the rules of MF do not tell the size of USAGE S", "A OF X is not defined"]
        );
    }

    /// A type of the program around a contained one, which can use it as it has none of that name
    /// (2.2.4 of lrclan of Object COBOL 4.1, HRLHLHPDF40Q), with more items before it there than
    /// the contained program has: the items of the type are those of the program around, and a
    /// SAME AS beside it, whose qualifiers are looked up, names items of this program.
    #[test]
    fn types_of_the_program_around_lrclan() {
        let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                      01 A PIC X.\n01 B PIC X.\n01 C PIC X.\n01 S TYPEDEF.\n 05 F PIC 99.\n 05 G PIC X(3).\n\
                      PROCEDURE DIVISION.\nCALL 'N'\nSTOP RUN.\n\
                      IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
                      01 X USAGE S.\n01 Y SAME AS G OF X.\nPROCEDURE DIVISION.\nDISPLAY F OF X Y.\nEND PROGRAM N.\nEND PROGRAM M.\n";
        let m = model_mf(source);
        let n = &m.programs[1];
        assert!(n.issues.is_empty(), "{:?}", n.issues);
        let size = |name: &str| n.items.iter().find(|i| i.name.as_deref() == Some(name)).and_then(|i| i.layout).map(|l| l.size);
        assert_eq!((size("X"), size("Y")), (Some(5), Some(3)));
        let x = n.items.iter().position(|i| i.name.as_deref() == Some("X")).unwrap();
        let of_x = n.references.iter().filter(|r| r.name == "X").map(|r| r.outcome.clone()).collect::<Vec<_>>();
        assert!(of_x.contains(&Outcome::Resolved(Target { program: 1, definition: Definition::Item(x) })), "{of_x:?}");
    }

    #[test]
    fn types_of_a_call_prototype() {
        // HRLHLHPDF40P: a TYPEDEF in a call prototype can be referenced in any later source
        // line of the compilation group. HRLHLHPDF101: a compilation group is the source file
        // given to the compiler.
        let source = |first: &str, second: &str| {
            format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. PROT IS EXTERNAL PROGRAM.\nDATA DIVISION.\nLINKAGE SECTION.\n{first}\n\
                 PROCEDURE DIVISION.\nEND PROGRAM PROT.\n\
                 IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{second}\n\
                 PROCEDURE DIVISION.\nDISPLAY A OF X.\nEND PROGRAM M.\n"
            )
        };
        let issues = |first: &str, second: &str| {
            let m = model_mf(&source(first, second));
            m.programs[1].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
        };
        assert_eq!(issues(S, "01 X USAGE S."), Vec::<String>::new());
        assert_eq!(
            issues("01 S PIC X.", "01 X USAGE S."),
            ["the length of X is not known: the rules of MF do not tell the size of USAGE S", "A OF X is not defined"]
        );
    }

    /// The parameters and the returned item of a call prototype are types: sample.cpy of the example of
    /// call prototypes (HRLHLHEXAM02 of 3.0 to 11.0, HRLHLHEXAM01 of the Japanese 2.1 to 2.3 Update 2,
    /// lhexam02 of Server Express 4.0 SP2) has `entry … using by value int by reference uns-char delimited
    /// by reference complex-type returning int`, without headers; here also with them. A type stays no
    /// data item in the procedure division of an ordinary program. The example writes its C base types as level-77
    /// TYPEDEFs, which micro_focus_typedef_at_level_77_hrlhlhexam02 has as written; here they are of level 01.
    #[test]
    fn types_as_parameters_of_a_call_prototype_hrlhlhexam02() {
        let types = "01 UCHAR PIC X IS TYPEDEF.\n01 INT PIC S9(9) COMP-5 IS TYPEDEF.\n01 PAIR IS TYPEDEF.\n 02 N1 USAGE INT.\n 02 N2 USAGE INT.\n";
        let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P1 USAGE PAIR.\n01 R1 USAGE INT.\n\
                      PROCEDURE DIVISION.\nCALL \"c_function\" USING 1 \"TEXT\" P1 RETURNING R1.\nDISPLAY R1.\nSTOP RUN.\nEND PROGRAM M.\n";
        let entry = "ENTRY \"c_function\" USING BY VALUE INT BY REFERENCE UCHAR DELIMITED BY REFERENCE PAIR RETURNING INT.\n";
        let headless = format!("PROGRAM-ID. \"c_types\" IS EXTERNAL.\n{types}{entry}END PROGRAM \"c_types\".\n{caller}");
        let headers = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. \"c_types\" IS EXTERNAL.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{types}\
             PROCEDURE DIVISION USING BY VALUE INT BY REFERENCE UCHAR RETURNING INT.\n{entry}END PROGRAM \"c_types\".\n{caller}"
        );
        for source in [headless, headers] {
            let m = model_mf(&source);
            let issues: Vec<&str> = m.programs.iter().flat_map(|p| p.issues.iter().map(|i| i.text.as_str())).collect();
            assert_eq!(issues, Vec::<&str>::new(), "{source}");
        }
        check(S, "DISPLAY S.", &["S is a type, which is not a data item"]);
        // Outside a call prototype the same places do not take a type (HRLHLHPDF40P: no storage).
        for (header, statements) in [("", "ENTRY \"E\" USING S."), (" USING S", "CONTINUE."), (" RETURNING S", "CONTINUE.")] {
            let source = format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{S}LINKAGE SECTION.\n01 L1 PIC X.\n\
                 PROCEDURE DIVISION{header}.\n{statements}\nSTOP RUN.\n"
            );
            let m = model_mf(&source);
            let issues: Vec<&str> = m.programs[0].issues.iter().map(|i| i.text.as_str()).collect();
            assert!(issues.contains(&"S is a type, which is not a data item"), "{issues:?}\n{source}");
        }
    }

    /// TYPEDEF at level 77 on an elementary item, as at level 01. sample.cpy of the example of call prototypes, as
    /// written after the editing the example asks for, has "Level 77's that map all the basic C data types to COBOL
    /// typedefs" (HRLHLHEXAM02 of the English 2.1 and the Japanese 3.0 to 11.0, HRLHLHEXAM01 of the Japanese 2.1 to
    /// 2.3 Update 2, lhexam02 of Server Express 4.0 SP2), and h2cpy writes level-77 typedefs (prh2cp of Object COBOL
    /// 4.1, Server Express 2.0 and 4.0 SP2). Only the syntax rule of HRLHLHPDF40P says level 01; no COBCH message ties
    /// TYPEDEF to a level (docs/evidence/README.md#mf-typedef-level-77; PM ruling, T0549, T0550). Levels 02 to 49 stay
    /// refused (HRLHLHPDF40P).
    #[test]
    fn micro_focus_typedef_at_level_77_hrlhlhexam02() {
        let sample = " program-id. \"c_typedefs\" is external.\n\
                      \x2077  uns-char               pic x             is typedef.\n\
                      \x2077  int                    pic s9(9)  comp-5 is typedef.\n\
                      \x2077  long                   pic s9(9)  comp-5 is typedef.\n\
                      \x2077  data-pointer                     pointer is typedef.\n\
                      \x2001 num-type           is typedef       usage int.\n\
                      \x2001 complex-type       is typedef.\n\
                      \x20    02 num1              usage int.\n\
                      \x20    02 num2              usage long.\n\
                      \x20entry \"my_C_function\" using\n\
                      \x20        by value      int\n\
                      \x20        by reference  uns-char delimited\n\
                      \x20        by reference  complex-type\n\
                      \x20    returning         int\n\
                      \x20    .\n\
                      \x20end program \"c_typedefs\".\n";
        // The program of the example, inlined in place of its `copy 'sample.cpy'`, with the header of the data division,
        // which it leaves out, `ws-parm-3` for its `ws-parm -3`, and without some of its DISPLAY statements;
        // only `check` is done here, as the C function is not there to call.
        let prog = " identification division.\n program-id.  prog.\n data division.\n working-storage section.\n\
                    \x2001  ws-parm-1                       usage num-type.\n\
                    \x2001  ws-parm-2                       pic x(50)\n\
                    \x20     value \"This is a PIC X string from COBOL\".\n\
                    \x2001  ws-parm-3                       usage complex-type.\n\
                    \x2001  ws-return-code                  usage int.\n\
                    \x20procedure division.\n main-code section.\n\
                    \x20    display \"prog: started\"\n\
                    \x20    move 123     to ws-parm-1\n\
                    \x20    move 1       to num1 IN ws-parm-3\n\
                    \x20    move 2       to num2 IN ws-parm-3\n\
                    \x20    call \"my_C_function\" using ws-parm-1\n\
                    \x20                               ws-parm-2\n\
                    \x20                               ws-parm-3\n\
                    \x20                         returning ws-return-code\n\
                    \x20    end-call\n\
                    \x20    display \"prog: 'my_C_function' return code = \"\n\
                    \x20            ws-return-code\n\
                    \x20    call \"my_C_function\" using 0\n\
                    \x20                               OMITTED\n\
                    \x20                               OMITTED\n\
                    \x20                         returning ws-return-code\n\
                    \x20    end-call\n\
                    \x20    exit program\n\
                    \x20    stop run.\n";
        let m = model_mf(&format!("{sample}{prog}"));
        let issues: Vec<&str> = m.programs.iter().flat_map(|p| p.issues.iter().map(|i| i.text.as_str())).collect();
        assert_eq!(issues, Vec::<&str>::new());
        let p = m.programs.iter().find(|p| p.items.iter().any(|i| i.name.as_deref() == Some("WS-PARM-1"))).unwrap();
        let size = |name: &str| p.items.iter().find(|i| i.name.as_deref() == Some(name)).and_then(|i| i.layout).map(|l| l.size);
        assert_eq!(
            [size("WS-PARM-1"), size("WS-PARM-3"), size("WS-RETURN-CODE")],
            [Some(4), Some(8), Some(4)]
        );

        // In an ordinary program too: the type is no data item, an item of it has its length and VALUE.
        let data = "77 USHORT PIC 9(4) COMP-5 TYPEDEF VALUE 7.\n01 X USAGE USHORT.\n77 Y USHORT.\n";
        check(data, "DISPLAY X Y.", &[]);
        check(data, "DISPLAY USHORT.", &["USHORT is a type, which is not a data item"]);
        // A level-77 TYPEDEF stays elementary: a level 77 item is never the parent of what follows, so an item of
        // levels 02 to 49 after it has no level 01 item and is refused, as after any level 77 item, and the type has
        // no PICTURE. Condition names (88) are its own.
        let m = model_mf(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             77 T IS TYPEDEF.\n 05 A PIC 9.\n 05 B PIC X.\n01 X USAGE T.\nPROCEDURE DIVISION.\nSTOP RUN.\n",
        );
        let issues: Vec<(&str, &str)> = m.programs[0].issues.iter().map(|i| (i.id, i.text.as_str())).collect();
        assert_eq!(
            issues,
            [
                (ids::DATA_NO_LEVEL_01, "level 05 item without a level 01 item"),
                (ids::DATA_NO_LEVEL_01, "level 05 item without a level 01 item"),
                (ids::LAYOUT_LENGTH, "the length of T is not known: no PICTURE"),
                (ids::LAYOUT_LENGTH, "the length of X is not known: no PICTURE"),
            ]
        );
        assert!(m.programs[0].issues.iter().filter(|i| i.id == ids::DATA_NO_LEVEL_01).all(|i| i.certainty == Certainty::Sure), "{issues:?}");
        check("77 E PIC 9 TYPEDEF.\n 88 E1 VALUE 1.\n01 X USAGE E.", "IF E1 OF X DISPLAY 'Y'.", &[]);
        // The other levels stay refused, also for an elementary item.
        let refused = |data: &str, level: &str| check(data, "CONTINUE.", &[&format!("TYPEDEF is only for an item of level 01 or 77, not of level {level}")]);
        refused("01 G.\n 05 S PIC 9 TYPEDEF.", "05");
        refused("01 G.\n 02 S PIC 9 TYPEDEF.", "02");
        refused("01 G.\n 49 S PIC 9 TYPEDEF.", "49");
    }
}

/// [MF] `AS name` behind a pointer or ADDRESS OF in SET is the coercion of a typed pointer where the name is a typedef, whatever its
/// name, wherever the operand has its last word (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0), and an object view where it is
/// a class (format 5 of identifiers, HRLHLHCLANU045F010).
#[test]
fn as_and_a_typedef_is_a_coercion_orn0qz4xgkl2etab_kfgiw() {
    fn count(node: &std::rc::Rc<cobaltite_core::trees::Tree>, name: &str) -> usize {
        node.is_node_named(name) as usize + node.children().iter().map(|c| count(c, name)).sum::<usize>()
    }
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let analyzed = |source: &str| {
        let results = parser.parse_string(source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let tree = results.tree.unwrap();
        let before = tree.all_text();
        let m = analyze(&tree, Options { initialized: true, ..Options::of(Dialect::MicroFocus) });
        // The same words in the same order.
        assert_eq!(tree.all_text(), before);
        let found = (count(&tree, "pointerCoercion"), count(&tree, "objectView"));
        // Doing it again changes nothing.
        analyze(&tree, Options { initialized: true, ..Options::of(Dialect::MicroFocus) });
        assert_eq!((count(&tree, "pointerCoercion"), count(&tree, "objectView")), found);
        // Without the platform nothing tells how long a group with a pointer is.
        let issues: Vec<String> = m.programs.iter().flat_map(|p| &p.issues).map(|i| i.text.clone()).filter(|t| !t.starts_with("the length of PG is not known")).collect();
        (found.0, found.1, issues)
    };
    let source = |repository: &str, name: &str, types: &str, set: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\n{repository}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{types}01 T1 TYPEDEF.\n 03 C1 PIC X(4).\n\
             01 P1 POINTER T1.\n01 PG.\n 03 PQ POINTER T1 OCCURS 3.\n01 P2 POINTER TO {name}.\n01 G T1.\n01 PU POINTER.\nLINKAGE SECTION.\n01 L T1.\n\
             PROCEDURE DIVISION.\nSET {set}\nSTOP RUN.\n"
        )
    };
    for name in ["TYPE2", "KIND2"] {
        let types = format!("01 {name} TYPEDEF.\n 03 C2 PIC X(4).\n");
        for set in ["P2 TO P1 AS T", "P2 TO ADDRESS OF G AS T", "P2 TO PQ(2) AS T", "P2 TO PQ OF PG(2) AS T", "P2 AS T TO PU", "ADDRESS OF L AS T TO P2"] {
            let set = set.replace(" AS T", &format!(" AS {name}"));
            assert_eq!(analyzed(&source("", name, &types, &set)), (1, 0, vec![]), "{set}");
        }
        // A typedef of a program before this one.
        let before = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. B.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{types}PROCEDURE DIVISION.\nGOBACK.\nEND PROGRAM B.\n");
        let set = format!("P2 TO ADDRESS OF G AS {name}");
        assert_eq!(analyzed(&(before.clone() + &source("", name, "", &set) + "END PROGRAM M.\n")), (1, 0, vec![]), "{set}");
        // The class of that name which the program has in its REPOSITORY.
        let repository = format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n CLASS {name} AS \"k\".\n");
        let view = source(&repository, "T1", "", &format!("PU TO PU AS {name}"));
        let (coercions, views, _) = analyzed(&(before + &view + "END PROGRAM M.\n"));
        assert_eq!((coercions, views), (0, 1), "{view}");
    }
    let (coercions, views, issues) = analyzed(&source("", "KIND2", "01 KIND2 TYPEDEF.\n 03 C2 PIC X(4).\n", "P2 TO ADDRESS OF G AS KIND3"));
    assert_eq!((coercions, views), (0, 1));
    assert!(issues.iter().any(|i| i.contains("there is no TYPEDEF KIND3 in this program for AS")) && !issues.iter().any(|i| i.contains("must match")), "{issues:?}");
}

/// What `check` tells of a statement with pointers to two types, of the dialect.
fn told_of(statement: &str, dialect: Dialect) -> Vec<(String, String)> {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T1 TYPEDEF.\n 03 C1 PIC X(4).\n01 KIND2 TYPEDEF.\n 03 C2 PIC X(4).\n\
         01 P1 POINTER T1.\n01 Q1 POINTER T1.\n01 P2 POINTER TO KIND2.\n01 PU POINTER.\n01 G T1.\n01 G2 KIND2.\nLINKAGE SECTION.\n01 L T1.\n\
         PROCEDURE DIVISION.\n{statement}\nSTOP RUN.\n"
    );
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let m = analyze(&results.tree.unwrap(), Options { initialized: true, ..Options::of(dialect) });
    m.programs.iter().flat_map(|p| &p.issues).map(|i| (i.id.to_string(), i.text.clone())).filter(|(id, _)| id.starts_with("check.dereference") || id.starts_with("check.moves") || id.starts_with("lint.portability")).collect()
}

/// DAT-948 to DAT-956 and DAT-976 (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0): each fault is told once, by one name, and SET and MOVE
/// with the same operands are told the same.
#[test]
fn set_and_move_of_pointers_are_told_the_same_orn0qz4xgkl2etab_kfgiw() {
    let types = |a: &str, b: &str, from: &str, of: &str| format!("{a} is a pointer to {b}, and {from} is of {of}: the types must match, which AS can make them");
    let unknown = "there is no TYPEDEF KIND3 in this program for AS".to_string();
    let cases = [
        ("P1", "Q1", None),
        ("P1", "PU", None),
        ("PU", "P2", None),
        ("P1 AS KIND2", "P2", None),
        ("P1", "P2 AS T1", None),
        ("P1", "P2", Some(types("P2", "KIND2", "P1", "T1"))),
        ("P1", "Q1 P2", Some(types("P2", "KIND2", "P1", "T1"))),
        ("P1", "Q1 AS KIND2", Some(types("Q1", "KIND2", "P1", "T1"))),
        ("P1", "P2 Q1 AS T1", Some(types("P2", "KIND2", "P1", "T1"))),
        ("P1 AS KIND2", "Q1", Some(types("Q1", "T1", "P1", "KIND2"))),
        ("ADDRESS OF G2", "P1", Some(types("P1", "T1", "ADDRESS OF G2", "KIND2"))),
        ("P2", "ADDRESS OF L", Some(types("ADDRESS OF L", "T1", "P2", "KIND2"))),
        // Whether the types match or not, and also where a type is not known.
        ("P1 AS KIND3", "Q1", Some(unknown.clone())),
        ("P1 AS KIND3", "P2", Some(unknown.clone())),
        ("PU AS KIND3", "PU", Some(unknown.clone())),
        ("P1", "P2 AS KIND3", Some(unknown.clone())),
        ("P2", "ADDRESS OF L AS KIND3", Some(unknown)),
    ];
    for (from, to, expected) in cases {
        for statement in [format!("SET {to} TO {from}"), format!("MOVE {from} TO {to}")] {
            let told = told_of(&statement, Dialect::MicroFocus);
            assert_eq!(told.len(), expected.is_some() as usize, "{statement}: {told:?}");
            if let (Some(text), Some((_, is))) = (&expected, told.first()) {
                assert!(is.starts_with(&format!("{statement}: {text}")), "{statement}: {is}");
            }
        }
    }
}

/// DAT-960: MOVE of a pointer to a pointer is no remark for Micro Focus, which has it (HRLHLHPDFA02 of Enterprise Developer 2.1), and one for a
/// dialect without a rule for it. DAT-959: with an item of another kind it is an error.
#[test]
fn move_of_a_pointer_by_the_rules_hrlhlhpdfa02() {
    assert_eq!(told_of("MOVE PU TO PU", Dialect::MicroFocus), []);
    let told = told_of("MOVE G TO PU", Dialect::MicroFocus);
    assert!(matches!(told.as_slice(), [(id, _)] if id == "check.moves.kinds"), "{told:?}");
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P POINTER.\n01 Q POINTER.\nPROCEDURE DIVISION.\nMOVE P TO Q\nSTOP RUN.\n";
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let tree = parser.parse_string(source).tree.unwrap();
    let m = analyze(&tree, Options { initialized: true, ..Options::of(Dialect::Fujitsu) });
    let ids: Vec<&str> = m.programs[0].issues.iter().map(|i| i.id).filter(|id| id.starts_with("lint.portability")).collect();
    assert_eq!(ids, ["lint.portability.not-all-compilers"]);
}

/// DAT-977: MOVE of a pointer to one which shares storage with it does what SET does (HRLHLHPDFA02 of Enterprise Developer 2.1), so `check` tells
/// both of the point URR061 (HRLHLHDPF60RU031), and neither of one pointer on both sides.
#[test]
fn move_of_a_pointer_to_its_own_storage_hrlhlhpdfa02() {
    let told = |statement: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PO POINTER.\n01 PX REDEFINES PO POINTER.\n\
             01 HO PROGRAM-POINTER.\n01 HX REDEFINES HO PROGRAM-POINTER.\nPROCEDURE DIVISION.\n{statement}\nSTOP RUN.\n"
        );
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let m = analyze(&parser.parse_string(&source).tree.unwrap(), Options { initialized: true, ..Options::of(Dialect::MicroFocus) });
        m.programs[0].issues.iter().filter(|i| i.id == "check.storage.shared").count()
    };
    for statement in ["SET PX TO PO", "MOVE PO TO PX", "MOVE PX TO PO", "SET HX TO HO", "MOVE HO TO HX"] {
        assert_eq!(told(statement), 1, "{statement}");
    }
    for statement in ["SET PO TO PO", "MOVE PO TO PO", "SET PX TO ADDRESS OF PO", "MOVE ADDRESS OF PO TO PX"] {
        assert_eq!(told(statement), 0, "{statement}");
    }
}
