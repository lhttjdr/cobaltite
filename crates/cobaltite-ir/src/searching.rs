//! SEARCH, as the loop which it is.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::OccursCount;
use cobaltite_runtime::{Decimal, Kind};
use cobaltite_semantics::{Definition, ItemId, ProgramId, Target};

use crate::conditions::Plan;
use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::binary;
use crate::statements::{part, Context};
use crate::syntax::{error, parts, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

/// The table which is searched.
struct Table {
    program: ProgramId,
    id: ItemId,
    node: Rc<Tree>,
    /// Its first index.
    index: Place,
    /// The highest occurrence number: the maximum, or the item which has it.
    highest: Expression,
    /// The number of occurrences, where a wrong one ends the run before anything is looked for.
    checked: Option<Cut>,
}

impl Lowerer<'_> {
    pub fn search(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut is_all, mut table, mut varying) = (false, None, None);
        for p in parts(s) {
            match p {
                Part::Word(w) if matches!(w.as_str(), "SEARCH" | "VARYING") => {}
                Part::Word(w) if w == "ALL" => is_all = true,
                Part::Node(n) if n.is_node_named("identifier") && table.is_none() => table = Some(n),
                Part::Node(n) if n.is_node_named("identifier") => varying = Some(n),
                Part::Node(n) if matches!(n.name(), Some("atEnd" | "when" | "end")) => {}
                _ => return unsupported(s),
            }
        }
        let Some(table) = table else { return unsupported(s) };
        let mut table = self.searched(&table)?;
        if let Some(cut) = table.checked.take() {
            self.add(Operation::CheckOccurrences { cut, name: upper(&table.node) }, s);
        }
        if is_all { self.search_sorted(s, table, context) } else { self.search_in_turn(s, table, varying, context) }
    }

    fn searched(&self, node: &Rc<Tree>) -> Result<Table> {
        let name = self.name(node)?;
        if !name.subscripts.is_empty() || name.modifier.is_some() {
            return error(node, "SEARCH needs the name of a table alone, without subscripts");
        }
        let node = name.node;
        let not_a_table = || error(&node, format!("{} is not a table", upper(&node)));
        let Some(Target { program, definition: Definition::Item(id) }) = self.resolved(&node)? else {
            return not_a_table();
        };
        let Some((up, owner)) = self.around(program) else { return unsupported(&node) };
        let Some(occurs) = owner.program.items[id].occurs else { return not_a_table() };
        let Some(first) = owner.program.indexes.iter().position(|x| x.item == id) else {
            return error(&node, format!("{} has no index, which SEARCH needs", upper(&node)));
        };
        let mut checked = None;
        let highest = match occurs.variable {
            true => {
                let mut cut = owner.cut_of(id, id, &node)?;
                if let Expression::Item(count) = cut.count {
                    cut.count = Expression::Item(self.seen(count, up));
                }
                let highest = cut.count.clone();
                checked = Some(cut).filter(|_| self.rules.occurs_count != OccursCount::UpToMaximum);
                highest
            }
            false => number(owner.layout(id, &node)?.occurrences),
        };
        let index = self.index_of(program, first, &node)?;
        Ok(Table { program, id, node, index, highest, checked })
    }

    pub(crate) fn index_of(&self, program: ProgramId, index: usize, node: &Tree) -> Result<Place> {
        let place = self.place_in(Some(Target { program, definition: Definition::Index(index) }), node, Vec::new(), Length::Sent)?;
        let (_, owner) = self.around(program).expect("the table was found there");
        Ok(Place { name: owner.program.indexes[index].name.to_uppercase(), ..place })
    }

    /// From where the index is.
    fn search_in_turn(&mut self, s: &Rc<Tree>, table: Table, varying: Option<Rc<Tree>>, context: Context) -> Result<()> {
        let mut index = table.index.clone();
        // What goes along with the index.
        let mut other = None;
        if let Some(node) = varying {
            let name = self.name(&node)?;
            match self.resolved(&name.node)? {
                Some(Target { program, definition: Definition::Index(i) })
                    if program == table.program
                        && self.around(program).is_some_and(|(_, o)| o.program.indexes[i].item == table.id) =>
                {
                    index = self.index_of(program, i, &name.node)?;
                }
                _ => {
                    let place = self.place(&node, Length::Sent)?;
                    if !matches!(&*place.kind, Kind::Number(n) if n.scale == 0) {
                        return error(&node, format!("{} is not an integer", place.name));
                    }
                    if matches!(&table.highest, Expression::Item(p) if p.item.is_some() && (p.area, p.item) == (place.area, place.item)) {
                        return error(&node, format!("not supported: VARYING {}, which has the number of occurrences", place.name));
                    }
                    other = Some(place);
                }
            }
        }
        let highest = match table.highest {
            Expression::Item(_) => {
                let highest = self.counter("(occurrences)", 9, crate::lower::Lifetime::Statement);
                self.assign(highest.clone(), table.highest, s);
                Expression::Item(highest)
            }
            number => number,
        };
        // SEARCH (format 1, serial) stops before it looks at anything if this call has not SET the index it begins at.
        if let Some((name, flag, owner)) = self.unset_of_place(&index) {
            let table_name = upper(&table.node);
            let flag_place = self.flag_place(&name, flag, owner);
            let fail = self.block();
            let good = self.block();
            // The byte is 0 before X is SET in this call and "1" after: it is not "1".
            let condition = Condition::Texts(Operand::Item(flag_place), Relation::NotEqual, Operand::Text(vec![b'1']));
            self.end(End::Branch { condition, yes: fail, no: good }, s, good);
            self.current = fail;
            self.add(Operation::Fail(cobaltite_runtime::statements::index_not_set(&name, Some(&table_name))), s);
            self.end(End::Jump(good), s, good);
        }
        let (after, at_end, test, first) = (self.block(), self.block(), self.block(), self.block());
        self.end(End::Jump(test), s, test);
        let condition = Condition::Numbers(Expression::Item(index.clone()), Relation::Greater, highest);
        self.end(End::Branch { condition, yes: at_end, no: first }, s, first);
        for w in s.children_named("when").iter() {
            // [MF] An external floating-point item in the WHEN of SEARCH (HRLHLHPDFC01): slice 2.
            let condition_node = part(w, "condition")?;
            if let Some(name) = self.external_float_mentioned(&condition_node) {
                return error(&condition_node, format!("not yet: SEARCH with the external floating-point item {name} (HRLHLHPDFC01)"));
            }
            // To find everything which is not supported.
            let plan = match part(w, "condition").and_then(|c| self.condition_shape(&c)) {
                Ok(shape) => self.plan_of(shape),
                Err(e) => {
                    self.fail(e);
                    Plan::One(Condition::Always(true))
                }
            };
            let (yes, no) = (self.block(), self.block());
            self.compile_plan(plan, yes, no, yes, w)?;
            self.current = yes;
            self.found(w, after, context);
            self.current = no;
        }
        let next = binary(Operator::Add, Expression::Item(index.clone()), number(1));
        self.assign(index.clone(), next, s);
        if let Some(other) = other {
            let next = match self.rules.sets_varying_to_index {
                true => Expression::Item(index),
                false => binary(Operator::Add, Expression::Item(other.clone()), number(1)),
            };
            self.assign(other, next, s);
        }
        self.end(End::Jump(test), s, at_end);
        self.not_found(s, after, context);
        Ok(())
    }

    /// SEARCH ALL: halves what is left of the table until there is nothing. If
    /// no occurrence is found, the index stays at the last one which was
    /// looked at.
    fn search_sorted(&mut self, s: &Rc<Tree>, table: Table, context: Context) -> Result<()> {
        let whens = s.children_named("when");
        let [when] = whens.as_slice() else { return error(s, "SEARCH ALL can have only one WHEN") };
        let keys = self.compared_keys(&part(when, "condition")?, &table)?;
        let (low, high) = (self.counter("(low)", 9, crate::lower::Lifetime::Statement), self.counter("(high)", 9, crate::lower::Lifetime::Statement));
        self.assign(low.clone(), number(1), s);
        self.assign(high.clone(), table.highest, s);
        let item = |p: &Place| Expression::Item(p.clone());
        let (after, at_end, test) = (self.block(), self.block(), self.block());
        let (look, further, before) = (self.block(), self.block(), self.block());
        self.end(End::Jump(test), s, test);
        let condition = Condition::Numbers(item(&low), Relation::Greater, item(&high));
        self.end(End::Branch { condition, yes: at_end, no: look }, s, look);
        let middle = binary(Operator::Divide, binary(Operator::Add, item(&low), item(&high)), number(2));
        self.assign(table.index.clone(), middle, s);
        for (same, less, descends) in keys {
            let (yes, no) = (self.block(), self.block());
            self.end(End::Branch { condition: same, yes, no }, when, no);
            let (yes_then, no_then) = if descends { (before, further) } else { (further, before) };
            self.end(End::Branch { condition: less, yes: yes_then, no: no_then }, when, yes);
        }
        self.found(when, after, context);
        for (start, side, operator) in [(further, low, Operator::Add), (before, high, Operator::Subtract)] {
            self.current = start;
            self.assign(side, binary(operator, item(&table.index), number(1)), s);
            self.end(End::Jump(test), s, at_end);
        }
        self.not_found(s, after, context);
        Ok(())
    }

    /// The statements of a WHEN, or NEXT SENTENCE, or nothing, so that only the index
    /// is set.
    fn found(&mut self, when: &Rc<Tree>, after: BlockId, context: Context) {
        match when.child_named("nestedStatements") {
            None => {
                let continues = self.program.settings_at(when).next_sentence_continues;
                let to = if upper(when).ends_with("SENTENCE") && !continues { context.next_sentence } else { after };
                self.end(End::Jump(to), when, after);
            }
            body => self.body(self.current, body, after, when, context),
        }
    }

    /// In the block for it: AT END, if there is one.
    fn not_found(&mut self, s: &Rc<Tree>, after: BlockId, context: Context) {
        match s.child_named("atEnd").and_then(|e| e.child_named("nestedStatements")) {
            None => self.end(End::Jump(after), s, after),
            body => self.body(self.current, body, after, s, context),
        }
    }

    /// For each key of the table which the WHEN of SEARCH ALL has, from the
    /// first one on: that it has the value, that it is less, and whether its
    /// values descend.
    fn compared_keys(&self, node: &Rc<Tree>, table: &Table) -> Result<Vec<(Condition, Condition, bool)>> {
        let name = upper(&table.node);
        if let Some(item) = self.external_float_mentioned(node) {
            return error(node, format!("not yet: SEARCH with the external floating-point item {item} (HRLHLHPDFC01)"));
        }
        let mut tests = Vec::new();
        split(self.condition(node)?, &mut tests);
        let (_, owner) = self.around(table.program).expect("the table was found there");
        let is_key = |p: &Place, key: ItemId| {
            let is_current = |x: &Subscript| matches!(&x.value, Expression::Item(i) if (i.area, i.address) == (table.index.area, table.index.address));
            p.item == Some(key) && std::ptr::eq(self.owner(p), owner) && p.part.is_none() && p.subscripts.last().is_some_and(is_current)
        };
        let keys = self.keys_of_table(owner, table.id, &table.node)?;
        let mut out: Vec<Option<(Condition, Condition, bool)>> = keys.iter().map(|_| None).collect();
        for test in tests {
            let mut found = None;
            for (i, (key, _, descends)) in keys.iter().enumerate() {
                let less = match &test {
                    Condition::Numbers(a, Relation::Equal, b) => {
                        let is_it = |e: &Expression| matches!(e, Expression::Item(p) if is_key(p, *key));
                        match (is_it(a), is_it(b)) {
                            (true, false) => Condition::Numbers(a.clone(), Relation::Less, b.clone()),
                            (false, true) => Condition::Numbers(b.clone(), Relation::Less, a.clone()),
                            _ => continue,
                        }
                    }
                    Condition::Texts(a, Relation::Equal, b) => {
                        let is_it = |o: &Operand| matches!(o, Operand::Item(p) if is_key(p, *key));
                        match (is_it(a), is_it(b)) {
                            (true, false) => Condition::Texts(a.clone(), Relation::Less, b.clone()),
                            (false, true) => Condition::Texts(b.clone(), Relation::Less, a.clone()),
                            _ => continue,
                        }
                    }
                    // [MF] With DBSPACE"MIXED", which does not define comparisons of SEARCH (HRCDRHCDIR2J): they stop the
                    // program where its rules would give another result.
                    Condition::MixedTexts(a, Relation::Equal, b, mixed) => {
                        let is_it = |o: &Operand| matches!(o, Operand::Item(p) if is_key(p, *key));
                        match (is_it(a), is_it(b)) {
                            (true, false) => Condition::MixedTexts(a.clone(), Relation::Less, b.clone(), *mixed),
                            (false, true) => Condition::MixedTexts(b.clone(), Relation::Less, a.clone(), *mixed),
                            _ => continue,
                        }
                    }
                    _ => continue,
                };
                found = Some((i, less, *descends));
            }
            let Some((i, less, descends)) = found else {
                let text = format!("WHEN of SEARCH ALL can only tell which values the keys of {name} have, with {} as the subscript", table.index.name);
                return error(node, text);
            };
            if out[i].replace((test, less, descends)).is_some() {
                return error(node, format!("there are two values for the key {}", upper(&keys[i].1)));
            }
        }
        let count = out.iter().flatten().count();
        if let Some(i) = out[..count].iter().position(Option::is_none) {
            return error(node, format!("SEARCH ALL needs a value for {} as well, which is a key before others", upper(&keys[i].1)));
        }
        Ok(out.into_iter().flatten().collect())
    }

    /// The keys in the description of a table: the item, its name there, and
    /// whether its values descend. The table can be in a TYPEDEF, also of
    /// another program.
    pub fn keys_of_table(&self, owner: &Lowerer, table: ItemId, name: &Rc<Tree>) -> Result<Vec<(ItemId, Rc<Tree>, bool)>> {
        let clause = owner.program.items[table].node.child_named("occursClause");
        let phrases = clause.map_or(Vec::new(), |c| c.children_named("keyIs").to_vec());
        let Some((_, written)) = self.around(owner.origin(table).0) else { return unsupported(name) };
        let mut out = Vec::new();
        for p in phrases {
            for n in p.children_named("qualifiedDataName").iter() {
                let name = written.name(n)?;
                let Some(Target { program, definition: Definition::Item(key) }) = written.resolved(&name.node)? else {
                    return unsupported(n);
                };
                let origin = self.around(program).map(|a| a.1.origin(key));
                let is_it = |&i: &ItemId| Some(owner.origin(i)) == origin && owner.is_below(i, table);
                let Some(key) = (0..owner.program.items.len()).find(is_it) else { return unsupported(n) };
                owner.key_of_table(table, key, &name.node, p.has_child("descending"))?;
                out.push((key, name.node, p.has_child("descending")));
            }
        }
        if out.is_empty() {
            return error(name, format!("there are no keys for {}", upper(name)));
        }
        Ok(out)
    }
}

fn number(n: u64) -> Expression {
    Expression::Number(Decimal::new(n as i128, 0))
}

/// What is joined by AND. Coverage counts no branch of SEARCH, so its simple conditions are in no decision
/// ([`Condition::Observed`]): they are taken as without it.
fn split(condition: Condition, out: &mut Vec<Condition>) {
    match condition {
        Condition::And(a, b) => {
            split(*a, out);
            split(*b, out);
        }
        Condition::Observed { inner, .. } => split(*inner, out),
        other => out.push(other),
    }
}
