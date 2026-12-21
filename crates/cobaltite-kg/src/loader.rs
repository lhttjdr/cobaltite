//! Turns a parsed `.kg` file into grammar rules ([`Expr`] bodies), which can
//! be registered in a [`GrammarsBuilder`] at runtime.
//!
//! Follows `koopa.dsl.kg.generator.Generation` and its `grammar.template`:
//! each template definition maps onto the `cobaltite_core::grammar::dsl`
//! constructor of the same name. The code generator (`kgg`) is built on top
//! of this, by printing the resulting expressions.

use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::data::{Access, Tag};
use cobaltite_core::grammar::dsl::*;
use cobaltite_core::grammar::{Expr, Gid, GrammarsBuilder, Visibility};
use cobaltite_core::trees::Tree;

use crate::grammar::SCOPE_SEPARATOR;

const PART_NAMES: &[&str] = &[
    "sequence",
    "only",
    "except",
    "access",
    "as",
    "star",
    "plus",
    "permutation",
    "dispatched",
    "nested",
    "optional",
    "skipping",
    "negation",
    "lookahead",
    "noskip",
    "tagged",
    "ranged",
    "identifier",
    "scoped_identifier",
    "literal",
    "number",
    "quoted_literal",
    "any",
    "dot",
    "return_value",
    "before",
    "upto",
    "balancing",
    "pair",
    "balanced",
    "unbalanced",
    "closure",
    "todo",
    "notempty",
    "postfix",
];

/// Atoms which may take a `*` or `+` (KG `repeatable`).
const REPEATABLE: &[&str] = &[
    "permutation",
    "dispatched",
    "nested",
    "optional",
    "scoped_identifier",
    "identifier",
    "literal",
    "number",
    "quoted_literal",
    "any",
    "dot",
];

/// An error while loading a grammar, with its location.
#[derive(Debug, Clone)]
pub struct LoadError {
    /// The grammar file (or resource) name.
    pub source: String,
    /// Line of the offending construct, if known (1-based).
    pub line: i32,
    /// The rule being processed, if any.
    pub rule: Option<String>,
    pub message: String,
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.source)?;
        if self.line > 0 {
            write!(f, ":{}", self.line)?;
        }
        if let Some(rule) = &self.rule {
            write!(f, " (rule {})", rule)?;
        }
        write!(f, ": {}", self.message)
    }
}

impl std::error::Error for LoadError {}

/// One rule definition of a grammar file.
pub struct RuleDef {
    /// Fully qualified name (`outer$inner` for nested rules); the key under
    /// which the rule is registered.
    pub qualified: String,
    /// The local name, used for tree nodes.
    pub name: String,
    pub visibility: Visibility,
    pub allow_keywords: bool,
    /// Its body is another choice for the rule which is already there.
    pub adds: bool,
    pub line: u32,
    pub body: Expr,
}

/// The contents of a grammar file.
pub struct GrammarDef {
    pub name: String,
    pub extends: Option<String>,
    pub rules: Vec<RuleDef>,
}

impl GrammarDef {
    /// Lays another grammar over this one: its rules replace those of the same
    /// name, and what they add to a rule is tried before what that has itself.
    /// `source` is the name of its file.
    pub fn lay_over(&mut self, source: &str, over: GrammarDef) -> Result<(), LoadError> {
        for r in over.rules {
            let old = self.rules.iter_mut().find(|o| o.qualified == r.qualified);
            match old {
                Some(old) if r.adds => {
                    let before = std::mem::replace(&mut old.body, Expr::Eof);
                    old.body = choice(vec![r.body, before]);
                }
                Some(old) => *old = r,
                None if r.adds => {
                    let message = format!("there is no rule {} in {} to extend", r.qualified, self.name);
                    return Err(LoadError { source: source.into(), line: r.line as _, rule: Some(r.qualified), message });
                }
                None => self.rules.push(r),
            }
        }
        Ok(())
    }

    /// Adds (or overrides) all rules in grammar `g`.
    pub fn define(&self, b: &mut GrammarsBuilder, g: Gid) {
        for r in &self.rules {
            b.rule(g, &r.qualified, &r.name, r.visibility, r.allow_keywords, r.body.clone());
        }
    }
}

fn is_part(t: &Tree) -> bool {
    t.name().map(|n| PART_NAMES.contains(&n)).unwrap_or(false)
}

fn parts(t: &Tree) -> Vec<Rc<Tree>> {
    t.children().into_iter().filter(|c| is_part(c)).collect()
}

fn unescaped(s: &str) -> &str {
    s.strip_prefix('`').unwrap_or(s)
}

fn unquoted(s: &str) -> &str {
    if (s.starts_with('"') || s.starts_with('\'')) && s.len() >= 2 {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

struct Walker<'a> {
    source: &'a str,
    rule: Option<String>,
}

impl Walker<'_> {
    fn err(&self, at: &Tree, message: impl Into<String>) -> LoadError {
        LoadError { source: self.source.to_string(), line: at.line(), rule: self.rule.clone(), message: message.into() }
    }

    fn rule(&mut self, rule: &Rc<Tree>) -> Result<RuleDef, LoadError> {
        let name = self.rule_name(rule)?;
        let qualified = self.fully_qualified_rule_name(rule)?;
        self.rule = Some(qualified.clone());
        let allow_keywords = rule.child_named("nokeywords").is_none();
        let visibility = if rule.descendant(&["modifier", "private"]).is_some() {
            Visibility::Private
        } else if rule.descendant(&["modifier", "hiding"]).is_some() {
            Visibility::Hiding
        } else {
            Visibility::Public
        };
        let adds = rule.child_named("extend").is_some();
        if adds && (rule.child_named("modifier").is_some() || !allow_keywords) {
            return Err(self.err(rule, "a rule which extends another one cannot have modifiers: it keeps those of that one"));
        }
        let seq = rule.child_named("sequence").ok_or_else(|| self.err(rule, "rule has no body"))?;
        let body = self.part(&seq)?;
        Ok(RuleDef { qualified, name, visibility, allow_keywords, adds, line: rule.line() as u32, body })
    }

    /// `addPart`.
    fn part(&self, part: &Rc<Tree>) -> Result<Expr, LoadError> {
        let name = part.name().unwrap_or("");
        if (name == "sequence" || name == "nested") && parts(part).len() == 1 {
            return self.first_part(part);
        }
        Ok(match name {
            "sequence" => seq(self.all_parts(part)?),
            "only" | "except" => {
                let dialects: Vec<String> = part.children_named("dialect").iter().map(|d| d.all_text()).collect();
                let dialects: Vec<&str> = dialects.iter().map(String::as_str).collect();
                let mark = if name == "only" { only } else { except };
                mark(&dialects, self.last_part(part)?)
            }
            "access" => {
                let mode = part.child_named("mode").map(|m| m.all_text()).unwrap_or_default();
                let mode = Access::ALL.into_iter().find(|a| a.name() == mode).ok_or_else(|| self.err(part, "unknown mark"))?;
                access(mode, self.last_part(part)?)
            }
            "star" => star(self.first_part(part)?),
            "plus" => plus(self.first_part(part)?),
            "identifier" => r(&self.fully_qualified_identifier(part)?),
            "scoped_identifier" => {
                let ids = part.children_named("identifier");
                if ids.len() < 2 {
                    return Err(self.err(part, format!("bad scoped identifier: {}", part.all_text())));
                }
                ext(unescaped(&ids[0].all_text()), unescaped(&ids[1].all_text()))
            }
            "literal" => keyword(&part.all_text()),
            "quoted_literal" => literal(unquoted(&part.all_text())),
            "number" => number(&part.all_text()),
            "dot" => literal("."),
            "any" => any(),
            "nested" => choice(self.all_parts(part)?),
            "optional" => optional(self.all_parts(part)?),
            "permutation" => permuted(self.all_parts(part)?),
            "as" => {
                let id = part.child_named("identifier").ok_or_else(|| self.err(part, "`as` without identifier"))?;
                as_(unescaped(&id.all_text()), self.last_part(part)?)
            }
            "skipping" => skipto(self.single(part)?),
            "before" => {
                let [target, limiter] = self.two(part)?;
                limited(target, limiter)
            }
            "upto" => {
                let [target, limiter] = self.two(part)?;
                upto(target, limiter)
            }
            "negation" => not(self.first_part(part)?),
            "lookahead" => at(self.first_part(part)?),
            "dispatched" => {
                let mut entries = Vec::new();
                for d in part.children_named("dispatch") {
                    let lit = d.child_named("literal").ok_or_else(|| self.err(&d, "dispatch without literal"))?;
                    let seq = d.child_named("sequence").ok_or_else(|| self.err(&d, "dispatch without sequence"))?;
                    let text: String = lit.tokens().iter().map(|t| t.text()).collect();
                    entries.push((Arc::<str>::from(text), self.part(&seq)?));
                }
                Expr::Dispatched(entries)
            }
            "tagged" => {
                let n = part.child_named("name").ok_or_else(|| self.err(part, "tag without name"))?;
                let text = n.all_text();
                tagged(Tag::from_name(&text).ok_or_else(|| self.err(part, format!("unknown tag @{}", text)))?)
            }
            "ranged" => {
                let bound = |which: &str| -> Result<i32, LoadError> {
                    match part.descendant(&[which, "number"]) {
                        Some(n) => n.all_text().parse().map_err(|_| self.err(part, "bad range bound")),
                        None => Ok(-1),
                    }
                };
                ranged(bound("begin")?, bound("end")?)
            }
            "noskip" => noskip(self.all_parts(part)?),
            "balancing" => {
                let all = self.all_parts(part)?;
                if all.len() < 3 || all.len() % 2 == 0 {
                    return Err(self.err(part, "balancing needs pairs of open/close and a target"));
                }
                balancing(all)
            }
            "balanced" => nested(self.single(part)?),
            "unbalanced" => not_nested(self.single(part)?),
            "notempty" => not_empty(self.single(part)?),
            "todo" => todo(),
            "postfix" => self.postfix(part)?,
            other => return Err(self.err(part, format!("don't know how to handle `{}`", other))),
        })
    }

    /// An atom with an optional postfix operator (see the `part` helper of
    /// the KG grammar).
    fn postfix(&self, part: &Rc<Tree>) -> Result<Expr, LoadError> {
        let ps = parts(part);
        let atom = ps.first().ok_or_else(|| self.err(part, "missing part"))?;
        let Some(op) = ps.get(1) else { return self.part_or_splice(atom) };
        let op_name = op.name().unwrap_or("");
        let atom_name = atom.name().unwrap_or("");
        if (op_name == "star" || op_name == "plus") && !REPEATABLE.contains(&atom_name) {
            return Err(self.err(op, format!("`{}` cannot be repeated", atom_name)));
        }
        let closure = || {
            let c = op.child_named("closure").ok_or_else(|| self.err(op, "missing closure"))?;
            self.single(&c)
        };
        Ok(match op_name {
            "star" => star(self.part(atom)?),
            "plus" => plus(self.part(atom)?),
            "before" => limited(self.part(atom)?, closure()?),
            "upto" => upto(self.part(atom)?, closure()?),
            other => return Err(self.err(op, format!("unknown postfix operator `{}`", other))),
        })
    }

    /// `all_part`, flattening `pair` and `closure` which just splice their
    /// own parts in (as the Java template does).
    fn all_parts(&self, node: &Rc<Tree>) -> Result<Vec<Expr>, LoadError> {
        let mut out = Vec::new();
        for c in parts(node) {
            match c.name() {
                Some("pair") | Some("closure") => out.extend(self.all_parts(&c)?),
                _ => out.push(self.part(&c)?),
            }
        }
        Ok(out)
    }

    fn two(&self, node: &Rc<Tree>) -> Result<[Expr; 2], LoadError> {
        let all = self.all_parts(node)?;
        <[Expr; 2]>::try_from(all).map_err(|v| self.err(node, format!("expected 2 parts, got {}", v.len())))
    }

    fn single(&self, node: &Rc<Tree>) -> Result<Expr, LoadError> {
        Ok(seq(self.all_parts(node)?))
    }

    fn first_part(&self, node: &Rc<Tree>) -> Result<Expr, LoadError> {
        let p = parts(node).into_iter().next().ok_or_else(|| self.err(node, "missing part"))?;
        self.part_or_splice(&p)
    }

    fn last_part(&self, node: &Rc<Tree>) -> Result<Expr, LoadError> {
        let p = parts(node).into_iter().last().ok_or_else(|| self.err(node, "missing part"))?;
        self.part_or_splice(&p)
    }

    fn part_or_splice(&self, p: &Rc<Tree>) -> Result<Expr, LoadError> {
        match p.name() {
            Some("pair") | Some("closure") => self.single(p),
            _ => self.part(p),
        }
    }

    fn rule_name(&self, rule: &Rc<Tree>) -> Result<String, LoadError> {
        let id = rule.child_named("identifier").ok_or_else(|| self.err(rule, "rule without identifier"))?;
        Ok(unescaped(&id.all_text()).to_string())
    }

    fn fully_qualified_rule_name(&self, rule: &Rc<Tree>) -> Result<String, LoadError> {
        let local = self.rule_name(rule)?;
        match rule.parent() {
            Some(p) if p.is_node_named("rule") || p.is_node_named("nested_rule") => {
                Ok(format!("{}{}{}", self.fully_qualified_rule_name(&p)?, SCOPE_SEPARATOR, local))
            }
            _ => Ok(local),
        }
    }

    fn fully_qualified_identifier(&self, identifier: &Rc<Tree>) -> Result<String, LoadError> {
        let name = identifier.all_text();
        let mut rule = owning_scope(identifier);
        while let Some(r) = rule {
            for nested in r.children_named("nested_rule") {
                if let Some(id) = nested.child_named("identifier") {
                    if id.all_text() == name {
                        return self.fully_qualified_rule_name(&nested);
                    }
                }
            }
            rule = owning_scope(&r);
        }
        Ok(unescaped(&name).to_string())
    }
}

fn descendants_named(t: &Rc<Tree>, name: &str) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    fn walk(t: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
        for c in t.children() {
            if c.is_node_named(name) {
                out.push(c.clone());
            }
            walk(&c, name, out);
        }
    }
    walk(t, name, &mut out);
    out
}

fn owning_scope(item: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut p = item.parent();
    while let Some(t) = p {
        if t.is_node_named("rule") || t.is_node_named("nested_rule") {
            return Some(t);
        }
        p = t.parent();
    }
    None
}

/// Converts the syntax tree of a `.kg` file into its rule definitions.
pub fn grammar_def(source: &str, ast: &Rc<Tree>) -> Result<GrammarDef, LoadError> {
    let mut w = Walker { source, rule: None };
    if !ast.is_node_named("grammar") {
        return Err(w.err(ast, "was expecting a syntax tree for a Koopa grammar"));
    }
    let name = ast
        .descendant(&["header", "grammar_name", "name"])
        .map(|t| t.all_text())
        .ok_or_else(|| w.err(ast, "grammar has no name"))?;
    let extends = ast.descendant(&["header", "extends", "name"]).map(|t| t.all_text());
    let mut rules = Vec::new();
    for rule in ast.children_named("rule") {
        rules.push(w.rule(&rule)?);
        for nested in descendants_named(&rule, "nested_rule") {
            rules.push(w.rule(&nested)?);
        }
    }
    Ok(GrammarDef { name, extends, rules })
}
