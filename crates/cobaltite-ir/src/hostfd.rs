//! [MF] HOSTFD: the record areas of files which are there only while the file is open (HRCDRHCDIR8S).
//!
//! With HOSTFD the record area of a file is allocated at OPEN and is usable only while the file is open: not for
//! EXTERNAL and SORT files, nor for files of SAME RECORD AREA (HRCDRHCDIR8S). Access before OPEN or after CLOSE "may" give
//! COBRT203 or COBRT114 (HRERRHRERR4D, HRERRHRERR2B), which name a record area which is not there only as one of their
//! possible causes; no page tells that the error always comes, nor what the area holds after OPEN. Both are points:
//!
//! - UFI039: the record area of a file with [`File::area_while_open`] is used while the file is not open.
//! - UFI040: bytes of it are used which nothing has filled since OPEN.
//!
//! The module lists the files whose record area each operation, end and leaf condition reaches, so that the
//! interpreter, compiled programs and Java ask before a statement whether the file is open. Statements which would
//! reach the area in ways which are not followed are refused at lowering, unless the points are all accepted as
//! `unguaranteed` (then HOSTFD is taken as without it):
//!
//! - ADDRESS OF (or the address of) an item in it;
//! - UNSTRING into an item in it, and CALL which passes an item in it BY REFERENCE;
//! - statements for the screen, EXEC CICS, EXEC DLI, INVOKE and XML or JSON with an item in it;
//! - a GLOBAL file of a program around this one used by a program inside it;
//! - items which the SELECT and FD clauses name in it (FILE STATUS, the RELATIVE KEY, RECORD DEPENDING ON, LINAGE, the
//!   item which ASSIGN names), which the statements for files read and set without a statement which names them;
//! - host variables of DECLARE CURSOR in it.


use cobaltite_rules::unspecified::{registry, Decision, Policy};

use crate::lower::Lowerer;
use crate::{
    Address, Condition, Corner, End, Error, File, FileId, Markup, Operand, Operation, Outside, ParseXml, Passing, Place, Position, Program, Returning, ScreenCall, ScreenForm,
    ScreenInput, Showing, Spot, Step, What,
};

/// [MF] Whether the record area of a file is there only while the file is open, with HOSTFD (HRCDRHCDIR8S): not for
/// EXTERNAL and SORT files, nor for files of SAME RECORD AREA.
pub fn area_while_open(hostfd: bool, external: bool, is_for_sort: bool, shares_record: bool) -> bool {
    hostfd && !external && !is_for_sort && !shares_record
}

/// Whether some file of the program has its record area only while it is open.
pub fn any(program: &Program) -> bool {
    program.files.iter().any(|f| f.area_while_open)
}

/// Whether the points of HOSTFD, UFI039, UFI040 and UFI041, are all accepted by `policy` (as `unguaranteed`, as no source may be
/// measured for Micro Focus): then what the tracking of the record area does not reach is taken as without HOSTFD.
pub fn accepted_as_without(policy: &Policy) -> bool {
    ["UFI039", "UFI040", "UFI041"].iter().all(|code| matches!(registry().decide(code, policy), Decision::Accept { .. }))
}

/// The place of UFI039, before the text of the point: an item of the record area of `file` used while it is not open.
pub fn not_open_text(place: &str, file: &str) -> String {
    format!("not supported: {place} is used, but the file {file} is not open (HOSTFD, HRCDRHCDIR8S)")
}

/// The place of UFI040, before the text of the point: bytes used which nothing has filled since `file` was opened.
pub fn after_open_text(place: &str, file: &str) -> String {
    format!("not supported: {place} is used, but nothing has filled it since the file {file} was opened (HOSTFD, HRCDRHCDIR8S)")
}

/// Whether a place reaches the record area of the file.
fn overlaps(p: &Place, f: &File) -> bool {
    let e = p.extent();
    let r = &f.record;
    p.area == r.area && r.address < e.end && e.start < r.address + r.size
}

/// The files of the program whose record area is there only while they are open, and which these places reach, each
/// with the first place which reaches it.
pub fn reached<'a>(program: &Program, places: &[&'a Place]) -> Vec<(FileId, &'a Place)> {
    let mut out: Vec<(FileId, &'a Place)> = Vec::new();
    for &p in places {
        for (i, f) in program.files.iter().enumerate().filter(|(_, f)| f.area_while_open) {
            if overlaps(p, f) && !out.iter().any(|(j, _)| *j == i) {
                out.push((i, p));
            }
        }
    }
    out
}

/// The first file whose record area is there only while it is open and which this place reaches.
fn file_reached<'a>(files: &'a [Option<File>], p: &Place) -> Option<(FileId, &'a File)> {
    files.iter().enumerate().filter_map(|(i, f)| f.as_ref().map(|f| (i, f))).find(|(_, f)| f.area_while_open && overlaps(p, f))
}

fn file_reached_any<'a>(files: &'a [Option<File>], places: &[&'a Place]) -> Option<(&'a Place, &'a File)> {
    places.iter().find_map(|&p| file_reached(files, p).map(|(_, f)| (p, f)))
}

fn markup_places<'a>(m: &'a Markup, out: &mut Vec<&'a Place>) {
    match m {
        Markup::Generate(g) => {
            out.push(&g.into);
            g.count.iter().for_each(|p| out.push(p));
            out.push(&g.from.place);
        }
        Markup::ParseJson(p) => {
            out.push(&p.text);
            out.push(&p.into.place);
        }
        Markup::StartXml(p) => out.push(&p.items.from),
    }
}

fn xml_item_places<'a>(p: &'a ParseXml, out: &mut Vec<&'a Place>) {
    out.extend([&p.items.from, &p.items.code, &p.items.event, &p.items.information]);
    for (text, length) in &p.items.texts {
        out.push(text);
        out.push(length);
    }
    out.extend(&p.items.empty);
}

fn screen_piece_places<'a>(piece: &'a crate::Piece, out: &mut Vec<&'a Place>) {
    if let Spot::Grid { line, column } = &piece.spot {
        for step in line.iter().chain(column.iter()) {
            let number = match step {
                Step::To(n) | Step::By(n) => n,
            };
            out.extend(crate::unknown::expression_uses(number));
        }
    }
    match &piece.what {
        What::Text { from, size } => {
            out.extend(crate::unknown::operand_uses(from));
            if let Some(n) = size {
                out.extend(crate::unknown::expression_uses(n));
            }
        }
        What::Field(input) => screen_input_places(input, out),
        _ => {}
    }
    if let Some(c) = &piece.control {
        out.extend(crate::unknown::place_uses(c));
    }
    for n in [&piece.colours.foreground, &piece.colours.background].into_iter().flatten() {
        out.extend(crate::unknown::expression_uses(n));
    }
}

fn screen_input_places<'a>(input: &'a ScreenInput, out: &mut Vec<&'a Place>) {
    out.extend(crate::unknown::place_uses(&input.place));
    for to in &input.to {
        out.extend(crate::unknown::place_uses(to));
    }
}

fn showing_places<'a>(s: &'a Showing, out: &mut Vec<&'a Place>) {
    match &s.at {
        Corner::Packed(p) => out.extend(crate::unknown::place_uses(p)),
        Corner::Numbers(a, b) => {
            out.extend(crate::unknown::expression_uses(a));
            out.extend(crate::unknown::expression_uses(b));
        }
        _ => {}
    }
    for piece in &s.pieces {
        screen_piece_places(piece, out);
    }
}

fn form_places<'a>(f: &'a ScreenForm, out: &mut Vec<&'a Place>) {
    showing_places(&f.fields, out);
    for p in [&f.status, &f.cursor].into_iter().flatten() {
        out.extend(crate::unknown::place_uses(p));
    }
    if let Some(n) = &f.timeout {
        out.extend(crate::unknown::expression_uses(n));
    }
}

fn screen_call_places<'a>(c: &'a ScreenCall, out: &mut Vec<&'a Place>) {
    match c {
        ScreenCall::Keys { function, group } => {
            out.extend(crate::unknown::place_uses(function));
            out.extend(crate::unknown::place_uses(group));
        }
        ScreenCall::Window(w) => {
            for n in [&w.line, &w.column, &w.columns, &w.lines, &w.foreground, &w.background, &w.colour].into_iter().flatten() {
                out.extend(crate::unknown::expression_uses(n));
            }
            if let Some(a) = &w.area {
                out.extend(crate::unknown::place_uses(a));
            }
        }
        ScreenCall::CloseWindow { area, .. } => out.extend(crate::unknown::place_uses(area)),
    }
}

/// What a statement which HOSTFD refuses at lowering uses, as places: those for the screen, EXEC CICS, EXEC DLI, INVOKE
/// and XML or JSON. `None` for other operations, which are refused only for particular places of them.
pub(crate) fn special_operation_places<'a>(operation: &'a Operation) -> Option<Vec<&'a Place>> {
    let mut out: Vec<&'a Place> = Vec::new();
    match operation {
        Operation::DisplayOnScreen(all) => all.iter().for_each(|s| showing_places(s, &mut out)),
        Operation::AcceptOnScreen(f) => form_places(f, &mut out),
        Operation::CallForScreen(c) => screen_call_places(c, &mut out),
        Operation::Markup(m) => {
            out.extend(crate::unknown::places(operation, None).unwrap_or_default());
            markup_places(m, &mut out);
        }
        _ => return None,
    }
    Some(out)
}

/// The same for the ends of blocks which HOSTFD refuses at lowering: EXEC CICS, EXEC DLI, INVOKE and an event of
/// XML PARSE.
pub(crate) fn special_end_places<'a>(end: &'a End) -> Option<Vec<&'a Place>> {
    let mut out: Vec<&'a Place> = Vec::new();
    match end {
        End::Cics { command, .. } => {
            use cobaltite_runtime::cics::Value as V;
            for (_, value) in &command.options {
                match value {
                    V::Name(n, _) => out.extend(crate::unknown::operand_uses(n)),
                    V::Area(a) => out.extend(crate::unknown::place_uses(&a.place)),
                    V::Number(e) => out.extend(crate::unknown::expression_uses(e)),
                    V::Target(t) => out.extend(crate::unknown::place_uses(t)),
                    V::None | V::Label(_) => {}
                }
            }
            command.resp.iter().chain(&command.resp2).for_each(|t| out.extend(crate::unknown::place_uses(t)));
        }
        End::Dli { command, .. } => {
            use cobaltite_runtime::dli::Value as V;
            command.pcb.iter().for_each(|e| out.extend(crate::unknown::expression_uses(e)));
            for s in &command.segments {
                for v in std::iter::once(&s.name).chain(&s.lock) {
                    match v {
                        V::Text(n) => out.extend(crate::unknown::operand_uses(n)),
                        V::Area(a) => out.extend(crate::unknown::place_uses(&a.place)),
                        V::Number(e) => out.extend(crate::unknown::expression_uses(e)),
                        V::None => {}
                    }
                }
                if let Some(a) = &s.area {
                    out.extend(crate::unknown::place_uses(&a.place));
                }
                s.length.iter().for_each(|e| out.extend(crate::unknown::expression_uses(e)));
                for c in s.conditions.iter().flatten() {
                    out.extend(crate::unknown::operand_uses(&c.value));
                    c.length.iter().for_each(|e| out.extend(crate::unknown::expression_uses(e)));
                }
                if let Some((a, n)) = &s.keys {
                    out.extend(crate::unknown::place_uses(&a.place));
                    n.iter().for_each(|e| out.extend(crate::unknown::expression_uses(e)));
                }
            }
            for (_, v) in &command.options {
                match v {
                    V::Text(n) => out.extend(crate::unknown::operand_uses(n)),
                    V::Area(a) => out.extend(crate::unknown::place_uses(&a.place)),
                    V::Number(e) => out.extend(crate::unknown::expression_uses(e)),
                    V::None => {}
                }
            }
        }
        End::Invoke(i) => {
            if let crate::Invoked::Object(p) = &i.target {
                out.extend(crate::unknown::place_uses(p));
            }
            i.method.iter().for_each(|o| out.extend(crate::unknown::operand_uses(o)));
            match &i.cobol {
                Some(all) => all.iter().filter(|a| !matches!(a.passing, Passing::Omitted)).for_each(|a| out.extend(crate::unknown::place_uses(&a.place))),
                None => i.arguments.iter().for_each(|a| out.extend(crate::unknown::place_uses(&a.place))),
            }
            if let Returning::Item(p) = &i.returning {
                out.extend(crate::unknown::place_uses(p));
            }
        }
        End::XmlEvent(p) => xml_item_places(p, &mut out),
        _ => return None,
    }
    Some(out)
}

/// What an operation uses or changes, with everything its places depend on: those of [`crate::unknown::places`], and
/// the targets themselves, which that lists for what they depend on only.
fn operation_places<'a>(program: &'a Program, operation: &'a Operation) -> Vec<&'a Place> {
    let mut places: Vec<&'a Place> = crate::unknown::places(operation, Some(program)).unwrap_or_default();
    match operation {
        Operation::Move { to, .. } => places.extend(to.iter()),
        Operation::Compute { stores, .. } => places.extend(stores.iter().map(|s| &s.to)),
        Operation::Divide { quotient, remainder, .. } => {
            places.push(&quotient.to);
            places.push(remainder);
        }
        Operation::Fill { to, .. } => places.push(to),
        Operation::Accept { to, .. } => places.push(to),
        Operation::Outside(o) => match o {
            Outside::CountArguments(to) | Outside::NextArgument(to) | Outside::Line(to) | Outside::Value(to) | Outside::Variable { to, .. } => places.push(to),
            _ => {}
        },
        Operation::Markup(m) => markup_places(m, &mut places),
        Operation::Sql(s) => s.each_place(&mut |p| places.push(p)),
        _ => {}
    }
    places
}

/// The files of the statements for files, whose own record area they read or write: a READ, WRITE or the like of a
/// file which is not open keeps its status 47, 48 or 49, and is not UFI039 (HRCDRHCDIR8S).
fn own_files(operation: &Operation) -> Vec<FileId> {
    match operation {
        Operation::Open { file, .. }
        | Operation::Close { file, .. }
        | Operation::DeleteFile { file }
        | Operation::Read { file, .. }
        | Operation::Write { file, .. }
        | Operation::Rewrite { file, .. }
        | Operation::Delete { file, .. }
        | Operation::Start { file, .. }
        | Operation::Print { file, .. }
        | Operation::PrintPage { file, .. }
        | Operation::Release { file, .. }
        | Operation::Return { file }
        | Operation::Unlock { file, .. }
        | Operation::SortBegin { file, .. }
        | Operation::SortRecords { file, .. }
        | Operation::SortDeclared { file, .. }
        | Operation::SortEnd { file, .. } => vec![*file],
        Operation::SortUsing { file, from, .. } => vec![*file, *from],
        Operation::SortGiving { file, to, .. } => vec![*file, *to],
        Operation::Count { .. } | Operation::Move { .. } | Operation::Compute { .. } | Operation::Divide { .. }
        | Operation::Accept { .. } | Operation::Display { .. } | Operation::Pause { .. } | Operation::FreeRecordLocks { .. }
        | Operation::ForgetException { .. } | Operation::PassOver { .. } | Operation::CheckOccurrences { .. } | Operation::Switch { .. }
        | Operation::SetObject { .. } | Operation::SetClass { .. } | Operation::Point { .. } | Operation::PointBy { .. }
        | Operation::Allocate { .. } | Operation::Free { .. } | Operation::Fill { .. } | Operation::String { .. }
        | Operation::Unstring { .. } | Operation::Tally { .. } | Operation::Replace { .. } | Operation::Convert { .. }
        | Operation::Alter { .. } | Operation::Fail { .. } | Operation::SaveFrame { .. } | Operation::RestoreFrame { .. }
        | Operation::SortTable { .. } | Operation::Cancel { .. } | Operation::Receive { .. } | Operation::Send { .. }
        | Operation::Purge { .. } | Operation::SwitchPaths { .. } | Operation::MessageCount { .. }
        | Operation::DisplayOnScreen { .. } | Operation::AcceptOnScreen { .. } | Operation::CallForScreen { .. }
        | Operation::Outside { .. } | Operation::Markup { .. } | Operation::Sql { .. } | Operation::Shares { .. } => Vec::new(),
    }
}

/// The files whose record area is there only while they are open, and which an operation reaches: UFI039 asks before it
/// whether they are open. `position` is that of the operation: the implicit MOVE of WRITE and REWRITE FROM and of READ INTO and the
/// implicit FILL of FDCLEAR at the position of their file statement are not uses of its record area, whose statement
/// keeps its status 47, 48 or 49 when the file is not open.
pub fn operation_files(program: &Program, operation: &Operation, position: &Position) -> Vec<(FileId, String)> {
    if !any(program) {
        return Vec::new();
    }
    let mut own = own_files(operation);
    if matches!(operation, Operation::Move { .. } | Operation::Fill { .. }) {
        own.extend(program.hostfd_implicit.iter().filter(|(at, _)| at == position).map(|(_, f)| *f));
    }
    let places = operation_places(program, operation);
    reached(program, &places).into_iter().filter(|(f, _)| !own.contains(f)).map(|(f, p)| (f, p.name.clone())).collect()
}

/// The same for the end of a block: a CALL and its arguments, INVOKE, EXEC CICS, EXEC DLI, an event of XML PARSE,
/// GO TO ... DEPENDING ON and USE FOR DEBUGGING.
pub fn end_files(program: &Program, end: &End) -> Vec<(FileId, String)> {
    if !any(program) {
        return Vec::new();
    }
    let mut places: Vec<&Place> = Vec::new();
    match end {
        End::Jump(_) | End::Altered { .. } | End::Perform { .. } | End::Return { .. } | End::Declare { .. } | End::StopSort { .. } | End::Branch { .. } => {}
        End::Switch { on, .. } => places.extend(crate::unknown::expression_uses(on)),
        End::Debug { subscripts, .. } => {
            for (to, e) in subscripts {
                places.extend(crate::unknown::place_uses(to));
                places.extend(crate::unknown::expression_uses(e));
            }
        }
        End::XmlEvent(p) => xml_item_places(p, &mut places),
        End::Call { returning, .. } => {
            places.extend(crate::checks::defined(crate::undefined::call_uses(program, end)));
            if let Some(Returning::Item(p)) = returning {
                places.push(p);
            }
        }
        End::Activate { .. } => places.extend(crate::checks::defined(crate::undefined::call_uses(program, end))),
        End::Chain { .. } => places.extend(crate::undefined::end_uses(program, end)),
        End::Cics { .. } | End::Dli { .. } | End::Invoke(_) => places.extend(special_end_places(end).unwrap_or_default()),
        End::Leave { given, .. } | End::Stop { given } => places.extend(given.iter()),
    }
    reached(program, &places).into_iter().map(|(f, p)| (f, p.name.clone())).collect()
}

/// The files whose record area is there only while they are open, and which a leaf condition reaches: UFI039 asks
/// before it is evaluated. For NOT, AND, OR and an observed condition the leaves are asked as they are evaluated.
pub fn condition_files(program: &Program, condition: &Condition) -> Vec<(FileId, String)> {
    if !any(program) {
        return Vec::new();
    }
    let places: Vec<&Place> = match condition {
        Condition::Numbers(..) | Condition::Texts(..) | Condition::MixedTexts(..) | Condition::MayBeBetween { .. } | Condition::Class(..) | Condition::Characters(..) | Condition::Like(..) => {
            crate::undefined::condition_uses(condition)
        }
        Condition::Addresses(a, _, b) => [a, b].into_iter().filter_map(|a| match a {
            Address::Of(p) | Address::In(p) => Some(p),
            // The name is read from the item.
            Address::Program(crate::Operand::Item(p)) | Address::Outermost(crate::Operand::Item(p)) => Some(p),
            Address::Program(_) | Address::Outermost(_) | Address::Null => None,
        }).collect(),
        Condition::Same(a, b) => std::iter::once(a).chain(b).collect(),
        Condition::InstanceOf { object, .. } => object.iter().collect(),
        Condition::Not(_) | Condition::And(..) | Condition::Or(..) | Condition::Observed { .. } => Vec::new(),
        // They look at no item.
        Condition::Always(_)
        | Condition::Switch(..)
        | Condition::Debugging
        | Condition::Failed
        | Condition::Succeeded
        | Condition::AreaKept
        | Condition::Sql(_)
        | Condition::Fail(_)
        | Condition::Omitted(_)
        | Condition::Called => Vec::new(),
    };
    reached(program, &places).into_iter().map(|(f, p)| (f, p.name.clone())).collect()
}

/// What the host variables of a cursor use: the items of their values, their indicators and the items of ARRAYLEN.
pub(crate) fn host_places<'a>(h: &'a crate::Host, out: &mut Vec<&'a Place>) {
    match &h.value {
        crate::HostValue::Item(p) => out.push(p),
        crate::HostValue::Varying { length, text } => {
            out.push(length);
            out.push(text);
        }
    }
    h.indicator.iter().for_each(|p| out.push(p));
    if let Some(a) = &h.arraylen {
        out.push(&a.dimension);
    }
}

fn without_points() -> &'static str {
    "--unspecified UFI039=unguaranteed UFI040=unguaranteed UFI041=unguaranteed accepts it, as without HOSTFD"
}

fn refuse(l: &mut Lowerer<'_>, position: Position, text: String) {
    let e = Error { position, text };
    if !l.errors.iter().any(|x| x.position == e.position && x.text == e.text) {
        l.errors.push(e);
    }
}

/// Refuses at lowering, unless the points of HOSTFD are all accepted as `unguaranteed`, the statements which reach a
/// record area which is there only while its file is open in ways which are not followed (see the module).
pub(crate) fn refuse_in_blocks(l: &mut Lowerer<'_>) {
    if accepted_as_without(&l.program.settings.rules.unspecified) || !l.files.iter().flatten().any(|f| f.area_while_open) {
        return;
    }
    let mut errors: Vec<(Position, String)> = Vec::new();
    let tail = without_points();
    for block in &l.blocks {
        for (operation, position) in &block.operations {
            match operation {
                Operation::Point { at: Address::Of(p), .. } | Operation::Point { at: Address::In(p), .. } => {
                    if let Some((_, f)) = file_reached(&l.files, p) {
                        let what = match operation {
                            Operation::Point { at: Address::Of(_), .. } => "ADDRESS OF",
                            _ => "the address of",
                        };
                        errors.push((
                            position.clone(),
                            format!(
                                "not supported: {what} {}, whose record area is there only while the file {} is open (HOSTFD, HRCDRHCDIR8S): a pointer can keep its address; {tail}",
                                p.name, f.name
                            ),
                        ));
                    }
                }
                Operation::Unstring { into, .. } => {
                    let found = into.iter().find_map(|x| {
                        std::iter::once(&x.to)
                            .chain(x.delimiter.as_ref())
                            .chain(x.count.as_ref())
                            .find_map(|p| file_reached(&l.files, p).map(|(_, f)| (p, f)))
                    });
                    if let Some((p, f)) = found {
                        errors.push((
                            position.clone(),
                            format!(
                                "not supported: UNSTRING into {}, whose record area is there only while the file {} is open (HOSTFD, HRCDRHCDIR8S), which fills only part of it; {tail}",
                                p.name, f.name
                            ),
                        ));
                    }
                }
                Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) | Operation::Markup(_) => {
                    let places = special_operation_places(operation).unwrap_or_default();
                    if let Some((p, f)) = file_reached_any(&l.files, &places) {
                        let statement = match operation {
                            Operation::Markup(_) => "an XML or JSON statement",
                            _ => "a statement for the screen",
                        };
                        errors.push((
                            position.clone(),
                            format!(
                                "not supported: {statement} with {}, whose record area is there only while the file {} is open (HOSTFD, HRCDRHCDIR8S), which is not followed; {tail}",
                                p.name, f.name
                            ),
                        ));
                    }
                }
                _ => {}
            }
        }
        match &block.end {
            End::Branch { condition, .. } => {
                refuse_condition_addresses(&l.files, condition, &block.end_position, tail, &mut errors);
            }
            End::Call { arguments, .. } | End::Activate { arguments, .. } => {
                if let Some((p, f)) = arguments
                    .iter()
                    .filter(|a| matches!(a.passing, Passing::Reference) && !a.is_copy)
                    .find_map(|a| file_reached(&l.files, &a.place).map(|(_, f)| (&a.place, f)))
                {
                    errors.push((
                        block.end_position.clone(),
                        format!(
                            "not supported: {} is passed BY REFERENCE, whose record area is there only while the file {} is open (HOSTFD, HRCDRHCDIR8S), as the program called can change part of it; {tail}",
                            p.name, f.name
                        ),
                    ));
                }
            }
            End::Cics { .. } | End::Dli { .. } | End::Invoke(_) | End::XmlEvent(_) => {
                let places = special_end_places(&block.end).unwrap_or_default();
                if let Some((p, f)) = file_reached_any(&l.files, &places) {
                    let statement = match &block.end {
                        End::Cics { .. } => "an EXEC CICS command",
                        End::Dli { .. } => "an EXEC DLI command",
                        End::Invoke(_) => "INVOKE",
                        _ => "an XML PARSE statement",
                    };
                    errors.push((
                        block.end_position.clone(),
                        format!(
                            "not supported: {statement} with {}, whose record area is there only while the file {} is open (HOSTFD, HRCDRHCDIR8S), which is not followed; {tail}",
                            p.name, f.name
                        ),
                    ));
                }
            }
            End::Jump(_) | End::Altered { .. } | End::Switch { .. } | End::Perform { .. } | End::Debug { .. } | End::Return { .. } | End::Declare { .. } => {}
            End::StopSort { .. } | End::Leave { .. } | End::Stop { .. } | End::Chain { .. } => {}
        }
    }
    for (position, text) in errors {
        refuse(l, position, text);
    }
}

/// Refuses at lowering the SELECT and FD items which are in a record area which is there only while its file is open,
/// unless the points of HOSTFD are all accepted as `unguaranteed`: the statements for files read and set them without a
/// statement which names them.
pub(crate) fn refuse_select_items(l: &mut Lowerer<'_>) {
    if accepted_as_without(&l.program.settings.rules.unspecified) || !l.files.iter().flatten().any(|f| f.area_while_open) {
        return;
    }
    let tail = without_points();
    let mut errors: Vec<(Position, String)> = Vec::new();
    for (g, file) in l.files.iter().enumerate() {
        let Some(g_file) = file else { continue };
        let mut items: Vec<(&str, &Place)> = Vec::new();
        if let Some(s) = &g_file.status {
            items.push(("the FILE STATUS item", s));
        }
        if let Some(k) = &g_file.keyed {
            if let Some(n) = &k.number {
                items.push(("the RELATIVE KEY", n));
            }
        }
        if let Some(p) = &g_file.length {
            items.push(("the item of RECORD DEPENDING ON", p));
        }
        if let Operand::Item(x) = &g_file.assigned {
            items.push(("the item which ASSIGN names", x));
        }
        if let Some(linage) = &g_file.linage {
            for e in [&linage.lines, &linage.top, &linage.bottom].into_iter().chain(linage.footing.iter()) {
                for x in crate::unknown::expression_uses(e) {
                    items.push(("the item of LINAGE", x));
                }
            }
        }
        for (what, p) in items {
            let Some((_, f)) = file_reached(&l.files, p) else { continue };
            let position = if g < l.program.files.len() {
                crate::syntax::position(&l.program.files[g].name_node)
            } else {
                crate::syntax::position(&l.program.node)
            };
            errors.push((
                position,
                format!(
                    "not supported: {what} {}, which is in the record area of {}, there only while {} is open (HOSTFD, HRCDRHCDIR8S), and the statements for the file {} read or set it; {tail}",
                    p.name, f.name, f.name, g_file.name
                ),
            ));
        }
    }
    for (position, text) in errors {
        refuse(l, position, text);
    }
}

/// Refuses at lowering ADDRESS OF and the address of items in a record area which is there only while its file is open,
/// in a condition (as in an operation): a pointer can keep the address.
fn refuse_condition_addresses(files: &[Option<File>], c: &Condition, position: &Position, tail: &str, errors: &mut Vec<(Position, String)>) {
    match c {
        Condition::Not(x) => refuse_condition_addresses(files, x, position, tail, errors),
        Condition::And(a, b) | Condition::Or(a, b) => {
            refuse_condition_addresses(files, a, position, tail, errors);
            refuse_condition_addresses(files, b, position, tail, errors);
        }
        Condition::Observed { inner, .. } => refuse_condition_addresses(files, inner, position, tail, errors),
        Condition::Addresses(a, _, b) => {
            for address in [a, b] {
                let p = match address {
                    Address::Of(p) | Address::In(p) => p,
                    // The pointer gets no address in the record.
                    Address::Program(_) | Address::Outermost(_) | Address::Null => continue,
                };
                let Some((_, f)) = file_reached(files, p) else { continue };
                let what = match address {
                    Address::Of(_) => "ADDRESS OF",
                    _ => "the address of",
                };
                errors.push((
                    position.clone(),
                    format!(
                        "not supported: {what} {}, whose record area is there only while the file {} is open (HOSTFD, HRCDRHCDIR8S): a pointer can keep its address; {tail}",
                        p.name, f.name
                    ),
                ));
            }
        }
        // They keep no address.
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

/// Refuses at lowering the cursor whose host variables are in a record area which is there only while its file is
/// open, unless the points of HOSTFD are all accepted as `unguaranteed`.
pub(crate) fn refuse_cursor(l: &mut Lowerer<'_>, cursor: &str, node: &cobaltite_core::trees::Tree, uses: &[crate::Host]) {
    if accepted_as_without(&l.program.settings.rules.unspecified) || !l.files.iter().flatten().any(|f| f.area_while_open) {
        return;
    }
    let mut places: Vec<&Place> = Vec::new();
    for h in uses {
        host_places(h, &mut places);
    }
    if let Some((p, f)) = file_reached_any(&l.files, &places) {
        let text = format!(
            "not supported: the host variable {} of the cursor {cursor}, whose record area is there only while the file {} is open (HOSTFD, HRCDRHCDIR8S), which is not followed; {}",
            p.name,
            f.name,
            without_points()
        );
        let position = crate::syntax::position(node);
        refuse(l, position, text);
    }
}
