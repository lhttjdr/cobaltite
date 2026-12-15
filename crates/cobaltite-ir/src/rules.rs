//! Where compilers differ in what programs do: see [`Rules`].

use cobaltite_rules::{ReturnCode, Shown};
use cobaltite_runtime::{Number, Repr, Style};

pub use cobaltite_rules::{FirstValue, Precision, RunRules as Rules};

/// How RETURN-CODE is kept.
pub(crate) fn return_code(rules: &Rules) -> Number {
    let (repr, digits) = match rules.return_code {
        ReturnCode::Binary4 => (Repr::Binary, 4),
        ReturnCode::Integer9 => (Repr::Integer, 9),
    };
    Number { repr, ..Number::counter(digits) }
}

/// How DISPLAY shows numbers.
pub fn style(rules: &Rules) -> Style {
    match rules.shown {
        Shown::Readable => Style::Readable,
        Shown::DigitsAndSign => Style::DigitsAndSign,
        Shown::MicroFocus => Style::MicroFocus,
        Shown::AsStored => Style::AsStored,
        Shown::SignInFront => Style::SignInFront,
    }
}

/// How many digits an intermediate result can have where they count.
pub(crate) fn most_digits(rules: &Rules) -> u32 {
    rules.most_digits().unwrap_or(cobaltite_runtime::MAX_DIGITS)
}

/// How an index is kept.
pub(crate) fn index(rules: &Rules) -> Number {
    let repr = match rules.return_code {
        ReturnCode::Binary4 => Repr::Native,
        ReturnCode::Integer9 => Repr::Integer,
    };
    Number { repr, ..Number::counter(9) }
}

/// What files do by these rules.
pub fn file_rules(rules: &Rules) -> cobaltite_runtime::files::FileRules {
    cobaltite_runtime::files::FileRules {
        keeps_rest_of_area: rules.keeps_rest_of_area,
        writes_without_line: rules.writes_without_line,
        has_gnucobol_statuses: rules.has_gnucobol_statuses,
        pages_have_whole_lines: rules.pages_have_whole_lines,
        report_pages_are_lines: rules.report_pages_are_lines,
        lines_of_micro_focus: rules.lines_of_micro_focus,
    }
}
