//! Constructs of the various dialects which the grammar has to know, i.e. none
//! of their text may end up in `unknown` nodes or be skipped otherwise.
//!
//! The lists in `understood/` have one construct per line, `<kind>|<text>`:
//!
//! - `D` an entry of the working-storage section;
//! - `P` a statement;
//! - `S` a clause of the special-names paragraph;
//! - `F` an entry of the file-control paragraph;
//! - `X` a whole source, with `~` for the end of a line.

use koopa_parser::{CobolParser, Dialect, ParserConfig, SourceFormat};
use koopa_semantics::not_understood;

const HEADER: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\n";

fn source_for(line: &str) -> String {
    let (kind, text) = line.split_once('|').expect("<kind>|<text>");
    let text = text.trim();
    match kind {
        "D" => format!("{HEADER}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{text}\nPROCEDURE DIVISION.\n  STOP RUN.\n"),
        // The statements around it show that it neither stops too early nor too late.
        "P" => format!("{HEADER}PROCEDURE DIVISION.\nM.\n  DISPLAY \"a\"\n  {text}\n  DISPLAY \"b\".\nN.\n  STOP RUN.\n"),
        "S" => format!(
            "{HEADER}ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n  {text}.\nPROCEDURE DIVISION.\n  STOP RUN.\n"
        ),
        "F" => format!(
            "{HEADER}ENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n  {text}\nPROCEDURE DIVISION.\n  STOP RUN.\n"
        ),
        "X" => text.replace('~', "\n") + "\n",
        _ => panic!("unknown kind {kind}"),
    }
}

/// What is wrong with the source, if anything.
fn problem(parser: &CobolParser, source: &str) -> Option<String> {
    let results = parser.parse_string(source);
    if !results.valid {
        return Some(format!("does not parse: {:?}", results.errors));
    }
    let skipped: Vec<_> = not_understood(&results.tree.unwrap()).iter().map(|n| n.text()).collect();
    if !skipped.is_empty() {
        return Some(format!("skipped: {skipped:?}"));
    }
    // There are some of these in strict mode only.
    let objections: Vec<String> = results.warnings.iter().map(|w| w.to_string()).collect();
    (!objections.is_empty()).then(|| format!("objections: {objections:?}"))
}

fn check(list: &str) {
    check_for(list, None);
}

/// With a dialect, it has to have everything on the list, too.
fn check_for(list: &str, dialect: Option<&str>) {
    let strict = dialect.map(|d| Dialect::from_name(d).unwrap());
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, strict, ..Default::default() }).unwrap();
    let problems: Vec<String> = list
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| problem(&parser, &source_for(l)).map(|p| format!("{l}\n    {p}")))
        .collect();
    assert!(problems.is_empty(), "{} not understood:\n{}", problems.len(), problems.join("\n"));
}

#[test]
fn ibm_and_iso() {
    check(include_str!("understood/ibm_iso.txt"));
}

#[test]
fn gnucobol() {
    check(include_str!("understood/gnucobol.txt"));
}

#[test]
fn micro_focus_and_managed() {
    check(include_str!("understood/microfocus.txt"));
}

#[test]
fn fujitsu() {
    check_for(include_str!("understood/fujitsu.txt"), Some("FUJITSU"));
}

#[test]
fn hitachi() {
    check_for(include_str!("understood/hitachi.txt"), Some("HITACHI"));
}

#[test]
fn hp_nonstop() {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::TANDEM, ..Default::default() }).unwrap();
    assert_eq!(problem(&parser, include_str!("understood/nonstop.cob")), None);
}

#[test]
fn fixed_format() {
    let parser = CobolParser::new(ParserConfig::default()).unwrap();
    // A listing directive in a comment entry, and a directive in column 7.
    let source = "
       ID DIVISION.
       PROGRAM-ID. A.
       AUTHOR. SOMEBODY, SOMEWHERE
           SKIP1
           This program is an exit (5648-062).
       INSTALLATION. HERE.
       PROCEDURE DIVISION.
      >> IF X DEFINED
           SOME NONSENSE
      >> END-IF
           STOP RUN.
";
    assert_eq!(problem(&parser, source), None);
}

/// Columns count from the tab stops, wherever the format of the source matters.
#[test]
fn tabs() {
    let tabs = |tab_length| CobolParser::new(ParserConfig { tab_length, ..Default::default() }).unwrap();
    let header = "\tID DIVISION.\n\tPROGRAM-ID. A.\n";
    let procedure = "\tPROCEDURE DIVISION.\n";
    let sources = [
        // Directives, also with something in the identification area.
        format!("{header}{procedure}\t>>IF X DEFINED\n\tNO SENSE.\n\t>>END-IF\n\tSTOP RUN.\n"),
        format!("{header}{procedure}\t>>IF X DEFINED\t\t\t\t\t\t\tJUNK\n\tNO SENSE.\n\t>>END-IF\n\tSTOP RUN.\n"),
        format!("{header}{procedure}\t>>SOURCE FORMAT FREE\nSTOP RUN.\n"),
        format!("{header}{procedure}\tEJECT\n\tSTOP RUN.\n"),
        // DATA in area B does not end the comment entry.
        format!("{header}\tAUTHOR. ME\n\t\tDATA OF THE AUTHOR.\n{procedure}\tSTOP RUN.\n"),
        format!("{header}\tAUTHOR. ME\n\tDATE-WRITTEN. NOW.\n{procedure}\tSTOP RUN.\n"),
        // Ends at column 72.
        format!("{header}{procedure}\tDISPLAY\t\t\t\t\t\t\t\"a\"\tJUNK\n\t.\n").replace("\"a\"", "A"),
    ];
    for source in &sources {
        assert_eq!(problem(&tabs(8), source), None, "{source}");
    }
    // With tabs of 4 columns it takes two to get past the indicator.
    let narrow = format!("{header}{procedure}\t>>IF X DEFINED\n\tNO SENSE.\n\t>>END-IF\n\tSTOP RUN.\n").replace('\t', "\t\t");
    assert_eq!(problem(&tabs(4), &narrow), None);
    assert!(problem(&tabs(4), &sources[0]).is_some());
}

/// The checks above are worth nothing if skipped text goes unnoticed.
#[test]
fn skipped_text_is_noticed() {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    assert!(problem(&parser, &source_for("P|CALL \"a\" NO SUCH PHRASE")).is_some());
}
