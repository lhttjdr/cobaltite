//! Bytes of record areas which READ left undefined, by the rules of `cobaltite_ir::undefined`,
//! which the interpreter and compiled programs follow too. Only programs with a file which can
//! have them do something for that. Their records are areas, see [`Translator::find_areas`],
//! which `Cobol` keeps the undefined bytes of.
//!
//! Java follows statements, and the interpreter operations. So the marks are forgotten at the
//! start of a statement which forgets them; the places which the operations of a statement use
//! are checked at its start, except those which an operation before puts something into; and
//! those of a condition right before it is evaluated.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::undefined::{self, Reach};
use cobaltite_ir::{Area, Condition, End, FileId, Operand, Operation, Place, Reading, Unit};

use crate::calls::{parameter_number, Call, Parameter, World};
use crate::held::Looks;
use crate::looks::{Bytes, Form};
use crate::numbers::ADDITIVE;
use crate::places::literal;
use crate::syntax::{position, unsupported, Result};
use crate::texts::{quoted, Text};
use crate::Translator;

/// What Java does not have of ACCEPT and DISPLAY for the environment.
pub const NOT_OUTSIDE: &str = "the arguments, the command line and the values of environment variables (ACCEPT FROM ARGUMENT-VALUE, ENVIRONMENT and the like)";

impl<'a> Translator<'a> {
    /// [MF] What `o` uses, all of it, with the RELATIVE KEYs which it uses for its file (`undefined::number_uses`).
    fn all_uses(&self, o: &'a Operation) -> Vec<Cow<'a, Place>> {
        undefined::uses(self.ir, o).into_iter().chain(undefined::number_uses(self.ir, o)).map(Cow::Borrowed).collect()
    }
}

/// The parameters of each program for which a CALL has to tell in which storage they are, as the program passes them on to one which reaches
/// further ([`undefined::reach_behind`]), itself or through others. Parameters of methods and functions never have marks of READ.
pub(crate) fn carried(world: &World) -> Vec<BTreeSet<usize>> {
    let mut out = vec![BTreeSet::new(); world.all.len()];
    // The owner and number of a parameter which is passed on, and the program and number which get it.
    let mut passed: Vec<((usize, usize), (usize, usize))> = Vec::new();
    for (i, (_, caller)) in world.all.iter().enumerate().filter(|(_, (_, l))| matches!(l.unit, Unit::Program)) {
        for b in &caller.blocks {
            let End::Call { program, arguments, .. } = &b.end else { continue };
            for id in world.programs_called(i, program) {
                for (n, a) in arguments.iter().enumerate() {
                    // A copy BY CONTENT or BY VALUE is in the storage of the program itself.
                    let (Area::Parameter(m) | Area::OuterParameter(_, m)) = a.place.area else { continue };
                    let from = (world.owner(i, a.place.area), m);
                    if undefined::reach_behind(caller, a, world.all[id].1, n).is_some() {
                        out[from.0].insert(m);
                    }
                    passed.push((from, (id, n)));
                }
            }
        }
    }
    loop {
        let more: Vec<(usize, usize)> = passed.iter().filter(|(from, to)| out[to.0].contains(&to.1) && !out[from.0].contains(&from.1)).map(|(from, _)| *from).collect();
        if more.is_empty() {
            return out;
        }
        for (id, m) in more {
            out[id].insert(m);
        }
    }
}

impl<'a> Translator<'a> {
    /// Whether a file of the program can have undefined bytes.
    pub fn tracks_undefined(&self) -> bool {
        undefined::has_tracked_items(self.ir) || undefined::of_byte_files(self.ir).next().is_some()
    }

    /// The program whose storage the marks which it makes are in, as `Cobol.forget` forgets only
    /// those (`cobaltite_ir::undefined::own_watched`).
    fn owner(&self) -> String {
        quoted(self.ir.name.as_bytes())
    }

    /// Whether READ can leave bytes of the record area of this file undefined.
    pub fn tracks_file(&self, file: FileId) -> bool {
        undefined::tracks(&self.ir.rules, &self.ir.files[file])
    }

    /// [MF] HOSTFD (HRCDRHCDIR8S): the check before a statement or condition that `file`, whose record area is
    /// there only while it is open, is open when `place` is used: UFI039.
    fn hostfd_call(&self, file: FileId, place: &str) -> String {
        let field = self.fields.files[file].clone();
        let name = crate::encoded::quoted_text(&self.ir.files[file].name);
        let place = crate::encoded::quoted_text(place);
        format!("CobolFile.hostfd({field}, {name}, {place}, {})", crate::files::HOSTFD_NOT_OPEN)
    }

    fn hostfd_lines(&self, reached: Vec<(FileId, String)>) -> Vec<String> {
        reached.into_iter().map(|(file, place)| self.hostfd_call(file, &place)).collect()
    }

    /// [MF] HOSTFD (HRCDRHCDIR8S): before a statement, the files whose record area is there only while
    /// they are open, and which it reaches, must be open: UFI039.
    pub fn hostfd_before(&mut self, s: &Rc<Tree>, looks: &Looks<'_>) -> Result<()> {
        if !cobaltite_ir::hostfd::any(self.ir) {
            return Ok(());
        }
        let (operations, ends) = (&looks.operations, &looks.ends);
        let at = position(s);
        let mut reached: Vec<(FileId, String)> = Vec::new();
        for o in operations {
            for (f, p) in cobaltite_ir::hostfd::operation_files(self.ir, o, &at) {
                reached.push((f, p));
            }
        }
        for e in ends {
            for (f, p) in cobaltite_ir::hostfd::end_files(self.ir, e) {
                reached.push((f, p));
            }
        }
        for line in self.hostfd_lines(reached) {
            self.method.line(line + ";");
        }
        Ok(())
    }

    /// The same before a leaf condition is evaluated.
    pub fn hostfd_condition_checks(&mut self, c: &Condition) -> Result<Vec<String>> {
        if !cobaltite_ir::hostfd::any(self.ir) {
            return Ok(Vec::new());
        }
        let reached: Vec<(FileId, String)> = cobaltite_ir::hostfd::condition_files(self.ir, c);
        Ok(self.hostfd_lines(reached))
    }

    /// The same for the leaves of a condition name of AND or OR, which `named` tests as one method call:
    /// each of its leaves is checked.
    pub fn hostfd_named_checks(&mut self, c: &Condition) -> Vec<String> {
        if !cobaltite_ir::hostfd::any(self.ir) {
            return Vec::new();
        }
        fn collect<'a>(c: &'a Condition, out: &mut Vec<&'a Condition>) {
            match c {
                Condition::And(a, b) | Condition::Or(a, b) => {
                    collect(a, out);
                    collect(b, out);
                }
                _ => out.push(c),
            }
        }
        let mut leaves = Vec::new();
        collect(c, &mut leaves);
        let mut reached: Vec<(FileId, String)> = Vec::new();
        for leaf in leaves {
            if matches!(leaf, Condition::Observed { .. } | Condition::Not(_)) {
                continue;
            }
            for (f, p) in cobaltite_ir::hostfd::condition_files(self.ir, leaf) {
                reached.push((f, p));
            }
        }
        self.hostfd_lines(reached)
    }

    /// [MF] For a READ NEXT or PREVIOUS of a relative file whose RELATIVE KEY is followed after a locked record
    /// (`undefined::follows_number`): the area of the key and the program which has it, as arguments.
    pub fn followed_number(&mut self, file: FileId, by: Reading) -> Result<Option<String>> {
        let keeps_addresses = self.world.all.iter().any(|(_, l)| undefined::keeps_addresses(l));
        if matches!(by, Reading::Key(_)) || !undefined::follows_number(self.ir, file, keeps_addresses) {
            return Ok(None);
        }
        let Some(number) = self.ir.files[file].keyed.as_ref().and_then(|k| k.number.as_ref()) else { return Ok(None) };
        let area = self.watched_area(number)?.expect("a number which is followed is watched");
        Ok(Some(format!("{area}, {}", self.owner())))
    }

    /// READ INTO after a record was read: what the item of INTO uses (its subscripts, its OCCURS DEPENDING ON and its reference
    /// modification), asked after what was read and after the record was told, as the interpreter asks them at the MOVE.
    pub fn into_checks(&mut self, to: &Place) -> Result<Vec<String>> {
        let used: Vec<&Place> = cobaltite_ir::unknown::place_uses(to).into_iter().filter(|p| !std::ptr::eq(*p, to)).collect();
        self.defined_places(&used, Form::Before)
    }

    /// The `Cobol.Area` with the bytes of a place which can have undefined ones, if it can.
    pub fn watched_area(&mut self, p: &Place) -> Result<Option<String>> {
        // JSON-STATUS is a field, read by `CobolMarkup.told` ([`Translator::path`]).
        if !undefined::is_watched(self.ir, p) || undefined::is_json_status(p) {
            return Ok(None);
        }
        // [MF] RETURN-CODE is a field, beside which an area has only the marks (`data.rs`).
        if p.item.is_none() && p.name == "RETURN-CODE" {
            self.uses_return_code = true;
            return Ok(Some(crate::library::CODE_MARKS.into()));
        }
        // The record area of a file, which a CALL uses (`undefined::call_uses`).
        let is_record = |f: &cobaltite_ir::File| f.record.area == p.area && f.record.address == p.address && f.record.size == p.size && p.subscripts.is_empty() && p.part.is_none();
        if let Some(file) = p.item.is_none().then(|| self.ir.files.iter().position(is_record)).flatten() {
            if let Some((area, _)) = self.record_area(file) {
                return Ok(Some(area));
            }
        }
        let Some(item) = p.item else { return self.no(format!("{}, which a shorter record can leave undefined", p.name)) };
        if p.slides.is_some() || (p.cut.is_some() && p.part.is_some()) {
            return self.no(format!("{}, which a shorter record can leave undefined, with an OCCURS DEPENDING ON", p.name));
        }
        self.area_now(item, p).map(Some)
    }

    /// The looks whether these places have undefined bytes, each once.
    pub(crate) fn defined_places(&mut self, places: &[&Place], form: Form) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for p in places {
            let name = crate::encoded::quoted_text(&p.name);
            let look = self.look_at_bytes(Bytes::Defined, form, p, &name, |t| t.watched_area(p))?;
            out.extend(look.filter(|l| !out.contains(l)));
        }
        Ok(out)
    }

    /// The same for one comparison, before it is evaluated.
    pub(crate) fn condition_checks(&mut self, c: &Condition) -> Result<Vec<String>> {
        if !self.tracks_undefined() {
            return Ok(Vec::new());
        }
        // [MF] Of a status which is not 0 this is known without its number (UCA053).
        let ir = self.ir;
        let with_zero = undefined::compared_with_zero(c).filter(|p| undefined::is_watched(ir, p));
        let uses: Vec<&Place> = undefined::condition_uses(c).into_iter().filter(|u| !with_zero.is_some_and(|p| std::ptr::eq(*u, p))).collect();
        let mut all = self.defined_places(&uses, Form::Condition)?;
        if let Some(p) = with_zero {
            let name = crate::encoded::quoted_text(&p.name);
            all.extend(self.look_at_bytes(Bytes::DefinedWithZero, Form::Condition, p, &name, |t| t.watched_area(p))?);
        }
        Ok(all)
    }

    /// The places which a statement with this operation can look at or forget the marks of, for the variables of loops.
    pub(crate) fn undefined_places(&self, o: &'a Operation) -> Vec<Cow<'a, Place>> {
        let ir = self.ir;
        let mut out = self.all_uses(o);
        out.extend(undefined::stored_into(ir, o).unwrap_or_default().into_iter().map(Cow::Borrowed));
        out.retain(|p| undefined::is_watched(ir, p));
        out
    }

    /// The sending item of the MOVE to the system area of GOBACK, EXIT PROGRAM or STOP RUN GIVING, which is among the operations of
    /// that statement, if the MOVE [carries](undefined::carries) the marks of its bytes.
    fn given_from<'o>(&self, operations: &[&'o Operation], end: &End) -> Option<&'o Place> {
        let (End::Leave { given: Some(area), .. } | End::Stop { given: Some(area) }) = end else { return None };
        operations.iter().find_map(|o| match o {
            Operation::Move { from: Operand::Item(from), to } if to.iter().any(|t| t.area == area.area && t.address == area.address) && undefined::carries(self.ir, from, to) => Some(from),
            _ => None,
        })
    }

    /// `undefined::end_uses_before_call` of an end of a statement with these operations. The system area is no item of Java: what is
    /// used is the item whose bytes it gets ([`Translator::given_from`]), under the name which the area has. A MOVE
    /// which does not carry marks uses its item itself.
    fn end_uses(&self, operations: &[&Operation], end: &End) -> Vec<Place> {
        match end {
            End::Leave { given: Some(area), .. } | End::Stop { given: Some(area) } => self.given_from(operations, end).map(|from| Place { name: area.name.clone(), ..from.clone() }).into_iter().collect(),
            // [MF] A routine asks itself for the bytes which it reads (`CobolLibrary.Arguments`).
            _ if self.world.calls_routine(self.id, end) => undefined::end_uses_of_routine(self.ir, end).into_iter().cloned().collect(),
            // What is after an argument of a CALL is asked for where the program is entered ([`Translator::check_behind`]).
            _ => undefined::end_uses_before_call(self.ir, end).into_iter().cloned().collect(),
        }
    }

    /// The storage which has the marks of READ for what is after an argument, and where the argument starts in it: the record of a file, or
    /// what a CALL told of a parameter ([`carried`]). None for other arguments, after which READ leaves nothing undefined.
    fn storage_behind(&mut self, a: &Place) -> Result<Option<(String, String)>> {
        let ir = self.ir;
        let (storage, from) = match a.area {
            Area::Own => {
                let is_in = |r: &Place| r.area == a.area && a.extent().start < r.extent().end && r.extent().start < a.extent().end;
                let Some(file) = ir.files.iter().position(|f| undefined::tracks(&ir.rules, f) && is_in(&f.record)) else { return Ok(None) };
                let Some(area) = self.fields.file_records[file].and_then(|r| self.fields.areas.with(r)) else {
                    return self.no(format!("internal error: the record of {} is no area, and {} is passed", ir.files[file].name, a.name));
                };
                (area.name.clone(), ir.files[file].record.address)
            }
            Area::Parameter(n) => match self.behind.get(&n) {
                Some(field) => (field.clone(), 0),
                None => return Ok(None),
            },
            Area::OuterParameter(_, n) => {
                let owner = self.world.owner(self.id, a.area);
                match self.interfaces[owner].behind.get(&n) {
                    Some(field) => (format!("{}.this.{field}", self.world.classes[owner]), 0),
                    None => return Ok(None),
                }
            }
            _ => return Ok(None),
        };
        Ok(Some((storage, self.start_after(a, from)?)))
    }

    /// Where a place starts, from the byte `from` of the storage which it is in. None is moved by an OCCURS DEPENDING ON (`rules::unsupported`).
    fn start_after(&mut self, p: &Place, from: usize) -> Result<String> {
        let mut known = (p.address - from) as i128;
        let mut code = Vec::new();
        for s in &p.subscripts {
            match literal(&s.value) {
                Some(n) => known += (n - 1) * s.stride as i128,
                None => {
                    let index = match s.within {
                        Some(_) => self.reaching_occurrence(&s.value, s.max, s.stride, &p.name)?,
                        None => self.checked_occurrence(&s.value, s.max, &p.name)?,
                    };
                    code.push(if s.stride == 1 { index } else { format!("{} * {index}", s.stride) });
                }
            }
        }
        if let Some(part) = &p.part {
            let width = part.width as i128;
            match literal(&part.start) {
                Some(n) => known += (n - 1) * width,
                None => {
                    let start = self.integer_of_part(&part.start)?;
                    known -= width;
                    code.push(if width == 1 { start.at(ADDITIVE) } else { format!("{width} * {}", start.primary()) });
                }
            }
        }
        Ok(match (code.is_empty(), known) {
            (true, _) => known.to_string(),
            (false, 0) => code.join(" + "),
            (false, 1..) => format!("{} + {known}", code.join(" + ")),
            (false, _) => format!("{} - {}", code.join(" + "), -known),
        })
    }

    /// Before program `id` is entered, when it is known which one is called and where each argument is: READ must not have left undefined
    /// what is after an argument, as far as the program reaches with its parameter (`check_behind` of the interpreter).
    pub(crate) fn check_behind(&mut self, id: usize, call: &Call) -> Result<()> {
        if self.invoked.is_some() {
            return Ok(());
        }
        let (caller, called) = (self.ir, self.world.all[id].1);
        for (n, a) in call.arguments.iter().enumerate() {
            let Some(reach) = undefined::reach_behind(caller, a, called, n) else { continue };
            let Some((storage, start)) = self.storage_behind(&a.place)? else { continue };
            let reach = match reach {
                Reach::Bytes(size) => size.to_string(),
                Reach::ToEnd => "-1".into(),
            };
            let [name, called, parameter] = [&a.place.name, &called.name, &called.parameters[n]].map(|t| crate::encoded::quoted_text(t));
            self.method.line(format!("Cobol.usedBehind({storage}, {start}, {reach}, {name}, {called}, {parameter});"));
        }
        Ok(())
    }

    /// What tells program `id` in which storage its parameters are ([`carried`]): the statements for it, at each CALL for all of them.
    pub(crate) fn give_behind(&mut self, id: usize, call: &Call, object: &str) -> Result<Vec<String>> {
        let interfaces = self.interfaces.clone();
        let mut out = Vec::new();
        for (&n, field) in &interfaces[id].behind {
            let storage = match call.arguments.get(n) {
                Some(a) => self.storage_behind(&a.place)?,
                None => None,
            };
            let value = match storage {
                // A recursive program can pass its own.
                Some((storage, start)) => self.kept(format!("Cobol.behindFrom({storage}, {start})")),
                None => "null".into(),
            };
            out.push(format!("{object}.{field} = {value}"));
        }
        Ok(out)
    }

    /// A part whose length only the run knows, for a parameter of program `id` which can be longer: as many characters as the parameter has,
    /// from the start of the part, as far as there are some, and spaces behind them. The part itself is checked first. In a record they go on
    /// behind the item (p. 320 of the Language Reference of 6.4: "the same storage area"). None for other arguments.
    pub(crate) fn text_to_parameter(&mut self, id: usize, call: &Call, p: &Parameter, a: &Place) -> Result<Option<Text>> {
        let (Some(part), None, true) = (&a.part, a.known_size(), self.world.leaves_short && self.invoked.is_none()) else { return Ok(None) };
        let n = parameter_number(&self.interfaces[id], p);
        let Some(argument) = call.arguments.get(n) else { return Ok(None) };
        // One which is longer than all of the item is refused, not yet, as for other arguments.
        if p.is_unbounded || p.size > a.size || undefined::reach_behind(self.ir, argument, self.world.all[id].1, n).is_none() {
            return Ok(None);
        }
        let (at, _) = self.measured_part(a, part, a.size / part.width)?;
        let start = self.local_number(at);
        let here = Place { part: Some(Box::new(cobaltite_ir::Part { start, ..(**part).clone() })), ..a.clone() };
        let (all, start) = match a.area {
            Area::Own => match self.storage_behind(&here)? {
                Some((area, start)) => (format!("{area}.text()"), start),
                None => return Ok(None),
            },
            _ => {
                let all = self.bytes_of(&Place { part: None, ..a.clone() })?;
                (all.full, self.start_after(&Place { address: 0, subscripts: Vec::new(), ..here }, 0)?)
            }
        };
        Ok(Some(Text::known(format!("Cobol.charactersFrom({all}, {start}, {})", p.size), p.size)))
    }

    /// Before a statement: forgets the marks, or checks what its operations use. The moves which
    /// [carry](undefined::carries) bytes of the statements of [`carries_in`] do not use their sending
    /// item: the statement takes its marks, which the receiving items get after the move
    /// ([`Translator::give_marks`], or [`Translator::carry`] after the move of WRITE or
    /// REWRITE FROM, before the record is written). In other statements such an item is checked as
    /// used, which is stricter than the interpreter.
    pub fn undefined_before(&mut self, s: &Rc<Tree>, looks: &Looks<'_>) -> Result<()> {
        self.hostfd_before(s, looks)?;
        if !self.tracks_undefined() {
            return Ok(());
        }
        let (operations, ends) = (looks.operations.clone(), looks.ends.clone());
        // What Java does not have is refused before the marks of its items are looked for, which need not have an area.
        if operations.iter().any(|o| matches!(o, Operation::Outside(what) if what.to().is_some())) {
            return self.no(NOT_OUTSIDE);
        }
        if operations.iter().any(|o| matches!(o, Operation::SortTable { .. })) {
            return unsupported(s);
        }
        let given = ends.iter().find_map(|e| self.given_from(&operations, e));
        // The MOVE of INTO of READ and RETURN is checked where `files.rs` writes it, after what was read and after a shorter
        // record ended the run (`into` of `files.rs`).
        let is_into = s.is_node_named("readStatement") || s.is_node_named("returnStatement");
        if !operations.iter().all(|o| undefined::is_followed(o)) || !ends.iter().all(|e| undefined::end_is_followed(e)) {
            // The marks go where something is stored: a pointer in `point_to`. Not so here the item of ACCEPT and SET of an object: it is
            // the only one, nothing moves it, and it gets a value or the run ends. Not yet right for ACCEPT from the file of INDD at its end,
            // where UDI078 is accepted: the rest of the item keeps what it has, and loses its marks. All marks are forgotten before an operation of which it
            // is not known what it changes (`undefined::stored_into`).
            let is_one = |o: &Operation| matches!(o, Operation::Accept { .. } | Operation::SetObject { .. } | Operation::SetClass { .. });
            let forgotten: Option<Vec<&Place>> = operations.iter().filter(|o| !undefined::is_followed(o)).map(|o| undefined::stored_into(self.ir, o).map(|places| if is_one(o) { places } else { Vec::new() })).collect::<Option<Vec<_>>>().map(|v| v.concat());
            // What they use is checked first (`undefined::used`).
            let ir = self.ir;
            let read = operations.iter().filter(|o| !undefined::is_followed(o)).flat_map(|o| undefined::used(ir, o).into_iter().filter(|p| !self.waits_for_turn(o, p)));
            let read: Vec<Cow<Place>> = read.collect();
            let read: Vec<&Place> = read.iter().map(|p| &**p).collect();
            for line in self.defined_places(&read, Form::Before)? {
                self.method.line(line);
            }
            // What its operations which are followed use, such as the copies for BY CONTENT, which
            // no operation before put something into; then the arguments of a CALL
            // (`undefined::call_uses`). Not after an operation which forgets all marks.
            let mut used: Vec<Cow<Place>> = Vec::new();
            let mut set: Vec<&Place> = Vec::new();
            let same = |a: &Place, b: &Place| format!("{a:?}") == format!("{b:?}");
            let mut forgets_all = false;
            for o in &operations {
                if is_into && matches!(o, Operation::Move { .. }) {
                    continue;
                }
                if !undefined::is_followed(o) {
                    match undefined::stored_into(self.ir, o) {
                        Some(places) => set.extend(places),
                        None => {
                            forgets_all = true;
                            break;
                        }
                    }
                    continue;
                }
                // As the interpreter: a MOVE uses only the bytes which reach its receiving item.
                let mut these: Vec<Cow<Place>> = match self.ir.carries_undefined {
                    true => self.all_uses(o),
                    false => undefined::used(self.ir, o),
                };
                // What goes to the system area is used at the end, see `end_uses`.
                these.retain(|p| !set.iter().any(|s| same(s, p)) && !given.is_some_and(|g| std::ptr::eq(&**p, g)) && !self.waits_for_turn(o, p));
                used.extend(these);
                set.extend(changed(o));
            }
            if !forgets_all {
                // The arguments of a CALL, what an EXEC CICS or EXEC DLI hands over, which Java refuses both today, and what GOBACK or
                // EXIT PROGRAM GIVING reads of storage (`undefined::end_uses_before_call`).
                used.extend(ends.iter().flat_map(|e| self.end_uses(&operations, e)).map(Cow::Owned));
            }
            let used: Vec<&Place> = used.iter().map(|p| &**p).collect();
            for line in self.defined_places(&used, Form::Before)? {
                self.method.line(line);
            }
            // A CALL forgets the marks of what the program called can change (`undefined::call_forgotten_before`, without the item of RETURNING, whose
            // marks go where `call_one` gives it its value), a routine only those of what it puts.
            let called: Vec<&Place> = ends.iter().filter(|e| !self.world.calls_routine(self.id, e)).flat_map(|e| undefined::call_forgotten_before(self.ir, e)).collect();
            let ends_known = ends.iter().all(|e| undefined::end_is_followed(e) || undefined::end_forgotten(e).is_some() || undefined::called(e).is_some());
            let forgotten: Option<Vec<&Place>> = forgotten.map(|a| [a, called].concat());
            match forgotten.filter(|_| ends_known) {
                Some(places) => {
                    for p in places {
                        self.defines(p, Form::Before)?;
                    }
                }
                None => self.method.line(format!("Cobol.forget({});", self.owner())),
            }
            return Ok(());
        }
        // What READ INTO moves is what was read. The number of a READ by the RELATIVE KEY is used before it.
        if operations.iter().any(|o| matches!(o, Operation::Read { .. })) {
            let ir = self.ir;
            let read: Vec<Cow<Place>> = operations.iter().filter(|o| matches!(o, Operation::Read { .. })).flat_map(|o| undefined::used(ir, o)).collect();
            let read: Vec<&Place> = read.iter().map(|p| &**p).collect();
            for line in self.defined_places(&read, Form::Before)? {
                self.method.line(line);
            }
            return Ok(());
        }
        let is_own = crate::looks::has_own_looks(s);
        let is_move = carries_in(s) && (!is_own || self.is_followed(s));
        let mut used: Vec<Cow<Place>> = Vec::new();
        let mut set: Vec<&Place> = Vec::new();
        let same = |a: &Place, b: &Place| format!("{a:?}") == format!("{b:?}");
        let mut takes = Vec::new();
        for o in &operations {
            if is_into && matches!(o, Operation::Move { .. }) {
                continue;
            }
            // A place which `used` cut is one without a reference modification.
            let whole = |p: &Cow<Place>| match p {
                Cow::Owned(p) => Place { part: None, ..p.clone() },
                Cow::Borrowed(p) => Place::clone(p),
            };
            let mut these = match is_move || !self.ir.carries_undefined {
                true => undefined::used(self.ir, o),
                false => self.all_uses(o),
            };
            these.retain(|p| !set.iter().any(|s| same(s, &whole(p))) && !given.is_some_and(|g| std::ptr::eq(&**p, g)) && !self.waits_for_turn(o, p));
            used.extend(these);
            // Those of a statement whose operations have looks of their own are taken for all of them ([`Self::take_marks`]).
            if let Some(from) = self.carried(o).filter(|_| is_move && !is_own) {
                takes.push(from);
            }
            set.extend(changed(o));
        }
        for e in &ends {
            used.extend(self.end_uses(&operations, e).into_iter().map(Cow::Owned));
        }
        let used: Vec<&Place> = used.iter().map(|p| &**p).collect();
        for line in self.defined_places(&used, Form::Before)? {
            self.method.line(line);
        }
        self.take(&takes)
    }

    fn take(&mut self, takes: &[&Place]) -> Result<()> {
        if !takes.is_empty() {
            // What a statement before took and did not carry, as it ended with an error.
            self.method.line("Cobol.carried();");
        }
        for from in takes {
            let area = self.watched_area(from)?.expect("it is watched");
            self.method.line(format!("Cobol.take({area});"));
        }
        Ok(())
    }

    /// Before a move of a statement whose operations have looks of their own: takes the marks which it carries. Each receiver gets them right
    /// after it is stored ([`Self::give_marks`]).
    pub(crate) fn take_marks(&mut self, s: &Rc<Tree>, o: &'a Operation) -> Result<()> {
        if !self.tracks_undefined() || !carries_in(s) || self.taken.iter().any(|t| std::ptr::eq(*t, o)) || !self.is_followed(s) {
            return Ok(());
        }
        let Some(from) = self.carried(o) else { return Ok(()) };
        if self.taken.is_empty() {
            // What a statement before took and did not carry, as it ended with an error.
            self.method.line("Cobol.carried();");
        }
        self.taken.push(o);
        let area = self.watched_area(from)?.expect("it is watched");
        self.method.line(format!("Cobol.take({area});"));
        Ok(())
    }

    /// Before a move stores into `to`: the number of the marks which this gets then, and its area.
    pub(crate) fn area_for_marks(&mut self, to: &Place) -> Result<Option<(usize, String)>> {
        let Some(moving) = self.moving else { return Ok(None) };
        let Some(n) = self.taken.iter().position(|t| std::ptr::eq(*t, moving)) else { return Ok(None) };
        let element = self.element_of(to)?;
        let area = self.watched_area(element.as_ref().unwrap_or(to))?.expect("what a watched item is moved to is watched");
        Ok(Some((n, self.found_before(to, area))))
    }

    /// The area of a receiver, found before it is stored: a variable, where storing changes what tells where it is.
    pub(crate) fn found_before(&mut self, to: &Place, area: String) -> String {
        let mut places = Vec::new();
        crate::data::place(to, &mut places);
        if places[1..].iter().any(|p| self.can_touch(p, to)) {
            let name = self.method.names.add("receiver");
            self.method.line(format!("Cobol.Area {name} = {area};"));
            return name;
        }
        area
    }

    /// After it: the marks.
    pub(crate) fn give_marks(&mut self, to: &Place, marks: Option<(usize, String)>) {
        if let Some((n, area)) = marks {
            let owner = self.owner();
            self.method.line(format!("Cobol.carry({n}, {area}, {}, {owner});", undefined::is_justified(to)));
            self.carried_to += 1;
        }
    }

    /// Whether the marks of all operations of a statement are followed, so that a move can carry them.
    fn is_followed(&self, s: &Rc<Tree>) -> bool {
        self.operations(s).iter().all(|o| undefined::is_followed(o) && !matches!(o, Operation::Read { .. }))
    }

    /// Before or after a statement which puts something into a place: its marks are forgotten.
    pub(crate) fn defines(&mut self, p: &Place, form: Form) -> Result<()> {
        if let Some(line) = self.look_at_bytes(Bytes::Defines, form, p, "", |t| t.watched_area(p))? {
            self.method.line(line);
        }
        Ok(())
    }

    /// Whether the bytes of a place which this operation uses are looked at when a receiver has its turn. One which `undefined::used` made is
    /// the beginning of what a MOVE sends.
    fn waits_for_turn(&self, o: &Operation, p: &Cow<Place>) -> bool {
        match (p, o) {
            (Cow::Borrowed(p), _) => self.waits(o, p),
            (Cow::Owned(_), Operation::Move { from: Operand::Item(from), .. }) => self.waits(o, from),
            (Cow::Owned(_), _) => false,
        }
    }

    /// The sending item of a MOVE which carries the marks of its bytes, if it can have some.
    pub(crate) fn carried<'o>(&self, o: &'o Operation) -> Option<&'o Place> {
        match o {
            Operation::Move { from: Operand::Item(from), to } if undefined::carries(self.ir, from, to) && undefined::is_watched(self.ir, from) => Some(from),
            _ => None,
        }
    }

    /// Right after the move `o`, the `taken`th of its statement whose marks [`Translator::undefined_before`]
    /// took: its receiving items get them. Whether `o` is such a move.
    pub fn carry(&mut self, o: &Operation, taken: usize) -> Result<bool> {
        if !self.tracks_undefined() {
            return Ok(false);
        }
        let (Some(_), Operation::Move { to, .. }) = (self.carried(o), o) else { return Ok(false) };
        for t in to {
            // An occurrence in a table which INITIALIZE moves to, with its subscripts (`element_of`).
            let element = self.element_of(t)?;
            let area = self.watched_area(element.as_ref().unwrap_or(t))?.expect("what a watched item is moved to is watched");
            let owner = self.owner();
            self.method.line(format!("Cobol.carry({taken}, {area}, {}, {owner});", undefined::is_justified(t)));
        }
        Ok(true)
    }

    /// After a statement: the RETURN-CODE has a new number, and no marks are kept any more.
    pub fn undefined_after(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !self.tracks_undefined() {
            return Ok(());
        }
        let operations = self.operations(s);
        // [MF] RETURN-CODE has a new number: the area beside it has no bytes whose change would tell that.
        let code = operations.iter().flat_map(|o| changed(o)).find(|p| p.item.is_none() && p.name == "RETURN-CODE");
        if let Some(code) = code.filter(|_| self.ir.follows_statuses) {
            self.defines(code, Form::There)?;
        }
        // The other statements have given them already (`files.rs`).
        if self.taken.is_empty() {
            return Ok(());
        }
        let receivers: usize = self.taken.iter().map(|o| changed(o).len()).sum();
        if self.carried_to != receivers {
            return self.no("a MOVE some of whose receivers get no marks of undefined bytes, which is an internal error");
        }
        self.method.line("Cobol.carried();");
        Ok(())
    }

    /// Before INITIALIZE puts something into an item, where its subscripts are those of the operation: the marks of its bytes are forgotten.
    pub(crate) fn fills(&mut self, o: &Operation) -> Result<()> {
        let Operation::Fill { to, pieces } = o else { return Ok(()) };
        if !self.tracks_undefined() {
            return Ok(());
        }
        if !cobaltite_ir::hostfd::any(self.ir) {
            return self.defines(to, Form::There);
        }
        if let Some(area) = self.watched_area(to)? {
            // [MF] HOSTFD (HRCDRHCDIR8S): INITIALIZE leaves FILLER undefined, which no piece fills.
            let list: Vec<String> = pieces.iter().flat_map(|(off, bytes)| [off.to_string(), bytes.len().to_string()]).collect();
            self.method.line(format!("Cobol.initialized({area}, new int[]{{{}}});", list.join(", ")));
        }
        Ok(())
    }

    /// After READ has put a record into the area `area`.
    pub fn read_to(&self, file: FileId, area: &str) -> Option<String> {
        let name = &self.fields.files[file];
        let file_name = crate::encoded::quoted_text(&self.ir.files[file].name);
        self.tracks_file(file).then(|| format!("Cobol.readTo({area}, {name}.length(), {file_name}, {});", self.owner()))
    }

    /// Before WRITE or REWRITE: what checks the part of the record which is written.
    pub fn writing(&mut self, record: &Place) -> Result<String> {
        Ok(match self.watched_area(record)? {
            Some(area) => format!("checking({area}, {}).", crate::encoded::quoted_text(&record.name)),
            None => String::new(),
        })
    }
}

/// The statements whose moves Java makes in storage as the interpreter does, so that the marks of
/// what they [carry](undefined::carries) can go with the bytes: MOVE; INITIALIZE, "as if a series of
/// implicit MOVE statements" ("INITIALIZE statement", p. 352 of the Language Reference of 6.4); and
/// WRITE and REWRITE FROM, "equivalent to ... MOVE identifier-1 TO record-name-1" and then the WRITE
/// or REWRITE ("FROM phrase", pp. 304, 432 and 473). RELEASE FROM checks its sending item as used,
/// as a program with SORT carries no marks.
fn carries_in(s: &Tree) -> bool {
    matches!(s.name(), Some("moveStatement" | "initializeStatement")) || is_write(s)
}

fn is_write(s: &Tree) -> bool {
    matches!(s.name(), Some("writeStatement" | "rewriteStatement"))
}

/// What an operation puts something into.
fn changed(o: &Operation) -> Vec<&Place> {
    match o {
        Operation::Move { to, .. } => to.iter().collect(),
        Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
        Operation::Divide { quotient, remainder, .. } => vec![&quotient.to, remainder],
        Operation::Fill { to, .. } => vec![to],
        _ => Vec::new(),
    }
}
