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

/// [MF] Where in a source a directive of the source can be, with the form of its arguments too: a form can have a place of
/// its own (`LIST()`).
pub(crate) fn in_source_of(name: &str, arguments: &[String], parenthesized: bool, rules: &Rules) -> InSource {
    let own = own_release(rules);
    rules.layers.directives().find_map(|d| d.says_place(name, arguments, parenthesized, own)).unwrap_or_else(|| directive_files::micro_focus().place_of(name, arguments, parenthesized, release_of_micro_focus(rules)))
}

/// [MF] The release of the rules as rule files of users know it, which may add it.
fn own_release(rules: &Rules) -> &str {
    rules.own_release.as_deref().unwrap_or_else(|| release_of_micro_focus(rules))
}

/// [MF] The page of a directive.
pub(crate) fn page_of(name: &str, rules: &Rules) -> String {
    rules.layers.directives().find_map(|d| d.page(name)).or_else(|| directive_files::micro_focus().page(name)).unwrap_or_default().to_string()
}

/// [MF] The directives with "$SET: 任意" (or "どこでも可") which count for what is compiled after a `$SET` within a program, as "a directive in a
/// later $SET counts for what is compiled after that $SET" (HHBUCHCOMP08 of Enterprise Developer 2.3), without hyphens and `NO`. What they
/// count for is what their pages name: a statement, a description of data or of a file, or a name, by `Program::settings_at` of
/// cobaltite-semantics. Those for single files are in `is_for_clauses_after`.
const COUNTS_BY_PLACE: [&str; 34] = [
    "DBSPACE", "SPZERO", "LEVEL78PREC", "BINLIT", "APOST", "QUOTE", "FPROUNDING", "ZEROLENGTHFALSE", "IGNOREEXEC", "EXITPROGRAM", "RESTRICTGOTO", "DECLARE",
    "BWZSTAR", "IOCONV", "QUAL", "QUALPROC", "RETRYLOCK", "OLDBLANKLINE", "OLDNEXTSENTENCE", "AREACHECK", "RDW", "DBCSSOSI", "HOSTNUMCOMPARE",
    "HOSTNUMMOVE", "PRESERVECASE", "INTDATE", "LITVALSIZE", "PROTOTYPE", "DISPLAY", "DEFAULTCALLS", "CURRENTDATE", "DEEDIT",
    "REMAINDER", "SWITCHTYPE",
];

/// [MF] Whether the directive, or its `NO`, is one of [`COUNTS_BY_PLACE`].
pub(crate) fn counts_by_place(name: &str) -> bool {
    let name = name.replace('-', "").to_uppercase();
    let name = name.strip_prefix("NO").unwrap_or(&name);
    COUNTS_BY_PLACE.contains(&name)
}

/// [MF] What the page of a directive which cannot be in `$SET` says, and what to do about one there which changes nothing; `None`
/// for a directive which can be in the source.
pub(crate) fn not_in_source(name: &str, can_be: InSource, rules: &Rules) -> Option<(String, &'static str)> {
    let InSource::Never(why) = can_be else { return None };
    Some(match why {
        Some(why) => (why.to_string(), ""),
        None => (format!("its page does not let it be in $SET ({})", page_of(name, rules)), ": leave it out, or give it with --directives"),
    })
}

/// [MF] Why a directive which can only be before the first line of COBOL code, "Initial", is refused after it; `None` for one
/// which can be there. The usual text has the page and its word for that (HRCDRHCDIR0X, the key to the directives of Visual
/// COBOL 11.0; lEF4ca4sYyeWktZC6C4gow of Visual COBOL 12.0).
pub(crate) fn late_initial(name: &str, can_be: InSource, rules: &Rules) -> Option<String> {
    let (why, word) = match can_be {
        InSource::Initial(why) => (why, "初期"),
        InSource::FirstLine(why) => (why, "最初の行"),
        InSource::Anywhere | InSource::BeforeProgram | InSource::Never(_) => return None,
    };
    let page = page_of(name, rules);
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
///
/// They tell only how many digits there are, not the bytes of fewer, so sizes of a rule file which are not those of the pages
/// stay. IBMCOMP and NOIBMCOMP, which tell the bytes themselves, count before the files.
pub(crate) fn intlevel(given: &Rules, is_long: bool) -> Vec<(&'static str, &'static str)> {
    let mut all = digits_by_intlevel(given, is_long);
    let [short, long] = [false, true].map(|l| digits_by_intlevel(given, l));
    all.retain(|(key, _)| {
        let is = |sizes: &[(&'static str, &'static str)]| sizes.iter().any(|(k, value)| k == key && crate::file::has_sizes(given, key, value));
        is(&short) || is(&long)
    });
    all
}

fn digits_by_intlevel(given: &Rules, is_long: bool) -> Vec<(&'static str, &'static str)> {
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
    if let Some(said) = rules.layers.directives().find_map(|d| d.says_missing_form(&s.name, value, own_release(rules))) {
        return said;
    }
    directive_files::micro_focus().missing_form(&s.name, value, release_of_micro_focus(rules))
}

/// [MF] Why a value of which no page tells whether the product has it is refused: `directives/MF.toml` names the point which
/// decides (docs/evidence/micro-focus.md#mf-values-of-ssrange-and-comp-6). `None` where the page has it, and where the policy
/// accepts it, whose notice then goes to the sink of the thread (`unspecified::note`). Only for what is given, as
/// [`value_missing_at_level`].
pub(crate) fn value_untold_at_level(s: &Setting, rules: &Rules) -> Option<String> {
    let [value] = s.whole.as_slice() else { return None };
    if rules.layers.directives().any(|d| d.says_missing_form(&s.name, Some(value), own_release(rules)).is_some()) {
        return None;
    }
    let (code, place) = directive_files::micro_focus().untold_form(&s.name, Some(value), release_of_micro_focus(rules))?;
    crate::unspecified::registry().decide(code, &rules.unspecified).noted().err().map(|refusal| refusal.with(place))
}

/// Why a directive of Micro Focus is refused at a level below the last, 24, which the rules have (see
/// [`Rules::with_syntax`]): its books do not have it, or none of the level is here (`directives/MF.toml`). The options
/// here are those of the pages of Visual COBOL 11.0, of level 24, which tell themselves what they do not support.
pub(crate) fn missing_at_level(name: &str, rules: &Rules) -> Option<&'static str> {
    if let Some(said) = rules.layers.directives().find_map(|d| d.says_missing(name, own_release(rules))) {
        return said;
    }
    directive_files::micro_focus().missing(name, release_of_micro_focus(rules))
}

/// Whether the release has this value of a directive, also by a rule file which says so.
pub(crate) fn has_value(rules: &Rules, name: &str, value: &str) -> bool {
    let of_file = rules.layers.directives().find_map(|d| d.says_missing_form(name, Some(value), own_release(rules)));
    of_file.unwrap_or_else(|| directive_files::micro_focus().missing_form(name, Some(value), release_of_micro_focus(rules))).is_none()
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

/// [MF] Whether P64 is the default where the platform is 64-bit UNIX: from level 16 on, and without a level. "In versions of Visual
/// COBOL R4 and earlier, the default working mode ... was 32-bit" (hex1742951384637 of Visual COBOL 12.0, Eclipse for UNIX), so NOP64
/// is the default there on every platform.
pub(crate) fn p64_by_platform(given: &Rules) -> bool {
    !matches!(level_of_micro_focus(given), Some(0..=15))
}

/// [MF] Whether CASE is the default of run.program-names for the level of the rules: from level 16 on, and without a level
/// (HRCDRHCDIR1R of Enterprise Developer 2.1 to 11.0 and Visual COBOL 2.3 Update 2 to 11.0; up to level 15, and for `MF` alone,
/// docs/evidence/micro-focus.md#mf-case-default). Before level 16 the page gives NOCASE.
pub(crate) fn case_is_default(given: &Rules) -> bool {
    !matches!(level_of_micro_focus(given), Some(0..=15))
}

/// Whether a rule has the value of the built-in rule files, not one of a file of the user or of a directive.
pub(crate) fn is_built_in(given: &Rules, key: &str) -> bool {
    given.known.get(key).is_none_or(|k| crate::built_in().any(|(name, _)| k.file.trim_end_matches(".toml") == name))
}

/// [MF] What P64 sets (HRCDRHCDIR92).
pub(crate) fn p64(given: &Rules) -> Vec<(&'static str, &'static str)> {
    let mut all = vec![("run.return-code", p64_return_code(given)), ("storage.address", "8"), ("storage.usage.THREAD-POINTER", "8")];
    if given.storage.procedure_pointer != Some(8) {
        all.extend([("storage.procedure-pointer", "8"), ("storage.usage.PROGRAM-POINTER", "8")]);
    }
    // It sets INTLEVEL"5" at once (cyadir of Server Express 2.0 to 5.1, HRCDRHCDIR3T of Enterprise Developer 2.1 to 2.2
    // Update 1); no page tells that NOP64 takes it back.
    if intlevel_counts(given) {
        all.extend(intlevel(given, true));
    }
    all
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

/// [MF] Why MF"11" is refused with Net Express 3.0 and 3.1.
pub(crate) const MF_11_WITHOUT_BOOK_NE_3: &str = "as it needs EARLY-RELEASE in the books of the other products of level 11 (cyadir of Server Express 1.0 to 2.2 SP1), and no book of the directives of Net Express 3.0 or 3.1 was found which would tell whether it does here";

/// [MF] What DIALECT"MF" or DIALECT"ANS85" (by its name in `directive-sets/MF.toml`) sets before level 16, by the book of the
/// product, or why it is refused; `None` from level 16 on and for the other dialects. Up to level 10 there is no DIALECT,
/// whatever its value.
pub(crate) fn old_dialect_list(dialect: &str, rules: &Rules) -> Option<Result<&'static str, &'static str>> {
    let (all, release) = (directive_sets::micro_focus(), release_of_micro_focus(rules));
    if all.has_each_dialect(release) || !all.has_lists(dialect) {
        return None;
    }
    let Some(book) = all.book(release) else {
        return Some(Err(directive_files::micro_focus().missing_form("DIALECT", Some("MF"), release).expect("directives/MF.toml has why")));
    };
    match all.untold(dialect, book) {
        Some(why) => Some(Err(why)),
        None => all.list(dialect, book).map(Ok),
    }
}

/// [MF] Whether a dialect, by its name in `directive-sets/MF.toml`, is one of the IBM mainframe: those whose pages set
/// CHARSET"EBCDIC" for an IBM compiler (HRCDRHCDIR2P; not BS2000, of Siemens).
pub(crate) fn is_mainframe_dialect(name: &str) -> bool {
    matches!(
        name,
        "OSVS" | "DOSVS" | "VSC21" | "VSC22" | "VSC23" | "VSC24" | "COBOL370" | "COBOL371" | "COBOL372" | "ENTCOBOL" | "MVS" | "OS390"
    )
}

/// [MF] The directives which reserve the words of a compiler of the IBM mainframe, each without a DIALECT (HRCDRHCDIR76, 4Y, 8N, 8L,
/// 9D, 8Y, 91).
pub(crate) const MAINFRAME_WORDS: [&str; 7] = ["VSC2", "OSVS", "DOSVS", "COBOL370", "ENTCOBOL", "MVS", "OS390"];

/// [MF] Why the dialects of the mainframe are refused at levels 11 to 15, whatever they set in the last book.
pub(crate) const MAINFRAME_DIALECT_BEFORE_16: &str = "as only the lists of 2.1 and later (HRCDRHCDIR2P) are carried out here: of what the books of \
     levels 11 to 15 say it sets (cyadir of Server Express 2.0 and 2.2 SP1, rhcdirb3 to bc of REUZE Developer 6.0d) only what the grammars read is taken";

/// [MF] The book of the dialects for the product of the rules, by the release from which on it counts; `None` where the last
/// one counts: from level 21 on, for `MF` alone, and before level 16, where DIALECT"MF" and "ANS85" follow
/// [`old_dialect_list`] and those of the mainframe are refused.
pub(crate) fn dialect_book(rules: &Rules) -> Option<&'static str> {
    directive_sets::micro_focus().changed_book(release_of_micro_focus(rules))
}

/// The name of a directive of a list without the hyphens, with its parameters as they are.
pub(crate) fn without_hyphens(item: &str) -> String {
    match item.find(['"', '(']) {
        Some(at) => item[..at].replace('-', "") + &item[at..],
        None => item.replace('-', ""),
    }
}

/// [MF] What DIALECT sets for this dialect in the book of the product of the rules: the last list
/// with what `[[differs]]` of `directive-sets/MF.toml` says of it. `None` for a dialect not known.
pub(crate) fn micro_focus_dialect_of(dialect: &str, rules: &Rules) -> Option<&'static str> {
    let all = micro_focus_dialect(dialect)?;
    let Some(book) = dialect_book(rules) else { return Some(all) };
    let name = micro_focus_dialect_name(dialect);
    static MADE: std::sync::OnceLock<std::sync::Mutex<Vec<(&'static str, &'static str, &'static str)>>> = std::sync::OnceLock::new();
    let mut made = MADE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some((.., list)) = made.iter().find(|(b, d, _)| *b == book && *d == name) {
        return Some(list);
    }
    let mut items: Vec<String> = settings(all).expect("the lists of DIALECT are directives").into_iter().map(|s| without_hyphens(&s.text)).collect();
    let change = directive_sets::micro_focus().changes(name, book);
    let name_of = |item: &str| item.split(['"', '(']).next().unwrap_or_default().to_string();
    let mut gaps = Vec::new();
    for gone in change.remove {
        if let Some(at) = items.iter().position(|i| i == gone) {
            items[at].clear();
            gaps.push((name_of(gone), at));
        }
    }
    for new in change.add {
        match gaps.iter().position(|(n, _)| *n == name_of(new)) {
            Some(g) => items[gaps.remove(g).1] = new.to_string(),
            None => items.push(new.to_string()),
        }
    }
    items.retain(|i| !i.is_empty());
    let list: &'static str = Box::leak(items.join(" ").into_boxed_str());
    made.push((book, name, list));
    Some(list)
}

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

/// What a directive does to DBSPACE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Space {
    On,
    Off,
    /// Only the default, which counts if no directive before has turned DBSPACE on or off.
    OffByDefault,
}

/// A line of [`SETS_DBCS`]: with these names (without hyphens) and one of these values, or with none where `bare` is true, a directive given to a
/// product of these levels sets DBCS to this level, 0 for NODBCS, and DBSPACE.
struct SetsDbcs {
    names: &'static [&'static str],
    bare: bool,
    values: std::ops::RangeInclusive<u8>,
    products: std::ops::RangeInclusive<u32>,
    dbcs: Option<u8>,
    space: Option<Space>,
}

const NO_VALUE: std::ops::RangeInclusive<u8> = std::ops::RangeInclusive::new(1, 0);
const EACH: std::ops::RangeInclusive<u32> = 0..=u32::MAX;
const LEVELS: &[&str] = &["MF", "MFLEVEL", "LANGLEVEL"];

/// [MF] Every directive which sets DBCS or DBSPACE, "immediately", by its page; the first line which fits counts. The pages by product are in
/// design/mf-directive-values.md, "What sets DBCS and DBSPACE". Whether a product has the directive or the value at all is told by directives/MF.toml,
/// which refuses it. DBSPACE"MIXED" is not here, as its value is a word.
const SETS_DBCS: &[SetsDbcs] = &[
    // HRCDRHCDIR2I; DBCS"2" "sets DBSPACE".
    SetsDbcs { names: &["DBCS"], bare: false, values: 2..=2, products: EACH, dbcs: Some(2), space: Some(Space::On) },
    SetsDbcs { names: &["DBCS"], bare: false, values: 1..=1, products: EACH, dbcs: Some(1), space: None },
    SetsDbcs { names: &["DBCS"], bare: false, values: 3..=3, products: EACH, dbcs: Some(3), space: None },
    SetsDbcs { names: &["NODBCS"], bare: true, values: NO_VALUE, products: EACH, dbcs: Some(0), space: None },
    // HRCDRHCDIR2J.
    SetsDbcs { names: &["DBSPACE"], bare: true, values: NO_VALUE, products: EACH, dbcs: None, space: Some(Space::On) },
    SetsDbcs { names: &["NODBSPACE"], bare: true, values: NO_VALUE, products: EACH, dbcs: None, space: Some(Space::Off) },
    // HRCDRHCDIR4J, HRCDRHCDIR8V: "2", which no value is.
    SetsDbcs { names: &["NCHAR", "JAPANESE"], bare: true, values: 2..=2, products: EACH, dbcs: None, space: Some(Space::On) },
    // HRCDRHCDIR97, which names no value.
    SetsDbcs { names: &["SAA"], bare: true, values: 0..=u8::MAX, products: EACH, dbcs: Some(2), space: Some(Space::On) },
    // VSC2 of the helps of Microsoft COBOL 4.5 and 5.0: "2" sets DBCS"1", "3" DBCS"2". From level 9 on each above 1 sets DBCS"2" (system-reference-2-44,
    // HRCDRHCDIR76). No value is "3" up to level 9 and "4" later.
    SetsDbcs { names: &["VSC2"], bare: false, values: 2..=2, products: 7..=8, dbcs: Some(1), space: Some(Space::On) },
    SetsDbcs { names: &["VSC2"], bare: true, values: 2..=4, products: EACH, dbcs: Some(2), space: Some(Space::On) },
    // HRCDRHCDIR8L, system-reference-2-33.
    SetsDbcs { names: &["COBOL370"], bare: true, values: 1..=2, products: EACH, dbcs: Some(3), space: Some(Space::On) },
    // HRCDRHCDIR9D, HRCDRHCDIR91, HRCDRHCDIR8Y; cyadir of Server Express 4.0 SP2.
    SetsDbcs { names: &["ENTCOBOL", "OS390", "MVS"], bare: true, values: NO_VALUE, products: EACH, dbcs: Some(3), space: Some(Space::On) },
    // HRCDRHCDIR7E: "4", which no value is, has "DBCS"3"".
    SetsDbcs { names: &["XOPEN"], bare: true, values: 4..=4, products: EACH, dbcs: Some(3), space: None },
    // HRCDRHCDIR4E. The pages of the levels 8 and 9 do not name DBSPACE (help of Microsoft COBOL 5.0; system-reference-2-35 and 2-38), and up to "7"
    // NODBSPACE is only the default (HRCDRHCDIR2J).
    SetsDbcs { names: LEVELS, bare: false, values: 7..=7, products: 8..=9, dbcs: Some(2), space: None },
    SetsDbcs { names: LEVELS, bare: false, values: 8..=u8::MAX, products: 8..=9, dbcs: Some(3), space: None },
    SetsDbcs { names: LEVELS, bare: false, values: 1..=6, products: 8..=9, dbcs: None, space: None },
    SetsDbcs { names: LEVELS, bare: false, values: 7..=7, products: EACH, dbcs: Some(2), space: Some(Space::OffByDefault) },
    SetsDbcs { names: LEVELS, bare: false, values: 8..=u8::MAX, products: EACH, dbcs: Some(3), space: Some(Space::On) },
    SetsDbcs { names: LEVELS, bare: false, values: 1..=6, products: EACH, dbcs: None, space: Some(Space::OffByDefault) },
];

/// The line of [`SETS_DBCS`] for a directive, by its name without hyphens in upper case and its arguments. `product`: the level of the product, `None`
/// for the latest.
fn sets_dbcs(name: &str, arguments: &[&str], product: Option<u32>) -> Option<&'static SetsDbcs> {
    let product = product.unwrap_or(u32::MAX);
    SETS_DBCS.iter().filter(|l| l.names.contains(&name) && l.products.contains(&product)).find(|l| match arguments {
        [] => l.bare,
        [value] => value.trim().parse().is_ok_and(|v: u8| l.values.contains(&v)),
        _ => false,
    })
}

/// [MF] The level of DBCS which a directive sets, 0 for NODBCS, "immediately" as another directive's dependency too ([`SETS_DBCS`]).
pub(crate) fn dbcs_by(name: &str, arguments: &[&str], product: Option<u32>) -> Option<u8> {
    sets_dbcs(name, arguments, product)?.dbcs
}

/// [MF] Whether a directive turns DBSPACE on or off ([`SETS_DBCS`]), and DBSPACE"MIXED", which turns it on. `None` if it does not change it.
/// `is_given`: a directive before has turned it on or off.
pub fn dbspace_by(name: &str, arguments: &[&str], is_given: bool, product: Option<u32>) -> Option<bool> {
    if name == "DBSPACE" && matches!(arguments, [value] if is_mixed(value)) {
        return Some(true);
    }
    match sets_dbcs(name, arguments, product)?.space? {
        Space::On => Some(true),
        Space::Off => Some(false),
        Space::OffByDefault => (!is_given).then_some(false),
    }
}

/// [MF] Whether DBSPACE is on before any directive, by the level of the product, `None` for the latest. Up to level 8 it is NODBSPACE (help of
/// Microsoft COBOL 5.0, "Default: NODBSPACE"). Level 9 is release 3.1: "The default is NCHAR(2) DBSPACE" (changes.1 of COBOL 3.2,
/// later than B2433-90046 of 1994, which has NODBSPACE). From level 10 on MF"integer" above 7 has it on (cyadir, HRCDRHCDIR2J).
pub fn dbspace_at_first(product: Option<u32>) -> bool {
    product.is_none_or(|l| l > 8)
}

/// [MF] Whether a product has CONVSPACE, by its level, `None` for the latest. The first book with it is that of level 9 (system-reference-2-34 of
/// B2433-90046, where it is the default, as in each later one: HRCDRHCDIR26); the list of directives of level 8 does not have it (help of Microsoft
/// COBOL 5.0). So the double-byte spaces of a source stay as they are up to level 8.
pub fn has_convspace(product: Option<u32>) -> bool {
    product.is_none_or(|l| l > 8)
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
    dbspace_by("MF", &[&level.to_string()], is_given, version.and_then(crate::micro_focus_level)).filter(|&on| is_told || on != is_on)
}

/// [MF] Whether the value of DBSPACE is MIXED (HRCDRHCDIR2J), with or without its quotes.
pub(crate) fn is_mixed(value: &str) -> bool {
    value.trim().trim_matches(['"', '\'']).eq_ignore_ascii_case("MIXED")
}

/// The directives which DIALECT sets for this dialect of Micro Focus, as after `$SET`, if they are
/// known, by the pages of Visual COBOL 11.0 (`directive-sets/MF.toml`). Those of the product of the rules are in
/// `micro_focus_dialect_of`, and those which the grammars read in [`micro_focus_dialect_at`].
pub(crate) fn micro_focus_dialect(dialect: &str) -> Option<&'static str> {
    directive_sets::micro_focus().dialect(dialect).map(|d| d.sets)
}

/// The directives which DIALECT sets for this dialect in the version of Micro Focus, a level or a product as after `MF:`,
/// `None` for the latest; for what the grammars do with them (reserved words, FLAG, the format, COPY). Whether the
/// dialect can be used there is told by the settings. Before level 16:
/// - MF and ANS85 by the book of the product; that of Server Express 2.2 where there is none;
/// - the others by cyadir at level 11, and from level 12 on by the pages of Enterprise Developer 2.1.
pub fn micro_focus_dialect_at(dialect: &str, version: Option<&str>) -> Option<&'static str> {
    let of = |syntax: &str| Rules::of(crate::Dialect::MicroFocus).with_syntax(syntax);
    let rules = version.map_or_else(|| Rules::of(crate::Dialect::MicroFocus), |v| of(&format!("MF:{v}")));
    let (all, release) = (directive_sets::micro_focus(), release_of_micro_focus(&rules));
    let dialect = match all.called(dialect, release).or_else(|| all.dialect(dialect)) {
        Some(known) => known.name.to_string(),
        None if dialect.eq_ignore_ascii_case("BS2000OFFLOAD") => "BS2000-OFFLOAD".to_string(),
        None => dialect.to_ascii_uppercase(),
    };
    if all.has_each_dialect(release) {
        return micro_focus_dialect_of(&dialect, &rules);
    }
    match all.list_for_grammars(&dialect, release) {
        Ok(list) => Some(list),
        Err(book) => micro_focus_dialect_of(&dialect, &of(&format!("MF:{book}"))),
    }
}

/// Whether this version of Micro Focus, `None` for the latest, has IDENTIFIERLEN, by which the words of a source are cut
/// (GUID-E0DE015B).
pub fn cuts_long_words(version: Option<&str>) -> bool {
    let rules = Rules::of(crate::Dialect::MicroFocus);
    let rules = version.map_or_else(|| rules.clone(), |v| rules.with_syntax(&format!("MF:{v}")));
    has_identifierlen(&rules)
}

fn has_identifierlen(rules: &Rules) -> bool {
    crate::directive_files::micro_focus().has("IDENTIFIERLEN", release_of_micro_focus(rules)) == Some(true)
}

impl Settings {
    /// Whether the parser cuts the words which are longer than [`Settings::identifier_length`]: [`cuts_long_words`] for the version
    /// of these rules.
    pub fn cuts_long_words(&self) -> bool {
        self.identifier_length.is_some() && has_identifierlen(&self.rules)
    }
}

/// The name in `directive-sets/MF.toml` of a dialect which [`micro_focus_dialect`] knows.
pub(crate) fn micro_focus_dialect_name(dialect: &str) -> &'static str {
    directive_sets::micro_focus().dialect(dialect).map_or("", |d| d.name)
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
        ("part_checks", SettingValue::Text("off")) => Some(Effect::PartChecks { empty: false, ends: false, bounds: false }),
        ("part_checks", SettingValue::Text("positive")) => Some(Effect::PartChecks { empty: false, ends: false, bounds: true }),
        ("part_checks", SettingValue::Text("inside")) => Some(Effect::PartChecks { empty: false, ends: true, bounds: true }),
        ("part_checks", SettingValue::Text("inside-or-empty")) => Some(Effect::PartChecks { empty: true, ends: true, bounds: true }),
        ("area_check", SettingValue::Bool(b)) => Some(Effect::AreaCheck(b)),
        ("binary_literals_are_boolean", SettingValue::Bool(b)) => Some(Effect::BinaryLiterals(b)),
        ("current_date", SettingValue::Text("MMDDYY")) => Some(Effect::CurrentDate(CurrentDate::MonthFirst)),
        ("current_date", SettingValue::Text("DDMMYY")) => Some(Effect::CurrentDate(CurrentDate::DayFirst)),
        ("current_date", SettingValue::Text("MMDDYYYY")) => Some(Effect::CurrentDate(CurrentDate::MonthFirstLongYear)),
        ("current_date", SettingValue::Text("DDMMYYYY")) => Some(Effect::CurrentDate(CurrentDate::DayFirstLongYear)),
        ("synchronizes_groups", SettingValue::Bool(b)) => Some(Effect::SynchronizesGroups(b)),
        ("byte_mode_move", SettingValue::Bool(b)) => Some(Effect::ByteModeMove(b)),
        ("checks_bounds", SettingValue::Bool(b)) => Some(Effect::Bounds(b)),
        ("cuts_subscripts", SettingValue::Bool(b)) => Some(Effect::CutsSubscripts(b)),
        ("call_names_cut", SettingValue::Bool(false)) => Some(Effect::CallNamesCut(None)),
        ("checks_keys", SettingValue::Bool(b)) => Some(Effect::KeyCheck(b)),
        ("checks_parameter_count", SettingValue::Bool(b)) => Some(Effect::ParameterCountCheck(b)),
        ("cics_ecm", SettingValue::Text("none")) => Some(Effect::CicsEcm(None)),
        ("clears_after_write", SettingValue::Bool(b)) => Some(Effect::ClearAfterWrite(b)),
        ("comma_in_data", SettingValue::Text(t)) => Some({ let (xml, json) = comma_in_data(t); Effect::CommaInData(xml, json) }),
        ("comma_in_subscripts", SettingValue::Bool(b)) => Some(Effect::CommaInSubscripts(b)),
        ("command_line_linkage", SettingValue::Bool(b)) => Some(Effect::CommandLineLinkage(b)),
        ("comp_overflow_undefined", SettingValue::Bool(b)) => Some(Effect::CompOverflow(b)),
        ("constants_in_normal_order", SettingValue::Bool(b)) => Some(Effect::ConstantsInNormalOrder(b)),
        ("converts_file_status", SettingValue::Bool(b)) => Some(Effect::ConvertsFileStatus(b)),
        ("hostfd", SettingValue::Bool(b)) => Some(Effect::HostFd(b)),
        ("indd", SettingValue::Bool(false)) => Some(Effect::InDd(None)),
        ("outdd", SettingValue::Bool(false)) => Some(Effect::OutDd(None)),
        ("display_sign", SettingValue::Text("compat")) => Some(Effect::DisplaySign(DisplaySign::Compat)),
        ("display_sign", SettingValue::Text("sep")) => Some(Effect::DisplaySign(DisplaySign::Sep)),
        ("display_sign", SettingValue::Text("rocket")) => Some(Effect::DisplaySign(DisplaySign::Rocket)),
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
        ("de_edit_ignores_picture", SettingValue::Bool(b)) => Some(Effect::DeEditIgnoresPicture(b)),
        ("ignores_cancel", SettingValue::Bool(b)) => Some(Effect::IgnoreCancel(b)),
        ("ignores_exec", SettingValue::Bool(b)) => Some(Effect::IgnoreExec(b)),
        ("init_by_type", SettingValue::Bool(b)) => Some(Effect::InitByType(b)),
        ("init_pointers_given", SettingValue::Bool(b)) => Some(Effect::InitializePointers(b)),
        ("initial_one", SettingValue::Bool(true)) => Some(Effect::InitialOne),
        ("iso_switches", SettingValue::Bool(b)) => Some(Effect::IsoSwitches(b)),
        ("length_from_catalog", SettingValue::Bool(b)) => Some(Effect::LengthFromCatalog(b)),
        ("maps_names", SettingValue::Bool(b)) => Some(Effect::MapNames(b)),
        ("executable_has_program_id", SettingValue::Bool(b)) => Some(Effect::ExecutableHasProgramId(b)),
        ("program_id_comment", SettingValue::Bool(b)) => Some(Effect::ProgramIdComment(b)),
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
        ("synchronizes_up_to", SettingValue::Int(n)) => Some(Effect::SynchronizesUpTo(u64::from(byte(n)))),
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
            | "flags.term_page" | "flags.rw_hard_page" | "accept_refresh" | "acu" | "area_check"
            | "binary_literals_are_boolean" | "current_date" | "synchronizes_groups" | "byte_mode_move" | "call_names_cut" | "checks_bounds" | "cuts_subscripts" | "de_edit_ignores_picture" | "checks_keys" | "checks_parameter_count"
            | "cics_ecm" | "clears_after_write" | "comma_in_data" | "comma_in_subscripts" | "command_line_linkage"
            | "comp_overflow_undefined" | "constants_in_normal_order" | "converts_file_status" | "declare_in_local_storage" | "default_returning_first"
            | "detects_locks" | "display_at" | "display_sign" | "displays_on_crt" | "exit_program_goes_back" | "external_indexes" | "fast_init"
            | "file_share" | "file_type" | "flag" | "flag_as" | "flag_cd" | "flag_std" | "folds_call_names"
            | "host_num_compare" | "host_num_move" | "hostfd" | "indd" | "outdd" | "ignores_cancel" | "ignores_exec" | "init_by_type" | "init_pointers_given"
            | "initial_one" | "iso_switches" | "length_from_catalog" | "maps_names" | "executable_has_program_id" | "program_id_comment" | "mf_alone" | "ms" | "n_is_dbcs"
            | "names_printer_files" | "native_ebcdic" | "native_floats" | "next_sentence_continues" | "no_mf" | "old_blank_line"
            | "open_esql" | "osvs" | "part_checks" | "perform_depth" | "preserves_case" | "print_extension" | "record_words" | "restricts_go_to" | "retries_locks"
            | "return_code_comp5" | "rm" | "rm_file_errors" | "rounds_after_floating" | "runtime_encoding"
            | "sequential_advancing" | "sequential_lines" | "shares_files" | "sign_discard" | "source_encoding" | "spaces_zero"
            | "sticky_linkage" | "sticky_perform" | "synchronizes_up_to" | "tab_stop" | "traces" | "write_locks" | "writes_through" | "zero_length_false"
    )
}

/// [MF] The file of INDD or OUTDD (HRCDRHCDIR3O, 4Z), as the directive tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatementFile {
    pub name: String,
    /// The length of its records, `None` where the directive does not tell it.
    pub size: Option<usize>,
    /// L, the default: it is line sequential; else R, record sequential.
    pub is_lines: bool,
    /// The character set of the file up to level 12, A, the default, or E (cyadir); `None` where the directive has none.
    pub characters: Option<char>,
}

impl StatementFile {
    /// Of a directive which [`file_of_statement`] took, such as `INDD"SYSIN 80 R"`, where a plain one has the name `default`.
    pub fn of(directive: &str, default: &str, rules: &Rules) -> StatementFile {
        let value = directive.find(['"', '\'', '(']).map_or("", |at| &directive[at..]);
        let mut parts = value.trim_matches(['"', '\'', '(', ')', ' ']).split_whitespace();
        let name = parts.next().unwrap_or(default).to_string();
        let size = parts.next().and_then(|n| n.parse().ok());
        let is_lines = parts.next().is_none_or(|kind| kind.eq_ignore_ascii_case("L"));
        let has_characters = rules.mf_level().is_some_and(|level| level <= 12);
        let characters = has_characters.then(|| parts.next().and_then(|c| c.chars().next()).map_or('A', |c| c.to_ascii_uppercase()));
        StatementFile { name, size, is_lines, characters }
    }
}

/// Whether the value of INDD or OUTDD is right: the name of the file, the size of its records and L or R (HRCDRHCDIR3O, 4Z).
/// Up to level 12 also A or E, the character set (cyadir of Object COBOL 4.1 and Server Express 1.0 to 2.2 SP1). The page of
/// INDD has only the name from REUZE Developer 6.0d to 2.3 Update 1. The dialects of 2.2 Update 2 to 2.3 Update 1 set the size and the
/// kind all the same (HRCDRHCDIRB5); those of 2.1 to 2.2 Update 1 set INDD without a value, so there only the name is taken.
fn file_of_statement(s: &Setting, given: &Rules) -> Result<(), &'static str> {
    let Some(value) = s.argument() else { return if s.arguments.is_empty() { Ok(()) } else { Err("as it has one value (HRCDRHCDIR3O, HRCDRHCDIR4Z)") } };
    let parts: Vec<&str> = value.split_whitespace().collect();
    let has_characters = given.mf_level().is_some_and(|level| level <= 12);
    let is_right = match parts.as_slice() {
        [] => false,
        [_, rest @ ..] => {
            rest.len() <= 2 + has_characters as usize
                && rest.first().is_none_or(|size| size.parse::<u32>().is_ok_and(|n| n > 0))
                && rest.get(1).is_none_or(|kind| matches!(kind.to_ascii_uppercase().as_str(), "L" | "R"))
                && rest.get(2).is_none_or(|characters| matches!(characters.to_ascii_uppercase().as_str(), "A" | "E"))
        }
    };
    let has_only_name = s.name.eq_ignore_ascii_case("INDD") && given.mf_level().is_some_and(|level| (14..=17).contains(&level));
    match is_right {
        true if has_only_name && parts.len() > 1 => Err("as up to 2.2 Update 1 its value is only the name of the file (HRCDRHCDIR3O)"),
        true => Ok(()),
        false => Err("as its value is the name of a file, then the size of its records, a number, and then L or R (HRCDRHCDIR3O, HRCDRHCDIR4Z)"),
    }
}

/// The forms of `directives/MF.toml` whose effect computes in Rust, by the code which they name.
pub(crate) fn by_code(code: &str, s: &Setting, given: &Rules) -> Effect {
    match code {
        "default-calls" => match call_convention_of_micro_focus(s.argument().unwrap_or_default(), given) {
            Ok(first) => Effect::DefaultCalls(Some(first)),
            Err(why) => Refused(why),
        },
        "file-of-accept" | "file-of-display" => match file_of_statement(s, given) {
            Err(why) => Refused(why),
            Ok(()) if code == "file-of-accept" => Effect::InDd(Some(s.text.clone())),
            Ok(()) => Effect::OutDd(Some(s.text.clone())),
        },
        // GNT, INT and OBJ (HRCDRHCDIR3I, HRCDRHCDIR3R): the name of the file with its letters.
        "executable-file" => {
            let value = s.text.find(['"', '\'', '(']).map_or("", |at| s.text[at..].trim_matches(['"', '\'', '(', ')', ' ']));
            Effect::ExecutableFile(s.name.clone(), Some(value.to_string()).filter(|v| !v.is_empty()))
        }
        "no-executable-file" => Effect::ExecutableFile(s.name.trim_start_matches("NO").to_string(), None),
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
            if matches!(given.storage.comp, Some(crate::Comp::Display | crate::Comp::Packed | crate::Comp::Unpacked | crate::Comp::Decimal)) {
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
        "copy-dir" => {
            let folder = s.argument().unwrap_or_default();
            if folder.contains('$') {
                Refused("with a $ in it, as its page does not tell whether an environment variable can be its parameter, which the page of COPYPATH forbids there (nge1742953117033, mtq1742953117195): write the folder itself")
            } else {
                match crate::directives::copy_path_parts(folder, None, given.platform) {
                    (parts, None) if parts.len() == 1 && !parts[0].trim().trim_matches(['"', '\'']).trim().is_empty() => Effect::None,
                    (parts, None) if parts.len() == 1 => Refused("without a folder, as its page has one (nge1742953117033); NOCOPYDIR empties the list"),
                    _ => Refused("with a list, as it \"Specifies a single directory\" (nge1742953117033): write one COPYDIR for each folder, in their order, and a folder whose name has a ; or : in quotes"),
                }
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
        "p64" => rules(&p64(given)),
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
            let all = directive_sets::micro_focus();
            if is_mainframe_dialect(micro_focus_dialect_name(dialect)) && !all.has_each_dialect(release_of_micro_focus(given)) {
                return Refused(MAINFRAME_DIALECT_BEFORE_16);
            }
            if let Some(why) = dialect_book(given).and_then(|book| all.untold(micro_focus_dialect_name(dialect), book)) {
                return Refused(why);
            }
            if let Some(called) = all.called(dialect, release_of_micro_focus(given)) {
                return Effect::Dialect(called.name, micro_focus_dialect_of(called.name, given).unwrap_or_default());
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
        "alphabet-start" | "assign-printer" | "checkrefmod" | "cics-ecm" | "comp-binary" | "comp-unpacked" | "copy-dir" | "copy-ext"
            | "copy-path" | "currency-sign" | "default-calls" | "defaultbyte" | "display-at" | "displaypicu" | "flag"
            | "flag-as" | "flag-std" | "ibmcomp" | "executable-file" | "no-executable-file" | "file-of-accept" | "file-of-display" | "identifier-len" | "idxformat" | "intlevel" | "litval-size"
            | "method-default" | "mf-level" | "no-cobol370" | "no-ibmcomp" | "no-p64" | "ooctrl" | "p64"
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
    // One which only a rule file of the user has.
    if let Some(outcome) = given.layers.directives().find_map(|d| d.outcome(&name, &s.arguments, s.parenthesized, own_release(given))) {
        return outcome_effect(outcome, s, given);
    }
    // FLAGCD and the others which are in the books of the directives up to level 12 only (cyadir of Object
    // COBOL 4.1 and Server Express 1.0 to 4.0 SP2), and not in the contents of Visual COBOL and Enterprise
    // Developer 5.0 to 11.0 (directives/MF.toml), at the last level; levels 13 to 23 which do not have them are
    // refused by missing_at_level. Plain COMS85 is refused from VC-5.0 by the file, as its page says. Where the file of a
    // user says that the release has one, it does what it did up to level 12.
    let is_said_to_be_there = given.layers.directives().find_map(|d| d.says_missing(&name, own_release(given))) == Some(None);
    if !is_said_to_be_there && level_of_micro_focus(given).is_none_or(|level| level >= 24) && only_up_to_level_12(&name) && !((name == "COMS85" || name == "NOCOMS85") && is_plain) {
        return Refused("which none of the 430 pages of the directives of Visual COBOL 11.0 has (HRCDRHCDIR01), nor its contents");
    }
    let release = release_of_micro_focus(given);
    if let Some(outcome) = directive_files::micro_focus().outcome(&name, &s.arguments, s.parenthesized, release) {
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
