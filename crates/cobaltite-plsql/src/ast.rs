//! What the parser makes of a block. Each part has where it begins, for the line and column of
//! the messages of Oracle (ORA-06550, ORA-06512).

/// A line and a column, from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Hash)]
pub struct Pos {
    pub line: u32,
    pub column: u32,
}

/// An identifier: an ordinary one in upper case, a quoted one as it is (LR 23, 3-6 to 3-8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    pub at: Pos,
}

/// plsql_block (LR 23, ch. 14, "Block").
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub labels: Vec<Name>,
    pub declarations: Vec<Declaration>,
    pub body: Vec<Statement>,
    /// The exception handlers of its EXCEPTION part.
    pub handlers: Vec<Handler>,
    pub at: Pos,
}

/// Exception Handler (LR 23, ch. 14): WHEN its exceptions, or OTHERS, THEN its statements; `at`
/// is where WHEN is, where Oracle tells the errors of the handler (measured: PLS-00370, PLS-00483).
#[derive(Clone, Debug, PartialEq)]
pub struct Handler {
    /// The names of the exceptions, each with the names before its dots.
    pub choices: Vec<Vec<Name>>,
    pub others: bool,
    pub body: Sequence,
    pub at: Pos,
}

/// A data type as it is written: a name, and its size and scale or other numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct DataType {
    pub name: Vec<Name>,
    pub sizes: Vec<Size>,
    /// CHAR or BYTE after the size of VARCHAR2 and CHAR ("Character Data Types").
    pub semantics: Option<String>,
    /// TYPE or ROWTYPE after a %: the type of the item of the name (LR 23, ch. 14, "%TYPE
    /// Attribute", "%ROWTYPE Attribute").
    pub attribute: Option<Name>,
    pub at: Pos,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Size {
    /// A number, with a sign.
    pub text: String,
    pub at: Pos,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Declaration {
    /// Scalar Variable Declaration and Constant Declaration (LR 23, ch. 14).
    Variable { name: Name, data_type: DataType, constant: bool, not_null: bool, value: Option<Expr> },
    /// Exception Declaration: `name EXCEPTION;`.
    Exception(Name),
    /// EXCEPTION_INIT Pragma: the exception and the error code, an integer literal with its sign.
    ExceptionInit { name: Name, code: Size },
    /// A RECORD type or a collection type (LR 23, ch. 14, "Record Variable Declaration",
    /// "Collection Variable Declaration").
    Type { name: Name, definition: TypeDefinition },
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeDefinition {
    /// RECORD (field_definition, ...).
    Record(Vec<FieldDefinition>),
    /// TABLE OF datatype [NOT NULL], with INDEX BY and the type of its index for an associative
    /// array.
    Table { element: DataType, not_null: bool, index: Option<DataType> },
    /// VARRAY (size_limit) OF datatype [NOT NULL], also VARYING ARRAY, which begins at `at`.
    Varray { limit: Size, element: DataType, not_null: bool, at: Pos },
}

/// field datatype [[NOT NULL] {:= | DEFAULT} expression].
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDefinition {
    pub name: Name,
    pub data_type: DataType,
    pub not_null: bool,
    pub value: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Statement {
    pub labels: Vec<Name>,
    pub kind: StatementKind,
    pub at: Pos,
}

/// The statements of a branch or of a loop, with where the word which begins them is (THEN, ELSE,
/// LOOP), where Oracle tells "Statement ignored" of a GOTO into them (measured).
#[derive(Clone, Debug, PartialEq)]
pub struct Sequence {
    pub statements: Vec<Statement>,
    pub at: Pos,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StatementKind {
    /// Assignment Statement.
    Assign { target: Expr, value: Expr },
    /// NULL Statement.
    Null,
    Block(Block),
    /// IF Statement: the conditions of IF and ELSIF with their statements, and ELSE.
    If { branches: Vec<(Expr, Sequence)>, otherwise: Option<Sequence> },
    /// CASE Statement, simple with a selector or searched without one.
    Case { selector: Option<Expr>, whens: Vec<(Expr, Sequence)>, otherwise: Option<Sequence> },
    /// Basic LOOP Statement.
    Loop(Sequence),
    /// WHILE LOOP Statement.
    While { condition: Expr, body: Sequence },
    /// FOR LOOP Statement with one range: FOR index IN [REVERSE] low .. high.
    For { index: Name, reverse: bool, low: Expr, high: Expr, body: Sequence },
    /// EXIT Statement, or CONTINUE Statement with `continues`.
    Exit { continues: bool, label: Option<Name>, when: Option<Expr> },
    /// GOTO Statement.
    Goto(Name),
    /// RAISE Statement: an exception, or none in a handler to raise again the one it handles.
    Raise(Option<Vec<Name>>),
    /// A call of a procedure: its name, with the names before its dots, and its arguments.
    Call { name: Vec<Name>, arguments: Vec<Expr> },
    /// Collection Method Invocation of a procedure (DELETE, TRIM, EXTEND) of a collection which is
    /// an element or a field: the whole [`ExprKind::Component`] or [`ExprKind::Element`] of it.
    Method(Expr),
    /// A statement of static SQL (LR 23, ch. 7, "Static SQL").
    Sql(SqlStatement),
    /// FORALL Statement (LR 23, ch. 14, "FORALL Statement", 14-105): its index, the bounds of
    /// the indexes, SAVE EXCEPTIONS, and the DML statement.
    Forall { index: Name, bounds: ForallBounds, save_exceptions: bool, dml: SqlStatement },
}

/// The bounds clause of FORALL (LR 23, 14-106).
#[derive(Clone, Debug, PartialEq)]
pub enum ForallBounds {
    /// lower_bound .. upper_bound.
    Range { low: Expr, high: Expr },
    /// INDICES OF collection [BETWEEN lower_bound AND upper_bound].
    IndicesOf { collection: Vec<Name>, low: Option<Expr>, high: Option<Expr> },
    /// VALUES OF index_collection.
    ValuesOf { collection: Vec<Name> },
}

/// The statements of static SQL which a block may have (LR 23, 7.1.1, "Statements"): SELECT
/// INTO (also with a WITH clause), INSERT, UPDATE, DELETE, MERGE, COMMIT, ROLLBACK, SAVEPOINT,
/// LOCK TABLE and SET TRANSACTION.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqlKind {
    Select,
    Insert,
    Update,
    Delete,
    Merge,
    Commit,
    Rollback,
    Savepoint,
    LockTable,
    SetTransaction,
}

/// A statement of SQL as its tokens, without the semicolon after it; for SELECT INTO, `into` is
/// where INTO and its targets are among them, and `targets` the targets.
#[derive(Clone, Debug, PartialEq)]
pub struct SqlStatement {
    pub kind: SqlKind,
    pub tokens: Vec<crate::lexer::Token>,
    /// The tokens from BULK COLLECT (of a query) or INTO up to and including the targets, which
    /// the database text does not have (they are of PL/SQL).
    pub into: Option<std::ops::Range<usize>>,
    pub targets: Vec<Expr>,
    /// SELECT: BULK COLLECT INTO, whose targets are collections (LR 23, ch. 13, "BULK COLLECT
    /// Clause").
    pub bulk: bool,
    /// INSERT, UPDATE and DELETE: RETURNING ... INTO (LR 23, ch. 14, "RETURNING INTO Clause").
    pub returning: Option<Returning>,
    /// Where the semicolon after the statement is, where Oracle tells ORA-00913 and ORA-00947 of
    /// its INTO targets (measured on Oracle Free 23.26.4).
    pub end: Pos,
}

/// The RETURNING clause of INSERT, UPDATE or DELETE: its expressions are the tokens before
/// `into`, and `exprs` how many of them there are.
#[derive(Clone, Debug, PartialEq)]
pub struct Returning {
    pub targets: Vec<Expr>,
    /// The tokens from INTO (or BULK COLLECT) up to and including the targets.
    pub into: std::ops::Range<usize>,
    pub exprs: usize,
    pub bulk: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub at: Pos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unary {
    Plus,
    Minus,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binary {
    Power,
    Modulo,
    Times,
    Divide,
    Plus,
    Minus,
    Concat,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    And,
    Or,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    /// A numeric literal as it is written.
    Number(String),
    Text(String),
    Boolean(bool),
    Null,
    /// A name, with the names after its dots.
    Name(Vec<Name>),
    Bind(String),
    /// A name with arguments: a function, or an element of a collection.
    Call { name: Vec<Name>, arguments: Vec<Expr> },
    Unary(Unary, Box<Expr>),
    Binary { op: Binary, left: Box<Expr>, right: Box<Expr>, op_at: Pos },
    /// CASE [selector] WHEN when THEN result ... [ELSE result] END (LR 23, CASE Expression).
    Case { selector: Option<Box<Expr>>, whens: Vec<(Expr, Expr)>, otherwise: Option<Box<Expr>> },
    IsNull { value: Box<Expr>, not: bool },
    /// value BETWEEN low AND high, and NOT BETWEEN.
    Between { value: Box<Expr>, low: Box<Expr>, high: Box<Expr>, not: bool },
    /// value LIKE pattern [ESCAPE escape], and NOT LIKE.
    Like { value: Box<Expr>, pattern: Box<Expr>, escape: Option<Box<Expr>>, not: bool },
    /// value IN (list), and NOT IN.
    In { value: Box<Expr>, list: Vec<Expr>, not: bool },
    /// A DATE literal, or a TIMESTAMP literal with `timestamp`.
    Datetime { value: crate::datetime::DateTime, timestamp: bool },
    /// An INTERVAL literal.
    Interval(crate::datetime::Interval),
    /// SQL%attribute, of the implicit cursor (LR 23, 7.2.1, "Implicit Cursors"): the attribute
    /// in upper case, and where it is.
    SqlAttribute(Name),
    /// A field, or a collection method, of what is before the dot, which is no name: `a(1).f`.
    Component { base: Box<Expr>, name: Name },
    /// An element of what is before the parentheses, which is no name: `a(1)(2)`, `r.f(1).g(2)`.
    Element { base: Box<Expr>, arguments: Vec<Expr> },
    /// choice => value in the parentheses of a qualified expression or of a call: a name of a
    /// field or of a parameter, or an index; `None` for OTHERS (LR 23, ch. 14, "Qualified
    /// Expression").
    Association { choice: Option<Box<Expr>>, value: Box<Expr> },
}
