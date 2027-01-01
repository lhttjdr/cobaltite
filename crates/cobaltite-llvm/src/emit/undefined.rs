//! Bytes of record areas which READ left undefined, by the rules of `cobaltite_ir::undefined`.
//! Only programs with a file which can have them call the runtime for that. And bytes which are not known
//! after a statement of SQL, by those of `cobaltite_ir::unknown`, in a run where they can arise.

use cobaltite_ir::programs::findings;
use cobaltite_runtime::letters::{Finding, Wanted};
use cobaltite_runtime::programs::By;
use cobaltite_ir::checks::{self, Moment};
use cobaltite_ir::undefined::{self, Reach};
use cobaltite_ir::unknown;
use cobaltite_ir::when::first_at_turn;
use cobaltite_ir::{Argument, Condition, End, File, FileId, Operand, Operation, Place, Position, Reading};

use super::{is_always_there, Address, Gen};

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare void @cbl_used(ptr, ptr, i64, i32, i32)
declare void @cbl_used_marks(ptr, ptr, i64, i32, i32)
declare void @cbl_used_behind(ptr, ptr, i64, i64, i32, i32, i32)
declare zeroext i1 @cbl_answered(ptr, i32, ptr, i64)
declare void @cbl_used_by_answer(ptr, ptr, i64, ptr, i64, i32)
declare void @cbl_used_with_zero(ptr, ptr, i64, i32, i32)
declare void @cbl_passes(ptr, ptr, i64, ptr, i64)
declare void @cbl_defines(ptr, ptr, i64)
declare void @cbl_passed_on(ptr, ptr, i64)
declare zeroext i8 @cbl_used_unset(ptr, ptr, i64, i32, i32, ptr, i64)
declare zeroext i8 @cbl_sets(ptr, ptr, i64, ptr, i64)
declare void @cbl_passed_over(ptr, ptr, i64, i32)
declare void @cbl_no_value(ptr, ptr, i64, i32)
declare void @cbl_writing(ptr, i32, i32)
declare void @cbl_follow_number(ptr)
declare void @cbl_hostfd(ptr, i32, i32, i32)
declare void @cbl_read_marks(ptr)
declare void @cbl_read_refused(ptr, i32)
declare void @cbl_carry_take(ptr, ptr, i64, i32)
declare void @cbl_first_element_take(ptr, ptr, i64)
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

impl Gen<'_> {
    pub(super) fn program_tracks(&self) -> bool {
        undefined::has_tracked(&self.programs[self.program]) || !self.programs[self.program].unset.is_empty()
    }

    /// Checks the places which are used, of those which can have undefined bytes. They are only found if there are such bytes, as in
    /// the interpreter: a place which is not valid is told by the statement itself, if it gets there.
    pub(super) fn check_used(&mut self, places: &[&Place]) {
        self.check_used_places(places, &[], true);
    }

    /// The same; without `passes_over` a place which cannot be found ends the run (`checks::passes_over`).
    /// `filled`: places of `unset_filled`, whose `unset` bytes are no use (other marks are still asked).
    fn check_used_places(&mut self, places: &[&Place], filled: &[&Place], passes_over: bool) {
        let program = &self.programs[self.program];
        let watched: Vec<&Place> = places.iter().copied().filter(|p| undefined::is_watched(program, p)).collect();
        let which = self.program as u32;
        let is_filled = |p: &Place| filled.iter().any(|f| std::ptr::eq(*f, p));
        if !undefined::has_tracked(program) {
            for p in watched.iter().copied().filter(|p| !is_filled(p)) {
                let (flag, on) = self.if_flagged(p);
                self.look_at(p, passes_over, |g, a| {
                    let name = g.text(&p.name);
                    let (at, len) = g.whole_of(p);
                    let left = g.call("i8", "cbl_used_unset", &format!("ptr %ctx, ptr {}, i64 {}, i32 {name}, i32 {which}, ptr {at}, i64 {len}", a.ptr, a.len));
                    g.line(format!("store i8 {left}, ptr {flag}"));
                });
                self.line(format!("br label %{on}"));
                self.start(&on);
            }
            return;
        }
        self.if_some_undefined(&watched, |g, p| {
            g.look_at(p, passes_over, |g, a| {
                let name = g.text(&p.name);
                let call = if is_filled(p) { "cbl_used_marks" } else { "cbl_used" };
                g.line(format!("call void @{call}(ptr %ctx, ptr {}, i64 {}, i32 {name}, i32 {which})", a.ptr, a.len));
            });
        });
    }

    /// Finds a place for a look. One which cannot be found is passed over, and does not hide the next one: each is asked for alone.
    fn look_at(&mut self, p: &Place, passes_over: bool, look: impl FnOnce(&mut Self, &Address)) {
        if passes_over {
            return self.if_there(&[p], |g, found| look(g, &found[0]));
        }
        let a = self.place(p);
        look(self, &a);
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
            let (ptr, len, _) = self.argument_range(a);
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

    /// The marks of these places are forgotten. One which cannot be found is passed over, and all other marks stay, as in `forget_places` of
    /// the interpreter.
    fn forget(&mut self, places: &[&Place]) {
        let program = &self.programs[self.program];
        let watched: Vec<&Place> = places.iter().copied().filter(|p| undefined::is_watched(program, p)).collect();
        self.if_some_undefined(&watched, |g, p| {
            g.look_at(p, true, |g, a| g.line(format!("call void @cbl_defines(ptr %ctx, ptr {}, i64 {})", a.ptr, a.len)));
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
            let Some(index) = self.file_number(file) else { continue };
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

    pub(super) fn before_operation(&mut self, operation: &Operation, position: &Position, tracks: bool) {
        let reached = self.hostfd_operation(operation, position);
        self.check_hostfd(reached);
        if !tracks {
            return;
        }
        let passes_over = checks::passes_over(operation, self.rules());
        let used = undefined::used_at(&self.programs[self.program], operation, first_at_turn(operation), Moment::Before);
        let filled = undefined::unset_filled(&self.programs[self.program], operation);
        self.check_used_places(&used.iter().map(|p| &**p).collect::<Vec<_>>(), &filled, passes_over);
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


    /// Where INITIALIZE puts something into the item at `a`, `size` bytes long. What it puts there can be the subscript of the item, so that is
    /// not found again. INITIALIZE leaves FILLER as it was, which no piece fills (Language Reference of 6.4, p. 351;
    /// HRLHLHPDF90B): `cbl_passed_over` tells that. For an item whose length changes, without `size`, `cbl_fill` defines what is filled.
    pub(super) fn fills(&mut self, a: &Address, name: &str, size: Option<usize>, pieces: &[(usize, Vec<u8>)]) {
        if !self.program_tracks() {
            return;
        }
        let name = self.text(name);
        self.line(format!("call void @cbl_passed_over(ptr %ctx, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
        let Some(size) = size else { return };
        for (offset, bytes) in pieces {
            // There is less of a table with fewer occurrences.
            let end = size.min(offset + bytes.len());
            if *offset < end {
                let at = self.value();
                self.line(format!("{at} = getelementptr i8, ptr {}, i64 {offset}", a.ptr));
                self.line(format!("call void @cbl_defines(ptr %ctx, ptr {at}, i64 {})", end - offset));
            }
        }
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
            Operation::Read { file, .. } => {
                let p = &self.programs[self.program];
                if undefined::tracks(&p.rules, &p.files[*file]) || undefined::rest_in_doubt(&p.files[*file]) {
                    self.line("call void @cbl_read_marks(ptr %ctx)");
                }
            }
            // They put bytes back with their marks, or move them.
            Operation::RestoreFrame(_) | Operation::SortTable { .. } if !self.programs[self.program].unset.is_empty() => self.line(format!("call void @again{}()", self.program)),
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
            self.passes_on(end);
            self.check_used(&undefined::end_uses_before_call(&self.programs[self.program], end));
            self.forget_called(end);
            self.line(format!("br label %{on}"));
            self.start(&on);
            return;
        }
        self.passes_on(end);
        self.check_used_places(&undefined::end_uses_before_call(&self.programs[self.program], end), &[], checks::end_passes_over(end));
        if undefined::called(end).is_some() {
            self.forget_called(end);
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
                if is_always_there(p) {
                    let at = self.place(p);
                    return Some(self.calls_routine(&at.ptr, &at.len, true, has_phrase));
                }
                // A name which is not there is no routine: the CALL tells what is wrong with it.
                let is_routine = self.alloca("i1");
                self.line(format!("store i1 false, ptr {is_routine}"));
                self.if_there(&[p], |g, at| {
                    let is = g.calls_routine(&at[0].ptr, &at[0].len, true, has_phrase);
                    g.line(format!("store i1 {is}, ptr {is_routine}"));
                });
                let is = self.value();
                self.line(format!("{is} = load i1, ptr {is_routine}"));
                Some(is)
            }
            _ => None,
        }
    }

    /// The marks of what the program called can fill.
    fn forget_called(&mut self, end: &End) {
        let program = &self.programs[self.program];
        self.forget(&undefined::call_forgotten_before(program, end));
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
                    let (name, which) = (self.text(&p.name), self.program);
                    self.if_some_undefined(&[p], |g, p| {
                        g.look_at(p, true, |g, a| g.line(format!("call void @cbl_used_with_zero(ptr %ctx, ptr {}, i64 {}, i32 {name}, i32 {which})", a.ptr, a.len)));
                    });
                }
                None => self.check_used(&uses),
            }
        }
    }
}

impl Gen<'_> {
    /// At this moment of an operation: what it uses then has to be known.
    pub(super) fn check_known_in(&mut self, operation: &Operation, moment: Moment) {
        if self.follows_not_known {
            let programs = self.programs;
            let passes_over = checks::passes_over(operation, self.rules());
            self.check_known_places(&unknown::checked(operation, &programs[self.program], first_at_turn(operation), moment), passes_over);
        }
    }

    /// Before the receiver `n` of an operation is found, if its looks wait for its turn, as `look_at_turn` of the interpreter.
    pub(super) fn look_at_turn(&mut self, operation: &Operation, n: usize) {
        if n < first_at_turn(operation) {
            return;
        }
        if self.program_tracks() {
            let programs = self.programs;
            let used = undefined::used_at(&programs[self.program], operation, first_at_turn(operation), Moment::Turn(n));
            let filled = undefined::unset_filled(&programs[self.program], operation);
            let places: Vec<&Place> = used.iter().map(|p| &**p).collect();
            self.check_used_places(&places, &filled, true);
        }
        self.check_known_in(operation, Moment::Turn(n));
    }

    /// The same before the end of a block.
    pub(super) fn check_known_at_end(&mut self, end: &End) {
        if self.follows_not_known {
            let programs = self.programs;
            self.check_known_places(&unknown::end_places(end, &programs[self.program]), checks::end_passes_over(end));
        }
    }

    /// These places have to be known. They are only found if something is not known, as in the interpreter: a subscript
    /// which is not valid is told by the operation itself.
    pub(super) fn check_known(&mut self, places: &[&Place]) {
        self.check_known_places(places, true);
    }

    /// The same; without `passes_over` a place which cannot be found ends the run (`checks::passes_over`).
    fn check_known_places(&mut self, places: &[&Place], passes_over: bool) {
        if !self.follows_not_known || places.is_empty() {
            return;
        }
        let some = self.call("i1", "cbl_some_not_known", "ptr %ctx");
        let (look, on) = (self.label(), self.label());
        self.line(format!("br i1 {some}, label %{look}, label %{on}"));
        self.start(&look);
        for p in places {
            self.look_at(p, passes_over, |g, a| {
                let name = g.text(&p.name);
                g.line(format!("call void @cbl_known(ptr %ctx, ptr {}, i64 {}, i32 {name})", a.ptr, a.len));
            });
        }
        self.line(format!("br label %{on}"));
        self.start(&on);
    }

    /// A value was stored at `ptr`, `len` bytes, by code which does not tell the runtime (`cbl_move_to` does): the bytes are not
    /// undefined any more. For the item after RETURNING, which keeps its marks until it gets one (`undefined::call_forgotten_before`).
    pub(super) fn gets_value(&mut self, ptr: &str, len: &str) {
        if self.program_tracks() {
            self.line(format!("call void @cbl_defines(ptr %ctx, ptr {ptr}, i64 {len})"));
        }
    }

    /// [MF] Code of the program itself stores into `to`, which is at `a`: its bytes have a value then.
    pub(super) fn takes_unset(&mut self, to: &Place, a: &Address) {
        if undefined::is_unset(&self.programs[self.program], to) {
            if undefined::has_tracked(&self.programs[self.program]) {
                self.line(format!("call void @cbl_defines(ptr %ctx, ptr {}, i64 {})", a.ptr, a.len));
                return;
            }
            let (flag, on) = self.if_flagged(to);
            let (at, len) = self.whole_of(to);
            let left = self.call("i8", "cbl_sets", &format!("ptr %ctx, ptr {}, i64 {}, ptr {at}, i64 {len}", a.ptr, a.len));
            self.line(format!("store i8 {left}, ptr {flag}"));
            self.line(format!("br label %{on}"));
            self.start(&on);
        }
    }

    /// What comes next is only done while bytes where this place can be may have no value: a byte of the code for each such storage, which is 1 when
    /// an activation begins or comes back, and 0 once the runtime has said that none is left. Gives where that byte is, and the label after it.
    fn if_flagged(&mut self, p: &Place) -> (String, String) {
        let e = p.extent();
        let all = self.flags.entry(self.program).or_default();
        let k = all.iter().position(|r| *r == e).unwrap_or_else(|| {
            all.push(e);
            all.len() - 1
        });
        let flag = format!("getelementptr (i8, ptr @unset{}, i64 {k})", self.program);
        let (v, c, look, on) = (self.value(), self.value(), self.label(), self.label());
        self.line(format!("{v} = load i8, ptr {flag}"));
        self.line(format!("{c} = icmp ne i8 {v}, 0"));
        self.line(format!("br i1 {c}, label %{look}, label %{on}"));
        self.start(&look);
        (flag, on)
    }

    fn whole_of(&mut self, p: &Place) -> (String, usize) {
        let e = p.extent();
        let at = self.value();
        self.line(format!("{at} = getelementptr i8, ptr %local, i64 {}", e.start));
        (at, e.len())
    }

    /// The bytes of program `id` which [`Self::if_flagged`] asks, and what sets them.
    pub(super) fn flags_of(&mut self, id: usize) -> String {
        let n = self.flags.get(&id).map_or(0, |f| f.len()).max(1);
        format!("@unset{id} = internal global [{n} x i8] [{}]\ndefine internal void @again{id}() {{\n  call void @llvm.memset.p0.i64(ptr @unset{id}, i8 1, i64 {n}, i1 false)\n  ret void\n}}\n", vec!["i8 1"; n].join(", "))
    }

    /// [MF] What a CALL passes BY REFERENCE is no use of what has no value.
    fn passes_on(&mut self, end: &End) {
        let program = &self.programs[self.program];
        let passed: Vec<&Place> = undefined::called(end).into_iter().flat_map(|c| c.arguments).filter(|(p, r)| *r && undefined::is_unset(program, p)).map(|(p, _)| p).collect();
        self.if_some_undefined(&passed, |g, p| {
            g.look_at(p, true, |g, a| g.line(format!("call void @cbl_passed_on(ptr %ctx, ptr {}, i64 {})", a.ptr, a.len)));
        });
    }

    /// What is put at `ptr`, `len` long, is known. Alone this is right only where the marks of undefined bytes go at another place: who calls it
    /// says where.
    pub(super) fn knows(&mut self, ptr: &str, len: &str) {
        if self.follows_not_known {
            self.line(format!("call void @cbl_knows(ptr %ctx, ptr {ptr}, i64 {len})"));
        }
    }

    /// Whether a MOVE from `from` [carries](undefined::carries) marks of undefined bytes to `to`, or is the copy which FASTINIT of
    /// INITIALIZE makes from the first element of a table ([`undefined::first_element_copy`]): then the runtime takes those of the
    /// bytes at `ptr`, which `len` long, before the move. For that copy all marks go, also those of ACCEPT ... FROM ENVIRONMENT,
    /// and what it copies is no use of its bytes (HRLHLHPDF90B).
    pub(super) fn carry_take(&mut self, operation: &Operation, from: &Operand, to: &[Place], ptr: &str, len: &str) -> bool {
        if undefined::first_element_copy(operation).is_some() {
            if self.program_tracks() {
                self.line(format!("call void @cbl_first_element_take(ptr %ctx, ptr {ptr}, i64 {len})"));
            }
            return self.program_tracks();
        }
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
