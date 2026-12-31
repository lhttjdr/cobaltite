//! Which directives of Micro Focus hold after others, for `$IF directive SET` (HRLHLHCOMP0N): "true if the given setting
//! matches the actual directive setting; if a parameter is specified then it must also match", in any case, with the
//! hyphens as they are. The defaults are those of DIALECT"MF", which is the default of DIALECT (HRCDRHCDIR2P, B7).

use std::collections::BTreeMap;

use super::reading::{in_parentheses_together, settings};
use super::{micro_focus_dialect_at, Setting};
use crate::directive_files;

/// How a directive is set: `Err` where no page or list here settles it.
type State = Result<(bool, Option<String>), String>;

/// What a directive sets besides itself, by the part "Dependencies" of its page: the directive, `!` before it for its form
/// with NO; a parameter which it needs, if it needs one; and what it sets. After a `?` come those which it sets only when all
/// others are read, or by conditions: what holds then is not worked out here. What a dialect sets has a list of its own.
const SETS: &[(&str, Option<&str>, &str)] = &[
    ("ACU", None, r#"ACUSYNC ACUCOMMENT ACUUNDERSCORE LOCALSOURCEFORMAT MFSYNC"8" ALIGN"8 OPT" COMP5"1" COMP6"3" DISPLAY"CRT" IDENTIFIERLEN"62" NOMFCOMMENT NORESEQ SIGN"ACU" TRUNC"ACU""#),
    ("ACUOPT", None, "? ACU"),
    ("ANIM", None, "RECURSECHECK NOSCHEDULER ? OPT"),
    ("AMODE", Some("31"), r#"DATA"31""#),
    ("AMODE", Some("64"), r#"DATA"64""#),
    ("BOUND", None, "? BOUNDOPT"),
    ("CHARSET", Some("ASCII"), r#"DEFAULTBYTE"32" SIGN"ASCII" NATIVE"ASCII""#),
    ("CHARSET", Some("EBCDIC"), r#"DEFAULTBYTE"0" ? SIGN NATIVE"#),
    ("CHECK", None, "BOUND LINKCHECK PARAMCOUNTCHECK RECURSECHECK"),
    ("!CHECK", None, "NOBOUND NOLINKCHECK NOPARAMCOUNTCHECK NORECURSECHECK"),
    ("COBOL370", None, r#"DBSPACE DBCS"3" ? ANS85"#),
    ("CSI", None, "? ANIM"),
    ("DOSVS", None, "OSVS"),
    ("ECHOALL", None, "NOECHO"),
    ("ENTCOBOL", None, r#"DBSPACE DBCS"3" ? ANS85"#),
    ("ERRQ", None, "? ERRLIST"),
    ("FILETYPE", None, "? IDXFORMAT"),
    ("FLAGQ", None, "? ERRLIST"),
    ("IBMCOMP", None, "? ALIGN"),
    ("IBMMS", None, r#"DEFAULTBYTE"0" ACCEPTREFRESH"#),
    ("!INT", None, "NOANIM"),
    ("LANGLEVEL", None, "? DBCS DBSPACE"),
    ("LINECOUNT", Some("2"), "ANIM"),
    ("LIST", None, r#"FORM"60""#),
    ("!LIST", None, "? FORM SETTING SETTINGS XREF"),
    ("MF", None, "? DBCS DBSPACE"),
    ("MS", None, r#"DEFAULTBYTE"0" ACCEPTREFRESH"#),
    ("MVS", None, r#"DBSPACE DBCS"3" ? ANS85"#),
    ("NCHAR", Some("2"), "DBSPACE"),
    ("!RM", None, r#"COMP6"2" SEQUENTIAL"RECORD" TRUNC"ANSI" NOOLDINDEX OPTIONALFILE NORETRYLOCK ALIGN"8 OPT""#),
    ("ODOOSVS", None, "? ODOSLIDE"),
    ("OS390", None, r#"DBSPACE DBCS"3" ? ANS85"#),
    ("OSVS", None, "NODOSVS"),
    ("P64", None, r#"RTNCODESIZE"8" FCD3"#),
    ("!P64", None, r#"RTNCODESIZE"4""#),
    ("PC1", None, r#"DEFAULTBYTE"0" ACCEPTREFRESH"#),
    ("RM", None, "? COMP6 DISPLAY SEQUENTIAL TRUNC OLDINDEX OPTIONALFILE RETRYLOCK ALIGN SIGN COMP1"),
    ("SAA", None, r#"DBSPACE DBCS"2" ? ANS85"#),
    ("SEQCHK", None, "NORESEQ"),
    ("SOURCEENCODING", None, "? RUNTIMEENCODING"),
    ("SOURCEFORMAT", Some("FREE"), "? MFCOMMENT RESEQ SEQCHK"),
    ("SSRANGE", None, "BOUND"),
    ("VERBOSE", None, "CONFIRM"),
    ("VSC2", None, "? DBSPACE DBCS ANS85"),
    ("WB", None, "ANIM"),
    ("XOPEN", None, r#"RTNCODESIZE"4""#),
    ("XREF", None, "RESEQ"),
    ("!XREF", None, "? LIST"),
];

/// The name of a directive without hyphens, and whether it is not the form with NO.
fn bare(name: &str) -> (String, bool) {
    let name = name.replace('-', "");
    let known = |n: &str| directive_files::micro_focus().written(n).is_some_and(|(w, _)| w.replace('-', "") == n);
    let (name, on) = match name.strip_prefix("NO") {
        Some(rest) if !known(&name) && !rest.is_empty() => (rest.to_string(), false),
        _ => (name, true),
    };
    // Two names of one directive: since Visual COBOL 11.0 (HRCDRHCDIR4F), and in the lists of DIALECT (HRCDRHCDIR1W).
    let name = match name.as_str() {
        "ALTCOMMENT" => "MFCOMMENT".into(),
        "COBSTATCONV" => "COBFSTATCONV".into(),
        "DBCSOSSI" => "DBCSSOSI".into(),
        "SETTING" => "SETTINGS".into(),
        _ => name,
    };
    (name, on)
}

fn parameter(s: &Setting) -> Option<String> {
    (!s.whole.is_empty()).then(|| s.whole.join(" "))
}

/// What the directives in `text` set, one after another.
fn take(states: &mut BTreeMap<String, State>, text: &str, version: Option<&str>, in_list: bool) -> Result<(), String> {
    let all = settings(text).map_err(|rest| format!("{rest} is not understood among the directives"))?;
    let mut is_name = false;
    for s in &all {
        // After CONSTANT and DEFINE comes the name of a constant (HRCDRHCDIR24, GUID-57C303C9).
        let was_name = is_name;
        is_name = !was_name && matches!(s.name.as_str(), "CONSTANT" | "DEFINE");
        if was_name {
            continue;
        }
        let (name, on) = bare(&s.name);
        let value = parameter(s);
        if name == "DIALECT" && on {
            let dialect = value.as_deref().unwrap_or_default();
            match micro_focus_dialect_at(dialect, version) {
                Some(list) => take(states, list, version, true)?,
                None => return Err(format!("what DIALECT\"{dialect}\" sets is not known")),
            }
        }
        // The list of a dialect has all which it sets.
        for (_, needs, sets) in SETS.iter().filter(|(n, _, _)| !in_list && (n.strip_prefix('!') == Some(name.as_str())) != on && n.trim_start_matches('!') == name) {
            if needs.is_some_and(|n| value.as_deref() != Some(n)) {
                continue;
            }
            let (now, later) = sets.split_once('?').unwrap_or((sets, ""));
            for set in settings(now)? {
                let (other, on) = bare(&set.name);
                states.insert(other, Ok((on, parameter(&set))));
            }
            for other in later.split_whitespace() {
                states.insert(other.to_string(), Err(format!("{} changes {other} in a way which is not worked out for $IF", s.text)));
            }
        }
        states.insert(name, Ok((on, value)));
    }
    Ok(())
}

/// Whether `asked`, as `$IF asked SET` has it, holds after the directives in `given`, each a text as after `$SET` with the
/// files which it names in their place. `Err` with the reason where that is not known here.
pub fn is_set(given: &[String], asked: &str, version: Option<&str>) -> Result<bool, String> {
    const PAGE: &str = "HRLHLHCOMP0N";
    let asked = match settings(asked) {
        Ok(all) if all.len() == 1 => all.into_iter().next().ok_or("no directive is named")?,
        _ => return Err(format!("{asked} is not one directive ({PAGE})")),
    };
    let (name, on) = bare(&asked.name);
    let mut states = BTreeMap::new();
    take(&mut states, "DIALECT\"MF\"", version, true)?;
    for text in given {
        take(&mut states, text, version, false)?;
    }
    // "Hyphens in the directive must be specified exactly."
    let hyphens = |n: &str| n.replace("NO-", "NO").matches('-').count();
    let written = directive_files::micro_focus().written(&name).map(|(w, _)| w);
    if let Some(written) = written.filter(|w| w.replace('-', "") == name && hyphens(w) != hyphens(&asked.name)) {
        return Err(format!("{} is not {written} with its hyphens, which have to be there in $IF ({PAGE})", asked.text));
    }
    let (is_on, value) = match states.remove(&name) {
        Some(state) => state?,
        None if written.is_none() => return Err(format!("{} is not known as a directive which can be asked for ({PAGE})", asked.text)),
        None => return Err(format!("{} is not given, and its default is not known here: give it, before the source or with $SET", asked.text)),
    };
    match (is_on == on, parameter(&asked), value) {
        (false, _, _) => Ok(false),
        (true, None, _) => Ok(true),
        (true, Some(asked), Some(value)) => Ok(asked == value),
        (true, Some(_), None) => Err(format!("{} was given without a parameter, and which one it has then is not known here", asked.name)),
    }
}

/// What BINLIT in a text as after `$SET` sets last: whether b"" literals are booleans (GUID-9B910ADC).
pub fn binlit_of(text: &str) -> Option<bool> {
    let all = settings(text).ok()?;
    let last = all.iter().filter(|s| s.name.replace('-', "").eq_ignore_ascii_case("BINLIT")).next_back()?;
    parameter(last).map(|p| p.eq_ignore_ascii_case("BOOLEAN"))
}

/// The names and values of CONSTANT, or of DEFINE, in a text as after `$SET`, each with what is around the value, a quote or a
/// parenthesis, in the case in which it is written (HRCDRHCDIR24, GUID-57C303C9).
pub fn named_values(text: &str, directive: &str) -> Vec<(String, char, String)> {
    let Ok(all) = settings(text) else { return Vec::new() };
    let mut found = Vec::new();
    let mut i = 0;
    while i < all.len() {
        let together = in_parentheses_together(&all[i]);
        let is_named = together.is_none() && matches!(all[i].name.as_str(), "CONSTANT" | "DEFINE") && all[i].arguments.is_empty();
        if let Some(s) = together.as_ref().or_else(|| all.get(i + 1).filter(|_| is_named)).filter(|_| all[i].name == directive) {
            // The text of an option is its name with what follows it.
            let value: Vec<char> = s.text.chars().skip(s.name.chars().count()).collect();
            if let [around, inside @ .., _] = &value[..] {
                found.push((s.name.clone(), *around, inside.iter().collect()));
            }
        }
        i += if is_named { 2 } else { 1 };
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holds(given: &str, asked: &str) -> Option<bool> {
        is_set(&[given.to_string()], asked, None).ok()
    }

    #[test]
    fn binlit_guid_9b910adc() {
        assert_eq!(binlit_of("BINLIT\"BOOLEAN\""), Some(true));
        assert_eq!(binlit_of("binlit(boolean) NOANIM BINLIT\"NUMERIC\""), Some(false));
        assert_eq!(binlit_of("NOANIM"), None);
    }

    /// The setting which holds, with its parameter if one is asked for, in any case (HRLHLHCOMP0N).
    #[test]
    fn directives_which_hold_hrlhlhcomp0n() {
        for (given, asked, is) in [
            ("ibmcomp", "ibmcomp", true),
            ("ibmcomp", "noibmcomp", false),
            ("noibmcomp", "NOIBMCOMP", true),
            ("ibmcomp noibmcomp", "ibmcomp", false),
            ("trunc(ansi)", "TRUNC(ANSI)", true),
            ("trunc\"ansi\"", "trunc(ANSI)", true),
            ("trunc(ansi)", "TRUNC(OPT)", false),
            ("notrunc", "TRUNC(ANSI)", false),
            ("notrunc", "NOTRUNC", true),
            ("assign\"external\"", "assign", true),
            // The defaults, those of DIALECT"MF" (HRCDRHCDIRB7).
            ("", "NOMF", false),
            ("", "MF", true),
            ("", "NOIBMCOMP", true),
            ("", "TRUNC\"ANSI\"", true),
            // The name of a constant is no directive (HRCDRHCDIR24).
            ("CONSTANT IBMCOMP(1)", "IBMCOMP", false),
            // What another one sets, by its page.
            ("ECHOALL", "ECHO", false),
            ("CHECK", "BOUND", true),
            ("NOCHECK", "BOUND", false),
            ("CHARSET\"ASCII\"", "SIGN\"ASCII\"", true),
            ("DIALECT\"OSVS\"", "OSVS", true),
            ("DIALECT\"OSVS\"", "MF", false),
        ] {
            assert_eq!(holds(given, asked), Some(is), "{given}: {asked}");
        }
    }

    /// What is not known here is not guessed.
    #[test]
    fn directives_which_are_not_known_hrlhlhcomp0n() {
        for (given, asked, why) in [
            ("", "NOSUCH", "not known as a directive"),
            ("", "BOUND NOANIM", "not one directive"),
            ("RTNCODE-SIZE\"4\"", "RTNCODESIZE", "hyphens"),
            ("SOURCEFORMAT\"FREE\"", "MFCOMMENT", "changes MFCOMMENT"),
            ("CHARSET\"EBCDIC\"", "SIGN\"EBCDIC\"", "changes SIGN"),
            ("DIALECT\"NONE\"", "MF", "not known"),
            ("", "MF\"11\"", "without a parameter"),
        ] {
            let told = is_set(&[given.to_string()], asked, None).unwrap_err();
            assert!(told.contains(why), "{given}: {asked}: {told}");
        }
    }

    /// What another directive sets is written with names which this file and the lists of DIALECT have.
    #[test]
    fn names_of_what_directives_set() {
        for (name, _, sets) in SETS {
            assert!(settings(&sets.replace('?', " ")).is_ok_and(|s| !s.is_empty() && s.iter().all(|s| !s.name.contains('-'))), "{name}");
            assert!(!name.contains('-'), "{name}");
        }
    }

    #[test]
    fn named_values_hrcdrhcdir24_guid_57c303c9() {
        let of = |text: &str, d: &str| named_values(text, d).into_iter().map(|(n, c, v)| format!("{n}{c}{v}")).collect::<Vec<_>>();
        assert_eq!(of("constant N(3) /CONSTANT where \"Pc\" define 64BIT(TRUE)", "CONSTANT"), ["N(3", "WHERE\"Pc"]);
        assert_eq!(of("constant(N(3)) CONSTANT (where \"Pc\") ibmcomp", "CONSTANT"), ["N(3", "WHERE\"Pc"]);
        assert_eq!(of("constant define(3) define 64BIT(TRUE)", "DEFINE"), ["64BIT(TRUE"]);
    }
}
