//! Which program a CALL or CANCEL with a name finds, and what CANCEL does to it. The
//! interpreter and compiled programs both go by these functions.

use cobaltite_rules::unspecified::{registry, Policy};
use cobaltite_rules::{Pointed, ProgramNames, RunRules, Surroundings};

/// What finding a program by its name needs to know of one.
pub trait Named {
    /// As CALL finds it, see [`ProgramNames::defined`].
    fn name(&self) -> &str;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Call,
    Cancel,
    /// SET ... TO ENTRY, whose name FOLD-CALL-NAME of Micro Focus does not affect (HRCDRHCDIR3F).
    Entry,
}

impl By {
    /// The names which one in the statement is, by the rules `names` of the program with the statement.
    fn wanted(self, names: ProgramNames, name: &str, is_outer: bool, is_dynamic: bool) -> Vec<Pointed> {
        match self {
            By::Call | By::Cancel => vec![Pointed { name: names.referenced(name, is_outer, is_dynamic), folds_program: false }],
            By::Entry => names.pointed(name, is_outer, is_dynamic),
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
    let mut found = programs.iter().enumerate().filter(|(_, p)| p.parent().is_none()).flat_map(|(i, p)| {
        let wanted = by.wanted(names.unwrap_or_else(|| p.names()), name, true, is_dynamic);
        let has_name = |e: &str| wanted.iter().any(|w| w.is(e, p.names()));
        p.entries().into_iter().enumerate().filter(|(_, e)| has_name(e)).map(|(k, _)| (i, k)).collect::<Vec<_>>()
    });
    match (found.next(), found.next()) {
        (Some(_), Some(_)) => Err(several_entries(name)),
        (first, _) => Ok(first),
    }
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
pub fn find_program<P: Named>(programs: &[P], names: ProgramNames, current: usize, by: By, name: &str, is_dynamic: bool) -> Result<Option<usize>, String> {
    match programs_named(programs, names, current, by, name, is_dynamic)[..] {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        _ => Err(several_programs(name)),
    }
}

/// All programs which a name stands for there, as [`find_program`] looks for them: more than one if they are in the same
/// program, or in none, and have the same name.
pub fn programs_named<P: Named>(programs: &[P], names: ProgramNames, current: usize, by: By, name: &str, is_dynamic: bool) -> Vec<usize> {
    let [outer, contained] = [true, false].map(|is_outer| by.wanted(names, name, is_outer, is_dynamic));
    let has_name = |p: &P| {
        let wanted = if p.parent().is_none() { &outer } else { &contained };
        p.is_program() && wanted.iter().any(|w| w.is(p.name(), p.names()))
    };
    let all_in = |around: Option<usize>| -> Vec<usize> {
        let is_seen = |j: usize| around.is_none() || is_in_scope(programs, j, current);
        let all = programs.iter().enumerate().filter(|&(j, p)| p.parent() == around && has_name(p) && is_seen(j));
        all.map(|(j, _)| j).collect()
    };
    let around = std::iter::successors(Some(current), |&i| programs[i].parent());
    around.map(Some).chain([None]).map(all_in).find(|found| !found.is_empty()).unwrap_or_default()
}

/// Whether CALL and CANCEL go by the names of IBM: then a program which is not in another one
/// and is called with a literal under NODYNAM is a part of the program which calls it.
pub fn has_names_of_ibm(names: ProgramNames) -> bool {
    matches!(names, ProgramNames::IbmCompat | ProgramNames::IbmLongUpper | ProgramNames::IbmLongMixed)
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
