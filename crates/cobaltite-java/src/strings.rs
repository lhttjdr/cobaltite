//! STRING, UNSTRING, INSPECT and ACCEPT.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::shared::goes_one_by_one;
use cobaltite_ir::{Expression, Field, Input, Operand, Operation, Phrase, Place, Region};
use cobaltite_runtime::text::{self, Search};
use cobaltite_runtime::{figurative_bytes, Kind, Repr, SignPlace};

use crate::areas::{assigned, characters_setter};
use crate::data::{operand, phrase, place};
use crate::numbers::{counting_range, power, storage, Num, Type, ADDITIVE, PRIMARY, UNARY};
use crate::places::number_of;
use crate::statements::Reach;
use crate::syntax::{body, unsupported, Result};
use crate::texts::{quoted, Text};
use crate::Translator;

/// The characters of a constant.
fn constant(o: &Operand, size: usize) -> Option<Vec<u8>> {
    match o {
        Operand::Text(t) => Some(t.clone()),
        Operand::Figurative(f) => Some(figurative_bytes(f, size)),
        _ => None,
    }
}

/// The item whose characters an INSPECT changes.
fn changed(o: &Operation) -> Option<&Place> {
    match o {
        Operation::Replace { item, .. } | Operation::Convert { item, .. } => Some(item),
        _ => None,
    }
}

/// A constant without spaces is found in a text also if that is without those
/// at its end.
fn has_no_space(o: &Operand) -> bool {
    constant(o, 1).is_some_and(|t| !t.is_empty() && !t.contains(&b' '))
}

fn is_space(o: &Operand) -> bool {
    constant(o, 1).is_some_and(|t| t == b" ")
}

/// Whether spaces at the end of the text make no difference for BEFORE and
/// AFTER, except for spaces in what they leave.
fn ignores_spaces(r: &Region) -> bool {
    [&r.before, &r.after].into_iter().flatten().all(|o| has_no_space(o) || is_space(o))
}

/// Whether each phrase looks for another character. Then none takes something
/// away from the others.
fn are_separate<'p>(phrases: impl Iterator<Item = &'p Phrase>) -> bool {
    let mut seen = Vec::new();
    let mut characters = phrases.map(|p| p.pattern.as_ref().and_then(|o| constant(o, 1)));
    characters.all(|c| match c.as_deref() {
        Some([c]) if !seen.contains(c) => {
            seen.push(*c);
            true
        }
        _ => false,
    })
}

/// An operand of STRING which is taken when its turn comes, or the variable of one which was taken before.
enum Held {
    Operand(Operand),
    Text(String),
}

impl<'a> Translator<'a> {
    /// Whether STRING, UNSTRING or INSPECT is about an item with national characters. Its texts then have a `char` of Java
    /// for each position of two bytes, as the runtime of the interpreter has them, so that nothing is found or cut in the
    /// middle of a character.
    fn takes_national(&mut self, p: &Place) -> Result<()> {
        self.is_wide = p.kind.is_national();
        if self.is_wide && self.tracks_unknown() {
            return self.no(format!("STRING, UNSTRING or INSPECT of {}, which has national characters, in a program whose parameters can have characters which are not known", p.name));
        }
        Ok(())
    }

    /// The constant, if its characters are the same with one byte and as a `char` for a national one.
    fn plain_constant(&self, o: &Operand, size: usize) -> Option<Vec<u8>> {
        constant(o, size).filter(|t| !self.is_wide || t.is_ascii())
    }

    /// An operand of a statement about national characters.
    fn wide(&mut self, o: &Operand, size: usize) -> Result<Text> {
        let text = match o {
            Operand::Figurative(f) => match cobaltite_runtime::national_figurative(f, 2 * size) {
                Ok(bytes) => Text::known(quoted(&bytes), 2 * size),
                Err(_) => return self.no("this figurative constant with national characters"),
            },
            Operand::National(t) => Text::known(quoted(t), t.len()),
            Operand::Item(p) => self.bytes_of(p)?,
            _ => self.text(o, 2 * size)?,
        };
        let code = format!("Cobol.units({})", text.full);
        Ok(Text { varies: text.varies, ..Text::known(code, text.size / 2) })
    }

    /// Puts such a text into an item, as MOVE does.
    fn put_wide(&mut self, code: &str, to: &Place) -> Result<String> {
        self.moved_national_bytes(&format!("Cobol.nationalBytes({code})"), to)
    }

    /// The characters which such a statement takes of an operand.
    fn taken(&mut self, o: &Operand, size: usize) -> Result<Text> {
        if self.is_wide { self.wide(o, size) } else { self.characters(o, size) }
    }

    /// All characters of an operand, also if it is a number with a sign.
    pub fn characters(&mut self, o: &Operand, size: usize) -> Result<Text> {
        match o {
            Operand::Item(p) => self.bytes_of(p),
            _ => self.text(o, size),
        }
    }

    /// How many characters there are in a place.
    fn size_of_place(&mut self, p: &Place) -> Result<usize> {
        let text = self.taken(&Operand::Item(p.clone()), 1)?;
        if text.varies { self.no(format!("a part of {} here, as its length is not known", p.name)) } else { Ok(text.size) }
    }

    /// For what the program counts with: it ends if there is no room for the
    /// number.
    fn counted(&mut self, mut value: Num, to: &Place) -> Result<String> {
        let target = self.path(to)?;
        let (n, _, max) = self.type_of(to)?;
        let (lowest, highest) = counting_range(&n, max);
        if value.max > highest {
            let literal = |sign: &str, n: u128| match value.kind {
                Type::Big => format!("new BigDecimal(\"{sign}{n}\")"),
                _ => format!("{sign}{n}{}", if n > i32::MAX as u128 { "L" } else { "" }),
            };
            let range = match lowest == highest {
                true => literal("", highest),
                false => format!("{}, {}", literal("-", lowest), literal("", highest)),
            };
            value = Num::new(format!("Cobol.counted({}, {range})", value.code), PRIMARY, value.kind, lowest, 0, value.can_be_negative);
        }
        Ok(assigned(&target, &self.stored(value, to, false)?) + ";")
    }

    /// The same for an item which gets larger. It is an integer, as `integer_item` of cobaltite-ir has it.
    fn counted_on(&mut self, more: &str, at_most: usize, to: &Place) -> Result<String> {
        let n = self.number(&Expression::Item(to.clone()))?;
        // A counter which is full, as COMP-5 can be, gets no larger number in its own type.
        let most = n.max.saturating_add(at_most as u128);
        let kind = Type::holding(most).max(n.kind);
        let (code, precedence) = match kind {
            Type::Big => (format!("{}.add(BigDecimal.valueOf({more}))", n.big()), PRIMARY),
            _ if kind > n.kind => (format!("(long) {} + {more}", n.at(UNARY)), ADDITIVE),
            _ => (format!("{} + {more}", n.at(ADDITIVE)), ADDITIVE),
        };
        self.counted(Num::new(code, precedence, kind, most, 0, n.can_be_negative), to)
    }

    /// The value of a POINTER into a text of this size. If it can have a number which is no `int`, or which it could not
    /// be given as one it counts with, also the test whether it is in the text: only then it is set, see `set_pointer`.
    fn pointer(&mut self, p: &Place, size: usize) -> Result<(String, Option<String>)> {
        let n = self.number(&Expression::Item(p.clone()))?;
        let (number, _, max) = self.type_of(p)?;
        let (_, highest) = counting_range(&number, max);
        // Characters which are no digits stay as they are where the pointer is not set, and so do marks which are only told.
        let tested = p.item.is_some_and(|i| self.fields.areas.tested.contains(&i)) || self.can_have_marks(p);
        if !tested && n.kind == Type::Int && (n.max <= highest || size as u128 + 1 <= highest) {
            return Ok((n.code, None));
        }
        let name = self.method.names.add("position");
        let code = if n.kind == Type::Int { n.code } else { format!("Cobol.intOrZero({})", n.code) };
        self.method.line(format!("int {name} = {code};"));
        let test = format!("{name} >= 1 && {name} <= {size}");
        Ok((name, Some(test)))
    }

    /// A POINTER gets the position from 1 up to the one after a text of this
    /// size, or keeps its value. `test`: the one of `pointer`.
    fn set_pointer(&mut self, code: String, size: usize, to: &Place, test: Option<&str>) -> Result<()> {
        let can_be_negative = number_of(to).is_some_and(|n| n.signed);
        let line = self.counted(Num::new(code, PRIMARY, Type::Int, size as u128 + 1, 0, can_be_negative), to)?;
        if let Some(test) = test {
            self.method.open(&format!("if ({test})"));
        }
        self.method.line(line);
        if test.is_some() {
            self.method.close("");
        }
        Ok(())
    }

    /// A line before which only clears the target or the counter of a
    /// statement is not needed: the statement can set it. `first` is where
    /// the lines start which are executed right before.
    pub fn take_clearing(&mut self, s: &Rc<Tree>, first: usize) {
        self.method.is_cleared = false;
        let mut sources = Vec::new();
        let target = match self.operations(s)[..] {
            [Operation::String { items, into, pointer: None }] if !self.takes_in_turn(items, into, None) => {
                for (item, delimiter) in items {
                    operand(item, &mut sources);
                    delimiter.iter().for_each(|d| operand(d, &mut sources));
                }
                into
            }
            [Operation::Tally { item, phrases }] => {
                let counter = &phrases[0].1;
                if phrases.iter().any(|(_, c)| c.name != counter.name || c.address != counter.address) {
                    return;
                }
                operand(item, &mut sources);
                counter
            }
            _ => return,
        };
        if target.kind.is_national() || target.part.is_some() || !target.subscripts.is_empty() || sources.iter().any(|s| self.can_touch(s, target)) {
            return;
        }
        let Ok(path) = self.path(target) else { return };
        let indent = "    ".repeat(self.method.indent);
        let clearings = [assigned(&path, "\"\""), assigned(&path, "0"), format!("{path}.set(\"\")")];
        let clearings = clearings.map(|c| format!("{indent}{c};"));
        let lines = &mut self.method.lines;
        if lines.len() > first && lines.last().is_some_and(|l| clearings.contains(l)) {
            lines.pop();
            self.method.is_cleared = true;
        }
    }

    // -- STRING --------------------------------------------------------------

    /// The operations of a statement without those before, which keep the subscripts and the like that the statement
    /// evaluates once (`held.rs`): each is a local variable, declared here.
    pub(crate) fn after_held(&mut self, s: &Rc<Tree>) -> Result<Vec<&'a Operation>> {
        self.declare_part(s, 0)?;
        self.held = None;
        Ok(self.operations(s).into_iter().filter(|o| !crate::held::is_number_held(o)).collect())
    }

    /// For GnuCOBOL, which evaluates subscripts and the like in the course of the statement (`run.string-subscripts`):
    /// refuses an operand whose place depends on what was changed before, as the text or piece is moved at once here.
    fn no_later_place(&mut self, statement: &str, operands: &[&Place], changed: &[&Place]) -> Result<()> {
        if self.ir.rules.evaluates_string_once {
            return Ok(());
        }
        for p in operands {
            let mut sources = Vec::new();
            place(p, &mut sources);
            if sources.iter().any(|x| !std::ptr::eq(*x, *p) && changed.iter().any(|c| self.can_overlap(x, c))) {
                return self.no(format!("{statement} with {}, whose place it changes", p.name));
            }
        }
        Ok(())
    }

    pub fn string(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let [Operation::String { items, into, pointer }] = self.after_held(s)?[..] else { return unsupported(s) };
        // ISO, IBM and GnuCOBOL take a number of USAGE DISPLAY, into which the characters go as they are (`string_receiver`
        // of cobaltite-ir); a field of Java for a number does not keep them.
        if matches!(&*into.kind, Kind::Number(_)) {
            return self.no(format!("STRING into {}, which is a number", into.name));
        }
        self.reach_of_string(items, into, pointer.as_ref())?;
        self.takes_national(into)?;
        // GnuCOBOL also puts them into these as they are.
        if matches!(&*into.kind, Kind::Edited(_) | Kind::RightText) {
            return self.no(format!("STRING into {}, which is edited or JUSTIFIED", into.name));
        }
        let is_cleared = std::mem::take(&mut self.method.is_cleared);
        // The first items are there already when the next one is taken. What is evaluated once before is as it was: the
        // functions, and where the items are.
        let once = self.ir.rules.evaluates_string_once;
        let (mut taken, mut sources) = (Vec::new(), Vec::new());
        for o in items[1..].iter().flat_map(|(item, delimiter)| std::iter::once(item).chain(delimiter)) {
            match o {
                Operand::Item(p) => {
                    taken.push(p);
                    if !once {
                        place(p, &mut sources);
                        // Only what tells where it is, and how long.
                        sources.retain(|q| !std::ptr::eq(*q, p));
                    }
                }
                Operand::Function(_) if once => {}
                _ => operand(o, &mut sources),
            }
        }
        // For GnuCOBOL a subscript, and what a function takes, is that of its turn, but the texts are put together before.
        if sources.iter().any(|p| self.can_overlap(p, into)) {
            return self.no(format!("STRING into {}, which is also one of the items it uses", into.name));
        }
        let goes_one_by_one = items.iter().any(|(item, _)| goes_one_by_one(self.ir, item, into));
        if goes_one_by_one || self.takes_in_turn(items, into, pointer.as_ref()) || taken.into_iter().chain(pointer).any(|p| self.can_touch(p, into)) {
            return self.string_by_items(s, items, into, pointer.as_ref());
        }
        self.target_is_first(items, into, pointer.as_ref());
        let (mut text, size, can_end_with_space) = self.joined(items)?;
        let room = self.size_of_place(into)?;
        self.note_numbers(into);
        let (failed, succeeded) = (body(s, "onOverflow"), body(s, "notOnOverflow"));
        let has_phrases = failed.is_some() || succeeded.is_some();
        let before = if is_cleared { None } else { self.before_put_back(into)? };
        if has_phrases || pointer.is_some() || before.is_some() {
            let name = self.method.names.add("text");
            self.method.line(format!("String {name} = {text};"));
            text = name;
        }
        let (mut fits, mut overflows) = (format!("{text}.length() <= {room}"), format!("{text}.length() > {room}"));
        if is_cleared {
            let target = self.path(into)?;
            let code = if self.is_group(into) {
                text
            } else if size > room {
                format!("Cobol.left({text}, {room})")
            } else if can_end_with_space {
                format!("Cobol.strip({text})")
            } else {
                text
            };
            let code = self.set_text(into, &target, &code);
            self.method.line(code + ";");
        } else {
            let (position, test) = pointer.as_ref().map_or(Ok(("1".into(), None)), |p| self.pointer(p, room))?;
            if pointer.is_some() && has_phrases {
                // The pointer does not stay as it is.
                fits = self.method.names.add("fits");
                overflows = format!("!{fits}");
                self.method.line(format!("boolean {fits} = Cobol.hasRoom({room}, {position}, {text});"));
            }
            let old = self.taken(&Operand::Item(into.clone()), 1)?;
            let old = if self.is_group(into) && into.part.is_none() { old.full } else { old.code };
            let new = format!("Cobol.insert({old}, {room}, {position}, {text})");
            let code = if self.is_wide { self.put_wide(&new, into)? } else { self.moved_text(Text::known(new, room), into)? };
            self.method.line(code + ";");
            if let Some(before) = before {
                self.method.line(format!("Cobol.strung({before}, {position}, {text}.length(), {});", if self.is_wide { 2 } else { 1 }));
            }
            if let Some(p) = pointer {
                self.set_pointer(format!("Cobol.positionAfter({room}, {position}, {text})"), room, p, test.as_deref())?;
            }
        }
        self.is_wide = false;
        if !has_phrases {
            return Ok(Reach::Yes);
        }
        self.branch(&overflows, &fits, failed.as_ref(), succeeded.as_ref())
    }

    /// Whether STRING may not come to an item or a delimiter which can end the run (`can_fail`): after an overflow, or with a POINTER
    /// which is not in the target.
    fn takes_in_turn(&self, items: &[(Operand, Option<Operand>)], into: &Place, pointer: Option<&Place>) -> bool {
        // How many characters there can be before an item: not known with a function, and of no use if the room is not known.
        let mut before = (into.part.is_none() && into.cut.is_none()).then_some(0);
        for (item, delimiter) in items {
            // Without a POINTER a function which is evaluated once, at the beginning, is evaluated in any case.
            let is_sure = |o: &Operand| matches!(o, Operand::Function(_)) && self.ir.rules.evaluates_string_once && pointer.is_none();
            let needs = |o: &Operand| self.can_fail(o) && !is_sure(o);
            if (needs(item) || delimiter.as_ref().is_some_and(needs)) && (pointer.is_some() || before.is_none_or(|n| n > into.size)) {
                return true;
            }
            before = match item {
                // [MF] A part of an item in LINKAGE can be longer than the item.
                Operand::Item(p) if p.part.as_ref().is_none_or(|part| !part.can_leave_item) => before.map(|n| n + p.size),
                Operand::Text(t) => before.map(|n| n + t.len()),
                Operand::Figurative(_) => before.map(|n| n + if into.kind.is_wide() { 2 } else { 1 }),
                _ => None,
            };
        }
        false
    }

    /// Before STRING takes anything: its target, its POINTER, and the items if it comes to them in any case.
    fn reach_of_string(&mut self, items: &[(Operand, Option<Operand>)], into: &Place, pointer: Option<&Place>) -> Result<()> {
        self.reach_of_places(std::iter::once(into).chain(pointer))?;
        match self.takes_in_turn(items, into, pointer) {
            true => Ok(()),
            false => self.reach_of_operands(items.iter().flat_map(|(item, delimiter)| std::iter::once(item).chain(delimiter))),
        }
    }

    /// The interpreter finds the target of STRING first. If something else can be missing too, the target is told.
    fn target_is_first(&mut self, items: &[(Operand, Option<Operand>)], into: &Place, pointer: Option<&Place>) {
        let others = pointer.is_some_and(|p| !self.areas_in_place(p).is_empty())
            || items.iter().flat_map(|(item, d)| std::iter::once(item).chain(d)).any(|o| !self.areas_in_operand(o).is_empty());
        if others {
            let areas = self.areas_in_place(into);
            self.check_there(&areas);
        }
    }

    /// STRING where an item, a delimiter or the pointer can be in the target, or [`Translator::takes_in_turn`]. No page tells what it does ("undefined
    /// results", p. 487 of the Language Reference of Enterprise COBOL 6.4; HRLHLHDPF60RU031): as in the interpreter each
    /// item is what it is when its turn comes, and the pointer is set at the end.
    fn string_by_items(&mut self, s: &Rc<Tree>, items: &'a [(Operand, Option<Operand>)], into: &Place, pointer: Option<&Place>) -> Result<Reach> {
        let room = self.size_of_place(into)?;
        self.note_numbers(into);
        let in_turn = self.takes_in_turn(items, into, pointer);
        self.target_is_first(items, into, pointer);
        let into = self.held_at(into)?;
        // The interpreter finds the target in any case; here nothing is put there with a POINTER which is not in it.
        if in_turn && self.place_can_fail(&into) {
            let target = self.taken(&Operand::Item(into.clone()), 1)?.full;
            self.method.line(format!("Cobol.inOrder({target});"));
        }
        // Functions, and where the items are, before any of them is put there.
        let mut held = Vec::new();
        // What can end the run waits: a function which is evaluated once up to where the POINTER is known, all else up to its turn.
        let mut late = Vec::new();
        for (item, delimiter) in items {
            let mut hold = |t: &mut Self, o: &'a Operand| {
                if !in_turn || !t.can_fail(o) {
                    return t.held_operand(o);
                }
                if matches!(o, Operand::Function(_)) && t.ir.rules.evaluates_string_once {
                    let name = t.method.names.add("text");
                    late.push((name.clone(), o));
                    return Ok(Held::Text(name));
                }
                Ok(Held::Operand(o.clone()))
            };
            // With `once` the interpreter evaluates the function of a delimiter before that of its item; in turn it takes the
            // item first.
            let (piece, until) = if self.ir.rules.evaluates_string_once {
                let until = delimiter.as_ref().map(|d| hold(self, d)).transpose()?;
                (hold(self, item)?, until)
            } else {
                let piece = hold(self, item)?;
                let until = delimiter.as_ref().map(|d| hold(self, d)).transpose()?;
                (piece, until)
            };
            held.push((piece, until));
        }
        let (position, test) = pointer.map_or(Ok(("1".into(), None)), |p| self.pointer(p, room))?;
        let string = self.method.names.add("string");
        self.method.line(format!("Cobol.Stringing {string} = new Cobol.Stringing({room}, {position});"));
        for (name, function) in late {
            let from = self.method.lines.len();
            self.reach_of_operands([function])?;
            if pointer.is_some() && self.method.lines.len() > from {
                self.method.wrap(from, &format!("if (!{string}.overflows())"));
            }
            let text = self.taken(function, 1)?.full;
            self.method.line(match pointer {
                Some(_) => format!("String {name} = {string}.overflows() ? \"\" : {text};"),
                None => format!("String {name} = {text};"),
            });
        }
        for (piece, (source, delimited)) in held.into_iter().zip(items) {
            let waits = in_turn && std::iter::once(source).chain(delimited).any(|o| self.can_fail(o));
            if waits {
                self.method.open(&format!("if (!{string}.overflows())"));
                let waiting = [&piece.0].into_iter().chain(&piece.1).filter_map(|h| if let Held::Operand(o) = h { Some(o.clone()) } else { None });
                let waiting: Vec<Operand> = waiting.collect();
                self.reach_of_operands(&waiting)?;
            }
            // Where the item starts, from the start of the target, if it is a part of it. Only for Micro Focus, whose national and
            // DBCS items are not translated: so in bytes, which are its characters.
            let behind = match &piece.0 {
                Held::Operand(Operand::Item(p)) if goes_one_by_one(self.ir, source, &into) => Some(self.distance_between(p, &into)?),
                _ => None,
            };
            if let (Some(behind), (Held::Operand(Operand::Item(p)), Some(d))) = (&behind, &piece) {
                let delimiter = match d {
                    Held::Text(name) => name.clone(),
                    Held::Operand(o) => self.characters(o, 1)?.full,
                };
                let all = self.text_of(p)?.full;
                let told = crate::encoded::quoted_text(&cobaltite_runtime::shared::delimiter_text(&p.name));
                self.method.line(format!("if ({string}.movesDelimiter({all}, {delimiter}, {behind})) CobolFile.decided({}, {told});", crate::files::MOVED_DELIMITER));
            }
            let text = match piece {
                (Held::Text(text), None) => text,
                (item, delimiter) => self.held_piece(&item, delimiter.as_ref())?,
            };
            let old = self.taken(&Operand::Item(into.clone()), 1)?;
            let old = if self.is_group(&into) && into.part.is_none() { old.full } else { old.code };
            let new = match behind {
                Some(behind) => format!("{string}.putOneByOne({old}, {text}, {behind})"),
                None => format!("{string}.put({old}, {text})"),
            };
            let code = if self.is_wide { self.put_wide(&new, &into)? } else { self.moved_text(Text::known(new, room), &into)? };
            let before = self.before_put_back(&into)?;
            if let Some(before) = &before {
                self.method.line(format!("int {before}At = {string}.position();"));
            }
            self.method.line(code + ";");
            if let Some(before) = before {
                self.method.line(format!("Cobol.strung({before}, {before}At, {string}.position() - {before}At, {});", if self.is_wide { 2 } else { 1 }));
            }
            if waits {
                self.method.close("");
            }
        }
        if let Some(p) = pointer {
            self.set_pointer(format!("{string}.position()"), room, p, test.as_deref())?;
        }
        self.is_wide = false;
        let (failed, succeeded) = (body(s, "onOverflow"), body(s, "notOnOverflow"));
        if failed.is_none() && succeeded.is_none() {
            return Ok(Reach::Yes);
        }
        self.branch(&format!("{string}.overflows()"), &format!("!{string}.overflows()"), failed.as_ref(), succeeded.as_ref())
    }

    /// An operand of STRING at its place of now; a function is a text already.
    fn held_operand(&mut self, o: &'a Operand) -> Result<Held> {
        Ok(match o {
            Operand::Item(p) => Held::Operand(Operand::Item(self.held_at(p)?)),
            Operand::Function(_) => {
                let text = self.taken(o, 1)?.full;
                let name = self.method.names.add("text");
                self.method.line(format!("String {name} = {text};"));
                Held::Text(name)
            }
            _ => Held::Operand(o.clone()),
        })
    }

    /// The text which one item adds, up to its delimiter.
    fn held_piece(&mut self, item: &Held, delimiter: Option<&Held>) -> Result<String> {
        if let (Held::Operand(item), None | Some(Held::Operand(_))) = (item, delimiter) {
            let delimiter = delimiter.map(|d| match d {
                Held::Operand(d) => d.clone(),
                Held::Text(_) => unreachable!("an operand"),
            });
            return Ok(self.joined(&[(item.clone(), delimiter)])?.0);
        }
        let mut code = |h: &Held| match h {
            Held::Text(name) => Ok(name.clone()),
            Held::Operand(o) => self.taken(o, 1).map(|t| t.full),
        };
        let text = code(item)?;
        Ok(match delimiter {
            Some(d) => format!("Cobol.before({text}, {})", code(d)?),
            None => text,
        })
    }

    /// What STRING puts together, how long that is at most, and whether there
    /// can be a space at its end.
    fn joined(&mut self, items: &[(Operand, Option<Operand>)]) -> Result<(String, usize, bool)> {
        let (mut parts, mut constants): (Vec<String>, Vec<u8>) = (Vec::new(), Vec::new());
        let (mut size, mut can_end_with_space) = (0, false);
        for (item, delimiter) in items {
            let text = self.taken(item, 1)?;
            let delimited = delimiter.as_ref().map(|d| Ok((self.taken(d, 1)?, d))).transpose()?;
            let until = delimited.as_ref().map(|(_, d)| self.plain_constant(d, 1));
            if let (Some(all), None | Some(Some(_))) = (self.plain_constant(item, 1), &until) {
                // Constants next to each other are one.
                let piece = until.flatten().map_or(all.as_slice(), |d| text::before(&all, &d));
                can_end_with_space = if piece.is_empty() { can_end_with_space } else { piece.ends_with(b" ") };
                size += piece.len();
                constants.extend(piece);
                continue;
            }
            if !constants.is_empty() {
                parts.push(quoted(&std::mem::take(&mut constants)));
            }
            size += text.size;
            can_end_with_space = true;
            let name = match item {
                Operand::Item(p) => Some(p.name.as_str()),
                Operand::Function(_) => Some("the result of the function"),
                _ => None,
            };
            let checking = self.tracks_unknown();
            let checked = |method: &str, text: &str, delimiter: &str| match (checking, name) {
                (true, Some(name)) => format!("Cobol.{method}({text}, {delimiter}, {})", crate::encoded::quoted_text(name)),
                _ => format!("Cobol.{method}({text}, {delimiter})"),
            };
            parts.push(match delimited {
                None => text.full,
                Some((_, d)) if is_space(d) => checked("before", &text.code, "\" \""),
                Some((d, _)) => checked("before", &text.full, &d.full),
            });
        }
        if !constants.is_empty() || parts.is_empty() {
            parts.push(quoted(&constants));
        }
        Ok((crate::encoded::concatenated(&parts), size, can_end_with_space))
    }

    // -- UNSTRING ------------------------------------------------------------

    pub fn unstring(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let [Operation::Unstring { from, delimiters, into, pointer, tally }] = self.after_held(s)?[..] else {
            return unsupported(s);
        };
        for f in into {
            let others: Vec<&Place> = f.delimiter.iter().chain(&f.count).collect();
            let changed: Vec<&Place> = std::iter::once(&f.to).chain(&f.delimiter).collect();
            self.no_later_place("UNSTRING", &others, &changed)?;
        }
        if let Some(f) = into.iter().find(|f| f.to.is_float()) {
            return self.no(format!("UNSTRING into {}, which is in floating point", f.to.name));
        }
        // One which can end the run is not used if the position is not in the text.
        let is_late = pointer.is_some() && delimiters.iter().any(|(d, _)| self.can_fail(d));
        self.reach_of_operands([from])?;
        self.reach_of_places(pointer)?;
        if !is_late {
            self.reach_of_operands(delimiters.iter().map(|(d, _)| d))?;
        }
        let (text, name) = match from {
            Operand::Item(p) => {
                self.takes_national(p)?;
                (if self.is_wide { self.wide(from, 1)? } else { self.text_of(p)? }, p.name.as_str())
            }
            other => (self.characters(other, 1)?, "the result of the function"),
        };
        let mut code = match self.tracks_unknown() {
            true => format!("Cobol.split({}, {})", text.full, crate::encoded::quoted_text(name)),
            false => format!("Cobol.split({})", text.full),
        };
        let mut texts = Vec::new();
        if !is_late {
            let searched;
            (searched, texts) = self.delimiters(delimiters, into.len())?;
            code += &searched;
        }
        let mut test = None;
        if let Some(p) = pointer {
            let (position, inside) = self.pointer(p, text.size)?;
            code += &format!(".from({position})");
            test = inside;
        }
        let pieces = self.method.names.add("pieces");
        self.method.line(format!("Cobol.Pieces {pieces} = {code};"));
        // Then no item gets a piece either.
        if is_late {
            self.method.open(&format!("if ({pieces}.hasNext())"));
            self.reach_of_operands(delimiters.iter().map(|(d, _)| d))?;
            let searched;
            (searched, texts) = self.delimiters(delimiters, into.len())?;
            self.method.line(format!("{pieces}{searched};"));
        }
        // [GC] The sender and the delimiters are read again for each item: only the one before it can have changed them since. It has no
        // national items here (`needs_national`).
        let read_again = match from {
            Operand::Item(p) if self.ir.unstring_reads_again => Some(p),
            _ => None,
        };
        let changes = |t: &Self, p: &Place, f: &Field| {
            let read = delimiters.iter().filter_map(|(d, _)| if let Operand::Item(d) = d { Some(d) } else { None }).chain([p]);
            read.into_iter().any(|p| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count).any(|q| t.can_touch(p, q)))
        };
        // Where they are is found once.
        let is_read_again = |t: &Self| read_again.is_some_and(|p| into.split_last().is_some_and(|(_, first)| first.iter().any(|f| changes(t, p, f))));
        let (mut sender, mut held) = (None, Vec::new());
        if is_read_again(self) {
            sender = read_again.map(|p| self.place_now(p)).transpose()?;
            for ((d, all), text) in delimiters.iter().zip(texts) {
                let d = match (d, text) {
                    (Operand::Item(d), _) => Held::Operand(Operand::Item(self.place_now(d)?)),
                    (_, Some(name)) => Held::Text(name),
                    _ => Held::Operand(d.clone()),
                };
                held.push((d, *all));
            }
        }
        for (i, f) in into.iter().enumerate() {
            if let Some(p) = sender.as_ref().filter(|_| i > 0 && read_again.is_some_and(|p| changes(self, p, &into[i - 1]))) {
                let now = self.text_of(p)?.full;
                let mut code = format!("{pieces}.readAgain({now})");
                for (d, all) in &held {
                    let text = match d {
                        Held::Text(name) => name.clone(),
                        Held::Operand(d) => self.characters(d, 1)?.full,
                    };
                    code += &format!(".{}({text})", if *all { "atAll" } else { "at" });
                }
                self.method.line(code + ";");
            }
            self.piece(f, &pieces, text.size, delimiters.is_empty(), name)?;
        }
        if is_late {
            self.method.close("");
        }
        if let Some(p) = pointer {
            self.set_pointer(format!("{pieces}.position()"), text.size, p, test.as_deref())?;
        }
        if let Some(t) = tally {
            // It stays as it is if the position is not in the text: then one which can end the run is not looked for, and one which holds
            // more than it can be given is no error. The first item gets a piece in any other case.
            let (n, _, max) = self.type_of(t)?;
            let may_stay = pointer.is_some() && (self.can_have_marks(t) || self.place_can_fail(t) || max > counting_range(&n, max).0);
            if may_stay {
                self.method.open(&format!("if ({pieces}.count() > 0)"));
            }
            self.reach_of_places([t])?;
            let line = self.counted_on(&format!("{pieces}.count()"), into.len(), t)?;
            self.method.line(line);
            if may_stay {
                self.method.close("");
            }
        }
        self.is_wide = false;
        let (failed, succeeded) = (body(s, "onOverflow"), body(s, "notOnOverflow"));
        if failed.is_none() && succeeded.is_none() {
            return Ok(Reach::Yes);
        }
        let all = format!("{pieces}.isAtEnd()");
        self.branch(&format!("!{all}"), &all, failed.as_ref(), succeeded.as_ref())
    }

    /// The delimiters of UNSTRING, as calls of `Cobol.Pieces`, and the variables with those which are functions, if `items`, the number of
    /// its items, needs them: [GC] a function is evaluated once, though the items are read again.
    fn delimiters(&mut self, delimiters: &'a [(Operand, bool)], items: usize) -> Result<(String, Vec<Option<String>>)> {
        let (mut code, mut texts) = (String::new(), Vec::new());
        for (d, all) in delimiters {
            let text = match d {
                Operand::Function(_) if self.ir.unstring_reads_again && items > 1 => Some(self.held_operand(d)?),
                _ => None,
            };
            let text = if let Some(Held::Text(name)) = text { Some(name) } else { None };
            let method = if *all { "atAll" } else { "at" };
            code += &format!(".{method}({})", text.clone().map_or_else(|| self.taken(d, 1).map(|t| t.full), Ok)?);
            texts.push(text);
        }
        Ok((code, texts))
    }

    /// One of the items of UNSTRING, which stays as it is if there are no more
    /// pieces. Without delimiters each gets as much as it has room for.
    fn piece(&mut self, f: &Field, pieces: &str, size: usize, has_no_delimiters: bool, from: &str) -> Result<()> {
        let is_plain = |p: &Place| matches!(&*p.kind, Kind::Text) && p.part.is_none();
        let tracking = self.tracks_unknown();
        let piece = |code: String, size: usize, to: &Place| {
            // What is not known cannot go into a number.
            let code = if tracking && !matches!(&*to.kind, Kind::Text) { format!("Cobol.known({code}, {})", crate::encoded::quoted_text(from)) } else { code };
            // If there is not enough room it is cut off and stripped anyway.
            let stripped = if is_plain(to) && size <= to.size { format!("Cobol.strip({code})") } else { code.clone() };
            Text { code: stripped, full: code, size, is_constant: false, varies: true }
        };
        let to = &f.to;
        // [MF] One which gets nothing keeps the mark of a RELATIVE KEY in doubt (UFI037), so it is not put there again.
        // And one which can end the run is not looked for then.
        let may_stay = cobaltite_ir::undefined::is_number(self.ir, to) || self.place_can_fail(to);
        if is_plain(to) && !may_stay && !self.is_group(to) && !has_no_delimiters && f.delimiter.is_none() && f.count.is_none() {
            let target = self.path(to)?;
            let code = format!("Cobol.left({pieces}.next({target}), {})", to.size);
            self.method.line(assigned(&target, &code) + ";");
            return Ok(());
        }
        self.method.open(&format!("if ({pieces}.hasNext())"));
        self.reach_of_places([to].into_iter().chain(&f.delimiter).chain(&f.count))?;
        let (next, next_size) = if has_no_delimiters {
            let separate = [Repr::Zoned(SignPlace::Leading), Repr::Zoned(SignPlace::Trailing)];
            let has_sign = number_of(to).is_some_and(|n| n.signed && separate.contains(&n.repr));
            let room = if number_of(to).is_some() && !self.is_wide { to.size - has_sign as usize } else { self.size_of_place(to)? };
            (format!("{pieces}.next({room})"), room.min(size))
        } else {
            (format!("{pieces}.next()"), size)
        };
        let code = if self.is_wide { self.put_wide(&next, to)? } else { self.moved_text(piece(next, next_size, to), to)? };
        self.method.line(code + ";");
        if let Some(d) = &f.delimiter {
            let delimiter = format!("{pieces}.delimiter()");
            let code = if self.is_wide { self.put_wide(&delimiter, d)? } else { self.moved_text(piece(delimiter, size, d), d)? };
            self.method.line(code + ";");
        }
        if let Some(c) = &f.count {
            let length = Num::new(format!("{pieces}.length()"), PRIMARY, Type::Int, size as u128, 0, false);
            let line = self.counted(length, c)?;
            self.method.line(line);
        }
        self.method.close("");
        Ok(())
    }

    // -- INSPECT -------------------------------------------------------------

    /// The characters of an operand of INSPECT: of a number with a sign its digits
    /// without it, as in the interpreter.
    fn inspected(&mut self, o: &Operand, size: usize) -> Result<Text> {
        if self.is_wide {
            return self.wide(o, size);
        }
        let signed = match o {
            Operand::Item(p) if p.part.is_none() => number_of(p).filter(|n| n.signed).map(|n| (p, n)),
            _ => None,
        };
        let Some((p, n)) = signed else { return self.taken(o, size) };
        if let Some((text, _, picture)) = self.signed_field(p)? {
            return Ok(Text::known(format!("Cobol.fieldDigits({text}, {picture})"), n.digits as usize));
        }
        if n.scale != 0 || !matches!(n.repr, Repr::Zoned(_)) {
            return self.no(format!("the characters of the number {}", p.name));
        }
        let path = self.path(p)?;
        Ok(Text::known(format!("Cobol.digits({path}, {})", n.digits), n.digits as usize))
    }

    /// Of a zoned number with a sign, whose field has its characters: the code
    /// which gets them, the start of the code which sets them, and its picture.
    fn signed_field(&mut self, p: &Place) -> Result<Option<(String, String, String)>> {
        let Some(n) = number_of(p).filter(|n| n.signed && matches!(n.repr, Repr::Zoned(_)) && p.part.is_none()) else { return Ok(None) };
        let path = self.path(p)?;
        let Some(text) = self.tested_text(p, &path) else { return Ok(None) };
        let found = characters_setter(&path).zip(crate::stored::picture(&storage(n)));
        Ok(found.map(|(setter, picture)| (text.full, setter, picture)))
    }

    pub fn inspect(&mut self, s: &Rc<Tree>) -> Result<()> {
        for o in self.after_held(s)? {
            // Its digits change, and its sign stays, also if it becomes zero: so its field has its
            // characters (`Translator::items_with_any_characters`).
            if let Some(p) = changed(o).filter(|p| matches!(&*p.kind, Kind::Number(n) if n.signed)) {
                if self.signed_field(p)?.is_none() {
                    return self.no(format!("REPLACING or CONVERTING in {}, which has a sign and is not zoned", p.name));
                }
            }
            if let Operation::Tally { item: Operand::Item(item), .. } | Operation::Replace { item, .. } | Operation::Convert { item, .. } = o {
                self.takes_national(item)?;
            }
            match o {
                Operation::Tally { item, phrases } => self.tally(item, phrases)?,
                Operation::Replace { item, phrases } => self.replace(item, phrases)?,
                Operation::Convert { item, from, to, region } => self.convert(item, from, to, region)?,
                _ => return unsupported(s),
            }
        }
        self.is_wide = false;
        Ok(())
    }

    /// The name of the item as the last argument of a checked method, which
    /// says what is not known; nothing where unknown bytes are not followed.
    fn name_argument(&self, name: &str) -> String {
        match self.tracks_unknown() {
            true => format!(", {}", crate::encoded::quoted_text(name)),
            false => String::new(),
        }
    }

    /// The part of a text which BEFORE and AFTER leave.
    fn region(&mut self, text: &str, region: &Region, name: &str) -> Result<String> {
        let mut code = text.to_string();
        for (method, o) in [("before", &region.before), ("after", &region.after)] {
            if let Some(o) = o {
                code = format!("Cobol.{method}({code}, {}{})", self.inspected(o, 1)?.full, self.name_argument(name));
            }
        }
        Ok(code)
    }

    /// `Cobol.all("A").by("B").after(":")`
    fn searched(&mut self, p: &Phrase, by: Option<&Operand>) -> Result<String> {
        let (mut code, mut size) = ("Cobol.characters()".to_string(), 1);
        if let Some(pattern) = &p.pattern {
            let method = match p.search {
                Search::Leading => "leading",
                Search::First => "first",
                Search::Trailing => "trailing",
                _ => "all",
            };
            let pattern = self.inspected(pattern, 1)?;
            if pattern.varies && by.is_some_and(|b| matches!(b, Operand::Figurative(_))) {
                return self.no("a constant for a text whose length is not known");
            }
            size = pattern.size;
            code = format!("Cobol.{method}({})", pattern.full);
        }
        if let Some(by) = by {
            code += &format!(".by({})", self.inspected(by, size)?.full);
        }
        code += &self.boundaries(&p.region)?;
        Ok(code)
    }

    /// The end of the name of the method for several phrases.
    fn in_turn(&self) -> &'static str {
        if self.ir.rules.inspects_by_phrase { "ByPhrase" } else { "" }
    }

    fn boundaries(&mut self, region: &Region) -> Result<String> {
        let mut code = String::new();
        for (method, o) in [("before", &region.before), ("after", &region.after)] {
            if let Some(o) = o {
                code += &format!(".{method}({})", self.inspected(o, 1)?.full);
            }
        }
        Ok(code)
    }

    fn tally(&mut self, item: &Operand, phrases: &[(Phrase, Place)]) -> Result<()> {
        let is_cleared = std::mem::take(&mut self.method.is_cleared);
        let text = self.inspected(item, 1)?;
        let item_name = match item {
            Operand::Item(p) => p.name.clone(),
            _ => "the result of the function".into(),
        };
        // What the phrases use is read before any counter is set.
        let mut sources = Vec::new();
        operand(item, &mut sources);
        phrases.iter().for_each(|(p, _)| phrase(p, &mut sources));
        let is_simple = phrases.len() == 1
            || (are_separate(phrases.iter().map(|p| &p.0)) && !phrases.iter().any(|p| sources.iter().any(|x| self.can_overlap(&p.1, x))));
        let mut counts: Vec<String> = Vec::new();
        if is_simple {
            for (p, _) in phrases {
                counts.push(self.count(&text, p, &item_name)?);
            }
        } else {
            let all = phrases.iter().map(|(p, _)| self.searched(p, None)).collect::<Result<Vec<_>>>()?;
            let name = self.method.names.add("counts");
            self.method.line(format!("int[] {name} = Cobol.tally{}({}{}, {});", self.in_turn(), text.full, self.name_argument(&item_name), all.join(", ")));
            counts.extend((0..phrases.len()).map(|i| format!("{name}[{i}]")));
        }
        // A count which is not known where it ends can end the program, before the counter is read.
        if self.tracks_unknown() {
            for code in counts.iter_mut() {
                let name = self.method.names.add("count");
                self.method.line(format!("int {name} = {code};"));
                *code = name;
            }
        }
        // Those for the same counter are one sum.
        let mut sums: Vec<(String, String, &Place)> = Vec::new();
        for (code, (_, to)) in counts.into_iter().zip(phrases) {
            let path = self.path(to)?;
            match sums.last_mut().filter(|l| l.0 == path) {
                Some(last) => last.1 += &format!(" + {code}"),
                None => sums.push((path, code, to)),
            }
        }
        for (_, code, to) in sums {
            let line = if is_cleared {
                self.counted(Num::new(code, ADDITIVE, Type::Int, text.size as u128, 0, false), to)?
            } else {
                self.counted_on(&code, text.size, to)?
            };
            self.method.line(line);
        }
        Ok(())
    }

    /// What a single phrase counts.
    fn count(&mut self, text: &Text, p: &Phrase, name: &str) -> Result<String> {
        let Some(pattern) = &p.pattern else {
            // How far it is to the first space: a usual way to find a length.
            let is_to_space = p.region.before.as_ref().is_some_and(is_space) && p.region.after.is_none();
            let source = if is_to_space { &text.code } else { &text.full };
            return Ok(format!("{}.length()", self.region(source, &p.region, name)?));
        };
        // TRAILING looks at the end, where the spaces count.
        let source = if p.search != Search::Trailing && has_no_space(pattern) && ignores_spaces(&p.region) { &text.code } else { &text.full };
        let method = match p.search {
            Search::Leading => "countLeading",
            Search::Trailing => "countTrailing",
            _ => "count",
        };
        Ok(format!("Cobol.{method}({}, {}{})", self.region(source, &p.region, name)?, self.inspected(pattern, 1)?.full, self.name_argument(name)))
    }

    /// Writes the statement which puts a text back into the item it is from.
    fn put_back(&mut self, code: String, can_end_with_space: bool, item: &Place, size: usize) -> Result<()> {
        self.note_numbers(item);
        let line = if self.is_wide {
            self.put_wide(&code, item)?
        } else if let Some((text, setter, picture)) = self.signed_field(item)? {
            format!("{setter}Cobol.putDigits({text}, {code}, {picture}, {}))", crate::encoded::quoted_text(&item.name))
        } else if item.part.is_some() || item.cut.is_some() {
            self.moved_text(Text::known(code, size), item)?
        } else if can_end_with_space && !self.is_group(item) && number_of(item).is_none() {
            self.put_bytes(item, &format!("Cobol.strip({code})"))?
        } else {
            self.put_bytes(item, &code)?
        };
        let before = self.before_put_back(item)?;
        self.method.line(line + ";");
        if let Some(before) = before {
            self.method.line(format!("Cobol.putBack({before});"));
        }
        Ok(())
    }

    fn replace(&mut self, item: &Place, phrases: &[(Phrase, Operand)]) -> Result<()> {
        let text = self.inspected(&Operand::Item(item.clone()), 1)?;
        let all = phrases.iter().map(|(p, by)| self.searched(p, Some(by))).collect::<Result<Vec<_>>>()?;
        let code = format!(
            "Cobol.replacing{}({}{}, {})",
            if phrases.len() > 1 { self.in_turn() } else { "" },
            text.full,
            self.name_argument(&item.name),
            all.join(", ")
        );
        let is_plain = |pairs: &Vec<(Vec<u8>, Vec<u8>)>| !self.is_wide || pairs.iter().all(|(p, by)| p.is_ascii() && by.is_ascii());
        let Some(pairs) = constant_pairs(phrases).filter(|pairs| !self.tracks_unknown() && is_plain(pairs)) else {
            return self.put_back(code, true, item, text.size);
        };
        // For ALL Java has a method itself.
        let has_space = |t: &[u8]| t.contains(&b' ');
        let calls: String = pairs.iter().map(|(p, by)| format!(".replace({}, {})", quoted(p), quoted(by))).collect();
        let needs_spaces = pairs.iter().any(|(p, _)| has_space(p));
        let keeps_spaces = needs_spaces && !pairs.iter().any(|(p, _)| p == b" ");
        let source = if needs_spaces { text.full } else { text.code };
        self.put_back(source + &calls, keeps_spaces || pairs.iter().any(|(_, by)| has_space(by)), item, text.size)
    }

    fn convert(&mut self, item: &Place, from: &Operand, to: &Operand, region: &Region) -> Result<()> {
        let text = self.inspected(&Operand::Item(item.clone()), 1)?;
        let from_text = self.inspected(from, 1)?;
        if from_text.varies && matches!(to, Operand::Figurative(_)) {
            return self.no("a constant for a text whose length is not known");
        }
        let to_text = self.inspected(to, from_text.size)?;
        let (a, b) = (constant(from, 1), constant(to, from_text.size));
        let needs_spaces = !has_no_space(from) || !ignores_spaces(region);
        let can_end_with_space = needs_spaces || b.as_ref().is_none_or(|t| t.contains(&b' '));
        let source = if needs_spaces { text.full } else { text.code };
        let letters = |first: u8| Some((first..first + 26).collect::<Vec<u8>>());
        let boundaries = self.boundaries(region)?;
        let code = if !boundaries.is_empty() {
            format!("Cobol.convert({source}, {}, {}, Cobol.characters(){boundaries}{})", from_text.full, to_text.full, self.name_argument(&item.name))
        } else if (&a, &b) == (&letters(b'a'), &letters(b'A')) {
            format!("Cobol.upperCase({source})")
        } else if (&a, &b) == (&letters(b'A'), &letters(b'a')) {
            format!("Cobol.lowerCase({source})")
        } else {
            format!("Cobol.convert({source}, {}, {})", from_text.full, to_text.full)
        };
        self.put_back(code, can_end_with_space, item, text.size)
    }

    // -- ACCEPT --------------------------------------------------------------

    pub fn accept(&mut self, s: &Rc<Tree>) -> Result<()> {
        let [Operation::Accept { to, from }] = self.operations(s)[..] else {
            if let [Operation::AcceptOnScreen(_)] = self.operations(s)[..] {
                return self.no("ACCEPT on the screen");
            }
            return unsupported(s);
        };
        // [MF] A record without an address is told before the input is read, also at its end.
        if matches!(from, Input::Line | Input::File(_)) && self.ir.rules.pointers == cobaltite_ir::Pointers::MicroFocus && !self.is_method() {
            self.check_storage_of(to)?;
        }
        let code = match from {
            Input::Line if self.ir.rules.accepts_numbers => self.accept_converted(to)?,
            Input::Line => {
                let size = if number_of(to).is_some() { to.size } else { self.size_of_place(to)? };
                let line = format!("Cobol.accept({size})");
                self.note_numbers(to);
                if number_of(to).is_some() {
                    let name = &to.name;
                    self.note(format!("spaces typed for {name} become zeros here, and other characters end the program"));
                }
                if to.part.is_some() { self.moved_text(Text::known(line, size), to)? } else { self.put_bytes(to, &line)? }
            }
            Input::Records => return self.no("ACCEPT for more than 80 characters"),
            Input::DayOfWeek => self.clock("Cobol.dayOfWeek()", 1, to)?,
            Input::Date => self.clock("Cobol.now(\"yyMMdd\")", 6, to)?,
            Input::LongDate => self.clock("Cobol.now(\"yyyyMMdd\")", 8, to)?,
            Input::Day => self.clock("Cobol.now(\"yyDDD\")", 5, to)?,
            Input::LongDay => self.clock("Cobol.now(\"yyyyDDD\")", 7, to)?,
            Input::Time => self.clock("Cobol.now(\"HHmmssSS\")", 8, to)?,
            Input::EscapeKey => return self.no("ACCEPT FROM ESCAPE KEY"),
            // [MF] INDD (HRCDRHCDIR3O).
            Input::File(file) => {
                let size = if number_of(to).is_some() { to.size } else { self.size_of_place(to)? };
                let before = self.text_of(to)?.full;
                let field = self.to_open(*file)?;
                let name = crate::encoded::quoted_text(&to.name);
                let text = format!("{field}.accept({name}, {before}, {}, {})", self.ir.files[*file].cuts_longer, self.decided_point("UDI078"));
                self.note_numbers(to);
                if to.part.is_some() { self.moved_text(Text::known(text, size), to)? } else { self.put_bytes(to, &text)? }
            }
        };
        self.method.line(code + ";");
        Ok(())
    }

    /// As GnuCOBOL does it: a number can be typed as people write it, and at the
    /// end of the input there is an empty line.
    fn accept_converted(&mut self, to: &Place) -> Result<String> {
        let line = "Cobol.acceptLine()";
        let decimals = match &*to.kind {
            Kind::Number(n) => Some(n.scale.max(0) as u32),
            Kind::Edited(e) if e.is_numeric => Some(e.decimals()),
            _ => None,
        };
        if let Some(decimals) = decimals {
            let is_zoned = number_of(to).is_some_and(|n| matches!(n.repr, Repr::Zoned(_)));
            let line = if is_zoned { format!("Cobol.left({line}, {})", to.size) } else { line.to_string() };
            // It can have any number of digits and decimals.
            let number = Num::new(format!("Cobol.typedNumber({line})"), PRIMARY, Type::Big, u128::MAX, decimals + 1, true);
            let target = self.path(to)?;
            let value = if number_of(to).is_some() { self.stored(number, to, false)? } else { self.edited(number, to) };
            return Ok(assigned(&target, &value));
        }
        let size = self.size_of_place(&Place { cut: None, ..to.clone() })?;
        if !matches!(&*to.kind, Kind::Text) {
            // It is edited, or the end of the line is what fits.
            return self.moved_text(Text::known(line.into(), size), to);
        }
        self.note_numbers(to);
        let line = format!("Cobol.left({line}, {size})");
        if to.part.is_some() || to.cut.is_some() { self.moved_text(Text::known(line, size), to) } else { self.put_bytes(to, &line) }
    }

    /// The date or time, which in COBOL is an integer. The day of the week is
    /// one in Java too, and the others are texts.
    fn clock(&mut self, code: &str, digits: u32, to: &Place) -> Result<String> {
        let is_text = digits > 1;
        let number = if is_text { format!("Integer.parseInt({code})") } else { code.to_string() };
        let number = Num::new(number, PRIMARY, Type::Int, power(digits) - 1, 0, false);
        let is_edited = matches!(&*to.kind, Kind::Edited(e) if e.is_numeric);
        if number_of(to).is_some() || is_edited {
            let target = self.path(to)?;
            let value = if is_edited { self.edited(number, to) } else { self.stored(number, to, false)? };
            return Ok(assigned(&target, &value));
        }
        let code = if is_text { code.to_string() } else { format!("Integer.toString({code})") };
        self.moved_text(Text::known(code, digits as usize), to)
    }
}

/// What to replace by what, if this can be done with one after the other: ALL
/// of some constants, of which none looks for what another one takes or puts
/// there.
fn constant_pairs(phrases: &[(Phrase, Operand)]) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    let pair = |(p, by): &(Phrase, Operand)| {
        let is_all = p.search == Search::All && p.region.before.is_none() && p.region.after.is_none();
        let pattern = constant(p.pattern.as_ref().filter(|_| is_all)?, 1)?;
        let by = constant(by, pattern.len())?;
        (!pattern.is_empty()).then_some((pattern, by))
    };
    let pairs = phrases.iter().map(pair).collect::<Option<Vec<_>>>()?;
    let is_put_before = |i: usize| pairs[..i].iter().any(|(_, by)| *by == pairs[i].0);
    let is_possible = pairs.len() == 1
        || (are_separate(phrases.iter().map(|p| &p.0)) && !(0..pairs.len()).any(is_put_before));
    is_possible.then_some(pairs)
}
