//! The terminal, and RETRIEVE.

use cobaltite_runtime::cics::{CicsCommand, Command, Value};
use cobaltite_runtime::{Decimal, Kind};

use super::{has, option, raised, wrong, Control, Done, Executes, Maps, Store, Tasks};
use crate::cics::{Entered, Input};
use crate::executing::Problem;
use crate::{given, ItemName, Value as Given};

/// The commands of the terminal.
pub trait Terminal: Executes {
    fn sends(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        self.needs_terminal(c)?;
        if c.command == CicsCommand::SendPage {
            if let Some(done) = self.sends_last_page(c) {
                return done;
            }
        }
        if c.command != CicsCommand::SendMap && self.state().message.is_some() {
            // A logical message of maps has only SEND MAP ACCUM (APG 5.3, "BMS logical messages").
            if has(c, "ACCUM") {
                return wrong(format!("not supported: {} in a logical message of SEND MAP ACCUM: {}", c.command.name(), c.text));
            }
            return raised("INVREQ", 0);
        }
        if c.command == CicsCommand::SendMap {
            if let Some(mapset) = self.mapset_of(c)? {
                return self.sends_map(c, &mapset);
            }
            if has(c, "PAGING") {
                return wrong(format!("not supported: PAGING without the macros of the mapset in `cics.mapsets` of the description: {}", c.text));
            }
            if has(c, "ACCUM") {
                return wrong(format!("not supported: ACCUM without the macros of the mapset in `cics.mapsets` of the description: {}", c.text));
            }
        }
        let lines = match option(c, "FROM") {
            // Only the named fields of the symbolic map are sent, not its FILLER, and map_fields
            // checks exactly the bytes of those which it reads.
            Some(Value::Area(a)) if c.command == CicsCommand::SendMap => self.map_fields(a)?,
            _ => Vec::new(),
        };
        Ok(self.tells(c, &lines)?)
    }

    /// The next one of what comes from the terminal.
    fn input(&mut self, c: &Command<Self::Parts>) -> Result<Input, Problem> {
        let Some((d, taken)) = self.taken() else { return wrong("there is no description of the input") };
        let Some(all) = d.cics.as_ref().and_then(|c| c.inputs.as_ref()) else {
            return wrong(format!("there is no `cics.input` in the description of the input: {}", c.text));
        };
        let Some(input) = all.get(taken.inputs).cloned() else {
            return wrong(format!("the description of the input has {} inputs, but this needs another one: {}", all.len(), c.text));
        };
        taken.inputs += 1;
        Ok(input)
    }

    fn receives(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        self.needs_terminal(c)?;
        self.not_when_chained(c, "what it receives")?;
        let input = self.input(c)?;
        let (key, byte) = input.key;
        self.eib_text("EIBAID", &[byte])?;
        match input.cursor {
            Some(n) => self.eib_number("EIBCPOSN", n as i128),
            None if self.is_eib_used("EIBCPOSN") => {
                return wrong(format!("the program uses EIBCPOSN, so the input in line {} of its description needs `cursor`", input.line));
            }
            None => {}
        }
        // The data is there for the label as well.
        let label = self.key_label(key);
        self.state_mut().key = label;
        let line = input.line;
        if c.command == CicsCommand::ReceiveMap {
            if let Some(mapset) = self.mapset_of(c)? {
                return self.receives_map(c, &mapset, &input);
            }
            return match input.what {
                Entered::Nothing => raised("MAPFAIL", 0),
                Entered::Text(_) => wrong(format!("the input in line {line} of the description of the input has no `values` for a map: {}", c.text)),
                Entered::Fields(map, values) => {
                    let wanted = self.name_in(c, "MAP")?.unwrap_or_default();
                    if map.is_some_and(|m| !m.eq_ignore_ascii_case(&wanted)) {
                        return wrong(format!("the input in line {line} of the description of the input is for another map: {}", c.text));
                    }
                    if values.is_empty() { raised("MAPFAIL", 0) } else { Ok(self.puts_fields(c, &values)?) }
                }
            };
        }
        let data = match input.what {
            Entered::Nothing => Vec::new(),
            Entered::Text(t) => t,
            Entered::Fields(..) => {
                return wrong(format!("the input in line {line} of the description of the input is for a map: {}", c.text));
            }
        };
        match self.puts(c, &data, &["MAXLENGTH", "MAXFLENGTH", "LENGTH", "FLENGTH"])? {
            true if has(c, "NOTRUNCATE") => wrong(format!("not supported: NOTRUNCATE with more than there is room for: {}", c.text)),
            true => raised("LENGERR", 0),
            false => Ok(()),
        }
    }

    /// Puts the fields of a map into its record, and their lengths before them,
    /// as BMS does. All others have LOW-VALUES.
    fn puts_fields(&mut self, c: &Command<Self::Parts>, values: &[(ItemName, Given)]) -> Result<(), Problem> {
        let size = self.area_in(c, "INTO")?.expect("it was added");
        let record = self.part_of(c, "INTO", size)?;
        let is_in = |at: Self::At, length: usize| record <= at && at + length <= record + size;
        self.bytes_mut(record, size).fill(0);
        for (name, value) in values {
            let (at, length, kind) = self.item_named(name)?;
            if !is_in(at, length) {
                return wrong(format!("in the description of the input, {} is not in the record of the map: {}", name.text, c.text));
            }
            let encoding = self.source_encoding().map(str::to_string);
            given::give_in(&name.text, &kind, self.bytes_mut(at, length), value, encoding.as_deref())?;
            // NAMEL counts the bytes which the text has in the item: in UTF-16 for a national one, else in the
            // encoding of the source, which `give_in` has just taken the text in.
            let given_length = match value {
                Given::Text(t) if kind.is_national() => t.encode_utf16().count() * 2,
                Given::Text(t) => cobaltite_core::util::encode_with(t, encoding.as_deref()).map(|b| b.len()).map_err(|c| Problem::Text(format!("{c:?} has no code of its own")))?,
                _ => length,
            };
            // NAMEL is the length of NAMEI.
            let Some(field) = name.name.strip_suffix('I') else { continue };
            let of_length = ItemName { name: format!("{field}L"), ..name.clone() };
            if values.iter().any(|(n, _)| n.name == of_length.name && n.subscripts == name.subscripts) {
                continue;
            }
            let Ok((at, length, kind)) = self.item_named(&of_length) else { continue };
            if let (Kind::Number(n), true) = (&kind, is_in(at, length)) {
                n.put(self.bytes_mut(at, length), Decimal::new(given_length as i128, 0), false, false);
            }
        }
        Ok(())
    }

    /// In a task which START started, what it gave. Else what the description of
    /// the input has.
    fn retrieves(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let r = match self.retrieve_started(c)? {
            Some(r) => r,
            None => {
                let Some((d, taken)) = self.taken() else { return wrong("there is no description of the input") };
                let Some(all) = d.cics.as_ref().and_then(|c| c.retrieves.as_ref()) else {
                    return wrong(format!("there is no `cics.retrieve` in the description of the input, it can be []: {}", c.text));
                };
                let Some(r) = all.get(taken.retrieves).cloned() else { return raised("ENDDATA", 0) };
                taken.retrieves += 1;
                r
            }
        };
        let texts = [("RTRANSID", &r.transaction, 4), ("RTERMID", &r.terminal, 4), ("QUEUE", &r.queue, 8)];
        if texts.iter().any(|(name, text, _)| has(c, name) && text.is_none()) || (has(c, "INTO") && r.data.is_none()) {
            return raised("ENVDEFERR", 0);
        }
        for (name, text, size) in texts {
            let bytes = self.text_in_program(&format!("{name} of EXEC CICS RETRIEVE"), text.as_deref().unwrap_or_default())?;
            self.puts_text(c, name, &bytes, size)?;
        }
        match r.data.filter(|_| has(c, "INTO")) {
            Some(data) if self.puts(c, &data, &["LENGTH"])? => raised("LENGERR", 0),
            _ => Ok(()),
        }
    }
}

impl<E: Executes + ?Sized> Terminal for E {}
