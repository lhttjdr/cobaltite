//! XPath 1.0 lexer and recursive descent parser.

use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Child,
    Descendant,
    DescendantOrSelf,
    Parent,
    Ancestor,
    AncestorOrSelf,
    FollowingSibling,
    PrecedingSibling,
    Following,
    Preceding,
    Attribute,
    Namespace,
    SelfAxis,
}

impl Axis {
    fn from_name(name: &str) -> Option<Axis> {
        Some(match name {
            "child" => Axis::Child,
            "descendant" => Axis::Descendant,
            "descendant-or-self" => Axis::DescendantOrSelf,
            "parent" => Axis::Parent,
            "ancestor" => Axis::Ancestor,
            "ancestor-or-self" => Axis::AncestorOrSelf,
            "following-sibling" => Axis::FollowingSibling,
            "preceding-sibling" => Axis::PrecedingSibling,
            "following" => Axis::Following,
            "preceding" => Axis::Preceding,
            "attribute" => Axis::Attribute,
            "namespace" => Axis::Namespace,
            "self" => Axis::SelfAxis,
            _ => return None,
        })
    }

    /// Jaxen's `DefaultLocationPath.isReverseAxis`.
    pub fn is_reverse(self) -> bool {
        matches!(self, Axis::Ancestor | Axis::AncestorOrSelf | Axis::Preceding | Axis::PrecedingSibling)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeTest {
    /// `prefix:*` or `*`.
    Wildcard(Option<String>),
    /// `prefix:local` or `local`.
    Name(Option<String>, String),
    Node,
    Text,
    Comment,
    ProcessingInstruction(Option<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub axis: Axis,
    pub test: NodeTest,
    pub predicates: Vec<Expr>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Union,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Negate(Box<Expr>),
    Literal(String),
    Number(f64),
    Variable(String),
    Call(String, Vec<Expr>),
    /// A primary expression with predicates.
    Filter(Box<Expr>, Vec<Expr>),
    /// A location path, optionally starting from a filter expression.
    Path { start: PathStart, steps: Vec<Step> },
}

#[derive(Clone, Debug, PartialEq)]
pub enum PathStart {
    /// Relative to the context node.
    Context,
    /// Starting at the document node (`/`).
    Root,
    /// Starting from the node-set of a filter expression.
    Filter(Box<Expr>),
}

// ---------------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    LParen,
    RParen,
    LBracket,
    RBracket,
    Dot,
    DotDot,
    At,
    Comma,
    ColonColon,
    Colon,
    Slash,
    SlashSlash,
    Pipe,
    Plus,
    Minus,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Star,
    Multiply,
    Dollar,
    Literal(String),
    Number(f64),
    Name(String),
    /// `and`, `or`, `mod`, `div` in operator position.
    OpName(String),
}

fn syntax(pos: usize, msg: impl Into<String>) -> Error {
    Error::Syntax { position: pos, message: msg.into() }
}

fn is_name_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || (!c.is_ascii() && !c.is_whitespace())
}

fn is_name_char(c: char) -> bool {
    is_name_start(c) || c.is_ascii_digit() || c == '-' || c == '.' || (!c.is_ascii() && !c.is_whitespace())
}

fn lex(input: &str) -> Result<Vec<(Tok, usize)>, Error> {
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let mut out: Vec<(Tok, usize)> = Vec::new();
    let mut i = 0;
    let peek = |i: usize| chars.get(i).map(|&(_, c)| c);
    while i < chars.len() {
        let (pos, c) = chars[i];
        if matches!(c, ' ' | '\t' | '\r' | '\n') {
            i += 1;
            continue;
        }
        // Whether the previous token makes this an operator position
        // (XPath 1.0, section 3.7).
        let operator_position = match out.last() {
            None => false,
            Some((t, _)) => !matches!(
                t,
                Tok::At
                    | Tok::ColonColon
                    | Tok::LParen
                    | Tok::LBracket
                    | Tok::Comma
                    | Tok::Slash
                    | Tok::SlashSlash
                    | Tok::Pipe
                    | Tok::Plus
                    | Tok::Minus
                    | Tok::Eq
                    | Tok::Ne
                    | Tok::Lt
                    | Tok::Le
                    | Tok::Gt
                    | Tok::Ge
                    | Tok::Multiply
                    | Tok::OpName(_)
                    | Tok::Dollar
                    | Tok::Colon
            ),
        };
        let tok = match c {
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            '[' => Tok::LBracket,
            ']' => Tok::RBracket,
            '@' => Tok::At,
            ',' => Tok::Comma,
            '|' => Tok::Pipe,
            '+' => Tok::Plus,
            '-' => Tok::Minus,
            '=' => Tok::Eq,
            '$' => Tok::Dollar,
            '*' => {
                if operator_position {
                    Tok::Multiply
                } else {
                    Tok::Star
                }
            }
            '!' => {
                if peek(i + 1) == Some('=') {
                    i += 1;
                    Tok::Ne
                } else {
                    return Err(syntax(pos, "unexpected '!'"));
                }
            }
            '<' => {
                if peek(i + 1) == Some('=') {
                    i += 1;
                    Tok::Le
                } else {
                    Tok::Lt
                }
            }
            '>' => {
                if peek(i + 1) == Some('=') {
                    i += 1;
                    Tok::Ge
                } else {
                    Tok::Gt
                }
            }
            '/' => {
                if peek(i + 1) == Some('/') {
                    i += 1;
                    Tok::SlashSlash
                } else {
                    Tok::Slash
                }
            }
            ':' => {
                if peek(i + 1) == Some(':') {
                    i += 1;
                    Tok::ColonColon
                } else {
                    Tok::Colon
                }
            }
            '"' | '\'' => {
                let mut j = i + 1;
                let mut s = String::new();
                loop {
                    match peek(j) {
                        None => return Err(syntax(pos, "unterminated string literal")),
                        Some(q) if q == c => break,
                        Some(ch) => s.push(ch),
                    }
                    j += 1;
                }
                i = j;
                Tok::Literal(s)
            }
            '.' if !peek(i + 1).is_some_and(|d| d.is_ascii_digit()) => {
                if peek(i + 1) == Some('.') {
                    i += 1;
                    Tok::DotDot
                } else {
                    Tok::Dot
                }
            }
            c if c.is_ascii_digit() || c == '.' => {
                let mut j = i;
                let mut s = String::new();
                while let Some(d) = peek(j).filter(|d| d.is_ascii_digit()) {
                    s.push(d);
                    j += 1;
                }
                if peek(j) == Some('.') {
                    s.push('.');
                    j += 1;
                    while let Some(d) = peek(j).filter(|d| d.is_ascii_digit()) {
                        s.push(d);
                        j += 1;
                    }
                }
                i = j - 1;
                let value: f64 = if s == "." { 0.0 } else { s.trim_end_matches('.').parse().unwrap_or(0.0) };
                Tok::Number(value)
            }
            c if is_name_start(c) => {
                let mut j = i;
                let mut s = String::new();
                while let Some(d) = peek(j).filter(|d| is_name_char(*d)) {
                    s.push(d);
                    j += 1;
                }
                i = j - 1;
                if operator_position && matches!(s.as_str(), "and" | "or" | "mod" | "div") {
                    Tok::OpName(s)
                } else {
                    Tok::Name(s)
                }
            }
            _ => return Err(syntax(pos, format!("unexpected character '{}'", c))),
        };
        out.push((tok, pos));
        i += 1;
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

pub fn parse(input: &str) -> Result<Expr, Error> {
    let tokens = lex(input)?;
    let mut p = Parser { tokens, pos: 0, end: input.len() };
    let e = p.expr()?;
    if p.pos < p.tokens.len() {
        return Err(syntax(p.offset(), "unexpected trailing input"));
    }
    Ok(e)
}

struct Parser {
    tokens: Vec<(Tok, usize)>,
    pos: usize,
    end: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos).map(|(t, _)| t)
    }

    fn peek_at(&self, n: usize) -> Option<&Tok> {
        self.tokens.get(self.pos + n).map(|(t, _)| t)
    }

    fn offset(&self) -> usize {
        self.tokens.get(self.pos).map(|(_, p)| *p).unwrap_or(self.end)
    }

    fn eat(&mut self, t: &Tok) -> bool {
        if self.peek() == Some(t) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, t: &Tok, what: &str) -> Result<(), Error> {
        if self.eat(t) {
            Ok(())
        } else {
            Err(syntax(self.offset(), format!("expected {}", what)))
        }
    }

    fn eat_opname(&mut self, name: &str) -> bool {
        if matches!(self.peek(), Some(Tok::OpName(n)) if n == name) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expr(&mut self) -> Result<Expr, Error> {
        let mut l = self.and_expr()?;
        while self.eat_opname("or") {
            let r = self.and_expr()?;
            l = Expr::Binary(BinOp::Or, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn and_expr(&mut self) -> Result<Expr, Error> {
        let mut l = self.equality()?;
        while self.eat_opname("and") {
            let r = self.equality()?;
            l = Expr::Binary(BinOp::And, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn equality(&mut self) -> Result<Expr, Error> {
        let mut l = self.relational()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Eq) => BinOp::Eq,
                Some(Tok::Ne) => BinOp::Ne,
                _ => return Ok(l),
            };
            self.pos += 1;
            let r = self.relational()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
    }

    fn relational(&mut self) -> Result<Expr, Error> {
        let mut l = self.additive()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Lt) => BinOp::Lt,
                Some(Tok::Le) => BinOp::Le,
                Some(Tok::Gt) => BinOp::Gt,
                Some(Tok::Ge) => BinOp::Ge,
                _ => return Ok(l),
            };
            self.pos += 1;
            let r = self.additive()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
    }

    fn additive(&mut self) -> Result<Expr, Error> {
        let mut l = self.multiplicative()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => BinOp::Add,
                Some(Tok::Minus) => BinOp::Sub,
                _ => return Ok(l),
            };
            self.pos += 1;
            let r = self.multiplicative()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
    }

    fn multiplicative(&mut self) -> Result<Expr, Error> {
        let mut l = self.unary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Multiply) => BinOp::Mul,
                Some(Tok::OpName(n)) if n == "div" => BinOp::Div,
                Some(Tok::OpName(n)) if n == "mod" => BinOp::Mod,
                _ => return Ok(l),
            };
            self.pos += 1;
            let r = self.unary()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        if self.eat(&Tok::Minus) {
            let e = self.unary()?;
            return Ok(Expr::Negate(Box::new(e)));
        }
        self.union()
    }

    fn union(&mut self) -> Result<Expr, Error> {
        let start = self.offset();
        let mut l = self.path_expr()?;
        while self.eat(&Tok::Pipe) {
            let r = self.path_expr()?;
            // Jaxen rejects unions over literals/numbers when parsing.
            for e in [&l, &r] {
                if matches!(e, Expr::Literal(_) | Expr::Number(_)) {
                    return Err(syntax(start, "Unions are only allowed over node-sets"));
                }
            }
            l = Expr::Binary(BinOp::Union, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn starts_filter(&self) -> bool {
        match self.peek() {
            Some(Tok::Dollar) | Some(Tok::LParen) | Some(Tok::Literal(_)) | Some(Tok::Number(_)) => true,
            Some(Tok::Name(n)) => {
                self.peek_at(1) == Some(&Tok::LParen)
                    && !matches!(n.as_str(), "node" | "text" | "comment" | "processing-instruction")
            }
            _ => false,
        }
    }

    fn path_expr(&mut self) -> Result<Expr, Error> {
        if self.starts_filter() {
            let primary = self.primary()?;
            let preds = self.predicates()?;
            let filter = if preds.is_empty() { primary } else { Expr::Filter(Box::new(primary), preds) };
            let mut steps = Vec::new();
            match self.peek() {
                Some(Tok::Slash) => {
                    self.pos += 1;
                    self.relative_path(&mut steps)?;
                }
                Some(Tok::SlashSlash) => {
                    self.pos += 1;
                    steps.push(descendant_or_self());
                    self.relative_path(&mut steps)?;
                }
                _ => return Ok(filter),
            }
            return Ok(Expr::Path { start: PathStart::Filter(Box::new(filter)), steps });
        }
        self.location_path()
    }

    fn location_path(&mut self) -> Result<Expr, Error> {
        let mut steps = Vec::new();
        match self.peek() {
            Some(Tok::Slash) => {
                self.pos += 1;
                if self.starts_step() {
                    self.relative_path(&mut steps)?;
                }
                Ok(Expr::Path { start: PathStart::Root, steps })
            }
            Some(Tok::SlashSlash) => {
                self.pos += 1;
                steps.push(descendant_or_self());
                self.relative_path(&mut steps)?;
                Ok(Expr::Path { start: PathStart::Root, steps })
            }
            _ => {
                self.relative_path(&mut steps)?;
                Ok(Expr::Path { start: PathStart::Context, steps })
            }
        }
    }

    fn starts_step(&self) -> bool {
        matches!(
            self.peek(),
            Some(Tok::Dot) | Some(Tok::DotDot) | Some(Tok::At) | Some(Tok::Star) | Some(Tok::Name(_))
        )
    }

    fn relative_path(&mut self, steps: &mut Vec<Step>) -> Result<(), Error> {
        steps.push(self.step()?);
        loop {
            match self.peek() {
                Some(Tok::Slash) => {
                    self.pos += 1;
                    steps.push(self.step()?);
                }
                Some(Tok::SlashSlash) => {
                    self.pos += 1;
                    steps.push(descendant_or_self());
                    steps.push(self.step()?);
                }
                _ => return Ok(()),
            }
        }
    }

    fn step(&mut self) -> Result<Step, Error> {
        if self.eat(&Tok::Dot) {
            return Ok(Step { axis: Axis::SelfAxis, test: NodeTest::Node, predicates: vec![] });
        }
        if self.eat(&Tok::DotDot) {
            return Ok(Step { axis: Axis::Parent, test: NodeTest::Node, predicates: vec![] });
        }
        let axis = if self.eat(&Tok::At) {
            Axis::Attribute
        } else if let (Some(Tok::Name(n)), Some(Tok::ColonColon)) = (self.peek(), self.peek_at(1)) {
            let axis = Axis::from_name(n).ok_or_else(|| syntax(self.offset(), format!("unknown axis '{}'", n)))?;
            self.pos += 2;
            axis
        } else {
            Axis::Child
        };
        let test = self.node_test()?;
        let predicates = self.predicates()?;
        Ok(Step { axis, test, predicates })
    }

    fn node_test(&mut self) -> Result<NodeTest, Error> {
        let offset = self.offset();
        match self.peek().cloned() {
            Some(Tok::Star) => {
                self.pos += 1;
                Ok(NodeTest::Wildcard(None))
            }
            Some(Tok::Name(n)) => {
                self.pos += 1;
                if self.peek() == Some(&Tok::LParen) {
                    self.pos += 1;
                    let test = match n.as_str() {
                        "node" => NodeTest::Node,
                        "text" => NodeTest::Text,
                        "comment" => NodeTest::Comment,
                        "processing-instruction" => {
                            if let Some(Tok::Literal(l)) = self.peek().cloned() {
                                self.pos += 1;
                                NodeTest::ProcessingInstruction(Some(l))
                            } else {
                                NodeTest::ProcessingInstruction(None)
                            }
                        }
                        _ => return Err(syntax(offset, format!("unexpected function call '{}' in step", n))),
                    };
                    self.expect(&Tok::RParen, "')'")?;
                    return Ok(test);
                }
                if self.peek() == Some(&Tok::Colon) {
                    self.pos += 1;
                    return match self.peek().cloned() {
                        Some(Tok::Star) => {
                            self.pos += 1;
                            Ok(NodeTest::Wildcard(Some(n)))
                        }
                        Some(Tok::Name(local)) => {
                            self.pos += 1;
                            Ok(NodeTest::Name(Some(n), local))
                        }
                        _ => Err(syntax(self.offset(), "expected local name after ':'")),
                    };
                }
                Ok(NodeTest::Name(None, n))
            }
            _ => Err(syntax(offset, "expected a node test")),
        }
    }

    fn predicates(&mut self) -> Result<Vec<Expr>, Error> {
        let mut preds = Vec::new();
        while self.eat(&Tok::LBracket) {
            preds.push(self.expr()?);
            self.expect(&Tok::RBracket, "']'")?;
        }
        Ok(preds)
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        let offset = self.offset();
        match self.peek().cloned() {
            Some(Tok::Dollar) => {
                self.pos += 1;
                match self.peek().cloned() {
                    Some(Tok::Name(n)) => {
                        self.pos += 1;
                        if self.eat(&Tok::Colon) {
                            if let Some(Tok::Name(local)) = self.peek().cloned() {
                                self.pos += 1;
                                return Ok(Expr::Variable(format!("{}:{}", n, local)));
                            }
                            return Err(syntax(self.offset(), "expected variable name"));
                        }
                        Ok(Expr::Variable(n))
                    }
                    _ => Err(syntax(self.offset(), "expected variable name")),
                }
            }
            Some(Tok::LParen) => {
                self.pos += 1;
                let e = self.expr()?;
                self.expect(&Tok::RParen, "')'")?;
                Ok(e)
            }
            Some(Tok::Literal(s)) => {
                self.pos += 1;
                Ok(Expr::Literal(s))
            }
            Some(Tok::Number(n)) => {
                self.pos += 1;
                Ok(Expr::Number(n))
            }
            Some(Tok::Name(n)) => {
                self.pos += 1;
                self.expect(&Tok::LParen, "'('")?;
                let mut args = Vec::new();
                if !self.eat(&Tok::RParen) {
                    loop {
                        args.push(self.expr()?);
                        if self.eat(&Tok::RParen) {
                            break;
                        }
                        self.expect(&Tok::Comma, "',' or ')'")?;
                    }
                }
                Ok(Expr::Call(n, args))
            }
            _ => Err(syntax(offset, "expected an expression")),
        }
    }
}

fn descendant_or_self() -> Step {
    Step { axis: Axis::DescendantOrSelf, test: NodeTest::Node, predicates: vec![] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_forms() {
        for e in [
            "count(//statement)",
            ".//nested_rule",
            "identifier[1]",
            "begin/number",
            "//a[@b = 'c' and not(d)]/e | //f",
            "-1 - -2 * 3 div 4 mod 5",
            "child::*/descendant-or-self::node()/@x",
            "(//x)[2]/y",
            "processing-instruction('x')",
            "$v:x",
            "a:b/c:*",
            "*[* * *]",
            "div div div",
        ] {
            parse(e).unwrap_or_else(|err| panic!("{}: {:?}", e, err));
        }
    }

    #[test]
    fn rejects_bad_input() {
        for e in ["foo(", "//*[", "1 +", "'x' | //y", "a/", "@", "!x", "'abc", "foo::bar"] {
            assert!(parse(e).is_err(), "{}", e);
        }
    }

    #[test]
    fn star_and_operator_names() {
        assert_eq!(
            parse("div div div").unwrap(),
            Expr::Binary(
                BinOp::Div,
                Box::new(Expr::Path {
                    start: PathStart::Context,
                    steps: vec![Step { axis: Axis::Child, test: NodeTest::Name(None, "div".into()), predicates: vec![] }]
                }),
                Box::new(Expr::Path {
                    start: PathStart::Context,
                    steps: vec![Step { axis: Axis::Child, test: NodeTest::Name(None, "div".into()), predicates: vec![] }]
                }),
            )
        );
    }
}
