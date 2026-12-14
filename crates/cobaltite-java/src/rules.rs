//! The rules of compilers which have nothing for them in Java yet. What needs
//! one of them is refused with the name of the rule. The others are followed
//! where they matter.

use cobaltite_ir as ir;
use cobaltite_ir::{FirstValue, Operand, Operation};
use cobaltite_runtime::files::Organization;
use cobaltite_runtime::{Kind, Repr};

use crate::nest::Program;
use crate::syntax::position;
use crate::{Error, Position};

/// `REWRITE by the rule run.files.status = "gnucobol"`
pub(crate) fn by_rule(what: &str, key: &str, value: &str) -> String {
    format!("{what} by the rule run.{key} = \"{value}\"")
}

/// What a program has which is not translated by its rules.
pub(crate) fn unsupported(program: &Program, p: &ir::Program) -> Vec<Error> {
    let mut out: Vec<Error> = Vec::new();
    for f in p.files.iter().filter(|f| f.is_optional) {
        out.push(Error { position: position(&program.node), text: format!("not supported in Java: the OPTIONAL file {}", f.name) });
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
    for place in crate::data::places(p) {
        if matches!(&*place.kind, Kind::Number(n) if n.repr == Repr::WholeBinary) {
            add(&start, &place.name, "binary", "bytes");
        }
        if matches!(&*place.kind, Kind::Floating(_)) {
            let value = if rules.has_binary_floats { "binary" } else { "hexadecimal" };
            add(&start, &place.name, "floating-point", value);
        }
    }
    for f in &p.files {
        if matches!(f.assigned, Operand::Item(_)) {
            add(&start, &format!("the file {}, whose name is in an item,", f.name), "files.assigned-name", "item-or-name");
        }
        if f.organization == Organization::Counted {
            add(&start, &format!("the file {}", f.name), "files.length-of-record", "alone");
        }
        if f.length.is_some() && rules.cuts_lengths {
            add(&start, &format!("the length in an item for {}", f.name), "files.too-large-length", "cut");
        }
        if f.keyed.is_some() && rules.has_gnucobol_statuses {
            add(&start, &format!("the file {}", f.name), "files.status", "gnucobol");
        }
    }
    // Of those with records of the same length one can be too short as well, but
    // that is found when it is read.
    let has_lengths = |file: ir::FileId| matches!(p.files[file].organization, Organization::Varying | Organization::Counted);
    for (o, at) in p.blocks.iter().flat_map(|b| &b.operations) {
        match o {
            Operation::Read { file, .. } if has_lengths(*file) && rules.keeps_rest_of_area => {
                add(at, "READ for records with different lengths", "files.rest-of-area", "kept");
            }
            Operation::Read { file, .. } if has_lengths(*file) && rules.has_gnucobol_statuses => {
                add(at, "READ for records with different lengths", "files.status", "gnucobol");
            }
            Operation::Write { file, advance: None, .. }
                if p.files[*file].organization == Organization::Print && rules.writes_without_line =>
            {
                add(at, "WRITE without ADVANCING", "files.write-without-advancing", "same-line");
            }
            Operation::SortBegin { .. } | Operation::SortTable { .. } => {
                let different = [
                    (rules.sorts_without_files, "missing-files", "left-out"),
                    (rules.sorts_whole_area, "records", "whole-area"),
                    (!rules.sort_sets_status, "file-status", "kept"),
                    (rules.returns_after_end, "return-after-end", "at-end"),
                ];
                if let Some((_, key, value)) = different.iter().find(|d| d.0) {
                    add(at, "SORT", &format!("sort.{key}"), value);
                }
            }
            Operation::Accept { from: ir::Input::Line, .. } if rules.accepts_numbers => {
                add(at, "ACCEPT from the console", "accept", "numbers");
            }
            _ => {}
        }
    }
    out
}
