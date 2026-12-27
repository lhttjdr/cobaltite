//! The syntax of a block, by the diagrams of LR 23, ch. 14 ("Block", "Assignment Statement",
//! "Scalar Variable Declaration", "Constant Declaration", "NULL Statement", "Expression"), and the
//! precedence of the operators of Table 3-3 (3-30). What a later unit does is not parsed yet: it is
//! [`Unparsed::NotYet`], which is refused, so that nothing is taken which SQL.kg does not take.

use crate::ast::*;
use crate::lexer::{tokens, Kind, Token};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unparsed {
    /// A syntax error, as Oracle reports it: PLS-n and its message, where it is.
    Syntax { at: Pos, pls: u32, message: String },
    /// What this interpreter does not do yet.
    NotYet { at: Pos, what: String },
}

/// What PLS-00103 expects after a label which no statement follows (measured: `<<x>> END`).
const AFTER_LABEL: &str = "( begin case declare exit for goto if loop mod null raise\n   return select update while with <an identifier>\n   <a double-quoted delimited-identifier> <a bind variable> <<\n   continue close current delete fetch lock insert open rollback\n   savepoint set sql execute commit forall merge pipe purge\n   json_object";

/// The words which begin a statement of a later unit, and what it is.
const LATER_STATEMENTS: &[(&str, &str)] = &[
    ("PIPE", "the PIPE ROW statement"),
];

/// The words which begin a statement of static SQL (LR 23, 7.1.1).
const SQL_STATEMENTS: &[(&str, SqlKind)] = &[
    ("SELECT", SqlKind::Select),
    ("INSERT", SqlKind::Insert),
    ("UPDATE", SqlKind::Update),
    ("DELETE", SqlKind::Delete),
    ("MERGE", SqlKind::Merge),
    ("COMMIT", SqlKind::Commit),
    ("ROLLBACK", SqlKind::Rollback),
    ("SAVEPOINT", SqlKind::Savepoint),
    ("WITH", SqlKind::Select),
    ("LOCK", SqlKind::LockTable),
    ("SET", SqlKind::SetTransaction),
];

/// The words which begin a declaration of a later unit.
const LATER_DECLARATIONS: &[(&str, &str)] = &[
    ("SUBTYPE", "subtypes"),
];

struct Parser<'v> {
    tokens: Vec<Token>,
    at: usize,
    reserved: &'v [&'v str],
}

type Parsed<T> = Result<T, Unparsed>;

/// The text of a token as Oracle names it in PLS-00103.
fn shown(k: &Kind) -> String {
    match k {
        Kind::Word(w) => w.clone(),
        Kind::Quoted(w) => format!("\"{w}\""),
        Kind::Number(n) => n.clone(),
        Kind::Text { value, .. } => format!("'{}'", value.replace('\'', "''")),
        Kind::Bind(b) => format!(":{b}"),
        Kind::Symbol(s) => s.to_string(),
        Kind::End => "end-of-file".into(),
    }
}

impl<'v> Parser<'v> {
    fn peek(&self) -> &Token {
        &self.tokens[self.at]
    }

    fn peek_at(&self, n: usize) -> &Kind {
        &self.tokens[(self.at + n).min(self.tokens.len() - 1)].kind
    }

    fn bump(&mut self) -> Token {
        let t = self.tokens[self.at].clone();
        if self.at + 1 < self.tokens.len() {
            self.at += 1;
        }
        t
    }

    fn is_word(&self, w: &str) -> bool {
        matches!(&self.peek().kind, Kind::Word(x) if x == w)
    }

    fn is_symbol(&self, s: &str) -> bool {
        self.peek().kind == Kind::Symbol(match_symbol(s))
    }

    fn eat_word(&mut self, w: &str) -> bool {
        let yes = self.is_word(w);
        if yes {
            self.bump();
        }
        yes
    }

    fn eat_symbol(&mut self, s: &str) -> bool {
        let yes = self.is_symbol(s);
        if yes {
            self.bump();
        }
        yes
    }

    /// PLS-00103 at the next token.
    fn unexpected<T>(&self, expecting: &str) -> Parsed<T> {
        let t = self.peek();
        Err(Unparsed::Syntax {
            at: t.at,
            pls: 103,
            message: format!("Encountered the symbol \"{}\" when expecting one of the following:\n\n   {expecting}", shown(&t.kind)),
        })
    }

    fn word(&mut self, w: &str) -> Parsed<()> {
        if self.eat_word(w) {
            Ok(())
        } else {
            self.unexpected(&w.to_lowercase())
        }
    }

    fn symbol(&mut self, s: &str) -> Parsed<()> {
        if self.eat_symbol(s) {
            Ok(())
        } else {
            self.unexpected(s)
        }
    }

    fn not_yet<T>(&self, what: &str) -> Parsed<T> {
        Err(Unparsed::NotYet { at: self.peek().at, what: what.into() })
    }

    /// An identifier: ordinary, which is no reserved word, or quoted (3-7, 3-8).
    fn name(&mut self) -> Parsed<Name> {
        let t = self.peek().clone();
        match t.kind {
            Kind::Word(w) if !self.reserved.contains(&w.as_str()) => {
                self.bump();
                Ok(Name { text: w, at: t.at })
            }
            Kind::Quoted(w) => {
                self.bump();
                Ok(Name { text: w, at: t.at })
            }
            _ => self.unexpected("<an identifier> <a double-quoted delimited-identifier>"),
        }
    }

    fn is_name(&self) -> bool {
        match &self.peek().kind {
            Kind::Word(w) => !self.reserved.contains(&w.as_str()),
            Kind::Quoted(_) => true,
            _ => false,
        }
    }

    /// plsql_block: labels, the declare section and the body.
    fn block(&mut self, labels: Vec<Name>) -> Parsed<Block> {
        let at = self.peek().at;
        let declarations = if self.eat_word("DECLARE") { self.declarations()? } else { Vec::new() };
        self.word("BEGIN")?;
        let body = self.statements(&["EXCEPTION", "END"])?;
        let mut handlers = Vec::new();
        if self.eat_word("EXCEPTION") {
            if !self.is_word("WHEN") {
                return self.not_yet("an EXCEPTION part without a handler, whose error was not measured");
            }
            while self.is_word("WHEN") {
                handlers.push(self.handler()?);
            }
        }
        self.word("END")?;
        // END may be followed by the label of the block (ch. 14, "Block").
        if self.is_name() {
            self.name()?;
        }
        Ok(Block { labels, declarations, body, handlers, at })
    }

    /// A name with the names before its dots.
    fn dotted(&mut self) -> Parsed<Vec<Name>> {
        let mut name = vec![self.name()?];
        while self.eat_symbol(".") {
            name.push(self.name()?);
        }
        Ok(name)
    }

    /// WHEN exception [OR exception]... THEN statements, or WHEN OTHERS THEN statements (LR 23,
    /// ch. 14, "Exception Handler"). OTHERS with other choices is parsed, as Oracle tells it as
    /// PLS-00369 when it compiles (measured).
    fn handler(&mut self) -> Parsed<Handler> {
        let at = self.peek().at;
        self.word("WHEN")?;
        let mut choices = Vec::new();
        let mut others = false;
        loop {
            if self.eat_word("OTHERS") {
                others = true;
            } else {
                choices.push(self.dotted()?);
            }
            if !self.eat_word("OR") {
                break;
            }
        }
        let then = self.peek().at;
        self.word("THEN")?;
        let body = self.sequence(then, &["WHEN", "END"])?;
        Ok(Handler { choices, others, body, at })
    }

    /// Statements until one of these words.
    fn statements(&mut self, until: &[&str]) -> Parsed<Vec<Statement>> {
        let mut out = Vec::new();
        loop {
            if until.iter().any(|w| self.is_word(w)) {
                if out.is_empty() {
                    // A body has at least one statement (ch. 14, "Block": body).
                    return self.unexpected("begin case declare exit for goto if loop mod null pragma raise return select update while with <an identifier>");
                }
                return Ok(out);
            }
            out.push(self.statement()?);
        }
    }

    /// The declarations of a DECLARE section, or of a subprogram, until BEGIN: the items
    /// (variables, types, exceptions and pragmas) first, and the subprograms after them (measured:
    /// a variable, a type or an exception after a subprogram is PLS-00103, which expects "begin
    /// function pragma procedure").
    fn declarations(&mut self) -> Parsed<Vec<Declaration>> {
        let mut out = Vec::new();
        let mut subprogram = false;
        while !self.is_word("BEGIN") {
            let is_subprogram = self.is_word("PROCEDURE") || self.is_word("FUNCTION");
            if !is_subprogram && subprogram && !self.is_word("PRAGMA") {
                return self.unexpected("begin function pragma procedure");
            }
            if is_subprogram {
                subprogram = true;
                out.push(Declaration::Subprogram(self.subprogram()?));
            } else {
                out.push(self.declaration()?);
            }
        }
        Ok(out)
    }

    /// PROCEDURE or FUNCTION (LR 23, ch. 8, "Subprogram Declaration"; "Forward Declaration",
    /// "Subprogram Body"): its parameters with their modes, IN, OUT and IN OUT, its RETURN type for
    /// a FUNCTION, and its body after IS or AS, whose END may name it again (PLS-00113).
    fn subprogram(&mut self) -> Parsed<Subprogram> {
        let at = self.peek().at;
        let kind = if self.eat_word("PROCEDURE") {
            SubprogramKind::Procedure
        } else if self.eat_word("FUNCTION") {
            SubprogramKind::Function
        } else {
            return self.unexpected("function procedure");
        };
        let name = self.name()?;
        let mut parameters = Vec::new();
        if self.eat_symbol("(") && !self.eat_symbol(")") {
            loop {
                let pat = self.peek().at;
                let pname = self.name()?;
                let mode = if self.eat_word("IN") {
                    if self.eat_word("OUT") {
                        ParameterMode::InOut
                    } else {
                        ParameterMode::In
                    }
                } else if self.eat_word("OUT") {
                    ParameterMode::Out
                } else {
                    ParameterMode::In
                };
                if self.is_word("NOCOPY") {
                    return self.not_yet("NOCOPY parameters");
                }
                let data_type = self.data_type()?;
                let value = if self.eat_symbol(":=") || self.eat_word("DEFAULT") { Some(self.expression()?) } else { None };
                parameters.push(Parameter { name: pname, mode, data_type, value, at: pat });
                if !self.eat_symbol(",") {
                    break;
                }
            }
            self.symbol(")")?;
        }
        let return_type = if kind == SubprogramKind::Function {
            self.word("RETURN")?;
            Some(self.data_type()?)
        } else {
            None
        };
        if self.eat_symbol(";") {
            return Ok(Subprogram { kind, name, parameters, return_type, declarations: Vec::new(), body: Vec::new(), handlers: Vec::new(), at, forward: true, stored: false, package: None, sql_scope: 0 });
        }
        if !(self.eat_word("IS") || self.eat_word("AS")) {
            return self.not_yet("this form of subprogram declaration");
        }
        let declarations = self.declarations()?;
        self.word("BEGIN")?;
        let body = self.statements(&["EXCEPTION", "END"])?;
        let mut handlers = Vec::new();
        if self.eat_word("EXCEPTION") {
            if !self.is_word("WHEN") {
                return self.not_yet("an EXCEPTION part without a handler, whose error was not measured");
            }
            while self.is_word("WHEN") {
                handlers.push(self.handler()?);
            }
        }
        self.word("END")?;
        if self.is_name() {
            let end = self.name()?;
            if end.text != name.text {
                return Err(Unparsed::Syntax {
                    at: end.at,
                    pls: 113,
                    message: format!("END identifier '{}' must match '{}' at line {}, column {}", end.text, name.text, name.at.line, name.at.column),
                });
            }
        }
        self.symbol(";")?;
        Ok(Subprogram { kind, name, parameters, return_type, declarations, body, handlers, at, forward: false, stored: false, package: None, sql_scope: 0 })
    }

    fn declaration(&mut self) -> Parsed<Declaration> {
        if self.is_word("TYPE") {
            return self.type_definition();
        }
        if self.is_word("CURSOR") {
            return self.cursor_declaration();
        }
        if let Kind::Word(w) = &self.peek().kind {
            if let Some((_, what)) = LATER_DECLARATIONS.iter().find(|(x, _)| x == w) {
                return self.not_yet(what);
            }
        }
        if self.is_word("PRAGMA") {
            return self.pragma();
        }
        let name = self.name()?;
        if self.eat_word("EXCEPTION") {
            self.symbol(";")?;
            return Ok(Declaration::Exception(name));
        }
        let constant = self.eat_word("CONSTANT");
        let data_type = self.data_type()?;
        let not_null = if self.eat_word("NOT") {
            self.word("NULL")?;
            true
        } else {
            false
        };
        let value = if self.eat_symbol(":=") || self.eat_word("DEFAULT") { Some(self.expression()?) } else { None };
        self.symbol(";")?;
        Ok(Declaration::Variable { name, data_type, constant, not_null, value })
    }

    /// PRAGMA EXCEPTION_INIT (exception, error_code); (LR 23, ch. 14, "EXCEPTION_INIT Pragma"),
    /// the code an integer literal with its sign. The other pragmas are of later units.
    fn pragma(&mut self) -> Parsed<Declaration> {
        self.word("PRAGMA")?;
        if !self.eat_word("EXCEPTION_INIT") {
            return self.not_yet("pragmas other than EXCEPTION_INIT");
        }
        self.symbol("(")?;
        let name = self.name()?;
        self.symbol(",")?;
        let negative = self.eat_symbol("-");
        if !negative {
            self.eat_symbol("+");
        }
        let t = self.peek().clone();
        let Kind::Number(n) = t.kind else {
            return self.not_yet("an error code of EXCEPTION_INIT which is no integer literal");
        };
        self.bump();
        self.symbol(")")?;
        self.symbol(";")?;
        Ok(Declaration::ExceptionInit { name, code: Size { text: if negative { format!("-{n}") } else { n }, at: t.at } })
    }

    /// TYPE type IS RECORD (...) | TABLE OF ... [INDEX BY ...] | VARRAY (n) OF ... (LR 23, ch. 14,
    /// "Record Variable Declaration", "Collection Variable Declaration"). REF CURSOR is of the unit
    /// of cursor variables.
    fn type_definition(&mut self) -> Parsed<Declaration> {
        self.word("TYPE")?;
        let name = self.name()?;
        self.word("IS")?;
        let definition = if self.eat_word("RECORD") {
            self.symbol("(")?;
            let mut fields = Vec::new();
            loop {
                let name = self.name()?;
                let data_type = self.data_type()?;
                let not_null = self.not_null()?;
                let value = if self.eat_symbol(":=") || self.eat_word("DEFAULT") { Some(self.expression()?) } else { None };
                fields.push(FieldDefinition { name, data_type, not_null, value });
                if !self.eat_symbol(",") {
                    break;
                }
            }
            self.symbol(")")?;
            TypeDefinition::Record(fields)
        } else if self.is_word("VARRAY") || self.is_word("VARYING") {
            let at = self.peek().at;
            if self.eat_word("VARYING") {
                self.word("ARRAY")?;
            } else {
                self.word("VARRAY")?;
            }
            self.symbol("(")?;
            let t = self.bump();
            let Kind::Number(n) = t.kind else {
                self.at -= 1;
                return self.unexpected("<an integer>");
            };
            self.symbol(")")?;
            self.word("OF")?;
            let element = self.data_type()?;
            let not_null = self.not_null()?;
            TypeDefinition::Varray { limit: Size { text: n, at: t.at }, element, not_null, at }
        } else if self.is_word("TABLE") {
            let at = self.peek().at;
            self.word("TABLE")?;
            self.word("OF")?;
            let element = self.data_type()?;
            let not_null = self.not_null()?;
            let index = if self.eat_word("INDEX") {
                self.word("BY")?;
                Some(self.data_type()?)
            } else {
                None
            };
            TypeDefinition::Table { element, not_null, index, at }
        } else if self.is_word("REF") {
            let at = self.peek().at;
            self.word("REF")?;
            self.word("CURSOR")?;
            let return_type = if self.eat_word("RETURN") { Some(self.data_type()?) } else { None };
            TypeDefinition::RefCursor { return_type, at }
        } else {
            return self.not_yet("this type definition");
        };
        self.symbol(";")?;
        Ok(Declaration::Type { name, definition })
    }

    /// cursor_definition ::= CURSOR cursor [(cursor_parameter_dec, ...)] IS select_statement ;
    /// (LR 23, ch. 14, "Explicit Cursor Declaration and Definition"). A declaration without its
    /// query, and the RETURN rowtype, are not done yet.
    fn cursor_declaration(&mut self) -> Parsed<Declaration> {
        let at = self.peek().at;
        self.word("CURSOR")?;
        let name = self.name()?;
        let params = if self.is_symbol("(") { self.cursor_parameters()? } else { Vec::new() };
        if self.is_word("RETURN") {
            return self.not_yet("the RETURN row type of a cursor");
        }
        if !self.eat_word("IS") {
            return self.not_yet("a cursor declaration without its query, whose definition is later");
        }
        let query = self.sql_statement_until(SqlKind::Select, false, false, false)?;
        self.symbol(";")?;
        Ok(Declaration::Cursor { name, params, query, at })
    }

    /// cursor_parameter_dec ::= parameter [IN] datatype [ { := | DEFAULT } expression ] (LR 23,
    /// ch. 14, "Explicit Cursor Declaration and Definition").
    fn cursor_parameters(&mut self) -> Parsed<Vec<CursorParam>> {
        self.symbol("(")?;
        let mut params = Vec::new();
        if self.eat_symbol(")") {
            return Ok(params);
        }
        loop {
            let name = self.name()?;
            self.eat_word("IN");
            let type_start = self.at;
            let data_type = self.data_type()?;
            // A datatype with a constraint is a syntax error at its parenthesis (measured: CURSOR
            // c(p VARCHAR2(5)) is PLS-00103 at "(", with the symbol ":=" substituted for it).
            if !data_type.sizes.is_empty() {
                if let Some(tok) = self.tokens[type_start..self.at].iter().find(|t| matches!(t.kind, Kind::Symbol("("))) {
                    return Err(Unparsed::Syntax {
                        at: tok.at,
                        pls: 103,
                        message: "Encountered the symbol \"(\" when expecting one of the following:\n\n   := . ) , @ % default character\nThe symbol \":=\" was substituted for \"(\" to continue.".into(),
                    });
                }
            }
            let default = if self.eat_symbol(":=") || self.eat_word("DEFAULT") { Some(self.expression()?) } else { None };
            params.push(CursorParam { name, data_type, default });
            if !self.eat_symbol(",") {
                break;
            }
        }
        self.symbol(")")?;
        Ok(params)
    }

    /// NOT NULL, if it is there.
    fn not_null(&mut self) -> Parsed<bool> {
        if self.eat_word("NOT") {
            self.word("NULL")?;
            return Ok(true);
        }
        Ok(false)
    }

    /// A data type: a name, with its size, or precision and scale, in parentheses.
    /// `( n )` after a word of a type, if it is there: the number and where it is.
    fn precision(&mut self) -> Parsed<Option<Size>> {
        if !self.eat_symbol("(") {
            return Ok(None);
        }
        let t = self.bump();
        let Kind::Number(n) = t.kind else {
            self.at -= 1;
            return self.unexpected("<an integer>");
        };
        self.symbol(")")?;
        Ok(Some(Size { text: n, at: t.at }))
    }

    /// TIMESTAMP [(p)], INTERVAL YEAR [(p)] TO MONTH and INTERVAL DAY [(p)] TO SECOND [(p)] (SQL
    /// Language Reference 23, 2-19 to 2-21); the time zones are not done yet. The sizes of an
    /// INTERVAL DAY TO SECOND are always two, `*` for one which is left out.
    fn datetime_type(&mut self, first: Name) -> Parsed<DataType> {
        let at = first.at;
        let absent = |at: Pos| Size { text: "*".into(), at };
        if first.text == "TIMESTAMP" {
            let sizes: Vec<Size> = self.precision()?.into_iter().collect();
            let name = self.time_zone(first)?;
            return Ok(DataType { name: vec![name], sizes, semantics: None, attribute: None, at });
        }
        if self.eat_word("YEAR") {
            let sizes: Vec<Size> = self.precision()?.into_iter().collect();
            self.word("TO")?;
            self.word("MONTH")?;
            return Ok(DataType { name: vec![Name { text: "INTERVAL YEAR TO MONTH".into(), at }], sizes, semantics: None, attribute: None, at });
        }
        if self.eat_word("DAY") {
            let day = self.precision()?.unwrap_or_else(|| absent(at));
            self.word("TO")?;
            self.word("SECOND")?;
            let fraction = self.precision()?.unwrap_or_else(|| absent(at));
            return Ok(DataType { name: vec![Name { text: "INTERVAL DAY TO SECOND".into(), at }], sizes: vec![day, fraction], semantics: None, attribute: None, at });
        }
        self.unexpected("day year")
    }

    /// WITH TIME ZONE or WITH LOCAL TIME ZONE after TIMESTAMP [(p)] (SQL Language Reference 23,
    /// 2-19 to 2-20): the name of the type, TIMESTAMP if neither follows.
    fn time_zone(&mut self, first: Name) -> Parsed<Name> {
        if !self.eat_word("WITH") {
            return Ok(first);
        }
        let local = self.eat_word("LOCAL");
        self.word("TIME")?;
        self.word("ZONE")?;
        let text = if local { "TIMESTAMP WITH LOCAL TIME ZONE" } else { "TIMESTAMP WITH TIME ZONE" };
        Ok(Name { text: text.into(), at: first.at })
    }

    /// DATE '...', TIMESTAMP '...' and INTERVAL '...' field [TO field], the literal's text being
    /// the next token; a text which is no such value is PLS-00166 where the first word is.
    fn datetime_literal(&mut self) -> Parsed<Expr> {
        use crate::datetime::{date_literal, interval_literal, timestamp_zone_literal, Field};
        let word = self.bump();
        let Kind::Word(w) = word.kind else { unreachable!() };
        let Kind::Text { value, .. } = self.bump().kind else { unreachable!() };
        let bad = || Unparsed::Syntax { at: word.at, pls: 166, message: "bad format for date, time, timestamp or interval literal".into() };
        // A year before Christ, which Oracle writes with a minus (measured: DATE '-0001-01-01'; with a blank before it, PLS-00166).
        if w != "INTERVAL" && value.trim_start_matches(' ').strip_prefix('+').is_some_and(|rest| rest.starts_with(' ')) {
            return Err(Unparsed::NotYet { at: word.at, what: "a blank after the sign of a year in a literal, which was not measured".into() });
        }
        if w != "INTERVAL" && value.starts_with('-') {
            return Err(Unparsed::NotYet { at: word.at, what: "dates before Christ, about which Oracle Database Free 23.26 is not the same with itself, and which no page explains (SQL Language Reference 12.2 to 26, Using Julian Days and Table 2-4, give only the range from 4712 BC and the astronomical years of the Julian days; docs/evidence/plsql.md)".into() });
        }
        let kind = match w.as_str() {
            "DATE" => ExprKind::Datetime { value: date_literal(&value).ok_or_else(bad)?, timestamp: false, zone: None, text: value.clone() },
            "TIMESTAMP" => {
                let (dt, zone) = timestamp_zone_literal(&value).ok_or_else(bad)?;
                let zone = match zone {
                    "" => None,
                    z => match crate::zones::literal_offset(z) {
                        Some(Ok(m)) => Some(m),
                        Some(Err(())) => return Err(bad()),
                        None => return Err(Unparsed::NotYet { at: word.at, what: "a TIMESTAMP literal with a time zone region, whose offset needs the time zone file of the database".into() }),
                    },
                };
                ExprKind::Datetime { value: dt, timestamp: true, zone, text: value.clone() }
            }
            _ => {
                let mut fields: Vec<String> = Vec::new();
                let mut field = |p: &mut Self| -> Option<Field> {
                    let f = match &p.peek().kind {
                        Kind::Word(f) => match f.as_str() {
                            "YEAR" => Field::Year,
                            "MONTH" => Field::Month,
                            "DAY" => Field::Day,
                            "HOUR" => Field::Hour,
                            "MINUTE" => Field::Minute,
                            "SECOND" => Field::Second,
                            _ => return None,
                        },
                        _ => return None,
                    };
                    if let Kind::Word(w) = p.bump().kind {
                        fields.push(w);
                    }
                    Some(f)
                };
                let Some(leading) = field(self) else { return self.unexpected("day hour minute month second year") };
                // The literals of PL/SQL have no precisions (measured: INTERVAL '123' YEAR(3) is
                // PLS-00103 at the parenthesis).
                if self.is_symbol("(") {
                    return self.unexpected("* & = - + ; < / > at in is mod remainder not rem");
                }
                let trailing = if self.eat_word("TO") {
                    // DAY TO SECOND is the only DAY TO (measured: DAY TO HOUR and DAY TO MINUTE
                    // are PLS-00103 expecting SECOND).
                    if leading == Field::Day && !self.is_word("SECOND") {
                        return self.unexpected("second");
                    }
                    match field(self) {
                        Some(t) => Some(t),
                        None => return self.unexpected("day hour minute month second year"),
                    }
                } else {
                    None
                };
                match (leading, trailing) {
                    (Field::Year, Some(Field::Month)) | (Field::Day, Some(Field::Second)) | (_, None) => {}
                    // HOUR TO MINUTE, HOUR TO SECOND and MINUTE TO SECOND are PLS-00166 with the
                    // values of Table 2-15 (measured), and which values they take no page tells.
                    _ => return self.not_yet("this form of interval literal, which Oracle Database Free 23.26 refuses with the values of Table 2-15"),
                }
                ExprKind::Interval(interval_literal(&value, leading, trailing).ok_or_else(bad)?, format!("{value}, {}", fields.join(" TO ")))
            }
        };
        Ok(Expr { kind, at: word.at, parentheses: Vec::new() })
    }

    fn data_type(&mut self) -> Parsed<DataType> {
        let at = self.peek().at;
        if self.is_word("TIMESTAMP") || self.is_word("INTERVAL") {
            let Kind::Word(w) = self.bump().kind else { unreachable!() };
            return self.datetime_type(Name { text: w, at });
        }
        let first = match &self.peek().kind {
            // DATE, CHAR and others are reserved words, and names of types as well.
            Kind::Word(w) => {
                let w = w.clone();
                self.bump();
                Name { text: w, at }
            }
            _ => self.name()?,
        };
        let mut name = vec![first];
        while self.eat_symbol(".") {
            name.push(self.name()?);
        }
        if self.eat_symbol("%") {
            let attribute = Some(self.attribute()?);
            return Ok(DataType { name, sizes: Vec::new(), semantics: None, attribute, at });
        }
        let mut sizes = Vec::new();
        let mut semantics = None;
        if self.eat_symbol("(") {
            loop {
                let negative = self.eat_symbol("-");
                let t = self.bump();
                match t.kind {
                    Kind::Number(n) => sizes.push(Size { text: if negative { format!("-{n}") } else { n }, at: t.at }),
                    Kind::Symbol("*") if !negative => sizes.push(Size { text: "*".into(), at: t.at }),
                    _ => {
                        self.at -= 1;
                        return self.unexpected("<an integer>");
                    }
                }
                if !self.eat_symbol(",") {
                    break;
                }
            }
            if self.is_word("CHAR") || self.is_word("BYTE") {
                if let Kind::Word(w) = self.bump().kind {
                    semantics = Some(w);
                }
            }
            self.symbol(")")?;
        }
        // Types of more than one word: DOUBLE PRECISION, LONG RAW, TIMESTAMP WITH TIME ZONE,
        // INTERVAL ... TO ..., CHARACTER VARYING and the others of appendix E.
        // INDEX BY follows the type of the elements of an associative array.
        if matches!(&self.peek().kind, Kind::Word(w) if !["NOT", "DEFAULT", "INDEX", "IN", "IS", "AS"].contains(&w.as_str())) {
            return self.not_yet("data types of more than one word");
        }
        Ok(DataType { name, sizes, semantics, attribute: None, at })
    }

    /// TYPE or ROWTYPE after %, which are words of no meaning elsewhere.
    fn attribute(&mut self) -> Parsed<Name> {
        let t = self.peek().clone();
        match t.kind {
            Kind::Word(w) if w == "TYPE" || w == "ROWTYPE" => {
                self.bump();
                Ok(Name { text: w, at: t.at })
            }
            _ => self.unexpected("type rowtype"),
        }
    }

    /// A name after a dot: a field, or a collection method, of which DELETE, EXISTS and PRIOR are
    /// reserved words (LR 23, ch. 14, "Collection Method Invocation").
    fn component(&mut self) -> Parsed<Name> {
        let t = self.peek().clone();
        match t.kind {
            Kind::Word(w) if ["DELETE", "EXISTS", "PRIOR"].contains(&w.as_str()) => {
                self.bump();
                Ok(Name { text: w, at: t.at })
            }
            _ => self.name(),
        }
    }

    /// The arguments in parentheses, after the "(": expressions, or choice => value (LR 23, ch.
    /// 14, "Qualified Expression": a name of a field, an index, or OTHERS).
    fn arguments(&mut self) -> Parsed<Vec<Expr>> {
        let mut arguments = Vec::new();
        if self.eat_symbol(")") {
            return Ok(arguments);
        }
        loop {
            let at = self.peek().at;
            let choice = if self.is_word("OTHERS") && matches!(self.peek_at(1), Kind::Symbol("=>")) {
                self.bump();
                None
            } else {
                Some(Box::new(self.expression()?))
            };
            if self.eat_symbol("=>") {
                let value = Box::new(self.expression()?);
                arguments.push(Expr { kind: ExprKind::Association { choice, value }, at, parentheses: Vec::new() });
            } else if let Some(e) = choice {
                arguments.push(*e);
            } else {
                return self.unexpected("=>");
            }
            if !self.eat_symbol(",") {
                break;
            }
        }
        self.symbol(")")?;
        Ok(arguments)
    }

    fn statement(&mut self) -> Parsed<Statement> {
        let mut labels = Vec::new();
        while self.eat_symbol("<<") {
            labels.push(self.name()?);
            self.symbol(">>")?;
        }
        let at = self.peek().at;
        // A label must be followed by a statement (measured: <<x>> before END is PLS-00103).
        if !labels.is_empty() && ["END", "ELSE", "ELSIF", "WHEN", "EXCEPTION"].iter().any(|w| self.is_word(w)) {
            return self.unexpected(AFTER_LABEL);
        }
        let kind = match &self.peek().kind {
            Kind::Word(w) if w == "NULL" => {
                self.bump();
                StatementKind::Null
            }
            Kind::Word(w) if w == "BEGIN" || w == "DECLARE" => StatementKind::Block(self.block(Vec::new())?),
            Kind::Word(w) if w == "IF" => self.if_statement()?,
            Kind::Word(w) if w == "CASE" => self.case_statement()?,
            Kind::Word(w) if w == "LOOP" => {
                let body = self.loop_body()?;
                StatementKind::Loop(body)
            }
            Kind::Word(w) if w == "WHILE" => {
                self.bump();
                let condition = self.expression()?;
                let body = self.loop_body()?;
                StatementKind::While { condition, body }
            }
            Kind::Word(w) if w == "FOR" => self.for_statement()?,
            Kind::Word(w) if w == "FORALL" => self.forall_statement()?,
            Kind::Word(w) if w == "EXIT" || w == "CONTINUE" => {
                let continues = w == "CONTINUE";
                self.bump();
                let label = if self.is_name() { Some(self.name()?) } else { None };
                let when = if self.eat_word("WHEN") { Some(self.expression()?) } else { None };
                StatementKind::Exit { continues, label, when }
            }
            Kind::Word(w) if w == "GOTO" => {
                self.bump();
                StatementKind::Goto(self.name()?)
            }
            Kind::Word(w) if w == "RAISE" => {
                self.bump();
                StatementKind::Raise(if self.is_symbol(";") { None } else { Some(self.dotted()?) })
            }
            Kind::Word(w) if w == "OPEN" => self.open_statement()?,
            Kind::Word(w) if w == "FETCH" => self.fetch_statement()?,
            Kind::Word(w) if w == "CLOSE" => self.close_statement()?,
            Kind::Word(w) if w == "EXECUTE" => self.execute_immediate_statement()?,
            Kind::Word(w) if w == "RETURN" => {
                self.bump();
                let value = if self.is_symbol(";") { None } else { Some(self.expression()?) };
                StatementKind::Return(value)
            }
            // LOCK is LOCK TABLE and SET is SET TRANSACTION; other statements which begin with
            // these words are no SQL (LR 23, ch. 7, "LOCK TABLE Statement", "SET TRANSACTION
            // Statement").
            Kind::Word(w) if w == "LOCK" && matches!(self.peek_at(1), Kind::Word(n) if n == "TABLE") => {
                StatementKind::Sql(self.sql_statement(SqlKind::LockTable)?)
            }
            Kind::Word(w) if w == "SET" && matches!(self.peek_at(1), Kind::Word(n) if n == "TRANSACTION") => {
                StatementKind::Sql(self.sql_statement(SqlKind::SetTransaction)?)
            }
            Kind::Word(w) if SQL_STATEMENTS.iter().any(|(x, _)| x == w) && w != "LOCK" && w != "SET" && !matches!(self.peek_at(1), Kind::Symbol(":=" | "." | "(")) => {
                let kind = SQL_STATEMENTS.iter().find(|(x, _)| x == w).map(|(_, k)| *k).unwrap();
                StatementKind::Sql(self.sql_statement(kind)?)
            }
            Kind::Word(w) => {
                if let Some((_, what)) = LATER_STATEMENTS.iter().find(|(x, _)| x == w) {
                    return self.not_yet(what);
                }
                self.assignment_or_call()?
            }
            Kind::Bind(_) | Kind::Quoted(_) => self.assignment_or_call()?,
            _ => return self.unexpected("begin case declare exit for goto if loop mod null pragma raise return select update while with <an identifier>"),
        };
        self.symbol(";")?;
        Ok(Statement { labels, kind, at })
    }

    /// Statements after a word which begins them, until one of `until`.
    fn sequence(&mut self, at: Pos, until: &[&str]) -> Parsed<Sequence> {
        Ok(Sequence { statements: self.statements(until)?, at })
    }

    /// IF condition THEN statements [ELSIF condition THEN statements]... [ELSE statements] END IF.
    fn if_statement(&mut self) -> Parsed<StatementKind> {
        self.word("IF")?;
        let mut branches = Vec::new();
        let mut otherwise = None;
        loop {
            let condition = self.expression()?;
            let at = self.peek().at;
            self.word("THEN")?;
            branches.push((condition, self.sequence(at, &["ELSIF", "ELSE", "END"])?));
            if self.eat_word("ELSIF") {
                continue;
            }
            let at = self.peek().at;
            if self.eat_word("ELSE") {
                otherwise = Some(self.sequence(at, &["END"])?);
            }
            break;
        }
        self.word("END")?;
        self.word("IF")?;
        Ok(StatementKind::If { branches, otherwise })
    }

    /// CASE [selector] WHEN ... THEN statements ... [ELSE statements] END CASE [label].
    fn case_statement(&mut self) -> Parsed<StatementKind> {
        self.word("CASE")?;
        let selector = if self.is_word("WHEN") { None } else { Some(self.expression()?) };
        let mut whens = Vec::new();
        while self.eat_word("WHEN") {
            let when = self.expression()?;
            let at = self.peek().at;
            self.word("THEN")?;
            whens.push((when, self.sequence(at, &["WHEN", "ELSE", "END"])?));
        }
        if whens.is_empty() {
            return self.unexpected("when");
        }
        let at = self.peek().at;
        let otherwise = if self.eat_word("ELSE") { Some(self.sequence(at, &["END"])?) } else { None };
        self.word("END")?;
        self.word("CASE")?;
        // A label after END CASE need not be that of the statement (measured: END CASE x).
        if self.is_name() {
            self.name()?;
        }
        Ok(StatementKind::Case { selector, whens, otherwise })
    }

    /// LOOP statements END LOOP [label].
    fn loop_body(&mut self) -> Parsed<Sequence> {
        let at = self.peek().at;
        self.word("LOOP")?;
        let body = self.sequence(at, &["END"])?;
        self.word("END")?;
        self.word("LOOP")?;
        // A label after END LOOP need not be that of the loop (measured: <<a>> LOOP ... END LOOP b).
        if self.is_name() {
            self.name()?;
        }
        Ok(body)
    }

    /// FOR iterator LOOP ... END LOOP (LR 23, ch. 5, "FOR LOOP Statement"; ch. 14, "Iterator"):
    /// FOR iterand [, iterand]... IN [REVERSE] control [BY step] [WHILE pred] [WHEN pred], ...
    /// The cursor FOR loop, such as `FOR r IN (SELECT ...)`, is not done yet.
    fn for_statement(&mut self) -> Parsed<StatementKind> {
        self.word("FOR")?;
        let mut iterands = Vec::new();
        loop {
            let name = self.name()?;
            let mutable = if self.eat_word("MUTABLE") {
                Some(true)
            } else if self.eat_word("IMMUTABLE") {
                Some(false)
            } else {
                None
            };
            let data_type = if !self.is_word("IN") && !self.is_symbol(",") { Some(self.data_type()?) } else { None };
            iterands.push(Iterand { name, mutable, data_type });
            if !self.eat_symbol(",") {
                break;
            }
        }
        self.word("IN")?;
        // A query in parentheses, `(SELECT ...)`, is the cursor FOR loop; `(1)` is a single
        // expression control (measured on Oracle Database Free 23.26.4).
        if self.is_symbol("(") && matches!(self.peek_at(1), Kind::Word(w) if w == "SELECT") {
            self.bump();
            let query = self.sql_statement_until(SqlKind::Select, false, false, true)?;
            self.symbol(")")?;
            let at = self.peek().at;
            let stopping = if self.eat_word("WHILE") { Some(self.expression()?) } else { None };
            let skipping = if self.eat_word("WHEN") { Some(self.expression()?) } else { None };
            let controls = vec![IterationControl { reverse: false, at, kind: IterationKind::Query(query), stopping, skipping }];
            if !self.is_word("LOOP") {
                return self.unexpected("loop");
            }
            let body = self.loop_body()?;
            return Ok(StatementKind::For { iterands, controls, body });
        }
        if self.is_word("SELECT") {
            return self.not_yet("the cursor FOR loop without parentheses");
        }
        let mut controls = Vec::new();
        loop {
            controls.push(self.iteration_control()?);
            if !self.eat_symbol(",") {
                break;
            }
        }
        if !self.is_word("LOOP") {
            // Measured: a WHILE after a WHEN (the stopping predicate comes first) is PLS-00103
            // at the WHILE, with the list which Oracle gives after an expression.
            if self.is_word("WHILE") {
                let t = self.peek().clone();
                let message = "Encountered the symbol \"WHILE\" when expecting one of the following:\n\n   , * & - + / at loop mod remainder rem <an exponent (**)> and\n   or || multiset <=> <-> <#>\nThe symbol \", was inserted before \"WHILE\" to continue.".into();
                return Err(Unparsed::Syntax { at: t.at, pls: 103, message });
            }
            return self.unexpected("loop");
        }
        let body = self.loop_body()?;
        Ok(StatementKind::For { iterands, controls, body })
    }

    /// One qual_iteration_ctl of the Iterator of LR 23, ch. 14: [REVERSE] iteration_control
    /// [WHILE boolean_expression] [WHEN boolean_expression]. The stopping predicate WHILE comes
    /// before the skipping predicate WHEN (measured: PLS-00103 at a WHEN before a WHILE).
    fn iteration_control(&mut self) -> Parsed<IterationControl> {
        let of = |p: &Self, w: &str| p.is_word(w) && matches!(p.peek_at(1), Kind::Word(x) if x == "OF");
        let reverse = self.eat_word("REVERSE");
        let at = self.peek().at;
        let kind = if of(self, "VALUES") || of(self, "INDICES") || of(self, "PAIRS") {
            let Kind::Word(w) = self.bump().kind else { unreachable!() };
            self.word("OF")?;
            let e = self.expression()?;
            match w.as_str() {
                "VALUES" => IterationKind::ValuesOf(e),
                "INDICES" => IterationKind::IndicesOf(e),
                _ => IterationKind::PairsOf(e),
            }
        } else if self.eat_word("REPEAT") {
            IterationKind::Single { repeat: true, expr: self.expression()? }
        } else {
            let low = self.expression()?;
            if self.eat_symbol("..") {
                let high = self.expression()?;
                let step = if self.eat_word("BY") { Some(self.expression()?) } else { None };
                IterationKind::Stepped { low, high, step }
            } else {
                IterationKind::Single { repeat: false, expr: low }
            }
        };
        let stopping = if self.eat_word("WHILE") { Some(self.expression()?) } else { None };
        let skipping = if self.eat_word("WHEN") { Some(self.expression()?) } else { None };
        Ok(IterationControl { reverse, at, kind, stopping, skipping })
    }

    /// OPEN cursor [(arguments)] [FOR query | dynamic string [USING ...]] (LR 23, ch. 14, "OPEN
    /// Statement", "OPEN FOR Statement").
    fn open_statement(&mut self) -> Parsed<StatementKind> {
        self.word("OPEN")?;
        let cursor = self.dotted()?;
        if self.eat_word("FOR") {
            if self.is_word("SELECT") {
                // USING belongs to SQL here, not to OPEN FOR: Oracle Database Free 23.26.4
                // gives ORA-03049 for `OPEN cv FOR SELECT ... USING ...` (measured).
                let query = OpenForQuery::Static(self.sql_statement_until(SqlKind::Select, false, false, false)?);
                return Ok(StatementKind::OpenFor { cursor, query, using: Vec::new() });
            }
            let query = OpenForQuery::Dynamic(self.expression()?);
            let using = if self.eat_word("USING") { self.using_arguments()? } else { Vec::new() };
            return Ok(StatementKind::OpenFor { cursor, query, using });
        }
        let arguments = if self.eat_symbol("(") { self.arguments()? } else { Vec::new() };
        Ok(StatementKind::Open { cursor, arguments })
    }

    /// FETCH cursor INTO targets (LR 23, ch. 14, "FETCH Statement").
    fn fetch_statement(&mut self) -> Parsed<StatementKind> {
        self.word("FETCH")?;
        let cursor = self.dotted()?;
        let bulk = if self.eat_word("BULK") {
            self.word("COLLECT")?;
            true
        } else {
            false
        };
        self.word("INTO")?;
        let targets = self.into_targets()?;
        let limit = if self.eat_word("LIMIT") { Some(self.expression()?) } else { None };
        Ok(StatementKind::Fetch { cursor, targets, bulk, limit })
    }

    /// CLOSE cursor (LR 23, ch. 14, "CLOSE Statement").
    fn close_statement(&mut self) -> Parsed<StatementKind> {
        self.word("CLOSE")?;
        let cursor = self.dotted()?;
        Ok(StatementKind::Close { cursor })
    }

    /// EXECUTE IMMEDIATE dynamic_string [INTO ...] [USING ...] [RETURNING INTO ...] (LR 23, ch.
    /// 14, "EXECUTE IMMEDIATE Statement").
    fn execute_immediate_statement(&mut self) -> Parsed<StatementKind> {
        self.word("EXECUTE")?;
        self.word("IMMEDIATE")?;
        let sql = self.expression()?;
        let bulk = if self.eat_word("BULK") {
            self.word("COLLECT")?;
            true
        } else {
            false
        };
        let mut into = Vec::new();
        let mut using = Vec::new();
        let mut returning = Vec::new();
        let mut returning_bulk = false;
        let returning_clause = |p: &mut Self, returning: &mut Vec<Expr>, returning_bulk: &mut bool| -> Parsed<()> {
            if p.eat_word("BULK") {
                p.word("COLLECT")?;
                *returning_bulk = true;
            }
            p.word("INTO")?;
            *returning = p.into_targets()?;
            Ok(())
        };
        if self.eat_word("INTO") {
            into = self.into_targets()?;
            if self.eat_word("USING") {
                using = self.using_arguments()?;
            }
            if self.eat_word("RETURNING") || self.eat_word("RETURN") {
                returning_clause(self, &mut returning, &mut returning_bulk)?;
            }
        } else if self.eat_word("USING") {
            using = self.using_arguments()?;
            if self.eat_word("RETURNING") || self.eat_word("RETURN") {
                returning_clause(self, &mut returning, &mut returning_bulk)?;
            }
        } else if self.eat_word("RETURNING") || self.eat_word("RETURN") {
            returning_clause(self, &mut returning, &mut returning_bulk)?;
        }
        if bulk && into.is_empty() {
            return self.unexpected("into");
        }
        Ok(StatementKind::ExecuteImmediate { sql, into, using, returning, bulk, returning_bulk })
    }

    /// The variables or elements of an INTO clause, separated by commas.
    fn into_targets(&mut self) -> Parsed<Vec<Expr>> {
        let mut targets = Vec::new();
        loop {
            targets.push(self.primary()?);
            if !self.eat_symbol(",") {
                break;
            }
        }
        Ok(targets)
    }

    /// The bind arguments of a USING clause, each with its mode (LR 23, "using_clause").
    fn using_arguments(&mut self) -> Parsed<Vec<UsingArg>> {
        let mut args = Vec::new();
        loop {
            let mode_at = self.peek().at;
            let mode = if self.eat_word("IN") {
                if self.eat_word("OUT") {
                    ParamMode::InOut
                } else {
                    ParamMode::In
                }
            } else if self.eat_word("OUT") {
                ParamMode::Out
            } else {
                ParamMode::In
            };
            let expr = self.expression()?;
            args.push(UsingArg { mode, mode_at, expr });
            if !self.eat_symbol(",") {
                break;
            }
        }
        Ok(args)
    }

    /// FORALL index IN bounds [SAVE EXCEPTIONS] dml_statement (LR 23, ch. 14, "FORALL
    /// Statement", 14-105); the DML statement is static INSERT, UPDATE, DELETE or MERGE.
    fn forall_statement(&mut self) -> Parsed<StatementKind> {
        self.word("FORALL")?;
        let index = self.name()?;
        self.word("IN")?;
        let at = self.peek().at;
        let bounds = if self.eat_word("INDICES") {
            self.word("OF")?;
            let collection = self.dotted()?;
            let (low, high) = if self.eat_word("BETWEEN") {
                let low = self.additive()?;
                self.word("AND")?;
                let high = self.additive()?;
                (Some(low), Some(high))
            } else {
                (None, None)
            };
            ForallBounds::IndicesOf { collection, low, high, at }
        } else if self.eat_word("VALUES") {
            self.word("OF")?;
            ForallBounds::ValuesOf { collection: self.dotted()?, at }
        } else {
            let low = self.additive()?;
            self.symbol("..")?;
            let high = self.additive()?;
            ForallBounds::Range { low, high }
        };
        let save_exceptions = if self.eat_word("SAVE") {
            self.word("EXCEPTIONS")?;
            true
        } else {
            false
        };
        let kind = match &self.peek().kind {
            Kind::Word(w) if w == "INSERT" => SqlKind::Insert,
            Kind::Word(w) if w == "UPDATE" => SqlKind::Update,
            Kind::Word(w) if w == "DELETE" => SqlKind::Delete,
            Kind::Word(w) if w == "MERGE" => SqlKind::Merge,
            _ => return self.not_yet("FORALL of a statement other than INSERT, UPDATE, DELETE and MERGE"),
        };
        let dml = self.sql_statement(kind)?;
        Ok(StatementKind::Forall { index, bounds, save_exceptions, dml })
    }

    /// A statement of static SQL, up to the semicolon after it, which the database parses; for
    /// SELECT, INTO and its targets and for INSERT, UPDATE and DELETE, RETURNING ... [BULK
    /// COLLECT] INTO, which are PL/SQL (LR 23, ch. 14, "SELECT INTO Statement", "RETURNING INTO
    /// Clause"; ch. 13, "BULK COLLECT Clause"). What a later unit does is refused: CURRENT OF,
    /// and the attributes of cursors in SQL.
    fn sql_statement(&mut self, kind: SqlKind) -> Parsed<SqlStatement> {
        self.sql_statement_until(kind, true, false, false)
    }

    /// A statement of static SQL. A SELECT with `into_required` must have INTO; one without is
    /// the query of a cursor, a cursor FOR loop or OPEN FOR. With `stop_using`, the tokens stop at
    /// the USING of an OPEN FOR statement (a USING of a join is followed by a parenthesis).
    fn sql_statement_until(&mut self, kind: SqlKind, into_required: bool, stop_using: bool, stop_rparen: bool) -> Parsed<SqlStatement> {
        let mut tokens = Vec::new();
        let mut into = None;
        let mut targets = Vec::new();
        let mut bulk = false;
        let mut bulk_at = None;
        let mut returning = None;
        let mut current_of = None;
        let mut depth = 0usize;
        loop {
            let t = self.peek().clone();
            match &t.kind {
                Kind::End => return self.unexpected(";"),
                // A semicolon ends the statement also with a parenthesis still open: Oracle then
                // tells ORA-00907 (missing right parenthesis) or ORA-00936, as the SQL parser
                // does when it gets the tokens (measured: SELECT COUNT(* INTO V FROM T).
                Kind::Symbol(";") => break,
                Kind::Symbol(")") if stop_rparen && depth == 0 => break,
                Kind::Symbol("(") => depth += 1,
                Kind::Symbol(")") => depth = depth.saturating_sub(1),
                Kind::Word(w) if stop_using && depth == 0 && w == "USING" && !matches!(self.peek_at(1), Kind::Symbol("(")) => break,
                Kind::Symbol("%") => return self.not_yet("attributes in a statement of SQL"),
                // BULK COLLECT INTO of a query (LR 23, ch. 13, "BULK COLLECT Clause"); it begins
                // the part which the database text does not have, with INTO and its targets.
                Kind::Word(w)
                    if depth == 0 && w == "BULK" && kind == SqlKind::Select && matches!(self.peek_at(1), Kind::Word(o) if o == "COLLECT") =>
                {
                    bulk = true;
                    bulk_at = Some(tokens.len());
                    let from = self.at;
                    self.bump();
                    self.bump();
                    tokens.extend(self.tokens[from..self.at].iter().cloned());
                    if !self.is_word("INTO") {
                        return self.unexpected("into");
                    }
                    continue;
                }
                Kind::Word(w) if depth == 0 && w == "BULK" => return self.not_yet("BULK COLLECT"),
                // RETURNING expr [, expr]... INTO targets (LR 23, ch. 14, "RETURNING INTO
                // Clause"): the expressions' tokens stay in the statement, and INTO and its
                // targets are PL/SQL, which the database text does not have.
                Kind::Word(w)
                    if depth == 0 && (w == "RETURNING" || w == "RETURN")
                        && matches!(kind, SqlKind::Insert | SqlKind::Update | SqlKind::Delete)
                        && returning.is_none() =>
                {
                    tokens.push(t);
                    self.bump();
                    let mut exprs = 1usize;
                    let mut inner = 0usize;
                    loop {
                        match self.peek().kind.clone() {
                            Kind::End => return self.unexpected("into"),
                            Kind::Symbol(";") if inner == 0 => return self.unexpected("into"),
                            Kind::Symbol("(") => {
                                inner += 1;
                                tokens.push(self.bump());
                            }
                            Kind::Symbol(")") => {
                                inner = inner.saturating_sub(1);
                                tokens.push(self.bump());
                            }
                            Kind::Word(ref x) if inner == 0 && x == "INTO" => break,
                            Kind::Word(ref x) if inner == 0 && x == "BULK" && matches!(self.peek_at(1), Kind::Word(o) if o == "COLLECT") => break,
                            Kind::Symbol(",") if inner == 0 => {
                                exprs += 1;
                                tokens.push(self.bump());
                            }
                            _ => tokens.push(self.bump()),
                        }
                    }
                    // RETURNING ... BULK COLLECT INTO collections (LR 23, ch. 13, "BULK COLLECT
                    // Clause"; ch. 14, "RETURNING INTO Clause"): BULK COLLECT, INTO and the
                    // targets are PL/SQL, which the database text does not have.
                    let mut bulk = false;
                    let mut into_start = tokens.len();
                    if self.is_word("BULK") && matches!(self.peek_at(1), Kind::Word(o) if o == "COLLECT") {
                        bulk = true;
                        into_start = tokens.len();
                        let from = self.at;
                        self.bump();
                        self.bump();
                        tokens.extend(self.tokens[from..self.at].iter().cloned());
                    }
                    if !self.is_word("INTO") {
                        return self.unexpected("into");
                    }
                    let into_from = self.at;
                    self.bump();
                    let mut rtargets = Vec::new();
                    loop {
                        rtargets.push(self.primary()?);
                        if !self.eat_symbol(",") {
                            break;
                        }
                    }
                    tokens.extend(self.tokens[into_from..self.at].iter().cloned());
                    returning = Some(Returning { targets: rtargets, into: into_start..tokens.len(), exprs, bulk });
                    continue;
                }
                Kind::Word(w) if depth == 0 && (w == "RETURNING" || w == "RETURN") => return self.not_yet("RETURNING INTO"),
                // WHERE CURRENT OF cursorName of UPDATE and DELETE (LR 23, ch. 14, UPDATE Statement
                // Extensions and DELETE Statement Extension): the tokens stay in the written text,
                // and the database text has ROWID = placeholder in their place.
                Kind::Word(w)
                    if depth == 0 && w == "CURRENT" && matches!(self.peek_at(1), Kind::Word(o) if o == "OF") && matches!(kind, SqlKind::Update | SqlKind::Delete) && current_of.is_none() =>
                {
                    let start = tokens.len();
                    let current_at = t.at;
                    tokens.push(t);
                    self.bump();
                    tokens.push(self.peek().clone());
                    self.bump();
                    let from = self.at;
                    let cursor = self.dotted()?;
                    tokens.extend(self.tokens[from..self.at].iter().cloned());
                    current_of = Some(CurrentOf { cursor, range: start..tokens.len(), at: current_at });
                    continue;
                }
                Kind::Word(w) if w == "CURRENT" && matches!(self.peek_at(1), Kind::Word(o) if o == "OF") => return self.not_yet("WHERE CURRENT OF"),
                Kind::Word(w) if w == "INTO" && kind == SqlKind::Select && into.is_none() => {
                    let start = bulk_at.take().unwrap_or(tokens.len());
                    let from = self.at;
                    self.bump();
                    loop {
                        targets.push(self.primary()?);
                        if !self.eat_symbol(",") {
                            break;
                        }
                    }
                    tokens.extend(self.tokens[from..self.at].iter().cloned());
                    into = Some(start..tokens.len());
                    continue;
                }
                _ => {}
            }
            tokens.push(t);
            self.bump();
        }
        if kind == SqlKind::Select && into_required && into.is_none() {
            return Err(Unparsed::NotYet { at: tokens[0].at, what: "a SELECT without INTO, whose error was not measured".into() });
        }
        let end = self.peek().at;
        Ok(SqlStatement { kind, tokens, into, targets, bulk, returning, current_of, end })
    }

    fn assignment_or_call(&mut self) -> Parsed<StatementKind> {
        let target = self.primary()?;
        if self.eat_symbol(":=") {
            let value = self.expression()?;
            return Ok(StatementKind::Assign { target, value });
        }
        if self.is_symbol(";") {
            if matches!(target.kind, ExprKind::Component { .. } | ExprKind::Element { .. }) {
                return Ok(StatementKind::Method(target));
            }
            match target.kind {
                ExprKind::Name(name) => return Ok(StatementKind::Call { name, arguments: Vec::new() }),
                ExprKind::Call { name, arguments } => return Ok(StatementKind::Call { name, arguments }),
                _ => {}
            }
        }
        self.unexpected(":= . ( @ % ;")
    }

    // Expressions, by Table 3-3, from the lowest precedence.

    pub fn expression(&mut self) -> Parsed<Expr> {
        let mut left = self.and()?;
        while self.is_word("OR") {
            let op_at = self.bump().at;
            let right = self.and()?;
            left = binary(Binary::Or, left, right, op_at);
        }
        Ok(left)
    }

    fn and(&mut self) -> Parsed<Expr> {
        let mut left = self.not()?;
        while self.is_word("AND") {
            let op_at = self.bump().at;
            let right = self.not()?;
            left = binary(Binary::And, left, right, op_at);
        }
        Ok(left)
    }

    fn not(&mut self) -> Parsed<Expr> {
        if self.is_word("NOT") {
            let at = self.bump().at;
            let value = self.not()?;
            return Ok(Expr { kind: ExprKind::Unary(Unary::Not, Box::new(value)), at, parentheses: Vec::new() });
        }
        self.comparison()
    }

    fn comparison(&mut self) -> Parsed<Expr> {
        let left = self.additive()?;
        const OPERATORS: &[(&str, Binary)] = &[
            ("=", Binary::Equal),
            ("<>", Binary::NotEqual),
            ("!=", Binary::NotEqual),
            ("~=", Binary::NotEqual),
            ("^=", Binary::NotEqual),
            ("<", Binary::Less),
            (">", Binary::Greater),
            ("<=", Binary::LessEqual),
            (">=", Binary::GreaterEqual),
        ];
        if let Kind::Symbol(s) = self.peek().kind {
            if let Some((_, op)) = OPERATORS.iter().find(|(x, _)| *x == s) {
                let op_at = self.bump().at;
                let right = self.additive()?;
                return Ok(binary(*op, left, right, op_at));
            }
        }
        if self.is_word("IS") {
            self.bump();
            let not = self.eat_word("NOT");
            let at = left.at;
            if self.eat_word("NAN") {
                return Ok(Expr { kind: ExprKind::IsNan { value: Box::new(left), not }, at, parentheses: Vec::new() });
            }
            if self.eat_word("INFINITE") {
                return Ok(Expr { kind: ExprKind::IsInfinite { value: Box::new(left), not }, at, parentheses: Vec::new() });
            }
            self.word("NULL")?;
            return Ok(Expr { kind: ExprKind::IsNull { value: Box::new(left), not }, at, parentheses: Vec::new() });
        }
        // LIKE, BETWEEN and IN, with NOT before them (LR 23, 3-33 to 3-37).
        let at = left.at;
        let mut not = false;
        if self.is_word("NOT")
            && matches!(self.peek_at(1), Kind::Word(w) if ["LIKE", "BETWEEN", "IN"].contains(&w.as_str()))
        {
            self.bump();
            not = true;
        }
        if self.eat_word("LIKE") {
            let pattern = self.additive()?;
            let escape = if self.eat_word("ESCAPE") { Some(Box::new(self.additive()?)) } else { None };
            return Ok(Expr { kind: ExprKind::Like { value: Box::new(left), pattern: Box::new(pattern), escape, not }, at, parentheses: Vec::new() });
        }
        if self.eat_word("BETWEEN") {
            let low = self.additive()?;
            self.word("AND")?;
            let high = self.additive()?;
            return Ok(Expr { kind: ExprKind::Between { value: Box::new(left), low: Box::new(low), high: Box::new(high), not }, at, parentheses: Vec::new() });
        }
        if self.eat_word("IN") {
            if !self.is_symbol("(") {
                return self.not_yet("IN with a collection or a subquery");
            }
            self.bump();
            let mut list = Vec::new();
            loop {
                list.push(self.expression()?);
                if !self.eat_symbol(",") {
                    break;
                }
            }
            self.symbol(")")?;
            return Ok(Expr { kind: ExprKind::In { value: Box::new(left), list, not }, at, parentheses: Vec::new() });
        }
        Ok(left)
    }

    fn additive(&mut self) -> Parsed<Expr> {
        let mut left = self.multiplicative()?;
        loop {
            // AT TIME ZONE zone or AT LOCAL after a datetime expression (SQL Language Reference 23,
            // "Datetime Expressions"): AT TIME ZONE has the precedence of + and -, so the zone is
            // a multiplicative expression.
            if self.is_word("AT") && matches!(self.peek_at(1), Kind::Word(w) if w == "TIME" || w == "LOCAL") {
                let at = self.bump().at;
                if self.eat_word("LOCAL") {
                    left = Expr { kind: ExprKind::AtTimeZone { value: Box::new(left), zone: None }, at, parentheses: Vec::new() };
                    continue;
                }
                self.word("TIME")?;
                self.word("ZONE")?;
                let zone = self.multiplicative()?;
                left = Expr { kind: ExprKind::AtTimeZone { value: Box::new(left), zone: Some(Box::new(zone)) }, at, parentheses: Vec::new() };
                continue;
            }
            let op_at = self.peek().at;
            let op = match self.peek().kind {
                Kind::Symbol("+") => Binary::Plus,
                Kind::Symbol("-") => Binary::Minus,
                Kind::Symbol("||") => Binary::Concat,
                _ => return Ok(left),
            };
            self.bump();
            let right = self.multiplicative()?;
            left = binary(op, left, right, op_at);
        }
    }

    fn multiplicative(&mut self) -> Parsed<Expr> {
        let mut left = self.signed()?;
        loop {
            let op_at = self.peek().at;
            let op = match self.peek().kind {
                Kind::Symbol("*") => Binary::Times,
                Kind::Symbol("/") => Binary::Divide,
                _ if self.is_word("MOD") => Binary::Modulo,
                _ => return Ok(left),
            };
            self.bump();
            let right = self.signed()?;
            left = binary(op, left, right, op_at);
        }
    }

    /// Identity and negation, below exponentiation: -2**2 is -(2**2).
    fn signed(&mut self) -> Parsed<Expr> {
        let op = match self.peek().kind {
            Kind::Symbol("+") => Unary::Plus,
            Kind::Symbol("-") => Unary::Minus,
            _ => return self.power(),
        };
        let at = self.bump().at;
        let value = self.signed()?;
        Ok(Expr { kind: ExprKind::Unary(op, Box::new(value)), at, parentheses: Vec::new() })
    }

fn power(&mut self) -> Parsed<Expr> {
        // `**` takes a primary after it, which may be in parentheses: 2**-1 and 2**2**3 are
        // errors of Oracle (PLS-00103, measured; 2**(-1) and 2**(2**3) are not).
        let left = self.primary()?;
        if self.is_symbol("**") {
            let op_at = self.bump().at;
            if !self.is_symbol("(") && matches!(self.peek().kind, Kind::Symbol("-" | "+" | "**")) {
                return self.unexpected("( case mod new null <an identifier> <a double-quoted delimited-identifier> <a bind variable>");
            }
            let right = self.primary()?;
            return Ok(binary(Binary::Power, left, right, op_at));
        }
        Ok(left)
    }

    /// searched_case_expression and simple_case_expression (LR 23, ch. 14, CASE Expression):
    /// CASE [selector] WHEN when THEN result ... [ELSE result] END.
    fn case_expression(&mut self) -> Parsed<Expr> {
        let at = self.bump().at;
        let selector = if self.is_word("WHEN") { None } else { Some(Box::new(self.expression()?)) };
        let mut whens = Vec::new();
        while self.eat_word("WHEN") {
            let when = self.expression()?;
            self.word("THEN")?;
            let result = self.expression()?;
            whens.push((when, result));
        }
        if whens.is_empty() {
            return self.unexpected("when");
        }
        let otherwise = if self.eat_word("ELSE") { Some(Box::new(self.expression()?)) } else { None };
        self.word("END")?;
        Ok(Expr { kind: ExprKind::Case { selector, whens, otherwise }, at, parentheses: Vec::new() })
    }

    /// EXTRACT(field FROM value) (SQL Language Reference 23, ch. 7, EXTRACT).
    fn extract_expression(&mut self) -> Parsed<Expr> {
        let at = self.peek().at;
        self.bump();
        self.symbol("(")?;
        let t = self.peek().clone();
        let field = match t.kind {
            Kind::Word(w) => {
                self.bump();
                Name { text: w, at: t.at }
            }
            _ => return self.unexpected("<an identifier>"),
        };
        self.word("FROM")?;
        let value = self.expression()?;
        self.symbol(")")?;
        Ok(Expr { kind: ExprKind::Extract { field, value: Box::new(value) }, at, parentheses: Vec::new() })
    }

    /// Whether the parentheses after the name here have an AS of their own, which no call of a subprogram has.
    fn has_as_in_arguments(&self) -> bool {
        let mut depth = 0;
        for t in &self.tokens[self.at + 1..] {
            match &t.kind {
                Kind::Symbol("(") => depth += 1,
                Kind::Symbol(")") => depth -= 1,
                Kind::Word(w) if w == "AS" && depth == 1 => return true,
                _ => {}
            }
            if depth == 0 {
                return false;
            }
        }
        false
    }

    /// CAST ( expr AS type_name ) (SQL Language Reference 23, ch. 7, CAST). In PL/SQL the
    /// type_name has no length, precision or scale (measured on Oracle Database Free 23.26.4:
    /// CAST(123 AS VARCHAR2(10)) is PLS-00103 at the parenthesis).
    fn cast_expression(&mut self) -> Parsed<Expr> {
        let alone = self.is_cast_alone();
        let at = self.bump().at;
        self.symbol("(")?;
        let value = self.expression()?;
        self.word("AS")?;
        let data_type = self.cast_type()?;
        if self.is_symbol(",") || self.is_word("DEFAULT") {
            return self.not_yet("CAST with a format, an NLS parameter or DEFAULT ON CONVERSION ERROR");
        }
        self.symbol(")")?;
        Ok(Expr { kind: ExprKind::Cast { value: Box::new(value), data_type, alone }, at, parentheses: Vec::new() })
    }

    /// Whether the CAST here is computed only once in the unit: no loop is around it, there is no GOTO, and each other CAST to INTEGER and the like is of another
    /// literal. Oracle computes the same CAST once, also of a copy of its variable, and gives the first use another value than those after it (measured on Oracle
    /// Database Free 23.26.4: `:1 := CAST('12.5' AS INTEGER); :2 := CAST('12.5' AS INTEGER);` gives 12.5 and 13).
    fn is_cast_alone(&self) -> bool {
        let is = |i: usize, word: &str| matches!(self.tokens.get(i).map(|t| &t.kind), Some(Kind::Word(w)) if w == word);
        let is_symbol = |i: usize, symbol: &str| matches!(self.tokens.get(i).map(|t| &t.kind), Some(Kind::Symbol(s)) if s.to_string() == symbol);
        let ends_loop = |i: usize| i > 0 && is(i - 1, "END");
        let loops = (0..self.at).filter(|&i| is(i, "LOOP")).fold(0i64, |n, i| if ends_loop(i) { n - 1 } else { n + 1 });
        if loops > 0 || (0..self.tokens.len()).any(|i| is(i, "GOTO")) {
            return false;
        }
        let literal = |i: usize| match self.tokens.get(i + 2).map(|t| &t.kind) {
            Some(Kind::Text { value, .. }) if is(i + 3, "AS") => Some(value),
            _ => None,
        };
        let to_integer = |i: usize| {
            let mut depth = 0;
            for n in i + 1..self.tokens.len() {
                if is_symbol(n, "(") {
                    depth += 1;
                } else if is_symbol(n, ")") {
                    depth -= 1;
                    if depth == 0 {
                        return ["INTEGER", "INT", "SMALLINT", "DECIMAL", "DEC", "NUMERIC"].iter().any(|t| is(n - 1, t));
                    }
                }
            }
            false
        };
        (0..self.tokens.len()).filter(|&i| i != self.at && is(i, "CAST") && is_symbol(i + 1, "(") && to_integer(i)).all(|i| matches!((literal(self.at), literal(i)), (Some(a), Some(b)) if a != b))
    }

    /// The type of a CAST: a name, or TIMESTAMP or INTERVAL YEAR TO MONTH or INTERVAL DAY TO
    /// SECOND, without a length, precision or scale.
    fn cast_type(&mut self) -> Parsed<DataType> {
        let at = self.peek().at;
        if self.is_word("TIMESTAMP") || self.is_word("INTERVAL") {
            let Kind::Word(w) = self.bump().kind else { unreachable!() };
            let first = Name { text: w, at };
            if first.text == "TIMESTAMP" {
                if self.is_symbol("(") {
                    return self.unexpected(". ) , @ % with default");
                }
                let name = self.time_zone(first)?;
                return Ok(DataType { name: vec![name], sizes: Vec::new(), semantics: None, attribute: None, at });
            }
            if self.eat_word("YEAR") {
                if self.is_symbol("(") {
                    return self.unexpected(". ) , @ % default");
                }
                self.word("TO")?;
                self.word("MONTH")?;
                return Ok(DataType { name: vec![Name { text: "INTERVAL YEAR TO MONTH".into(), at }], sizes: Vec::new(), semantics: None, attribute: None, at });
            }
            if self.eat_word("DAY") {
                if self.is_symbol("(") {
                    return self.unexpected(". ) , @ % default");
                }
                self.word("TO")?;
                self.word("SECOND")?;
                if self.is_symbol("(") {
                    return self.unexpected(". ) , @ % default");
                }
                return Ok(DataType { name: vec![Name { text: "INTERVAL DAY TO SECOND".into(), at }], sizes: Vec::new(), semantics: None, attribute: None, at });
            }
            return self.unexpected("day year");
        }
        let first = match &self.peek().kind {
            Kind::Word(w) => {
                let w = w.clone();
                self.bump();
                Name { text: w, at }
            }
            _ => self.name()?,
        };
        let mut name = vec![first];
        while self.eat_symbol(".") {
            name.push(self.name()?);
        }
        if self.is_symbol("(") {
            let fixed = matches!(name[0].text.as_str(), "CHAR" | "CHARACTER" | "NCHAR");
            if fixed {
                return self.unexpected(") , default varying large");
            }
            // Measured: CAST('1' AS VARCHAR2(10)) is PLS-00103 at the parenthesis, and Oracle
            // adds that "," was substituted for "(" to continue.
            let t = self.peek();
            return Err(Unparsed::Syntax {
                at: t.at,
                pls: 103,
                message: format!(
                    "Encountered the symbol \"{}\" when expecting one of the following:\n\n   . ) , @ % default\nThe symbol \",\" was substituted for \"(\" to continue.",
                    shown(&t.kind)
                ),
            });
        }
        Ok(DataType { name, sizes: Vec::new(), semantics: None, attribute: None, at })
    }

    fn primary(&mut self) -> Parsed<Expr> {
        let t = self.peek().clone();
        let at = t.at;
        let kind = match t.kind {
            Kind::Number(n) => {
                self.bump();
                ExprKind::Number(n)
            }
            Kind::Text { national: true, .. } => return self.not_yet("national character literals"),
            // Oracle takes them (2-62 of the SQL Language Reference 26), but the grammar of blocks
            // of the compiler does not have them yet, so they are refused as not yet done (T0475,
            // one of the lower-priority gaps of T0008).
            Kind::Text { alternative: true, .. } => return self.not_yet("the alternative quoting mechanism, q'...', which the grammar of blocks does not have yet"),
            Kind::Text { value, .. } => {
                self.bump();
                ExprKind::Text(value)
            }
            // A host variable, or an element of a host table: a host table of Pro*COBOL is a PL/SQL
            // table of INDEX BY BINARY_INTEGER in a block (Pro*COBOL Programmer's Guide 10.2, 6-10
            // to 6-13), and `:T(i)` is an element of it (measured: :1(2) in a block of Oracle
            // Database Free 23.26.4).
            Kind::Bind(b) => {
                self.bump();
                let mut e = Expr { kind: ExprKind::Bind(b), at, parentheses: Vec::new() };
                loop {
                    if self.eat_symbol(".") {
                        let name = self.component()?;
                        e = Expr { kind: ExprKind::Component { base: Box::new(e), name }, at, parentheses: Vec::new() };
                    } else if self.eat_symbol("(") {
                        let arguments = self.arguments()?;
                        e = Expr { kind: ExprKind::Element { base: Box::new(e), arguments }, at, parentheses: Vec::new() };
                    } else {
                        break;
                    }
                }
                if self.is_symbol("%") {
                    return self.not_yet("attributes");
                }
                return Ok(e);
            }
            Kind::Symbol("(") => {
                self.bump();
                let mut e = self.expression()?;
                self.symbol(")")?;
                e.parentheses.push(at);
                return Ok(e);
            }
            Kind::Word(w) if w == "NULL" => {
                self.bump();
                ExprKind::Null
            }
            Kind::Word(w) if w == "TRUE" || w == "FALSE" => {
                self.bump();
                ExprKind::Boolean(w == "TRUE")
            }
            Kind::Word(w) if w == "CASE" => return self.case_expression(),
            Kind::Word(w) if w == "EXTRACT" && matches!(self.peek_at(1), Kind::Symbol("(")) => return self.extract_expression(),
            Kind::Word(w) if w == "CAST" && matches!(self.peek_at(1), Kind::Symbol("(")) => return self.cast_expression(),
            // TREAT ( expr AS type ) and VALIDATE_CONVERSION ( expr AS type_name ) (SQL Language Reference 19, ch. 7).
            Kind::Word(w) if ["TREAT", "VALIDATE_CONVERSION"].contains(&w.as_str()) && self.has_as_in_arguments() => return self.not_yet(&format!("the function {w}")),
            Kind::Word(w) if ["DATE", "TIMESTAMP", "INTERVAL"].contains(&w.as_str()) && matches!(self.peek_at(1), Kind::Text { .. }) => {
                return self.datetime_literal()
            }
            // SQL%attribute (LR 23, 7.2.1); which ones there are the compilation tells.
            Kind::Word(w) if w == "SQL" && matches!(self.peek_at(1), Kind::Symbol("%")) => {
                self.bump();
                self.bump();
                let t = self.peek().clone();
                let attribute = match t.kind {
                    Kind::Word(a) => Name { text: a, at: t.at },
                    _ => return self.unexpected("<an identifier>"),
                };
                self.bump();
                if attribute.text == "BULK_EXCEPTIONS" {
                    if self.eat_symbol(".") {
                        let field = self.name()?;
                        if field.text != "COUNT" {
                            return self.unexpected("count");
                        }
                        ExprKind::SqlBulkExceptionCount(field.at)
                    } else if self.eat_symbol("(") {
                        let index = self.expression()?;
                        self.symbol(")")?;
                        self.symbol(".")?;
                        let field = self.name()?;
                        if field.text != "ERROR_INDEX" && field.text != "ERROR_CODE" {
                            return self.unexpected("error_index");
                        }
                        ExprKind::SqlBulkException { index: Box::new(index), field }
                    } else {
                        return self.unexpected(".");
                    }
                } else if self.is_symbol("(") {
                    if attribute.text != "BULK_ROWCOUNT" {
                        return self.not_yet("this attribute of SQL");
                    }
                    self.bump();
                    let index = self.expression()?;
                    self.symbol(")")?;
                    ExprKind::SqlBulkRowcount(Box::new(index))
                } else {
                    ExprKind::SqlAttribute(attribute)
                }
            }
            Kind::Word(w) if w == "SQL" => return self.not_yet("the attributes of SQL cursors"),
            Kind::Word(_) | Kind::Quoted(_) => {
                let mut name = vec![self.name()?];
                while self.eat_symbol(".") {
                    name.push(self.component()?);
                }
                if self.is_symbol("%") {
                    self.bump();
                    let t = self.peek().clone();
                    let attribute = match t.kind {
                        Kind::Word(w) => {
                            self.bump();
                            Name { text: w, at: t.at }
                        }
                        _ => return self.unexpected("<an identifier>"),
                    };
                    return Ok(Expr { kind: ExprKind::CursorAttribute { cursor: name, attribute }, at, parentheses: Vec::new() });
                }
                if self.is_symbol("@") {
                    return self.not_yet("database links");
                }
                if !self.eat_symbol("(") {
                    ExprKind::Name(name)
                } else {
                    let arguments = self.arguments()?;
                    // What follows an element or a call: a field or a method of it, or an
                    // element of it (LR 23, ch. 6, "Multidimensional Collections", Example 6-17).
                    let mut e = Expr { kind: ExprKind::Call { name, arguments }, at, parentheses: Vec::new() };
                    loop {
                        if self.eat_symbol(".") {
                            let name = self.component()?;
                            e = Expr { kind: ExprKind::Component { base: Box::new(e), name }, at, parentheses: Vec::new() };
                        } else if self.eat_symbol("(") {
                            let arguments = self.arguments()?;
                            e = Expr { kind: ExprKind::Element { base: Box::new(e), arguments }, at, parentheses: Vec::new() };
                        } else {
                            break;
                        }
                    }
                    if self.is_symbol("%") {
                        return self.not_yet("attributes");
                    }
                    return Ok(e);
                }
            }
            _ => return self.unexpected("( - + case mod new not null <an identifier> <a double-quoted delimited-identifier> <a bind variable>"),
        };
        Ok(Expr { kind, at, parentheses: Vec::new() })
    }
}

fn binary(op: Binary, left: Expr, right: Expr, op_at: Pos) -> Expr {
    let at = left.at;
    Expr { kind: ExprKind::Binary { op, left: Box::new(left), right: Box::new(right), op_at }, at, parentheses: Vec::new() }
}

/// The &'static str of a symbol, for comparing with [`Kind::Symbol`].
fn match_symbol(s: &str) -> &'static str {
    const ALL: &[&str] = &[
        "**", ":=", "=>", "||", "..", "<<", ">>", "<>", "!=", "~=", "^=", "<=", ">=", "+", "%", ".", "/", "(", ")", ":", ",", "*", "=",
        "<", ">", "@", ";", "-",
    ];
    ALL.iter().find(|x| **x == s).copied().unwrap_or("")
}

/// A block of PL/SQL, which is all of the text, with or without the semicolon after END. The
/// reserved words are those of the release.
/// An expression of the tokens of a statement of SQL, such as the index of a host-table element,
/// `:T(i)`, which must be all of them.
pub(crate) fn parse_expression(tokens: &[Token], reserved: &[&str]) -> Option<Expr> {
    let end = tokens.last().map_or(Pos::default(), |t| t.at);
    let mut all = tokens.to_vec();
    all.push(Token { kind: Kind::End, at: end });
    let mut p = Parser { tokens: all, at: 0, reserved };
    let e = p.expression().ok()?;
    (p.at == tokens.len()).then_some(e)
}

/// CREATE [OR REPLACE] [EDITIONABLE | NONEDITIONABLE] PROCEDURE or FUNCTION (LR 23, ch. 15,
/// "CREATE PROCEDURE Statement", "CREATE FUNCTION Statement"), with its body. Packages come
/// later.
pub fn parse_create(text: &str, reserved: &[&str]) -> Result<Create, Unparsed> {
    let tokens = tokens(text).map_err(|u| Unparsed::Syntax { at: u.at, pls: u.pls, message: u.message })?;
    let mut p = Parser { tokens, at: 0, reserved };
    p.word("CREATE")?;
    let mut replace = false;
    if p.eat_word("OR") {
        p.word("REPLACE")?;
        replace = true;
    }
    if !p.eat_word("EDITIONABLE") {
        p.eat_word("NONEDITIONABLE");
    }
    if p.eat_word("PACKAGE") {
        let at = p.tokens[p.at.saturating_sub(1)].at;
        let body = p.eat_word("BODY");
        let name = p.name()?;
        if p.is_word("AUTHID") {
            return p.not_yet("AUTHID of a package");
        }
        if !(p.eat_word("IS") || p.eat_word("AS")) {
            return p.not_yet("this form of package declaration");
        }
        let declarations = p.package_declarations()?;
        p.word("END")?;
        if p.is_name() {
            let end = p.name()?;
            if end.text != name.text {
                return Err(Unparsed::Syntax {
                    at: end.at,
                    pls: 113,
                    message: format!("END identifier '{}' must match '{}' at line {}, column {}", end.text, name.text, name.at.line, name.at.column),
                });
            }
        }
        p.symbol(";")?;
        if p.peek().kind != Kind::End {
            return p.unexpected("end-of-file");
        }
        return Ok(Create::Package(CreatePackage { replace, body, name, declarations, at }));
    }
    if !(p.is_word("PROCEDURE") || p.is_word("FUNCTION")) {
        return p.not_yet("this statement of CREATE");
    }
    let mut sub = p.subprogram()?;
    if sub.forward {
        return p.not_yet("a CREATE PROCEDURE or FUNCTION without a body");
    }
    sub.stored = true;
    if p.peek().kind != Kind::End {
        return p.unexpected("end-of-file");
    }
    Ok(Create::Subprogram(CreateSubprogram { replace, subprogram: sub }))
}

impl Parser<'_> {
/// The declarations of a package, until END: the items first and the subprograms after them, as
/// of a block.
fn package_declarations(&mut self) -> Parsed<Vec<Declaration>> {
    let mut out = Vec::new();
    let mut subprogram = false;
    while !self.is_word("END") {
        let is_subprogram = self.is_word("PROCEDURE") || self.is_word("FUNCTION");
        if !is_subprogram && subprogram && !self.is_word("PRAGMA") {
            return self.unexpected("begin function pragma procedure");
        }
        if is_subprogram {
            subprogram = true;
            out.push(Declaration::Subprogram(self.subprogram()?));
        } else {
            out.push(self.declaration()?);
        }
    }
    Ok(out)
}
}

pub fn parse(text: &str, reserved: &[&str]) -> Result<Block, Unparsed> {
    let tokens = tokens(text).map_err(|u| Unparsed::Syntax { at: u.at, pls: u.pls, message: u.message })?;
    let mut p = Parser { tokens, at: 0, reserved };
    let mut labels = Vec::new();
    while p.eat_symbol("<<") {
        labels.push(p.name()?);
        p.symbol(">>")?;
    }
    if !p.is_word("BEGIN") && !p.is_word("DECLARE") {
        return p.unexpected("begin declare");
    }
    let block = p.block(labels)?;
    p.eat_symbol(";");
    if p.peek().kind != Kind::End {
        return p.unexpected("end-of-file");
    }
    Ok(block)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reserved::plsql_reserved;

    fn block(t: &str) -> Block {
        parse(t, plsql_reserved("23").0).unwrap_or_else(|e| panic!("{t}: {e:?}"))
    }

    fn expr(t: &str) -> Expr {
        let b = block(&format!("BEGIN :1 := {t}; END;"));
        match &b.body[0].kind {
            StatementKind::Assign { value, .. } => value.clone(),
            k => panic!("{k:?}"),
        }
    }

    /// A tree of an expression, to compare them: (a op b).
    fn tree(e: &Expr) -> String {
        match &e.kind {
            ExprKind::Number(n) => n.clone(),
            ExprKind::Name(n) => n.iter().map(|n| n.text.as_str()).collect::<Vec<_>>().join("."),
            ExprKind::Unary(op, v) => format!("({op:?} {})", tree(v)),
            ExprKind::Binary { op, left: a, right: b, .. } => format!("({} {op:?} {})", tree(a), tree(b)),
            ExprKind::IsNull { value, not } => format!("({} IS{} NULL)", tree(value), if *not { " NOT" } else { "" }),
            ExprKind::IsNan { value, not } => format!("({} IS{} NAN)", tree(value), if *not { " NOT" } else { "" }),
            ExprKind::IsInfinite { value, not } => format!("({} IS{} INFINITE)", tree(value), if *not { " NOT" } else { "" }),
            k => format!("{k:?}"),
        }
    }

    /// Table 3-3 (LR 23, 3-30): ** before identity and negation, before * and /, before +, - and
    /// ||, before comparisons, before NOT, before AND, before OR.
    #[test]
    fn precedence_of_table_3_3() {
        assert_eq!(tree(&expr("1+2**2")), "(1 Plus (2 Power 2))");
        assert_eq!(tree(&expr("-2**2")), "(Minus (2 Power 2))");
        assert_eq!(tree(&expr("2**(-1)")), "(2 Power (Minus 1))");
        assert_eq!(tree(&expr("a mod b * c")), "((A Modulo B) Times C)");
        // The exponent of ** is a primary: 2**-1 and 2**2**3 are errors of Oracle.
        for bad in ["BEGIN :1 := 2**-1; END;", "BEGIN :1 := 2**2**3; END;"] {
            assert!(matches!(parse(bad, plsql_reserved("23").0), Err(Unparsed::Syntax { pls: 103, .. })), "{bad}");
        }
        assert_eq!(tree(&expr("a+b*c")), "(A Plus (B Times C))");
        assert_eq!(tree(&expr("a-b-c")), "((A Minus B) Minus C)");
        assert_eq!(tree(&expr("a||b+c")), "((A Concat B) Plus C)");
        assert_eq!(tree(&expr("a or b and not c = d")), "(A Or (B And (Not (C Equal D))))");
        assert_eq!(tree(&expr("a+1 is not null")), "((A Plus 1) IS NOT NULL)");
        assert_eq!(tree(&expr("(1+2)**2")), "((1 Plus 2) Power 2)");
    }

    /// Block (ch. 14): labels, declarations, the body, END with the label.
    #[test]
    fn blocks() {
        let b = block("<<outer>> DECLARE x NUMBER(5,2) NOT NULL := 1; c CONSTANT VARCHAR2(10 CHAR) DEFAULT 'a'; BEGIN NULL; BEGIN x := 2; END; END outer;");
        assert_eq!(b.labels[0].text, "OUTER");
        assert_eq!(b.declarations.len(), 2);
        assert_eq!(b.body.len(), 2);
        match &b.declarations[1] {
            Declaration::Variable { constant, data_type, .. } => {
                assert!(constant);
                assert_eq!(data_type.semantics.as_deref(), Some("CHAR"));
            }
            other => panic!("{other:?}"),
        }
        // Without the semicolon at the end, as Pro*COBOL has it.
        block("BEGIN NULL; END");
    }

    /// A body has a statement at least; a reserved word is no name (3-7).
    #[test]
    fn syntax_errors() {
        let e = parse("BEGIN END;", plsql_reserved("23").0).unwrap_err();
        assert!(matches!(&e, Unparsed::Syntax { pls: 103, message, .. } if message.starts_with("Encountered the symbol \"END\"")), "{e:?}");
        let e = parse("DECLARE table NUMBER; BEGIN NULL; END;", plsql_reserved("23").0).unwrap_err();
        assert!(matches!(&e, Unparsed::Syntax { pls: 103, .. }), "{e:?}");
        let e = parse("BEGIN NULL; END; x", plsql_reserved("23").0).unwrap_err();
        assert!(matches!(&e, Unparsed::Syntax { pls: 103, .. }), "{e:?}");
    }

    /// What a later unit does is refused, not taken.
    #[test]
    fn later_units_are_refused() {
        for t in [
            "DECLARE PRAGMA AUTONOMOUS_TRANSACTION; BEGIN NULL; END;",
            "BEGIN NULL; EXCEPTION END;",
            "DECLARE x TIMESTAMP WITH TIME ZONE := TIMESTAMP '2024-01-01 00:00:00 US/Eastern'; BEGIN NULL; END;",
        ] {
            assert!(matches!(parse(t, plsql_reserved("23").0), Err(Unparsed::NotYet { .. })), "{t}");
        }
    }

    /// The iterator of LR 23, ch. 14: iterands with MUTABLE, IMMUTABLE and a type; the stepped
    /// range with BY; a single expression and REPEAT; VALUES OF, INDICES OF and PAIRS OF; several
    /// controls; the stopping predicate WHILE and the skipping predicate WHEN.
    #[test]
    fn for_iterators() {
        let b = block(
            "BEGIN \
             FOR i IN 1..9 BY 2, REVERSE 9..1 WHILE i > 3 WHEN i <> 5 LOOP NULL; END LOOP; \
             FOR i MUTABLE PLS_INTEGER, j IMMUTABLE IN PAIRS OF v LOOP NULL; END LOOP; \
             FOR i NUMBER(5,1) IN 1.0 .. 3.0 LOOP NULL; END LOOP; \
             FOR i IN 1, REPEAT i * 2 WHILE i < 100 LOOP NULL; END LOOP; \
             FOR i IN REVERSE VALUES OF v, INDICES OF v LOOP NULL; END LOOP; \
             END;",
        );
        let StatementKind::For { iterands, controls, .. } = &b.body[0].kind else { panic!("{:?}", b.body[0].kind) };
        assert_eq!(iterands.len(), 1);
        assert_eq!(iterands[0].data_type, None);
        assert_eq!(controls.len(), 2);
        assert!(matches!(&controls[0].kind, IterationKind::Stepped { step: Some(_), .. }) && !controls[0].reverse);
        assert!(controls[0].stopping.is_none() && controls[0].skipping.is_none());
        assert!(controls[1].reverse && controls[1].stopping.is_some() && controls[1].skipping.is_some());
        let StatementKind::For { iterands, controls, .. } = &b.body[1].kind else { panic!() };
        assert_eq!(iterands.len(), 2);
        assert_eq!(iterands[0].mutable, Some(true));
        assert!(iterands[0].data_type.is_some());
        assert_eq!(iterands[1].mutable, Some(false));
        assert!(iterands[1].data_type.is_none());
        assert!(matches!(controls[0].kind, IterationKind::PairsOf(_)));
        let StatementKind::For { iterands, .. } = &b.body[2].kind else { panic!() };
        assert!(iterands[0].data_type.as_ref().is_some_and(|t| t.sizes.len() == 2));
        let StatementKind::For { controls, .. } = &b.body[3].kind else { panic!() };
        assert!(matches!(controls[0].kind, IterationKind::Single { repeat: false, .. }));
        assert!(matches!(controls[1].kind, IterationKind::Single { repeat: true, .. }) && controls[1].stopping.is_some());
        let StatementKind::For { controls, .. } = &b.body[4].kind else { panic!() };
        assert!(controls[0].reverse && matches!(controls[0].kind, IterationKind::ValuesOf(_)));
        assert!(!controls[1].reverse && matches!(controls[1].kind, IterationKind::IndicesOf(_)));
        let b = block("BEGIN FOR r IN (SELECT 1 FROM DUAL) LOOP NULL; END LOOP; END;");
        let StatementKind::For { controls, .. } = &b.body[0].kind else { panic!() };
        assert!(matches!(controls[0].kind, IterationKind::Query(_)));
    }

    /// Static SQL (LR 23, 7.1.1): the tokens up to the semicolon at depth 0, INTO and its
    /// targets of SELECT among them; SQL%attribute; what a later unit does is refused.
    #[test]
    fn static_sql() {
        let b = block("BEGIN SELECT COUNT(*), MAX(s) INTO :1, x FROM t WHERE n IN (1, 2); UPDATE t SET s = ';'; COMMIT; :2 := SQL%ROWCOUNT; END;");
        match &b.body[0].kind {
            StatementKind::Sql(q) => {
                assert_eq!(q.kind, SqlKind::Select);
                assert_eq!(q.targets.len(), 2);
                let into = q.into.clone().unwrap();
                assert!(matches!(&q.tokens[into.start].kind, Kind::Word(w) if w == "INTO"));
                assert!(matches!(&q.tokens[into.end].kind, Kind::Word(w) if w == "FROM"));
                assert!(matches!(&q.tokens.last().unwrap().kind, Kind::Symbol(")")));
            }
            k => panic!("{k:?}"),
        }
        assert!(matches!(&b.body[1].kind, StatementKind::Sql(q) if q.kind == SqlKind::Update && q.tokens.len() == 6));
        assert!(matches!(&b.body[2].kind, StatementKind::Sql(q) if q.kind == SqlKind::Commit));
        assert!(matches!(&b.body[3].kind, StatementKind::Assign { value: Expr { kind: ExprKind::SqlAttribute(a), .. }, .. } if a.text == "ROWCOUNT"));
        assert!(matches!(parse("BEGIN SELECT n FROM t; END;", plsql_reserved("23").0), Err(Unparsed::NotYet { .. })));
        // RETURNING ... BULK COLLECT INTO (LR 23, ch. 13, "BULK COLLECT Clause"; ch. 14,
        // "RETURNING INTO Clause"): BULK COLLECT, INTO and the targets are the part which the
        // database text does not have.
        let b = block("BEGIN DELETE FROM t RETURNING n BULK COLLECT INTO :1; END;");
        match &b.body[0].kind {
            StatementKind::Sql(q) => {
                let r = q.returning.as_ref().unwrap();
                assert!(r.bulk);
                assert_eq!(r.exprs, 1);
                assert_eq!(r.targets.len(), 1);
                assert!(matches!(&q.tokens[r.into.start].kind, Kind::Word(w) if w == "BULK"));
                assert!(matches!(&q.tokens[r.into.start + 1].kind, Kind::Word(w) if w == "COLLECT"));
                assert!(matches!(&q.tokens[r.into.start + 2].kind, Kind::Word(w) if w == "INTO"));
                assert_eq!(r.into.end, q.tokens.len());
                assert!(matches!(&q.tokens.last().unwrap().kind, Kind::Bind(b) if b == "1"));
            }
            k => panic!("{k:?}"),
        }
        // EXECUTE IMMEDIATE ... RETURNING BULK COLLECT INTO (LR 23, ch. 14, "EXECUTE IMMEDIATE
        // Statement"): BULK COLLECT after RETURNING.
        let b = block("BEGIN EXECUTE IMMEDIATE 'DELETE FROM t RETURNING n INTO :1' RETURNING BULK COLLECT INTO v; END;");
        match &b.body[0].kind {
            StatementKind::ExecuteImmediate { returning, returning_bulk, bulk, .. } => {
                assert!(!bulk);
                assert!(*returning_bulk);
                assert_eq!(returning.len(), 1);
            }
            k => panic!("{k:?}"),
        }
        // RETURNING ... INTO (LR 23, ch. 14): the expressions stay, and INTO and its targets are
        // the part which the database text does not have.
        let b = block("BEGIN INSERT INTO t VALUES (1) RETURNING n + 1, s INTO :1, :2; END;");
        match &b.body[0].kind {
            StatementKind::Sql(q) => {
                let r = q.returning.as_ref().unwrap();
                assert!(!r.bulk);
                assert_eq!(r.exprs, 2);
                assert_eq!(r.targets.len(), 2);
                assert!(matches!(&q.tokens[r.into.start].kind, Kind::Word(w) if w == "INTO"));
                assert_eq!(r.into.end, q.tokens.len());
                assert!(matches!(&q.tokens.last().unwrap().kind, Kind::Bind(b) if b == "2"));
            }
            k => panic!("{k:?}"),
        }
        // BULK COLLECT INTO (LR 23, ch. 13): BULK COLLECT and INTO begin the part which the
        // database text does not have.
        let b = block("BEGIN SELECT n BULK COLLECT INTO :1 FROM t; END;");
        match &b.body[0].kind {
            StatementKind::Sql(q) => {
                assert!(q.bulk);
                assert_eq!(q.targets.len(), 1);
                let into = q.into.clone().unwrap();
                assert!(matches!(&q.tokens[into.start].kind, Kind::Word(w) if w == "BULK"));
                assert!(matches!(&q.tokens[into.end].kind, Kind::Word(w) if w == "FROM"));
            }
            k => panic!("{k:?}"),
        }
        // SQL%BULK_ROWCOUNT(index) (LR 23, ch. 13).
        let b = block("BEGIN :1 := SQL%BULK_ROWCOUNT(2); END;");
        assert!(matches!(&b.body[0].kind, StatementKind::Assign { value: Expr { kind: ExprKind::SqlBulkRowcount(_), .. }, .. }));
        // FORALL Statement (LR 23, ch. 14, "FORALL Statement"): its DML statement is static SQL.
        let b = block("BEGIN FORALL i IN 1 .. 2 DELETE FROM t WHERE n = a(i); END;");
        match &b.body[0].kind {
            StatementKind::Forall { index, bounds: ForallBounds::Range { .. }, save_exceptions: false, dml } => {
                assert_eq!(index.text, "I");
                assert_eq!(dml.kind, SqlKind::Delete);
            }
            k => panic!("{k:?}"),
        }
        // LOCK TABLE, SET TRANSACTION and SELECT INTO with a WITH clause (LR 23, 7.1).
        let b = block("BEGIN LOCK TABLE t IN SHARE MODE; SET TRANSACTION READ ONLY; WITH w AS (SELECT 1 n FROM DUAL) SELECT n INTO :1 FROM w; END;");
        assert!(matches!(&b.body[0].kind, StatementKind::Sql(q) if q.kind == SqlKind::LockTable && q.tokens.len() == 6));
        assert!(matches!(&b.body[1].kind, StatementKind::Sql(q) if q.kind == SqlKind::SetTransaction && q.targets.is_empty()));
        assert!(matches!(&b.body[2].kind, StatementKind::Sql(q) if q.kind == SqlKind::Select && q.targets.len() == 1 && q.into.is_some()));
    }

    /// Exceptions (LR 23, ch. 14: Exception Declaration, EXCEPTION_INIT Pragma, Exception
    /// Handler, RAISE Statement); a call of a procedure is parsed, and refused when it compiles
    /// unless it is RAISE_APPLICATION_ERROR.
    #[test]
    fn exceptions() {
        let b = block("DECLARE e EXCEPTION; PRAGMA EXCEPTION_INIT(e, -20001); BEGIN RAISE e; EXCEPTION WHEN e OR NO_DATA_FOUND THEN RAISE; WHEN OTHERS THEN p(1); END;");
        assert_eq!(b.declarations.len(), 2);
        assert!(matches!(&b.declarations[1], Declaration::ExceptionInit { code, .. } if code.text == "-20001"));
        assert!(matches!(&b.body[0].kind, StatementKind::Raise(Some(n)) if n[0].text == "E"));
        assert_eq!(b.handlers.len(), 2);
        assert_eq!(b.handlers[0].choices.len(), 2);
        assert!(!b.handlers[0].others && b.handlers[1].others);
        assert!(matches!(&b.handlers[0].body.statements[0].kind, StatementKind::Raise(None)));
        assert!(matches!(&b.handlers[1].body.statements[0].kind, StatementKind::Call { arguments, .. } if arguments.len() == 1));
    }
}
