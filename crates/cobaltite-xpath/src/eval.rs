//! The evaluator. In [`Mode::Java`] it re-implements the parts of Jaxen 1.1.1
//! used with `KoopaNavigator`, including their quirks; in [`Mode::Standard`]
//! it follows the XPath 1.0 recommendation.

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_core::Data;

use crate::num::{
    format_number, format_xpath_number, java_round, parse_java_double, parse_xpath_number, to_java_int, xpath_round,
};
use crate::parser::{Axis, BinOp, Expr, NodeTest, PathStart, Step};
use crate::{element_name, next_serial, tree_kind, Attribute, Error, Mode, Node, NodeKind, Value};

type Result<T> = std::result::Result<T, Error>;

/// The evaluation context: context node, position and size, plus the
/// semantics to follow.
struct Ctx {
    node: Node,
    pos: usize,
    size: usize,
    mode: Mode,
}

impl Ctx {
    fn java(&self) -> bool {
        self.mode == Mode::Java
    }
}

pub fn evaluate(expr: &Expr, node: Node, mode: Mode) -> Result<Value> {
    // Jaxen's top-level context has position 0; standard processors use 1.
    let pos = if mode == Mode::Java { 0 } else { 1 };
    eval(expr, &Ctx { node, pos, size: 1, mode })
}

// ---------------------------------------------------------------------------
// Conversions (Jaxen's StringFunction / NumberFunction / BooleanFunction)
// ---------------------------------------------------------------------------

/// A single object as Jaxen's comparison code sees it.
enum Item {
    Node(Node),
    Str(Option<String>),
    Num(f64),
    Bool(bool),
}

pub fn node_string(node: &Node, mode: Mode) -> Option<String> {
    match mode {
        Mode::Java => match node {
            Node::Attribute(a) => Some(a.value().to_string()),
            Node::Tree(t) => match tree_kind(t) {
                NodeKind::Text => Some(t.text().to_string()),
                // getElementStringValue / getCommentStringValue return null.
                NodeKind::Element | NodeKind::Comment => None,
                _ => Some(String::new()),
            },
        },
        Mode::Standard => Some(string_value(node)),
    }
}

/// The XPath 1.0 string-value: the text of a text or comment node, the
/// value of an attribute, and for elements (and the root) the concatenated
/// text of all descendant text nodes (comments excluded).
fn string_value(node: &Node) -> String {
    match node {
        Node::Attribute(a) => a.value().to_string(),
        Node::Tree(t) => match tree_kind(t) {
            NodeKind::Text | NodeKind::Comment => t.text().to_string(),
            _ => {
                let mut out = String::new();
                descendant_text(t, &mut out);
                out
            }
        },
    }
}

fn descendant_text(t: &Rc<Tree>, out: &mut String) {
    for c in t.children() {
        match tree_kind(&c) {
            NodeKind::Text => out.push_str(c.text()),
            NodeKind::Comment => {}
            _ => descendant_text(&c, out),
        }
    }
}

fn format(n: f64, mode: Mode) -> String {
    match mode {
        Mode::Java => format_number(n),
        Mode::Standard => format_xpath_number(n),
    }
}

fn parse(s: &str, mode: Mode) -> f64 {
    match mode {
        Mode::Java => parse_java_double(s),
        Mode::Standard => parse_xpath_number(s),
    }
}

pub fn value_string(v: &Value, mode: Mode) -> Option<String> {
    match v {
        Value::NodeSet(nodes) => match nodes.first() {
            None => Some(String::new()),
            Some(n) => node_string(n, mode),
        },
        Value::Number(n) => Some(format(*n, mode)),
        Value::String(s) => Some(s.clone()),
        Value::Boolean(b) => Some(b.to_string()),
        // StringFunction.evaluate(null) falls through to "" (a null String
        // produced by a function, e.g. `string(name(/*))`, is "").
        Value::Null => Some(String::new()),
    }
}

fn parse_opt(s: Option<String>, mode: Mode) -> f64 {
    match s {
        Some(s) => parse(&s, mode),
        None => f64::NAN,
    }
}

pub fn value_number(v: &Value, mode: Mode) -> f64 {
    match v {
        Value::NodeSet(_) => parse_opt(value_string(v, mode), mode),
        Value::Number(n) => *n,
        Value::String(s) => parse(s, mode),
        Value::Boolean(b) => bool_number(*b),
        Value::Null => f64::NAN,
    }
}

pub fn value_boolean(v: &Value) -> bool {
    match v {
        Value::NodeSet(nodes) => !nodes.is_empty(),
        Value::Number(n) => num_boolean(*n),
        Value::String(s) => !s.is_empty(),
        Value::Boolean(b) => *b,
        Value::Null => false,
    }
}

fn bool_number(b: bool) -> f64 {
    if b {
        1.0
    } else {
        0.0
    }
}

fn num_boolean(n: f64) -> bool {
    !(n == 0.0 || n.is_nan())
}

fn item_string(i: &Item) -> Option<String> {
    match i {
        Item::Node(n) => node_string(n, Mode::Java),
        Item::Str(s) => s.clone(),
        Item::Num(n) => Some(format_number(*n)),
        Item::Bool(b) => Some(b.to_string()),
    }
}

/// Jaxen 1.1.1's `NumberFunction.evaluate` only converts elements and
/// attributes; any other node (notably text nodes) gives NaN.
fn item_number(i: &Item) -> f64 {
    match i {
        Item::Node(n) => match n.kind() {
            NodeKind::Element | NodeKind::Attribute => parse_opt(node_string(n, Mode::Java), Mode::Java),
            _ => f64::NAN,
        },
        Item::Str(s) => parse_opt(s.clone(), Mode::Java),
        Item::Num(n) => *n,
        Item::Bool(b) => bool_number(*b),
    }
}

fn item_boolean(i: &Item) -> bool {
    match i {
        Item::Node(_) => true,
        Item::Str(s) => s.as_ref().is_some_and(|s| !s.is_empty()),
        Item::Num(n) => num_boolean(*n),
        Item::Bool(b) => *b,
    }
}

fn to_items(v: Value) -> Vec<Item> {
    match v {
        Value::NodeSet(nodes) => nodes.into_iter().map(Item::Node).collect(),
        other => vec![to_item(other)],
    }
}

fn to_item(v: Value) -> Item {
    match v {
        Value::NodeSet(_) => unreachable!("node-sets are expanded by to_items"),
        Value::Number(n) => Item::Num(n),
        Value::String(s) => Item::Str(Some(s)),
        Value::Boolean(b) => Item::Bool(b),
        Value::Null => Item::Str(None),
    }
}

// ---------------------------------------------------------------------------
// Expressions
// ---------------------------------------------------------------------------

fn eval(expr: &Expr, ctx: &Ctx) -> Result<Value> {
    match expr {
        Expr::Literal(s) => Ok(Value::String(s.clone())),
        Expr::Number(n) => Ok(Value::Number(*n)),
        Expr::Variable(name) => Err(Error::Unresolvable(format!("Variable {}", name))),
        Expr::Negate(e) => Ok(Value::Number(-value_number(&eval(e, ctx)?, ctx.mode))),
        Expr::Binary(op, l, r) => binary(*op, l, r, ctx),
        Expr::Call(name, args) => call(name, args, ctx),
        Expr::Filter(primary, preds) => match eval(primary, ctx)? {
            Value::NodeSet(nodes) => Ok(Value::NodeSet(apply_predicates(preds, nodes, ctx.mode)?)),
            // Jaxen's DefaultFilterExpr leaves non-node-sets alone.
            other if ctx.java() => Ok(other),
            _ => Err(Error::ClassCast("a predicate applied to a non-node-set".into())),
        },
        Expr::Path { start, steps } => {
            let initial = match start {
                PathStart::Context => vec![ctx.node.clone()],
                PathStart::Root => vec![Node::Tree(document_node(&ctx.node, ctx.mode)?)],
                PathStart::Filter(f) => match eval(f, ctx)? {
                    Value::NodeSet(nodes) => nodes,
                    _ => return Err(Error::ClassCast("a location step applied to a non-node".into())),
                },
            };
            Ok(Value::NodeSet(location_path(steps, initial, ctx.mode)?))
        }
    }
}

/// `KoopaNavigator.getDocumentNode`: the root of the tree. In Java mode the
/// context node is cast to `Tree`, so attributes fail.
fn document_node(node: &Node, mode: Mode) -> Result<Rc<Tree>> {
    match node {
        Node::Tree(t) => Ok(t.root()),
        Node::Attribute(a) if mode == Mode::Standard => Ok(a.owner().root()),
        Node::Attribute(_) => Err(Error::ClassCast("getDocumentNode on an attribute".into())),
    }
}

fn binary(op: BinOp, l: &Expr, r: &Expr, ctx: &Ctx) -> Result<Value> {
    match op {
        BinOp::Or => {
            if value_boolean(&eval(l, ctx)?) {
                return Ok(Value::Boolean(true));
            }
            Ok(Value::Boolean(value_boolean(&eval(r, ctx)?)))
        }
        BinOp::And => {
            if !value_boolean(&eval(l, ctx)?) {
                return Ok(Value::Boolean(false));
            }
            Ok(Value::Boolean(value_boolean(&eval(r, ctx)?)))
        }
        BinOp::Eq | BinOp::Ne => {
            let lv = eval(l, ctx)?;
            let rv = eval(r, ctx)?;
            Ok(Value::Boolean(match ctx.mode {
                Mode::Java => equality(op == BinOp::Ne, lv, rv)?,
                Mode::Standard => std_equality(op == BinOp::Ne, lv, rv),
            }))
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let lv = eval(l, ctx)?;
            let rv = eval(r, ctx)?;
            Ok(Value::Boolean(match ctx.mode {
                Mode::Java => relational(op, lv, rv),
                Mode::Standard => std_relational(op, lv, rv),
            }))
        }
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
            let a = value_number(&eval(l, ctx)?, ctx.mode);
            let b = value_number(&eval(r, ctx)?, ctx.mode);
            Ok(Value::Number(match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                _ => a % b,
            }))
        }
        BinOp::Union => {
            let (lv, rv) = (eval(l, ctx)?, eval(r, ctx)?);
            match (lv, rv) {
                (Value::NodeSet(mut a), Value::NodeSet(b)) => {
                    let mut seen: HashSet<Key> = a.iter().map(|n| key(n, ctx.mode)).collect();
                    for n in b {
                        if seen.insert(key(&n, ctx.mode)) {
                            a.push(n);
                        }
                    }
                    sort_document_order(&mut a);
                    Ok(Value::NodeSet(a))
                }
                _ => Err(Error::Syntax { position: 0, message: "Unions are only allowed over node-sets".into() }),
            }
        }
    }
}

/// Jaxen's `DefaultEqualityExpr` (with `DefaultEqualsExpr` and
/// `DefaultNotEqualsExpr`).
fn equality(ne: bool, l: Value, r: Value) -> Result<bool> {
    if matches!(l, Value::Null) || matches!(r, Value::Null) {
        return Ok(false);
    }
    match (l, r) {
        (Value::NodeSet(a), Value::NodeSet(b)) => {
            set_set_eq(ne, &to_items(Value::NodeSet(a)), &to_items(Value::NodeSet(b)))
        }
        (l @ Value::NodeSet(_), r) | (l, r @ Value::NodeSet(_)) => set_set_eq(ne, &to_items(l), &to_items(r)),
        (l, r) => obj_obj_eq(ne, &to_item(l), &to_item(r)),
    }
}

fn set_set_eq(ne: bool, a: &[Item], b: &[Item]) -> Result<bool> {
    if a.is_empty() || b.is_empty() {
        return Ok(false);
    }
    for x in a {
        for y in b {
            if obj_obj_eq(ne, x, y)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn obj_obj_eq(ne: bool, a: &Item, b: &Item) -> Result<bool> {
    let equal = if matches!(a, Item::Bool(_)) || matches!(b, Item::Bool(_)) {
        item_boolean(a) == item_boolean(b)
    } else if matches!(a, Item::Num(_)) || matches!(b, Item::Num(_)) {
        let (x, y) = (item_number(a), item_number(b));
        if x.is_nan() || y.is_nan() {
            return Ok(ne);
        }
        // Double.equals: 0.0 and -0.0 differ.
        x.to_bits() == y.to_bits()
    } else {
        match item_string(a) {
            // lhs.equals(rhs) on a null lhs.
            None => return Err(Error::NullPointer("comparing a node without string-value".into())),
            Some(x) => Some(x) == item_string(b),
        }
    };
    Ok(equal != ne)
}

/// Jaxen's `DefaultRelationalExpr`: everything is compared as numbers, also
/// when one side is a boolean and the other a node-set.
fn relational(op: BinOp, l: Value, r: Value) -> bool {
    let (a, b) = (to_items(l), to_items(r));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    for x in &a {
        for y in &b {
            if matches!(x, Item::Str(None)) || matches!(y, Item::Str(None)) {
                continue;
            }
            let (m, n) = (item_number(x), item_number(y));
            if m.is_nan() || n.is_nan() {
                continue;
            }
            if compare(op, m, n) {
                return true;
            }
        }
    }
    false
}

fn compare(op: BinOp, m: f64, n: f64) -> bool {
    match op {
        BinOp::Lt => m < n,
        BinOp::Le => m <= n,
        BinOp::Gt => m > n,
        _ => m >= n,
    }
}

/// A Java null (which standard evaluation never produces) as "".
fn denull(v: Value) -> Value {
    match v {
        Value::Null => Value::String(String::new()),
        v => v,
    }
}

/// `=` and `!=` as specified in XPath 1.0 section 3.4.
fn std_equality(ne: bool, l: Value, r: Value) -> bool {
    let num_eq = |a: f64, b: f64| if ne { a != b } else { a == b };
    let str_eq = |a: &str, b: &str| (a == b) != ne;
    let (l, r) = (denull(l), denull(r));
    match (&l, &r) {
        (Value::NodeSet(a), Value::NodeSet(b)) => {
            let bs: Vec<String> = b.iter().map(string_value).collect();
            a.iter().any(|x| {
                let xs = string_value(x);
                bs.iter().any(|y| str_eq(&xs, y))
            })
        }
        (Value::NodeSet(a), other) | (other, Value::NodeSet(a)) => match other {
            Value::Boolean(b) => (a.is_empty() != *b) != ne,
            Value::Number(n) => a.iter().any(|x| num_eq(parse_xpath_number(&string_value(x)), *n)),
            Value::String(s) => a.iter().any(|x| str_eq(&string_value(x), s)),
            _ => unreachable!("node-sets and nulls are handled above"),
        },
        _ => {
            if matches!(l, Value::Boolean(_)) || matches!(r, Value::Boolean(_)) {
                (value_boolean(&l) == value_boolean(&r)) != ne
            } else if matches!(l, Value::Number(_)) || matches!(r, Value::Number(_)) {
                num_eq(value_number(&l, Mode::Standard), value_number(&r, Mode::Standard))
            } else {
                let (a, b) = (value_string(&l, Mode::Standard), value_string(&r, Mode::Standard));
                str_eq(a.as_deref().unwrap_or(""), b.as_deref().unwrap_or(""))
            }
        }
    }
}

/// `<`, `<=`, `>` and `>=` as specified in XPath 1.0 section 3.4: a node-set
/// compared with a boolean is converted to a boolean, otherwise each node
/// contributes the number of its string-value; then everything is compared
/// as numbers.
fn std_relational(op: BinOp, l: Value, r: Value) -> bool {
    let (l, r) = (denull(l), denull(r));
    let numbers = |v: &Value, other: &Value| -> Vec<f64> {
        match v {
            Value::NodeSet(nodes) if matches!(other, Value::Boolean(_)) => vec![bool_number(!nodes.is_empty())],
            Value::NodeSet(nodes) => nodes.iter().map(|n| parse_xpath_number(&string_value(n))).collect(),
            v => vec![value_number(v, Mode::Standard)],
        }
    };
    let (a, b) = (numbers(&l, &r), numbers(&r, &l));
    a.iter().any(|&m| b.iter().any(|&n| compare(op, m, n)))
}

// ---------------------------------------------------------------------------
// Location paths
// ---------------------------------------------------------------------------

/// Identity of a node in a node-set.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    Tree(usize),
    /// Java mode: attribute objects are fresh per visit and compared by
    /// identity (Java `==`), so they never alias.
    Serial(usize),
    /// Standard mode: an attribute is identified by its owner and its name
    /// and value (a token has at most one `tag` attribute per tag).
    Attribute(usize, &'static str, String),
}

fn key(n: &Node, mode: Mode) -> Key {
    match n {
        Node::Tree(t) => Key::Tree(Rc::as_ptr(t) as *const () as usize),
        Node::Attribute(a) => match mode {
            Mode::Java => Key::Serial(a.serial),
            Mode::Standard => Key::Attribute(Rc::as_ptr(a.owner()) as *const () as usize, a.name, a.value.clone()),
        },
    }
}

/// Jaxen's `DefaultLocationPath.evaluate` (in standard mode every step
/// yields a duplicate-free set in document order instead).
fn location_path(steps: &[Step], initial: Vec<Node>, mode: Mode) -> Result<Vec<Node>> {
    let initial_len = initial.len();
    let mut set = initial;
    for step in steps {
        match mode {
            Mode::Java => {
                set = evaluate_step(step, &set)?;
                if step.axis.is_reverse() {
                    set.reverse();
                }
            }
            Mode::Standard => set = std_evaluate_step(step, &set)?,
        }
    }
    if mode == Mode::Java && (steps.len() > 1 || initial_len > 1) {
        sort_document_order(&mut set);
    }
    Ok(set)
}

fn check_prefix(step: &Step) -> Result<()> {
    if let NodeTest::Name(Some(prefix), _) | NodeTest::Wildcard(Some(prefix)) = &step.test {
        return Err(Error::Unresolvable(format!("Cannot resolve namespace prefix '{}'", prefix)));
    }
    Ok(())
}

/// Jaxen's `DefaultStep.evaluate`: nodes already selected for an earlier
/// context node are skipped *before* the predicates are applied.
fn evaluate_step(step: &Step, set: &[Node]) -> Result<Vec<Node>> {
    if set.is_empty() {
        return Ok(Vec::new());
    }
    check_prefix(step)?;
    let mut seen: HashSet<Key> = HashSet::new();
    let mut out = Vec::new();
    for context in set {
        let mut interim = Vec::new();
        for n in axis_nodes(step.axis, context, Mode::Java)? {
            let k = key(&n, Mode::Java);
            if seen.contains(&k) {
                continue;
            }
            if node_test(step, &n) {
                seen.insert(k);
                interim.push(n);
            }
        }
        out.extend(apply_predicates(&step.predicates, interim, Mode::Java)?);
    }
    Ok(out)
}

/// A standard location step: the predicates are applied per context node,
/// the results are united and put in document order.
fn std_evaluate_step(step: &Step, set: &[Node]) -> Result<Vec<Node>> {
    if set.is_empty() {
        return Ok(Vec::new());
    }
    check_prefix(step)?;
    let mut seen: HashSet<Key> = HashSet::new();
    let mut out = Vec::new();
    for context in set {
        let interim: Vec<Node> =
            axis_nodes(step.axis, context, Mode::Standard)?.into_iter().filter(|n| node_test(step, n)).collect();
        for n in apply_predicates(&step.predicates, interim, Mode::Standard)? {
            if seen.insert(key(&n, Mode::Standard)) {
                out.push(n);
            }
        }
    }
    sort_document_order(&mut out);
    Ok(out)
}

fn node_test(step: &Step, n: &Node) -> bool {
    let principal_attribute = step.axis == Axis::Attribute;
    match &step.test {
        NodeTest::Node => true,
        NodeTest::Text => n.kind() == NodeKind::Text,
        NodeTest::Comment => n.kind() == NodeKind::Comment,
        NodeTest::ProcessingInstruction(_) => false,
        NodeTest::Wildcard(_) => {
            if principal_attribute {
                n.kind() == NodeKind::Attribute
            } else {
                n.kind() == NodeKind::Element
            }
        }
        NodeTest::Name(_, local) => match n {
            Node::Attribute(a) => principal_attribute && a.name() == local,
            Node::Tree(t) => !principal_attribute && element_name(t) == Some(local.as_str()),
        },
    }
}

/// Jaxen's `PredicateSet.evaluatePredicates`. In Java mode a numeric
/// predicate is truncated to an int (`[1.5]` is `[1]`); in standard mode it
/// must equal the position.
fn apply_predicates(preds: &[Expr], mut nodes: Vec<Node>, mode: Mode) -> Result<Vec<Node>> {
    for pred in preds {
        let size = nodes.len();
        let mut kept = Vec::with_capacity(size);
        for (i, n) in nodes.into_iter().enumerate() {
            let ctx = Ctx { node: n, pos: i + 1, size, mode };
            let include = match eval(pred, &ctx)? {
                Value::Number(d) => match mode {
                    Mode::Java => to_java_int(d) as i64 == (i + 1) as i64,
                    Mode::Standard => d == (i + 1) as f64,
                },
                v => value_boolean(&v),
            };
            if include {
                kept.push(ctx.node);
            }
        }
        nodes = kept;
    }
    Ok(nodes)
}

fn as_tree<'a>(n: &'a Node, axis: &str) -> Result<&'a Rc<Tree>> {
    match n {
        Node::Tree(t) => Ok(t),
        Node::Attribute(_) => Err(Error::ClassCast(format!("{} axis on an attribute", axis))),
    }
}

/// `KoopaNavigator.getParentNode`.
fn parent_node(n: &Node) -> Option<Rc<Tree>> {
    match n {
        Node::Tree(t) => t.parent(),
        Node::Attribute(a) => Some(a.owner().clone()),
    }
}

fn trees(v: Vec<Rc<Tree>>) -> Vec<Node> {
    v.into_iter().map(Node::Tree).collect()
}

fn axis_nodes(axis: Axis, n: &Node, mode: Mode) -> Result<Vec<Node>> {
    match mode {
        Mode::Java => java_axis_nodes(axis, n),
        Mode::Standard => std_axis_nodes(axis, n),
    }
}

fn java_axis_nodes(axis: Axis, n: &Node) -> Result<Vec<Node>> {
    Ok(match axis {
        Axis::Child => trees(as_tree(n, "child")?.children()),
        Axis::Attribute => attributes(as_tree(n, "attribute")?),
        Axis::Parent => trees(as_tree(n, "parent")?.parent().into_iter().collect()),
        Axis::SelfAxis => vec![n.clone()],
        Axis::DescendantOrSelf => koopa_descendant_or_self(as_tree(n, "descendant-or-self")?),
        Axis::Descendant => descendants(as_tree(n, "descendant")?),
        Axis::FollowingSibling => {
            let t = as_tree(n, "following-sibling")?;
            if t.parent().is_none() {
                return Err(Error::NullPointer("following-sibling axis on the root".into()));
            }
            following_siblings(t)
        }
        Axis::PrecedingSibling => preceding_siblings(n),
        Axis::Ancestor => ancestors(n),
        Axis::AncestorOrSelf => ancestors_or_self(n),
        Axis::Following => {
            as_tree(n, "following")?;
            // Jaxen's FollowingAxisIterator climbs to the root and asks
            // KoopaNavigator for the root's following siblings, which throws.
            return Err(Error::NullPointer("following axis reaches the root".into()));
        }
        Axis::Preceding => preceding(std::iter::once(n.clone()).chain(ancestors(n))),
        Axis::Namespace => return Err(Error::UnsupportedAxis("namespace".into())),
    })
}

/// The axes as XPath 1.0 defines them. Attributes have no children,
/// descendants or siblings; their parent is their owner.
fn std_axis_nodes(axis: Axis, n: &Node) -> Result<Vec<Node>> {
    let tree = n.tree();
    Ok(match axis {
        Axis::Child => tree.map(|t| trees(t.children())).unwrap_or_default(),
        Axis::Attribute => tree.map(attributes).unwrap_or_default(),
        Axis::Parent => trees(parent_node(n).into_iter().collect()),
        Axis::SelfAxis => vec![n.clone()],
        Axis::DescendantOrSelf => match tree {
            Some(t) => {
                let mut out = Vec::new();
                preorder(t, &mut out);
                out
            }
            None => vec![n.clone()],
        },
        Axis::Descendant => tree.map(descendants).unwrap_or_default(),
        Axis::FollowingSibling => tree.map(following_siblings).unwrap_or_default(),
        Axis::PrecedingSibling => match tree {
            Some(_) => preceding_siblings(n),
            None => Vec::new(),
        },
        Axis::Ancestor => ancestors(n),
        Axis::AncestorOrSelf => ancestors_or_self(n),
        Axis::Following => {
            let mut out = Vec::new();
            // The following nodes of an attribute start with the children
            // of its owner (attributes precede their owner's children).
            let mut cur = match n {
                Node::Tree(t) => t.clone(),
                Node::Attribute(a) => {
                    out.extend(descendants(a.owner()));
                    a.owner().clone()
                }
            };
            loop {
                for s in following_siblings(&cur) {
                    if let Node::Tree(t) = &s {
                        preorder(t, &mut out);
                    }
                }
                match cur.parent() {
                    Some(p) => cur = p,
                    None => break,
                }
            }
            out
        }
        // An attribute's owner is an ancestor, so the preceding nodes are
        // those preceding the owner.
        Axis::Preceding => match n {
            Node::Tree(_) => preceding(std::iter::once(n.clone()).chain(ancestors(n))),
            Node::Attribute(_) => preceding(ancestors(n).into_iter()),
        },
        Axis::Namespace => return Err(Error::UnsupportedAxis("namespace".into())),
    })
}

fn descendants(t: &Rc<Tree>) -> Vec<Node> {
    let mut out = Vec::new();
    for c in t.children() {
        preorder(&c, &mut out);
    }
    out
}

/// The siblings after a tree which has a parent.
fn following_siblings(t: &Rc<Tree>) -> Vec<Node> {
    let Some(parent) = t.parent() else {
        return Vec::new();
    };
    let start = (t.child_index() + 1).max(0) as usize;
    trees(parent.children().into_iter().skip(start).collect())
}

/// Jaxen's `PrecedingAxisIterator`, in reverse document order: the preceding
/// siblings of the given nodes, each subtree in reverse preorder.
fn preceding(chain: impl Iterator<Item = Node>) -> Vec<Node> {
    let mut out = Vec::new();
    for a in chain {
        for s in preceding_siblings(&a) {
            if let Node::Tree(t) = &s {
                let mut sub = Vec::new();
                preorder(t, &mut sub);
                out.extend(sub.into_iter().rev());
            }
        }
    }
    out
}

fn preorder(t: &Rc<Tree>, out: &mut Vec<Node>) {
    out.push(Node::Tree(t.clone()));
    for c in t.children() {
        preorder(&c, out);
    }
}

fn ancestors(n: &Node) -> Vec<Node> {
    let mut out = Vec::new();
    let mut p = parent_node(n);
    while let Some(t) = p {
        p = t.parent();
        out.push(Node::Tree(t));
    }
    out
}

fn ancestors_or_self(n: &Node) -> Vec<Node> {
    let mut out = vec![n.clone()];
    out.extend(ancestors(n));
    out
}

/// Jaxen's `PrecedingSiblingAxisIterator`: the parent's children before the
/// context node, nearest first. For an attribute nothing matches the
/// context node, so *all* children of its owner are returned.
fn preceding_siblings(n: &Node) -> Vec<Node> {
    let Some(parent) = parent_node(n) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for c in parent.children() {
        let c = Node::Tree(c);
        if c.same(n) {
            break;
        }
        out.push(c);
    }
    out.reverse();
    out
}

/// Koopa's `DescendantOrSelfAxisIterator`, including its quirk: when started
/// on a node without children which is not the root, it carries on with the
/// following nodes of the whole document.
fn koopa_descendant_or_self(root: &Rc<Tree>) -> Vec<Node> {
    let mut out = Vec::new();
    let mut next = Some(root.clone());
    while let Some(n) = next {
        next = move_on(&n, root);
        out.push(Node::Tree(n));
    }
    out
}

fn move_on(current: &Rc<Tree>, root: &Rc<Tree>) -> Option<Rc<Tree>> {
    if current.child_count() > 0 {
        return current.child(0);
    }
    let mut n = current.clone();
    loop {
        let parent = n.parent()?;
        let next_index = n.child_index() + 1;
        if next_index < parent.child_count() as isize {
            return parent.child(next_index);
        }
        if Rc::ptr_eq(&parent, root) {
            return None;
        }
        n = parent;
    }
}

/// Koopa's `AttributeAxisIterator`.
fn attributes(t: &Rc<Tree>) -> Vec<Node> {
    let mut out = Vec::new();
    let mut add = |name: &'static str, value: String| {
        out.push(Node::Attribute(Rc::new(Attribute { owner: t.clone(), name, value, serial: next_serial() })));
    };
    add("line", t.line().to_string());
    match t.data() {
        Data::Start(n) | Data::End(n) => add("ns", n.namespace.to_string()),
        Data::Token(tok) => {
            for tag in tok.tags().iter() {
                add("tag", tag.to_string());
            }
        }
        _ => {}
    }
    out
}

/// Document order. Attributes come right after their owner (before its
/// children) and keep their relative order, as with Jaxen's NodeComparator
/// wherever that one does not throw.
fn sort_document_order(nodes: &mut [Node]) {
    fn path(t: &Rc<Tree>) -> Vec<usize> {
        let mut p = Vec::new();
        let mut cur = t.clone();
        while let Some(parent) = cur.parent() {
            p.push(cur.child_index() as usize + 1);
            cur = parent;
        }
        p.reverse();
        p
    }
    let mut keyed: Vec<(Vec<usize>, Node)> = nodes
        .iter()
        .map(|n| {
            let k = match n {
                Node::Tree(t) => path(t),
                Node::Attribute(a) => {
                    let mut p = path(a.owner());
                    p.push(0);
                    p
                }
            };
            (k, n.clone())
        })
        .collect();
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    for (slot, (_, n)) in nodes.iter_mut().zip(keyed) {
        *slot = n;
    }
}

// ---------------------------------------------------------------------------
// Functions
// ---------------------------------------------------------------------------

fn arity(name: &str, args: &[Expr], min: usize, max: usize) -> Result<()> {
    if args.len() < min || args.len() > max {
        return Err(Error::FunctionCall(format!("{}() called with {} argument(s)", name, args.len())));
    }
    Ok(())
}

fn npe(name: &str) -> Error {
    Error::NullPointer(format!("{}() applied to a null string", name))
}

/// The string of the single argument, or of the context node.
fn string_arg(args: &[Expr], ctx: &Ctx) -> Result<Option<String>> {
    Ok(match args.first() {
        Some(a) => value_string(&eval(a, ctx)?, ctx.mode),
        None => node_string(&ctx.node, ctx.mode),
    })
}

fn string_of(name: &str, e: &Expr, ctx: &Ctx) -> Result<String> {
    value_string(&eval(e, ctx)?, ctx.mode).ok_or_else(|| npe(name))
}

fn strings(name: &str, args: &[Expr], ctx: &Ctx) -> Result<Vec<String>> {
    args.iter().map(|a| string_of(name, a, ctx)).collect()
}

fn node_set_arg(name: &str, args: &[Expr], ctx: &Ctx) -> Result<Vec<Node>> {
    match args.first() {
        None => Ok(vec![ctx.node.clone()]),
        Some(a) => match eval(a, ctx)? {
            Value::NodeSet(n) => Ok(n),
            _ => Err(Error::FunctionCall(format!("{}() requires a node-set", name))),
        },
    }
}

fn number_arg(args: &[Expr], ctx: &Ctx) -> Result<f64> {
    Ok(match args.first() {
        Some(a) => value_number(&eval(a, ctx)?, ctx.mode),
        None => parse_opt(node_string(&ctx.node, ctx.mode), ctx.mode),
    })
}

fn call(name: &str, args: &[Expr], ctx: &Ctx) -> Result<Value> {
    use Value::{Boolean as B, Number as N, String as S};
    Ok(match name {
        "last" => {
            arity(name, args, 0, 0)?;
            N(ctx.size as f64)
        }
        "position" => {
            arity(name, args, 0, 0)?;
            N(ctx.pos as f64)
        }
        "count" => {
            arity(name, args, 1, 1)?;
            N(node_set_arg(name, args, ctx)?.len() as f64)
        }
        "id" => {
            arity(name, args, 1, 1)?;
            eval(&args[0], ctx)?;
            Value::NodeSet(Vec::new())
        }
        "local-name" | "namespace-uri" | "name" => {
            arity(name, args, 0, 1)?;
            let nodes = node_set_arg(name, args, ctx)?;
            match nodes.first() {
                None => S(String::new()),
                Some(n) => match (name, n.kind()) {
                    ("local-name", NodeKind::Element | NodeKind::Attribute) => {
                        S(n.local_name().unwrap_or_default().to_string())
                    }
                    // getElementQName / getAttributeQName return null.
                    ("name", NodeKind::Element | NodeKind::Attribute) if ctx.java() => Value::Null,
                    // Names never have a prefix.
                    ("name", NodeKind::Element | NodeKind::Attribute) => {
                        S(n.local_name().unwrap_or_default().to_string())
                    }
                    _ => S(String::new()),
                },
            }
        }
        "string" => {
            arity(name, args, 0, 1)?;
            match string_arg(args, ctx)? {
                Some(s) => S(s),
                None => Value::Null,
            }
        }
        "concat" => {
            if args.len() < 2 {
                return Err(Error::FunctionCall("concat() requires at least two arguments".into()));
            }
            let mut s = String::new();
            for a in args {
                // StringBuffer.append(null) appends "null".
                s.push_str(value_string(&eval(a, ctx)?, ctx.mode).as_deref().unwrap_or("null"));
            }
            S(s)
        }
        "starts-with" | "ends-with" | "contains" | "substring-before" | "substring-after" => {
            arity(name, args, 2, 2)?;
            let v = strings(name, args, ctx)?;
            let (s, m) = (&v[0], &v[1]);
            match name {
                "starts-with" => B(s.starts_with(m.as_str())),
                "ends-with" => B(s.ends_with(m.as_str())),
                "contains" => B(s.contains(m.as_str())),
                "substring-before" => S(s.find(m.as_str()).map(|i| s[..i].to_string()).unwrap_or_default()),
                _ => S(s.find(m.as_str()).map(|i| s[i + m.len()..].to_string()).unwrap_or_default()),
            }
        }
        "substring" => {
            arity(name, args, 2, 3)?;
            let s = string_of(name, &args[0], ctx)?;
            let start = value_number(&eval(&args[1], ctx)?, ctx.mode);
            let len = match args.get(2) {
                Some(a) => Some(value_number(&eval(a, ctx)?, ctx.mode)),
                None => None,
            };
            S(match ctx.mode {
                Mode::Java => substring(&s, start, len),
                Mode::Standard => std_substring(&s, start, len),
            })
        }
        "string-length" => {
            arity(name, args, 0, 1)?;
            let s = string_arg(args, ctx)?.ok_or_else(|| npe(name))?;
            N(s.chars().count() as f64)
        }
        "normalize-space" => {
            arity(name, args, 0, 1)?;
            let s = string_arg(args, ctx)?.ok_or_else(|| npe(name))?;
            S(s.split([' ', '\t', '\r', '\n']).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
        }
        "translate" => {
            arity(name, args, 3, 3)?;
            let v = strings(name, args, ctx)?;
            let from: Vec<char> = v[1].chars().collect();
            let to: Vec<char> = v[2].chars().collect();
            let mut out = String::new();
            for c in v[0].chars() {
                match from.iter().position(|f| *f == c) {
                    Some(i) => {
                        if let Some(r) = to.get(i) {
                            out.push(*r);
                        }
                    }
                    None => out.push(c),
                }
            }
            S(out)
        }
        "upper-case" | "lower-case" => {
            arity(name, args, 1, 2)?;
            let s = string_of(name, &args[0], ctx)?;
            S(if name == "upper-case" { s.to_uppercase() } else { s.to_lowercase() })
        }
        "boolean" => {
            arity(name, args, 1, 1)?;
            B(value_boolean(&eval(&args[0], ctx)?))
        }
        "not" => {
            arity(name, args, 1, 1)?;
            B(!value_boolean(&eval(&args[0], ctx)?))
        }
        "true" | "false" => {
            arity(name, args, 0, 0)?;
            B(name == "true")
        }
        "lang" => {
            arity(name, args, 1, 1)?;
            eval(&args[0], ctx)?;
            // There are never any xml:lang attributes.
            B(false)
        }
        "number" => {
            arity(name, args, 0, 1)?;
            N(number_arg(args, ctx)?)
        }
        "sum" => {
            arity(name, args, 1, 1)?;
            let nodes = node_set_arg(name, args, ctx)?;
            N(match ctx.mode {
                Mode::Java => nodes.into_iter().map(|n| item_number(&Item::Node(n))).sum(),
                Mode::Standard => nodes.iter().map(|n| parse_xpath_number(&string_value(n))).sum(),
            })
        }
        "floor" => {
            arity(name, args, 1, 1)?;
            N(number_arg(args, ctx)?.floor())
        }
        "ceiling" => {
            arity(name, args, 1, 1)?;
            N(number_arg(args, ctx)?.ceil())
        }
        "round" => {
            arity(name, args, 1, 1)?;
            let n = number_arg(args, ctx)?;
            N(match ctx.mode {
                Mode::Java => java_round(n),
                Mode::Standard => xpath_round(n),
            })
        }
        _ => return Err(Error::Unresolvable(format!("No Such Function {}", name))),
    })
}

/// Jaxen's `SubstringFunction`, including Java int arithmetic.
fn substring(s: &str, start: f64, len: Option<f64>) -> String {
    let chars: Vec<char> = s.chars().collect();
    let length = chars.len() as i32;
    if length == 0 || start.is_nan() {
        return String::new();
    }
    let mut start = to_java_int(java_round(start)).wrapping_sub(1);
    let sub_len = match len {
        None => length,
        Some(d) if d.is_nan() => 0,
        Some(d) => to_java_int(java_round(d)),
    };
    if sub_len < 0 {
        return String::new();
    }
    let mut end = start.wrapping_add(sub_len);
    if len.is_none() {
        end = length;
    }
    if start < 0 {
        start = 0;
    } else if start > length {
        return String::new();
    }
    if end > length {
        end = length;
    } else if end < start {
        return String::new();
    }
    chars[start as usize..end as usize].iter().collect()
}

/// XPath 1.0 `substring()`: the characters at the (1-based) positions `p`
/// with `round(start) <= p < round(start) + round(len)`, in IEEE arithmetic
/// (so NaN selects nothing).
fn std_substring(s: &str, start: f64, len: Option<f64>) -> String {
    let first = xpath_round(start);
    let end = match len {
        None => f64::INFINITY,
        Some(l) => first + xpath_round(l),
    };
    s.chars()
        .enumerate()
        .filter(|(i, _)| {
            let p = (*i + 1) as f64;
            p >= first && p < end
        })
        .map(|(_, c)| c)
        .collect()
}
