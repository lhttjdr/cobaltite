//! Indexed and relative files. `KeyedFile.at` tells by a key, or by a number,
//! which record is meant.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Access, Area, Expression, FileId, Keyed, Operation, Reading, Start};
use cobaltite_runtime::files::Organization;
use cobaltite_semantics::ItemId;

use crate::areas::assigned;
use crate::numbers::{power, Num, Type, PRIMARY};
use crate::places::number_of;
use crate::statements::Reach;
use crate::syntax::{body, error, unsupported, Result};
use crate::Translator;

impl<'a> Translator<'a> {
    /// The items which have the values of keys by which a file is read, with
    /// the address of their record.
    pub fn find_keys(&mut self, used: &HashSet<ItemId>) -> Vec<(ItemId, usize)> {
        let (mut out, mut keys, mut errors) = (Vec::new(), HashMap::new(), Vec::new());
        for (id, l) in self.programs_below() {
            for (o, _) in l.blocks.iter().flat_map(|b| &b.operations) {
                let (file, key, length) = match o {
                    &Operation::Read { file, by: Reading::Key(key), .. } => (file, key, None),
                    &Operation::Start { file, key, length, .. } => (file, key, Some(length)),
                    &Operation::Delete { file, .. } => (file, 0, None),
                    _ => continue,
                };
                let (owner, file) = self.home_of(id, file);
                if owner != self.id || (matches!(o, Operation::Delete { .. }) && !self.is_direct(file)) {
                    continue;
                }
                let description = &self.ir.files[file];
                let Some(described) = description.keyed.as_ref().and_then(|k| k.keys.get(key)) else { continue };
                let length = length.unwrap_or(described.length());
                // The value of a split key is made of its parts in the record.
                let item = match described.more.is_empty() {
                    true => self.item_at(file, described.place.start, length, used),
                    false => self.longest_record(file),
                };
                match item {
                    Some(item) => {
                        keys.insert((self.id, file, key, length), item);
                        out.push((item, description.record.address));
                    }
                    None => {
                        let text = format!("not supported in Java: the key of {}, which no item has", description.name);
                        errors.extend(error::<()>(&self.program.files[file].name_node, text).err());
                    }
                }
            }
        }
        self.fields.keys.extend(keys);
        errors.into_iter().for_each(|e| self.fail(e));
        out
    }

    /// The program which has a file, and which one it is there.
    pub fn home_of(&self, program: usize, file: FileId) -> (usize, FileId) {
        match self.world.all[program].1.files[file].outer {
            Some((up, there)) => (self.world.owner(program, Area::Outer(up)), there),
            None => (program, file),
        }
    }

    /// An item in the records of a file, if possible one which is used anyway.
    fn item_at(&self, file: FileId, start: usize, length: usize, used: &HashSet<ItemId>) -> Option<ItemId> {
        let items = &self.program.items;
        let is_it = |&i: &ItemId| {
            let chain = self.fields.chain(self.program, i);
            self.program.files[file].records.contains(&chain[0])
                && items[i].name.is_some()
                && items[i].renames.is_none()
                && items[i].layout.is_some_and(|l| (l.offset as usize, l.size as usize) == (start, length))
                && chain.iter().all(|&g| items[g].occurs.is_none())
        };
        let all: Vec<ItemId> = (0..items.len()).filter(is_it).collect();
        all.iter().find(|i| used.contains(i)).or(all.first()).copied()
    }

    /// The longest record of a file, which has all of its keys.
    fn longest_record(&self, file: FileId) -> Option<ItemId> {
        let size = |r: &ItemId| self.program.items[*r].layout.map_or(0, |l| l.size);
        self.program.files[file].records.iter().copied().max_by_key(size)
    }

    fn keyed(&self, file: FileId) -> Option<&'a Keyed> {
        self.ir.files[file].keyed.as_ref()
    }

    /// Whether the program tells which record it wants.
    fn is_direct(&self, file: FileId) -> bool {
        self.keyed(file).is_some_and(|k| k.access != Access::Sequential)
    }

    /// The method which makes a file, and the calls after it.
    pub fn keyed_file(&self, file: FileId, k: &Keyed) -> (&'static str, String) {
        let mut more = String::new();
        for (i, key) in k.keys.iter().enumerate() {
            let method = if key.duplicates { "keyWithDuplicates" } else { "key" };
            let (start, length) = (key.place.start + 1, key.place.len());
            more += &format!(".{method}(\"{}\", {start}, {length})", self.key_name(file, i));
            more.extend(key.more.iter().map(|p| format!(".also({}, {})", p.start + 1, p.len())));
            if let Some(character) = key.sparse {
                more += &format!(".suppressing({character})");
            }
        }
        match self.ir.files[file].organization {
            Organization::Varying => more += ".varying()",
            Organization::Counted => more += ".counted()",
            Organization::Headed => more += ".headed()",
            _ => {}
        }
        if self.ir.rules.has_gnucobol_statuses {
            more += ".asGnuCobol()";
        }
        let is_micro_focus = matches!(self.ir.files[file].mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. });
        if is_micro_focus && !k.keys.is_empty() {
            more += &format!(".recordsKeys({}, {})", self.ir.files[file].smallest, k.asks_for_key_check);
            if !k.checks_keys {
                let how = match k.unchecked_as {
                    cobaltite_runtime::keyed::UncheckedKeys::AtUse => "AT_USE",
                    cobaltite_runtime::keyed::UncheckedKeys::AtOpen => "AT_OPEN",
                };
                more += &format!(".withoutKeyCheck(KeyedFile.Unchecked.{how})");
                if self.key_check_of_handler(file) == cobaltite_runtime::handler::KeyCheck::Wins {
                    more += ".unlessHandlerChecks()";
                }
            } else {
                // The configuration file which could set isam_open_key_check is for native programs, so it has its default, FALSE.
                use cobaltite_runtime::configuration::Edition;
                let is_level_10 = match k.edition {
                    Edition::Cobol32 => Some(false),
                    Edition::Level10 => Some(true),
                    Edition::Later | Edition::Underscored => None,
                };
                if let Some(is_level_10) = is_level_10 {
                    let text = cobaltite_runtime::keyed::unchecked_keys_of_cobol_32_text(&self.ir.files[file].name, is_level_10);
                    more += &format!(".refusesOtherKeys({}, {})", crate::encoded::quoted_text(&text), !is_level_10);
                }
            }
        } else if !k.keys.is_empty() {
            let (shortest, longest) = (self.ir.files[file].smallest, self.ir.files[file].record.size);
            if shortest < longest && self.ir.files[file].organization != Organization::Fixed {
                more += &format!(".shortest({shortest})");
            }
        }
        if self.ir.rules.keeps_rest_of_area() {
            more += ".keepsRest()";
        }
        if self.is_direct(file) {
            more += ".direct()";
        }
        if let Some(n) = k.number.as_ref().and_then(number_of).filter(|n| n.digits < 8) {
            more += &format!(".numbersUpTo({})", power(n.digits) - 1);
        }
        (if k.keys.is_empty() { "relative" } else { "indexed" }, more)
    }

    /// The points of a file with keys, not an EXTERNAL one, which its statements can reach.
    pub fn points_of_keys(&self, file: FileId) -> Vec<&'static str> {
        let (f, is_gnucobol) = (&self.ir.files[file], self.ir.rules.has_gnucobol_statuses);
        let Some(k) = &f.keyed else { return Vec::new() };
        // Others can have the records of this one too: those of a relative file always, of an indexed one in Micro Focus, IBM and ISO 1985.
        let is_together = cobaltite_ir::shape(f, self.ir).one_writer.is_some_and(|w| w.has_one_store);
        let is_others = k.keys.is_empty() || is_together || matches!(f.mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. });
        let mut codes = Vec::new();
        if !self.is_direct(file) && is_others {
            codes.push(if is_gnucobol { "UFI030" } else { "UFI028" });
        }
        // [MF] What READ NEXT does after READ PREVIOUS was at the start of the file (HRLHLHPDFB03).
        if !is_gnucobol && self.reads_backwards(file) {
            codes.push("UFI038");
        }
        // An indexed file with the record of its keys, which the program describes in another way (design/indexed-file-format.md).
        if is_gnucobol {
            codes.push("UFI047");
        } else if matches!(f.mapping, cobaltite_runtime::files::Mapping::MicroFocus { .. }) && !k.keys.is_empty() {
            codes.push("UFI045");
            if !k.checks_keys {
                codes.push("URR055");
            } else if k.edition == cobaltite_runtime::configuration::Edition::Cobol32 {
                codes.push("URR054");
            }
        }
        codes
    }

    /// Whether some program has a READ PREVIOUS of the file, which is not EXTERNAL.
    fn reads_backwards(&self, file: FileId) -> bool {
        (0..self.world.all.len()).any(|id| {
            self.world.all[id].1.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| match *o {
                Operation::Read { file: read, by: Reading::Previous, .. } => self.home_of(id, read) == (self.id, file),
                _ => false,
            })
        })
    }

    /// The name of the item which is a key.
    fn key_name(&self, file: FileId, key: usize) -> String {
        let keyed = self.keyed(file).expect("has keys");
        if let Some(name) = &keyed.split_names[key] {
            return name.clone();
        }
        let place = &keyed.keys[key].place;
        let item = self.item_at(file, place.start, place.len(), &HashSet::new());
        item.and_then(|i| self.program.items[i].name.clone()).unwrap_or_else(|| format!("KEY {key}"))
    }

    /// [MF] `unnamed().` before the key of a READ or START without KEY: with NOKEYCHECK that is another case.
    pub fn unnamed_key(&self, file: FileId, is_named: bool) -> &'static str {
        if is_named || self.keyed(file).is_none_or(|k| k.checks_keys) { "" } else { "unnamed()." }
    }

    /// `at(...).`, which says which record is meant. `length` is for the first
    /// part of a key.
    pub fn at_key(&mut self, file: FileId, key: usize, length: Option<usize>) -> Result<String> {
        let keyed = self.keyed(file).expect("has keys");
        let Some(k) = keyed.keys.get(key) else { return self.at_number(file) };
        let (owner, there) = self.home_of(self.id, file);
        let length = length.unwrap_or(k.length());
        let item = self.fields.keys[&(owner, there, key, length)];
        let mut value = self.bytes_of(&self.place_of_item(item))?.full;
        if !k.more.is_empty() {
            let parts: Vec<String> = k.parts().map(|p| format!("{}, {}", p.start + 1, p.len())).collect();
            value = format!("KeyedFile.joined({value}, {length}, {})", parts.join(", "));
        }
        Ok(if key == 0 { format!("at({value}).") } else { format!("at(\"{}\", {value}).", self.key_name(file, key)) })
    }

    /// The same with the RELATIVE KEY.
    fn at_number(&mut self, file: FileId) -> Result<String> {
        Ok(self.relative_key(file)?.map_or(String::new(), |code| format!("at({code}).")))
    }

    /// The value of the RELATIVE KEY, if the file has one.
    pub fn relative_key(&mut self, file: FileId) -> Result<Option<String>> {
        let Some(place) = self.keyed(file).and_then(|k| k.number.as_ref()) else { return Ok(None) };
        let n = self.number(&Expression::Item(place.clone()))?;
        Ok(Some(if n.kind == Type::Big { format!("{}.longValue()", n.primary()) } else { n.code }))
    }

    /// The statement which gives the RELATIVE KEY the number of a record which
    /// was read or written.
    pub fn number_after(&mut self, file: FileId, is_written: bool) -> Result<Option<String>> {
        let Some(place) = self.keyed(file).and_then(|k| k.number.as_ref()) else { return Ok(None) };
        let Some(n) = number_of(place) else { return Ok(None) };
        // Only GnuCOBOL goes on writing if there is no room for it.
        let is_any = is_written && self.ir.rules.has_gnucobol_statuses;
        let largest = if is_any { 100_000_000 } else { (power(n.digits) - 1).min(100_000_000) };
        let number = Num::new(format!("{}.number()", self.fields.files[file]), PRIMARY, Type::Long, largest, 0, false);
        let value = self.stored(number, place, false)?;
        let target = self.path(place)?;
        Ok(Some(assigned(&target, &value) + ";"))
    }

    /// WRITE and REWRITE; `call` is without the key, and the length.
    pub fn write_by_key(&mut self, s: &Rc<Tree>, o: &Operation, length: &str, call: &str, clear: Option<&[(usize, Vec<u8>)]>) -> Result<Reach> {
        let (file, handled) = match o {
            Operation::Write { file, handled, .. } | Operation::Rewrite { file, handled, .. } => (*file, *handled),
            _ => return unsupported(s),
        };
        let is_relative = self.keyed(file).is_some_and(|k| k.keys.is_empty());
        let at = if is_relative && self.is_direct(file) { self.at_number(file)? } else { String::new() } + length;
        let gives_number = matches!(o, Operation::Write { .. }) && !self.is_direct(file);
        let number = if gives_number { self.number_after(file, true)? } else { None };
        self.with_invalid_key(s, file, &at, call, handled, number, clear)
    }

    pub fn delete_or_start(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        match self.operations(s)[..] {
            [&Operation::Delete { file, handled }] => {
                let at = if self.is_direct(file) { self.at_key(file, 0, None)? } else { String::new() };
                self.with_invalid_key(s, file, &at, "delete()", handled, None, None)
            }
            [Operation::Start { file, key, length, size, relation, handled, is_named }] => {
                let (file, handled) = (*file, *handled);
                let sign = match relation {
                    Start::Less => "<",
                    Start::LessOrEqual => "<=",
                    Start::Equal => "=",
                    Start::GreaterOrEqual => ">=",
                    Start::Greater => ">",
                };
                let mut at = self.unnamed_key(file, *is_named).to_string() + &self.at_key(file, *key, Some(*length))?;
                if let Some(size) = size {
                    let n = self.number(size)?;
                    let n = if n.kind == Type::Big { format!("{}.longValue()", n.primary()) } else { n.code };
                    at += &format!("withSize({n}, {}).", self.decided_point("UFI065"));
                }
                self.with_invalid_key(s, file, &at, &format!("start(\"{sign}\")"), handled, None, None)
            }
            _ => unsupported(s),
        }
    }

    /// A statement with the phrases INVALID KEY and NOT INVALID KEY. `after`
    /// is done if there was no error. `clear` is what FDCLEAR puts into the record area right after the
    /// statement, unless the statement left the area as it is.
    fn with_invalid_key(
        &mut self,
        s: &Rc<Tree>,
        file: FileId,
        at: &str,
        call: &str,
        handled: bool,
        after: Option<String>,
        clear: Option<&[(usize, Vec<u8>)]>,
    ) -> Result<Reach> {
        let name = self.fields.files[file].clone();
        let cleared = |t: &mut Self, unless: Option<&str>| clear.map_or(Ok(()), |pieces| t.clear_record(file, pieces, unless, s));
        let kept = format!("{name}.leavesRecordArea()");
        let (failed, succeeded) = (body(s, "invalidKey"), body(s, "notInvalidKey"));
        let has_status = self.ir.files[file].status.is_some();
        let declares = self.declares(file);
        if !handled && !has_status && !declares {
            self.method.line(format!("{name}.{at}{call};"));
            // A failure ends the run.
            cleared(self, None)?;
            after.into_iter().for_each(|a| self.method.line(a));
            return Ok(self.phrase(succeeded.as_ref()));
        }
        let tried = format!("try{}{}", call[..1].to_uppercase(), &call[1..]);
        if !has_status && !declares {
            let mut test = format!("{name}.{at}{tried}");
            if clear.is_some() {
                let written = self.method.names.add("done");
                self.method.line(format!("boolean {written} = {test};"));
                // It is false for an invalid key only.
                cleared(self, Some(&format!("!{written}")))?;
                test = written;
            }
            if after.is_none() {
                return self.branch(&test, &format!("!{test}"), succeeded.as_ref(), failed.as_ref());
            }
            return self.invalid_key_phrases(&name, &test, false, after, succeeded.as_ref(), failed.as_ref());
        }
        // Only that the key is invalid is no error if there is a phrase for it.
        let call = if handled && (declares || self.ir.files[file].rm_file_errors == 2) { tried.as_str() } else { call };
        self.method.line(format!("{name}.{}{at}{call};", self.declaring(file)));
        cleared(self, Some(&kept))?;
        self.set_status(file)?;
        // After a declarative the rest of the statement is left out.
        if declares {
            self.method.open(&format!("if (!{name}.declare())"));
        }
        let reach = if after.is_none() && succeeded.is_none() {
            match failed {
                Some(_) => {
                    let test = format!("{name}.isInvalidKey()");
                    self.branch(&test, &format!("!{test}"), failed.as_ref(), None)?
                }
                None => Reach::Yes,
            }
        } else {
            let test = format!("{name}.status().startsWith(\"0\")");
            self.invalid_key_phrases(&name, &test, true, after, succeeded.as_ref(), failed.as_ref())?
        };
        if declares {
            self.method.close("");
            return Ok(Reach::Yes);
        }
        Ok(reach)
    }

    /// The phrases after `test` says whether there was no error. `looks` is
    /// for a status which can also be another error.
    fn invalid_key_phrases(
        &mut self,
        name: &str,
        test: &str,
        looks: bool,
        after: Option<String>,
        succeeded: Option<&Rc<Tree>>,
        failed: Option<&Rc<Tree>>,
    ) -> Result<Reach> {
        self.method.open(&format!("if ({test})"));
        after.into_iter().for_each(|a| self.method.line(a));
        let first = self.phrase(succeeded);
        let mut reach = Reach::Yes;
        if failed.is_some() {
            // With a FILE STATUS it can also be another error.
            let other = if looks { format!(" else if ({name}.isInvalidKey())") } else { " else".into() };
            self.method.close(&format!("{other} {{"));
            self.method.indent += 1;
            let second = self.phrase(failed);
            if !looks {
                reach = first.or(second);
            }
        }
        self.method.close("");
        Ok(reach)
    }
}
