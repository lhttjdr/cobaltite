//! Where cobc 3.2 only warns about a name which is not defined: after a condition on
//! literals and constants. It keeps a flag for that while it reads a sentence, which works
//! so by measurements with cobc 3.2:
//!
//! - A sentence starts without it.
//! - The condition of an `IF` sets it if it is never true, and clears it otherwise. `ELSE`
//!   sets it if that condition is always true, and clears it otherwise.
//! - `EVALUATE` clears it. Then each object of a `WHEN` sets it if it is a condition on
//!   constants which never has the value of its subject `TRUE` or `FALSE`, leaves it for
//!   `ANY`, and clears it otherwise. `WHEN OTHER` leaves it.
//! - An `UNTIL` of `PERFORM` sets it if its condition is always true, except `WITH TEST
//!   AFTER`, and leaves it otherwise.
//! - `IF`, `EVALUATE` and `PERFORM` with `UNTIL` count from where they start. An `IF`, and a
//!   `PERFORM` with statements of its own, no longer count where they end; if nothing counts
//!   then, the flag is cleared. An `EVALUATE`, or a `PERFORM` of procedures, counts until the
//!   end of the sentence.
//!
//! So the flag also holds after the statement which set it, and a name in a condition comes
//! before the condition takes effect. `SEARCH ... WHEN` has no effect.

use std::cmp::Ordering;
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::{counts, is_word, text_of};

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Number(i128),
    Text(String),
}

/// Whether cobc only warns about an undefined name at `node`. `constant` gives the source
/// text of the value of a constant, by its name in upper case.
pub(crate) fn is_only_warned(node: &Rc<Tree>, constant: &dyn Fn(&str) -> Option<String>) -> bool {
    let Some(sentence) = node.ancestor("sentence") else { return false };
    let mut walk = Walk { target: node, constant, warns: false, open: 0, performs: Vec::new() };
    walk.visit(&sentence).is_some() && walk.warns
}

struct Walk<'a> {
    target: &'a Rc<Tree>,
    constant: &'a dyn Fn(&str) -> Option<String>,
    warns: bool,
    /// How many statements count, see above.
    open: usize,
    /// For each `PERFORM` which is open: whether it had an `UNTIL`.
    performs: Vec<bool>,
}

impl Walk<'_> {
    /// `Some` once the target is reached, where the walk stops.
    fn visit(&mut self, node: &Rc<Tree>) -> Option<()> {
        if Rc::ptr_eq(node, self.target) {
            return Some(());
        }
        if !node.is_node() {
            return None;
        }
        match node.name() {
            Some("ifStatement") => self.open += 1,
            Some("evaluateStatement") => (self.open, self.warns) = (self.open + 1, false),
            Some("performStatement") => self.performs.push(false),
            Some("elseBranch") => {
                let condition = node.parent().and_then(|p| p.child_named("condition"));
                self.warns = condition.and_then(|c| truth(&c, self.constant)) == Some(true);
            }
            _ => {}
        }
        let mut objects = 0;
        for child in node.children() {
            if self.visit(&child).is_some() {
                return Some(());
            }
            match child.name() {
                Some("condition") if node.is_node_named("ifStatement") => self.warns = truth(&child, self.constant) == Some(false),
                Some("object") if node.is_node_named("when") => {
                    self.object(node, &child, objects);
                    objects += 1;
                }
                Some("until") => self.until(&child),
                _ => {}
            }
        }
        match node.name() {
            Some("ifStatement") => self.close(),
            Some("performStatement") => {
                let had_until = self.performs.pop() == Some(true);
                if had_until && node.child_named("procedureName").is_none() {
                    self.close();
                }
            }
            _ => {}
        }
        None
    }

    fn close(&mut self) {
        self.open = self.open.saturating_sub(1);
        if self.open == 0 {
            self.warns = false;
        }
    }

    /// The object at `index` of a `WHEN`.
    fn object(&mut self, when: &Rc<Tree>, object: &Rc<Tree>, index: usize) {
        if text_of(object).trim().eq_ignore_ascii_case("ANY") {
            return;
        }
        let subject = when.parent().and_then(|e| e.children_named("subject").get(index).cloned());
        let wanted = subject.and_then(|s| boolean(&s));
        let value = object.child_named("condition").and_then(|c| truth(&c, self.constant));
        self.warns = matches!((wanted, value), (Some(w), Some(v)) if w != v);
    }

    fn until(&mut self, until: &Rc<Tree>) {
        if let Some(had) = self.performs.last_mut().filter(|had| !**had) {
            *had = true;
            self.open += 1;
        }
        // TEST AFTER is in the UNTIL phrase, or before VARYING.
        let varying = || std::iter::successors(until.parent(), |p| p.parent()).take(2).find(|p| p.is_node_named("varying"));
        let test = until.child_named("testPosition").or_else(|| varying().and_then(|v| v.child_named("testPosition")));
        let is_after = |t: &Rc<Tree>| t.children().iter().any(|c| c.token().is_some_and(|t| t.text().eq_ignore_ascii_case("AFTER")));
        if !test.is_some_and(|t| is_after(&t)) && until.child_named("condition").and_then(|c| truth(&c, self.constant)) == Some(true) {
            self.warns = true;
        }
    }
}

/// `TRUE` or `FALSE` as the subject of `EVALUATE`.
fn boolean(subject: &Rc<Tree>) -> Option<bool> {
    let condition = subject.child_named("condition")?;
    match condition.children().iter().filter(|c| !c.is_token()).collect::<Vec<_>>().as_slice() {
        [only] if only.is_node_named("true") => Some(true),
        [only] if only.is_node_named("false") => Some(false),
        _ => None,
    }
}

/// What the condition always is, if it only compares integer literals, literals of characters
/// and constants with such values.
fn truth(condition: &Rc<Tree>, constant: &dyn Fn(&str) -> Option<String>) -> Option<bool> {
    let parts: Vec<Rc<Tree>> = condition.children().into_iter().filter(|c| !c.is_token() || c.token().is_some_and(counts)).collect();
    let parts: &[Rc<Tree>] = match parts.as_slice() {
        [open, inner @ .., close] if condition.is_node_named("parenthesizedCondition") && is(open, "(") && is(close, ")") => inner,
        all => all,
    };
    let mut at = 0;
    let value = disjunction(parts, &mut at, constant)?;
    (at == parts.len()).then_some(value)
}

fn is(part: &Tree, word: &str) -> bool {
    part.token().is_some_and(|t| t.text().eq_ignore_ascii_case(word))
}

fn disjunction(parts: &[Rc<Tree>], at: &mut usize, constant: &dyn Fn(&str) -> Option<String>) -> Option<bool> {
    let mut value = conjunction(parts, at, constant)?;
    while parts.get(*at).is_some_and(|p| is(p, "OR")) {
        *at += 1;
        value |= conjunction(parts, at, constant)?;
    }
    Some(value)
}

fn conjunction(parts: &[Rc<Tree>], at: &mut usize, constant: &dyn Fn(&str) -> Option<String>) -> Option<bool> {
    let mut value = negation(parts, at, constant)?;
    while parts.get(*at).is_some_and(|p| is(p, "AND")) {
        *at += 1;
        value &= negation(parts, at, constant)?;
    }
    Some(value)
}

fn negation(parts: &[Rc<Tree>], at: &mut usize, constant: &dyn Fn(&str) -> Option<String>) -> Option<bool> {
    let not = parts.get(*at).is_some_and(|p| is(p, "NOT"));
    *at += usize::from(not);
    let part = parts.get(*at)?;
    *at += 1;
    let value = match part.name() {
        // These are only nodes when they have more than one part.
        Some("parenthesizedCondition" | "disjunction" | "conjunction" | "negation") => truth(part, constant)?,
        Some("relationCondition") => relation(part, constant)?,
        _ => return None,
    };
    Some(value != not)
}

/// A subject and one object, not an abbreviated combination.
fn relation(condition: &Rc<Tree>, constant: &dyn Fn(&str) -> Option<String>) -> Option<bool> {
    let parts: Vec<Rc<Tree>> = condition.children().into_iter().filter(|c| !c.is_token() || c.token().is_some_and(counts)).collect();
    // The NOT of `K NOT < 16` is before the object, and not in its operator.
    let (subject, not, object) = match parts.as_slice() {
        [subject, negation] if negation.is_node_named("abbreviatedNegation") => {
            let inner: Vec<Rc<Tree>> = negation.children().into_iter().filter(|c| !c.is_token() || c.token().is_some_and(counts)).collect();
            match inner.as_slice() {
                [not, object] if is(not, "NOT") => (subject, true, object.clone()),
                _ => return None,
            }
        }
        [subject, object] => (subject, false, object.clone()),
        _ => return None,
    };
    let (Some("relationSubject"), Some("relationObject")) = (subject.name(), object.name()) else { return None };
    let relop = object.child_named("relop")?;
    let operand = object.child_named("operand")?;
    let order = compare(&value(subject, constant)?, &value(&operand, constant)?)?;
    let operator = relop.children().into_iter().find(|c| !c.is_token() && !c.is_node_named("not"))?;
    let holds = match operator.name()? {
        "equalToOp" | "equalsOp" => order == Ordering::Equal,
        "unequalToOp" => order != Ordering::Equal,
        "greaterThanOp" | "exceedsOp" => order == Ordering::Greater,
        "lessThanOp" => order == Ordering::Less,
        "greaterOrEqualOp" => order != Ordering::Less,
        "lessOrEqualOp" => order != Ordering::Greater,
        _ => return None,
    };
    Some(holds ^ relop.child_named("not").is_some() ^ not)
}

fn value(node: &Tree, constant: &dyn Fn(&str) -> Option<String>) -> Option<Value> {
    let text = text_of(node);
    literal(&text).or_else(|| if is_word(&text) { literal(&constant(&text.to_uppercase())?) } else { None })
}

/// An integer, or characters between quotes.
fn literal(text: &str) -> Option<Value> {
    let text = text.trim();
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        return text.parse().ok().map(Value::Number);
    }
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let inner = text.strip_prefix(quote)?.strip_suffix(quote)?;
    let doubled: String = [quote, quote].iter().collect();
    // A quote in it is doubled; one which is not ends the literal.
    (!inner.replace(&doubled, "").contains(quote)).then(|| Value::Text(inner.replace(&doubled, &quote.to_string())))
}

/// Characters are compared with the shorter one filled with spaces.
fn compare(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => Some(a.cmp(b)),
        (Value::Text(a), Value::Text(b)) => {
            let width = a.len().max(b.len());
            Some(format!("{a:width$}").as_bytes().cmp(format!("{b:width$}").as_bytes()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literals() {
        assert_eq!(literal("115"), Some(Value::Number(115)));
        assert_eq!(literal("-3"), Some(Value::Number(-3)));
        assert_eq!(literal("1.5"), None);
        assert_eq!(literal("'A'"), Some(Value::Text("A".into())));
        assert_eq!(literal("\"A\"\"B\""), Some(Value::Text("A\"B".into())));
        assert_eq!(literal("X'41'"), None);
        assert_eq!(compare(&Value::Text("A".into()), &Value::Text("A  ".into())), Some(Ordering::Equal));
        assert_eq!(compare(&Value::Number(1), &Value::Text("1".into())), None);
    }
}
