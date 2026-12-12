//! An intermediate representation of COBOL programs.
//!
//! [`lower`] makes it from the semantic model. What the program does is made
//! explicit: names are places in memory, conditions and expressions are trees
//! of operations with the precision of each, and control flow is a graph of
//! [`Block`]s. It can be interpreted (`koopa-interp`), and has what is needed
//! to compile it.
//!
//! Unlike the semantic model this is all or nothing. Whatever is not
//! supported, or not understood by the grammar, is an [`Error`]; a program is
//! never executed without some of its parts.

mod conditions;
mod lower;
mod operands;
mod show;
mod statements;
mod syntax;

use std::fmt;
use std::rc::Rc;

use koopa_runtime::{Class, Decimal, Figurative, Form, Kind};

pub use lower::{lower, Options};

pub type BlockId = usize;
/// Index into [`Program::procedures`].
pub type ProcedureId = usize;

#[derive(Debug)]
pub struct Program {
    pub name: String,
    /// All data, as it is when the program starts. Items without a VALUE are
    /// LOW-VALUES.
    pub memory: Vec<u8>,
    pub blocks: Vec<Block>,
    pub entry: BlockId,
    /// The names of the sections and paragraphs.
    pub procedures: Vec<String>,
    /// The special register RETURN-CODE.
    pub return_code: Place,
}

/// Operations which are executed one after the other.
#[derive(Debug)]
pub struct Block {
    pub operations: Vec<(Operation, Position)>,
    pub end: End,
    /// Of the statement which `end` comes from.
    pub end_position: Position,
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum Operation {
    /// The source is evaluated once, and each target right before it is set.
    Move { from: Operand, to: Vec<Place> },
    /// Evaluates `value`, and then sets the targets in turn. Tells whether
    /// there was a size error, see [`Condition::SizeError`].
    Compute {
        value: Expression,
        stores: Vec<Store>,
        /// On a size error targets keep their values. Otherwise they lose
        /// their first digits, and division by zero ends the program.
        checked: bool,
    },
    /// DIVIDE with REMAINDER.
    Divide { dividend: Expression, divisor: Expression, quotient: Store, remainder: Place, checked: bool },
    Display { items: Vec<Operand>, newline: bool, to_errors: bool },
}

#[derive(Debug)]
pub struct Store {
    pub to: Place,
    pub rounded: bool,
    /// If not simply the value: has [`Expression::Value`] in it.
    pub with: Option<Expression>,
}

/// Where control goes at the end of a block.
#[derive(Clone, Debug)]
pub enum End {
    Jump(BlockId),
    Branch { condition: Condition, yes: BlockId, no: BlockId },
    /// GO TO ... DEPENDING ON: to the first target for 1.
    Switch { on: Expression, targets: Vec<BlockId>, otherwise: BlockId },
    /// Goes to `first`, and to `then` from the end of the procedure `last`.
    Perform { first: BlockId, last: ProcedureId, then: BlockId },
    /// The end of a section or paragraph: back to where it was performed
    /// from, or on to what follows it.
    Return { procedure: ProcedureId, next: BlockId },
    Stop,
}

#[derive(Clone, Debug)]
pub enum Operand {
    Item(Place),
    Text(Vec<u8>),
    /// A numeric literal, and the number of its digits.
    Number(Decimal, u32),
    Figurative(Figurative),
}

/// A piece of memory.
#[derive(Clone, Debug)]
pub struct Place {
    pub name: String,
    pub address: usize,
    pub size: usize,
    pub kind: Rc<Kind>,
    pub subscripts: Vec<Subscript>,
    /// Reference modification.
    pub part: Option<Box<Part>>,
    /// The item it belongs to, in the items of the semantic model's program.
    /// `None` for indexes and what else is not declared as an item.
    pub item: Option<koopa_semantics::ItemId>,
}

#[derive(Clone, Debug)]
pub struct Subscript {
    /// From 1 to `max`.
    pub value: Expression,
    pub max: u64,
    /// Bytes from one occurrence to the next.
    pub stride: usize,
}

#[derive(Clone, Debug)]
pub struct Part {
    pub start: Expression,
    pub length: Option<Expression>,
}

#[derive(Clone, Debug)]
pub enum Expression {
    Number(Decimal),
    /// Is of [`Kind::Number`].
    Item(Place),
    /// In a [`Store`]: what was computed.
    Value(Form),
    Negate(Box<Expression>),
    /// The result has the digits of the form at most; further decimals are
    /// cut off.
    Binary { operator: Operator, left: Box<Expression>, right: Box<Expression>, form: Form },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Clone, Debug)]
pub enum Condition {
    Always(bool),
    Not(Box<Condition>),
    /// The second one is evaluated only if it matters.
    And(Box<Condition>, Box<Condition>),
    Or(Box<Condition>, Box<Condition>),
    Numbers(Expression, Relation, Expression),
    /// Compares characters.
    Texts(Operand, Relation, Operand),
    Class(Place, Class),
    /// Whether the last [`Operation::Compute`] or `Divide` had one.
    SizeError,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Less,
    LessOrEqual,
    Equal,
    NotEqual,
    GreaterOrEqual,
    Greater,
}

impl Relation {
    pub fn holds(self, order: std::cmp::Ordering) -> bool {
        match self {
            Relation::Less => order.is_lt(),
            Relation::LessOrEqual => order.is_le(),
            Relation::Equal => order.is_eq(),
            Relation::NotEqual => order.is_ne(),
            Relation::GreaterOrEqual => order.is_ge(),
            Relation::Greater => order.is_gt(),
        }
    }

    pub fn inverse(self) -> Relation {
        match self {
            Relation::Less => Relation::GreaterOrEqual,
            Relation::LessOrEqual => Relation::Greater,
            Relation::Equal => Relation::NotEqual,
            Relation::NotEqual => Relation::Equal,
            Relation::GreaterOrEqual => Relation::Less,
            Relation::Greater => Relation::LessOrEqual,
        }
    }
}

/// A place in the source.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Position {
    /// If it is in a copybook, for example.
    pub file: Option<Rc<str>>,
    pub line: i32,
    pub column: i32,
}

/// Why a program cannot be executed.
#[derive(Clone, Debug)]
pub struct Error {
    pub position: Position,
    pub text: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}: {}", self.position.line, self.position.column, self.text)
    }
}
