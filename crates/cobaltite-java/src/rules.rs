//! The rules of compilers which have nothing for them in Java yet. What needs
//! one of them is refused with the name of the rule. The others are followed
//! where they matter.

use cobaltite_ir as ir;
use cobaltite_ir::{Operation, Precision};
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
/// are computed with, or for Micro Focus the first 40.
pub(crate) fn has_floats(rules: &ir::Rules) -> bool {
    rules.has_binary_floats && (rules.is_exact() || rules.precision == Precision::Forty)
}

/// Whether they are those of the mainframe, and expressions with one of them are
/// computed in floating point.
pub(crate) fn has_hexadecimal_floats(rules: &ir::Rules) -> bool {
    !rules.has_binary_floats && rules.is_limited()
}

/// What a program has which is not translated by its rules.
pub(crate) fn unsupported(program: &Program, p: &ir::Program) -> Vec<Error> {
    let mut out: Vec<Error> = Vec::new();
    for place in crate::data::places(p).into_iter().filter(|p| p.slides.is_some()) {
        let what = format!("{}, as its place or length depends on an OCCURS DEPENDING ON which is not at the end", place.name);
        let error = Error { position: position(&program.node), text: format!("not supported in Java: {what}") };
        if !out.contains(&error) {
            out.push(error);
        }
    }
    // [MF] SPZERO, by which the interpreter takes spaces in numeric items of USAGE DISPLAY as zeros (HRCDRHCDIR64).
    if p.blocks.iter().any(|b| b.spaces_zero) {
        out.push(Error { position: position(&program.node), text: format!("not supported in Java: {}", ir::SPACES_ZERO) });
    }
    let is_micro_focus = p.rules.shown.follows_micro_focus();
    let mut add = |position: &Position, what: &str, key: &str, value: &str| {
        // [MF] What to write after DIALECT, whose list has them.
        let remedy = match (key, value) {
            ("arithmetic", "limited-31") if is_micro_focus => "; with ARITHMETIC\"VSC2\" it is translated",
            ("binary", "bytes") if is_micro_focus => "; with TRUNC it is translated",
            _ => "",
        };
        let error = Error { position: position.clone(), text: format!("not supported in Java: {}{remedy}", by_rule(what, key, value)) };
        if !out.contains(&error) {
            out.push(error);
        }
    };
    let rules = &p.rules;
    let start = position(&program.node);
    if rules.precision == Precision::Limited31 {
        add(&start, "computing", "arithmetic", "limited-31");
    }
    // The SQLDA of Db2 and of Oracle Method 4 is read and set by EXEC SQL with all the bits of its
    // binary words (`number` and `place` in sql.rs of cobaltite-ir), which `CobolSql` does too; with
    // BINARY cut to its picture the program itself sees those items as any other.
    let mut of_sql: Vec<*const ir::Place> = Vec::new();
    if rules.cuts_binaries {
        let mut add = |q: &ir::Place| of_sql.push(q as *const ir::Place);
        for (o, _) in p.blocks.iter().flat_map(|b| &b.operations) {
            if let Operation::Sql(s) = o {
                s.each_place(&mut add);
            }
        }
        p.cursors.iter().for_each(|c| c.each_place(&mut add));
    }
    for place in crate::data::places(p) {
        let is_of_sql = of_sql.contains(&(place as *const ir::Place));
        if matches!(&*place.kind, Kind::Number(n) if n.repr == Repr::WholeBinary) && !is_of_sql {
            add(&start, &place.name, "binary", "bytes");
        }
        if matches!(&*place.kind, Kind::Floating(_)) && !has_floats(rules) && !has_hexadecimal_floats(rules) {
            let value = if rules.has_binary_floats { "binary" } else { "hexadecimal" };
            add(&start, &place.name, "floating-point", value);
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
