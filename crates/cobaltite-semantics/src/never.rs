//! Statements in a branch which is never taken, by a condition on literals and constants.
//! cobc 3.2 only warns about a name which is not defined in such a statement. That holds
//! for the statements directly in the branch, with their conditions, and not for those in
//! them: measured with cobc 3.2.

use std::cmp::Ordering;
use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::{counts, is_word, text_of};

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Number(i128),
    Text(String),
}

/// Whether the statement around `node` is directly in a branch which is never taken.
/// `constant` gives the source text of the value of a constant, by its name in upper case.
pub(crate) fn is_never_executed(node: &Rc<Tree>, constant: &dyn Fn(&str) -> Option<String>) -> bool {
    let mut statement = node.parent();
    while let Some(s) = statement.as_ref().filter(|s| !s.is_node_named("statement")) {
        statement = s.parent();
    }
    let Some(statement) = statement else { return false };
    let Some(nested) = statement.parent().filter(|p| p.is_node_named("nestedStatements")) else { return false };
    let Some(branch) = nested.parent() else { return false };
    let Some(owner) = branch.parent() else { return false };
    if owner.is_node_named("ifStatement") {
        let Some(condition) = owner.child_named("condition") else { return false };
        let truth = truth(&condition, constant);
        return match () {
            _ if branch.is_node_named("thenBranch") => truth == Some(false),
            _ if branch.is_node_named("elseBranch") => truth == Some(true),
            _ => false,
        };
    }
    if owner.is_node_named("evaluateStatement") && branch.is_node_named("when") {
        // EVALUATE TRUE or FALSE, with one condition after WHEN. A WHEN before it without
        // statements of its own would lead to the same ones.
        let subjects = owner.children_named("subject");
        let [subject] = subjects.as_slice() else { return false };
        let Some(wanted) = subject.child_named("condition").and_then(|c| match c.children().iter().filter(|c| !c.is_token()).collect::<Vec<_>>().as_slice() {
            [only] if only.is_node_named("true") => Some(true),
            [only] if only.is_node_named("false") => Some(false),
            _ => None,
        }) else {
            return false;
        };
        let whens = owner.children_named("when");
        let Some(at) = whens.iter().position(|w| Rc::ptr_eq(w, &branch)) else { return false };
        if at > 0 && whens[at - 1].child_named("nestedStatements").is_none() {
            return false;
        }
        let objects = branch.children_named("object");
        let [object] = objects.as_slice() else { return false };
        let Some(condition) = object.child_named("condition") else { return false };
        return truth(&condition, constant).is_some_and(|t| t != wanted);
    }
    false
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
