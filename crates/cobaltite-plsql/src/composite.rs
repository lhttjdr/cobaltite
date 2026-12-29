//! Records and collections in blocks (LR 23, ch. 6, "PL/SQL Collections and Records"; ch. 14,
//! "Record Variable Declaration", "Collection Variable Declaration", "Collection Method
//! Invocation", "Qualified Expression", "%TYPE Attribute"): the definitions of their types, the
//! names of their parts (`r.f`, `a(i)`, `a(i).f(j)`), their methods, constructors and qualified
//! expressions, when the block is compiled and when it runs. The collections themselves are in
//! [`super::collections`]. What no page tells was measured on Oracle AI Database 26ai Free
//! 23.26.4 (2026-12-20); the cases are in tests/cases/records.toml and collections.toml.

use std::rc::Rc;

use super::collections::{self, Key};
use super::*;
use crate::value::{CollectionKind, CollectionType, Field, RecordType};
use crate::Column;

/// What follows the first names of a designator.
#[derive(Clone, Copy)]
enum Op<'e> {
    Dot(&'e Name),
    Paren(&'e [Expr]),
}

/// A step from a variable to a part of it.
#[derive(Clone)]
pub(super) enum Step<'e> {
    Field(usize),
    Element(Rc<CollectionType>, &'e Expr),
}

/// A variable, or a part of it, with what the part is.
#[derive(Clone)]
pub(super) struct Path<'e> {
    place: Place,
    steps: Vec<Step<'e>>,
    ty: Type,
    not_null: bool,
    constant: bool,
    /// The name of the variable, for PLS-00487.
    head: String,
}

/// What a name with dots and parentheses is, when it is of a record or a collection.
pub(super) enum Designated<'e> {
    Path(Path<'e>),
    /// A collection method: of which collection, its name, and its arguments.
    Method { path: Path<'e>, collection: Rc<CollectionType>, name: &'e Name, arguments: &'e [Expr] },
    /// A constructor or a qualified expression: `T(...)` of a RECORD or collection type.
    Constructor { ty: Type, name: &'e Name, arguments: &'e [Expr] },
    /// An error of the compilation, where Oracle tells it.
    Wrong { at: Pos, pls: u32, message: String },
    /// What is not done yet.
    Refused(String),
}

/// The collection methods (LR 23, Table 6-2): the functions without and with an index, and the
/// procedures with at most this many arguments.
const FUNCTIONS: &[&str] = &["COUNT", "FIRST", "LAST", "LIMIT"];
const INDEXED: &[&str] = &["EXISTS", "PRIOR", "NEXT"];
const PROCEDURES: &[(&str, usize)] = &[("DELETE", 2), ("TRIM", 1), ("EXTEND", 2)];

fn is_method(name: &str) -> bool {
    FUNCTIONS.contains(&name) || INDEXED.contains(&name) || PROCEDURES.iter().any(|(p, _)| *p == name)
}

fn wrong_arguments(name: &str) -> String {
    format!("wrong number or types of arguments in call to '{name}'")
}

/// What the first names of a designator are: names of the block, or a host variable.
enum Head<'e> {
    Names(&'e [Name]),
    Bind(&'e str),
}

fn flatten<'e>(e: &'e Expr, ops: &mut Vec<Op<'e>>) -> Option<Head<'e>> {
    match &e.kind {
        ExprKind::Name(n) => Some(Head::Names(n)),
        // An element of a host table, `:T(i)` (Pro*COBOL Programmer's Guide 10.2, 6-10 to 6-13).
        ExprKind::Bind(b) => Some(Head::Bind(b)),
        ExprKind::Call { name, arguments } => {
            ops.push(Op::Paren(arguments));
            Some(Head::Names(name))
        }
        ExprKind::Component { base, name } => {
            let n = flatten(base, ops)?;
            ops.push(Op::Dot(name));
            Some(n)
        }
        ExprKind::Element { base, arguments } => {
            let n = flatten(base, ops)?;
            ops.push(Op::Paren(arguments));
            Some(n)
        }
        _ => None,
    }
}

impl Machine<'_> {
    /// A type declared by a TYPE definition of this block or of one which encloses it.
    pub(super) fn type_named(&self, name: &str) -> Option<Type> {
        self.frames.iter().rev().find_map(|f| f.types.iter().rev().find(|(n, _)| n == name).map(|(_, t)| t.clone()))
    }

    /// What an expression designates, if it is of a record or a collection, or a type: `None` for
    /// a variable without dots or parentheses, and for anything else, which the others see to.
    pub(super) fn designate<'e>(&self, e: &'e Expr) -> Option<Designated<'e>> {
        let mut ops = Vec::new();
        match flatten(e, &mut ops)? {
            Head::Names(names) => self.designate_parts(names, ops),
            // A host variable alone is no record or collection; an element of a host table is.
            Head::Bind(b) => {
                if ops.is_empty() {
                    return None;
                }
                self.designate_place(self.bind(b), &[], ops)
            }
        }
    }

    /// The same of a statement which calls a procedure: its names and its arguments.
    pub(super) fn designate_call<'e>(&self, names: &'e [Name], arguments: &'e [Expr]) -> Option<Designated<'e>> {
        let ops = if arguments.is_empty() { Vec::new() } else { vec![Op::Paren(arguments)] };
        self.designate_parts(names, ops)
    }

    fn designate_parts<'e>(&self, names: &'e [Name], ops: Vec<Op<'e>>) -> Option<Designated<'e>> {
        let labeled = names.len() >= 2 && self.frames.iter().any(|f| f.labels.contains(&names[0].text));
        let (place, rest) = match (labeled.then(|| self.find(&names[..2])).flatten(), self.find(&names[..1])) {
            (Some(p), _) => (p, &names[2..]),
            (None, Some(p)) => (p, &names[1..]),
            (None, None) => {
                let ty = self.type_named(&names[0].text).filter(|t| matches!(t, Type::Record(_) | Type::Collection(_)))?;
                // T(...) is a constructor or a qualified expression; T alone, or T.x, is no value
                // (measured: PLS-00330 at T).
                return Some(match (names.len(), ops.as_slice()) {
                    (1, [Op::Paren(arguments)]) => Designated::Constructor { ty, name: &names[0], arguments },
                    _ => Designated::Wrong { at: names[0].at, pls: 330, message: "invalid use of type name or subtype name".into() },
                });
            }
        };
        self.designate_place(place, rest, ops)
    }

    fn designate_place<'e>(&self, place: Place, rest: &'e [Name], ops: Vec<Op<'e>>) -> Option<Designated<'e>> {
        let mut all: Vec<Op> = rest.iter().map(Op::Dot).collect();
        all.extend(ops);
        if all.is_empty() {
            return None;
        }
        let v = self.variable(place);
        // A call of a variable which is no collection is the others' (PLS-00222).
        if matches!(all[0], Op::Paren(_)) && !matches!(v.data_type, Type::Collection(_)) {
            return None;
        }
        let mut path = Path { place, steps: Vec::new(), ty: v.data_type.clone(), not_null: v.not_null, constant: v.constant, head: v.name.clone() };
        let mut i = 0;
        while i < all.len() {
            match (path.ty.clone(), all[i]) {
                (Type::Record(r), Op::Dot(n)) => match r.fields.iter().position(|f| f.name == n.text) {
                    Some(k) => {
                        path.steps.push(Step::Field(k));
                        path.not_null = r.fields[k].not_null;
                        path.ty = r.fields[k].data_type.clone();
                    }
                    None => return Some(Designated::Wrong { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text) }),
                },
                (Type::Collection(c), Op::Paren(arguments)) => {
                    if arguments.len() != 1 || matches!(arguments[0].kind, ExprKind::Association { .. }) {
                        return Some(Designated::Refused("an element of a collection with other than one index".into()));
                    }
                    path.steps.push(Step::Element(c.clone(), &arguments[0]));
                    path.not_null = c.not_null;
                    path.ty = c.element.clone();
                }
                (Type::Collection(c), Op::Dot(n)) if is_method(&n.text) => {
                    let (arguments, used): (&[Expr], usize) = match all.get(i + 1) {
                        Some(Op::Paren(a)) => (a, 2),
                        _ => (&[], 1),
                    };
                    if i + used != all.len() {
                        return Some(Designated::Refused(format!("what follows the collection method {}", n.text)));
                    }
                    return Some(Designated::Method { path, collection: c, name: n, arguments });
                }
                (Type::Collection(_), Op::Dot(n)) => {
                    return Some(Designated::Wrong { at: n.at, pls: 302, message: format!("component '{}' must be declared", n.text) });
                }
                // A dot after a variable which is no record (measured: PLS-00487 at the name
                // after the dot, of the variable).
                (Type::Record(_), Op::Paren(_)) => return Some(Designated::Refused("parentheses after a record".into())),
                (_, Op::Dot(n)) => return Some(Designated::Wrong { at: n.at, pls: 487, message: format!("Invalid reference to variable '{}'", path.head) }),
                (_, Op::Paren(_)) => return Some(Designated::Refused("parentheses after an element which is no collection".into())),
            }
            i += 1;
        }
        Some(Designated::Path(path))
    }

    /// The type of a declaration, with NOT NULL of what %TYPE refers to: a type of a TYPE
    /// definition, %TYPE of a variable or of a part of one (LR 23, ch. 14, "%TYPE Attribute":
    /// its type and its NOT NULL, measured, and not its value), or a predefined one. %ROWTYPE
    /// (LR 23, ch. 14, "%ROWTYPE Attribute") is a record of the columns of a table or view, or
    /// of the query of a cursor or cursor variable; without a database the description of the
    /// input tells the columns of a query for which it has an answer with columns.
    pub(super) fn declared_type(&self, t: &DataType) -> Result<(Type, bool), Stop> {
        if let Some(a) = &t.attribute {
            if a.text == "ROWTYPE" {
                return self.row_type(&t.name);
            }
            let e = Expr { kind: ExprKind::Name(t.name.clone()), at: t.at, parentheses: Vec::new() };
            return match self.designate(&e) {
                Some(Designated::Path(p)) => Ok((p.ty, p.not_null)),
                // Measured: PLS-00487 of x.a%TYPE where x is, not at a as in an expression.
                Some(Designated::Wrong { at, pls, message }) => {
                    let at = if pls == 487 { t.at } else { at };
                    Err(Stop::Compiled(Compiled { at, pls, message, then: Then::Terminated }))
                }
                None => match self.find(&t.name) {
                    Some(p) => Ok((self.variable(p).data_type.clone(), self.variable(p).not_null)),
                    None => Err(not_yet("%TYPE of what is not a variable of the block")),
                },
                Some(_) => Err(not_yet("%TYPE of this")),
            };
        }
        if let [one] = t.name.as_slice() {
            if let Some(ty) = self.type_named(&one.text) {
                return Ok((ty, false));
            }
        }
        if let Some(ty) = super::packages::builtin_type(&t.name) {
            return Ok((ty, false));
        }
        data_type(t).map(|ty| (ty, false))
    }

    /// The type of a %ROWTYPE attribute: a record of the columns of an explicit cursor, of a
    /// cursor variable, or of a table or view (LR 23, ch. 14, "%ROWTYPE Attribute"; ch. 5,
    /// "Using %ROWTYPE"). A cursor variable of a weak REF CURSOR has no row type (measured:
    /// PLS-00320 at its name, and the compilation ends); an unknown table is PLS-00201 at its
    /// name, as Oracle Database Free 23.26.4 gives it.
    fn row_type(&self, name: &[Name]) -> Result<(Type, bool), Stop> {
        if let [one] = name {
            match self.find_cursor(name) {
                Some(CursorPlace::Explicit { frame, at: c_at }) => {
                    let decl_at = self.frames[frame].cursors[c_at].at;
                    let columns = self.cursor_columns(decl_at)?;
                    return Ok((record_of_columns(&one.text, &columns)?, false));
                }
                Some(CursorPlace::Variable(p)) => match &self.variable(p).data_type {
                    Type::RefCursor { row: Some(rec), .. } => return Ok((Type::Record(rec.clone()), false)),
                    Type::RefCursor { row: None, .. } => {
                        return Err(Stop::Compiled(Compiled {
                            at: one.at,
                            pls: 320,
                            message: "the declaration of the type of this expression is incomplete or malformed".into(),
                            then: Then::Terminated,
                        }));
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        let table = name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join(".");
        let query = format!("SELECT * FROM {table}");
        match self.sql.borrow_mut().describe(&query) {
            Ok(columns) if !columns.is_empty() => Ok((record_of_columns(&table, &columns)?, false)),
            Ok(_) => Err(not_yet(&format!("%ROWTYPE of {table}, whose query has no columns"))),
            Err(Failed::Database { code: 942, .. }) => Err(Stop::Compiled(Compiled {
                at: name[0].at,
                pls: 201,
                message: format!("identifier '{}' must be declared", name[0].text),
                then: Then::Terminated,
            })),
            Err(Failed::Database { code, message }) => Err(Stop::Refused(format!("not supported yet in PL/SQL: %ROWTYPE of {table}: ORA-{code:05}: {message}"))),
            Err(Failed::Refused(why)) => Err(Stop::Refused(format!("%ROWTYPE of {table} without a database: {why}"))),
        }
    }

    /// The columns of an explicit cursor: described at compile time for its cursor FOR loop, or
    /// described here at the first %ROWTYPE which needs them.
    fn cursor_columns(&self, decl_at: Pos) -> Result<Vec<Column>, Stop> {
        let scope = self.sql_scope;
        if let Some(columns) = self.described.get(&(scope, decl_at)) {
            return Ok(columns.clone());
        }
        let r = self
            .resolved
            .get(&(scope, decl_at))
            .ok_or_else(|| not_yet("the query of a cursor whose columns %ROWTYPE needs, which was not resolved"))?;
        match self.sql.borrow_mut().describe(&r.text) {
            Ok(columns) if !columns.is_empty() => Ok(columns),
            Ok(_) => Err(not_yet("the columns of a cursor whose query has no columns")),
            Err(Failed::Refused(why)) => Err(Stop::Refused(why)),
            Err(Failed::Database { code, message }) => Err(Stop::Refused(format!("the columns of a cursor: ORA-{code:05}: {message}"))),
        }
    }

    /// The type of a TYPE definition: a new one, unlike any other (LR 23, ch. 6, "Data Type
    /// Compatibility", "Assigning One Record Variable to Another").
    pub(super) fn defined(&mut self, name: &Name, d: &TypeDefinition) -> Result<Type, Stop> {
        self.next_type += 1;
        let id = self.next_type;
        let compiled = |at: Pos, pls: u32, message: &str, then: Then| Stop::Compiled(Compiled { at, pls, message: message.into(), then });
        Ok(match d {
            TypeDefinition::Record(fields) => {
                let mut out: Vec<Field> = Vec::new();
                for (i, f) in fields.iter().enumerate() {
                    // Measured: PLS-00410 where the first of the two is, and the compilation ends.
                    if let Some(later) = fields[i + 1..].iter().find(|g| g.name.text == f.name.text) {
                        let _ = later;
                        return Err(compiled(f.name.at, 410, "duplicate fields in RECORD,TABLE or argument list are not permitted", Then::Terminated));
                    }
                    let (data_type, inherited) = self.declared_type(&f.data_type)?;
                    out.push(Field { name: f.name.text.clone(), data_type, not_null: f.not_null || inherited, value: f.value.clone() });
                }
                Type::Record(Rc::new(RecordType { id, name: name.text.clone(), fields: out }))
            }
            TypeDefinition::Table { element, not_null, index, at } => {
                let kind = match index {
                    None => CollectionKind::NestedTable,
                    Some(i) => CollectionKind::Associative { by_text: index_type(i)? },
                };
                let (element, _) = self.declared_type(element)?;
                Type::Collection(Rc::new(CollectionType { id, name: name.text.clone(), kind, element, not_null: *not_null, defined: *at }))
            }
            TypeDefinition::Varray { limit, element, not_null, at } => {
                // From 1 to 2147483647 (LR 23, ch. 14, "Collection Variable Declaration";
                // measured: VARRAY(0) is PLS-00537 at VARRAY, and the compilation ends).
                let limit = match limit.text.parse::<u32>() {
                    Ok(n) if (1..=i32::MAX as u32).contains(&n) => n,
                    Ok(0) => return Err(compiled(*at, 537, "A VARRAY must have a positive limit", Then::Terminated)),
                    _ => return Err(not_yet("this limit of a VARRAY")),
                };
                let (element, _) = self.declared_type(element)?;
                Type::Collection(Rc::new(CollectionType { id, name: name.text.clone(), kind: CollectionKind::Varray { limit }, element, not_null: *not_null, defined: *at }))
            }
            TypeDefinition::RefCursor { return_type, at } => match return_type {
                None => Type::RefCursor { id, row: None },
                Some(rt) => {
                    let (ty, _) = match self.declared_type(rt) {
                        Ok(x) => x,
                        Err(Stop::Refused(why)) => {
                            let name = rt.name.last().map(|n| n.text.as_str()).unwrap_or("");
                            if why.ends_with(&format!("the data type {name}")) {
                                return Err(compiled(rt.at, 201, &format!("identifier '{name}' must be declared"), Then::Terminated));
                            }
                            return Err(Stop::Refused(why));
                        }
                        Err(e) => return Err(e),
                    };
                    match ty {
                        Type::Record(rec) => Type::RefCursor { id, row: Some(rec) },
                        _ => {
                            let name = rt.name.last().map(|n| n.text.as_str()).unwrap_or("");
                            return Err(compiled(*at, 362, &format!("invalid cursor return type; '{name}' must be a record type"), Then::Terminated));
                        }
                    }
                }
            },
        })
    }

    /// The value of a variable of a type which it has when it is declared without one: NULL; a
    /// record of the initial values of its fields, or NULL (LR 23, ch. 6, "Initial Values of
    /// Record Variables"); an empty associative array, or a null varray or nested table.
    pub(super) fn initial(&mut self, t: &Type) -> Done<Value> {
        Ok(match t {
            Type::Record(r) => {
                let mut fields = Vec::new();
                for f in &r.fields {
                    fields.push(match &f.value {
                        Some(e) => fitted(self.value_into(e, &f.data_type)?, &f.data_type, f.not_null, e.at)?,
                        None => self.initial(&f.data_type)?,
                    });
                }
                Value::Record(fields)
            }
            Type::Collection(c) => collections::initial(c),
            _ => Value::Null,
        })
    }

    /// The value of what an expression designates, if it is a part of a record or a collection,
    /// a collection method, or a constructor.
    pub(super) fn composite_value(&mut self, e: &Expr) -> Option<Done<Value>> {
        if let ExprKind::Association { .. } = e.kind {
            return Some(Err(not_yet("=> outside of a qualified expression")));
        }
        Some(match self.designate(e)? {
            Designated::Path(p) => self.path_value(&p).cloned().and_then(|v| self.known(v, &p.head)),
            Designated::Method { path, collection, name, arguments } => self.method_value(&path, &collection, name, arguments, e.at),
            Designated::Constructor { ty, arguments, .. } => self.constructed(&ty, arguments, e.at),
            Designated::Wrong { message, .. } => Err(Stop::Refused(format!("{message}, which the compilation tells"))),
            Designated::Refused(why) => Err(not_yet(&why)),
        })
    }

    /// The keys of the elements on a path, evaluated.
    fn keys(&mut self, p: &Path) -> Done<Vec<Option<Key>>> {
        let mut out = Vec::new();
        for s in &p.steps {
            out.push(match s {
                Step::Field(_) => None,
                Step::Element(c, e) => Some(collections::key(c, &self.value(e)?, e.at)?),
            });
        }
        Ok(out)
    }

    fn path_value(&mut self, p: &Path) -> Done<&Value> {
        let keys = self.keys(p)?;
        if self.crosses_undefined(p, &keys, true) {
            self.look(p.place)?;
        }
        let mut v = &self.variable(p.place).value;
        for (s, k) in p.steps.iter().zip(&keys) {
            v = match (s, k, v) {
                (Step::Field(i), _, Value::Record(fields)) => &fields[*i],
                (Step::Element(c, e), Some(k), v) => collections::element(c, v, k, e.at)?,
                _ => return Err(Stop::Refused("a part of a value which does not have it".into())),
            };
        }
        Ok(v)
    }

    /// Whether it designates a part of a bind variable: an element of a host table.
    pub(super) fn is_of_bind(&self, e: &Expr) -> bool {
        matches!(self.designate(e), Some(Designated::Path(Path { place: Place::Bind(_), .. })))
    }

    /// Whether a part on the way of a path is undefined ([`Value::Undefined`]), or with `last` what it designates. Not whether
    /// a part of that is.
    fn crosses_undefined(&self, p: &Path, keys: &[Option<Key>], last: bool) -> bool {
        if !self.session.undefined_left {
            return false;
        }
        let mut v = &self.variable(p.place).value;
        for (s, k) in p.steps.iter().zip(keys) {
            v = match (s, k, v) {
                (_, _, Value::Undefined(_)) => return true,
                (Step::Field(i), _, Value::Record(fields)) => &fields[*i],
                (Step::Element(c, e), Some(k), v) => match collections::element(c, v, k, e.at) {
                    Ok(v) => v,
                    Err(_) => return false,
                },
                _ => return false,
            };
        }
        last && matches!(v, Value::Undefined(_))
    }

    /// Makes the variables of INTO undefined, after a statement which leaves them so (LR 23, 7-2). An element whose index
    /// calls a function is not looked for again, as the function would run twice: its whole variable is undefined then.
    pub(super) fn undefine(&mut self, targets: &[Expr]) {
        self.session.undefined_left = true;
        for t in targets {
            let path = match self.designate(t) {
                Some(Designated::Path(p)) => p,
                Some(_) => continue,
                None => {
                    if let Ok(p) = self.place(t) {
                        self.variable_mut(p).value.undefine();
                    }
                    continue;
                }
            };
            let plain = path.steps.iter().all(|s| match s {
                Step::Field(_) => true,
                Step::Element(_, e) => self.calls_nothing(e),
            });
            let keys = if plain { self.keys(&path).ok() } else { None };
            let Some(keys) = keys else {
                self.variable_mut(path.place).value.undefine();
                continue;
            };
            if self.crosses_undefined(&path, &keys, true) {
                continue;
            }
            let mut v = &mut self.variable_mut(path.place).value;
            let mut there = true;
            for (s, k) in path.steps.iter().zip(&keys) {
                v = match (s, k, v) {
                    (Step::Field(i), _, Value::Record(fields)) => &mut fields[*i],
                    (Step::Element(c, e), Some(k), v) if collections::element(c, &*v, k, e.at).is_ok() => match collections::element_mut(c, v, k, Value::Null, e.at) {
                        Ok(v) => v,
                        Err(_) => unreachable!("the element is there"),
                    },
                    // An element which the statement did not make: there is no value to be undefined.
                    (_, _, v) => {
                        there = false;
                        v
                    }
                };
                if !there {
                    break;
                }
            }
            if there {
                v.undefine();
            }
        }
    }

    fn calls_nothing(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Number(_) | ExprKind::Text(_) | ExprKind::Bind(_) => true,
            ExprKind::Name(n) => self.find(n).is_some(),
            ExprKind::Unary(_, v) => self.calls_nothing(v),
            ExprKind::Binary { left, right, .. } => self.calls_nothing(left) && self.calls_nothing(right),
            _ => false,
        }
    }

    /// Before a variable is read: where a part of it is undefined, the block ends (UPL002), or takes what was left
    /// (`Options::undefined_into`).
    pub(super) fn look(&mut self, p: Place) -> Done<()> {
        if !self.session.undefined_left || !self.variable(p).value.has_undefined() {
            return Ok(());
        }
        let name = self.variable(p).name.clone();
        self.taken_as_left(&name)?;
        self.variable_mut(p).value.define();
        Ok(())
    }

    /// The same for a value which was read of the variable `name`.
    pub(super) fn known(&mut self, mut v: Value, name: &str) -> Done<Value> {
        if self.session.undefined_left && v.has_undefined() {
            self.taken_as_left(name)?;
            v.define();
        }
        Ok(v)
    }

    fn taken_as_left(&mut self, name: &str) -> Done<()> {
        if let Some(why) = &self.options.undefined_into {
            return Err(Stop::Refused(format!("not supported: the block reads {name}, but {why}")));
        }
        self.session.undefined_taken = true;
        Ok(())
    }

    /// Changes what a path designates, by `change`, after the value to assign was evaluated: an
    /// element which an associative array does not have yet is made with the initial value of its
    /// type (measured: a(1).f := 5 of a record with a field g := 7 gives a(1).g = 7).
    /// `replaces`: what was there before does not count.
    fn change_path(&mut self, p: &Path, replaces: bool, change: impl FnOnce(&mut Value) -> Done<()>) -> Done<()> {
        let keys = self.keys(p)?;
        if self.crosses_undefined(p, &keys, !replaces) {
            self.look(p.place)?;
        }
        let mut fills = Vec::new();
        for s in &p.steps {
            fills.push(match s {
                Step::Element(c, _) if matches!(c.kind, CollectionKind::Associative { .. }) => self.initial(&c.element)?,
                _ => Value::Null,
            });
        }
        let mut v = &mut self.variable_mut(p.place).value;
        for ((s, k), fill) in p.steps.iter().zip(&keys).zip(fills) {
            v = match (s, k, v) {
                (Step::Field(i), _, Value::Record(fields)) => &mut fields[*i],
                (Step::Element(c, e), Some(k), v) => collections::element_mut(c, v, k, fill, e.at)?,
                _ => return Err(Stop::Refused("a part of a value which does not have it".into())),
            };
        }
        change(v)
    }

    /// An assignment to a part of a record or a collection: the value first, then the indexes
    /// (measured: a(5) := 1/0 of a nested table of one element is ORA-01476).
    pub(super) fn assign_composite(&mut self, target: &Expr, value: &Expr, at: Pos) -> Option<Done<()>> {
        let Designated::Path(p) = self.designate(target)? else { return Some(Err(Stop::Refused("this target of an assignment".into()))) };
        let from = type_of(self, value);
        // An element is rounded, as a variable is; a field of what is not the subprogram's own is not.
        let element = matches!(p.steps.last(), Some(Step::Element(..)));
        let straight = if element { None } else { self.straight_target(p.place, &p.ty) };
        Some(self.value_for(value, &p.ty, straight).and_then(|v| fitted_from(v, from.as_ref(), &p.ty, p.not_null, at)).and_then(|v| self.change_path(&p, true, |place| {
            *place = v;
            Ok(())
        })))
    }

    /// An assignment of a value which is no expression of the block to a part of a record or a
    /// collection, as a column of a SELECT INTO; `None` if the target is no such part.
    pub(super) fn assign_path_value(&mut self, target: &Expr, v: Value, at: Pos) -> Option<Done<()>> {
        let Designated::Path(p) = self.designate(target)? else { return Some(Err(Stop::Refused("this target of an assignment".into()))) };
        Some(fitted(v, &p.ty, p.not_null, at).and_then(|v| self.change_path(&p, true, |place| {
            *place = v;
            Ok(())
        })))
    }

    /// A collection method of a statement: a procedure, DELETE, TRIM or EXTEND.
    pub(super) fn method_statement(&mut self, d: Designated, at: Pos) -> Done<()> {
        let Designated::Method { path, collection, name, arguments } = d else { return Err(Stop::Refused("a statement which is no call of a collection method".into())) };
        let mut values = Vec::new();
        for a in arguments {
            values.push(self.value(a)?);
        }
        self.change_path(&path, false, |v| collections::procedure(&collection, v, &name.text, &values, at))
    }

    fn method_value(&mut self, path: &Path, c: &CollectionType, name: &Name, arguments: &[Expr], at: Pos) -> Done<Value> {
        let argument = match arguments.first() {
            Some(a) => Some(self.value(a)?),
            None => None,
        };
        let v = self.path_value(path)?;
        collections::function(c, v, &name.text, argument.as_ref(), at)
    }

    fn constructed_value(&mut self, a: &Expr, to: &Type) -> Done<Value> {
        self.value_for(argument_value(a), to, (*to == Type::NUMBER).then_some(Unrounded::Always))
    }

    /// The value of OTHERS for one of the fields or elements which it fills. A CAST of a text to INTEGER is refused there: of two fields of a record the first
    /// got 12.5 and the second 13 (measured on Oracle Database Free 23.26.4).
    fn value_of_others(&mut self, a: &Expr, to: &Type) -> Done<Value> {
        self.value_for(argument_value(a), to, (*to == Type::NUMBER).then_some(Unrounded::Sometimes))
    }

    /// A constructor of a varray or nested table, or a qualified expression of a record or a
    /// collection (LR 23, ch. 6, "Collection Constructors", "Qualified Expressions Overview").
    fn constructed(&mut self, ty: &Type, arguments: &[Expr], at: Pos) -> Done<Value> {
        let choice_of = |a: &Expr| -> Option<Option<Expr>> {
            match &a.kind {
                ExprKind::Association { choice, .. } => Some(choice.as_deref().cloned()),
                _ => None,
            }
        };
        match ty {
            // Positional values in the order of the fields, then fields by name, then OTHERS; a
            // field which none gives has its initial value (measured: r(b => 1) of a := 4 is
            // 4 and 1, r() the initial values).
            Type::Record(r) => {
                let mut fields: Vec<Option<Value>> = vec![None; r.fields.len()];
                let mut others = None;
                for (i, a) in arguments.iter().enumerate() {
                    match choice_of(a) {
                        None if i >= fields.len() => return Err(Stop::Refused("more values than fields, which the compilation refuses".into())),
                        None => fields[i] = Some(fitted(self.constructed_value(a, &r.fields[i].data_type)?, &r.fields[i].data_type, r.fields[i].not_null, at)?),
                        Some(Some(Expr { kind: ExprKind::Name(n), .. })) => {
                            let k = r.fields.iter().position(|f| f.name == n[0].text).ok_or_else(|| Stop::Refused("a field which the record does not have".into()))?;
                            fields[k] = Some(fitted(self.constructed_value(a, &r.fields[k].data_type)?, &r.fields[k].data_type, r.fields[k].not_null, at)?);
                        }
                        Some(None) => others = Some(a),
                        Some(Some(_)) => return Err(not_yet("this choice of a qualified expression of a record")),
                    }
                }
                let mut out = Vec::new();
                for (f, v) in r.fields.iter().zip(fields) {
                    out.push(match (v, others) {
                        (Some(v), _) => v,
                        // OTHERS is converted for each field (measured: r(OTHERS => 'x') of a
                        // NUMBER field is ORA-06502 "character to number conversion error").
                        (None, Some(o)) => fitted(self.value_of_others(o, &f.data_type)?, &f.data_type, f.not_null, at)?,
                        (None, None) => match &f.value {
                            Some(e) => fitted(self.value_into(e, &f.data_type)?, &f.data_type, f.not_null, e.at)?,
                            None => self.initial(&f.data_type)?,
                        },
                    });
                }
                Ok(Value::Record(out))
            }
            Type::Collection(c) => {
                let element = |v: Value| fitted(v, &c.element, c.not_null, at);
                match c.kind {
                    // Index => value (LR 23, Example 6-3, Example 6-11).
                    CollectionKind::Associative { .. } => {
                        let mut v = Value::Collection(collections::empty(c));
                        for a in arguments {
                            let Some(Some(i)) = choice_of(a) else { return Err(not_yet("a qualified expression of an associative array with other than index => value")) };
                            let k = collections::key(c, &self.value(&i)?, at)?;
                            let x = element(self.constructed_value(a, &c.element)?)?;
                            *collections::element_mut(c, &mut v, &k, Value::Null, at)? = x;
                        }
                        Ok(v)
                    }
                    // Positional values, then index => value and OTHERS, which fills the
                    // varray to its limit (measured: v(1, 3 => 2, OTHERS => 3) of VARRAY(4) is
                    // 1, 3, 2, 3).
                    _ => {
                        let mut values: Vec<Option<Value>> = Vec::new();
                        let mut others = None;
                        for a in arguments {
                            match choice_of(a) {
                                None => values.push(Some(element(self.constructed_value(a, &c.element)?)?)),
                                Some(None) => others = Some(a),
                                Some(Some(i)) => {
                                    let k = collections::key(c, &self.value(&i)?, at)?;
                                    let Key::Integer(k) = k else { return Err(not_yet("this index")) };
                                    if k < 1 {
                                        return Err(not_yet("an index below 1 in a qualified expression"));
                                    }
                                    let k = k as usize;
                                    if values.len() < k {
                                        values.resize(k, None);
                                    }
                                    values[k - 1] = Some(element(self.constructed_value(a, &c.element)?)?);
                                }
                            }
                        }
                        if let Some(o) = others {
                            let CollectionKind::Varray { limit } = c.kind else { return Err(not_yet("OTHERS in a qualified expression of a nested table")) };
                            if values.len() < limit as usize {
                                values.resize(limit as usize, None);
                            }
                            for v in values.iter_mut().filter(|v| v.is_none()) {
                                *v = Some(element(self.value_of_others(o, &c.element)?)?);
                            }
                        }
                        let values = values.into_iter().collect::<Option<Vec<Value>>>().ok_or_else(|| not_yet("a qualified expression which leaves out elements"))?;
                        collections::constructed(c, values, at)
                    }
                }
            }
            _ => Err(not_yet("a qualified expression of this type")),
        }
    }
}

/// The record type of a %ROWTYPE from the columns of a table or of a cursor, or of a cursor FOR
/// loop: their names and types. Its identity is that of the kinds of the fields in order
/// (measured: two %ROWTYPE records are compatible when their fields have the same types in the
/// same order, whatever their names, lengths or table: Oracle Database Free 23.26.4 allows
/// assigning a %ROWTYPE of one table to one of another with the same field types).
pub(super) fn record_of_columns(label: &str, columns: &[Column]) -> Result<Type, Stop> {
    let mut fields = Vec::with_capacity(columns.len());
    let mut shape = String::new();
    for c in columns {
        let ty = row_column_type(c)?;
        shape.push_str(&ty.shape_tag());
        shape.push(';');
        fields.push(Field { name: c.name.clone(), data_type: ty, not_null: false, value: None });
    }
    Ok(Type::Record(Rc::new(RecordType { id: structural_id(&shape), name: format!("{label}%ROWTYPE"), fields })))
}

/// The type of a field of a %ROWTYPE from the type code of DBMS_SQL (1 VARCHAR2, 2 NUMBER, 12
/// DATE, 96 CHAR, NVARCHAR2 and NCHAR of the national character set, 180 TIMESTAMP, 23 RAW,
/// 11 ROWID, 252 BOOLEAN, 182 INTERVAL YEAR TO MONTH, 183 INTERVAL DAY TO SECOND; measured on
/// Oracle Free 23.26.4): the other codes are refused. A TIMESTAMP field has the fractional
/// precision of the column in `precision` (the type gives no fraction when it is not given).
fn row_column_type(c: &Column) -> Result<Type, Stop> {
    let text_size = |s: i64, other: u32| -> u32 {
        if s <= 0 {
            other
        } else {
            s.min(32767) as u32
        }
    };
    let digits = |p: Option<i64>, other: u32| p.map_or(other, |p| p.clamp(0, 9) as u32);
    match c.code {
        1 if c.national => Ok(Type::Nvarchar2 { size: text_size(c.size, 32767) }),
        96 if c.national => Ok(Type::Nchar { size: text_size(c.size, 1) }),
        1 => Ok(Type::Varchar2 { size: text_size(c.size, 32767), chars: false }),
        96 => Ok(Type::Char { size: text_size(c.size, 1), chars: false }),
        182 => Ok(Type::YearMonth { precision: digits(c.precision, 2) }),
        183 => Ok(Type::DaySecond { day: digits(c.precision, 2), fraction: digits(c.scale, 6) }),
        2 => {
            let precision = c.precision.filter(|p| *p > 0).map(|p| p.min(u32::MAX as i64) as u32);
            let scale = if precision.is_some() { c.scale.map(|s| s as i32) } else { None };
            Ok(Type::Number { precision, scale, whole: None })
        }
        12 => Ok(Type::Date),
        180 => Ok(Type::Timestamp { precision: c.precision.filter(|p| (0..=9).contains(p)).unwrap_or(6) as u32 }),
        23 => Ok(Type::Raw { size: text_size(c.size, 1) }),
        11 => Ok(Type::Rowid),
        252 => Ok(Type::Boolean),
        // DBMS_SQL.DESCRIBE_COLUMNS gives BINARY_FLOAT 100 and BINARY_DOUBLE 101 (measured on
        // Oracle Database Free 23.26.4: SELECT bf, bd, bf+1f, bd+1 from a table of both).
        100 => Ok(Type::BinaryFloat { not_null: false }),
        101 => Ok(Type::BinaryDouble { not_null: false }),
        other => Err(not_yet(&format!("a column of the type {other} of DBMS_SQL in %ROWTYPE"))),
    }
}

/// An identity of a record type which comes of a %ROWTYPE or a cursor FOR loop: a hash of the
/// kinds of its fields, in the high half of the numbers of types, where the types of TYPE
/// definitions are not.
pub(super) fn structural_id(shape: &str) -> u32 {
    0x8000_0000 | (crate::value::shape_hash(shape) as u32 & 0x7fff_ffff)
}

/// The type of the index of an associative array (LR 23, ch. 14, "Collection Variable
/// Declaration"): PLS_INTEGER or BINARY_INTEGER, or VARCHAR2, VARCHAR or STRING with a size, or
/// LONG, which is VARCHAR2(32760).
fn index_type(t: &DataType) -> Result<Option<u32>, Stop> {
    if t.attribute.is_some() {
        return Err(not_yet("an index of an associative array by %TYPE or %ROWTYPE"));
    }
    let [n] = t.name.as_slice() else { return Err(not_yet("this index of an associative array")) };
    match n.text.as_str() {
        "PLS_INTEGER" | "BINARY_INTEGER" if t.sizes.is_empty() => Ok(None),
        "LONG" if t.sizes.is_empty() => Ok(Some(32760)),
        "VARCHAR2" | "VARCHAR" | "STRING" => match data_type(t)? {
            Type::Varchar2 { size, chars: false } => Ok(Some(size)),
            _ => Err(not_yet("this index of an associative array")),
        },
        _ => Err(not_yet("this index of an associative array")),
    }
}

/// The family of what an expression designates, if it is of a record or a collection: `Some`
/// of the family, which is `None` for NULL.
pub(super) fn family(m: &Machine, e: &Expr) -> Option<Option<Family>> {
    Some(match m.designate(e)? {
        Designated::Path(p) => Some(p.ty.family()),
        // A method with wrong arguments has no type, so that its error is the only one (measured:
        // :1 := a.EXISTS is PLS-00306 alone).
        Designated::Method { ref collection, name, arguments, .. } if method_wrong(collection, &name.text, arguments.len(), false).is_some() => None,
        Designated::Method { collection, name, .. } => match name.text.as_str() {
            "EXISTS" => Some(Family::Boolean),
            "FIRST" | "LAST" | "PRIOR" | "NEXT" if matches!(collection.kind, CollectionKind::Associative { by_text: Some(_) }) => Some(Family::Text),
            _ => Some(Family::Number),
        },
        Designated::Constructor { ty, .. } => Some(ty.family()),
        Designated::Wrong { .. } | Designated::Refused(_) => None,
    })
}

/// The type of what an expression designates, if it is a variable, or a part of one.
pub(super) fn type_of(m: &Machine, e: &Expr) -> Option<Type> {
    match m.designate(e) {
        Some(Designated::Path(p)) => Some(p.ty),
        Some(Designated::Constructor { ty, .. }) => Some(ty),
        Some(_) => None,
        None => match &e.kind {
            ExprKind::Name(n) => m.find(n).map(|p| m.variable(p).data_type.clone()),
            ExprKind::Bind(b) => Some(m.variable(m.bind(b)).data_type.clone()),
            _ => None,
        },
    }
}

impl Path<'_> {
    pub(super) fn data_type(&self) -> &Type {
        &self.ty
    }

    pub(super) fn is_constant(&self) -> bool {
        self.constant
    }
}

/// The expressions in a designator which are evaluated: indexes and arguments.
fn inner<'e>(d: &Designated<'e>) -> Vec<&'e Expr> {
    match d {
        Designated::Path(p) | Designated::Method { path: p, .. } => {
            let mut out: Vec<&Expr> = p.steps.iter().filter_map(|s| if let Step::Element(_, e) = s { Some(*e) } else { None }).collect();
            if let Designated::Method { arguments, .. } = d {
                out.extend(arguments.iter());
            }
            out
        }
        Designated::Constructor { arguments, .. } => arguments
            .iter()
            .flat_map(|a| match &a.kind {
                // The name of a field before => is no expression.
                ExprKind::Association { choice: Some(c), value } if !matches!(c.kind, ExprKind::Name(_)) => vec![&**c, &**value],
                ExprKind::Association { value, .. } => vec![&**value],
                _ => vec![a],
            })
            .collect(),
        _ => Vec::new(),
    }
}

impl<'a> Checker<'_, '_, 'a> {
    /// The first name which is not declared in a designator of a record or a collection: `Some`
    /// if it is one.
    pub(super) fn undeclared_in_composite(&self, e: &Expr) -> Option<Option<Unknown>> {
        let d = self.m.designate(e)?;
        Some(inner(&d).into_iter().find_map(|x| self.undeclared(x)))
    }

    /// The errors of a designator of a record or a collection, and of what is in it, with `then`
    /// after each: `true` if it is one, which the others need not see to.
    pub(super) fn composite_types(&mut self, e: &Expr, then: &Then) -> bool {
        let Some(d) = self.m.designate(e) else { return false };
        match &d {
            Designated::Wrong { at, pls, message } => {
                self.errors.push(Compiled { at: *at, pls: *pls, message: message.clone(), then: then.clone() });
                return true;
            }
            Designated::Refused(why) => {
                self.refuse(format!("{why} (line {}, column {})", e.at.line, e.at.column));
                return true;
            }
            Designated::Path(p) => {
                // An index which is a BOOLEAN (measured: a(TRUE) is PLS-00382 at TRUE).
                for s in &p.steps {
                    if let Step::Element(_, i) = s {
                        if family_of(self.m, i) == Some(Family::Boolean) {
                            self.errors.push(Compiled { at: i.at, pls: 382, message: "expression is of wrong type".into(), then: then.clone() });
                            return true;
                        }
                    }
                }
            }
            Designated::Method { collection, name, arguments, .. } => {
                if let Some(message) = method_wrong(collection, &name.text, arguments.len(), false) {
                    self.errors.push(Compiled { at: name.at, pls: 306, message, then: then.clone() });
                    return true;
                }
                // EXISTS(TRUE) is PLS-00306 where the expression begins (measured); a BOOLEAN of
                // the other methods was not measured.
                if arguments.iter().any(|a| family_of(self.m, a) == Some(Family::Boolean)) {
                    if name.text == "EXISTS" {
                        self.errors.push(Compiled { at: e.at, pls: 306, message: wrong_arguments(&name.text), then: then.clone() });
                    } else {
                        self.refuse(format!("a BOOLEAN argument of {}, whose error was not measured", name.text));
                    }
                    return true;
                }
            }
            Designated::Constructor { ty, name, arguments } => {
                if !self.constructor_types(ty, name, arguments, e.at, then) {
                    return true;
                }
            }
        }
        for x in inner(&d) {
            self.op_types(x, then.clone());
        }
        true
    }

    /// The choices of a constructor or a qualified expression: `false` after an error.
    fn constructor_types(&mut self, ty: &Type, name: &Name, arguments: &[Expr], at: Pos, then: &Then) -> bool {
        // The OTHERS selector came with Oracle Database 21c, release 21.3 (PL/SQL Language
        // Reference 21, 1.1.2 and qualified_expression ::=; 19 has only named_choice_list and
        // indexed_choice_list).
        if self.m.options.version == "19" && arguments.iter().any(|a| matches!(a.kind, ExprKind::Association { choice: None, .. })) {
            self.refuse("the OTHERS selector of a qualified expression in Oracle Database 19: it came with Oracle Database 21c, release 21.3 (PL/SQL Language Reference 21, 1.1.2; 19 has only named and indexed choices)".into());
            return false;
        }
        let wrong = |pls: u32, at: Pos, message: String| Compiled { at, pls, message, then: then.clone() };
        match ty {
            Type::Record(r) => {
                let mut named = Vec::new();
                for (i, a) in arguments.iter().enumerate() {
                    match &a.kind {
                        ExprKind::Association { choice: Some(c), .. } => {
                            let ExprKind::Name(n) = &c.kind else {
                                self.refuse("a choice of a qualified expression of a record which is no name".into());
                                return false;
                            };
                            // Measured: a name which is no field is PLS-00306 at the type, one
                            // twice PLS-00703.
                            if n.len() != 1 || !r.fields.iter().any(|f| f.name == n[0].text) {
                                self.errors.push(wrong(306, name.at, wrong_arguments(&name.text)));
                                return false;
                            }
                            if named.contains(&n[0].text) {
                                self.errors.push(wrong(703, name.at, "multiple instances of named argument in list".into()));
                                return false;
                            }
                            named.push(n[0].text.clone());
                        }
                        ExprKind::Association { choice: None, .. } => {}
                        // A positional value after a named one is PLS-00312 at it (measured),
                        // and more than the fields PLS-00306 at the type.
                        _ if !named.is_empty() => {
                            self.errors.push(wrong(312, a.at, "a positional parameter association may not follow a named association".into()));
                            return false;
                        }
                        _ if i >= r.fields.len() => {
                            self.errors.push(wrong(306, name.at, wrong_arguments(&name.text)));
                            return false;
                        }
                        _ => {}
                    }
                }
                let _ = at;
                true
            }
            Type::Collection(c) => {
                // NULL for an element which is NOT NULL is PLS-00567, and the compilation ends
                // (measured: t(1, NULL)).
                if c.not_null {
                    if let Some(a) = arguments.iter().find(|a| matches!(a.kind, ExprKind::Null)) {
                        self.errors.push(Compiled { at: a.at, pls: 567, message: "cannot pass NULL to a NOT NULL constrained formal parameter".into(), then: Then::Terminated });
                        self.terminated = true;
                        return false;
                    }
                }
                for a in arguments {
                    let v = match &a.kind {
                        ExprKind::Association { value, .. } => &**value,
                        _ => a,
                    };
                    if unassignable(self.m, v, &c.element) && !(gives_boolean_cast(v) && takes_boolean_cast(&c.element)) {
                        self.refuse(format!("a value of another type in a constructor of {}, whose error was not measured", name.text));
                        return false;
                    }
                }
                true
            }
            _ => true,
        }
    }

    /// A statement which calls a collection method: `true` if it is one, with its errors.
    pub(super) fn method_statement(&mut self, d: Designated, at: Pos) -> bool {
        let then = Then::StatementIgnored(at);
        match &d {
            Designated::Method { collection, name, arguments, .. } => {
                // Measured: both where the statement begins.
                if let Some(message) = method_wrong(collection, &name.text, arguments.len(), true) {
                    let pls = if FUNCTIONS.contains(&name.text.as_str()) || INDEXED.contains(&name.text.as_str()) { 221 } else { 306 };
                    self.errors.push(Compiled { at, pls, message, then });
                    return true;
                }
                for a in inner(&d) {
                    if let Some(n) = self.undeclared(a) {
                        self.errors.push(n.compiled(then.clone()));
                        return true;
                    }
                    self.op_types(a, then.clone());
                }
                true
            }
            Designated::Wrong { at: w, pls, message } => {
                self.errors.push(Compiled { at: *w, pls: *pls, message: message.clone(), then });
                true
            }
            Designated::Refused(why) => {
                self.refuse(why.clone());
                true
            }
            _ => {
                self.refuse("a call of what is no procedure".into());
                true
            }
        }
    }

    /// An assignment of which the target or the value is of a record or a collection, or the
    /// target a part of one: `true` if it is one, with its errors.
    pub(super) fn assign_composite(&mut self, target: &Expr, value: &Expr, at: Pos) -> bool {
        let ignored = Then::StatementIgnored(at);
        let designated = self.m.designate(target);
        let to = type_of(self.m, target);
        let from = family_of(self.m, value);
        let composite = |f: Option<Family>| matches!(f, Some(Family::Composite(_) | Family::Record { .. }));
        if designated.is_none() && !matches!(to, Some(Type::Record(_) | Type::Collection(_))) && !composite(from) {
            return false;
        }
        if let Some(n) = self.undeclared(target).or_else(|| self.undeclared(value)) {
            self.errors.push(n.compiled(ignored));
            return true;
        }
        if designated.is_some() {
            let before = self.errors.len();
            self.composite_types(target, &ignored);
            if self.errors.len() > before || self.refused.is_some() {
                return true;
            }
        }
        let errors = self.errors.len();
        self.constants(value, ignored.clone());
        self.op_types(value, ignored.clone());
        if self.errors.len() > errors {
            return true;
        }
        let (constant, not_null) = match &designated {
            Some(Designated::Path(p)) => (p.constant, p.not_null),
            Some(_) => {
                self.refuse("this target of an assignment".into());
                return true;
            }
            None => match &target.kind {
                ExprKind::Name(n) => self.m.find(n).map_or((false, false), |p| (self.m.variable(p).constant, self.m.variable(p).not_null)),
                _ => (false, false),
            },
        };
        if constant {
            self.refuse("an assignment to a part of a constant, whose error was not measured".into());
            return true;
        }
        // A target which is no variable of the block, as a bind variable: by its family
        // (measured: :1 := x of a record is PLS-00382 at x).
        let target_type = to.clone();
        let (associative, to) = match &to {
            Some(t) => (matches!(t, Type::Collection(c) if matches!(c.kind, CollectionKind::Associative { .. })), Some(t.family())),
            None => (false, family_of(self.m, target)),
        };
        let Some(to) = to else {
            self.refuse("this target of an assignment".into());
            return true;
        };
        // NULL into a NOT NULL field or element, or into an associative array, which cannot be
        // NULL; a value of another type (all measured: PLS-00382 at the value).
        let wrong = match from {
            None => not_null || associative,
            Some(_) if gives_boolean_cast(value) && target_type.is_some() => wrong_value(self.m, value, target_type.as_ref().expect("it is there")),
            Some(f) => match target_type.as_ref().and_then(|t| lob_assignable(match_type_of_expr(self.m, value), match_type_of_type(t))) {
                Some(fits) => !fits,
                None => !assignable(f, to),
            },
        };
        if wrong {
            self.errors.push(Compiled { at: value.at, pls: 382, message: "expression is of wrong type".into(), then: ignored });
        }
        true
    }

    /// A TYPE definition of a declarative part, when the block is compiled: its errors, and the
    /// type for the declarations after it.
    pub(super) fn type_definition(&mut self, name: &Name, d: &TypeDefinition) {
        // Two types of one name in one block (measured: PLS-00305 at the second, which does not
        // end the compilation).
        if self.m.frames.last().is_some_and(|f| f.types.iter().any(|(n, _)| *n == name.text)) {
            let message = format!("previous use of '{}' (at line {}) conflicts with this use", name.text, name.at.line);
            self.errors.push(Compiled { at: name.at, pls: 305, message, then: Then::Nothing });
            return;
        }
        match self.m.defined(name, d) {
            Ok(t) => {
                if let TypeDefinition::Record(fields) = d {
                    for f in fields {
                        // A NOT NULL field needs an initial value (measured: PLS-00218 at the
                        // field, which does not end the compilation).
                        if f.not_null && f.value.is_none() {
                            self.errors.push(Compiled { at: f.name.at, pls: 218, message: "a variable declared NOT NULL must have an initialization assignment".into(), then: Then::Nothing });
                        }
                        if let Some(v) = &f.value {
                            if let Some(n) = self.undeclared(v) {
                                self.errors.push(n.compiled(Then::Terminated));
                                self.terminated = true;
                                return;
                            }
                            self.op_types(v, Then::Terminated);
                        }
                    }
                }
                self.m.frames.last_mut().unwrap().types.push((name.text.clone(), t));
            }
            Err(Stop::Compiled(c)) => {
                if matches!(c.then, Then::Terminated) {
                    self.terminated = true;
                }
                self.errors.push(c);
            }
            Err(Stop::Refused(why)) => self.refuse(why),
            Err(_) => self.refuse("this type definition".into()),
        }
    }

    /// The type of a variable which is declared, when the block is compiled.
    pub(super) fn variable_type(&mut self, t: &DataType) -> Option<(Type, bool)> {
        match self.m.declared_type(t) {
            Ok(x) => Some(x),
            Err(Stop::Compiled(c)) => {
                if matches!(c.then, Then::Terminated) {
                    self.terminated = true;
                }
                self.errors.push(c);
                None
            }
            Err(Stop::Refused(why)) => {
                self.refuse(why);
                None
            }
            Err(_) => {
                self.refuse("this type of a declaration".into());
                None
            }
        }
    }

    /// = and <> of records and collections, and IS NULL of them: `true` if it is one of them,
    /// with its errors.
    pub(super) fn composite_comparison(&mut self, e: &Expr, then: &Then) -> bool {
        match &e.kind {
            ExprKind::Binary { op, left, right, op_at } => {
                let (lt, rt) = (type_of(self.m, left), type_of(self.m, right));
                let composite = |t: &Option<Type>| matches!(t, Some(Type::Record(_) | Type::Collection(_)));
                if !composite(&lt) && !composite(&rt) {
                    return false;
                }
                self.op_types(left, then.clone());
                self.op_types(right, then.clone());
                // Nested tables of one type whose elements are no records, with = and <> (LR 23,
                // ch. 6, "Comparing Nested Tables for Equality and Inequality"); the others are
                // PLS-00306 at the operator (measured: records, varrays, associative arrays).
                let nested = |t: &Option<Type>| matches!(t, Some(Type::Collection(c)) if c.kind == CollectionKind::NestedTable && !matches!(c.element, Type::Record(_)));
                let same = lt.as_ref().map(|t| t.family()) == rt.as_ref().map(|t| t.family());
                if matches!(op, Binary::Equal | Binary::NotEqual) && nested(&lt) && nested(&rt) && same {
                    return true;
                }
                if matches!(op, Binary::Equal | Binary::NotEqual) && (matches!(left.kind, ExprKind::Null) || matches!(right.kind, ExprKind::Null)) {
                    self.refuse("= and <> of a collection and NULL, which LR 23 forbids and Oracle takes".into());
                    return true;
                }
                let name = match op {
                    Binary::Equal => "=",
                    Binary::NotEqual => "<>",
                    Binary::Less => "<",
                    Binary::Greater => ">",
                    Binary::LessEqual => "<=",
                    Binary::GreaterEqual => ">=",
                    Binary::Concat => "||",
                    _ => {
                        self.refuse("this operator of a record or a collection, whose error was not measured".into());
                        return true;
                    }
                };
                self.errors.push(Compiled { at: *op_at, pls: 306, message: wrong_arguments(name), then: then.clone() });
                true
            }
            ExprKind::IsNull { value, .. } => match type_of(self.m, value) {
                // A record cannot be tested for NULL (LR 23, ch. 6, "Record Comparisons";
                // measured: PLS-00306 at it). Of an associative array the manual says the same
                // ("Collection Comparisons"), and Oracle gives FALSE, which is refused.
                Some(Type::Record(_)) => {
                    self.errors.push(Compiled { at: value.at, pls: 306, message: wrong_arguments("IS NULL"), then: then.clone() });
                    true
                }
                Some(Type::Collection(c)) if matches!(c.kind, CollectionKind::Associative { .. }) => {
                    self.refuse("IS NULL of an associative array, which LR 23 forbids and Oracle takes".into());
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }
}

/// What is wrong with a call of a collection method, by Oracle (all measured): a procedure in
/// an expression, or a function as a statement; a wrong number of arguments; DELETE with an
/// index of a varray, TRIM and EXTEND of an associative array ("Collection Method Invocation").
fn method_wrong(c: &CollectionType, name: &str, count: usize, statement: bool) -> Option<String> {
    let procedure = PROCEDURES.iter().find(|(p, _)| *p == name);
    if statement && procedure.is_none() {
        return Some(format!("'{name}' is not a procedure or is undefined"));
    }
    let fits = match procedure {
        Some((_, most)) => !statement || count > *most,
        None if INDEXED.contains(&name) => count != 1,
        None => count != 0,
    };
    let associative = matches!(c.kind, CollectionKind::Associative { .. });
    let kind = match name {
        "DELETE" => count > 0 && matches!(c.kind, CollectionKind::Varray { .. }),
        "TRIM" | "EXTEND" => associative,
        _ => false,
    };
    (fits || kind).then(|| wrong_arguments(name))
}

/// The names of the types which the TYPE definitions of a block and of those which enclose it
/// declare, for the types of the declarations which are checked before the compilation.
pub(super) fn known_type(known: &[String], t: &DataType) -> bool {
    t.attribute.is_some() || matches!(t.name.as_slice(), [one] if known.contains(&one.text)) || super::packages::builtin_type(&t.name).is_some()
}

/// The predefined types in a TYPE definition, checked before the compilation.
pub(super) fn check_definition(known: &[String], d: &TypeDefinition) -> Done<()> {
    let check = |t: &DataType| -> Done<()> {
        if !known_type(known, t) {
            data_type(t)?;
        }
        Ok(())
    };
    match d {
        TypeDefinition::Record(fields) => fields.iter().try_for_each(|f| check(&f.data_type)),
        TypeDefinition::Table { element, index, .. } => {
            check(element)?;
            if let Some(i) = index {
                index_type(i)?;
            }
            Ok(())
        }
        TypeDefinition::Varray { element, .. } => check(element),
        TypeDefinition::RefCursor { .. } => Ok(()),
    }
}

/// A value for a variable of a record or collection type, if it is one: a record or a
/// collection as it is, as the compilation sees to their types; NULL makes each field of a record
/// NULL, also of a record in it (LR 23, ch. 6, "Assigning NULL to a Record Variable"), and an
/// associative array empty (measured: of a field of a record which is assigned NULL).
/// A record or collection value for a composite type (`Ok`), or the value back for a scalar one.
pub(super) fn fitted_composite(v: Value, to: &Type) -> Result<Value, Value> {
    match (to, v) {
        (Type::Record(_), v @ Value::Record(_)) | (Type::Collection(_), v @ Value::Collection(_)) => Ok(v),
        (Type::Record(_) | Type::Collection(_), _) => Ok(nulled(to)),
        (_, v) => Err(v),
    }
}

fn nulled(t: &Type) -> Value {
    match t {
        Type::Record(r) => Value::Record(r.fields.iter().map(|f| nulled(&f.data_type)).collect()),
        Type::Collection(c) if matches!(c.kind, CollectionKind::Associative { .. }) => Value::Collection(collections::empty(c)),
        _ => Value::Null,
    }
}
