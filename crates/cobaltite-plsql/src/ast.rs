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
    /// An explicit cursor declaration and definition: `CURSOR name [(params)] IS select;` (LR
    /// 23, ch. 14, "Explicit Cursor Declaration and Definition"). `at` is where CURSOR is.
    Cursor { name: Name, params: Vec<CursorParam>, query: SqlStatement, at: Pos },
    /// A PROCEDURE or FUNCTION of the block (LR 23, ch. 8, "Subprograms").
    Subprogram(Subprogram),
}

/// A formal parameter of an explicit cursor (LR 23, "cursor_parameter_dec"): `name [IN] type
/// [DEFAULT expr]`, and `IN` is the only mode.
#[derive(Clone, Debug, PartialEq)]
pub struct CursorParam {
    pub name: Name,
    pub data_type: DataType,
    pub default: Option<Expr>,
}

/// A PROCEDURE or FUNCTION of the declarative part of a block, with its body, or a forward
/// declaration (LR 23, ch. 8, "Subprogram Declaration"; "Forward Declaration").
#[derive(Clone, Debug, PartialEq)]
pub struct Subprogram {
    pub kind: SubprogramKind,
    pub name: Name,
    pub parameters: Vec<Parameter>,
    /// The type after RETURN, for a FUNCTION.
    pub return_type: Option<DataType>,
    /// The declarations of its block: variables, types, exceptions and subprograms of its own.
    pub declarations: Vec<Declaration>,
    pub body: Vec<Statement>,
    pub handlers: Vec<Handler>,
    /// Where PROCEDURE or FUNCTION is.
    pub at: Pos,
    /// A forward declaration, which ends with `;` and has no body yet.
    pub forward: bool,
    /// A PROCEDURE or FUNCTION stored by CREATE (LR 23, ch. 15, "CREATE PROCEDURE Statement",
    /// "CREATE FUNCTION Statement"), which sees no variable of the block which calls it.
    pub stored: bool,
    /// The package whose subprogram this is, when a CREATE PACKAGE BODY has made it.
    pub package: Option<String>,
    /// Which statement of SQL of the session resolved this subprogram's statements of SQL: the
    /// place of each in the CREATE text.
    pub sql_scope: u32,
}

/// CREATE [OR REPLACE] PROCEDURE or FUNCTION (LR 23, ch. 15): what the interpreter keeps in the
/// session, to call from the blocks which follow.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateSubprogram {
    pub replace: bool,
    pub subprogram: Subprogram,
}

/// CREATE [OR REPLACE] PACKAGE [BODY] (LR 23, ch. 15, "CREATE PACKAGE Statement", "CREATE PACKAGE
/// BODY Statement"): its declarations; the spec has the prototypes of its subprograms, the body
/// has their definitions (and private declarations).
#[derive(Clone, Debug, PartialEq)]
pub struct CreatePackage {
    pub replace: bool,
    pub body: bool,
    pub name: Name,
    pub declarations: Vec<Declaration>,
    pub at: Pos,
}

/// What CREATE makes.
#[derive(Clone, Debug, PartialEq)]
pub enum Create {
    Subprogram(CreateSubprogram),
    Package(CreatePackage),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubprogramKind {
    Procedure,
    Function,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterMode {
    In,
    Out,
    InOut,
}

/// One parameter: its name, its mode (IN when none is written), its type, and its default value.
#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    pub name: Name,
    pub mode: ParameterMode,
    pub data_type: DataType,
    pub value: Option<Expr>,
    pub at: Pos,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeDefinition {
    /// RECORD (field_definition, ...).
    Record(Vec<FieldDefinition>),
    /// TABLE OF datatype [NOT NULL], with INDEX BY and the type of its index for an associative
    /// array; TABLE is at `at`.
    Table { element: DataType, not_null: bool, index: Option<DataType>, at: Pos },
    /// VARRAY (size_limit) OF datatype [NOT NULL], also VARYING ARRAY, which begins at `at`.
    Varray { limit: Size, element: DataType, not_null: bool, at: Pos },
    /// REF CURSOR (LR 23, ch. 14, "Cursor Variable Declaration"): a weak cursor variable type
    /// when `return_type` is None, and a strong one with its RETURN row type otherwise; `at` is
    /// where REF is, for PLS-00362.
    RefCursor { return_type: Option<DataType>, at: Pos },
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

/// One iterand of a FOR LOOP (LR 23, ch. 14, "Iterator"): its name, MUTABLE or IMMUTABLE if it
/// has one after its name (`Some(true)` for MUTABLE), and its type if it has one.
#[derive(Clone, Debug, PartialEq)]
pub struct Iterand {
    pub name: Name,
    pub mutable: Option<bool>,
    pub data_type: Option<DataType>,
}

/// One qualified iteration control of a FOR LOOP: `[REVERSE] control [WHILE expr] [WHEN expr]`
/// (LR 23, ch. 14, "Iterator"): the stopping predicate WHILE comes before the skipping predicate
/// WHEN.
#[derive(Clone, Debug, PartialEq)]
pub struct IterationControl {
    pub reverse: bool,
    /// Where the control begins, after REVERSE: where Oracle tells PLS-00855 and PLS-00856.
    pub at: Pos,
    pub kind: IterationKind,
    /// The stopping predicate WHILE.
    pub stopping: Option<Expr>,
    /// The skipping predicate WHEN.
    pub skipping: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IterationKind {
    /// lower_bound .. upper_bound [BY step]
    Stepped { low: Expr, high: Expr, step: Option<Expr> },
    /// [REPEAT] expr
    Single { repeat: bool, expr: Expr },
    /// VALUES OF expr
    ValuesOf(Expr),
    /// INDICES OF expr
    IndicesOf(Expr),
    /// PAIRS OF expr
    PairsOf(Expr),
    /// A query in parentheses: `FOR r IN (SELECT ...)` of a cursor FOR loop (LR 23, ch. 14,
    /// "Cursor FOR LOOP Statement").
    Query(SqlStatement),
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
    /// FOR LOOP Statement (LR 23, ch. 5, "FOR LOOP Statement"; ch. 14, "Iterator"): FOR the
    /// iterands IN the iteration controls, with the statements of the body.
    For { iterands: Vec<Iterand>, controls: Vec<IterationControl>, body: Sequence },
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
    /// OPEN of an explicit cursor or a cursor variable without a query: `OPEN c [(args)];` (LR 23,
    /// ch. 14, "OPEN Statement").
    Open { cursor: Vec<Name>, arguments: Vec<Expr> },
    /// OPEN of a cursor variable with a query or a string of SQL: `OPEN cv FOR ... [USING ...];`
    /// (LR 23, ch. 14, "OPEN FOR Statement").
    OpenFor { cursor: Vec<Name>, query: OpenForQuery, using: Vec<UsingArg> },
    /// FETCH of a cursor: `FETCH c [BULK COLLECT] INTO targets [LIMIT expr];` (LR 23, ch. 14,
    /// "FETCH Statement"; ch. 13, "BULK COLLECT Clause").
    Fetch { cursor: Vec<Name>, targets: Vec<Expr>, bulk: bool, limit: Option<Expr> },
    /// CLOSE of a cursor: `CLOSE c;` (LR 23, ch. 14, "CLOSE Statement").
    Close { cursor: Vec<Name> },
    /// EXECUTE IMMEDIATE (LR 23, ch. 14, "EXECUTE IMMEDIATE Statement"): `bulk` is BULK COLLECT
    /// before INTO (a query), and `returning_bulk` BULK COLLECT after RETURNING (DML RETURNING
    /// INTO collections; LR 23, ch. 13, "BULK COLLECT Clause").
    ExecuteImmediate { sql: Expr, into: Vec<Expr>, using: Vec<UsingArg>, returning: Vec<Expr>, bulk: bool, returning_bulk: bool },
    /// FORALL Statement (LR 23, ch. 14, "FORALL Statement", 14-105): its index, the bounds of
    /// the indexes, SAVE EXCEPTIONS, and the DML statement.
    Forall { index: Name, bounds: ForallBounds, save_exceptions: bool, dml: SqlStatement },
    /// RETURN [expression] (LR 23, "RETURN Statement").
    Return(Option<Expr>),
}

/// The query of an OPEN FOR statement: a query of SQL in the block, or a string of dynamic SQL.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenForQuery {
    Static(SqlStatement),
    Dynamic(Expr),
}

/// The mode of a bind argument of USING (LR 23, "using_clause"), which is IN if none is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamMode {
    In,
    Out,
    InOut,
}

/// A bind argument of USING: its mode and its expression; `mode_at` is where the keyword of the
/// mode is (the expression, when the mode is IN by no keyword).
#[derive(Clone, Debug, PartialEq)]
pub struct UsingArg {
    pub mode: ParamMode,
    pub mode_at: Pos,
    pub expr: Expr,
}

/// The bounds clause of FORALL (LR 23, 14-106).
#[derive(Clone, Debug, PartialEq)]
pub enum ForallBounds {
    /// lower_bound .. upper_bound.
    Range { low: Expr, high: Expr },
    /// INDICES OF collection [BETWEEN lower_bound AND upper_bound]; INDICES is at `at`.
    IndicesOf { collection: Vec<Name>, low: Option<Expr>, high: Option<Expr>, at: Pos },
    /// VALUES OF index_collection; VALUES is at `at`.
    ValuesOf { collection: Vec<Name>, at: Pos },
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
    /// UPDATE and DELETE: WHERE CURRENT OF cursor (LR 23, ch. 14, "UPDATE Statement Extensions",
    /// "DELETE Statement Extension").
    pub current_of: Option<CurrentOf>,
    /// Where the semicolon after the statement is, where Oracle tells ORA-00913 and ORA-00947 of
    /// its INTO targets (measured on Oracle Free 23.26.4).
    pub end: Pos,
}

/// WHERE CURRENT OF cursorName: its cursor, the tokens from CURRENT through the name, and
/// where CURRENT is.
#[derive(Clone, Debug, PartialEq)]
pub struct CurrentOf {
    pub cursor: Vec<Name>,
    pub range: std::ops::Range<usize>,
    pub at: Pos,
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
    /// Where each pair of parentheses around it begins, the inner one first: Oracle shows them in
    /// messages, and a variable in them is no variable to assign to.
    pub parentheses: Vec<Pos>,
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
    /// CAST ( expr AS type_name ) (SQL Language Reference 23, ch. 7, CAST; in PL/SQL the
    /// type_name has no length, precision or scale: measured, CAST(x AS VARCHAR2(10)) is
    /// PLS-00103 at the parenthesis).
    /// `alone`: no loop is around it, the unit has no GOTO, and no other CAST to INTEGER and the like of what can be the same text.
    Cast { value: Box<Expr>, data_type: DataType, alone: bool },
    IsNull { value: Box<Expr>, not: bool },
    /// value IS [NOT] NAN, for a BINARY_FLOAT or a BINARY_DOUBLE (measured: IS NAN of a NUMBER is
    /// FALSE, of a text is converted to a NUMBER, and of a DATE or a BOOLEAN is PLS-00306).
    IsNan { value: Box<Expr>, not: bool },
    /// value IS [NOT] INFINITE.
    IsInfinite { value: Box<Expr>, not: bool },
    /// value BETWEEN low AND high, and NOT BETWEEN.
    Between { value: Box<Expr>, low: Box<Expr>, high: Box<Expr>, not: bool },
    /// value LIKE pattern [ESCAPE escape], and NOT LIKE.
    Like { value: Box<Expr>, pattern: Box<Expr>, escape: Option<Box<Expr>>, not: bool },
    /// value IN (list), and NOT IN.
    In { value: Box<Expr>, list: Vec<Expr>, not: bool },
    /// A DATE literal, or a TIMESTAMP literal with `timestamp`, with the offset of its time zone
    /// in minutes for one WITH TIME ZONE, and its text as it is written.
    Datetime { value: crate::datetime::DateTime, timestamp: bool, zone: Option<i32>, text: String },
    /// An INTERVAL literal, with its text and its fields as Oracle shows them: `1-2, YEAR TO MONTH`.
    Interval(crate::datetime::Interval, String),
    /// value AT TIME ZONE zone, or value AT LOCAL when `zone` is None (SQL Language Reference 23,
    /// "Datetime Expressions", with AT LOCAL; measured on Oracle Database Free 23.26.4).
    AtTimeZone { value: Box<Expr>, zone: Option<Box<Expr>> },
    /// EXTRACT(field FROM value) (SQL Language Reference 23, ch. 7, EXTRACT): the field at its
    /// position, and the value.
    Extract { field: Name, value: Box<Expr> },
    /// SQL%attribute, of the implicit cursor (LR 23, 7.2.1, "Implicit Cursors"): the attribute
    /// in upper case, and where it is.
    SqlAttribute(Name),
    /// cursor%attribute of an explicit cursor or a cursor variable (LR 23, ch. 14, "Named Cursor
    /// Attribute"): ISOPEN, FOUND, NOTFOUND or ROWCOUNT, in upper case, and where it is.
    CursorAttribute { cursor: Vec<Name>, attribute: Name },
    /// SQL%BULK_ROWCOUNT(index) (LR 23, ch. 13, "Getting Number of Rows Affected by FORALL
    /// Statement"): the rows processed by the iteration of the last FORALL with that index.
    SqlBulkRowcount(Box<Expr>),
    /// SQL%BULK_EXCEPTIONS.COUNT (LR 23, ch. 13, "Handling FORALL Exceptions After FORALL
    /// Statement Completes"): how many exceptions a FORALL with SAVE EXCEPTIONS saved, and
    /// where COUNT is.
    SqlBulkExceptionCount(Pos),
    /// SQL%BULK_EXCEPTIONS(index).ERROR_INDEX or .ERROR_CODE: the iteration (counted from 1)
    /// and the error code (positive, as ORA-n) of an exception which SAVE EXCEPTIONS saved.
    SqlBulkException { index: Box<Expr>, field: Name },
    /// A field, or a collection method, of what is before the dot, which is no name: `a(1).f`.
    Component { base: Box<Expr>, name: Name },
    /// An element of what is before the parentheses, which is no name: `a(1)(2)`, `r.f(1).g(2)`.
    Element { base: Box<Expr>, arguments: Vec<Expr> },
    /// choice => value in the parentheses of a qualified expression or of a call: a name of a
    /// field or of a parameter, or an index; `None` for OTHERS (LR 23, ch. 14, "Qualified
    /// Expression").
    Association { choice: Option<Box<Expr>>, value: Box<Expr> },
}
