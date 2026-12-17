//! Which program a CALL or CANCEL with a name finds, and what CANCEL does to it. The
//! interpreter and compiled programs both go by these functions.

use cobaltite_rules::ProgramNames;

/// What finding a program by its name needs to know of one.
pub trait Named {
    /// As CALL finds it, see [`ProgramNames::defined`].
    fn name(&self) -> &str;
    /// The program which contains it.
    fn parent(&self) -> Option<usize>;
    fn is_common(&self) -> bool;
    /// It is a program, not a class or a method.
    fn is_program(&self) -> bool;
    /// [MF] The names of the entry points of its ENTRY statements, as CALL finds them.
    fn entries(&self) -> Vec<&str> {
        Vec::new()
    }
    /// The rules of its names, for the names of its entry points.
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

    fn is_program(&self) -> bool {
        (*self).is_program()
    }

    fn entries(&self) -> Vec<&str> {
        (*self).entries()
    }

    fn names(&self) -> ProgramNames {
        (*self).names()
    }
}

/// [MF] The program and which of its entry points a CALL of this name finds, if no program has
/// the name: only programs which are not in others have them (HRLHLHPDF902 of Visual COBOL 11.0).
/// The interpreter and compiled programs both go by this.
pub fn find_entry<P: Named>(programs: &[P], name: &str, is_dynamic: bool) -> Result<Option<(usize, usize)>, String> {
    let mut found = programs.iter().enumerate().filter(|(_, p)| p.parent().is_none()).flat_map(|(i, p)| {
        let wanted = p.names().referenced(name, true, is_dynamic);
        p.entries().into_iter().enumerate().filter(move |(_, e)| *e == wanted).map(move |(k, _)| (i, k)).collect::<Vec<_>>()
    });
    match (found.next(), found.next()) {
        (Some(_), Some(_)) => Err(format!("there are several entry points {name}")),
        (first, _) => Ok(first),
    }
}

/// [MF] A CALL of an entry point of a program which was not called itself, or was cancelled since:
/// an entry point can only be called after the program was (HRPGRHPROG03 of Visual COBOL 11.0).
pub fn entry_before_program(entry: &str, program: &str) -> String {
    format!("CALL of the entry point {entry} before {program} itself was called, which an entry point can only be after (HRPGRHPROG03)")
}

/// Which program a name stands for, in the program `current`, whose rules give `names`: one in
/// this program, a COMMON one in those around it, or one which is not in another.
/// `is_dynamic`: for a CALL which loads the program, or a CANCEL.
pub fn find_program<P: Named>(programs: &[P], names: ProgramNames, current: usize, name: &str, is_dynamic: bool) -> Result<Option<usize>, String> {
    let has_name = |p: &P| p.is_program() && p.name() == names.referenced(name, p.parent().is_none(), is_dynamic);
    let one = |is_it: &dyn Fn(&P) -> bool| {
        let mut found = programs.iter().enumerate().filter(|(_, p)| has_name(p) && is_it(p)).map(|(i, _)| i);
        match (found.next(), found.next()) {
            (_, Some(_)) => Err(format!("there are several programs {name}")),
            (first, None) => Ok(first),
        }
    };
    let mut around = Some(current);
    while let Some(i) = around {
        let inside = one(&|p| p.parent() == Some(i) && (i == current || p.is_common()))?;
        if inside.is_some() {
            return Ok(inside);
        }
        around = programs[i].parent();
    }
    one(&|p| p.parent().is_none())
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
