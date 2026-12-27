//! The syntax diagrams of the Language Reference of Micro Focus, transcribed once each into
//! `tests/diagrams/mf/<id>.ebnf` (the format is in `tests/diagrams/README.md`), against the
//! grammar. From each diagram sentences are made which take each alternative, each optional
//! part and each repetition at least once; each goes into a small program, which is parsed:
//!
//! - at each level whose books have the diagram, Micro Focus takes it without a warning;
//! - with `FLAG` of a dialect (strict mode of `FLAGAS"S"`), it is reported if and only if it
//!   goes through a box none of whose icons that dialect has (HRLHLHNOTN);
//! - where another version of the same diagram cannot make the sentence, the levels of that
//!   version report it.
//!
//! What the grammar does on purpose otherwise is written in the spec as `known:`, and checked
//! to stay so. A level which does not take a sentence of its own diagram is a gap of the grammar,
//! unless the line says why it need not (`accepted (with OSVS)`, checked with the directive, or
//! `accepted (slip)`). The coverage is printed: diagrams transcribed of all, and for each version
//! the sentences its level takes, those it does not take by such an exception, and the gaps (pinned
//! by `Book::coverage`). Strict mode is measured the same way: a level which does not report a
//! sentence that only other versions make is a gap, unless the line says why it need not
//! (`flagged (sourced)`, `flagged (elsewhere)`); the checks, exceptions and gaps of each level are
//! pinned by `Book::strict`.
//!
//! The diagrams of the Language References of IBM Enterprise COBOL are transcribed the same way
//! into `tests/diagrams/ibm/`, with the versions of those books; they have no `FLAG`.
//!
//! The railroad diagrams of the embedded SQL of OpenESQL (HRDBRHESQL pages of Visual COBOL 11.0) are
//! in `tests/diagrams/openesql/`, checked with strict mode of Micro Focus and `--sql openesql`.

// The cases of a test on several threads, shared with the tests of the command line.
#[path = "../../../apps/cobaltite-cli/tests/parallel/mod.rs"]
mod parallel;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat};


/// The books whose diagrams are transcribed: the specs of each are in `tests/diagrams/<dir>`, the
/// lists of its diagrams by chapter in `tests/diagrams/<lists>`.
struct Book {
    title: &'static str,
    dir: &'static str,
    lists: &'static str,
    /// The versions of the book, and the dialect of the grammar which each is.
    versions: &'static [(&'static str, &'static str)],
    /// The dialects of `FLAG`, and the icons each has; none for books without `FLAG`.
    flags: &'static [(&'static str, &'static [&'static str])],
    /// The diagrams of the newest version, all lists but `older` together.
    all: usize,
    /// Lists of diagrams which only older versions have, which do not count to `all`.
    older: &'static [&'static str],
    /// The program has `LABEL RECORDS` in its FD, as FLAG"ANS74" wants it.
    label: bool,
    /// Each diagram which the first version does not have says by `before:` what the levels
    /// before it do with its syntax, as strict mode goes by level (docs/dialects/compatibility-notes/strict-mode.md,
    /// note 4).
    by_level: bool,
    /// Versions of the book of which every picture was read against the specs, so that each family
    /// names the version, begins with a later one or ended before it, which `check` asserts. Of the
    /// other versions some pictures are missing, or were not looked for where a family leaves out a
    /// version between two others.
    settled: &'static [&'static str],
    /// The coverage of the specs which the docs give, pinned for each version. Empty: printed, not
    /// pinned.
    coverage: &'static [(&'static str, Coverage)],
    /// The strict mode of each level of the versions, pinned as `coverage`.
    /// Empty: printed, not pinned.
    strict: &'static [(&'static str, Strict)],
}

/// How much of the diagrams of one version its level takes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Coverage {
    /// The specs of the version, but those of strings given at run time (`check:`).
    diagrams: usize,
    /// Those of them with a sentence which is a gap.
    with_gap: usize,
    /// Their sentences, but those which a rule of their page refuses (`known: … | refused`).
    sentences: usize,
    /// Sentences which the level does not take with a reason which is no gap: `known: … accepted
    /// (with DIRECTIVE)`, checked to be taken with the directive, or `(slip)`.
    exceptions: usize,
    /// Sentences which the level does not take otherwise (`known: … accepted`): gaps of the grammar.
    gaps: usize,
    /// Images of the version which could not be had (`missing` in the lists), but rows which name
    /// no image ([`NOT_IMAGES`]).
    missing: usize,
}

/// Rows of the lists which are `missing` but name no image: a link of the page which the list was
/// made from took them for one (a button, `about:blank`, a script of the CCSID page of 9.0 and
/// 10.0). No diagram is missing for them.
const NOT_IMAGES: &[&str] = &["blankbtn", "about:", "javascript:"];

/// The coverage of the diagrams of Micro Focus 2.1 to 12.0 by the grammar, which note 7 of the
/// version table in docs/dialects/compatibility/README.md gives, in all three languages, with the mark of each
/// version (✔ where it has no gap and no image is missing). A change here changes that note too.
const MF_COVERAGE: &[(&str, Coverage)] = &[
    ("2.1", coverage(544, 0, 4135, 80, 0, 0)),
    ("2.2", coverage(544, 0, 4135, 80, 0, 0)),
    ("2.2U1", coverage(555, 0, 4318, 84, 0, 0)),
    ("2.2U2", coverage(561, 0, 4324, 84, 0, 0)),
    ("2.3", coverage(568, 0, 4457, 84, 0, 1)),
    ("2.3U1", coverage(570, 0, 4469, 84, 0, 0)),
    ("2.3U2", coverage(572, 0, 4472, 84, 0, 0)),
    ("3.0", coverage(588, 0, 4568, 84, 0, 1)),
    ("4.0", coverage(510, 0, 4106, 56, 0, 3)),
    ("5.0", coverage(601, 0, 4622, 83, 0, 6)),
    ("6.0", coverage(614, 0, 4719, 82, 0, 0)),
    ("7.0", coverage(618, 0, 4759, 82, 0, 0)),
    ("8.0", coverage(625, 0, 4861, 82, 0, 0)),
    ("9.0", coverage(631, 0, 4873, 81, 0, 0)),
    ("10.0", coverage(629, 0, 4876, 82, 0, 0)),
    ("11.0", coverage(687, 0, 5646, 89, 0, 0)),
    ("12.0", coverage(647, 0, 4996, 82, 0, 0)),
];

/// A [`Coverage`], with its fields in their order.
const fn coverage(diagrams: usize, with_gap: usize, sentences: usize, exceptions: usize, gaps: usize, missing: usize) -> Coverage {
    Coverage { diagrams, with_gap, sentences, exceptions, gaps, missing }
}

/// How much of what a level must report its strict mode reports: the sentences which the versions
/// of other levels make and the versions of this level do not, by the specs (the levels of the other
/// versions of a diagram, and the levels before its first version by `before: flagged`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Strict {
    /// The checks `<level> flagged` of the level.
    checks: usize,
    /// Those which the level does not report with a reason which is no gap: `known: … flagged
    /// (sourced)`, a page, a rule, an example or a list of changes of the level has the syntax, or
    /// `(elsewhere)`, the analysis or another sentence of the program reports it.
    exceptions: usize,
    /// Those which the level does not report otherwise (`known: … flagged`): gaps of strict mode.
    gaps: usize,
}

/// The strict mode of each version of Micro Focus 2.1 to 12.0, by its dialect in [`VERSIONS`], which note 4 of the version table in
/// docs/dialects/compatibility/README.md gives, in all three languages, with the Strict mode mark of each version
/// (✔ where it has no gap). A change here changes that note too. The checks of `FLAG` are not
/// counted: they are of the dialects of `FLAG`, not of the level.
const MF_STRICT: &[(&str, Strict)] = &[
    ("MF:VC-2.1", strict(845, 262, 0)),
    ("MF:LEVEL-16", strict(845, 273, 0)),
    ("MF:LEVEL-17", strict(846, 290, 0)),
    ("MF:VC-2.2-U2", strict(814, 315, 0)),
    ("MF:VC-2.3", strict(660, 253, 0)),
    ("MF:VC-2.3-U1", strict(650, 256, 0)),
    ("MF:LEVEL-18", strict(645, 260, 0)),
    ("MF:VC-3.0", strict(628, 255, 0)),
    ("MF:LEVEL-19", strict(521, 189, 0)),
    ("MF:LEVEL-20", strict(378, 140, 0)),
    ("MF:VC-6.0", strict(376, 177, 0)),
    ("MF:LEVEL-21", strict(339, 156, 0)),
    ("MF:VC-8.0", strict(301, 159, 0)),
    ("MF:LEVEL-22", strict(282, 165, 0)),
    ("MF:VC-10.0", strict(273, 160, 0)),
    ("MF:VC-11.0", strict(195, 143, 0)),
    ("MF", strict(95, 75, 0)),
];

/// A [`Strict`], with its fields in their order.
const fn strict(checks: usize, exceptions: usize, gaps: usize) -> Strict {
    Strict { checks, exceptions, gaps }
}

const MICRO_FOCUS: Book = Book {
    title: "Micro Focus",
    dir: "mf",
    lists: "lists",
    versions: VERSIONS,
    flags: FLAGS,
    // The diagrams of Enterprise Developer 11.0: 544 of its Language Reference and 84 of the JVM
    // COBOL reference (docs/dialects/compatibility/README.md); the 7 images of Visual COBOL 12.0 whose name 11.0
    // does not have, and the 18 of the English pages of 11.0 and 12.0 which the Japanese pages of
    // 11.0 do not have, and format 2 of MOVE of the JVM COBOL reference of 12.0 (lists/b12).
    all: 654,
    older: &["old"],
    label: true,
    by_level: true,
    // Enterprise Developer 2.1 to 2.3 (levels 16 to 18): their Language References in Japanese
    // draw the diagrams as GIF images, many redrawn with other bytes than those of 3.0. A spec
    // names these versions where the picture of that version draws its syntax (the same bytes as
    // the image of 3.0, or drawn again and read against it), and a spec `@2.1-2.3` or the like
    // transcribes a picture which draws other syntax. The JVM
    // COBOL reference of 2.x (the managed COBOL reference, www.amc.rocketsoftware.co.jp/manuals/
    // ED21 to ED23) is checked the same way: each of its 85 families names the 2.x versions whose
    // page draws it, has a spec `@2.1-2.2U2` or the like, or says `before:` (docs/evidence/micro-focus.md).
    // Visual COBOL and Enterprise Developer 2.3 Update 1 and 2 (level 18 too; ED23U1, ED23U2 and
    // VC23U2 in reference/micro-focus) are read the same way against the specs of 2.3 and 3.0:
    // most of their pages show the pictures of 2.3, some those of 3.0 (the SERVICE and JVM
    // pictures of 2.3 Update 2, the relation conditions of both); tests/diagrams/
    // mf-ja-editions-differs.tsv lists what is left. Every picture of the Language References
    // of these versions was read against the specs: each family names the version, begins later or
    // ended before (lists/old).
    settled: &["2.1", "2.2", "2.2U1", "2.2U2", "2.3", "2.3U1", "2.3U2"],
    coverage: MF_COVERAGE,
    strict: MF_STRICT,
};

/// The pictures of the Language References of level 12 which draw less than those of the later versions
/// (lhpdf804, lhpdf40q, lhpdfb01, lhpdfc03 and lhpdfx03 of Net Express 5.1 WrapPack 1 and Server Express
/// 5.1 WrapPack 2, lhxmls01 of these and of Server Express 4.0 SP2 and 5.0), in `reference/micro-focus`.
/// A book of its own, not versions of [`MICRO_FOCUS`]: there each version has to be settled for every
/// family. The boxes of FLAG are checked with the specs of 3.0, which draw the same.
const MICRO_FOCUS_12: Book = Book {
    title: "Micro Focus, level 12",
    dir: "mf12",
    lists: "lists/mf12",
    versions: &[("4.0SP2", "MF:SX-4.0-SP2"), ("5.0", "MF:NE-5.0"), ("5.1", "MF:NE-5.1")],
    flags: &[],
    all: 9,
    older: &[],
    label: true,
    by_level: false,
    settled: &[],
    coverage: &[],
    strict: &[],
};

/// The Language References of Enterprise COBOL for z/OS in `reference/ibm`, and the version of
/// the dialect `IBM` of the grammar which each is.
const IBM: Book = Book {
    title: "IBM Enterprise COBOL",
    dir: "ibm",
    lists: "lists/ibm",
    versions: &[("4.2", "IBM:4.2"), ("5.2", "IBM:5.2"), ("6.1", "IBM:6.1"), ("6.2", "IBM:6.2"), ("6.3", "IBM:6.3"), ("6.4", "IBM:6.4")],
    flags: &[],
    // The framed diagrams of the Language Reference of 6.4 (lists/ibm).
    all: 300,
    older: &[],
    label: false,
    by_level: false,
    settled: &[],
    coverage: &[],
    strict: &[],
};

/// The Language References of NetCOBOL in `reference/fujitsu`: COBOL文法書 of V10.2 and V10.5
/// (B1WD-1361-03Z0, -06Z0), Language Reference of V11.0, V11.1 (B1WD-3304-01ENZ0, -05ENZ0) and
/// V12.2 (B1WD-3477-04ENZ0). V10.5 has the reserved words of V10.2 (docs/dialects/dialect-versions.md).
const FUJITSU: Book = Book {
    title: "Fujitsu NetCOBOL",
    dir: "fujitsu",
    lists: "lists/fujitsu",
    versions: &[("10.2", "FUJITSU:10.2"), ("10.5", "FUJITSU:10.2"), ("11.0", "FUJITSU:11"), ("11.1", "FUJITSU:11.1"), ("12.2", "FUJITSU:12")],
    flags: &[],
    // The formats of the Language Reference of V12.2 (lists/fujitsu).
    all: 575,
    older: &[],
    label: false,
    by_level: false,
    settled: &[],
    coverage: &[],
    strict: &[],
};

/// The Language Reference Manual of RM/COBOL 12, second edition, in `reference/rm-cobol`. The
/// supplement of 12.14 and the XML Extensions User's Guide of 12.20 there have no syntax diagram
/// (docs/dialects/compatibility-notes/diagrams.md, RM/COBOL), so their versions are not in the specs.
const RM_COBOL: Book = Book {
    title: "RM/COBOL",
    dir: "rm",
    lists: "lists/rm",
    versions: &[("12", "RM")],
    flags: &[],
    // The general formats of the Language Reference Manual (lists/rm).
    all: 335,
    older: &[],
    label: false,
    by_level: false,
    settled: &[],
    coverage: &[],
    strict: &[],
};

/// COBOL2002 言語 拡張仕様編 of Hitachi in `reference/hitachi`, 04-70 (3021-3-605-60). Its
/// formats are pictures, read from the PDF. The grammar has one dialect of Hitachi, without
/// versions. The formats of 標準仕様編, which is only on CD-ROM, are not to be had: where a page
/// says 形式は標準仕様と同じ, the list has a row of the kind `missing`.
const HITACHI: Book = Book {
    title: "Hitachi COBOL2002",
    dir: "hitachi",
    lists: "lists/hitachi",
    versions: &[("04-70", "HITACHI")],
    flags: &[],
    // The pictures of formats in 拡張仕様編 04-70 (lists/hitachi).
    all: 348,
    older: &[],
    label: false,
    by_level: false,
    settled: &[],
    coverage: &[],
    strict: &[],
};

/// The Reference Manual of ACUCOBOL-GT 8.1.3 in `reference/acucobol`. The dialect `ACU` of the
/// grammar has no versions; the release notes of extend 9.0 to 10.2 change none of the formats
/// of the manual (docs/dialects/compatibility-notes/diagrams.md, ACUCOBOL-GT), so each is of 8.1.3 to 10.2.
const ACUCOBOL: Book = Book {
    title: "ACUCOBOL-GT",
    dir: "acucobol",
    lists: "lists/acucobol",
    versions: &[("8.1.3", "ACU"), ("9.0", "ACU"), ("9.1", "ACU"), ("10.0", "ACU"), ("10.1", "ACU"), ("10.2", "ACU")],
    flags: &[],
    // The formats of the Reference Manual of 8.1.3 (lists/acucobol).
    all: 275,
    older: &[],
    label: false,
    by_level: false,
    settled: &[],
    coverage: &[],
    strict: &[],
};

/// The embedded SQL of OpenESQL, the statements of 埋め込み SQL 文 in Visual COBOL 11.0 and the
/// diagrams of the other versions which differ (`<id>@<versions>.ebnf`)
/// (HRDBRHESQL25: HRDBRHESQL02 to HRDBRHESQL43 and the pages of lists/openesql/others.tsv, in
/// `reference/micro-focus/visual-cobol-11.0-ja`), drawn as text in syntax diagrams; `flagged:`
/// gives what strict mode reports beyond them. They are checked with strict mode of Micro Focus and `--sql openesql`
/// (the level `MF+OpenESQL`, which [`parse`] reads); the pages have no FLAG.
const OPEN_ESQL: Book = Book {
    title: "OpenESQL",
    dir: "openesql",
    lists: "lists/openesql",
    // The versions of Enterprise Developer (2.1 to 12.0) and Visual COBOL (3.0 to 12.0), whose pages
    // of 埋め込み SQL 文 are those of `reference/micro-focus`, in Japanese and English; a version is
    // both products of its number. All are one level: strict mode does not know the version of
    // OpenESQL, and takes what any of them draws, but what needs PROCOB, .NET or DIALECT=MAINFRAME.
    versions: &[
        ("2.1", "MF+OpenESQL"),
        ("2.2", "MF+OpenESQL"),
        ("2.3", "MF+OpenESQL"),
        ("3.0", "MF+OpenESQL"),
        ("4.0", "MF+OpenESQL"),
        ("5.0", "MF+OpenESQL"),
        ("6.0", "MF+OpenESQL"),
        ("7.0", "MF+OpenESQL"),
        ("8.0", "MF+OpenESQL"),
        ("9.0", "MF+OpenESQL"),
        ("10.0", "MF+OpenESQL"),
        ("11.0", "MF+OpenESQL"),
        ("12.0", "MF+OpenESQL"),
    ],
    flags: &[],
    // The diagrams of the statements (lists/openesql): 50 of HRDBRHESQL pages and 12 of the other
    // pages of 埋め込み SQL 文 (HRDBRHESQL25) of Visual COBOL 11.0, and 3 which only Enterprise
    // Developer has (lists/openesql/enterprise-developer.tsv).
    all: 65,
    older: &[],
    label: false,
    by_level: false,
    settled: &[],
    coverage: &[],
    strict: &[],
};

/// The versions of Visual COBOL and Enterprise Developer, each with a dialect of its own. A bare level is the latest
/// product which has it (`LANGLEVEL`, HRCDRHCDIR4E of 11.0): `MF:LEVEL-18` is 2.3 Update 2; `MF` is 12.0. A spec has 12.0 where the image of
/// 11.0 has the same bytes in the English pages of 12.0 and 11.0, and the same size in the
/// Japanese pages of 11.0, which the specs transcribe (docs/dialects/compatibility-notes/strict-mode.md for the others).
const VERSIONS: &[(&str, &str)] = &[
    ("2.1", "MF:VC-2.1"),
    ("2.2", "MF:LEVEL-16"),
    ("2.2U1", "MF:LEVEL-17"),
    ("2.2U2", "MF:VC-2.2-U2"),
    ("2.3", "MF:VC-2.3"),
    ("2.3U1", "MF:VC-2.3-U1"),
    ("2.3U2", "MF:LEVEL-18"),
    ("3.0", "MF:VC-3.0"),
    ("4.0", "MF:LEVEL-19"),
    ("5.0", "MF:LEVEL-20"),
    ("6.0", "MF:VC-6.0"),
    ("7.0", "MF:LEVEL-21"),
    ("8.0", "MF:VC-8.0"),
    ("9.0", "MF:LEVEL-22"),
    ("10.0", "MF:VC-10.0"),
    ("11.0", "MF:VC-11.0"),
    ("12.0", "MF"),
];

/// The icons which each dialect of `FLAG` has (`ICON_DIALECTS` of the grammars, HRLHLHNOTN).
const FLAGS: &[(&str, &[&str])] = &[
    ("ANS74", &[]),
    ("ANS85", &["ANS85"]),
    ("COBOL370", &["ANS85", "VSC2", "COB370"]),
    ("OS390", &["ANS85", "VSC2", "COB370", "OS390"]),
    ("ENTCOBOL", &["ANS85", "VSC2", "COB370", "OS390", "ENT"]),
    ("ISO2002", &["ANS85", "ISO2002"]),
];

const ICONS: &[&str] = &["ANS85", "OSVS", "VSC2", "COB370", "OS390", "ENT", "XOPEN", "ISO2002", "MF", "NET", "JVM"];

// ---------------------------------------------------------------------------------------------
// The diagrams

#[derive(Debug, Clone)]
enum Element {
    /// A word or a character of the language.
    Word(String),
    /// What the programmer writes: `identifier-1`.
    Name(String),
    Sequence(Vec<Element>),
    /// `{ a | b }`, or `[ a | b ]` with `optional`.
    Choice(Vec<Element>, bool),
    /// `{| a | b |}`: one or more, each once, in any order.
    Some(Vec<Element>),
    /// `x ...`; `x <MF: ...>` with the icons of a box around the ellipsis, which only a second
    /// time goes through.
    Repeat(Box<Element>, Vec<String>),
    /// A box with the icons at its edge. With `omit` (`<omit ANS85: [ x ]>`) it is drawn
    /// around the brackets of an optional part: leaving the part out is what the icons have,
    /// and writing it is of the standard of 1974 (HRLHLHNOTN).
    Boxed(Vec<String>, bool, Box<Element>),
}

struct Spec {
    book: &'static Book,
    file: String,
    /// The diagram, as the image of 11.0 (or of the newest version which has it) is named.
    family: String,
    id: String,
    versions: Vec<String>,
    /// `image: 3.0 | lrpdf311`: images of older versions, named otherwise, which this spec
    /// transcribes: redrawn with the same content, or the version of the diagram in this file.
    images: Vec<(String, String)>,
    place: String,
    template: String,
    /// More text in other places, for the names which the sentence uses.
    also: Vec<(String, String)>,
    icons: Vec<String>,
    /// `flag: none | why`: the page draws no boxes, so FLAG is not checked.
    no_flag: bool,
    /// `before: flagged | why`: the levels of the versions of the book before the first of the
    /// spec, which no other file of the diagram has, report each sentence, as the syntax is new;
    /// `before: accepted | why`: they take each, as the syntax is older than the page;
    /// `before: accepted from <version> | why`: the syntax came with that version, so its level
    /// and those after it take each, and the levels before it report each. `None` without the key.
    before: Option<Before>,
    /// The SELECT of the file `FN1`, if not the plain one.
    select: String,
    known: Vec<Known>,
    /// `when: WORD | name | text`: in a template of place source, `{name}` is the text of the
    /// first line whose word is in the sentence, else nothing.
    when: Vec<(String, String, String)>,
    /// `check: numval | why`: the diagram is of a string which the program gives at run time, not
    /// of the source, and the sentences go to this check of the run time instead of the parser.
    check: Option<String>,
    /// `wrong: text | why`: strings which the diagram does not make, which the check refuses.
    wrong: Vec<String>,
    /// `flagged: sentence | why`: a sentence which the diagram does not make, nor any other page
    /// (why names them), but which the grammar takes; strict mode at each level of the spec
    /// reports it, and the program stays valid.
    flagged: Vec<String>,
    diagram: Element,
}

/// A check which fails on purpose, as the grammar does otherwise than the diagram says, with
/// why (where it is written).
#[derive(Debug)]
struct Known {
    sentence: String,
    /// The check as the test names it: `MF:LEVEL-20 accepted`, `MF:LEVEL-19 flagged`, `FLAG"ANS85" flagged`,
    /// `FLAG"ISO2002" not flagged`. Several levels with one outcome and one why are written
    /// with commas: `MF:LEVEL-16,MF:LEVEL-17 flagged`.
    what: String,
    /// Why a level does not take what the diagram draws (a check `accepted`), or does not report
    /// what other versions draw (a check `flagged`), where that is no gap of the grammar: written
    /// after the check, as `MF:LEVEL-20 accepted (with OSVS)` or `MF:LEVEL-19 flagged (sourced)`. `None`: a gap.
    exception: Option<Exception>,
}

/// A sentence of a diagram which a level does not take, or a sentence of other versions which a
/// level does not report, and the grammar is right not to.
#[derive(Debug, PartialEq)]
enum Exception {
    /// `(with OSVS)`: the syntax is there only with a directive, which the page names; the test
    /// checks that the level takes the sentence after `$SET` of it, else it is a gap.
    With(String),
    /// `(slip)`: a slip of the drawing, or a sentence which only the drawing makes and which a
    /// rule or another page forbids (why names them).
    Slip,
    /// `flagged (sourced)`: the level has the syntax which its drawing lacks, by another page, a
    /// rule, an example or a list of changes, which why names.
    Sourced,
    /// `flagged (elsewhere)`: the parser does not report it, but the analysis does, or the program
    /// cannot have it without a sentence which is reported (why names the test or the rule).
    Elsewhere,
}

impl Known {
    /// Whether the line names the check.
    fn says(&self, what: &str) -> bool {
        if self.what == what {
            return true;
        }
        let (Some((levels, outcome)), Some((level, wanted))) = (self.what.split_once(' '), what.split_once(' ')) else {
            return false;
        };
        outcome == wanted && levels.contains(',') && levels.split(',').any(|l| l == level)
    }
}

fn parse_spec(file: &Path, book: &'static Book) -> Spec {
    let text = std::fs::read_to_string(file).unwrap();
    let name = file.file_stem().unwrap().to_string_lossy().to_string();
    let (head, body) = text.split_once("\n---").unwrap_or_else(|| panic!("{name}: no --- before the diagram"));
    let mut fields: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for line in head.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (k, v) = line.split_once(':').unwrap_or_else(|| panic!("{name}: {line}"));
        fields.entry(k.trim()).or_default().push(v.trim().to_string());
    }
    let one = |k: &str| fields.get(k).and_then(|v| v.first()).cloned().unwrap_or_else(|| panic!("{name}: no {k}"));
    let versions = versions(&one("versions"), &name, book);
    let first = versions[0].clone();
    let known = fields
        .get("known")
        .into_iter()
        .flatten()
        .map(|k| {
            let mut parts = k.split('|').map(str::trim);
            let sentence = parts.next().unwrap().to_string();
            let what = parts.next().unwrap_or_else(|| panic!("{name}: known needs `sentence | what | why`")).to_string();
            assert!(parts.next().is_some_and(|w| !w.is_empty()), "{name}: known needs a reason: {k}");
            // `MF:LEVEL-20 accepted (with OSVS)`, `MF:LEVEL-19 accepted (slip)`: why the level does not take it;
            // `MF:LEVEL-19 flagged (sourced)`, `MF:LEVEL-19 flagged (elsewhere)`: why it does not report it.
            let (what, exception) = match what.split_once(" (") {
                Some((check, rest)) => {
                    let class = rest.strip_suffix(')').unwrap_or_else(|| panic!("{name}: no ) after the exception: {k}"));
                    let exception = match (check.rsplit(' ').next(), class.strip_prefix("with ")) {
                        (Some("accepted"), Some(set)) if !set.trim().is_empty() => Exception::With(set.trim().to_string()),
                        (Some("accepted"), _) if class == "slip" => Exception::Slip,
                        (Some("flagged"), _) if class == "sourced" => Exception::Sourced,
                        (Some("flagged"), _) if class == "elsewhere" => Exception::Elsewhere,
                        _ => panic!(
                            "{name}: the exception of `accepted` is `(with DIRECTIVE)` or `(slip)`, that of `flagged` `(sourced)` or `(elsewhere)`: {k}"
                        ),
                    };
                    (check.to_string(), Some(exception))
                }
                None => (what, None),
            };
            Known { sentence, what, exception }
        })
        .collect();
    // `icons: ANS85 | HRLHLHPDF409`: the icons, and where they are drawn.
    let icons: Vec<String> = fields
        .get("icons")
        .map(|v| v.iter().flat_map(|i| i.split('|').next().unwrap().split_whitespace().map(String::from)).collect())
        .unwrap_or_default();
    for i in &icons {
        assert!(ICONS.contains(&i.as_str()), "{name}: no icon {i}");
    }
    let body: String = body.lines().map(|l| l.split_once("(*").map_or(l, |(a, _)| a)).collect::<Vec<_>>().join("\n");
    let tokens = lex(&body, &name);
    let mut at = 0;
    let mut diagram = alternatives(&tokens, &mut at, &name);
    assert_eq!(at, tokens.len(), "{name}: left over: {:?}", &tokens[at..]);
    // `name: function-name-1 | RANDOM`: what the sentences write for a name of this diagram; `\n` is a
    // line break, as in `when`, for a comment-entry, which goes to the end of its line.
    for n in fields.get("name").into_iter().flatten() {
        let (key, text) = n.split_once('|').unwrap_or_else(|| panic!("{name}: name needs `name | text`"));
        assert!(rename(&mut diagram, key.trim(), &text.trim().replace("\\n", "\n")), "{name}: no name {} in the diagram", key.trim());
    }
    let images: Vec<(String, String)> = fields
        .get("image")
        .into_iter()
        .flatten()
        .map(|i| {
            let (v, image) = i.split_once('|').unwrap_or_else(|| panic!("{name}: image needs `version | image`"));
            let (v, image) = (v.trim().to_string(), image.trim().to_string());
            assert!(versions.contains(&v), "{name}: image {image} of {v}, which is not in its versions");
            (v, image)
        })
        .collect();
    let id = one("id");
    let family = name.split('@').next().unwrap().to_string();
    assert!(family == id || name.starts_with(&id), "{name}: the file is not named by its id {id}");
    Spec {
        book,
        file: name.clone(),
        family,
        id,
        versions,
        images,
        place: fields.get("place").and_then(|p| p.first()).cloned().unwrap_or_else(|| {
            assert!(fields.contains_key("check"), "{name}: no place");
            String::new()
        }),
        template: fields.get("template").map_or("{}".to_string(), |t| t.join("\n")),
        also: fields
            .get("also")
            .into_iter()
            .flatten()
            .map(|a| {
                let (p, t) = a.split_once('|').unwrap_or_else(|| panic!("{name}: also needs `place | text`"));
                (p.trim().to_string(), t.trim().to_string())
            })
            .collect(),
        icons,
        before: fields.get("before").map(|v| {
            let need = || format!("{name}: before needs `flagged | why`, `accepted | why` or `accepted from <version> | why`");
            let (what, why) = v[0].split_once('|').unwrap_or_else(|| panic!("{}", need()));
            assert!(!why.trim().is_empty(), "{}", need());
            match what.trim().split_once(" from ") {
                Some(("accepted", from)) => {
                    let from = from.trim();
                    let at = |v: &str| book.versions.iter().position(|x| x.0 == v);
                    let (Some(f), Some(i)) = (at(from), at(&first)) else { panic!("{name}: before: no version {from} in the book") };
                    assert!(f < i, "{name}: before: accepted from {from}, which is not before {first}, the first version of the spec");
                    Before { new: false, from: Some(from.to_string()) }
                }
                None if matches!(what.trim(), "flagged" | "accepted") => Before { new: what.trim() == "flagged", from: None },
                _ => panic!("{}", need()),
            }
        }),
        no_flag: fields.get("flag").is_some_and(|v| {
            let (what, why) = v[0].split_once('|').unwrap_or_else(|| panic!("{name}: flag needs `none | why`"));
            assert!(what.trim() == "none" && !why.trim().is_empty(), "{name}: flag needs `none | why`");
            assert!(!fields.contains_key("icons"), "{name}: flag none has no icons");
            true
        }),
        select: fields.get("select").map_or("SELECT FN1 ASSIGN TO \"F1\".".to_string(), |s| s.join("\n")),
        known,
        when: fields
            .get("when")
            .into_iter()
            .flatten()
            .map(|w| {
                let parts: Vec<&str> = w.splitn(3, '|').map(str::trim).collect();
                assert!(parts.len() == 3, "{name}: when needs `WORD | name | text`");
                (parts[0].to_string(), parts[1].to_string(), parts[2].replace("\\n", "\n"))
            })
            .collect(),
        check: fields.get("check").map(|v| {
            let (what, why) = v[0].split_once('|').unwrap_or_else(|| panic!("{name}: check needs `kind | why`"));
            assert!(CHECKS.contains(&what.trim()) && !why.trim().is_empty(), "{name}: check needs one of {CHECKS:?} and why");
            assert!(!fields.contains_key("place") && !fields.contains_key("icons"), "{name}: a check has no place and no icons");
            what.trim().to_string()
        }),
        wrong: fields
            .get("wrong")
            .into_iter()
            .flatten()
            .map(|w| {
                let (text, why) = w.rsplit_once('|').unwrap_or_else(|| panic!("{name}: wrong needs `text | why`"));
                assert!(!why.trim().is_empty(), "{name}: wrong needs a reason: {w}");
                let text = text.trim();
                text.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(text).to_string()
            })
            .collect(),
        flagged: fields
            .get("flagged")
            .into_iter()
            .flatten()
            .map(|f| {
                let (text, why) = f.rsplit_once('|').unwrap_or_else(|| panic!("{name}: flagged needs `sentence | why`"));
                assert!(!why.trim().is_empty(), "{name}: flagged needs a reason: {f}");
                text.trim().to_string()
            })
            .collect(),
        diagram,
    }
}

// ---------------------------------------------------------------------------------------------
// Strings of the run time

/// The checks of `check:`: the argument of NUMVAL (HRLHLHPDF710) and of NUMVAL-C with the
/// currency sign `$` (HRLHLHPDF711), and the item of a CONTROL clause (HRLHLHPDF509, GUID-728852C4).
/// [IBM] Also the argument of NUMVAL-F, with an exponent (p. 609 of SC27-8713-03); an assignment-name,
/// whose external name the run time takes (p. 142); and the contents of the environment variable of a
/// QSAM, line-sequential or VSAM file, which the run time reads when it opens the file (pp. 143-145).
const CHECKS: &[&str] = &["numval", "numval-c", "numval-f", "control", "assignment-name", "allocation-qsam", "allocation-lines", "allocation-vsam"];

/// The string of a sentence: for NUMVAL the words with nothing between them, `space` being a
/// space; for CONTROL the words with a space between them.
fn string_of(check: &str, s: &Sentence) -> String {
    match check {
        "control" => s.text(),
        _ if check.starts_with("allocation-") => s.text().replace('"', ""),
        _ => s.words.iter().filter(|w| *w != "~").map(|w| w.trim_matches('"')).collect(),
    }
}

/// What NUMVAL-F has to give: that of NUMVAL for the part before `E`, the exponent taken from
/// the scale.
fn numval_float_of(text: &str) -> (i128, i32) {
    let Some((mantissa, exponent)) = text.split_once('E') else { return numval_of(text) };
    let (value, scale) = numval_of(mantissa);
    let digits: String = exponent.chars().filter(char::is_ascii_digit).collect();
    let n: i32 = digits.parse().unwrap();
    (value, scale - if exponent.contains('-') { -n } else { n })
}

/// What NUMVAL has to give for a string which the diagram makes: its digits, with the scale of
/// those after the point, negative with `-`, `CR` or `DB`.
fn numval_of(text: &str) -> (i128, i32) {
    let negative = text.contains('-') || text.contains("CR") || text.contains("DB");
    let number: String = text.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    let (whole, decimals) = number.split_once('.').unwrap_or((&number, ""));
    let value: i128 = format!("{whole}{decimals}").parse().unwrap();
    (if negative { -value } else { value }, decimals.len() as i32)
}

/// Whether the run time takes the string as the check has it: Ok, or what it says.
fn run_time(check: &str, text: &str) -> Result<(), String> {
    use cobaltite_runtime::functions::{numval, numval_error};
    match check {
        "assignment-name" => {
            use cobaltite_runtime::files::{external_name, is_vsam_sequential};
            let is_vsam = is_vsam_sequential(text);
            match external_name(text) {
                Some("MASTER") if is_vsam == text.contains("AS-") => Ok(()),
                name => Err(format!("the external name is {name:?}, VSAM sequential {is_vsam}")),
            }
        }
        _ if check.starts_with("allocation-") => {
            use cobaltite_runtime::files::{allocation, Allocated};
            let kind = match check {
                "allocation-qsam" => Allocated::Qsam,
                "allocation-lines" => Allocated::LineSequential,
                _ => Allocated::Vsam,
            };
            allocation(text, kind).map(|_| ()).ok_or_else(|| "the options are not valid".to_string())
        }
        "numval-f" => {
            use cobaltite_runtime::functions::{numval_float, numval_float_error};
            let position = numval_float_error(text.as_bytes(), 18, false, false);
            match numval_float(text.as_bytes(), 18, false) {
                Some(n) if position == 0 && (n.value, n.scale) == numval_float_of(text) => Ok(()),
                n => Err(format!("NUMVAL-F gives {n:?}, TEST-NUMVAL-F {position}")),
            }
        }
        "numval" | "numval-c" => {
            let currency: Option<&[u8]> = (check == "numval-c").then_some(b"$");
            let position = numval_error(text.as_bytes(), currency, false);
            match numval(text.as_bytes(), currency) {
                Some(n) if position == 0 && (n.value, n.scale) == numval_of(text) => Ok(()),
                n => Err(format!("NUMVAL gives {n:?}, TEST-NUMVAL {position}")),
            }
        }
        _ => cobaltite_runtime::screen::program::control_words(text).map(|_| ()).map_err(|p| format!("{p:?}")),
    }
}

/// The failures of a spec of `check:`: each sentence is taken, but those which `known: sentence |
/// refused | why` names, and each `wrong` string is refused.
fn check_strings(spec: &Spec, check: &str, failures: &mut Vec<String>) -> usize {
    let mut known_used = vec![false; spec.known.len()];
    let all = sentences(&spec.diagram, &spec.file);
    for s in &all {
        let text = string_of(check, s);
        let refused = spec.known.iter().position(|k| k.sentence == text && k.what == "refused");
        match (run_time(check, &text), refused) {
            (Ok(()), None) => {}
            (Err(_), Some(k)) => known_used[k] = true,
            (Err(said), None) => failures.push(format!("{} ({}): `{text}`: not taken: {said}", spec.file, spec.id)),
            (Ok(()), Some(_)) => failures.push(format!("{} ({}): `{text}`: taken now, which `known:` says is refused", spec.file, spec.id)),
        }
    }
    for w in &spec.wrong {
        if all.iter().any(|s| string_of(check, s) == *w) {
            failures.push(format!("{}: `wrong: {w}` is a sentence of the diagram", spec.file));
        } else if run_time(check, w).is_ok() {
            failures.push(format!("{} ({}): `{w}`: taken, which the diagram does not make", spec.file, spec.id));
        }
    }
    for (k, used) in spec.known.iter().zip(known_used) {
        if !used && !failures.iter().any(|f| f.contains(&format!("`{}`", k.sentence))) {
            failures.push(format!("{}: `known: {} | {}` is made by no sentence", spec.file, k.sentence, k.what));
        }
    }
    all.len()
}

/// Writes the text for each name `key` of the diagram; whether there was one.
fn rename(e: &mut Element, key: &str, text: &str) -> bool {
    match e {
        Element::Name(n) if n == key => {
            *e = Element::Word(text.to_string());
            true
        }
        Element::Word(_) | Element::Name(_) => false,
        Element::Sequence(v) | Element::Choice(v, _) | Element::Some(v) => v.iter_mut().fold(false, |f, x| rename(x, key, text) | f),
        Element::Repeat(x, _) | Element::Boxed(_, _, x) => rename(x, key, text),
    }
}

/// `5.0-11.0` or `3.0 4.0`. A version whose name has a hyphen, as `04-70` of Hitachi, is one
/// version, not a range.
fn versions(text: &str, name: &str, book: &Book) -> Vec<String> {
    let all: Vec<&str> = book.versions.iter().map(|v| v.0).collect();
    let mut out = Vec::new();
    for part in text.split([' ', ',']).filter(|p| !p.is_empty()) {
        if all.contains(&part) {
            out.push(part.to_string());
            continue;
        }
        let (a, b) = part.split_once('-').unwrap_or((part, part));
        let i = all.iter().position(|v| *v == a).unwrap_or_else(|| panic!("{name}: version {a}"));
        let j = all.iter().position(|v| *v == b).unwrap_or_else(|| panic!("{name}: version {b}"));
        out.extend(all[i..=j].iter().map(|v| v.to_string()));
    }
    out
}

fn lex(text: &str, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            chars.next();
            let mut s = String::from("\"");
            for c in chars.by_ref() {
                if c == '"' {
                    break;
                }
                s.push(c);
            }
            out.push(s);
        } else if c == '{' || c == '|' {
            chars.next();
            let pair = chars.peek().copied();
            match (c, pair) {
                ('{', Some('|')) => {
                    chars.next();
                    out.push("{|".into());
                }
                ('|', Some('}')) => {
                    chars.next();
                    out.push("|}".into());
                }
                _ => out.push(c.into()),
            }
        } else if "}[]()<>".contains(c) {
            chars.next();
            out.push(c.into());
        } else if c == '.' && text.contains("...") && chars.clone().take(3).collect::<String>() == "..." {
            chars.nth(2);
            out.push("...".into());
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() || "{}[]()<>|\"".contains(c) || (c == '.' && chars.clone().take(3).collect::<String>() == "...") {
                    break;
                }
                s.push(c);
                chars.next();
            }
            assert!(!s.is_empty(), "{name}: cannot read at {c:?}");
            out.push(s);
        }
    }
    out
}

fn alternatives(t: &[String], at: &mut usize, name: &str) -> Element {
    let mut alts = vec![sequence(t, at, name)];
    while t.get(*at).is_some_and(|s| s == "|") {
        *at += 1;
        alts.push(sequence(t, at, name));
    }
    if alts.len() == 1 {
        alts.pop().unwrap()
    } else {
        Element::Choice(alts, false)
    }
}

fn sequence(t: &[String], at: &mut usize, name: &str) -> Element {
    let mut items = Vec::new();
    while let Some(s) = t.get(*at) {
        let item = match s.as_str() {
            "|" | "|}" | "}" | "]" | ")" | ">" => break,
            "[" | "{" | "{|" | "(" => {
                let close = match s.as_str() {
                    "[" => "]",
                    "{" => "}",
                    "{|" => "|}",
                    _ => ")",
                };
                let open = s.clone();
                *at += 1;
                let inner = alternatives(t, at, name);
                assert_eq!(t.get(*at).map(String::as_str), Some(close), "{name}: {open} not closed");
                *at += 1;
                let alts = match inner {
                    Element::Choice(a, _) => a,
                    e => vec![e],
                };
                match open.as_str() {
                    "[" => Element::Choice(alts, true),
                    "{|" => Element::Some(alts),
                    _ if alts.len() == 1 => alts.into_iter().next().unwrap(),
                    _ => Element::Choice(alts, false),
                }
            }
            "<" => {
                *at += 1;
                let mut icons = Vec::new();
                let omit = t.get(*at).is_some_and(|w| w == "omit");
                if omit {
                    *at += 1;
                }
                while let Some(w) = t.get(*at).filter(|w| !w.ends_with(':')) {
                    icons.push(w.clone());
                    *at += 1;
                }
                let last = t.get(*at).unwrap_or_else(|| panic!("{name}: a box needs `<ICONS: ...>`"));
                icons.push(last.trim_end_matches(':').to_string());
                icons.retain(|i| !i.is_empty());
                for i in &icons {
                    assert!(ICONS.contains(&i.as_str()), "{name}: no icon {i}");
                }
                *at += 1;
                if t.get(*at).is_some_and(|w| w == "...") {
                    // A box around the ellipsis of what is before it.
                    assert_eq!(t.get(*at + 1).map(String::as_str), Some(">"), "{name}: box not closed");
                    *at += 2;
                    let last = items.pop().unwrap_or_else(|| panic!("{name}: a boxed ... after nothing"));
                    items.push(Element::Repeat(Box::new(last), icons));
                    continue;
                }
                let inner = alternatives(t, at, name);
                assert_eq!(t.get(*at).map(String::as_str), Some(">"), "{name}: box not closed");
                *at += 1;
                assert!(!omit || matches!(inner, Element::Choice(_, true)), "{name}: omit is for a box around brackets");
                Element::Boxed(icons, omit, Box::new(inner))
            }
            "..." => {
                let last = items.pop().unwrap_or_else(|| panic!("{name}: ... after nothing"));
                *at += 1;
                items.push(Element::Repeat(Box::new(last), vec![]));
                continue;
            }
            w if w.starts_with('"') => {
                *at += 1;
                Element::Word(w[1..].to_string())
            }
            w if w.chars().any(|c| c.is_ascii_lowercase()) => {
                *at += 1;
                Element::Name(w.to_string())
            }
            w => {
                *at += 1;
                Element::Word(w.to_string())
            }
        };
        items.push(item);
    }
    if items.len() == 1 {
        items.pop().unwrap()
    } else {
        Element::Sequence(items)
    }
}

// ---------------------------------------------------------------------------------------------
// Sentences

/// A sentence, with the icons of each box it goes through.
#[derive(Debug, Clone, Default, PartialEq)]
struct Sentence {
    words: Vec<String>,
    boxes: Vec<Vec<String>>,
    /// The boxes of the other ways the diagram makes the same words: FLAG reports the words
    /// only if each way goes through a box without its icons.
    or: Vec<Vec<Vec<String>>>,
}

impl Sentence {
    fn then(mut self, other: &Sentence) -> Sentence {
        let mine = self.ways();
        let theirs = other.ways();
        let mut ways = mine.iter().flat_map(|a| theirs.iter().map(move |b| a.iter().chain(b).cloned().collect::<Vec<_>>()));
        self.words.extend(other.words.iter().cloned());
        self.boxes = ways.next().unwrap_or_default();
        self.or = ways.collect();
        self
    }

    /// Each way goes through one more box.
    fn boxed(&mut self, icons: &[String]) {
        self.boxes.insert(0, icons.to_vec());
        for way in &mut self.or {
            way.insert(0, icons.to_vec());
        }
    }

    /// The boxes of each way the diagram makes these words.
    fn ways(&self) -> Vec<Vec<Vec<String>>> {
        std::iter::once(self.boxes.clone()).chain(self.or.iter().cloned()).collect()
    }

    /// The words with a space between each two, but none on either side of `~`.
    fn text(&self) -> String {
        let mut out = String::new();
        let mut glued = true;
        for w in &self.words {
            if w == "~" {
                glued = true;
                continue;
            }
            if !glued {
                out.push(' ');
            }
            out.push_str(w);
            glued = false;
        }
        out
    }
}

/// What a name of the diagram is written as. Unknown names fail, so that each kind is chosen.
/// A spec of OpenESQL, whose names are of SQL.
fn of_open_esql(spec: &str) -> bool {
    // The statements of 埋め込み SQL 文 (HRDBRHESQL25): HRDBRHESQL pages, and those of lists/openesql/others.
    spec.starts_with("HRDBRHESQL") || spec.starts_with("BKDBDBESQLS") || (spec.starts_with("GUID-") && OPEN_ESQL_OTHERS.iter().any(|p| spec.starts_with(p)))
}

/// The pages of the statements of OpenESQL which are no HRDBRHESQL pages (lists/openesql/others.tsv).
const OPEN_ESQL_OTHERS: &[&str] = &[
    "GUID-39A10776-1CF9-498F-8FD0-200901420695",
    "GUID-441E95BE-12A2-4563-8E3A-7474D97ED878",
    "GUID-4A30C0B6-8820-4221-96E0-53A4B0EA6858",
    "GUID-55F0285A-D7F9-4903-886C-9C3CE3437E41",
    "GUID-863B35D5-44A9-4E69-BA6B-692BC43028F0",
    "GUID-AA126AF6-2606-4761-BB75-556E77930D79",
    "GUID-B5756FC8-94C3-4853-AE01-E970C5D90AB4",
    "GUID-D663F827-68E1-4293-962E-4A5ADD8CFDCC",
    "GUID-C41FBEED-1A2A-44FE-88FE-AFED7944B7EE",
    "GUID-9AF327F1-C887-4456-A51B-1D8A29DCAB41",
    "GUID-CD58633C-DE16-46AC-8134-CF747A1AC6A0",
];

fn name_for(name: &str, spec: &str) -> String {
    let (kind, n) = match name.rsplit_once('-') {
        Some((k, n)) if n.chars().all(|c| c.is_ascii_digit()) => (k, n),
        _ => (name, "1"),
    };
    match kind {
        // OpenESQL (HRDBRHESQL02 to HRDBRHESQL43): host variables are the items of the program,
        // `:ID1` to `:ID3`; the other names are SQL identifiers which no list of HRDBRHESQL14 has.
        ":host_integer" | ":hvar" | ":result_hvar" | ":stmt_hvar" | ":sqlda_struct" if of_open_esql(spec) => ":ID1".into(),
        ":ivar" if of_open_esql(spec) => ":ID2".into(),
        "db_name" if of_open_esql(spec) => "DB1".into(),
        "cursor_name" if of_open_esql(spec) => "C1".into(),
        "transaction_name" if of_open_esql(spec) => "T1".into(),
        "name" if of_open_esql(spec) => "N1".into(),
        "table_name" if of_open_esql(spec) => "TB1".into(),
        // CONNECT (HRDBRHESQL07): a data source, a user and a password are literals or host variables,
        // output_connection a PIC X(n) item, input_connection a connection string.
        "data_source" if of_open_esql(spec) => "'DS1'".into(),
        "user" if of_open_esql(spec) => "'U1'".into(),
        "password" if of_open_esql(spec) => "'P1'".into(),
        "output_connection" if of_open_esql(spec) => ":ID3".into(),
        "input_connection" if of_open_esql(spec) => "'DSN=DS1'".into(),
        // The other statements of OpenESQL, as their pages describe the names; what goes to the
        // driver (a query, a condition, a list of columns) is one short piece of SQL.
        ":param_hvar" | ":conn_name_hv" | ":hvar2" | ":sqlda" if of_open_esql(spec) => ":ID2".into(),
        ":conn_obj_hv" if of_open_esql(spec) => ":ID3".into(),
        // ALLOCATE CURSOR and ASSOCIATE LOCATORS (GUID-9AF327F1, GUID-CD58633C), format 2 of CALL
        // (HRDBRHESQL04) and the ADO statements of Enterprise Developer 2.1 to 2.3 (HRDBRHESQL33).
        ":tran_obj_hv" | ":rs_locator_variable" if of_open_esql(spec) => ":ID1".into(),
        "parm_list" if of_open_esql(spec) => ":ID2".into(),
        "function_name" if of_open_esql(spec) => "F1".into(),
        "procedure-name" if of_open_esql(spec) => "P1".into(),
        ":hvar1" | ":host_variable" if of_open_esql(spec) => ":ID1".into(),
        "stored_procedure_name" if of_open_esql(spec) => "P1".into(),
        "keyword" if of_open_esql(spec) => "PARM1".into(),
        "constant" if of_open_esql(spec) => "'K1'".into(),
        "stored_procedure_call_statement" if of_open_esql(spec) => "CALL P1".into(),
        "prepared_stmt_name" | "stmt_name" | "statement_name" if of_open_esql(spec) => "S1".into(),
        "n" if of_open_esql(spec) => "10".into(),
        "column_list" if of_open_esql(spec) => "COL1, COL2".into(),
        "result-set-generating-dml-statement" if of_open_esql(spec) => "DELETE FROM TB1 OUTPUT DELETED.COL1".into(),
        "view_name" if of_open_esql(spec) => "V1".into(),
        "search_conditions" | "column_expression" if of_open_esql(spec) => "COL1 = 1".into(),
        "filename" if of_open_esql(spec) => "CB1".into(),
        "constant_expression" | "condition" if of_open_esql(spec) => "1".into(),
        "qualifier_name" if of_open_esql(spec) => "Q1".into(),
        "owner_name" if of_open_esql(spec) => "O1".into(),
        "column_name" | "select_list" if of_open_esql(spec) => "COL1".into(),
        "datatype_name" if of_open_esql(spec) => "DT1".into(),
        "tabletype_name" if of_open_esql(spec) => "'TABLE'".into(),
        "table_list" if of_open_esql(spec) => "TB1".into(),
        "select_options" if of_open_esql(spec) => "WHERE COL1 = 1".into(),
        "value" if of_open_esql(spec) => "5".into(),
        "char" if of_open_esql(spec) => "'/'".into(),
        "label" | "stmt_label" if of_open_esql(spec) => "PN1".into(),
        "connection_name" if of_open_esql(spec) => "CONN1".into(),
        "xml_destination" if of_open_esql(spec) => "'F1.XML'".into(),
        "map-file-prefix" if of_open_esql(spec) => "MAP1".into(),
        "identifier" => format!("ID{n}"),
        "data-name" => format!("DN{n}"),
        "literal" | "alphanumeric-literal" | "nonnumeric-literal" => format!("\"LIT{n}\""),
        "integer" | "numeric-literal" => format!("{}", n.parse::<u32>().unwrap() + 1),
        "file-name" => format!("FN{n}"),
        // The name of a communication description (lrclan20 of Enterprise Developer 2.x).
        "cd-name" => format!("CD{n}"),
        "record-name" => format!("R{n}"),
        "condition-name" => format!("CN{n}"),
        "index-name" => format!("IX{n}"),
        "procedure-name" | "paragraph-name" | "section-name" => format!("PN{n}"),
        "alphabet-name" => "ALPHA1".into(),
        "mnemonic-name" => "MN1".into(),
        "class-name" => "CLS1".into(),
        "screen-name" => format!("SN{n}"),
        "level-number" => "05".into(),
        "constant-expression" => "2 + 3".into(),
        "subscript" => n.into(),
        "character-string" => "X".into(),
        "identifier-name" | "constant-name" => format!("K{n}"),
        "constant-integer-arithmetic-expression" => "2 + 3".into(),
        // Not defined by the manual (HRLHLHPDF310IMG): a boolean literal.
        "constant-boolean" => "B\"1\"".into(),
        "usage-clause" => "DISPLAY".into(),
        "occurs-clause" => "3".into(),
        "parameter" => format!("\"P{n}\""),
        "interface-name" => format!("IF{n}"),
        "program-proto-type-name" => format!("PP{n}"),
        "typedef-name" => format!("T{n}"),
        "typedef-component" => format!("TC{n}"),
        // The procedure division.
        "argument" | "numeric-identifier" => format!("ID{n}"),
        "arithmetic-expression" => "2 + 3".into(),
        // A boolean literal: the shortest expression which is boolean and nothing else (GUID-DAF10DD2, HRLHLHPDF903IMG).
        "boolean-expression" => "B\"1\"".into(),
        "object-identifier" => format!("OB{n}"),
        "condition" | "simple-condition" | "conditional-expression" => "ID1 = 1".into(),
        "imperative-statement" | "statement" => format!("DISPLAY \"S{n}\""),
        "function-name" => "CONSOLE".into(),
        // A data item, by the rules of GUID-8DFE6307.
        "env-name" => "ID3".into(),
        "inline-declaration" => format!("IL{n}"),
        "type-specifier" => format!("TS{n}"),
        "value-expression" => "1".into(),
        "procedure-pointer" | "procedure-pointer-name" => format!("PP{n}"),
        "monitor-pointer" => format!("MP{n}"),
        "mutex-pointer" => format!("MX{n}"),
        "semaphore-pointer" => format!("SP{n}"),
        "figurative-constant" => "SPACE".into(),
        // The JSON pages of the English Visual COBOL 11.0 and 12.0: fig-constant-1 of JSON NULL.
        "fig-constant" => "ZERO".into(),
        // XML GENERATE and XML PARSE: a CCSID, and the phrases of HRLHLHPDFC49IMG drawn apart
        // (GUID-846684AB, GUID-117DEEB2).
        "codepage" => "1208".into(),
        "identifier-8-when-phrase" => "ID8 WHEN ZERO".into(),
        "generic-suppress-phrase" => "EVERY NUMERIC WHEN SPACE".into(),
        // Managed code: the names of the examples of GUID-C8E7DF38.
        "delegate-instance" => format!("DEL{n}"),
        "method-group" => format!("METHOD SELF::MG{n}"),
        "event-expression" => format!("ID{n}::EV{n}"),
        "statement-block" => format!("DISPLAY \"S{n}\""),
        "local-name" => format!("LN{n}"),
        "expression" => "1".into(),
        "type-name" => format!("TN{n}"),
        "custom-attribute-clause" => format!("CUSTOM-ATTRIBUTE IS CA{n}"),
        // User-defined words, by the rules of HRLHLHPDF901.
        "language-name" => format!("LANG{n}"),
        "routine-name" => format!("RTN{n}"),
        "partial-expression" => "> 1".into(),
        // Entries, for the diagrams of the data division as a whole.
        "file-description-entry" => "FD FN1 LABEL RECORDS ARE STANDARD.".into(),
        "sort-merge-file-description-entry" => "SD SF1.".into(),
        "report-file-description-entry" => "FD FN2 LABEL RECORDS ARE STANDARD REPORT IS RP1.".into(),
        "record-description-entry" | "record-description" => format!("01 RD{n} PIC X."),
        "77-level-description-entry" => format!("77 L{n} PIC X."),
        "report-description-entry" => "RD RP1.".into(),
        "report-group-description-entry" => "01 TYPE DETAIL LINE 1. 05 COLUMN 1 PIC X VALUE \"A\".".into(),
        "screen-description-entry" => "01 S1 VALUE \"A\".".into(),
        "external-file-reference" => format!("EXTF{n}"),
        "file-control-entry" => "SELECT FN1 ASSIGN TO \"F1\".".into(),
        "split-key-name" => format!("SPLIT{n}"),
        "source-computer-name" | "object-computer-name" => format!("COMPUTER{n}"),
        "segment-number" => "10".into(),
        "report-name" => format!("RP{n}"),
        // Identifiers (HRLHLHCLAN26IMG to HRLHLHCLAN36IMG).
        "reference-modifier" => "(1:1)".into(),
        "function-identifier" => "FUNCTION RANDOM".into(),
        "concatenation-expression" => "\"C1\" & \"C2\"".into(),
        "data-address-identifier" => format!("ADDRESS OF ID{}", n.parse::<u32>().unwrap() + 1),
        "program-address-identifier" => "ADDRESS OF PROGRAM \"P1\"".into(),
        // The parts of a literal, glued with `~` (GUID-384CA591, HRLHLHCLAN31IMG, HRLHLHDBCS01IMG).
        "quote" => "\"".into(),
        "apostrophe" => "'".into(),
        "string" => "ABC".into(),
        "hex-string" => "414243".into(),
        "character" => format!("C{n}"),
        "hex-character-sequence" => "0041".into(),
        "DBCS-character" => "\u{30A2}".into(),
        // The parts of the picture string of an external floating-point item (HRLHLHPDF401IMG).
        "significand" if spec.contains("HRLHLHPDF401IMG") => "9.99".into(),
        "exponent" if spec.contains("HRLHLHPDF401IMG") => "99".into(),
        // The parts of an assignment-name and of the contents of the environment variable of a file of IBM
        // (pp. 142-145).
        "label" if spec.starts_with("lr142") || spec.starts_with("lr782") => "UT".into(),
        "name" if spec.starts_with("lr142") || spec.starts_with("lr782") => "MASTER".into(),
        "data-set-name" if spec.starts_with("lr14") => "A.B.C".into(),
        "member-name" if spec.starts_with("lr14") => "M1".into(),
        "nnn" if spec.starts_with("lr14") => "10".into(),
        "mmmm" if spec.starts_with("lr14") => "5".into(),
        "volume-serial" if spec.starts_with("lr14") => "V1".into(),
        "type" if spec.starts_with("lr14") => "SYSDA".into(),
        "storage-class" if spec.starts_with("lr14") => "SC1".into(),
        "management-class" if spec.starts_with("lr14") => "MC1".into(),
        "data-class" if spec.starts_with("lr14") => "DC1".into(),
        "path-name" if spec.starts_with("lr14") => "/u/a.txt".into(),
        // The same of IBM (p. 214).
        "mantissa" if spec.starts_with("lr214a") => "9.99".into(),
        "exponent" if spec.starts_with("lr214a") => "99".into(),
        // The parts of a floating-point literal (HRLHLHCLAN03IMG).
        "significand" => "1.5".into(),
        "exponent" => "3".into(),
        // A device of RM/COBOL (GUID-1CDEB574).
        "low-volume-I-O-name" => "CONSOLE".into(),
        // The parts of a class of the OO COBOL of Micro Focus (HRLHLHOOXT01IMG to HRLHLHOOXT09IMG).
        "extension-name" => format!("EXT{n}"),
        "class-body" => "OBJECT SECTION. CLASS-CONTROL. CLS1 IS CLASS \"C1\".".into(),
        "object-program" => "OBJECT. END OBJECT.".into(),
        "class-object" => "CLASS-OBJECT. END CLASS-OBJECT.".into(),
        "method" => format!("METHOD-ID. \"M{n}\". END METHOD \"M{n}\"."),
        "linkage-section" => "LINKAGE SECTION. 01 L1 PIC X.".into(),
        "verb-signature" => "== V1 <SELF> ==".into(),
        "verb" => format!("V{n}"),
        "compulsory-word" => format!("CW{n}"),
        "noise-word" => format!("[NW{n}]"),
        "open-parenthesis" => "(".into(),
        "close-parenthesis" => ")".into(),
        // The USE statements and a sentence, for the procedure division of HRLHLHRWRI23IMG.
        "after-standard-exception-procedure" => "AFTER STANDARD ERROR PROCEDURE ON FN1".into(),
        "before-reporting" => "BEFORE REPORTING ID1".into(),
        "program-name" | "program-prototype-name" => format!("PROG{n}"),
        "comment-entry" => format!("COMMENT{n}"),
        "communication-description-entry" => "CD CD1 FOR INPUT.".into(),
        // Commands of the processors which format 1 of EXEC hands its text to (HRLHLHPDF905).
        // A category of INITIALIZE (HRLHLHPDF90B), and a class of INVOKE (HRLHLHPDF90D).
        "category-list" => "ALPHANUMERIC".into(),
        // The SHARING phrase of OPEN (HRLHLHPDFA07).
        "sharing-phrase" => "SHARING WITH NO OTHER".into(),
        "template" => format!("TPL{n}"),
        "cics-command" => "RETURN".into(),
        "dli-command" => "TERM".into(),
        "sql-statement" => "COMMIT WORK".into(),
        "classname" => "C1".into(),
        "parameter-name" => format!("PAR{n}"),
        "attribute-clause" => "ATTRIBUTE ATT1".into(),
        "user-function-name" | "function-prototype-name" => format!("F{n}"),
        "method-name" => format!("M{n}"),
        "property-name" => format!("P{n}"),
        "delegate-name" => format!("D{n}"),
        "enum-name" => format!("E{n}"),
        "value-type-name" => format!("V{n}"),
        "iterator-name" => format!("IT{n}"),
        "operator-name" => "+".into(),
        "text-data" => "HELLO".into(),
        "version-number" => "1".into(),
        "directive-setting" => "OSVS".into(),
        "compilation-variable-name" => format!("CV{n}"),
        "boolean-literal" => "B\"1\"".into(),
        // Statements (GUID-B920BABB); a boolean item alone is a boolean expression (HRLHLHPDF903IMG).
        // The JVM COBOL reference: collections (GUID-81641E74, GUID-129A6E5F, GUID-7FC564F6, GUID-C13D0E12).
        "collection-identifier" | "list-identifier" | "dictionary-identifier" => format!("COL{n}"),
        "key-identifier" | "value-identifier" | "target-identifier" | "source-identifier" => format!("ID{n}"),
        "key-literal" | "value-literal" | "source-literal" => format!("\"LIT{n}\""),
        // The JVM COBOL reference: EVALUATE and IF (GUID-11257470, GUID-59F456BD).
        // The JVM COBOL reference: INVOKE and TRY (GUID-7313A3DF, GUID-A29D74AC).
        "method-invocation-expression" => format!("O{n}::M1()"),
        // The JVM COBOL reference: expressions (GUID-CF8F85BD).
        "primary-expression" => format!("ID{n}"),
        "unary-expression" => format!("- ID{n}"),
        "binary-expression" => format!("ID{n} + 1"),
        "member-name" => format!("MB{n}"),
        "positional-argument" => format!("ID{n}"),
        "param-name" => format!("PRM{n}"),
        // Parameterized sections of Enterprise Developer 9.0 (HRLHLHPDF601, GUID-7241BE36, format 4
        // of GUID-FF194F09). type is binary-*, pointer or a typedef name; default-name is drawn but the
        // rules call it default-value, a value that can be moved to the parameter.
        "type" => "BINARY-LONG".into(),
        "default-name" => "1".into(),
        "returning-item" | "argument-name" => format!("ID{n}"),
        "parameterized-section-name" | "parameterized-perform-name" => format!("PN{n}"),
        "parameter-list" => format!("BY VALUE PRM{n} AS BINARY-LONG"),
        "argument-list" => format!("BY VALUE ID{n}"),
        // Format 1 of the identifier of Enterprise Developer 9.0 (GUID-9065B63C): qualified-name-1 is
        // format 1 of qualification (HRLHLHCLANU045F001).
        "qualified-name" => format!("DN{n} OF DN2"),
        "subscripts" => "(1)".into(),
        "reference-modification" => "(1:1)".into(),
        // The window syntax of ACUCOBOL-GT (BKUIUIWNSYS003F003): numeric literals or data items, a
        // nonnumeric literal or alphanumeric data item, and an item of PIC X(10).
        "line-num" | "col-num" | "length" | "height" => "5".into(),
        "title" => "\"T1\"".into(),
        "save-area" => "SA1".into(),
        "named-argument" | "property-initializer" | "offset-expression" => "1".into(),
        "length-expression" => "2".into(),
        "non-parameterized-member-access" => format!("O{n}::MB{n}"),
        "array-contents" => format!("\"AC{n}\""),
        "integer-literal" => format!("{}", n.parse::<u32>().unwrap() + 1),
        "integer-identifier" => format!("ID{n}"),
        "unary-operator" => "-".into(),
        "binary-operator" => "*".into(),
        "my-expression" => format!("O{n}::M1()"),
        // The JVM COBOL reference: members and the statements of a statement block.
        "operator-header" => "OPERATOR-ID + .".into(),
        "accept-statement" => "ACCEPT ID1".into(),
        "add-statement" => "ADD 1 TO ID1".into(),
        "attach-statement" => "ATTACH METHOD O1::M1 TO ID1".into(),
        "create-collection-statement" => "CREATE COL1".into(),
        "compute-statement" => "COMPUTE ID1 = 1".into(),
        "continue-statement" => "CONTINUE".into(),
        "declare-statement" => "DECLARE EX1 AS TS1".into(),
        "delete-collection-statement" => "DELETE COL1 KEY ID1".into(),
        "dettach-statement" | "detach-statement" => "DETACH METHOD O1::M1 FROM ID1".into(),
        "display-statement" => "DISPLAY ID1".into(),
        "divide-statement" => "DIVIDE 2 INTO ID1".into(),
        "evaluate-statement" => "EVALUATE ID1 WHEN 1 CONTINUE END-EVALUATE".into(),
        "exit-statement" => "EXIT METHOD".into(),
        "goback-statement" => "GOBACK".into(),
        "if-statement" => "IF ID1 = 1 CONTINUE END-IF".into(),
        "inspect-statement" => "INSPECT ID1 TALLYING ID2 FOR ALL \"A\"".into(),
        "invoke-statement" => "INVOKE O1::M1()".into(),
        "move-statement" => "MOVE 1 TO ID1".into(),
        "multiply-statement" => "MULTIPLY 2 BY ID1".into(),
        "perform-statement" => "PERFORM 2 TIMES CONTINUE END-PERFORM".into(),
        "raise-statement" => "RAISE ID1".into(),
        "read-collection-statement" => "READ COL1 INTO ID1 KEY ID2".into(),
        "reset-collection-statement" => "RESET COL1".into(),
        "rewrite-collection-statement" => "REWRITE COL1 FROM ID1 KEY ID2".into(),
        "set-statement" => "SET ID1 TO 1".into(),
        "sort-statement" => "SORT ID1".into(),
        "string-statement" => "STRING ID1 DELIMITED BY SIZE INTO ID2".into(),
        "subtract-statement" => "SUBTRACT 1 FROM ID1".into(),
        "sync-statement" => "SYNC ON ID1 CONTINUE END-SYNC".into(),
        "try-statement" => "TRY CONTINUE CATCH EX1 CONTINUE END-TRY".into(),
        "unstring-statement" => "UNSTRING ID1 INTO ID2".into(),
        "write-collection-statement" => "WRITE COL1 FROM ID1".into(),
        "attribute-header" => "ATTRIBUTE-ID AT1 .".into(),
        "attribute-name" => format!("AT{n}"),
        "instance-field" => format!("01 FLD{n} PIC X."),
        "instance-member" => format!("METHOD-ID. IM{n}. END METHOD."),
        "constructor-parameters" => format!("\"CP{n}\""),
        "property-value" => format!("\"PV{n}\""),
        "generic-argument" => format!("GA{n}"),
        "access-modifier" => "PUBLIC".into(),
        "valuetype-header" => "VALUETYPE-ID V1 .".into(),
        "interface-header" => "INTERFACE-ID IF1 .".into(),
        "indexer-header" => "INDEXER-ID BINARY-LONG .".into(),
        "property-header" => "PROPERTY-ID P1 BINARY-LONG .".into(),
        "constructor-header" => "METHOD-ID NEW .".into(),
        "iterator-header" => "ITERATOR-ID IT1 .".into(),
        "enum-header" => "ENUM-ID E1 .".into(),
        "delegate-header" => "DELEGATE-ID D1 .".into(),
        "return-item-name" => format!("RI{n}"),
        "chained-constructor" => "INVOKE SUPER::NEW()".into(),
        "variable-field" => format!("01 FLD{n} BINARY-LONG."),
        "constant-field" => format!("78 CF{n} VALUE 1."),
        "enum-constant" => format!("78 EC{n} VALUE 1."),
        "interface-member" | "method-specification" => format!("METHOD-ID MS{n} . END METHOD."),
        "constructor-specification" => "METHOD-ID NEW . END METHOD.".into(),
        "property-specification" => "PROPERTY-ID PS1 BINARY-LONG . END PROPERTY.".into(),
        "indexer-specification" => "INDEXER-ID BINARY-LONG . PROCEDURE DIVISION USING BY VALUE IX1 AS BINARY-LONG. END INDEXER.".into(),
        "operator-specification" => "OPERATOR-ID + . PROCEDURE DIVISION. END OPERATOR.".into(),
        "iterator-specification" => "ITERATOR-ID IT1 . END ITERATOR.".into(),
        "class-specification" => "CLASS-ID CS1 . END CLASS CS1.".into(),
        "delegate-specification" => "DELEGATE-ID DS1 . PROCEDURE DIVISION. END DELEGATE.".into(),
        "enum-specification" => "ENUM-ID ES1 . 78 EC1 VALUE 1. END ENUM.".into(),
        "interface-specification" => "INTERFACE-ID IS1 . END INTERFACE IS1.".into(),
        "valuetype-specification" => "VALUETYPE-ID VS1 . END VALUETYPE.".into(),
        "attribute-specification" => "ATTRIBUTE-ID AS1 . END ATTRIBUTE.".into(),
        "constant-conditional-expression" => format!("CV{n} IS DEFINED"),
        "text" => format!("DISPLAY \"T{n}\""),
        // A line break, where a page says that what follows starts a new line (place source).
        "new-line" => "\n".into(),
        // Divisions and source units, on one line, for the diagrams of the compilation group.
        "environment-division" => "ENVIRONMENT DIVISION. CONFIGURATION SECTION. SOURCE-COMPUTER. X. OBJECT-COMPUTER. X.".into(),
        "data-division" => "DATA DIVISION. WORKING-STORAGE SECTION. 01 W1 PIC X.".into(),
        "procedure-division" => "PROCEDURE DIVISION.".into(),
        "program-definition" => "IDENTIFICATION DIVISION. PROGRAM-ID. Q1. END PROGRAM Q1.".into(),
        "call-prototype" => "PROGRAM-ID. CP1 IS EXTERNAL. END PROGRAM CP1.".into(),
        "function-prototype" => "FUNCTION-ID. FP1 IS PROTOTYPE. END FUNCTION FP1.".into(),
        "program-prototype" => "PROGRAM-ID. PP1 IS PROTOTYPE. END PROGRAM PP1.".into(),
        "function-definition" => "FUNCTION-ID. FD1. PROCEDURE DIVISION. END FUNCTION FD1.".into(),
        "class-definition" => "CLASS-ID. CD1. END CLASS CD1.".into(),
        "interface-definition" => "INTERFACE-ID. ID1. END INTERFACE ID1.".into(),
        "delegate-definition" => "DELEGATE-ID. DD1. PROCEDURE DIVISION. END DELEGATE.".into(),
        "enum-definition" => "ENUM-ID. ED1. END ENUM.".into(),
        "operator-definition" => "OPERATOR-ID. +. PROCEDURE DIVISION. END OPERATOR.".into(),
        "valuetype-definition" => "VALUETYPE-ID. VD1. END VALUETYPE.".into(),
        "class-specifier" => "CLASS CLS1".into(),
        "interface-specifier" => "INTERFACE IF1".into(),
        "program-specifier" => "PROGRAM PROG1".into(),
        "property-specifier" => "PROPERTY P1".into(),
        "function-specifier" => "FUNCTION F1".into(),
        "delegate-specifier" => "DELEGATE D1".into(),
        "enum-specifier" => "ENUM E1".into(),
        "intrinsic-function-name" => "RANDOM".into(),
        // Chapter b6: the parts drawn under other headings than the general format.
        "sentence" => format!("DISPLAY \"S{n}\" ."),
        "declarative-sentence" => "USE AFTER STANDARD ERROR PROCEDURE ON INPUT .".into(),
        "procedure-division-header" => "PROCEDURE DIVISION .".into(),
        "relation-condition" => "ID1 > ID2".into(),
        "relational-operator" => ">".into(),
        "object" => "ID3".into(),
        "boolean-function" => "FUNCTION BOOLEAN-OF-INTEGER(1, 1)".into(),
        "numeric-function" => "FUNCTION RANDOM".into(),
        "integer-function" => "FUNCTION INTEGER(2)".into(),
        "string-literal" | "program-id-literal" => format!("\"LIT{n}\""),
        "alphanumeric-identifier" => format!("AI{n}"),
        "when-phrase" => "WHEN ZERO".into(),
        "using-phrase" => "USING CN1".into(),
        "implementor-name" => format!("IMPL{n}"),
        "data-description-entry" => format!("01 DD{n} PIC X."),
        "comment-ID" => "CMT1".into(),
        "WITH-phrase" => "WITH AUTO".into(),
        "position-spec" => "(1, 1)".into(),
        "thread-pointer" => format!("TP{n}"),
        "pointer" | "pointer-name" => format!("PTR{n}"),
        "event-pointer" => format!("EP{n}"),
        "simple-type-specifier" | "predefined-type-specifier" => "BINARY-LONG".into(),
        "type-phrase" => "TYPE IF1".into(),
        "generic-using-phrase" => "USING T1".into(),
        "attribute-phrase" => "ATTRIBUTE ATT1".into(),
        "method-signature" => "(PAR1 AS BINARY-LONG)".into(),
        "parameter-specifier-inline" => "R1 AS BINARY-LONG".into(),
        "local-declaration" => "L1 AS BINARY-LONG".into(),
        "local-data-item" | "static-or-instance-field" => "01 L1 BINARY-LONG .".into(),
        "method-header" => "METHOD-ID . M1 .".into(),
        "class-header" => "CLASS-ID . C1 .".into(),
        "constraints-paragraph" => "CONSTRAINTS . CONSTRAIN PAR1 .".into(),
        "assembly-attributes-paragraph" => "ASSEMBLY-ATTRIBUTES .".into(),
        "static-or-instance-member" => "METHOD-ID . M1 . END METHOD .".into(),
        "method-definition" => "METHOD-ID . M1 . PROCEDURE DIVISION . END METHOD M1 .".into(),
        "type-specification" => "CLASS-ID . C2 . END CLASS .".into(),
        "pseudo-text" => format!("PT{n}"),
        "partial-word" => format!("PW{n}"),
        "copybook-name" => "CB1".into(),
        "external-file-name-literal" => "\"CB1.cpy\"".into(),
        "library-name" => "LIB1".into(),
        "library-name-literal" => "\"LIB1\"".into(),
        "word" => format!("W{n}"),
        "text-name" => "CB1".into(),
        "sequence-number" | "subject-sequence" => format!("{:06}", n.parse::<u32>().unwrap() * 100),
        "subject-sequence-range" => format!("{:06}-{:06}", n.parse::<u32>().unwrap() * 100, n.parse::<u32>().unwrap() * 100 + 50),
        "cobol-source-statement" | "cobol-statement" => "DISPLAY \"A\"".into(),
        "source-computer-entry" | "object-computer-entry" => "COMPUTER1 .".into(),
        "special-names-entry" => "DECIMAL-POINT IS COMMA .".into(),
        "repository-entry" => "FUNCTION ALL INTRINSIC".into(),
        "constraint-entry" => "CONSTRAIN PAR1".into(),
        "class-attribute-entry" | "assembly-attribute-entry" => "ATTRIBUTE ATT1".into(),
        // A function-name of SPECIAL-NAMES, which is a name of the system, not a function.
        "system-name" => "CONSOLE".into(),
        "symbolic-character" => format!("SC{n}"),
        "xml-schema-name" => format!("XS{n}"),
        // The ID paragraphs, with spaces, so that `when` sees their words.
        "program-id-paragraph" => "PROGRAM-ID . PROG1 .".into(),
        "class-id-paragraph" => "CLASS-ID . C1 .".into(),
        "factory-paragraph" => "FACTORY .".into(),
        "object-paragraph" => "OBJECT .".into(),
        "method-id-paragraph" => "METHOD-ID . M1 .".into(),
        "interface-id-paragraph" => "INTERFACE-ID . IF1 .".into(),
        "function-id-paragraph" => "FUNCTION-ID . F1 .".into(),
        "delegate-id-paragraph" => "DELEGATE-ID . D1 .".into(),
        "enum-id-paragraph" => "ENUM-ID . E1 .".into(),
        "operator-id-paragraph" => "OPERATOR-ID + .".into(),
        "valuetype-id-paragraph" => "VALUETYPE-ID . V1 .".into(),
        // The parts of the argument of NUMVAL and NUMVAL-C (HRLHLHPDF710, HRLHLHPDF711): spaces,
        // digits, and the currency sign, which `check: numval-c` gives as `$`.
        "space" if of_numval(spec) => " ".into(),
        "digit" if of_numval(spec) => "12".into(),
        "cs" if of_numval(spec) => "$".into(),
        // [IBM] NUMVAL-F (p. 609 of SC27-8713-03): n, "A string of one to four digits representing
        // the exponent value", and space-string, which the page does not define: spaces, as space.
        "n" if of_numval(spec) => "12".into(),
        "space-string" if of_numval(spec) => " ".into(),
        _ => panic!("{spec}: what to write for {name}? (name_for in tests/diagrams.rs)"),
    }
}

/// Whether the spec is of the argument of NUMVAL, NUMVAL-C or NUMVAL-F: Micro Focus
/// (HRLHLHPDF710, HRLHLHPDF711) or IBM (pp. 605 and 609 of SC27-8713-03).
fn of_numval(spec: &str) -> bool {
    spec.starts_with("HRLHLHPDF73") || ["lr605b", "lr605c", "lr609b"].iter().any(|s| spec.starts_with(s))
}

/// The shortest sentence: no optional part, the first alternative, one repetition.
fn shortest(e: &Element, spec: &str) -> Sentence {
    match e {
        Element::Word(w) => Sentence { words: vec![w.clone()], boxes: vec![], or: vec![] },
        Element::Name(n) => Sentence { words: vec![name_for(n, spec)], boxes: vec![], or: vec![] },
        Element::Sequence(items) => items.iter().fold(Sentence::default(), |s, i| s.then(&shortest(i, spec))),
        Element::Choice(_, true) => Sentence::default(),
        Element::Choice(alts, false) | Element::Some(alts) => shortest(&alts[0], spec),
        Element::Repeat(e, _) => shortest(e, spec),
        Element::Boxed(icons, omit, e) => {
            let mut s = shortest(e, spec);
            if s.words.is_empty() == *omit {
                s.boxed(icons);
            }
            s
        }
    }
}

/// Sentences which together take each alternative, optional part and repetition, each with
/// the shortest of the rest. The first is the shortest. Always the same, in the same order.
fn sentences(e: &Element, spec: &str) -> Vec<Sentence> {
    let out = match e {
        Element::Word(_) | Element::Name(_) => vec![shortest(e, spec)],
        Element::Sequence(items) => {
            // The first sentence of each item is its shortest, with each way to its words.
            let each: Vec<Vec<Sentence>> = items.iter().map(|i| sentences(i, spec)).collect();
            let short: Vec<Sentence> = each.iter().map(|v| v[0].clone()).collect();
            let mut out = vec![short.iter().fold(Sentence::default(), |s, i| s.then(i))];
            for (k, variants) in each.iter().enumerate() {
                for variant in variants.iter().skip(1) {
                    let mut s = Sentence::default();
                    for (j, sh) in short.iter().enumerate() {
                        s = s.then(if j == k { variant } else { sh });
                    }
                    out.push(s);
                }
            }
            out
        }
        Element::Choice(alts, optional) => {
            let mut out = if *optional { vec![Sentence::default()] } else { vec![] };
            for a in alts {
                out.extend(sentences(a, spec));
            }
            out
        }
        Element::Some(alts) => {
            let mut out = Vec::new();
            for a in alts {
                out.extend(sentences(a, spec));
            }
            // All of them, in the order written and the other way round.
            let all = alts.iter().fold(Sentence::default(), |s, a| s.then(&shortest(a, spec)));
            let back = alts.iter().rev().fold(Sentence::default(), |s, a| s.then(&shortest(a, spec)));
            out.push(all);
            out.push(back);
            out
        }
        Element::Repeat(inner, icons) => {
            let mut out = sentences(inner, spec);
            let one = shortest(inner, spec);
            let last = out.last().cloned().unwrap_or_default();
            let mut twice = one.then(&last);
            if !icons.is_empty() {
                twice.boxed(icons);
            }
            out.push(twice);
            out
        }
        Element::Boxed(icons, omit, inner) => sentences(inner, spec)
            .into_iter()
            .map(|mut s| {
                // A sentence goes through a box if it has words of it; around brackets, if it
                // leaves the part out.
                if s.words.is_empty() == *omit {
                    s.boxed(icons);
                }
                s
            })
            .collect(),
    };
    // The same words once, with the boxes of each way to them.
    let mut kept: Vec<Sentence> = Vec::new();
    for s in out {
        match kept.iter_mut().find(|k| k.words == s.words) {
            Some(k) => {
                for way in s.ways() {
                    if !k.ways().contains(&way) {
                        k.or.push(way);
                    }
                }
            }
            None => kept.push(s),
        }
    }
    kept
}

/// Whether the diagram can make these words: the ends at which it can stop from `at`.
fn ends(e: &Element, words: &[String], at: usize, spec: &str) -> BTreeSet<usize> {
    match e {
        Element::Word(_) | Element::Name(_) => {
            let w = &shortest(e, spec).words[0];
            words.get(at).filter(|x| *x == w).map(|_| at + 1).into_iter().collect()
        }
        Element::Sequence(items) => items.iter().fold(BTreeSet::from([at]), |from, i| from.iter().flat_map(|&a| ends(i, words, a, spec)).collect()),
        Element::Choice(alts, optional) => {
            let mut out: BTreeSet<usize> = alts.iter().flat_map(|a| ends(a, words, at, spec)).collect();
            if *optional {
                out.insert(at);
            }
            out
        }
        Element::Some(alts) => {
            // Any order, each at most once, at least one.
            let mut out = BTreeSet::new();
            let mut todo = vec![(at, 0u64)];
            while let Some((a, used)) = todo.pop() {
                for (k, alt) in alts.iter().enumerate() {
                    if used & (1 << k) == 0 {
                        for e in ends(alt, words, a, spec) {
                            if out.insert(e) || e != a {
                                todo.push((e, used | (1 << k)));
                            }
                        }
                    }
                }
            }
            out
        }
        Element::Repeat(inner, _) => {
            let mut out = BTreeSet::new();
            let mut todo = vec![at];
            while let Some(a) = todo.pop() {
                for e in ends(inner, words, a, spec) {
                    // `[ x ] ...` can be nothing at all.
                    if e == a {
                        out.insert(a);
                    } else if out.insert(e) {
                        todo.push(e);
                    }
                }
            }
            out
        }
        Element::Boxed(_, _, inner) => ends(inner, words, at, spec),
    }
}

fn makes(e: &Element, s: &Sentence, spec: &str) -> bool {
    ends(e, &s.words, 0, spec).contains(&s.words.len())
}

// ---------------------------------------------------------------------------------------------
// Programs
/// A program with the sentence in its place, and what `also` adds. Only what each place needs is
/// there, so that `FLAG` finds nothing else.
fn program(spec: &Spec, sentence: &str, flag: Option<&str>) -> String {
    let flag_line = flag.map_or(String::new(), |f| format!("$SET FLAG\"{f}\" FLAGAS\"S\"\n"));
    // The template is the whole source.
    if spec.place == "source" {
        assert!(spec.also.is_empty(), "{}: place source takes no also", spec.file);
        // `{1}`: the first word of the sentence, for an end marker such as END FACTORY or END STATIC.
        let first = sentence.split_whitespace().next().unwrap_or("");
        let mut text = spec.template.replace("{}", sentence).replace("{1}", first);
        let words: Vec<&str> = sentence.split_whitespace().collect();
        for (_, name, _) in &spec.when {
            let chosen = spec.when.iter().find(|w| &w.1 == name && words.contains(&w.0.as_str()));
            text = text.replace(&format!("{{{name}}}"), chosen.map_or("", |w| w.2.as_str()));
        }
        return flag_line + &text + "\n";
    }
    assert!(spec.when.is_empty(), "{}: when is only for place source", spec.file);
    let mut parts: Vec<(&str, String)> = vec![(spec.place.as_str(), spec.template.replace("{}", sentence))];
    parts.extend(spec.also.iter().map(|(p, t)| (p.as_str(), t.clone())));
    for (place, _) in &parts {
        assert!(PLACES.contains(place), "{}: place is one of {PLACES:?}", spec.file);
    }
    let slot = |place: &str| parts.iter().filter(|p| p.0 == place).map(|p| p.1.as_str()).collect::<Vec<_>>().join("\n");
    let section = |header: &str, place: &str| {
        let text = slot(place);
        if text.is_empty() { String::new() } else { format!("{header}\n{text}\n") }
    };
    let flag = flag.map_or(String::new(), |f| format!("$SET FLAG\"{f}\" FLAGAS\"S\"\n"));
    let fd = slot("file-description");
    // A diagram of the data division as a whole is all of it.
    let data = slot("data-division");
    let data = if !data.is_empty() {
        data
    } else {
        format!(
            "DATA DIVISION.\nFILE SECTION.\nFD FN1{fd}.\n01 R1 PIC X.\n{fs}\n\
             WORKING-STORAGE SECTION.\n01 ID1 PIC 9.\n01 ID2 PIC 9.\n01 ID3 PIC 9.\n{ws}\n{local}{linkage}{screen}",
            // LABEL RECORDS was required in the standard of 1974, so FLAG"ANS74" reports an FD without it.
            fd = if fd.contains("LABEL") || !spec.book.label { format!(" {fd}") } else { format!(" LABEL RECORDS ARE STANDARD {fd}") },
            fs = slot("file-section"),
            ws = slot("working-storage"),
            local = section("LOCAL-STORAGE SECTION.", "local-storage"),
            linkage = section("LINKAGE SECTION.", "linkage"),
            screen = section("SCREEN SECTION.", "screen"),
        )
    };
    format!(
        "{flag}IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
         SOURCE-COMPUTER. X.\nOBJECT-COMPUTER. X.\n{special}INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         {fc}\n{select}\n{data}\n{header}\nPN1.\n{proc}\nSTOP RUN.\n",
        select = spec.select,
        special = section("SPECIAL-NAMES.", "special-names"),
        fc = slot("file-control"),
        proc = slot("procedure"),
        header = Some(slot("procedure-division")).filter(|h| !h.is_empty()).unwrap_or_else(|| "PROCEDURE DIVISION.".into()),
    )
}

/// Where a sentence can go (`place` and `also` of the head).
const PLACES: &[&str] =
    &["source", "special-names", "file-control", "data-division", "file-description", "file-section", "working-storage", "local-storage", "linkage", "screen", "procedure-division", "procedure"];

fn parse(source: &str, dialect: &str) -> ParseResults {
    // `MF+OpenESQL`: the level, with the embedded SQL of OpenESQL.
    let (dialect, open_esql) = dialect.strip_suffix("+OpenESQL").map_or((dialect, false), |d| (d, true));
    // Syntax only: the sentences are in free format, which the window syntax of ACUCOBOL-GT does not allow
    // (BKUIUIWNSYS004); the checks of the layout are tested in tests/dialects.rs.
    let d = Some(Dialect::from_name(dialect).unwrap().with_open_esql(open_esql).without_layout_checks());
    let config = ParserConfig { format: SourceFormat::FREE, strict: d, dialect: d, ..Default::default() };
    CobolParser::new(config).unwrap().parse_string(source)
}

fn skipped(tree: &Rc<Tree>, out: &mut Vec<String>) {
    if (tree.is_water() || tree.is_node_named("unknown") || tree.is_node_named("water")) && !tree.program_text().trim().is_empty() {
        out.push(tree.program_text().trim().to_string());
        return;
    }
    // A statement which no rule took: its verb, and what follows skipped to the next statement.
    if tree.is_node_named("statement") && tree.children().iter().any(|c| c.is_node_named("verb")) {
        out.push(tree.program_text().trim().to_string());
        return;
    }
    for c in tree.children() {
        skipped(&c, out);
    }
}

/// What is said about the program: errors, warnings, and text which was skipped.
fn complaints(r: &ParseResults) -> Vec<String> {
    let mut out: Vec<String> = r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).collect();
    if !r.valid {
        out.push("not valid".into());
    }
    if let Some(t) = &r.tree {
        let mut s = Vec::new();
        skipped(t, &mut s);
        out.extend(s.iter().map(|s| format!("skipped: {s}")));
        out.extend(in_water(t).iter().map(|s| format!("skipped as water: {s}")));
    }
    out
}

/// The runs of tokens which the parser skipped to get on, as `-->` does: it tags them WATER, and they
/// are in the tree as tokens of the rule which skipped them, not in a node of their own.
fn in_water(tree: &Rc<Tree>) -> Vec<String> {
    use cobaltite_core::data::Tag;
    let mut runs: Vec<String> = Vec::new();
    let (mut open, mut space) = (false, false);
    for t in tree.tokens() {
        if t.text().trim().is_empty() {
            space = true;
            continue;
        }
        match (t.has_tag(Tag::WATER), open) {
            (true, true) => {
                let run = runs.last_mut().unwrap();
                if std::mem::take(&mut space) {
                    run.push(' ');
                }
                run.push_str(t.text());
            }
            (true, false) => runs.push(t.text().to_string()),
            (false, _) => {}
        }
        open = t.has_tag(Tag::WATER);
        space = false;
    }
    runs
}

// ---------------------------------------------------------------------------------------------
// The test

/// The lists of the book: (name, rows of (image, kind, heading, versions)).
fn lists(book: &Book) -> Vec<(String, Vec<(String, String, String, String)>)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/diagrams").join(book.lists);
    let Ok(entries) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "tsv")).collect();
    files.sort();
    files
        .iter()
        .map(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            let heading = text.lines().next().unwrap_or_default().trim_start_matches('#').trim().to_string();
            let rows = text
                .lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
                .map(|l| {
                    let cols: Vec<&str> = l.trim_end_matches('\r').split('\t').collect();
                    (cols[0].to_string(), cols.get(3).unwrap_or(&"syntax").to_string(), heading.clone(), cols.get(4).unwrap_or(&"").to_string())
                })
                .collect();
            (f.file_stem().unwrap().to_string_lossy().to_string(), rows)
        })
        .collect()
}

fn specs(book: &'static Book) -> Vec<Spec> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/diagrams").join(book.dir);
    let Ok(entries) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "ebnf")).collect();
    files.sort();
    files.iter().map(|f| parse_spec(f, book)).collect()
}

/// The lines of the program which have the text of the sentence, counted from 1.
fn lines_of(source: &str, text: &str) -> std::ops::RangeInclusive<usize> {
    let at = source.find(text).expect("the sentence is in the program");
    let first = source[..at].matches('\n').count() + 1;
    first..=first + text.matches('\n').count()
}

/// The line of a message, `14:6: ...`.
fn line_of(message: &str) -> Option<usize> {
    message.split(':').next()?.trim().parse().ok()
}

/// What `before:` says: whether the syntax is new, or the version with which it came.
#[derive(Clone)]
struct Before {
    new: bool,
    from: Option<String>,
}

/// The levels of the versions of the spec.
fn levels(spec: &Spec) -> Vec<&'static str> {
    let mut levels: Vec<&str> = spec.versions.iter().map(|v| spec.book.versions.iter().find(|x| x.0 == v).unwrap().1).collect();
    levels.dedup();
    levels
}

/// The version before, of the same MFLEVEL: 12.0 has the level of 11.0, 24, and no list of changes takes
/// syntax of 11.0 away, so what a picture of 12.0 leaves out is no syntax to report there. 11.0 has to
/// report what 12.0 added.
fn goes_on_from(level: &str) -> Option<&'static str> {
    (level == "MF").then_some("MF:VC-11.0")
}

/// [`levels`], where a variable has its name.
fn levels_of(spec: &Spec) -> Vec<&'static str> {
    levels(spec)
}

/// What happens to a sentence, said as `known:` says it.
fn outcomes(spec: &Spec, s: &Sentence, family: &[&Spec]) -> Vec<(String, bool, String)> {
    let text = s.text();
    let mut out = Vec::new();
    let page_icons = (!spec.icons.is_empty()).then(|| spec.icons.clone());
    let ways = s.ways();
    // The levels of this version take it.
    let levels = levels(spec);
    for level in &levels {
        let c = complaints(&parse(&program(spec, &text, None), level));
        out.push((format!("{level} accepted"), c.is_empty(), c.join("; ")));
    }
    // The levels of other versions which cannot make it report it.
    for other in family.iter().filter(|o| o.file != spec.file && !makes(&o.diagram, s, &spec.file)) {
        for v in &other.versions {
            let level = spec.book.versions.iter().find(|x| x.0 == v).unwrap().1;
            // Versions of a book may share a dialect: one which a version that makes the sentence has
            // cannot report it.
            let made_at_level = family.iter().any(|f| {
                makes(&f.diagram, s, &spec.file) && levels_of(f).iter().any(|l| *l == level || Some(*l) == goes_on_from(level))
            });
            if levels.contains(&level) || made_at_level {
                continue;
            }
            let c = complaints(&parse(&program(spec, &text, None), level));
            out.push((format!("{level} flagged"), !c.is_empty(), format!("not in {}; {}", other.file, c.join("; "))));
        }
    }
    // The levels of the versions before the first of the spec report it, if the syntax is new, or
    // take it, if it is older than the page. A level which a version of the diagram has is not
    // one of them: versions of a book may share a dialect, which is what strict mode goes by.
    // A sentence which, by `known:`, no level of the spec takes is no syntax of the page, so not
    // of the levels before either.
    let refused = levels.iter().all(|l| spec.known.iter().any(|k| k.sentence == text && k.says(&format!("{l} accepted"))));
    if let Some(before) = spec.before.as_ref().filter(|_| !refused) {
        // The first version of the spec after the settled ones: a spec may name 2.1 to 2.3 by the
        // English pages of 2.1 and then a later version, where the versions between give the
        // syntax as text (HRLHLHPDFX14IMG).
        let first_later = spec.versions.iter().find(|v| !spec.book.settled.contains(&v.as_str())).unwrap_or(&spec.versions[0]);
        let first = spec.book.versions.iter().position(|x| x.0 == first_later).unwrap();
        let has = |v: &str| family.iter().any(|f| f.versions.iter().chain(f.images.iter().map(|i| &i.0)).any(|x| x == v));
        let level_of = |v: &str| spec.book.versions.iter().find(|x| x.0 == v).unwrap().1;
        let taken: Vec<&str> = spec.book.versions.iter().filter(|(v, _)| has(v)).map(|x| x.1).collect();
        let mut done = Vec::new();
        let from = before.from.as_ref().map(|f| spec.book.versions.iter().position(|x| x.0 == f).unwrap());
        for (i, (v, level)) in spec.book.versions[..first].iter().enumerate() {
            if has(v) || taken.contains(&level_of(v)) || done.contains(level) {
                continue;
            }
            done.push(*level);
            let new = from.map_or(before.new, |f| i < f);
            let c = complaints(&parse(&program(spec, &text, None), level));
            let what = if new { "flagged" } else { "accepted" };
            out.push((format!("{level} {what}"), c.is_empty() != new, format!("before {first_later}; {}", c.join("; "))));
        }
    }
    // FLAG reports what goes through a box with none of its icons, at the last level of the
    // versions of the spec: the boxes of 3.0 to 5.0 are not those of 6.0 to 11.0.
    let flag_level = *levels.last().unwrap();
    for (flag, has) in spec.book.flags.iter().filter(|_| !spec.no_flag) {
        let lacks = |b: &Vec<String>| !b.iter().any(|i| has.contains(&i.as_str()));
        let expected = ways.iter().all(|way| page_icons.iter().chain(way).any(lacks));
        let source = program(spec, &text, Some(flag));
        let r = parse(&source, flag_level);
        // What FLAG says of what `also` adds, the names which the sentence uses, is not of the
        // diagram. What it says of the section which has the sentence is: a box over a page
        // can be marked on the header of its section.
        let added: Vec<_> = spec.also.iter().map(|(_, t)| lines_of(&source, t)).collect();
        let c: Vec<String> = complaints(&r).into_iter().filter(|m| line_of(m).is_none_or(|l| !added.iter().any(|a| a.contains(&l)))).collect();
        let what = if expected { "flagged" } else { "not flagged" };
        out.push((format!("FLAG\"{flag}\" {what}"), r.valid && c.is_empty() != expected, c.join("; ")));
    }
    out
}

#[test]
fn diagrams_of_micro_focus() {
    check(&MICRO_FOCUS);
}

#[test]
fn diagrams_of_micro_focus_level_12() {
    check(&MICRO_FOCUS_12);
}

/// A Language Reference of level 11 or 12 whose pictures were read against the specs of [`MICRO_FOCUS`]: the table of
/// the reading in tests/diagrams (one row per family or picture), the columns of its spec and of its verdict, the
/// versions whose spec a row of a family was compared with, the dialect, and how many specs have the picture of the
/// book and how many of their sentences are tried; and the sentences which the book does not have though the picture
/// is the same, as a part of it is drawn elsewhere.
struct Reading {
    table: &'static str,
    spec: usize,
    verdict: usize,
    against: &'static [&'static str],
    dialect: &'static str,
    same: (usize, usize),
    without: &'static [&'static str],
}

const READINGS: &[Reading] = &[
    Reading { table: "mf-ne30-ja-reading.tsv", spec: 0, verdict: 2, against: &["3.0"], dialect: "MF:NE-3.0", same: (298, 2170), without: NO_FUNCTIONS },
    Reading { table: "mf-ne40-ja-reading.tsv", spec: 0, verdict: 2, against: &["4.0", "3.0"], dialect: "MF:NE-4.0", same: (329, 1924), without: &[] },
    Reading { table: "mf-sx40sp1-reading.tsv", spec: 1, verdict: 3, against: &[], dialect: "MF:SX-4.0-SP1", same: (402, 2993), without: &[] },
];

/// The repository-entry of Net Express 3.0 has no function-specifier (p. 132 of its Japanese book).
const NO_FUNCTIONS: &[&str] = &["REPOSITORY . FUNCTION ALL INTRINSIC ."];

/// Where a picture of Net Express 3.0 or 4.0 (the Japanese books) or of Server Express 4.0 SP1 is that of a spec of
/// the later versions, the level takes every sentence of it, but those which a rule of the page refuses.
#[test]
fn diagrams_of_micro_focus_levels_11_and_12_by_the_readings() {
    let specs = specs(&MICRO_FOCUS);
    let mut failures = Vec::new();
    for reading in READINGS {
        let table = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/diagrams").join(reading.table);
        let text = std::fs::read_to_string(table).unwrap();
        let mut same: BTreeMap<&str, &Spec> = BTreeMap::new();
        for row in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let cols: Vec<&str> = row.split('\t').collect();
            if cols[reading.verdict] != "same" {
                continue;
            }
            for name in cols[reading.spec].split(' ').filter(|n| *n != "-") {
                // Of the specs which name the version, that of the oldest versions: two drawings of one format differ
                // by product in 3.0 and 4.0 (`HRLHLHPDFB06IMG@3.0-4.0`), and the books of Net Express have the older.
                let of = |v: &str| {
                    let named = specs.iter().filter(|s| s.family == name && s.versions.iter().any(|x| x == v));
                    named.min_by_key(|s| s.versions.len())
                };
                let exact = || specs.iter().find(|s| s.file.trim_end_matches(".ebnf") == name);
                let newest = || specs.iter().rfind(|s| s.family == name);
                match reading.against.iter().find_map(|v| of(v)).or_else(exact).or_else(newest) {
                    Some(spec) => drop(same.insert(&spec.file, spec)),
                    None => failures.push(format!("{}: no spec {name}", reading.table)),
                }
            }
        }
        let jobs: Vec<&Spec> = same.into_values().filter(|s| s.check.is_none()).collect();
        let done = parallel::each(&jobs, || (), |_, spec| {
            let texts = sentences(&spec.diagram, &spec.file).into_iter().map(|s| s.text());
            // Not what a rule of the page refuses, nor what its own oldest level does not take either, as what needs a
            // directive (`accepted (with OSVS)`).
            let oldest = levels(spec)[0];
            let left_out = |k: &Known| k.what == "refused" || k.what.split_once(' ').is_some_and(|(l, o)| l.split(',').any(|l| l == oldest) && o.starts_with("accepted"));
            let tried = texts.filter(|t| !spec.known.iter().any(|k| k.sentence == *t && left_out(k)));
            tried.map(|t| (complaints(&parse(&program(spec, &t, None), reading.dialect)), format!("{}: {t}", spec.file))).collect::<Vec<_>>()
        });
        let tried = done.iter().flatten().count();
        if (jobs.len(), tried) != reading.same {
            failures.push(format!("{}: {:?} specs and sentences, not {:?}", reading.table, (jobs.len(), tried), reading.same));
        }
        for (complaints, sentence) in done.into_iter().flatten() {
            let without = reading.without.iter().any(|w| sentence.ends_with(&format!(": {w}")));
            if without && complaints.is_empty() {
                failures.push(format!("{}: {sentence}: taken", reading.dialect));
            }
            if without || complaints.is_empty() {
                continue;
            }
            failures.push(format!("{}: {sentence}: {}", reading.dialect, complaints.join("; ")));
        }
    }
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn diagrams_of_ibm() {
    check(&IBM);
}

#[test]
fn diagrams_of_fujitsu() {
    check(&FUJITSU);
}

#[test]
fn diagrams_of_acucobol() {
    check(&ACUCOBOL);
}

#[test]
fn diagrams_of_rm() {
    check(&RM_COBOL);
}

#[test]
fn diagrams_of_hitachi() {
    check(&HITACHI);
}

/// The release notes of ACUCOBOL-GT extend 10.1.1 and 10.2.1 change no format (their "What's New":
/// 10.1.1 only ECN-4483, OEM data with TRANSLATE-TO-ANSI; 10.2.1 ECN-4540, RETURN-CODE and
/// RETURN-UNSIGNED per thread, ECN-4552, ECN-4560, ECN-4577, ECN-SQL160 and ECN-SQL161; the same in
/// Appendix C of the documentation of 10.5.1 and 11.0, "Changes Affecting Version 10.1.1" and
/// "... 10.2.1"; docs/dialects/dialect-versions.md). So they are no versions of the book, and every
/// format is of 8.1.3 to 10.2, the newest release whose notes add syntax (ECN-4487, ECN-4489, ECN-4490).
#[test]
fn acucobol_10_1_1_and_10_2_1_add_no_syntax_ecn_4483_4540() {
    let versions: Vec<&str> = ACUCOBOL.versions.iter().map(|v| v.0).collect();
    assert_eq!(versions, ["8.1.3", "9.0", "9.1", "10.0", "10.1", "10.2"]);
    let specs = specs(&ACUCOBOL);
    assert_eq!(specs.len(), ACUCOBOL.all);
    for spec in &specs {
        assert_eq!(spec.versions, versions, "{}", spec.id);
    }
    for (list, rows) in lists(&ACUCOBOL) {
        for (image, _, _, v) in rows {
            assert_eq!(v, "8.1.3-10.2", "{list}: {image}");
        }
    }
}

/// COBOL2002 of Hitachi is one version here, 04-70 (拡張仕様編 3021-3-605-60), so its formats are
/// those after every change of the editions before. The formats which the change histories name as
/// added or changed are in its lists, of 04-70, with a spec (which diagrams_of_hitachi parses):
/// 付録C of 3020-3-D45-Q0 (GD450576.HTM): the SPECIAL-NAMES of the access to the command line with
/// 03-00 (3020-3-D45-G0); the ALTERNATE RECORD KEY of FILE-CONTROL, APPLY FILE-SHARE, dynamic-length
/// elementary items (chapter 22) and Japanese group items (GROUP-USAGE NATIONAL, 1.6.2) with 03-01
/// (3020-3-D45-J0, Windows x64; the histories of 03-01 for Linux and 03-02 for AIX name the last two
/// too). The change of 04-70 in 付録D of 3021-3-605-60 (GD450588.HTM, 3021-3-605-50), a
/// syntax rule of STRING with numeric items of more digits on Windows, has no format: STRING is in
/// 標準仕様編 (row std50a, `missing`). Its functions by edition: hitachi_functions_by_edition_gd450576_gd450588
/// in crates/cobaltite-ir/src/functions.rs.
#[test]
fn hitachi_syntax_by_edition_gd450576_gd450588() {
    assert_eq!(HITACHI.versions, [("04-70", "HITACHI")]);
    let rows: Vec<(String, String, String, String)> = lists(&HITACHI).into_iter().flat_map(|(_, rows)| rows).collect();
    let specs = specs(&HITACHI);
    for (edition, image, what) in [
        ("03-00", "lr190a", "SPECIAL-NAMES of the access to the command line (10.1.1)"),
        ("03-01", "lr71a", "ALTERNATE RECORD KEY of FILE-CONTROL (4.2.1)"),
        ("03-01", "lr492b", "APPLY FILE-SHARE (25.2.3 (3))"),
        ("03-01", "lr433t1", "SPECIAL-NAMES of dynamic-length elementary items (22.4.1)"),
        ("03-01", "lr433t2", "DYNAMIC LENGTH STRUCTURE (22.4.2)"),
        ("03-01", "lr435t1", "DYNAMIC LENGTH (22.5.1)"),
        ("03-01", "lr40b", "GROUP-USAGE NATIONAL of Japanese group items (1.6.2)"),
    ] {
        let row = rows.iter().find(|r| r.0 == image).unwrap_or_else(|| panic!("{what}, of {edition}: no row {image}"));
        assert_eq!((row.1.as_str(), row.3.as_str()), ("syntax", "04-70"), "{what}, of {edition}");
        let spec = specs.iter().find(|s| s.id == image).unwrap_or_else(|| panic!("{what}, of {edition}: no spec {image}"));
        assert_eq!(spec.versions, ["04-70"], "{what}, of {edition}");
    }
    let string = rows.iter().find(|r| r.0 == "std50a").unwrap();
    assert_eq!(string.1, "missing");
}

#[test]
fn diagrams_of_open_esql() {
    check(&OPEN_ESQL);
}

/// `before: accepted from <version>` names the levels before the first version of the spec
/// (the 2.x syntax of Micro Focus, as GUID-117DEEB2 `accepted from 2.2U2`); a version at or after
/// the first is a slip of the spec, which parse_spec refuses.
#[test]
#[should_panic(expected = "which is not before 2.2U2")]
fn before_accepted_from_must_precede_the_spec() {
    let dir = std::env::temp_dir().join(format!("cobaltite-diagrams-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("GUID-117DEEB2-TEST.ebnf");
    std::fs::write(&file, "id: GUID-117DEEB2-TEST\npage: GUID-117DEEB2\nversions: 2.2U2-12.0\nplace: procedure\ntemplate: {}.\nbefore: accepted from 2.3 | test\n---\nEXIT\n").unwrap();
    parse_spec(&file, &MICRO_FOCUS);
}

/// Checks the specs of the book, and prints how many of its diagrams are transcribed.
fn check(book: &'static Book) {
    let specs = specs(book);
    let mut families: BTreeMap<&str, Vec<&Spec>> = BTreeMap::new();
    for s in &specs {
        families.entry(&s.family).or_default().push(s);
    }
    // Each spec on a thread of its own, with its own failures, in the order of the specs. That a
    // `known:` line is made by no sentence is told after all failures before it, as before.
    struct Done {
        failures: Vec<String>,
        count: usize,
        /// (`sentence`, `what`) of each `known:` line which no sentence used.
        unused: Vec<(String, String)>,
        file: String,
        /// For each level of the spec: its sentences, but those which a rule of the page refuses,
        /// how many of them the level does not take with a reason which is no gap (`known: …
        /// accepted (with …)` or `(slip)`), and how many it does not take otherwise, the gaps.
        /// Empty for a spec of a run-time string.
        taken: BTreeMap<&'static str, (usize, usize, usize)>,
        /// For each level: its checks `<level> flagged`, those it does not report with a reason which
        /// is no gap (`known: … flagged (sourced)` or `(elsewhere)`), and the gaps of strict mode.
        strict: BTreeMap<String, (usize, usize, usize)>,
    }
    let done = parallel::each(&specs, || (), |_, spec| {
        let mut failures = Vec::new();
        let mut count = 0;
        let mut unused = Vec::new();
        let mut taken: BTreeMap<&'static str, (usize, usize, usize)> = BTreeMap::new();
        let mut strict: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
        'spec: {
            if let Some(check) = &spec.check {
                count += check_strings(spec, check, &mut failures);
                break 'spec;
            }
            let family = &families[spec.family.as_str()];
            let mut known_used = vec![false; spec.known.len()];
            for s in sentences(&spec.diagram, &spec.file) {
                count += 1;
                let text = s.text();
                // A sentence which the rules of the page do not allow: each level reports it.
                if let Some(k) = spec.known.iter().position(|k| k.sentence == text && k.what == "refused") {
                    known_used[k] = true;
                    for level in levels(spec) {
                        if complaints(&parse(&program(spec, &text, None), level)).is_empty() {
                            failures.push(format!("{} ({}): `{text}`: {level} takes it, which `known:` says is refused", spec.file, spec.id));
                        }
                    }
                    continue;
                }
                let spec_levels = levels(spec);
                // A level is checked once for each version of another spec which has it (3.0 and 4.0
                // are both 19); strict mode counts it once for the sentence.
                let mut counted = BTreeSet::new();
                for (what, ok, said) in outcomes(spec, &s, family) {
                    let known = spec.known.iter().position(|k| k.sentence == text && k.says(&what));
                    let exception = known.and_then(|k| spec.known[k].exception.as_ref()).filter(|_| !ok);
                    // The coverage: whether a level of the spec takes a sentence of its diagram, and
                    // if not, whether that is a gap of the grammar.
                    if let Some(level) = what.strip_suffix(" accepted").and_then(|l| spec_levels.iter().find(|x| **x == l)) {
                        let t = taken.entry(level).or_default();
                        t.0 += 1;
                        t.1 += usize::from(exception.is_some());
                        t.2 += usize::from(!ok && exception.is_none());
                    }
                    // The strict mode of a level: whether it reports what only the versions of other
                    // levels make, and if not, whether that is a gap.
                    if let Some(level) = what.strip_suffix(" flagged").filter(|l| !l.starts_with("FLAG") && counted.insert(what.clone())) {
                        let t = strict.entry(level.to_string()).or_default();
                        t.0 += 1;
                        t.1 += usize::from(exception.is_some());
                        t.2 += usize::from(!ok && exception.is_none());
                    }
                    // Syntax which is there only with a directive: the level takes it with the directive.
                    if let (Some(Exception::With(set)), Some(level)) = (exception, what.strip_suffix(" accepted")) {
                        let c = complaints(&parse(&format!("$SET {set}\n{}", program(spec, &text, None)), level));
                        if !c.is_empty() {
                            failures.push(format!(
                                "{} ({}): `{text}`: not {what} with $SET {set} either, which `known:` says it is: {}",
                                spec.file,
                                spec.id,
                                c.join("; ")
                            ));
                        }
                    }
                    match (ok, known) {
                        (true, None) => {}
                        (false, Some(k)) => known_used[k] = true,
                        (false, None) => failures.push(format!("{} ({}): `{text}`: not {what}: {said}", spec.file, spec.id)),
                        (true, Some(_)) => failures.push(format!("{} ({}): `{text}`: {what} now, which `known:` says it is not", spec.file, spec.id)),
                    }
                }
            }
            // What the grammar takes beyond the diagram and every other page: strict mode reports it.
            for text in &spec.flagged {
                count += 1;
                for level in levels(spec) {
                    let r = parse(&program(spec, text, None), level);
                    let c = complaints(&r);
                    // Reported, not skipped: what the grammar skips it does not take.
                    if !r.valid || c.is_empty() || c.iter().any(|m| m.starts_with("skipped")) {
                        failures.push(format!("{} ({}): `{text}`: not {level} flagged: {}", spec.file, spec.id, c.join("; ")));
                    }
                }
            }
            for (k, used) in spec.known.iter().zip(known_used) {
                if !used {
                    unused.push((k.sentence.clone(), k.what.clone()));
                }
            }
        }
        Done { failures, count, unused, file: spec.file.clone(), taken, strict }
    });
    // The coverage of each version.
    let mut coverage: Vec<(&str, Coverage)> = book.versions.iter().map(|(v, _)| (*v, Coverage::default())).collect();
    for (spec, d) in specs.iter().zip(&done) {
        if spec.check.is_some() {
            continue;
        }
        for (v, c) in coverage.iter_mut().filter(|c| spec.versions.iter().any(|v| v == c.0)) {
            let level = book.versions.iter().find(|x| x.0 == *v).unwrap().1;
            let (sentences, exceptions, gaps) = d.taken.get(level).copied().unwrap_or_default();
            c.diagrams += 1;
            c.with_gap += usize::from(gaps > 0);
            c.sentences += sentences;
            c.exceptions += exceptions;
            c.gaps += gaps;
        }
    }
    // The strict mode of each level.
    let mut strict: Vec<(&str, Strict)> = Vec::new();
    for (_, level) in book.versions {
        if strict.iter().all(|s| s.0 != *level) {
            strict.push((level, Strict::default()));
        }
    }
    for d in &done {
        for (level, s) in &mut strict {
            let (checks, exceptions, gaps) = d.strict.get(*level).copied().unwrap_or_default();
            s.checks += checks;
            s.exceptions += exceptions;
            s.gaps += gaps;
        }
    }
    let mut failures = Vec::new();
    let mut count = 0;
    for d in done {
        failures.extend(d.failures);
        count += d.count;
        for (sentence, what) in d.unused {
            if !failures.iter().any(|f| f.contains(&format!("`{sentence}`"))) {
                failures.push(format!("{}: `known: {sentence} | {what}` is made by no sentence", d.file));
            }
        }
    }
    // The lists of the diagrams by chapter: how many of each are transcribed.
    let lists = lists(book);
    let mut newest = BTreeSet::new();
    for (name, rows) in &lists {
        let wanted: Vec<&str> = rows.iter().filter(|r| r.1 != "not-syntax" && r.1 != "missing").map(|r| r.0.as_str()).collect();
        // An image of an older version is done by the spec whose `image:` names it.
        let done = wanted.iter().filter(|id| families.contains_key(*id) || specs.iter().any(|s| s.images.iter().any(|i| i.1 == **id))).count();
        println!("  {name}: {done}/{} ({})", wanted.len(), rows.first().map_or("", |r| r.2.as_str()));
        if !book.older.contains(&name.as_str()) {
            newest.extend(wanted);
        }
    }
    let all = book.all;
    assert_eq!(newest.len(), all, "the lists of the newest version of {}", book.title);
    for family in families.keys() {
        if !lists.iter().any(|(_, rows)| rows.iter().any(|r| r.0 == *family)) {
            failures.push(format!("{family}: in no list of tests/diagrams/{}", book.lists));
        }
    }
    for spec in &specs {
        for (v, image) in &spec.images {
            if !lists.iter().any(|(_, rows)| rows.iter().any(|r| r.0 == *image)) {
                failures.push(format!("{}: image {image} of {v} is in no list of tests/diagrams/{}", spec.file, book.lists));
            }
        }
    }
    // A frame of the newest version is done by its spec, or by the spec whose `image:` names it, as a
    // diagram continued on the next page, the same as in the counts by chapter above.
    let transcribed = newest
        .iter()
        .filter(|id| families.contains_key(*id) || specs.iter().any(|s| s.images.iter().any(|i| i.1 == **id)))
        .count();
    println!(
        "diagrams of {} transcribed: {transcribed}/{all} ({:.1}%), {} of the older versions only; {} specs, {count} sentences",
        book.title,
        transcribed as f64 * 100.0 / all.max(1) as f64,
        families.keys().filter(|f| !newest.contains(*f)).count(),
        specs.len()
    );
    // Each of these versions is settled family by family: a family whose picture the version
    // draws names it (by `versions` or `image`); every other family begins with a later
    // version, and its `before:` (required by `by_level`, below) gives what the level of the
    // version does with its syntax. A family which names versions before and after one
    // but not that version would leave it unsettled (docs/dialects/compatibility-notes/diagrams.md).
    // A family which ends before the version is a picture which later books dropped, as the
    // VALUE OF LABEL clause of the chapter for RM/COBOL version 2.0 (HRLHLHDRMF03IMG, 2.1 to
    // 2.2U2): it is one of the lists of older versions, not of the newest.
    let position = |v: &str| book.versions.iter().position(|x| x.0 == v).unwrap();
    for v in book.settled {
        let at = position(v);
        let (mut drawn, mut later, mut ended) = (0, 0, 0);
        for (id, family) in &families {
            let named: Vec<usize> = family.iter().flat_map(|s| s.versions.iter().chain(s.images.iter().map(|i| &i.0))).map(|x| position(x)).collect();
            if named.contains(&at) {
                drawn += 1;
            } else if named.iter().all(|&x| x > at) {
                later += 1;
            } else if named.iter().all(|&x| x < at) {
                ended += 1;
                if !lists.iter().any(|(name, rows)| book.older.contains(&name.as_str()) && rows.iter().any(|r| r.0 == **id)) {
                    failures.push(format!("{id}: ends before {v}: list it in a list of older versions ({:?})", book.older));
                }
            } else {
                failures.push(format!("{id}: names a version before {v} but not {v}: name {v} where its page draws the picture, or give the version a spec of its own"));
            }
        }
        let ended = if ended > 0 { format!(", {ended} ended before") } else { String::new() };
        println!("{} {v}: {drawn} of {} families drawn, the other {later} later (`before:`){ended}", book.title, families.len());
    }
    // The diagrams which the first version of the book does not have: by `before`, the levels
    // before them report their syntax or take it.
    let first = book.versions[0].0;
    let later: Vec<&str> = families
        .iter()
        .filter(|(_, f)| !f.iter().any(|s| s.versions.iter().chain(s.images.iter().map(|i| &i.0)).any(|v| v == first)))
        .map(|(id, _)| *id)
        .collect();
    let open: Vec<&str> = later.iter().copied().filter(|id| families[id].iter().all(|s| s.before.is_none())).collect();
    println!("diagrams of {} which {first} does not have, by level: {}/{}", book.title, later.len() - open.len(), later.len());
    if book.by_level {
        failures.extend(open.iter().map(|id| format!("{id}: not in {first}, and no spec of it says `before:`")));
    }
    // The coverage of each version by the grammar: how much of the syntax of its diagrams its level
    // takes. Complete where no sentence is a gap and no image of the version is missing.
    for (v, c) in &mut coverage {
        let level = book.versions.iter().find(|x| x.0 == *v).unwrap().1;
        c.missing = lists
            .iter()
            .flat_map(|(_, rows)| rows)
            .filter(|r| r.1 == "missing" && r.3.split(' ').any(|x| x == *v) && !NOT_IMAGES.iter().any(|n| r.0.starts_with(n)))
            .count();
        let complete = if c.gaps == 0 && c.missing == 0 { "complete" } else { "not complete" };
        println!(
            "coverage of {} {v} ({level}): {}/{} diagrams without a gap; {}/{} sentences taken ({:.1}%), {} not taken by a sourced exception, {} not taken (gaps); {} images missing; {complete}",
            book.title,
            c.diagrams - c.with_gap,
            c.diagrams,
            c.sentences - c.exceptions - c.gaps,
            c.sentences,
            (c.sentences - c.exceptions - c.gaps) as f64 * 100.0 / c.sentences.max(1) as f64,
            c.exceptions,
            c.gaps,
            c.missing,
        );
    }
    // The strict mode of each level: how much of what it must report it reports. Complete where no
    // check is a gap. Only for books whose strict mode goes by level, where the `known:` lines of
    // `flagged` say which are exceptions.
    for (level, s) in strict.iter().filter(|_| book.by_level) {
        let versions: Vec<&str> = book.versions.iter().filter(|(_, l)| l == level).map(|x| x.0).collect();
        println!(
            "strict mode of {} {level} ({}): {}/{} checks reported ({:.1}%), {} not reported by a sourced exception, {} not reported (gaps); {}",
            book.title,
            versions.join(", "),
            s.checks - s.exceptions - s.gaps,
            s.checks,
            (s.checks - s.exceptions - s.gaps) as f64 * 100.0 / s.checks.max(1) as f64,
            s.exceptions,
            s.gaps,
            if s.gaps == 0 { "complete" } else { "not complete" },
        );
    }
    if !book.strict.is_empty() && strict != book.strict {
        failures.push(format!(
            "the strict mode of {} is now {strict:#?}, not that which note 4 of docs/dialects/compatibility/README.md gives: change the note and the Strict mode marks there (en, zh, ja) and the pinned numbers",
            book.title
        ));
    }
    if !book.coverage.is_empty() && coverage != book.coverage {
        failures.push(format!(
            "the coverage of {} is now {coverage:#?}, not that which note 7 of docs/dialects/compatibility/README.md gives: change the note and its marks there (en, zh, ja) and the pinned numbers",
            book.title
        ));
    }
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn sentences_cover_each_part() {
    let spec = |d: &str| {
        let t = lex(d, "t");
        let mut at = 0;
        alternatives(&t, &mut at, "t")
    };
    let texts = |d: &str| sentences(&spec(d), "t").iter().map(Sentence::text).collect::<Vec<_>>();
    assert_eq!(texts("[ IS ] EXTERNAL [ { <ISO2002 MF: AS> | <MF: BY> } literal-1 ]"), [
        "EXTERNAL",
        "IS EXTERNAL",
        "EXTERNAL AS \"LIT1\"",
        "EXTERNAL BY \"LIT1\"",
    ]);
    assert_eq!(texts("A { B | C } ..."), ["A B", "A C", "A B C"]);
    assert_eq!(texts("{| A | B |}"), ["A", "B", "A B", "B A"]);
    let boxes = sentences(&spec("A [ <OSVS VSC2: B> ]"), "t");
    assert_eq!(boxes[1].boxes, [vec!["OSVS".to_string(), "VSC2".to_string()]]);
    // The same words in two boxes: each way is kept.
    let both = sentences(&spec("A { <MF: B> | <ANS85: B> }"), "t");
    assert_eq!(both.len(), 1);
    assert_eq!(both[0].ways(), [vec![vec!["MF".to_string()]], vec![vec!["ANS85".to_string()]]]);
    let d = spec("A [ B ] C ...");
    for (words, made) in [("A C", true), ("A B C C", true), ("A B", false), ("C", false)] {
        let s = Sentence { words: words.split(' ').map(String::from).collect(), boxes: vec![], or: vec![] };
        assert_eq!(makes(&d, &s, "t"), made, "{words}");
    }
}


// ---------------------------------------------------------------------------------------------
// The overview of the diagrams in docs (docs/dialects/syntax-diagrams.md, and its Chinese and Japanese
// copies), made from the lists and the specs. `COBALTITE_WRITE_OVERVIEW=1` writes the three
// files; without it the test fails when they are not what the lists and specs give.

/// The books in the order of the overview.
const OVERVIEW_BOOKS: &[&Book] = &[&MICRO_FOCUS, &MICRO_FOCUS_12, &IBM, &FUJITSU, &RM_COBOL, &HITACHI, &ACUCOBOL, &OPEN_ESQL];

/// A spec file as the overview shows it.
struct OverviewSpec {
    file: String,
    family: String,
    versions: String,
    images: Vec<String>,
    known: usize,
    before: Option<String>,
    no_flag: bool,
}

/// A row of a list: the image, its page, its title, its kind.
struct OverviewRow {
    id: String,
    page: String,
    title: String,
    kind: String,
}

fn overview_specs(book: &Book) -> Vec<OverviewSpec> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/diagrams").join(book.dir);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "ebnf")).collect();
    files.sort();
    files
        .iter()
        .map(|f| {
            let text = std::fs::read_to_string(f).unwrap().replace("\r\n", "\n");
            let head = text.split("\n---").next().unwrap_or_default();
            let field = |k: &'static str| head.lines().filter_map(move |l| l.strip_prefix(k).map(|v| v.trim().to_string())).collect::<Vec<_>>().into_iter();
            let file = f.file_name().unwrap().to_string_lossy().to_string();
            let stem = f.file_stem().unwrap().to_string_lossy().to_string();
            OverviewSpec {
                family: stem.split('@').next().unwrap().to_string(),
                versions: field("versions:").next().unwrap_or_default(),
                images: field("image:").filter_map(|i| i.split('|').nth(1).map(|s| s.trim().to_string())).collect(),
                known: field("known:").count(),
                before: field("before:").next().map(|b| b.split('|').next().unwrap().trim().to_string()),
                no_flag: field("flag:").next().is_some(),
                file,
            }
        })
        .collect()
}

fn overview_lists(book: &Book) -> Vec<(String, String, Vec<OverviewRow>)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/diagrams").join(book.lists);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "tsv")).collect();
    files.sort();
    files
        .iter()
        .map(|f| {
            let text = std::fs::read_to_string(f).unwrap().replace("\r\n", "\n");
            let heading = text.lines().next().unwrap_or_default().trim_start_matches('#').trim().to_string();
            let rows = text
                .lines()
                .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
                .map(|l| {
                    let c: Vec<&str> = l.split('\t').collect();
                    let col = |i: usize| c.get(i).map_or(String::new(), |s| s.trim().to_string());
                    OverviewRow { id: col(0), page: col(1), title: col(2), kind: if c.len() > 3 { col(3) } else { "syntax".into() } }
                })
                .collect();
            (f.file_stem().unwrap().to_string_lossy().to_string(), heading, rows)
        })
        .collect()
}

/// The language of a copy of the overview.
#[derive(Clone, Copy, PartialEq)]
enum Lang {
    En,
    Zh,
    Ja,
}

impl Lang {
    fn file(self) -> &'static str {
        match self {
            Lang::En => "docs/dialects/syntax-diagrams.md",
            Lang::Zh => "docs/zh/dialects/syntax-diagrams.md",
            Lang::Ja => "docs/ja/dialects/syntax-diagrams.md",
        }
    }
    /// The folder of the pages of the dialects.
    fn dir(self) -> &'static str {
        match self {
            Lang::En => "docs/dialects/syntax-diagrams",
            Lang::Zh => "docs/zh/dialects/syntax-diagrams",
            Lang::Ja => "docs/ja/dialects/syntax-diagrams",
        }
    }
    /// From a page of a dialect to the root of the repository.
    fn up(self) -> &'static str {
        if self == Lang::En { "../../../" } else { "../../../../" }
    }
    fn t(self, en: &'static str, zh: &'static str, ja: &'static str) -> &'static str {
        match self {
            Lang::En => en,
            Lang::Zh => zh,
            Lang::Ja => ja,
        }
    }
}

/// Words of the titles of the Japanese manuals, longest first, with English and Chinese names:
/// the overview shows the title as it is, and next to it in en and zh what these words give.
const TITLE_WORDS: &[(&str, &str, &str)] = &[
    ("ファイル記述項の全体的な骨組み", "file description entry, the whole skeleton", "文件描述项的整体框架"),
    ("ファイル記述項の骨組み", "file description entry skeleton", "文件描述项框架"),
    ("データ記述項の骨組み", "data description entry skeleton", "数据描述项框架"),
    ("ファイル管理記述項", "file control entry", "文件控制项"),
    ("入出力管理記述項", "I-O control entry", "输入输出控制项"),
    ("報告集団記述項", "report group description entry", "报告组描述项"),
    ("データ記述項", "data description entry", "数据描述项"),
    ("ファイル記述項", "file description entry", "文件描述项"),
    ("通信記述項", "communication description entry", "通信描述项"),
    ("画面記述項", "screen description entry", "屏幕描述项"),
    ("手続き部の見出し", "procedure division header", "过程部首部"),
    ("手続き部の概要", "procedure division, overview", "过程部概要"),
    ("リポジトリ段落", "REPOSITORY paragraph", "REPOSITORY 段落"),
    ("プログラム名段落", "PROGRAM-ID paragraph", "PROGRAM-ID 段落"),
    ("特殊名段落", "SPECIAL-NAMES paragraph", "SPECIAL-NAMES 段落"),
    ("関数名段落", "FUNCTION-ID paragraph", "FUNCTION-ID 段落"),
    ("メソッド名段落", "METHOD-ID paragraph", "METHOD-ID 段落"),
    ("ファイル管理段落", "FILE-CONTROL paragraph", "FILE-CONTROL 段落"),
    ("入出力管理段落", "I-O-CONTROL paragraph", "I-O-CONTROL 段落"),
    ("翻訳用計算機段落", "SOURCE-COMPUTER paragraph", "SOURCE-COMPUTER 段落"),
    ("翻訳日付段落", "DATE-COMPILED paragraph", "DATE-COMPILED 段落"),
    ("比較条件", "relation condition", "关系条件"),
    ("字類条件", "class condition", "类别条件"),
    ("手続き部", "procedure division", "过程部"),
    ("データ部", "data division", "数据部"),
    ("見出し部", "identification division", "标识部"),
    ("環境部", "environment division", "环境部"),
    ("翻訳群", "compilation group", "编译组"),
    ("画面節", "screen section", "屏幕节"),
    ("一般形式", "general format", "一般格式"),
    ("一般規則", "general rules", "一般规则"),
    ("書き方", "format", "格式"),
    ("一意名", "identifier", "标识符"),
    ("修飾", "qualification", "限定"),
    ("特殊レジスタ", "special register", "特殊寄存器"),
    ("型指定子", "type specifier", "类型说明符"),
    ("レベル番号", "level number", "层号"),
    ("コレクション文", "collection statement", "集合语句"),
    ("文字列検査", "string check", "字符串检查"),
    ("概要", "overview", "概要"),
    ("指定", "phrase", "短语"),
    ("関数", "function", "函数"),
    ("定数", "literal", "字面量"),
    ("文", "statement", "语句"),
    ("句", "clause", "子句"),
    ("節", "section", "节"),
    ("段落", "paragraph", "段落"),
    ("条件", "condition", "条件"),
    ("式", "expression", "表达式"),
    ("付録", "appendix", "附录"),
];

/// Whether the text has a CJK character or kana.
fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| ('\u{3040}'..='\u{30ff}').contains(&c) || ('\u{4e00}'..='\u{9fff}').contains(&c))
}

/// The title with the words of TITLE_WORDS in the language next to it, if it is Japanese.
fn overview_title(title: &str, lang: Lang) -> String {
    let title = title.replace('|', "\\|");
    if lang == Lang::Ja || !has_cjk(&title) {
        return title;
    }
    // One pass, the longest word at each place, so that what a word gives is not replaced again.
    let mut named = String::new();
    let mut rest = title.as_str();
    while let Some(c) = rest.chars().next() {
        match TITLE_WORDS.iter().filter(|w| rest.starts_with(w.0)).max_by_key(|w| w.0.len()) {
            Some((ja, en, zh)) => {
                named.push_str(&if lang == Lang::En { format!(" {en} ") } else { zh.to_string() });
                rest = &rest[ja.len()..];
            }
            None => {
                named.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    let mut named = named.split_whitespace().collect::<Vec<_>>().join(" ");
    for (a, b) in [("( ", "("), (" )", ")"), (" ,", ","), ("（ ", "（"), (" ）", "）")] {
        named = named.replace(a, b);
    }
    if named == title {
        title
    } else if lang == Lang::Zh {
        format!("{title}（{named}）")
    } else {
        format!("{title} ({named})")
    }
}

/// The strict-mode cell of a row: what the test checks of the diagram.
fn overview_check(row: &OverviewRow, specs: &[&OverviewSpec], lang: Lang) -> String {
    if row.kind != "syntax" {
        let kind = match row.kind.as_str() {
            "not-syntax" => lang.t("not syntax", "不是语法", "構文ではない"),
            "run-time" => lang.t("checked at run time", "在运行时检查", "実行時に確認"),
            "missing" => lang.t("image not to be had", "没有图", "画像が手に入らない"),
            "no-rule" => lang.t("no rule of the grammar (inside a word)", "不是语法规则（词内）", "文法の規則ではない（語の中）"),
            _ => return row.kind.clone(),
        };
        if row.kind == "run-time" && !specs.is_empty() {
            return format!("✔ {kind}");
        }
        return format!("– {kind}");
    }
    if specs.is_empty() {
        return format!("✘ {}", lang.t("not transcribed", "未转写", "未転記"));
    }
    let mut notes = Vec::new();
    let known: usize = specs.iter().map(|s| s.known).sum();
    if known > 0 {
        notes.push(format!("{} {known}", lang.t("known:", "known:", "known:")));
    }
    if let Some(b) = specs.iter().find_map(|s| s.before.clone()) {
        notes.push(format!("before: {b}"));
    }
    if specs.iter().any(|s| s.no_flag) {
        notes.push(lang.t("FLAG not checked", "不检查 FLAG", "FLAG は確認しない").to_string());
    }
    if notes.is_empty() {
        "✔".into()
    } else {
        format!("✔ ({})", notes.join(", "))
    }
}

/// The overview in a language: the page with the dialects (`Lang::file`), and a page for each
/// dialect in `Lang::dir`. Each as its path from the root of the repository and its text.
fn overview(lang: Lang) -> Vec<(String, String)> {
    let t = |en, zh, ja| lang.t(en, zh, ja);
    let made_by = |specs: &[OverviewSpec], id: &str| specs.iter().any(|s| s.family == id || s.images.iter().any(|i| i == id));
    let counted = |r: &OverviewRow| r.kind != "not-syntax" && r.kind != "missing";
    let regenerate = "`COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`";
    let mut pages = Vec::new();
    // The page with the dialects.
    let mut main = String::new();
    main.push_str(&format!("{}\n\n", t("# Syntax diagrams", "# 语法图", "# 構文図")));
    main.push_str(&match lang {
        Lang::En => "Each syntax diagram of the Language References here is transcribed once into a specification, from which the tests make sentences: each level of the versions which have the diagram must take them, and the other levels and `FLAG` must report what they do not have.\n\n".to_string(),
        Lang::Zh => "这里各语言参考的每张语法图都转写成一个规格，测试据此造句：拥有该图的各版本的级别都必须接受这些句子，其他级别和 `FLAG` 必须报告它们没有的语法。\n\n".to_string(),
        Lang::Ja => "ここにある言語リファレンスの構文図は、それぞれ一つの仕様に書き写してあり、テストはそこから文を作ります。その図を持つ版の各レベルはそれを受け付け、ほかのレベルと `FLAG` は持たない構文を報告しなければなりません。\n\n".to_string(),
    });
    // The Related line every doc opens with (checked by cobaltite-rules --test docs_contents).
    main.push_str(t(
        "Related: [compatibility](compatibility/README.md) · [compatibility-notes](compatibility-notes/README.md) · [dialect-versions](dialect-versions.md) · [all docs](../README.md)\n\n",
        "相关：[compatibility](compatibility/README.md) · [compatibility-notes](compatibility-notes/README.md) · [dialect-versions](dialect-versions.md) · [文档目录](../README.md#文档目录)\n\n",
        "関連：[compatibility](compatibility/README.md) · [compatibility-notes](compatibility-notes/README.md) · [dialect-versions](dialect-versions.md) · [文書の目次](../README.md#文書の目次)\n\n",
    ));
    main.push_str(&format!(
        "| {} | {} | {} | {} |\n| --- | --- | --- | --- |\n",
        t("Dialect", "方言", "方言"),
        t("Versions", "版本", "版"),
        t("Transcribed (newest version)", "已转写（最新版本）", "転記済み（最新版）"),
        t("Specifications", "规格", "仕様")
    ));
    let mut dialect_pages = Vec::new();
    for book in OVERVIEW_BOOKS {
        let specs = overview_specs(book);
        let lists = overview_lists(book);
        let newest: Vec<&OverviewRow> = lists.iter().filter(|(n, _, _)| !book.older.contains(&n.as_str())).flat_map(|(_, _, r)| r.iter()).filter(|r| counted(r)).collect();
        let (done, all) = (newest.iter().filter(|r| made_by(&specs, &r.id)).count(), newest.len());
        let versions = book.versions.iter().map(|v| v.0).collect::<Vec<_>>().join(", ");
        let dir = lang.dir().rsplit('/').next().unwrap();
        main.push_str(&format!("| [{}]({dir}/{}.md) | {versions} | {done}/{all} | {} |\n", book.title, book.dir, specs.len()));
        // The page of the dialect.
        let mut out = String::new();
        out.push_str(&format!("# {}: {}\n\n", t("Syntax diagrams", "语法图", "構文図"), book.title));
        out.push_str(&match lang {
            Lang::En => format!("{done} of {all} diagrams of the newest version are transcribed, in {} specifications (`crates/cobaltite-parser/tests/diagrams/{}/`). Versions: {versions}.\n\n", specs.len(), book.dir),
            Lang::Zh => format!("最新版本的 {all} 个语法图中已转写 {done} 个，共 {} 个规格（`crates/cobaltite-parser/tests/diagrams/{}/`）。版本：{versions}。\n\n", specs.len(), book.dir),
            Lang::Ja => format!("最新版の構文図 {all} 個のうち {done} 個を転記済みで、仕様は {} 個です（`crates/cobaltite-parser/tests/diagrams/{}/`）。版：{versions}。\n\n", specs.len(), book.dir),
        });
        out.push_str(&format!(
            "{}\n\n",
            t(
                "The column \"Strict mode\": ✔ checked by the test; `known:` the number of sentences which the grammar does otherwise on purpose, each with its reason in the spec; `before:` what the levels before the first version of the diagram do with its syntax; ✘ not transcribed; – no syntax to check. The versions are those of each specification file.",
                "“严格模式”一列：✔ 由测试检查；`known:` 语法有意另作处理的句子数，原因都写在规格中；`before:` 该图第一个版本之前的级别如何对待其语法；✘ 未转写；– 没有要检查的语法。版本是各规格文件的版本。",
                "「厳格モード」の列：✔ テストで確認。`known:` 文法がわざと別に扱う文の数（理由はそれぞれ仕様にあります）。`before:` 図の最初の版より前のレベルがその構文をどう扱うか。✘ 未転記。– 確かめる構文がない。版は仕様ファイルごとの版です。"
            )
        ));
        out.push_str(&format!("{}\n\n", t("Parts:", "各部分：", "部：")));
        for (name, heading, rows) in &lists {
            let wanted: Vec<&OverviewRow> = rows.iter().filter(|r| counted(r)).collect();
            let made = wanted.iter().filter(|r| made_by(&specs, &r.id)).count();
            out.push_str(&format!("- `{name}`: {} ({made}/{})\n", heading.replace('|', "\\|"), wanted.len()));
        }
        out.push('\n');
        for (name, heading, rows) in &lists {
            let family = |id: &str| specs.iter().filter(|s| s.family == id || s.images.iter().any(|i| i == id)).collect::<Vec<_>>();
            let wanted: Vec<&OverviewRow> = rows.iter().filter(|r| counted(r)).collect();
            let made = wanted.iter().filter(|r| !family(&r.id).is_empty()).count();
            let older = if book.older.contains(&name.as_str()) { t(" (older versions only)", "（只有旧版本）", "（古い版だけ）") } else { "" };
            out.push_str(&format!("## `{name}`{older}\n\n{}\n\n", heading.replace('|', "\\|")));
            out.push_str(&match lang {
                Lang::En => format!("{made} of {} transcribed.\n\n", wanted.len()),
                Lang::Zh => format!("{} 个中已转写 {made} 个。\n\n", wanted.len()),
                Lang::Ja => format!("{} 個のうち {made} 個を転記済み。\n\n", wanted.len()),
            });
            out.push_str(&format!(
                "| {} | {} | {} | {} |\n| --- | --- | --- | --- |\n",
                t("Diagram", "语法图", "構文図"),
                t("Page", "页", "ページ"),
                t("Specification and versions", "规格和版本", "仕様と版"),
                t("Strict mode", "严格模式", "厳格モード")
            ));
            for row in rows {
                let specs_of = family(&row.id);
                let links = specs_of
                    .iter()
                    .map(|s| {
                        let label = s.file.strip_prefix(&s.family).filter(|r| r.starts_with('@')).map_or("spec".to_string(), |r| r.trim_end_matches(".ebnf").to_string());
                        format!("[{label}]({}crates/cobaltite-parser/tests/diagrams/{}/{}) {}", lang.up(), book.dir, s.file, s.versions)
                    })
                    .collect::<Vec<_>>()
                    .join("<br>");
                out.push_str(&format!(
                    "| {} `{}` | {} | {} | {} |\n",
                    overview_title(&row.title, lang),
                    row.id,
                    row.page.replace('|', "\\|"),
                    if links.is_empty() { "–".into() } else { links },
                    overview_check(row, &specs_of, lang)
                ));
            }
            out.push('\n');
        }
        out.push_str(&format!("{} {regenerate}.\n", t("Made by the test `syntax_diagram_overview_is_current` of `crates/cobaltite-parser/tests/diagrams.rs`; do not edit it by hand:", "由 `crates/cobaltite-parser/tests/diagrams.rs` 的测试 `syntax_diagram_overview_is_current` 生成，请勿手工编辑：", "`crates/cobaltite-parser/tests/diagrams.rs` のテスト `syntax_diagram_overview_is_current` が作ります。手で編集しないでください：")));
        dialect_pages.push((format!("{}/{}.md", lang.dir(), book.dir), out));
    }
    main.push('\n');
    main.push_str(&match lang {
        Lang::En => "Transcribed counts the diagrams of the newest version which have a specification, of all which are syntax; the pages of the dialects add the older versions. The format of the specifications is in the [README of the diagrams](../../crates/cobaltite-parser/tests/diagrams/README.md); what strict mode does with them, in [compatibility-notes.md](compatibility-notes/strict-mode.md#note-4).\n\n".to_string(),
        Lang::Zh => "“已转写”是最新版本中有规格的语法图数，占全部语法图的比例；各方言的页面还列出旧版本。规格的格式见[语法图的 README](../../../crates/cobaltite-parser/tests/diagrams/README.md)；严格模式如何使用它们，见 [compatibility-notes.md](compatibility-notes/strict-mode.md#note-4)。\n\n".to_string(),
        Lang::Ja => "「転記済み」は、構文である最新版の図のうち仕様を持つものの数です。各方言のページには古い版もあります。仕様の形式は[構文図の README](../../../crates/cobaltite-parser/tests/diagrams/README.md)に、厳格モードでの使い方は [compatibility-notes.md](compatibility-notes/strict-mode.md#note-4) にあります。\n\n".to_string(),
    });
    main.push_str(&format!("{} {regenerate}.\n", t("Made by the test `syntax_diagram_overview_is_current` of `crates/cobaltite-parser/tests/diagrams.rs`; do not edit it by hand:", "由 `crates/cobaltite-parser/tests/diagrams.rs` 的测试 `syntax_diagram_overview_is_current` 生成，请勿手工编辑：", "`crates/cobaltite-parser/tests/diagrams.rs` のテスト `syntax_diagram_overview_is_current` が作ります。手で編集しないでください：")));
    pages.push((lang.file().to_string(), main));
    pages.extend(dialect_pages);
    pages
}

#[test]
fn syntax_diagram_overview_is_current() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let write = std::env::var("COBALTITE_WRITE_OVERVIEW").is_ok_and(|v| v == "1");
    let mut stale = Vec::new();
    for lang in [Lang::En, Lang::Zh, Lang::Ja] {
        for (file, text) in overview(lang) {
            let path = root.join(&file);
            if write {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, &text).unwrap();
            } else if std::fs::read_to_string(&path).map(|t| t.replace("\r\n", "\n")).ok().as_deref() != Some(text.as_str()) {
                stale.push(file);
            }
        }
    }
    assert!(
        stale.is_empty(),
        "{} are not what the lists and specs give: COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview",
        stale.join(", ")
    );
}
