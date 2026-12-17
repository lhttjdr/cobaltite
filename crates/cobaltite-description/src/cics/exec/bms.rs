//! SEND MAP with the macros of the mapset: the screen of the terminal, as BMS builds it.

use cobaltite_runtime::cics::{Command, Value};

use super::{has, option, raised, wrong, Done, Executes, Store};
use crate::cics::bms::{attribute_bits, bits, Map, Mapset, Screen, Symbolic};
use crate::cics::{Entered, Input};
use crate::{ItemName, Value as Given};

/// The flag bytes of RECEIVE MAP, which are no attribute bytes in the record of SEND MAP
/// (dfhp3c3).
const FLAGS: [u8; 4] = [0x00, 0x80, 0x02, 0x82];

/// The options of SEND MAP for the write control character: with one of them CTRL of the
/// map is not looked at (dfhp3c5).
const WCC: [&str; 8] = ["FREEKB", "ALARM", "FRSET", "PRINT", "L40", "L64", "L80", "HONEOM"];

pub trait Maps: Executes {
    /// The mapset of SEND MAP or RECEIVE MAP, if the description has mapsets. MAPSET is the
    /// name of MAP if it is not there (dfhp4_sendmap).
    fn mapset_of(&self, c: &Command<Self::Parts>) -> Done<Option<Mapset>> {
        let Some(all) = self.description().and_then(|d| d.cics.as_ref()).map(|c| &c.mapsets) else { return Ok(None) };
        if all.is_empty() {
            return Ok(None);
        }
        let name = match self.name_in(c, "MAPSET")? {
            Some(n) => n,
            None => self.name_in(c, "MAP")?.unwrap_or_default(),
        };
        match all.get(&name.to_uppercase()) {
            Some(m) => Ok(Some(m.clone())),
            None => wrong(format!("the description of the input has no mapset {name}: {}", c.text)),
        }
    }

    /// SEND MAP, which writes the map onto the screen and shows it.
    fn sends_map(&mut self, c: &Command<Self::Parts>, mapset: &Mapset) -> Done<()> {
        let wanted = self.name_in(c, "MAP")?.unwrap_or_default().to_uppercase();
        let Some(map) = mapset.maps.iter().find(|m| m.name == wanted) else {
            return wrong(format!("the mapset {} has no map {wanted}: {}", mapset.name, c.text));
        };
        if has(c, "PRINT") {
            return wrong(format!("not supported: PRINT, which copies the screen to a printer: {}", c.text));
        }
        if has(c, "ALTERNATE") {
            return wrong(format!("not supported: ALTERNATE, as the description gives only DEFSCREEN, as `screen`: {}", c.text));
        }
        let (lines, columns) = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.screen).unwrap_or((24, 80));
        let (is_map_only, is_data_only) = (has(c, "MAPONLY"), has(c, "DATAONLY"));
        // The symbolic map, which is the record of FROM.
        let record = match option(c, "FROM") {
            Some(Value::Area(a)) if !is_map_only => {
                let size = self.area_size(a)?;
                let (at, length) = self.area_at(a, size)?;
                let (_, needed) = map.symbolic();
                if length != needed {
                    return wrong(format!(
                        "the record of FROM has {length} bytes, but the symbolic map of {} in the mapset {} has {needed}: {}",
                        map.name, mapset.name, c.text
                    ));
                }
                Some(self.bytes(at, length).to_vec())
            }
            _ => None,
        };
        if record.is_some() && !is_data_only && !map.fields.iter().any(|f| f.name.is_some()) {
            // "the map has no fields", with FROM and without DATAONLY (dfhp4_sendmap)
            return raised("INVREQ", 0);
        }
        let (top, left) = placed(map, lines, columns, &c.text)?;
        let mut screen = match self.state_mut().screen.take() {
            // The screen keeps what was on it, unless ERASE (dfhp3c3).
            Some(s) if !has(c, "ERASE") && s.lines == lines && s.columns == columns => s,
            _ => Screen::new(lines, columns),
        };
        if has(c, "ERASEAUP") {
            screen.erase_unprotected();
        }
        let ctrl = if WCC.iter().any(|o| has(c, o)) { None } else { map.ctrl.or(Some(mapset.ctrl)) };
        if has(c, "FRSET") || ctrl.is_some_and(|c| c.frset) {
            screen.reset_modified();
        }
        let n = lines * columns;
        let mut cursor = None;
        let symbolic = map.symbolic().0;
        for (i, f) in map.fields.iter().enumerate() {
            for occurrence in 0..f.occurs {
                let at = ((top + f.at.0) * columns + left + f.at.1 + occurrence * (f.length + 1)) % n;
                let given = match (&record, f.name.is_some()) {
                    (Some(r), true) => {
                        let s = symbolic.iter().find(|s| s.field == i && s.occurrence == occurrence).expect("a named field is in the symbolic map");
                        Some((r[s.attribute_at], &r[s.data_at..s.data_at + f.length]))
                    }
                    _ => None,
                };
                let attribute = match given {
                    Some((a, _)) if !FLAGS.contains(&a) => match attribute_bits(a) {
                        Some(bits) => Some(bits),
                        None => {
                            let name = f.name.as_deref().unwrap_or_default();
                            return wrong(format!("{name}A has X'{a:02X}', which is not an attribute byte of a 3270: {}", c.text));
                        }
                    },
                    _ if is_data_only => None,
                    _ => Some(f.attribute),
                };
                if let Some(a) = attribute {
                    screen.attributes[at] = Some(a);
                    screen.data[at] = 0;
                }
                // The data of the program if its first byte is not null, else that of the map
                // (dfhp3c3).
                let data: Option<Vec<u8>> = match given {
                    Some((_, d)) if d.first().is_some_and(|&b| b != 0) => Some(d.to_vec()),
                    _ if is_data_only => None,
                    _ => {
                        let mut d = f.initial.clone();
                        d.resize(f.length, 0);
                        Some(d)
                    }
                };
                for (k, b) in data.into_iter().flatten().enumerate() {
                    let p = (at + 1 + k) % n;
                    screen.data[p] = b;
                    screen.attributes[p] = None;
                }
                if f.is_cursor && occurrence == 0 {
                    cursor = Some((at + 1) % n);
                }
            }
        }
        screen.cursor = match option(c, "CURSOR") {
            Some(Value::None) => {
                // The first field whose length is -1 (dfhp326).
                let first = record.as_ref().and_then(|r| {
                    symbolic.iter().find(|s| r[s.length_at..s.length_at + 2] == [0xFF, 0xFF]).map(|s| {
                        let f = &map.fields[s.field];
                        ((top + f.at.0) * columns + left + f.at.1 + s.occurrence * (f.length + 1) + 1) % n
                    })
                });
                first.or(cursor).unwrap_or(0)
            }
            Some(_) => {
                let at = self.count(c, "CURSOR")?.unwrap_or_default();
                if !(0..n as i128).contains(&at) {
                    return wrong(format!("CURSOR({at}) is not on the screen of {lines} lines and {columns} columns: {}", c.text));
                }
                at as usize
            }
            None => cursor.unwrap_or(0),
        };
        let mut shown = screen.shown();
        shown.push(format!("cursor {:02},{:02}", screen.cursor / columns + 1, screen.cursor % columns + 1));
        self.state_mut().screen = Some(screen);
        Ok(self.tells(c, &shown)?)
    }

    /// RECEIVE MAP with the macros of the mapset: the fields which the input has, and those
    /// whose modified data tag is on, into the symbolic map.
    fn receives_map(&mut self, c: &Command<Self::Parts>, mapset: &Mapset, input: &Input) -> Done<()> {
        let line = input.line;
        let wanted = self.name_in(c, "MAP")?.unwrap_or_default().to_uppercase();
        let Some(map) = mapset.maps.iter().find(|m| m.name == wanted) else {
            return wrong(format!("the mapset {} has no map {wanted}: {}", mapset.name, c.text));
        };
        let values: &[(ItemName, Given)] = match &input.what {
            Entered::Nothing => &[],
            Entered::Text(_) => return wrong(format!("the input in line {line} of the description of the input has no `values` for a map: {}", c.text)),
            Entered::Fields(m, values) => {
                if m.as_ref().is_some_and(|m| !m.eq_ignore_ascii_case(&wanted)) {
                    return wrong(format!("the input in line {line} of the description of the input is for another map: {}", c.text));
                }
                values
            }
        };
        // CLEAR and the PA keys send only the AID (dfhp31g), which is MAPFAIL (dfhp31o).
        if input.key.0 == "CLEAR" || input.key.0.starts_with("PA") {
            return raised("MAPFAIL", 0);
        }
        let (lines, columns) = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.screen).unwrap_or((24, 80));
        let (top, left) = placed(map, lines, columns, &c.text)?;
        let n = lines * columns;
        let (symbolic, needed) = map.symbolic();
        let size = self.area_in(c, "INTO")?.expect("it was added");
        if size != needed {
            return wrong(format!("the record of INTO has {size} bytes, but the symbolic map of {} in the mapset {} has {needed}: {}", map.name, mapset.name, c.text));
        }
        let place = |s: &Symbolic| {
            let f = &map.fields[s.field];
            ((top + f.at.0) * columns + left + f.at.1 + s.occurrence * (f.length + 1)) % n
        };
        let mut screen = self.state_mut().screen.take().filter(|s| s.lines == lines && s.columns == columns);
        let mut got: Vec<Option<Vec<u8>>> = vec![None; symbolic.len()];
        let mut flags = vec![0u8; symbolic.len()];
        for (name, value) in values {
            let wrong_name = || wrong(format!("in the input in line {line} of the description of the input, {} is not the data of a field of the map {}, such as NAMEI: {}", name.text, map.name, c.text));
            let Some(field) = name.name.strip_suffix('I') else { return wrong_name() };
            let occurrence = match name.subscripts.as_slice() {
                [] => 0,
                [k] if *k >= 1 => *k as usize - 1,
                _ => return wrong_name(),
            };
            let Some(i) = symbolic.iter().position(|s| map.fields[s.field].name.as_deref() == Some(field) && s.occurrence == occurrence) else { return wrong_name() };
            let f = &map.fields[symbolic[i].field];
            let at = place(&symbolic[i]);
            let attribute = screen.as_ref().and_then(|s| s.attributes[at]).unwrap_or(f.attribute);
            if attribute & bits::PROTECTED != 0 {
                return wrong(format!("in the input in line {line} of the description of the input, {} is protected, so nothing can be typed into it: {}", name.text, c.text));
            }
            let data = match value {
                Given::Text(t) => t.as_bytes().to_vec(),
                Given::Bytes(b) => b.clone(),
                Given::Number(_) => return wrong(format!("in the input in line {line} of the description of the input, {} is a number, but what is typed is a text: {}", name.text, c.text)),
            };
            if data.len() > f.length {
                return wrong(format!("in the input in line {line} of the description of the input, {} has {} characters, but the field has {}: {}", name.text, data.len(), f.length, c.text));
            }
            if data.is_empty() {
                // The field was erased: DFHBMEOF (dfhp31j).
                flags[i] |= 0x80;
            }
            if let Some(s) = screen.as_mut() {
                for k in 0..f.length {
                    s.data[(at + 1 + k) % n] = data.get(k).copied().unwrap_or(0);
                }
                if let Some(a) = s.attributes[at].as_mut() {
                    *a |= bits::MODIFIED;
                }
            }
            got[i] = Some(data);
        }
        // The fields whose modified data tag is on come as well, without their nulls (dfhp31g).
        if let Some(s) = &screen {
            for (i, sym) in symbolic.iter().enumerate() {
                if got[i].is_some() {
                    continue;
                }
                let at = place(sym);
                if s.attributes[at].is_some_and(|a| a & bits::MODIFIED != 0) {
                    let length = map.fields[sym.field].length;
                    got[i] = Some((0..length).map(|k| s.data[(at + 1 + k) % n]).filter(|&b| b != 0).collect());
                }
            }
        }
        // CURSLOC=YES: the field with the cursor has DFHBMCUR, and comes even if nothing was
        // typed into it (dfhp47g).
        if let (true, Some(cursor)) = (map.cursloc, input.cursor) {
            if let Some(i) = symbolic.iter().position(|s| {
                let at = place(s);
                (1..=map.fields[s.field].length).any(|k| (at + k) % n == cursor as usize)
            }) {
                flags[i] |= 0x02;
                got[i].get_or_insert_with(Vec::new);
            }
        }
        if let Some(s) = screen {
            self.state_mut().screen = Some(s);
        }
        if got.iter().all(Option::is_none) {
            // The record is not cleared then (dfhp31o).
            return raised("MAPFAIL", 0);
        }
        let record = self.part_of(c, "INTO", size)?;
        let bytes = self.bytes_mut(record, size);
        bytes.fill(0);
        for (i, data) in got.iter().enumerate() {
            let Some(data) = data else { continue };
            let s = &symbolic[i];
            let f = &map.fields[s.field];
            bytes[s.length_at..s.length_at + 2].copy_from_slice(&(data.len() as i16).to_be_bytes());
            bytes[s.attribute_at] = flags[i];
            if data.is_empty() {
                continue;
            }
            // JUSTIFY: to the left with blanks, or to the right with zeros (dfhp473).
            let field = &mut bytes[s.data_at..s.data_at + f.length];
            field.fill(if f.is_zero { b'0' } else { b' ' });
            let start = if f.is_right { f.length - data.len() } else { 0 };
            field[start..start + data.len()].copy_from_slice(data);
        }
        Ok(())
    }
}

impl<E: Executes + ?Sized> Maps for E {}

/// Where a map goes on the screen: its first line and column, from 0.
fn placed(map: &Map, lines: usize, columns: usize, text: &str) -> Done<(usize, usize)> {
    let (map_lines, map_columns) = map.size.unwrap_or((0, 0));
    let top = if map.is_bottom { lines.saturating_sub(map_lines) } else { map.line - 1 };
    if map.column - 1 + map_columns > columns {
        // "the map is too wide for the terminal" (dfhp4_sendmap)
        return raised("INVMPSZ", 0);
    }
    if top + map_lines > lines {
        return wrong(format!("not supported: the map {} goes below the screen of {lines} lines, which no page says what BMS does with without ACCUM: {text}", map.name));
    }
    let left = if map.is_right { columns - (map.column - 1) - map_columns } else { map.column - 1 };
    Ok((top, left))
}
