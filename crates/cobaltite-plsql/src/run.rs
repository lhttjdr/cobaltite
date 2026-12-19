//! Executing a block: first it is compiled, as Oracle does, and any error of the compilation is
//! ORA-06550 with each PLS error, and nothing is executed; then it is executed, and an exception
//! which no handler takes ends it with its ORA error and ORA-06512 with the line where it was
//! raised. The texts of the messages are those of Oracle Database Free 23, which the cases of
//! tests/cases tell; where its error messages changed with the release, the release has its own.

use std::collections::HashMap;

use crate::ast::*;
use crate::lexer::{tokens, Kind};
use crate::number::Number;
use crate::parser::{parse, Unparsed};
use crate::reserved::plsql_reserved;
use crate::value::{Family, Type, Value};
use crate::{Answered, Bind, Failed, Sql};

/// What a block is executed by.
#[derive(Clone, Debug)]
pub struct Options {
    /// The release of Oracle, as `--sql oracle:V` has it: for its reserved words.
    pub version: String,
}

impl Default for Options {
    fn default() -> Options {
        Options { version: "26".into() }
    }
}

/// An error of the compilation: where, PLS-n with its message, and what Oracle says after it.
struct Compiled {
    at: Pos,
    pls: u32,
    message: String,
    then: Then,
}

enum Then {
    Nothing,
    /// "PL/SQL: Statement ignored" where the statement begins.
    StatementIgnored(Pos),
    /// "PL/SQL: Compilation unit analysis terminated" at line 0, column 0, and no more errors.
    Terminated,
}

/// An exception which is raised: its ORA code, its message with ORA-n in front, and where.
#[derive(Debug)]
struct Raised {
    code: i32,
    message: String,
    at: Pos,
}

/// The reason why a block stops: an exception, or what is refused.
enum Stop {
    Raised(Raised),
    Refused(String),
}

type Done<T> = Result<T, Stop>;

/// VALUE_ERROR, ORA-06502, with the detail which Oracle Database Free 23 adds after a colon.
fn value_error(detail: Option<&str>, at: Pos) -> Stop {
    let message = match detail {
        Some(d) => format!("ORA-06502: PL/SQL: value or conversion error: {d}"),
        None => "ORA-06502: PL/SQL: value or conversion error".to_string(),
    };
    Stop::Raised(Raised { code: 6502, message, at })
}

fn not_yet(what: &str) -> Stop {
    Stop::Refused(format!("not supported yet in PL/SQL: {what}"))
}

#[derive(Clone, Debug)]
struct Variable {
    name: String,
    data_type: Type,
    value: Value,
    constant: bool,
    not_null: bool,
}

/// The variables of a block, with its labels.
#[derive(Default)]
struct Frame {
    labels: Vec<String>,
    variables: Vec<Variable>,
}

/// Where a name is: a variable of a frame, or a bind variable.
#[derive(Clone, Copy, Debug)]
enum Place {
    Variable { frame: usize, at: usize },
    Bind(usize),
}

struct Machine<'s> {
    frames: Vec<Frame>,
    /// The bind variables, in the order of their first place in the text.
    binds: Vec<Variable>,
    bind_names: HashMap<String, usize>,
    #[allow(dead_code)]
    sql: &'s mut dyn Sql,
}

impl Machine<'_> {
    /// The variable of a name, from the innermost block, or of a label and a name.
    fn find(&self, name: &[Name]) -> Option<Place> {
        match name {
            [one] => self.frames.iter().enumerate().rev().find_map(|(f, frame)| {
                frame.variables.iter().rposition(|v| v.name == one.text).map(|at| Place::Variable { frame: f, at })
            }),
            [label, one] => self.frames.iter().enumerate().rev().find(|(_, frame)| frame.labels.contains(&label.text)).and_then(|(f, frame)| {
                frame.variables.iter().rposition(|v| v.name == one.text).map(|at| Place::Variable { frame: f, at })
            }),
            _ => None,
        }
    }

    fn variable(&self, p: Place) -> &Variable {
        match p {
            Place::Variable { frame, at } => &self.frames[frame].variables[at],
            Place::Bind(i) => &self.binds[i],
        }
    }

    fn variable_mut(&mut self, p: Place) -> &mut Variable {
        match p {
            Place::Variable { frame, at } => &mut self.frames[frame].variables[at],
            Place::Bind(i) => &mut self.binds[i],
        }
    }

    fn bind(&self, name: &str) -> Place {
        Place::Bind(self.bind_names[name])
    }
}

/// The type of a declaration, if it is one which this unit has.
fn data_type(t: &DataType) -> Result<Type, Stop> {
    let [name] = t.name.as_slice() else { return Err(not_yet("types of packages and schemas")) };
    let size = |i: usize| -> Option<&str> { t.sizes.get(i).map(|s| s.text.as_str()) };
    match name.text.as_str() {
        "NUMBER" => {
            if t.semantics.is_some() || t.sizes.len() > 2 {
                return Err(not_yet("this NUMBER"));
            }
            let precision = match size(0) {
                None | Some("*") => None,
                Some(p) => Some(p.parse::<u32>().map_err(|_| not_yet("this precision of NUMBER"))?),
            };
            let scale = match size(1) {
                None => None,
                Some(s) => Some(s.parse::<i32>().map_err(|_| not_yet("this scale of NUMBER"))?),
            };
            Ok(Type::Number { precision, scale })
        }
        "VARCHAR2" => {
            let (Some(s), 1) = (size(0), t.sizes.len()) else { return Err(not_yet("VARCHAR2 without a size")) };
            let size = s.parse::<u32>().map_err(|_| not_yet("this size of VARCHAR2"))?;
            Ok(Type::Varchar2 { size, chars: t.semantics.as_deref() == Some("CHAR") })
        }
        "BOOLEAN" if t.sizes.is_empty() => Ok(Type::Boolean),
        other => Err(not_yet(&format!("the data type {other}"))),
    }
}

/// The family of the value of an expression, as far as the compiler knows it: `None` for NULL,
/// which fits any.
fn family_of(m: &Machine, e: &Expr) -> Option<Family> {
    match &e.kind {
        ExprKind::Number(_) => Some(Family::Number),
        ExprKind::Text(t) if t.is_empty() => None,
        ExprKind::Text(_) => Some(Family::Text),
        ExprKind::Boolean(_) => Some(Family::Boolean),
        ExprKind::Null => None,
        ExprKind::Name(n) => m.find(n).map(|p| m.variable(p).data_type.family()),
        ExprKind::Bind(b) => Some(m.variable(m.bind(b)).data_type.family()),
        ExprKind::Call { .. } => None,
        ExprKind::Unary(Unary::Not, _) | ExprKind::IsNull { .. } => Some(Family::Boolean),
        ExprKind::Unary(_, _) => Some(Family::Number),
        ExprKind::Binary(op, _, _) => Some(match op {
            Binary::Power | Binary::Times | Binary::Divide | Binary::Plus | Binary::Minus => Family::Number,
            Binary::Concat => Family::Text,
            _ => Family::Boolean,
        }),
    }
}

/// Whether a value of one family can be assigned to a variable of another: NUMBER and VARCHAR2
/// convert into each other, BOOLEAN into neither (LR 23, ch. 4, "Implicit Data Conversion"; PLS-
/// 00382 of Oracle Database Free 23).
fn assignable(from: Family, to: Family) -> bool {
    from == to || from != Family::Boolean && to != Family::Boolean
}

/// The compilation: the names which are not declared, and what may not be assigned. It declares
/// the variables as it goes, with no values, and takes them away after.
struct Checker<'m, 's> {
    m: &'m mut Machine<'s>,
    errors: Vec<Compiled>,
    terminated: bool,
}

impl Checker<'_, '_> {
    /// The first name in an expression which is not declared.
    fn undeclared<'e>(&self, e: &'e Expr) -> Option<&'e Name> {
        match &e.kind {
            ExprKind::Name(n) if self.m.find(n).is_none() => Some(&n[0]),
            ExprKind::Unary(_, v) | ExprKind::IsNull { value: v, .. } => self.undeclared(v),
            ExprKind::Binary(_, a, b) => self.undeclared(a).or_else(|| self.undeclared(b)),
            ExprKind::Call { arguments, .. } => arguments.iter().find_map(|a| self.undeclared(a)),
            _ => None,
        }
    }

    fn block(&mut self, b: &Block) {
        self.m.frames.push(Frame { labels: b.labels.iter().map(|l| l.text.clone()).collect(), variables: Vec::new() });
        for d in &b.declarations {
            if self.terminated {
                break;
            }
            let Declaration::Variable { name, data_type: t, constant, not_null, value } = d;
            if *constant && value.is_none() {
                self.errors.push(Compiled {
                    at: name.at,
                    pls: 322,
                    message: format!("declaration of a constant '{}' must contain an initialization assignment", name.text),
                    then: Then::Terminated,
                });
                self.terminated = true;
                break;
            }
            if *not_null && value.is_none() {
                self.errors.push(Compiled { at: t.at, pls: 218, message: "a variable declared NOT NULL must have an initialization assignment".into(), then: Then::Nothing });
            }
            if let Some(v) = value {
                // In a declaration it ends the compilation, as Oracle Database Free 23 does.
                if let Some(n) = self.undeclared(v) {
                    self.errors.push(Compiled { at: n.at, pls: 201, message: format!("identifier '{}' must be declared", n.text), then: Then::Terminated });
                    self.terminated = true;
                    break;
                }
            }
            // The type was checked before the compilation; an unknown one is refused then.
            let data_type = data_type(t).unwrap_or(Type::Boolean);
            self.m.frames.last_mut().unwrap().variables.push(Variable { name: name.text.clone(), data_type, value: Value::Null, constant: *constant, not_null: *not_null });
        }
        for s in &b.body {
            if self.terminated {
                break;
            }
            self.statement(s);
        }
        self.m.frames.pop();
    }

    fn statement(&mut self, s: &Statement) {
        match &s.kind {
            StatementKind::Null => {}
            StatementKind::Block(b) => self.block(b),
            StatementKind::Assign { target, value } => {
                let ignored = Then::StatementIgnored(s.at);
                if let Some(n) = self.undeclared(target).or_else(|| self.undeclared(value)) {
                    self.errors.push(Compiled { at: n.at, pls: 201, message: format!("identifier '{}' must be declared", n.text), then: ignored });
                    return;
                }
                if let ExprKind::Name(n) = &target.kind {
                    let v = self.m.variable(self.m.find(n).unwrap());
                    if v.constant {
                        let shown = n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
                        self.errors.push(Compiled { at: target.at, pls: 363, message: format!("expression '{shown}' cannot be used as an assignment target"), then: ignored });
                        return;
                    }
                }
                if let (Some(to), Some(from)) = (family_of(self.m, target), family_of(self.m, value)) {
                    if !assignable(from, to) {
                        self.errors.push(Compiled { at: value.at, pls: 382, message: "expression is of wrong type".into(), then: ignored });
                    }
                }
            }
        }
    }
}

/// What a value becomes in a variable of a type, or the exception for it.
fn fitted(v: Value, to: &Type, not_null: bool, at: Pos) -> Done<Value> {
    if v == Value::Null {
        return if not_null { Err(value_error(None, at)) } else { Ok(v) };
    }
    match (to, v) {
        (Type::Number { precision: None, scale: None }, v @ Value::Number(_)) => Ok(v),
        (Type::Number { .. }, Value::Number(_)) => Err(not_yet("NUMBER with a precision or scale")),
        (Type::Varchar2 { size, .. }, Value::Text(t)) => {
            if !t.is_ascii() {
                return Err(not_yet("characters other than ASCII"));
            }
            if t.len() > *size as usize {
                return Err(value_error(Some("character string buffer too small"), at));
            }
            Ok(Value::Text(t))
        }
        (Type::Boolean, v @ Value::Boolean(_)) => Ok(v),
        (Type::Number { .. }, Value::Text(_)) | (Type::Varchar2 { .. }, Value::Number(_)) => Err(not_yet("conversions between NUMBER and VARCHAR2")),
        _ => Err(Stop::Refused("a value of the wrong type, which the compilation lets through".into())),
    }
}

impl Machine<'_> {
    fn value(&self, e: &Expr) -> Done<Value> {
        Ok(match &e.kind {
            ExprKind::Number(n) => {
                if n.ends_with(['f', 'F', 'd', 'D']) {
                    return Err(not_yet("BINARY_FLOAT and BINARY_DOUBLE"));
                }
                Value::Number(Number::parse(n).ok_or_else(|| not_yet("numeric literals of more than 40 digits or out of the range of NUMBER"))?)
            }
            ExprKind::Text(t) => Value::text(t.clone()),
            ExprKind::Boolean(b) => Value::Boolean(*b),
            ExprKind::Null => Value::Null,
            ExprKind::Name(n) => self.variable(self.find(n).ok_or_else(|| Stop::Refused("a name which is not declared".into()))?).value.clone(),
            ExprKind::Bind(b) => self.variable(self.bind(b)).value.clone(),
            ExprKind::IsNull { value, not } => Value::Boolean((self.value(value)? == Value::Null) != *not),
            ExprKind::Unary(Unary::Plus, v) => match self.value(v)? {
                v @ (Value::Number(_) | Value::Null) => v,
                _ => return Err(not_yet("conversions between NUMBER and VARCHAR2")),
            },
            ExprKind::Unary(Unary::Minus, v) => match self.value(v)? {
                Value::Number(n) => Value::Number(-n),
                Value::Null => Value::Null,
                _ => return Err(not_yet("conversions between NUMBER and VARCHAR2")),
            },
            ExprKind::Unary(Unary::Not, _) => return Err(not_yet("NOT")),
            ExprKind::Binary(op, _, _) => return Err(not_yet(&format!("the operator {op:?}"))),
            ExprKind::Call { .. } => return Err(not_yet("calls of functions")),
        })
    }

    fn place(&self, target: &Expr) -> Done<Place> {
        match &target.kind {
            ExprKind::Name(n) => self.find(n).ok_or_else(|| Stop::Refused("a name which is not declared".into())),
            ExprKind::Bind(b) => Ok(self.bind(b)),
            _ => Err(not_yet("this target of an assignment")),
        }
    }

    fn block(&mut self, b: &Block) -> Done<()> {
        self.frames.push(Frame { labels: b.labels.iter().map(|l| l.text.clone()).collect(), variables: Vec::new() });
        let done = self.declarations_and_body(b);
        self.frames.pop();
        done
    }

    fn declarations_and_body(&mut self, b: &Block) -> Done<()> {
        for d in &b.declarations {
            let Declaration::Variable { name, data_type: t, constant, not_null, value } = d;
            let data_type = data_type(t)?;
            let v = match value {
                Some(e) => fitted(self.value(e)?, &data_type, *not_null, name.at)?,
                None => Value::Null,
            };
            self.frames.last_mut().unwrap().variables.push(Variable { name: name.text.clone(), data_type, value: v, constant: *constant, not_null: *not_null });
        }
        for s in &b.body {
            self.statement(s)?;
        }
        Ok(())
    }

    fn statement(&mut self, s: &Statement) -> Done<()> {
        match &s.kind {
            StatementKind::Null => Ok(()),
            StatementKind::Block(b) => self.block(b),
            StatementKind::Assign { target, value } => {
                let p = self.place(target)?;
                let v = self.value(value)?;
                let var = self.variable(p);
                let v = fitted(v, &var.data_type, var.not_null, s.at)?;
                self.variable_mut(p).value = v;
                Ok(())
            }
        }
    }
}

/// The types of the declarations, which are checked before the compilation, so that a type
/// which this unit does not have is refused whatever else the block has.
fn check_types(b: &Block) -> Done<()> {
    for d in &b.declarations {
        let Declaration::Variable { data_type: t, .. } = d;
        data_type(t)?;
    }
    for s in &b.body {
        if let StatementKind::Block(inner) = &s.kind {
            check_types(inner)?;
        }
    }
    Ok(())
}

fn ora_06550(errors: &[Compiled]) -> Failed {
    let mut lines = Vec::new();
    for e in errors {
        lines.push(format!("ORA-06550: line {}, column {}:", e.at.line, e.at.column));
        lines.push(format!("PLS-{:05}: {}", e.pls, e.message));
        match e.then {
            Then::Nothing => {}
            Then::StatementIgnored(at) => {
                lines.push(format!("ORA-06550: line {}, column {}:", at.line, at.column));
                lines.push("PL/SQL: Statement ignored".into());
            }
            Then::Terminated => {
                lines.push("ORA-06550: line 0, column 0:".into());
                lines.push("PL/SQL: Compilation unit analysis terminated".into());
            }
        }
    }
    Failed::Database { code: 6550, message: lines.join("\n") }
}

/// Executes a block of PL/SQL, whose bind variables are `binds` in the order of their first
/// places in the text, and changes them to what it gives back. As a statement, it processes one
/// row (Pro*COBOL Programmer's Guide 10.2, SQLERRD(3) after a block).
///
/// The messages of errors are those of release 26, as Oracle AI Database 26ai Free (23.26.4)
/// gives them: the last line of each is `Help:` with the address of the page of its first error,
/// which no manual tells, and which ERROR_MESSAGE_DETAILS = OFF does not take away (it takes away
/// only the details of the values, Database Reference 26, "ERROR_MESSAGE_DETAILS"); see
/// docs/evidence.md, "The Help line of the errors of Oracle 26". Other releases have other texts
/// (ORA-06502 is "numeric or value error" before 23), so an error is refused for them until the
/// unit of exceptions gives their texts.
pub fn run(text: &str, binds: &mut [Bind], sql: &mut dyn Sql, options: &Options) -> Answered<u64> {
    match executed(text, binds, sql, options) {
        Err(Failed::Database { code, message }) if options.version == "26" => {
            Err(Failed::Database { code, message: format!("{message}\nHelp: https://docs.oracle.com/error-help/db/ora-{code:05}/") })
        }
        Err(Failed::Database { code, .. }) => Err(Failed::Refused(format!(
            "not supported yet in PL/SQL: the message of ORA-{code:05} of release {}, whose texts are not those of 26",
            options.version
        ))),
        other => other,
    }
}

fn executed(text: &str, binds: &mut [Bind], sql: &mut dyn Sql, options: &Options) -> Answered<u64> {
    let reserved = plsql_reserved(&options.version).0;
    let block = match parse(text, reserved) {
        Ok(b) => b,
        Err(Unparsed::Syntax { at, pls, message }) => return Err(ora_06550(&[Compiled { at, pls, message, then: Then::Nothing }])),
        Err(Unparsed::NotYet { what, .. }) => return Err(Failed::Refused(format!("not supported yet in PL/SQL: {what}"))),
    };
    let refused = |s: Stop| match s {
        Stop::Refused(why) => Failed::Refused(why),
        Stop::Raised(r) => Failed::Database { code: r.code, message: r.message },
    };
    check_types(&block).map_err(refused)?;
    // The bind variables, by their first places.
    let mut names: Vec<String> = Vec::new();
    for t in tokens(text).unwrap_or_default() {
        if let Kind::Bind(b) = t.kind {
            if !names.contains(&b) {
                names.push(b);
            }
        }
    }
    if names.len() != binds.len() {
        return Err(Failed::Refused(format!("the block has {} bind variables, and {} values are given for them", names.len(), binds.len())));
    }
    let mut vars = Vec::new();
    for (name, b) in names.iter().zip(binds.iter()) {
        let (data_type, value) = if b.number {
            let value = match &b.value {
                None => Value::Null,
                Some(t) => Value::Number(Number::parse(t.trim()).ok_or_else(|| Failed::Refused(format!("the value {t} of the bind variable :{name} is no NUMBER")))?),
            };
            (Type::Number { precision: None, scale: None }, value)
        } else {
            // A text bind variable is a VARCHAR2 of 32767 bytes, as Pro*COBOL binds it.
            (Type::Varchar2 { size: 32767, chars: false }, b.value.clone().map_or(Value::Null, Value::text))
        };
        vars.push(Variable { name: format!(":{name}"), data_type, value, constant: false, not_null: false });
    }
    let bind_names = names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect();
    let mut m = Machine { frames: Vec::new(), binds: vars, bind_names, sql };
    let mut c = Checker { m: &mut m, errors: Vec::new(), terminated: false };
    c.block(&block);
    if !c.errors.is_empty() {
        return Err(ora_06550(&c.errors));
    }
    match m.block(&block) {
        Ok(()) => {}
        Err(Stop::Refused(why)) => return Err(Failed::Refused(why)),
        Err(Stop::Raised(r)) => {
            return Err(Failed::Database { code: r.code, message: format!("{}\nORA-06512: at line {}", r.message, r.at.line) });
        }
    }
    for (b, v) in binds.iter_mut().zip(&m.binds) {
        b.value = match &v.value {
            Value::Null => None,
            Value::Number(n) => Some(n.client_text()),
            Value::Text(t) => Some(t.clone()),
            Value::Boolean(_) => return Err(Failed::Refused("a BOOLEAN in a bind variable".into())),
        };
    }
    Ok(1)
}
