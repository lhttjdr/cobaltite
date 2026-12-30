//! EXTERNAL data and files: which are the same in several programs, and what has to be the same
//! in their descriptions. The interpreter finds this when a program is called for the first
//! time, and compiled programs as well.

use cobaltite_runtime::files::Organization;

use crate::{Area, External, File, Operand, Place, Program};

/// The name by which `program` finds the EXTERNAL record `e`, its own or that of another program. That of an EXTERNAL file has the
/// name of the file, and is another one than a record of that name.
pub fn key(program: &Program, e: &External) -> String {
    match e.of_file {
        true if program.rules.external_files_have_case => format!("FD {}", e.name),
        true => format!("FD {}", e.name.to_ascii_uppercase()),
        false if program.rules.external_records_have_case => e.external_name.clone(),
        false => e.name.to_ascii_uppercase(),
    }
}

/// Whether `x` is the same EXTERNAL record as `e` of `program`.
pub fn is_same_record(program: &Program, e: &External, x: &External) -> bool {
    x.of_file == e.of_file && key(program, x) == key(program, e)
}

/// The first two programs which would not find the same EXTERNAL records by one name, as only one of them counts letters
/// (`run.external-record-names`), and one of the records has small letters in its external name.
pub fn letters_differ(programs: &[Program]) -> Option<(usize, usize)> {
    let of_records = |p: &Program| p.externals.iter().any(|e| !e.of_file);
    let has_small = |p: &Program| p.externals.iter().any(|e| !e.of_file && e.external_name != e.external_name.to_ascii_uppercase());
    let all: Vec<usize> = (0..programs.len()).filter(|&i| of_records(&programs[i])).collect();
    let first = *all.first().filter(|_| all.iter().any(|&i| has_small(&programs[i])))?;
    let has_case = |i: usize| programs[i].rules.external_records_have_case;
    all.into_iter().find(|&i| has_case(i) != has_case(first)).map(|i| (first, i))
}

/// Why compiled programs and Java refuse such programs.
pub const LETTERS_DIFFER: &str = "EXTERNAL records in programs with different rules for the letters of their names";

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
    /// [MF] No page forbids it, as IBM does, nor tells what is written (HRLHLHPDFC0E, HRLHLHPDF409): UFI052. A file which is
    /// assigned to PRINTER has an organization of its own, and is not asked here.
    Point,
    /// All programs have to write it with ADVANCING (Enterprise COBOL 6.4 Language Reference, p. 474).
    Refused,
}

/// That for `file` as `program` describes it.
pub fn plain_write(program: &Program, file: &File) -> PlainWrite {
    match () {
        _ if file.organization == Organization::Print || program.rules.writes_without_line => PlainWrite::Written,
        _ if program.rules.lines_of_micro_focus => PlainWrite::Point,
        _ => PlainWrite::Refused,
    }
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
            is_same_record(p, &p.externals[i], &q.externals[j]) && (x.address, x.size, &x.kind) == (y.address, y.size, &y.kind)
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
        (is_alone(a) == is_alone(b), "whether it is shared with no other (LOCK MODE IS EXCLUSIVE, SHARING WITH NO OTHER)"),
    ];
    checks.into_iter().find(|c| !c.0).map(|c| c.1)
}
