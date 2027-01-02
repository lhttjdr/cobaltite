//! EXEC CICS: the runtime executes a command with `cobaltite_description::cics::exec`, as the
//! interpreter does. As for EXEC SQL, the code gives with each command a function of its own,
//! `@cics<n>`, which finds where an option of it is when the runtime uses it (see
//! `cobaltite_native::cics::CicsLocate`).
//!
//! LINK calls the program which it starts after the runtime started its level, and again the
//! one which XCTL starts in that level instead; `main` does the same at link level 0. XCTL and
//! RETURN make the programs leave, and so does an abend which goes to the label of HANDLE ABEND of a
//! program which called the one where it is: each function sees that in what the runtime gives after a
//! command or a call, and leaves too, or goes to the block of its label. With START, STOP RUN and
//! RETURN at link level 0 make them leave as well when another task comes after this one, and
//! `main` calls the program of that task.

use std::collections::BTreeSet;

use cobaltite_ir::{Area, Argument, BlockId, Cics, CicsCommand, End, Expression, Operand, Passing, Place, Program};
use cobaltite_native::cics::{CicsMeta, CicsPlace, Compiled, MapField, NameOf, NumberOf, ProgramCics, CALLS, GOES_ON};
use cobaltite_runtime::cics::{Command, Value};
use cobaltite_runtime::figurative_bytes;

use super::Gen;

/// The functions of the runtime for it.
pub(super) const DECLARATIONS: &str = "\
declare i32 @cbl_cics(ptr, i32, ptr, ptr)
declare i32 @cbl_cics_linked(ptr, i32, ptr, ptr)
declare i32 @cbl_unwinding(ptr)
declare i32 @cbl_cics_main(ptr)
declare void @cbl_stop_task(ptr, i32, ptr, i64)
declare i64 @cbl_cics_arguments(ptr, ptr, ptr)
declare void @cbl_alters(ptr, ptr)
declare void @cbl_cics_called(ptr, i32, i1, ptr, i64)
declare void @cbl_eib_arguments(ptr, i32, ptr, i64)
declare void @cbl_eib_outside(ptr, i1, ptr, i64, i1, ptr, i64)
declare i64 @llvm.umin.i64(i64, i64)
";

/// What the function of a command finds: see `cobaltite_native::cics::CicsLocate`.
#[derive(Clone)]
pub(super) enum Entry {
    Place(Place),
    Area(Argument),
    Number(Expression),
    /// A number which is a subscript of an index of each call: at run time it tells or stops for the table, as the
    /// interpreter's `numbers` does (T1350).
    Subscript {
        value: Expression,
        index: cobaltite_ir::UnsetIndexRef,
        max: u64,
        is_asked: bool,
        table: String,
    },
}

/// The labels of HANDLE CONDITION, HANDLE AID and HANDLE ABEND of a program.
pub(super) fn labels(p: &Program) -> BTreeSet<BlockId> {
    let commands = p.blocks.iter().filter_map(|b| if let End::Cics { command, .. } = &b.end { Some(command) } else { None });
    commands.flat_map(|c| &c.options).filter_map(|(_, v)| if let Value::Label(b) = v { Some(*b) } else { None }).collect()
}

impl Gen<'_> {
    /// What program `i` has of CICS, for the runtime.
    pub(super) fn program_cics(&mut self, i: usize) -> Option<ProgramCics> {
        let programs = self.programs;
        let p = &programs[i];
        let c = p.cics.as_ref()?;
        let rc = &p.return_code;
        let (of, at) = self.fixed(i, rc).unwrap_or_else(|| {
            self.refuse("a RETURN-CODE which is not at a fixed place");
            (i, 0)
        });
        let kind = self.t.kind(&rc.kind);
        Some(ProgramCics { has_commarea: c.has_commarea, linkage: c.linkage, uses: c.uses.iter().map(|u| u.to_string()).collect(), return_code: (of as u32, at as u64, rc.size as u64, kind) })
    }

    pub(super) fn cics(&mut self, c: &Cics, then: BlockId) {
        let mut entries: Vec<Entry> = Vec::new();
        let mut add = |e: Entry| {
            entries.push(e);
            entries.len() as u32 - 1
        };
        let mut refused = None;
        let mut options = Vec::new();
        for (name, value) in &c.options {
            let value = match value {
                Value::None => Value::None,
                Value::Name(operand, longest) => {
                    let n = match operand {
                        Operand::Item(p) => NameOf::Item(add(Entry::Place(p.clone()))),
                        Operand::Text(t) | Operand::National(t) => NameOf::Bytes(t.clone()),
                        Operand::Figurative(f) => NameOf::Bytes(figurative_bytes(f, *longest)),
                        Operand::Function(_) | Operand::Number(..) => {
                            refused = Some(format!("{name} of EXEC CICS which is not an item or a literal"));
                            NameOf::Bytes(Vec::new())
                        }
                    };
                    Value::Name(n, *longest)
                }
                Value::Area(a) => Value::Area(add(Entry::Area(a.clone()))),
                Value::Number(e) => {
                    let item = match e {
                        Expression::Item(p) => Some(add(Entry::Place(p.clone()))),
                        _ => None,
                    };
                    Value::Number(NumberOf { value: add(Entry::Number(e.clone())), item })
                }
                Value::Target(p) => Value::Target(add(Entry::Place(p.clone()))),
                Value::Label(b) => Value::Label(*b),
            };
            options.push((name.clone(), value));
        }
        let resp = c.resp.as_ref().map(|p| add(Entry::Place(p.clone())));
        let resp2 = c.resp2.as_ref().map(|p| add(Entry::Place(p.clone())));
        if let Some(what) = refused {
            return self.unsupported(&what);
        }
        let fields = match (c.command, c.options.iter().find(|o| o.0 == "FROM")) {
            (CicsCommand::SendMap, Some((_, Value::Area(a)))) => match self.map_fields(a) {
                Some(fields) => fields,
                None => return self.unsupported("SEND MAP FROM an item whose place is not known when the program is compiled"),
            },
            _ => Vec::new(),
        };
        let command = Command::<Compiled> {
            text: c.text.clone(),
            command: c.command,
            function: c.function,
            options,
            resp,
            resp2,
            handled: c.handled,
        };
        let places = entries
            .iter()
            .map(|e| match e {
                Entry::Place(p) | Entry::Area(Argument { place: p, .. }) => CicsPlace { name: p.name.clone(), kind: self.t.kind(&p.kind), size: p.size as u64 },
                // A number has no kind of its own.
                Entry::Number(_) | Entry::Subscript { .. } => CicsPlace { name: String::new(), kind: u32::MAX, size: 0 },
            })
            .collect();
        let index = self.t.meta.cics.len();
        self.t.meta.cics.push(CicsMeta { command, program: self.program as u32, places, fields });
        let env = self.call_env();
        self.cics_locators.push((index, entries));
        let next = self.call("i32", "cbl_cics", &format!("ptr %ctx, i32 {index}, ptr @cics{index}, ptr {env}"));
        let then = self.to(then);
        match c.command {
            CicsCommand::Link => self.linked(index, &env, &next, &then),
            _ => self.goes_to(&next, Some(&then)),
        }
    }

    /// Where control goes after what the runtime gave, `code`: on to `on` with [`GOES_ON`], to a
    /// label of HANDLE with its block; else the function leaves, as XCTL, RETURN or an abend
    /// want, up to the LINK of the level, to the start of the run or to a label of a program
    /// which called it.
    pub(super) fn goes_to(&mut self, code: &str, on: Option<&str>) {
        let leave = self.label();
        let mut cases = String::new();
        if let Some(on) = on {
            cases += &format!(" i32 {GOES_ON}, label %{on}");
        }
        for b in self.labels.clone() {
            let to = self.to(b);
            cases += &format!(" i32 {b}, label %{to}");
        }
        self.line(format!("switch i32 {code}, label %{leave} [{cases} ]"));
        self.start(&leave);
        self.leave_function();
    }

    /// The programs for CICS which LINK and XCTL can start.
    fn startable(&self) -> Vec<usize> {
        (0..self.programs.len()).filter(|&i| self.programs[i].cics.is_some() && self.programs[i].parent.is_none()).collect()
    }

    /// After LINK `index`, which gave `next`: the program which it starts is called, as the
    /// program of a level, until the level ends; then on to `then`, or this one leaves too.
    fn linked(&mut self, index: usize, env: &str, next: &str, then: &str) {
        let slot = self.alloca("i32");
        self.line(format!("store i32 {next}, ptr {slot}"));
        let (dispatch, other) = (self.label(), self.label());
        self.line(format!("br label %{dispatch}"));
        self.start(&dispatch);
        let k = self.value();
        self.line(format!("{k} = load i32, ptr {slot}"));
        let cases: Vec<(usize, String)> = self.startable().into_iter().map(|i| (i, self.label())).collect();
        let arms: String = cases.iter().map(|(i, l)| format!(" i32 {}, label %{l}", CALLS - *i as i32)).collect();
        self.line(format!("switch i32 {k}, label %{other} [{arms} ]"));
        for (id, label) in cases {
            self.start(&label);
            self.enter_program(id);
            self.line(format!("call void @cbl_caller(ptr %ctx, i32 {})", self.program));
            self.call_level(id);
            self.line("call void @cbl_caller_back(ptr %ctx)");
            self.line(format!("call void @cbl_came_back(ptr %ctx, i32 {id})"));
            let after = self.call("i32", "cbl_cics_linked", &format!("ptr %ctx, i32 {index}, ptr @cics{index}, ptr {env}"));
            self.line(format!("store i32 {after}, ptr {slot}"));
            self.line(format!("br label %{dispatch}"));
        }
        self.start(&other);
        self.goes_to(&k, Some(then));
    }

    /// Calls program `id` as the program of the current level, with what the runtime has for it.
    fn call_level(&mut self, id: usize) {
        let (args, lens) = (self.alloca("ptr"), self.alloca("ptr"));
        let count = self.call("i64", "cbl_cics_arguments", &format!("ptr %ctx, ptr {args}, ptr {lens}"));
        let (a, l) = (self.value(), self.value());
        self.line(format!("{a} = load ptr, ptr {args}"));
        self.line(format!("{l} = load ptr, ptr {lens}"));
        self.line(format!("call void @p{id}(ptr %ctx, ptr {a}, ptr {l}, i64 {count}, i1 true, i32 -1)"));
    }

    /// The end of `main` when a program can be started by XCTL at link level 0: after the
    /// program at link level 0 came back, the runtime tells which one starts then, until none.
    pub(super) fn main_levels(&mut self) -> String {
        self.body.clear();
        self.allocas.clear();
        self.next = 0;
        self.line("br label %main.next");
        self.start("main.next");
        let k = self.call("i32", "cbl_cics_main", "ptr %ctx");
        let cases: Vec<(usize, String)> = self.startable().into_iter().map(|i| (i, self.label())).collect();
        let arms: String = cases.iter().map(|(i, l)| format!(" i32 {}, label %{l}", CALLS - *i as i32)).collect();
        self.line(format!("switch i32 {k}, label %main.end [{arms} ]"));
        for (id, label) in cases {
            self.start(&label);
            self.enter_program(id);
            self.call_level(id);
            self.line(format!("call void @cbl_came_back(ptr %ctx, i32 {id})"));
            self.line("br label %main.next");
        }
        self.start("main.end");
        format!("{}{}", self.allocas, self.body)
    }

    /// The fields of the record of SEND MAP FROM, as the interpreter's `fields` takes them, from
    /// the start of the place: `None` if where it is in its record is not always the same.
    fn map_fields(&mut self, a: &Argument) -> Option<Vec<MapField>> {
        let p = &a.place;
        if !p.subscripts.is_empty() || p.part.is_some() || p.cut.is_some() || p.slides.is_some() {
            return None;
        }
        // As the program has it which it belongs to.
        let (up, own) = match p.area {
            Area::Outer(up) => (up, Area::Own),
            Area::OuterParameter(up, n) => (up, Area::Parameter(n)),
            other => (0, other),
        };
        let range = p.address..p.address + p.size;
        let programs = self.programs;
        let data = &programs[self.outer(up)].data;
        let mut all = Vec::new();
        for d in data.iter().filter(|d| d.area == own && !d.is_group && d.name != "FILLER") {
            let mut places = vec![(d.address, String::new())];
            for &(stride, max) in &d.tables {
                let mut next = Vec::new();
                for (at, subscripts) in &places {
                    let comma = if subscripts.is_empty() { "" } else { ", " };
                    next.extend((0..max as usize).map(|i| (at + i * stride, format!("{subscripts}{comma}{}", i + 1))));
                }
                places = next;
            }
            for (at, subscripts) in places.into_iter().filter(|x| x.0 >= range.start && x.0 + d.size <= range.end) {
                let name = if subscripts.is_empty() { d.name.clone() } else { format!("{}({subscripts})", d.name) };
                all.push((at, d.groups.last().is_none_or(|g| *g != p.name), name, d));
            }
        }
        // Where several are at the same place, that of the record itself.
        all.sort_by_key(|x| (x.0, x.1));
        Some(
            all.into_iter()
                .map(|(at, _, name, d)| MapField { offset: (at - range.start) as u64, size: d.size as u64, kind: self.t.kind(&d.kind), name })
                .collect(),
        )
    }

    /// The function which finds what `%which` of command `index` is, when the runtime uses it:
    /// as `cobaltite_native::cics::CicsLocate` tells; `with_numbers`: as
    /// `cobaltite_native::markup::MarkupLocate` tells, with the numbers of occurrences. For the screen (`scr`) what finds an item is looked at
    /// here, where the runtime finds it: a field which ACCEPT filled can be the subscript of the next (as `find` of the interpreter). The others
    /// have their look before the statement (`undefined::command_uses`), or in the runtime.
    pub(super) fn cics_locator(&mut self, prefix: &str, index: usize, entries: &[Entry], with_numbers: bool) {
        use cobaltite_native::cics::{ADDRESS, ARGUMENT};
        let asks = prefix == "scr";
        self.body.clear();
        self.allocas.clear();
        self.next = 0;
        let mut cases = String::new();
        for (which, e) in entries.iter().enumerate() {
            let label = format!("entry{which}");
            let _ = std::fmt::Write::write_fmt(&mut cases, format_args!(" i32 {which}, label %{label}"));
            self.start(&label);
            match e {
                Entry::Place(p) => {
                    if asks {
                        self.asks_in_locator(&cobaltite_ir::undefined::finds(p));
                    }
                    // Its subscripts are read here, not at the statement; the item itself where it is used.
                    if !with_numbers {
                        let uses = cobaltite_ir::unknown::place_uses(p);
                        self.check_known(&uses[..uses.len() - 1]);
                    }
                    self.given_numbers = with_numbers.then_some(p as *const Place);
                    self.located(p);
                    self.given_numbers = None;
                }
                Entry::Number(n) => {
                    if asks {
                        self.asks_in_locator(&cobaltite_ir::unknown::expression_uses(n));
                    } else {
                        self.check_known(&cobaltite_ir::unknown::expression_uses(n));
                    }
                    let h = self.evaluate(n);
                    let wide = self.value();
                    self.line(format!("{wide} = zext i32 {h} to i64"));
                    self.line(format!("store i64 {wide}, ptr %len"));
                    self.line("ret void");
                }
                Entry::Subscript { value, index, max, is_asked, table } => {
                    self.quiet_index += 1;
                    let h = self.evaluate(value);
                    self.quiet_index -= 1;
                    let unset = self.flag_is_unset(index);
                    let (check, after) = (self.label(), self.label());
                    self.line(format!("br i1 {unset}, label %{check}, label %{after}"));
                    self.start(&check);
                    let text = self.text(&cobaltite_runtime::statements::index_not_set(&index.name, Some(table.as_str())));
                    self.line(format!("call void @cbl_index_subscript(ptr %ctx, i32 {h}, i64 {max}, i1 zeroext {is_asked}, i32 {text})"));
                    self.line(format!("br label %{after}"));
                    self.start(&after);
                    let wide = self.value();
                    self.line(format!("{wide} = zext i32 {h} to i64"));
                    self.line(format!("store i64 {wide}, ptr %len"));
                    self.line("ret void");
                }
                Entry::Area(a) => {
                    let (place, argument, address) = (self.label(), self.label(), self.label());
                    self.line(format!("switch i32 %mode, label %{place} [ i32 {ARGUMENT}, label %{argument} i32 {ADDRESS}, label %{address} ]"));
                    self.start(&place);
                    self.located(&a.place);
                    self.start(&argument);
                    self.argument_from(a);
                    self.start(&address);
                    let v = self.address(&cobaltite_ir::Address::Of(a.place.clone()));
                    self.line(format!("store i64 {v}, ptr %len"));
                    self.line("ret void");
                }
            }
        }
        let start = self.env_entry();
        let _ = std::fmt::Write::write_fmt(
            &mut self.functions,
            format_args!(
                "define internal void @{prefix}{index}(ptr %ctx, ptr %env, i32 %which, i32 %mode, {numbers}ptr %ptr, ptr %len) {{\nentry:\n{}{start}  switch i32 %which, label %none [{cases} ]\nnone:\n  unreachable\n{}}}\n\n",
                self.allocas, self.body,
                numbers = if with_numbers { "ptr %given, i64 %given.count, " } else { "" }
            ),
        );
    }

    /// These places are used: undefined bytes first, as the interpreter.
    fn asks_in_locator(&mut self, places: &[&Place]) {
        if self.program_tracks() {
            self.check_used(places);
        }
        self.check_known(places);
    }

    /// Puts where place `p` is and its length at `%ptr` and `%len`.
    fn located(&mut self, p: &Place) {
        let at = self.place(p);
        self.line(format!("store ptr {}, ptr %ptr", at.ptr));
        self.line(format!("store i64 {}, ptr %len", at.len));
        self.line("ret void");
    }

    /// The first bytes of an area, of the length which the runtime put at `%len`, and how many
    /// there are from there to the end of its record, as the interpreter's `area_at`: the rest
    /// of the place may be missing, as for DFHCOMMAREA with the length EIBCALEN.
    fn argument_from(&mut self, a: &Argument) {
        let p = &a.place;
        if p.cut.is_some() || p.part.is_some() {
            let (ptr, room, _) = self.argument_range(a);
            self.line(format!("store ptr {ptr}, ptr %ptr"));
            self.line(format!("store i64 {room}, ptr %len"));
            self.line("ret void");
            return;
        }
        // Where it starts, and then whether as many of its bytes as are used are there.
        let start = Place { size: 0, ..p.clone() };
        let at = self.place(&start);
        if let Some(all) = &at.known {
            let length = self.value();
            self.line(format!("{length} = load i64, ptr %len"));
            let used = self.call("i64", "llvm.umin.i64", &format!("i64 {}, i64 {length}", p.size));
            let last = self.op("add", &at.offset, &used);
            let beyond = self.value();
            self.line(format!("{beyond} = icmp ugt i64 {last}, {all}"));
            let (bad, good) = (self.label(), self.label());
            self.line(format!("br i1 {beyond}, label %{bad}, label %{good}"));
            self.start(&bad);
            let name = self.text(&p.name);
            let function = match p.area {
                Area::Based(_) | Area::OuterBased(..) => "cbl_beyond_address",
                _ => "cbl_beyond_parameter",
            };
            self.line(format!("call void @{function}(ptr %ctx, i32 {name}, i64 {last}, i64 {all})"));
            self.line("unreachable");
            self.start(&good);
        }
        let room = match (a.end, &at.known) {
            (Some(end), _) => self.op("sub", &end.to_string(), &at.offset),
            (None, Some(all)) => self.op("sub", all, &at.offset),
            (None, None) => p.size.to_string(),
        };
        self.line(format!("store ptr {}, ptr %ptr", at.ptr));
        self.line(format!("store i64 {room}, ptr %len"));
        self.line("ret void");
    }

    /// A program which went through the translator of CICS is called: what it uses of the EIB
    /// has to be known, and the first program of a source gets the EIB and DFHCOMMAREA first,
    /// as the interpreter's `without_eib`. Gives the arguments for its parameters. `is_entry`: an ENTRY statement of it is
    /// called, which gets neither.
    pub(super) fn cics_called<'b>(&mut self, id: usize, is_entry: bool, arguments: &'b [Argument]) -> &'b [Argument] {
        let programs = self.programs;
        let callee = &programs[id];
        let Some(cics) = &callee.cics else { return arguments };
        // With NOLINKAGE the translator did not put DFHEIBLK and DFHCOMMAREA into its USING phrase.
        let (is_outermost, has_commarea) = (callee.parent.is_none() && cics.linkage && !is_entry, cics.has_commarea);
        let first = match arguments.first() {
            Some(a) if is_outermost => self.argument_range(a).0,
            _ => "null".to_string(),
        };
        self.line(format!("call void @cbl_cics_called(ptr %ctx, i32 {id}, i1 {is_outermost}, ptr {first}, i64 {})", arguments.len()));
        if !is_outermost {
            return arguments;
        }
        // The runtime ended the run if there are not two.
        &arguments[if has_commarea { 1 } else { 2 }.min(arguments.len())..]
    }

    /// A CALL of a routine which is not a program of this run, whose name is at `name`, `len` bytes, or INVOKE of a
    /// method (`invoked`), whose name can be national: the runtime ends the run if an argument passed BY REFERENCE
    /// starts in the EIB, as what is read of it there cannot be told (see `cobaltite_native::cics::cbl_eib_outside`).
    /// Only in a run with programs for CICS, which have the EIB.
    pub(super) fn eib_outside(&mut self, invoked: bool, name: &str, len: &str, is_national: bool, arguments: &[Argument]) {
        if !self.programs.iter().any(|p| p.cics.is_some()) {
            return;
        }
        // A copy made for the call is not in the EIB.
        let by_reference: Vec<&Argument> = arguments.iter().filter(|a| matches!(a.passing, Passing::Reference) && !a.is_copy).collect();
        if by_reference.is_empty() {
            return;
        }
        let n = by_reference.len();
        let ptrs = self.alloca(&format!("[{n} x ptr]"));
        for (i, a) in by_reference.into_iter().enumerate() {
            let (ptr, _, _) = self.argument_range(a);
            let at = self.value();
            self.line(format!("{at} = getelementptr [{n} x ptr], ptr {ptrs}, i64 0, i64 {i}"));
            self.line(format!("store ptr {ptr}, ptr {at}"));
        }
        self.line(format!("call void @cbl_eib_outside(ptr %ctx, i1 {invoked}, ptr {name}, i64 {len}, i1 {is_national}, ptr {ptrs}, i64 {n})"));
    }
}
