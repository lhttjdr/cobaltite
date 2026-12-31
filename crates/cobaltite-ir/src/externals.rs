//! EXTERNAL data and files: which are the same in several programs, and what has to be the same
//! in their descriptions. The interpreter finds this when a program is called for the first
//! time, and compiled programs as well.

use cobaltite_runtime::files::{Organization, PlainRecord};

use crate::{Area, External, ExternalId, File, Operand, Place, Position, Program, Rules};

/// Whether `x` is the same EXTERNAL record as `e`, by the rules of the program which has `e`. The record of an EXTERNAL file is another
/// one than a record with its name.
pub fn is_same_record(rules: &Rules, e: &External, x: &External) -> bool {
    x.of_file == e.of_file
        && match e.of_file {
            true if rules.external_files_have_case => x.name == e.name,
            false if rules.external_records_have_case => x.external_name == e.external_name,
            _ => x.name.eq_ignore_ascii_case(&e.name),
        }
}

/// The last of `externals`, those of one program behind those of the programs around it.
pub fn last(rules: &Rules, externals: &[External]) -> ExternalId {
    let own = externals.len() - 1;
    let first = externals.iter().position(|x| is_same_record(rules, &externals[own], x)).expect("it is the same as itself");
    ExternalId { own, first }
}

/// The name by which Java finds the EXTERNAL record `e` of `program`: one for all of `programs`, those of the run, which have the same.
/// Where only some of these count letters, their name is the one of the others too, as [`refused_records`] refuses a run in which that
/// is not the same record for all.
pub fn key<'a>(programs: impl IntoIterator<Item = &'a Program>, program: &Program, e: &External) -> String {
    match e.of_file {
        true if program.rules.external_files_have_case => format!("FD {}", e.name),
        true => format!("FD {}", e.name.to_ascii_uppercase()),
        false if program.rules.external_records_have_case => e.external_name.clone(),
        false => {
            let counting = programs.into_iter().filter(|p| p.rules.external_records_have_case);
            let same = counting.flat_map(|p| &p.externals).find(|x| is_same_record(&program.rules, e, x));
            same.map_or_else(|| e.name.to_ascii_uppercase(), |x| x.external_name.clone())
        }
    }
}

/// Before the run: two EXTERNAL records of two programs which are one by the rules of the one and two by those of the other
/// (`run.external-record-names`). No page tells what they are then. The index of the second program, the position and why.
pub fn refused_records(programs: &[Program]) -> Option<(usize, Position, String)> {
    let of_records = |i: usize| programs[i].externals.iter().filter(|e| !e.of_file);
    let has_case = |i: usize| programs[i].rules.external_records_have_case;
    for q in 0..programs.len() {
        for p in (0..q).filter(|&p| has_case(p) != has_case(q)) {
            for (a, b) in of_records(p).flat_map(|a| of_records(q).map(move |b| (a, b))) {
                if is_same_record(&programs[p].rules, a, b) != is_same_record(&programs[q].rules, a, b) {
                    let first = programs[q].blocks.get(programs[q].entry).and_then(|b| b.operations.first());
                    let text = format!(
                        "not supported: the EXTERNAL records {} of {} and {} of {}, which are one by the rules of one of these programs and two by \
                         those of the other, as only one of them tells capital and small letters apart",
                        a.name, programs[p].name, b.name, programs[q].name
                    );
                    return Some((q, first.map(|o| o.1.clone()).unwrap_or_default(), text));
                }
            }
        }
    }
    None
}

/// The name of an EXTERNAL file, if it is one which is not of a program around this one.
pub fn external_name(f: &File) -> Option<&str> {
    f.external.as_deref().filter(|_| f.outer.is_none())
}

/// Whether `other` is the same EXTERNAL file as `file` of `program`.
pub fn is_same_file(program: &Program, file: &File, other: &File) -> bool {
    let has_case = program.rules.external_files_have_case;
    external_name(other).zip(external_name(file)).is_some_and(|(a, b)| if has_case { a == b } else { a.eq_ignore_ascii_case(b) })
}

/// The point of [`PlainWrite::Point`].
pub const PLAIN_WRITE: &str = "UFI052";

/// What a WRITE without ADVANCING does to an EXTERNAL file which another program writes with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlainWrite {
    /// It is written: the program itself writes the file with ADVANCING too, or the dialect tells what is written.
    Written,
    /// [MF] No page forbids it, as IBM does, nor tells what is written (HRLHLHPDFC0E, HRLHLHPDF409): UFI052. It is not asked where the file
    /// writes the record area alone (`Connection::writes_area_alone` of cobaltite-runtime). A file which is assigned to PRINTER has an
    /// organization of its own, and is not asked here.
    Point,
    /// All programs have to write it with ADVANCING (Enterprise COBOL 6.4 Language Reference, p. 474).
    Refused,
}

/// That for `file` as `program` describes it.
pub fn plain_write(program: &Program, file: &File) -> PlainWrite {
    match () {
        _ if file.organization == Organization::Print || file.plain_write == PlainRecord::Alone => PlainWrite::Written,
        _ if program.rules.lines_of_micro_focus => PlainWrite::Point,
        _ => PlainWrite::Refused,
    }
}

/// What a WRITE without ADVANCING does to `file` of `program` in a run of `programs`: [MF] if it is EXTERNAL, the record area is written alone only
/// if each of the programs which have the file describes it with fixed format without doubt.
pub fn agreed<'a>(programs: impl IntoIterator<Item = &'a Program>, program: &Program, file: &File) -> PlainRecord {
    let mut same = programs.into_iter().flat_map(|p| &p.files).filter(|f| is_same_file(program, file, f));
    if file.plain_write == PlainRecord::WholeArea && same.any(|f| f.plain_write != PlainRecord::WholeArea) {
        return PlainRecord::NextLine;
    }
    file.plain_write
}

/// Why `file` of `p` cannot be the EXTERNAL file which `first` of `q` has made, if it cannot.
pub fn not_same_file((q, first): (&Program, &File), (p, file): (&Program, &File)) -> Option<String> {
    let what = difference((q, first), (p, file))?;
    Some(format!("not supported: {what} is not the same for the EXTERNAL file {} in {} and in {}", file.name, q.name, p.name))
}

/// What is not the same in two descriptions of an EXTERNAL file, if anything. `File::shares_file` can differ, as it counts only
/// where another file has the path open (`OnePath` of cobaltite-runtime), but not in whether the file is for this run alone: then
/// each OPEN, also of INPUT, would lock out other runs by one program and not by the other, and no page tells which counts (HRLHLHPDF409).
fn difference((p, a): (&Program, &File), (q, b): (&Program, &File)) -> Option<&'static str> {
    let is_same = |x: &Place, y: &Place| match (x.area, y.area) {
        (Area::External(i), Area::External(j)) => {
            is_same_record(&p.rules, &p.externals[i.own], &q.externals[j.own]) && (x.address, x.size, &x.kind) == (y.address, y.size, &y.kind)
        }
        _ => false,
    };
    let are_same = |x: Option<&Place>, y: Option<&Place>| match (x, y) {
        (None, None) => true,
        (Some(x), Some(y)) => is_same(x, y),
        _ => false,
    };
    let assigned = match (&a.assigned, &b.assigned) {
        (Operand::Text(x), Operand::Text(y)) => x == y,
        (Operand::Item(x), Operand::Item(y)) => is_same(x, y),
        _ => false,
    };
    // Whether there is ADVANCING is told by the statements.
    let kept = |f: &File| if f.organization == Organization::Print { None } else { Some(f.organization) };
    let organization = kept(a).zip(kept(b)).is_none_or(|(x, y)| x == y) && a.keyed.is_some() == b.keyed.is_some();
    let access = |f: &File| f.keyed.as_ref().map(|k| k.access);
    let keys = |f: &File| f.keyed.as_ref().map(|k| k.keys.clone());
    let number = |f: &File| f.keyed.as_ref().and_then(|k| k.number.clone());
    // [MF] IDXFORMAT, a format of indexed files (HRCDRHCDIR3N), where it is another one than the default "0" and "8",
    // which is the same: no page tells which program's directive an EXTERNAL file is opened with (the EXTERNAL clause,
    // HRLHLHPDF409, refers to the manuals of file handling, which do not say; docs/evidence/README.md). Without the
    // directive, the file handler configuration file counts, which is checked when the run starts
    // (`Shape::refused_by_handler` of cobaltite-runtime).
    let index_format = |f: &File| f.keyed.as_ref().and_then(|k| k.index_format).filter(|&v| v != 0 && v != 8);
    let is_alone = |f: &File| f.shares_file == Some(cobaltite_runtime::one_path::Shares::NoOther);
    let checks = [
        (assigned, "what it is assigned to"),
        (a.record.size == b.record.size && a.smallest == b.smallest, "the length of its records"),
        (organization, "its organization"),
        (a.is_optional == b.is_optional && a.is_not_optional == b.is_not_optional, "whether it is OPTIONAL"),
        (access(a) == access(b), "its ACCESS MODE"),
        (keys(a) == keys(b) && are_same(number(a).as_ref(), number(b).as_ref()), "its keys"),
        (are_same(a.length.as_ref(), b.length.as_ref()), "the item with the length of its records"),
        (a.has_control_byte == b.has_control_byte && a.fits == b.fits, "the options ADV and VLR"),
        (a.rm_file_errors == b.rm_file_errors, "the option RM-FILE-ERRORS"),
        // [MF] FILETYPE"21" gives the statuses of RM/COBOL (BKCGCGRMSCS003), which only a program with FILE STATUS sees: no page tells whether
        // the directive of the program which opened the file or that of the statement counts.
        (a.rm_statuses == b.rm_statuses || a.status.is_none() && b.status.is_none(), "the option FILETYPE\"21\", by which the statuses are those of RM/COBOL"),
        (index_format(a) == index_format(b), "the option IDXFORMAT"),
        (is_alone(a) == is_alone(b), "whether it is shared with no other (LOCK MODE IS EXCLUSIVE, LOCKING IS EXCLUSIVE, SHARING WITH NO OTHER)"),
    ];
    checks.into_iter().find(|c| !c.0).map(|c| c.1)
}
