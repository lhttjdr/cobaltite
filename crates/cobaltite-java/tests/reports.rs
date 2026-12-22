//! Reports, which have to print the same in Java as with the interpreter: the programs of
//! `cobaltite-interp/tests/reports.rs`.

mod common;

use cobaltite_semantics::Dialect;
use common::check_groups_by;

const PAGE: &str = "PAGE 10 HEADING 1 FIRST DETAIL 3 LAST DETAIL 7 FOOTING 8";
const DETAIL: &str = "01 D TYPE DE LINE PLUS 1.@D ";
const TOTALS: &str = "01 TYPE CF K2 LINE PLUS 1.@C2 03 S2 COLUMN 13 PIC -9.9 SUM N.\n\
                      01 TYPE CF K1 LINE PLUS 1.@C1 03 S1 COLUMN 13 PIC -9.9 SUM S2.\n\
                      01 TYPE CF FINAL LINE PLUS 1.@CF 03 COLUMN 13 PIC -9.9 SUM S1.\n";
const CHANGES: &str = "PERFORM G 2 TIMES. MOVE '2' TO K2. PERFORM G. MOVE '2' TO K1. PERFORM G.";

/// The program `name` with a report R for the file R.TXT. `@XX` is for items which show this
/// text, the line and the page by the counters, and the controls.
fn report(name: &str, description: &str, groups: &str, declaratives: &str, procedure: &str) -> String {
    let mut all = String::new();
    for (i, part) in groups.split('@').enumerate() {
        let (text, rest) = part.split_at(if i == 0 { 0 } else { 2 });
        if i > 0 {
            all += &format!(
                "\n03 COLUMN 1 PIC XX VALUE '{text}'.\n03 COLUMN 4 PIC 99 SOURCE LINE-COUNTER.\n\
                 03 COLUMN 7 PIC 9 SOURCE PAGE-COUNTER.\n03 COLUMN 9 PIC X SOURCE K1.\n03 COLUMN 10 PIC X SOURCE K2.\n"
            );
        }
        all += rest;
    }
    let declaratives = match declaratives {
        "" => String::new(),
        d => format!("DECLARATIVES.\n{d}\nEND DECLARATIVES."),
    };
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO '@/{name}.TXT'.\nDATA DIVISION.\nFILE SECTION.\nFD F REPORT IS R.\nWORKING-STORAGE SECTION.\n\
         01 K1 PIC X VALUE '1'.\n01 K2 PIC X VALUE '1'.\n01 N PIC S99V9 VALUE 1.5.\n01 L PIC 99 VALUE 0.\n\
         REPORT SECTION.\nRD R {description}.\n{all}\nPROCEDURE DIVISION.\n{declaratives}\nM SECTION.\nM1.\n\
         OPEN OUTPUT F. INITIATE R.\n{procedure}\nTERMINATE R. MOVE LINE-COUNTER TO L. DISPLAY L. CLOSE F. STOP RUN.\nG. GENERATE D.\n"
    )
}

/// The same programs for GnuCOBOL, for IBM, which has them by COBOL 85, and for Micro Focus.
fn check(what: &str, programs: &[(&str, &str, &str, &str)]) {
    for (dialect, by) in [(Dialect::GnuCobol, "G"), (Dialect::Ibm, "I"), (Dialect::MicroFocus, "M")] {
        let groups: Vec<Vec<String>> = programs
            .iter()
            .enumerate()
            .map(|(n, (description, groups, declaratives, procedure))| vec![report(&format!("R{by}{n}"), description, groups, declaratives, procedure)])
            .collect();
        check_groups_by(&format!("{what}-{by}"), &groups, &[], dialect);
    }
}

#[test]
fn pages() {
    let simple = format!("01 TYPE PH LINE 1.@PH{DETAIL}01 TYPE PF LINE 10.@PF");
    let all = format!("01 TYPE RH LINE 1.@RH01 TYPE PH LINE 2.@PH{DETAIL}01 TYPE PF LINE 9.@PF01 TYPE RF LINE 10.@RF");
    check("report-pages", &[(PAGE, &simple, "", "PERFORM G 7 TIMES."), (PAGE, &all, "", "PERFORM G 6 TIMES."), (PAGE, &all, "", "")]);
}

#[test]
fn controls_and_totals() {
    let controls = |page: &str| format!("CONTROLS FINAL K1 K2 {page}");
    let headed = format!("01 TYPE PH LINE 1.@PH{DETAIL}{TOTALS}");
    let long = controls("PAGE 20 HEADING 1 FIRST DETAIL 3 LAST DETAIL 17 FOOTING 18");
    let indicated = format!("01 TYPE CH K1 LINE PLUS 1.@H1{DETAIL} 03 COLUMN 13 PIC X SOURCE K2 GROUP INDICATE.\n{TOTALS}");
    let totals = format!("{DETAIL}{TOTALS}");
    check(
        "report-controls",
        &[
            (&controls(PAGE), &headed, "", CHANGES),
            (&long, &indicated, "", CHANGES),
            (&controls(PAGE), &totals, "", "GENERATE R. GENERATE R. MOVE '2' TO K1. GENERATE R."),
        ],
    );
}

#[test]
fn before_reporting() {
    let groups = format!("{DETAIL}01 C TYPE CF K1 LINE PLUS 1.@C1 03 COLUMN 13 PIC -9.9 SUM N.");
    let declaratives = "A SECTION.\nUSE BEFORE REPORTING C.\nB.\nDISPLAY K1. ADD 1 TO N. IF N = 3.5 SUPPRESS PRINTING.";
    let procedure = "PERFORM G. MOVE '2' TO K1. PERFORM G. MOVE '3' TO K1. PERFORM G.";
    check("report-declaratives", &[(&format!("CONTROLS FINAL K1 {PAGE}"), &groups, declaratives, procedure)]);
}

/// RWHARDPAGE of Micro Focus (HRCDRHCDIR5T): a form feed after the last line of a page in place of the empty lines,
/// also after a full page; with TERMPAGE, the default, the last page is still filled (HRCDRHCDIR6Y). Java prints what
/// the interpreter prints, which `hard_pages_of_micro_focus` of cobaltite-interp pins.
#[test]
fn hard_pages_of_micro_focus_hrcdrhcdir5t() {
    let all = format!("01 TYPE RH LINE 1.@RH01 TYPE PH LINE 2.@PH{DETAIL}01 TYPE PF LINE 9.@PF01 TYPE RF LINE 10.@RF");
    let full = format!("01 TYPE PH LINE 1.@PH{DETAIL}01 TYPE PF LINE 10.@PF");
    let last = format!("01 TYPE PH LINE 1.@PH{DETAIL}");
    let groups = [
        ("$SET RWHARDPAGE NOTERMPAGE\n", "RHP0", &all, "PERFORM G 6 TIMES."),
        ("$SET RWHARDPAGE NOTERMPAGE\n", "RHP1", &full, "PERFORM G 7 TIMES."),
        ("$SET RWHARDPAGE\n", "RHP2", &last, "PERFORM G 2 TIMES."),
    ]
    .map(|(set, name, groups, procedure)| vec![format!("{set}{}", report(name, PAGE, groups, "", procedure))]);
    check_groups_by("report-hard-pages", &groups, &[], Dialect::MicroFocus);
}
