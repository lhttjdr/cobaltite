//! The functions of SQL in expressions of PL/SQL ("SQL Functions in PL/SQL Expressions", LR 23, ch. 2;
//! the functions of chapter 7 of the SQL Language Reference 23): the character functions, the
//! numeric functions and the NULL-related ones, as Oracle Database Free 23.26 gives them, which the
//! cases of tests/cases/functions.toml tell. Their arguments and results are those of the package
//! STANDARD of PL/SQL: a CHAR argument gives a VARCHAR2, but for COALESCE and NULLIF, which give the
//! argument as it is (measured: UPPER(C) = 'AB' is FALSE for C CHAR(5) := 'ab', COALESCE(C, 'x') = 'ab'
//! TRUE).
//!
//! A child of `run`, whose evaluator, compiler and errors it uses.

use regex::{Regex, RegexBuilder};

use crate::case_map;
use crate::math;

use super::*;
use crate::datetime::{days_from_civil, days_in_month, DateTime};

/// The functions of this module, with the least and the most number of their arguments (`None`: any
/// number from the least). SQLCODE and SQLERRM are of the exceptions, MOD and TO_CHAR, TO_NUMBER,
/// TO_DATE and TO_TIMESTAMP of `run`.
const FUNCTIONS: &[(&str, usize, Option<usize>)] = &[
    ("UPPER", 1, Some(1)),
    ("LOWER", 1, Some(1)),
    ("INITCAP", 1, Some(1)),
    ("NLS_UPPER", 1, Some(2)),
    ("NLS_LOWER", 1, Some(2)),
    ("NLS_INITCAP", 1, Some(2)),
    ("NLSSORT", 1, Some(2)),
    ("NLS_CHARSET_NAME", 1, Some(1)),
    ("NLS_CHARSET_ID", 1, Some(1)),
    ("NLS_CHARSET_DECL_LEN", 2, Some(2)),
    ("LENGTH", 1, Some(1)),
    ("SUBSTR", 2, Some(3)),
    ("INSTR", 2, Some(4)),
    ("LTRIM", 1, Some(2)),
    ("RTRIM", 1, Some(2)),
    ("TRIM", 1, Some(1)),
    ("LPAD", 2, Some(3)),
    ("RPAD", 2, Some(3)),
    ("REPLACE", 2, Some(3)),
    ("CONCAT", 2, Some(2)),
    ("TRANSLATE", 3, Some(3)),
    ("CHR", 1, Some(1)),
    ("ASCII", 1, Some(1)),
    ("NCHR", 1, Some(1)),
    ("SOUNDEX", 1, Some(1)),
    ("COMPOSE", 1, Some(1)),
    ("DECOMPOSE", 1, Some(2)),
    ("NVL", 2, Some(2)),
    ("NANVL", 2, Some(2)),
    ("TO_BINARY_FLOAT", 1, Some(3)),
    ("TO_BINARY_DOUBLE", 1, Some(3)),
    ("NVL2", 3, Some(3)),
    ("COALESCE", 2, None),
    ("NULLIF", 2, Some(2)),
    ("GREATEST", 1, None),
    ("LEAST", 1, None),
    ("ABS", 1, Some(1)),
    ("SIGN", 1, Some(1)),
    ("CEIL", 1, Some(1)),
    ("FLOOR", 1, Some(1)),
    ("ROUND", 1, Some(2)),
    ("TRUNC", 1, Some(2)),
    ("POWER", 2, Some(2)),
    ("REMAINDER", 2, Some(2)),
    ("SQRT", 1, Some(1)),
    ("EXP", 1, Some(1)),
    ("LN", 1, Some(1)),
    ("LOG", 2, Some(2)),
    ("SIN", 1, Some(1)),
    ("COS", 1, Some(1)),
    ("TAN", 1, Some(1)),
    ("ASIN", 1, Some(1)),
    ("ACOS", 1, Some(1)),
    ("ATAN", 1, Some(1)),
    ("ATAN2", 2, Some(2)),
    ("SINH", 1, Some(1)),
    ("COSH", 1, Some(1)),
    ("TANH", 1, Some(1)),
    ("BITAND", 2, Some(2)),
    ("REVERSE", 1, Some(1)),
    ("HEXTORAW", 1, Some(1)),
    ("RAWTOHEX", 1, Some(1)),
    ("ASCIISTR", 1, Some(1)),
    ("UNISTR", 1, Some(1)),
    ("LENGTHB", 1, Some(1)),
    ("LENGTHC", 1, Some(1)),
    ("LENGTH2", 1, Some(1)),
    ("LENGTH4", 1, Some(1)),
    ("SUBSTRB", 2, Some(3)),
    ("SUBSTRC", 2, Some(3)),
    ("SUBSTR2", 2, Some(3)),
    ("SUBSTR4", 2, Some(3)),
    ("INSTRB", 2, Some(4)),
    ("INSTRC", 2, Some(4)),
    ("INSTR2", 2, Some(4)),
    ("INSTR4", 2, Some(4)),
    ("REGEXP_LIKE", 2, Some(3)),
    ("REGEXP_COUNT", 2, Some(4)),
    ("REGEXP_INSTR", 2, Some(7)),
    ("REGEXP_SUBSTR", 2, Some(6)),
    ("REGEXP_REPLACE", 2, Some(6)),
    ("ADD_MONTHS", 2, Some(2)),
    ("LAST_DAY", 1, Some(1)),
    ("MONTHS_BETWEEN", 2, Some(2)),
    ("NEXT_DAY", 2, Some(2)),
    ("TZ_OFFSET", 1, Some(1)),
    ("FROM_TZ", 2, Some(2)),
    ("SYS_EXTRACT_UTC", 1, Some(1)),
    ("EMPTY_CLOB", 0, Some(0)),
    ("EMPTY_BLOB", 0, Some(0)),
    ("TO_CLOB", 1, Some(3)),
    ("TO_NCLOB", 1, Some(1)),
    ("TO_BLOB", 1, Some(2)),
];

/// Functions of SQL which PL/SQL has too (LR 19, ch. 2, "SQL Functions in PL/SQL Expressions": all but those of its list; PL/SQL User's Guide
/// 10.2, Table 2-4, "Built-In Functions") and this interpreter not yet, so that a call is no PLS-00201.
const NOT_DONE: &[&str] = &[
    "BFILENAME", "CHARTOROWID", "CONVERT", "NEW_TIME", "NUMTODSINTERVAL", "NUMTOYMINTERVAL", "RAWTONHEX", "ROWIDTOCHAR", "ROWIDTONCHAR", "SCN_TO_TIMESTAMP",
    "TIMESTAMP_TO_SCN", "TO_DSINTERVAL", "TO_MULTI_BYTE", "TO_NCHAR", "TO_SINGLE_BYTE", "TO_TIMESTAMP_TZ", "TO_YMINTERVAL", "TREAT", "USERENV",
    "VALIDATE_CONVERSION",
];

/// Whether a name is of a function of SQL which PL/SQL has and this interpreter not yet.
pub(super) fn not_done(name: &[Name]) -> bool {
    matches!(name, [one] if NOT_DONE.contains(&one.text.as_str()))
}

/// EMPTY_CLOB or EMPTY_BLOB without the parentheses which its syntax has (SQL Language Reference 19, ch. 7, EMPTY_BLOB, EMPTY_CLOB).
pub(super) fn bare_empty_lob(m: &Machine, name: &[Name]) -> bool {
    matches!(name, [one] if matches!(one.text.as_str(), "EMPTY_CLOB" | "EMPTY_BLOB")) && m.find(name).is_none() && m.callables(name).is_empty()
}


/// The functions of SQL which a block may name only in a statement of SQL (LR 23, ch. 2, "SQL
/// Functions in PL/SQL Expressions"): PLS-00204 (measured: DECODE, DUMP, VSIZE). The others of the list
/// there are not known to the PL/SQL compiler of Oracle Database Free 23.26.4 at all, which says
/// PLS-00201 "identifier 'X' must be declared" (measured: BIN_TO_NUM, LNNVL, SYS_CONNECT_BY_PATH,
/// WIDTH_BUCKET, ORA_HASH, STANDARD_HASH, COLLATION, NLS_COLLATION_ID, NLS_COLLATION_NAME).
pub(super) fn sql_only(name: &[Name]) -> Option<&'static str> {
    match name {
        [one] => ["DECODE", "DUMP", "VSIZE"].iter().copied().find(|f| *f == one.text),
        _ => None,
    }
}

/// The most bytes of a VARCHAR2 of PL/SQL (LR 23, ch. 4, "VARCHAR2 Data Type"; measured: LPAD('a',
/// 40000) is "character string buffer too small").
const LONGEST: usize = 32767;

// The names of the NLS_SORT values of Oracle Database Free 23.26.4 (V$NLS_VALID_VALUES,
/// measured 2026-12-21); the ones with a space in V$NLS_VALID_VALUES, such as CANADIAN FRENCH,
/// are not taken in nlsparam (measured: ORA-06502). A value with the suffix _CI or _AI is taken
/// when the value before it is one of these (measured: BINARY_CI and GENERIC_M_CI, and X_CI and
/// BINARY_CI_AI are not).
const NLS_SORTS: &[&'static str] = &[
    "ARABIC", "ARABIC_ABJ_MATCH", "ARABIC_ABJ_SORT", "ARABIC_MATCH", "ASCII7", "AZERBAIJANI", "BENGALI", "BIG5",
    "BINARY", "BIN_IBM1026", "BIN_IBM1140", "BIN_IBM1141", "BIN_IBM1142", "BIN_IBM1143", "BIN_IBM1144", "BIN_IBM1145",
    "BIN_IBM1146", "BIN_IBM1147", "BIN_IBM1148", "BIN_IBM273", "BIN_IBM277", "BIN_IBM278", "BIN_IBM280", "BIN_IBM284",
    "BIN_IBM285", "BIN_IBM297", "BIN_IBM37", "BIN_IBM420", "BIN_IBM500", "BIN_IBM875", "BSEBCDIC", "BSEBCDIC037",
    "BSEBCDIC285", "BSEBCDIC500", "BULGARIAN", "CANADIAN_M", "CATALAN", "CROATIAN", "CZECH", "CZECH_PUNCTUATION",
    "DANISH", "DANISH_M", "DUTCH", "EBCDIC", "EEC_EURO", "EEC_EUROPA3", "ESTONIAN", "FINNISH",
    "FRENCH", "FRENCH_M", "GBK", "GENERIC_BASELETTER", "GENERIC_M", "GERMAN", "GERMAN_DIN", "GREEK",
    "HEBREW", "HKSCS", "HUNGARIAN", "ICELANDIC", "ICELANDIC_IST", "INDONESIAN", "ITALIAN", "JAPANESE",
    "JAPANESE_M", "KOREAN_M", "LATIN", "LATVIAN", "LITHUANIAN", "MALAY", "NORWEGIAN", "POLISH",
    "PUNCTUATION", "ROMANIAN", "RUSSIAN", "SCHINESE_PINYIN_M", "SCHINESE_RADICAL_M", "SCHINESE_STROKE_M", "SLOVAK", "SLOVENIAN",
    "SPANISH", "SPANISH_M", "SWEDISH", "SWISS", "TCHINESE_RADICAL_M", "TCHINESE_STROKE_M", "THAI_DICTIONARY", "THAI_M",
    "THAI_TELEPHONE", "TURKISH", "UCA0610_CFRENCH", "UCA0610_DANISH", "UCA0610_DUCET", "UCA0610_JAPANESE", "UCA0610_KOREAN", "UCA0610_ROOT",
    "UCA0610_SCHINESE", "UCA0610_SCHINESE1", "UCA0610_SCHINESE2", "UCA0610_SPANISH", "UCA0610_TCHINESE", "UCA0610_TCHINESE1", "UCA0610_THAI", "UCA0610_TSPANISH",
    "UCA0620_CFRENCH", "UCA0620_DANISH", "UCA0620_DUCET", "UCA0620_JAPANESE", "UCA0620_KOREAN", "UCA0620_ROOT", "UCA0620_SCHINESE", "UCA0620_SCHINESE1",
    "UCA0620_SCHINESE2", "UCA0620_SPANISH", "UCA0620_TCHINESE", "UCA0620_TCHINESE1", "UCA0620_THAI", "UCA0620_TSPANISH", "UCA0700_CFRENCH", "UCA0700_DANISH",
    "UCA0700_DUCET", "UCA0700_JAPANESE", "UCA0700_KOREAN", "UCA0700_ORADUCET", "UCA0700_ORAROOT", "UCA0700_ROOT", "UCA0700_SCHINESE", "UCA0700_SCHINESE1",
    "UCA0700_SCHINESE2", "UCA0700_SPANISH", "UCA0700_TCHINESE", "UCA0700_TCHINESE1", "UCA0700_THAI", "UCA0700_TSPANISH", "UCA1210_CFRENCH", "UCA1210_DANISH",
    "UCA1210_DUCET", "UCA1210_JAPANESE", "UCA1210_JAPANESE_IVS", "UCA1210_KOREAN", "UCA1210_ORADUCET", "UCA1210_ORAROOT", "UCA1210_ROOT", "UCA1210_SCHINESE",
    "UCA1210_SCHINESE1", "UCA1210_SCHINESE2", "UCA1210_SPANISH", "UCA1210_TCHINESE", "UCA1210_TCHINESE1", "UCA1210_THAI", "UCA1210_TSPANISH", "UKRAINIAN",
    "UNICODE_BINARY", "VIETNAMESE", "WEST_EUROPEAN", "XAZERBAIJANI", "XCATALAN", "XCROATIAN", "XCZECH", "XCZECH_PUNCTUATION",
    "XDANISH", "XDUTCH", "XFRENCH", "XGERMAN", "XGERMAN_DIN", "XGERMAN_DIN_S", "XGERMAN_S", "XHUNGARIAN",
    "XPUNCTUATION", "XSLOVAK", "XSLOVENIAN", "XSPANISH", "XSWISS", "XTURKISH", "XWEST_EUROPEAN",
];

const CHARSETS: &[(u32, &'static str)] = &[
    (1, "US7ASCII"), (2, "WE8DEC"), (3, "WE8HP"), (4, "US8PC437"), (5, "WE8EBCDIC37"), (6, "WE8EBCDIC500"),
    (7, "WE8EBCDIC1140"), (8, "WE8EBCDIC285"), (9, "WE8EBCDIC1146"), (10, "WE8PC850"), (11, "D7DEC"), (12, "F7DEC"),
    (13, "S7DEC"), (14, "E7DEC"), (15, "SF7ASCII"), (16, "NDK7DEC"), (17, "I7DEC"), (18, "NL7DEC"),
    (19, "CH7DEC"), (20, "YUG7ASCII"), (21, "SF7DEC"), (22, "TR7DEC"), (23, "IW7IS960"), (25, "IN8ISCII"),
    (27, "WE8EBCDIC1148"), (28, "WE8PC858"), (31, "WE8ISO8859P1"), (32, "EE8ISO8859P2"), (33, "SE8ISO8859P3"), (34, "NEE8ISO8859P4"),
    (35, "CL8ISO8859P5"), (36, "AR8ISO8859P6"), (37, "EL8ISO8859P7"), (38, "IW8ISO8859P8"), (39, "WE8ISO8859P9"), (40, "NE8ISO8859P10"),
    (41, "TH8TISASCII"), (42, "TH8TISEBCDIC"), (43, "BN8BSCII"), (44, "VN8VN3"), (45, "VN8MSWIN1258"), (46, "WE8ISO8859P15"),
    (47, "BLT8ISO8859P13"), (48, "CEL8ISO8859P14"), (49, "CL8ISOIR111"), (50, "WE8NEXTSTEP"), (51, "CL8KOI8U"), (52, "AZ8ISO8859P9E"),
    (61, "AR8ASMO708PLUS"), (70, "AR8EBCDICX"), (72, "AR8XBASIC"), (81, "EL8DEC"), (82, "TR8DEC"), (90, "WE8EBCDIC37C"),
    (91, "WE8EBCDIC500C"), (92, "IW8EBCDIC424"), (93, "TR8EBCDIC1026"), (94, "WE8EBCDIC871"), (95, "WE8EBCDIC284"), (96, "WE8EBCDIC1047"),
    (97, "WE8EBCDIC1140C"), (98, "WE8EBCDIC1145"), (99, "WE8EBCDIC1148C"), (100, "WE8EBCDIC1047E"), (101, "WE8EBCDIC924"), (110, "EEC8EUROASCI"),
    (113, "EEC8EUROPA3"), (114, "LA8PASSPORT"), (140, "BG8PC437S"), (150, "EE8PC852"), (152, "RU8PC866"), (153, "RU8BESTA"),
    (154, "IW8PC1507"), (155, "RU8PC855"), (156, "TR8PC857"), (158, "CL8MACCYRILLIC"), (159, "CL8MACCYRILLICS"), (160, "WE8PC860"),
    (161, "IS8PC861"), (162, "EE8MACCES"), (163, "EE8MACCROATIANS"), (164, "TR8MACTURKISHS"), (165, "IS8MACICELANDICS"), (166, "EL8MACGREEKS"),
    (167, "IW8MACHEBREWS"), (170, "EE8MSWIN1250"), (171, "CL8MSWIN1251"), (172, "ET8MSWIN923"), (173, "BG8MSWIN"), (174, "EL8MSWIN1253"),
    (175, "IW8MSWIN1255"), (176, "LT8MSWIN921"), (177, "TR8MSWIN1254"), (178, "WE8MSWIN1252"), (179, "BLT8MSWIN1257"), (180, "D8EBCDIC273"),
    (181, "I8EBCDIC280"), (182, "DK8EBCDIC277"), (183, "S8EBCDIC278"), (184, "EE8EBCDIC870"), (185, "CL8EBCDIC1025"), (186, "F8EBCDIC297"),
    (187, "IW8EBCDIC1086"), (188, "CL8EBCDIC1025X"), (189, "D8EBCDIC1141"), (190, "N8PC865"), (191, "BLT8CP921"), (192, "LV8PC1117"),
    (193, "LV8PC8LR"), (194, "BLT8EBCDIC1112"), (195, "LV8RST104090"), (196, "CL8KOI8R"), (197, "BLT8PC775"), (198, "DK8EBCDIC1142"),
    (199, "S8EBCDIC1143"), (200, "I8EBCDIC1144"), (201, "F7SIEMENS9780X"), (202, "E7SIEMENS9780X"), (203, "S7SIEMENS9780X"), (204, "DK7SIEMENS9780X"),
    (205, "N7SIEMENS9780X"), (206, "I7SIEMENS9780X"), (207, "D7SIEMENS9780X"), (208, "F8EBCDIC1147"), (210, "WE8GCOS7"), (211, "EL8GCOS7"),
    (221, "US8BS2000"), (222, "D8BS2000"), (223, "F8BS2000"), (224, "E8BS2000"), (225, "DK8BS2000"), (226, "S8BS2000"),
    (230, "WE8BS2000E"), (231, "WE8BS2000"), (232, "EE8BS2000"), (233, "CE8BS2000"), (235, "CL8BS2000"), (239, "WE8BS2000L5"),
    (241, "WE8DG"), (251, "WE8NCR4970"), (261, "WE8ROMAN8"), (262, "EE8MACCE"), (263, "EE8MACCROATIAN"), (264, "TR8MACTURKISH"),
    (265, "IS8MACICELANDIC"), (266, "EL8MACGREEK"), (267, "IW8MACHEBREW"), (277, "US8ICL"), (278, "WE8ICL"), (279, "WE8ISOICLUK"),
    (301, "EE8EBCDIC870C"), (311, "EL8EBCDIC875S"), (312, "TR8EBCDIC1026S"), (314, "BLT8EBCDIC1112S"), (315, "IW8EBCDIC424S"), (316, "EE8EBCDIC870S"),
    (317, "CL8EBCDIC1025S"), (319, "TH8TISEBCDICS"), (320, "AR8EBCDIC420S"), (322, "CL8EBCDIC1025C"), (323, "CL8EBCDIC1025R"), (324, "EL8EBCDIC875R"),
    (325, "CL8EBCDIC1158"), (326, "CL8EBCDIC1158R"), (327, "EL8EBCDIC423R"), (351, "WE8MACROMAN8"), (352, "WE8MACROMAN8S"), (353, "TH8MACTHAI"),
    (354, "TH8MACTHAIS"), (368, "HU8CWI2"), (380, "EL8PC437S"), (381, "EL8EBCDIC875"), (382, "EL8PC737"), (383, "LT8PC772"),
    (384, "LT8PC774"), (385, "EL8PC869"), (386, "EL8PC851"), (390, "CDN8PC863"), (401, "HU8ABMOD"), (500, "AR8ASMO8X"),
    (504, "AR8NAFITHA711T"), (505, "AR8SAKHR707T"), (506, "AR8MUSSAD768T"), (507, "AR8ADOS710T"), (508, "AR8ADOS720T"), (509, "AR8APTEC715T"),
    (511, "AR8NAFITHA721T"), (514, "AR8HPARABIC8T"), (554, "AR8NAFITHA711"), (555, "AR8SAKHR707"), (556, "AR8MUSSAD768"), (557, "AR8ADOS710"),
    (558, "AR8ADOS720"), (559, "AR8APTEC715"), (560, "AR8MSWIN1256"), (561, "AR8NAFITHA721"), (563, "AR8SAKHR706"), (565, "AR8ARABICMAC"),
    (566, "AR8ARABICMACS"), (567, "AR8ARABICMACT"), (590, "LA8ISO6937"), (601, "IBM37"), (602, "IBM273"), (603, "IBM277"),
    (604, "IBM278"), (605, "IBM280"), (606, "IBM284"), (607, "IBM285"), (608, "IBM297"), (609, "IBM420"),
    (610, "IBM500"), (611, "IBM875"), (612, "IBM1026"), (613, "IBM1140"), (614, "IBM1141"), (615, "IBM1142"),
    (616, "IBM1143"), (617, "IBM1144"), (618, "IBM1145"), (619, "IBM1146"), (620, "IBM1147"), (621, "IBM1148"),
    (798, "WE8DECTST"), (829, "JA16VMS"), (830, "JA16EUC"), (831, "JA16EUCYEN"), (832, "JA16SJIS"), (833, "JA16DBCS"),
    (834, "JA16SJISYEN"), (835, "JA16EBCDIC930"), (836, "JA16MACSJIS"), (837, "JA16EUCTILDE"), (838, "JA16SJISTILDE"), (840, "KO16KSC5601"),
    (842, "KO16DBCS"), (845, "KO16KSCCS"), (846, "KO16MSWIN949"), (850, "ZHS16CGB231280"), (851, "ZHS16MACCGB231280"), (852, "ZHS16GBK"),
    (853, "ZHS16DBCS"), (854, "ZHS32GB18030"), (860, "ZHT32EUC"), (861, "ZHT32SOPS"), (862, "ZHT16DBT"), (863, "ZHT32TRIS"),
    (864, "ZHT16DBCS"), (865, "ZHT16BIG5"), (866, "ZHT16CCDC"), (867, "ZHT16MSWIN950"), (868, "ZHT16HKSCS"), (870, "AL24UTFFSS"),
    (871, "UTF8"), (872, "UTFE"), (873, "AL32UTF8"), (992, "ZHT16HKSCS31"), (993, "ZHT32EUCTST"), (994, "WE16DECTST2"),
    (995, "WE16DECTST"), (996, "KO16TSTSET"), (997, "JA16TSTSET2"), (998, "JA16TSTSET"), (1000, "UTF16"), (1001, "US16TSTFIXED"),
    (1002, "TIMESTEN8"), (1830, "JA16EUCFIXED"), (1832, "JA16SJISFIXED"), (1833, "JA16DBCSFIXED"), (1840, "KO16KSC5601FIXED"), (1842, "KO16DBCSFIXED"),
    (1850, "ZHS16CGB231280FIXED"), (1852, "ZHS16GBKFIXED"), (1853, "ZHS16DBCSFIXED"), (1860, "ZHT32EUCFIXED"), (1863, "ZHT32TRISFIXED"), (1864, "ZHT16DBCSFIXED"),
    (1865, "ZHT16BIG5FIXED"), (2000, "AL16UTF16"), (2002, "AL16UTF16LE"),
];

fn valid_nls_sort(value: &str) -> bool {
    if value.is_empty() || value.contains(' ') {
        return false;
    }
    if NLS_SORTS.contains(&value) {
        return true;
    }
    match value.strip_suffix("_CI").or_else(|| value.strip_suffix("_AI")) {
        Some(base) => NLS_SORTS.contains(&base),
        None => false,
    }
}

/// The nlsparam of NLS_UPPER, NLS_LOWER, NLS_INITCAP or NLSSORT, its NLS_SORT in upper case:
/// `NLS_SORT = sort` in any case and with spaces around it (measured on Oracle Database Free
/// 23.26.4: an invalid one, or another NLS parameter, is ORA-06502 without a detail).
fn nls_sort_parameter(value: &Value, at: Pos) -> Done<String> {
    let text_value = text(value, at)?;
    let trimmed = text_value.trim();
    let Some((name, value)) = trimmed.split_once('=') else {
        return Err(value_error(None, at));
    };
    if name.trim().to_ascii_uppercase() != "NLS_SORT" {
        return Err(value_error(None, at));
    }
    let sort = value.trim().to_ascii_uppercase();
    if !valid_nls_sort(&sort) {
        return Err(value_error(None, at));
    }
    Ok(sort)
}

/// Simple one-character upper case as NLS_UPPER of Oracle Database Free 23.26.4 does it for the
/// NLS_SORT values measured (TURKISH and others do the same as BINARY): a mapping to more than
/// one character (such as ß to SS) is not taken (measured: NLS_UPPER('ß') is 'ß').
fn simple_upper(c: char) -> char {
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

/// Simple one-character lower case; İ becomes i as NLS_LOWER of Oracle gives it (measured).
fn simple_lower(c: char) -> char {
    if c == 'İ' {
        return 'i';
    }
    let mut it = c.to_lowercase();
    match (it.next(), it.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

fn nls_upper(s: &str) -> String {
    s.chars().map(simple_upper).collect()
}

fn nls_lower(s: &str) -> String {
    s.chars().map(simple_lower).collect()
}

fn nls_initcap(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_word = false;
    for c in s.chars() {
        out.push(if in_word { simple_lower(c) } else { simple_upper(c) });
        in_word = c.is_alphanumeric();
    }
    out
}

/// The key of NLSSORT for BINARY and BINARY_CI as hexadecimal characters: the bytes of the text
/// in AL32UTF8 and a zero byte (measured on Oracle Database Free 23.26.4: 'abc' is 61626300, 'é'
/// is C3A900, and BINARY_CI has the simple lower case, É as é and ß as ß).
fn nls_sort_key(s: &str, lower: bool) -> Done<String> {
    // In another database character set, its bytes there (T0455).
    let bytes: Vec<u8> = if lower { text_encoded(&s.chars().map(simple_lower).collect::<String>())? } else { text_encoded(s)? };
    let mut out = String::with_capacity(2 * (bytes.len() + 1));
    for b in bytes.iter().chain(std::iter::once(&0u8)) {
        out.push_str(&format!("{b:02X}"));
    }
    Ok(out)
}

fn charset_name(id: i64) -> Option<&'static str> {
    if id < 0 || id > u32::MAX as i64 {
        return None;
    }
    CHARSETS.iter().find(|(x, _)| i64::from(*x) == id).map(|(_, n)| *n)
}

fn charset_id(name: &str) -> Option<u32> {
    CHARSETS.iter().find(|(_, n)| *n == name).map(|(id, _)| *id)
}

/// The function of a call, if it is one of this module: not where a declared name of the same
/// spelling hides it, as names of the block come before those of the package STANDARD (LR 23,
/// ch. 2, "Scope and Visibility of Identifiers").
fn function(m: &Machine, name: &[Name]) -> Option<&'static (&'static str, usize, Option<usize>)> {
    match name {
        [one] if m.find(name).is_none() => FUNCTIONS.iter().find(|f| f.0 == one.text),
        _ => None,
    }
}

/// Whether a call is of a function of this module.
pub(super) fn is_function(m: &Machine, name: &[Name]) -> bool {
    function(m, name).is_some()
}

/// The family of the result of a call, as far as the compiler knows it.
pub(super) fn family(m: &Machine, name: &[Name], arguments: &[Expr]) -> Option<Family> {
    let (f, ..) = function(m, name)?;
    // The character functions whose result is a LOB when their first argument is one ("The return
    // value is the same data type as char", SQL Language Reference 19, ch. 7; REGEXP_REPLACE and
    // REGEXP_SUBSTR: "returns CLOB if the first argument is a LOB").
    let first_lob = arguments.first().map(|a| match_type_of_expr(m, argument_value(a))).and_then(|t| match t {
        MatchType::Lob(k @ (LobType::Clob | LobType::Nclob)) => Some(k),
        _ => None,
    });
    match *f {
        "LENGTH" | "INSTR" | "ASCII" | "ABS" | "SIGN" | "CEIL" | "FLOOR" | "POWER" | "SQRT" | "EXP" | "LN" | "LOG" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "ATAN2" | "SINH" | "COSH" | "TANH" | "MONTHS_BETWEEN" | "REMAINDER" | "BITAND" | "LENGTHB" | "LENGTHC" | "LENGTH2" | "LENGTH4" | "INSTRB" | "INSTRC" | "INSTR2" | "INSTR4" | "REGEXP_COUNT" | "REGEXP_INSTR" | "NLS_CHARSET_ID" | "NLS_CHARSET_DECL_LEN" => Some(Family::Number),
        "UPPER" | "LOWER" | "TRIM" | "LTRIM" | "RTRIM" | "LPAD" | "RPAD" | "REPLACE" | "SUBSTR" | "NLS_UPPER" | "NLS_LOWER" | "REGEXP_REPLACE" | "REGEXP_SUBSTR" => {
            Some(match first_lob {
                Some(k) => Family::Lob(k),
                None => Family::Text,
            })
        }
        "CONCAT" => Some(match arguments.get(1).and_then(|b| concatenated_lob(m, argument_value(&arguments[0]), argument_value(b))) {
            Some(k) => Family::Lob(k),
            None => Family::Text,
        }),
        "NLS_INITCAP" | "NLSSORT" | "NLS_CHARSET_NAME" => Some(Family::Text),
        "REGEXP_LIKE" => Some(Family::Boolean),
        "NANVL" | "TO_BINARY_FLOAT" | "TO_BINARY_DOUBLE" => Some(Family::Number),
        "ADD_MONTHS" | "LAST_DAY" | "NEXT_DAY" | "FROM_TZ" | "SYS_EXTRACT_UTC" => Some(Family::Datetime),
        "TZ_OFFSET" => Some(Family::Text),
        "EMPTY_CLOB" | "TO_CLOB" => Some(Family::Lob(LobType::Clob)),
        "TO_NCLOB" => Some(Family::Lob(LobType::Nclob)),
        "EMPTY_BLOB" | "TO_BLOB" => Some(Family::Lob(LobType::Blob)),
        // ROUND and TRUNC of a date are a DATE, of a number a number.
        "ROUND" | "TRUNC" => match family_of(m, arguments.first()?)? {
            Family::Datetime => Some(Family::Datetime),
            // Measured: a text is converted to a NUMBER.
            Family::Number | Family::Text => Some(Family::Number),
            _ => None,
        },
        "NVL" | "COALESCE" | "NULLIF" => arguments.iter().find_map(|a| family_of(m, a)),
        // A CLOB is a VARCHAR2 there (measured).
        "GREATEST" | "LEAST" => match family_of(m, arguments.first()?)? {
            Family::Lob(LobType::Clob | LobType::Nclob) => Some(Family::Text),
            f => Some(f),
        },
        // Of a CLOB it was not measured whether the result is one.
        "SUBSTRB" | "SUBSTRC" | "SUBSTR2" | "SUBSTR4" if first_lob.is_some() => None,
        "NVL2" => arguments.get(1).and_then(|a| family_of(m, a)).or_else(|| arguments.get(2).and_then(|a| family_of(m, a))),
        _ => Some(Family::Text),
    }
}

/// The compilation of a call: PLS-00306 for a wrong number of arguments, or a BOOLEAN where none is
/// taken (measured: UPPER(), UPPER('a', 'b'), UPPER(TRUE), SUBSTR('a', TRUE), TRUNC(1.5, TRUE),
/// COALESCE(1)), at the name of the function.
pub(super) fn wrong(m: &Machine, name: &[Name], arguments: &[Expr]) -> Option<String> {
    let (f, least, most) = function(m, name)?;
    if let [one] = name {
        if utl_raw::check_single(&one.text, arguments).is_some() {
            return Some(format!("wrong number or types of arguments in call to '{f}'"));
        }
    }
    let count = arguments.len() < *least || most.is_some_and(|most| arguments.len() > most);
    // Measured: GREATEST(C, 1) and GREATEST(1, C) with C a CLOB.
    if matches!(*f, "GREATEST" | "LEAST") {
        let families: Vec<_> = arguments.iter().map(|a| family_of(m, a)).collect();
        if families.iter().any(|f| matches!(f, Some(Family::Lob(LobType::Clob | LobType::Nclob)))) && families.contains(&Some(Family::Number)) {
            return Some(format!("wrong number or types of arguments in call to '{f}'"));
        }
    }
    let typed = arguments.iter().enumerate().any(|(i, a)| family_of(m, a).is_some_and(|family| !takes(f, i, family)));
    (count || typed).then(|| format!("wrong number or types of arguments in call to '{f}'"))
}

/// Whether an argument of a function takes a value of a family. A date is a DATE, a TIMESTAMP or a
/// text, and a number a number or a text (measured: ADD_MONTHS(1, 1), ADD_MONTHS(SYSDATE, SYSDATE),
/// ADD_MONTHS(SYSDATE, INTERVAL '1' DAY), LAST_DAY(1), MONTHS_BETWEEN(SYSDATE, 1) and NEXT_DAY(1,
/// 'MON') are PLS-00306). A numeric function takes a number or a text, not a DATE
/// (measured: SQRT(DATE '2020-01-01') is PLS-00306); the others take any but BOOLEAN, which they
/// convert to text where they run (measured: NEXT_DAY(SYSDATE, SYSDATE) is ORA-01846,
/// ROUND(SYSDATE, SYSDATE) ORA-01821).
fn takes(f: &str, i: usize, family: Family) -> bool {
    match (f, i) {
        // A RAW which is no variable yet (SYS_GUID) is a RAW to RAWTOHEX, and to HEXTORAW it is
        // a text by implicit conversion (measured: RAWTOHEX(SYS_GUID()) is 32 hexadecimal
        // characters). HEXTORAW takes a CLOB "through implicit data conversion" (SQL Language Reference
        // 19, HEXTORAW), and RAWTOHEX a BLOB (LR 19, ch. 2, "SQL Functions in PL/SQL Expressions").
        ("HEXTORAW", _) => matches!(family, Family::Text | Family::Raw | Family::Number | Family::Datetime | Family::Lob(LobType::Clob | LobType::Nclob)),
        ("RAWTOHEX", _) => matches!(family, Family::Text | Family::Raw | Family::Lob(LobType::Blob)),
        // Measured: TO_CLOB(TRUE), TO_BLOB(C) of a CLOB and TO_BLOB(12). What else they do not take the run refuses.
        ("TO_CLOB" | "TO_NCLOB", _) => family != Family::Boolean,
        ("TO_BLOB", _) => !matches!(family, Family::Boolean | Family::Number | Family::Lob(LobType::Clob | LobType::Nclob)),
        // Measured: INSTR(B, '41') and INSTR('x', B) of a BLOB.
        ("INSTR", 0 | 1) => !matches!(family, Family::Boolean | Family::Lob(LobType::Blob)),
        // Measured, although LENGTH and LENGTHB of a BLOB are its bytes.
        ("LENGTHC", 0) => !matches!(family, Family::Boolean | Family::Lob(LobType::Blob)),
        ("ADD_MONTHS" | "LAST_DAY" | "NEXT_DAY", 0) | ("MONTHS_BETWEEN", _) => matches!(family, Family::Datetime | Family::Text),
        ("ADD_MONTHS", _) => matches!(family, Family::Number | Family::Text),
        // Measured: TO_BINARY_DOUBLE(DATE '2020-01-01') and NANVL(DATE '2020-01-01', 1) are
        // PLS-00306, and TO_BINARY_DOUBLE(TRUE) is 1.
        ("TO_BINARY_FLOAT" | "TO_BINARY_DOUBLE", 0) => matches!(family, Family::Number | Family::Text | Family::Boolean),
        ("NANVL", _) => matches!(family, Family::Number | Family::Text),
        ("ABS" | "SIGN" | "CEIL" | "FLOOR" | "POWER" | "REMAINDER" | "SQRT" | "EXP" | "LN" | "LOG" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "ATAN2" | "SINH" | "COSH" | "TANH", _) => {
            matches!(family, Family::Number | Family::Text)
        }
        _ => family != Family::Boolean,
    }
}

impl Machine<'_> {
    /// The value of a call of a function of this module, or `None` if it is not one.
    pub(super) fn function(&mut self, name: &[Name], args: &[Expr], at: Pos) -> Option<Done<Value>> {
        let (f, ..) = function(self, name)?;
        Some(self.call(f, args, at))
    }

    fn call(&mut self, f: &str, args: &[Expr], at: Pos) -> Done<Value> {
        if f == "HEXTORAW" {
            return self.hextoraw(args, at);
        }
        if f == "RAWTOHEX" {
            return self.rawtohex(args, at);
        }
        // The functions whose arguments are evaluated only as far as they are needed (measured:
        // NVL(1, 'x') and COALESCE(1, 'a') give 1, with no conversion of the other).
        match f {
            "NVL" => {
                let first = self.value(&args[0])?;
                if first.is_null_like() {
                    let second = self.value(&args[1])?;
                    return self.like_first(&args[0], second, at);
                }
                self.unneeded_casts(&args[1])?;
                return Ok(varchar2(first));
            }
            "NVL2" => {
                let first = self.value(&args[0])?;
                let chosen = if first.is_null_like() { &args[2] } else { &args[1] };
                return Ok(varchar2(self.value(chosen)?));
            }
            // NANVL (SQL Language Reference 23, ch. 7, NANVL): the second argument when the first
            // is NaN, else the first, as the higher of the types of the two (measured: NANVL(1,
            // NULL) is 1, NANVL(NaN, NULL) NULL, NANVL(1.5, 2) a NUMBER, NANVL(NaN, '1') 1.0E+000,
            // NANVL(NaN, 'x') ORA-06502 without a detail).
            "NANVL" => {
                let (a, b) = (self.value(&args[0])?, self.value(&args[1])?);
                if a.is_null_like() {
                    return Ok(Value::Null);
                }
                let kind = [&a, &b].iter().fold(0u8, |k, v| match v {
                    Value::Double(_) => 2,
                    Value::Float(_) => k.max(1),
                    _ => k,
                });
                let as_kind = |v: &Value| -> Done<Value> {
                    if v.is_null_like() {
                        return Ok(Value::Null);
                    }
                    Ok(match kind {
                        2 => Value::Double(binary::as_double(v, at)?),
                        1 => Value::Float(binary::as_float(v, at)?),
                        _ => Value::Number(number(v, at)?),
                    })
                };
                let first = as_kind(&a)?;
                let nan = matches!(first, Value::Double(d) if d.is_nan()) || matches!(first, Value::Float(f) if f.is_nan());
                return if nan { as_kind(&b) } else { Ok(first) };
            }
            "COALESCE" => {
                for a in args {
                    let v = self.value(a)?;
                    if !v.is_null_like() {
                        return Ok(v);
                    }
                }
                return Ok(Value::Null);
            }
            _ => {}
        }
        let values = args.iter().map(|a| self.value(a)).collect::<Done<Vec<Value>>>()?;
        // A character function takes a BINARY_FLOAT or a BINARY_DOUBLE as its text ("Implicit Data Conversion", SQL Language
        // Reference 19, ch. 2; measured: LTRIM(1.5d) is 1.5E+000, SUBSTR(1d, 1) 1.0E+000). As its number of characters one is refused.
        let values = if takes_binary_as_text(f, &values) {
            values.into_iter().map(|x| binary::text_form(&x).map_or(x, Value::text)).collect()
        } else {
            values
        };
        let v = &values;
        if v.iter().any(binary::is_binary) && !matches!(f, "TO_BINARY_FLOAT" | "TO_BINARY_DOUBLE") {
            return self.binary_call(f, v, at);
        }
        if matches!(f, "EMPTY_CLOB" | "EMPTY_BLOB") {
            // An empty LOB, which is no temporary one ("initialized, but not populated with data", SQL Language Reference 19, ch. 7).
            let kind = if f == "EMPTY_CLOB" { LobType::Clob } else { LobType::Blob };
            return Ok(Value::Lob(Lob { kind, units: Vec::new(), open: None, temp: false, valid: true }));
        }
        if matches!(f, "TO_CLOB" | "TO_NCLOB" | "TO_BLOB") {
            return to_lob(f, v, match_type_of_expr(self, &args[0]), at);
        }
        if matches!(f, "LENGTH" | "INSTR") && v.iter().take(2).any(|x| matches!(x, Value::Lob(_))) {
            return of_clob(f, v, at);
        }
        if f.starts_with("REGEXP_") {
            return self.regexp_call(f, v, at);
        }
        charset_bound(f, v)?;
        // NULL of a NULL argument, before the zone is looked at (measured on Oracle Database Free
        // 23.26.4: TZ_OFFSET(NULL), FROM_TZ(NULL, '+01:00') and FROM_TZ(t, NULL) are NULL).
        if matches!(f, "TZ_OFFSET" | "FROM_TZ" | "SYS_EXTRACT_UTC") && v.iter().any(Value::is_null_like) {
            return Ok(Value::Null);
        }
        match f {
            // TZ_OFFSET(zone): its offset as '+05:00' (measured on Oracle Database Free 23.26.4:
            // '+5:3' is '+05:03', '-00:00' is '+00:00', NULL is NULL, a region needs the time
            // zone file of the database and is refused).
            "TZ_OFFSET" => Ok(Value::text(zones::offset_text(at_zone_offset(&v[0])?))),
            // FROM_TZ(timestamp, zone): the timestamp with its wall clock in that zone (measured:
            // from a TIMESTAMP WITH TIME ZONE its own wall clock, from WITH LOCAL TIME ZONE the
            // session's, from a text by the default timestamp format; NULL if either is NULL).
            "FROM_TZ" => {
                let wall = match &v[0] {
                    Value::Date(d) => *d,
                    Value::Timestamp(st) => match st.zone {
                        Zone::None | Zone::Offset(_) => st.at,
                        Zone::Local => zones::from_utc(st.at, session_zone()?),
                    },
                    _ => match v[0].text_of() {
                        Some(t) => convert::parse_datetime(t, convert::DEFAULT_TIMESTAMP_FORMAT, &Nls::default()).map_err(|l| lost(l, at))?,
                        None => return Err(Stop::Refused("a value which is no timestamp in FROM_TZ, which the compilation refuses".into())),
                    },
                };
                let o = at_zone_offset(&v[1])?;
                stamp_value(Stamp { at: wall, zone: Zone::Offset(o), digits: 9 }, at)
            }
            // SYS_EXTRACT_UTC(datetime): the instant as a TIMESTAMP in UTC, nine digits (measured:
            // of a TIMESTAMP, a DATE or a text, in the session's zone, or of its own offset; a
            // TIMESTAMP WITH LOCAL TIME ZONE is already UTC).
            "SYS_EXTRACT_UTC" => {
                let utc = match &v[0] {
                    Value::Date(d) => zones::to_utc(*d, session_zone()?),
                    Value::Timestamp(st) => stamp_utc(st)?,
                    _ => match v[0].text_of() {
                        Some(t) => {
                            let (d, o) = parse_tz_text(t, at)?;
                            zones::to_utc(d, o)
                        }
                        None => return Err(Stop::Refused("a value which is no datetime in SYS_EXTRACT_UTC, which the compilation refuses".into())),
                    },
                };
                stamp_value(Stamp::plain(utc), at)
            }
            "NULLIF" => {
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                Ok(if compare(Binary::Equal, &v[0], &v[1], at)? == Value::Boolean(true) { Value::Null } else { v[0].clone() })
            }
            "GREATEST" | "LEAST" => self.extreme(f == "GREATEST", v, at),
            // Of a date, a NULL format is an error (measured: ORA-01899).
            "ROUND" | "TRUNC" if matches!(v[0], Value::Date(_) | Value::Timestamp(_)) => date_rounded(f == "ROUND", &v[0], v.get(1), at),
            _ if v.iter().any(Value::is_null_like) && !matches!(f, "REPLACE" | "CONCAT" | "DECOMPOSE" | "NLS_UPPER" | "NLS_LOWER" | "NLS_INITCAP" | "NLSSORT") => Ok(Value::Null),
            "SOUNDEX" => {
                let s = text(&v[0], at)?;
                let national = is_national(&v[0]);
                Ok(match soundex(&s) {
                    Some(code) => if national { Value::ntext(code) } else { Value::text(code) },
                    None => Value::Null,
                })
            }
            "COMPOSE" => {
                let s = text(&v[0], at)?;
                let national = is_national(&v[0]);
                let out = compose(&s);
                if national {
                    national_text_result(out, at)
                } else {
                    text_result(out, at)
                }
            }
            "DECOMPOSE" => {
                let compatibility = match v.get(1) {
                    None => false,
                    Some(x) if x.is_null_like() => return Err(value_error(None, at)),
                    Some(x) => {
                        let mode = text(x, at)?;
                        if mode.eq_ignore_ascii_case("CANONICAL") {
                            false
                        } else if mode.eq_ignore_ascii_case("COMPATIBILITY") {
                            true
                        } else {
                            return Err(value_error(None, at));
                        }
                    }
                };
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                let s = text(&v[0], at)?;
                let national = is_national(&v[0]);
                let out = decompose(&s, compatibility, national);
                if national {
                    Ok(Value::ntext(out))
                } else {
                    Ok(Value::text(out))
                }
            }
            "NCHR" => {
                let n = number(&v[0], at)?;
                // Measured: NCHR(-1) and NCHR(-0.5) are ORA-06502 in PL/SQL; the number is cut
                // toward zero, and its low 16 bits are the UTF-16 unit of the national set
                // (NCHR(131137) is 'A', NCHR(2147483647) is U+FFFF).
                if n.is_negative() {
                    // Measured: the ORA-06512 line at SYS.STANDARD line 563 comes before that of
                    // the statement.
                    return Err(super::packages::raised_in("SYS.STANDARD", 6502, "ORA-06502: PL/SQL: value or conversion error".into(), &[563]));
                }
                let t = truncated(&n, 0, at)?;
                let code = t.as_integer().ok_or_else(|| not_yet("NCHR of a number beyond the integers of this interpreter"))?;
                let unit = (code as u64 & 0xFFFF) as u32;
                if (0xD800..=0xDFFF).contains(&unit) {
                    return Err(not_yet("NCHR of a surrogate code unit, which a text of Rust cannot hold"));
                }
                let c = char::from_u32(unit).ok_or_else(|| value_error(None, at))?;
                Ok(Value::NText(c.to_string()))
            }
            "ADD_MONTHS" => add_months(date(&v[0], at)?, &number(&v[1], at)?, at),
            "LAST_DAY" => {
                let d = date(&v[0], at)?;
                let (y, m, _) = d.ymd();
                in_range(DateTime::new(y, m, days_in_month(y, m), d.nanos))
            }
            "MONTHS_BETWEEN" => months_between(date(&v[0], at)?, date(&v[1], at)?),
            "NEXT_DAY" => next_day(date(&v[0], at)?, &text(&v[1], at)?, v[1].national(), at),
            // By the case of Oracle's character sets (crate::case_map); the result is of the
            // character set of the argument (SQL Language Reference 23, UPPER, LOWER, INITCAP).
            // UPPER and LOWER take a CLOB or an NCLOB and give one; INITCAP converts it to a
            // VARCHAR2 ("does not support CLOB data directly ... through implicit data conversion").
            "UPPER" | "LOWER" | "INITCAP" => {
                let kind = char_lob_kind(&v[0]);
                let lob_result_kind = kind.filter(|_| f != "INITCAP");
                // INITCAP converts a CLOB or an NCLOB to a VARCHAR2 or an NVARCHAR2 first ("does
                // not support CLOB data directly ... through implicit data conversion").
                let s = match lob_result_kind {
                    Some(_) => lob_or_text(&v[0], at)?,
                    None => text(&v[0], at)?,
                };
                // A CLOB has the case mapping of the national character set too (measured in AL32UTF8:
                // UPPER of the CLOB 'ɐ' is 'Ɐ', of the VARCHAR2 'ɐ').
                let national = is_national(&v[0]) || lob_result_kind.is_some();
                let out = match f {
                    "UPPER" => case_map::upper_text(&s, national),
                    "LOWER" => case_map::lower_text(&s, national),
                    _ => case_map::initcap(&s, national),
                };
                if let Some(kind) = lob_result_kind {
                    lob_result(kind, out, at)
                } else if national {
                    national_text_result(out, at)
                } else {
                    text_result(out, at)
                }
            }
            // TO_BINARY_FLOAT and TO_BINARY_DOUBLE (SQL Language Reference 23, ch. 7): a number,
            // a text, NaN and INF in any case, a BOOLEAN as 1 or 0; with a format, the text is read
            // as TO_NUMBER reads it (measured: TO_BINARY_DOUBLE('1.5', '9.9') is 1.5E+000).
            "TO_BINARY_FLOAT" | "TO_BINARY_DOUBLE" => {
                let x = match (v.get(1), v[0].text_of()) {
                    (Some(fmt), Some(t)) => {
                        let nls = match v.get(2) {
                            Some(p) => convert::nls_params(&text(p, at)?, false).map_err(|l| lost(l, at))?,
                            None => Nls::default(),
                        };
                        let n = convert::parse_number_format(t, &text(fmt, at)?, &nls).map_err(|l| lost(l, at))?;
                        binary::number_to_double(&n)
                    }
                    _ => binary::as_double(&v[0], at)?,
                };
                Ok(if f == "TO_BINARY_FLOAT" {
                    Value::Float(match &v[0] {
                        Value::Float(x) => *x,
                        _ => x as f32,
                    })
                } else {
                    Value::Double(x)
                })
            }
            "NLS_UPPER" | "NLS_LOWER" | "NLS_INITCAP" => {
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                let kind = char_lob_kind(&v[0]);
                let lob_result_kind = kind.filter(|_| f != "NLS_INITCAP");
                let s = match lob_result_kind {
                    Some(_) => lob_or_text(&v[0], at)?,
                    None => text(&v[0], at)?,
                };
                if let Some(p) = v.get(1).filter(|x| !x.is_null_like()) {
                    let _ = nls_sort_parameter(p, at)?;
                }
                let out = match f {
                    "NLS_UPPER" => nls_upper(&s),
                    "NLS_LOWER" => nls_lower(&s),
                    _ => nls_initcap(&s),
                };
                // NLS_UPPER and NLS_LOWER of a LOB give a LOB; NLS_INITCAP converts it to a text. The result "is in the same character
                // set as char" (SQL Language Reference 19, ch. 7; measured: LENGTHB(NLS_INITCAP(Q)) of the NCLOB 'Robert' is 12).
                match lob_result_kind {
                    Some(kind) => lob_result(kind, out, at),
                    None if is_national(&v[0]) => national_text_result(out, at),
                    None => text_result(out, at),
                }
            }
            "NLSSORT" => {
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                let s = text(&v[0], at)?;
                let sort = match v.get(1).filter(|x| !x.is_null_like()) {
                    Some(p) => nls_sort_parameter(p, at)?,
                    None => "BINARY".to_string(),
                };
                if s.is_empty() {
                    return Ok(Value::Null);
                }
                let key = match sort.as_str() {
                    "BINARY" => nls_sort_key(&s, false)?,
                    "BINARY_CI" => nls_sort_key(&s, true)?,
                    "BINARY_AI" => return Err(not_yet("NLSSORT with NLS_SORT=BINARY_AI, whose keys have the accents removed")),
                    other => return Err(not_yet(&format!("NLSSORT with the linguistic sort {other}"))),
                };
                text_result(key, at)
            }
            "NLS_CHARSET_NAME" => {
                let n = number(&v[0], at)?;
                let Some(id) = n.round_scale(0).as_integer() else { return Ok(Value::Null) };
                Ok(match charset_name(id) {
                    Some(name) => Value::text(name.to_string()),
                    None => Value::Null,
                })
            }
            "NLS_CHARSET_ID" => {
                let name = text(&v[0], at)?.to_ascii_uppercase();
                // CHAR_CS is the database character set, NCHAR_CS the national one (SQL Language
                // Reference 23, ch. 7, NLS_CHARSET_ID; T0455).
                let name = match name.as_str() {
                    "CHAR_CS" => crate::charset::other().unwrap_or_else(|| "AL32UTF8".into()),
                    "NCHAR_CS" => "AL16UTF16".into(),
                    _ => name,
                };
                Ok(match charset_id(&name) {
                    Some(id) => Value::Number(Number::parse(&id.to_string()).expect("a character set id is a number")),
                    None => Value::Null,
                })
            }
            "NLS_CHARSET_DECL_LEN" => {
                let bytes = number(&v[0], at)?;
                let id = number(&v[1], at)?;
                let illegal = || package_error(1760, "ORA-01760: illegal argument for function", 264);
                if bytes.is_negative() || id.is_negative() {
                    return Err(illegal());
                }
                let bytes = truncated(&bytes, 0, at)?.as_integer().ok_or_else(illegal)?;
                let id = truncated(&id, 0, at)?.as_integer().ok_or_else(illegal)?;
                if charset_name(id).is_none() {
                    return Err(illegal());
                }
                let len = if id == 2000 { bytes / 2 } else { bytes };
                Ok(Value::Number(Number::parse(&len.to_string()).expect("a length is a number")))
            }
            "LENGTH" => Ok(count(text(&v[0], at)?.chars().count())),
            "SUBSTR" => {
                if let Some(kind) = char_lob_kind(&v[0]) {
                    let length = v.get(2).map(|x| integer(x, at)).transpose()?;
                    return substr_of_clob(kind, &lob_or_text(&v[0], at)?, integer(&v[1], at)?, length, at);
                }
                let s: Vec<char> = text(&v[0], at)?.chars().collect();
                let length = v.get(2).map(|x| integer(x, at)).transpose()?;
                text_result(substr(&s, integer(&v[1], at)?, length).into_iter().collect(), at)
            }
            "INSTR" => {
                let s: Vec<char> = text(&v[0], at)?.chars().collect();
                let sub: Vec<char> = text(&v[1], at)?.chars().collect();
                let from = v.get(2).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
                let nth = v.get(3).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
                // An occurrence below 1 is ORA-06502 (measured: INSTR('banana', 'a', 1, 0)).
                if nth < 1 {
                    return Err(value_error(None, at));
                }
                Ok(count(instr(&s, &sub, from, nth as usize)))
            }
            "LTRIM" | "RTRIM" | "TRIM" => {
                let kind = char_lob_kind(&v[0]);
                let s = match kind {
                    Some(_) => lob_or_text(&v[0], at)?,
                    None => text(&v[0], at)?,
                };
                let set: Vec<char> = match v.get(1) {
                    Some(x) => (if is_char_lob(x) { lob_or_text(x, at)? } else { text(x, at)? }).chars().collect(),
                    None => vec![' '],
                };
                let trimmed = match f {
                    "LTRIM" => s.trim_start_matches(|c| set.contains(&c)),
                    "RTRIM" => s.trim_end_matches(|c| set.contains(&c)),
                    _ => s.trim_matches(' '),
                };
                match kind {
                    Some(kind) => lob_result(kind, trimmed.to_string(), at),
                    None => text_result(trimmed.to_string(), at),
                }
            }
            "LPAD" | "RPAD" => {
                let kind = char_lob_kind(&v[0]);
                let s_text: String = match kind {
                    Some(_) => lob_or_text(&v[0], at)?,
                    None => text(&v[0], at)?,
                };
                let s: Vec<char> = s_text.chars().collect();
                let n = integer(&v[1], at)?;
                let pad: Vec<char> = match v.get(2) {
                    Some(x) => (if is_char_lob(x) { lob_or_text(x, at)? } else { text(x, at)? }).chars().collect(),
                    None => vec![' '],
                };
                if kind.is_some() && (n < 1 || s.is_empty()) {
                    return Err(not_yet(&format!("{f} of a CLOB or an NCLOB without characters, or to less than 1 character, which was not measured. Put it into a VARCHAR2 first")));
                }
                if n < 1 {
                    return Ok(Value::Null);
                }
                let n = n as usize;
                if kind.is_none() && n > LONGEST {
                    return Err(value_error(Some("character string buffer too small"), at));
                }
                if kind.is_some() && n > 1_000_000 {
                    return Err(not_yet("LPAD or RPAD of a CLOB or an NCLOB to more than 1000000 characters, which was not measured. Use DBMS_LOB or a loop"));
                }
                // n is the display length of the result, which differs from the number of characters
                // in some multibyte character sets (SQL Language Reference 23, ch. 7, LPAD, RPAD; the
                // same in 19c and 26ai). No manual gives the display length of a character: Oracle
                // Database Free 23.26.4 has 1 for each ASCII character, also a control character, in
                // AL32UTF8 and JA16SJIS, but 2 for 日 and ア in both, 1 for Α and Ж in AL32UTF8 and 2
                // in JA16SJIS, and a cut wide character becomes a blank (T0497, docs/evidence/plsql.md).
                // So a character other than ASCII which would be counted is refused, in any character
                // set, NCHAR and NVARCHAR2 too. The message names the pad when only the pad has them
                // (T0568).
                let what = if !s.iter().all(char::is_ascii) {
                    Some("of a text")
                } else if s.len() < n && !pad.iter().all(char::is_ascii) {
                    Some("with a pad")
                } else {
                    None
                };
                if let Some(what) = what {
                    return Err(not_yet(&format!(
                        "{f} {what} with characters other than ASCII: n is the length of the result as displayed on a terminal \
                         (SQL Language Reference 23, ch. 7, {f}), and no manual gives the display length of such a character, \
                         which Oracle has as 1 or 2 by the character and the character set (T0497)"
                    )));
                }
                let padded: String = if s.len() >= n {
                    s[..n].iter().collect()
                } else {
                    let fill: String = pad.iter().cycle().take(n - s.len()).collect();
                    let s: String = s.iter().collect();
                    if f == "LPAD" { fill + &s } else { s + &fill }
                };
                match kind {
                    Some(kind) => lob_result(kind, padded, at),
                    None => text_result(padded, at),
                }
            }
            "REPLACE" => {
                if v[0].is_null_like() {
                    return Ok(Value::Null);
                }
                let kind = char_lob_kind(&v[0]);
                let s = match kind {
                    Some(_) => lob_or_text(&v[0], at)?,
                    None => text(&v[0], at)?,
                };
                let unchanged = |s: String| match kind {
                    Some(kind) => lob_result(kind, s, at),
                    None => text_result(s, at),
                };
                if v[1].is_null_like() {
                    return unchanged(s);
                }
                let with = match v.get(2) {
                    Some(x) if !x.is_null_like() => if is_char_lob(x) { lob_or_text(x, at)? } else { text(x, at)? },
                    _ => String::new(),
                };
                let search = if is_char_lob(&v[1]) { lob_or_text(&v[1], at)? } else { text(&v[1], at)? };
                if search.is_empty() {
                    return unchanged(s);
                }
                let out = s.replace(&search, &with);
                match kind {
                    Some(kind) => lob_result(kind, out, at),
                    None => text_result(out, at),
                }
            }
            "CONCAT" => {
                // CONCAT is the concatenation operator || (SQL Language Reference 19, ch. 7,
                // CONCAT: "equivalent to the concatenation operator").
                if v.iter().any(|x| matches!(x, Value::Lob(_))) {
                    return concatenated_clob(concatenated_lob(self, &args[0], &args[1]), [&v[0], &v[1]], at);
                }
                let a = if v[0].is_null_like() { String::new() } else { text(&v[0], at)? };
                let b = if v[1].is_null_like() { String::new() } else { text(&v[1], at)? };
                text_result(a + &b, at)
            }
            "TRANSLATE" => {
                let (s, from, to) = (text(&v[0], at)?, text(&v[1], at)?, text(&v[2], at)?);
                let (from, to): (Vec<char>, Vec<char>) = (from.chars().collect(), to.chars().collect());
                let translated = s
                    .chars()
                    .filter_map(|c| match from.iter().position(|x| *x == c) {
                        Some(i) => to.get(i).copied(),
                        None => Some(c),
                    })
                    .collect();
                // Measured: LENGTHB(TRANSLATE(Q, 'R', 'S')) of the NCLOB 'Robert' is 12.
                if is_national(&v[0]) {
                    national_text_result(translated, at)
                } else {
                    text_result(translated, at)
                }
            }
            "CHR" => chr(&number(&v[0], at)?, at),
            "ASCII" => {
                let s = lob_or_text(&v[0], at)?;
                let national = is_national(&v[0]);
                let code = match s.chars().next() {
                    // "the decimal representation in the database character set of the first
                    // character" (SQL Language Reference 23, ch. 7, ASCII): its bytes there (T0455).
                    Some(c) if !national && crate::charset::other().is_some() => {
                        text_encoded(c.encode_utf8(&mut [0u8; 4]))?.iter().fold(0, |n, b| n << 8 | i64::from(*b))
                    }
                    c => c.map_or(0, |c| ascii_code(c, national)),
                };
                Ok(Value::Number(Number::parse(&code.to_string()).expect("a whole number is a NUMBER")))
            }
            "ABS" | "SIGN" | "CEIL" | "FLOOR" => {
                let n = number(&v[0], at)?;
                let zero = Number::ZERO;
                Ok(Value::Number(match f {
                    "ABS" if n.is_negative() => n.negated(),
                    "ABS" => n,
                    "SIGN" => Number::from_i32(match n.cmp(&zero) {
                        std::cmp::Ordering::Less => -1,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    }),
                    "CEIL" => ceil_or_floor(&n, true, at)?,
                    _ => ceil_or_floor(&n, false, at)?,
                }))
            }
            "ROUND" | "TRUNC" => {
                let n = number(&v[0], at)?;
                let scale = v.get(1).map(|x| integer(x, at)).transpose()?.map_or(0, clamped_scale);
                Ok(Value::Number(if f == "ROUND" { n.round_scale(scale) } else { truncated(&n, scale, at)? }))
            }
            "REMAINDER" => {
                let (n, m) = (number(&v[0], at)?, number(&v[1], at)?);
                // In a PL/SQL expression a divisor of zero is ORA-06502, not ORA-01476
                // (measured: REMAINDER(11, 0)).
                if m.cmp(&Number::ZERO).is_eq() {
                    return Err(value_error(None, at));
                }
                // REMAINDER is n - m*N, N the nearest integer to n/m, an x.5 to the even one
                // (SQL Language Reference 23, REMAINDER; measured: REMAINDER(5, 2) is 1,
                // REMAINDER(7, 2) is -1, REMAINDER(-5, 2) is -1).
                let rest = n.modulo(&m).map_err(|_| value_error(None, at))?;
                let exact = n.sub(&rest).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                let q0 = exact.div(&m).map_err(|_| value_error(None, at))?;
                let abs = |x: &Number| if x.is_negative() { x.negated() } else { x.clone() };
                let two = Number::from_i32(2);
                let twice = abs(&rest).mul(&two).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                let odd = q0.modulo(&two).map_err(|_| value_error(None, at)).is_ok_and(|r| !r.is_zero());
                let bump = match twice.cmp(&abs(&m)) {
                    std::cmp::Ordering::Greater => true,
                    std::cmp::Ordering::Equal => odd,
                    std::cmp::Ordering::Less => false,
                };
                let q = if bump {
                    let step = if n.is_negative() != m.is_negative() { Number::from_i32(-1) } else { Number::from_i32(1) };
                    q0.add(&step).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?
                } else {
                    q0
                };
                let prod = m.mul(&q).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))?;
                n.sub(&prod).map(Value::Number).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))
            }
            "SQRT" => {
                let n = number(&v[0], at)?;
                // Measured: SQRT(-1) in PL/SQL is ORA-06502; in SQL it is ORA-01428.
                if n.is_negative() {
                    return Err(value_error(None, at));
                }
                math_value(math::sqrt(&n), at)
            }
            "EXP" => {
                let n = number(&v[0], at)?;
                math_value(math::exp(&n), at)
            }
            "LN" => {
                let n = number(&v[0], at)?;
                if n.is_negative() || n.is_zero() {
                    return Err(value_error(None, at));
                }
                math_value(math::ln(&n), at)
            }
            "LOG" => {
                let (base, n) = (number(&v[0], at)?, number(&v[1], at)?);
                if base.is_negative() || base.is_zero() || base.cmp(&Number::from_i32(1)).is_eq() || n.is_negative() || n.is_zero() {
                    return Err(value_error(None, at));
                }
                math_value(math::log(&base, &n), at)
            }
            "SIN" | "COS" | "TAN" | "ATAN" | "SINH" | "COSH" | "TANH" => {
                let n = number(&v[0], at)?;
                let r = match f {
                    "SIN" => math::sin(&n),
                    "COS" => math::cos(&n),
                    "TAN" => math::tan(&n),
                    "ATAN" => math::atan(&n),
                    "SINH" => math::sinh(&n),
                    "COSH" => math::cosh(&n),
                    _ => math::tanh(&n),
                };
                math_value(r, at)
            }
            "ASIN" | "ACOS" => {
                let n = number(&v[0], at)?;
                let one = Number::from_i32(1);
                // Measured: the PL/SQL package STANDARD raises ORA-06502 of line 309 (ASIN) and
                // 303 (ACOS) for a value out of -1 to 1; SQL gives ORA-01428.
                if n.cmp(&one) == std::cmp::Ordering::Greater || n.cmp(&one.negated()) == std::cmp::Ordering::Less {
                    return Err(standard_error(if f == "ASIN" { 309 } else { 303 }));
                }
                math_value(if f == "ASIN" { math::asin(&n) } else { math::acos(&n) }, at)
            }
            "ATAN2" => {
                let (y, x) = (number(&v[0], at)?, number(&v[1], at)?);
                if y.is_zero() && x.is_zero() {
                    // Measured: atan2(0, 0) is ORA-06502 of line 315 of the package STANDARD.
                    return Err(standard_error(315));
                }
                math_value(math::atan2(&y, &x), at)
            }
            "BITAND" => {
                // Measured: the arguments are cut toward zero; negative ones as two's complement.
                let a = truncated(&number(&v[0], at)?, 0, at)?.as_integer().ok_or_else(|| not_yet("BITAND of a number beyond the 64 bits of PL/SQL integers here"))?;
                let b = truncated(&number(&v[1], at)?, 0, at)?.as_integer().ok_or_else(|| not_yet("BITAND of a number beyond the 64 bits of PL/SQL integers here"))?;
                let r = (a & b).to_string();
                Ok(Value::Number(Number::parse(&r).ok_or_else(|| value_error(None, at))?))
            }
            "REVERSE" => text_result(text(&v[0], at)?.chars().rev().collect(), at),
            "ASCIISTR" => Ok(Value::text(asciistr(&text(&v[0], at)?))),
            "UNISTR" => text_result(unistr(&text(&v[0], at)?)?, at),
            "LENGTHB" => {
                if is_char_lob(&v[0]) {
                    let _ = lob_or_text(&v[0], at)?;
                    return Err(byte_lob_words("LENGTHB", at));
                }
                // Of a BLOB its bytes, as LENGTH (measured: LENGTHB of a BLOB of one byte is 1).
                if matches!(&v[0], Value::Lob(l) if l.kind == LobType::Blob) {
                    return of_clob("LENGTH", v, at);
                }
                let s = text(&v[0], at)?;
                Ok(count(if v[0].national() { s.encode_utf16().count() * 2 } else { text_bytes(&s)? }))
            }
            "LENGTHC" | "LENGTH4" => match char_lob_kind(&v[0]) {
                Some(_) => Ok(count(lob_or_text(&v[0], at)?.chars().count())),
                None => Ok(count(text(&v[0], at)?.chars().count())),
            },
            "LENGTH2" => match char_lob_kind(&v[0]) {
                Some(_) => Ok(count(lob_or_text(&v[0], at)?.encode_utf16().count())),
                None => Ok(count(text(&v[0], at)?.encode_utf16().count())),
            },
            "SUBSTRB" | "SUBSTRC" | "SUBSTR2" | "SUBSTR4" => {
                let lob = is_char_lob(&v[0]);
                if lob && f == "SUBSTRB" {
                    let _ = lob_or_text(&v[0], at)?;
                    return Err(byte_lob_words("SUBSTRB", at));
                }
                // SUBSTRC, SUBSTR2 and SUBSTR4 take a CLOB, although their page does not allow it (measured: SUBSTRC(C, 1)). Whether the
                // result is a LOB, which could be longer than a text and without characters no NULL, was not measured.
                let s = if lob { lob_or_text(&v[0], at)? } else { text(&v[0], at)? };
                let position = integer(&v[1], at)?;
                let length = v.get(2).map(|x| integer(x, at)).transpose()?;
                let out = match f {
                    "SUBSTRB" if v[0].national() => return national_text_result(national_substrb(&s, position, length)?, at),
                    "SUBSTRB" => substrb(&s, position, length)?,
                    "SUBSTR2" => {
                        let units: Vec<u16> = s.encode_utf16().collect();
                        let out = substr_units(&units, position, length);
                        String::from_utf16(&out).map_err(|_| not_yet("SUBSTR2 which cuts a character of two UTF-16 units"))?
                    }
                    "SUBSTR4" => {
                        let units: Vec<u32> = s.chars().map(u32::from).collect();
                        let out = substr_units(&units, position, length);
                        out.into_iter().map(|x| char::from_u32(x).ok_or_else(|| not_yet("SUBSTR4 of a value which is no character"))).collect::<Done<String>>()?
                    }
                    _ => {
                        let units: Vec<char> = s.chars().collect();
                        substr_units(&units, position, length).into_iter().collect()
                    }
                };
                if lob {
                    if out.is_empty() || out.encode_utf16().count() * 2 > LONGEST || text_bytes(&out)? > LONGEST {
                        return Err(not_yet(&format!("{f} of a CLOB or an NCLOB whose result has no characters or is longer than a VARCHAR2, which was not measured. Use SUBSTR")));
                    }
                    return Ok(if is_national(&v[0]) { Value::ntext(out) } else { Value::text(out) });
                }
                text_result(out, at)
            }
            "INSTRB" | "INSTRC" | "INSTR2" | "INSTR4" => {
                let lob = is_char_lob(&v[0]) || is_char_lob(&v[1]);
                if f == "INSTRB" && lob {
                    if is_char_lob(&v[0]) {
                        let _ = lob_or_text(&v[0], at)?;
                    }
                    if is_char_lob(&v[1]) {
                        let _ = lob_or_text(&v[1], at)?;
                    }
                    return Err(byte_lob_words("INSTRB", at));
                }
                let s = if is_char_lob(&v[0]) { lob_or_text(&v[0], at)? } else { text(&v[0], at)? };
                let sub = if is_char_lob(&v[1]) { lob_or_text(&v[1], at)? } else { text(&v[1], at)? };
                let from = v.get(2).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
                let nth = v.get(3).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
                if nth < 1 {
                    return if lob {
                        Err(raised(1428, &format!("ORA-01428: Argument {nth} is out of range."), at))
                    } else {
                        Err(value_error(None, at))
                    };
                }
                if lob && (from == 0 || s.is_empty() || sub.is_empty()) {
                    return Ok(count(0));
                }
                let at_pos = match f {
                    "INSTRB" => instr_units(s.as_bytes(), sub.as_bytes(), from, nth as usize),
                    "INSTRC" => {
                        let (a, b): (Vec<char>, Vec<char>) = (s.chars().collect(), sub.chars().collect());
                        instr_units(&a, &b, from, nth as usize)
                    }
                    "INSTR2" => {
                        let (a, b): (Vec<u16>, Vec<u16>) = (s.encode_utf16().collect(), sub.encode_utf16().collect());
                        instr_units(&a, &b, from, nth as usize)
                    }
                    _ => {
                        let (a, b): (Vec<u32>, Vec<u32>) = (s.chars().map(u32::from).collect(), sub.chars().map(u32::from).collect());
                        instr_units(&a, &b, from, nth as usize)
                    }
                };
                Ok(count(at_pos))
            }
            "POWER" => {
                let (a, b) = (number(&v[0], at)?, number(&v[1], at)?);
                match a.pow(&b) {
                    Ok(n) => Ok(Value::Number(n)),
                    // Measured: POWER(0, -1) and POWER(10, 127) are ORA-06502 in PL/SQL (SQL
                    // gives ORA-01426 for POWER(10, 127)).
                    Err(_) => Err(value_error(None, at)),
                }
            }
            _ => Err(not_yet(&format!("the function {f}"))),
        }
    }

    /// A function of SQL with an argument of BINARY_FLOAT or BINARY_DOUBLE (SQL Language Reference
    /// 19, ch. 7; measured on Oracle Database Free 23.26.4, docs/evidence/plsql.md,
    /// plsql-binary-float): the result is a BINARY_DOUBLE for the transcendental functions, LOG,
    /// POWER and ATAN2; the type of the higher numeric precedence for REMAINDER, GREATEST, LEAST,
    /// the one-argument functions and NULLIF (which gives its first argument back).
    fn binary_call(&self, f: &str, v: &[Value], at: Pos) -> Done<Value> {
        if f == "NULLIF" {
            if v[0].is_null_like() {
                return Ok(Value::Null);
            }
            return Ok(if compare(Binary::Equal, &v[0], &v[1], at)? == Value::Boolean(true) { Value::Null } else { v[0].clone() });
        }
        if f == "GREATEST" || f == "LEAST" {
            return self.extreme(f == "GREATEST", v, at);
        }
        if v.iter().any(Value::is_null_like) {
            return Ok(Value::Null);
        }
        match (f, v) {
            ("ABS" | "SIGN" | "CEIL" | "FLOOR" | "ROUND" | "TRUNC" | "SQRT", [x]) => binary::math(f, x),
            // With a number of digits ROUND and TRUNC give a NUMBER (SQL Language Reference 19,
            // ch. 7, ROUND (number), TRUNC (number)), of the value the binary one has.
            ("ROUND" | "TRUNC", [x, digits]) => {
                let n = binary::to_number(x, at)?;
                let raw = match digits {
                    Value::Float(_) | Value::Double(_) => i64::from(binary::to_pls_integer(digits, at)?),
                    d => integer(d, at)?,
                };
                let scale = clamped_scale(raw);
                Ok(Value::Number(if f == "ROUND" { n.round_scale(scale) } else { truncated(&n, scale, at)? }))
            }
            // "If the argument is BINARY_FLOAT, then the function returns BINARY_DOUBLE. Otherwise
            // the function returns the same numeric data type as the argument" (SQL Language
            // Reference 19, ch. 7, EXP, LN, SIN and the like).
            ("EXP" | "LN" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "SINH" | "COSH" | "TANH", [x]) => {
                let a = binary::as_double(x, at)?;
                let r = match f {
                    "EXP" => a.exp(),
                    "LN" => a.ln(),
                    "SIN" => a.sin(),
                    "COS" => a.cos(),
                    "TAN" => a.tan(),
                    "ASIN" => a.asin(),
                    "ACOS" => a.acos(),
                    "ATAN" => a.atan(),
                    "SINH" => a.sinh(),
                    "COSH" => a.cosh(),
                    _ => a.tanh(),
                };
                Ok(Value::Double(r))
            }
            // "If any argument is BINARY_FLOAT or BINARY_DOUBLE, then the function returns
            // BINARY_DOUBLE" (SQL Language Reference 19, ch. 7, POWER, LOG, ATAN2); the special
            // values are IEEE's, as Oracle gives them (measured: POWER(0, -1) is Inf, LOG(0, 2) 0,
            // ATAN2(0, 0) 0).
            ("POWER", [x, y]) => Ok(Value::Double(binary::as_double(x, at)?.powf(binary::as_double(y, at)?))),
            ("LOG", [base, n]) => {
                let (b, x) = (binary::as_double(base, at)?, binary::as_double(n, at)?);
                // A result of 0 is +0 (measured: 1 / LOG(0d, 2) is Inf).
                Ok(Value::Double(x.ln() / b.ln() + 0.0))
            }
            // Of two zeros of any sign it is 0, not the pi of IEEE (measured: ATAN2(0d, -0d), ATAN2(-0d, -0d)).
            ("ATAN2", [y, x]) => {
                let (y, x) = (binary::as_double(y, at)?, binary::as_double(x, at)?);
                Ok(Value::Double(if y == 0.0 && x == 0.0 { 0.0 } else { y.atan2(x) }))
            }
            // A number, no binary one (measured: BITAND(5d, 3d), BITAND(5f, 3f) and BITAND(5d, 3f) are 1). Whether it is that of PLS_INTEGER,
            // which rounds a fraction and has 32 bits, or that of NUMBER, which cuts it (SQL Language Reference 19, ch. 7, BITAND),
            // was not measured, so only the values on which they agree are done.
            ("BITAND", [x, y]) if binary::is_binary(x) && binary::is_binary(y) => {
                let whole = |x: &Value| -> Done<i32> {
                    let d = binary::as_double(x, at)?;
                    if d.fract() == 0.0 && d >= f64::from(i32::MIN) && d <= f64::from(i32::MAX) {
                        Ok(d as i32)
                    } else {
                        Err(not_yet("BITAND of a BINARY_FLOAT or a BINARY_DOUBLE which is no whole number of 32 bits, which was not measured. Put it into a NUMBER first"))
                    }
                };
                Ok(Value::Number(Number::from_i32(whole(x)? & whole(y)?)))
            }
            // "Oracle determines the argument with the highest numeric precedence, implicitly
            // converts the remaining arguments to that data type, and returns that data type" (SQL
            // Language Reference 19, ch. 7, REMAINDER).
            ("REMAINDER", [x, y]) => {
                let double = matches!(x, Value::Double(_)) || matches!(y, Value::Double(_));
                let (a, b) = if double { (binary::as_double(x, at)?, binary::as_double(y, at)?) } else { (f64::from(binary::as_float(x, at)?), f64::from(binary::as_float(y, at)?)) };
                let r = binary::remainder(a, b);
                Ok(if double { Value::Double(r) } else { Value::Float(r as f32) })
            }
            // Other functions of the module with an argument of either type (SUBSTR('abc', 2d),
            // CHR(65d)) are refused as not done.
            _ => Err(not_yet(&format!("{f} of a BINARY_FLOAT or a BINARY_DOUBLE"))),
        }
    }

    /// NVL of a NULL: the second argument as the type of the first, where the compiler knows it.
    fn like_first(&self, first: &Expr, second: Value, at: Pos) -> Done<Value> {
        if second.is_null_like() {
            return Ok(Value::Null);
        }
        Ok(match family_of(self, first) {
            Some(Family::Number) => Value::Number(number(&second, at)?),
            Some(Family::Text) => Value::text(text(&second, at)?),
            Some(Family::Lob(kind @ (LobType::Clob | LobType::Nclob))) => fitted(second, &Type::Lob(kind), false, at)?,
            _ => varchar2(second),
        })
    }

    /// GREATEST and LEAST: the arguments as the type of the first, or with a numeric first as the
    /// one with the highest numeric precedence (SQL Language Reference 19, ch. 7, GREATEST and
    /// LEAST); NULL if one is NULL; a CLOB is a VARCHAR2 there, an NCLOB an NVARCHAR2. Measured:
    /// GREATEST('10', 9) is 9, LEAST(2, '10') is 2, GREATEST(1, 2d) is 2.0E+000, GREATEST(C, 'x') a VARCHAR2.
    fn extreme(&self, greatest: bool, v: &[Value], at: Pos) -> Done<Value> {
        use std::cmp::Ordering::{Greater, Less};
        if v.iter().any(Value::is_null_like) {
            return Ok(Value::Null);
        }
        let first = &v[0];
        if v.iter().any(is_char_lob) {
            if !v.iter().all(|x| is_char_lob(x) || x.text_of().is_some()) {
                return Err(not_yet("GREATEST or LEAST of a CLOB or an NCLOB and a value which is not a text, which was not measured. Put the value into a VARCHAR2 first"));
            }
            let texts = v
                .iter()
                .map(|x| Ok(if is_national(x) { Value::ntext(text(x, at)?) } else { Value::text(text(x, at)?) }))
                .collect::<Done<Vec<Value>>>()?;
            return self.extreme(greatest, &texts, at);
        }
        if matches!(first, Value::Number(_) | Value::Integer(..) | Value::Float(_) | Value::Double(_)) {
            let double = v.iter().any(|x| matches!(x, Value::Double(_)));
            let float = v.iter().any(|x| matches!(x, Value::Float(_)));
            if double || float {
                let as_kind = |x: &Value| -> Done<Value> {
                    Ok(if double { Value::Double(binary::as_double(x, at)?) } else { Value::Float(binary::as_float(x, at)?) })
                };
                let mut best = as_kind(first)?;
                for x in &v[1..] {
                    let x = as_kind(x)?;
                    let o = order(&x, &best, at)?;
                    if (greatest && o == Greater) || (!greatest && o == Less) {
                        best = x;
                    }
                }
                return Ok(best);
            }
        }
        let as_first = |x: &Value| -> Done<Value> {
            Ok(match first {
                Value::Number(_) | Value::Integer(..) => Value::Number(number(x, at)?),
                Value::Text(_) | Value::Char(_) => Value::Text(text(x, at)?),
                Value::NText(_) | Value::NChar(_) => Value::ntext(text(x, at)?),
                _ => x.clone(),
            })
        };
        let mut best = as_first(first)?;
        for x in &v[1..] {
            let x = as_first(x)?;
            let o = order(&x, &best, at)?;
            if (greatest && o == Greater) || (!greatest && o == Less) {
                best = x;
            }
        }
        Ok(best)
    }
}

/// The result of a function of `math` as a value: a result of 1.0 x 10^126 or more is
/// ORA-01426, numeric overflow (SQL Language Reference 23, "NUMBER Data Type", 2-12; Oracle
/// Database Free 23.26.4 gives a corrupted value in PL/SQL, docs/evidence/plsql.md, "A result of
/// 1.0 x 10^126 or more"), and what else is ORA-06502.
fn math_value(r: Result<Number, Arithmetic>, at: Pos) -> Done<Value> {
    match r {
        Ok(n) => Ok(Value::Number(n)),
        Err(Arithmetic::Overflow) => Err(raised(1426, "ORA-01426: numeric overflow", at)),
        Err(_) => Err(value_error(None, at)),
    }
}

/// An error raised by a function of the PL/SQL package STANDARD, which has the line of the
/// package body in its error stack (measured: ASIN line 309, ACOS line 303, ATAN2 line 315,
/// NLS_CHARSET_DECL_LEN ORA-01760 line 264).
fn package_error(code: i32, message: &str, line: u32) -> Stop {
    let mut r = Raised::new(code, message.into());
    r.lines.push(Trace::Package("SYS.STANDARD", line));
    Stop::Raised(r)
}

/// ORA-06502 raised by a function of the PL/SQL package STANDARD.
fn standard_error(line: u32) -> Stop {
    package_error(6502, "ORA-06502: PL/SQL: value or conversion error", line)
}

impl Machine<'_> {
    /// REGEXP_LIKE, REGEXP_COUNT, REGEXP_INSTR, REGEXP_SUBSTR and REGEXP_REPLACE (SQL Language
    /// Reference 23, ch. 7, "Regular Expression Functions"; measured on Oracle Database Free
    /// 23.26.4): the positions count characters, NULL arguments give NULL (but a NULL pattern to
    /// REGEXP_REPLACE gives the source, and a NULL replacement removes the match), and positions
    /// and occurrences below 1 are ORA-01428 with the value.
    fn regexp_call(&self, f: &str, v: &[Value], at: Pos) -> Done<Value> {
        let source = &v[0];
        if source.is_null_like() {
            return Ok(Value::Null);
        }
        let source_kind = char_lob_kind(source);
        // Measured: REGEXP_COUNT of a freed CLOB is NULL, without the ORA-22275 of the other functions.
        if matches!(source, Value::Lob(l) if !l.valid) {
            return if f == "REGEXP_COUNT" { Ok(Value::Null) } else { Err(not_yet(&format!("{f} of a freed CLOB or NCLOB, which was not measured"))) };
        }
        let s = if source_kind.is_some() { lob_or_text(source, at)? } else { text(source, at)? };
        // REGEXP_SUBSTR and REGEXP_REPLACE of a CLOB or an NCLOB give one (SQL Language Reference
        // 19, ch. 7, REGEXP_SUBSTR, REGEXP_REPLACE: "returns CLOB if the first argument is a LOB").
        let done = |t: String| -> Done<Value> {
            match source_kind {
                Some(kind) => lob_result(kind, t, at),
                None => text_result(t, at),
            }
        };
        let pattern = &v[1];
        if pattern.is_null_like() {
            return if f == "REGEXP_REPLACE" { done(s) } else { Ok(Value::Null) };
        }
        let pattern = if is_char_lob(pattern) { lob_or_text(pattern, at)? } else { text(pattern, at)? };
        let too_small = |n: i64| -> Done<()> {
            if n < 1 { Err(raised(1428, &format!("ORA-01428: Argument {n} is out of range."), at)) } else { Ok(()) }
        };
        let optional_number = |i: usize, default: i64| -> Done<Option<i64>> {
            match v.get(i) {
                None => Ok(Some(default)),
                Some(x) if x.is_null_like() => Ok(None),
                Some(x) => Ok(Some(integer(x, at)?)),
            }
        };
        let param = |i: usize| -> Done<Option<String>> {
            match v.get(i) {
                None => Ok(None),
                Some(x) if x.is_null_like() => Ok(None),
                Some(x) => Ok(Some(text(x, at)?)),
            }
        };
        let position = |index: usize| -> Done<Option<i64>> {
            match optional_number(index, 1)? {
                Some(p) => {
                    too_small(p)?;
                    Ok(Some(p))
                }
                None => Ok(None),
            }
        };
        match f {
            "REGEXP_LIKE" => {
                let param = param(2)?;
                let re = regex_of(&pattern, param.as_deref(), at)?;
                Ok(Value::Boolean(re.is_match(&s)))
            }
            "REGEXP_COUNT" => {
                let Some(position) = position(2)? else { return Ok(Value::Null) };
                let param = param(3)?;
                let re = regex_of(&pattern, param.as_deref(), at)?;
                let Some((byte_start, _)) = char_start(&s, position as usize) else { return Ok(count(0)); };
                Ok(count(re.find_iter(&s[byte_start..]).count()))
            }
            "REGEXP_INSTR" => {
                let Some(position) = position(2)? else { return Ok(Value::Null) };
                let occurrence = match optional_number(3, 1)? {
                    Some(n) => {
                        too_small(n)?;
                        n as usize
                    }
                    None => return Ok(Value::Null),
                };
                let return_option = match optional_number(4, 0)? {
                    Some(n) if n == 0 || n == 1 => n,
                    Some(other) => return Err(raised(1428, &format!("ORA-01428: Argument {other} is out of range."), at)),
                    None => return Ok(Value::Null),
                };
                let param = param(5)?;
                let subexpr = match optional_number(6, 0)? {
                    Some(n) if n >= 0 => n as usize,
                    Some(other) => return Err(raised(1428, &format!("ORA-01428: Argument {other} is out of range."), at)),
                    None => return Ok(Value::Null),
                };
                let re = regex_of(&pattern, param.as_deref(), at)?;
                let Some((byte_start, base_chars)) = char_start(&s, position as usize) else { return Ok(count(0)); };
                let hay = &s[byte_start..];
                let mut found = None;
                if subexpr == 0 {
                    for (k, m) in re.find_iter(hay).enumerate() {
                        if k + 1 == occurrence {
                            found = Some((m.start(), m.end()));
                            break;
                        }
                    }
                } else {
                    for (k, c) in re.captures_iter(hay).enumerate() {
                        if k + 1 == occurrence {
                            found = c.get(subexpr).map(|m| (m.start(), m.end()));
                            break;
                        }
                    }
                }
                Ok(match found {
                    Some((a, b)) => count(base_chars + if return_option == 0 { s[byte_start..byte_start + a].chars().count() + 1 } else { s[byte_start..byte_start + b].chars().count() + 1 }),
                    None => count(0),
                })
            }
            "REGEXP_SUBSTR" => {
                let Some(position) = position(2)? else { return Ok(Value::Null) };
                let occurrence = match optional_number(3, 1)? {
                    Some(n) => {
                        too_small(n)?;
                        n as usize
                    }
                    None => return Ok(Value::Null),
                };
                let param = param(4)?;
                let subexpr = match optional_number(5, 0)? {
                    Some(n) if n >= 0 => n as usize,
                    Some(other) => return Err(raised(1428, &format!("ORA-01428: Argument {other} is out of range."), at)),
                    None => return Ok(Value::Null),
                };
                let re = regex_of(&pattern, param.as_deref(), at)?;
                let Some((byte_start, _)) = char_start(&s, position as usize) else { return Ok(Value::Null); };
                let hay = &s[byte_start..];
                let mut found: Option<String> = None;
                if subexpr == 0 {
                    if let Some(m) = re.find_iter(hay).nth(occurrence - 1) {
                        found = Some(m.as_str().to_string());
                    }
                } else if let Some(c) = re.captures_iter(hay).nth(occurrence - 1) {
                    found = c.get(subexpr).map(|m| m.as_str().to_string());
                }
                match found {
                    Some(t) => if source_kind.is_some() && t.is_empty() { Ok(Value::Null) } else { done(t) },
                    None => Ok(Value::Null),
                }
            }
            "REGEXP_REPLACE" => {
                let replacement = match v.get(2) {
                    Some(x) if !x.is_null_like() => if is_char_lob(x) { lob_or_text(x, at)? } else { text(x, at)? },
                    _ => String::new(),
                };
                let Some(position) = position(3)? else { return Ok(Value::Null) };
                let occurrence = match optional_number(4, 0)? {
                    Some(n) if n >= 0 => n as usize,
                    Some(other) => return Err(raised(1428, &format!("ORA-01428: Argument {other} is out of range."), at)),
                    None => return Ok(Value::Null),
                };
                let param = param(5)?;
                let re = regex_of(&pattern, param.as_deref(), at)?;
                let Some((byte_start, _)) = char_start(&s, position as usize) else { return done(s); };
                let mut out = s[..byte_start].to_string();
                let mut last = byte_start;
                let mut count_matches = 0usize;
                for caps in re.captures_iter(&s[byte_start..]) {
                    let Some(m) = caps.get(0) else { continue };
                    count_matches += 1;
                    if occurrence != 0 && count_matches != occurrence {
                        continue;
                    }
                    out.push_str(&s[last..byte_start + m.start()]);
                    if replacement.contains('\\') {
                        let mut chars = replacement.chars();
                        while let Some(c) = chars.next() {
                            if c == '\\' {
                                match chars.next() {
                                    Some(d) if d.is_ascii_digit() => {
                                        let n = d.to_digit(10).unwrap_or(0) as usize;
                                        if let Some(g) = caps.get(n) {
                                            out.push_str(g.as_str());
                                        }
                                    }
                                    Some('\\') => out.push('\\'),
                                    Some(other) => {
                                        out.push('\\');
                                        out.push(other);
                                    }
                                    None => out.push('\\'),
                                }
                            } else {
                                out.push(c);
                            }
                        }
                    } else {
                        out.push_str(&replacement);
                    }
                    last = byte_start + m.end();
                    if occurrence != 0 && count_matches == occurrence {
                        break;
                    }
                }
                out.push_str(&s[last..]);
                done(out)
            }
            _ => Err(not_yet(&format!("the function {f}"))),
        }
    }
}

/// A regular expression from a pattern and the match parameter of Oracle (SQL Language Reference 23,
/// REGEXP_LIKE): i, c, n, m, x.
fn regex_of(pattern: &str, param: Option<&str>, _at: Pos) -> Done<Regex> {
    let mut b = RegexBuilder::new(pattern);
    let (mut insensitive, mut sensitive) = (false, false);
    if let Some(p) = param {
        for c in p.chars() {
            match c {
                'i' => {
                    insensitive = true;
                    b.case_insensitive(true);
                }
                'c' => {
                    sensitive = true;
                    b.case_insensitive(false);
                }
                'n' => {
                    b.dot_matches_new_line(true);
                }
                'm' => {
                    b.multi_line(true);
                }
                'x' => {
                    b.ignore_whitespace(true);
                }
                other => return Err(not_yet(&format!("the match parameter {other:?} of a regular expression"))),
            }
        }
    }
    if insensitive && sensitive {
        return Err(not_yet("a regular expression with both i and c as its match parameter"));
    }
    b.build().map_err(|_| not_yet("this regular expression, which the engine of regular expressions here does not take"))
}

/// The byte at which character position (from 1) begins, if it is not after the end, and the
/// number of characters before it.
fn char_start(s: &str, position: usize) -> Option<(usize, usize)> {
    let n = s.chars().count();
    if position > n {
        return None;
    }
    let mut byte = 0;
    for (k, (_i, c)) in s.char_indices().enumerate() {
        if k + 1 == position {
            return Some((byte, k));
        }
        byte += c.len_utf8();
    }
    None
}

/// ASCIISTR: each character outside ASCII as a backslash and XXXX in upper case, as UTF-16 units
/// (SQL Language Reference 23, ASCIISTR; measured: ASCIISTR('aé日') is a\00E9\65E5).
fn asciistr(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            let mut buf = [0u16; 2];
            for u in c.encode_utf16(&mut buf) {
                out.push_str(&format!("\\{u:04X}"));
            }
        }
    }
    out
}

/// UNISTR: a backslash and four hexadecimal digits are a UTF-16 unit, a surrogate pair is one
/// character, and two backslashes are one (SQL Language Reference 23, UNISTR; measured:
/// UNISTR('a\00E9\65E5') is 'aé日').
fn unistr(s: &str) -> Done<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut units: Vec<u16> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' {
            if chars.get(i + 1) == Some(&'\\') {
                units.push(u16::from(b'\\'));
                i += 2;
                continue;
            }
            let hex: String = chars.get(i + 1..i + 5).ok_or_else(|| not_yet("a backslash escape of UNISTR with fewer than four digits"))?.iter().collect();
            let unit = u16::from_str_radix(&hex, 16).map_err(|_| not_yet("a backslash escape of UNISTR which is no hexadecimal"))?;
            units.push(unit);
            i += 5;
        } else {
            let c = chars[i];
            let mut buf = [0u16; 2];
            units.extend_from_slice(c.encode_utf16(&mut buf));
            i += 1;
        }
    }
    String::from_utf16(&units).map_err(|_| not_yet("an unpaired surrogate in UNISTR"))
}

/// SUBSTR over units of any kind: characters, bytes, UTF-16 units or code points.
fn substr_units<T: Clone>(s: &[T], position: i64, length: Option<i64>) -> Vec<T> {
    let n = s.len() as i64;
    let start = match position {
        0 => 0,
        p if p > 0 => p - 1,
        p => n + p,
    };
    if start < 0 || start >= n || length.is_some_and(|l| l < 1) {
        return Vec::new();
    }
    let end = match length {
        Some(l) => (start + l).min(n),
        None => n,
    };
    s[start as usize..end as usize].to_vec()
}

/// INSTR over units of any kind: the position of the nth occurrence, forward or backward.
fn instr_units<T: PartialEq>(s: &[T], sub: &[T], from: i64, nth: usize) -> usize {
    let n = s.len() as i64;
    let m = sub.len() as i64;
    let at = |i: i64| i >= 0 && i + m <= n && s[i as usize..(i + m) as usize] == *sub;
    let mut found = 0;
    if from > 0 {
        let mut i = from - 1;
        while i + m <= n {
            if at(i) {
                found += 1;
                if found == nth {
                    return i as usize + 1;
                }
            }
            i += 1;
        }
    } else if from < 0 {
        let mut i = n + from;
        while i >= 0 {
            if at(i) {
                found += 1;
                if found == nth {
                    return i as usize + 1;
                }
            }
            i -= 1;
        }
    }
    0
}

/// LENGTH of a CLOB, an NCLOB or a BLOB, and INSTR where the string or the substring is a CLOB (SQL Language Reference 19, ch. 7, LENGTH and
/// INSTR). Measured: LENGTH of one without characters is 0 and of a BLOB its bytes, a character beyond U+FFFF counts as two, a NULL beside the
/// CLOB gives NULL, the position 0 gives 0, an occurrence below 1 is ORA-01428 and a freed CLOB ORA-22275.
fn of_clob(f: &str, v: &[Value], at: Pos) -> Done<Value> {
    if v.iter().any(Value::is_null_like) {
        return Ok(Value::Null);
    }
    let of_text = |s: &str| s.encode_utf16().map(u32::from).collect::<Vec<u32>>();
    let units = |x: &Value| -> Done<Vec<u32>> {
        Ok(match x {
            Value::Lob(l) if !l.valid => return Err(dbms_lob::freed_lob(at)),
            Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob) => of_text(&dbms_lob::units_text(&l.units)),
            Value::Lob(l) => l.units.clone(),
            x => of_text(&text(x, at)?),
        })
    };
    let s = units(&v[0])?;
    if f == "LENGTH" {
        return Ok(count(s.len()));
    }
    let sub = units(&v[1])?;
    let from = v.get(2).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
    let nth = v.get(3).map(|x| integer(x, at)).transpose()?.unwrap_or(1);
    if nth < 1 {
        return Err(raised(1428, &format!("ORA-01428: Argument {nth} is out of range."), at));
    }
    if from == 0 || s.is_empty() || sub.is_empty() {
        return Ok(count(0));
    }
    Ok(count(instr_units(&s, &sub, from, nth as usize)))
}

/// TO_CLOB and TO_NCLOB of a text, a CLOB or an NCLOB, and TO_BLOB of a RAW or a BLOB (SQL Language Reference 19, ch. 7, TO_CLOB (character),
/// TO_NCLOB, TO_BLOB (raw)): a new LOB of the same characters or bytes. "Most scalar functions return null when given a null argument"
/// (ch. 7, Single-Row Functions). `from` is the type of the argument, as a RAW has the value of a text.
fn to_lob(f: &str, v: &[Value], from: MatchType, at: Pos) -> Done<Value> {
    let kind = match f {
        "TO_CLOB" => LobType::Clob,
        "TO_NCLOB" => LobType::Nclob,
        _ => LobType::Blob,
    };
    if v.len() > 1 {
        return Err(not_yet(&format!("{f} with a character set or a MIME type")));
    }
    match &v[0] {
        x if x.is_null_like() => Ok(Value::Null),
        // A freed LOB stays one, and the locator of EMPTY_CLOB() too (measured).
        Value::Lob(l) if l.kind == LobType::Blob && kind == LobType::Blob || matches!(l.kind, LobType::Clob | LobType::Nclob) && kind != LobType::Blob => {
            // Of its own type it is as an assignment, so it is as open as that CLOB; not of the other type, nor for TO_BLOB (measured).
            let open = if kind == l.kind && kind != LobType::Blob { l.open } else { None };
            Ok(Value::Lob(Lob { kind, open, ..l.clone() }))
        }
        // Measured: TO_CLOB(12) and TO_CLOB(SYSDATE), and TO_CLOB of a RAW, whose text is its hexadecimal characters; TO_BLOB of such a text.
        x @ (Value::Number(_) | Value::Integer(..) | Value::Date(_)) if kind != LobType::Blob => fitted(Value::text(as_text(x, at)?), &Type::Lob(kind), false, at),
        x if kind != LobType::Blob && x.text_of().is_some() => fitted(Value::text(x.text_of().unwrap_or_default().to_string()), &Type::Lob(kind), false, at),
        x if x.text_of().is_some_and(|t| from == MatchType::Raw || t.len() % 2 == 0 && t.bytes().all(|b| b.is_ascii_hexdigit())) => {
            let units = x.text_of().unwrap_or_default().as_bytes().chunks(2).filter_map(|h| std::str::from_utf8(h).ok().and_then(|h| u32::from_str_radix(h, 16).ok())).collect();
            Ok(Value::Lob(Lob { kind, units, open: None, temp: true, valid: true }))
        }
        _ => Err(not_yet(&format!("{f} of a value of this type"))),
    }
}

/// A CHAR as a VARCHAR2, and an NCHAR as an NVARCHAR2, as the functions of the package STANDARD
/// give them.
fn varchar2(v: Value) -> Value {
    match v {
        Value::Char(s) => Value::Text(s),
        Value::NChar(s) => Value::NText(s),
        v => v,
    }
}

/// A text in the national character set as the result, or ORA-06502 if it is longer than an
/// NVARCHAR2 of PL/SQL (32767 bytes of AL16UTF16).
fn national_text_result(s: String, at: Pos) -> Done<Value> {
    if s.encode_utf16().count() * 2 > LONGEST {
        return Err(value_error(Some("character string buffer too small"), at));
    }
    Ok(Value::ntext(s))
}

/// SOUNDEX (SQL Language Reference 23, ch. 7, SOUNDEX, p. 367; measured on Oracle Database Free
/// 23.26.4): the first letter of the first ASCII letter, in upper case; then up to three digits
/// for the letters after it, where b,f,p,v are 1, c,g,j,k,q,s,x,z 2, d,t 3, l 4, m,n 5 and r 6.
/// An adjacent letter with the same digit is left out, and a vowel, h, w, y or anything which is
/// not an ASCII letter resets what was before (measured: 'Ashcraft' is A226, 'Pfister' P236,
/// 'bib' B100, 'b b' B100); the result is padded with zeros to four characters. No ASCII letter
/// gives NULL (measured: '', '123', 'é').
fn soundex(s: &str) -> Option<String> {
    let code = |c: char| -> u8 {
        match c.to_ascii_lowercase() {
            'b' | 'f' | 'p' | 'v' => 1,
            'c' | 'g' | 'j' | 'k' | 'q' | 's' | 'x' | 'z' => 2,
            'd' | 't' => 3,
            'l' => 4,
            'm' | 'n' => 5,
            'r' => 6,
            _ => 0,
        }
    };
    let mut chars = s.chars();
    let first = loop {
        let c = chars.next()?;
        if c.is_ascii_alphabetic() {
            break c.to_ascii_uppercase();
        }
    };
    let mut prev = code(first);
    let mut digits = String::new();
    for c in chars {
        if !c.is_ascii_alphabetic() {
            prev = 0;
            continue;
        }
        let k = code(c);
        if k == 0 {
            prev = 0;
        } else if k != prev {
            if digits.len() < 3 {
                digits.push((b'0' + k) as char);
            }
            prev = k;
        }
    }
    let mut out = String::with_capacity(4);
    out.push(first);
    out.push_str(&digits);
    while out.len() < 4 {
        out.push('0');
    }
    Some(out)
}

/// COMPOSE (SQL Language Reference 23, ch. 7, COMPOSE, p. 89; measured on Oracle Database Free
/// 23.26.4): Unicode canonical composition (D117), without decomposing the input first and
/// without reordering its combining marks (measured: COMPOSE(e + U+0301 + U+0323) is é + U+0323,
/// COMPOSE(U+212B) stays U+212B, and Hangul jamo compose).
fn compose(s: &str) -> String {
    use unicode_normalization::char::{canonical_combining_class as ccc, compose as pair};
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    let mut starter: Option<usize> = None;
    let mut last_cc = 0u8;
    for c in s.chars() {
        if let Some(i) = starter {
            let cc = ccc(c);
            if (last_cc == 0 || last_cc < cc) && pair(out[i], c).is_some() {
                out[i] = pair(out[i], c).unwrap_or(c);
                continue;
            }
        }
        if starter.is_none() || ccc(c) == 0 {
            starter = Some(out.len());
            last_cc = 0;
        } else {
            last_cc = ccc(c);
        }
        out.push(c);
    }
    out.into_iter().collect()
}

/// DECOMPOSE (SQL Language Reference 23, ch. 7, DECOMPOSE, p. 119; measured on Oracle Database
/// Free 23.26.4): NFD, or NFKD with COMPATIBILITY, of each character, with the combining marks
/// of a starter ordered by their combining class. The result is truncated to the maximum length
/// of a VARCHAR2 (32767 bytes) or NVARCHAR2 (32767 bytes of AL16UTF16), as the manual says.
fn decompose(s: &str, compatibility: bool, national: bool) -> String {
    use unicode_normalization::char::{canonical_combining_class as ccc, decompose_canonical, decompose_compatible};
    fn one(c: char, compatibility: bool, out: &mut Vec<char>) {
        let mut pieces = Vec::new();
        if compatibility {
            decompose_compatible(c, |d| pieces.push(d));
        } else {
            decompose_canonical(c, |d| pieces.push(d));
        }
        if pieces.is_empty() || (pieces.len() == 1 && pieces[0] == c) {
            out.push(c);
            return;
        }
        for d in pieces {
            one(d, compatibility, out);
        }
    }
    let mut chars = Vec::with_capacity(s.len());
    for c in s.chars() {
        one(c, compatibility, &mut chars);
    }
    // Canonical order: stable sort of each run of non-starters by combining class.
    let mut i = 0;
    while i < chars.len() {
        if ccc(chars[i]) == 0 {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && ccc(chars[i]) != 0 {
            i += 1;
        }
        chars[start..i].sort_by_key(|c| ccc(*c));
    }
    let mut out = String::with_capacity(s.len());
    for c in chars {
        let more = if national { c.len_utf16() * 2 } else { c.len_utf8() };
        if out.len() + more > LONGEST {
            break;
        }
        out.push(c);
    }
    out
}

/// Whether a value is a CLOB or an NCLOB locator.
pub(super) fn is_char_lob(v: &Value) -> bool {
    matches!(v, Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob))
}

/// Whether a value is an NCLOB, which is of the national character set as an NVARCHAR2 is.
fn is_nclob(v: &Value) -> bool {
    matches!(v, Value::Lob(l) if l.kind == LobType::Nclob)
}

/// Whether a value is in the national character set: NVARCHAR2, NCHAR or an NCLOB.
fn is_national(v: &Value) -> bool {
    v.national() || is_nclob(v)
}

/// The kind of a CLOB or an NCLOB value.
fn char_lob_kind(v: &Value) -> Option<LobType> {
    match v {
        Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob) => Some(l.kind),
        _ => None,
    }
}

/// SUBSTR of a CLOB or an NCLOB, whose positions count a character beyond U+FFFF as two, as LENGTH
/// and INSTR do (measured with 'a😀b': SUBSTR(G, 2, 2) is '😀', SUBSTR(G, 4) 'b', and SUBSTR(G, 2, 1),
/// the first half of the character, has the length 0). Past the end it is an empty LOB and no NULL
/// (measured), and "If substring_length is less than 1, then Oracle returns null" (SQL Language
/// Reference 19, ch. 7, SUBSTR; measured).
fn substr_of_clob(kind: LobType, s: &str, position: i64, length: Option<i64>, at: Pos) -> Done<Value> {
    if length.is_some_and(|l| l < 1) {
        return Ok(Value::Null);
    }
    let units: Vec<u16> = s.encode_utf16().collect();
    if position < 0 && position.unsigned_abs() > units.len() as u64 {
        return Err(not_yet("SUBSTR of a CLOB or an NCLOB from a position before its first character, which was not measured. Put it into a VARCHAR2 first"));
    }
    let out = substr_units(&units, position, length);
    if let [half] = out[..] {
        if (0xD800..0xDC00).contains(&half) {
            return lob_result(kind, String::new(), at);
        }
    }
    let text = String::from_utf16(&out).map_err(|_| not_yet("SUBSTR of a CLOB or an NCLOB which cuts a character beyond U+FFFF, which counts as two, beside other characters or at its second half, which was not measured. Use positions which leave it whole"))?;
    lob_result(kind, text, at)
}

/// Whether the arguments of BINARY_FLOAT and BINARY_DOUBLE of a call are texts to it: the character functions, but not their
/// positions and numbers of characters.
fn takes_binary_as_text(f: &str, v: &[Value]) -> bool {
    let texts: &[usize] = match f {
        "UPPER" | "LOWER" | "INITCAP" | "LENGTH" | "TRIM" | "SUBSTR" => &[0],
        "LTRIM" | "RTRIM" | "CONCAT" | "INSTR" => &[0, 1],
        "LPAD" | "RPAD" => &[0, 2],
        "REPLACE" | "TRANSLATE" => &[0, 1, 2],
        _ => return false,
    };
    v.iter().enumerate().all(|(i, x)| !binary::is_binary(x) || texts.contains(&i))
}

/// A character LOB value with `text` as its characters, as a new temporary LOB of `kind`. Without
/// characters it is an empty LOB, which is no NULL (measured: UPPER(EMPTY_CLOB()), TRIM of blanks,
/// REPLACE(C, 'banana', '') and LTRIM(C, 'banana') are not NULL, and of the length 0).
fn lob_result(kind: LobType, text: String, _at: Pos) -> Done<Value> {
    Ok(Value::Lob(Lob { kind, units: text.chars().map(u32::from).collect(), open: None, temp: true, valid: true }))
}

/// A value as text in a function which takes a CLOB or an NCLOB too (the characters of any length,
/// as SQL Language Reference 19, ch. 7 has them for the functions of character LOBs). The characters of
/// a freed LOB are ORA-22275; another non-text value is refused as `as_text` refuses it.
fn lob_or_text(v: &Value, at: Pos) -> Done<String> {
    match v {
        Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob) => {
            if !l.valid {
                return Err(dbms_lob::freed_lob(at));
            }
            Ok(dbms_lob::units_text(&l.units))
        }
        v => as_text(v, at),
    }
}

/// LENGTHB, INSTRB and SUBSTRB of a character LOB: ORA-22998 in AL32UTF8 and JA16SJIS (measured on Oracle
/// Database Free 23.26.4); another database character set was not measured.
fn byte_lob_words(what: &str, at: Pos) -> Stop {
    match crate::charset::other() {
        None => raised(22998, "ORA-22998: CLOB or NCLOB in multibyte character set not supported", at),
        Some(name) if name == "JA16SJIS" => raised(22998, "ORA-22998: CLOB or NCLOB in multibyte character set not supported", at),
        Some(name) => not_yet(&format!(
            "{what} of a CLOB or an NCLOB in the database character set {name}, which was not measured. Put it into a VARCHAR2 first"
        )),
    }
}

/// A value as text, as an argument of VARCHAR2 (of a CLOB) or of NVARCHAR2 (of an NCLOB) takes it:
/// at most 32767 bytes, a longer one ORA-06502 without a detail, as an assignment of it is.
/// Functions whose result is a LOB convert their arguments with `lob_or_text` instead.
fn text(v: &Value, at: Pos) -> Done<String> {
    match v {
        Value::Lob(l) if matches!(l.kind, LobType::Clob | LobType::Nclob) => {
            if !l.valid {
                return Err(dbms_lob::freed_lob(at));
            }
            let t = dbms_lob::units_text(&l.units);
            let too_long = if l.kind == LobType::Nclob { t.encode_utf16().count() * 2 > LONGEST } else { text_bytes(&t)? > LONGEST };
            if too_long {
                return Err(value_error(None, at));
            }
            Ok(t)
        }
        v => as_text(v, at),
    }
}

/// ASCII of a character: the number of its bytes in the character set, the first the highest, as
/// AL32UTF8 has them, or in AL16UTF16, where a character beyond U+FFFF is its two surrogates
/// (SQL Language Reference 23, ASCII; measured: 'é' is 50089, '😀' 4036991104, N'é' 233, N'😀'
/// 3627933184).
fn ascii_code(c: char, national: bool) -> i64 {
    if national {
        let mut units = [0u16; 2];
        c.encode_utf16(&mut units).iter().fold(0, |n, &u| n << 16 | i64::from(u))
    } else {
        let mut bytes = [0u8; 4];
        c.encode_utf8(&mut bytes).bytes().fold(0, |n, b| n << 8 | i64::from(b))
    }
}

/// CHR of a number in the database character set, AL32UTF8: its bytes, the first the highest,
/// none of them 0 before the first which is not (SQL Language Reference 23, CHR). Measured on
/// Oracle Free 23.26.4: the number is truncated (127.6 is 7F); one beyond 4294967295 or below 0
/// is ORA-06502; bytes which end in the middle of a character (C2, E282, 41C2) are ORA-29275.
/// Bytes which are no character of UTF-8 (80, C241, F4908080) Oracle keeps as they are, which a
/// text here cannot hold: those are refused.
fn chr(n: &Number, at: Pos) -> Done<Value> {
    let n = truncated(n, 0, at)?;
    if n.is_negative() {
        return Err(value_error(None, at));
    }
    let code = n.as_integer().and_then(|i| u32::try_from(i).ok()).ok_or_else(|| value_error(None, at))?;
    if code > 127 {
        // The bytes of a character in another database character set (T0455).
        only_in_al32utf8("CHR of a number above 127")?;
    }
    let bytes: Vec<u8> = code.to_be_bytes().into_iter().skip_while(|&x| x == 0).collect();
    let bytes = if bytes.is_empty() { vec![0] } else { bytes };
    match String::from_utf8(bytes) {
        Ok(s) => text_result(s, at),
        Err(e) if e.utf8_error().error_len().is_none() => Err(raised(29275, "ORA-29275: partial multibyte character", at)),
        Err(_) => Err(not_yet("CHR of bytes which are no character of AL32UTF8, which Oracle keeps and a text here cannot hold")),
    }
}

/// The bytes from `position` (from 1; 0 is 1, a negative one counts from the end), of `length`
/// or to the end, as SUBSTR counts them: None if there are none.
fn byte_window(n: usize, position: i64, length: Option<i64>) -> Option<(usize, usize)> {
    let n = n as i64;
    let start = match position {
        0 => 0,
        p if p > 0 => p - 1,
        p => n + p,
    };
    if start < 0 || start >= n || length.is_some_and(|l| l < 1) {
        return None;
    }
    let end = length.map_or(n, |l| (start + l).min(n));
    Some((start as usize, end as usize))
}

/// SUBSTRB in AL32UTF8 (SQL Language Reference 23, SUBSTR: "Floating-point numbers passed as
/// arguments to SUBSTR are automatically converted to integers"; the manual tells nothing of a
/// part of a character). Measured on Oracle Free 23.26.4 on 1581 positions and lengths: each byte
/// of a character which is not whole in the bytes taken is a space; but when they begin in a
/// character at one of the first three bytes of the text, the spaces go to the end of that
/// character, beyond the length (SUBSTRB('日', 2, 1) is two spaces, SUBSTRB('a😀', 3, 1) three,
/// SUBSTRB('é日a', 4, 1) one).
///
/// In another database character set the bytes are those of that set (SQL Language Reference 23,
/// SUBSTR: "SUBSTRB uses bytes instead of characters"); the characters whose bytes are all taken
/// are the result, and bytes which cut a character, which were measured in AL32UTF8 only, are
/// refused (T0455).
fn substrb(s: &str, position: i64, length: Option<i64>) -> Done<String> {
    if crate::charset::other().is_some() && !s.is_ascii() {
        let mut ends = Vec::with_capacity(s.len());
        let mut n = 0;
        for c in s.chars() {
            n += text_bytes(c.encode_utf8(&mut [0u8; 4]))?;
            ends.push((c, n));
        }
        let Some((start, end)) = byte_window(n, position, length) else {
            return Ok(String::new());
        };
        let mut out = String::new();
        let mut from = 0;
        for (c, to) in ends {
            if from >= start && to <= end {
                out.push(c);
            } else if from < end && to > start {
                return Err(not_in_al32utf8("SUBSTRB which takes a part of the bytes of a character"));
            }
            from = to;
        }
        return Ok(out);
    }
    Ok(substrb_utf8(s, position, length))
}

fn substrb_utf8(s: &str, position: i64, length: Option<i64>) -> String {
    let Some((start, mut end)) = byte_window(s.len(), position, length) else {
        return String::new();
    };
    if start < 3 && !s.is_char_boundary(start) {
        end = end.max((start..=s.len()).find(|&i| s.is_char_boundary(i)).unwrap_or(s.len()));
    }
    let mut out = String::new();
    for (i, c) in s.char_indices() {
        let (lo, hi) = (i.max(start), (i + c.len_utf8()).min(end));
        if lo >= hi {
            continue;
        }
        if lo == i && hi == i + c.len_utf8() {
            out.push(c);
        } else {
            out.extend(std::iter::repeat_n(' ', hi - lo));
        }
    }
    out
}

/// SUBSTRB of NCHAR or NVARCHAR2, in AL16UTF16: the units of two bytes which are whole in the bytes
/// taken; the bytes of a unit cut are left out (measured on Oracle Free 23.26.4 on 1314 positions
/// and lengths: SUBSTRB(N'é日a', 2, 3) is N'日', SUBSTRB(N'é日a', 2, 2) NULL). Half of a character
/// beyond U+FFFF, which Oracle keeps alone, a text here cannot hold: refused.
fn national_substrb(s: &str, position: i64, length: Option<i64>) -> Done<String> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let Some((start, end)) = byte_window(units.len() * 2, position, length) else {
        return Ok(String::new());
    };
    let taken: Vec<u16> = units.iter().enumerate().filter(|(k, _)| 2 * k >= start && 2 * k + 2 <= end).map(|(_, &u)| u).collect();
    String::from_utf16(&taken).map_err(|_| not_yet("SUBSTRB of NVARCHAR2 which takes half of a character beyond U+FFFF, which a text here cannot hold"))
}

/// The functions which, in a database character set other than AL32UTF8, the interpreter does
/// not do for a text with characters other than ASCII (T0455), as what they give depends on the
/// bytes of those characters in the set, or on their case or class there, which was measured in
/// AL32UTF8 only and which no manual gives (SQL Language Reference 23, ch. 7): INSTRB,
/// COMPOSE, DECOMPOSE, INITCAP and NLS_INITCAP, whose words are of the characters of the set,
/// UPPER and LOWER of a character which has another case, NLSSORT with BINARY_CI. Arguments of
/// NCHAR and NVARCHAR2 are of the national character set, which this does not change. CHR is
/// refused in `chr`, SUBSTRB in `substrb`, LPAD and RPAD of characters other than ASCII in every
/// character set in `call` (T0497).
fn charset_bound(f: &str, v: &[Value]) -> Done<()> {
    if crate::charset::other().is_none() {
        return Ok(());
    }
    let texts = || v.iter().filter(|x| !x.national()).filter_map(Value::text_of);
    // A CLOB is in the database character set; an NCLOB is national, as NCHAR and NVARCHAR2 are.
    let lob_texts = || {
        v.iter().filter_map(|x| match x {
            Value::Lob(l) if l.kind == LobType::Clob && l.valid => Some(dbms_lob::units_text(&l.units)),
            _ => None,
        })
    };
    let first = || -> Option<String> {
        match &v[0] {
            Value::Lob(l) if l.kind == LobType::Clob && l.valid => Some(dbms_lob::units_text(&l.units)),
            x if !x.national() => x.text_of().map(str::to_string),
            _ => None,
        }
    };
    let refused = match f {
        // Of a CLOB it is ORA-22998, whatever its characters are.
        "INSTRB" => !v.iter().any(is_char_lob) && texts().any(|t| !t.is_ascii()),
        "COMPOSE" | "DECOMPOSE" | "INITCAP" | "NLS_INITCAP" => texts().any(|t| !t.is_ascii()) || lob_texts().any(|t| !t.is_ascii()),
        "UPPER" | "LOWER" | "NLS_UPPER" | "NLS_LOWER" => first().is_some_and(|t| {
            t.chars().any(|c| !c.is_ascii() && (case_map::upper(c, true) != c || case_map::lower(c, true) != c || simple_upper(c) != c || simple_lower(c) != c))
        }),
        "NLSSORT" => {
            let ci = v.get(1).and_then(Value::text_of).is_some_and(|p| p.to_ascii_uppercase().contains("BINARY_CI"));
            ci && first().is_some_and(|t| t.chars().any(|c| !c.is_ascii() && simple_lower(c) != c))
        }
        _ => false,
    };
    if refused {
        only_in_al32utf8(&format!("{f} of a text with characters other than ASCII"))?;
    }
    Ok(())
}

/// A text as the result, which is NULL if it is empty, or ORA-06502 if it is too long: 32,767
/// bytes of the database character set (LR 23, 4-23).
fn text_result(s: String, at: Pos) -> Done<Value> {
    if text_bytes(&s)? > LONGEST {
        return Err(value_error(Some("character string buffer too small"), at));
    }
    Ok(Value::text(s))
}

fn count(n: usize) -> Value {
    Value::Number(Number::from_i32(n as i32))
}

/// A value as NUMBER: a text is converted (measured: SUBSTR('hello', 'x') is ORA-06502, "character to
/// number conversion error").
fn number(v: &Value, at: Pos) -> Done<Number> {
    if let Some(n) = numeric(v) {
        return Ok(n);
    }
    match v.text_of() {
        Some(t) => convert::parse_number(t, &Nls::default()).map_err(|l| lost(l, at)),
        None => Err(not_yet("a value which is not a number or a text where a number is wanted")),
    }
}

/// A value as PLS_INTEGER, rounded (measured: SUBSTR('hello', 1.7, 2.9) is 'ell', LPAD('ab', 2.9) ' ab',
/// ROUND(2.567, 1.9) 2.57).
fn integer(v: &Value, at: Pos) -> Done<i64> {
    to_pls_integer(&number(v, at)?, false, at).map(i64::from)
}


/// SUBSTR: from `position`, of `length` characters or to the end. Position 0 is 1, a negative one
/// counts from the end; NULL past the end or for a length below 1 (SQL Language Reference 23, SUBSTR;
/// measured: SUBSTR('hello', -6) and SUBSTR('hello', 6) are NULL).
fn substr(s: &[char], position: i64, length: Option<i64>) -> Vec<char> {
    let n = s.len() as i64;
    let start = match position {
        0 => 0,
        p if p > 0 => p - 1,
        p => n + p,
    };
    if start < 0 || start >= n || length.is_some_and(|l| l < 1) {
        return Vec::new();
    }
    let end = match length {
        Some(l) => (start + l).min(n),
        None => n,
    };
    s[start as usize..end as usize].to_vec()
}

/// INSTR: the position of the `nth` occurrence, from `from` forward, or backward from the end for a
/// negative one; 0 if there is none, and for position 0 (measured: INSTR('banana', 'an', -1, 2) is 2,
/// INSTR('banana', 'a', 0) is 0).
fn instr(s: &[char], sub: &[char], from: i64, nth: usize) -> usize {
    let n = s.len() as i64;
    let m = sub.len() as i64;
    let at = |i: i64| i >= 0 && i + m <= n && s[i as usize..(i + m) as usize] == *sub;
    let mut found = 0;
    if from > 0 {
        let mut i = from - 1;
        while i + m <= n {
            if at(i) {
                found += 1;
                if found == nth {
                    return i as usize + 1;
                }
            }
            i += 1;
        }
    } else if from < 0 {
        let mut i = n + from;
        while i >= 0 {
            if at(i) {
                found += 1;
                if found == nth {
                    return i as usize + 1;
                }
            }
            i -= 1;
        }
    }
    0
}

/// A count of digits of ROUND or TRUNC in the range of an i32: a number beyond it behaves as
/// that limit (all digits kept, or none).
fn clamped_scale(i: i64) -> i32 {
    i.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// TRUNC of a number to `scale` digits after the point: n - MOD(n, 10^-scale), whose sign is that of n
/// (measured: TRUNC(-2.7) is -2, TRUNC(15.79, -1) is 10). A scale past the digits of the number
/// keeps the number (a positive one) or makes it 0 (a negative one), without a power of 10 that
/// would take a billion digits (`TRUNC(2.55d, 2000000000)` is 2.55).
fn truncated(n: &Number, scale: i32, at: Pos) -> Done<Number> {
    if n.is_zero() {
        return Ok(Number::ZERO);
    }
    let (d, point) = n.decimal();
    let fraction = (d.len() as i64 - point).max(0);
    if scale >= 0 && i64::from(scale) >= fraction {
        return Ok(n.clone());
    }
    if scale < 0 && -i64::from(scale) >= point.max(0) {
        return Ok(Number::ZERO);
    }
    let unit = Number::parse(&format!("1e{}", -i64::from(scale))).ok_or_else(|| not_yet("TRUNC to so many digits"))?;
    let rest = n.modulo(&unit).map_err(|_| value_error(None, at))?;
    n.sub(&rest).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))
}

/// CEIL and FLOOR: the integer above or below, which is the number itself if it is one (measured:
/// CEIL(-2.1) is -2, FLOOR(-2.1) -3, CEIL(-0.5) 0).
fn ceil_or_floor(n: &Number, up: bool, at: Pos) -> Done<Number> {
    let t = truncated(n, 0, at)?;
    let one = Number::from_i32(if up { 1 } else { -1 });
    let beyond = if up { t < *n } else { t > *n };
    if beyond {
        t.add(&one).map_err(|_| raised(1426, "ORA-01426: numeric overflow", at))
    } else {
        Ok(t)
    }
}

// The functions of dates (SQL Language Reference 23, ch. 7), measured on Oracle Database Free
// 23.26 where the pages are silent (docs/evidence/plsql.md, "PL/SQL: functions of dates").

const SECONDS_PER_DAY: i64 = 86_400;

/// A value as a DATE: a TIMESTAMP without the fraction of its second, a text by the default format
/// (measured: ADD_MONTHS of a TIMESTAMP is a DATE, and ROUND(TIMESTAMP '... 11:59:59.6') is that
/// day, the fraction not counted).
fn date(v: &Value, at: Pos) -> Done<DateTime> {
    match fitted(v.clone(), &Type::Date, false, at)? {
        Value::Date(d) => Ok(d),
        _ => Err(not_yet("this value as a date")),
    }
}

/// A date which a function gives, from the year 1 to 9999. Oracle gives others without an error,
/// which fail only where they are shown (measured: ADD_MONTHS(DATE '9999-12-01', 1) and
/// ROUND(DATE '9999-12-31', 'YYYY') are ORA-01801 in TO_CHAR); refused.
fn out_of_range() -> Stop {
    not_yet("a date after 9999 or before the year 1, which Oracle gives without an error")
}

fn in_range(d: DateTime) -> Done<Value> {
    let (y, ..) = d.ymd();
    if !(1..=9999).contains(&y) {
        return Err(out_of_range());
    }
    Ok(Value::Date(d))
}

/// A date from 1583, after the change of calendar, which ROUND, TRUNC and NEXT_DAY are checked for
/// (measured: before it, TRUNC(DATE '0001-01-01', 'IW') is 0001-12-27).
fn gregorian(d: DateTime, f: &str) -> Done<DateTime> {
    if d.ymd().0 < 1583 {
        return Err(not_yet(&format!("{f} of a date before 1583, which is in the Julian calendar")));
    }
    Ok(d)
}

fn number_of(i: i64) -> Number {
    Number::parse(&i.to_string()).unwrap_or(Number::ZERO)
}

/// ADD_MONTHS: the integer of n months later, with the time; the last day of a month, or a day
/// which the month has not, gives the last day of that month (SQL Language Reference 23,
/// ADD_MONTHS; measured: ADD_MONTHS(DATE '2020-02-29', 1) is 2020-03-31, n 1.9 is 1, -1.9 -1).
fn add_months(d: DateTime, n: &Number, at: Pos) -> Done<Value> {
    let n = truncated(n, 0, at)?.as_integer().ok_or_else(|| not_yet("ADD_MONTHS of so many months"))?;
    let (y, m, day) = d.ymd();
    let total = (y * 12 + i64::from(m) - 1).checked_add(n).ok_or_else(|| not_yet("ADD_MONTHS of so many months"))?;
    let (ny, nm) = (total.div_euclid(12), (total.rem_euclid(12) + 1) as u32);
    if !(1..=9999).contains(&ny) {
        return Err(out_of_range());
    }
    let last = days_in_month(ny, nm);
    let nd = if day == days_in_month(y, m) || day > last { last } else { day };
    // 1582-10-05 to 1582-10-14 are no days (measured: DATE '1582-10-10' is 1582-10-15).
    if (ny, nm) == (1582, 10) && (5..=14).contains(&nd) {
        return Err(not_yet("ADD_MONTHS to a day of 1582-10-05 to 1582-10-14, which the change of calendar left out"));
    }
    in_range(DateTime::new(ny, nm, nd, d.nanos))
}

/// MONTHS_BETWEEN: whole months if the days of the month are the same or both are the last ones;
/// else the rest in months of 31 days, with the time (SQL Language Reference 23, MONTHS_BETWEEN;
/// measured: 2020-03-15 and 2020-02-01 are 1.4516129032258064516129032258064516129).
fn months_between(a: DateTime, b: DateTime) -> Done<Value> {
    let ((y1, m1, d1), (y2, m2, d2)) = (a.ymd(), b.ymd());
    let months = (y1 - y2) * 12 + i64::from(m1) - i64::from(m2);
    if d1 == d2 || (d1 == days_in_month(y1, m1) && d2 == days_in_month(y2, m2)) {
        return Ok(Value::Number(number_of(months)));
    }
    let seconds = |d: &DateTime| d.nanos / 1_000_000_000;
    let total = (months * 31 + i64::from(d1) - i64::from(d2)) * SECONDS_PER_DAY + seconds(&a) - seconds(&b);
    let n = number_of(total).div(&number_of(31 * SECONDS_PER_DAY)).map_err(|_| not_yet("MONTHS_BETWEEN of these dates"))?;
    Ok(Value::Number(n))
}

/// NEXT_DAY: the first day after the date which is the day of the week, with its time. The day is
/// a name of NLS_DATE_LANGUAGE AMERICAN, the default; its first three letters are enough, in any
/// case, and what follows them is not read (SQL Language Reference 23, NEXT_DAY; measured: 'fri',
/// 'FRIX', 'THURSDAYS' are taken, 'FR' and ' FRI' ORA-01846). The case is LOWER's: 'frİ' is
/// Friday, as LOWER of İ is i, and 'frı' ORA-01846, though UPPER of ı is I (measured).
fn next_day(d: DateTime, day: &str, national: bool, at: Pos) -> Done<Value> {
    let d = gregorian(d, "NEXT_DAY")?;
    const DAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
    let day = case_map::lower_text(day, national);
    let target = DAYS.iter().position(|a| day.starts_with(a)).ok_or_else(|| raised(1846, "ORA-01846: not a valid day of the week", at))?;
    let ahead = (target as i64 - i64::from(d.weekday()) + 6).rem_euclid(7) + 1;
    in_range(DateTime { days: d.days + ahead, nanos: d.nanos })
}

/// What ROUND and TRUNC of a date go to, by the format (SQL Language Reference 23, "ROUND and TRUNC
/// Date Functions", Table 7-19).
#[derive(Clone, Copy)]
enum Unit {
    Century,
    Year,
    IsoYear,
    Quarter,
    Month,
    /// WW: weeks from the first day of the year.
    YearWeek,
    /// IW: weeks from Monday.
    IsoWeek,
    /// W: weeks from the first day of the month.
    MonthWeek,
    Day,
    /// DAY, DY and D: weeks from the first day of the week of NLS_TERRITORY AMERICA, the default,
    /// Sunday (measured).
    Week,
    Hour,
    Minute,
}

fn unit(format: &str) -> Option<Unit> {
    Some(match format {
        "CC" | "SCC" => Unit::Century,
        "SYYYY" | "YYYY" | "YEAR" | "SYEAR" | "YYY" | "YY" | "Y" => Unit::Year,
        "IYYY" | "IYY" | "IY" | "I" => Unit::IsoYear,
        "Q" => Unit::Quarter,
        "MONTH" | "MON" | "MM" | "RM" => Unit::Month,
        "WW" => Unit::YearWeek,
        "IW" => Unit::IsoWeek,
        "W" => Unit::MonthWeek,
        "DDD" | "DD" | "J" => Unit::Day,
        "DAY" | "DY" | "D" => Unit::Week,
        "HH" | "HH12" | "HH24" => Unit::Hour,
        "MI" => Unit::Minute,
        _ => return None,
    })
}

/// The first day of a month, which may be the 13th of a year.
fn first_of(y: i64, m: u32) -> i64 {
    if m > 12 {
        days_from_civil(y + 1, m - 12, 1)
    } else {
        days_from_civil(y, m, 1)
    }
}

/// The first day of an ISO year: the Monday of the week of 4 January.
fn iso_start(y: i64) -> i64 {
    let jan4 = days_from_civil(y, 1, 4);
    jan4 - i64::from((DateTime { days: jan4, nanos: 0 }.weekday() + 6) % 7)
}

/// ROUND and TRUNC of a date. The format is read in any case; with spaces after it, it is
/// ORA-01898, and NULL is ORA-01899 (measured: 'mm' is MM, 'MM ' and a CHAR(4) 'MM' ORA-01898,
/// NULL and '' ORA-01899). What else Oracle does with other texts, as ' MM' (ORA-01899), 'XX'
/// (ORA-01821) and 'MMDD' (ORA-01898), the pages do not tell, and is refused.
///
/// Measured where the table is silent: ROUND goes up at noon, half an hour and half a minute; on the
/// 16th of a month and of the second month of a quarter; on 1 July for a year, and for an ISO year
/// to the ISO year of the next year, else to that of the date (2021-01-01 is 2019-12-30); in the
/// 51st year of a century, which begins with its year 1; and after three and a half days of a week,
/// with the time.
fn date_rounded(round: bool, v: &Value, format: Option<&Value>, at: Pos) -> Done<Value> {
    let f = if round { "ROUND" } else { "TRUNC" };
    let d = gregorian(date(v, at)?, f)?;
    let format = match format {
        None => "DD".to_string(),
        Some(x) if x.is_null_like() => return Err(raised(1899, "ORA-01899: bad precision specifier", at)),
        Some(x) => text(x, at)?.to_ascii_uppercase(),
    };
    let u = match unit(&format) {
        Some(u) => u,
        None if format.ends_with(' ') && unit(format.trim_end_matches(' ')).is_some() => {
            return Err(raised(1898, "ORA-01898: too many precision specifiers in date format model", at));
        }
        // A character other than ASCII is no element of a format, whatever its case (measured:
        // 'ıw', 'ſyyyy', 'İW' and 'ＭＭ' are ORA-01821, as 'é' and 'MMé').
        None if !format.is_ascii() => return Err(raised(1821, "ORA-01821: date format not recognized", at)),
        None => return Err(not_yet(&format!("{f} of a date to the format '{format}'"))),
    };
    let (y, m, day) = d.ymd();
    let seconds = d.nanos / 1_000_000_000;
    let midnight = |days: i64| in_range(DateTime { days, nanos: 0 });
    // Whole units of time from midnight, up from the half of the unit.
    let of_time = |unit: i64| {
        let mut t = d.days * SECONDS_PER_DAY + seconds / unit * unit;
        if round && seconds % unit >= unit / 2 {
            t += unit;
        }
        in_range(DateTime { days: t.div_euclid(SECONDS_PER_DAY), nanos: t.rem_euclid(SECONDS_PER_DAY) * 1_000_000_000 })
    };
    // A week from its first day, to the next one after three and a half days.
    let of_week = |start: i64| {
        let up = round && (d.days - start) * SECONDS_PER_DAY + seconds >= 7 * SECONDS_PER_DAY / 2;
        midnight(if up { start + 7 } else { start })
    };
    match u {
        Unit::Minute => of_time(60),
        Unit::Hour => of_time(3600),
        Unit::Day => midnight(if round && seconds >= SECONDS_PER_DAY / 2 { d.days + 1 } else { d.days }),
        Unit::Week => of_week(d.days - i64::from(d.weekday())),
        Unit::IsoWeek => of_week(d.days - i64::from((d.weekday() + 6) % 7)),
        Unit::YearWeek => {
            let jan1 = days_from_civil(y, 1, 1);
            let start = jan1 + (d.days - jan1) / 7 * 7;
            cut_short(round, start, days_from_civil(y + 1, 1, 1), "of a year to WW")?;
            of_week(start)
        }
        Unit::MonthWeek => {
            let first = days_from_civil(y, m, 1);
            let start = first + (d.days - first) / 7 * 7;
            cut_short(round, start, first_of(y, m + 1), "of a month to W")?;
            of_week(start)
        }
        Unit::Month => midnight(if round && day >= 16 { first_of(y, m + 1) } else { first_of(y, m) }),
        Unit::Quarter => {
            let start = (m - 1) / 3 * 3 + 1;
            let up = round && (m == start + 2 || (m == start + 1 && day >= 16));
            midnight(first_of(y, if up { start + 3 } else { start }))
        }
        Unit::Year => midnight(days_from_civil(if round && m >= 7 { y + 1 } else { y }, 1, 1)),
        Unit::IsoYear => {
            let iso = if d.days < iso_start(y) {
                y - 1
            } else if d.days >= iso_start(y + 1) {
                y + 1
            } else {
                y
            };
            midnight(iso_start(if round && m >= 7 { y + 1 } else { iso }))
        }
        Unit::Century => {
            let start = (y - 1).div_euclid(100) * 100 + 1;
            let up = round && (y - 1).rem_euclid(100) >= 50;
            midnight(days_from_civil(if up { start + 100 } else { start }, 1, 1))
        }
    }
}

/// ROUND in a week which the end of the year (WW) or of the month (W) cuts short, which Oracle
/// Database Free 23.26 gives otherwise from call to call (measured: in one block, ROUND(d, 'W') of
/// 2021-01-31 23:00:00 was 2021-01-29, then 2021-02-01; ROUND(DATE '2020-12-31', 'WW') 2020-12-30,
/// then 2021-01-01 after other calls); refused. TRUNC, and ROUND in a whole week, are always the
/// same.
fn cut_short(round: bool, start: i64, end: i64, what: &str) -> Done<()> {
    if round && start + 7 > end {
        return Err(not_yet(&format!("ROUND of a date in the last week {what}, which Oracle Database Free 23.26 gives otherwise from call to call")));
    }
    Ok(())
}
