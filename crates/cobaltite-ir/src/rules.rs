//! Where compilers differ in what programs do: see [`Rules`].

use cobaltite_rules::{ReturnCode, Surroundings};
use cobaltite_runtime::{Number, Repr};

pub use cobaltite_rules::{DivisionByZero, FirstValue, IntoWithVarying, MissingForUpdate, Precision, RestOfArea, RunRules as Rules};

/// How RETURN-CODE is kept. For Micro Focus it is COMP in the size of RTNCODE-SIZE, with the highest byte
/// first (HRCDRHCDIR5S), and COMP-5 with RTNCODE-TYPE"COMP5" (`is_comp5`; GUID-A34A0AD2 of Visual COBOL
/// 11.0), in the order of the machine: a program which gets it BY REFERENCE sees its bytes. As COMP-5 it
/// holds in 2 bytes what they do, with TRUNC too. In 4 and 8 bytes it holds that in either case.
pub(crate) fn return_code(rules: &Rules, is_comp5: bool) -> Number {
    let is_micro_focus = rules.surroundings == Surroundings::MicroFocus;
    let is_little = rules.is_little_endian && (is_comp5 || !is_micro_focus);
    let (repr, digits) = match rules.return_code {
        ReturnCode::Binary4 if is_micro_focus && is_comp5 => (Repr::Native { is_little }, 4),
        // For Micro Focus it is S9(4) COMP with RTNCODE-SIZE"2" (HRCDRHCDIR5S), which holds what its
        // bytes do without TRUNC.
        ReturnCode::Binary4 if is_micro_focus && !rules.cuts_binaries => (Repr::WholeBinary, 4),
        ReturnCode::Binary4 => (Repr::Binary, 4),
        ReturnCode::Integer9 => (Repr::Integer { is_little }, 9),
        // RTNCODE-SIZE"8": PIC S9(18) COMP in 8 bytes (HRCDRHCDIR5S).
        ReturnCode::Integer18 => (Repr::Integer { is_little }, 18),
    };
    Number { repr, ..Number::counter(digits) }
}

/// How SORT-RETURN is kept. For Micro Focus it is S9(4) COMP whatever size RETURN-CODE has
/// (HRLHLHCLANU020, and lrclan of Net Express 3.0 to 4.0, Mainframe Express 2.5 and 3.0, Object COBOL
/// 4.1): note 5 of the page, on XOPEN, RTNCODE-SIZE and RTNCODE-TYPE, is on RETURN-CODE alone. As
/// COMP it holds 4 digits with TRUNC, without TRUNC what its 2 bytes do. The others keep it as
/// RETURN-CODE.
pub(crate) fn sort_return(rules: &Rules, is_comp5: bool) -> Number {
    match rules.surroundings {
        Surroundings::MicroFocus => {
            let repr = if rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary };
            Number { repr, ..Number::counter(4) }
        }
        _ => return_code(rules, is_comp5),
    }
}

pub use cobaltite_runtime::statements::style;

/// How many digits an intermediate result can have where they count.
pub(crate) fn most_digits(rules: &Rules) -> u32 {
    rules.most_digits().unwrap_or(cobaltite_runtime::MAX_DIGITS)
}

/// How an index is kept. In 2 bytes, as with OLDINDEX of Micro Focus, it is a binary subscript of 16
/// bits, up to 65535 (HRCDRHCDIR4P).
pub(crate) fn index(rules: &Rules, bytes: Option<u64>) -> Number {
    let repr = match rules.return_code {
        ReturnCode::Binary4 => Repr::Native { is_little: rules.is_little_endian },
        ReturnCode::Integer9 | ReturnCode::Integer18 => Repr::Integer { is_little: rules.is_little_endian },
    };
    match bytes {
        Some(2) => Number { repr: Repr::Native { is_little: rules.is_little_endian }, signed: false, ..Number::counter(4) },
        _ => Number { repr, ..Number::counter(9) },
    }
}

/// [MF] What IDXFORMAT of a program with these rules is against that of the file handler configuration file.
pub(crate) fn against_handler(index_format: Option<u8>, rules: &cobaltite_rules::Rules) -> cobaltite_runtime::handler::Directive {
    use cobaltite_rules::HandlerEntries;
    use cobaltite_runtime::handler::Directive;
    let Some(format) = index_format else { return Directive::None };
    match rules.mf_handler_entries() {
        HandlerEntries::AfterDirectivesButZero if format == 0 => Directive::IsZero,
        HandlerEntries::AfterDirectives | HandlerEntries::AfterDirectivesButZero => Directive::Wins,
        HandlerEntries::BeforeDirectives => Directive::Loses,
        HandlerEntries::Untold => Directive::Untold,
    }
}

/// [MF] What KEYCHECK=ON of the file handler configuration file is against NOKEYCHECK of a program with these rules. Only the page of Server Express
/// names all entries; that of Object COBOL 4.1 and those of Enterprise Developer and Visual COBOL speak of IDXFORMAT alone.
pub(crate) fn key_check_of_handler(checks_keys: bool, rules: &cobaltite_rules::Rules) -> cobaltite_runtime::handler::KeyCheck {
    use cobaltite_runtime::handler::KeyCheck;
    match rules.mf_handler_entries() {
        _ if checks_keys => KeyCheck::Same,
        cobaltite_rules::HandlerEntries::BeforeDirectives => KeyCheck::Wins,
        _ => KeyCheck::Untold,
    }
}

/// [MF] What NOKEYCHECK of a program with these rules does.
pub(crate) fn unchecked_as(rules: &cobaltite_rules::Rules) -> cobaltite_runtime::keyed::UncheckedKeys {
    match rules.mf_unchecked_keys() {
        cobaltite_rules::UncheckedKeys::AtUse => cobaltite_runtime::keyed::UncheckedKeys::AtUse,
        cobaltite_rules::UncheckedKeys::AtOpen => cobaltite_runtime::keyed::UncheckedKeys::AtOpen,
    }
}

/// [MF] A file which some statement of the run opens, for the check of the file handler configuration file when the run starts.
pub struct HandledFile {
    /// The program which describes it first, whose policy decides UFI050, UFI051 and UFI062, and the file there.
    pub program: usize,
    pub file: crate::FileId,
    pub kind: cobaltite_runtime::handler::FileKind,
    /// For an indexed file, as `key_check`.
    pub directive: cobaltite_runtime::handler::Directive,
    pub key_check: cobaltite_runtime::handler::KeyCheck,
}

/// [MF] Those of all programs of a run, each once, in the order of the programs. An EXTERNAL file which one program opens is opened for each
/// program which describes it, and is refused if it is for one of them, so it has the least of the directives and the greatest of the key
/// checks: no page tells which program's directive it is opened with (HRCDRHCDIR3N, HRLHLHPDF409). It has the name of the first program which
/// describes it. A GLOBAL file is that of the program around: `parents` has for each program the one which contains it.
pub fn handled_files(programs: &[&crate::Program], parents: &[Option<usize>]) -> Vec<HandledFile> {
    use cobaltite_runtime::handler::{Directive, FileKind, KeyCheck};
    let ids = || programs.iter().enumerate().flat_map(|(i, p)| (0..p.files.len()).map(move |id| (i, id)));
    let mut opened = std::collections::BTreeMap::new();
    for (i, id) in ids() {
        let f = &programs[i].files[id];
        // The work file of SORT is not opened.
        if f.is_for_sort {
            continue;
        }
        let (i, id) = match f.outer {
            Some((up, theirs)) => ((0..up).fold(i, |x, _| parents[x].expect("there are as many")), theirs),
            None => (i, id),
        };
        let of = &programs[i].files[id];
        let first = ids().find(|&(j, g)| crate::externals::is_same_file(programs[i], of, &programs[j].files[g])).unwrap_or((i, id));
        let entry = opened.entry(first).or_insert((false, Directive::Wins, KeyCheck::Same, FileKind::Fixed));
        entry.0 |= f.is_opened;
        if let Some(k) = f.keyed.as_ref().filter(|k| !k.keys.is_empty()) {
            entry.1 = entry.1.min(k.against_handler);
            entry.2 = entry.2.max(k.key_check_of_handler);
        }
        entry.3 = entry.3.max(FileKind::of(of.organization, of.keyed.as_ref().map(|k| !k.keys.is_empty())));
    }
    let is_opened = opened.into_iter().filter(|(_, (is_opened, ..))| *is_opened);
    is_opened.map(|((program, file), (_, directive, key_check, kind))| HandledFile { program, file, kind, directive, key_check }).collect()
}

/// What a file of the program `p` is, for opening it, with the policy of `p` for behaviour no manual settles, which an
/// OPEN refused when it happens asks (URR054, URR055).
pub fn shape(f: &crate::File, p: &crate::Program) -> cobaltite_runtime::connection::Shape {
    let rules = &p.rules;
    let keyed = f.keyed.as_ref().map(|k| cobaltite_runtime::connection::KeyedShape {
        access: k.access,
        unchecked_keys: !k.checks_keys,
        edition: k.edition,
        index_format_directive: k.against_handler,
        key_check_of_handler: k.key_check_of_handler,
        is_rm_cobol: k.index_format == Some(cobaltite_runtime::connection::RM_COBOL),
        is_opened: k.is_opened,
        records_keys: !k.keys.is_empty() && matches!(f.mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. }),
        unchecked_as: k.unchecked_as,
        asks_for_key_check: k.asks_for_key_check,
        unspecified: p.unspecified.clone(),
        keys: k.keys.clone(),
        digits: match k.number.as_ref().map(|n| &*n.kind) {
            Some(cobaltite_runtime::Kind::Number(n)) => Some(n.digits),
            _ => None,
        },
    });
    cobaltite_runtime::connection::Shape {
        organization: f.organization,
        largest: f.record.size,
        smallest: f.smallest,
        fits: f.fits,
        is_optional: f.is_optional,
        is_optional_for_update: rules.missing_for_update == cobaltite_rules::MissingForUpdate::Created,
        is_not_optional: f.is_not_optional,
        rules: cobaltite_runtime::files::FileRules {
            has_micro_focus_statuses: matches!(f.mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. }),
            names_as_written: matches!(f.mapping, cobaltite_runtime::files::Mapping::AsWritten),
            cuts_longer: f.cuts_longer,
            ..file_rules(rules, f.windows)
        },
        keyed,
        is_opened: f.is_opened,
        unspecified: p.unspecified.clone(),
        writes_through: f.writes_through,
        one_path: match f.mapping {
            cobaltite_runtime::files::Mapping::MicroFocus { version, .. } => Some(cobaltite_runtime::one_path::OnePath {
                is_told: version.looks_at_one_path(),
                shares: vec![f.shares_file],
                locks: f.record_locks.into_iter().collect(),
                is_lines: f.organization == cobaltite_runtime::files::Organization::Lines,
                policy: p.unspecified.clone(),
            }),
            _ => None,
        },
        gnucobol: rules.has_gnucobol_statuses.then(|| p.unspecified.clone()),
        one_writer: f.keyed.as_ref().and_then(|_| one_writer(f, rules)),
    }
}

/// What an OPEN of a relative or indexed file gives which another run has open: 61 is that of cobc 3.2, and 93, "Resource unavailable", that of Enterprise
/// COBOL for all files but QSAM (Language Reference 6.5, p. 312). None for a file of Micro Focus, which has [`cobaltite_runtime::one_path::OnePath`].
fn one_writer(f: &crate::File, rules: &Rules) -> Option<cobaltite_runtime::connection::OneWriter> {
    use cobaltite_runtime::files::Mapping;
    let refused = match f.mapping {
        Mapping::MicroFocus { .. } => return None,
        _ if rules.has_gnucobol_statuses => Some(*b"61"),
        Mapping::Allocated(_) => Some(*b"93"),
        // `AsWritten` only with rules of a user: relative and indexed files of Hitachi are refused before.
        Mapping::ByName | Mapping::AsWritten => None,
    };
    Some(cobaltite_runtime::connection::OneWriter { refused, has_one_store: !rules.has_gnucobol_statuses })
}

/// What files do by these rules, on Windows or UNIX as `windows` tells (`None`: not told).
pub fn file_rules(rules: &Rules, windows: Option<bool>) -> cobaltite_runtime::files::FileRules {
    cobaltite_runtime::files::FileRules {
        keeps_rest_of_area: rules.keeps_rest_of_area(),
        writes_without_line: rules.writes_without_line,
        has_gnucobol_statuses: rules.has_gnucobol_statuses,
        // By the file, see `shape`.
        has_micro_focus_statuses: false,
        names_as_written: false,
        cuts_longer: false,
        pages_have_whole_lines: rules.pages_have_whole_lines,
        report_pages_are_lines: rules.report_pages_are_lines(),
        lines_of_micro_focus: rules.lines_of_micro_focus,
        windows,
    }
}
