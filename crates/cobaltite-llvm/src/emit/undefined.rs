//! Bytes of record areas which READ left undefined, by the rules of `cobaltite_ir::undefined`.
//! Only programs with a file which can have them call the runtime for that. And bytes which are not known
//! after a statement of SQL, by those of `cobaltite_ir::unknown`, in a run where they can arise.

use std::collections::HashSet;

use cobaltite_ir::programs::findings;
use cobaltite_runtime::letters::{Finding, Wanted};
use cobaltite_runtime::programs::By;
use cobaltite_ir::undefined::{self, At, Reach};
use cobaltite_ir::unknown;
use cobaltite_ir::{Argument, Condition, End, File, FileId, Operand, Operation, Place, Position, Program, Reading};

use super::Gen;

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare void @cbl_used(ptr, ptr, i64, i32, i32)
declare void @cbl_used_behind(ptr, ptr, i64, i64, i32, i32, i32)
declare zeroext i1 @cbl_answered(ptr, i32, ptr, i64)
declare void @cbl_used_by_answer(ptr, ptr, i64, ptr, i64, i32)
declare void @cbl_used_with_zero(ptr, ptr, i64, i32, i32)
declare void @cbl_passes(ptr, ptr, i64, ptr, i64)
declare void @cbl_defines(ptr, ptr, i64)
declare void @cbl_no_value(ptr, ptr, i64, i32)
declare void @cbl_forget_reads(ptr, ptr, i64)
declare void @cbl_writing(ptr, i32, i32)
declare void @cbl_follow_number(ptr)
declare void @cbl_hostfd(ptr, i32, i32, i32)
declare void @cbl_read_marks(ptr)
declare void @cbl_read_refused(ptr, i32)
declare void @cbl_carry_take(ptr, ptr, i64, i32)
declare void @cbl_carry_put(ptr, ptr, i64, i1)
declare zeroext i1 @cbl_some_undefined(ptr)
declare zeroext i1 @cbl_some_not_known(ptr)
declare void @cbl_known(ptr, ptr, i64, i32)
declare void @cbl_knows(ptr, ptr, i64)
declare void @cbl_not_known_take(ptr, ptr, i64)
declare void @cbl_not_known_take_result(ptr, i32)
declare void @cbl_not_known_argument(ptr, ptr, i64, i32)
declare void @cbl_not_known_put(ptr, ptr, i64, i1)
";

/// The statements before which a program forgets the marks, if a file of it can have them.
pub(super) fn tracked(p: &Program) -> Option<HashSet<At>> {
    undefined::has_tracked(p).then(|| undefined::forgetting(p))
}

impl Gen<'_> {
    pub(super) fn program_tracks(&self) -> bool {
        undefined::has_tracked(&self.programs[self.program])
    }

    /// Checks the places which are used, of those which can have undefined bytes. They are only found if there are such bytes, as in
    /// the interpreter: a place which is not valid is told by the statement itself, if it gets there.
    fn check_used(&mut self, places: &[&Place]) {
        let program = &self.programs[self.program];
        let watched: Vec<&Place> = places.iter().copied().filter(|p| undefined::is_watched(program, p)).collect();
        let which = self.program as u32;
        self.if_some_undefined(&watched, |g, p| {
            let a = g.place(p);
            let name = g.text(&p.name);
            g.line(format!("call void @cbl_used(ptr %ctx, ptr {}, i64 {}, i32 {name}, i32 {which})", a.ptr, a.len));
        });
    }

    /// Does this for each of the places, if there are bytes which are undefined.
    fn if_some_undefined(&mut self, places: &[&Place], mut each: impl FnMut(&mut Self, &Place)) {
        if places.is_empty() {
            return;
        }
        let on = self.looks_at_undefined();
        places.iter().for_each(|p| each(self, p));
        self.line(format!("br label %{on}"));
        self.start(&on);
    }

    /// Before the program `called` is entered: READ must not have left undefined what is after an argument, as far as that reaches with its
    /// parameter ([`undefined::reach_behind`]). `at` are where the arguments are, and the bytes from there to the ends of their records.
    pub(super) fn check_behind(&mut self, called: usize, arguments: &[Argument], at: &[(String, String)]) {
        let programs = self.programs;
        if !undefined::can_leave_short(programs) {
            return;
        }
        let (caller, callee) = (&programs[self.program], &programs[called]);
        let asked: Vec<_> = (arguments.iter().zip(at).enumerate()).filter_map(|(n, (a, at))| Some((n, a, at, undefined::reach_behind(caller, a, callee, n)?))).collect();
        if asked.is_empty() {
            return;
        }
        let on = self.looks_at_undefined();
        for (n, a, (ptr, len), reach) in asked {
            let bytes = match reach {
                Reach::Bytes(size) => size as i64,
                Reach::ToEnd => -1,
            };
            let (argument, name, parameter) = (self.text(&a.place.name), self.text(&callee.name), self.text(&callee.parameters[n]));
            self.line(format!("call void @cbl_used_behind(ptr %ctx, ptr {ptr}, i64 {len}, i64 {bytes}, i32 {argument}, i32 {name}, i32 {parameter})"));
        }
        self.line(format!("br label %{on}"));
        self.start(&on);
    }

    /// The same for a CALL of the name at `name`, which no program has, if something else answers it ([`undefined::reach_of_answer`]).
    pub(super) fn check_behind_answered(&mut self, name: &str, length: &str, arguments: &[Argument]) {
        let programs = self.programs;
        let (which, caller) = (self.program, &programs[self.program]);
        let asked: Vec<&Argument> = arguments.iter().filter(|a| undefined::reach_of_answer(caller, a).is_some()).collect();
        if !undefined::can_leave_short(programs) || asked.is_empty() {
            return;
        }
        let on = self.looks_at_undefined();
        let answered = self.call("i1", "cbl_answered", &format!("ptr %ctx, i32 {which}, ptr {name}, i64 {length}"));
        let find = self.label();
        self.line(format!("br i1 {answered}, label %{find}, label %{on}"));
        self.start(&find);
        for a in asked {
            let (ptr, len) = self.argument_range(a);
            let argument = self.text(&a.place.name);
            self.line(format!("call void @cbl_used_by_answer(ptr %ctx, ptr {name}, i64 {length}, ptr {ptr}, i64 {len}, i32 {argument})"));
        }
        self.line(format!("br label %{on}"));
        self.start(&on);
    }

    /// What comes next is only done if there are bytes which are undefined. Gives the label after it.
    fn looks_at_undefined(&mut self) -> String {
        let some = self.call("i1", "cbl_some_undefined", "ptr %ctx");
        let (look, on) = (self.label(), self.label());
        self.line(format!("br i1 {some}, label %{look}, label %{on}"));
        self.start(&look);
        on
    }

    /// The marks of these places are forgotten.
    fn forget(&mut self, places: &[&Place]) {
        let program = &self.programs[self.program];
        let watched: Vec<&Place> = places.iter().copied().filter(|p| undefined::is_watched(program, p)).collect();
        self.if_some_undefined(&watched, |g, p| {
            let a = g.place(p);
            g.line(format!("call void @cbl_defines(ptr %ctx, ptr {}, i64 {})", a.ptr, a.len));
        });
    }

    /// [MF] HOSTFD (HRCDRHCDIR8S): the files whose record area is there only while they are open, and
    /// which this operation, end or condition reaches, must be open: UFI039.
    fn check_hostfd(&mut self, reached: Vec<(FileId, String)>) {
        if reached.is_empty() {
            return;
        }
        let which = self.program as u32;
        for (file, place) in reached {
            let Some(&index) = self.files.get(&(self.program, file)) else { continue };
            let file_name = self.programs[self.program].files[file].name.clone();
            let text = self.text(&cobaltite_ir::hostfd::not_open_text(&place, &file_name));
            self.line(format!("call void @cbl_hostfd(ptr %ctx, i32 {which}, i32 {index}, i32 {text})"));
        }
    }

    fn hostfd_operation(&self, operation: &Operation, position: &Position) -> Vec<(FileId, String)> {
        let p = &self.programs[self.program];
        if !cobaltite_ir::hostfd::any(p) {
            return Vec::new();
        }
        cobaltite_ir::hostfd::operation_files(p, operation, position)
    }

    pub(super) fn before_operation(&mut self, operation: &Operation, position: &Position, forgetting: Option<&HashSet<At>>) {
        let reached = self.hostfd_operation(operation, position);
        self.check_hostfd(reached);
        let Some(forgetting) = forgetting else { return };
        let used = undefined::used(&self.programs[self.program], operation);
        self.check_used(&used.iter().map(|p| &**p).collect::<Vec<_>>());
        if !undefined::is_followed(operation) && forgetting.contains(&undefined::at(position)) {
            self.forget_changed(operation);
            return;
        }
        // [MF] A locked record leaves in doubt what the RELATIVE KEY has: UFI037.
        let keeps_addresses = || self.programs.iter().any(undefined::keeps_addresses);
        if matches!(operation, Operation::Read { file, by: Reading::Next | Reading::Previous, .. } if undefined::follows_number(&self.programs[self.program], *file, keeps_addresses())) {
            self.line("call void @cbl_follow_number(ptr %ctx)");
        }
        if let Operation::Write { record, .. } | Operation::Rewrite { record, .. } = operation {
            if undefined::is_watched(&self.programs[self.program], record) {
                let name = self.text(&record.name);
                let which = self.program as u32;
                self.line(format!("call void @cbl_writing(ptr %ctx, i32 {which}, i32 {name})"));
            }
        }
    }

    /// Where a WRITE goes to the next page of a file with LINAGE: the values of LINAGE are used then.
    pub(super) fn before_page(&mut self, file: &File) {
        if self.program_tracks() {
            self.check_used(&undefined::page_uses(file));
        }
        self.check_known(&unknown::page_places(file));
    }

    pub(super) fn after_operation(&mut self, operation: &Operation, tracks: bool) {
        // A READ which can leave bytes undefined where they are not followed.
        if let Operation::Read { file, .. } = operation {
            let p = &self.programs[self.program];
            if let Some(text) = undefined::refused_short(&p.rules, &p.files[*file]) {
                let text = self.text(&text);
                self.line(format!("call void @cbl_read_refused(ptr %ctx, i32 {text})"));
            }
        }
        if !tracks {
            return;
        }
        match operation {
            Operation::Fill { to, pieces } => {
                let a = self.place(to);
                let hostfd = cobaltite_ir::hostfd::any(&self.programs[self.program]);
                if hostfd {
                    // [MF] HOSTFD (HRCDRHCDIR8S): INITIALIZE leaves FILLER undefined, which no piece fills.
                    self.line(format!("call void @cbl_forget_reads(ptr %ctx, ptr {}, i64 {})", a.ptr, a.len));
                    for (offset, bytes) in pieces {
                        if bytes.is_empty() {
                            continue;
                        }
                        let at = self.value();
                        self.line(format!("{at} = getelementptr i8, ptr {}, i64 {offset}", a.ptr));
                        self.line(format!("call void @cbl_defines(ptr %ctx, ptr {at}, i64 {})", bytes.len()));
                    }
                } else {
                    self.line(format!("call void @cbl_defines(ptr %ctx, ptr {}, i64 {})", a.ptr, a.len));
                }
            }
            Operation::Read { file, .. } => {
                let p = &self.programs[self.program];
                if undefined::tracks(&p.rules, &p.files[*file]) || undefined::rest_in_doubt(&p.files[*file]) {
                    self.line("call void @cbl_read_marks(ptr %ctx)");
                }
            }
            _ => {}
        }
    }

    pub(super) fn before_end(&mut self, end: &End, tracks: bool) {
        let reached = {
            let p = &self.programs[self.program];
            if cobaltite_ir::hostfd::any(p) {
                cobaltite_ir::hostfd::end_files(p, end)
            } else {
                Vec::new()
            }
        };
        self.check_hostfd(reached);
        if !tracks {
            return;
        }
        if let Some(is_routine) = self.is_routine_called(end) {
            // [MF] A routine which is executed asks itself for the bytes which it reads, and forgets only the marks of those which it puts.
            let (routine, program, on) = (self.label(), self.label(), self.label());
            self.line(format!("br i1 {is_routine}, label %{routine}, label %{program}"));
            self.start(&routine);
            self.check_used(&undefined::end_uses_of_routine(&self.programs[self.program], end));
            self.line(format!("br label %{on}"));
            self.start(&program);
            self.check_used(&undefined::end_uses_before_call(&self.programs[self.program], end));
            self.forget_called(end);
            self.line(format!("br label %{on}"));
            self.start(&on);
            return;
        }
        self.check_used(&undefined::end_uses_before_call(&self.programs[self.program], end));
        if undefined::called(end).is_some() {
            self.forget_called(end);
        } else if !undefined::end_is_followed(end) {
            match undefined::end_forgotten(end) {
                None => self.forget_own(),
                Some(places) => self.forget(&places),
            }
        }
    }

    /// Whether this end calls a routine which is executed, asked when the program runs, or `None` if it cannot: as `calls_routine` of
    /// the interpreter. The name in an item is found here, so what it is found with has to be defined.
    fn is_routine_called(&mut self, end: &End) -> Option<String> {
        let End::Call { program: name, otherwise, letters, .. } = end else { return None };
        let has_phrase = otherwise.is_some();
        let (programs, is_dynamic) = (self.programs, !self.programs[self.program].calls_statically);
        match name {
            Operand::Text(bytes) => {
                let (name, source) = self.literal_name(bytes).ok()?;
                let in_capitals = letters.as_ref().and_then(|l| l.name_in_capitals.as_ref());
                let found = findings(programs, self.program, &Wanted { name: &name, in_capitals, by: By::Call, is_dynamic });
                let is_none = found.contains(&Finding::Nothing);
                if !is_none || !self.can_call_routine(Some(&name)) {
                    return None;
                }
                let (at, length) = self.name_global(source);
                Some(self.calls_routine(&at, &length, is_dynamic, has_phrase))
            }
            Operand::Item(p) if matches!(&*p.kind, cobaltite_runtime::Kind::Text) => {
                self.check_used(&unknown::place_uses(p));
                let at = self.place(p);
                Some(self.calls_routine(&at.ptr, &at.len, true, has_phrase))
            }
            _ => None,
        }
    }

    /// The marks of what the program called can fill.
    fn forget_called(&mut self, end: &End) {
        let program = &self.programs[self.program];
        self.forget(&undefined::call_forgotten_before(program, end));
    }

    /// Where all marks of READ and ACCEPT are forgotten: those of the program's own storage, which
    /// only it marks ([`undefined::own_watched`]); those of the programs which called it stay. The
    /// marks of HOSTFD (nothing filled since OPEN) stay: what they say is not changed by a statement
    /// which is not followed, but by what it does not fill.
    fn forget_own(&mut self) {
        for p in undefined::own_watched(&self.programs[self.program]) {
            let a = self.place(&p);
            self.line(format!("call void @cbl_forget_reads(ptr %ctx, ptr {}, i64 {})", a.ptr, a.len));
        }
    }

    /// Before an operation which is not followed: forgets the marks of what it can change, or all
    /// if that is not known ([`undefined::forgotten`]).
    fn forget_changed(&mut self, operation: &Operation) {
        let program = &self.programs[self.program];
        let Some(places) = undefined::forgotten(program, operation) else { return self.forget_own() };
        self.forget(&places);
    }

    /// Before a comparison or a class condition is evaluated.
    pub(super) fn before_condition(&mut self, c: &Condition) {
        let reached = {
            let p = &self.programs[self.program];
            if cobaltite_ir::hostfd::any(p) {
                cobaltite_ir::hostfd::condition_files(p, c)
            } else {
                Vec::new()
            }
        };
        self.check_hostfd(reached);
        self.check_known(&undefined::condition_uses(c));
        if self.program_tracks() {
            let program = &self.programs[self.program];
            let uses = undefined::condition_uses(c);
            // [MF] Of a status which is not 0 this is known without its number (UCA053).
            match undefined::compared_with_zero(c).filter(|p| undefined::is_watched(program, p)) {
                Some(p) => {
                    self.check_used(&uses.into_iter().filter(|u| !std::ptr::eq(*u, p)).collect::<Vec<_>>());
                    let a = self.place(p);
                    let (name, which) = (self.text(&p.name), self.program);
                    self.line(format!("call void @cbl_used_with_zero(ptr %ctx, ptr {}, i64 {}, i32 {name}, i32 {which})", a.ptr, a.len));
                }
                None => self.check_used(&uses),
            }
        }
    }
}

impl Gen<'_> {
    /// Before an operation: what it uses has to be known.
    pub(super) fn check_known_in(&mut self, operation: &Operation) {
        if self.follows_not_known {
            let programs = self.programs;
            self.check_known(&unknown::checked(operation, &programs[self.program]));
        }
    }

    /// The same before the end of a block.
    pub(super) fn check_known_at_end(&mut self, end: &End) {
        if self.follows_not_known {
            let programs = self.programs;
            self.check_known(&unknown::end_places(end, &programs[self.program]));
        }
    }

    /// These places have to be known. They are only found if something is not known, as in the interpreter: a subscript
    /// which is not valid is told by the operation itself.
    pub(super) fn check_known(&mut self, places: &[&Place]) {
        if !self.follows_not_known || places.is_empty() {
            return;
        }
        let some = self.call("i1", "cbl_some_not_known", "ptr %ctx");
        let (look, on) = (self.label(), self.label());
        self.line(format!("br i1 {some}, label %{look}, label %{on}"));
        self.start(&look);
        for p in places {
            let a = self.place(p);
            let name = self.text(&p.name);
            self.line(format!("call void @cbl_known(ptr %ctx, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
        }
        self.line(format!("br label %{on}"));
        self.start(&on);
    }

    /// What is put at `ptr`, `len` long, is known.
    pub(super) fn knows(&mut self, ptr: &str, len: &str) {
        if self.follows_not_known {
            self.line(format!("call void @cbl_knows(ptr %ctx, ptr {ptr}, i64 {len})"));
        }
    }

    /// Whether a MOVE from `from` [carries](undefined::carries) marks of undefined bytes to `to`:
    /// then the runtime takes those of the bytes at `ptr`, which `len` long, before the move.
    pub(super) fn carry_take(&mut self, from: &Operand, to: &[Place], ptr: &str, len: &str) -> bool {
        let program = &self.programs[self.program];
        let carried = match from {
            Operand::Item(p) if undefined::carries(program, p, to) && undefined::is_watched(program, p) => Some(p),
            _ => None,
        };
        if let Some(p) = carried {
            let name = self.text(&p.name);
            self.line(format!("call void @cbl_carry_take(ptr %ctx, ptr {ptr}, i64 {len}, i32 {name})"));
        }
        let carries = carried.is_some();
        carries
    }

    /// After the move to the receiving item `to`, at `ptr` and `len` long: it gets the marks taken.
    pub(super) fn carry_put(&mut self, to: &Place, ptr: &str, len: &str) {
        let justified = undefined::is_justified(to);
        self.line(format!("call void @cbl_carry_put(ptr %ctx, ptr {ptr}, i64 {len}, i1 {justified})"));
    }
}
