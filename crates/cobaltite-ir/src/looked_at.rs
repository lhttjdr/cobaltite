//! Whether a program looks at the bytes of an item, or takes only the number in it (design/hitachi-execution.md, 4.4). Asked where no
//! page tells what these bytes are: whether an arithmetic statement of Hitachi COBOL2002 leaves zero with a minus sign (URR071), and
//! what an item of USAGE INDEX, BINARY-LONG and the like holds.
//!
//! It is one pass over the operations, conditions and ends of the program, and follows no value into another item: what hands the bytes
//! on, as a MOVE to a group, is itself a look. An item which another program can see is always taken for one.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use cobaltite_rules::SignOfZero;
use cobaltite_runtime::sql::{AnsiGet, AnsiSet, LobRole, LobVerb};
use cobaltite_runtime::{Class, Kind, ZeroSign};

use crate::checks::{self, inside, Use};
use crate::lower::{Lowerer, Unknown};
use crate::syntax::position;
use crate::{Area, BlockId, Condition, End, Error, Expression, Field, FileId, Host, HostValue, Invoked, ItemEntry, Operand, Operation, Passing, Place, ProcedureId, Program, Query, Sql, SqlAction, SqlNumber, SqlText};

/// The places which a program reads, each with whether it takes only the number in it.
pub(crate) struct Looks<'p> {
    program: &'p Program,
    uses: Vec<Use<'p>>,
}

impl<'p> Looks<'p> {
    pub(crate) fn of(program: &'p Program) -> Looks<'p> {
        let mut looks = Looks { program, uses: Vec::new() };
        for block in &program.blocks {
            for (o, _) in &block.operations {
                looks.operation(o);
            }
            looks.end(&block.end);
        }
        // What the program gives back, and the host variables of its cursors.
        looks.all(program.returning.iter());
        program.cursors.iter().for_each(|c| c.each_place(&mut |p: &'p Place| looks.uses.push((p, false))));
        looks
    }

    /// These places with all their bytes.
    fn all(&mut self, places: impl IntoIterator<Item = &'p Place>) {
        for p in places {
            checks::place(p, &mut self.uses);
        }
    }

    /// Of a receiver only what finds it is read.
    fn receivers(&mut self, places: impl IntoIterator<Item = &'p Place>) {
        for p in places {
            inside(p, &mut self.uses);
        }
    }

    /// Items which count, whose number is taken and changed.
    fn numbers(&mut self, places: impl IntoIterator<Item = &'p Place>) {
        for p in places {
            inside(p, &mut self.uses);
            self.uses.push((p, true));
        }
    }

    fn operands(&mut self, all: impl IntoIterator<Item = &'p Operand>) {
        all.into_iter().for_each(|o| checks::operand(o, &mut self.uses));
    }

    fn operation(&mut self, operation: &'p Operation) {
        match operation {
            // The receivers get the number of an item which has no such sign, and one that has it gives it to those which can have it
            // too. A MOVE to a group has the sender as characters, so it is a look (`move_to` of statements.rs).
            Operation::Move { from: Operand::Item(from), to }
                if matches!(&*from.kind, Kind::Number(_)) && (from.kind.zero_sign() != ZeroSign::Stored || to.iter().all(|t| t.kind.zero_sign() != ZeroSign::Stored)) =>
            {
                self.numbers([from]);
                self.receivers(to);
            }
            Operation::Unstring { from, delimiters, into, pointer, tally } => {
                self.operands(std::iter::once(from).chain(delimiters.iter().map(|(d, _)| d)));
                for Field { to, delimiter, count } in into {
                    self.receivers(std::iter::once(to).chain(delimiter).chain(count));
                }
                self.numbers(pointer.iter().chain(tally));
            }
            Operation::String { items, into, pointer } => {
                self.operands(items.iter().flat_map(|(item, delimiter)| std::iter::once(item).chain(delimiter)));
                self.receivers([into]);
                self.numbers(pointer);
            }
            Operation::Sql(s) => s.each_place(&mut |p: &'p Place| self.uses.push((p, false))),
            _ => match crate::hostfd::special_operation_places(operation) {
                Some(places) => self.all(places),
                None => self.uses.extend(checks::uses_of_operation(operation, self.program)),
            },
        }
    }

    fn condition(&mut self, condition: &'p Condition) {
        match condition {
            Condition::Not(c) => self.condition(c),
            Condition::Observed { inner, .. } => self.condition(inner),
            Condition::And(a, b) | Condition::Or(a, b) => {
                self.condition(a);
                self.condition(b);
            }
            Condition::Class(p, Class::Numeric) => self.numbers([p]),
            _ => self.uses.extend(checks::uses_of_condition(condition)),
        }
    }

    fn end(&mut self, end: &'p End) {
        match end {
            End::Branch { condition, .. } => self.condition(condition),
            End::Call { program, arguments, .. } => {
                self.operands([program]);
                self.arguments(arguments);
            }
            End::Chain { program, arguments, .. } => {
                self.operands([program]);
                self.arguments(arguments);
            }
            End::Activate { arguments, .. } => self.arguments(arguments),
            _ => match crate::hostfd::special_end_places(end) {
                Some(places) => self.all(places),
                None => self.uses.extend(checks::uses_of_end(self.program, end)),
            },
        }
    }

    fn arguments(&mut self, arguments: &'p [crate::Argument]) {
        for a in arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)) {
            self.all([&a.place]);
            if let Passing::Value(o) = &a.passing {
                self.operands([o]);
            }
        }
    }

    /// LINKAGE, EXTERNAL and what a program around this one has as GLOBAL; the same of its own storage, and the FILE SECTION.
    fn is_shared(&self, area: Area, bytes: &Range<usize>) -> bool {
        shared(self.program, area, bytes)
    }

    /// Whether the bytes of an item are looked at, which has these with all its occurrences.
    fn has(&self, area: Area, bytes: &Range<usize>, entry: Option<ItemEntry>) -> bool {
        let overlaps = |other: &Range<usize>| other.start < bytes.end && bytes.start < other.end;
        if self.is_shared(area, bytes) {
            return true;
        }
        self.uses.iter().any(|(p, as_number)| {
            let is_itself = entry.is_some() && p.item_entry() == entry && p.part.is_none();
            p.area == area && overlaps(&p.extent()) && !(is_itself && *as_number)
        })
    }

    pub(crate) fn is_looked_at(&self, place: &Place) -> bool {
        self.has(place.area, &place.extent(), place.item_entry())
    }
}

/// After the program is lowered: which of its stores ask for the sign of a zero. The errors: an item of USAGE INDEX, BINARY-LONG and the
/// like whose bytes it looks at, where no page tells them.
pub(crate) fn settle(program: &mut Program, unknown: &Unknown, lowerer: &Lowerer) -> Vec<Error> {
    sqlda_reads(program);
    let asks = program.rules.sign_of_zero == SignOfZero::KeptByMove;
    if !asks && !unknown.tells_no_native_form() {
        return Vec::new();
    }
    let looks = Looks::of(program);
    let mut errors = Vec::new();
    let native = if unknown.tells_no_native_form() { lowerer.native_items() } else { Vec::new() };
    for (i, name, usage, (area, bytes)) in native {
        if looks.has(area, &bytes, Some(ItemEntry::new(area, i))) {
            let text = format!(
                "not supported: {name} has USAGE {usage}, and the program looks at its bytes, whose form no page tells (3021-3-602-50, p. 824, names only \
                 BINARY, COMP and COMP-4)"
            );
            errors.push(Error { position: position(&lowerer.program.items[i].node), text });
        }
    }
    let asked: Vec<bool> = stores_of(program).map(|s| s.asks_sign_of_zero && looks.is_looked_at(&s.to)).collect();
    let stores = program.blocks.iter_mut().flat_map(|b| &mut b.operations).filter_map(|(o, _)| if let Operation::Compute { stores, .. } = o { Some(stores) } else { None });
    stores.flatten().zip(asked).for_each(|(s, asks)| s.asks_sign_of_zero = asks);
    errors
}

fn stores_of(program: &Program) -> impl Iterator<Item = &crate::Store> {
    let operations = program.blocks.iter().flat_map(|b| &b.operations);
    operations.filter_map(|(o, _)| if let Operation::Compute { stores, .. } = o { Some(stores) } else { None }).flatten()
}


/// Whether a storage of the program is shared with another program, or is no storage of the program itself
/// (LINKAGE, EXTERNAL, an enclosing program, a GLOBAL item, a FILE record area).
fn shared(program: &Program, area: Area, bytes: &Range<usize>) -> bool {
    let overlaps = |other: &Range<usize>| other.start < bytes.end && bytes.start < other.end;
    area != Area::Own || program.global_storage.iter().any(overlaps) || program.files.iter().any(|f| f.record.area == area && overlaps(&f.record.extent()))
}

/// The program reads the table `CUR-VNAMEL` (or `BNDDI-CUR-VNAMEL`) of an SQLDA of Oracle dynamic SQL Method 4
/// after the `DESCRIBE` (the point USQ160): the flags of each `OracleSqlda` of `describes_oracle` are set before
/// the program runs, for run, compiled programs and Java alike. A read is any operation or end of a block which can
/// run after the `DESCRIBE` (see `reads_after`), the `RETURNING` item of the header, and shared storage.
fn sqlda_reads(program: &mut Program) {
    let has = program.blocks.iter().any(|b| b.operations.iter().any(|(o, _)| matches!(o, Operation::Sql(s) if s.describes_oracle.is_some())));
    if !has {
        return;
    }
    let mut updates: Vec<(usize, usize, bool, bool)> = Vec::new();
    {
        let flow = flow_of(program);
        for (bi, block) in program.blocks.iter().enumerate() {
            for (oi, (op, _)) in block.operations.iter().enumerate() {
                let Operation::Sql(s) = op else { continue };
                let Some((d, _)) = &s.describes_oracle else { continue };
                let mut name_read = shared(program, d.name_len.area, &d.name_len.extent());
                let mut ind_read = d.indicator_name_len.as_ref().is_some_and(|p| shared(program, p.area, &p.extent()));
                let reads = reads_after(program, &flow, bi, oi);
                let ret = program.returning.as_ref().and_then(place_bytes);
                for read in &reads {
                    if !name_read && covered(&d.name_len, d.dimension, read) {
                        name_read = true;
                    }
                    if !ind_read {
                        if let Some(ind) = &d.indicator_name_len {
                            if covered(ind, d.dimension, read) {
                                ind_read = true;
                            }
                        }
                    }
                    if name_read && (ind_read || d.indicator_name_len.is_none()) {
                        break;
                    }
                }
                if !name_read && ret.is_some_and(|r| touches(&d.name_len, d.dimension, r)) {
                    name_read = true;
                }
                if !ind_read {
                    if let (Some(r), Some(ind)) = (ret, &d.indicator_name_len) {
                        if touches(ind, d.dimension, r) {
                            ind_read = true;
                        }
                    }
                }
                updates.push((bi, oi, name_read, ind_read));
            }
        }
    }
    for (bi, oi, nr, ir) in updates {
        if let Operation::Sql(s) = &mut program.blocks[bi].operations[oi].0 {
            if let Some((d, _)) = &mut s.describes_oracle {
                d.name_len_read = nr;
                d.indicator_name_len_read = ir;
            }
        }
    }
}

/// The bytes which a place reads in its first occurrence: `[address + offset, address + offset + size)`, with
/// `offset` the sum `(n - 1) * stride` over its constant subscripts, narrowed by a reference modification with
/// constant start and length. `None` when it is outside the storage.
fn place_bytes(p: &Place) -> Option<(usize, usize)> {
    let mut offset: i128 = 0;
    for s in &p.subscripts {
        if let Expression::Number(n) = &s.value {
            let v = n.to_integer()?;
            offset = offset.checked_add((v - 1).checked_mul(s.stride as i128)?)?;
        }
    }
    let mut start = p.address as i128 + offset;
    let mut size = p.size as i128;
    if let Some(part) = &p.part {
        if let (Expression::Number(st), Some(Expression::Number(len))) = (&part.start, &part.length) {
            if let (Some(s), Some(l)) = (st.to_integer(), len.to_integer()) {
                if s >= 1 && l >= 0 {
                    start += (s - 1) * part.width as i128;
                    size = l * part.width as i128;
                }
            }
        }
    }
    let start = usize::try_from(start).ok()?;
    let size = usize::try_from(size).ok()?;
    Some((start, start.saturating_add(size)))
}

/// Whether the bytes `range` touch one occurrence of the field `field` of an SQLDA table of `dimension` items.
fn touches(field: &Place, dimension: u64, range: (usize, usize)) -> bool {
    let stride = field.subscripts.last().map_or(0, |s| s.stride);
    for k in 0..dimension {
        let Some(start) = field.address.checked_add((k as usize).saturating_mul(stride)) else { break };
        let end = start.saturating_add(field.size);
        if range.0 < end && start < range.1 {
            return true;
        }
    }
    false
}

/// Whether a read place covers one occurrence of the field.
fn covered(field: &Place, dimension: u64, read: &Place) -> bool {
    place_bytes(read).is_some_and(|b| touches(field, dimension, b))
}

/// The collector of read places for [`sqlda_reads`].
struct Reading<'p> {
    places: Vec<&'p Place>,
}

impl<'p> checks::Places<'p> for Reading<'p> {
    fn add(&mut self, p: &'p Place, _as_number: bool) {
        self.places.push(p);
    }
}

/// The places which a host variable of an `EXEC SQL` statement reads: its item (or the length and text of a
/// VARYING one), its indicator and its ARRAYLEN dimension, with their subscripts, cuts and parts.
fn host_read_places<'p>(h: &'p Host, out: &mut Reading<'p>) {
    match &h.value {
        HostValue::Item(p) => checks::place(p, out),
        HostValue::Varying { length, text } => {
            checks::place(length, out);
            checks::place(text, out);
        }
    }
    if let Some(p) = &h.indicator {
        checks::place(p, out);
    }
    if let Some(a) = &h.arraylen {
        checks::place(&a.dimension, out);
    }
}

/// The read hosts of an `EXEC SQL` statement: those of its `uses` which are sent and not written by its action
/// (and, for a block of PL/SQL, not only given by its text), the text host of PREPARE and EXECUTE IMMEDIATE, the
/// cursor variable of CLOSE and FETCH, the context, the AT host (also of the cursor at OPEN), the name host of an
/// ANSI descriptor, and the declared hosts of a text cursor which OPEN reads without USING.
fn sql_read_places<'p>(s: &'p Sql, program: &'p Program, out: &mut Vec<&'p Place>) {
    let mut r = Reading { places: Vec::new() };
    let mut written: Vec<String> = Vec::new();
    match &s.action {
        SqlAction::GetDescriptor { get, .. } => match get {
            AnsiGet::Count(h) => written.push(h.name.clone()),
            AnsiGet::Value { items, .. } => items.iter().for_each(|(_, h)| written.push(h.name.clone())),
        },
        SqlAction::Allocate { host, .. } => written.push(host.name.clone()),
        SqlAction::SetDescriptor { set, .. } => {
            if let AnsiSet::Value { items, .. } = set {
                for (_, is_ref, h) in items {
                    if *is_ref {
                        written.push(h.name.clone());
                    }
                }
            }
        }
        SqlAction::Lob(lob) => {
            for (role, h) in &lob.hosts {
                if matches!(role, LobRole::Into) || matches!(role, LobRole::Buffer) && matches!(lob.verb, LobVerb::Read) {
                    written.push(h.name.clone());
                }
            }
        }
        _ => {}
    }
    let block = matches!(s.action, SqlAction::Call) && cobaltite_runtime::sql::is_plsql_block(&s.text);
    for h in &s.uses {
        if !h.way.is_sent() {
            continue;
        }
        if written.iter().any(|n| n.eq_ignore_ascii_case(&h.name)) {
            continue;
        }
        if block && cobaltite_runtime::sql::only_given(&s.text, &h.name) {
            continue;
        }
        host_read_places(h, &mut r);
    }
    match &s.action {
        SqlAction::Prepare { from: SqlText::Host(h), .. } | SqlAction::ExecuteImmediate { from: SqlText::Host(h), .. } => host_read_places(h, &mut r),
        SqlAction::CloseVariable { host } | SqlAction::FetchVariable { host } => host_read_places(host, &mut r),
        SqlAction::Open { cursor } => {
            if let Some(c) = program.cursors.get(*cursor) {
                if let Some(SqlText::Host(h)) = &c.at {
                    host_read_places(h, &mut r);
                }
                let own_empty = match &s.rows.as_ref().and_then(|r| r.wanted.as_ref()) {
                    Some(SqlNumber::Host(_)) => s.uses.len() <= 1,
                    _ => s.uses.is_empty(),
                };
                if s.through.is_none() && own_empty {
                    if let Query::Text { uses, .. } = &c.query {
                        for h in uses {
                            host_read_places(h, &mut r);
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if let Some(h) = &s.context {
        host_read_places(h, &mut r);
    }
    if let Some(SqlText::Host(h)) = &s.at {
        host_read_places(h, &mut r);
    }
    for d in s.describes_ansi.iter().map(|(d, _)| d).chain(s.using_ansi.iter()).chain(&s.into_ansi) {
        if let SqlText::Host(h) = &d.name {
            host_read_places(h, &mut r);
        }
    }
    match &s.action {
        SqlAction::AllocateDescriptor { name, .. }
        | SqlAction::DeallocateDescriptor { name }
        | SqlAction::GetDescriptor { name, .. }
        | SqlAction::SetDescriptor { name, .. } => {
            if let SqlText::Host(h) = &name.name {
                host_read_places(h, &mut r);
            }
        }
        _ => {}
    }
    out.append(&mut r.places);
}

/// The places which an operation reads, as `Looks::operation` collects them, and for `Operation::Sql` the read hosts
/// of `sql_read_places`.
fn operation_read_places<'p>(operation: &'p Operation, program: &'p Program, out: &mut Vec<&'p Place>) {
    let mut r = Reading { places: Vec::new() };
    match operation {
        Operation::Move { from: Operand::Item(from), to }
            if matches!(&*from.kind, Kind::Number(_)) && (from.kind.zero_sign() != ZeroSign::Stored || to.iter().all(|t| t.kind.zero_sign() != ZeroSign::Stored)) =>
        {
            inside(from, &mut r);
            r.places.push(from);
            for t in to {
                inside(t, &mut r);
            }
        }
        Operation::Unstring { from, delimiters, into, pointer, tally } => {
            checks::operand(from, &mut r);
            for (d, _) in delimiters {
                checks::operand(d, &mut r);
            }
            for Field { to, delimiter, count } in into {
                for p in std::iter::once(to).chain(delimiter).chain(count) {
                    inside(p, &mut r);
                }
            }
            for p in pointer.iter().chain(tally) {
                inside(p, &mut r);
                r.places.push(p);
            }
        }
        Operation::String { items, into, pointer } => {
            for (item, delimiter) in items {
                checks::operand(item, &mut r);
                if let Some(d) = delimiter {
                    checks::operand(d, &mut r);
                }
            }
            inside(into, &mut r);
            if let Some(p) = pointer {
                inside(p, &mut r);
                r.places.push(p);
            }
        }
        Operation::Sql(s) => sql_read_places(s, program, &mut r.places),
        _ => match crate::hostfd::special_operation_places(operation) {
            Some(places) => {
                for p in places {
                    checks::place(p, &mut r);
                }
            }
            None => {
                for (p, _) in checks::uses_of_operation(operation, program) {
                    r.places.push(p);
                }
            }
        },
    }
    out.append(&mut r.places);
}

/// The places which a condition reads, those inside NOT, AND and OR too, as [`Looks::condition`] walks them.
fn condition_read_places<'p>(condition: &'p Condition, out: &mut impl checks::Places<'p>) {
    match condition {
        Condition::Not(c) => condition_read_places(c, out),
        Condition::Observed { inner, .. } => condition_read_places(inner, out),
        Condition::And(a, b) | Condition::Or(a, b) => {
            condition_read_places(a, out);
            condition_read_places(b, out);
        }
        _ => {
            for (p, as_number) in checks::uses_of_condition(condition) {
                out.add(p, as_number);
            }
        }
    }
}

/// The places which the end of a block reads.
fn end_read_places<'p>(end: &'p End, program: &'p Program, out: &mut Vec<&'p Place>) {
    let mut r = Reading { places: Vec::new() };
    match end {
        End::Branch { condition, .. } => condition_read_places(condition, &mut r),
        End::Switch { on, .. } => checks::expression(on, &mut r),
        End::Call { program: name, arguments, .. } | End::Chain { program: name, arguments, .. } => {
            checks::operand(name, &mut r);
            for a in arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)) {
                checks::place(&a.place, &mut r);
                if let Passing::Value(o) = &a.passing {
                    checks::operand(o, &mut r);
                }
            }
        }
        End::Activate { arguments, .. } => {
            for a in arguments.iter().filter(|a| !matches!(a.passing, Passing::Omitted)) {
                checks::place(&a.place, &mut r);
                if let Passing::Value(o) = &a.passing {
                    checks::operand(o, &mut r);
                }
            }
        }
        End::Debug { subscripts, .. } => {
            for (_, n) in subscripts {
                checks::expression(n, &mut r);
            }
        }
        End::Invoke(i) => {
            if let Invoked::Object(p) = &i.target {
                checks::place(p, &mut r);
            }
            if let Some(o) = &i.method {
                checks::operand(o, &mut r);
            }
            match &i.cobol {
                Some(all) => {
                    for a in all.iter().filter(|a| !matches!(a.passing, Passing::Omitted)) {
                        checks::place(&a.place, &mut r);
                        if let Passing::Value(o) = &a.passing {
                            checks::operand(o, &mut r);
                        }
                    }
                }
                None => {
                    for a in &i.arguments {
                        checks::place(&a.place, &mut r);
                    }
                }
            }
        }
        End::Leave { given: Some(p), .. } | End::Stop { given: Some(p) } => checks::place(p, &mut r),
        End::StopSort { implied: false, .. } => {
            if let Some(p) = &program.sort_return {
                checks::place(p, &mut r);
            }
        }
        End::Cics { .. } | End::Dli { .. } | End::XmlEvent(_) => {
            for (p, _) in checks::uses_of_end(program, end) {
                r.places.push(p);
            }
            if let Some(places) = crate::hostfd::special_end_places(end) {
                for p in places {
                    checks::place(p, &mut r);
                }
            }
        }
        End::Jump(_)
        | End::Altered { .. }
        | End::Perform { .. }
        | End::Return { .. }
        | End::Declare { .. }
        | End::StopSort { implied: true, .. }
        | End::Leave { given: None, .. }
        | End::Stop { given: None } => {}
    }
    out.append(&mut r.places);
}

/// The block ends of the program which lead back to a procedure: the `then` of every PERFORM, USE FOR DEBUGGING and
/// declarative whose procedure it is, and the `ask` of an XML PARSE event whose processing procedure it is.
struct Flow {
    alters: HashMap<ProcedureId, Vec<BlockId>>,
    sort_after: HashMap<FileId, Vec<BlockId>>,
    returns: HashMap<ProcedureId, Vec<BlockId>>,
}

fn flow_of(program: &Program) -> Flow {
    let mut flow = Flow { alters: HashMap::new(), sort_after: HashMap::new(), returns: HashMap::new() };
    for block in &program.blocks {
        for (op, _) in &block.operations {
            match op {
                Operation::Alter { paragraph, to } => flow.alters.entry(*paragraph).or_default().push(*to),
                Operation::SortBegin { file, after } => flow.sort_after.entry(*file).or_default().push(*after),
                _ => {}
            }
        }
        match &block.end {
            End::Perform { last, then, .. } | End::Debug { last, then, .. } => flow.returns.entry(*last).or_default().push(*then),
            End::XmlEvent(p) => flow.returns.entry(p.last).or_default().push(p.ask),
            End::Declare { file, then, .. } => {
                if let Some(file) = program.files.get(*file) {
                    for d in &file.declaratives {
                        flow.returns.entry(d.last).or_default().push(*then);
                    }
                }
            }
            _ => {}
        }
    }
    flow
}

/// The blocks which the end of a block can reach next.
fn successors(program: &Program, flow: &Flow, end: &End) -> Vec<BlockId> {
    match end {
        End::Jump(b) => vec![*b],
        End::Branch { yes, no, .. } => vec![*yes, *no],
        End::Altered { paragraph, otherwise } => {
            let mut v = vec![*otherwise];
            if let Some(all) = flow.alters.get(paragraph) {
                v.extend(all);
            }
            v
        }
        End::Switch { targets, otherwise, .. } => {
            let mut v = targets.clone();
            v.push(*otherwise);
            v
        }
        End::Perform { first, then, .. } | End::Debug { first, then, .. } => vec![*first, *then],
        End::Return { procedure, next } => {
            let mut v = vec![*next];
            if let Some(all) = flow.returns.get(procedure) {
                v.extend(all);
            }
            v
        }
        End::Declare { file, then, otherwise } => {
            let mut v = vec![*then, *otherwise];
            if let Some(f) = program.files.get(*file) {
                v.extend(f.declaratives.iter().map(|d| d.first));
            }
            v
        }
        End::StopSort { file, next, .. } => {
            let mut v = vec![*next];
            if let Some(all) = flow.sort_after.get(file) {
                v.extend(all);
            }
            v
        }
        End::XmlEvent(p) => vec![p.first, p.ask, p.done],
        End::Call { then, otherwise, .. } => {
            let mut v = vec![*then];
            if let Some(o) = otherwise {
                v.push(*o);
            }
            v
        }
        End::Chain { otherwise, .. } => otherwise.iter().copied().collect(),
        End::Activate { then, .. } | End::Cics { then, .. } | End::Dli { then, .. } => vec![*then],
        End::Invoke(i) => {
            let mut v = vec![i.then];
            if let Some(o) = i.otherwise {
                v.push(o);
            }
            v
        }
        End::Leave { or, .. } => or.iter().copied().collect(),
        End::Stop { .. } => Vec::new(),
    }
}

/// The read places which can run after the operation `oi` of the block `bi`: the operations after it in its block,
/// its end, and every operation and end of every block reachable from that end (the starting block with all its
/// operations and its end too when a successor returns to it).
fn reads_after<'p>(program: &'p Program, flow: &Flow, bi: usize, oi: usize) -> Vec<&'p Place> {
    let mut out = Vec::new();
    let block = &program.blocks[bi];
    for (op, _) in &block.operations[oi + 1..] {
        operation_read_places(op, program, &mut out);
    }
    end_read_places(&block.end, program, &mut out);
    let mut queue: Vec<BlockId> = successors(program, flow, &block.end);
    let mut seen: HashSet<BlockId> = HashSet::new();
    while let Some(b) = queue.pop() {
        if !seen.insert(b) {
            continue;
        }
        let Some(blk) = program.blocks.get(b) else { continue };
        for (op, _) in &blk.operations {
            operation_read_places(op, program, &mut out);
        }
        end_read_places(&blk.end, program, &mut out);
        for s in successors(program, flow, &blk.end) {
            if !seen.contains(&s) {
                queue.push(s);
            }
        }
    }
    out
}
