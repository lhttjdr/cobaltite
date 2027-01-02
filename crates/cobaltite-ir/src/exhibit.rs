//! [MF] EXHIBIT (HRLHLHPDF906), lowered to the operations of DISPLAY, so that the interpreter and compiled programs have one form of
//! the values. What the page leaves open and IBM's guide of OS/VS COBOL tells (GC26-3857-3, p. 402 to 405), where the statement comes
//! from, is done by that: the first execution and the columns of an item which has not changed. See design/mf-statements.md.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Decimal, Figurative, Kind};
use cobaltite_semantics as sem;
use sem::Definition;

use crate::conditions::{and, or};
use crate::lower::Lowerer;
use crate::syntax::{error, nodes, parts, text_of, unsupported, Part, Result};
use crate::{Area, Condition, External, FileId, Operand, Operation, Place, Relation};

/// An operand, before anything is shown.
struct Exhibited {
    /// With NAMED, that of an identifier, with the equal sign.
    name: Option<Vec<u8>>,
    value: Operand,
    /// With CHANGED, of an identifier.
    kept: Option<Kept>,
}

/// What CHANGED compares an identifier with.
struct Kept {
    /// Its bytes now.
    now: Place,
    /// Those when the statement was executed last, in the run unit.
    last: Place,
    /// Whether it has changed: 1, in the memory of the program.
    changed: Place,
    /// The columns which its value takes.
    columns: usize,
}

impl Lowerer<'_> {
    pub(crate) fn exhibit(&mut self, s: &Rc<Tree>) -> Result<()> {
        if !self.dialect().exhibit_statement {
            return unsupported(s);
        }
        // [MF] OUTDD names EXHIBIT besides DISPLAY (HRCDRHCDIR4Z).
        let file = self.output_file("EXHIBIT", s)?;
        let (mut is_named, mut is_changed, mut operands) = (false, false, Vec::new());
        for p in parts(s) {
            match p {
                Part::Word(w) if w == "EXHIBIT" => {}
                Part::Word(w) if w == "NAMED" => is_named = true,
                Part::Word(w) if w == "CHANGED" => is_changed = true,
                Part::Word(w) => return error(s, format!("not supported: EXHIBIT with {w}, which the directive MS has (HRLHLHDMSO01U911), not yet")),
                Part::Node(n) if matches!(n.name(), Some("identifier" | "literal")) => operands.push(n),
                Part::Node(n) => return error(&n, "not supported: a position in EXHIBIT, which the directive MS has (HRLHLHDMSO01U911), not yet"),
            }
        }
        // "An EXHIBIT statement with neither the CHANGED nor the NAMED option behaves as if the NAMED option were specified"
        // (HRLHLHDMSO01U911).
        is_named |= self.program.settings.ms && !is_changed;
        if is_changed && self.is_method() {
            return error(s, "not supported: EXHIBIT CHANGED in a method, not yet; HRLHLHPDF906 does not have it in class programs of managed code");
        }
        let mut all = Vec::new();
        for n in &operands {
            all.push(match n.name() {
                Some("literal") => Exhibited { name: None, value: self.exhibited_literal(n)?, kept: None },
                _ => self.exhibited_identifier(n, is_named)?,
            });
        }
        if !is_changed {
            let mut items = Vec::new();
            for (i, x) in all.into_iter().enumerate() {
                if i > 0 {
                    items.push(blanks(1));
                }
                items.extend(x.name.map(Operand::Text));
                items.push(x.value);
            }
            self.add(Operation::Display { items, newline: true, to_errors: false, file }, s);
            return Ok(());
        }
        self.exhibit_changed(all, &operands, is_named, file, s)
    }

    /// "Each literal can be any figurative constant other than ALL", and "if the literal is numeric, it must be an unsigned
    /// integer" (HRLHLHPDF906).
    fn exhibited_literal(&self, node: &Rc<Tree>) -> Result<Operand> {
        let text = text_of(node);
        let is_numeric = text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | ','));
        if is_numeric && !text.bytes().all(|b| b.is_ascii_digit()) {
            return error(node, format!("{text} in EXHIBIT is not an unsigned integer, which a numeric literal there has to be (HRLHLHPDF906)"));
        }
        let shown = self.shown_literal(node)?;
        match shown {
            Operand::Figurative(Figurative::All(_) | Figurative::AllNational(_)) => {
                error(node, format!("{text} in EXHIBIT, where a literal can be any figurative constant but ALL (HRLHLHPDF906)"))
            }
            shown => Ok(shown),
        }
    }

    fn exhibited_identifier(&mut self, node: &Rc<Tree>, is_named: bool) -> Result<Exhibited> {
        let value = self.displayed(node)?;
        let place = match &value {
            Operand::Item(place) => place.clone(),
            // A level 78, which stands for its literal.
            Operand::Text(_) | Operand::National(_) if self.constant_in_exhibit(node)? => return Ok(Exhibited { name: None, value, kept: None }),
            _ => return error(node, format!("not supported: {} in EXHIBIT, which has identifiers and literals (HRLHLHPDF906)", text_of(node))),
        };
        // The page has only TALLY and RETURN-CODE; the program of the tutorial has the two of JSON (omh1742952288002).
        let is_register = place.item.is_none();
        if is_register && !matches!(place.name.as_str(), "RETURN-CODE" | "TALLY" | "JSON-CODE" | "JSON-STATUS") {
            return error(node, format!("{} in EXHIBIT: of the special registers only TALLY and RETURN-CODE can be used (HRLHLHPDF906)", text_of(node)));
        }
        let name = match (is_named, is_register) {
            (false, _) => None,
            (true, true) => Some(place.name.clone()),
            (true, false) => Some(self.name_in_exhibit(node)?),
        };
        let name = match name {
            None => None,
            Some(name) => {
                let text = format!("{name} = ");
                let bytes = self.bytes_of_name(&text, "EXHIBIT of", node)?;
                Some(if text.is_ascii() { bytes.into_iter().map(cobaltite_runtime::charset::local).collect() } else { bytes })
            }
        };
        Ok(Exhibited { name, value, kept: None })
    }

    /// Whether the word is a constant (level 78), and one which a literal of EXHIBIT can be: a number is an unsigned integer.
    fn constant_in_exhibit(&self, node: &Rc<Tree>) -> Result<bool> {
        match self.value(node)? {
            crate::operands::Value::Operand(Operand::Number(n, _)) if n.scale > 0 || n.value < 0 => {
                error(node, format!("{} in EXHIBIT is not an unsigned integer, which a numeric literal there has to be (HRLHLHPDF906)", text_of(node)))
            }
            crate::operands::Value::Operand(Operand::Number(..) | Operand::Text(_) | Operand::National(_)) => Ok(!node_has_function(node)),
            _ => Ok(false),
        }
    }

    /// The name which NAMED shows, "including any qualifiers and subscripts" (HRLHLHPDF906), in upper case. For `TOWN OF
    /// COBOL-STRUCTURE` it is `TOWN OF POSTALADDRESS OF COBOL-STRUCTURE`, all its groups (the picture of urd1742952287901).
    fn name_in_exhibit(&self, node: &Rc<Tree>) -> Result<String> {
        let name = self.name(node)?;
        let Some(sem::Target { program, definition: Definition::Item(id) }) = self.resolved(&name.node)? else { return unsupported(node) };
        if !name.subscripts.is_empty() || name.modifier.is_some() {
            let place = format!("not supported: EXHIBIT NAMED {}, as the form of its name is not known", text_of(node));
            return error(node, crate::syntax::refused_point(cobaltite_rules::unspecified::registry().decide("URR066", &self.program.settings.rules.unspecified), &place));
        }
        let Some((_, there)) = self.around(program) else { return unsupported(node) };
        let items = &there.program.items;
        let word = |i: sem::ItemId| items[i].name.as_ref().map(|n| n.to_uppercase());
        let groups: Vec<String> = std::iter::successors(items[id].parent, |&i| items[i].parent).filter_map(word).collect();
        let is_qualified = self.program.references.iter().any(|r| Rc::ptr_eq(&r.node, &name.node) && !r.qualifiers.is_empty());
        let shown: String = std::iter::once(word(id).unwrap_or_default()).chain(groups.iter().cloned()).collect::<Vec<_>>().join(" OF ");
        if !groups.is_empty() && !is_qualified {
            let place = format!("not supported: EXHIBIT NAMED {}, which is in a group and is not qualified: whether {shown} is shown is not known", text_of(node));
            self.decide("URR065", &place).or_else(|text| error(node, text))?;
        }
        Ok(shown)
    }

    /// EXHIBIT CHANGED: what each identifier had when the statement was executed last is in a record of the run unit, which has a
    /// name of its own, so that a CANCEL does not forget that the statement was executed.
    fn exhibit_changed(&mut self, mut all: Vec<Exhibited>, operands: &[Rc<Tree>], is_named: bool, file: Option<(FileId, usize)>, s: &Rc<Tree>) -> Result<()> {
        let own = self.externals.len();
        let programs: Vec<&str> = self.outwards().map(|l| l.program.name.as_str()).collect();
        let name = format!("EXHIBIT CHANGED {own} OF {}", programs.join(" OF "));
        // Its name is that of no other.
        let of_run = |name: &str, address: usize, size: usize| Place { area: Area::External(crate::ExternalId { own, first: own }), size, kind: Rc::new(Kind::Text), ..crate::lower::hidden(name, address, 4) };
        let mut size = 1;
        let mut wrong = None;
        for (x, node) in all.iter_mut().zip(operands) {
            let Operand::Item(place) = &x.value else { continue };
            if !node.is_node_named("identifier") {
                continue;
            }
            if place.varies() || matches!(*place.kind, Kind::Bits(_)) {
                wrong = Some(error(node, format!("not supported: EXHIBIT CHANGED of {}, as its length is only known when it is executed, or it is of bits, not yet", place.name)));
                break;
            }
            let Some(columns) = self.columns_shown(place) else {
                wrong = Some(unsupported(node));
                break;
            };
            let now = Place { kind: Rc::new(Kind::Text), ..place.clone() };
            let last = of_run("the value shown last", size, place.size);
            size += place.size;
            let changed = self.temporary("whether it has changed", 1, crate::lower::Lifetime::Program);
            x.kept = Some(Kept { now, last, changed, columns });
        }
        if let Some(wrong) = wrong {
            return wrong;
        }
        let executed = of_run("whether EXHIBIT was executed", 0, 1);
        self.externals.push(External { external_name: name.clone(), name, size, of_file: false, first: 0, nulls: Vec::new() });
        let here = self.temporary("whether EXHIBIT was executed since the program is in its initial state", 1, crate::lower::Lifetime::Program);
        let is_on = |p: &Place| Condition::Texts(Operand::Item(p.clone()), Relation::Equal, Operand::Text(b"1".to_vec()));
        let set = |p: &Place, on: bool| Operation::Move { from: Operand::Text(if on { b"1".to_vec() } else { b"0".to_vec() }), to: vec![p.clone()] };
        let is_off = |p: &Place| Condition::Not(Box::new(is_on(p)));

        let place = "not supported: EXHIBIT CHANGED which was executed before its program was canceled, or the INITIAL program called again: \
                     whether it compares with the values of before is not known";
        if let Err(text) = self.decide("URR067", place) {
            self.when(and(is_on(&executed), is_off(&here)), s, |l| l.add(Operation::Fail(text), s));
        }
        self.add(set(&here, true), s);
        // All of them first, as a wrong subscript ends the program before anything is shown.
        for k in all.iter().filter_map(|x| x.kept.as_ref()) {
            let (now, last) = (Operand::Item(k.now.clone()), Operand::Item(k.last.clone()));
            let changed = or(is_off(&executed), Condition::Texts(now.clone(), Relation::NotEqual, last));
            let keep = Operation::Move { from: now, to: vec![k.last.clone()] };
            self.choose(changed, s, |l| {
                l.add(keep, s);
                l.add(set(&k.changed, true), s);
            }, |l| l.add(set(&k.changed, false), s));
        }
        self.add(set(&executed, true), s);
        let show = |items: Vec<Operand>, newline: bool| Operation::Display { items, newline, to_errors: false, file };
        if !is_named {
            for (i, x) in all.into_iter().enumerate() {
                let between = (i > 0).then(|| blanks(1));
                let with = |value: Operand| show(between.iter().cloned().chain([value]).collect(), false);
                match x.kept {
                    None => self.add(with(x.value), s),
                    Some(k) => self.choose(is_on(&k.changed), s, |l| l.add(with(x.value), s), |l| l.add(with(blanks(k.columns)), s)),
                }
            }
            self.add(show(Vec::new(), true), s);
            return Ok(());
        }
        // Whether something is on the line already.
        let line = self.temporary("whether EXHIBIT has shown something", 1, crate::lower::Lifetime::Program);
        self.add(set(&line, false), s);
        let mut has_literal = false;
        for x in all {
            let always = x.kept.is_none();
            let items: Vec<Operand> = x.name.map(Operand::Text).into_iter().chain([x.value]).collect();
            let body = |l: &mut Self| {
                match has_literal {
                    true => l.add(show(vec![blanks(1)], false), s),
                    false => l.when(is_on(&line), s, |l| l.add(show(vec![blanks(1)], false), s)),
                }
                l.add(show(items, false), s);
                l.add(set(&line, true), s);
            };
            match x.kept {
                None => body(self),
                Some(k) => self.when(is_on(&k.changed), s, body),
            }
            has_literal |= always;
        }
        match has_literal {
            true => self.add(show(Vec::new(), true), s),
            // "display of a blank line is suppressed" (HRLHLHPDF906).
            false => self.when(is_on(&line), s, |l| l.add(show(Vec::new(), true), s)),
        }
        Ok(())
    }

    /// How many columns DISPLAY takes for an item, whatever its value: "the positions reserved for a given operand are blank when the
    /// value of the operand has not changed" (GC26-3857-3, p. 403).
    fn columns_shown(&self, place: &Place) -> Option<usize> {
        let mut bytes = vec![b' '; place.size];
        match &*place.kind {
            Kind::Number(n) => drop(n.put(&mut bytes, Decimal::new(0, 0), false, false)),
            Kind::Text => return Some(place.size),
            _ => bytes.fill(0),
        }
        cobaltite_runtime::statements::displayed_item(crate::style(&self.rules), &place.kind, &bytes, false).ok().map(|shown| shown.len())
    }
}

fn blanks(n: usize) -> Operand {
    Operand::Text(vec![cobaltite_runtime::charset::local(b' '); n])
}

/// Whether an identifier is a function, whose value is no constant.
fn node_has_function(node: &Rc<Tree>) -> bool {
    let mut stack = vec![node.clone()];
    while let Some(n) = stack.pop() {
        if n.name().is_some_and(|name| name.to_lowercase().contains("function")) {
            return true;
        }
        stack.extend(nodes(&n));
    }
    false
}
