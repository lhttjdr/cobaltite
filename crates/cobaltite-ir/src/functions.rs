//! Intrinsic functions, and ACCEPT.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::{Definition, Target};
use cobaltite_runtime::{Decimal, Elementary, Number, Repr, Zone, MAX_DIGITS};

use crate::environment::all_below;
use crate::lower::Lowerer;
use crate::national::display_of;
use crate::operands::{binary, computes, has_floating, shape, Value};
use crate::rules::most_digits;
use crate::statements::{check_move, part, Context};
use crate::syntax::{error, nodes, only, parts, text_of, unsupported, upper, Result};
use crate::*;

type Word = crate::syntax::Part;

/// The function which an identifier is, if it is one.
pub(crate) fn function_in(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut node = node.clone();
    while matches!(node.name(), Some("identifier" | "conditionName")) {
        node = only(&node).ok()?;
    }
    Some(node).filter(|n| n.is_node_named("identifier_format1"))
}

/// The functions of numbers, besides those in [`elementary`].
const OF_NUMBERS: &[&str] = &[
    "ABS", "ANNUITY", "COMBINED-DATETIME", "DATE-OF-INTEGER", "DATE-TO-YYYYMMDD", "DAY-OF-INTEGER", "DAY-TO-YYYYDDD", "E", "FACTORIAL",
    "FRACTION-PART", "INTEGER", "INTEGER-OF-DATE", "INTEGER-OF-DAY", "INTEGER-PART", "MAX", "MEAN", "MEDIAN",
    "MIDRANGE", "MIN", "MOD", "ORD-MAX", "ORD-MIN", "PI", "PRESENT-VALUE", "RANDOM", "RANGE", "REM", "SECONDS-PAST-MIDNIGHT", "SIGN",
    "STANDARD-DEVIATION", "SUM", "TEST-DATE-YYYYMMDD", "TEST-DAY-YYYYDDD", "VARIANCE", "YEAR-TO-YYYY",
];

/// The intrinsic functions of each version of Enterprise COBOL, oldest first, as the grammars name
/// the versions: those which came and those which went with it. Each list is that of the chapters
/// of the part "Intrinsic functions" of its Language Reference, by its contents and its "Table of
/// functions". What a PTF added counts as there from the start of its version, as the manual of
/// that version has it.
const OF_IBM: &[(&str, &[&str], &[&str])] = &[
    // SC23-8528-01, Chapter 22, "Function definitions" pp. 512-549, Table 56 on p. 513.
    // DATEVAL, UNDATE and YEARWINDOW are of the millennium language extensions.
    (
        "4.2",
        &[
            "ACOS", "ANNUITY", "ASIN", "ATAN", "CHAR", "COS", "CURRENT-DATE", "DATE-OF-INTEGER", "DATE-TO-YYYYMMDD", "DATEVAL",
            "DAY-OF-INTEGER", "DAY-TO-YYYYDDD", "DISPLAY-OF", "FACTORIAL", "INTEGER", "INTEGER-OF-DATE", "INTEGER-OF-DAY",
            "INTEGER-PART", "LENGTH", "LOG", "LOG10", "LOWER-CASE", "MAX", "MEAN", "MEDIAN", "MIDRANGE", "MIN", "MOD",
            "NATIONAL-OF", "NUMVAL", "NUMVAL-C", "ORD", "ORD-MAX", "ORD-MIN", "PRESENT-VALUE", "RANDOM", "RANGE", "REM",
            "REVERSE", "SIN", "SQRT", "STANDARD-DEVIATION", "SUM", "TAN", "UNDATE", "UPPER-CASE", "VARIANCE", "WHEN-COMPILED",
            "YEAR-TO-YYYY", "YEARWINDOW",
        ],
        &[],
    ),
    // No Language Reference of 5.1 was found. The Migration Guide of 6.4 (GC27-8715-03), "Changes in
    // IBM Enterprise COBOL for z/OS 5.1" on p. xlviii, names the six functions it added and the three
    // it removed; the Language Reference of 5.2 has the same list.
    (
        "5.1",
        &["ULENGTH", "UPOS", "USUBSTR", "USUPPLEMENTARY", "UVALID", "UWIDTH"],
        &["DATEVAL", "UNDATE", "YEARWINDOW"],
    ),
    // SC14-7381-03, "Function definitions" from p. 496, Table 51 on p. 497.
    ("5.2", &[], &[]),
    // SC27-8713-00, "Function definitions" from p. 435, Table 51 on p. 435.
    ("6.1", &["UUID4"], &[]),
    // SC27-8713-01, "Function definitions" from p. 455, Table 53 on p. 455.
    (
        "6.2",
        &[
            "ABS", "BIT-OF", "BIT-TO-CHAR", "BYTE-LENGTH", "E", "EXP", "EXP10", "HEX-OF", "HEX-TO-CHAR", "NUMVAL-F", "PI", "SIGN",
            "TEST-NUMVAL", "TEST-NUMVAL-C", "TEST-NUMVAL-F", "TRIM",
        ],
        &[],
    ),
    // SC27-8713-02, "Function definitions" from p. 481, Table 58 on p. 482.
    (
        "6.3",
        &[
            "COMBINED-DATETIME", "FORMATTED-CURRENT-DATE", "FORMATTED-DATE", "FORMATTED-DATETIME", "FORMATTED-TIME",
            "INTEGER-OF-FORMATTED-DATE", "SECONDS-FROM-FORMATTED-TIME", "SECONDS-PAST-MIDNIGHT", "TEST-DATE-YYYYMMDD",
            "TEST-DAY-YYYYDDD", "TEST-FORMATTED-DATETIME",
        ],
        &[],
    ),
    // SC27-8713-03, Chapters 31 to 112 after "Function definitions" on p. 509, Table 59 on p. 509.
    ("6.4", &["CONTENT-OF"], &[]),
];

/// Whether a version of Enterprise COBOL has a function, the latest without one; `None` if
/// that version is not in [`OF_IBM`], whose functions are then not known.
fn ibm_has(version: Option<&str>, name: &str) -> Option<bool> {
    let last = OF_IBM.len() - 1;
    let at = match version {
        None => last,
        Some(v) => OF_IBM.iter().position(|(x, ..)| *x == v)?,
    };
    let mut has = false;
    for (_, added, removed) in &OF_IBM[..=at] {
        has = (has || added.contains(&name)) && !removed.contains(&name);
    }
    Some(has)
}

/// The intrinsic functions of Micro Focus by the level of `MFLEVEL` (the versions of the grammars),
/// oldest first: those which came with it. A level has those of the latest level here at or below
/// it. Each list is that of the Language Reference: the chapters "The ... Function" of `lrpdf7.htm`
/// in the older books, the table "関数の定義" (`HRLHLHPDF795`) with the pages under it in the newer.
/// Where products of one level differ, the level has the functions of all of them.
const OF_MF: &[(u8, &[&str])] = &[
    // Below level 7 there are none: FUNCTION is a new reserved word "when using MF(7)" (CBL-CMPT.DOC of
    // Microsoft COBOL 4.5; lrares.htm).
    (1, &[]),
    // Level 7, Microsoft COBOL 4.5 ("MF(7)", README.DOC of its first disk), has the functions of the
    // 1989 Addendum, "fully supported in Microsoft COBOL 4.5" (ibid., "Intrinsic Functions"). Level 8,
    // the default of the help of Microsoft COBOL 5.0 ("MF "8"", topic MF of cobol2.hlp), has the same
    // 42: the table of the topic "Intrinsic Functions" (functions) of cobol1.hlp. So has level 9
    // (COBOL 3.1, COBOL Workbench 3.1): the Language Reference of Micro Focus COBOL which HP reprinted
    // for MPE/iX 5.0 ("Copyright (c) 1978-1994 Micro Focus", 3kranger.com doc3k BB243390047.15064),
    // a book of level 10 (MF(10) on its page 81; TYPEDEF, which came with MF(10) at V3.2 by the
    // change notes of COBOL 4.0.5, on page 33), with the DBCS and NCHAR items of V3.1, has these 42
    // and no other (pages 47 to 49, "For ANS85: Intrinsic Functions"); a level has no function
    // which a later product of the same line does not have.
    (7, OF_1989),
    // Object COBOL 4.1, whose default is MF"10" (cyadir; section 11.9 of lrpdf7.htm), has 53. The
    // book of HP above, of the same level, has 42; the level has the functions of both.
    (
        10,
        &[
            "ABS", "CHAR-NATIONAL", "DISPLAY-OF", "E", "EXP", "EXP10", "FRACTION-PART", "LENGTH-AN", "NATIONAL-OF", "PI",
            "SIGN",
        ],
    ),
    // Net Express 3.0 and 3.1 (level 11), 4.0 (12) and Server Express 2.0 have these too, 56 in all, and
    // so have Net Express 5.0, 5.0 WS3 and 5.1 WS1 and Server Express 5.1 (12; the entries "... Function"
    // of their contents, lhtocc.htm and lrtocc.htm), Visual COBOL and Enterprise Developer 2.1 and 2.2
    // (16), 2.2 Update 1 (17), 2.2 Update 2 and 2.3 (18) (HRLHLHPDF795 of ED21, ED22, ED22U1, ED22U2 and
    // ED23 on amc.rocketsoftware.co.jp; level 18 adds the U functions, below), 3.0 and 4.0 (19). No list of the functions of levels 13 to 15
    // (Net Express 5.1 WS2 to 6.0 SP1, Visual COBOL R1) was found: of Net Express 6.0 only the first
    // page of the chapter (lhpdf790.htm) is here, and the help of Studio Enterprise Edition 6.0 SP1
    // for UNIX (SEUX60SP1.chm) is cut in the Wayback Machine before its table (HRLHLHPDF795); its
    // directory names 56 function pages with the codes of ED21, the 23 still whole (ABS to
    // INTEGER-PART) with their names, and its MFLEVEL page (HRCDRHCDIR4E) goes up to 12 (search record
    // in docs/evidence/micro-focus.md, mf-functions-13-15). With the same functions before and after them, they
    // are taken to have these too; one which came after level 12 is refused there as not known
    // (`mf_without_book`), not as one which they do not have.
    (11, &["DATE-TO-YYYYMMDD", "DAY-TO-YYYYDDD", "YEAR-TO-YYYY"]),
    // Visual COBOL and Enterprise Developer 2.2 Update 2 and 2.3 (level 18): the U functions on alphabetic and
    // alphanumeric arguments of UTF-8 text, "argument-1 must be alphabetic or alphanumeric, and must contain valid
    // UTF-8 encoded characters" (ULENGTH, GUID-B1074B5A, and its siblings of ED22U2; the page of ED21, ED22 and
    // ED22U1 answers 404). The table HRLHLHPDF795 of those books does not list them, but their pages are there; 6.0
    // (21) adds national and UTF-8 arguments (GUID-60E2DD1E). Search record: docs/evidence/micro-focus.md, mf-pic-u.
    (18, &["ULENGTH", "UPOS", "USUBSTR", "USUPPLEMENTARY", "UVALID", "UWIDTH"]),
    // 6.0 and 7.0; BOOLEAN-OF-INTEGER and INTEGER-OF-BOOLEAN have pages (HRLHLHPDF910, 911) but
    // no line in the table. TEST-DATE-YYYYMMDD and TEST-DAY-YYYYDDD came with 7.0.
    (
        21,
        &[
            "BIT-OF", "BIT-TO-CHAR", "BOOLEAN-OF-INTEGER", "BYTE-LENGTH", "HEX-OF", "HEX-TO-CHAR", "INTEGER-OF-BOOLEAN",
            "NUMVAL-F", "TEST-DATE-YYYYMMDD", "TEST-DAY-YYYYDDD", "TEST-NUMVAL", "TEST-NUMVAL-C", "TEST-NUMVAL-F", "TRIM",
        ],
    ),
    // 8.0 to 11.0, and Visual COBOL 12.0, of level 24 ("11.0 or later", LANGLEVEL of its Directives),
    // whose 87 functions (the topics "The ... Function" of "Definitions of Functions") are those of
    // the levels up to this one. CONTENT-OF is in the books of 9.0 and 12.0, not in those of 10.0 and
    // 11.0.
    (
        22,
        &[
            "COMBINED-DATETIME", "CONTENT-OF", "FORMATTED-CURRENT-DATE", "FORMATTED-DATE", "FORMATTED-DATETIME",
            "FORMATTED-TIME", "INTEGER-OF-FORMATTED-DATE", "SECONDS-FROM-FORMATTED-TIME", "SECONDS-PAST-MIDNIGHT",
            "TEST-FORMATTED-DATETIME", "UUID4",
        ],
    ),
];

/// The 42 functions of the Intrinsic Function Module of 1989 (ANSI X3.23a-1989, ISO 1989:1985/Amd
/// 1:1992), sections 2.5 (ACOS) to 2.46 (WHEN-COMPILED) of its text as FIPS PUB 21-3
/// (fips-21-3-ansi-x3.23a-1989.pdf; Table 1, pp. A-30 to A-32). They are also the 76 of the Final
/// Committee Draft of COBOL 2002 (15.6 to 15.81 of iso-iec-fcd-1989-2001.pdf) but the 34 which its
/// Annex D, item 77, names as new. COBOL 85 itself has none: FUNCTION is not among its reserved
/// words (FIPS PUB 21-2, chapter 8).
const OF_1989: &[&str] = &[
    "ACOS", "ANNUITY", "ASIN", "ATAN", "CHAR", "COS", "CURRENT-DATE", "DATE-OF-INTEGER", "DAY-OF-INTEGER", "FACTORIAL",
    "INTEGER", "INTEGER-OF-DATE", "INTEGER-OF-DAY", "INTEGER-PART", "LENGTH", "LOG", "LOG10", "LOWER-CASE", "MAX", "MEAN",
    "MEDIAN", "MIDRANGE", "MIN", "MOD", "NUMVAL", "NUMVAL-C", "ORD", "ORD-MAX", "ORD-MIN", "PRESENT-VALUE", "RANDOM",
    "RANGE", "REM", "REVERSE", "SIN", "SQRT", "STANDARD-DEVIATION", "SUM", "TAN", "UPPER-CASE", "VARIANCE",
    "WHEN-COMPILED",
];

/// The 34 functions which COBOL 2002 adds to [`OF_1989`] (Annex D, item 77, of the Final
/// Committee Draft; 15.6 to 15.81).
const OF_ISO2002: &[&str] = &[
    "ABS", "BOOLEAN-OF-INTEGER", "BYTE-LENGTH", "CHAR-NATIONAL", "DATE-TO-YYYYMMDD", "DAY-TO-YYYYDDD", "DISPLAY-OF", "E",
    "EXCEPTION-FILE", "EXCEPTION-FILE-N", "EXCEPTION-LOCATION", "EXCEPTION-LOCATION-N", "EXCEPTION-STATEMENT",
    "EXCEPTION-STATUS", "EXP", "EXP10", "FRACTION-PART", "HIGHEST-ALGEBRAIC", "INTEGER-OF-BOOLEAN", "LOCALE-COMPARE",
    "LOCALE-DATE", "LOCALE-TIME", "LOWEST-ALGEBRAIC", "NATIONAL-OF", "NUMVAL-F", "PI", "SIGN", "STANDARD-COMPARE",
    "TEST-DATE-YYYYMMDD", "TEST-DAY-YYYYDDD", "TEST-NUMVAL", "TEST-NUMVAL-C", "TEST-NUMVAL-F", "YEAR-TO-YYYY",
];

/// The 11 which COBOL 2014 adds: Annex D.2, item 4, of Committee Draft 1.2 of 2009
/// (iso-iec-1989-20xx-cd-1.2-2009.pdf, p. 855), whose clause 15 has 87 functions (15.7 to 15.93),
/// the same 87 as clause 15 of the newer Final Committee Draft 1.0 of 2010 (SC22 N4561, 15.7 to 15.93).
const OF_ISO2014: &[&str] = &[
    "COMBINED-DATETIME", "FORMATTED-CURRENT-DATE", "FORMATTED-DATE", "FORMATTED-DATETIME", "FORMATTED-TIME",
    "INTEGER-OF-FORMATTED-DATE", "LOCALE-TIME-FROM-SECONDS", "SECONDS-FROM-FORMATTED-TIME", "SECONDS-PAST-MIDNIGHT",
    "TEST-FORMATTED-DATETIME", "TRIM",
];

/// What the manual of a dialect without the versions of [`OF_IBM`] and [`OF_MF`] says of its
/// functions: whether it has the 42 of [`OF_1989`], which others, and whether that is all of them.
/// Where it is not, a name which is not here is not known.
struct Functions {
    with_1989: bool,
    more: &'static [&'static str],
    more_2: &'static [&'static str],
    complete: bool,
}

/// The functions of the other dialects, by the name and version of the dialect in `syntax`.
fn functions_of(dialect: &str, version: Option<&str>) -> Option<Functions> {
    let f = |with_1989, more, complete| Some(Functions { with_1989, more, more_2: &[], complete });
    match (dialect, version) {
        // The Intrinsic Function Module came with the amendment of 1989 to COBOL 85, which the
        // grammar takes as part of it.
        ("ISO", Some("1985")) => f(true, &[], true),
        ("ISO", Some("2002")) => f(true, OF_ISO2002, true),
        ("ISO", Some("2014")) => Some(Functions { with_1989: true, more: OF_ISO2002, more_2: OF_ISO2014, complete: true }),
        // Only the contents of COBOL 2023 are here (iso-iec-1989-2023-sample.pdf), which end before
        // clause 15: it is taken to have those of 2014, and other names are not known.
        ("ISO", _) => Some(Functions { with_1989: true, more: OF_ISO2002, more_2: OF_ISO2014, complete: false }),
        // GnuCOBOL 3.2: Appendix C of the GnuCOBOL Manual 3.2-dev (pp. 66 to 68), the list of
        // `cobc --list-intrinsics`, the same as function_list of cobc/reserved.c of 3.2 but
        // ABSOLUTE-VALUE, which only acu.words switches on; those which it marks as not
        // implemented are in it too.
        ("GC", _) => f(true, OF_GNUCOBOL, true),
        // ACUCOBOL-GT and extend 11.0: Appendix F of the Appendices (the topics "... Function" under
        // "Appendix F. Intrinsic Functions" of acuextendsuite_ug_1100 on docs.rocketsoftware.com).
        // COUNT-LEADING, COUNT-TRAILING, INTERVAL-TIMER and TRIM came with 10.2 (ECN-4487 and
        // ECN-4490, pp. 31 and 32 of its release notes); ABS is also ABSOLUTE-VALUE.
        ("ACU", _) => f(true, &["ABS", "ABSOLUTE-VALUE", "COUNT-LEADING", "COUNT-TRAILING", "INTERVAL-TIMER", "TRIM"], true),
        // The Language Reference of RM/COBOL 12 has no intrinsic function: FUNCTION is only a reserved
        // word (Appendix A, p. 445).
        ("RM", _) => f(false, &[], true),
        // ILE COBOL 7.3: Table 39 "Table of Functions" (pp. 480 to 483 of SC09-2539-09) and the
        // definitions after it (pp. 483 to 519).
        ("ILE", _) => f(
            true,
            &[
                "ADD-DURATION", "CONVERT-DATE-TIME", "DATE-TO-YYYYMMDD", "DAY-TO-YYYYDDD", "DISPLAY-OF", "EXTRACT-DATE-TIME",
                "FIND-DURATION", "LOCALE-DATE", "LOCALE-TIME", "NATIONAL-OF", "PARMS", "SUBTRACT-DURATION", "TEST-DATE-TIME",
                "TRIM", "TRIML", "TRIMR", "UTF8STRING", "YEAR-TO-YYYY",
            ],
            true,
        ),
        // NonStop COBOL for TNS/E and TNS/X (862332-003): tables 97 to 100 and the definitions on
        // pp. 699 to 742, TEST-NUMVAL and TEST-NUMVAL-C on pp. 738 and 739.
        ("TANDEM", _) => f(true, &["TEST-NUMVAL", "TEST-NUMVAL-C"], true),
        // NetCOBOL V10.2 to V12.2: the table of 2.7 and 6.6.1 to 6.6.51, and 12.9 for those of .NET
        // (ACP-OF, ENUM-AND, ENUM-NOT, ENUM-OR, UNICODE-OF), the same 56 in all five books (pp. 401 to
        // 427 and 658 to 661 of B1WD-3477-04ENZ0, V12.2).
        ("FUJITSU", _) => f(
            true,
            &[
                "ACP-OF", "ADDR", "CAST-ALPHANUMERIC", "DISPLAY-OF", "ENUM-AND", "ENUM-NOT", "ENUM-OR", "LENG", "NATIONAL",
                "NATIONAL-OF", "STORED-CHAR-LENGTH", "UCS2-OF", "UNICODE-OF", "UTF8-OF",
            ],
            true,
        ),
        // COBOL2002 of Hitachi: its standard functions are in "COBOL2002 言語 標準仕様編", chapter 11,
        // which is only on CD-ROM (the list of manuals on itpfdoc.hitachi.co.jp), and its order is
        // not that of ISO (CURRENT-DATE is 11.18 there, LENGTH 11.32). Here are those which
        // 拡張仕様編 (3021-3-605-60) names: ADDR (15.4.3, p. 317), those of OLE2 (18.5, pp. 354 to
        // 359), of Unicode (25.5, pp. 517 to 530), those whose digits 21.10.2 extends (pp. 415 to
        // 418), TRIM and LENGTH (22.2.4, 22.7.1), and CURRENT-DATE and WHEN-COMPILED, to whose
        // pages in 標準仕様編 it refers. "COBOL2002 使用の手引 手引編" (3021-3-602-40) names more: the
        // functions which raise exceptions (21.8.1 (1), pp. 426 and 427), EXCEPTION-FILE,
        // EXCEPTION-LOCATION, EXCEPTION-STATEMENT and EXCEPTION-STATUS (21.7.1, p. 420, 11.22 to
        // 11.25 of 標準仕様編), and STANDARD-DEVIATION and VARIANCE (-PortabilityCheck, p. 723). So
        // 40 of the 42 of 1989 are known, all but ORD-MAX and ORD-MIN. Others are not known.
        ("HITACHI", _) => f(
            false,
            &[
                "ACOS", "ADDR", "ANNUITY", "ASIN", "ATAN", "CHAR", "CONVERT-CODE", "CONVERT-TO-VARIANT", "COS", "COUNT-CHAR",
                "CURRENT-DATE", "DATE-OF-INTEGER", "DAY-OF-INTEGER", "DISPLAY-OF", "EXCEPTION-FILE", "EXCEPTION-LOCATION",
                "EXCEPTION-STATEMENT", "EXCEPTION-STATUS", "FACTORIAL", "INTEGER", "INTEGER-OF-DATE", "INTEGER-OF-DAY",
                "INTEGER-PART", "LENGTH", "LENGTH-OF-SUBSTRING", "LENGTH-OF-VARIANT", "LOG", "LOG10", "LOWER-CASE", "MAX", "MEAN",
                "MEDIAN", "MIDRANGE", "MIN", "MOD", "NATIONAL-OF", "NUMVAL", "NUMVAL-C", "ORD", "PRESENT-VALUE", "RANDOM",
                "RANGE", "REM", "REVERSE", "SIN", "SQRT", "STANDARD-DEVIATION", "SUBSTRING", "SUM", "TAN", "TRIM",
                "TYPE-OF-PROPERTY", "TYPE-OF-VARIANT", "UPPER-CASE", "VARIANCE", "VARIANT-TO-ALPHANUMERIC", "VARIANT-TO-INTEGER",
                "VARIANT-TO-NUMERIC", "VARIANT-TO-OBJECT", "WHEN-COMPILED",
            ],
            false,
        ),
        _ => None,
    }
}

/// Those of GnuCOBOL 3.2 besides [`OF_1989`], see [`functions_of`].
const OF_GNUCOBOL: &[&str] = &[
    "ABS", "BASECONVERT", "BIT-OF", "BIT-TO-CHAR", "BOOLEAN-OF-INTEGER", "BYTE-LENGTH", "CHAR-NATIONAL", "COMBINED-DATETIME",
    "CONCAT", "CONCATENATE", "CONTENT-LENGTH", "CONTENT-OF", "CONVERT", "CURRENCY-SYMBOL", "DATE-TO-YYYYMMDD",
    "DAY-TO-YYYYDDD", "DISPLAY-OF", "E", "EXCEPTION-FILE", "EXCEPTION-FILE-N", "EXCEPTION-LOCATION", "EXCEPTION-LOCATION-N",
    "EXCEPTION-STATEMENT", "EXCEPTION-STATUS", "EXP", "EXP10", "FIND-STRING", "FORMATTED-CURRENT-DATE", "FORMATTED-DATE",
    "FORMATTED-DATETIME", "FORMATTED-TIME", "FRACTION-PART", "HEX-OF", "HEX-TO-CHAR", "HIGHEST-ALGEBRAIC",
    "INTEGER-OF-BOOLEAN", "INTEGER-OF-FORMATTED-DATE", "LENGTH-AN", "LOCALE-COMPARE", "LOCALE-DATE", "LOCALE-TIME",
    "LOCALE-TIME-FROM-SECONDS", "LOWEST-ALGEBRAIC", "MODULE-CALLER-ID", "MODULE-DATE", "MODULE-FORMATTED-DATE", "MODULE-ID",
    "MODULE-NAME", "MODULE-PATH", "MODULE-SOURCE", "MODULE-TIME", "MONETARY-DECIMAL-POINT", "MONETARY-THOUSANDS-SEPARATOR",
    "NATIONAL-OF", "NUMERIC-DECIMAL-POINT", "NUMERIC-THOUSANDS-SEPARATOR", "NUMVAL-F", "PI", "SECONDS-FROM-FORMATTED-TIME",
    "SECONDS-PAST-MIDNIGHT", "SIGN", "STANDARD-COMPARE", "STORED-CHAR-LENGTH", "SUBSTITUTE", "SUBSTITUTE-CASE",
    "TEST-DATE-YYYYMMDD", "TEST-DAY-YYYYDDD", "TEST-FORMATTED-DATETIME", "TEST-NUMVAL", "TEST-NUMVAL-C", "TEST-NUMVAL-F",
    "TRIM", "YEAR-TO-YYYY",
];

/// Whether a dialect of [`functions_of`] has a function; `None` where that is not known.
fn other_has(functions: &Functions, name: &str) -> Option<bool> {
    let has = (functions.with_1989 && OF_1989.contains(&name)) || functions.more.contains(&name) || functions.more_2.contains(&name);
    if has || functions.complete { Some(has) } else { None }
}

/// Whether a level of Micro Focus is one of 13 to 15, whose books are not here: they are taken to
/// have the 56 of levels 12 and 16, but whether they have one which came after level 12 is not known.
fn mf_without_book(level: Option<&str>) -> Option<u32> {
    level.and_then(cobaltite_rules::micro_focus_level).filter(|l| (13..=15).contains(l))
}

/// Whether a function is one which came after level 12 of Micro Focus.
fn mf_after_12(name: &str) -> bool {
    OF_MF.iter().any(|(l, added)| *l > 12 && added.contains(&name))
}

/// Whether a level of Micro Focus has a function, the latest without one; `None` for a level
/// which is not one of Micro Focus.
fn mf_has(level: Option<&str>, name: &str) -> Option<bool> {
    let level = match level {
        None => u8::MAX,
        Some(l) => cobaltite_rules::micro_focus_level(l).and_then(|l| u8::try_from(l).ok())?,
    };
    Some(OF_MF.iter().filter(|(l, _)| *l <= level).any(|(_, added)| added.contains(&name)))
}

/// Whether a function can have any number of arguments from this one on, so that
/// the subscript ALL can be used there.
fn repeats(name: &str, argument: usize) -> bool {
    match name {
        "CONCATENATE" | "CONCAT" | "MAX" | "MEAN" | "MEDIAN" | "MIDRANGE" | "MIN" | "ORD-MAX" | "ORD-MIN" | "RANGE"
        | "STANDARD-DEVIATION" | "SUM" | "VARIANCE" => true,
        "PRESENT-VALUE" => argument > 0,
        _ => false,
    }
}

/// The form of the sum of as many numbers as a table has.
fn form_of_all(one: Form, every: &Every, most: u32) -> Form {
    let count = every.tables.iter().fold(1u64, |n, t| n.saturating_mul(t.max));
    match count {
        0 | 1 => one,
        _ => {
            let more = (count - 1).ilog10();
            let form = Form { integer: one.integer + more, ..one };
            Form::of_sum(form, form, one.decimals, most)
        }
    }
}

fn elementary(name: &str) -> Option<Elementary> {
    Some(match name {
        "SQRT" => Elementary::SquareRoot,
        "EXP" => Elementary::Exponential,
        "EXP10" => Elementary::PowerOfTen,
        "LOG" => Elementary::Logarithm,
        "LOG10" => Elementary::DecimalLogarithm,
        "SIN" => Elementary::Sine,
        "COS" => Elementary::Cosine,
        "TAN" => Elementary::Tangent,
        "ASIN" => Elementary::ArcSine,
        "ACOS" => Elementary::ArcCosine,
        "ATAN" => Elementary::ArcTangent,
        _ => return None,
    })
}

impl Lowerer<'_> {
    /// Which functions there are depends on both.
    fn dialect_and_version(&self) -> (&str, Option<&str>) {
        let syntax = self.program.settings.rules.syntax.as_deref().unwrap_or_default();
        syntax.split_once(':').map_or((syntax, None), |(d, v)| (d, Some(v)))
    }

    /// [MF] Whether the version set has this intrinsic function; `None` where that is not known, as for one which came after level 12
    /// at the levels 13 to 15. The names of the other dialects, as SUBSTITUTE of GnuCOBOL, are no functions of Micro Focus.
    pub(crate) fn micro_focus_has_function(&self, name: &str) -> Option<bool> {
        let (_, version) = self.dialect_and_version();
        if mf_after_12(name) && mf_without_book(version).is_some() {
            return None;
        }
        mf_has(version, name)
    }

    /// The arguments of the function which a node is.
    pub fn arguments_in(&self, node: &Rc<Tree>) -> Result<Vec<Rc<Tree>>> {
        let mut node = node.clone();
        let function = loop {
            match function_in(&node).or_else(|| self.function_without_word(&node)) {
                Some(f) => break f,
                None => node = only(&node)?,
            }
        };
        Ok(self.call_of_function(&function)?.1)
    }

    /// [MF] The intrinsic function which an identifier is without the word FUNCTION, as the REPOSITORY paragraph names it with
    /// INTRINSIC, or has FUNCTION ALL INTRINSIC (HRLHLHPDF206). Only the name tells it from an item with subscripts.
    fn function_without_word(&self, node: &Rc<Tree>) -> Option<Rc<Tree>> {
        if self.program.settings.rules.functions_by_repository != Some(true) {
            return None;
        }
        let mut node = node.clone();
        while matches!(node.name(), Some("identifier" | "conditionName")) {
            node = only(&node).ok()?;
        }
        let name = match node.name()? {
            "functionWithoutKeyword" => node.child_named("functionName")?,
            "identifier_format2" => {
                let named = node.child_named("qualifiedDataName").filter(|q| !q.has_child("qualifier"))?;
                named.child_named("dataName")?
            }
            _ => return None,
        };
        let is_named = self.outwards().any(|l| l.program.takes_without_function(&upper(&name)));
        // What the program declares by that name is no function: `names_of_functions` refuses it where it is declared, if Micro
        // Focus has the function. One which nothing declares and which Micro Focus does not have is told as such by `function`.
        // Mnemonic names, symbolic characters and the like are declared too; the REPOSITORY paragraph only names a function.
        let is_of_repository = |t: Target| match t.definition {
            Definition::Other(i) => self.outwards().any(|l| l.id == t.program && matches!(l.program.others[i].kind, "intrinsic function" | "function")),
            _ => false,
        };
        let is_declared = || matches!(self.resolved(&name), Ok(Some(t)) if !is_of_repository(t));
        (is_named && !is_declared()).then_some(node)
    }

    /// The name of a function, its arguments, and LEADING or TRAILING after them.
    fn call_of_function(&self, node: &Rc<Tree>) -> Result<(String, Vec<Rc<Tree>>, Option<String>)> {
        // What looks like an item with subscripts: they are the arguments.
        if node.is_node_named("identifier_format2") {
            let named = part(node, "qualifiedDataName")?;
            let subscripts = named.children_named("subscript");
            let arguments = subscripts.iter().map(|s| {
                let direct = only(s)?;
                if direct.is_node_named("directSubscript") { only(&direct) } else { unsupported(node) }
            });
            return Ok((upper(&*part(&named, "dataName")?), arguments.collect::<Result<_>>()?, None));
        }
        let function = if node.is_node_named("functionWithoutKeyword") { node.clone() } else { part(node, "function")? };
        let (mut name, mut arguments, mut side) = (String::new(), Vec::new(), None);
        for p in parts(&function) {
            match p {
                Word::Node(n) if n.is_node_named("functionName") => name = upper(&n),
                Word::Node(n) if n.is_node_named("argument") => arguments.push(only(&n)?),
                Word::Node(n) if n.is_node_named("referenceModifier") && function.is_node_named("functionWithoutKeyword") => {}
                Word::Word(w) if matches!(w.as_str(), "FUNCTION" | "(" | ")") => {}
                Word::Word(w) if matches!(w.as_str(), "LEADING" | "TRAILING") => side = Some(w),
                _ => return unsupported(node),
            }
        }
        Ok((name, arguments, side))
    }

    pub fn function_value(&self, node: &Rc<Tree>) -> Option<Result<Value>> {
        function_in(node).or_else(|| self.function_without_word(node)).map(|f| self.function(&f))
    }

    fn function(&self, node: &Rc<Tree>) -> Result<Value> {
        // [MF] Where the statement can have a DBCS literal, an argument cannot, but of LENGTH and
        // BYTE-LENGTH, see below.
        let before = self.dbcs_literals.replace(None);
        let value = self.function_with_arguments(node);
        self.dbcs_literals.set(before);
        value
    }

    fn function_with_arguments(&self, node: &Rc<Tree>) -> Result<Value> {
        let (name, arguments, side) = self.call_of_function(node)?;
        // The rules which these functions depend on, which may not be known (RM/COBOL has no functions).
        match name.as_str() {
            "ORD" | "CHAR" => self.needs("run.ord-and-char", node)?,
            "NUMVAL-F" | "TEST-NUMVAL-F" => self.needs("run.numval-f-sign", node)?,
            _ => {}
        }
        // Another name, such as FRACTION-PART, is that of a function of the user for IBM:
        // "function-name-1 must be one of the intrinsic function names or a user-defined
        // function name" (Language Reference of Enterprise COBOL 6.4, "Function definitions").
        // These are not executed. Which names are intrinsic depends on the version.
        let (dialect, version) = self.dialect_and_version();
        let has = match dialect {
            "IBM" => Some((ibm_has(version, &name), version.map_or("IBM".to_string(), |v| format!("IBM {v}")))),
            "MF" => Some((mf_has(version, &name), version.map_or("Micro Focus".to_string(), |v| format!("Micro Focus {}", v.strip_prefix("LEVEL-").map_or_else(|| v.to_string(), |level| format!("level {level}")))))),
            d => functions_of(d, version).map(|f| {
                let of = match d {
                    "ISO" => version.map_or("ISO COBOL".to_string(), |v| format!("ISO COBOL {v}")),
                    "GC" => "GnuCOBOL".to_string(),
                    "ACU" => "ACUCOBOL-GT".to_string(),
                    "RM" => "RM/COBOL".to_string(),
                    "ILE" => "ILE COBOL".to_string(),
                    "TANDEM" => "NonStop COBOL".to_string(),
                    "FUJITSU" => version.map_or("NetCOBOL".to_string(), |v| format!("NetCOBOL {v}")),
                    _ => "COBOL2002 of Hitachi".to_string(),
                };
                if other_has(&f, &name).is_none() {
                    let why = match d {
                        "HITACHI" => "its standard functions are in \"COBOL2002 言語 標準仕様編\", which is not published but on CD-ROM",
                        _ => "only the contents of ISO/IEC 1989:2023 are here, and it is taken to have the functions of 2014",
                    };
                    return (None, format!("{of}, as {why}"));
                }
                (other_has(&f, &name), of)
            }),
        };
        if dialect == "MF" && mf_after_12(&name) {
            if let Some(level) = mf_without_book(version) {
                return error(
                    node,
                    format!(
                        "not supported: FUNCTION {name}, as whether Micro Focus level {level} has it is not known: it came after \
                         level 12, and the books of levels 13 to 15 are not here"
                    ),
                );
            }
        }
        // Only these have functions of the user besides the intrinsic ones.
        let of_user = matches!(dialect, "IBM" | "MF" | "GC") || (dialect == "ISO" && version != Some("1985"));
        // The functions of ISO 1985 are those of the amendment of 1989, whose text FIPS PUB 21-3 is;
        // those of 2002 and 2014 are those of their drafts, as the published standards are not here.
        let basis = match (dialect, version) {
            ("ISO", Some("1985")) => "; by ANSI X3.23a-1989, the intrinsic function module, as FIPS PUB 21-3",
            ("ISO", Some("2002")) => "; by its Final Committee Draft (2001), a draft, as the published standard is not here",
            ("ISO", Some("2014")) => {
                "; by its Final Committee Draft 1.0 (2010, SC22 N4561), a draft, as the published standard is not here"
            }
            _ => "",
        };
        match has {
            Some((Some(false), of)) if of_user => {
                return error(node, format!("not supported: FUNCTION {name}, which {of} does not have, as a function of the user{basis}"))
            }
            Some((Some(false), of)) => return error(node, format!("FUNCTION {name}, which {of} does not have{basis}")),
            Some((None, of)) if matches!(dialect, "IBM" | "MF") => {
                return error(node, format!("not supported: FUNCTION {name}, as the functions of {of} are not known"))
            }
            Some((None, of)) => return error(node, format!("not supported: FUNCTION {name}, which is not among the functions known of {of}")),
            _ => {}
        }
        // The U functions count characters of UTF-8 text, which the runtime does not do yet (T0336); the version has
        // them: Micro Focus from level 18 (GUID-B1074B5A), IBM from 5.1.
        if matches!(name.as_str(), "ULENGTH" | "UPOS" | "USUBSTR" | "USUPPLEMENTARY" | "UVALID" | "UWIDTH") {
            let page = if dialect == "MF" { " (Micro Focus from level 18, GUID-B1074B5A)" } else { "" };
            return error(node, format!("not supported: FUNCTION {name}, a function of UTF-8 text{page}, which is not executed yet"));
        }
        let count = |n: usize| {
            if arguments.len() == n { Ok(()) } else { error(node, format!("{name} needs {n} arguments")) }
        };
        let text = |function: TextFunction| -> Result<Value> {
            let (mut texts, mut numbers) = (Vec::new(), Vec::new());
            let takes_national = matches!(
                function,
                TextFunction::UpperCase
                    | TextFunction::LowerCase
                    | TextFunction::Reverse
                    | TextFunction::Trim { .. }
                    | TextFunction::Maximum
                    | TextFunction::Minimum
            );
            if function == TextFunction::Character {
                count(1)?;
                numbers.push(self.integer(&arguments[0], &name)?);
            } else {
                for (i, a) in arguments.iter().enumerate() {
                    texts.push(match self.every(a).filter(|_| repeats(&name, i)) {
                        Some(every) => {
                            let every = every?;
                            // For the same checks as for one of them.
                            if !(takes_national && every.place.kind.is_national()) {
                                self.characters_of(Operand::Item(every.place.clone()), a)?;
                            }
                            Given::Every(every)
                        }
                        None if takes_national => Given::One(self.characters_with_national(a)?),
                        None => Given::One(self.characters(a)?),
                    });
                }
            }
            let mut usages = texts.iter().map(|t| match t {
                Given::One(o) => o.is_national(),
                Given::Every(e) => e.place.kind.is_national(),
            });
            let is_national = usages.next().unwrap_or(false);
            if usages.any(|u| u != is_national) {
                return error(node, format!("the arguments of {name} have to be all national, or none"));
            }
            if matches!(function, TextFunction::ExceptionStatus | TextFunction::ExceptionFile) {
                self.asks_exceptions.set(true);
            }
            match function {
                TextFunction::CurrentDate | TextFunction::WhenCompiled => count(0)?,
                TextFunction::ExceptionStatus | TextFunction::ExceptionFile | TextFunction::ModuleId | TextFunction::ModuleCaller => count(0)?,
                TextFunction::ModuleDate | TextFunction::ModuleTime | TextFunction::ModuleFormatted => count(0)?,
                TextFunction::Concatenate if !texts.is_empty() => {}
                TextFunction::Substitute { .. } if texts.len() >= 3 && texts.len() % 2 == 1 => {}
                TextFunction::Substitute { .. } => return error(node, format!("{name} needs a text and then pairs of them")),
                TextFunction::Maximum | TextFunction::Minimum => {}
                TextFunction::TrimCharacter => count(2)?,
                _ => count(1)?,
            }
            // As cobc 3.2 has it.
            let is_whole = matches!(
                function,
                TextFunction::ExceptionStatus
                    | TextFunction::ExceptionFile
                    | TextFunction::ModuleId
                    | TextFunction::ModuleCaller
                    | TextFunction::ModuleDate
                    | TextFunction::ModuleTime
                    | TextFunction::ModuleFormatted
            );
            if is_whole && node.child_named("referenceModifier").is_some() {
                return error(node, format!("{name} cannot have reference modification"));
            }
            let part = self.part_of_result(node, is_national)?;
            Ok(Value::Operand(Operand::Function(Box::new(TextCall { function, arguments: texts, numbers, part, is_national }))))
        };
        match (name.as_str(), side.as_deref()) {
            ("CURRENT-DATE", None) => return text(TextFunction::CurrentDate),
            ("WHEN-COMPILED", None) => return text(TextFunction::WhenCompiled),
            // Only known for GnuCOBOL.
            ("EXCEPTION-STATUS", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ExceptionStatus),
            ("EXCEPTION-FILE", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ExceptionFile),
            ("EXCEPTION-STATEMENT" | "EXCEPTION-LOCATION", None) => {
                return error(node, format!("not supported: {name}, as what it gives depends on the options of the compiler"));
            }
            ("MODULE-ID", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleId),
            ("MODULE-CALLER-ID", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleCaller),
            ("MODULE-DATE", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleDate),
            ("MODULE-TIME", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleTime),
            ("MODULE-FORMATTED-DATE", None) if self.rules.has_gnucobol_statuses => return text(TextFunction::ModuleFormatted),
            ("MODULE-PATH" | "MODULE-SOURCE", None) => {
                return error(node, format!("not supported: {name}, as what it gives depends on the computer"));
            }
            ("LOCALE-COMPARE" | "LOCALE-DATE" | "LOCALE-TIME" | "LOCALE-TIME-FROM-SECONDS", None) => {
                return error(node, format!("not supported: {name}, as what it gives depends on the locale of the computer"));
            }
            ("CHAR", None) => return text(TextFunction::Character),
            ("CONCATENATE" | "CONCAT", None) => return text(TextFunction::Concatenate),
            ("SUBSTITUTE", None) => return text(TextFunction::Substitute { any_case: false }),
            ("SUBSTITUTE-CASE", None) => return text(TextFunction::Substitute { any_case: true }),
            ("HEX-TO-CHAR", None) => return text(TextFunction::OfHexadecimal),
            ("BIT-TO-CHAR", None) => return text(TextFunction::OfBits),
            ("HEX-OF" | "BIT-OF", None) => {
                count(1)?;
                let function = if name == "HEX-OF" { TextFunction::Hexadecimal } else { TextFunction::Bits };
                let bytes = self.stored_bytes(&arguments[0])?;
                return self.text_call(node, function, vec![Given::One(bytes)], Vec::new());
            }
            ("FORMATTED-DATE" | "FORMATTED-TIME" | "FORMATTED-DATETIME" | "FORMATTED-CURRENT-DATE", None) => {
                return self.formatted(node, &name, &arguments);
            }
            ("NATIONAL-OF" | "DISPLAY-OF", None) => {
                if self.is_ebcdic() {
                    return error(node, crate::ebcdic::not_yet("national items"));
                }
                let call = self.converted(node, &name, &arguments)?;
                let part = self.part_of_result(node, call.is_national)?;
                return Ok(Value::Operand(Operand::Function(Box::new(TextCall { part, ..call }))));
            }
            ("UPPER-CASE", None) => return text(TextFunction::UpperCase),
            ("LOWER-CASE", None) => return text(TextFunction::LowerCase),
            ("REVERSE", None) => return text(TextFunction::Reverse),
            // TRIM of ACUCOBOL-GT trims both ends, and has no LEADING or TRAILING (Appendix F of extend 11.0).
            ("TRIM", Some(_)) if dialect == "ACU" => return error(node, "FUNCTION TRIM of ACUCOBOL-GT has no LEADING or TRAILING"),
            // ACUCOBOL-GT: "FUNCTION TRIM (argument-1, [argument-2])", argument-2 "the character to be
            // trimmed from the start and end" (the TRIM Function, Appendix F of extend 11.0).
            ("TRIM", None) if dialect == "ACU" && arguments.len() == 2 => return text(TextFunction::TrimCharacter),
            ("TRIM", side) => return text(TextFunction::Trim { start: side != Some("TRAILING"), end: side != Some("LEADING") }),
            _ => {}
        }
        if side.is_some() || node.has_child("referenceModifier") {
            return unsupported(node);
        }
        if let "INTEGER-OF-FORMATTED-DATE" | "SECONDS-FROM-FORMATTED-TIME" | "TEST-FORMATTED-DATETIME" = name.as_str() {
            count(2)?;
            let format = self.format(&arguments[0])?;
            let (function, is_possible, digits) = match name.as_str() {
                "INTEGER-OF-FORMATTED-DATE" => (NumberFunction::IntegerOfFormatted(format), format.date.is_some(), (7, 0)),
                "SECONDS-FROM-FORMATTED-TIME" => (NumberFunction::SecondsOfFormatted(format), format.time.is_some(), (5, 9)),
                _ => (NumberFunction::FormattedError(format), true, (2, 0)),
            };
            if !is_possible {
                return error(&arguments[0], format!("this is not a format for {name}"));
            }
            let text = Some(self.characters(&arguments[1])?);
            let form = Form { integer: digits.0, decimals: digits.1 };
            let call = NumberCall { function, text, numbers: Vec::new(), texts: Vec::new(), form };
            let call = Expression::Function(Box::new(call));
            let is_day = matches!(function, NumberFunction::IntegerOfFormatted(_));
            return Ok(Value::Expression(if is_day { self.day(call, Operator::Add, node) } else { call }));
        }
        if let "HIGHEST-ALGEBRAIC" | "LOWEST-ALGEBRAIC" = name.as_str() {
            count(1)?;
            return self.extreme_value(&arguments[0], name == "LOWEST-ALGEBRAIC").map(|n| Value::Expression(Expression::Number(n)));
        }
        // Those with characters.
        if matches!(name.as_str(), "LENGTH" | "BYTE-LENGTH" | "ORD" | "NUMVAL" | "NUMVAL-C" | "TEST-NUMVAL" | "TEST-NUMVAL-C")
            || matches!(name.as_str(), "NUMVAL-F" | "TEST-NUMVAL-F" | "STORED-CHAR-LENGTH")
        {
            let with_currency = name.ends_with("-C");
            if !(with_currency && arguments.len() == 2) {
                count(1)?;
            }
            let mut texts = Vec::new();
            if with_currency {
                texts.push(Given::One(match arguments.get(1) {
                    Some(sign) => self.narrow_characters(sign)?,
                    None => self.currency_sign(node)?,
                }));
            }
            if let ("LENGTH" | "BYTE-LENGTH", Some(n)) = (name.as_str(), self.register_length(&arguments[0], &name)?) {
                return Ok(self.known_length(n));
            }
            let mut dbcs_literal = false;
            let operand = match name.as_str() {
                // [MF] Also a DBCS literal (HRLHLHDBCS01S014) or NCHAR literal (lhedbc01.htm "Category of NCHAR
                // Literals"): BYTE-LENGTH gives its bytes, LENGTH is `micro_focus_dbcs_length`.
                "LENGTH" | "BYTE-LENGTH" => {
                    let before = self.dbcs_literals.replace(Some(false));
                    let measured = self.measured(&arguments[0]);
                    dbcs_literal = self.dbcs_literals.replace(before) == Some(true);
                    measured?
                }
                _ if name.contains("NUMVAL") => self.narrow_characters(&arguments[0])?,
                _ => self.characters(&arguments[0])?,
            };
            let form = |integer, decimals| Form { integer, decimals };
            let (function, form) = match name.as_str() {
                "LENGTH" | "BYTE-LENGTH" => {
                    // For IBM "an elementary data item of any class except DBCS" (p. 583 of the Language
                    // Reference of Enterprise COBOL 6.4); for Micro Focus one of any class (HRLHLHPDF70O).
                    if name == "LENGTH" && operand.is_dbcs() && operand.dbcs_space().is_none() {
                        return error(node, "LENGTH cannot have DBCS characters as its argument");
                    }
                    if name == "LENGTH" {
                        if let Some(length) = self.micro_focus_dbcs_length(&operand, dbcs_literal, node)? {
                            return Ok(match length {
                                Expression::Number(n) if self.rules.length_digits.is_none() => self.known_length(n),
                                e => Value::Expression(e),
                            });
                        }
                    }
                    let length = if name == "LENGTH" && operand.is_national() {
                        self.national_length(operand, node)
                    } else {
                        self.length(operand, node)
                    };
                    return Ok(match length? {
                        Expression::Number(n) if self.rules.length_digits.is_none() => self.known_length(n),
                        e => Value::Expression(e),
                    });
                }
                "ORD" => (NumberFunction::Ord, form(3, 0)),
                "STORED-CHAR-LENGTH" => (NumberFunction::StoredLength, form(9, 0)),
                // What it can have at most.
                _ => {
                    // [MF] The comma and the point change places (HRLHLHPDF710, HRLHLHPDF711, GUID-5166B535).
                    let comma = self.program.pictures.decimal_point_is_comma;
                    if comma && !self.rules.numval_has_comma {
                        return unsupported(node);
                    }
                    if name == "NUMVAL-F" {
                        (NumberFunction::NumvalFloat { comma }, form(18, 12))
                    } else if name == "TEST-NUMVAL-F" {
                        (NumberFunction::NumvalFloatError { comma }, form(9, 0))
                    } else if name.starts_with("TEST") {
                        (NumberFunction::NumvalError { comma }, form(9, 0))
                    } else {
                        (NumberFunction::Numval { comma }, form(18, 12))
                    }
                }
            };
            let call = NumberCall { function, text: Some(operand), numbers: Vec::new(), texts, form };
            return Ok(Value::Expression(Expression::Function(Box::new(call))));
        }
        let of_texts = match name.as_str() {
            "MAX" => Some((TextFunction::Maximum, None)),
            "MIN" => Some((TextFunction::Minimum, None)),
            "ORD-MAX" => Some((TextFunction::Maximum, Some(NumberFunction::PlaceOfMaximum))),
            "ORD-MIN" => Some((TextFunction::Minimum, Some(NumberFunction::PlaceOfMinimum))),
            _ => None,
        };
        if let Some((function, place)) = of_texts.filter(|_| arguments.first().is_some_and(|a| self.is_text(a))) {
            if let Some(a) = arguments.iter().find(|a| !self.is_text(a)) {
                return error(a, format!("the arguments of {name} have to be all numbers or all characters"));
            }
            let Value::Operand(Operand::Function(call)) = text(function)? else { unreachable!("gives characters") };
            return Ok(match place {
                None => Value::Operand(Operand::Function(call)),
                Some(function) => {
                    let form = Form { integer: 9, decimals: 0 };
                    let call = NumberCall { function, text: None, numbers: Vec::new(), texts: call.arguments, form };
                    Value::Expression(Expression::Function(Box::new(call)))
                }
            });
        }
        // Before the arguments are found to be no numbers.
        if !OF_NUMBERS.contains(&name.as_str()) && elementary(&name).is_none() {
            return unsupported(node);
        }
        let mut numbers = Vec::new();
        let mut forms = Vec::new();
        let mut summands = Vec::new();
        let mut values = Vec::new();
        for (i, a) in arguments.iter().enumerate() {
            let every = self.every(a).filter(|_| repeats(&name, i)).transpose()?;
            let value = match &every {
                Some(every) => Value::Operand(Operand::Item(every.place.clone())),
                None => self.value(a)?,
            };
            let e = self.computed_of(value, a)?;
            self.computed_argument(&e, a)?;
            // [MF] Reached only where the policy accepts UAR001: a function with a COMP-2 argument is itself COMP-2
            // (HRLHLHCLANU038), a format which the register of 40 digits of UAR001 does not give it.
            if self.rules.precision == Precision::Forty && crate::operands::has_floating_item(&e) {
                return error(a, format!("not supported: a function of {} with a COMP-1 or COMP-2 argument: such a function is COMP-2 if an argument is COMP-2 and it is not defined to return an integer (HRLHLHCLANU038), a format which point UAR001 does not choose, and the other functions with such an argument are not taken with that point yet", name));
            }
            if computes(&e, &[Operator::Power]) {
                return error(a, "not supported: an exponent which is not an integer literal from 1 to 100, in an argument of a function");
            }
            values.push((e, every));
        }
        // IBM takes the most decimals of all arguments for each of them, the
        // inner-dmax of its Programming Guide: 3 / 2 is 1.50 in REM(3 / 2, .75).
        let wanted = values.iter().map(|(e, _)| crate::operands::decimals(e)).max().unwrap_or(0);
        let most = most_digits(&self.rules);
        for (mut e, every) in values {
            let form = shape(&mut e, wanted, most);
            self.host_arithmetic(&e, node)?;
            // It does not matter, but it is not an integer.
            let form = if has_floating(&e) { Form { integer: 18, decimals: 12 } } else { form };
            forms.push(form);
            summands.push(every.as_ref().map_or(form, |every| form_of_all(form, every, most)));
            numbers.push(every.map_or(Given::One(e), Given::Every));
        }
        let is_integer = forms.iter().all(|f| f.decimals == 0);
        let integers = |n: usize| {
            count(n)?;
            if is_integer { Ok(()) } else { error(node, format!("{name} needs integers")) }
        };
        let widest = Form {
            integer: forms.iter().map(|f| f.integer).max().unwrap_or(0),
            decimals: forms.iter().map(|f| f.decimals).max().unwrap_or(0),
        };
        let sum = summands.iter().copied().reduce(|a, b| Form::of_sum(a, b, widest.decimals, most)).unwrap_or(widest);
        let digits = |integer| Form { integer, decimals: 0 };
        // There can be more. It matters only for what IBM has in fixed point.
        let float = Form { integer: 18, decimals: 12 };
        let has_float = numbers.iter().any(|n| match n {
            Given::One(e) => e.is_float(),
            Given::Every(e) => e.place.is_float(),
        });
        let some = || if numbers.is_empty() { count(1) } else { Ok(()) };
        let (function, form) = match name.as_str() {
            "ABS" => (NumberFunction::Absolute, count(1).map(|_| widest)?),
            "INTEGER" => (NumberFunction::Integer, count(1).map(|_| digits(if has_float { MAX_DIGITS } else { widest.integer + 1 }))?),
            "INTEGER-PART" => (NumberFunction::IntegerPart, count(1).map(|_| digits(if has_float { MAX_DIGITS } else { widest.integer }))?),
            "MOD" => (NumberFunction::Modulo, integers(2).map(|_| widest)?),
            "REM" => (NumberFunction::Remainder, count(2).map(|_| widest)?),
            "MAX" => (NumberFunction::Maximum, some().map(|_| widest)?),
            "MIN" => (NumberFunction::Minimum, some().map(|_| widest)?),
            "SUM" => (NumberFunction::Sum, some().map(|_| sum)?),
            "RANGE" => (NumberFunction::Range, some().map(|_| Form { integer: widest.integer + 1, ..widest })?),
            "ORD-MAX" => (NumberFunction::PlaceOfMaximum, some().map(|_| digits(9))?),
            "ORD-MIN" => (NumberFunction::PlaceOfMinimum, some().map(|_| digits(9))?),
            "FACTORIAL" => (NumberFunction::Factorial, integers(1).map(|_| digits(most))?),
            "INTEGER-OF-DATE" => (NumberFunction::IntegerOfDate, integers(1).map(|_| digits(7))?),
            "DATE-OF-INTEGER" => (NumberFunction::DateOfInteger, integers(1).map(|_| digits(8))?),
            "INTEGER-OF-DAY" => (NumberFunction::IntegerOfDay, integers(1).map(|_| digits(7))?),
            "DAY-OF-INTEGER" => (NumberFunction::DayOfInteger, integers(1).map(|_| digits(7))?),
            "TEST-DATE-YYYYMMDD" => (NumberFunction::DateError, integers(1).map(|_| digits(1))?),
            "TEST-DAY-YYYYDDD" => (NumberFunction::DayError, integers(1).map(|_| digits(1))?),
            "YEAR-TO-YYYY" | "DATE-TO-YYYYMMDD" | "DAY-TO-YYYYDDD" => {
                if !(1..=3).contains(&numbers.len()) {
                    return error(node, format!("{name} needs 1 to 3 arguments"));
                }
                integers(numbers.len())?;
                let (rest, n) = match name.as_str() {
                    "YEAR-TO-YYYY" => (1, 4),
                    "DATE-TO-YYYYMMDD" => (10000, 8),
                    _ => (1000, 7),
                };
                (NumberFunction::FullYear { rest }, digits(n))
            }
            "SIGN" => (NumberFunction::Sign, count(1).map(|_| digits(1))?),
            "FRACTION-PART" => (NumberFunction::FractionPart, count(1).map(|_| Form { integer: 0, ..widest })?),
            "SECONDS-PAST-MIDNIGHT" => (NumberFunction::Seconds, count(0).map(|_| Form { integer: 5, decimals: 2 })?),
            "COMBINED-DATETIME" if forms.first().is_some_and(|f| f.decimals > 0) => {
                return error(node, "COMBINED-DATETIME needs an integer for the date");
            }
            "COMBINED-DATETIME" if self.has_lilian_dates(node) => {
                return error(node, "not supported: COMBINED-DATETIME with INTDATE(LILIAN)");
            }
            "COMBINED-DATETIME" => {
                (NumberFunction::CombinedDateTime, count(2).map(|_| Form { integer: 7, decimals: forms[1].decimals + 5 })?)
            }
            // [MF] The pages give the numbers themselves (HRLHLHPDF715, HRLHLHPDF70F).
            "PI" | "E" if self.rules.precision == Precision::Forty => {
                count(0)?;
                let digits = if name == "PI" { 3_141_592_653_589_793_238 } else { 2_718_281_828_459_045_235 };
                return Ok(Value::Expression(Expression::Number(Decimal::new(digits, 18))));
            }
            "PI" => (NumberFunction::Pi, count(0).map(|_| float)?),
            "E" => {
                count(0)?;
                numbers.push(Given::One(Expression::Number(Decimal::new(1, 0))));
                (NumberFunction::Elementary(Elementary::Exponential), float)
            }
            "MEAN" => (NumberFunction::Mean, some().map(|_| float)?),
            "MEDIAN" => (NumberFunction::Median, some().map(|_| float)?),
            "MIDRANGE" => (NumberFunction::Midrange, some().map(|_| float)?),
            "VARIANCE" => (NumberFunction::Variance, some().map(|_| float)?),
            "STANDARD-DEVIATION" => (NumberFunction::StandardDeviation, some().map(|_| float)?),
            "ANNUITY" if forms.get(1).is_some_and(|f| f.decimals > 0) => {
                return error(node, "ANNUITY needs an integer for the periods");
            }
            "ANNUITY" => (NumberFunction::Annuity, count(2).map(|_| float)?),
            "PRESENT-VALUE" if numbers.len() < 2 => return error(node, "PRESENT-VALUE needs a rate and amounts"),
            "PRESENT-VALUE" => (NumberFunction::PresentValue, float),
            "RANDOM" if numbers.is_empty() => (NumberFunction::Random, float),
            "RANDOM" => (NumberFunction::Random, integers(1).map(|_| float)?),
            _ => match elementary(&name) {
                Some(e) => (NumberFunction::Elementary(e), count(1).map(|_| float)?),
                None => return unsupported(node),
            },
        };
        if function.is_approximate() && self.rules.precision == Precision::Forty {
            let place = format!("not supported: {name}, as it is not known which digits it has for Micro Focus");
            if let Err(text) = self.decide("UAR012", &place) {
                return error(node, text);
            }
        }
        let takes_day = matches!(function, NumberFunction::DateOfInteger | NumberFunction::DayOfInteger);
        if let (true, true, [Given::One(day)]) = (self.has_lilian_dates(node), takes_day, &mut numbers[..]) {
            *day = self.day(std::mem::replace(day, Expression::Number(Decimal::ZERO)), Operator::Subtract, node);
        }
        let call = Expression::Function(Box::new(NumberCall { function, text: None, numbers, texts: Vec::new(), form }));
        Ok(Value::Expression(match function {
            NumberFunction::IntegerOfDate | NumberFunction::IntegerOfDay => self.day(call, Operator::Add, node),
            _ => call,
        }))
    }

    /// INTDATE(LILIAN) for the statement of this function: "$SET: 任意" of Micro Focus (HRCDRHCDIR3S).
    fn has_lilian_dates(&self, node: &Tree) -> bool {
        self.program.settings_at(node).rules.run.has_lilian_dates.unwrap_or(self.rules.has_lilian_dates)
    }

    /// The other number for the same day: day 1 of INTDATE(LILIAN) is 15 October 1582, that of
    /// INTDATE(ANSI) 1 January 1601.
    fn day(&self, day: Expression, operator: Operator, node: &Tree) -> Expression {
        if !self.has_lilian_dates(node) {
            return day;
        }
        let mut day = binary(operator, day, Expression::Number(Decimal::new(6653, 0)));
        shape(&mut day, 0, most_digits(&self.rules));
        day
    }

    /// The characters of the literal of the part `which` (`sign` or `symbol`) of a CURRENCY SIGN clause.
    fn sign_literal(&self, clause: &Rc<Tree>, which: &str, node: &Rc<Tree>) -> Result<Vec<u8>> {
        match part(&part(clause, which)?, "literal").and_then(|l| self.literal(&l))? {
            Operand::Text(t) => Ok(t),
            _ => unsupported(node),
        }
    }

    /// What NUMVAL-C takes for the currency sign if it is not told.
    fn currency_sign(&self, node: &Rc<Tree>) -> Result<Operand> {
        let mut clauses = Vec::new();
        for l in self.outwards() {
            if clauses.is_empty() {
                all_below(&l.program.node, "currencySignIs", &mut clauses);
            }
        }
        let sign = match clauses.as_slice() {
            // In the characters of the program, as a literal is.
            [] => self.alphanumeric_bytes_of(&self.program.settings.currency.unwrap_or('$').to_string(), node)?,
            // With PICTURE SYMBOL: for Micro Focus the currency string of the program (HRLHLHPDF711), for IBM
            // "the currency symbol specified for the program" (NUMVAL-C in the Language Reference of
            // Enterprise COBOL 6.4, p. 607). Others do not tell.
            [clause] if clause.has_child("symbol") && self.is_micro_focus() => self.sign_literal(clause, "sign", node)?,
            [clause] if clause.has_child("symbol") && self.program.settings.rules.syntax.as_deref().unwrap_or_default().split(':').next() == Some("IBM") => self.sign_literal(clause, "symbol", node)?,
            [clause] if clause.has_child("symbol") => {
                return error(node, "not supported: the currency sign of a program with PICTURE SYMBOL, if the function has no argument for it, as the manual does not tell whether it is the currency string or the symbol");
            }
            [clause] => self.sign_literal(clause, "sign", node)?,
            _ => return error(node, "the function needs a currency sign, as the program has more than one"),
        };
        Ok(Operand::Text(sign))
    }

    fn text_call(&self, node: &Rc<Tree>, function: TextFunction, arguments: Vec<Given<Operand>>, numbers: Vec<Expression>) -> Result<Value> {
        let part = self.part_of_result(node, false)?;
        Ok(Value::Operand(Operand::Function(Box::new(TextCall { function, arguments, numbers, part, is_national: false }))))
    }

    fn part_of_result(&self, node: &Rc<Tree>, is_national: bool) -> Result<Option<crate::Part>> {
        let Some(m) = node.child_named("referenceModifier") else { return Ok(None) };
        Ok(Some(crate::Part { width: if is_national { 2 } else { 1 }, ..self.modifier(&m)? }))
    }

    /// An argument of which the characters have to be a number.
    fn narrow_characters(&self, node: &Rc<Tree>) -> Result<Operand> {
        let operand = self.characters_with_national(node)?;
        Ok(if operand.is_national() { display_of(operand) } else { operand })
    }

    /// In national characters, where one beyond U+FFFF is two.
    fn national_length(&self, of: Operand, node: &Tree) -> Result<Expression> {
        Ok(match self.length(of, node)? {
            Expression::Number(n) => Expression::Number(Decimal::new(n.value / 2, 0)),
            Expression::Function(call) => {
                Expression::Function(Box::new(NumberCall { function: NumberFunction::NationalLength, ..*call }))
            }
            other => other,
        })
    }

    /// [MF] FUNCTION LENGTH of an item of class DBCS or NCHAR, or of a DBCS or NCHAR literal (`literal`, as
    /// `dbcs_literals` told), or none for any other argument. See docs/evidence/README.md#length-nchar-t0443.
    ///
    /// - An item counts its characters: "except where otherwise stated, the length of the data item for all purposes is
    ///   the number of" its N, B, / and 0, each "one 2-byte character position" (Net Express 5.1 WP1 lhedbc01.htm;
    ///   HRLHLHEDBC01; COBOL 3.2 additional-topics-45), and of its G and B under DBCS (lhdbcs01.htm, HRLHLHDBCS01S010);
    ///   AMC white paper 074 (MFWPV3-2402-00MFB) counts "２バイト文字項目" in characters too.
    /// - A literal is the point UNC020: the Returned Values of LENGTH name only an alphanumeric and a national literal
    ///   (HRLHLHPDF70O, lhpdf70o.htm), and the chapters of DBCS and NCHAR tell only where these literals can be used.
    /// - COBOL 3.2: "For MF only: It must not be DBCS" (Language Reference, Issue 14, "LENGTH",
    ///   language-reference-48.htm), so an item or literal of class DBCS is an error; NCHAR items count characters.
    fn micro_focus_dbcs_length(&self, operand: &Operand, literal: bool, node: &Tree) -> Result<Option<Expression>> {
        let is_item = operand.dbcs_space().is_some();
        if !literal && !is_item {
            return Ok(None);
        }
        let is_nchar_item = matches!(operand, Operand::Item(p) if matches!(*p.kind, Kind::Dbcs(_, _, Some(_))));
        let is_nchar_literal = literal && self.program.settings.nchar;
        let at_3_2 = self.program.settings.rules.syntax.as_deref() == Some("MF:COBOL-3.2");
        if at_3_2 && ((is_item && !is_nchar_item) || (literal && !is_nchar_literal)) {
            return error(
                node,
                "LENGTH cannot have an item or literal of class DBCS as its argument in Micro Focus COBOL 3.2: \"For MF only: It must not \
                 be DBCS\" (COBOL 3.2 Language Reference, Issue 14, \"LENGTH\", language-reference-48.htm)",
            );
        }
        if literal {
            let place = "not supported: FUNCTION LENGTH of a DBCS or NCHAR literal, as no page tells whether it counts characters or bytes: the \
                         Returned Values of LENGTH name only an \"alphanumeric literal\" and a \"national literal\" (HRLHLHPDF70O; lhpdf70o.htm of \
                         Net Express 5.1 WP1), and the chapters of DBCS and NCHAR tell only where these literals can be used \
                         (HRLHLHDBCS01S014; lhedbc01.htm \"Category of NCHAR Literals\")";
            let Operand::Text(t) = operand else { return unsupported(node) };
            return match self.decide("UNC020", place) {
                Ok("characters") => Ok(Some(Expression::Number(Decimal::new((t.len() / 2) as i128, 0)))),
                Ok(_) => Ok(Some(Expression::Number(Decimal::new(t.len() as i128, 0)))),
                Err(text) => error(node, text),
            };
        }
        self.national_length(operand.clone(), node).map(Some)
    }

    /// The argument of HEX-OF and BIT-OF, whatever it is.
    fn stored_bytes(&self, node: &Rc<Tree>) -> Result<Operand> {
        match self.operand(node)? {
            Operand::Number(n, digits) if n.scale == 0 && !n.is_negative() => {
                Ok(Operand::Text(format!("{:0width$}", n.value, width = digits as usize).into_bytes()))
            }
            Operand::Number(..) | Operand::Figurative(_) => unsupported(node),
            operand => Ok(operand),
        }
    }

    /// The literal with the format of a date or time.
    fn format(&self, node: &Rc<Tree>) -> Result<DateTimeFormat> {
        let Operand::Text(text) = self.operand(node)? else {
            return error(node, "the format has to be a literal");
        };
        let format = std::str::from_utf8(&text).ok().and_then(DateTimeFormat::new);
        format.map_or_else(|| error(node, "this is not a format of dates and times"), Ok)
    }

    fn formatted(&self, node: &Rc<Tree>, name: &str, arguments: &[Rc<Tree>]) -> Result<Value> {
        let needs = |what: &str| error(node, format!("{name} needs {what}"));
        let Some((first, arguments)) = arguments.split_first() else { return needs("a format") };
        let format = self.format(first)?;
        let (has_date, has_time) = (name != "FORMATTED-TIME", name != "FORMATTED-DATE");
        if format.date.is_some() != has_date || format.time.is_some() != has_time {
            return error(first, format!("this is not a format for {name}"));
        }
        if name == "FORMATTED-CURRENT-DATE" {
            return if arguments.is_empty() {
                self.text_call(node, TextFunction::Formatted(format), Vec::new(), Vec::new())
            } else {
                needs("only a format")
            };
        }
        let least = usize::from(has_date) + usize::from(has_time);
        if arguments.len() < least || arguments.len() > least + usize::from(has_time) {
            return needs("a format, then the date, the seconds or both, and then at most an offset");
        }
        // IBM does not allow it, for GnuCOBOL it does not matter.
        if arguments.len() > least && format.time.is_some_and(|t| t.zone == Zone::Local) && self.rules.is_limited() {
            return error(&arguments[least], "the format has no offset");
        }
        let zero = || Expression::Number(Decimal::ZERO);
        let mut arguments = arguments.iter();
        let mut next = || arguments.next().expect("is there");
        let day = if has_date { self.day(self.integer(next(), name)?, Operator::Subtract, node) } else { zero() };
        let seconds = if has_time { self.number_of(self.value(next())?, first)? } else { zero() };
        let offset = arguments.next().map_or_else(|| Ok(zero()), |a| self.integer(a, name))?;
        self.text_call(node, TextFunction::Formatted(format), Vec::new(), vec![day, seconds, offset])
    }

    /// The largest or smallest number which an item can have.
    fn extreme_value(&self, node: &Rc<Tree>, smallest: bool) -> Result<Decimal> {
        let Operand::Item(p) = self.operand(node)? else { return unsupported(node) };
        let Kind::Number(n) = &*p.kind else { return unsupported(node) };
        let largest =
            if n.holds_bytes() { (1i128 << (p.size * 8 - usize::from(n.signed))) - 1 } else { 10i128.pow(n.digits) - 1 };
        let value = match smallest {
            false => largest,
            true if !n.signed => 0,
            true if n.holds_bytes() => -largest - 1,
            true => -largest,
        };
        Ok(Decimal::new(value, n.scale))
    }

    /// Whether an argument is characters. What is wrong with it is found later.
    fn is_text(&self, argument: &Rc<Tree>) -> bool {
        let every = self.every(argument).and_then(Result::ok).map(|e| Value::Operand(Operand::Item(e.place)));
        match every.map_or_else(|| self.value(argument), Ok) {
            Ok(Value::Operand(Operand::Item(p))) => {
                !matches!(&*p.kind, Kind::Number(_) | Kind::Floating(_)) && !matches!(&*p.kind, Kind::Edited(e) if e.is_numeric)
            }
            Ok(Value::Operand(Operand::Text(_) | Operand::National(_) | Operand::Function(_))) => true,
            Ok(Value::Operand(Operand::Figurative(f))) => f != Figurative::Zero,
            _ => false,
        }
    }

    /// An argument which has to be an integer.
    fn integer(&self, node: &Rc<Tree>, function: &str) -> Result<Expression> {
        let mut e = self.integer_of(self.value(node)?, node)?;
        self.computed_argument(&e, node)?;
        if has_floating(&e) {
            return error(node, format!("not supported: a function of {}, which is in floating point", upper(node)));
        }
        if computes(&e, &[Operator::Power]) {
            return error(node, "not supported: an exponent which is not an integer literal from 1 to 100, in an argument of a function");
        }
        let wanted = crate::operands::decimals(&e);
        if shape(&mut e, wanted, most_digits(&self.rules)).decimals > 0 { error(node, format!("{function} needs integers")) } else { Ok(e) }
    }

    /// The bytes of something, known now if it always has as many.
    pub fn length(&self, of: Operand, node: &Tree) -> Result<Expression> {
        let known = match &of {
            Operand::Item(p) if p.part.is_none() && !p.varies() => p.size,
            Operand::Text(t) | Operand::National(t) => t.len(),
            Operand::Item(_) | Operand::Function(_) => {
                let form = Form { integer: 9, decimals: 0 };
                let call = NumberCall { function: NumberFunction::Length, text: Some(of), numbers: Vec::new(), texts: Vec::new(), form };
                return Ok(Expression::Function(Box::new(call)));
            }
            Operand::Number(..) | Operand::Figurative(_) => return unsupported(node),
        };
        Ok(Expression::Number(Decimal::new(known as i128, 0)))
    }

    /// LENGTH OF or ADDRESS OF as the argument of LENGTH or BYTE-LENGTH: as many
    /// bytes as an address, 4 with LP(32) and 8 with LP(64), says the Language
    /// Reference of Enterprise COBOL ("LENGTH OF"). cobc 3.2 refuses both. None
    /// if the argument is something else.
    fn register_length(&self, node: &Rc<Tree>, function: &str) -> Result<Option<Decimal>> {
        let is_length = self.length_of(node).is_some();
        if !is_length && !matches!(self.value(node), Ok(Value::Address(Address::Of(_)))) {
            return Ok(None);
        }
        self.needs("run.pointers", node)?;
        if self.rules.has_gnucobol_pointers() {
            return error(node, format!("{} cannot be the argument of {function}", upper(node)));
        }
        let Some(size) = self.address_size() else { return error(node, "the length of addresses is not known") };
        Ok(Some(Decimal::new(size as i128, 0)))
    }

    fn known_length(&self, n: Decimal) -> Value {
        let digits = self.rules.length_digits.unwrap_or(n.value.to_string().len() as u32);
        Value::Operand(Operand::Number(n, digits))
    }

    /// `LENGTH OF X`, which the grammar takes for a literal or an integer.
    pub fn length_of(&self, literal: &Rc<Tree>) -> Option<Result<Value>> {
        let itself = || Some(literal.clone()).filter(|n| n.is_node_named("lengthOf"));
        let of = itself().or_else(|| literal.descendant(&["literalValue", "numericLiteral"])).or_else(|| literal.child_named("numericLiteral"))?;
        let item = of.child_named("identifier")?;
        if !upper(&of).starts_with("LENGTH OF ") && !upper(&of).starts_with("LENGTH IN ") {
            return Some(unsupported(literal));
        }
        let measured = match self.acu_length(&item) {
            Ok(Some(o)) => Ok(o),
            Ok(None) => self.measured(&item),
            Err(e) => Err(e),
        };
        let length = measured.and_then(|o| self.length(o, literal));
        Some(length.map(|e| match e {
            Expression::Number(n) => self.known_length(n),
            e => Value::Expression(e),
        }))
    }

    /// With ACU, LENGTH OF an item of a table needs no subscripts, and that of a
    /// table without its own subscript is the whole table: of "03 my-table occurs 20
    /// times" with "05 my-element-1 pic x(10)" and "05 my-element-2 pic 99", "MOVE
    /// LENGTH OF my-element-1" is MOVE 10, "MOVE LENGTH OF my-table" MOVE 240, and
    /// "MOVE LENGTH OF my-table(1)" MOVE 12, says the chapter on the extensions of
    /// ACUCOBOL-GT (GUID-E09B1605, "LENGTH OF 式"). The subscripts left out are
    /// taken as 1, as the size does not depend on them. None if it is not that.
    fn acu_length(&self, item: &Rc<Tree>) -> Result<Option<Operand>> {
        if !self.program.settings.acu {
            return Ok(None);
        }
        let name = self.name(item)?;
        if name.modifier.is_some() {
            return Ok(None);
        }
        let Some(Target { program, definition: Definition::Item(id) }) = self.resolved(&name.node)? else { return Ok(None) };
        let Some((up, owner)) = self.around(program) else { return Ok(None) };
        let tables = owner.tables(id)?.len();
        if name.subscripts.len() >= tables {
            return Ok(None);
        }
        let mut subscripts = self.subscripts(&name.subscripts)?;
        let is_table = owner.program.items[id].occurs.is_some();
        let needs = if is_table { tables - 1 } else { tables };
        while subscripts.len() < needs {
            subscripts.push(Expression::Number(Decimal::new(1, 0)));
        }
        let place = match is_table {
            true => owner.whole_table(id, &name.node, subscripts)?.0,
            false => owner.place_of(Some(Definition::Item(id)), &name.node, subscripts)?,
        };
        Ok(Some(Operand::Item(self.seen(place, up))))
    }

    /// DISPLAY of LENGTH OF an item of which the length varies, such as XML-TEXT. It
    /// is shown as that of one which does not, with the digits of `length-digits`.
    /// None if it is not such an item, or if there are no such digits.
    pub fn shown_varying_length(&mut self, node: &Rc<Tree>, s: &Tree) -> Result<Option<Operand>> {
        let Some(length) = self.length_of(node) else { return Ok(None) };
        let (Value::Expression(e), Some(digits)) = (length?, self.rules.length_digits) else { return Ok(None) };
        let number = Number { repr: Repr::Binary, signed: false, ..Number::counter(digits) };
        let place = Place { kind: Rc::new(Kind::Number(number)), ..self.counter("LENGTH OF", digits) };
        self.assign(place.clone(), e, s);
        Ok(Some(self.shown(Operand::Item(place))))
    }

    // -- ACCEPT --------------------------------------------------------------

    /// [MF] INDD: an ACCEPT of format 1 without FROM or from SYSIN reads a file (HRCDRHCDIR3O).
    fn records_or_file(&mut self, s: &Rc<Tree>) -> Result<Input> {
        match self.program.settings.indd.clone() {
            Some(directive) => Ok(Input::File(self.file_of_directive("INDD", &directive, "ACCEPT", s)?)),
            None => Ok(Input::Records),
        }
    }

    /// [MF] OUTDD: the file to which `what`, a DISPLAY without UPON or upon SYSOUT, writes (HRCDRHCDIR4Z), and how many characters go into a
    /// record. No page tells the layout of a record of R (UDI030); with 121 characters, one is not of the text (article 11694 of
    /// community.rocketsoftware.com).
    pub(crate) fn output_file(&mut self, what: &str, s: &Rc<Tree>) -> Result<Option<(FileId, usize)>> {
        let Some(directive) = self.program.settings.outdd.clone() else { return Ok(None) };
        let told = cobaltite_rules::options::StatementFile::of(&directive, "SYSOUT", &self.program.settings.rules);
        if !told.is_lines {
            let dialect = match self.program.settings.mf_dialect {
                "" => String::new(),
                dialect => format!(" after DIALECT\"{dialect}\""),
            };
            let place = format!(
                "not supported: {what} with {directive}, with which it writes to a file (HRCDRHCDIR4Z) whose records of R no manual lays out; with OUTDD\"{} 132 L\"{dialect} it \
                 writes lines, and with NOOUTDD{dialect} it uses the terminal",
                told.name
            );
            if let Err(text) = self.decide("UDI030", &place) {
                return error(s, text);
            }
        }
        let size = told.size.unwrap_or(crate::OUTPUT_LINE);
        let width = if !told.is_lines && size == crate::CONTROLLED { size - 1 } else { size };
        Ok(Some((self.file_of_directive("OUTDD", &directive, "DISPLAY", s)?, width)))
    }

    pub fn accept(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let phrase = match nodes(s).as_slice() {
            [p] => p.clone(),
            [p, end] if end.is_node_named("end") => p.clone(),
            _ => return unsupported(s),
        };
        if self.accept_on_screen(&phrase, s, context)? || self.accept_from_outside(&phrase, s, context)? {
            return Ok(());
        }
        let inner = nodes(&phrase);
        let Some(target) = inner.first() else { return unsupported(s) };
        if phrase.is_node_named("acceptMessageCount") {
            return self.message_count(target, s);
        }
        let from = match (phrase.name().unwrap_or_default(), inner.get(1)) {
            ("acceptScreenFormat", None) if upper(&phrase) == upper(target) => self.records_or_file(s)?,
            ("acceptFromMnemonic", Some(name)) if inner.len() == 2 => match self.device(name)?.as_str() {
                "SYSIN" => self.records_or_file(s)?,
                // The page of INDD does not name it.
                "SYSIPT" => Input::Records,
                "STDIN" | "CONSOLE" | "ALTERNATE-CONSOLE" => Input::Line,
                _ => return unsupported(s),
            },
            ("acceptFromOther", None) if self.rules.screens == crate::Screens::GnuCobol && upper(&phrase).ends_with("FROM ESCAPE KEY") => Input::EscapeKey,
            ("acceptFromDate", None) => {
                let words = parts(&phrase).into_iter().filter_map(|p| if let Word::Word(w) = p { Some(w) } else { None });
                match words.collect::<Vec<_>>().join(" ").as_str() {
                    "FROM DATE" => Input::Date,
                    "FROM DATE YYYYMMDD" => Input::LongDate,
                    "FROM DAY" => Input::Day,
                    "FROM DAY YYYYDDD" => Input::LongDay,
                    "FROM DAY-OF-WEEK" => Input::DayOfWeek,
                    "FROM TIME" => Input::Time,
                    _ => return unsupported(s),
                }
            }
            _ => return unsupported(s),
        };
        if matches!(from, Input::Line | Input::Records) {
            self.needs("run.accept", s)?;
        }
        let to = self.changed(target)?;
        // Of Micro Focus: "DBCS data can be entered only if identifier is of class DBCS" (HRLHLHDBCS11), but no
        // page tells what a shorter line is padded with.
        match *to.kind {
            // NCHAR: in format 1 "SBCS data is not converted to DBCS data", and for NCHAR-EDITED there is "no validation,
            // conversion or justification" (HRLHLHEDBC0V), but no page tells what a shorter line is padded with.
            Kind::Dbcs(Some(_), _, Some(_)) => {
                return error(
                    s,
                    format!(
                        "not supported: ACCEPT for {}, which is of class NCHAR: the page says only that characters of one byte typed are not \
                         converted (HRLHLHEDBC0V), not what a shorter line is padded with",
                        to.name
                    ),
                );
            }
            Kind::Dbcs(Some(_), ..) => {
                return error(s, format!("not supported: ACCEPT for {}, which has DBCS characters, as no page tells what a shorter line is padded with (HRLHLHDBCS11)", to.name));
            }
            Kind::Dbcs(None, ..) => return error(s, format!("not supported: ACCEPT for {}, which has DBCS characters", to.name)),
            _ => {}
        }
        if to.kind.is_national() && matches!(from, Input::Line | Input::Records | Input::File(_)) {
            return self.accept_national(to, from, s);
        }
        let is_long = to.size > Input::RECORD && !self.rules.accepts_numbers;
        let from = if from == Input::Records && !is_long { Input::Line } else { from };
        match &*to.kind {
            // Numbers do not have that many characters.
            _ if from == Input::Records => {}
            // A line is put into it as it is.
            Kind::Number(_) if from == Input::Line && self.rules.accepts_numbers => {}
            Kind::Number(n) if matches!(from, Input::Line | Input::File(_)) && !matches!(n.repr, Repr::Zoned(_)) => {
                return error(s, format!("{} has to have USAGE DISPLAY here", to.name));
            }
            Kind::Floating(_) if matches!(from, Input::Line | Input::File(_)) => {
                return error(s, format!("not supported: ACCEPT for {}, which is in floating point", to.name));
            }
            // Its characters are put into it as they are: `changed` has refused pointers, references to objects and bit items.
            _ if matches!(from, Input::File(_)) => {}
            kind => check_move(&Operand::Number(Decimal::ZERO, 1), &to.name, kind, target)?,
        }
        self.add(Operation::Accept { to, from }, s);
        Ok(())
    }

    /// Only what comes from the console is converted. Anything else would have
    /// to be in UTF-16, which does not have lines as other files do.
    fn accept_national(&mut self, to: Place, from: Input, s: &Rc<Tree>) -> Result<()> {
        // The longest message of the console.
        const LONGEST: usize = 114;
        let is_text = matches!(&*to.kind, Kind::National | Kind::RightNational);
        if from != Input::Line || !is_text || to.size > 2 * LONGEST {
            let only = format!("only FROM CONSOLE, and for items of category national with up to {LONGEST} characters");
            return error(s, format!("not supported: ACCEPT for {}, which has national characters: {only}", to.name));
        }
        let message = self.temporary("(message)", LONGEST);
        self.add(Operation::Accept { to: message.clone(), from: Input::Line }, s);
        // To the left, whatever its description is.
        let to = Place { kind: Rc::new(Kind::National), ..to };
        self.add(Operation::Move { from: Operand::Item(message), to: vec![to] }, s);
        Ok(())
    }

    /// What DISPLAY shows of a literal.
    pub fn shown_literal(&self, node: &Rc<Tree>) -> Result<Operand> {
        if self.floating_literal(node).is_some() {
            return error(node, "not supported: DISPLAY of a floating-point literal");
        }
        // [MF] A DBCS literal can be where an alphanumeric one can (HRLHLHDBCS01S014): its bytes are shown.
        Ok(match self.value_or_dbcs_literal(node)?.0 {
            Value::Operand(Operand::Number(n, digits)) if self.length_of(node).is_some() => {
                Operand::Text(format!("{:0width$}", n.value, width = digits as usize).bytes().map(cobaltite_runtime::charset::local).collect())
            }
            // As it is written.
            Value::Operand(Operand::Number(n, _)) => {
                if self.rules.shown.follows_micro_focus() && (n.scale > 0 || text_of(node).starts_with(['+', '-'])) {
                    let place = "not supported: DISPLAY of a literal which is not only digits, as it is not known what is shown";
                    return error(node, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("UAR002", &self.program.settings.rules.unspecified), place));
                }
                // [MF] HRLHLHCLANU014F002 does not tell what DISPLAY shows of H"nn".
                if !self.program.settings.acu && text_of(node).to_uppercase().starts_with("H") {
                    return error(node, "not supported: DISPLAY of a hexadecimal numeric literal, as HRLHLHCLANU014F002 does not tell what is shown");
                }
                // An octal literal shows its number in decimal digits, measured with cobc 3.2.
                // So do those of ACU in binary, octal or hexadecimal, as they become a number.
                let is_other = text_of(node).starts_with('%') || (self.program.settings.acu && text_of(node).contains('#'));
                let mut text = if is_other { n.value.to_string() } else { text_of(node) };
                if crate::style(&self.rules) == cobaltite_runtime::Style::DigitsAndSign && n.scale > 0 {
                    text.retain(|c| !matches!(c, '.' | ','));
                }
                Operand::Text(text.bytes().map(cobaltite_runtime::charset::local).collect())
            }
            Value::Operand(o) => o,
            Value::Expression(_) | Value::Address(_) => return unsupported(node),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Every name any list of this file knows, to check that a dialect has no name besides those
    /// of its source.
    fn every_name() -> BTreeSet<&'static str> {
        let mut all: BTreeSet<&str> = OF_1989.iter().chain(OF_ISO2002).chain(OF_ISO2014).chain(OF_GNUCOBOL).copied().collect();
        all.extend(OF_MF.iter().flat_map(|(_, names)| names.iter().copied()));
        for d in ["ACU", "ILE", "TANDEM", "FUJITSU", "HITACHI"] {
            let f = functions_of(d, None).unwrap();
            all.extend(f.more.iter().chain(f.more_2).copied());
        }
        all
    }

    /// The functions of a version of ISO are exactly those of its source: each has it, and no
    /// other name which this file knows.
    fn exactly(version: &str, source: &[(&str, &str)]) {
        let f = functions_of("ISO", Some(version)).unwrap();
        assert!(f.complete, "ISO:{version}");
        let names: BTreeSet<&str> = source.iter().map(|(_, n)| *n).collect();
        assert_eq!(names.len(), source.len(), "ISO:{version}: a name twice in the source");
        for (section, name) in source {
            assert_eq!(other_has(&f, name), Some(true), "ISO:{version}: {section} {name}");
        }
        for name in every_name().difference(&names) {
            assert_eq!(other_has(&f, name), Some(false), "ISO:{version}: {name} is not in the source");
        }
    }

    /// ISO 1985 with its amendment: the 42 functions of ANSI X3.23a-1989, the Intrinsic Function
    /// Module, sections 2.5 to 2.46 of its text as FIPS PUB 21-3 (Table 1, pp. A-30 to A-32;
    /// reference/iso/fips-21-3-ansi-x3.23a-1989.pdf).
    #[test]
    fn iso_1985_functions_are_the_42_of_x3_23a_1989_sections_2_5_to_2_46_fips_21_3() {
        let source = [
            ("2.5", "ACOS"), ("2.6", "ANNUITY"), ("2.7", "ASIN"), ("2.8", "ATAN"), ("2.9", "CHAR"), ("2.10", "COS"),
            ("2.11", "CURRENT-DATE"), ("2.12", "DATE-OF-INTEGER"), ("2.13", "DAY-OF-INTEGER"), ("2.14", "FACTORIAL"),
            ("2.15", "INTEGER"), ("2.16", "INTEGER-OF-DATE"), ("2.17", "INTEGER-OF-DAY"), ("2.18", "INTEGER-PART"),
            ("2.19", "LENGTH"), ("2.20", "LOG"), ("2.21", "LOG10"), ("2.22", "LOWER-CASE"), ("2.23", "MAX"), ("2.24", "MEAN"),
            ("2.25", "MEDIAN"), ("2.26", "MIDRANGE"), ("2.27", "MIN"), ("2.28", "MOD"), ("2.29", "NUMVAL"), ("2.30", "NUMVAL-C"),
            ("2.31", "ORD"), ("2.32", "ORD-MAX"), ("2.33", "ORD-MIN"), ("2.34", "PRESENT-VALUE"), ("2.35", "RANDOM"),
            ("2.36", "RANGE"), ("2.37", "REM"), ("2.38", "REVERSE"), ("2.39", "SIN"), ("2.40", "SQRT"),
            ("2.41", "STANDARD-DEVIATION"), ("2.42", "SUM"), ("2.43", "TAN"), ("2.44", "UPPER-CASE"), ("2.45", "VARIANCE"),
            ("2.46", "WHEN-COMPILED"),
        ];
        assert_eq!(source.len(), 42);
        exactly("1985", &source);
    }

    /// ISO 2014: the 87 functions of clause 15 of its Final Committee Draft 1.0 (2010, SC22 N4561;
    /// reference/iso/iso-iec-fcd-1989-2010-sc22-n4561.pdf), 15.7 (ABS) to 15.93 (YEAR-TO-YYYY): the 76
    /// of the Final Committee Draft of 2001 and 11 more.
    #[test]
    fn iso_2014_functions_are_the_87_of_n4561_clause_15() {
        let source = [
            ("15.7", "ABS"), ("15.8", "ACOS"), ("15.9", "ANNUITY"), ("15.10", "ASIN"), ("15.11", "ATAN"),
            ("15.12", "BOOLEAN-OF-INTEGER"), ("15.13", "BYTE-LENGTH"), ("15.14", "CHAR"), ("15.15", "CHAR-NATIONAL"),
            ("15.16", "COMBINED-DATETIME"), ("15.17", "COS"), ("15.18", "CURRENT-DATE"), ("15.19", "DATE-OF-INTEGER"),
            ("15.20", "DATE-TO-YYYYMMDD"), ("15.21", "DAY-OF-INTEGER"), ("15.22", "DAY-TO-YYYYDDD"), ("15.23", "DISPLAY-OF"),
            ("15.24", "E"), ("15.25", "EXCEPTION-FILE"), ("15.26", "EXCEPTION-FILE-N"), ("15.27", "EXCEPTION-LOCATION"),
            ("15.28", "EXCEPTION-LOCATION-N"), ("15.29", "EXCEPTION-STATEMENT"), ("15.30", "EXCEPTION-STATUS"), ("15.31", "EXP"),
            ("15.32", "EXP10"), ("15.33", "FACTORIAL"), ("15.34", "FORMATTED-CURRENT-DATE"), ("15.35", "FORMATTED-DATE"),
            ("15.36", "FORMATTED-DATETIME"), ("15.37", "FORMATTED-TIME"), ("15.38", "FRACTION-PART"),
            ("15.39", "HIGHEST-ALGEBRAIC"), ("15.40", "INTEGER"), ("15.41", "INTEGER-OF-BOOLEAN"), ("15.42", "INTEGER-OF-DATE"),
            ("15.43", "INTEGER-OF-DAY"), ("15.44", "INTEGER-OF-FORMATTED-DATE"), ("15.45", "INTEGER-PART"), ("15.46", "LENGTH"),
            ("15.47", "LOCALE-COMPARE"), ("15.48", "LOCALE-DATE"), ("15.49", "LOCALE-TIME"), ("15.50", "LOCALE-TIME-FROM-SECONDS"),
            ("15.51", "LOG"), ("15.52", "LOG10"), ("15.53", "LOWER-CASE"), ("15.54", "LOWEST-ALGEBRAIC"), ("15.55", "MAX"),
            ("15.56", "MEAN"), ("15.57", "MEDIAN"), ("15.58", "MIDRANGE"), ("15.59", "MIN"), ("15.60", "MOD"),
            ("15.61", "NATIONAL-OF"), ("15.62", "NUMVAL"), ("15.63", "NUMVAL-C"), ("15.64", "NUMVAL-F"), ("15.65", "ORD"),
            ("15.66", "ORD-MAX"), ("15.67", "ORD-MIN"), ("15.68", "PI"), ("15.69", "PRESENT-VALUE"), ("15.70", "RANDOM"),
            ("15.71", "RANGE"), ("15.72", "REM"), ("15.73", "REVERSE"), ("15.74", "SECONDS-FROM-FORMATTED-TIME"),
            ("15.75", "SECONDS-PAST-MIDNIGHT"), ("15.76", "SIGN"), ("15.77", "SIN"), ("15.78", "SQRT"),
            ("15.79", "STANDARD-COMPARE"), ("15.80", "STANDARD-DEVIATION"), ("15.81", "SUM"), ("15.82", "TAN"),
            ("15.83", "TEST-DATE-YYYYMMDD"), ("15.84", "TEST-DAY-YYYYDDD"), ("15.85", "TEST-FORMATTED-DATETIME"),
            ("15.86", "TEST-NUMVAL"), ("15.87", "TEST-NUMVAL-C"), ("15.88", "TEST-NUMVAL-F"), ("15.89", "TRIM"),
            ("15.90", "UPPER-CASE"), ("15.91", "VARIANCE"), ("15.92", "WHEN-COMPILED"), ("15.93", "YEAR-TO-YYYY"),
        ];
        assert_eq!(source.len(), 87);
        exactly("2014", &source);
        // The 11 which it adds to the Final Committee Draft of 2001 (OF_1989 and OF_ISO2002).
        let added: BTreeSet<&str> =
            source.iter().map(|(_, n)| *n).filter(|n| !OF_1989.contains(n) && !OF_ISO2002.contains(n)).collect();
        assert_eq!(added, OF_ISO2014.iter().copied().collect());
    }

    /// The functions which the change histories of COBOL2002 of Hitachi name as added in an edition
    /// before 04-70 are among those known of it, as its one version here is 04-70 (3021-3-605-60):
    /// 付録C of 3020-3-D45-Q0 (GD450576.HTM): COUNT-CHAR, DISPLAY-OF, LENGTH-OF-SUBSTRING,
    /// NATIONAL-OF and SUBSTRING with 03-05 (3020-3-D45-P0, Windows); 付録D of 3021-3-605-60
    /// (GD450588.HTM): CONVERT-CODE with 04-60 on Linux (x64) (3021-3-605-40). Of the other changes
    /// there, those of 04-00 (3021-3-605-10: COUNT-CHAR, LENGTH-OF-SUBSTRING and SUBSTRING in EUC)
    /// and 04-70 (3021-3-605-50: DISPLAY-OF and NATIONAL-OF with -FunctionECSup) change what they
    /// do, not which functions there are.
    #[test]
    fn hitachi_functions_by_edition_gd450576_gd450588() {
        let f = functions_of("HITACHI", None).unwrap();
        for (edition, name) in [
            ("03-05", "COUNT-CHAR"),
            ("03-05", "DISPLAY-OF"),
            ("03-05", "LENGTH-OF-SUBSTRING"),
            ("03-05", "NATIONAL-OF"),
            ("03-05", "SUBSTRING"),
            ("04-60", "CONVERT-CODE"),
        ] {
            assert_eq!(other_has(&f, name), Some(true), "{name}, added with {edition}");
        }
    }
}
