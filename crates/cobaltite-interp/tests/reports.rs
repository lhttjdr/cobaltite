//! Reports. What is printed for GnuCOBOL is what cobc 3.2 prints with its default
//! configuration, unless told otherwise. For IBM it goes by the rules of COBOL 85.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Rules};

fn lowered(source: &str, dialect: Dialect) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(dialect);
    let options = cobaltite_semantics::Options { rules: rules.clone(), ..cobaltite_semantics::Options::of(dialect) };
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// A report R for the file F. `@XX` is for items which show this text, the line and
/// the page by the counters, and the controls.
struct Report<'a> {
    description: &'a str,
    groups: &'a str,
    declaratives: &'a str,
    procedure: &'a str,
}

impl Report<'_> {
    fn source(&self, file: &str) -> String {
        let mut groups = String::new();
        for (i, part) in self.groups.split('@').enumerate() {
            let (name, rest) = part.split_at(if i == 0 { 0 } else { 2 });
            if i > 0 {
                groups += &format!(
                    "\n03 COLUMN 1 PIC XX VALUE '{name}'.\n03 COLUMN 4 PIC 99 SOURCE LINE-COUNTER.\n\
                     03 COLUMN 7 PIC 9 SOURCE PAGE-COUNTER.\n03 COLUMN 9 PIC X SOURCE K1.\n03 COLUMN 10 PIC X SOURCE K2.\n"
                );
            }
            groups += rest;
        }
        let declaratives = match self.declaratives {
            "" => String::new(),
            d => format!("DECLARATIVES.\n{d}\nEND DECLARATIVES."),
        };
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F ASSIGN TO '{file}'.\nDATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R.\nWORKING-STORAGE SECTION.\n\
             01 K1 PIC X VALUE '1'.\n01 K2 PIC X VALUE '1'.\n01 N PIC S99V9 VALUE 1.5.\n01 L PIC 99.\n\
             REPORT SECTION.\nRD R {}.\n{groups}\nPROCEDURE DIVISION.\n{declaratives}\nM SECTION.\nM1.\n\
             OPEN OUTPUT F. INITIATE R.\n{}\nTERMINATE R. MOVE LINE-COUNTER TO L. DISPLAY L. CLOSE F. STOP RUN.\nG. GENERATE D.\n",
            self.description, self.procedure
        )
    }

    /// What it displays, what is wrong, and what it prints: `/` ends a line, and `^`
    /// is a form feed.
    #[track_caller]
    fn check(&self, dialect: Dialect, shown: &str, printed: &str) {
        let name = format!("cobaltite-reports-{}-{:?}", std::process::id(), std::thread::current().id());
        let file = std::env::temp_dir().join(name.replace(['(', ')'], ""));
        let text = self.source(&file.display().to_string());
        let mut out = Vec::new();
        let programs = lowered(&text, dialect).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
        let result = run(&programs, &mut out, &mut Vec::new());
        let mut display = String::from_utf8(out).unwrap().replace('\n', " ");
        match result {
            Err(Failure::Program { text, .. }) => display += &text,
            Err(other) => panic!("{other}"),
            Ok(_) => {}
        }
        let bytes = std::fs::read(&file).unwrap_or_default();
        let _ = std::fs::remove_file(&file);
        let print = String::from_utf8(bytes).unwrap().replace('\n', "/").replace('\x0C', "^");
        assert_eq!((display.trim_end(), print.as_str()), (shown, printed), "{dialect:?}\n{text}");
    }

    #[track_caller]
    fn check_both(&self, gnucobol: (&str, &str), ibm: (&str, &str)) {
        self.check(Dialect::GnuCobol, gnucobol.0, gnucobol.1);
        self.check(Dialect::Ibm, ibm.0, ibm.1);
    }

    #[track_caller]
    fn refused(&self, dialect: Dialect, expected: &str) {
        let errors = lowered(&self.source("f"), dialect).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{dialect:?} {errors:?}");
    }
}

fn report<'a>(description: &'a str, groups: &'a str, procedure: &'a str) -> Report<'a> {
    Report { description, groups, declaratives: "", procedure }
}

const PAGE: &str = "PAGE 10 HEADING 1 FIRST DETAIL 3 LAST DETAIL 7 FOOTING 8";
const DETAIL: &str = "01 D TYPE DE LINE PLUS 1.@D ";

fn controls(page: &str) -> String {
    format!("CONTROLS FINAL K1 K2 {page}")
}

/// Totals, each of those of the one before it.
const TOTALS: &str = "01 TYPE CF K2 LINE PLUS 1.@C2 03 S2 COLUMN 13 PIC -9.9 SUM N.\n\
                      01 TYPE CF K1 LINE PLUS 1.@C1 03 S1 COLUMN 13 PIC -9.9 SUM S2.\n\
                      01 TYPE CF FINAL LINE PLUS 1.@CF 03 COLUMN 13 PIC -9.9 SUM S1.\n";
const CHANGES: &str = "PERFORM G 2 TIMES. MOVE '2' TO K2. PERFORM G. MOVE '2' TO K1. PERFORM G.";

#[test]
fn pages() {
    let groups = format!("01 TYPE PH LINE 1.@PH{DETAIL}01 TYPE PF LINE 10.@PF");
    report(PAGE, &groups, "PERFORM G 7 TIMES.").check_both(
        ("01", "PH 01 1 11//D  03 1 11/D  04 1 11/D  05 1 11/D  06 1 11/D  07 1 11///PF 10 1 11/\
                PH 01 2 11//D  03 2 11/D  04 2 11///////PF 10 2 11/"),
        ("10", "PH 01 1 11//D  03 1 11/D  04 1 11/D  05 1 11/D  06 1 11/D  07 1 11///PF 10 1 11^\
                PH 01 2 11//D  03 2 11/D  04 2 11//////PF 10 2 11/"),
    );
    let groups = format!(
        "01 TYPE RH LINE 1.@RH01 TYPE PH LINE 2.@PH{DETAIL}01 TYPE PF LINE 9.@PF01 TYPE RF LINE 10.@RF"
    );
    report(PAGE, &groups, "PERFORM G 6 TIMES.").check_both(
        ("00", "RH 01 1 11/PH 02 1 11/D  03 1 11/D  04 1 11/D  05 1 11/D  06 1 11/D  07 1 11//PF 09 1 11//\
                PH 02 2 11/D  03 2 11///////PF 09 2 11//////////RF 10 2 11/"),
        ("10", "RH 01 1 11/PH 02 1 11/D  03 1 11/D  04 1 11/D  05 1 11/D  06 1 11/D  07 1 11//PF 09 1 11^/\
                PH 02 2 11/D  03 2 11//////PF 09 2 11/RF 10 2 11/"),
    );
    // Without a GENERATE nothing is printed.
    report(PAGE, &groups, "").check_both(("00", ""), ("00", ""));
}

/// Micro Focus has the lines where COBOL 85 has them, but fills a page with empty lines up to
/// PAGE LIMIT in place of a form feed (NORWHARDPAGE).
#[test]
fn pages_of_micro_focus() {
    let groups = format!("01 TYPE PH LINE 1.@PH{DETAIL}01 TYPE PF LINE 10.@PF");
    // The footing is on the last line of the page.
    report(PAGE, &groups, "PERFORM G 7 TIMES.").check(
        Dialect::MicroFocus,
        "10",
        "PH 01 1 11//D  03 1 11/D  04 1 11/D  05 1 11/D  06 1 11/D  07 1 11///PF 10 1 11/\
         PH 01 2 11//D  03 2 11/D  04 2 11//////PF 10 2 11/",
    );
    let groups = format!(
        "01 TYPE RH LINE 1.@RH01 TYPE PH LINE 2.@PH{DETAIL}01 TYPE PF LINE 9.@PF01 TYPE RF LINE 10.@RF"
    );
    // One empty line is the tenth of the first page.
    report(PAGE, &groups, "PERFORM G 6 TIMES.").check(
        Dialect::MicroFocus,
        "10",
        "RH 01 1 11/PH 02 1 11/D  03 1 11/D  04 1 11/D  05 1 11/D  06 1 11/D  07 1 11//PF 09 1 11///\
         PH 02 2 11/D  03 2 11//////PF 09 2 11/RF 10 2 11/",
    );
    report(PAGE, &groups, "").check(Dialect::MicroFocus, "00", "");
}

#[test]
fn controls_and_totals() {
    // cobc sees at the start of a GENERATE only that the page is full.
    let groups = format!("01 TYPE PH LINE 1.@PH{DETAIL}{TOTALS}");
    report(&controls(PAGE), &groups, CHANGES).check_both(
        ("10", "PH 01 1 11//D  03 1 11/D  04 1 11/C2 05 1 11   3.0/D  06 1 12/C2 07 1 12   1.5////\
                PH 01 2 12//C1 03 2 12   4.5/D  04 2 22/C2 04 2 22   1.5/C1 05 2 22   1.5/CF 06 2 22   6.0////"),
        ("06", "PH 01 1 11//D  03 1 11/D  04 1 11/C2 05 1 11   3.0/D  06 1 12/C2 07 1 12   1.5/C1 08 1 12   4.5^\
                PH 01 2 22//D  03 2 22/C2 04 2 22   1.5/C1 05 2 22   1.5/CF 06 2 22   6.0/"),
    );
    let page = controls("PAGE 20 HEADING 1 FIRST DETAIL 3 LAST DETAIL 17 FOOTING 18");
    let groups = format!("01 TYPE CH K1 LINE PLUS 1.@H1{DETAIL} 03 COLUMN 13 PIC X SOURCE K2 GROUP INDICATE.\n{TOTALS}");
    report(&page, &groups, CHANGES).check_both(
        ("20", "//H1 03 1 11/D  04 1 11  1/D  05 1 11/C2 06 1 11   3.0/D  07 1 12  2/C2 08 1 12   1.5/C1 09 1 12   4.5/\
                H1 10 1 22/D  11 1 22  2/C2 11 1 22   1.5/C1 12 1 22   1.5/CF 13 1 22   6.0///////"),
        ("14", "//H1 03 1 11/D  04 1 11  1/D  05 1 11/C2 06 1 11   3.0/D  07 1 12  2/C2 08 1 12   1.5/C1 09 1 12   4.5/\
                H1 10 1 22/D  11 1 22  2/C2 12 1 22   1.5/C1 13 1 22   1.5/CF 14 1 22   6.0/"),
    );
    // Only totals.
    report(&controls(PAGE), &format!("{DETAIL}{TOTALS}"), "GENERATE R. GENERATE R. MOVE '2' TO K1. GENERATE R.").check_both(
        ("10", "//C2 03 1 11   3.0/C1 04 1 11   3.0/C2 04 1 21   1.5/C1 05 1 21   1.5/CF 06 1 21   4.5////"),
        ("07", "//C2 03 1 11   3.0/C1 04 1 11   3.0/C2 05 1 21   1.5/C1 06 1 21   1.5/CF 07 1 21   4.5/"),
    );
}

#[test]
fn totals_of_some_details() {
    // cobc 3.2 does not go by UPON and RESET, so for GnuCOBOL this is not what it
    // prints.
    let groups = format!(
        "{DETAIL}01 E TYPE DE LINE PLUS 1.@E 01 TYPE CF K1 LINE PLUS 1.@C1 03 S1 COLUMN 13 PIC -9.9 SUM N UPON D.\n\
         03 S2 COLUMN 18 PIC -9.9 SUM N UPON E RESET ON FINAL.\n03 COLUMN 23 PIC -9.9 SUM S1 S2."
    );
    let procedure = "PERFORM G 2 TIMES. GENERATE E. MOVE '2' TO K1. GENERATE E. PERFORM G.";
    report(&format!("CONTROLS FINAL K1 {PAGE}"), &groups, procedure).check_both(
        ("10", "//D  03 1 11/D  04 1 11/E  05 1 11/C1 06 1 11   3.0  1.5  4.5/E  07 1 21/////\
                D  03 2 21/C1 03 2 21   1.5  3.0  4.5///////"),
        ("04", "//D  03 1 11/D  04 1 11/E  05 1 11/C1 06 1 11   3.0  1.5  4.5/E  07 1 21^//\
                D  03 2 21/C1 04 2 21   1.5  3.0  4.5/"),
    );
}

#[test]
fn places_of_lines() {
    // A group with several lines is not parted.
    report(PAGE, "01 D TYPE DE.\n02 LINE PLUS 1.@D102 LINE PLUS 2.@D2", "PERFORM G 2 TIMES.").check_both(
        ("10", "//D1 03 1 11//D2 05 1 11///////D1 03 2 11//D2 05 2 11//////"),
        ("05", "//D1 03 1 11//D2 05 1 11^//D1 03 2 11//D2 05 2 11/"),
    );
    report(PAGE, "01 D TYPE DE LINE 5.@D ", "PERFORM G 2 TIMES.").check_both(
        ("10", "////D  05 1 11//////////D  05 2 11//////"),
        ("05", "////D  05 1 11^////D  05 2 11/"),
    );
    let groups = "01 D TYPE DE LINE PLUS 1 NEXT GROUP PLUS 1.@D 01 TYPE CF K1 LINE PLUS 1 NEXT GROUP NEXT PAGE.@C1";
    report(&format!("CONTROL K1 {PAGE}"), groups, "PERFORM G 2 TIMES. MOVE '2' TO K1. PERFORM G.").check_both(
        ("10", "//D  03 1 11//D  05 1 11//C1 07 1 11//////D  03 2 21//C1 04 2 21//////"),
        ("05", "//D  03 1 11//D  05 1 11//C1 07 1 11^//D  03 2 21//C1 05 2 21/"),
    );
}

#[test]
fn without_pages() {
    let groups = format!("01 TYPE RH LINE PLUS 2.@RH{DETAIL}{TOTALS}01 TYPE RF LINE PLUS 2.@RF");
    let described = controls("");
    let report = report(&described, &groups, CHANGES);
    report.check(
        Dialect::Ibm,
        "14",
        "/RH 02 1 11/D  03 1 11/D  04 1 11/C2 05 1 11   3.0/D  06 1 12/C2 07 1 12   1.5/C1 08 1 12   4.5/D  09 1 22/\
         C2 10 1 22   1.5/C1 11 1 22   1.5/CF 12 1 22   6.0//RF 14 1 22/",
    );
    report.refused(Dialect::GnuCobol, "not supported: a report without PAGE LIMIT");
}

#[test]
fn declaratives() {
    let groups = format!("{DETAIL}01 C TYPE CF K1 LINE PLUS 1.@C1 03 COLUMN 13 PIC -9.9 SOURCE N.");
    let described = format!("CONTROLS FINAL K1 {PAGE}");
    Report {
        declaratives: "A SECTION.\nUSE BEFORE REPORTING C.\nB.\nDISPLAY K1. ADD 1 TO N. IF N = 3.5 SUPPRESS PRINTING.",
        ..report(&described, &groups, "PERFORM G. MOVE '2' TO K1. PERFORM G. MOVE '3' TO K1. PERFORM G.")
    }
    .check_both(
        ("1 2 3 10", "//D  03 1 11/C1 04 1 11   2.5/D  05 1 21/D  06 1 31/C1 06 1 31   4.5////"),
        ("1 2 3 07", "//D  03 1 11/C1 04 1 11   2.5/D  05 1 21/D  06 1 31/C1 07 1 31   4.5/"),
    );
    let of_detail = Report {
        declaratives: "A SECTION.\nUSE BEFORE REPORTING D.\nB.\nADD 1 TO N. IF N = 3.5 SUPPRESS.",
        ..report(PAGE, DETAIL, "PERFORM G 3 TIMES. MOVE 7 TO PAGE-COUNTER. PERFORM G 4 TIMES.")
    };
    of_detail.check(
        Dialect::Ibm,
        "03",
        "//D  03 1 11/D  04 1 11/D  05 7 11/D  06 7 11/D  07 7 11^//D  03 8 11/",
    );
    of_detail.refused(Dialect::GnuCobol, "not supported: USE BEFORE REPORTING for this group");
    of_detail.refused(Dialect::GnuCobol, "not supported: changing PAGE-COUNTER");
}

#[test]
fn statements_in_the_wrong_order() {
    // cobc 3.2 tells the first of these and goes on, and says nothing of the others.
    for (procedure, wrong) in [
        ("INITIATE R.", "INITIATE without TERMINATE before it"),
        ("TERMINATE R. GENERATE D.", "GENERATE without INITIATE"),
        ("TERMINATE R. TERMINATE R.", "TERMINATE without INITIATE"),
    ] {
        let wrong = format!("{wrong}: the report R");
        report(PAGE, DETAIL, procedure).check_both((&wrong, ""), (&wrong, ""));
    }
}

#[test]
fn refused_reports() {
    let both = |description: &str, groups: &str, procedure: &str, expected: &str| {
        for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
            report(description, groups, procedure).refused(dialect, expected);
        }
    };
    both("PAGE 10 HEADING 3 FIRST DETAIL 2", DETAIL, "", "HEADING, FIRST DETAIL");
    both(PAGE, "01 D TYPE DE LINE PLUS 1.\n03 COLUMN 1 PIC X.", "", "has no SOURCE, VALUE or SUM");
    both(PAGE, "01 D TYPE DE LINE 9.@D ", "", "this group has to be in the lines from 3 to 7");
    both(PAGE, &format!("{DETAIL}03 COLUMN 13 PIC 9 SUM N."), "", "SUM is only possible in a group with the TYPE CONTROL FOOTING");
    both(PAGE, &format!("{DETAIL}01 TYPE CF K1 LINE PLUS 1.@C1"), "", "K1 is not among the controls");
    both(PAGE, DETAIL, "SUPPRESS PRINTING.", "SUPPRESS is only possible");
    both(PAGE, DETAIL, "MOVE 1 TO LINE-COUNTER.", "only the statements for reports can change LINE-COUNTER");
    both(PAGE, "01 D TYPE DE LINE PLUS 1.@D 01 P TYPE PH LINE 1.@PH", "GENERATE P.", "P is not a DETAIL");
    // GENERATE of the report needs that there is at most one DETAIL (HRLHLHRWRI11, HRLHLHRWRI17; X3.23-1985, XIII-56 and 66). cobc 3.2
    // takes several, and so does IBM (SC26-4301-03, p. 214).
    let two = format!("{DETAIL}01 E TYPE DE LINE PLUS 1.@E ");
    for dialect in [Dialect::Iso1985, Dialect::MicroFocus] {
        report(PAGE, &two, "GENERATE R.").refused(dialect, "the report R has more than one DETAIL, and then GENERATE has to name one of them and not the report");
        assert!(lowered(&report(PAGE, &two, "GENERATE E.").source("f"), dialect).is_ok());
    }
    for dialect in [Dialect::GnuCobol, Dialect::Ibm] {
        assert!(lowered(&report(PAGE, &two, "GENERATE R.").source("f"), dialect).is_ok());
    }
    // Unclear or wrong with cobc 3.2.
    let gnucobol = |description: &str, groups: &str, expected: &str| {
        report(description, groups, "").refused(Dialect::GnuCobol, expected);
        assert!(lowered(&report(description, groups, "").source("f"), Dialect::Ibm).is_ok());
    };
    gnucobol(PAGE, "01 D TYPE DE LINE PLUS 1 NEXT GROUP 5.@D ", "not supported: ");
    gnucobol(PAGE, &format!("{DETAIL}01 TYPE PF LINE PLUS 1.@PF"), "not supported: ");
}

/// TERMPAGE, the default of Micro Focus: after TERMINATE the last page is filled with empty lines up to its last line
/// (HRCDRHCDIR6Y), as a page is before the next one; with NOTERMPAGE it is not.
#[test]
fn last_page_of_micro_focus() {
    let groups = format!("01 TYPE PH LINE 1.@PH{DETAIL}");
    let report = report(PAGE, &groups, "PERFORM G 2 TIMES.");
    let printed = |set: &str| {
        let file = std::env::temp_dir().join(format!("cobaltite-termpage-{}-{}", std::process::id(), set.len()));
        let text = format!("{set}{}", report.source(&file.display().to_string()));
        let programs = lowered(&text, Dialect::MicroFocus).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
        run(&programs, &mut Vec::new(), &mut Vec::new()).unwrap();
        let bytes = std::fs::read(&file).unwrap_or_default();
        let _ = std::fs::remove_file(&file);
        String::from_utf8(bytes).unwrap().replace('\n', "/")
    };
    assert_eq!(printed(""), "PH 01 1 11//D  03 1 11/D  04 1 11///////");
    assert_eq!(printed("$SET NOTERMPAGE\n"), "PH 01 1 11//D  03 1 11/D  04 1 11/");
}

/// RWHARDPAGE (HRCDRHCDIR5T): after the last line of a page Micro Focus writes a form feed in place of the empty lines up
/// to the end of the page, so that the next page goes on as for COBOL 85; after a full page too, as the page sets no
/// condition. TERMPAGE, the default, still fills the last page with empty lines (HRCDRHCDIR6Y): the form feed readies
/// the paper for the next page.
#[test]
fn hard_pages_of_micro_focus() {
    let run_with = |set: &str, groups: &str, procedure: &str| {
        let report = report(PAGE, groups, procedure);
        let file = std::env::temp_dir().join(format!("cobaltite-rwhardpage-{}-{}", std::process::id(), groups.len()));
        let text = format!("{set}{}", report.source(&file.display().to_string()));
        let programs = lowered(&text, Dialect::MicroFocus);
        programs.map(|p| {
            let mut out = Vec::new();
            let ended = match run(&p, &mut out, &mut Vec::new()) {
                Err(Failure::Program { text, .. }) => text,
                other => other.map(|_| String::new()).unwrap(),
            };
            let bytes = std::fs::read(&file).unwrap_or_default();
            let _ = std::fs::remove_file(&file);
            (String::from_utf8(bytes).unwrap().replace('\n', "/").replace('\x0C', "^"), ended)
        })
    };
    let groups = format!("01 TYPE RH LINE 1.@RH01 TYPE PH LINE 2.@PH{DETAIL}01 TYPE PF LINE 9.@PF01 TYPE RF LINE 10.@RF");
    let (printed, ended) = run_with("$SET RWHARDPAGE NOTERMPAGE\n", &groups, "PERFORM G 6 TIMES.").unwrap();
    assert_eq!(
        (printed.as_str(), ended.as_str()),
        (
            "RH 01 1 11/PH 02 1 11/D  03 1 11/D  04 1 11/D  05 1 11/D  06 1 11/D  07 1 11//PF 09 1 11^/\
             PH 02 2 11/D  03 2 11//////PF 09 2 11/RF 10 2 11/",
            ""
        )
    );
    // A full page: the footing is on its last line.
    let full = format!("01 TYPE PH LINE 1.@PH{DETAIL}01 TYPE PF LINE 10.@PF");
    let printed = run_with("$SET RWHARDPAGE NOTERMPAGE\n", &full, "PERFORM G 7 TIMES.").unwrap();
    assert_eq!(
        (printed.0.as_str(), printed.1.as_str()),
        (
            "PH 01 1 11//D  03 1 11/D  04 1 11/D  05 1 11/D  06 1 11/D  07 1 11///PF 10 1 11^\
             PH 01 2 11//D  03 2 11/D  04 2 11//////PF 10 2 11/",
            ""
        )
    );
    // With TERMPAGE the last page is filled up to its last line, as in last_page_of_micro_focus.
    let last = format!("01 TYPE PH LINE 1.@PH{DETAIL}");
    let printed = run_with("$SET RWHARDPAGE\n", &last, "PERFORM G 2 TIMES.").unwrap();
    assert_eq!((printed.0.as_str(), printed.1.as_str()), ("PH 01 1 11//D  03 1 11/D  04 1 11///////", ""));
}
