//! The COBOL programs which the tests of the repository are written with, found without running the tests.
//!
//! A test makes its program from string literals, `format!` and small helper functions. The test files are read with `syn`,
//! and each `#[test]` function is followed with the values which are known from the text alone: literals, constants, helper
//! functions of the file and of its modules, closures, loops over literal lists. Whatever is not known is `Unknown` and stops
//! nothing. A text with a PROGRAM-ID which reaches something outside of the file (`parse_string(source)`, `fs::write(file, text)`,
//! an argument of a command) is a program of the corpus, with the dialects which were named on the way there.
//!
//! A program whose text depends on what only a run of the test knows is not found.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use syn::punctuated::Punctuated;
use syn::{Expr, Pat, Stmt, Token};

/// A program, or programs which run together, in the order in which they are given.
#[derive(Clone, Debug)]
pub struct Found {
    /// `<file>::<function>`.
    pub place: String,
    pub sources: Vec<String>,
    /// As `--dialect` has them.
    pub dialects: BTreeSet<String>,
}

/// What a test file has.
#[derive(Default)]
pub struct Programs {
    pub found: Vec<Found>,
    /// The functions with `#[test]` which give none, as `<file>::<function>`.
    pub without: Vec<String>,
    /// Those which were followed only up to [`STEPS`].
    pub cut: Vec<String>,
}

/// The programs of the functions with `#[test]` in a test file.
pub fn of_file(root: &Path, file: &Path) -> Programs {
    let name = file.strip_prefix(root).unwrap().display().to_string().replace('\\', "/");
    let mut all = Reader { modules: BTreeMap::new() };
    all.read(file, "");
    let mut programs = Programs::default();
    // A file which is not Rust is an error of the build of its tests.
    let tests: Vec<Rc<syn::ItemFn>> = all.modules[""].tests.clone();
    for test in tests {
        let place = format!("{name}::{}", test.sig.ident);
        let before = programs.found.len();
        let mut run = Run { all: &all, found: Vec::new(), dialects: BTreeSet::new(), has_found: false, steps: 0, depth: 0, taken: BTreeSet::new() };
        let mut env = Env::new("");
        let mut dialects = BTreeSet::new();
        let mut each: Vec<(Vec<String>, BTreeSet<String>)> = Vec::new();
        for statement in &test.block.stmts {
            run.dialects.clear();
            let _ = run.statement(statement, &mut env);
            dialects.extend(run.dialects.iter().cloned());
            each.extend(run.found.drain(..).map(|f| (f, run.dialects.clone())));
        }
        if run.is_over() {
            programs.cut.push(place.clone());
        }
        let taken = run.taken;
        for (sources, own) in each {
            // Also given in a group.
            if sources.len() == 1 && taken.contains(&sources[0]) {
                continue;
            }
            let dialects = if own.is_empty() { dialects.clone() } else { own };
            programs.found.push(Found { place: place.clone(), sources, dialects });
        }
        if programs.found.len() == before {
            programs.without.push(place);
        }
    }
    programs
}

#[derive(Default)]
struct Module {
    folder: PathBuf,
    functions: HashMap<String, Rc<syn::ItemFn>>,
    constants: HashMap<String, Rc<Expr>>,
    tests: Vec<Rc<syn::ItemFn>>,
}

struct Reader {
    /// By their names, that of the file itself being empty.
    modules: BTreeMap<String, Module>,
}

impl Reader {
    fn read(&mut self, file: &Path, name: &str) {
        let Ok(text) = fs::read_to_string(file) else { return };
        let Ok(parsed) = syn::parse_file(&text) else { return };
        self.modules.insert(name.to_string(), Module { folder: file.parent().unwrap().to_path_buf(), ..Default::default() });
        self.items(&parsed.items, file, name);
    }

    fn items(&mut self, items: &[syn::Item], file: &Path, name: &str) {
        for item in items {
            match item {
                syn::Item::Fn(f) => {
                    let f = Rc::new(f.clone());
                    let module = self.modules.get_mut(name).unwrap();
                    if f.attrs.iter().any(|a| a.path().is_ident("test")) {
                        module.tests.push(f.clone());
                    }
                    module.functions.insert(f.sig.ident.to_string(), f);
                }
                syn::Item::Const(c) => {
                    self.modules.get_mut(name).unwrap().constants.insert(c.ident.to_string(), Rc::new((*c.expr).clone()));
                }
                syn::Item::Static(c) => {
                    self.modules.get_mut(name).unwrap().constants.insert(c.ident.to_string(), Rc::new((*c.expr).clone()));
                }
                syn::Item::Mod(m) => match &m.content {
                    // A module in the file is as a part of it.
                    Some((_, items)) => self.items(items, file, name),
                    None => {
                        let folder = file.parent().unwrap();
                        let given = m.attrs.iter().find(|a| a.path().is_ident("path")).and_then(|a| match &a.meta {
                            syn::Meta::NameValue(syn::MetaNameValue { value: Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }), .. }) => Some(folder.join(s.value())),
                            _ => None,
                        });
                        let ident = m.ident.to_string();
                        let places = [given, Some(folder.join(format!("{ident}/mod.rs"))), Some(folder.join(format!("{ident}.rs")))];
                        if let Some(there) = places.into_iter().flatten().find(|p| p.is_file()) {
                            if !self.modules.contains_key(&ident) {
                                self.read(&there, &ident);
                            }
                        }
                    }
                },
                _ => {}
            }
        }
    }

    /// A function by its name, first in the module where it is called.
    fn function(&self, module: &str, name: &str) -> Option<(String, Rc<syn::ItemFn>)> {
        let own = self.modules.get(module).and_then(|m| m.functions.get(name)).map(|f| (module.to_string(), f.clone()));
        own.or_else(|| self.modules.iter().find_map(|(n, m)| m.functions.get(name).map(|f| (n.clone(), f.clone()))))
    }

    fn constant(&self, module: &str, name: &str) -> Option<(String, Rc<Expr>)> {
        let own = self.modules.get(module).and_then(|m| m.constants.get(name)).map(|c| (module.to_string(), c.clone()));
        own.or_else(|| self.modules.iter().find_map(|(n, m)| m.constants.get(name).map(|c| (n.clone(), c.clone()))))
    }
}

#[derive(Clone)]
enum Value {
    Unknown,
    Text(String),
    Number(i128),
    Truth(bool),
    List(Vec<Value>),
    Fields(Rc<HashMap<String, Value>>),
    Closure(Rc<syn::ExprClosure>, Env),
}

use Value::{Closure, Fields, List, Number, Text, Truth, Unknown};

/// The names of a function while it is followed. A closure has a copy.
#[derive(Clone)]
struct Env {
    module: String,
    names: Vec<(String, Rc<RefCell<Value>>)>,
}

impl Env {
    fn new(module: &str) -> Env {
        Env { module: module.to_string(), names: Vec::new() }
    }

    fn set(&mut self, name: &str, value: Value) {
        self.names.push((name.to_string(), Rc::new(RefCell::new(value))));
    }

    fn get(&self, name: &str) -> Option<&Rc<RefCell<Value>>> {
        self.names.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v)
    }
}

/// How a statement goes on: `return` with a value, or not.
type Flow<T> = Result<T, Value>;

struct Run<'a> {
    all: &'a Reader,
    found: Vec<Vec<String>>,
    dialects: BTreeSet<String>,
    /// Whether it has given a program.
    has_found: bool,
    steps: usize,
    depth: usize,
    /// Programs which are in a group.
    taken: BTreeSet<String>,
}

/// The most steps for a test with programs, and for one in which none is found until then. A test which goes beyond gives what was found
/// until then, and is told.
const STEPS: usize = 2_000_000;
const STEPS_WITHOUT: usize = 400_000;

fn is_program(text: &str) -> bool {
    text.len() < 200_000 && text.to_ascii_uppercase().contains("PROGRAM-ID")
}

/// `Dialect::MicroFocus` and the others as `--dialect` has them.
fn dialect_of(name: &str) -> Option<&'static str> {
    Some(match name {
        "MicroFocus" => "MF",
        "Ibm" => "IBM",
        "GnuCobol" => "GC",
        "Fujitsu" => "FUJITSU",
        "Hitachi" => "HITACHI",
        "Fujitsu64" => "FUJITSU64",
        "Hitachi64" => "HITACHI64",
        "Iso1985" => "ISO:1985",
        "Rm" => "RM",
        _ => return None,
    })
}

impl Run<'_> {
    /// A value which goes to something that is not in the file.
    fn outside(&mut self, value: &Value) {
        match value {
            Text(t) if is_program(t) => {
                if !self.found.iter().any(|f| f.len() == 1 && f[0] == *t) {
                    self.has_found = true;
                    self.found.push(vec![t.clone()]);
                }
            }
            List(all) => all.iter().for_each(|v| self.outside(v)),
            Fields(all) => all.values().for_each(|v| self.outside(v)),
            _ => {}
        }
    }

    /// Programs which are given together, `&[String]`, run together.
    fn group(&mut self, value: &Value) {
        let List(all) = value else { return };
        let texts: Vec<String> = all.iter().filter_map(|v| if let Text(t) = v { is_program(t).then(|| t.clone()) } else { None }).collect();
        if texts.len() > 1 && texts.len() == all.len() {
            self.taken.extend(texts.iter().cloned());
            if !self.found.contains(&texts) {
                self.has_found = true;
                self.found.push(texts);
            }
        } else {
            all.iter().for_each(|v| self.group(v));
        }
    }

    fn block(&mut self, block: &syn::Block, env: &mut Env) -> Flow<Value> {
        let names = env.names.len();
        let mut last = Unknown;
        for s in &block.stmts {
            last = self.statement(s, env)?;
        }
        env.names.truncate(names);
        Ok(last)
    }

    fn statement(&mut self, s: &Stmt, env: &mut Env) -> Flow<Value> {
        match s {
            Stmt::Local(l) => {
                let mut value = match &l.init {
                    Some(init) => {
                        let v = self.value(&init.expr, env)?;
                        if let Some((_, other)) = &init.diverge {
                            // Mostly `else { return }` or a panic, which is not where the program goes.
                            let _ = other;
                        }
                        v
                    }
                    None => Unknown,
                };
                if let Pat::Type(t) = &l.pat {
                    let is_text = matches!(&*t.ty, syn::Type::Path(p) if p.path.is_ident("String"));
                    if let (true, List(all)) = (is_text, &value) {
                        value = joined(all, "");
                    }
                }
                self.bind(&l.pat, value, env);
                Ok(Unknown)
            }
            Stmt::Expr(e, semicolon) => {
                let v = self.value(e, env)?;
                Ok(if semicolon.is_some() { Unknown } else { v })
            }
            Stmt::Macro(m) => {
                let v = self.a_macro(&m.mac, env)?;
                Ok(if m.semi_token.is_some() { Unknown } else { v })
            }
            Stmt::Item(syn::Item::Const(c)) => {
                let v = self.value(&c.expr, env)?;
                env.set(&c.ident.to_string(), v);
                Ok(Unknown)
            }
            Stmt::Item(syn::Item::Static(c)) => {
                let v = self.value(&c.expr, env)?;
                env.set(&c.ident.to_string(), v);
                Ok(Unknown)
            }
            Stmt::Item(syn::Item::Fn(f)) => {
                // As a closure.
                let inputs: Punctuated<Pat, Token![,]> = f.sig.inputs.iter().filter_map(|i| if let syn::FnArg::Typed(t) = i { Some((*t.pat).clone()) } else { None }).collect();
                let body = Expr::Block(syn::ExprBlock { attrs: Vec::new(), label: None, block: (*f.block).clone() });
                let closure = syn::ExprClosure {
                    attrs: Vec::new(),
                    lifetimes: None,
                    constness: None,
                    movability: None,
                    asyncness: None,
                    capture: None,
                    or1_token: Default::default(),
                    inputs,
                    or2_token: Default::default(),
                    output: syn::ReturnType::Default,
                    body: Box::new(body),
                };
                let own = Env::new(&env.module);
                env.set(&f.sig.ident.to_string(), Closure(Rc::new(closure), own));
                Ok(Unknown)
            }
            Stmt::Item(_) => Ok(Unknown),
        }
    }

    fn bind(&mut self, pat: &Pat, value: Value, env: &mut Env) {
        match pat {
            Pat::Ident(i) => env.set(&i.ident.to_string(), value),
            Pat::Type(t) => self.bind(&t.pat, value, env),
            Pat::Reference(r) => self.bind(&r.pat, value, env),
            Pat::Paren(p) => self.bind(&p.pat, value, env),
            Pat::Tuple(t) => self.bind_all(t.elems.iter(), value, env),
            Pat::Slice(t) => self.bind_all(t.elems.iter(), value, env),
            // Some(x), Ok(x), Err(x): an option is as what is in it.
            Pat::TupleStruct(t) if t.elems.len() == 1 => self.bind(&t.elems[0], value, env),
            Pat::TupleStruct(t) => self.bind_all(t.elems.iter(), Unknown, env),
            Pat::Struct(s) => {
                for f in &s.fields {
                    let v = match (&value, &f.member) {
                        (Fields(all), syn::Member::Named(n)) => all.get(&n.to_string()).cloned().unwrap_or(Unknown),
                        _ => Unknown,
                    };
                    self.bind(&f.pat, v, env);
                }
            }
            Pat::Or(o) => {
                if let Some(first) = o.cases.first() {
                    self.bind(first, value, env);
                }
            }
            _ => {}
        }
    }

    fn bind_all<'p>(&mut self, pats: impl ExactSizeIterator<Item = &'p Pat>, value: Value, env: &mut Env) {
        let n = pats.len();
        let all = match value {
            List(v) if v.len() == n => v,
            _ => vec![Unknown; n],
        };
        for (p, v) in pats.zip(all) {
            self.bind(p, v, env);
        }
    }

    /// Whether a pattern fits: none if it is not known.
    fn fits(&mut self, pat: &Pat, value: &Value, env: &mut Env) -> Option<bool> {
        match (pat, value) {
            (Pat::Wild(_), _) => Some(true),
            (Pat::Ident(i), _) if i.ident.to_string().starts_with(|c: char| c.is_lowercase()) => Some(true),
            (Pat::Or(o), _) => {
                let mut some = Some(false);
                for c in &o.cases {
                    match self.fits(c, value, env) {
                        Some(true) => return Some(true),
                        Some(false) => {}
                        None => some = None,
                    }
                }
                some
            }
            (Pat::Lit(l), _) => {
                let l = self.value(&Expr::Lit(l.clone()), env).ok()?;
                equal(&l, value)
            }
            (Pat::Reference(r), _) => self.fits(&r.pat, value, env),
            (Pat::Tuple(t), List(all)) if t.elems.len() == all.len() => {
                let mut some = Some(true);
                for (p, v) in t.elems.iter().zip(all) {
                    match self.fits(p, v, env) {
                        Some(true) => {}
                        Some(false) => return Some(false),
                        None => some = None,
                    }
                }
                some
            }
            _ => None,
        }
    }

    fn call(&mut self, closure: &syn::ExprClosure, own: &Env, args: Vec<Value>) -> Value {
        if self.depth > 24 {
            return Unknown;
        }
        self.depth += 1;
        let mut env = own.clone();
        if closure.inputs.len() == args.len() {
            for (p, v) in closure.inputs.iter().zip(args) {
                self.bind(p, v, &mut env);
            }
        } else {
            closure.inputs.iter().for_each(|p| self.bind(p, Unknown, &mut env));
        }
        let v = self.value(&closure.body, &mut env).unwrap_or_else(|v| v);
        self.depth -= 1;
        v
    }

    fn a_function(&mut self, module: &str, f: &syn::ItemFn, args: Vec<Value>) -> Value {
        if self.depth > 24 {
            return Unknown;
        }
        self.depth += 1;
        let mut env = Env::new(module);
        for (p, v) in f.sig.inputs.iter().zip(args) {
            if let syn::FnArg::Typed(t) = p {
                self.bind(&t.pat, v, &mut env);
            }
        }
        let v = self.block(&f.block, &mut env).unwrap_or_else(|v| v);
        self.depth -= 1;
        let is_text = matches!(&f.sig.output, syn::ReturnType::Type(_, t) if matches!(&**t, syn::Type::Path(p) if p.path.is_ident("String")));
        match v {
            List(all) if is_text => joined(&all, ""),
            v => v,
        }
    }

    fn all<'e>(&mut self, all: impl IntoIterator<Item = &'e Expr>, env: &mut Env) -> Flow<Vec<Value>> {
        all.into_iter().map(|e| self.value(e, env)).collect()
    }

    fn is_over(&self) -> bool {
        self.steps > if self.has_found { STEPS } else { STEPS_WITHOUT }
    }

    fn value(&mut self, e: &Expr, env: &mut Env) -> Flow<Value> {
        self.steps += 1;
        if self.is_over() {
            return Err(Unknown);
        }
        Ok(match e {
            Expr::Lit(l) => match &l.lit {
                syn::Lit::Str(s) => {
                    let s = s.value();
                    if ["MF", "IBM", "GC", "RM", "FUJITSU", "HITACHI", "FUJITSU64", "HITACHI64", "ISO"].contains(&s.split(':').next().unwrap()) && !s.contains('{') {
                        self.dialects.insert(s.clone());
                    }
                    Text(s)
                }
                syn::Lit::ByteStr(s) => String::from_utf8(s.value()).map_or(Unknown, Text),
                syn::Lit::Char(c) => Text(c.value().to_string()),
                syn::Lit::Int(i) => i.base10_parse().map_or(Unknown, Number),
                syn::Lit::Bool(b) => Truth(b.value),
                _ => Unknown,
            },
            Expr::Macro(m) => self.a_macro(&m.mac, env)?,
            Expr::Reference(r) => self.value(&r.expr, env)?,
            Expr::Paren(p) => self.value(&p.expr, env)?,
            Expr::Group(p) => self.value(&p.expr, env)?,
            Expr::Try(t) => self.value(&t.expr, env)?,
            Expr::Cast(c) => self.value(&c.expr, env)?,
            Expr::Unsafe(u) => self.block(&u.block, env)?,
            Expr::Unary(u) => match (&u.op, self.value(&u.expr, env)?) {
                (syn::UnOp::Deref(_), v) => v,
                (syn::UnOp::Neg(_), Number(n)) => Number(-n),
                (syn::UnOp::Not(_), Truth(b)) => Truth(!b),
                _ => Unknown,
            },
            Expr::Path(p) => {
                let last = p.path.segments.last().unwrap().ident.to_string();
                if p.path.segments.len() == 1 {
                    if let Some(v) = env.get(&last) {
                        return Ok(v.borrow().clone());
                    }
                }
                if let Some(d) = dialect_of(&last).filter(|_| p.path.segments.iter().any(|s| s.ident == "Dialect")) {
                    self.dialects.insert(d.to_string());
                }
                // That of another crate is in no file here, but one here can have its name: `const RUNTIME: … = cobaltite_java::RUNTIME`.
                let first = p.path.segments[0].ident.to_string();
                let is_of_a_crate = p.path.segments.len() > 1 && (first.starts_with("cobaltite_") || first == "std");
                if last == "None" || is_of_a_crate {
                    return Ok(Unknown);
                }
                match self.all.constant(&env.module, &last) {
                    Some((module, c)) => self.value(&c, &mut Env::new(&module))?,
                    None => match self.all.function(&env.module, &last) {
                        // A function as a value: called where it is given.
                        Some((module, f)) if !f.sig.inputs.is_empty() => self.as_closure(&module, &f),
                        _ => Unknown,
                    },
                }
            }
            Expr::Array(a) => List(self.all(&a.elems, env)?),
            Expr::Tuple(a) => List(self.all(&a.elems, env)?),
            Expr::Repeat(r) => {
                let (v, n) = (self.value(&r.expr, env)?, self.value(&r.len, env)?);
                match n {
                    Number(n) if n < 1000 => List(vec![v; n as usize]),
                    _ => Unknown,
                }
            }
            Expr::Struct(s) => {
                let mut all = HashMap::new();
                for f in &s.fields {
                    let v = self.value(&f.expr, env)?;
                    if let syn::Member::Named(n) = &f.member {
                        all.insert(n.to_string(), v);
                    }
                }
                Fields(Rc::new(all))
            }
            Expr::Field(f) => match (self.value(&f.base, env)?, &f.member) {
                (Fields(all), syn::Member::Named(n)) => all.get(&n.to_string()).cloned().unwrap_or(Unknown),
                (List(all), syn::Member::Unnamed(i)) => all.get(i.index as usize).cloned().unwrap_or(Unknown),
                _ => Unknown,
            },
            Expr::Index(i) => match (self.value(&i.expr, env)?, self.value(&i.index, env)?) {
                (List(all), Number(n)) => all.get(n as usize).cloned().unwrap_or(Unknown),
                // `[..]`
                (v, List(all)) if all.is_empty() => v,
                _ => Unknown,
            },
            Expr::Range(r) => {
                let start = r.start.as_ref().map(|s| self.value(s, env)).transpose()?;
                let end = r.end.as_ref().map(|s| self.value(s, env)).transpose()?;
                match (start, end, &r.limits) {
                    (None, None, _) => List(Vec::new()),
                    (Some(Number(a)), Some(Number(b)), limits) if b - a < 2000 => List((a..b + i128::from(matches!(limits, syn::RangeLimits::Closed(_)))).map(Number).collect()),
                    _ => Unknown,
                }
            }
            Expr::Binary(b) => self.binary(b, env)?,
            Expr::Assign(a) => {
                let v = self.value(&a.right, env)?;
                self.assign(&a.left, v, env);
                Unknown
            }
            Expr::Block(b) => self.block(&b.block, env)?,
            Expr::If(i) => {
                let names = env.names.len();
                let cond = self.condition(&i.cond, env)?;
                let then = if cond != Some(false) { Some(self.branch(cond, &i.then_branch, env)?) } else { None };
                env.names.truncate(names);
                let other = match &i.else_branch {
                    Some((_, e)) if cond != Some(true) => match self.value(e, env) {
                        Err(v) if cond.is_some() => return Err(v),
                        v => Some(v.unwrap_or_else(|v| v)),
                    },
                    _ => None,
                };
                match cond {
                    Some(true) => then.unwrap_or(Unknown),
                    Some(false) => other.unwrap_or(Unknown),
                    None => match (then, other) {
                        // Which of them is not known; one of them is better than none.
                        (Some(Text(t)), _) | (_, Some(Text(t))) => Text(t),
                        (Some(v), _) => v,
                        _ => Unknown,
                    },
                }
            }
            Expr::Match(m) => {
                let v = self.value(&m.expr, env)?;
                let mut any = None;
                for arm in &m.arms {
                    let names = env.names.len();
                    let mut fits = self.fits(&arm.pat, &v, env);
                    if fits == Some(false) {
                        continue;
                    }
                    self.bind(&arm.pat, v.clone(), env);
                    if let Some((_, guard)) = &arm.guard {
                        match self.condition(guard, env)? {
                            Some(true) => {}
                            Some(false) => {
                                env.names.truncate(names);
                                continue;
                            }
                            None => fits = None,
                        }
                    }
                    let made = self.value(&arm.body, env);
                    env.names.truncate(names);
                    if fits == Some(true) && any.is_none() {
                        return made;
                    }
                    if let Ok(made) = made {
                        if !matches!(any, Some(Text(_))) {
                            any = Some(made);
                        }
                    }
                    if fits == Some(true) {
                        break;
                    }
                }
                any.unwrap_or(Unknown)
            }
            Expr::ForLoop(f) => {
                let over = self.value(&f.expr, env)?;
                let each = match over {
                    List(all) => all,
                    _ => vec![Unknown],
                };
                for v in each {
                    let names = env.names.len();
                    self.bind(&f.pat, v, env);
                    // `return` in a loop whose conditions are not known ends the round only.
                    let _ = self.block(&f.body, env);
                    env.names.truncate(names);
                    if self.is_over() {
                        return Err(Unknown);
                    }
                }
                Unknown
            }
            Expr::While(w) => {
                let names = env.names.len();
                self.condition(&w.cond, env)?;
                let _ = self.block(&w.body, env);
                env.names.truncate(names);
                Unknown
            }
            Expr::Loop(l) => {
                let _ = self.block(&l.body, env);
                Unknown
            }
            Expr::Return(r) => {
                return Err(match &r.expr {
                    Some(e) => self.value(e, env)?,
                    None => Unknown,
                })
            }
            Expr::Closure(c) => Closure(Rc::new(c.clone()), env.clone()),
            Expr::Call(c) => self.a_call(c, env)?,
            Expr::MethodCall(m) => self.a_method(m, env)?,
            _ => Unknown,
        })
    }

    fn as_closure(&self, module: &str, f: &syn::ItemFn) -> Value {
        let names: Vec<syn::Ident> = (0..f.sig.inputs.len()).map(|i| syn::Ident::new(&format!("argument_{i}"), f.sig.ident.span())).collect();
        let name = &f.sig.ident;
        let text = format!("|{0}| {name}({0})", names.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));
        syn::parse_str::<syn::ExprClosure>(&text).map_or(Unknown, |c| Closure(Rc::new(c), Env::new(module)))
    }

    /// Both ways of an `if` whose condition is not known are followed, and `return` in it does not count.
    fn branch(&mut self, cond: Option<bool>, block: &syn::Block, env: &mut Env) -> Flow<Value> {
        match self.block(block, env) {
            Err(v) if cond.is_none() => Ok(v),
            v => v,
        }
    }

    fn condition(&mut self, e: &Expr, env: &mut Env) -> Flow<Option<bool>> {
        if let Expr::Let(l) = e {
            let v = self.value(&l.expr, env)?;
            self.bind(&l.pat, v, env);
            return Ok(None);
        }
        Ok(match self.value(e, env)? {
            Truth(b) => Some(b),
            _ => None,
        })
    }

    fn assign(&mut self, to: &Expr, value: Value, env: &mut Env) {
        if let Expr::Path(p) = to {
            if let Some(v) = p.path.get_ident().and_then(|i| env.get(&i.to_string())) {
                *v.borrow_mut() = value;
            }
        }
    }

    fn binary(&mut self, b: &syn::ExprBinary, env: &mut Env) -> Flow<Value> {
        use syn::BinOp::*;
        if let And(_) | Or(_) = b.op {
            let left = self.condition(&b.left, env)?;
            let right = self.condition(&b.right, env)?;
            return Ok(match (&b.op, left, right) {
                (And(_), Some(a), Some(b)) => Truth(a && b),
                (And(_), Some(false), _) | (And(_), _, Some(false)) => Truth(false),
                (Or(_), Some(a), Some(b)) => Truth(a || b),
                (Or(_), Some(true), _) | (Or(_), _, Some(true)) => Truth(true),
                _ => Unknown,
            });
        }
        let (left, right) = (self.value(&b.left, env)?, self.value(&b.right, env)?);
        Ok(match (&b.op, left, right) {
            (Add(_), Text(a), Text(b)) => Text(a + &b),
            (AddAssign(_), a, c) => {
                let sum = match (a, c) {
                    (Text(a), Text(c)) => Text(a + &c),
                    (Number(a), Number(c)) => Number(a.wrapping_add(c)),
                    _ => Unknown,
                };
                self.assign(&b.left, sum, env);
                Unknown
            }
            (Add(_), Number(a), Number(b)) => Number(a.wrapping_add(b)),
            (Sub(_), Number(a), Number(b)) => Number(a.wrapping_sub(b)),
            (Mul(_), Number(a), Number(b)) => Number(a.wrapping_mul(b)),
            (Div(_), Number(a), Number(b)) if b != 0 => Number(a / b),
            (Rem(_), Number(a), Number(b)) if b != 0 => Number(a % b),
            (Lt(_), Number(a), Number(b)) => Truth(a < b),
            (Le(_), Number(a), Number(b)) => Truth(a <= b),
            (Gt(_), Number(a), Number(b)) => Truth(a > b),
            (Ge(_), Number(a), Number(b)) => Truth(a >= b),
            (Eq(_), a, b) => equal(&a, &b).map_or(Unknown, Truth),
            (Ne(_), a, b) => equal(&a, &b).map_or(Unknown, |e| Truth(!e)),
            _ => Unknown,
        })
    }

    fn a_macro(&mut self, m: &syn::Macro, env: &mut Env) -> Flow<Value> {
        let name = m.path.segments.last().unwrap().ident.to_string();
        if name == "vec" {
            if let Ok(all) = m.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
                return Ok(List(self.all(&all, env)?));
            }
            if let Ok(r) = syn::parse2::<Expr>(quoted(&m.tokens)) {
                return self.value(&r, env);
            }
            return Ok(Unknown);
        }
        let Ok(all) = m.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) else { return Ok(Unknown) };
        match name.as_str() {
            "format" => {
                let mut texts = all.iter();
                let format = match texts.next() {
                    Some(f) => self.value(f, env)?,
                    None => return Ok(Unknown),
                };
                let (mut places, mut names) = (Vec::new(), HashMap::new());
                for e in texts {
                    match e {
                        Expr::Assign(a) => {
                            let v = self.value(&a.right, env)?;
                            if let Expr::Path(p) = &*a.left {
                                names.insert(p.path.get_ident().map(|i| i.to_string()).unwrap_or_default(), v);
                            }
                        }
                        e => {
                            let v = self.value(e, env)?;
                            places.push(v);
                        }
                    }
                }
                let Text(format) = format else { return Ok(Unknown) };
                let mut lookup = |name: &str| match names.get(name) {
                    Some(v) => v.clone(),
                    None => match env.get(name) {
                        Some(v) => v.borrow().clone(),
                        None => match self.all.constant(&env.module, name) {
                            Some((module, c)) => self.value(&c, &mut Env::new(&module)).unwrap_or(Unknown),
                            None => Unknown,
                        },
                    },
                };
                Ok(formatted(&format, &places, &mut lookup))
            }
            "concat" => Ok(joined(&self.all(&all, env)?, "")),
            "include_str" => {
                let file = match self.all(&all, env)?.first() {
                    Some(Text(f)) => self.all.modules[&env.module].folder.join(f),
                    _ => return Ok(Unknown),
                };
                Ok(fs::read_to_string(file).map_or(Unknown, |t| Text(t.replace("\r\n", "\n"))))
            }
            // What a test says when it fails is no use of a program, but the calls in it are.
            _ => {
                self.all(&all, env)?;
                Ok(Unknown)
            }
        }
    }

    fn a_call(&mut self, c: &syn::ExprCall, env: &mut Env) -> Flow<Value> {
        let args = self.all(&c.args, env)?;
        args.iter().for_each(|a| self.group(a));
        let Expr::Path(p) = &*c.func else {
            if let Closure(f, own) = self.value(&c.func, env)? {
                return Ok(self.call(&f, &own, args));
            }
            args.iter().for_each(|a| self.outside(a));
            return Ok(Unknown);
        };
        let segments: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
        let last = segments.last().unwrap().clone();
        if segments.len() == 1 {
            let local = env.get(&last).map(|v| v.borrow().clone());
            if let Some(Closure(f, own)) = local {
                return Ok(self.call(&f, &own, args));
            }
        }
        match (segments.first().unwrap().as_str(), last.as_str()) {
            ("Some" | "Ok" | "Err" | "Box" | "Rc" | "Arc" | "Cow", _) => return Ok(args.into_iter().next().unwrap_or(Unknown)),
            ("String", "from") => return Ok(args.into_iter().next().unwrap_or(Unknown)),
            ("String", "new" | "with_capacity") => return Ok(Text(String::new())),
            ("Vec", "new" | "with_capacity") => return Ok(List(Vec::new())),
            _ => {}
        }
        // `common::f`, `f`, but not `Type::f`.
        let is_function = segments.len() == 1 || self.all.modules.contains_key(&segments[segments.len() - 2]) || segments[0] == "super" || segments[0] == "self";
        if is_function {
            let module = if segments.len() > 1 && self.all.modules.contains_key(&segments[segments.len() - 2]) { segments[segments.len() - 2].clone() } else { env.module.clone() };
            if let Some((module, f)) = self.all.function(&module, &last) {
                return Ok(self.a_function(&module, &f, args));
            }
        }
        for a in &args {
            self.outside(a);
            if let Closure(f, own) = a {
                self.call(&f.clone(), &own.clone(), vec![Unknown; f.inputs.len()]);
            }
        }
        Ok(Unknown)
    }

    /// What a closure, or a function, gives.
    fn apply(&mut self, f: &Value, args: Vec<Value>) -> Value {
        match f {
            Closure(c, own) => self.call(&c.clone(), &own.clone(), args),
            _ => Unknown,
        }
    }

    fn a_method(&mut self, m: &syn::ExprMethodCall, env: &mut Env) -> Flow<Value> {
        let on = self.value(&m.receiver, env)?;
        let name = m.method.to_string();
        // `map(String::from)` and the like are as nothing.
        let is_same = |e: &Expr| matches!(e, Expr::Path(p) if matches!(p.path.segments.last().unwrap().ident.to_string().as_str(), "from" | "to_string" | "to_owned" | "into" | "clone" | "as_str"));
        if matches!(name.as_str(), "map" | "map_or" | "and_then") && m.args.len() == 1 && is_same(&m.args[0]) {
            return Ok(on);
        }
        let args = self.all(&m.args, env)?;
        Ok(match (name.as_str(), &on, args.as_slice()) {
            ("to_string" | "into" | "to_owned" | "clone" | "as_str" | "as_ref" | "as_bytes" | "to_vec" | "unwrap" | "expect" | "iter" | "into_iter" | "iter_mut" | "cloned" | "copied" | "borrow" | "as_slice" | "into_bytes" | "into_owned" | "unwrap_or" | "unwrap_or_default" | "unwrap_or_else" | "as_deref" | "into_boxed_str" | "by_ref" | "peekable", _, _) => match (&on, args.as_slice()) {
                // A number which is not known has the one which it otherwise has.
                (Unknown, [v]) if name == "unwrap_or" => v.clone(),
                (Number(n), []) if name == "to_string" => Text(n.to_string()),
                _ => on,
            },
            ("replace" | "replacen", Text(t), [Text(a), Text(b), ..]) if !a.is_empty() => match args.get(2) {
                Some(Number(n)) => Text(t.replacen(a.as_str(), b, *n as usize)),
                _ => Text(t.replace(a.as_str(), b)),
            },
            // A folder or a name which is not known: the text stays, and `@` with it.
            ("replace" | "replacen", Text(t), _) => Text(t.clone()),
            ("trim", Text(t), _) => Text(t.trim().into()),
            ("trim_end", Text(t), _) => Text(t.trim_end().into()),
            ("trim_start", Text(t), _) => Text(t.trim_start().into()),
            ("trim_end_matches", Text(t), [Text(a)]) => Text(t.trim_end_matches(a.as_str()).into()),
            ("trim_start_matches", Text(t), [Text(a)]) => Text(t.trim_start_matches(a.as_str()).into()),
            ("strip_prefix", Text(t), [Text(a)]) => t.strip_prefix(a.as_str()).map_or(Unknown, |t| Text(t.into())),
            ("strip_suffix", Text(t), [Text(a)]) => t.strip_suffix(a.as_str()).map_or(Unknown, |t| Text(t.into())),
            ("to_uppercase" | "to_ascii_uppercase", Text(t), _) => Text(t.to_uppercase()),
            ("to_lowercase" | "to_ascii_lowercase", Text(t), _) => Text(t.to_lowercase()),
            ("repeat", Text(t), [Number(n)]) if (0..100_000).contains(n) => Text(t.repeat(*n as usize)),
            ("lines", Text(t), _) => List(t.lines().map(|l| Text(l.into())).collect()),
            ("chars", Text(t), _) => List(t.chars().map(|l| Text(l.into())).collect()),
            ("split_whitespace", Text(t), _) => List(t.split_whitespace().map(|l| Text(l.into())).collect()),
            ("split", Text(t), [Text(a)]) => List(t.split(a.as_str()).map(|l| Text(l.into())).collect()),
            ("split_once", Text(t), [Text(a)]) => t.split_once(a.as_str()).map_or(Unknown, |(a, b)| List(vec![Text(a.into()), Text(b.into())])),
            ("contains", Text(t), [Text(a)]) => Truth(t.contains(a.as_str())),
            ("starts_with", Text(t), [Text(a)]) => Truth(t.starts_with(a.as_str())),
            ("ends_with", Text(t), [Text(a)]) => Truth(t.ends_with(a.as_str())),
            ("is_empty", Text(t), _) => Truth(t.is_empty()),
            ("is_empty", List(t), _) => Truth(t.is_empty()),
            ("len", Text(t), _) => Number(t.len() as i128),
            ("len", List(t), _) => Number(t.len() as i128),
            ("push_str" | "push" | "extend" | "insert_str", _, [.., v]) => {
                let made = match (&on, v) {
                    (Text(t), Text(a)) if name == "insert_str" => match &args[0] {
                        Number(n) if t.is_char_boundary(*n as usize) => Text(format!("{}{a}{}", &t[..*n as usize], &t[*n as usize..])),
                        _ => Unknown,
                    },
                    (Text(t), Text(a)) => Text(format!("{t}{a}")),
                    (Text(t), List(a)) => match joined(a, "") {
                        Text(a) => Text(format!("{t}{a}")),
                        _ => Unknown,
                    },
                    (List(l), List(a)) if name == "extend" => List(l.iter().chain(a).cloned().collect()),
                    (List(l), a) if name == "push" => List(l.iter().cloned().chain([a.clone()]).collect()),
                    _ => Unknown,
                };
                self.assign(&m.receiver, made, env);
                Unknown
            }
            ("join" | "concat", List(all), _) => match args.first() {
                Some(Text(by)) => joined(all, by),
                None => joined(all, ""),
                _ => Unknown,
            },
            ("collect", List(all), _) => {
                let is_text = m.turbofish.as_ref().is_some_and(|t| matches!(t.args.first(), Some(syn::GenericArgument::Type(syn::Type::Path(p))) if p.path.is_ident("String")));
                if is_text { joined(all, "") } else { on }
            }
            ("enumerate", List(all), _) => List(all.iter().enumerate().map(|(i, v)| List(vec![Number(i as i128), v.clone()])).collect()),
            ("zip", List(all), [List(with)]) => List(all.iter().zip(with).map(|(a, b)| List(vec![a.clone(), b.clone()])).collect()),
            ("chain", List(all), [List(with)]) => List(all.iter().chain(with).cloned().collect()),
            ("rev", List(all), _) => List(all.iter().rev().cloned().collect()),
            ("skip", List(all), [Number(n)]) => List(all.iter().skip(*n as usize).cloned().collect()),
            ("take", List(all), [Number(n)]) => List(all.iter().take(*n as usize).cloned().collect()),
            ("first", List(all), _) => all.first().cloned().unwrap_or(Unknown),
            ("last", List(all), _) => all.last().cloned().unwrap_or(Unknown),
            ("map" | "for_each" | "filter_map", List(all), [f]) => List(all.clone().into_iter().map(|v| self.apply(f, vec![v])).collect()),
            ("flat_map", List(all), [f]) => {
                let made = all.clone().into_iter().flat_map(|v| match self.apply(f, vec![v]) {
                    List(all) => all,
                    v => vec![v],
                });
                List(made.collect())
            }
            ("filter", List(all), [f]) => {
                let mut kept = Vec::new();
                for v in all.clone() {
                    if !matches!(self.apply(f, vec![v.clone()]), Truth(false)) {
                        kept.push(v);
                    }
                }
                List(kept)
            }
            ("map", Text(_) | Unknown, [f]) => self.apply(f, vec![on.clone()]),
            // The names of files, in a folder which is where the program runs.
            ("join", _, [Text(file)]) => Text(format!("./{file}")),
            ("display" | "to_string_lossy" | "to_str", Text(_), _) => on,
            ("display" | "to_string_lossy" | "to_str", _, _) => Text(".".into()),
            _ => {
                // Something of another crate.
                self.outside(&on);
                for a in &args {
                    self.group(a);
                    self.outside(a);
                    if let Closure(f, own) = a {
                        self.call(&f.clone(), &own.clone(), vec![Unknown; f.inputs.len()]);
                    }
                }
                Unknown
            }
        })
    }
}

fn quoted(tokens: &proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    proc_macro2::TokenTree::Group(proc_macro2::Group::new(proc_macro2::Delimiter::Bracket, tokens.clone())).into()
}

fn equal(a: &Value, b: &Value) -> Option<bool> {
    match (a, b) {
        (Text(a), Text(b)) => Some(a == b),
        (Number(a), Number(b)) => Some(a == b),
        (Truth(a), Truth(b)) => Some(a == b),
        _ => None,
    }
}

fn shown(v: &Value) -> Option<String> {
    match v {
        Text(t) => Some(t.clone()),
        Number(n) => Some(n.to_string()),
        Truth(b) => Some(b.to_string()),
        _ => None,
    }
}

fn joined(all: &[Value], by: &str) -> Value {
    all.iter().map(shown).collect::<Option<Vec<_>>>().map_or(Unknown, |t| Text(t.join(by)))
}

/// `format!`, with width, fill and alignment; unknown if one of the values is.
fn formatted(format: &str, places: &[Value], lookup: &mut dyn FnMut(&str) -> Value) -> Value {
    let mut out = String::new();
    let mut rest = format;
    let mut next = 0;
    while let Some(i) = rest.find(['{', '}']) {
        out.push_str(&rest[..i]);
        let brace = rest.as_bytes()[i];
        rest = &rest[i + 1..];
        if rest.as_bytes().first() == Some(&brace) {
            out.push(brace as char);
            rest = &rest[1..];
            continue;
        }
        let Some((inside, after)) = rest.split_once('}') else { return Unknown };
        rest = after;
        let (name, spec) = inside.split_once(':').unwrap_or((inside, ""));
        let value = match name.trim() {
            "" => {
                next += 1;
                places.get(next - 1).cloned().unwrap_or(Unknown)
            }
            n if n.starts_with(|c: char| c.is_ascii_digit()) => n.parse().ok().and_then(|n: usize| places.get(n).cloned()).unwrap_or(Unknown),
            n => lookup(n),
        };
        let Some(text) = shown(&value) else { return Unknown };
        let Some(text) = padded(&text, spec, matches!(value, Number(_))) else { return Unknown };
        out.push_str(&text);
    }
    out.push_str(rest);
    Text(out)
}

fn padded(text: &str, spec: &str, is_number: bool) -> Option<String> {
    if spec.is_empty() {
        return Some(text.into());
    }
    let mut chars: Vec<char> = spec.chars().collect();
    let (mut fill, mut to) = (' ', if is_number { '>' } else { '<' });
    if chars.len() > 1 && "<>^".contains(chars[1]) {
        fill = chars[0];
        to = chars[1];
        chars.drain(..2);
    } else if "<>^".contains(chars[0]) {
        to = chars[0];
        chars.drain(..1);
    }
    if chars.first() == Some(&'0') && is_number {
        fill = '0';
    }
    let width: usize = chars.iter().collect::<String>().parse().ok()?;
    let more = width.saturating_sub(text.chars().count());
    let left = match to {
        '>' => more,
        '^' => more / 2,
        _ => 0,
    };
    let fill = |n| std::iter::repeat_n(fill, n).collect::<String>();
    Some(format!("{}{text}{}", fill(left), fill(more - left)))
}
