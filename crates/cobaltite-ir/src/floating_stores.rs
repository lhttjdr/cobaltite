//! [MF] Which arithmetic statements can store into a COMP-1 or COMP-2 item. No page tells whether the result is stored as the
//! nearest number of the format or as the cut one, the next towards zero, which is the point UAR001. The example of HRCDRHCDIR8R,
//! `compute numeric-field floating-field = 7.7 + 1`, stores one, so the point is asked only where the two can be told apart
//! (design/mf-directive-values.md, "Stores into COMP-1 and COMP-2").

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Floating, Kind};
use cobaltite_semantics as sem;

use crate::length::Length;
use crate::lower::Lowerer;
use crate::syntax::nodes;
use crate::*;

impl Lowerer<'_> {
    /// Whether the program shows the same with the nearest number and with the cut one, where `value` replaces what is in
    /// `place`, a COMP-1 or COMP-2 item. `has_floating_literal`: whether the statement has such a literal.
    pub(crate) fn stores_alike(&self, value: &Expression, place: &Place, has_floating_literal: bool) -> bool {
        let Kind::Floating(format) = &*place.kind else { return false };
        if has_floating_literal {
            return false;
        }
        // A constant: both numbers are computed.
        if let Some((above, below)) = constant(value) {
            return format.stores_alike(above, below);
        }
        let (integer, fraction) = match format {
            Floating::Short => (7, 6),
            Floating::Long => (15, 15),
            Floating::HexadecimalShort | Floating::HexadecimalLong => return false,
        };
        let Some((largest, decimals)) = largest(value) else { return false };
        let digits = largest.to_string().len();
        // An integer with so many digits is held exactly. Another value is at least one unit of its last decimal away from an
        // integer, which is more than the error of either number: so both have the same digits before the point.
        match decimals {
            0 => digits <= integer,
            _ => digits <= fraction && self.is_moved_without_decimals_only(place),
        }
    }

    /// Whether all that the program does with the item is to change it with MOVE, INITIALIZE and arithmetic statements, and to
    /// move it to fixed-point items without decimals.
    fn is_moved_without_decimals_only(&self, place: &Place) -> bool {
        let (Some(item), Area::Own, None) = (place.item, &place.area, &place.part) else { return false };
        if let Some(&known) = self.moved_without_decimals.borrow().get(&item) {
            return known;
        }
        let found = self.has_no_other_use(item);
        self.moved_without_decimals.borrow_mut().insert(item, found);
        found
    }

    fn has_no_other_use(&self, item: sem::ItemId) -> bool {
        let items = &self.program.items;
        let mut within = vec![item];
        while let Some(parent) = items[within[within.len() - 1]].parent {
            within.push(parent);
        }
        let record = within[within.len() - 1];
        let is_seen_elsewhere = |i: &sem::ItemId| {
            let d = &items[*i];
            d.redefines.is_some() || d.external || d.global || d.is_type() || d.name.is_some() && d.name_node.is_none()
        };
        // An item which redefines one of them, or renames a part of the record, has its bytes too.
        let shares = |(i, d): (usize, &sem::DataItem)| d.redefines.is_some_and(|r| within.contains(&r)) || d.renames.is_some() && self.program.record_of(i) == record;
        if !matches!(items[item].section, sem::Section::WorkingStorage | sem::Section::LocalStorage)
            || within.iter().any(is_seen_elsewhere)
            || items.iter().enumerate().any(shares)
            || self.program.conditions.iter().any(|c| within.contains(&c.item))
        {
            return false;
        }
        let names: Vec<&str> = within.iter().filter_map(|&i| items[i].name.as_deref()).collect();
        let mut known: HashSet<*const _> = HashSet::new();
        for node in within.iter().filter_map(|&i| items[i].name_node.as_ref()) {
            known.extend(node.tokens_after_preprocessing().iter().map(Rc::as_ptr));
        }
        self.uses_without_decimals(&self.program.node, item, &names, &mut |t| _ = known.insert(Rc::as_ptr(t)));
        // Each other place which has one of the names, whatever it is, also in the text of an EXEC statement.
        let all = self.program.node.tokens_after_preprocessing();
        let is_known = |t: &TokenRef| known.contains(&Rc::as_ptr(t)) || t.has_tag(Tag::COMMENT);
        with_name(&all, &names).into_iter().all(|found| all[found].iter().all(is_known))
    }

    /// Tells `found` the names of the item where a statement in `node` changes it, or moves it to items without decimals.
    fn uses_without_decimals(&self, node: &Rc<Tree>, item: sem::ItemId, names: &[&str], found: &mut dyn FnMut(&TokenRef)) {
        let is_name = |n: &Rc<Tree>| matches!(n.name(), Some("identifier" | "qualifiedDataName"));
        let mut uses = Vec::new();
        match node.name().unwrap_or_default() {
            "moveStatement" => {
                let all = nodes(node);
                if let Some((from, to)) = all.split_first().filter(|(from, _)| !matches!(from.name(), Some("corresponding" | "conversion"))) {
                    let is_integer = |p: &Place| p.part.is_none() && matches!(&*p.kind, Kind::Number(n) if n.scale <= 0);
                    if to.iter().all(|t| self.place(t, Length::Sent).is_ok_and(|p| is_integer(&p))) {
                        uses.extend(if from.is_node_named("sending") { nodes(from) } else { vec![from.clone()] });
                    }
                    uses.extend_from_slice(to);
                }
            }
            "computeStatement" => uses.extend(nodes(node).into_iter().take_while(is_name)),
            "addStatement" | "subtractStatement" | "multiplyStatement" | "divideStatement" => {
                uses.extend(node.child_named("giving").iter().flat_map(|g| nodes(g)).filter(is_name));
            }
            "initializeStatement" => uses.extend(nodes(node).into_iter().filter(is_name)),
            _ => {}
        }
        for n in uses {
            let tokens = n.tokens_after_preprocessing();
            // Not where one of the names is in a subscript as well.
            let once = names.iter().all(|name| with_name(&tokens, &[name]).len() <= 1);
            if once && !with_name(&tokens, names).is_empty() && self.place(&n, Length::Sent).is_ok_and(|p| p.item == Some(item) && p.area == Area::Own && p.part.is_none()) {
                tokens.iter().for_each(&mut *found);
            }
        }
        for c in node.children().iter().filter(|c| c.is_node() && !c.is_applied()) {
            self.uses_without_decimals(c, item, names, found);
        }
    }
}

/// The tokens with one of the names, whatever they are, but for literals. A name can be more than one token: `TOTAL2` is `TOTAL` and
/// `2`. As no token tells whether there was a space before it, `TOTAL 2` is taken for the name too, and `TOTAL2` for `TOTAL`: that only
/// asks for the point where it need not.
fn with_name(tokens: &[TokenRef], names: &[&str]) -> Vec<std::ops::Range<usize>> {
    let of_word = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '#' | '@' | '$');
    let is_name = |word: &str| names.iter().any(|n| word.to_lowercase() == n.to_lowercase());
    let is_literal = |text: &str| text.starts_with(['"', '\'']);
    let longest = names.iter().map(|n| n.len()).max().unwrap_or(0);
    let mut found = Vec::new();
    for (i, t) in tokens.iter().enumerate().filter(|(_, t)| !is_literal(t.text())) {
        if t.text().split(|c| !of_word(c)).any(is_name) {
            found.push(i..i + 1);
        }
        let mut word = t.text().rsplit(|c| !of_word(c)).next().unwrap_or_default().to_string();
        for (j, next) in tokens.iter().enumerate().skip(i + 1) {
            let start = next.text().split(|c| !of_word(c)).next().unwrap_or_default();
            if word.is_empty() || start.is_empty() || word.len() >= longest || is_literal(next.text()) {
                break;
            }
            word += start;
            if is_name(&word) {
                found.push(i..j + 1);
            }
            if start.len() < next.text().len() {
                break;
            }
        }
    }
    found
}

/// The value of an expression of fixed-point literals, as a fraction; `None` if something else is in it, or if it is too large
/// to compute it so.
fn constant(e: &Expression) -> Option<(i128, i128)> {
    let (above, below) = match e {
        Expression::Number(n) => match u32::try_from(n.scale) {
            Ok(scale) => (n.value, 10i128.checked_pow(scale)?),
            Err(_) => (n.value.checked_mul(10i128.checked_pow(n.scale.unsigned_abs())?)?, 1),
        },
        Expression::Negate(e) => constant(e).map(|(a, b)| (-a, b))?,
        Expression::Binary { operator, left, right, .. } => {
            let ((a, b), (c, d)) = (constant(left)?, constant(right)?);
            match operator {
                Operator::Add => (a.checked_mul(d)?.checked_add(c.checked_mul(b)?)?, b.checked_mul(d)?),
                Operator::Subtract => (a.checked_mul(d)?.checked_sub(c.checked_mul(b)?)?, b.checked_mul(d)?),
                Operator::Multiply => (a.checked_mul(c)?, b.checked_mul(d)?),
                Operator::Divide if c != 0 => (a.checked_mul(d)?, b.checked_mul(c)?),
                Operator::Divide => return None,
                Operator::Power => {
                    let times = u32::try_from(c).ok().filter(|&n| d == 1 && (n > 0 || a != 0))?;
                    (a.checked_pow(times)?, b.checked_pow(times)?)
                }
            }
        }
        _ => return None,
    };
    let sign = if below < 0 { -1 } else { 1 };
    let common = divisor(above.unsigned_abs(), below.unsigned_abs()) as i128;
    Some((sign * (above / common), sign * (below / common)))
}

/// The greatest common divisor; `b` is not zero.
fn divisor(a: u128, b: u128) -> u128 {
    if a == 0 { b } else { divisor(b % a, a) }
}

/// The largest absolute value which an expression of `+`, `-` and `*` can have by the pictures of its items, as an integer, and
/// the decimals which it has. `None` for others.
fn largest(e: &Expression) -> Option<(i128, u32)> {
    let scaled = |n: i128, by: u32| n.checked_mul(10i128.checked_pow(by)?);
    match e {
        Expression::Number(n) => match u32::try_from(n.scale) {
            Ok(scale) => Some((n.value.abs(), scale)),
            Err(_) => Some((scaled(n.value.abs(), n.scale.unsigned_abs())?, 0)),
        },
        Expression::Item(p) => match &*p.kind {
            // Those which hold more than their picture have the digits of their bytes in the form.
            Kind::Number(n) => {
                let form = n.form();
                Some((10i128.checked_pow(form.integer + form.decimals)? - 1, form.decimals))
            }
            _ => None,
        },
        Expression::Negate(e) => largest(e),
        Expression::Binary { operator, left, right, .. } => {
            let ((a, x), (b, y)) = (largest(left)?, largest(right)?);
            match operator {
                Operator::Add | Operator::Subtract => {
                    let decimals = x.max(y);
                    Some((scaled(a, decimals - x)?.checked_add(scaled(b, decimals - y)?)?, decimals))
                }
                Operator::Multiply => Some((a.checked_mul(b)?, x + y)),
                Operator::Divide | Operator::Power => None,
            }
        }
        _ => None,
    }
}
