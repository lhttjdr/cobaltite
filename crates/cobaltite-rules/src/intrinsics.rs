//! Which intrinsic functions each version of a dialect has, by its manuals.

use crate::Rules;

/// What the version of the dialect in whose syntax a program is written tells of a function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intrinsic {
    /// Whether it has it; `None` where that is not known.
    pub has: Option<bool>,
    /// Whose functions they are, for messages.
    pub of: String,
    /// Whether the functions of the version are known at all.
    pub knows_version: bool,
    /// Whether another name can be that of a function of the user.
    pub functions_of_user: bool,
    /// What the list rests on, if that is not the published manual: what ends a message.
    pub basis: &'static str,
}

impl Rules {
    /// Whether the dialect has the intrinsic function `name`, in upper case; `None` for a dialect whose functions are not listed.
    pub fn intrinsic(&self, name: &str) -> Option<Intrinsic> {
        let (dialect, version) = self.dialect_for_texts();
        let (has, of) = match dialect {
            "IBM" => (ibm_has(version, name), version.map_or("IBM".to_string(), |v| format!("IBM {v}"))),
            "MF" => {
                let level = |v: &str| v.strip_prefix("LEVEL-").map_or_else(|| v.to_string(), |level| format!("level {level}"));
                (mf_has(version, name), version.map_or("Micro Focus".to_string(), |v| format!("Micro Focus {}", level(v))))
            }
            d => {
                let has = other_has(&functions_of(d, version)?, name);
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
                let why = match d {
                    "HITACHI" => "its standard functions are in \"COBOL2002 言語 標準仕様編\", which is not published but on CD-ROM",
                    _ => "only the contents of ISO/IEC 1989:2023 are here, and it is taken to have the functions of 2014",
                };
                (has, if has.is_none() { format!("{of}, as {why}") } else { of })
            }
        };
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
        Some(Intrinsic {
            has,
            of,
            knows_version: has.is_some() || !matches!(dialect, "IBM" | "MF"),
            // Only these have functions of the user besides the intrinsic ones.
            functions_of_user: matches!(dialect, "IBM" | "MF" | "GC") || (dialect == "ISO" && version != Some("1985")),
            basis,
        })
    }

    /// [MF] Whether no book tells if the version has the function `name`: see `mf_not_told`.
    pub fn intrinsic_not_told(&self, name: &str) -> bool {
        let (dialect, version) = self.dialect_for_texts();
        dialect == "MF" && mf_not_told(version, name)
    }
}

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
    // ED23 on amc.rocketsoftware.co.jp; level 18 adds the U functions, below), 3.0 and 4.0 (19). Levels 13 to
    // 15 have them as well, and none of level 18 or later (docs/evidence/micro-focus.md, mf-functions-13-15).
    (11, &["DATE-TO-YYYYMMDD", "DAY-TO-YYYYDDD", "YEAR-TO-YYYY"]),
    // Net Express 6.0 (level 14) and every later one: the two boolean functions, which have pages of their own (lhpdf910
    // and lhpdf911 of REUZE Developer 6.0d; HRLHLHPDF910 and HRLHLHPDF911 of Enterprise Developer 2.1 and Visual COBOL
    // 2.3 Update 2, 3.0 and 5.0) but no line in the table HRLHLHPDF795. Level 12 has no page of them, and no book of
    // level 13 is here, see `mf_not_told`.
    (14, OF_MF_BOOLEANS),
    // Visual COBOL and Enterprise Developer 2.2 Update 2 and 2.3 (level 18): the U functions on alphabetic and
    // alphanumeric arguments of UTF-8 text, "argument-1 must be alphabetic or alphanumeric, and must contain valid
    // UTF-8 encoded characters" (ULENGTH, GUID-B1074B5A, and its siblings of ED22U2; the page of ED21, ED22 and
    // ED22U1 answers 404). The table HRLHLHPDF795 of those books does not list them, but their pages are there; 6.0
    // (21) adds national and UTF-8 arguments (GUID-60E2DD1E). Search record: docs/evidence/micro-focus.md, mf-pic-u.
    (18, &["ULENGTH", "UPOS", "USUBSTR", "USUPPLEMENTARY", "UVALID", "UWIDTH"]),
    // 6.0 and 7.0. TEST-DATE-YYYYMMDD and TEST-DAY-YYYYDDD came with 7.0.
    (
        21,
        &[
            "BIT-OF", "BIT-TO-CHAR", "BYTE-LENGTH", "HEX-OF", "HEX-TO-CHAR", "NUMVAL-F", "TEST-DATE-YYYYMMDD",
            "TEST-DAY-YYYYDDD", "TEST-NUMVAL", "TEST-NUMVAL-C", "TEST-NUMVAL-F", "TRIM",
        ],
    ),
    // 8.0 to 11.0, and Visual COBOL 12.0, of level 24 ("11.0 or later", LANGLEVEL of its Directives),
    // whose 87 functions (the topics "The ... Function" of "Definitions of Functions") are those of
    // the levels up to this one. CONTENT-OF is in the English books of 9.0, 10.0, 11.0 and 12.0
    // (kew1743704933291, wpy1743377411352, o_GZPB6PEF9gVt0muRAFfg, y~fFqtRQA14gm2szGiazCQ) and in
    // the Japanese book of 9.0 (GUID-75E60AA5); the Japanese books of 10.0 and 11.0 lack it, and so
    // do the books of 8.0 and earlier.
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

/// The functions of Micro Focus with items of class boolean.
const OF_MF_BOOLEANS: &[&str] = &["BOOLEAN-OF-INTEGER", "INTEGER-OF-BOOLEAN"];

/// Whether no book tells if a level of Micro Focus has a function: level 13 (Net Express 5.1 WS2), whose books are not
/// here, for the two which level 14 has and level 12 does not have.
fn mf_not_told(level: Option<&str>, name: &str) -> bool {
    OF_MF_BOOLEANS.contains(&name) && level.and_then(crate::micro_focus_level) == Some(13)
}

/// Whether a level of Micro Focus has a function, the latest without one; `None` for a level
/// which is not one of Micro Focus.
fn mf_has(level: Option<&str>, name: &str) -> Option<bool> {
    let level = match level {
        None => u8::MAX,
        Some(l) => crate::micro_focus_level(l).and_then(|l| u8::try_from(l).ok())?,
    };
    Some(OF_MF.iter().filter(|(l, _)| *l <= level).any(|(_, added)| added.contains(&name)))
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

    /// What a program is told of a function by the syntax of its rules.
    #[test]
    fn intrinsics_by_the_syntax_of_the_rules() {
        let at = |syntax: Option<&str>, name: &str| Rules { syntax: syntax.map(String::from), ..Rules::default() }.intrinsic(name);
        let told = |syntax: &str, name: &str| at(Some(syntax), name).map(|i| (i.has, i.of, i.knows_version, i.functions_of_user));
        assert_eq!(at(None, "SUM"), None);
        assert_eq!(told("XYZ", "SUM"), None);
        for (syntax, name, has, of, knows, of_user) in [
            ("IBM", "UUID4", Some(true), "IBM", true, true),
            ("IBM:4.2", "UUID4", Some(false), "IBM 4.2", true, true),
            ("IBM:3.4", "SUM", None, "IBM 3.4", false, true),
            ("MF", "TRIM", Some(true), "Micro Focus", true, true),
            ("MF:LEVEL-12", "TRIM", Some(false), "Micro Focus level 12", true, true),
            ("MF:VC-6.0", "TRIM", Some(true), "Micro Focus VC-6.0", true, true),
            ("ISO:1985", "ABS", Some(false), "ISO COBOL 1985", true, false),
            ("ISO:2002", "ABS", Some(true), "ISO COBOL 2002", true, true),
            ("RM", "SUM", Some(false), "RM/COBOL", true, false),
            ("ACU", "TRIM", Some(true), "ACUCOBOL-GT", true, false),
        ] {
            assert_eq!(told(syntax, name), Some((has, of.to_string(), knows, of_user)), "{syntax} {name}");
        }
        let of = |syntax: &str| told(syntax, "NO-SUCH").unwrap().1;
        assert!(of("ISO:2023").starts_with("ISO COBOL 2023, as only the contents") && of("HITACHI").starts_with("COBOL2002 of Hitachi, as its standard"));
        let not_told = |syntax: &str, name: &str| Rules { syntax: Some(syntax.into()), ..Rules::default() }.intrinsic_not_told(name);
        for (syntax, name, expected) in [
            ("MF:LEVEL-13", "BOOLEAN-OF-INTEGER", true), ("MF:LEVEL-13", "TRIM", false), ("MF:LEVEL-12", "BOOLEAN-OF-INTEGER", false),
            ("MF:LEVEL-14", "INTEGER-OF-BOOLEAN", false), ("MF", "INTEGER-OF-BOOLEAN", false),
        ] {
            assert_eq!(not_told(syntax, name), expected, "{syntax} {name}");
        }
        assert_eq!(told("MF:LEVEL-14", "TRIM").unwrap().0, Some(false));
        assert_eq!(told("MF:LEVEL-14", "INTEGER-OF-BOOLEAN").unwrap().0, Some(true));
    }
}
