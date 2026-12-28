//! Part of `options.rs`: the options of Micro Focus (docs/execution/semantic-rules.md).

#[allow(unused_imports)]
use super::*;

/// [MF] Why COMP5-BYTE-ORDER"PORTABLE" is refused where the directive is there (levels 16 to 18, up to 2.2 Update 2).
pub const COMP5_PORTABLE: &str ="which makes COMP-5 items big-endian, as on the mainframe, whatever the machine (HRCDRHCDIRCD of Enterprise Developer 2.1 to 2.2 Update 2): COMP-5 items are in the order of the bytes of the machine here (COMP5-BYTE-ORDER\"NATIVE\", the default), and the other order is not made";

/// [MF] Whether the rules are for a product of Micro Focus which came before `first` and has its level (see
/// [`crate::micro_focus_product_before`]).
pub(crate) fn product_before(rules: &Rules, first: &str) -> bool {
    rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")).is_some_and(|version| crate::micro_focus_product_before(version, first))
}

/// [MF] Whether COPYPATH has no effect for native code: before 2.3 Update 2 its page says that it is for .NET in Visual
/// Studio and "無効" otherwise (HRCDRHCDIRCQ of 2.1 to 2.3 Update 1). `MF` alone is the latest.
pub(crate) fn copy_path_without_effect(rules: &Rules) -> bool {
    rules.mf_level().is_some_and(|level| level < 18) || product_before(rules, "VC-2.3-U2")
}

/// [MF] The form of a directive which holds by default at the release of the rules, where that differs by release: NOPRESERVECASE,
/// NOFASTINIT, SOURCE-ENCODING"OEM" and NODBCS, with their pages in `directives/MF.toml`.
pub(crate) fn default_form(name: &str, rules: &Rules) -> Option<&'static str> {
    directive_files::micro_focus().default_form(name, release_of_micro_focus(rules))
}

/// [MF] Where in a source a directive can be at the release of the rules (`directives/MF.toml`).
pub(crate) fn in_source(name: &str, rules: &Rules) -> InSource {
    directive_files::micro_focus().in_source(name, release_of_micro_focus(rules))
}

/// [MF] Why a directive which can only be before the first line of COBOL code, "Initial", is refused after it; `None` for one
/// which can be there. The usual text has the page and its word for that (HRCDRHCDIR0X, the key to the directives of Visual
/// COBOL 11.0; lEF4ca4sYyeWktZC6C4gow of Visual COBOL 12.0).
pub(crate) fn late_initial(name: &str, can_be: InSource) -> Option<String> {
    let (why, word) = match can_be {
        InSource::Initial(why) => (why, "初期"),
        InSource::FirstLine(why) => (why, "最初の行"),
        InSource::Anywhere | InSource::BeforeProgram | InSource::Never(_) => return None,
    };
    let page = directive_files::micro_focus().page(name).unwrap_or_default();
    Some(why.map_or_else(|| format!("which is not before the first line of COBOL code ({page}: \"$SET: {word}\", Initial, HRCDRHCDIR0X)"), str::to_string))
}

/// [MF] See [`Settings::repeats_reads`]: HRCDRHCDIR5P has other words from 2.3 Update 1 on. Level 18 alone stands for 2.3 Update 2.
pub(crate) fn retries_unless_rm(rules: &Rules) -> bool {
    !(level_of_micro_focus(rules).is_some_and(|l| l <= 17) || product_before(rules, "VC-2.3-U1"))
}

/// [MF] See [`Settings::sees_record_locks`]: Server Express 5.0, and the levels after it, 13 on.
pub(crate) fn sees_record_locks(rules: &Rules) -> bool {
    level_of_micro_focus(rules).is_none_or(|l| l >= 13) || rules.syntax.as_deref().is_some_and(|s| s.eq_ignore_ascii_case("MF:SX-5.0"))
}

/// [MF] Whether INTLEVEL tells how many digits there are: "2", the default, at most 18, and "4" up to 38, "PIC beyond
/// 9(18)" (HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2 Update 1; HRLHLHCLANU943, lrclan and lhclan of Net Express and
/// Server Express). "5", which P64 sets, and "6" have them too: the new syntax needs "INTLEVEL"4" or above", and with any
/// value but "2" there are items of more than 18 digits (INTLEVEL and ARITHMETIC in cyadir of Server Express 4.0 SP2 to 5.1).
/// From 2.2 Update 2 on only "7" can be set, and any other value is ignored (HRCDRHCDIR3T of 2.2 Update 2 to 2.3 Update 2). Object COBOL 4.1, level 10, has no such sentence.
pub(crate) fn intlevel_counts(rules: &Rules) -> bool {
    matches!(level_of_micro_focus(rules), Some(11..=17))
}

/// [MF] Whether this INTLEVEL gives items of more than 18 digits where [`intlevel_counts`].
pub(crate) fn is_long_intlevel(value: Option<&str>) -> bool {
    value.and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n >= 4)
}

/// [MF] The sizes of COMP and COMP-5 (HRLHLHCLANU935). `by_words`: in the word-storage mode of IBMCOMP, else in the
/// byte-storage mode. `is_long`: with up to 38 digits, else with up to 18.
pub(crate) fn binary_sizes(by_words: bool, is_long: bool) -> [(&'static str, &'static str); 4] {
    let (signed, unsigned) = match (by_words, is_long) {
        (true, true) => ("{ 4 = 2, 9 = 4, 18 = 8, 38 = 16 }", "{ 4 = 2, 9 = 4, 19 = 8, 38 = 16 }"),
        (true, false) => ("{ 4 = 2, 9 = 4, 18 = 8 }", "{ 4 = 2, 9 = 4, 18 = 8 }"),
        (false, true) => (
            "{ 2 = 1, 4 = 2, 6 = 3, 9 = 4, 11 = 5, 14 = 6, 16 = 7, 18 = 8, 21 = 9, 23 = 10, 26 = 11, 28 = 12, 31 = 13, 33 = 14, 35 = 15, 38 = 16 }",
            "{ 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 19 = 8, 21 = 9, 24 = 10, 26 = 11, 28 = 12, 31 = 13, 33 = 14, 36 = 15, 38 = 16 }",
        ),
        (false, false) => (
            "{ 2 = 1, 4 = 2, 6 = 3, 9 = 4, 11 = 5, 14 = 6, 16 = 7, 18 = 8 }",
            "{ 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 18 = 8 }",
        ),
    };
    [("storage.binary.signed", signed), ("storage.binary.unsigned", unsigned), ("storage.comp-5.signed", signed), ("storage.comp-5.unsigned", unsigned)]
}

/// [MF] Whether COMP-X, and so COMP and COMP-5, have more than 18 digits by these rules: IBMCOMP and NOIBMCOMP leave it so.
pub(crate) fn has_long_binaries(rules: &Rules) -> bool {
    rules.storage.comp_x_digits.as_ref().is_some_and(|s| s.get(19).is_some())
}

/// [MF] What INTLEVEL"4" or above (`is_long`) and "2" set where [`intlevel_counts`]: the sizes of COMP, COMP-5 and COMP-X, X(n)
/// too (HRLHLHCLANU943, HRLHLHCLANU935). IBMCOMP, which COMP-X does not follow, stays in effect.
pub(crate) fn intlevel(given: &Rules, is_long: bool) -> Vec<(&'static str, &'static str)> {
    let by_words = given.storage.given_binary_bytes == Some(crate::GivenBytes::NextWord);
    let (digits, characters) = match is_long {
        true => (
            "{ 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 19 = 8, 21 = 9, 24 = 10, 26 = 11, 28 = 12, 31 = 13, 33 = 14, 36 = 15, 38 = 16 }",
            "{ 1 = 1, 2 = 2, 3 = 3, 4 = 4, 5 = 5, 6 = 6, 7 = 7, 8 = 8, 9 = 9, 10 = 10, 11 = 11, 12 = 12, 13 = 13, 14 = 14, 15 = 15, 16 = 16 }",
        ),
        false => ("{ 2 = 1, 4 = 2, 7 = 3, 9 = 4, 12 = 5, 14 = 6, 16 = 7, 18 = 8 }", "{ 1 = 1, 2 = 2, 3 = 3, 4 = 4, 5 = 5, 6 = 6, 7 = 7, 8 = 8 }"),
    };
    let others = [("storage.comp-x.digits", digits), ("storage.comp-x.characters", characters), ("storage.comp-5.characters", characters)];
    [&binary_sizes(by_words, is_long)[..], &others].concat()
}

/// [MF] Why CHECKREFMOD is refused, by the page of each product (GUID-874F9C72): that of 2.3 (and the levels 16 and
/// 17, 2.2 and 2.2 Update 1, whose list names it, HRCDRHCDIR0W) has no restriction but does not tell what a failed
/// check does; those of 2.3 Update 1 to 5.0 support it only for managed COBOL (GUID-874F9C72 of 2.3 Update 1 and 2,
/// HRCDRHCDIR0D and 0W of 3.0, 4.0 and 5.0), and those from 6.0 on only for JVM COBOL (HRCDRHCDIR0D of 6.0 to 10.0,
/// GUID-874F9C72 of 11.0), neither of which is made here. Before 2.2 it is not there (`directives/MF.toml`).
/// Where the page of 2.3 leaves it open, it is the point UDI008 of the registry, which has no value to take: refused at
/// every level of the policy.
pub(crate) fn checkrefmod_refused(rules: &Rules) -> Effect {
    use crate::unspecified::{registry, Decision};
    let is_untold = level_of_micro_focus(rules).is_some_and(|l| l < 18 || (l == 18 && product_before(rules, "VC-2.3-U1")));
    if is_untold {
        return match registry().decide("UDI008", &rules.unspecified) {
            Decision::Refuse(r) => Effect::Unsettled(r.with(CHECKREFMOD_UNTOLD)),
            // UDI008 has no values (unspecified/directives.toml), so no level of the policy takes one.
            Decision::Accept { .. } => unreachable!("UDI008 has no value to accept"),
        };
    }
    match level_of_micro_focus(rules) {
        Some(18..=20) => Refused("which its page tells is supported only for managed COBOL (GUID-874F9C72 of Enterprise Developer 2.3 Update 1 and 2.3 Update 2; HRCDRHCDIR0D of 3.0, 4.0 and 5.0), which is not made here"),
        _ => Refused("which its page tells is supported only for JVM COBOL (HRCDRHCDIR0D of 6.0 to 10.0, GUID-874F9C72 of 11.0)"),
    }
}

/// PROTOTYPE of Micro Focus (HRCDRHCDIR7K).
pub(crate) fn prototype_check(value: &str, rules: &Rules) -> Effect {
    let words: Vec<String> = value.split_whitespace().map(str::to_ascii_uppercase).collect();
    let (mut level, mut is_required, mut severity) = (None, None, None);
    for word in &words {
        let is_first = match word.as_str() {
            "RELAXED" => level.replace(PrototypeLevel::Relaxed).is_none(),
            "NORMAL" => level.replace(PrototypeLevel::Normal).is_none(),
            "STRICT" => level.replace(PrototypeLevel::Strict).is_none(),
            "OPTIONAL" => is_required.replace(false).is_none(),
            "REQUIRED" => is_required.replace(true).is_none(),
            "INFO" => severity.replace(PrototypeSeverity::Info).is_none(),
            "WARNING" => severity.replace(PrototypeSeverity::Warning).is_none(),
            "ERROR" => severity.replace(PrototypeSeverity::Error).is_none(),
            "SEVERE" => severity.replace(PrototypeSeverity::Severe).is_none(),
            _ => false,
        };
        if !is_first {
            return Refused("which takes one of RELAXED, NORMAL and STRICT, one of OPTIONAL and REQUIRED, and one of INFO, WARNING, ERROR and SEVERE (HRCDRHCDIR7K)");
        }
    }
    if words.is_empty() {
        return Refused("without a value, which its page does not have (HRCDRHCDIR7K)");
    }
    if (is_required.is_some() || severity.is_some()) && level_of_micro_focus(rules).is_some_and(|l| l < 21) {
        return Refused("as REQUIRED, OPTIONAL and the severity came with Visual COBOL and Enterprise Developer 6.0 (level 21): the pages of 2.1 to 5.0 have the level alone (HRCDRHCDIR7K)");
    }
    Effect::Prototype(PrototypeCheck { level: level.unwrap_or_default(), is_required: is_required.unwrap_or_default(), severity: severity.unwrap_or_default() })
}

pub(crate) const CHECKREFMOD_UNTOLD: &str = "as the page of CHECKREFMOD of 2.3 (GUID-874F9C72 of Enterprise Developer 2.3) turns on the check of the bounds of reference modification but does not tell what a failed check does";

/// [MF] Why a value or a form of a directive of Micro Focus which its product does not have is refused, where the
/// directive itself is there (see [`missing_at_level`]); `directives/MF.toml` has them. Only what is given is checked,
/// not what a DIALECT sets (DIALECT"ACU" sets SIGN"ACU").
pub(crate) fn value_missing_at_level(s: &Setting, rules: &Rules) -> Option<&'static str> {
    let value = match s.whole.as_slice() {
        [] => None,
        [one] => Some(one.as_str()),
        _ => return None,
    };
    // Refused for the spaces, as by `micro_focus`, before the levels up to 10, which have no DIALECT at all, are looked at.
    if s.spaced && s.name.replace('-', "") == "DIALECT" {
        return None;
    }
    directive_files::micro_focus().missing_form(&s.name, value, release_of_micro_focus(rules))
}

/// [MF] Why a value of which no page tells whether the product has it is refused: `directives/MF.toml` names the point which
/// decides (docs/evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6). `None` where the page has it, and where the policy
/// accepts it, whose notice then goes to the sink of the thread (`unspecified::note`). Only for what is given, as
/// [`value_missing_at_level`].
pub(crate) fn value_untold_at_level(s: &Setting, rules: &Rules) -> Option<String> {
    let [value] = s.whole.as_slice() else { return None };
    let (code, place) = directive_files::micro_focus().untold_form(&s.name, Some(value), release_of_micro_focus(rules))?;
    crate::unspecified::registry().decide(code, &rules.unspecified).noted().err().map(|refusal| refusal.with(place))
}

/// Why a directive of Micro Focus is refused at a level below the last, 24, which the rules have (see
/// [`Rules::with_syntax`]): its books do not have it, or none of the level is here (`directives/MF.toml`). The options
/// here are those of the pages of Visual COBOL 11.0, of level 24, which tell themselves what they do not support.
pub(crate) fn missing_at_level(name: &str, rules: &Rules) -> Option<&'static str> {
    directive_files::micro_focus().missing(name, release_of_micro_focus(rules))
}

/// Whether the books up to level 12 have a directive, and the contents of Visual COBOL and Enterprise Developer 5.0 to
/// 11.0 (level 20 on) do not.
pub(crate) fn only_up_to_level_12(name: &str) -> bool {
    let has = |release: &str| directive_files::micro_focus().has(name, release) == Some(true);
    has("LEVEL-12") && !releases::micro_focus().releases().iter().any(|r| r.level >= Some(20) && has(r.name))
}

/// [MF] Net Express 3.0 or 3.1, of whose directives no book was found.
pub(crate) fn is_net_express_3(rules: &Rules) -> bool {
    rules.syntax.as_deref().is_some_and(|s| s.eq_ignore_ascii_case("MF:NE-3.0") || s.eq_ignore_ascii_case("MF:NE-3.1"))
}

/// The level of Micro Focus whose syntax the rules have, as `MF:LEVEL-12` (see [`Rules::with_syntax`]);
/// `None` without one, which is the last.
pub(crate) fn level_of_micro_focus(rules: &Rules) -> Option<u32> {
    rules.level_of_micro_focus()
}

/// The release of Micro Focus whose syntax the rules have; without a version it is the last one.
pub(crate) fn release_of_micro_focus(rules: &Rules) -> &'static str {
    let all = releases::micro_focus();
    let version = rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:"));
    version.and_then(|v| all.meant(v)).map_or(all.latest, |r| r.name)
}

/// Whether the rule was set last by the directive, with or without a value.
pub(crate) fn set_by(given: &Rules, key: &str, directive: &str) -> bool {
    given.known.get(key).is_some_and(|k| {
        let name = k.file.split(['"', '\'', '(']).next().unwrap_or_default();
        name.trim().eq_ignore_ascii_case(directive)
    })
}

/// What is in the manual.
pub(crate) fn rules(all: &[(&'static str, &'static str)]) -> Effect {
    Effect::Rules(all.to_vec(), Evidence::Manual)
}

/// [MF] The RETURN-CODE which P64 gives: PIC S9(18) COMP in 8 bytes (RTNCODE-SIZE"8", HRCDRHCDIR5S), or not known.
/// - Levels 16 to 19: P64 sets RTNCODE-SIZE"8" (HRCDRHCDIR92 of Enterprise Developer 2.1 to 4.0 and Visual COBOL
///   3.0 and 4.0; HRCDRHCDIR5S of 2.1 to 2.3, 3.0 and 4.0), on any platform.
/// - From level 20 on, and without a level: the same by HRCDRHCDIR92 (Visual COBOL 11.0), but "on UNIX alone" by
///   HRCDRHCDIR5S of Visual COBOL and Enterprise Developer 5.0 to 11.0. So on UNIX alone; on Windows the two pages
///   disagree, and without the platform it is not known which holds.
/// - Up to level 15: see [`RETURN_CODE_8_BEFORE_16`].
/// Where it is not known, runs are refused by run.return-code, with [`p64_unknown_why`]; layouts are still made.
pub(crate) fn p64_return_code(given: &Rules) -> &'static str {
    match (level_of_micro_focus(given), given.platform) {
        (Some(0..=15), _) => "\"unknown\"",
        (Some(16..=19), _) | (_, Some(Platform::Unix)) => "\"s9(18)-comp-5\"",
        _ => "\"unknown\"",
    }
}

/// [MF] Why RETURN-CODE is not known after P64 (see [`p64_return_code`]).
pub(crate) fn p64_unknown_why(given: &Rules) -> String {
    let pages = "P64 sets RTNCODE-SIZE\"8\", a RETURN-CODE of 8 bytes, by its page (HRCDRHCDIR92), but on UNIX alone by the \
                 page of RTNCODE-SIZE (HRCDRHCDIR5S of Visual COBOL and Enterprise Developer 5.0 to 11.0)";
    match (level_of_micro_focus(given), given.platform) {
        (Some(0..=15), _) => format!("P64 sets RTNCODE-SIZE\"8\", {RETURN_CODE_8_BEFORE_16}"),
        (_, Some(Platform::Windows)) => format!("{pages}, so the two pages disagree on Windows: give RTNCODE-SIZE after P64"),
        _ => format!("{pages}, and the rules do not tell the platform: {}", Platform::HOW_TO_SET),
    }
}

/// [MF] RTNCODE-SIZE"8" up to level 15, of whose books those here give another RETURN-CODE or none.
pub(crate) const RETURN_CODE_8_BEFORE_16: &str = "which the books of the directives up to level 15 give as PIC S9(16) COMP (cyadir of Server Express 2.0, \
     2.2 SP1 and 4.0 SP2), not the PIC S9(18) COMP of later levels (HRCDRHCDIR5S), or do not have (cyadir of Object COBOL 4.1 \
     and Server Express 1.0); no book of levels 13 to 15 is here";

pub(crate) fn rule(key: &'static str, value: &'static str) -> Effect {
    rules(&[(key, value)])
}

/// A byte as a value of a rule, such as `run.data-without-value`.
pub(crate) fn byte_text(byte: u8) -> &'static str {
    static ALL: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| (0..=255).map(|b: u16| b.to_string()).collect());
    &ALL[usize::from(byte)]
}

/// What DIALECT sets, as after `$SET`, from the page of each dialect, in its order (HRCDRHCDIR2P).
/// The page of MF has APOST and QUOTE, and each is told to be the default (HRCDRHCDIR19, 5E);
/// QUOTE, the later one, counts, as with the rule run.quote in rules/MF-run.toml.
pub(crate) const MF_DIALECTS: &[(&str, &str)] = &[
    // HRCDRHCDIRB0
    ("ANS85", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
        CHARSET"ASCII" CHECKDIV"ANSI" COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYY" NODBCHECK NODBCS NODBCSSOSI
        NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DPCINSUBSCRIPT DYNAM ECHO NOENTCOBOL NOFASTINIT NOFDCLEAR NOFLAG
        NOFLAGAS NOFLAGMIG FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
        NOHOSTNUMMOVE NOIBMMS INFORETURN"U" IOCONV NOISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NOODOSLIDE
        NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT
        NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM NOSEQCHK SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI" TRUNCCALLNAME"8" NOTRUNCCOPY WARNING"3"
        NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // HRCDRHCDIRB2
    ("BS2000-OFFLOAD", r#"ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" ASSIGN"EXTERNAL" BS2000 CALLFH CALLSORT"EXTSM"
        CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR CURRENTDATE"MMDDYY" NODBCHECK
        NODBCS NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"00" DPCINSUBSCRIPT NODG DYNAM ECHO NOENTCOBOL NOFASTINIT
        NOFDCLEAR FLAG"BS2000" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
        NOHOSTNUMMOVE NOIBMMS INFORETURN"0" IOCONV ISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS ODOSLIDE
        NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT
        NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM RTNCODETYPE"COMP5"
        RTNCODESIZE"4" NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SWITCHTYPE"2"
        SYMBSTART"1" TRUNC NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // HRCDRHCDIRB6
    ("ISO2002", r#"ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
        CHARSET"ASCII" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYY" NODBCHECK NODBCS
        NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DPCINSUBSCRIPT DYNAM ECHO NOENTCOBOL NOFASTINIT NOFDCLEAR
        FLAG"ISO2002" NOFLAGAS NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
        NOHOSTNUMMOVE NOIBMMS INFORETURN"U" IOCONV ISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NOODOSLIDE
        NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT
        NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM NOSEQCHK SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI" NOTRUNCCOPY WARNING"3" NOXOPEN
        ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // HRCDRHCDIRB7, which has NOCOBSTATCONV for NOCOBFSTATCONV (HRCDRHCDIR1W)
    ("MF", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND
        NOBYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOBOL370 NOCOBFSTATCONV
        NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR COPYLIST CURRENTDATE"MMDDYY" DATE DBCHECK DBCS"3" NODBCSSOSI DBSPACE
        DEEDIT"2" DEFAULTBYTE"32" NODG NODOSVS DYNAM ECHO NOENTCOBOL FASTINIT NOFDCLEAR NOFLAG NOFLAGAS NOFLAGSTD
        NOFLAGMIG NOFOLDCALLNAME NOFOLDCOPYNAME FORM"60" NOFPROUNDING NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS
        NOIBMCOMP NOINDD INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" NOMAPNAME MF MFCOMMENT NOMS NOODOOSVS NOODOSLIDE
        NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO OPTIONALFILE NOOS390 NOOSVS NOOUTDD NOPANVALET NOPC1
        PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1"
        REPORTLINE"256" RESEQ NORM RTNCODESIZE"4" NOSAA NOSEQCHK SEQUENTIAL"RECORD" SETTINGS SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" NOTRACE TRUNC"ANSI" NOTRUNCCOPY NOVSC2 WARNING"1"
        NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // GUID-04C1CFF2-F851-4315-8425-CD03165272E6
    ("ACU", r#"ACU ACUCOMMENT ACUSYNC ACUUNDERSCORE ALIGN"8 OPT" COMP1"BINARY" COMP2"DECIMAL" COMP5"1" COMP6"3" DISPLAY"CRT"
        NOFASTINIT IDENTIFIERLEN"62" LOCALSOURCEFORMAT NOMFCOMMENT MFSYNC"8" NORESEQ SIGN"ACU" TRUNC"ACU""#),
    // The dialects which set CHARSET"EBCDIC" (HRCDRHCDIRB1, B3, B5, B8 to BC of Visual COBOL 11.0, and
    // GUID-890698BF for DOSVS). Their pages have COBSTATCONV for COBFSTATCONV, as that of MF, and those of MVS
    // and OS390 DBCSOSSI for DBCSSOSI (HRCDRHCDIR1W, 2A). The pages of COBOL370 and VSC2 tell which level each
    // one sets.
    // HRCDRHCDIRBA
    ("OSVS", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 APOST AREACHECK ARITHMETIC"OSVS" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"OSVS" NOCOBOL370 NOCOMS85
        COBFSTATCONV COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" NODBCHECK NODBCS
        NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"OSVS" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"OSVS" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS
        INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS ODOOSVS
        ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 OSVS OUTDD"SYSOUT 121 R" NOPANVALET
        NOPC1 PERFORMTYPE"OSVS" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OSVS" REMAINDER"2"
        REPORTLINE"132" RESEQ NORM RTNCODESIZE"2" NOSAA SEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"LINE"
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" STICKYPERFORM SYMBSTART"1" SYSPUNCH"80" TRACE NOTRUNC
        TRUNCCALLNAME"8" TRUNCCOPY"8" NOVSC2 WARNING"3" NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // GUID-890698BF-7D91-41D2-AFF6-356B10298198
    ("DOSVS", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 APOST AREACHECK ARITHMETIC"OSVS" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"OSVS" NOCOBOL370 NOCOMS85
        COBFSTATCONV COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" NODBCHECK NODBCS
        NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG DOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"DOSVS" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"OSVS" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS
        INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS ODOOSVS
        ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET
        NOPC1 PERFORMTYPE"OSVS" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OSVS" REMAINDER"2"
        REPORTLINE"132" RESEQ NORM RTNCODESIZE"2" NOSAA SEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"LINE"
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" STICKYPERFORM SYMBSTART"1" SYSPUNCH"80" TRACE NOTRUNC
        TRUNCCALLNAME"8" TRUNCCOPY"8" NOVSC2 WARNING"3" NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRBB
    ("VSC21", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"VSC2" NOCOBOL370 COBFSTATCONV
        NOCOMS85 COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"2"
        DBCSSOSI"14""15" DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"VSC2" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS
        INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS ODOSLIDE
        NOODOOSVS NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R"
        NOPANVALET NOPC1 PERFORMTYPE"VSC2" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OSVS"
        REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL"
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" STICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC
        TRUNCCALLNAME"8" TRUNCCOPY"8" VSC2"1" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRBB
    ("VSC22", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"VSC2" NOCOBOL370 COBFSTATCONV
        NOCOMS85 COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"2"
        DBCSSOSI"14""15" DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"VSC2" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS
        INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS ODOSLIDE
        NOODOOSVS NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R"
        NOPANVALET NOPC1 PERFORMTYPE"VSC2" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OSVS"
        REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL"
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" STICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC
        TRUNCCALLNAME"8" TRUNCCOPY"8" VSC2"2" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRBC
    ("VSC23", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"VSC2" NOCOBOL370 COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"2" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE"
        NOFASTINIT FDCLEAR FLAG"VSC2" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" FORM"60"
        FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R"
        INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS NOODOOSVS ODOSLIDE NOOLDCOPY
        NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1
        PERFORMTYPE"VSC2" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"VSC23" REMAINDER"2" RESEQ NORM
        RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO
        STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCOPY"8" VSC2"3" WARNING"3"
        NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRBC
    ("VSC24", r#"NOADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"VSC2" NOCOBOL370 COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"2" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE"
        NOFASTINIT FDCLEAR FLAG"VSC2" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" FORM"60"
        FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R"
        INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS NOODOOSVS ODOSLIDE NOOLDCOPY
        NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1
        PERFORMTYPE"VSC2" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"VSC23" REMAINDER"2" RESEQ NORM
        RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO
        STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCOPY"8" VSC2"4" WARNING"3"
        NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB3
    ("COBOL370", r#"ADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"COBOL370" COBOL370"2" COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15" DBSPACE
        DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE" NOFASTINIT
        FDCLEAR FLAG"COBOL370" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" HOSTCONTZERO
        HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80"
        MAPNAME NOMF NOMFCOMMENT NOMS NOODOOSVS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE
        NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1 PERFORMTYPE"COBOL370" NOPROGIDCOMMENT NOPROTECTLINKAGE
        QUAL QUALPROC QUOTE RDW RECMODE"COBOL370" REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSEG NOSEQCHK
        SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1"
        SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE
        NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB3
    ("COBOL371", r#"ADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"COBOL370" COBOL370"1" COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15" DBSPACE
        DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE" NOFASTINIT
        FDCLEAR FLAG"COBOL370" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" HOSTCONTZERO
        HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80"
        MAPNAME NOMF NOMFCOMMENT NOMS NOODOOSVS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE
        NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1 PERFORMTYPE"COBOL370" NOPROGIDCOMMENT NOPROTECTLINKAGE
        QUAL QUALPROC QUOTE RDW RECMODE"COBOL370" REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSEG NOSEQCHK
        SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1"
        SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE
        NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB3
    ("COBOL372", r#"ADV ALIGN"8 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"COBOL370" COBOL370"2" COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15" DBSPACE
        DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE" NOFASTINIT
        FDCLEAR FLAG"COBOL370" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" HOSTCONTZERO
        HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS IBMCOMP INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80"
        MAPNAME NOMF NOMFCOMMENT NOMS NOODOOSVS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE
        NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1 PERFORMTYPE"COBOL370" NOPROGIDCOMMENT NOPROTECTLINKAGE
        QUAL QUALPROC QUOTE RDW RECMODE"COBOL370" REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSEG NOSEQCHK
        SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1"
        SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8" WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE
        NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB5
    ("ENTCOBOL", r#"ADV ALIGN"4 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"ENTCOBOL" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"ENTCOBOL" COBFSTATCONV NOCOBOL370
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINDATA"XML" DPCINSUBSCRIPT NODYNAM ECHO ENTCOBOL
        ERRLIST"VERBOSE" NOFASTINIT FDCLEAR FLAG"ENTCOBOL" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FORM"60" FPROUNDING"ENTCOBOL" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE NOIBMMS
        IBMCOMP INDD"SYSIN 80 R" INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NOMF NOMFCOMMENT NOMS NOMVS
        NSYMBOL"NATIONAL" ODOSLIDE NOODOOSVS NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS
        OUTDD"SYSOUT 121 R" NOPANVALET NOPC1 PERFORMTYPE"ENTCOBOL" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC
        RDW RECMODE"ENTCOBOL" REMAINDER"2" RESEQ NORM RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD"
        SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1" SYSPUNCH"80"
        NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8" NOVSC2 WARNING"3" NOXOPEN NOXREF ZEROLENGTHFALSE NOZEROSEQ ZWB"#),
    // HRCDRHCDIRB8
    ("MVS", r#"ADV ALIGN"4 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"COBOL370" NOCOBOL370 COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT NODYNAM ECHO NOENTCOBOL ERRLIST"VERBOSE"
        NOFASTINIT FDCLEAR FLAG"MVS" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" FORM"60"
        FPROUNDING"VSC2" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS INDD"SYSIN 80 R"
        INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME MVS NOMF NOMFCOMMENT NOMS NOODOOSVS ODOSLIDE NOOLDCOPY
        NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOS390 NOOSVS OUTDD"SYSOUT 121 R" NOPANVALET NOPC1
        PERFORMTYPE"MVS" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"COBOL370" REMAINDER"2" RESEQ
        NORM RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL" NOSTICKYPERFORM
        SOURCEFORMAT"FIXED" NOSPZERO STICKYLINKAGE"1" SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8"
        TRUNCCOPY"8" WARNING"3" NOXOPEN NOXREF NOZEROSEQ ZEROLENGTHFALSE ZWB"#),
    // HRCDRHCDIRB9
    ("OS390", r#"ADV ALIGN"4 OPT" ALPHASTART"1" ALTER ANS85 APOST AREACHECK ARITHMETIC"OS390" ASSIGN"EXTERNAL" NOBOUND
        BYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"OS390" NOCOBOL370 COBFSTATCONV
        COPYEXT"CPY,CBL" COPYLBR COPYLIST COPYLISTCOMMENT"7" CURRENTDATE"MMDDYY" DBCHECK DBCS"3" DBCSSOSI"14""15"
        DBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG NODOSVS DPCINSUBSCRIPT ECHO NOENTCOBOL ERRLIST"VERBOSE" NOFASTINIT
        FDCLEAR FLAG"OS390" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" FORM"60"
        FPROUNDING"OS390" HOSTCONTZERO HOSTFD HOSTNUMCOMPARE HOSTNUMMOVE IBMCOMP NOIBMMS INDD"SYSIN 80 R"
        INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" MAPNAME NODYNAM NOMF NOMFCOMMENT NOMS NOMVS NOODOOSVS NOOLDCOPY
        NOOLDINDEX NOOLDNEXTSENTENCE NOOPTIONALFILE NOOSVS ODOSLIDE OUTDD"SYSOUT 121 R" OS390 NOPANVALET NOPC1
        PERFORMTYPE"OS390" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC RDW RECMODE"OS390" REMAINDER"2" RESEQ NORM
        RTNCODESIZE"2" NOSAA NOSEG NOSEQCHK SEQUENTIAL"RECORD" SETTINGS"COL" SOURCEFORMAT"FIXED" NOSPZERO
        STICKYLINKAGE"1" NOSTICKYPERFORM SYMBSTART"1" SYSPUNCH"80" NOTRACE NOTRUNC TRUNCCALLNAME"8" TRUNCCOPY"8"
        NOVSC2 WARNING"3" NOXOPEN NOXREF NOZEROSEQ ZEROLENGTHFALSE ZWB"#),
    // HRCDRHCDIRB1
    ("BS2000", r#"ALIGN"8 OPT" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" ASSIGN"EXTERNAL" BS2000 CALLFH CALLSORT"EXTSM"
        CANCELLBR CHARSET"EBCDIC" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR CURRENTDATE"MMDDYY" NODBCHECK
        NODBCS NODBCSSOSI NODBSPACE DEEDIT"2" DEFAULTBYTE"00" NODG DPCINSUBSCRIPT DYNAM ECHO NOENTCOBOL NOFASTINIT
        NOFDCLEAR FLAG"BS2000" FLAGAS"S" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS INFORETURN"0" IOCONV ISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT
        NOMS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOPTIONALFILE NOPC1 PERFORMTYPE"MF"
        NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM
        RTNCODETYPE"COMP5" RTNCODESIZE"4" NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM
        SWITCHTYPE"3" SYMBSTART"1" TRUNC NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    // Visual COBOL and Enterprise Developer have no page of them; DIALECT"SAA1" and "SAA2" set these in cyadir of
    // Server Express 1.0, 2.0 and 2.2 SP1, the same in all three.
    ("SAA1", r#"NOANS85 AREACHECK NOCOBOLDIR COMS85 COPYLBR NODATE DBCS"2" DEFAULTBYTE"0" FLAG"SAA" FLAGCD"W"
        FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" IBMCOMP NOMF NOMFCOMMENT NESTCALL ODOOSVS ODOSLIDE NOOPTIONALFILE
        RTNCODESIZE"2" SAA"1" NOSEG WARNING"3" ZEROLENGTHFALSE"#),
    ("SAA2", r#"AREACHECK NOCOBOLDIR COMS85 COPYLBR NODATE DBCS"2" DEFAULTBYTE"0" FLAG"SAA" FLAGCD"W"
        FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" IBMCOMP NOMF NOMFCOMMENT NESTCALL ODOOSVS ODOSLIDE NOOPTIONALFILE
        RTNCODESIZE"2" SAA"2" NOSEG WARNING"3" ZEROLENGTHFALSE"#),
    // GUID-FFB75D4D of Enterprise Developer and Visual COBOL 3.0 to 11.0, byc1742952256386 of 12.0: 27 directives. That of
    // 2.3 Update 1 and 2 is in MF_DIALECT_CHANGES; before 2.3 Update 1 there is no DIALECT"RM" (directives/MF.toml).
    // Its comments name what it does beyond this list: an internal flag for any item in GIVING or RETURNING of CALL (done
    // by the convention 1024 of the list, T0595: sjz1742952238557 ties it to that; with another convention an item which is
    // no number stays refused), LOCK MODE IS AUTOMATIC for every file, only a subset of the flags of IBMCOMP (done by `Settings::take`: RM_WORD_STORAGE,
    // T0596), and RM"ANSI" without the directives which RM"ANSI" sets when given directly (HRCDRHCDIR5R; done by
    // `Settings::take`, which takes it as only itself here), and LOCK MODE by `rm` in cobaltite-ir. What else the dialect
    // changes (sjz1742952238557) is not all done, so cobaltite-ir refuses to run a program with it
    // (`Settings::why_not_run`); its settings are for what reads the program.
    ("RM", r#"ALIGN"4 FIXED" ASSIGNPRINTER"" COMP"UNPACKED" COMP1"BINARY" COMP2"DECIMAL" COMP5"1" COMP6"3" COPYSEARCH"RM"
        COPYEXT",cbl,CBL" DEFAULTCALLS"1024" DISPLAY"CRT" NOFASTINIT FILETYPE"21" FILESHARE IBMCOMP IDXFORMAT"21" NOOLDINDEX
        NOOPTIONALFILE PARAMCOUNTCHECK PERFORMTYPE"RM" RECMODE"RMCOBOL" RETRYLOCK RM"ANSI" SEQUENTIAL"RECORD" SIGN"TRAILING"
        SIGN"EBCDIC" NOTRUNC"#),
];

/// [MF] The books whose pages of the dialects (HRCDRHCDIRB0 to BC, GUID-890698BF for DOSVS) differ from those of 11.0
/// in [`MF_DIALECTS`], by the Japanese Enterprise Developer editions on amc.rocketsoftware.co.jp (T0401): 2.1 and 2.2
/// (level 16), 2.2 Update 1 (17), 2.2 Update 2 and 2.3, 2.3 Update 1 and 2.3 Update 2 (18), 3.0 and 4.0 (19), and 5.0
/// (20). Those of 6.0 to 10.0 are those of 11.0, item for item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum DialectBook {
    Ed21To22,
    Ed22U1,
    Ed22U2To23,
    Ed23U1To23U2,
    Ed30,
    Ed40,
    Ed50,
}

/// [MF] The books of what DIALECT"MF" and DIALECT"ANS85" set before level 16 (T0420; docs/evidence/micro-focus.md). Two
/// kinds of book give the lists: the User's Guide (`cyadir`), in one table, and from Server Express 4.0 on the online help,
/// a page for each dialect (`rhcdirb7`, `rhcdirb0`, as HRCDRHCDIRB7 and B0 later).
/// - `Se20`: cyadir of Server Express 2.0 (level 11).
/// - `Se22`: cyadir of Server Express 2.0.11 SP1 and 2.2 SP1 (level 11), the same lists. The cyadir of 4.0 SP2, 5.0 and
///   5.1 (Japanese, amc.rocketsoftware.co.jp) repeats them, but is not followed: its MF page there still ends at level 11,
///   with the default MF"10", while the online help of the same products has level 12 and the default MF"12" (rhcdir4e).
/// - `Se40To50`: the online help of Server Express 4.0, 4.0 SP2 and 5.0 (amc `SE40`, `SE40SP2`, `SE50`) and of Net
///   Express 5.0 (supportline `nx50`, Wayback Machine, 2006), the same lists: those of `Se51` with NOAMODE, and without
///   COMP5-BYTE-ORDER"NATIVE" (MF) and DPC-IN-SUBSCRIPT (ANS85).
/// - `Se51`: the online help of Server Express 5.1 (amc `SE51`), Server Express 5.1 WrapPack 2 and Net Express 5.1
///   WrapPack 1 (docs.rocketsoftware.com) and REUZE Developer 6.0d (2009), the same lists, word for word those of
///   Enterprise Developer 2.1 (HRCDRHCDIRB0, B7; [`DialectBook::Ed21To22`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OldDialectBook {
    Se20,
    Se22,
    Se40To50,
    Se51,
}

/// [MF] DIALECT"MF" and DIALECT"ANS85" of the books before level 16 ([`OldDialectBook`]), as after `$SET`, in the order of
/// their pages, the names without hyphens; NOCOBSTATCONV of the online help is NOCOBFSTATCONV (HRCDRHCDIR1W). The lists of
/// cyadir keep what is no directive: NOAPOST (the page of APOST there has no NO form) and NODBCSOSSI.
pub(crate) const MF_OLD_DIALECTS: &[(OldDialectBook, &str, &str)] = {
    use OldDialectBook::*;
    &[
        // cyadir of Server Express 2.0, DIALECT
        (Se20, "MF", r#"ANS85 NOAMODE NOAPOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND NOBYTEMODEMOVE CHARSET"ASCII"
            CHECKDIV"ANSI" NOCOBFSTATCONV NOCOBOL370 NOCOMP NOCOMS85 NOCOPYLBR DBCHECK DBCS"3" NODBCSSOSI DBSPACE
            DEFAULTBYTE"32" NODG NODOSVS DYNAM NOFDCLEAR NOFLAG NOFLAGAS NOFLAGCD NOFLAGSTD NOFOLDCALLNAME NOFOLDCOPYNAME
            NOFPROUNDING NOHOSTNUMCOMPARE NOIBMCOMP NOINDD NOMAPNAME MF"11" MFCOMMENT NOMS NATIVE"ASCII" NONESTCALL
            NOODOOSVS NOODOSLIDE OPTIONALFILE NOOSVS NOOUTDD PERFORMTYPE"MF" QUOTE NORDW RECMODE"F" REPORTLINE"256" RESEQ
            NORM RTNCODESIZE"4" NOSAA SEG SIGN"ASCII" NOSTICKYLINKAGE NOSTICKYPERFORM TERMPAGE NOTRACE TRUNC"ANSI"
            NOTRUNCCOPY NOVSC2 WARNING"1" NOXOPEN NOZEROLENGTHFALSE NOZWB"#),
        (Se20, "ANS85", r#"ALIGN"8" ALPHASTART"1" ALTER NOAMODE ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
            CHARSET"ASCII" CHECKDIV"ANSI" COMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS
            NODBCSOSSI NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DYNAM ECHO NOEXTINDEX NOFDCLEAR NOFLAG NOFLAGAS FLAGCD"w"
            NOFLAGMIG FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE
            NOIBMMS INFORETURN"U" INTLEVEL"2" IOCONV NOISO2000 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NESTCALL
            NOODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1
            PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ
            NORM NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI"
            NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        // cyadir of Server Express 2.0.11 SP1 and 2.2 SP1, DIALECT
        (Se22, "MF", r#"ANS85 NOAPOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND NOBYTEMODEMOVE CHARSET"ASCII" CHECKDIV"ANSI"
            NOCOBFSTATCONV NOCOBOL370 NOCOMP NOCOMS85 NOCOPYLBR DBCHECK DBCS"3" NODBCSSOSI DBSPACE DEFAULTBYTE"32" NODG
            NODOSVS DYNAM NOFDCLEAR NOFLAG NOFLAGAS NOFLAGCD NOFLAGSTD NOFOLDCALLNAME NOFOLDCOPYNAME NOFPROUNDING
            NOHOSTNUMCOMPARE NOIBMCOMP NOINDD NOMAPNAME MF"11" MFCOMMENT NOMS NATIVE"ASCII" NONESTCALL NOODOOSVS
            NOODOSLIDE OPTIONALFILE NOOSVS NOOUTDD PERFORMTYPE"MF" QUOTE NORDW RECMODE"F" REPORTLINE"256" RESEQ NORM
            RTNCODESIZE"4" NOSAA SEG SIGN"ASCII" NOSTICKYLINKAGE NOSTICKYPERFORM TERMPAGE NOTRACE TRUNC"ANSI" NOTRUNCCOPY
            NOVSC2 WARNING"1" NOXOPEN NOZEROLENGTHFALSE NOZWB"#),
        (Se22, "ANS85", r#"ALIGN"8" ALPHASTART"1" ALTER ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII"
            CHECKDIV"ANSI" COMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS NODBCSOSSI NODBSPACE
            DEEDIT"2" DEFAULTBYTE"32" NODG DYNAM ECHO NOEXTINDEX NOFDCLEAR NOFLAG NOFLAGAS FLAGCD"w" NOFLAGMIG
            FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS
            INFORETURN"U" INTLEVEL"2" IOCONV NOISO2000 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NOODOSLIDE NOOLDCOPY
            NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT
            NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM NOSEQCHK SOURCEFORMAT"FIXED"
            NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI" NOTRUNCCOPY WARNING"3" NOXOPEN
            ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        // rhcdirb7 and rhcdirb0 of Server Express 4.0 SP2 (the same in 4.0, 5.0, and Net Express 5.0)
        (Se40To50, "MF", r#"NOADV ALIGN"8" ALPHASTART"1" ALTER NOAMODE ANS85 APOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND
            NOBYTEMODEMOVE CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOBOL370 NOCOBFSTATCONV
            NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR COPYLIST CURRENTDATE"MMDDYY" DATE DBCHECK DBCS"3" NODBCSSOSI DBSPACE
            DEEDIT"2" DEFAULTBYTE"32" NODG NODOSVS DYNAM ECHO NOENTCOBOL NOEXTINDEX NOFDCLEAR NOFLAG NOFLAGAS NOFLAGCD
            NOFLAGMIG NOFLAGSTD NOFOLDCALLNAME NOFOLDCOPYNAME FORM"60" NOFPROUNDING NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS
            NOIBMCOMP NOINDD INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" NOMAPNAME MF MFCOMMENT NOMS NOODOOSVS NOODOSLIDE
            NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB OPTIONALFILE NOOS390 NOOSVS NOOUTDD
            NOPANVALET NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F"
            REMAINDER"1" REPORTLINE"256" RESEQ NORM RTNCODESIZE"4" NOSAA NOSEQCHK SEQUENTIAL"RECORD" SETTINGS
            SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" NOTRACE TRUNC"ANSI" NOTRUNCCOPY
            NOVSC2 WARNING"1" NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        (Se40To50, "ANS85", r#"NOADV ALIGN"8" ALPHASTART"1" ALTER NOAMODE ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
            CHARSET"ASCII" CHECKDIV"ANSI" COMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYY" NODBCHECK NODBCS NODBCSSOSI
            NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DYNAM ECHO NOENTCOBOL NOEXTINDEX NOFDCLEAR NOFLAG NOFLAGAS FLAGCD"W"
            NOFLAGMIG FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE
            NOIBMMS INFORETURN"U" INTLEVEL"2" IOCONV NOISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS NOODOSLIDE
            NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1 PERFORMTYPE"MF"
            NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM NOSEQCHK
            SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI" NOTRUNCCOPY WARNING"3"
            NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        // rhcdirb7 and rhcdirb0 of Server Express 5.1 (the same in 5.1 WrapPack 2, Net Express 5.1 WrapPack 1 and REUZE
        // Developer 6.0d)
        (Se51, "MF", r#"NOADV ALIGN"8" ALPHASTART"1" ALTER ANS85 APOST NOAREACHECK ARITHMETIC"MF" ASSIGN"DYNAMIC" BOUND NOBYTEMODEMOVE
            CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOBOL370 NOCOBFSTATCONV
            COMP5BYTEORDER"NATIVE" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR COPYLIST CURRENTDATE"MMDDYY" DATE DBCHECK DBCS"3"
            NODBCSSOSI DBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG NODOSVS DYNAM ECHO NOENTCOBOL NOEXTINDEX NOFDCLEAR NOFLAG
            NOFLAGAS NOFLAGCD NOFLAGMIG NOFLAGSTD NOFOLDCALLNAME NOFOLDCOPYNAME FORM"60" NOFPROUNDING NOHOSTNUMCOMPARE
            NOHOSTNUMMOVE NOIBMMS NOIBMCOMP NOINDD INFORETURN"0" NOLIBRARIAN LISTWIDTH"80" NOMAPNAME MF MFCOMMENT NOMS
            NOODOOSVS NOODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB OPTIONALFILE NOOS390
            NOOSVS NOOUTDD NOPANVALET NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW
            RECMODE"F" REMAINDER"1" REPORTLINE"256" RESEQ NORM RTNCODESIZE"4" NOSAA NOSEQCHK SEQUENTIAL"RECORD" SETTINGS
            SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" NOTRACE TRUNC"ANSI" NOTRUNCCOPY
            NOVSC2 WARNING"1" NOXOPEN NOXREF NOZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
        (Se51, "ANS85", r#"NOADV ALIGN"8" ALPHASTART"1" ALTER ANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
            CHARSET"ASCII" CHECKDIV"ANSI" COMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYY" NODBCHECK NODBCS NODBCSSOSI
            NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DPCINSUBSCRIPT DYNAM ECHO NOENTCOBOL NOEXTINDEX NOFDCLEAR NOFLAG
            NOFLAGAS FLAGCD"W" NOFLAGMIG FLAGSTD"H C2 D2 S2 R O" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
            NOHOSTNUMMOVE NOIBMMS INFORETURN"U" INTLEVEL"2" IOCONV NOISO2002 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS
            NOODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1
            PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ
            NORM NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1" TRUNC"ANSI"
            NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    ]
};

/// [MF] What the other dialects set in cyadir of Server Express 2.0.11 SP1 and 2.2 SP1 (level 11), as after `$SET`, in the order of
/// its table, the names without hyphens. That of Server Express 2.0 has NOAMODE and NESTCALL too, in some of them. The settings refuse these
/// dialects before level 16 (see [`old_dialect_list`]); [`micro_focus_dialect_at`] gives them to the grammars. Slips of the table:
/// - NOFLAGAS"S" is kept as it is written, a NO form;
/// - NOANSI85 of VSC21 and VSC22 is NOANS85;
/// - DOSVS has OSVS after DOSVS, which would end it, as the pages from level 12 on have NOOSVS (rhcdirb4): it is left out.
///
/// SAA1 and SAA2, which only this table has, are in [`MF_DIALECTS`].
pub(crate) const CYADIR_DIALECTS: &[(&str, &str)] = &[
    ("BS2000", r#"ALIGN"8" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" ASSIGN"EXTERNAL" BS2000 CALLFH
        CALLSORT"EXTSM" CANCELLBR CHARSET"EBCDIC" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR
        CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS NODBCSOSSI NODBSPACE DEEDIT"2" DEFAULTBYTE"0" NODG DYNAM ECHO
        NOEXTINDEX NOFDCLEAR FLAG"BS2000" FLAGAS"S" FLAGCD"w" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS INFORETURN"U" INTLEVEL"4" IOCONV ISO2000
        NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE
        NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL
        QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM RTNCODESIZE"4" NOSEQCHK SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SWITCHTYPE"3" SYMBSTART"1" TRUNC NOTRUNCCOPY WARNING"3" NOXOPEN
        ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    ("BS2000-OFFLOAD", r#"ALIGN"8" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" ASSIGN"EXTERNAL" BS2000OFFLOAD
        CALLFH CALLSORT"EXTSM" CANCELLBR CHARSET"ASCII" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," NOCOPYLBR
        CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS NODBCSOSSI NODBSPACE DEEDIT"2" DEFAULTBYTE"0" NODG DYNAM ECHO
        NOEXTINDEX NOFDCLEAR FLAG"BS2000" FLAGAS"S" FLAGCD"w" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE NOHOSTNUMMOVE NOIBMMS INFORETURN"U" INTLEVEL"4" IOCONV ISO2000
        NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT NOMS ODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE
        NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1 PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL
        QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1" NORESEQ NORM RTNCODESIZE"4" NOSEQCHK SOURCEFORMAT"FIXED"
        NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SWITCHTYPE"2" SYMBSTART"1" TRUNC NOTRUNCCOPY WARNING"3" NOXOPEN
        ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    ("ISO2000", r#"ALIGN"8" ALPHASTART"1" ALTER NOANS85 ARITHMETIC"MF" NOBS2000 CALLFH CALLSORT"EXTSM" CANCELLBR
        CHARSET"ASCII" CHECKDIV"ANSI" NOCOMS85 COPYEXT"cbl,CPY," COPYLBR CURRENTDATE"MMDDYYYY" NODBCHECK NODBCS
        NODBCSOSSI NODBSPACE DEEDIT"2" DEFAULTBYTE"32" NODG DYNAM ECHO NOEXTINDEX NOFDCLEAR FLAG"ISO2000"
        NOFLAGAS FLAGCD"w" NOFLAGMIG NOFLAGSTD FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER" NOHOSTNUMCOMPARE
        NOHOSTNUMMOVE NOIBMMS INFORETURN"U" INTLEVEL"4" IOCONV ISO2000 NOLIBRARIAN NOMAPNAME NOMF NOMFCOMMENT
        NOMS NOODOSLIDE NOOLDCOPY NOOLDINDEX NOOLDNEXTSENTENCE NOOLDREADINTO NOOLDSTRSUB NOOPTIONALFILE NOPC1
        PERFORMTYPE"MF" NOPROGIDCOMMENT NOPROTECTLINKAGE QUAL QUALPROC QUOTE NORDW RECMODE"F" REMAINDER"1"
        NORESEQ NORM NOSEQCHK SOURCEFORMAT"FIXED" NOSPZERO NOSTICKYLINKAGE NOSTICKYPERFORM SYMBSTART"1"
        TRUNC"ANSI" NOTRUNCCOPY WARNING"3" NOXOPEN ZEROLENGTHFALSE NOZEROSEQ NOZWB"#),
    ("VSC24", r#"APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"VSC2" COBFSTATCONV NOCOBOLDIR COMS85 COPYEXT"CPY,CBL" COPYLBR DBCS"2" DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"VSC2" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"VSC2" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"VSC2" NOQUOTE RECMODE"VSC2" RTNCODESIZE"2"
        NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" NOTRUNC TRUNCCOPY"8" VSC2"4" WARNING"3" ZEROLENGTHFALSE ZWB"#),
    ("VSC23", r#"APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"VSC2" COBFSTATCONV NOCOBOLDIR COMS85 COPYEXT"CPY,CBL" COPYLBR DBCS"2" DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"VSC2" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"VSC2" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"VSC2" NOQUOTE RECMODE"VSC2" RTNCODESIZE"2"
        NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" NOTRUNC TRUNCCOPY"8" VSC2"3" WARNING"3" ZEROLENGTHFALSE ZWB"#),
    ("VSC22", r#"NOANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"VSC2" COBFSTATCONV NOCOBOLDIR COMP COMS85 COPYEXT"CPY,CBL" COPYLBR DBCS"2" DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"VSC2" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"VSC2" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"VSC2" NOQUOTE RECMODE"OSVS" RTNCODESIZE"2"
        NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" STICKYPERFORM NOTERMPAGE NOTRUNC TRUNCCOPY"8" VSC2"2" WARNING"3"
        ZEROLENGTHFALSE ZWB"#),
    ("VSC21", r#"NOANS85 APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"VSC2" COBFSTATCONV NOCOBOLDIR COMP COMS85 COPYEXT"CPY,CBL" COPYLBR DBCS"2" DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"VSC2" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"VSC2" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"VSC2" NOQUOTE RECMODE"OSVS" RTNCODESIZE"2"
        NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" STICKYPERFORM NOTERMPAGE NOTRUNC TRUNCCOPY"8" VSC2"1" WARNING"3"
        ZEROLENGTHFALSE ZWB"#),
    ("OSVS", r#"NOANS85 APOST AREACHECK ARITHMETIC"OSVS" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"OSVS" COBFSTATCONV NOCOBOLDIR COPYEXT"CPY,CBL" COPYLBR NODBCHECK NODBCS NODBSPACE
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"OSVS" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER" FOLDCOPYNAME"UPPER"
        FPROUNDING"OSVS" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF NOMFCOMMENT NATIVE"EBCDIC"
        ODOOSVS ODOSLIDE NOOPTIONALFILE OSVS OUTDD"SYSOUT 132 L A" PERFORMTYPE"OSVS" NOQUOTE RDW RECMODE"OSVS"
        REPORTLINE"132" RTNCODESIZE"2" SIGN"EBCDIC" STICKYLINKAGE"2" STICKYPERFORM TRACE NOTRUNC TRUNCCOPY"8"
        WARNING"3" ZWB"#),
    ("DOSVS", r#"NOANS85 APOST AREACHECK ARITHMETIC"OSVS" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"OSVS" COBFSTATCONV NOCOBOLDIR COPYEXT"CPY,CBL" COPYLBR NODBCHECK NODBCS NODBSPACE
        DEFAULTBYTE"0" DOSVS NODYNAM FDCLEAR FLAG"DOSVS" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FPROUNDING"OSVS" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF
        NOMFCOMMENT NATIVE"EBCDIC" ODOOSVS ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"OSVS"
        NOQUOTE RDW RECMODE"OSVS" REPORTLINE"132" RTNCODESIZE"2" SIGN"EBCDIC" STICKYLINKAGE"2" STICKYPERFORM
        TRACE NOTRUNC TRUNCCOPY"8" WARNING"3" ZWB"#),
    ("COBOL370", r#"APOST AREACHECK ARITHMETIC"VSC2" ASSIGN"EXTERNAL" NOBOUND BYTEMODEMOVE CHARSET"EBCDIC"
        CHECKDIV"COBOL370" COBFSTATCONV COBOL370"2" NOCOBOLDIR COMS85 COPYEXT"CPY,CBL" COPYLBR DBCSSOSI"14""15"
        DEFAULTBYTE"0" NODYNAM FDCLEAR FLAG"COBOL370" NOFLAGAS"S" FLAGCD"W" FOLDCALLNAME"UPPER"
        FOLDCOPYNAME"UPPER" FPROUNDING"COB370" HOSTNUMCOMPARE"1" IBMCOMP INDD"SYSIN 80 L A" MAPNAME NOMF
        NOMFCOMMENT NATIVE"EBCDIC" ODOSLIDE NOOPTIONALFILE OUTDD"SYSOUT 132 L A" PERFORMTYPE"COB370" NOQUOTE
        RTNCODESIZE"2" NOSEG SIGN"EBCDIC" STICKYLINKAGE"2" NOTRUNC TRUNCCOPY"8" WARNING"3" ZEROLENGTHFALSE ZWB"#),
];

/// [MF] Why MF"11" is refused with Net Express 3.0 and 3.1.
pub(crate) const MF_11_WITHOUT_BOOK_NE_3: &str = "as it needs EARLY-RELEASE in the books of the other products of level 11 (cyadir of Server Express 1.0 to 2.2 SP1), and no book of the directives of Net Express 3.0 or 3.1 was found which would tell whether it does here";

/// [MF] Why DIALECT"MF" and DIALECT"ANS85" are refused with Net Express 3.0 and 3.1 (level 11).
pub(crate) const DIALECT_WITHOUT_BOOK_NE_3: &str = "as no book of the directives of Net Express 3.0 or 3.1 was found: none in reference/micro-focus, none among the 20 books of Net Express 3.0 J and the 16 of 4.0 J listed by support/manuals.asp of amc, and none by the searches with a browser of T0435 (Yahoo! JAPAN in English, Japanese and Chinese, the Wayback Machine, archive.org, docs.rocketsoftware.com); and the books of level 11 (cyadir of Server Express 2.0 and 2.2 SP1) differ in what it sets";

/// [MF] The book of what DIALECT"MF" and DIALECT"ANS85" set before level 16 ([`OldDialectBook`]): `Ok(None)` from level
/// 16 on, `Err` with why they are refused where no page gives their lists. A level alone stands for its latest product
/// (`MF:LEVEL-11` for Server Express 2.2, `MF:LEVEL-12` for Net Express and Server Express 5.1). Levels 13 to 15 take `Se51`: no book
/// of a product of theirs names its level, but the lists of level 12 (5.1) and of level 16 (HRCDRHCDIRB0, B7 of 2.1) are
/// the same, and so are those of REUZE Developer 6.0d (2009), whose table of reserved words goes up to MF14. Net Express
/// 4.0 and Server Express 4.0 SP1, of which no list is here, take those of Server Express 4.0 and 5.0 and Net Express 5.0,
/// which are the same.
pub(crate) fn old_dialect_book(rules: &Rules) -> Result<Option<OldDialectBook>, &'static str> {
    use OldDialectBook::*;
    let Some(level) = level_of_micro_focus(rules) else { return Ok(None) };
    let version = rules.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")).unwrap_or_default().to_ascii_uppercase();
    Ok(Some(match (level, version.as_str()) {
        (16.., _) => return Ok(None),
        (13..=15, _) => Se51,
        (12, "NE-4.0" | "SX-4.0-SP1" | "SX-4.0-SP2" | "NE-5.0" | "SX-5.0") => Se40To50,
        (12, _) => Se51,
        (11, "SX-2.0") => Se20,
        (11, "NE-3.0" | "NE-3.1") => return Err(DIALECT_WITHOUT_BOOK_NE_3),
        (11, _) => Se22,
        // Up to level 10 there is no DIALECT, whatever its value.
        _ => return Err(directive_files::micro_focus().missing_form("DIALECT", Some("MF"), release_of_micro_focus(rules)).expect("directives/MF.toml has why")),
    }))
}

/// [MF] What DIALECT"MF" or DIALECT"ANS85" (by its name in [`MF_DIALECTS`]) sets before level 16; `None` from level 16 on
/// and for the other dialects.
pub(crate) fn old_dialect_list(dialect: &str, rules: &Rules) -> Option<Result<&'static str, &'static str>> {
    if !matches!(dialect, "MF" | "ANS85") {
        return None;
    }
    match old_dialect_book(rules) {
        Ok(None) => None,
        Ok(Some(book)) => MF_OLD_DIALECTS.iter().find(|(b, d, _)| *b == book && *d == dialect).map(|(.., list)| Ok(*list)),
        Err(why) => Some(Err(why)),
    }
}

/// [MF] The book of the dialects for the product of the rules; `None` where those of 11.0 count: from level 21 on, for `MF`
/// alone, and before level 16, where DIALECT"MF" and "ANS85" follow [`MF_OLD_DIALECTS`] and the other dialects are refused for what they set. A level alone
/// stands for its latest product: `MF:LEVEL-16` for 2.2, `MF:LEVEL-18` for 2.3 Update 2, `MF:LEVEL-19` for 4.0.
pub(crate) fn dialect_book(rules: &Rules) -> Option<DialectBook> {
    use DialectBook::*;
    Some(match level_of_micro_focus(rules)? {
        16 => Ed21To22,
        17 => Ed22U1,
        18 if product_before(rules, "VC-2.3-U1") => Ed22U2To23,
        18 => Ed23U1To23U2,
        19 if product_before(rules, "VC-4.0") => Ed30,
        19 => Ed40,
        20 => Ed50,
        _ => return None,
    })
}

/// [MF] How the page of a dialect in an earlier book differs from that of 11.0 in [`MF_DIALECTS`]: the books, the dialects,
/// and the change, each item with `-` if only 11.0 has it and `+` if only the earlier page has it, the names without
/// hyphens. An added item takes the place of a removed one with the same name, else it comes at the end: the items which
/// come at the end (NOEXTINDEX, NOOLDSTRSUB, NOFLAGCD, FLAGCD"W", INTLEVEL, COMS85, COMP5-BYTE-ORDER, INDD, OUTDD, ...) set
/// nothing that another item of the list sets. Removing an item which the list of 11.0 here leaves out (FCDCAT) changes
/// nothing. Two slips of the pages are read as what they stand for: NONSYMBOL"NATIONAL" (ENTCOBOL, 2.2 Update 2 and 2.3) as
/// NSYMBOL"NATIONAL", which its page has from 2.3 Update 1 on, and COPYCOMMENT"7" (VSC23 and VSC24, 2.2 Update 2 to 2.3 Update
/// 2) as COPYLISTCOMMENT"7", which their page has from 3.0 on and the other mainframe dialects have in the same versions; no
/// directive has either name. DOSVS has no page in 2.1 and 2.2 (see [`DOSVS_WITHOUT_PAGE`]).
pub(crate) const MF_DIALECT_CHANGES: &[(&[DialectBook], &[&str], &str)] = {
    use DialectBook::*;
    const UP_TO_22U1: &[DialectBook] = &[Ed21To22, Ed22U1];
    const FROM_22U2_TO_23U2: &[DialectBook] = &[Ed22U2To23, Ed23U1To23U2];
    const ALL_2X: &[DialectBook] = &[Ed21To22, Ed22U1, Ed22U2To23, Ed23U1To23U2];
    // Of 2.1 to 2.2 Update 1 the mainframe dialects have INDD, OUTDD and STICKY-LINKAGE without a value, and lack what
    // 2.2 Update 2 added (COPYLISTCOMMENT, ERRLIST, HOSTCONTZERO, SEG, SYSPUNCH, TRUNCCALLNAME).
    const OLD_MAINFRAME: &str = r#"-COPYLISTCOMMENT"7" -ERRLIST"VERBOSE" -NOFASTINIT -FCDCAT -HOSTCONTZERO -HOSTFD -HOSTNUMCOMPARE
        -HOSTNUMMOVE -INDD"SYSIN 80 R" -OUTDD"SYSOUT 121 R" -STICKYLINKAGE"1" -SYSPUNCH"80" +NOEXTINDEX +FLAGCD"W"
        +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2" +INDD +OUTDD"#;
    &[
        // HRCDRHCDIRB7: no FASTINIT and no OPT before 3.0 (FASTINIT came with 3.0, GUID-4ADDAE29; OPT with 3.0, HRCDRHCDIR14).
        (UP_TO_22U1, &["MF"], r#"-ALIGN"8 OPT" -FASTINIT +ALIGN"8" +COMP5BYTEORDER"NATIVE" +NOEXTINDEX +NOFLAGCD +NOOLDSTRSUB"#),
        (FROM_22U2_TO_23U2, &["MF"], r#"-ALIGN"8 OPT" -FASTINIT +ALIGN"8" +NOEXTINDEX +NOFLAGCD +NOOLDSTRSUB"#),
        (&[Ed30, Ed40, Ed50], &["MF"], "+NOEXTINDEX +NOFLAGCD +NOOLDSTRSUB"),
        // HRCDRHCDIRB0: COMS85 up to 4.0, TRUNCCALLNAME"8" from 3.0.
        (ALL_2X, &["ANS85"], r#"-ALIGN"8 OPT" -NOFASTINIT -TRUNCCALLNAME"8" +ALIGN"8" +COMS85 +NOEXTINDEX +FLAGCD"W" +INTLEVEL"2" +NOOLDSTRSUB"#),
        (&[Ed30], &["ANS85"], r#"+COMS85 +NOEXTINDEX +INTLEVEL"2" +NOOLDSTRSUB"#),
        (&[Ed40], &["ANS85"], "+COMS85 +NOEXTINDEX +NOOLDSTRSUB"),
        (&[Ed50], &["ANS85"], "+NOEXTINDEX +NOOLDSTRSUB"),
        // HRCDRHCDIRB6
        (UP_TO_22U1, &["ISO2002"], r#"-ALIGN"8 OPT" -NOFASTINIT +ALIGN"8" +NOEXTINDEX +FLAGCD"W" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (FROM_22U2_TO_23U2, &["ISO2002"], r#"-ALIGN"8 OPT" -NOFASTINIT +ALIGN"8" +NOEXTINDEX +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed30], &["ISO2002"], r#"+NOEXTINDEX +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed40, Ed50], &["ISO2002"], "+NOEXTINDEX +NOOLDSTRSUB"),
        // HRCDRHCDIRB1, B2
        (ALL_2X, &["BS2000"], r#"-ALIGN"8 OPT" -NOFASTINIT -FCDCAT -INFORETURN"0" -RTNCODETYPE"COMP5" +ALIGN"8" +COMP5BYTEORDER"NATIVE"
            +NOEXTINDEX +FLAGCD"W" +INFORETURN"U" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (ALL_2X, &["BS2000-OFFLOAD"], r#"-ALIGN"8 OPT" -BS2000 -NOFASTINIT -FCDCAT -INFORETURN"0" -RTNCODETYPE"COMP5" +ALIGN"8"
            +BS2000OFFLOAD +COMP5BYTEORDER"NATIVE" +NOEXTINDEX +FLAGCD"W" +INFORETURN"U" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed30], &["BS2000"], r#"-INFORETURN"0" -RTNCODETYPE"COMP5" +NOEXTINDEX +INFORETURN"U" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed30], &["BS2000-OFFLOAD"], r#"-BS2000 -INFORETURN"0" -RTNCODETYPE"COMP5" +BS2000OFFLOAD +NOEXTINDEX +INFORETURN"U" +INTLEVEL"4" +NOOLDSTRSUB"#),
        (&[Ed40, Ed50], &["BS2000"], r#"-INFORETURN"0" +NOEXTINDEX +INFORETURN"U" +NOOLDSTRSUB"#),
        (&[Ed40, Ed50], &["BS2000-OFFLOAD"], r#"-BS2000 -INFORETURN"0" +BS2000OFFLOAD +NOEXTINDEX +INFORETURN"U" +NOOLDSTRSUB"#),
        // HRCDRHCDIRB3: RECMODE"COB370" and PERFORM-TYPE"COB370", their names before 2.3 Update 1 and 5.0 (HRCDRHCDIR5H, 53).
        (UP_TO_22U1, &["COBOL370", "COBOL371", "COBOL372"], OLD_MAINFRAME),
        (UP_TO_22U1, &["COBOL370", "COBOL371", "COBOL372"], r#"-ALIGN"8 OPT" -PERFORMTYPE"COBOL370" -RECMODE"COBOL370" -NOSEG -TRUNCCALLNAME"8"
            +ALIGN"8" +COMS85 +PERFORMTYPE"COB370" +RECMODE"COB370" +STICKYLINKAGE"#),
        (FROM_22U2_TO_23U2, &["COBOL370", "COBOL371", "COBOL372"], r#"-ALIGN"8 OPT" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE
            -PERFORMTYPE"COBOL370" -RECMODE"COBOL370" +ALIGN"8" +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2" +PERFORMTYPE"COB370"
            +RECMODE"COB370""#),
        // HRCDRHCDIRB5: TRUNCCALLNAME"8" and HOSTFD from 2.3 Update 1.
        (UP_TO_22U1, &["ENTCOBOL"], OLD_MAINFRAME),
        (UP_TO_22U1, &["ENTCOBOL"], r#"-ALIGN"4 OPT" -DPCINDATA"XML" -NSYMBOL"NATIONAL" -NOSEG -TRUNCCALLNAME"8" +ALIGN"4"
            +COMP5BYTEORDER"NATIVE" +COMS85 +STICKYLINKAGE"2""#),
        (&[Ed22U2To23], &["ENTCOBOL"], r#"-ALIGN"4 OPT" -DPCINDATA"XML" -NOFASTINIT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE
            -TRUNCCALLNAME"8" +ALIGN"4" +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed23U1To23U2], &["ENTCOBOL"], r#"-ALIGN"4 OPT" -DPCINDATA"XML" -NOFASTINIT -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"4" +COMS85
            +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed30, Ed40], &["ENTCOBOL"], r#"-DPCINDATA"XML" -HOSTNUMCOMPARE -HOSTNUMMOVE +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed50], &["ENTCOBOL"], r#"-DPCINDATA"XML" -HOSTNUMCOMPARE -HOSTNUMMOVE +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        // HRCDRHCDIRB8, B9
        (UP_TO_22U1, &["MVS"], OLD_MAINFRAME),
        (UP_TO_22U1, &["MVS"], r#"-ALIGN"4 OPT" -RECMODE"COBOL370" -NOSEG -TRUNCCALLNAME"8" +ALIGN"4" +COMS85 +RECMODE"COB370" +STICKYLINKAGE"2""#),
        (FROM_22U2_TO_23U2, &["MVS"], r#"-ALIGN"4 OPT" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE -RECMODE"COBOL370" +ALIGN"4"
            +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2" +RECMODE"COB370""#),
        (UP_TO_22U1, &["OS390"], OLD_MAINFRAME),
        (UP_TO_22U1, &["OS390"], r#"-ALIGN"4 OPT" -NOSEG -TRUNCCALLNAME"8" +ALIGN"4" +COMP5BYTEORDER"NATIVE" +COMS85 +STICKYLINKAGE"2""#),
        (FROM_22U2_TO_23U2, &["OS390"], r#"-ALIGN"4 OPT" -ERRLIST"VERBOSE" -NOFASTINIT -FCDCAT -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"4" +COMS85
            +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed30, Ed40], &["COBOL370", "COBOL371", "COBOL372", "MVS", "OS390", "VSC23", "VSC24"], r#"-HOSTNUMCOMPARE -HOSTNUMMOVE +COMS85 +NOEXTINDEX
            +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed50], &["COBOL370", "COBOL371", "COBOL372", "MVS", "OS390", "VSC23", "VSC24"], r#"-HOSTNUMCOMPARE -HOSTNUMMOVE +NOEXTINDEX
            +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        // HRCDRHCDIRBA, BB, BC
        (UP_TO_22U1, &["OSVS"], OLD_MAINFRAME),
        (UP_TO_22U1, &["OSVS"], r#"-ALIGN"8 OPT" -SEG -TRUNCCALLNAME"8" +ALIGN"8" +STICKYLINKAGE"#),
        (FROM_22U2_TO_23U2, &["OSVS"], r#"-ALIGN"8 OPT" -ERRLIST"VERBOSE" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"8"
            +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (UP_TO_22U1, &["VSC21", "VSC22"], OLD_MAINFRAME),
        (UP_TO_22U1, &["VSC21", "VSC22"], r#"-ALIGN"8 OPT" -NOSEG -TRUNCCALLNAME"8" +ALIGN"8" +STICKYLINKAGE"#),
        (FROM_22U2_TO_23U2, &["VSC21", "VSC22"], r#"-ALIGN"8 OPT" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE -OUTDD"SYSOUT 121 R"
            +ALIGN"8" +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (UP_TO_22U1, &["VSC23", "VSC24"], OLD_MAINFRAME),
        (UP_TO_22U1, &["VSC23", "VSC24"], r#"-ALIGN"8 OPT" -NOSEG +ALIGN"8" +COMS85 +STICKYLINKAGE"#),
        (FROM_22U2_TO_23U2, &["VSC23", "VSC24"], r#"-ALIGN"8 OPT" -NOFASTINIT -FCDCAT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE
            +ALIGN"8" +COMS85 +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed30, Ed40, Ed50], &["OSVS", "VSC21", "VSC22", "DOSVS"], r#"-HOSTNUMCOMPARE -HOSTNUMMOVE +NOEXTINDEX +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        // GUID-890698BF: HOSTFD from 2.3 Update 1.
        (&[Ed22U1, Ed22U2To23], &["DOSVS"], r#"-ALIGN"8 OPT" -NOFASTINIT -HOSTFD -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"8" +NOEXTINDEX
            +HOSTNUMCOMPARE"2" +HOSTNUMMOVE"2""#),
        (&[Ed23U1To23U2], &["DOSVS"], r#"-ALIGN"8 OPT" -NOFASTINIT -HOSTNUMCOMPARE -HOSTNUMMOVE +ALIGN"8" +NOEXTINDEX +HOSTNUMCOMPARE"2"
            +HOSTNUMMOVE"2""#),
        // GUID-FFB75D4D of 2.3 Update 1 and 2: 26 directives, ALIGN"4" for ALIGN"4 FIXED" and no NOFASTINIT (FASTINIT came
        // with 3.0, GUID-4ADDAE29). 3.0 to 5.0 have the list of 11.0 (4.0 on adds only "for native COBOL programs only").
        (&[Ed23U1To23U2], &["RM"], r#"-ALIGN"4 FIXED" -NOFASTINIT +ALIGN"4""#),
    ]
};

/// [MF] Why DIALECT"DOSVS" is refused in 2.1 and 2.2: the DIALECT page of their books (HRCDRHCDIR2P of Enterprise Developer
/// 2.1 and 2.2) links its list as HRCDRHCDIRB4, which answers 404 on amc.rocketsoftware.co.jp, and the page of DOSVS of
/// the later books (GUID-890698BF) is not there either (fetched 2026-12-25); 2.2 Update 1 has it.
pub(crate) const DOSVS_WITHOUT_PAGE: &str = "as the page of what it sets is not in the books of Enterprise Developer 2.1 and 2.2: their page of DIALECT (HRCDRHCDIR2P) links HRCDRHCDIRB4, which is not there, nor is GUID-890698BF, the page of DOSVS from 2.2 Update 1 on";

/// [MF] The name in [`MF_DIALECTS`] of COB370, COB371 or COB372, the names of the dialects of COBOL/370 on their page in 2.1 to
/// 2.3 Update 2 (HRCDRHCDIRB3); `None` for another dialect.
pub(crate) fn cob370_of_2x(dialect: &str) -> Option<&'static str> {
    ["COBOL370", "COBOL371", "COBOL372"].into_iter().find(|d| d.replacen("COBOL", "COB", 1).eq_ignore_ascii_case(dialect))
}

/// The name of a directive of a list without the hyphens, with its parameters as they are.
pub(crate) fn without_hyphens(item: &str) -> String {
    match item.find(['"', '(']) {
        Some(at) => item[..at].replace('-', "") + &item[at..],
        None => item.replace('-', ""),
    }
}

/// [MF] The changes of [`MF_DIALECT_CHANGES`] for a dialect, by its name in [`MF_DIALECTS`], in a book, in their order:
/// whether each item is added (`+`) or removed (`-`), and the item. The items are separated by blanks outside quotation
/// marks.
pub(crate) fn dialect_changes(book: DialectBook, dialect: &str) -> Vec<(bool, String)> {
    let mut out = Vec::new();
    for (_, _, change) in MF_DIALECT_CHANGES.iter().filter(|(books, dialects, _)| books.contains(&book) && dialects.contains(&dialect)) {
        let (mut item, mut quoted) = (String::new(), false);
        for c in change.chars().chain([' ']) {
            match c {
                '"' => {
                    quoted = !quoted;
                    item.push(c);
                }
                c if c.is_whitespace() && !quoted => {
                    if let Some(rest) = item.strip_prefix(['-', '+']) {
                        out.push((item.starts_with('+'), rest.to_string()));
                    }
                    item.clear();
                }
                c => item.push(c),
            }
        }
    }
    out
}

/// [MF] What DIALECT sets for this dialect in the book of the product of the rules: the list of 11.0 ([`MF_DIALECTS`])
/// with the changes of [`MF_DIALECT_CHANGES`]. `None` for a dialect not known.
pub(crate) fn micro_focus_dialect_of(dialect: &str, rules: &Rules) -> Option<&'static str> {
    let all = micro_focus_dialect(dialect)?;
    let Some(book) = dialect_book(rules) else { return Some(all) };
    let name = micro_focus_dialect_name(dialect);
    static MADE: std::sync::OnceLock<std::sync::Mutex<Vec<(DialectBook, &'static str, &'static str)>>> = std::sync::OnceLock::new();
    let mut made = MADE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some((.., list)) = made.iter().find(|(b, d, _)| *b == book && *d == name) {
        return Some(list);
    }
    let mut items: Vec<String> = settings(all).expect("the lists of DIALECT are directives").into_iter().map(|s| without_hyphens(&s.text)).collect();
    let (removed, added): (Vec<_>, Vec<_>) = dialect_changes(book, name).into_iter().partition(|(is_added, _)| !is_added);
    let name_of = |item: &str| item.split(['"', '(']).next().unwrap_or_default().to_string();
    let mut gaps = Vec::new();
    for (_, gone) in removed {
        if let Some(at) = items.iter().position(|i| *i == gone) {
            items[at].clear();
            gaps.push((name_of(&gone), at));
        }
    }
    for (_, new) in added {
        match gaps.iter().position(|(n, _)| *n == name_of(&new)) {
            Some(g) => items[gaps.remove(g).1] = new,
            None => items.push(new),
        }
    }
    items.retain(|i| !i.is_empty());
    let list: &'static str = Box::leak(items.join(" ").into_boxed_str());
    made.push((book, name, list));
    Some(list)
}

/// [MF] What IBMCOMP is in the list of DIALECT"RM": "only the subset of flags that cause word-storage mode for binary items
/// in the same manner as RM/COBOL are set" (GUID-FFB75D4D, byc1742952256386). The page names no flags; sjz1742952238557
/// (GUID-DE0AF376) tells the result, and with DIALECT"RM" all data types behave as in RM/COBOL (ldo1742952238637), version
/// 12 (HRLHLHDRMF01):
/// - Words of 2, 4, 8 and 16 bytes for 1 to 4, 5 to 9, 10 to 18 and 19 to 30 digits (RM/COBOL Language Reference 12, p. 143;
///   User's Guide 12, p. 315).
/// - The length of BINARY (n) is not raised to the word, which IBMCOMP by itself does and "which is different from RM/COBOL
///   behavior" (sjz1742952238557).
/// - SYNCHRONIZED "follows ... RM/COBOL specifications" (the same page): even bytes (Language Reference 12, pp. 139-140).
pub const RM_WORD_STORAGE: [(&str, &str); 6] = [

    ("storage.binary.signed", "{ 4 = 2, 9 = 4, 18 = 8, 30 = 16 }"),
    ("storage.binary.unsigned", "{ 4 = 2, 9 = 4, 18 = 8, 30 = 16 }"),
    ("storage.comp-5.signed", "{ 4 = 2, 9 = 4, 18 = 8, 30 = 16 }"),
    ("storage.comp-5.unsigned", "{ 4 = 2, 9 = 4, 18 = 8, 30 = 16 }"),
    ("storage.binary.given-bytes", "true"),
    ("storage.sync.boundaries", "\"even\""),
];

/// [MF] The rules which only a dialect sets, beside the directives of its list; any other dialect sets them back to
/// [`WITHOUT_DIALECT_RULES`], which is what `common.toml` has.
/// - RM: the device types, the data-names which the compiler assumes, and the group without subordinate items
///   (sjz1742952238557; GUID-DE0AF376).
/// - RM and ACU: key names which the file qualifies (rdi1742952335634, sxw1742952255288, xha1742952401834).
pub(crate) fn dialect_rules(dialect: &str) -> &'static [(&'static str, &'static str)] {
    match dialect {
        "RM" => &[
            ("names.assign-devices", "\"rm-and-printers\""),
            ("names.implicit-items", "\"assumed-with-message\""),
            ("names.keys-qualified-by-file", "true"),
            ("storage.empty-groups", "\"zero-length\""),
        ],
        "ACU" => &[("names.keys-qualified-by-file", "true")],
        _ => &[],
    }
}

/// [MF] What the rules of [`dialect_rules`] are without DIALECT"RM" and DIALECT"ACU".
pub(crate) const WITHOUT_DIALECT_RULES: [(&str, &str); 4] = [
    ("names.assign-devices", "\"none\""),
    ("names.implicit-items", "\"none\""),
    ("names.keys-qualified-by-file", "false"),
    ("storage.empty-groups", "\"error\""),
];

/// What ACU sets (GUID-338E190E, Visual COBOL 8.0): its other effects are those of `Settings::acu`.
pub(crate) const ACU_SETS: &str = r#"ACUSYNC ACUCOMMENT ACUUNDERSCORE LOCALSOURCEFORMAT MFSYNC"8" ALIGN"8 OPT" COMP5"1" COMP6"3" DISPLAY"CRT"
    IDENTIFIERLEN"62" NOMFCOMMENT NORESEQ SIGN"ACU" TRUNC"ACU""#;

/// What NORM sets (HRCDRHCDIR5R).
pub(crate) const NORM: &str = r#"COMP-6"2" SEQUENTIAL"RECORD" TRUNC"ANSI" NOOLDINDEX OPTIONAL-FILE NORETRYLOCK ALIGN"8 OPT""#;

/// What RM and RM"ANSI" set, with the sign which they take for signed numeric items (HRCDRHCDIR5R).
pub(crate) const RM_SETS: &str = r#"COMP-6"1" DISPLAY"CRT" SEQUENTIAL"LINE" NOTRUNC OLDINDEX NOOPTIONAL-FILE RETRYLOCK ALIGN"2 FIXED" SIGN"TRAILING-SEPARATE""#;

pub(crate) const RM_ANSI_SETS: &str = r#"COMP-6"1" SEQUENTIAL"RECORD" NOTRUNC OLDINDEX NOOPTIONAL-FILE RETRYLOCK ALIGN"2 FIXED" SIGN"TRAILING""#;

/// NOANS85 and ANS85"SYNTAX" give the file statuses of ANSI'74 (HRCDRHCDIR18; fhmisc of Server Express
/// 2.0), but for the conditions which have others in ANSI'85 the manuals give these only for a missing
/// file, 9/013 (fhmisc), and 00 for 04, 05 and 07 (emfsta of Server Express 2.0); HRLHLHASTA02 and the
/// column of emfsta leave out 14 and 35 to 49. The same in fhscod, emfsta and fhfsta of Server Express
/// 4.0 SP2. What else NOANS85 changes is not described either: ALPHABETIC, the order of PERFORM and moves to groups of
/// variable length (HRCDRHCDIR18). See docs/dialects/compatibility/README.md for what was searched.
pub const ANS74: &str ="as the manuals give the file statuses of ANSI'74 for few of the conditions which have others in ANSI'85";

/// ISO2002 with any level (HRCDRHCDIR3V of Visual COBOL 8.0 and 11.0; cyadir of Server Express 4.0 SP2
/// has no more). See docs/dialects/compatibility/README.md for what was searched.
pub const ISO2002: &str ="as its page names behaviours which it does not describe, as that of RETURNING of PROCEDURE DIVISION and CALL, \
    and the values which it adds to the file statuses";

/// What MS, MS"1", MS"2", IBM-MS and PC1 set (HRCDRHCDIR4H of Visual COBOL 8.0, 3L, 52). Strict mode takes their words, see
/// `WordDirectives` of cobaltite-grammars.
pub(crate) const MS_SETS: &str = r#"DEFAULTBYTE"0" ACCEPTREFRESH"#;

/// The name which MAPNAME makes of a program name (HRCDRHCDIR8X; cyadir of Server Express 2.0): its
/// first 8 characters, a digit at the start made a letter, 0 J and 1 to 9 A to I, and each hyphen 0.
pub fn mapped_name(name: &str) -> String {
    name.chars()
        .take(8)
        .enumerate()
        .map(|(i, c)| match c {
            '0' if i == 0 => 'J',
            '1'..='9' if i == 0 => char::from(b'A' + (c as u8 - b'1')),
            '-' => '0',
            c => c,
        })
        .collect()
}

/// [MF] Whether a directive, by its name without hyphens in upper case and its arguments, turns DBSPACE
/// on or off, also "immediately" as another directive's dependency: DBSPACE and NODBSPACE; DBCS"2",
/// SAA at any level (its page names none), VSC2"2" and "3", COBOL370 and MF above 7 set it
/// (HRCDRHCDIR2I, HRCDRHCDIR2J), and so does DBSPACE"MIXED". Up to MF"7" NODBSPACE is only the default (HRCDRHCDIR2J),
/// which counts if no directive before has turned it on or off (`is_given`). `None` if it does not change it.
pub fn dbspace_by(name: &str, arguments: &[&str], is_given: bool) -> Option<bool> {
    let level = arguments.first().and_then(|a| a.trim().parse::<u8>().ok());
    match (name, arguments.len(), level) {
        ("DBSPACE", 1, _) if is_mixed(arguments[0]) => Some(true),
        ("DBSPACE", 0, _) | ("DBCS", 1, Some(2)) | ("NCHAR" | "JAPANESE", 0, _) | ("NCHAR" | "JAPANESE", 1, Some(2)) | ("SAA", _, _) | ("VSC2", 1, Some(2 | 3)) | ("COBOL370", 0, _) => Some(true),
        ("MF" | "MFLEVEL" | "LANGLEVEL", 1, Some(n)) if n > 7 => Some(true),
        ("MF" | "MFLEVEL" | "LANGLEVEL", 1, Some(1..=7)) if !is_given => Some(false),
        ("NODBSPACE", 0, _) => Some(false),
        _ => None,
    }
}

/// [MF] The level which MF, MFLEVEL or LANGLEVEL without one is in a version of Micro Focus, as after `MF:`, and whether a page
/// tells it: 10 with the products of the levels 10 and 11 (cyadir), but for Net Express 3.0 and 3.1, whose book was not found.
/// Else that of the release, the point UDI070.
pub fn mf_alone(version: Option<&str>) -> (u8, bool) {
    let own = version.and_then(crate::micro_focus_level).and_then(|l| u8::try_from(l).ok()).unwrap_or(24);
    let has_book = !version.is_some_and(|v| v.eq_ignore_ascii_case("NE-3.0") || v.eq_ignore_ascii_case("NE-3.1"));
    match own {
        10 | 11 if has_book => (10, true),
        _ => (own, false),
    }
}

/// [MF] What MF, MFLEVEL or LANGLEVEL without a level does to DBSPACE, as [`dbspace_by`]: what its level does ([`mf_alone`]);
/// where no page tells the level, only if that changes DBSPACE, which `is_on` tells.
pub fn dbspace_by_mf_alone(version: Option<&str>, is_on: bool, is_given: bool) -> Option<bool> {
    let (level, is_told) = mf_alone(version);
    dbspace_by("MF", &[&level.to_string()], is_given).filter(|&on| is_told || on != is_on)
}

/// [MF] Whether the value of DBSPACE is MIXED (HRCDRHCDIR2J), with or without its quotes.
pub(crate) fn is_mixed(value: &str) -> bool {
    value.trim().trim_matches(['"', '\'']).eq_ignore_ascii_case("MIXED")
}

/// The directives which DIALECT sets for this dialect of Micro Focus, as after `$SET`, if they are
/// known, by the pages of Visual COBOL 11.0; see [`MF_DIALECTS`]. Those of the product of the rules are in
/// `micro_focus_dialect_of`, and those which the grammars read in [`micro_focus_dialect_at`].
pub(crate) fn micro_focus_dialect(dialect: &str) -> Option<&'static str> {
    // DIALECT"MF" is called DIALECT"ROCKET" since Visual COBOL 11.0, and both work ("What was new
    // in 11.0", page 28 of the Cumulative Changes of 12.0). So are the other values below.
    let dialect = if dialect.eq_ignore_ascii_case("ROCKET") { "MF" } else { dialect };
    MF_DIALECTS.iter().find(|(d, _)| d.eq_ignore_ascii_case(dialect)).map(|(_, directives)| *directives)
}

/// The directives which DIALECT sets for this dialect in the version of Micro Focus, a level or a product as after `MF:`,
/// `None` for the latest; for what the grammars do with them (reserved words, FLAG, the format, COPY). Whether the
/// dialect can be used there is told by the settings. Before level 16:
/// - MF and ANS85 by the book of the product ([`MF_OLD_DIALECTS`]); that of Server Express 2.2 where there is none;
/// - the others by cyadir at level 11 ([`CYADIR_DIALECTS`]), and from level 12 on by the pages of Enterprise Developer 2.1,
///   whose directives for the grammars are those of REUZE Developer 6.0d (rhcdirb0 to bc), word for word.
pub fn micro_focus_dialect_at(dialect: &str, version: Option<&str>) -> Option<&'static str> {
    let of = |syntax: &str| Rules::of(crate::Dialect::MicroFocus).with_syntax(syntax);
    let rules = version.map_or_else(|| Rules::of(crate::Dialect::MicroFocus), |v| of(&format!("MF:{v}")));
    let dialect = match cob370_of_2x(dialect) {
        Some(name) if dialect_book(&rules).is_some_and(|b| b <= DialectBook::Ed23U1To23U2) => name,
        _ => dialect,
    };
    let dialect = match dialect.to_ascii_uppercase().as_str() {
        "ROCKET" => "MF".to_string(),
        "BS2000OFFLOAD" => "BS2000-OFFLOAD".to_string(),
        name => name.to_string(),
    };
    let book = match old_dialect_book(&rules) {
        Ok(None) => return micro_focus_dialect_of(&dialect, &rules),
        Ok(Some(book)) => book,
        Err(_) => OldDialectBook::Se22,
    };
    if let Some((.., list)) = MF_OLD_DIALECTS.iter().find(|(b, d, _)| *b == book && *d == dialect) {
        return Some(list);
    }
    let of_cyadir = CYADIR_DIALECTS.iter().find(|(d, _)| *d == dialect).filter(|_| matches!(book, OldDialectBook::Se20 | OldDialectBook::Se22));
    match of_cyadir {
        Some((_, list)) => Some(list),
        None => micro_focus_dialect_of(&dialect, &of("MF:LEVEL-16")),
    }
}

/// The name in [`MF_DIALECTS`] of a dialect which [`micro_focus_dialect`] knows.
pub(crate) fn micro_focus_dialect_name(dialect: &str) -> &'static str {
    let dialect = if dialect.eq_ignore_ascii_case("ROCKET") { "MF" } else { dialect };
    MF_DIALECTS.iter().find(|(d, _)| d.eq_ignore_ascii_case(dialect)).map_or("", |(d, _)| *d)
}

/// Whether a dialect gives PROCEDURE-POINTER and PROGRAM-POINTER 8 bytes besides what its directives set.
/// "With a mainframe dialect or the P64 directive, 8 bytes" (HRLHLHCLANU945 of Visual COBOL and Enterprise
/// Developer 8.0 to 11.0), where 3.0 to 7.0 have "with the COBOL370 directive" (so HRLHLHCLANU945 of
/// Enterprise Developer 2.1 and lhclan of Server Express 4.0 SP2). The page names no dialect; it is taken
/// to be those of IBM from COBOL/370 on, as "the only distinction between COBOL/370 and IBM VS COBOL II is
/// that for the procedure-pointer format, the default length is eight bytes rather than four bytes"
/// (HRLHLHNOTN of 2.1 to 11.0; lrfrnt of Object COBOL 4.1, Net Express 3.0 to 4.0, Server Express 2.0 to
/// 4.0): OSVS, DOSVS and VSC21 to VSC24 keep 4. COBOL370 to COBOL372 set COBOL370 themselves; ENTCOBOL,
/// MVS and OS390 set NOCOBOL370, so they have 8 only from 8.0 on (level 22). BS2000, of a mainframe of
/// Siemens, is not decided, as it is refused for other directives.
pub(crate) fn eight_byte_procedure_pointers(dialect: &str, level: Option<u8>) -> bool {
    matches!(dialect, "ENTCOBOL" | "MVS" | "OS390") && level.map_or(true, |l| l >= 22)
}

/// [MF] Why ODOOSVS is refused, the point UDI014: the form of ODOOSVS in `directives/MF.toml`.
pub const ODOOSVS: &str = "as no manual tells which changes of the object of OCCURS DEPENDING ON count, such as one by a group, by REDEFINES or by another program, nor what the lengths are before the first";

/// What an outcome of a form of `directives/MF.toml` does.
pub(crate) fn outcome_effect(outcome: &Outcome, s: &Setting, given: &Rules) -> Effect {
    match outcome {
        Outcome::Nothing => Effect::None,
        Outcome::Refused(why) => Refused(*why),
        Outcome::OutsideOnly(why) => Effect::OnlyOutside(*why),
        Outcome::Point(code, why) => {
            let decision = crate::unspecified::registry().decide(*code, &given.unspecified);
            Effect::Unsettled(unsettled_why(decision, *why))
        }
        Outcome::Rules(changes, open) => Effect::Rules(changes.clone(), if *open { Evidence::Open } else { Evidence::Manual }),
        Outcome::Setting(fields) => setting_effect(fields, s),
        Outcome::Code(code) => by_code(*code, s, given),
    }
}

/// A setting which an outcome of `directives/MF.toml` sets, by its name there.
pub(crate) fn setting_effect(fields: &[(&'static str, SettingValue)], s: &Setting) -> Effect {
    let _ = s;
    let [(key, value)] = fields else { panic!("a setting of directives/MF.toml has more than one field: {fields:?}") };
    let byte = |n: i64| u8::try_from(n).unwrap_or_else(|_| panic!("the setting {key} of directives/MF.toml is not 0 to 255: {n}"));
    let encoding = |t: &'static str| match t {
        "ansi" => Encoding::Ansi,
        "oem" => Encoding::Oem,
        "utf" => Encoding::Utf,
        other => panic!("the setting {key} of directives/MF.toml has no encoding {other}"),
    };
    let rounds = |t: &'static str| match t {
        "both" => (true, true),
        "sending" => (true, false),
        "none" => (false, false),
        other => panic!("the setting {key} of directives/MF.toml has no rounding {other}"),
    };
    let comma_in_data = |t: &'static str| match t {
        "xml" => (true, false),
        "json" => (false, true),
        "all" => (true, true),
        "none" => (false, false),
        other => panic!("the setting {key} of directives/MF.toml has no place {other}"),
    };
    let folds = |t: &'static str| match t {
        "upper" => Effect::FoldCallNames(true),
        "lower" => Effect::FoldCallNamesToLower,
        "off" => Effect::FoldCallNames(false),
        other => panic!("the setting {key} of directives/MF.toml has no fold {other}"),
    };
    let links = |t: &'static str| match t {
        "1" => Effect::KeepLinks(true),
        "2" => Effect::KeepAllLinks,
        "off" => Effect::KeepLinks(false),
        other => panic!("the setting {key} of directives/MF.toml has no linkage {other}"),
    };
    let found = match (*key, *value) {
        ("flags.alter", SettingValue::Bool(on)) => Some(Effect::OnOff(Flag::Alter, on)),
        ("flags.bwz_star", SettingValue::Bool(on)) => Some(Effect::OnOff(Flag::BwzStar, on)),
        ("flags.io_conv", SettingValue::Bool(on)) => Some(Effect::OnOff(Flag::IoConv, on)),
        ("flags.qual", SettingValue::Bool(on)) => Some(Effect::OnOff(Flag::Qual, on)),
        ("flags.qual_proc", SettingValue::Bool(on)) => Some(Effect::OnOff(Flag::QualProc, on)),
        ("flags.rewrite_ls", SettingValue::Bool(on)) => Some(Effect::OnOff(Flag::RewriteLs, on)),
        ("flags.term_page", SettingValue::Bool(on)) => Some(Effect::OnOff(Flag::TermPage, on)),
        ("flags.rw_hard_page", SettingValue::Bool(on)) => Some(Effect::OnOff(Flag::RwHardPage, on)),
        ("accept_refresh", SettingValue::Bool(b)) => Some(Effect::AcceptRefresh(b)),
        ("acu", SettingValue::Bool(b)) => Some(Effect::Acu(b)),
        ("allows_empty_parts", SettingValue::Bool(b)) => Some(Effect::EmptyParts(b)),
        ("area_check", SettingValue::Bool(b)) => Some(Effect::AreaCheck(b)),
        ("binary_literals_are_boolean", SettingValue::Bool(b)) => Some(Effect::BinaryLiterals(b)),
        ("byte_mode_move", SettingValue::Bool(b)) => Some(Effect::ByteModeMove(b)),
        ("call_names_cut", SettingValue::Bool(false)) => Some(Effect::CallNamesCut(None)),
        ("checks_keys", SettingValue::Bool(b)) => Some(Effect::KeyCheck(b)),
        ("checks_parameter_count", SettingValue::Bool(b)) => Some(Effect::ParameterCountCheck(b)),
        ("cics_ecm", SettingValue::Text("none")) => Some(Effect::CicsEcm(None)),
        ("clears_after_write", SettingValue::Bool(b)) => Some(Effect::ClearAfterWrite(b)),
        ("comma_in_data", SettingValue::Text(t)) => Some({ let (xml, json) = comma_in_data(t); Effect::CommaInData(xml, json) }),
        ("comma_in_subscripts", SettingValue::Bool(b)) => Some(Effect::CommaInSubscripts(b)),
        ("command_line_linkage", SettingValue::Bool(b)) => Some(Effect::CommandLineLinkage(b)),
        ("comp_overflow_undefined", SettingValue::Bool(b)) => Some(Effect::CompOverflow(b)),
        ("converts_file_status", SettingValue::Bool(b)) => Some(Effect::ConvertsFileStatus(b)),
        ("hostfd", SettingValue::Bool(b)) => Some(Effect::HostFd(b)),
        ("declare_in_local_storage", SettingValue::Bool(b)) => Some(Effect::DeclareInLocalStorage(b)),
        ("default_returning_first", SettingValue::Bool(b)) => Some(Effect::DefaultCalls(Some(b))),
        ("default_returning_first", SettingValue::Text("none")) => Some(Effect::DefaultCalls(None)),
        ("detects_locks", SettingValue::Bool(b)) => Some(Effect::DetectsLocks(b)),
        ("display_at", SettingValue::Bool(false)) => Some(Effect::DisplayAt(None)),
        ("displays_on_crt", SettingValue::Bool(b)) => Some(Effect::DisplayOnCrt(b)),
        ("exit_program_goes_back", SettingValue::Bool(b)) => Some(Effect::ExitProgramGoesBack(b)),
        ("external_indexes", SettingValue::Bool(b)) => Some(Effect::ExternalIndexes(b)),
        ("fast_init", SettingValue::Bool(b)) => Some(Effect::FastInit(b)),
        ("file_share", SettingValue::Bool(b)) => Some(Effect::FileShare(b)),
        ("file_type", SettingValue::Int(n)) => Some(Effect::FileType(byte(n))),
        ("flag", SettingValue::Bool(false)) => Some(Effect::Flag(None)),
        ("flag_as", SettingValue::Bool(false)) => Some(Effect::FlagAs(None)),
        ("flag_cd", SettingValue::Text("off")) => Some(Effect::FlagCd(None)),
        ("flag_cd", SettingValue::Text("on")) => Some(Effect::FlagCd(Some(None))),
        ("flag_cd", SettingValue::Text(t)) => Some(Effect::FlagCd(Some(t.chars().next().map(|c| c.to_ascii_uppercase())))),
        ("flag_std", SettingValue::Bool(false)) => Some(Effect::FlagStd(None)),
        ("folds_call_names", SettingValue::Text(t)) => Some(folds(t)),
        ("host_num_compare", SettingValue::Bool(b)) => Some(Effect::HostNumCompare(b)),
        ("host_num_move", SettingValue::Bool(b)) => Some(Effect::HostNumMove(b)),
        ("ignores_cancel", SettingValue::Bool(b)) => Some(Effect::IgnoreCancel(b)),
        ("ignores_exec", SettingValue::Bool(b)) => Some(Effect::IgnoreExec(b)),
        ("init_by_type", SettingValue::Bool(b)) => Some(Effect::InitByType(b)),
        ("init_pointers_given", SettingValue::Bool(b)) => Some(Effect::InitializePointers(b)),
        ("initial_one", SettingValue::Bool(true)) => Some(Effect::InitialOne),
        ("iso_switches", SettingValue::Bool(b)) => Some(Effect::IsoSwitches(b)),
        ("length_from_catalog", SettingValue::Bool(b)) => Some(Effect::LengthFromCatalog(b)),
        ("maps_names", SettingValue::Bool(b)) => Some(Effect::MapNames(b)),
        ("mf_alone", SettingValue::Bool(true)) => Some(Effect::MfAlone),
        ("ms", SettingValue::Bool(b)) => Some(Effect::Ms(b)),
        ("n_is_dbcs", SettingValue::Bool(b)) => Some(Effect::DbcsForN(b)),
        ("names_printer_files", SettingValue::Bool(b)) => Some(Effect::NamesPrinterFiles(b)),
        ("native_ebcdic", SettingValue::Bool(b)) => Some(Effect::NativeEbcdic(b)),
        ("native_floats", SettingValue::Bool(b)) => Some(Effect::NativeFloats(b)),
        ("next_sentence_continues", SettingValue::Bool(b)) => Some(Effect::NextSentenceContinues(b)),
        ("no_mf", SettingValue::Bool(b)) => Some(Effect::NoMf(b)),
        ("old_blank_line", SettingValue::Bool(b)) => Some(Effect::OldBlankLine(b)),
        ("open_esql", SettingValue::Bool(false)) => Some(Effect::OpenEsql(None)),
        ("osvs", SettingValue::Bool(b)) => Some(Effect::Osvs(b)),
        ("perform_depth", SettingValue::Bool(false)) => Some(Effect::PerformDepth(None)),
        ("perform_depth", SettingValue::Int(n)) => Some(Effect::PerformDepth(Some(usize::try_from(n).expect("a depth of directives/MF.toml")))),
        ("preserves_case", SettingValue::Bool(b)) => Some(Effect::PreserveCase(b)),
        ("print_extension", SettingValue::Bool(false)) => Some(Effect::PrintExtension(None)),
        ("record_words", SettingValue::Bool(b)) => Some(Effect::RecordWords(b)),
        ("restricts_go_to", SettingValue::Bool(b)) => Some(Effect::RestrictGoTo(b)),
        ("retries_locks", SettingValue::Bool(b)) => Some(Effect::RetriesLocks(b)),
        ("return_code_comp5", SettingValue::Bool(b)) => Some(Effect::ReturnCodeComp5(b)),
        ("rm", SettingValue::Text("norm")) => Some(Effect::Rm(None)),
        ("rm", SettingValue::Text("default")) => Some(Effect::Rm(Some(false))),
        ("rm", SettingValue::Text("ansi")) => Some(Effect::Rm(Some(true))),
        ("rm_file_errors", SettingValue::Int(n)) => Some(Effect::RmFileErrors(byte(n))),
        ("rounds_after_floating", SettingValue::Text(t)) => Some({ let (sending, receiving) = rounds(t); Effect::RoundsAfterFloating { sending, receiving } }),
        ("runtime_encoding", SettingValue::Text(t)) => Some(Effect::RuntimeEncoding(encoding(t))),
        ("sequential_advancing", SettingValue::Bool(true)) => Some(Effect::SequentialAdvancing),
        ("sequential_lines", SettingValue::Bool(b)) => Some(Effect::SequentialLines(b)),
        ("shares_files", SettingValue::Bool(b)) => Some(Effect::SharesFiles(b)),
        ("sign_discard", SettingValue::Bool(b)) => Some(Effect::SignDiscard(b)),
        ("source_encoding", SettingValue::Text(t)) => Some(Effect::SourceEncoding(encoding(t))),
        ("spaces_zero", SettingValue::Bool(b)) => Some(Effect::SpacesZero(b)),
        ("sticky_linkage", SettingValue::Text(t)) => Some(links(t)),
        ("sticky_perform", SettingValue::Bool(b)) => Some(Effect::StickyPerform(b)),
        ("tab_stop", SettingValue::Bool(false)) => Some(Effect::TabStop(None)),
        ("traces", SettingValue::Bool(b)) => Some(Effect::Trace(b)),
        ("write_locks", SettingValue::Bool(b)) => Some(Effect::WriteLocks(b)),
        ("writes_through", SettingValue::Bool(b)) => Some(Effect::WritesThrough(b)),
        ("zero_length_false", SettingValue::Bool(b)) => Some(Effect::ZeroLengthFalse(b)),
        _ => None,
    };
    found.unwrap_or_else(|| panic!("directives/MF.toml names the setting {key} with the value {value:?}, which options.rs does not know"))
}

/// Whether `options.rs` knows the setting which an outcome of `directives/MF.toml` names.
#[cfg(test)]
pub(crate) fn knows_setting(key: &str) -> bool {
    matches!(
        key,
        "flags.alter" | "flags.bwz_star" | "flags.io_conv" | "flags.qual" | "flags.qual_proc" | "flags.rewrite_ls"
            | "flags.term_page" | "flags.rw_hard_page" | "accept_refresh" | "acu" | "allows_empty_parts" | "area_check"
            | "binary_literals_are_boolean" | "byte_mode_move" | "call_names_cut" | "checks_keys" | "checks_parameter_count"
            | "cics_ecm" | "clears_after_write" | "comma_in_data" | "comma_in_subscripts" | "command_line_linkage"
            | "comp_overflow_undefined" | "converts_file_status" | "declare_in_local_storage" | "default_returning_first"
            | "detects_locks" | "display_at" | "displays_on_crt" | "exit_program_goes_back" | "external_indexes" | "fast_init"
            | "file_share" | "file_type" | "flag" | "flag_as" | "flag_cd" | "flag_std" | "folds_call_names"
            | "host_num_compare" | "host_num_move" | "hostfd" | "ignores_cancel" | "ignores_exec" | "init_by_type" | "init_pointers_given"
            | "initial_one" | "iso_switches" | "length_from_catalog" | "maps_names" | "mf_alone" | "ms" | "n_is_dbcs"
            | "names_printer_files" | "native_ebcdic" | "native_floats" | "next_sentence_continues" | "no_mf" | "old_blank_line"
            | "open_esql" | "osvs" | "perform_depth" | "preserves_case" | "print_extension" | "record_words" | "restricts_go_to" | "retries_locks"
            | "return_code_comp5" | "rm" | "rm_file_errors" | "rounds_after_floating" | "runtime_encoding"
            | "sequential_advancing" | "sequential_lines" | "shares_files" | "sign_discard" | "source_encoding" | "spaces_zero"
            | "sticky_linkage" | "sticky_perform" | "tab_stop" | "traces" | "write_locks" | "writes_through" | "zero_length_false"
    )
}

/// The forms of `directives/MF.toml` whose effect computes in Rust, by the code which they name.
pub(crate) fn by_code(code: &str, s: &Setting, given: &Rules) -> Effect {
    match code {
        "default-calls" => match call_convention_of_micro_focus(s.argument().unwrap_or_default(), given) {
            Ok(first) => Effect::DefaultCalls(Some(first)),
            Err(why) => Refused(why),
        },
        "sourcetabstop" => {
            let n = s.argument().unwrap_or_default();
            match n.parse::<u32>() {
                Ok(n @ 1..=255) => Effect::TabStop(Some(n)),
                _ => Refused(""),
            }
        }
        "report-line" => {
            let length = s.argument().unwrap_or_default();
            match length.parse::<usize>() {
                Ok(n) if n > 0 => Effect::ReportLine(n),
                _ => Refused(""),
            }
        }
        "no-cobol370" => {
            if set_by(given, "storage.procedure-pointer", "COBOL370") {
                let bytes = if given.storage.address == Some(8) { "8" } else { "4" };
                rules(&[("storage.procedure-pointer", bytes), ("storage.usage.PROGRAM-POINTER", bytes)])
            } else {
                Effect::None
            }
        }
        "defaultbyte" => match s.argument().unwrap_or_default().parse::<u8>() {
            Ok(byte @ 0..=254) => rule("run.data-without-value", byte_text(byte)),
            Ok(255) if given.mf_level().is_some_and(|level| level < 20) => Refused("as 255 cannot be used (HRCDRHCDIR2L of 5.0 to 11.0; the page of 2.1 to 4.0 and those before it give no range of values)"),
            _ => Refused("as its value has to be a number from 0 to 254, and 255 cannot be used (HRCDRHCDIR2L)"),
        },
        "mfsync" => {
            let mut all = vec![("storage.sync.comp-x", "\"unknown\""), ("storage.sync.binary", "\"unknown\"")];
            if given.storage.sync.boundaries == Some(crate::Boundaries::Even) {
                all.push(("storage.sync.boundaries", "\"unknown\""));
            }
            rules(&all)
        }
        "ibmcomp" => rules(&[&binary_sizes(true, has_long_binaries(given))[..], &[
            ("storage.binary.given-bytes", "\"next-word\""),
            ("storage.sync.boundaries", "\"by-usage\""),
            ("storage.sync.binary", "\"size\""),
            ("storage.sync.address", "\"unknown\""),
            ("storage.sync.index", "\"unknown\""),
            ("storage.sync.procedure-pointer", "\"unknown\""),
            ("storage.sync.float", "\"unknown\""),
            ("storage.sync.double", "\"unknown\""),
            ("storage.sync.usage.PROGRAM-POINTER", "\"unknown\""),
            ("storage.sync.usage.POINTER-32", "\"unknown\""),
            ("storage.sync.usage.OBJECT-REFERENCE", "\"unknown\""),
            ("storage.sync.usage.THREAD-POINTER", "\"unknown\""),
        ]].concat()),
        "no-ibmcomp" => rules(&[&binary_sizes(false, has_long_binaries(given))[..], &[
            ("storage.binary.given-bytes", "true"),
            ("storage.sync.boundaries", "\"by-usage\""),
            ("storage.sync.binary", "1"),
            ("storage.sync.address", "1"),
            ("storage.sync.index", "1"),
            ("storage.sync.procedure-pointer", "1"),
            ("storage.sync.float", "1"),
            ("storage.sync.double", "1"),
            ("storage.sync.usage.PROGRAM-POINTER", "1"),
            ("storage.sync.usage.POINTER-32", "1"),
            ("storage.sync.usage.OBJECT-REFERENCE", "1"),
            ("storage.sync.usage.THREAD-POINTER", "1"),
        ]].concat()),
        "currency-sign" => match s.argument().unwrap_or_default().parse::<u8>() {
            Ok(code @ 33..=126) if is_picture_symbol(char::from(code)) => {
                Refused("as it is a symbol of PICTURE, which its page does not allow (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA)")
            }
            Ok(97..=122) => unsettled(crate::unspecified::registry().decide("UDI015", &given.unspecified), "as it is a lower-case letter, of which its page does not tell whether it is allowed (HRCDRHCDIR2B, UzGKIpm87v9hkZzljl_NVA)"),
            Ok(code @ 33..=126) => Effect::Currency(Some(char::from(code))),
            Ok(128..) => Refused("as a code from 128 on is a character of the ANSI code page, which is not known here (HRCDRHCDIR2B)"),
            Ok(_) => Refused("as it is the space or a control character, not a character of a picture (HRCDRHCDIR2B)"),
            Err(_) => Refused(""),
        },
        "comp-unpacked" => match value_missing_at_level(s, given) {
            Some(why) => Refused(why),
            None => rule("storage.comp", "\"unpacked\""),
        },
        "comp-binary" => {
            if matches!(given.storage.comp, Some(crate::Comp::Display | crate::Comp::Packed | crate::Comp::Unpacked)) {
                rule("storage.comp", "\"binary\"")
            } else {
                Effect::None
            }
        }
        "sql" => open_esql(s, given),
        "identifier-len" => Effect::IdentifierLength(s.argument().unwrap_or_default().parse().expect("a number")),
        "flag" => {
            let dialect = s.argument().unwrap_or_default();
            if dialect.eq_ignore_ascii_case("ROCKET") {
                Effect::Flag(Some("MF".into()))
            } else {
                Effect::Flag(Some(dialect.to_ascii_uppercase()))
            }
        }
        "flag-as" => Effect::FlagAs(s.argument().unwrap_or_default().chars().next().map(|c| c.to_ascii_uppercase())),
        "flag-std" => {
            let levels = s.argument().unwrap_or_default();
            let parts: Vec<String> = levels.split_whitespace().map(str::to_ascii_uppercase).collect();
            let subsets: Vec<char> = parts.iter().filter(|p| matches!(p.as_str(), "M" | "I" | "H")).filter_map(|p| p.chars().next()).collect();
            let known = parts.iter().all(|p| matches!(p.as_str(), "M" | "I" | "H" | "C1" | "C2" | "D1" | "D2" | "S1" | "S2" | "R" | "O"));
            let once = ["C", "D", "S", "R", "O"].iter().all(|m| parts.iter().filter(|p| p.starts_with(m)).count() <= 1);
            match subsets.as_slice() {
                [subset] if known && once => Effect::FlagStd(Some(*subset)),
                _ => Refused("as its string is not one subset, M, I or H, with at most one level of each optional module and O"),
            }
        }
        "truncallname" => {
            let length = s.argument().unwrap_or_default();
            match length.parse::<usize>() {
                Ok(length @ 1..) => Effect::CallNamesCut(Some(length)),
                _ => Refused("as its value is a length of at least 1 (cyadir of Object COBOL 4.1)"),
            }
        }
        "trunc-copy" => {
            let length = s.argument().unwrap_or_default();
            match length.parse::<u8>() {
                Ok(8..) => Effect::None,
                _ => Refused("as its value is a number of characters from 8 to 255 (HRCDRHCDIR9A)"),
            }
        }
        "trunc-call-name" => {
            let length = s.argument().unwrap_or_default();
            match length.parse::<usize>() {
                Ok(length @ 1..) => Effect::CallNamesCut(Some(length)),
                _ => Refused("as its value is a length of at least 1 (HRCDRHCDIR99)"),
            }
        }
        "copy-ext" => {
            let list = s.argument().unwrap_or_default();
            if list.split(',').count() <= 25 && list.split(',').all(|e| e.trim().len() <= 10) {
                Effect::None
            } else {
                Refused("as it lists up to 25 extensions of up to 10 characters (HRCDRHCDIR27)")
            }
        }
        "copy-path" => {
            let list = s.argument().unwrap_or_default();
            if list == "$COBCPY" || copy_path_without_effect(given) {
                Effect::OnlyOutside("in the source, as its page does not let it be in $SET (HRCDRHCDIRCQ: \"$SET: なし\")")
            } else if list.contains('$') {
                Refused("with an environment variable other than its default COPYPATH($COBCPY), as its page says that one cannot be its parameter, and does not tell what the compiler does with one (HRCDRHCDIRCQ)")
            } else {
                match crate::directives::copy_path_parts(list, given.syntax.as_deref().and_then(|s| s.strip_prefix("MF:")), given.platform) {
                    (_, Some(why)) => Refused(why),
                    (parts, None) if parts.iter().any(|f| f.trim().trim_matches(['"', '\'']).is_empty()) => Refused("with an empty folder in its list, as its page does not tell what one is (HRCDRHCDIRCQ)"),
                    _ => Effect::OnlyOutside("in the source, as its page does not let it be in $SET (HRCDRHCDIRCQ: \"$SET: なし\")"),
                }
            }
        }
        "mf-level" => {
            let n = s.argument().unwrap_or_default();
            if n == "11" {
                if is_net_express_3(given) {
                    return Refused(MF_11_WITHOUT_BOOK_NE_3);
                }
                if matches!(given.mf_level(), Some(10 | 11)) {
                    return Refused("as it cannot be set unless EARLY-RELEASE has been, which is not supported, and the default is \"10\" (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1)");
                }
            }
            match n.parse::<u8>() {
                Ok(level) if n.bytes().all(|b| b.is_ascii_digit()) && (1..=given.mf_level().unwrap_or(24)).contains(&level) => Effect::MfLevel(level),
                _ => Refused("as its value is a level from 1 to that of the release, 24 at most (HRCDRHCDIR4E)"),
            }
        }
        "display-at" => {
            let colours = s.argument().unwrap_or_default();
            match colours.split_whitespace().map(|c| c.parse::<u8>().ok().filter(|c| *c <= 15)).collect::<Vec<_>>()[..] {
                [Some(fore), Some(back)] => Effect::DisplayAt(Some((fore, back))),
                _ => Refused("as its value has to be two colours from 0 to 15"),
            }
        }
        "checkrefmod" => checkrefmod_refused(given),
        "no-p64" => {
            if set_by(given, "storage.procedure-pointer", "P64") {
                rules(&[
                    ("run.return-code", "\"s9(9)-comp-5\""),
                    ("storage.address", "4"),
                    ("storage.usage.THREAD-POINTER", "4"),
                    ("storage.procedure-pointer", "4"),
                    ("storage.usage.PROGRAM-POINTER", "4"),
                ])
            } else {
                rules(&[("run.return-code", "\"s9(9)-comp-5\""), ("storage.address", "4"), ("storage.usage.THREAD-POINTER", "4")])
            }
        }
        "p64" => {
            let mut all = vec![("run.return-code", p64_return_code(given)), ("storage.address", "8"), ("storage.usage.THREAD-POINTER", "8")];
            if given.storage.procedure_pointer != Some(8) {
                all.extend([("storage.procedure-pointer", "8"), ("storage.usage.PROGRAM-POINTER", "8")]);
            }
            // It sets INTLEVEL"5" at once (cyadir of Server Express 2.0 to 5.1, HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2
            // Update 1); no page tells that NOP64 takes it back.
            if intlevel_counts(given) {
                all.extend(intlevel(given, true));
            }
            rules(&all)
        }
        "prototype" => prototype_check(s.argument().unwrap_or_default(), given),
        "displaypicu" => {
            let f = s.argument().unwrap_or_default();
            if f.eq_ignore_ascii_case("ANSI") || f.eq_ignore_ascii_case("UTF8") {
                Effect::None
            } else {
                Refused("")
            }
        }
        "syspunch" => {
            let length = s.argument().unwrap_or_default();
            if length.parse::<usize>().is_ok_and(|n| n > 0) {
                Effect::None
            } else {
                Refused("")
            }
        }
        "method-default" => match s.argument() {
            Some(m) if m.eq_ignore_ascii_case("REFERENCE") => Effect::None,
            _ => Refused("which its page tells is supported only for JVM COBOL"),
        },
        "ooctrl" => {
            if s.arguments.is_empty() {
                Refused("")
            } else {
                object_controls(&s.arguments.concat(), &given.unspecified)
            }
        }
        "assign-printer" => {
            let is_plain = s.arguments.is_empty();
            match s.argument() {
                Some("") if has_blank_value(s) => Refused("as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)"),
                Some("") => Effect::NamesPrinterFiles(true),
                None if is_plain && s.text.ends_with(')') => Effect::NamesPrinterFiles(true),
                None => Refused("as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)"),
                Some(_) => written_parameter(s).filter(|name| !name.is_empty()).map_or(Refused("as it has the name of a file, or the empty value () or \"\" (HRCDRHCDIR1E)"), Effect::PrinterFile),
            }
        }
        "print-ext" => written_parameter(s).filter(|e| !e.is_empty()).map_or(Refused("as its value is an extension (HRCDRHCDIR58)"), |e| Effect::PrintExtension(Some(e))),
        "alphabet-start" => {
            let n = s.argument().unwrap_or_default();
            if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) {
                match n.parse::<u8>() {
                    Ok(start) => Effect::AlphabetStart(start),
                    Err(_) => Refused(ALPHASTART_ABOVE_255),
                }
            } else {
                Refused("as its value is a number (HRCDRHCDIR15)")
            }
        }
        "symbol-start" => {
            let n = s.argument().unwrap_or_default();
            if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) {
                match n.parse::<u8>() {
                    Ok(start) => Effect::SymbolStart(start),
                    Err(_) => Refused(SYMBSTART_ABOVE_255),
                }
            } else {
                Refused("as its value is a number (HRCDRHCDIR6W)")
            }
        }
        "idxformat" => {
            let n = s.argument().unwrap_or_default();
            if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && n.parse::<u8>().is_ok() {
                Effect::IndexFormat(n.parse().expect("a number up to 255"))
            } else {
                Refused("as its value is an integer from 0 to 255 (HRCDRHCDIR3N)")
            }
        }
        "intlevel" => {
            let n = s.argument().unwrap_or_default();
            if intlevel_counts(given) && n.parse::<u32>().is_ok() {
                rules(&intlevel(given, is_long_intlevel(Some(n))))
            } else {
                Effect::None
            }
        }
        "trunc-inc" => {
            let length = s.argument().unwrap_or_default();
            if length.parse::<u16>().is_ok_and(|n| (8..=255).contains(&n)) {
                Effect::None
            } else {
                Refused("as its value is a number of characters from 8 to 255 (HRCDRHCDIRCC)")
            }
        }
        "cics-ecm" => cics_ecm(s),
        "litval-size" => {
            let n = s.argument().unwrap_or_default();
            if given.storage.address == Some(8) {
                unsettled(crate::unspecified::registry().decide("UDI038", &given.unspecified), "with addresses of 8 bytes, as its page does not tell whether it or the system area of 8 bytes counts then (HRCDRHCDIR47, HRLHLHPDF804)")
            } else {
                Effect::LiteralSize(Some(n.parse().expect("a digit")))
            }
        }
        "protect-linkage" => {
            if given.platform == Some(Platform::Unix) && given.mf_level().is_none_or(|level| level >= 20) {
                Refused("as it is not supported on UNIX (the note of HRCDRHCDIR5A from 5.0 on)")
            } else {
                unsettled(crate::unspecified::registry().decide("UDI040", &given.unspecified), "as the positions of a parameter which the caller does not pass are undefined (HRCDRHCDIR5A)")
            }
        }
        "dialect" => {
            let dialect = s.argument().unwrap_or_default();
            if let Some(old) = old_dialect_list(micro_focus_dialect_name(dialect), given) {
                return match old {
                    Ok(directives) => Effect::Dialect(micro_focus_dialect_name(dialect), directives),
                    Err(why) => Refused(why),
                };
            }
            if dialect.eq_ignore_ascii_case("DOSVS") && dialect_book(given) == Some(DialectBook::Ed21To22) {
                return Refused(DOSVS_WITHOUT_PAGE);
            }
            if dialect_book(given).is_some_and(|b| b <= DialectBook::Ed23U1To23U2) && cob370_of_2x(dialect).is_some() {
                let name = cob370_of_2x(dialect).unwrap_or_default();
                return Effect::Dialect(name, micro_focus_dialect_of(name, given).unwrap_or_default());
            }
            match micro_focus_dialect_of(dialect, given) {
                Some(directives) => Effect::Dialect(micro_focus_dialect_name(dialect), directives),
                None => Refused(""),
            }
        }
        _ => panic!("directives/MF.toml names the code {code}, which options.rs does not know"),
    }
}

/// Whether `options.rs` knows the code which an outcome of `directives/MF.toml` names.
#[cfg(test)]
pub(crate) fn knows_code(code: &str) -> bool {
    matches!(
        code,
        "alphabet-start" | "assign-printer" | "checkrefmod" | "cics-ecm" | "comp-binary" | "comp-unpacked" | "copy-ext"
            | "copy-path" | "currency-sign" | "default-calls" | "defaultbyte" | "display-at" | "displaypicu" | "flag"
            | "flag-as" | "flag-std" | "ibmcomp" | "identifier-len" | "idxformat" | "intlevel" | "litval-size"
            | "method-default" | "mf-level" | "mfsync" | "no-cobol370" | "no-ibmcomp" | "no-p64" | "ooctrl" | "p64"
            | "print-ext" | "protect-linkage" | "prototype" | "report-line" | "sourcetabstop" | "sql" | "symbol-start"
            | "syspunch" | "trunc-call-name" | "trunc-copy" | "trunc-inc" | "truncallname" | "dialect"
    )
}

pub(crate) fn micro_focus(s: &Setting, given: &Rules) -> Effect {
    // A parameter in parentheses is the same as one in quotes, unless a page says otherwise
    // (HRCDRHCDIR0X of Visual COBOL 11.0), but cannot have spaces (HHBUCHCOMP08). The pages of OpenESQL
    // give SQL with options parted by spaces in parentheses (GUID-0CF47CF6, RHDBRHSQLO09F008).
    if s.spaced && !s.name.eq_ignore_ascii_case("SQL") {
        return Refused("as a parameter in parentheses cannot have spaces (HHBUCHCOMP08 of Visual COBOL 11.0)");
    }
    let s = &Setting { arguments: s.whole.clone(), ..s.clone() };
    let name = s.name.replace('-', "");
    let is_plain = s.arguments.is_empty();
    // FLAGCD and the others which are in the books of the directives up to level 12 only (cyadir of Object
    // COBOL 4.1 and Server Express 1.0 to 4.0 SP2), and not in the contents of Visual COBOL and Enterprise
    // Developer 5.0 to 11.0 (directives/MF.toml), at the last level; levels 13 to 23 which do not have them are
    // refused by missing_at_level. Plain COMS85 is refused from VC-5.0 by the file, as its page says.
    if level_of_micro_focus(given).is_none_or(|level| level >= 24) && only_up_to_level_12(&name) && !((name == "COMS85" || name == "NOCOMS85") && is_plain) {
        return Refused("which none of the 430 pages of the directives of Visual COBOL 11.0 has (HRCDRHCDIR01), nor its contents");
    }
    let release = release_of_micro_focus(given);
    if let Some(outcome) = directive_files::micro_focus().outcome(&name, &s.arguments, release) {
        return outcome_effect(outcome, s, given);
    }
    // SOURCEFORMAT counts when the source is read, and is no directive of the file.
    if let Some(effect) = source_format(s) {
        return effect;
    }
    Refused("")
}

/// [MF] Why IDXFORMAT"2" is refused (HRCDRHCDIR3N).
pub const IDXFORMAT_2: &str = "as with IDXFORMAT\"2\" ANS85, which is always in effect here, cannot be, and its page does not \
                               tell what the program then does (HRCDRHCDIR3N)";

/// [MF] Why OOCTRL(-F) is refused, the point UDI063: see [`object_controls`].
pub(crate) const OOCTRL_MINUS_F: &str = "as -F leaves the names of the methods which a program invokes in their case, for Java, and no page tells how a method of COBOL is found then";

/// [MF] Why OOCTRL(+G) is refused, the point UDI064: see [`object_controls`].
pub(crate) const OOCTRL_PLUS_G: &str = "as +G makes class data global to instances, which no page tells more of: not how names are found, nor which copy an object of a subclass reaches";

/// [MF] ALPHASTART above 255: the page takes any integer (HRCDRHCDIR15), but here the number of the first character
/// is kept in a byte, a limit of Cobaltite.
pub(crate) const ALPHASTART_ABOVE_255: &str = "as a number above 255 is not supported here: the page takes any integer (HRCDRHCDIR15), but Cobaltite does not yet count characters from it";

/// [MF] SYMBSTART above 255: the page takes any integer (HRCDRHCDIR6W), but here the number of the first position is
/// kept in a byte, a limit of Cobaltite.
pub(crate) const SYMBSTART_ABOVE_255: &str = "as a number above 255 is not supported here: the page takes any integer (HRCDRHCDIR6W), but Cobaltite does not yet count positions from it";

/// [MF] OOCTRL, "the language options for compiling native OO COBOL classes and interfaces"
/// (HRCDRHCDIR4U of Visual COBOL 8.0 and 11.0). Of the options, A (the OLE class library for
/// ActiveX controls), L (comments in the inheritance files .cls and .ins) and Q (IN and OF in the
/// verb signatures of method interface definitions, which are refused in any case) do not change
/// what a program does here. F and G are executed with their defaults, which all pages give
/// alike: +F, by which the names of methods are folded to lower case and so have no case; -G, as
/// class data global to instances is "not recommended" and kept "for compatibility with earlier
/// releases". What F and G do is told by no more than that, on the pages of OOCTRL in Object COBOL 4.1
/// (lrooxt, which has no F), Server Express 2.0 and 4.0 SP2 (cyadir, optrbl), Net Express 5.0
/// (lhooxt01) and Visual COBOL 11.0 (HRCDRHCDIR4U, HRLHLHOOXT01): -F is "for Java", whose
/// method names "are case-sensitive", and an INVOKE of a method of COBOL "must contain the
/// method-name contained in the METHOD-ID paragraph" (lrooxt of Object COBOL 4.1), of whose case
/// none tells; the class data which +G makes global is that which the class methods of the
/// format of the class body of OOCTRL(-N) reach (17.4 there). So -F and +G are refused.
/// P is kept, see `Settings::parameter_types`: the types are for COM, which a
/// program here does not reach, but +P limits the parameters to 31. W is kept, see
/// `Settings::object_working_storage`: its default is +W on the page of the directive of Visual
/// COBOL, but -W in the reference of native OO COBOL of the same version (HRLHLHOOXT01), in
/// those of Object COBOL 4.1, Net Express 3.0 to 4.0 and Server Express 2.0 (lrooxt) and in the
/// directives of Server Express 1.0 to 2.2 (cyadir).
pub(crate) fn object_controls(options: &str, policy: &crate::unspecified::Policy) -> Effect {
    let chars: Vec<char> = options.chars().collect();
    if chars.is_empty() || chars.len() % 2 != 0 {
        return Refused("as its options are each + or - and a letter");
    }
    let (mut working_storage, mut parameter_types, mut class_object) = (None, None, None);
    for pair in chars.chunks(2) {
        let on = match pair[0] {
            '+' => true,
            '-' => false,
            _ => return Refused("as its options are each + or - and a letter"),
        };
        match (pair[1].to_ascii_uppercase(), on) {
            ('A' | 'L' | 'Q', _) | ('F', true) | ('G', false) => {}
            ('P', p) => parameter_types = Some(p),
            ('W', w) => working_storage = Some(w),
            ('N', n) => class_object = Some(n),
            ('F', false) => return unsettled(crate::unspecified::registry().decide("UDI063", policy), OOCTRL_MINUS_F),
            ('G', true) => return unsettled(crate::unspecified::registry().decide("UDI064", policy), OOCTRL_PLUS_G),
            _ => return Refused("as the page has no such option"),
        }
    }
    match (working_storage, parameter_types, class_object) {
        (None, None, None) => Effect::None,
        (w, p, n) => Effect::ObjectControls(w, p, n),
    }
}
