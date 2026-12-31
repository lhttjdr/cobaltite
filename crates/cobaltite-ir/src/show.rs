//! The program as text, to see what was made of it.

use std::fmt::{Display, Formatter, Result};

use cobaltite_runtime::{Decimal, Figurative, Kind};

use crate::*;

impl Display for Program {
    fn fmt(&self, f: &mut Formatter) -> Result {
        let parameters = self.parameters.join(", ");
        writeln!(f, "PROGRAM {}({parameters})  ({} bytes of data)", self.name, self.memory.len())?;
        if self.collation.is_some() {
            writeln!(f, "characters in an order of its own")?;
        }
        for (i, x) in self.externals.iter().enumerate() {
            writeln!(f, "external {i}: {}{} ({} bytes)", if x.of_file { "file " } else { "" }, x.name, x.size)?;
        }
        for (i, x) in self.files.iter().enumerate() {
            let external = if x.external.is_some() { "external " } else { "" };
            writeln!(f, "{external}file {i}: {} ({:?}) in {}, record {}", x.name, x.organization, x.assigned, x.record)?;
            x.outer.iter().try_for_each(|(up, id)| writeln!(f, "    file {id} of the program {up} further out"))?;
            if let Some(k) = &x.keyed {
                writeln!(f, "    {:?} by {}", k.access, if k.keys.is_empty() { "number" } else { "keys" })?;
                k.keys.iter().try_for_each(|k| {
                    let parts: Vec<String> = k.parts().map(|p| format!("{}..{}", p.start, p.end)).collect();
                    writeln!(f, "    key {}", parts.join(" "))
                })?;
            }
            if let Some(l) = &x.linage {
                write!(f, "    pages of {} lines, {} above and {} below", l.lines, l.top, l.bottom)?;
                optional(f, "with a footing from", &l.footing)?;
                writeln!(f)?;
            }
            for d in &x.declaratives {
                let mode = d.mode.map_or(String::new(), |m| format!(" of {}", format!("{m:?}").to_lowercase()));
                write!(f, "    after an error{mode}: {} to the end of ", d.first)?;
                match d.outer {
                    0 => writeln!(f, "{}", self.procedures[d.last])?,
                    up => writeln!(f, "#{}, of the program {up} further out", d.last)?,
                }
            }
        }
        for (i, c) in self.communications.iter().enumerate() {
            let initial = if c.is_initial { ", initial" } else { "" };
            writeln!(f, "communication {i}: {} ({:?}{initial})", c.area, c.direction)?;
        }
        for (i, b) in self.blocks.iter().enumerate() {
            writeln!(f, "{i}:")?;
            for (o, _) in &b.operations {
                write!(f, "    {o}")?;
                // [MF] Only behind a REMAINDER within the program, which gives it another rule than that of the program.
                if let Operation::Divide { of_stored, .. } = o {
                    if *of_stored != self.rules.remainder_of_stored_quotient() {
                        write!(f, " remainder of the {} quotient", if *of_stored { "stored" } else { "whole" })?;
                    }
                }
                writeln!(f)?;
            }
            match &b.end {
                End::Perform { first, last, then, .. } => {
                    writeln!(f, "    perform {first} to the end of {}, then {then}", self.procedures[*last])?
                }
                End::Return { procedure, next } => {
                    writeln!(f, "    return from {}, or go to {next}", self.procedures[*procedure])?
                }
                end => writeln!(f, "    {end}")?,
            }
        }
        Ok(())
    }
}

fn list<T: Display>(f: &mut Formatter, items: &[T]) -> Result {
    for (i, x) in items.iter().enumerate() {
        write!(f, "{}{x}", if i == 0 { "" } else { ", " })?;
    }
    Ok(())
}

impl Display for Operation {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Operation::Count(probe) => write!(f, "count {probe}"),
            Operation::Move { from, to } => {
                list(f, to)?;
                write!(f, " := {from}")
            }
            Operation::Compute { value, stores, checked, continues, .. } => {
                let check = match (checked, continues) {
                    (true, true) => " checked as well",
                    (true, false) => " checked",
                    _ => "",
                };
                match stores.as_slice() {
                    [one] if one.with.is_none() => write!(f, "{one} ={check} {value}"),
                    all => {
                        write!(f, "value ={check} {value}; ")?;
                        list(f, all)
                    }
                }
            }
            Operation::Divide { dividend, divisor, quotient, remainder, checked, .. } => {
                let check = if *checked { " checked" } else { "" };
                write!(f, "{quotient}, {remainder} ={check} {dividend} divmod {divisor}")
            }
            Operation::Switch { number, on } => write!(f, "switch {number} {}", if *on { "on" } else { "off" }),
            Operation::Unlock { file, .. } => write!(f, "unlock file {file}"),
            Operation::FreeRecordLocks => write!(f, "free record locks"),
            Operation::ForgetException => write!(f, "forget the last exception"),
            Operation::PassOver { to } => write!(f, "pass over {to}"),
            Operation::CheckOccurrences { cut, name } => {
                write!(f, "check the occurrences of {name}: {} is {} to {}", cut.count, cut.least, cut.max)?;
                cut.within.iter().try_for_each(|c| write!(f, ", {} is {} to {}", c.count, c.least, c.max))
            }
            Operation::Pause { text } => write!(f, "pause {text}"),
            Operation::Accept { to, from } => write!(f, "accept {to} from {from:?}"),
            Operation::Display { items, newline, to_errors, file } => {
                write!(f, "display{}{} ", if *to_errors { " error" } else { "" }, if *newline { "" } else { " part" })?;
                if let Some((file, _)) = file {
                    write!(f, "to file {file} ")?;
                }
                list(f, items)
            }
            Operation::Point { to, at } => {
                write!(f, "point")?;
                to.iter().try_for_each(|p| write!(f, " {p}"))?;
                write!(f, " to {at}")
            }
            Operation::PointBy { pointer, by } => write!(f, "point {pointer} by {by}"),
            Operation::SetClass { to, class } => write!(f, "set object {to} to class {class}"),
            Operation::SetObject { to, class, returned: true, .. } => {
                write!(f, "check returned object {to}")?;
                optional(f, "of", class)
            }
            Operation::SetObject { to, from, class, .. } => {
                write!(f, "set object {to} to ")?;
                match from {
                    Some(p) => write!(f, "{p}")?,
                    None => write!(f, "null")?,
                }
                optional(f, "of", class)
            }
            Operation::Allocate { size, first, pieces, to } => {
                write!(f, "allocate {size}")?;
                optional(f, "with", first)?;
                pieces.iter().try_for_each(|(at, bytes)| write!(f, " {at}:{:?}", String::from_utf8_lossy(bytes)))?;
                to.iter().try_for_each(|p| write!(f, " to {p}"))
            }
            Operation::Free { pointer } => write!(f, "free {pointer}"),
            Operation::Fill { to, pieces } => {
                write!(f, "fill {to}")?;
                pieces.iter().try_for_each(|(at, bytes)| write!(f, " {at}:{:?}", String::from_utf8_lossy(bytes)))
            }
            Operation::String { items, into, pointer } => {
                write!(f, "string")?;
                for (item, delimiter) in items {
                    write!(f, " {item}")?;
                    optional(f, "up to", delimiter)?;
                }
                write!(f, " into {into}")?;
                optional(f, "from", pointer)
            }
            Operation::Unstring { from, delimiters, into, pointer, tally } => {
                write!(f, "unstring {from}")?;
                for (d, all) in delimiters {
                    write!(f, " at {}{d}", if *all { "several " } else { "" })?;
                }
                for x in into {
                    write!(f, " into {}", x.to)?;
                    optional(f, "delimiter", &x.delimiter)?;
                    optional(f, "count", &x.count)?;
                }
                optional(f, "from", pointer)?;
                optional(f, "tally", tally)
            }
            Operation::Tally { item, phrases } => {
                write!(f, "inspect {item}")?;
                phrases.iter().try_for_each(|(p, to)| write!(f, " count {p} in {to}"))
            }
            Operation::Replace { item, phrases } => {
                write!(f, "inspect {item}")?;
                phrases.iter().try_for_each(|(p, by)| write!(f, " replace {p} by {by}"))
            }
            Operation::Convert { item, from, to, region } => write!(f, "inspect {item} convert {from} to {to}{region}"),
            Operation::Open { file, mode, no_rewind, locking, reversed } => {
                let locking = locking.map(|l| format!(" locking {}", format!("{l:?}").to_lowercase())).unwrap_or_default();
                let how = if *no_rewind { " without rewinding" } else if *reversed { " reversed" } else { "" };
                write!(f, "open {file} {}{how}{locking}", format!("{mode:?}").to_lowercase())
            }
            Operation::Alter { paragraph, to } => write!(f, "alter #{paragraph} to go to {to}"),
            Operation::Close { file, how: Closing::Simple } => write!(f, "close {file}"),
            Operation::Close { file, how } => write!(f, "close {file} {how:?}"),
            Operation::DeleteFile { file } => write!(f, "delete the file {file}"),
            Operation::Read { file, by: Reading::Next, .. } => write!(f, "read {file}"),
            Operation::Read { file, by: Reading::Previous, .. } => write!(f, "read {file} backwards"),
            Operation::Read { file, by: Reading::Key(k), .. } => write!(f, "read {file} by key {k}"),
            Operation::Delete { file, .. } => write!(f, "delete from {file}"),
            Operation::Start { file, key, length, size, relation, .. } => {
                write!(f, "start {file} with key {key}, {length} bytes, {relation:?}")?;
                size.iter().try_for_each(|s| write!(f, ", size {s}"))
            }
            Operation::SortBegin { file, .. } => write!(f, "begin to sort {file}"),
            Operation::SortUsing { file, from, .. } => write!(f, "release all of {from} to {file}"),
            Operation::SortRecords { file, keys } => {
                write!(f, "sort {file} by")?;
                keys.iter().try_for_each(|k| write!(f, " {k}"))
            }
            Operation::SortTable { table, stride, keys } => {
                write!(f, "sort each {stride} bytes of {table} by")?;
                keys.iter().try_for_each(|k| write!(f, " {k}"))
            }
            Operation::SortGiving { file, to, .. } => write!(f, "return all of {file} to {to}"),
            Operation::SortDeclared { file, .. } => write!(f, "go on with the sorting after the declarative for {file}"),
            Operation::SortEnd { file } => write!(f, "end of sorting {file}"),
            Operation::Release { file, record } => write!(f, "release {record} to {file}"),
            Operation::Return { file } => write!(f, "return from {file}"),
            Operation::Write { file, record, advance, before, .. } => {
                write!(f, "write {file} {record}")?;
                advanced(f, advance.as_ref(), *before)
            }
            Operation::Print { file, lines, text: Some(text) } => write!(f, "print {text} to {file} after {lines} lines"),
            Operation::Print { file, lines, text: None } => write!(f, "print {lines} empty lines to {file}"),
            Operation::PrintPage { file, starts } => {
                write!(f, "print a new page to {file}{}", if *starts { " unless it is empty" } else { "" })
            }
            Operation::Shares { statement, pairs } => {
                write!(f, "check that {statement} has no shared storage in")?;
                pairs.iter().enumerate().try_for_each(|(i, p)| write!(f, "{} {} and {}{}", if i > 0 { "," } else { "" }, p.a, p.b, if p.late.is_some() { " when its turn comes" } else { "" }))
            }
            Operation::Fail(text) => write!(f, "fail: {text}"),
            Operation::SaveFrame(n) => write!(f, "save frame {n}"),
            Operation::RestoreFrame(n) => write!(f, "restore frame {n}"),
            Operation::Rewrite { file, record, .. } => write!(f, "rewrite {file} {record}"),
            Operation::Receive { cd, into, segment, waits } => {
                let (what, how) = (if *segment { "segment" } else { "message" }, if *waits { "" } else { " if there is one" });
                write!(f, "receive {what} by {cd} into {into}{how}")
            }
            Operation::Send { cd, from, end, advance, before, replacing } => {
                write!(f, "send by {cd}")?;
                optional(f, "from", from)?;
                match end {
                    Ending::Nothing => {}
                    Ending::Segment => write!(f, ", end of segment")?,
                    Ending::Message => write!(f, ", end of message")?,
                    Ending::Group => write!(f, ", end of group")?,
                    Ending::Item(p) => write!(f, ", end by {p}")?,
                }
                advanced(f, advance.as_ref(), *before)?;
                write!(f, "{}", if *replacing { " replacing the line" } else { "" })
            }
            Operation::Purge { cd } => write!(f, "purge by {cd}"),
            Operation::SwitchPaths { cd, on, paths, key } => {
                let key = if let Operand::Item(p) = key { p.to_string() } else { "a literal".into() };
                let paths = format!("{paths:?}").to_lowercase();
                write!(f, "{} {paths} by {cd} with key {key}", if *on { "enable" } else { "disable" })
            }
            Operation::MessageCount { cd } => write!(f, "count messages by {cd}"),
            Operation::DisplayOnScreen(all) => {
                write!(f, "display on the screen")?;
                all.iter().try_for_each(|s| write!(f, " {}", ShowingOf(s)))
            }
            Operation::AcceptOnScreen(form) => {
                write!(f, "accept on the screen {}", ShowingOf(&form.fields))?;
                optional(f, "status", &form.status)?;
                optional(f, "cursor", &form.cursor)
            }
            Operation::Outside(o) => write!(f, "{o}"),
            Operation::Markup(m) => write!(f, "{m}"),
            Operation::CallForScreen(ScreenCall::Keys { function, group }) => write!(f, "switch keys by {function} and {group}"),
            Operation::CallForScreen(ScreenCall::Window(w)) => {
                write!(f, "window")?;
                optional(f, "line", &w.line)?;
                optional(f, "column", &w.column)?;
                optional(f, "size", &w.columns)?;
                optional(f, "lines", &w.lines)?;
                if w.erases {
                    write!(f, " erase")?;
                }
                if w.is_reversed {
                    write!(f, " reversed")?;
                }
                optional(f, "foreground", &w.foreground)?;
                optional(f, "background", &w.background)?;
                optional(f, "color", &w.colour)?;
                match w.is_bright {
                    Some(true) => write!(f, " highlight")?,
                    Some(false) => write!(f, " lowlight")?,
                    None => {}
                }
                optional(f, "pop-up", &w.area)
            }
            Operation::CallForScreen(ScreenCall::CloseWindow { area, .. }) => write!(f, "close window {area}"),
            Operation::Sql(s) => {
                write!(f, "sql {}", cobaltite_rules::password::in_statement(&s.text))?;
                s.into.iter().try_for_each(|h| write!(f, ", sets {}", h.name))
            }
            Operation::Cancel { programs } => {
                write!(f, "cancel ")?;
                list(f, programs)
            }
        }
    }
}

fn advanced(f: &mut Formatter, advance: Option<&Advance>, before: bool) -> Result {
    let when = if before { "before" } else { "after" };
    match advance {
        None => Ok(()),
        Some(Advance::Page) => write!(f, " {when} a page"),
        Some(Advance::Lines(n)) => write!(f, " {when} {n} lines"),
    }
}

fn optional<T: Display>(f: &mut Formatter, word: &str, x: &Option<T>) -> Result {
    x.iter().try_for_each(|x| write!(f, " {word} {x}"))
}

/// For the display of what is on the screen, whose types are not of this crate.
struct ShowingOf<'a>(&'a Showing);
struct PieceOf<'a>(&'a Piece);

impl Display for ShowingOf<'_> {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match &self.0.at {
            Corner::First => write!(f, "at the start")?,
            Corner::Behind => write!(f, "behind it")?,
            Corner::Cursor => write!(f, "at the cursor")?,
            Corner::Packed(p) => write!(f, "at {p}")?,
            Corner::Numbers(line, column) => write!(f, "at {line}, {column}")?,
        }
        write!(f, " [")?;
        for (i, p) in self.0.pieces.iter().enumerate() {
            write!(f, "{}{}", if i > 0 { "; " } else { "" }, PieceOf(p))?;
        }
        write!(f, "]")
    }
}

impl Display for PieceOf<'_> {
    fn fmt(&self, f: &mut Formatter) -> Result {
        let step = |f: &mut Formatter, name: &str, s: &Option<Step>| match s {
            None => Ok(()),
            Some(Step::To(n)) => write!(f, "{name} {n} "),
            Some(Step::By(n)) => write!(f, "{name} plus {n} "),
        };
        match &self.0.spot {
            Spot::Offset(0) => {}
            Spot::Offset(n) => write!(f, "{n} on ")?,
            Spot::Grid { line, column } => {
                step(f, "line", line)?;
                step(f, "column", column)?;
            }
        }
        match &self.0.what {
            What::Nothing => write!(f, "nothing")?,
            What::Text { from, size } => {
                write!(f, "{from}")?;
                optional(f, "size", size)?;
            }
            What::ClearToEnd => write!(f, "clear to the end")?,
            What::ClearToEndOfLine => write!(f, "clear to the end of the line")?,
            What::ClearAll => write!(f, "clear all")?,
            What::Field(i) => {
                write!(f, "field {}", i.place)?;
                i.to.iter().try_for_each(|p| write!(f, " to {p}"))?;
            }
        }
        optional(f, "foreground", &self.0.colours.foreground)?;
        optional(f, "background", &self.0.colours.background)?;
        let flags = [
            (self.0.colours.is_bright == Some(true), "bright"),
            (self.0.colours.is_bright == Some(false), "dark"),
            (self.0.colours.blinks, "blinking"),
            (self.0.colours.is_reverse, "reverse"),
            (self.0.colours.is_underlined, "underlined"),
            (self.0.blank == Some(Blank::Screen), "blank screen"),
            (self.0.blank == Some(Blank::Line), "blank line"),
            (self.0.erase == Some(Erase::Screen), "erase screen"),
            (self.0.erase == Some(Erase::Line), "erase line"),
            (self.0.has_bell, "bell"),
        ];
        flags.iter().filter(|x| x.0).try_for_each(|x| write!(f, " {}", x.1))?;
        self.0.control.iter().try_for_each(|c| write!(f, " control {c}"))
    }
}

impl Display for Phrase {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}", format!("{:?}", self.search).to_lowercase())?;
        self.pattern.iter().try_for_each(|p| write!(f, " {p}"))?;
        write!(f, "{}", self.region)
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut Formatter) -> Result {
        optional(f, "before", &self.before)?;
        optional(f, "after", &self.after)
    }
}

impl Display for Store {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}{}", self.to, if self.rounded { " rounded" } else { "" })?;
        match &self.with {
            Some(e) => write!(f, " = {e}"),
            None => Ok(()),
        }
    }
}

impl Display for End {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            End::Jump(b) => write!(f, "go to {b}"),
            End::Branch { condition, yes, no } => write!(f, "if {condition} go to {yes}, else {no}"),
            End::Altered { paragraph, otherwise } => write!(f, "go to where #{paragraph} is altered to, or {otherwise}"),
            End::Switch { on, targets, otherwise } => {
                write!(f, "switch {on} to ")?;
                list(f, targets)?;
                write!(f, "; else {otherwise}")
            }
            End::Perform { first, last, then, again } => write!(f, "perform {first} to the end of #{last}, then {then}{}", if *again { ", within itself" } else { "" }),
            End::Debug { first, last, then, subscripts } => {
                subscripts.iter().try_for_each(|(p, n)| write!(f, "{p} = {n}, "))?;
                write!(f, "debug {first} to the end of #{last}, then {then}")
            }
            End::Return { procedure, next } => write!(f, "return from #{procedure}, or go to {next}"),
            End::Declare { file, then, otherwise } => {
                write!(f, "perform a declarative of {file}, then {then}; or go to {otherwise}")
            }
            End::XmlEvent(p) => write!(f, "perform {} to the end of #{} for an event, then {}; or go to {}", p.first, p.last, p.ask, p.done),
            End::StopSort { file, implied: false, next } => write!(f, "go to {next}, unless the sorting of {file} is stopped"),
            End::StopSort { file, implied: true, next } => write!(f, "go to {next}, unless the sorting of {file} was stopped there"),
            End::Call { program, arguments, returning, convention, then, otherwise, letters: _ } => {
                write!(f, "call {program} (")?;
                for (i, a) in arguments.iter().enumerate() {
                    write!(f, "{}", if i == 0 { "" } else { ", " })?;
                    match a.passing {
                        Passing::Reference => write!(f, "{}", a.place)?,
                        Passing::Value(_) => write!(f, "value {}", a.place)?,
                        Passing::Omitted => write!(f, "omitted")?,
                    }
                }
                write!(f, ")")?;
                match returning {
                    Some(Returning::Item(p)) => write!(f, " returning {p}")?,
                    Some(Returning::Nothing) => write!(f, " returning nothing")?,
                    None => {}
                }
                if convention.returning_is_first {
                    write!(f, " by convention 1024")?;
                }
                write!(f, ", then {then}")?;
                optional(f, "or", otherwise)
            }
            End::Chain { program, arguments, otherwise } => {
                write!(f, "chain {program}")?;
                if !arguments.is_empty() {
                    write!(f, " using ")?;
                    for (i, a) in arguments.iter().enumerate() {
                        write!(f, "{}{}", if i == 0 { "" } else { ", " }, a.place)?;
                    }
                }
                optional(f, "or", otherwise)
            }
            End::Activate { function, arguments, result, then } => {
                write!(f, "activate {function} (")?;
                for (i, a) in arguments.iter().enumerate() {
                    write!(f, "{}{}{}", if i == 0 { "" } else { ", " }, if a.is_copy { "a copy, " } else { "" }, a.place)?;
                }
                write!(f, ") giving {result}, then {then}")
            }
            End::Cics { command, then } => write!(f, "cics {}, then {then}", command.text),
            End::Dli { command, then } => write!(f, "dli {}, then {then}", command.text),
            End::Invoke(i) => {
                match &i.target {
                    crate::Invoked::Object(p) => write!(f, "invoke {p}")?,
                    crate::Invoked::Class(c) => write!(f, "invoke class {c}")?,
                    crate::Invoked::Super => write!(f, "invoke super")?,
                    crate::Invoked::Data => write!(f, "invoke data")?,
                }
                match &i.method {
                    Some(m) => write!(f, " {m}")?,
                    None => write!(f, " new")?,
                }
                write!(f, " (")?;
                for (n, a) in i.arguments.iter().enumerate() {
                    write!(f, "{}{} as {}", if n == 0 { "" } else { ", " }, a.place, a.java)?;
                }
                write!(f, ")")?;
                if let Returning::Item(p) = &i.returning {
                    write!(f, " returning {p}")?;
                }
                write!(f, ", then {}", i.then)?;
                optional(f, "or", &i.otherwise)
            }
            End::Leave { or, given } => {
                write!(f, "leave")?;
                if let Some(p) = given {
                    write!(f, " giving {p}")?;
                }
                optional(f, "or go to", or)
            }
            End::Stop { given: None } => write!(f, "stop"),
            End::Stop { given: Some(p) } => write!(f, "stop giving {p}"),
        }
    }
}

impl<T: Display> Display for Given<T> {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Given::One(x) => write!(f, "{x}"),
            Given::Every(e) => {
                write!(f, "every {}", e.place)?;
                e.tables.iter().try_for_each(|t| write!(f, " + {}*{}", t.count, t.stride))
            }
        }
    }
}

impl Display for TextCall {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{:?}(", self.function)?;
        list(f, &self.arguments)?;
        list(f, &self.numbers)?;
        write!(f, ")")?;
        self.part.iter().try_for_each(|p| write!(f, "{p}"))
    }
}

impl Display for NumberCall {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{:?}[{}.{}](", self.function, self.form.integer, self.form.decimals)?;
        self.text.iter().try_for_each(|a| write!(f, "{a}"))?;
        list(f, &self.numbers)?;
        list(f, &self.texts)?;
        write!(f, ")")
    }
}

impl Display for Part {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "({}:", self.start)?;
        self.length.iter().try_for_each(|l| write!(f, "{l}"))?;
        write!(f, ")")
    }
}

impl Display for Operand {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Operand::Item(p) => write!(f, "{p}"),
            Operand::Function(x) => write!(f, "{x}"),
            Operand::Text(t) => write!(f, "{:?}", String::from_utf8_lossy(t)),
            Operand::Number(n, _) => write!(f, "{}", number(*n)),
            Operand::National(t) => write!(f, "n{:?}", national(t)),
            Operand::Figurative(Figurative::AllNational(t)) => write!(f, "all n{:?}", national(t)),
            Operand::Figurative(Figurative::All(t)) => write!(f, "all {:?}", String::from_utf8_lossy(t)),
            Operand::Figurative(x) => write!(f, "{}", format!("{x:?}").to_lowercase()),
        }
    }
}

fn national(text: &[u8]) -> String {
    let units: Vec<u16> = text.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&units)
}

fn number(n: Decimal) -> String {
    match n.scale {
        0 => n.value.to_string(),
        s => format!("{}e{}", n.value, -s),
    }
}

/// With the address and the length, and `#` if it is a number. `p0:` is for
/// those in the first parameter, `b0:` in the first of [`Program::based`], `x0:` in the first EXTERNAL record, and `o1:`
/// in the program around this one.
impl Display for Place {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}", self.name)?;
        if !self.subscripts.is_empty() {
            write!(f, "(")?;
            for (i, s) in self.subscripts.iter().enumerate() {
                write!(f, "{}{}", if i == 0 { "" } else { ", " }, s.value)?;
            }
            write!(f, ")")?;
        }
        self.part.iter().try_for_each(|p| write!(f, "{p}"))?;
        write!(f, "{}", if matches!(&*self.kind, Kind::Number(_) | Kind::Floating(_)) { "#" } else { "@" })?;
        match self.area {
            Area::Own => {}
            Area::Parameter(n) => write!(f, "p{n}:")?,
            Area::External(n) => write!(f, "x{n}:")?,
            Area::Outer(up) => write!(f, "o{up}:")?,
            Area::OuterParameter(up, n) => write!(f, "o{up}p{n}:")?,
            Area::Based(n) => write!(f, "b{n}:")?,
            Area::OuterBased(up, n) => write!(f, "o{up}b{n}:")?,
            Area::Address(a) => write!(f, "@{a:x}:")?,
        }
        write!(f, "{}+{}", self.address, self.size)?;
        self.cut.iter().try_for_each(|c| left_out(f, c))?;
        let Some(s) = &self.slides else { return Ok(()) };
        write!(f, ", before it")?;
        s.before.iter().try_for_each(|c| left_out(f, c))?;
        for (i, stride) in s.strides.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
            write!(f, ", each of {}", i + 1)?;
            stride.iter().try_for_each(|c| left_out(f, c))?;
        }
        write!(f, ", in it")?;
        s.size.iter().try_for_each(|c| left_out(f, c))
    }
}

fn left_out(f: &mut Formatter, c: &Cut) -> Result {
    write!(f, "-({} - {})*{}", c.max, c.count, c.stride)?;
    if c.within.is_empty() {
        return Ok(());
    }
    write!(f, "-{}*(0", c.count)?;
    c.within.iter().try_for_each(|c| left_out(f, c))?;
    write!(f, ")")
}

impl Display for Address {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Address::Null => write!(f, "null"),
            Address::In(p) => write!(f, "{p}"),
            Address::Of(p) => write!(f, "address of {p}"),
            Address::Program(name) => write!(f, "program {name}"),
            Address::Outermost(name) => write!(f, "outermost program {name}"),
        }
    }
}

impl Display for Expression {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Expression::Number(n) => write!(f, "{}", number(*n)),
            Expression::Float(n) => write!(f, "{}E0", number(*n)),
            Expression::Item(p) => write!(f, "{p}"),
            Expression::Value(_) => write!(f, "value"),
            Expression::Function(x) => write!(f, "{x}"),
            Expression::Negate(e) => write!(f, "-{e}"),
            Expression::Binary { operator, left, right, form } => {
                let o = match operator {
                    Operator::Add => '+',
                    Operator::Subtract => '-',
                    Operator::Multiply => '*',
                    Operator::Divide => '/',
                    Operator::Power => '^',
                };
                write!(f, "({left} {o}[{}.{}] {right})", form.integer, form.decimals)
            }
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut Formatter) -> Result {
        match self {
            Condition::Observed { inner, .. } => write!(f, "{inner}"),
            Condition::Always(b) => write!(f, "{b}"),
            Condition::Not(c) => write!(f, "not {c}"),
            Condition::And(a, b) => write!(f, "({a} and {b})"),
            Condition::Or(a, b) => write!(f, "({a} or {b})"),
            Condition::Numbers(a, r, b) => write!(f, "{a} {r} {b}"),
            Condition::Texts(a, r, b) => write!(f, "text {a} {r} {b}"),
            Condition::MixedTexts(a, r, b, m) => write!(f, "mixed{} text {a} {r} {b}", if m.defined { "" } else { " undefined" }),
            Condition::MayBeBetween { low: (subject, low, _), high: None } => write!(f, "text {subject} may be from {low}"),
            Condition::MayBeBetween { low: (subject, low, _), high: Some((_, high, _)) } => write!(f, "text {subject} may be from {low} to {high}"),
            Condition::Addresses(a, r, b) => write!(f, "{a} {r} {b}"),
            Condition::Same(a, Some(b)) => write!(f, "{a} same as {b}"),
            Condition::Same(a, None) => write!(f, "{a} null"),
            Condition::Class(p, c) => write!(f, "{p} is {c:?}"),
            Condition::Characters(p, all) => write!(f, "{p} has only {}", all.escape_ascii()),
            Condition::Switch(n, on) => write!(f, "switch {n} is {}", if *on { "on" } else { "off" }),
            Condition::Debugging => write!(f, "debugging"),
            Condition::Called => write!(f, "called"),
            Condition::Failed => write!(f, "failed"),
            Condition::Succeeded => write!(f, "succeeded"),
            Condition::AreaKept => write!(f, "record area kept"),
            Condition::Sql(outcome) => write!(f, "sql {outcome:?}"),
            Condition::Fail(text) => write!(f, "fail: {text}"),
            Condition::Like(a, b, how) => write!(f, "{a} like {b} {how:?}"),
            Condition::Omitted(n) => write!(f, "parameter {n} omitted"),
            Condition::InstanceOf { object, class, factory, only } => {
                match object {
                    Some(p) => write!(f, "{p}")?,
                    None => write!(f, "nil")?,
                }
                write!(f, " instance of {}{class}{}", if *factory { "factory of " } else { "" }, if *only { " only" } else { "" })
            }
        }
    }
}

impl Display for Relation {
    fn fmt(&self, f: &mut Formatter) -> Result {
        f.write_str(match self {
            Relation::Less => "<",
            Relation::LessOrEqual => "<=",
            Relation::Equal => "=",
            Relation::NotEqual => "<>",
            Relation::GreaterOrEqual => ">=",
            Relation::Greater => ">",
        })
    }
}
