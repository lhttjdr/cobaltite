//! Which program a CALL or CANCEL with a name finds, and what CANCEL does to it. The
//! interpreter and compiled programs both go by these functions.

use cobaltite_rules::unspecified::{registry, Policy};
use crate::letters::{InCapitals, Reading};
use cobaltite_rules::libraries::{self, Library};
use cobaltite_rules::{Pointed, ProgramNames, RunRules, Surroundings};

/// What finding a program by its name needs to know of one.
pub trait Named {
    /// As CALL finds it, see [`ProgramNames::defined`].
    fn name(&self) -> &str;
    /// [MF] The name which it has if names without quotation marks are in capitals with CASE, where that is another one: the point UCA082.
    fn name_in_capitals(&self) -> Option<&InCapitals> {
        None
    }
    /// [MF] The name of its file, see [`by_file`].
    fn file_name(&self) -> Option<&str> {
        None
    }
    /// [MF] The name of its file for [`ranked`]: that, or the one of a program without PROGRAM-ID, which [`by_file`] does not find by it.
    fn ranked_file(&self) -> Option<&str> {
        self.file_name()
    }
    /// [MF] How a CALL in it compares the name of a file, see [`file_letters`]. `None`: it finds none.
    fn file_letters(&self) -> Option<FileLetters> {
        None
    }
    /// What [`Named::name`] would be without AS in its PROGRAM-ID.
    fn name_without_as(&self) -> &str {
        self.name()
    }
    /// The program which contains it.
    fn parent(&self) -> Option<usize>;
    fn is_common(&self) -> bool;
    /// Of a program in another one: it finds itself by its name, and so do those in it if it is COMMON.
    fn is_seen_inside(&self) -> bool;
    /// It is a program, not a class or a method.
    fn is_program(&self) -> bool;
    /// [MF] It is a function of the user, which no CALL and no CANCEL finds (the point UCA079).
    fn is_function(&self) -> bool {
        false
    }
    /// [MF] The names of the entry points of its ENTRY statements, as CALL finds them.
    fn entries(&self) -> Vec<&str> {
        Vec::new()
    }
    /// The rules of its names, by which its own name and those of its entry points are stored.
    fn names(&self) -> ProgramNames;
}

impl<T: Named> Named for &T {
    fn name(&self) -> &str {
        (*self).name()
    }

    fn name_in_capitals(&self) -> Option<&InCapitals> {
        (*self).name_in_capitals()
    }

    fn file_name(&self) -> Option<&str> {
        (*self).file_name()
    }

    fn ranked_file(&self) -> Option<&str> {
        (*self).ranked_file()
    }

    fn file_letters(&self) -> Option<FileLetters> {
        (*self).file_letters()
    }

    fn name_without_as(&self) -> &str {
        (*self).name_without_as()
    }

    fn parent(&self) -> Option<usize> {
        (*self).parent()
    }

    fn is_common(&self) -> bool {
        (*self).is_common()
    }

    fn is_seen_inside(&self) -> bool {
        (*self).is_seen_inside()
    }

    fn is_program(&self) -> bool {
        (*self).is_program()
    }

    fn is_function(&self) -> bool {
        (*self).is_function()
    }

    fn entries(&self) -> Vec<&str> {
        (*self).entries()
    }

    fn names(&self) -> ProgramNames {
        (*self).names()
    }
}

/// What names a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum By {
    Call,
    Cancel,
    /// CHAIN, whose name is looked up as CALL's (HRLHLHPDF806, HRCDRHCDIR3F).
    Chain,
    /// SET ... TO ENTRY, whose name FOLD-CALL-NAME of Micro Focus does not affect (HRCDRHCDIR3F).
    Entry,
    /// ADDRESS OF PROGRAM, which finds outermost programs alone (HRLHLHCLANU045F012); the page of FOLD-CALL-NAME does not name it.
    Address,
}

impl By {
    /// The names which one in the statement is, by the rules `names` of the program with the statement.
    fn wanted(self, names: ProgramNames, name: &str, is_outer: bool, is_dynamic: bool) -> Vec<Pointed> {
        match self {
            By::Call | By::Cancel | By::Chain => vec![Pointed { name: names.referenced(name, is_outer, is_dynamic), folds_program: false }],
            By::Entry | By::Address => names.pointed(name, is_outer, is_dynamic),
        }
    }
}

/// Which of the ways to compare the name in a SET ... TO ENTRY, see [`ProgramNames::pointed`]: all others have the first alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    First,
    Second,
}

impl Way {
    fn of(self, mut wanted: Vec<Pointed>) -> Pointed {
        match self {
            Way::Second if wanted.len() > 1 => wanted.swap_remove(1),
            _ => wanted.swap_remove(0),
        }
    }
}

/// The rules by which a program with these rules looks for an entry point: its own for Micro Focus, whose directives CASE and NOCASE
/// are about the names in the file with the statement (HRCDRHCDIR1R).
pub fn names_for_entries(rules: &RunRules) -> Option<ProgramNames> {
    (rules.surroundings == Surroundings::MicroFocus).then_some(rules.program_names)
}

/// [MF] The program and which of its entry points a CALL of this name finds, if no program has
/// the name: only programs which are not in others have them (HRLHLHPDF902 of Visual COBOL 11.0).
/// `names` are the rules of the program with the statement, as for a program: one of Micro Focus with CASE does not find `ENTRY "E"`
/// by `e`, whatever the file with the ENTRY has. A program of another dialect, `None` ([`names_for_entries`]), finds it by the rules of
/// the file with the ENTRY. The interpreter and compiled programs both go by this.
pub fn find_entry<P: Named>(programs: &[P], names: Option<ProgramNames>, by: By, name: &str, is_dynamic: bool) -> Result<Option<(usize, usize)>, String> {
    match entries_named(programs, names, by, name, is_dynamic, Way::First)[..] {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        _ => Err(several_entries(name)),
    }
}

/// All entry points which the name stands for.
pub(crate) fn entries_named<P: Named>(programs: &[P], names: Option<ProgramNames>, by: By, name: &str, is_dynamic: bool, way: Way) -> Vec<(usize, usize)> {
    if by == By::Address {
        return Vec::new();
    }
    let of = |(i, p): (usize, &P)| {
        let wanted = way.of(by.wanted(names.unwrap_or_else(|| p.names()), name, true, is_dynamic));
        p.entries().into_iter().enumerate().filter(|(_, e)| wanted.is(e, p.names())).map(|(k, _)| (i, k)).collect::<Vec<_>>()
    };
    programs.iter().enumerate().filter(|(_, p)| p.parent().is_none()).flat_map(of).collect()
}

/// [MF] All entry points of the programs, each with its program and its number there, in the order in which compiled
/// programs count them.
pub fn entry_points<P: Named>(programs: &[P]) -> Vec<(usize, usize)> {
    programs.iter().enumerate().filter(|(_, p)| p.parent().is_none()).flat_map(|(i, p)| (0..p.entries().len()).map(move |k| (i, k))).collect()
}

/// [MF] Whether `name`, which a CALL or CANCEL of an item has, is that of a function of the user: the point UCA079. `is_same` tells
/// which programs are of the source of the statement.
pub fn is_function_named<P: Named>(programs: &[P], name: &str, is_same: impl Fn(usize) -> bool) -> bool {
    programs.iter().enumerate().any(|(i, p)| p.is_function() && is_same(i) && p.name().eq_ignore_ascii_case(name.trim_matches([' ', '\0'])))
}

/// [MF] With what a run ends at a CALL or CANCEL (`verb`) of an item with the name of a function: no page tells whether it reaches the
/// function (UCA079, which has no value to take).
pub fn function_called(verb: &str, name: &str, policy: &Policy) -> Result<(), String> {
    let place = format!("not supported: {verb} of {}, which is a function of this source; refer to it as in MOVE F (X) TO Y", name.trim_matches([' ', '\0']));
    registry().decide("UCA079", policy).noted().map(|_| ()).map_err(|r| r.with(&place))
}

/// [MF] With what a run ends where the unit `by` refers to a function of the user which has not come back: several activations at once are not
/// built (HRLHLHCLANU013, lyz1742953030681).
pub fn activated_again(function: &str, by: &str) -> String {
    format!("not supported yet: the function {function} is activated again by {by} before it came back; write it as a loop")
}

/// With what a run ends where a statement names several programs.
pub fn several_programs(name: &str) -> String {
    format!("there are several programs {name}")
}

/// The same for the entry points of ENTRY statements.
pub fn several_entries(name: &str) -> String {
    format!("there are several entry points {name}")
}

/// [MF] A CALL of an entry point of a program which was not called itself, or was cancelled since:
/// an entry point can only be called after the program was (HRPGRHPROG03 of Visual COBOL 11.0).
pub fn entry_before_program(entry: &str, program: &str) -> String {
    format!("CALL of the entry point {entry} before {program} itself was called, which an entry point can only be after (HRPGRHPROG03)")
}

/// Whether a program can be referenced by its name in the program `current`, which is in the one that contains it or is that:
/// the scope of a program-name (HRLHLHCLANU008). One which is not COMMON can be in the program which contains it "or, if the
/// program possesses the recursive attribute, in the program itself"; a COMMON one in all programs there, but in itself and in
/// those in it "only if the program possesses the recursive attribute".
pub fn is_in_scope<P: Named>(programs: &[P], program: usize, current: usize) -> bool {
    let p = &programs[program];
    if p.parent() == Some(current) {
        return true;
    }
    let is_inside = std::iter::successors(Some(current), |&i| programs[i].parent()).any(|i| i == program);
    (p.is_common() || program == current) && (!is_inside || p.is_seen_inside())
}

/// Which program a name stands for, in the program `current`, whose rules give `names`: one in this program or in those
/// around it, if the name can be referenced ([`is_in_scope`]), or one which is not in another. `is_dynamic`: for a CALL which
/// loads the program, or a CANCEL.
///
/// `reading`: that which the run has settled for programs whose name is open, else that the names are as they are written.
#[allow(clippy::too_many_arguments, reason = "each is one fact of the statement")]
pub fn find_program<P: Named>(programs: &[P], names: ProgramNames, current: usize, by: By, name: &str, is_dynamic: bool, reading: Reading) -> Result<Option<usize>, String> {
    match programs_named(programs, names, current, by, name, is_dynamic, reading, Way::First)[..] {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        _ => Err(several_programs(name)),
    }
}

/// All programs which a name stands for there, as [`find_program`] looks for them: more than one if they are in the same
/// program, or in none, and have the same name, and [MF] the files do not tell which one it is ([`ranked`]).
#[allow(clippy::too_many_arguments, reason = "each is one fact of the statement")]
pub fn programs_named<P: Named>(programs: &[P], names: ProgramNames, current: usize, by: By, name: &str, is_dynamic: bool, reading: Reading, way: Way) -> Vec<usize> {
    let [outer, contained] = [true, false].map(|is_outer| way.of(by.wanted(names, name, is_outer, is_dynamic)));
    if by == By::Address {
        return outermost_programs(programs, &outer, reading);
    }
    let has_name = |p: &P| has_name(p, if p.parent().is_none() { &outer } else { &contained }, reading);
    let all_in = |around: Option<usize>| -> Vec<usize> {
        let is_seen = |j: usize| around.is_none() || is_in_scope(programs, j, current);
        let all = programs.iter().enumerate().filter(|&(j, p)| p.parent() == around && has_name(p) && is_seen(j));
        all.map(|(j, _)| j).collect()
    };
    let around = std::iter::successors(Some(current), |&i| programs[i].parent());
    let found = around.map(Some).chain([None]).map(all_in).find(|found| !found.is_empty()).unwrap_or_default();
    ranked(programs, current, by, &outer.name, found)
}

/// [MF] Of several outermost programs with one PROGRAM-ID, the one in the file of that name: a program which is loaded when it is called is
/// identified by the name of its file (prcall 2.1.1.1 of Server Express 2.0), and they are no two programs of one run unit (HRLHLHCLANU008).
/// `wanted`: the name of the statement, as it is compared. Else what was `found`: where the statement names no file, where one of them has no
/// name of its file, which could be this one too, where AS gives one of them the name of another, and where not exactly one file has the name.
fn ranked<P: Named>(programs: &[P], current: usize, by: By, wanted: &str, found: Vec<usize>) -> Vec<usize> {
    if found.len() < 2 || !matches!(by, By::Call | By::Cancel | By::Chain) {
        return found;
    }
    let Some(letters) = programs[current].file_letters() else { return found };
    let first = programs[found[0]].name_without_as();
    let can_be = |p: &P| p.parent().is_none() && p.ranked_file().is_some() && p.name_without_as() == first;
    if !found.iter().all(|&i| can_be(&programs[i])) {
        return found;
    }
    let has_it = |&i: &usize| programs[i].ranked_file().is_some_and(|file| has_file_name(file, wanted, letters));
    let one: Vec<usize> = found.iter().copied().filter(has_it).collect();
    if one.len() == 1 { one } else { found }
}

/// [MF] The other outermost programs with the name of the program `id`, which is not in another one: where a CALL finds `id` by that name, the
/// name of its file has told which of them it is.
pub fn namesakes<P: Named>(programs: &[P], id: usize) -> Vec<usize> {
    let is_outer = |p: &P| p.parent().is_none() && p.is_program();
    let others = programs.iter().enumerate().filter(|&(i, p)| i != id && is_outer(p) && p.name() == programs[id].name());
    others.map(|(i, _)| i).filter(|_| is_outer(&programs[id])).collect()
}

/// [MF] Before a CALL or CANCEL, `verb`, of the program `id` by its own name: the run ends if another program of that name is there, by whichever
/// name. Which of the two the name finds then needs what is loaded, and is not followed.
pub fn no_other_copy<P: Named>(programs: &[P], id: usize, verb: &str, there: impl Fn(usize) -> bool) -> Result<(), String> {
    match namesakes(programs, id).into_iter().find(|&other| there(other)) {
        Some(other) => Err(other_copy(programs, id, other, verb)),
        None => Ok(()),
    }
}

/// [MF] The text of [`no_other_copy`]. Each of the two has a name of its file, or the name would not have found one of them.
pub fn other_copy<P: Named>(programs: &[P], id: usize, other: usize, verb: &str) -> String {
    let name = programs[id].name();
    let [file, of_other] = [id, other].map(|i| programs[i].ranked_file().unwrap_or_default());
    format!(
        "not supported yet: {verb} of {name}, the program of the file {file}, while this run has another program {name}, that of the file {of_other}: \
         which of the two the name finds then is not followed; give each of them a PROGRAM-ID of its own"
    )
}

fn has_name<P: Named>(p: &P, wanted: &Pointed, reading: Reading) -> bool {
    let stored = p.name_in_capitals().filter(|_| reading == Reading::InCapitals).map_or(p.name(), |c| &c.name);
    p.is_program() && wanted.is(stored, p.names())
}

/// [MF] The outermost programs which have a name, wherever the statement is: what ADDRESS OF PROGRAM finds (HRLHLHCLANU045F012). A program
/// in another one has no externalized name (HRLHLHCLANU005).
pub fn outermost_programs<P: Named>(programs: &[P], name: &Pointed, reading: Reading) -> Vec<usize> {
    programs.iter().enumerate().filter(|(_, p)| p.parent().is_none() && has_name(*p, name, reading)).map(|(i, _)| i).collect()
}

/// The ID of [`not_given`], as that of a diagnostic.
pub const NOT_GIVEN: &str = "run.program.not-given";

/// [MF] The warning that ADDRESS OF PROGRAM is NULL, as no separate program has the name. `item`: the one which has it, for a name which only
/// the run knows.
pub fn not_given(name: &str, item: Option<&str>) -> String {
    match item {
        Some(item) => format!("ADDRESS OF PROGRAM {item}: no separate program \"{name}\" was given, so its value is NULL (HRLHLHCLANU045F012)"),
        None => format!("ADDRESS OF PROGRAM {}: no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)", cobaltite_rules::libraries::shown(name)),
    }
}

/// Whether CALL and CANCEL go by the names of IBM: then a program which is not in another one
/// and is called with a literal under NODYNAM is a part of the program which calls it.
pub fn has_names_of_ibm(names: ProgramNames) -> bool {
    matches!(names, ProgramNames::IbmCompat | ProgramNames::IbmLongUpper | ProgramNames::IbmLongMixed)
}

/// The file with a statement which names a program: its rules, its library, and whether it is for Windows.
#[derive(Clone, Copy)]
pub struct Caller<'a> {
    pub rules: &'a RunRules,
    pub library: Option<Library>,
    pub windows: Option<bool>,
}

/// [MF] How the name of a file is compared with that of a CALL (article 10994 of the vendor's community).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileLetters {
    AsWritten,
    /// On Windows, where letters do not count.
    Any,
}

/// The same for a program with these rules, for Windows or not. `None`: not of Micro Focus, whose pages alone have names of files.
pub fn file_letters(rules: &RunRules, windows: Option<bool>) -> Option<FileLetters> {
    let is_any = windows == Some(true) && !rules.program_names.has_case();
    (rules.surroundings == Surroundings::MicroFocus).then_some(if is_any { FileLetters::Any } else { FileLetters::AsWritten })
}

fn has_file_name(file: &str, wanted: &str, letters: FileLetters) -> bool {
    file == wanted || letters == FileLetters::Any && file.to_uppercase() == wanted.to_uppercase()
}

/// [MF] The program whose file has the name which a CALL or CANCEL gives (prcall and cycomp of Server Express 2.0): asked last, where nothing else has
/// the name or answers it. `is_routine`: whether a name is one of a routine of the run-time system, before which no file comes; those of the
/// library are looked for here. `Err`: several files have it.
///
/// The letters are those of the file, but on Windows where letters do not count (article 10994 of the vendor's community).
pub fn by_file<P: Named>(programs: &[P], caller: Caller, name: &str, is_dynamic: bool, is_routine: impl Fn(&str) -> bool) -> Result<Option<usize>, String> {
    let Some(letters) = file_letters(caller.rules, caller.windows).filter(|_| programs.iter().any(|p| p.file_name().is_some())) else {
        return Ok(None);
    };
    let capitals = name.to_uppercase();
    let is_of_library = |name: &str| libraries::routine(caller.library, name).is_some() || libraries::executed(caller.library, name).is_some();
    if is_of_library(name) || is_of_library(&capitals) || is_routine(&capitals) {
        return Ok(None);
    }
    let wanted = caller.rules.program_names.referenced(name, true, is_dynamic);
    let has_name = |file: &str| has_file_name(file, &wanted, letters);
    let mut found = programs.iter().enumerate().filter(|(_, p)| p.file_name().is_some_and(has_name)).map(|(i, _)| i);
    match (found.next(), found.next()) {
        (Some(_), Some(_)) => Err(several_programs(name)),
        (one, _) => Ok(one),
    }
}

/// [MF] Why a CHAIN by a name which no program and no entry point has is refused, if the file of a program has it (HRLHLHPDF806): not the phrase of
/// ON EXCEPTION, as the program is there. `None`: no file has the name either.
pub fn chain_by_file<P: Named>(programs: &[P], caller: Caller, name: &str, is_dynamic: bool) -> Option<String> {
    match by_file(programs, caller, name, is_dynamic, |routine| libraries::RUN_TIME_ROUTINES.contains(&routine)) {
        Ok(None) => None,
        Ok(Some(id)) => Some(crate::statements::chain_file(name, programs[id].name())),
        Err(text) => Some(text),
    }
}

/// [MF] By which of its names a program is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByName {
    Own,
    File,
}

/// [MF] Before a CALL or CANCEL, `verb`, of the program `p` by one of its names: `noted` is the one by which it is there. No page tells what the other
/// one gives then, as that "is operating-system specific" (HRLHLHPDF804): the point UCA083, which has no value to take.
pub fn one_name<P: Named>(p: &P, verb: &str, by: ByName, noted: Option<ByName>, policy: &Policy) -> Result<(), String> {
    let (Some(file), Some(there)) = (p.file_name(), noted) else { return Ok(()) };
    if there == by {
        return Ok(());
    }
    let own = p.name();
    let what = match by {
        ByName::File => format!("{file}, the file name of the program {own}, which this run has under its own name"),
        ByName::Own => format!("{own}, the name of a program which this run has under its file name {file}"),
    };
    let place = format!(
        "not supported: {verb} of {what}: what two names for one file give depends on the operating system (HRLHLHPDF804); use one of the two names in every CALL and CANCEL"
    );
    registry().decide("UCA083", policy).noted().map(|_| ()).map_err(|r| r.with(&place))
}

/// How a program of IBM which is not in another one was called by its name, or found by SET.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ways {
    pub statically: bool,
    pub dynamically: bool,
}

impl Ways {
    /// Notes one more call. A program which is called both with a literal and NODYNAM, and
    /// dynamically, is there twice, and which one the calls find is not told ("Making both
    /// static and dynamic calls" in the Programming Guide of 6.4). So it is with pointers
    /// ("Using procedure and function pointers" there).
    pub fn note(&mut self, name: &str, is_dynamic: bool) -> Result<(), String> {
        if is_dynamic {
            self.dynamically = true;
        } else {
            self.statically = true;
        }
        if self.statically && self.dynamically {
            return Err(format!(
                "not supported: {name} is called with a literal, which with NODYNAM makes it a part of the program which calls it, and dynamically as well: then it is there twice"
            ));
        }
        Ok(())
    }
}

/// Why a program cannot be cancelled.
pub fn cancelled_before_it_came_back(name: &str) -> String {
    format!("{name} is cancelled before it came back")
}

/// Whether an EXTERNAL record `name` of `size` bytes in `program` can be the one which a
/// program before has made with `first` bytes.
pub fn external_record(name: &str, size: usize, program: &str, first: usize, can_be_shorter: bool) -> Result<(), String> {
    if size > first || (size < first && !can_be_shorter) {
        return Err(format!("the EXTERNAL record {name} has {size} bytes in {program}, but {first} bytes in the program before"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Given {
        name: &'static str,
        entries: Vec<&'static str>,
        names: ProgramNames,
    }

    impl Named for Given {
        fn name(&self) -> &str {
            self.name
        }
        fn parent(&self) -> Option<usize> {
            None
        }
        fn is_common(&self) -> bool {
            false
        }
        fn is_seen_inside(&self) -> bool {
            false
        }
        fn is_program(&self) -> bool {
            true
        }
        fn entries(&self) -> Vec<&str> {
            self.entries.clone()
        }
        fn names(&self) -> ProgramNames {
            self.names
        }
    }

    /// A program of Micro Focus looks for an ENTRY by its own rules (HRCDRHCDIR1R of Visual COBOL 11.0), one of another dialect by those of the
    /// file with the ENTRY: ENTRY "E" of a file with NOCASE, and `e` in the CALL.
    #[test]
    fn entries_by_the_rules_of_the_caller_hrcdrhcdir1r() {
        let rules = cobaltite_rules::Rules::of(cobaltite_rules::Dialect::GnuCobol).run.complete().unwrap_or_else(|all| panic!("{all:?}"));
        let micro_focus = RunRules { surroundings: Surroundings::MicroFocus, program_names: ProgramNames::OuterCase, ..rules };
        let other = RunRules { program_names: ProgramNames::SameCase, ..rules };
        let programs = [Given { name: "S", entries: vec!["E"], names: ProgramNames::AnyCase }];
        let find = |rules: &RunRules, name: &str| find_entry(&programs, names_for_entries(rules), By::Call, name, true);
        assert_eq!([find(&micro_focus, "e"), find(&micro_focus, "E")], [Ok(None), Ok(Some((0, 0)))]);
        assert_eq!([find(&other, "e"), find(&other, "E")], [Ok(Some((0, 0))), Ok(Some((0, 0)))]);
    }
}
