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
        // What differs from this one is refused.
        Shown::DigitsAndSign | Shown::OnlyDigits => Style::DigitsAndSign,
        Shown::AsStored => Style::AsStored,
    }
}

/// How an index is kept.
pub(crate) fn index(rules: &Rules) -> Number {
    let repr = match rules.return_code {
        ReturnCode::Binary4 => Repr::Native,
        ReturnCode::Integer9 => Repr::Integer,
    };
    Number { repr, ..Number::counter(9) }
}
