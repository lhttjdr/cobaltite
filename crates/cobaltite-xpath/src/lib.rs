//! XPath 1.0 over Koopa syntax trees.
//!
//! A self-contained XPath 1.0 parser and evaluator with two [`Mode`]s:
//!
//! * [`Mode::Standard`] (the default) follows the XPath 1.0 recommendation.
//! * [`Mode::Java`] reproduces `koopa.core.trees.jaxen` (Jaxen 1.1.1 driven
//!   by `KoopaNavigator`) exactly, quirks included. The golden tests in
//!   `tests/golden.rs` (generated with the Java implementation by
//!   `tools/golden-xpath`) pin it down.
//!
//! Every function whose result depends on the mode uses
//! [`Mode::Standard`] and has a `_with` variant taking the mode
//! ([`compile_with`], [`evaluate_with`], [`get_matches_with`], ...).
//!
//! # Data model (both modes)
//!
//! * Every [`Tree`] is a node. Trees holding a marker (`Start`, and the water
//!   marker, named `water`) are *elements*, named by the marker's name only
//!   (the namespace URI is always `""`; the grammar namespace is exposed as
//!   the `ns` attribute instead). Token trees are *text* nodes, except tokens
//!   tagged [`Tag::COMMENT`], which are *comment* nodes.
//! * There is no separate document node: `/` is the root of the tree
//!   (`KoopaNavigator.getDocumentNode` returns `tree.getRoot()`). So `/*`
//!   selects the *children* of the root element and `count(/)` is 1.
//! * Attributes (`AttributeAxisIterator`): every tree has `line` (the line of
//!   its first non-comment token, 0 if none); `Start` trees also have `ns`;
//!   tokens have one `tag` attribute per tag.
//! * The namespace axis is not supported ([`Error::UnsupportedAxis`]).
//! * `upper-case()`, `lower-case()` and `ends-with()` are available as in
//!   Jaxen, although XPath 1.0 does not define them.
//!
//! # Java quirks (only in [`Mode::Java`])
//!
//! * Elements and comments have *no* string-value (`getElementStringValue`
//!   and `getCommentStringValue` return `null`); this surfaces as
//!   [`Value::Null`] and drives Jaxen's null handling (`concat` gives "null",
//!   `//elem = 'X'` raises a null pointer error, `number()` gives NaN...).
//!   In standard mode the string-value of an element is the text of its
//!   descendant text nodes (comments excluded), and of a comment its text.
//! * `name()` of elements and attributes is `null` too (`getElementQName`);
//!   in standard mode it is the local name.
//! * The `descendant-or-self` axis (and hence `//`) uses Koopa's own
//!   iterator, which escapes into the following nodes of the document when
//!   started on a node without children that is not the root.
//! * The `following` axis always fails (Java throws a `NullPointerException`
//!   when it reaches the root); so does `following-sibling` on the root.
//!   Axes that Koopa implements by casting the context to `Tree` (child,
//!   descendant, descendant-or-self, parent, following-sibling, attribute,
//!   and `/`) fail on attribute context nodes (Java `ClassCastException`);
//!   `preceding-sibling` of an attribute gives all children of its owner.
//! * Comparisons: text nodes convert to NaN when compared with numbers,
//!   a node-set compared with a boolean compares each node's boolean (and an
//!   empty node-set is never equal to anything), `0 = -0` is false.
//! * Attribute nodes are created afresh on every visit and compared by
//!   identity, so `//@line | //@line` holds every attribute twice.
//! * In a location step, nodes selected for an earlier context node are
//!   dropped before the predicates are applied for later context nodes.
//! * Numbers are parsed as Java's `Double` does (`1e3`, `+1`, `Infinity`...)
//!   and formatted with at most 32 fraction digits; numeric predicates are
//!   truncated (`[1.9]` is `[1]`); `round()` and `substring()` use Java
//!   integer arithmetic; filter predicates on non-node-sets are ignored; the
//!   top-level context position is 0.

mod eval;
mod num;
mod parser;

use std::fmt;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_core::{Data, Tag};

pub use parser::{Axis, BinOp, Expr, NodeTest, PathStart, Step};

/// Errors from compiling or evaluating an XPath. The variants correspond to
/// the Java exceptions Jaxen/Koopa raise in the same situation (see
/// [`Error::java_exception`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The expression is not valid XPath (`XPathSyntaxException`).
    Syntax { position: usize, message: String },
    /// Unknown function, variable or namespace prefix (`UnresolvableException`).
    Unresolvable(String),
    /// Wrong number or type of function arguments (`FunctionCallException`).
    FunctionCall(String),
    /// The namespace axis (`UnsupportedAxisException`).
    UnsupportedAxis(String),
    /// Java would fail with a `NullPointerException` here.
    NullPointer(String),
    /// Java would fail with a `ClassCastException` here.
    ClassCast(String),
}

impl Error {
    /// The simple name of the Java exception Koopa raises in this case.
    pub fn java_exception(&self) -> &'static str {
        match self {
            Error::Syntax { .. } => "XPathSyntaxException",
            Error::Unresolvable(_) => "UnresolvableException",
            Error::FunctionCall(_) => "FunctionCallException",
            Error::UnsupportedAxis(_) => "UnsupportedAxisException",
            Error::NullPointer(_) => "NullPointerException",
            Error::ClassCast(_) => "ClassCastException",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Syntax { position, message } => write!(f, "XPath syntax error at {}: {}", position, message),
            Error::Unresolvable(m) => write!(f, "unresolvable: {}", m),
            Error::FunctionCall(m) => write!(f, "function call error: {}", m),
            Error::UnsupportedAxis(m) => write!(f, "unsupported axis: {}", m),
            Error::NullPointer(m) => write!(f, "null value: {}", m),
            Error::ClassCast(m) => write!(f, "invalid node type: {}", m),
        }
    }
}

impl std::error::Error for Error {}

/// An attribute node, as produced by `AttributeAxisIterator`.
#[derive(Debug)]
pub struct Attribute {
    owner: Rc<Tree>,
    name: &'static str,
    value: String,
    /// Identity: every visit creates a new attribute object, as in Java.
    serial: usize,
}

pub(crate) fn next_serial() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Attribute {
    pub fn owner(&self) -> &Rc<Tree> {
        &self.owner
    }

    pub fn name(&self) -> &str {
        self.name
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

/// The kind of a node, as `KoopaNavigator` classifies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// A tree holding a marker (`Start` node or water).
    Element,
    /// A token which is not a comment.
    Text,
    /// A token tagged as a comment.
    Comment,
    Attribute,
    /// Anything else (e.g. a tree holding `Data::Tree`); matches `node()` only.
    Other,
}

/// A node in an XPath node-set: either a tree (element, text or comment, and
/// also the root, which doubles as the document node) or an attribute.
#[derive(Clone, Debug)]
pub enum Node {
    Tree(Rc<Tree>),
    Attribute(Rc<Attribute>),
}

impl Node {
    pub fn kind(&self) -> NodeKind {
        match self {
            Node::Attribute(_) => NodeKind::Attribute,
            Node::Tree(t) => tree_kind(t),
        }
    }

    pub fn tree(&self) -> Option<&Rc<Tree>> {
        match self {
            Node::Tree(t) => Some(t),
            Node::Attribute(_) => None,
        }
    }

    pub fn attribute(&self) -> Option<&Rc<Attribute>> {
        match self {
            Node::Attribute(a) => Some(a),
            Node::Tree(_) => None,
        }
    }

    /// The tree this node is or belongs to (the owner, for attributes).
    pub fn owner_tree(&self) -> &Rc<Tree> {
        match self {
            Node::Tree(t) => t,
            Node::Attribute(a) => &a.owner,
        }
    }

    /// Whether this is the root of its tree (Koopa's "document" node).
    pub fn is_root(&self) -> bool {
        matches!(self, Node::Tree(t) if t.parent().is_none())
    }

    /// The local name: element name, attribute name, or `None`.
    pub fn local_name(&self) -> Option<&str> {
        match self {
            Node::Attribute(a) => Some(a.name),
            Node::Tree(t) => element_name(t),
        }
    }

    /// The XPath 1.0 string-value ([`Mode::Standard`]): token text for text
    /// and comment nodes, the value for attributes, and the text of all
    /// descendant text nodes (comments excluded) for elements. Never `None`.
    pub fn string_value(&self) -> Option<String> {
        self.string_value_with(Mode::default())
    }

    /// The string-value in the given mode. In Java mode it is computed as
    /// Jaxen does through `KoopaNavigator`, which gives `None` (Java `null`)
    /// for elements and comments.
    pub fn string_value_with(&self, mode: Mode) -> Option<String> {
        eval::node_string(self, mode)
    }

    /// The text of all tokens in this tree (`Tree.getAllText()`); the value
    /// for attributes.
    pub fn all_text(&self) -> String {
        match self {
            Node::Tree(t) => t.all_text(),
            Node::Attribute(a) => a.value.clone(),
        }
    }

    /// Identity comparison (Java `==`): same tree, or same attribute object.
    pub fn same(&self, other: &Node) -> bool {
        match (self, other) {
            (Node::Tree(a), Node::Tree(b)) => Rc::ptr_eq(a, b),
            (Node::Attribute(a), Node::Attribute(b)) => a.serial == b.serial,
            _ => false,
        }
    }
}

/// Mirrors the Java `toString()` of the matched objects (`Tree.toString()`
/// is the data's `toString()`, `TreeAttribute` prints `name = value`).
impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Node::Tree(t) => fmt::Display::fmt(&**t, f),
            Node::Attribute(a) => write!(f, "{} = {}", a.name, a.value),
        }
    }
}

pub(crate) fn tree_kind(t: &Tree) -> NodeKind {
    match t.data() {
        Data::Start(_) | Data::End(_) | Data::InWater | Data::OnLand => NodeKind::Element,
        Data::Token(tok) => {
            if tok.has_tag(Tag::COMMENT) {
                NodeKind::Comment
            } else {
                NodeKind::Text
            }
        }
        // Those of dialects do not reach trees.
        Data::Tree(_) | Data::Custom(_) | Data::StartOnly(_) | Data::EndOnly(_) => NodeKind::Other,
    }
}

/// `KoopaNavigator.getElementName`: the marker's name.
pub(crate) fn element_name(t: &Tree) -> Option<&str> {
    match t.data() {
        Data::Start(n) | Data::End(n) => Some(&n.name),
        Data::InWater => Some("water"),
        Data::OnLand => Some("land"),
        _ => None,
    }
}

/// The result of an XPath evaluation.
#[derive(Clone, Debug)]
pub enum Value {
    NodeSet(Vec<Node>),
    Number(f64),
    String(String),
    Boolean(bool),
    /// A Java `null` String: what Jaxen yields for e.g. `string(//element)`
    /// or `name(//element)` with `KoopaNavigator` (see the crate docs).
    /// Only produced in [`Mode::Java`].
    Null,
}

impl Value {
    /// XPath `string()` conversion ([`Mode::Standard`], never `None`).
    pub fn to_xpath_string(&self) -> Option<String> {
        self.to_xpath_string_with(Mode::default())
    }

    /// XPath `string()` conversion in the given mode (in Java mode `None`
    /// stands for Java null).
    pub fn to_xpath_string_with(&self, mode: Mode) -> Option<String> {
        eval::value_string(self, mode)
    }

    /// XPath `number()` conversion ([`Mode::Standard`]).
    pub fn to_number(&self) -> f64 {
        self.to_number_with(Mode::default())
    }

    /// XPath `number()` conversion in the given mode.
    pub fn to_number_with(&self, mode: Mode) -> f64 {
        eval::value_number(self, mode)
    }

    /// XPath `boolean()` conversion (the same in both modes).
    pub fn to_boolean(&self) -> bool {
        eval::value_boolean(self)
    }

    pub fn as_node_set(&self) -> Option<&[Node]> {
        match self {
            Value::NodeSet(n) => Some(n),
            _ => None,
        }
    }

    pub fn into_node_set(self) -> Option<Vec<Node>> {
        match self {
            Value::NodeSet(n) => Some(n),
            _ => None,
        }
    }
}

/// Which semantics an expression is evaluated with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// XPath 1.0 as specified.
    #[default]
    Standard,
    /// Exactly what Koopa's Java implementation (Jaxen 1.1.1 with
    /// `KoopaNavigator`) does, quirks and errors included (see the crate
    /// documentation).
    Java,
}

/// A compiled XPath expression (`KoopaXPath`), together with the [`Mode`]
/// it is evaluated in.
#[derive(Clone, Debug)]
pub struct XPath {
    source: String,
    expr: Expr,
    mode: Mode,
}

/// Compiles an XPath 1.0 expression for [`Mode::Standard`]. Like Jaxen,
/// unknown functions and variables are only reported when evaluating.
pub fn compile(expr: &str) -> Result<XPath, Error> {
    compile_with(expr, Mode::default())
}

/// Compiles an XPath 1.0 expression for the given mode.
pub fn compile_with(expr: &str, mode: Mode) -> Result<XPath, Error> {
    Ok(XPath { source: expr.to_string(), expr: parser::parse(expr)?, mode })
}

impl XPath {
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn expr(&self) -> &Expr {
        &self.expr
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The same expression, evaluated in another mode.
    pub fn with_mode(mut self, mode: Mode) -> XPath {
        self.mode = mode;
        self
    }

    /// Evaluates this expression with `tree` as the context node (context
    /// size 1; position 1, or 0 in Java mode as with Jaxen's
    /// `BaseXPath.evaluate`). Node-sets come back in document order. In Java
    /// mode errors are returned where the Java implementation throws.
    pub fn evaluate(&self, tree: &Rc<Tree>) -> Result<Value, Error> {
        eval::evaluate(&self.expr, Node::Tree(tree.clone()), self.mode)
    }

    /// Evaluates with an arbitrary context node (e.g. an attribute).
    pub fn evaluate_node(&self, node: &Node) -> Result<Value, Error> {
        eval::evaluate(&self.expr, node.clone(), self.mode)
    }
}

/// `Jaxen.evaluate`: compiles and evaluates in one go ([`Mode::Standard`]).
pub fn evaluate(tree: &Rc<Tree>, expr: &str) -> Result<Value, Error> {
    evaluate_with(tree, expr, Mode::default())
}

/// [`evaluate`] in the given mode.
pub fn evaluate_with(tree: &Rc<Tree>, expr: &str, mode: Mode) -> Result<Value, Error> {
    compile_with(expr, mode)?.evaluate(tree)
}

/// `Jaxen.getMatches`: all matching nodes ([`Mode::Standard`]). Java wraps
/// non-node-set results in a singleton list; here those are rejected with
/// [`Error::ClassCast`]. Use [`evaluate`] for scalar expressions.
pub fn get_matches(tree: &Rc<Tree>, expr: &str) -> Result<Vec<Node>, Error> {
    get_matches_with(tree, expr, Mode::default())
}

/// [`get_matches`] in the given mode.
pub fn get_matches_with(tree: &Rc<Tree>, expr: &str, mode: Mode) -> Result<Vec<Node>, Error> {
    match evaluate_with(tree, expr, mode)? {
        Value::NodeSet(nodes) => Ok(nodes),
        other => Err(Error::ClassCast(format!("'{}' does not give a node-set but {:?}", expr, other))),
    }
}

/// `Jaxen.getMatch`: the single matching tree, if there is exactly one
/// match ([`Mode::Standard`]). A single attribute match fails, as the Java
/// cast to `Tree` does.
pub fn get_match(tree: &Rc<Tree>, expr: &str) -> Result<Option<Rc<Tree>>, Error> {
    get_match_with(tree, expr, Mode::default())
}

/// [`get_match`] in the given mode.
pub fn get_match_with(tree: &Rc<Tree>, expr: &str, mode: Mode) -> Result<Option<Rc<Tree>>, Error> {
    match evaluate_with(tree, expr, mode)? {
        Value::NodeSet(nodes) => {
            if nodes.len() != 1 {
                return Ok(None);
            }
            match &nodes[0] {
                Node::Tree(t) => Ok(Some(t.clone())),
                Node::Attribute(_) => Err(Error::ClassCast("attribute is not a Tree".into())),
            }
        }
        // A scalar is a singleton list in Java, then cast to Tree.
        _ => Err(Error::ClassCast(format!("'{}' does not give a node-set", expr))),
    }
}

/// `Jaxen.getAllText`: if there is a single match ([`Mode::Standard`]), the
/// text of all tokens in it (`Tree.getAllText()`, comments included, in both
/// modes); `None` otherwise.
pub fn get_all_text(tree: &Rc<Tree>, expr: &str) -> Result<Option<String>, Error> {
    get_all_text_with(tree, expr, Mode::default())
}

/// [`get_all_text`] in the given mode (the mode only affects which nodes
/// match).
pub fn get_all_text_with(tree: &Rc<Tree>, expr: &str, mode: Mode) -> Result<Option<String>, Error> {
    Ok(get_match_with(tree, expr, mode)?.map(|t| t.all_text()))
}

/// Evaluates and converts the result with XPath's `string()`
/// ([`Mode::Standard`], so never `None`).
pub fn evaluate_to_string(tree: &Rc<Tree>, expr: &str) -> Result<Option<String>, Error> {
    evaluate_to_string_with(tree, expr, Mode::default())
}

/// [`evaluate_to_string`] in the given mode; in Java mode `None` stands for
/// Java `null`, e.g. for an element.
pub fn evaluate_to_string_with(tree: &Rc<Tree>, expr: &str, mode: Mode) -> Result<Option<String>, Error> {
    Ok(evaluate_with(tree, expr, mode)?.to_xpath_string_with(mode))
}
