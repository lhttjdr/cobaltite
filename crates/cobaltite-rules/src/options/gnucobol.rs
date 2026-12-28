//! Part of `options.rs`: the options of GnuCOBOL (docs/execution/semantic-rules.md).

#[allow(unused_imports)]
use super::*;

/// Suboptions of which none may be unknown: `'DEBUG,FLAG(I)'`
pub(crate) fn only(s: &Setting, known: &[&str]) -> Effect {
    let mut words = s.arguments.iter().flat_map(|a| parts(a));
    let is_known = |w: String| without_no(w.split('(').next().unwrap_or_default(), known);
    if words.all(is_known) { Effect::None } else { Refused("") }
}

/// Found out with cobc 3.2, see docs/dialects/compatibility/README.md: it takes any name, and those which it
/// does not know have no effect, such as TRUNC. Hyphens in a name do not matter.
pub(crate) fn gnucobol(s: &Setting, rules: &Rules) -> Effect {
    let measured = |all: &[(&'static str, &'static str)]| Effect::Rules(all.to_vec(), Evidence::Measured);
    match (s.name.replace('-', "").as_str(), s.argument()) {
        ("ASSIGN", Some("DYNAMIC")) => measured(&GNUCOBOL_ASSIGN_DYNAMIC),
        ("ASSIGN", Some("EXTERNAL")) => measured(&GNUCOBOL_ASSIGN_EXTERNAL),
        ("ASSIGN", _) => Refused(""),
        ("ODOSLIDE", _) => measured(&[("storage.after-variable-table", "\"moves-as-gnucobol\"")]),
        // Then there cannot be anything after such a table.
        ("NOODOSLIDE", _) if rules.storage.after_variable_table.is_none() => Effect::None,
        ("NOODOSLIDE", _) => measured(&[("storage.after-variable-table", "\"stays\"")]),
        ("COMP1", Some("FLOAT")) => measured(&[("storage.comp-1", "\"float\"")]),
        ("COMP1", Some("BINARY")) => measured(&[("storage.comp-1", "\"binary-short\"")]),
        ("COMP1", _) => Refused("which cobc 3.2 does not take"),
        // The parser does these, see Dialect::set_words in cobaltite-grammars.
        ("ADDRSV" | "ADDSYN" | "MAKESYN" | "OVERRIDE", _) => Effect::None,
        ("REMOVE", _) => Refused(GNUCOBOL_REMOVE),
        // Measured with cobc 3.2 (-C): CALLFH alone and CALLFH"EXTFH", in upper case, give the same code as
        // no CALLFH, so its own file handling; any other name, "extfh" too, is a program which each file
        // statement calls with an opcode and an FCD3 (cob_extfh_open and the like). The manual has only
        // "-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module".
        ("CALLFH", _) if s.arguments.is_empty() => Effect::None,
        ("CALLFH", Some("EXTFH")) if s.text.contains("EXTFH") => Effect::None,
        ("CALLFH", _) => Refused(GNUCOBOL_CALLFH),
        _ => Effect::None,
    }
}

/// Why REMOVE is refused for GnuCOBOL: cobc 3.2 aborts for any `$SET REMOVE`, with status 127 and no message on
/// Windows (MSYS2) and with a floating point exception on Linux,
/// also with -std=mf or ibm and a word which is not reserved, so there is no program to compare with, and
/// the GnuCOBOL 3.2 manual does not describe it (only -fno-reserved=word).
pub(crate) const GNUCOBOL_REMOVE: &str = "with which cobc 3.2 does not compile anything: it aborts (status 127 on Windows, a floating point exception on Linux), \
                               also for a word which is not reserved, and the GnuCOBOL 3.2 manual does not describe it \
                               (it has -fno-reserved=word); see docs/evidence/README.md";

/// Why CALLFH with the name of a handler is refused for GnuCOBOL (see `gnucobol`).
pub(crate) const GNUCOBOL_CALLFH: &str = "with a handler other than EXTFH, as files are handled here, not by a program which each file \
                               statement calls with an FCD3 (measured with cobc 3.2; the GnuCOBOL 3.2 manual tells only \
                               \"-fcallfh=name specifies name to be used for I/O as external provided EXTFH interface module\")";

pub(crate) const ASSIGN_DYNAMIC: [(&str, &str); 2] = [("names.assign-to-items", "true"), ("run.files.assigned-name", "\"item-or-name\"")];

pub(crate) const ASSIGN_EXTERNAL: [(&str, &str); 2] = [("names.assign-to-items", "false"), ("run.files.assigned-name", "\"after-last-hyphen\"")];

/// Measured with cobc 3.2: with ASSIGN"EXTERNAL" the name in an ASSIGN clause is not made an item,
/// and with ASSIGN"DYNAMIC" it is if it is not declared.
pub(crate) const GNUCOBOL_ASSIGN_DYNAMIC: [(&str, &str); 3] = [ASSIGN_DYNAMIC[0], ASSIGN_DYNAMIC[1], ("names.assign-defines-items", "true")];

pub(crate) const GNUCOBOL_ASSIGN_EXTERNAL: [(&str, &str); 3] = [ASSIGN_EXTERNAL[0], ASSIGN_EXTERNAL[1], ("names.assign-defines-items", "false")];
