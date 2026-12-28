//! Part of `options.rs`: the options of IBM (docs/execution/semantic-rules.md).

#[allow(unused_imports)]
use super::*;

/// Why another directive is refused.
pub(crate) fn other(family: Family, name: &str) -> Option<&'static str> {
    match (family, name) {
        // What it checks is an error here in any case. The others had no effect with
        // cobc 3.2.
        (Family::GnuCobol, "TURN" | "PROPAGATE" | "CALL-CONVENTION" | "LEAP-SECOND" | "REF-MOD-ZERO-LENGTH") => None,
        (_, "TURN" | "PROPAGATE" | "CALL-CONVENTION" | "LEAP-SECOND" | "REF-MOD-ZERO-LENGTH" | "@OPTIONS") => Some(""),
        (_, "BASIS" | "INSERT" | "DELETE") => Some("which changes the lines of the source"),
        (_, "?") => Some("which is one of HP NonStop"),
        _ => None,
    }
}

/// The options of Enterprise COBOL which do not change what a program does here, without
/// their forms with NO: see "Compiler options" in the Programming Guide of version 6.4. They
/// are for the listing, the messages, the code which is made or how it is linked. CODEPAGE
/// is how the source is written, which is converted when it is read. What NUMPROC and INVDATA
/// do with invalid numbers is an error in any case.
pub(crate) const IBM_WITHOUT_EFFECT: &[&str] = &[
    "AFP", "ARCH", "AWO", "BLOCK0", "BUF", "BUFSIZE", "C", "CC", "CODEPAGE", "COMPILE", "CONDCOMP", "COPYLOC", "COPYRIGHT", "CP", "CPLC", "CPYR",
    "D", "DATA", "DBCS", "DECK", "DIAGTRUNC", "DLL", "DTR", "DU", "DUMP", "EXP", "EXPORTALL", "F", "FASTSRT", "FLAG", "FLAGSTD",
    "FSRT", "HGPR", "IC", "INITCHECK", "INL", "INLINE", "INVD", "INVDATA", "LANG", "LANGUAGE", "LC", "LINECOUNT", "LIST", "LSAC", "LSACHECK",
    "MAP", "MAXPCF", "NAME", "NC", "NUM", "NUMBER", "NUMCHECK", "NUMPROC", "OBJ", "OBJECT", "OFF", "OFFSET", "OPT", "OPTIMIZE",
    "PARMCHECK", "PC", "RENT", "RMODE", "RULES", "S", "SEQ", "SEQUENCE", "SERV", "SERVICE", "SMARTBIN", "SO", "SOURCE", "SPACE", "SQLC",
    "SQLCCSID", "STGOPT", "SUPP", "SUPPRESS", "TERM", "TERMINAL", "TEST", "THREAD", "TUNE", "VBREF", "VS", "VSAMOPENFS", "X", "XREF", "ZC", "ZD",
    "ZONECHECK", "ZONEDATA",
];

pub(crate) fn ibm(s: &Setting, given: &Rules) -> Effect {
    match (s.name.as_str(), s.argument()) {
        ("QUOTE" | "Q", None) => rule("run.quote", "\"quotation-mark\""),
        ("APOST", None) => rule("run.quote", "\"apostrophe\""),
        ("ARITH" | "AR", Some("COMPAT" | "C")) => rules(&[("run.arithmetic", "\"limited\""), ("run.max-digits", "18")]),
        ("ARITH" | "AR", Some("EXTEND" | "E")) => rules(&[("run.arithmetic", "\"limited-31\""), ("run.max-digits", "31")]),
        ("TRUNC", Some("STD")) => rule("run.binary", "\"picture\""),
        ("TRUNC", Some("BIN")) => rule("run.binary", "\"bytes\""),
        // The compiler takes what is faster, and the result is only certain if the
        // numbers have the digits of their pictures.
        ("TRUNC", Some("OPT")) => Effect::Rules(vec![("run.binary", "\"picture\"")], Evidence::Open),
        ("INTDATE", Some("ANSI")) => rule("run.integer-dates", "\"ansi\""),
        ("INTDATE", Some("LILIAN")) => rule("run.integer-dates", "\"lilian\""),
        ("DISPSIGN" | "DS", Some("COMPAT" | "C")) => rule("run.display-numbers", "\"as-stored\""),
        ("DISPSIGN" | "DS", Some("SEP" | "S")) => rule("run.display-numbers", "\"sign-in-front\""),
        // See ProgramNames.
        ("PGMNAME" | "PGMN", Some("COMPAT" | "CO")) => rule("run.program-names", "\"ibm-compat\""),
        ("PGMNAME" | "PGMN", Some("LONGUPPER" | "LU" | "UPPER" | "U")) => rule("run.program-names", "\"ibm-long-upper\""),
        ("PGMNAME" | "PGMN", Some("LONGMIXED" | "LM" | "MIXED" | "M")) => rule("run.program-names", "\"ibm-long-mixed\""),
        ("LP", Some("32")) => rules(&[
            ("storage.address", "4"),
            ("storage.index", "4"),
            ("storage.sync.address", "4"),
            ("storage.sync.index", "4"),
            ("storage.sync.procedure-pointer", "4"),
            ("storage.usage.FUNCTION-POINTER", "4"),
            ("storage.sync.usage.FUNCTION-POINTER", "4"),
            ("run.length-digits", "9"),
        ]),
        ("LP", Some("64")) => rules(&[
            ("storage.address", "8"),
            ("storage.index", "8"),
            ("storage.sync.address", "8"),
            ("storage.sync.index", "8"),
            ("storage.sync.procedure-pointer", "8"),
            ("storage.usage.FUNCTION-POINTER", "8"),
            ("storage.sync.usage.FUNCTION-POINTER", "8"),
            ("run.length-digits", "18"),
        ]),
        ("NSYMBOL" | "NS", Some("NATIONAL" | "NAT")) => Effect::DbcsForN(false),
        ("NSYMBOL" | "NS", Some("DBCS")) => Effect::DbcsForN(true),
        ("QUALIFY" | "QUA", Some("COMPAT" | "C")) => Effect::CompleteQualifiers(false),
        ("QUALIFY" | "QUA", Some("EXTEND" | "E")) => Effect::CompleteQualifiers(true),
        ("DYNAM" | "DYN", None) => Effect::Dynamic(true),
        ("NODYNAM" | "NODYN", None) => Effect::Dynamic(false),
        ("INITIAL", None) => Effect::Initial(true),
        ("NOINITIAL", None) => Effect::Initial(false),
        ("NOCURRENCY" | "NOCURR", None) => Effect::Currency(None),
        ("CURRENCY" | "CURR", _) => ibm_currency(s),
        ("DEFINE" | "DEF", _) if !s.arguments.is_empty() => Effect::None,
        ("VLR", Some("COMPAT" | "C")) => Effect::CheckVarying(true),
        ("VLR", Some("STANDARD" | "S")) => Effect::CheckVarying(false),
        // NOZLEN is the default, and the last one counts. ABD and MSG tell what happens when a
        // check fails, and that is an error here in any case.
        ("SSRANGE" | "SSR", _) => Effect::EmptyParts(s.arguments.iter().rev().find_map(|a| zero_lengths(a)).unwrap_or(false)),
        ("NOSSRANGE" | "NOSSR", None) => Effect::EmptyParts(false),
        ("NUMCHECK" | "NC", _) if numcheck_ends(&s.arguments).1 => unsettled(crate::unspecified::registry().decide("UDI009", &given.unspecified), NUMCHECK_BINARY),
        ("NUMCHECK" | "NC", _) if numcheck_ends(&s.arguments).0 => Refused(NUMCHECK_ZONED),
        ("ADV", None) => Effect::ControlByte(false),
        ("NOADV", None) => Effect::ControlByte(true),
        ("ZWB", None) => Effect::RemoveSigns(true),
        ("NOZWB", None) => Effect::RemoveSigns(false),
        // The integrated translator takes its options in CICS('...'), the separate one in CBL XOPTS(...), which
        // the integrated one does not accept (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 79-80, 95).
        ("CICS" | "XOPTS", _) => cics_translator(s.arguments.iter().flat_map(|a| parts(a))),
        ("SQL", _) => only(s, &["ATTACH", "FLAG", "LINECOUNT", "MARGINS", "ONEPASS", "SOURCE", "TWOPASS", "VERSION", "XREF"]),
        ("SQLIMS", _) => only(s, &[]),
        ("EXIT" | "EX" | "ADATA", _) => Refused("which cannot be in the source"),
        // "You cannot specify the MDECK option in a PROCESS (or CBL) statement" (Programming Guide of 6.4,
        // SC27-8714-03, p. 386); NOMDECK, the default, is taken as NOADATA and NOEXIT are.
        ("MDECK" | "MD", _) => Refused("which cannot be in a PROCESS or CBL statement (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 386)"),
        // NOJAVAIOP is the default (Programming Guide of 6.4, SC27-8714-03, p. 379), whose abbreviation is NOJIOP.
        ("NOJAVAIOP" | "NOJIOP", None) => Effect::None,
        // SRCFORMAT of COBOL for Linux on x86 "cannot be specified in a PROCESS (or CBL) statement", only to
        // cob2, in COBOPT or in a configuration file (SC28-3118-01, p. 284); EXTEND is the extended source
        // format, whose lines end at column 252 (SC28-3117-01, p. 45), which Cobaltite does not read.
        ("SRCFORMAT" | "SF", Some("EXTEND" | "E")) => Refused(
            "which cannot be in a PROCESS or CBL statement, only given to cob2, in COBOPT or in a configuration file \
             (COBOL for Linux on x86 1.2, SC28-3118-01, p. 284); its extended source format, whose lines end at column \
             252 (SC28-3117-01, p. 45), is not supported",
        ),
        ("SRCFORMAT" | "SF", _) => Refused(
            "which cannot be in a PROCESS or CBL statement, only given to cob2, in COBOPT or in a configuration file \
             (COBOL for Linux on x86 1.2, SC28-3118-01, p. 284)",
        ),
        ("OUTDD" | "OUT", Some("SYSOUT")) | ("WORD" | "WD", Some("CICS")) | ("XMLPARSE" | "XP", Some("XMLSS" | "X")) => Effect::None,
        ("NOADATA" | "NOCICS" | "NODEF" | "NODEFINE" | "NOEX" | "NOEXIT" | "NOMD" | "NOMDECK" | "NOSQL" | "NOSQLIMS" | "NOWD" | "NOWORD", None) => Effect::None,
        (name, _) if without_no(name, IBM_WITHOUT_EFFECT) => Effect::None,
        (
            "AR" | "ARITH" | "DEF" | "DEFINE" | "DISPSIGN" | "DS" | "INTDATE" | "JAVAIOP" | "JIOP" | "LP" | "NS" | "NSYMBOL" | "OPTFILE" | "OUT"
            | "OUTDD" | "PGMN" | "PGMNAME" | "QUA" | "QUALIFY" | "TRUNC" | "VLR" | "WD" | "WORD" | "XMLPARSE" | "XP",
            _,
        ) => Refused(""),
        _ => Effect::Unknown,
    }
}

/// Whether NUMCHECK can end the program for a zoned or packed number which is not valid, and
/// for a binary item whose number has more digits than its picture ("NUMCHECK" in the
/// Programming Guide of 6.4): with ABD, the last of ABD and MSG, if the type is given, or no
/// type of data, as then all are checked. With one other type alone it is not checked. With
/// more than one and neither the type nor its NO the manual does not tell, so it can. Neither
/// is done here (see NUMCHECK_ZONED), and MSG, which only adds a message, does nothing.
pub(crate) fn numcheck_ends(arguments: &[String]) -> (bool, bool) {
    let name = |a: &String| a.split('(').next().unwrap_or_default().to_string();
    let ends = arguments.iter().rev().find_map(|a| match a.as_str() {
        "ABD" => Some(true),
        "MSG" => Some(false),
        _ => None,
    });
    let types: Vec<String> = arguments.iter().map(name).filter(|n| ["ZON", "NOZON", "PAC", "NOPAC", "BIN", "NOBIN"].contains(&n.as_str())).collect();
    let checks = |kind: &str| match types.iter().rev().find(|n| *n == kind || n.strip_prefix("NO") == Some(kind)) {
        Some(n) => n == kind,
        None => types.len() != 1,
    };
    let ends = ends == Some(true);
    (ends && (checks("ZON") || checks("PAC")), ends && checks("BIN"))
}

/// Why NUMCHECK with ABD for binary items is refused: it checks binary items "that are used as sending data items"
/// with code "similar to ON SIZE ERROR", not COMP-5 ones ("NUMCHECK" in the Programming Guide of 6.4, SC27-8714-03,
/// pp. 388-392), but no page tells whether a subscript, an operand of DISPLAY or of a comparison is such an item,
/// and checks which the compiler finds at compile time are removed, "regardless of whether NUMCHECK(MSG) or
/// NUMCHECK(ABD) is in effect" (Migration Guide of 6.4, GC27-8715-03, pp. xl, 172), which ones the manuals do
/// not tell. The search is in docs/evidence/README.md.
pub(crate) const NUMCHECK_BINARY: &str = "as the manual does not tell which uses of binary items it checks: \"sending data items\", but not \
                               whether a subscript or an operand of DISPLAY or of a comparison is one, nor which checks the compiler \
                               removes as it finds them at compile time, with MSG or ABD (Enterprise COBOL 6.4 Programming Guide, \
                               SC27-8714-03, pp. 388-392; Migration Guide, GC27-8715-03, pp. xl, 172; see docs/evidence/README.md)";

/// Why NUMCHECK with ABD for zoned or packed numbers is refused. Such a number which is not valid ends the
/// program here too (`run.invalid-zoned = "error"` of IBM), but where its value is read, which is not where
/// NUMCHECK checks it: before each statement, for each sending item, alphanumeric ones moved to numbers with
/// ALPHNUM, and with LAX some values count as valid ("NUMCHECK" in the Programming Guide of 6.4, SC27-8714-03,
/// pp. 388-390). Nor do the manuals tell which checks the compiler removes as it finds them at compile time (see
/// NUMCHECK_BINARY).
pub(crate) const NUMCHECK_ZONED: &str = "as a zoned or packed number which is not valid ends the program here where its value is read, \
                              not where NUMCHECK checks it: before each statement for each sending item, with ALPHNUM and \
                              LAX as the Enterprise COBOL 6.4 Programming Guide tells (SC27-8714-03, pp. 388-390), and the \
                              manuals do not tell which checks the compiler removes as it finds them at compile time, with MSG \
                              or ABD (Migration Guide, GC27-8715-03, pp. xl, 172; see docs/evidence/README.md)";

/// [IBM] CURRENCY(literal) ("CURRENCY" in the Programming Guide of 6.4, SC27-8714-03, p. 358): "a valid COBOL
/// alphanumeric literal (optionally a hexadecimal literal) that represents a single character", delimited "with
/// either quotation marks or apostrophes", and not a figurative constant, a null-terminated, DBCS or national
/// literal. It is read from the option as written, as `arguments` are in upper case and the case of the sign
/// counts. The bytes of a hexadecimal literal are a character in the encoding of the source, as for the
/// CURRENCY SIGN clause (`currency_literal` in cobaltite-semantics). The character must not be a digit, one of
/// the letters A, B, C, D, E, G, N, P, R, S, U, V, X, Z or their lower case, the space or one of
/// * + - / , . ; ( ) " =.
pub(crate) fn ibm_currency(s: &Setting) -> Effect {
    const FORM: &str = "as its literal must be one alphanumeric or hexadecimal literal in quotation marks or apostrophes, \
                        not a figurative constant, a null-terminated, DBCS or national literal, which represents a single \
                        character (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
    const HEX: &str = "as the bytes of its hexadecimal literal are not one character in the encoding of the source \
                       (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
    const SIGN: &str = "as the literal must not be a digit, A, B, C, D, E, G, N, P, R, S, U, V, X, Z, the space or one of \
                        * + - / , . ; ( ) \" = (Enterprise COBOL 6.4 Programming Guide, SC27-8714-03, p. 358)";
    let inside = s.text.split_once('(').and_then(|(_, rest)| rest.strip_suffix(')')).map(str::trim);
    let Some(inside) = inside.filter(|_| s.whole.len() == 1) else { return Refused(FORM) };
    // `'it''s'`: what is between the quotes, with a doubled quote for one.
    let quoted = |text: &str| -> Option<String> {
        let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let inner = text[1..].strip_suffix(quote)?;
        let doubled = format!("{quote}{quote}");
        let pieces: Vec<&str> = inner.split(doubled.as_str()).collect();
        (!pieces.iter().any(|p| p.contains(quote))).then(|| pieces.join(&quote.to_string()))
    };
    let hex = inside.strip_prefix(['X', 'x']).filter(|rest| rest.starts_with(['"', '\'']));
    let value = match hex {
        Some(hex) => {
            let Some(digits) = quoted(hex) else { return Refused(FORM) };
            // Only hexadecimal digits, in pairs: `from_str_radix` would also take a sign, as in X'+4'.
            if digits.len() % 2 != 0 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
                return Refused(FORM);
            }
            let bytes: Vec<u8> = (0..digits.len() / 2).map(|i| u8::from_str_radix(&digits[2 * i..2 * i + 2], 16).expect("hexadecimal digits")).collect();
            let text = cobaltite_core::util::decode_bytes(&bytes);
            if text.contains('\u{FFFD}') {
                return Refused(HEX);
            }
            text
        }
        // Without quotes (a figurative constant too), or with Z, G, N or NX before them.
        None => match quoted(inside) {
            Some(value) => value,
            None => return Refused(FORM),
        },
    };
    let mut chars = value.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if is_ibm_currency_refused(c) => Refused(SIGN),
        (Some(c), None) => Effect::Currency(Some(c)),
        _ if hex.is_some() => Refused(HEX),
        _ => Refused(FORM),
    }
}

/// [IBM] Whether the character cannot be the literal of CURRENCY ("CURRENCY" in the Programming Guide of 6.4,
/// SC27-8714-03, p. 358).
pub(crate) fn is_ibm_currency_refused(c: char) -> bool {
    c.is_ascii_digit() || "ABCDEGNPRSUVXZ".contains(c.to_ascii_uppercase()) || " *+-/,.;()\"=".contains(c)
}

/// [MF] Whether CURRENCY-SIGN cannot name the character, as it is a symbol of PICTURE (HRCDRHCDIR2B), by the
/// rule of the CURRENCY SIGN clause (UzGKIpm87v9hkZzljl_NVA of Visual COBOL 11.0).
pub(crate) fn is_picture_symbol(c: char) -> bool {
    c.is_ascii_digit() || "ABCDEGLNPRSVXZ".contains(c.to_ascii_uppercase()) || "+-,.*/;()\"=".contains(c)
}

/// Whether a suboption of SSRANGE lets reference modification have the length 0.
pub(crate) fn zero_lengths(suboption: &str) -> Option<bool> {
    match suboption {
        "ZLEN" => Some(true),
        "NOZLEN" => Some(false),
        _ => None,
    }
}

/// The options of the translator of CICS TS which do not change what a program does here, from "Translator options"
/// in the Application Programming Guide of CICS TS 5.3 (SC34-7401-00, pp. 86-94), with their abbreviations: the
/// listing, the messages, the line numbers, EDF, the release of COBOL which the code is made for, the CBL card and
/// the quotes of the code which the translator makes. SP and FEPI only let it take the system commands and those of
/// FEPI (pp. 88, 94), which are refused here in any case; DLI lets it take EXEC DLI (p. 87), which is executed here
/// with or without it. OPT and NOOPT are not on these pages, but on p. 15 of the CICS/MVS 2.1.2 Application
/// Programmer's Reference (SC33-0512-1, 1991): OPT makes the translator put SERVICE RELOAD statements for the EIB and
/// DFHCOMMAREA, for the optimization of the compiler, which changes nothing here.
pub(crate) const CICS_WITHOUT_EFFECT: &[&str] = &[
    "APOST", "CBL", "CBLCARD", "CICS", "CO2", "CO3", "COBOL2", "COBOL3", "DEBUG", "DLI", "EDF", "F", "FEPI", "FLAG", "LC", "LINECOUNT",
    "NATLANG", "NUM", "OP", "OPT", "OPTIONS", "Q", "QUOTE", "S", "SEQ", "SOURCE", "SP", "SPACE", "SPIE", "VBREF", "XREF",
];

/// The NO forms of these which the pages give.
pub(crate) const CICS_NO_FORMS: &[&str] = &[
    "NOCBLCARD", "NOCPSM", "NODEBUG", "NOEDF", "NOFEPI", "NONUM", "NOOPT", "NOOPTIONS", "NOP", "NOSEQ", "NOSOURCE", "NOSPIE", "NOVBREF", "NOXREF",
];

/// The options of the translator of CICS TS, in CICS('...') or XOPTS(...). LINKAGE and NOLINKAGE change where the
/// EIB and DFHCOMMAREA are, see [`Settings::cics_linkage`]; LENGTH, the default (p. 89), and NOLENGTH (p. 91) whether
/// the translator makes a length for a command which leaves out LENGTH, see [`Settings::cics_default_length`]; of more
/// than one the last counts (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 96). Those which change what
/// a program does otherwise are refused with their pages, and so are those for other languages.
pub(crate) fn cics_translator(words: impl Iterator<Item = String>) -> Effect {
    let (mut linkage, mut length) = (None, None);
    for word in words {
        let name = word.split('(').next().unwrap_or_default().to_string();
        match name.as_str() {
            "LINKAGE" | "LIN" => linkage = Some(true),
            "NOLINKAGE" => linkage = Some(false),
            "LENGTH" => length = Some(true),
            "NOLENGTH" => length = Some(false),
            "SYSEIB" => return Refused("as with SYSEIB the commands do not update the EIB of the program and act as with NOHANDLE, which is not done here (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 94)"),
            "EXCI" => return Refused("as the commands of the External CICS Interface, for batch programs, are not executed here (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 88)"),
            "CPSM" => return Refused("as EXEC CPSM is not executed here (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 87)"),
            _ if CICS_WITHOUT_EFFECT.contains(&name.as_str()) || CICS_NO_FORMS.contains(&name.as_str()) => {}
            _ => return Refused("as it is no option of the translator for COBOL which is taken here (CICS TS 5.3 Application Programming Guide SC34-7401-00, pp. 86-94)"),
        }
    }
    Effect::CicsTranslator { linkage, length }
}

/// The options of CICSECM of Enterprise Developer 11.0 (HRCORHCPRE01), each `option=setting`: LINKAGE (or LINK)
/// =YES|NO (or Y|N) as LINKAGE and NOLINKAGE of CICS TS (HRCORHCPRE04); EXECDLI lets the preprocessor take EXEC DLI
/// (GUID-32A6B455), which is executed here with or without it; EXCI=NO is the default. HIDE and SEVERITY change only
/// the messages of the preprocessor (HRCORHCPRE03, HRCORHCPRE06): what it rejects is refused here in any case.
/// FUNCTION=ABEND|NOOP and OPTION=ABEND|NOOP|IGNORE tell what becomes of commands and options which it does not
/// support (HRCORHCPRE02, HRCORHCPRE05), see [`Settings::cics_ecm_function`] and `cics` in cobaltite-ir. EXCI=YES is
/// for programs which call CICS from outside (HRCORHCPRE07): refused.
pub(crate) fn cics_ecm(s: &Setting) -> Effect {
    let mut ecm = CicsEcm::default();
    for each in s.arguments.iter().flat_map(|a| a.split(',')).map(str::trim).filter(|o| !o.is_empty()) {
        let (option, setting) = each.split_once('=').map_or((each, ""), |(o, v)| (o.trim(), v.trim()));
        let is_message = |n: &str| n.len() >= 4 && n[..4].chars().all(|c| c.is_ascii_digit()) && ("1000".."2000").contains(&&n[..4]);
        match (option, setting) {
            ("LINKAGE" | "LINK", "YES" | "Y") => ecm.linkage = Some(true),
            ("LINKAGE" | "LINK", "NO" | "N") => ecm.linkage = Some(false),
            ("EXECDLI", "") | ("EXCI", "NO") => {}
            ("HIDE", n) if n.len() == 4 && is_message(n) => {}
            ("SEVERITY", n) if n.len() == 5 && is_message(n) && matches!(&n[4..], "I" | "W" | "E" | "S") => {}
            ("EXCI", "YES") => return Refused("with EXCI=YES, as the commands of the External CICS Interface, for programs which call CICS from outside, are not executed here (HRCORHCPRE07)"),
            ("FUNCTION", "ABEND") => ecm.function = Some(CicsUnsupported::Abend),
            ("FUNCTION", "NOOP") => ecm.function = Some(CicsUnsupported::Noop),
            // What OPTION governs are the options which the preprocessor does not support (HRCORHCPRE05, COBEC1213E). Those
            // which are executed here are on its pages, and those which are not are refused, also those which the pages
            // do not list at all, as no page tells whether they are not valid (COBEC1210E) or not supported: see `cics` in
            // cobaltite-ir. So it changes nothing here.
            ("OPTION", "ABEND" | "NOOP" | "IGNORE") => {}
            _ => return Refused("as its pages have no such option or setting (HRCORHCPRE01 to HRCORHCPRE07)"),
        }
    }
    Effect::CicsEcm(Some(ecm))
}

pub(crate) fn without_no(name: &str, all: &[&str]) -> bool {
    all.contains(&name) || name.strip_prefix("NO").is_some_and(|n| all.contains(&n))
}
