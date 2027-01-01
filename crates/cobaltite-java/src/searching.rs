//! SEARCH, as the loop which the IR makes of it (`cobaltite-ir/src/searching.rs`). The
//! number of occurrences, and the bounds of SEARCH ALL, are variables of the loop.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Condition, End, Expression, Operation, Place, Relation};

use crate::numbers::Type;
use crate::statements::Reach;
use crate::syntax::{nodes, position, unsupported, upper, Result};
use crate::{key, Translator};

impl<'a> Translator<'a> {
    pub fn search(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let computed: Vec<(&'a Place, &'a Expression)> = self
            .operations(s)
            .into_iter()
            .filter_map(|o| match o {
                Operation::Compute { value, stores, .. } => Some((&stores.first()?.to, value)),
                _ => None,
            })
            .collect();
        for o in self.operations(s) {
            if let Operation::CheckOccurrences { cut, name } = o {
                self.check_counts(name, cut)?;
            }
        }
        let is_all = upper(s).starts_with("SEARCH ALL");
        // The index, and the number of occurrences, or what that is computed from first.
        let (index, highest, counter): (&'a Place, &'a Expression, Option<&'a Place>) = if is_all {
            // The bounds are set first, then the index to the middle.
            let [_, (high, highest), (index, _), ..] = computed[..] else { return unsupported(s) };
            (index, highest, Some(high))
        } else {
            let Ok(Condition::Numbers(Expression::Item(index), Relation::Greater, highest)) = self.condition(s) else {
                return unsupported(s);
            };
            match computed.iter().find(|(to, _)| matches!(highest, Expression::Item(h) if same(h, to))) {
                Some(&(counter, value)) => (index, value, Some(counter)),
                None => (index, highest, None),
            }
        };
        let index_code = self.path(index)?;
        let index_set = self.unset_index_set(index);
        let mut last = self.number(highest)?;
        // A binary number of 4 bytes can be more than an int holds; the index is never above that.
        if last.kind == Type::Big || last.scale != 0 || last.max > u32::MAX as u128 {
            return self.no("SEARCH of a table whose number of occurrences is not an int");
        }
        if last.kind == Type::Long {
            last.code = match last.max > i32::MAX as u128 {
                true => format!("(int) Math.min({}, Integer.MAX_VALUE)", last.code),
                false => format!("(int) {}", last.at(crate::numbers::UNARY)),
            };
        }
        // The variables are declared before the loop, so their names stay taken.
        let reach = if is_all {
            let (low, high) = (self.method.names.add("low"), self.method.names.add("high"));
            self.method.line(format!("int {low} = 1, {high} = {};", last.code));
            self.method.open("while (true)");
            self.method.searches += 1;
            let mut reach = self.at_end(s, &format!("{low} > {high}"))?;
            self.method.line(format!("{index_code} = ({low} + {high}) / 2;"));
            if let Some((set, _)) = &index_set {
                self.method.line(format!("{set} = true;"));
            }
            let Some(when) = s.children_named("when").first().cloned() else { return unsupported(s) };
            self.position = position(&when);
            self.at_part(&when, |t| -> Result<()> {
                for (same, less, descends) in t.keys_compared(&when)? {
                    let differs = t.test(same, true)?.code;
                    let less = t.test(less, false)?.code;
                    let (further, before) = (format!("{low} = {index_code} + 1;"), format!("{high} = {index_code} - 1;"));
                    let (yes, no) = if descends { (before, further) } else { (further, before) };
                    t.method.open(&format!("if ({differs})"));
                    t.method.open(&format!("if ({less})"));
                    t.method.line(yes);
                    t.method.close(" else {");
                    t.method.indent += 1;
                    t.method.line(no);
                    t.method.close("");
                    t.method.line("continue;");
                    t.method.close("");
                }
                Ok(())
            })?;
            reach = reach.or(self.found(&when)?);
            self.method.searches -= 1;
            self.method.close("");
            reach
        } else {
            // SEARCH (format 1, serial) stops before it looks at anything if this call has not SET the index it begins at.
            if let Some((set, name)) = &index_set {
                let table = table_name(s);
                self.method.line(format!(
                    "if (!{set}) throw new IllegalStateException(Cobol.indexNotSet({}, {}));",
                    crate::encoded::quoted_text(name),
                    crate::encoded::quoted_text(&table)
                ));
            }
            // The number of occurrences when the search starts.
            let limit = match counter {
                None => last.code,
                Some(_) => {
                    let name = self.method.names.add("last");
                    self.method.line(format!("int {name} = {};", last.code));
                    name
                }
            };
            self.method.open("while (true)");
            self.method.searches += 1;
            let mut reach = self.at_end(s, &format!("{index_code} > {limit}"))?;
            for w in s.children_named("when") {
                self.position = position(&w);
                self.at_part(&w, |t| -> Result<()> {
                    let test = t.test(t.condition(&w)?, false)?.code;
                    t.method.open(&format!("if ({test})"));
                    Ok(())
                })?;
                reach = reach.or(self.found(&w)?);
                self.method.close("");
            }
            self.position = position(s);
            // The index, and what goes along with it.
            for (to, value) in computed.iter().filter(|(to, _)| !counter.is_some_and(|c| same(c, to))) {
                let code = self.assignment(to, value, false)?;
                self.method.line(code + ";");
                self.mark_index_set(to, value)?;
            }
            self.method.searches -= 1;
            self.method.close("");
            reach
        };
        // Only the statements of the WHEN and of AT END leave the loop.
        Ok(reach)
    }

    /// AT END, when nothing more is to be looked at.
    fn at_end(&mut self, s: &Rc<Tree>, done: &str) -> Result<Reach> {
        self.method.open(&format!("if ({done})"));
        let body = s.child_named("atEnd").and_then(|e| e.child_named("nestedStatements"));
        let reach = self.phrase(body.as_ref());
        let reach = self.leave(reach);
        self.method.close("");
        Ok(reach)
    }

    /// The statements of a WHEN, or NEXT SENTENCE, and then out of the loop.
    fn found(&mut self, when: &Rc<Tree>) -> Result<Reach> {
        let reach = match when.child_named("nestedStatements") {
            Some(body) => self.phrase(Some(&body)),
            None if upper(when).ends_with("SENTENCE") && !self.program.settings_at(when).next_sentence_continues => {
                self.method.skips_sentence = true;
                self.method.line("break sentence;");
                Reach::No
            }
            None => Reach::Yes,
        };
        Ok(self.leave(reach))
    }

    /// Out of the loop, if control comes to the end of what was done in it.
    fn leave(&mut self, reach: Reach) -> Reach {
        if reach != Reach::No {
            self.method.line("break;");
        }
        reach
    }

    /// For each key in the WHEN of SEARCH ALL, from the first one: that it has the value,
    /// that it is less, and whether its values descend.
    fn keys_compared(&self, when: &Rc<Tree>) -> Result<Vec<(&'a Condition, &'a Condition, bool)>> {
        let branches: Vec<(&'a Condition, usize, usize)> = self
            .ends
            .get(&key(&position(when)))
            .into_iter()
            .flatten()
            .filter_map(|e| match e {
                End::Branch { condition, yes, no } => Some((condition, *yes, *no)),
                _ => None,
            })
            .collect();
        let relation = |c: &Condition| match c {
            Condition::Numbers(_, r, _) | Condition::Texts(_, r, _) | Condition::MixedTexts(_, r, _, _) => Some(*r),
            _ => None,
        };
        let same = branches.iter().filter(|b| relation(b.0) == Some(Relation::Equal));
        let less = branches.iter().filter(|b| relation(b.0) == Some(Relation::Less));
        // The block for a key which is less comes after the one for a greater key if the
        // values descend.
        let out: Vec<_> = same.zip(less).map(|(s, l)| (s.0, l.0, l.1 > l.2)).collect();
        if out.is_empty() || out.len() * 2 != branches.len() {
            return unsupported(when);
        }
        Ok(out)
    }
}

/// The same place: for the counters of the IR, which have no name in COBOL.
fn same(a: &Place, b: &Place) -> bool {
    format!("{a:?}") == format!("{b:?}")
}

/// The name of a table as the IR's `Lowerer::name` gives it: the data name without its qualification, which is what the
/// message of an index not SET names.
fn table_name(s: &Tree) -> String {
    let Some(mut node) = s.children_named("identifier").first().cloned() else { return String::new() };
    loop {
        match node.name().unwrap_or_default() {
            "identifier" => {
                let inner: Vec<_> = nodes(&node).into_iter().filter(|c| !c.is_node_named("objectView")).collect();
                match inner.as_slice() {
                    [one] => node = (*one).clone(),
                    _ => break,
                }
            }
            "identifier_format2" => match nodes(&node).into_iter().next() {
                Some(one) => node = one,
                None => break,
            },
            "qualifiedDataName" => match node.child_named("dataName") {
                Some(one) => {
                    node = one;
                    break;
                }
                None => break,
            },
            _ => break,
        }
    }
    upper(&node)
}
