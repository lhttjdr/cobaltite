//! Which program a CALL or CANCEL with a name finds. The interpreter finds it when the
//! statement is executed, and compiled programs when they are compiled, if the name is a literal.

use cobaltite_runtime::letters::{Finding, Reading, Wanted};
use cobaltite_runtime::programs::{names_for_entries, By, Named, Way};

use crate::{Address, Area, Condition, End, Operand, Operation, Position, Program, Unit};

impl Named for Program {
    fn name(&self) -> &str {
        &self.name
    }

    fn name_in_capitals(&self) -> Option<&crate::InCapitals> {
        self.name_in_capitals.as_ref()
    }

    fn file_name(&self) -> Option<&str> {
        self.file_name.as_deref()
    }

    fn ranked_file(&self) -> Option<&str> {
        self.file_name.as_deref().or(self.file_without_id.as_deref())
    }

    fn file_letters(&self) -> Option<cobaltite_runtime::programs::FileLetters> {
        cobaltite_runtime::programs::file_letters(&self.rules, self.windows)
    }

    fn name_without_as(&self) -> &str {
        self.name_without_as.as_deref().unwrap_or(&self.name)
    }

    fn parent(&self) -> Option<usize> {
        self.parent
    }

    fn is_common(&self) -> bool {
        self.is_common
    }

    fn is_seen_inside(&self) -> bool {
        self.is_seen_inside
    }

    fn is_program(&self) -> bool {
        matches!(self.unit, Unit::Program)
    }

    fn is_function(&self) -> bool {
        matches!(self.unit, Unit::Function)
    }

    fn entries(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.name.as_str()).collect()
    }

    fn names(&self) -> cobaltite_rules::ProgramNames {
        self.rules.program_names
    }
}

/// [MF] The program and the entry point which a CALL of this name finds, if no program has it.
pub fn find_entry(programs: &[Program], current: usize, by: By, name: &str, is_dynamic: bool) -> Result<Option<(usize, usize)>, String> {
    cobaltite_runtime::programs::find_entry(programs, names_for_entries(&programs[current].rules), by, name, is_dynamic)
}

/// All which a name can find in the program `current`: more than one thing where the two readings of a name without quotation marks do not
/// agree (`cobaltite_runtime::letters`).
pub fn findings(programs: &[Program], current: usize, wanted: &Wanted) -> Vec<Finding> {
    if cobaltite_rules::libraries::is_before_programs(programs[current].library, wanted.name) {
        return vec![Finding::Nothing];
    }
    cobaltite_runtime::letters::findings(programs, &programs[current].rules, current, wanted)
}

/// Whether a CALL of the name can find a program or an entry point: by one of the readings is enough.
/// `in_capitals`: the second name which the statement itself has, that of a program prototype.
pub fn can_find(programs: &[Program], current: usize, by: By, (name, in_capitals): (&str, Option<&crate::InCapitals>), is_dynamic: bool) -> bool {
    findings(programs, current, &Wanted { name, in_capitals, by, is_dynamic }).iter().any(|f| *f != Finding::Nothing)
}

/// Whether it can find none.
pub fn can_miss(programs: &[Program], current: usize, by: By, (name, in_capitals): (&str, Option<&crate::InCapitals>), is_dynamic: bool) -> bool {
    findings(programs, current, &Wanted { name, in_capitals, by, is_dynamic }).contains(&Finding::Nothing)
}

/// What `cobaltite_runtime::programs::by_file` needs to know of the program with the statement.
pub fn caller(p: &Program) -> cobaltite_runtime::programs::Caller<'_> {
    cobaltite_runtime::programs::Caller { rules: &p.rules, library: p.library, windows: p.windows }
}

/// [MF] The same as [`findings`] for a CALL by a literal, and where that finds nothing, the program whose file has the name. `is_routine`: as for
/// `cobaltite_runtime::programs::by_file`.
pub fn called(programs: &[Program], current: usize, wanted: &Wanted, is_routine: &dyn Fn(&str) -> bool) -> Vec<Finding> {
    let all = findings(programs, current, wanted);
    if all != [Finding::Nothing] || is_extension(programs, wanted.name) {
        return all;
    }
    match cobaltite_runtime::programs::by_file(programs, caller(&programs[current]), wanted.name, wanted.is_dynamic, is_routine) {
        Ok(None) => all,
        Ok(Some(id)) => vec![Finding::Program(id)],
        Err(_) => vec![Finding::SeveralPrograms],
    }
}

/// [MF] Whether a class extension of the run answers a CALL of this name.
pub fn is_extension(programs: &[Program], name: &str) -> bool {
    let name = name.to_lowercase();
    programs.iter().any(|p| matches!(&p.unit, Unit::Class { name: n, extends: Some(_), .. } if *n == name))
}

/// A program of one of several files which are not joined yet, `before` programs of the files before it.
struct Placed<'a> {
    program: &'a Program,
    before: usize,
}

impl Named for Placed<'_> {
    fn name(&self) -> &str {
        Named::name(self.program)
    }

    fn name_in_capitals(&self) -> Option<&crate::InCapitals> {
        Named::name_in_capitals(self.program)
    }

    fn file_name(&self) -> Option<&str> {
        Named::file_name(self.program)
    }

    fn ranked_file(&self) -> Option<&str> {
        self.program.ranked_file()
    }

    fn file_letters(&self) -> Option<cobaltite_runtime::programs::FileLetters> {
        self.program.file_letters()
    }

    fn name_without_as(&self) -> &str {
        Named::name_without_as(self.program)
    }

    fn parent(&self) -> Option<usize> {
        self.program.parent.map(|i| i + self.before)
    }

    fn is_common(&self) -> bool {
        Named::is_common(self.program)
    }

    fn is_seen_inside(&self) -> bool {
        Named::is_seen_inside(self.program)
    }

    fn is_program(&self) -> bool {
        self.program.is_program()
    }

    fn is_function(&self) -> bool {
        self.program.is_function()
    }

    fn entries(&self) -> Vec<&str> {
        self.program.entries()
    }

    fn names(&self) -> cobaltite_rules::ProgramNames {
        self.program.names()
    }
}

/// Which program a name stands for, in the program `current`: one in this program, a COMMON one
/// in those around it, or one which is not in another. `is_dynamic`: for a CALL which loads the
/// program, or a CANCEL. `reading`: that which the run has settled, else as the names are written.
pub fn find_program(programs: &[Program], current: usize, by: By, name: &str, is_dynamic: bool, reading: Reading) -> Result<Option<usize>, String> {
    // [GC] Its own routine is before a program of the user.
    if cobaltite_rules::libraries::is_before_programs(programs[current].library, name) {
        return Ok(None);
    }
    cobaltite_runtime::programs::find_program(programs, programs[current].rules.program_names, current, by, name, is_dynamic, reading)
}

/// [MF] The function of the user which [`End::Activate`] in the program `current` names: one of the same source.
pub fn function_named(programs: &[Program], current: usize, name: &str) -> Option<usize> {
    programs.iter().position(|p| matches!(p.unit, Unit::Function) && p.name == name && p.source == programs[current].source)
}

/// What a CALL can find: `None` if the name is only known when the program runs.
struct Found(Option<Vec<Finding>>);

impl Found {
    fn is_or_can_be(&self, id: usize) -> bool {
        self.0.as_ref().is_none_or(|all| all.iter().any(|f| matches!(f, Finding::Program(i) | Finding::Entry(i, _) if *i == id)))
    }

    fn can_enter(&self, id: usize) -> bool {
        self.0.as_ref().is_none_or(|all| all.iter().any(|f| matches!(f, Finding::Entry(i, _) if *i == id)))
    }
}

/// [MF] Why a program with STICKY-LINKAGE"2", or with "1" and an ENTRY, ends the run at a call which does not pass a
/// parameter whose link is kept to a copy BY CONTENT of a call before (HRCDRHCDIR6S). The same text in the interpreter,
/// compiled programs and Java.
pub fn kept_copy(name: &str, value: &str) -> String {
    format!("not supported: {name} is not passed, and with STICKY-LINKAGE\"{value}\" of Micro Focus it keeps the link of the call before, which passed it BY CONTENT: that copy was made for the call, and what is there after it its page does not tell (HRCDRHCDIR6S)")
}

/// [MF] The programs which can keep the link of a parameter to a copy, BY CONTENT or of a literal, which is gone after the call
/// it was made for, each with the value of STICKY-LINKAGE (HRCDRHCDIR6S). The interpreter refuses the call which would use
/// such a link; compiled programs and Java refuse these programs when their name is a program name, and refuse at the call
/// which omits the parameter when the program is only called by the name of its file (`kept_copy`). A copy comes from a CALL
/// of the program itself, or of one which passes on what it was called with. With "1" a CALL has to enter it by an ENTRY
/// too, as only that keeps links. A CALL which only a file names is not counted: a description of the input (`is_described`
/// of the interpreter) can answer before the file, and compiled programs and Java check the kept link when the call is made.
pub fn keep_links_to_copies(programs: &[&Program]) -> Vec<(usize, &'static str)> {
    let kept: Vec<(usize, &'static str)> = programs.iter().enumerate().filter_map(|(i, p)| Some((i, p.keeps_links()?))).collect();
    if kept.is_empty() {
        return kept;
    }
    let find = |from: usize, name: &Operand, letters: Option<&crate::CallLetters>| {
        let (Operand::Text(name), is_dynamic) = (name, !programs[from].calls_statically) else { return Found(None) };
        let Ok(name) = programs[from].name_of_bytes(name) else { return Found(None) };
        let in_capitals = letters.and_then(|l| l.name_in_capitals.as_ref());
        let wanted = Wanted { name: name.trim_matches([' ', '\0']), in_capitals, by: By::Call, is_dynamic };
        let all = cobaltite_runtime::letters::findings(programs, &programs[from].rules, from, &wanted);
        Found(Some(all).filter(|all| !all.iter().any(|f| matches!(f, Finding::SeveralPrograms | Finding::SeveralEntries))))
    };
    let ends = || programs.iter().enumerate().flat_map(|(from, p)| p.blocks.iter().map(move |b| (from, &b.end)));
    let calls: Vec<_> = ends()
        .filter_map(|(from, end)| match end {
            End::Call { program, arguments, letters, .. } => Some((from, find(from, program, letters.as_deref()), arguments)),
            _ => None,
        })
        .collect();
    // A method can be called with a copy where any INVOKE passes one.
    let passes = |i: &crate::objects::Invoke| !i.arguments.is_empty() || i.cobol.iter().flatten().any(|a| a.is_copy);
    let invokes_with_copies = ends().any(|(_, end)| matches!(end, End::Invoke(i) if passes(i)));
    let mut gets: Vec<bool> = programs.iter().map(|p| invokes_with_copies && !matches!(p.unit, Unit::Program)).collect();
    loop {
        let before = gets.clone();
        for (from, found, arguments) in &calls {
            // Its own parameters, and those of the programs around it.
            let has_copies = std::iter::successors(Some(*from), |&i| programs[i].parent).any(|i| gets[i]);
            let is_own = |area: &Area| matches!(area, Area::Own | Area::Outer(_) | Area::External(_));
            if arguments.iter().any(|a| a.is_copy || has_copies && !is_own(&a.place.area)) {
                (0..programs.len()).filter(|&i| found.is_or_can_be(i)).for_each(|i| gets[i] = true);
            }
        }
        if gets == before {
            break;
        }
    }
    let is_entered = |id: usize| calls.iter().any(|(_, found, _)| found.can_enter(id));
    kept.into_iter().filter(|&(i, value)| gets[i] && (value == "2" || is_entered(i))).collect()
}

/// Whether a program which is given, in whatever source, has the name: for the text of a refusal of a routine which is
/// before it.
pub fn is_given(programs: &[Program], name: &str) -> bool {
    programs.iter().any(|p| matches!(p.unit, Unit::Program) && p.name == name)
}

/// The programs of several files which are not joined yet.
fn placed<'a>(files: &[&'a [Program]]) -> Vec<Placed<'a>> {
    let mut programs: Vec<Placed> = Vec::new();
    for file in files {
        let before = programs.len();
        programs.extend(file.iter().map(|program| Placed { program, before }));
    }
    programs
}

/// All addresses of programs which a program takes, SET ... TO ENTRY and [MF] ADDRESS OF PROGRAM, in statements and in conditions, each with its
/// position. Everything which looks for them asks this.
pub fn program_addresses(p: &Program) -> Vec<(&Address, &Position)> {
    let mut out = Vec::new();
    for b in &p.blocks {
        for (o, position) in &b.operations {
            if let Operation::Point { at: at @ (Address::Program(_) | Address::Outermost(_)), .. } = o {
                out.push((at, position));
            }
        }
        if let End::Branch { condition, .. } = &b.end {
            addresses_in(condition, &b.end_position, &mut out);
        }
    }
    out
}

fn addresses_in<'p>(c: &'p Condition, position: &'p Position, out: &mut Vec<(&'p Address, &'p Position)>) {
    match c {
        Condition::Not(c) => addresses_in(c, position, out),
        Condition::And(a, b) | Condition::Or(a, b) => [a, b].into_iter().for_each(|c| addresses_in(c, position, out)),
        Condition::Observed { inner, position, .. } => addresses_in(inner, position, out),
        Condition::Addresses(a, _, b) => out.extend([a, b].into_iter().filter(|a| matches!(a, Address::Program(_) | Address::Outermost(_))).map(|a| (a, position))),
        Condition::Always(_)
        | Condition::Numbers(..)
        | Condition::Texts(..)
        | Condition::MixedTexts(..)
        | Condition::MayBeBetween { .. }
        | Condition::Same(..)
        | Condition::Class(..)
        | Condition::Characters(..)
        | Condition::Switch(..)
        | Condition::Debugging
        | Condition::Failed
        | Condition::Succeeded
        | Condition::AreaKept
        | Condition::Sql(_)
        | Condition::Fail(_)
        | Condition::Like(..)
        | Condition::Omitted(_)
        | Condition::Called
        | Condition::InstanceOf { .. } => {}
    }
}

/// What the address of a program names, and how the statement looks for it.
pub fn named_by(address: &Address) -> Option<(&Operand, By, &'static str)> {
    match address {
        Address::Program(name) => Some((name, By::Entry, "SET ... TO ENTRY")),
        Address::Outermost(name) => Some((name, By::Address, "ADDRESS OF PROGRAM")),
        Address::Null | Address::In(_) | Address::Of(_) => None,
    }
}

/// [MF] Before the run: each ADDRESS OF PROGRAM with a literal for which no program was given, so that its value is NULL
/// (HRLHLHCLANU045F012): the index of the program among those of all files, the position and the warning. A name in an item is told when it has
/// given NULL. `is_answered`: something else than a program answers the name, or it is a routine of the run-time system.
pub fn missing_programs(files: &[&[Program]], is_answered: &dyn Fn(&Program, &str) -> bool) -> Vec<(usize, Position, String)> {
    addresses_not_found(files, By::Address, is_answered, &|_, name| Some(cobaltite_runtime::programs::not_given(name, None)))
}

/// [MF] Before the run: each SET ... TO ENTRY with a literal which is the name of a routine of the run-time system and of nothing in the run: the
/// SET goes on, and a CALL of the pointer ends the run (HRLHLHPDFC03). As [`missing_programs`]; `warned`: the warning for the name of such a
/// routine.
pub fn addresses_of_routines(files: &[&[Program]], is_answered: &dyn Fn(&Program, &str) -> bool, warned: &dyn Fn(&str) -> Option<String>) -> Vec<(usize, Position, String)> {
    // The rule on pointers which gives the address of an error procedure for a name which is not there.
    let gives_address = |p: &Program| p.rules.pointers == cobaltite_rules::Pointers::MicroFocus;
    addresses_not_found(files, By::Entry, is_answered, &|p, name| if gives_address(p) { warned(name) } else { None })
}

/// Each address of a program by a literal, looked for as `sought`, which no program and no entry point has, no routine of the library, and nothing
/// that is answered: with what `told` says of it.
fn addresses_not_found(
    files: &[&[Program]],
    sought: By,
    is_answered: &dyn Fn(&Program, &str) -> bool,
    told: &dyn Fn(&Program, &str) -> Option<String>,
) -> Vec<(usize, Position, String)> {
    let programs = placed(files);
    let mut out = Vec::new();
    for (i, p) in programs.iter().map(|p| p.program).enumerate() {
        for (address, position) in program_addresses(p) {
            let Some((Operand::Text(bytes), by, statement)) = named_by(address).filter(|(_, by, _)| *by == sought) else { continue };
            let Ok(name) = p.called_name(bytes) else { continue };
            let is_routine = cobaltite_rules::libraries::warned(p.library, &name, statement, false).is_some();
            let wanted = Wanted { name: &name, in_capitals: None, by, is_dynamic: !p.calls_statically };
            let is_found = || cobaltite_runtime::letters::findings(&programs, &p.rules, i, &wanted).iter().any(|f| *f != Finding::Nothing);
            if is_routine || is_found() || is_answered(p, &name) {
                continue;
            }
            out.extend(told(p, &name).map(|text| (i, position.clone(), text)));
        }
    }
    each_once(&mut out);
    out
}

/// A statement which is lowered more than once is told once.
fn each_once(all: &mut Vec<(usize, Position, String)>) {
    let mut seen = std::collections::HashSet::new();
    all.retain(|(i, at, text)| seen.insert((*i, format!("{at:?}"), text.clone())));
}

/// Before the run: each CALL, SET ... TO ENTRY and ADDRESS OF PROGRAM, by a literal, of a routine of the library which Cobaltite does not have
/// (`cobaltite_rules::libraries`): the index of the program among those of all files, the position and the warning. The run ends at one which is
/// reached; a name in an item is looked at only there. `is_answered`: the description of the input tells what the call
/// of this program and name does.
pub fn missing_routines(files: &[&[Program]], is_answered: &dyn Fn(&Program, &str) -> bool) -> Vec<(usize, Position, String)> {
    let programs = placed(files);
    let mut out = Vec::new();
    for (i, p) in programs.iter().map(|p| p.program).enumerate() {
        let mut look = |bytes: &[u8], by: By, statement: &str, position: &Position| {
            // What else is wrong with the name is told when the statement is executed.
            let Ok(name) = p.called_name(bytes) else { return };
            let is_dynamic = !p.calls_statically;
            let wanted = Wanted { name: &name, in_capitals: None, by, is_dynamic };
            let is_before = cobaltite_rules::libraries::is_before_programs(p.library, &name);
            let is_found = || cobaltite_runtime::letters::findings(&programs, &p.rules, i, &wanted).iter().any(|f| *f != Finding::Nothing);
            if !is_before && is_found() || is_answered(p, &name) {
                return;
            }
            let is_given = files.iter().any(|file| is_given(file, &name));
            if let Some(text) = cobaltite_rules::libraries::warned(p.library, &name, statement, is_given) {
                out.push((i, position.clone(), text));
            }
        };
        for b in &p.blocks {
            if let End::Call { program: Operand::Text(bytes), .. } = &b.end {
                look(bytes, By::Call, "CALL", &b.end_position);
            }
        }
        for (address, position) in program_addresses(p) {
            if let Some((Operand::Text(bytes), by, statement)) = named_by(address) {
                look(bytes, by, statement, position);
            }
        }
    }
    each_once(&mut out);
    out
}

/// All programs which a name stands for there, see [`find_program`].
pub fn programs_named(programs: &[Program], current: usize, by: By, name: &str, is_dynamic: bool) -> Vec<usize> {
    if cobaltite_rules::libraries::is_before_programs(programs[current].library, name) {
        return Vec::new();
    }
    cobaltite_runtime::programs::programs_named(programs, programs[current].rules.program_names, current, by, name, is_dynamic, Reading::AsWritten, Way::First)
}

/// A program with the names which it would have without AS in its PROGRAM-ID.
struct WithoutAs<'a>(&'a Program);

impl Named for WithoutAs<'_> {
    fn name(&self) -> &str {
        Named::name_without_as(self.0)
    }

    fn parent(&self) -> Option<usize> {
        self.0.parent
    }

    fn is_common(&self) -> bool {
        self.0.is_common
    }

    fn is_seen_inside(&self) -> bool {
        self.0.is_seen_inside
    }

    fn is_program(&self) -> bool {
        self.0.is_program()
    }

    fn names(&self) -> cobaltite_rules::ProgramNames {
        self.0.names()
    }
}

/// Whether a name stands for several programs in the program `current` only because AS gives one of them the name of another
/// one: without AS, [`find_program`] would not find several. Copies of one program, which have the same name after AS and the
/// same one without it, share both, and AS is not why.
pub fn is_shared_by_as(programs: &[Program], current: usize, by: By, name: &str, is_dynamic: bool) -> bool {
    let without: Vec<WithoutAs> = programs.iter().map(WithoutAs).collect();
    let sharing = programs_named(programs, current, by, name, is_dynamic);
    let are_copies = sharing.iter().all(|&i| without[i].name() == without[sharing[0]].name());
    let names = programs[current].rules.program_names;
    sharing.len() > 1 && !are_copies && cobaltite_runtime::programs::programs_named(&without, names, current, by, name, is_dynamic, Reading::AsWritten, Way::First).len() < 2
}
