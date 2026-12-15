//! The rules of compilers which have nothing for them in Java yet. What needs
//! one of them is refused with the name of the rule. The others are followed
//! where they matter.

use cobaltite_ir as ir;
use cobaltite_ir::{FirstValue, Operation, Precision};
use cobaltite_runtime::files::Organization;
use cobaltite_runtime::{Kind, Repr};

use crate::nest::Program;
use crate::syntax::position;
use crate::{Error, Position};

/// `REWRITE by the rule run.files.status = "gnucobol"`
pub(crate) fn by_rule(what: &str, key: &str, value: &str) -> String {
    format!("{what} by the rule run.{key} = \"{value}\"")
}

/// Java only has these rules all as IBM has them, or all as GnuCOBOL: the first
/// one which is not as the one before it.
fn different(rules: &[(bool, &'static str, [&'static str; 2])]) -> Option<(&'static str, &'static str)> {
    let found = rules.iter().find(|r| r.0 != rules[0].0)?;
    Some((found.1, found.2[usize::from(found.0)]))
}

/// Whether COMP-1 and COMP-2 are `float` and `double`, and all of their digits
/// are computed with.
pub(crate) fn has_floats(rules: &ir::Rules) -> bool {
    rules.has_binary_floats && rules.is_exact()
}

/// Whether they are those of the mainframe, and expressions with one of them are
/// computed in floating point.
pub(crate) fn has_hexadecimal_floats(rules: &ir::Rules) -> bool {
    !rules.has_binary_floats && rules.is_limited()
}

/// What a program has which is not translated by its rules.
pub(crate) fn unsupported(program: &Program, p: &ir::Program) -> Vec<Error> {
    let mut out: Vec<Error> = Vec::new();
    for f in p.files.iter().filter(|f| f.is_optional) {
        out.push(Error { position: position(&program.node), text: format!("not supported in Java: the OPTIONAL file {}", f.name) });
    }
    for place in crate::data::places(p).into_iter().filter(|p| p.slides.is_some()) {
        let what = format!("{}, as its place or length depends on an OCCURS DEPENDING ON which is not at the end", place.name);
        let error = Error { position: position(&program.node), text: format!("not supported in Java: {what}") };
        if !out.contains(&error) {
            out.push(error);
        }
    }
    let mut add = |position: &Position, what: &str, key: &str, value: &str| {
        let error = Error { position: position.clone(), text: format!("not supported in Java: {}", by_rule(what, key, value)) };
        if !out.contains(&error) {
            out.push(error);
        }
    };
    let rules = &p.rules;
    let start = position(&program.node);
    if rules.first_value == FirstValue::Spaces {
        add(&start, "data", "data-without-value", "spaces");
    }
    if rules.precision == Precision::Forty {
        add(&start, "computing", "arithmetic", "40-digits");
    }
    if rules.precision == Precision::Limited31 {
        add(&start, "computing", "arithmetic", "limited-31");
    }
    for place in crate::data::places(p) {
        if matches!(&*place.kind, Kind::Number(n) if n.repr == Repr::WholeBinary) {
            add(&start, &place.name, "binary", "bytes");
        }
        if matches!(&*place.kind, Kind::Floating(_)) && !has_floats(rules) && !has_hexadecimal_floats(rules) {
            let value = if rules.has_binary_floats { "binary" } else { "hexadecimal" };
            add(&start, &place.name, "floating-point", value);
        }
    }
    for f in &p.files {
        let together = [
            (rules.has_gnucobol_statuses, "files.status", ["ibm", "gnucobol"]),
            (rules.counts_records_alone(), "files.length-of-record", ["with-header", "alone"]),
            (rules.keeps_rest_of_area(), "files.rest-of-area", ["spaces", "kept"]),
        ];
        if f.organization == Organization::Headed {
            add(&start, &format!("the file {}", f.name), "files.length-of-record", "micro-focus");
        }
        if f.organization == Organization::Lines && rules.lines_of_micro_focus {
            add(&start, &format!("the file {}", f.name), "files.line-sequential", "micro-focus");
        }
        let has_lengths = matches!(f.organization, Organization::Varying | Organization::Counted);
        if let Some((key, value)) = different(&together).filter(|_| !f.is_for_sort && (has_lengths || f.keyed.is_some())) {
            add(&start, &format!("the file {}", f.name), key, value);
        }
    }
    for (o, at) in p.blocks.iter().flat_map(|b| &b.operations) {
        match o {
            Operation::SortBegin { .. } => {
                let together = [
                    (rules.sorts_without_files, "sort.missing-files", ["error", "left-out"]),
                    (rules.sorts_whole_area, "sort.records", ["as-released", "whole-area"]),
                    (rules.returns_after_end, "sort.return-after-end", ["error", "at-end"]),
                ];
                if let Some((key, value)) = different(&together) {
                    add(at, "SORT", key, value);
                }
            }
            _ => {}
        }
    }
    out
}
