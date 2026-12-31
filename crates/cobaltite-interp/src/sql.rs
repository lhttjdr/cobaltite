//! EXEC SQL. There is no database: a description of the input has the answers. What a
//! statement does is in `cobaltite_description::sql`, which compiled programs use too; here is
//! where the interpreter has the host variables.

use std::ops::Range;
use std::rc::Rc;

use cobaltite_description::sql::{self, Memory, Seen};
use cobaltite_ir::{declared_uses, occurrence, Address, Area, AreasUse, Argument, Expression, Passing, Place, Position, Returning, Sql, SqlAction, Subscript};
use cobaltite_runtime::pointer::RecordNumber;
use cobaltite_runtime::statements::Wrong;
use cobaltite_runtime::{Decimal, Kind};

use crate::memory::STORAGE;
use crate::{Machine, Problem, Result1};

pub(crate) use sql::Session;

/// An SQL statement which was executed.
#[derive(Clone, Debug)]
pub struct Statement {
    /// The index of the program.
    pub program: usize,
    pub position: Position,
    /// Its step in the flow of the program.
    pub step: usize,
    /// As it is in the program.
    pub text: String,
    /// If it is a PREPARE or EXECUTE IMMEDIATE: the statement which the program
    /// has put together.
    pub dynamic: Option<String>,
    /// If it is an EXECUTE, EXECUTE IMMEDIATE or FETCH: the dynamic statement
    /// which is executed, or the one which the row comes from.
    pub executes: Option<String>,
    /// The host variables which it uses, and what was in them. `None` for NULL.
    pub values: Vec<(String, Option<String>)>,
    /// `None` if the description does not have what it needs, so that the
    /// program did not get any further, or if it is [`Statement::partial`].
    pub code: Option<i32>,
    /// Only part of the text of the statement which it executes is known, with
    /// `cobaltite_runtime::unknown::PART` for the rest, so what it does is not known.
    pub partial: bool,
    /// How it ended, as the program got it, see [`Seen::ending`].
    pub ending: Option<cobaltite_description::Ending>,
}

fn to_wrong(p: Problem) -> Wrong {
    match p {
        Problem::Text(t) => Wrong::Text(t),
        Problem::Fault(f) => Wrong::Fault(f),
        Problem::Output(e) => Wrong::Text(cobaltite_runtime::end_of_run::io_text(&e)),
    }
}

fn prefix_text(text: &str, size: usize) -> &str {
    let mut end = text.len().min(size);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

impl Memory for Machine<'_> {
    type Place = Place;

    fn name<'a>(&'a self, p: &'a Place) -> &'a str {
        &p.name
    }

    fn kind<'a>(&'a self, p: &'a Place) -> &'a Kind {
        &p.kind
    }

    fn bytes(&self, p: &Place) -> Result<&[u8], Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        self.unknown.check(range.clone(), &p.name).map_err(Wrong::Text)?;
        // What SQL reads of storage, as an input host variable, must not be undefined (`undefined::stored_into`).
        self.undefined.check(range.clone(), &p.name, &self.programs[self.current.program].unspecified).map_err(Wrong::Text)?;
        Ok(&self.memory[range])
    }

    fn size(&self, p: &Place) -> Result<usize, Wrong> {
        // Of what SET DESCRIPTOR kept, also where its storage is gone: DATA without REF has its values.
        if matches!(p.area, Area::Address(_)) {
            return Ok(p.size);
        }
        Ok(self.range(p).map_err(to_wrong)?.len())
    }

    fn bytes_part(&self, p: &Place, offset: usize, length: usize) -> Result<&[u8], Wrong> {
        let range = self.part_range(p, offset, length)?;
        self.unknown.check(range.clone(), &p.name).map_err(Wrong::Text)?;
        self.undefined.check(range.clone(), &p.name, &self.programs[self.current.program].unspecified).map_err(Wrong::Text)?;
        Ok(&self.memory[range])
    }

    fn bytes_mut_part(&mut self, p: &Place, offset: usize, length: usize) -> Result<&mut [u8], Wrong> {
        let range = self.part_range(p, offset, length)?;
        self.defines(&range);
        Ok(&mut self.memory[range])
    }

    fn bytes_mut(&mut self, p: &Place) -> Result<&mut [u8], Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        self.defines(&range);
        Ok(&mut self.memory[range])
    }

    fn text_bytes(&self, p: &Place) -> Result<(&[u8], Vec<Range<usize>>), Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        self.undefined.check(range.clone(), &p.name, &self.programs[self.current.program].unspecified).map_err(Wrong::Text)?;
        let unknown = self.unknown.within(&range).into_iter().map(|(r, _)| r).collect();
        Ok((&self.memory[range], unknown))
    }

    fn not_known(&mut self, p: &Place, why: &str) -> Result<(), Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        self.unknown.mark(range, why);
        Ok(())
    }

    fn not_known_part(&mut self, p: &Place, offset: usize, length: usize, why: &str) -> Result<(), Wrong> {
        let range = self.part_range(p, offset, length)?;
        self.unknown.mark(range, why);
        Ok(())
    }

    fn follows_not_known(&self) -> bool {
        true
    }

    fn hexadecimal(&self, p: &Place) -> Result<Decimal, Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        self.unknown.check(range.clone(), &p.name).map_err(Wrong::Text)?;
        self.undefined.check(range, &p.name, &self.programs[self.current.program].unspecified).map_err(Wrong::Text)?;
        self.evaluate(&Expression::Item(p.clone())).map_err(to_wrong)
    }

    fn at_address(&self, pointer: &Place, size: usize, kind: Kind, name: &str) -> Result<Place, Wrong> {
        let address = self.address(&Address::In(pointer.clone())).map_err(to_wrong)?;
        self.place_at(address, size, kind, name).map_err(to_wrong)
    }

    fn at_number_address(&self, address: u64, size: usize, kind: Kind, name: &str) -> Result<Place, Wrong> {
        self.place_at(address, size, kind, name).map_err(to_wrong)
    }

    fn number_at(&self, pointer: &Place, size: usize) -> Result<Vec<RecordNumber>, Wrong> {
        let address = self.address(&Address::In(pointer.clone())).map_err(to_wrong)?;
        Ok(self.addresses.borrow().numbers_at(address, size))
    }

    fn part_of(&self, p: &Place, offset: usize, size: usize, kind: Kind) -> Place {
        Place { address: p.address + offset, size, kind: Rc::new(kind), ..p.clone() }
    }

    fn table(&self, p: &Place, count: u64, size: usize, kind: Kind) -> Place {
        let first = Subscript { value: Expression::Number(Decimal::new(1, 0)), max: count, stride: size, within: None, is_asked: true };
        Place { size, kind: Rc::new(kind), subscripts: vec![first], ..p.clone() }
    }

    fn lasting(&self, p: &Place, occurs: Option<u64>) -> Result<Place, Wrong> {
        if matches!(p.area, Area::Address(_)) {
            return Ok(p.clone());
        }
        let at = |p: &Place| self.range(p).map_err(to_wrong);
        // A table, whose elements are one after the other.
        let (all, size, subscripts) = match occurs.filter(|_| !p.subscripts.is_empty()) {
            Some(count) => {
                let first = at(&occurrence(p, 1))?;
                let stride = if count > 1 { at(&occurrence(p, 2))?.start - first.start } else { first.len() };
                let element = Subscript { value: Expression::Number(Decimal::new(1, 0)), max: count, stride, within: None, is_asked: true };
                (first.start..first.start + (count.max(1) as usize - 1) * stride + first.len(), first.len(), vec![element])
            }
            None => {
                let all = at(p)?;
                (all.clone(), all.len(), Vec::new())
            }
        };
        let area = Area::Address(self.addresses.borrow().hold(all));
        Ok(Place { name: p.name.clone(), area, address: 0, size, kind: p.kind.clone(), subscripts, cut: None, slides: None, part: None, item: None })
    }

    fn is_there(&self, p: &Place) -> bool {
        match p.area {
            Area::Address(address) => self.addresses.borrow().is_there(address),
            _ => true,
        }
    }
}

impl Machine<'_> {
    /// `length` bytes of a place from `offset` on, for `Memory::bytes_part` and `bytes_mut_part`.
    fn part_range(&self, p: &Place, offset: usize, length: usize) -> Result<Range<usize>, Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        if offset + length > range.len() {
            return Err(Wrong::Text(format!("{} has {} bytes, not {}", p.name, range.len(), offset + length)));
        }
        Ok(range.start + offset..range.start + offset + length)
    }

    /// The integer in an argument of a routine of SQLLIB, which was found at `range`.
    fn oracle_argument(&self, a: &Argument, range: &Range<usize>, what: &str) -> Result1<i128> {
        self.argument_bytes(range.clone(), &a.place.name).map_err(Problem::Text)?;
        let value = self.memory.during(STORAGE, || self.evaluate(&Expression::Item(a.place.clone())))?;
        value.to_integer().ok_or_else(|| Problem::Text(format!("{what} {} is not an integer", a.place.name)))
    }

    /// The handle in an argument of CALL "SQLROWIDGET", see [`sql::handle_in`].
    fn oracle_handle(&self, a: &Argument, range: &Range<usize>, what: &str) -> Result1<u64> {
        let bytes = self.argument_bytes(range.clone(), &a.place.name).map_err(Problem::Text)?;
        sql::handle_in(&a.place.kind, &bytes, what).map_err(Problem::Text)
    }

    /// The runtime context of CALL "SQLROWIDGET", `None` for the default one: a null address, as
    /// NULL and OMITTED pass, or 0 BY VALUE (Pro*COBOL Programmer's Guide 10.2, 4-27); else an
    /// item of SQL-CONTEXT, see [`sql::context_in`].
    fn oracle_context(&self, a: &Argument, range: &Range<usize>) -> Result1<Option<u64>> {
        if matches!(a.passing, Passing::Omitted) {
            return Ok(None);
        }
        let bytes = self.argument_bytes(range.clone(), &a.place.name).map_err(Problem::Text)?;
        match a.passing {
            Passing::Value(_) => sql::default_context_in(&a.place.kind, &bytes).map(|()| None),
            _ => sql::context_in(&a.place.kind, &bytes).map(Some),
        }
        .map_err(Problem::Text)
    }

    /// Puts an integer into an argument of a routine of SQLLIB, which was found at `range`.
    fn oracle_put(&mut self, a: &Argument, range: &Range<usize>, n: i128) -> Result1<()> {
        let range = range.clone();
        self.defines(&range);
        let kind = a.place.kind.clone();
        self.give(&a.place.name, &kind, range, &cobaltite_description::Value::Number(Decimal::new(n, 0)))
    }

    /// CALL of a routine of the SQLLIB of Pro*COBOL: SQLADR, SQLPRC, SQLPR2 and SQLNUL (Pro*COBOL
    /// Programmer's Guide 11-10, 11-14, 11-15), SQLGLM and SQLGLS (8-9, 8-16), and SQLROWIDGET
    /// (10.2, 4-27). Gives whether
    /// it was one.
    pub(crate) fn call_oracle(&mut self, name: &str, arguments: &[Argument], returning: Option<&Returning>) -> Result1<bool> {
        if self.programs[self.current.program].oracle.is_none() {
            return Ok(false);
        }
        let routine = name.to_uppercase();
        let count = match routine.as_str() {
            "SQLADR" | "SQLROWIDGET" => 2,
            "SQLPRC" | "SQLPR2" | "SQLNUL" | "SQLGLM" | "SQLGLS" => 3,
            _ => return Ok(false),
        };
        self.returning_from(name, returning)?;
        self.eib_outside(name, false, arguments)?;
        // The runtime context of SQLROWIDGET can be a null address (4-27), which NULL and OMITTED pass.
        let args: Vec<&Argument> = arguments.iter().filter(|a| routine == "SQLROWIDGET" || !matches!(a.passing, Passing::Omitted)).collect();
        if args.len() != count {
            return Err(Problem::Text(format!("CALL \"{routine}\" needs {count} arguments, not {}", args.len())));
        }
        // All are found before the routine reads or changes one, as those of every CALL: one of them can be a subscript of another.
        let at = args.iter().map(|a| if matches!(a.passing, Passing::Omitted) { Ok(0..0) } else { self.range(&a.place) }).collect::<Result1<Vec<Range<usize>>>>()?;
        match routine.as_str() {
            // "A call to SQLADR stores the address of BUFFER in ADDRESS."
            "SQLADR" => {
                let address = self.address_at(at[0].start, &args[0].place.name)?;
                self.oracle_put(args[1], &at[1], address as i128)?;
            }
            // "VALUE-TYPE: a 2-byte integer variable that stores the datatype code of a
            // select-list column. TYPE-CODE: ... the datatype code of the select-list column
            // with the high-order bit cleared. NULL-STATUS: ... 1 means that the column allows
            // NULLs; 0 means that it does not."
            "SQLNUL" => {
                let bits = (self.oracle_argument(args[0], &at[0], "VALUE-TYPE")? & 0xFFFF) as u16;
                let status = i128::from(bits & 0x8000 != 0);
                let code = i128::from(bits & 0x7FFF);
                self.oracle_put(args[1], &at[1], code)?;
                self.oracle_put(args[2], &at[2], status)?;
            }
            // "LENGTH: an integer variable that stores the length of a NUMBER value. The scale
            // and precision of the value are stored in the low and next-higher bytes,
            // respectively." The scale is a signed byte of 0..127 or -128..-1 in two's
            // complement. For the datatypes of Table 11-4 on 11-15, whose scale is -127, SQLPRC
            // gives zero and SQLPR2 gives what the table has.
            "SQLPRC" | "SQLPR2" => {
                let len = self.oracle_argument(args[0], &at[0], "LENGTH")?;
                let precision = (len >> 8) & 0xFF;
                let scale = i128::from((len & 0xFF) as u8 as i8);
                let floating = scale == -127;
                let (p, s) = match (routine.as_str(), floating) {
                    ("SQLPRC", true) => (0, 0),
                    _ => (precision, scale),
                };
                self.oracle_put(args[1], &at[1], p)?;
                self.oracle_put(args[2], &at[2], s)?;
            }
            // "SQLROWIDGET enables you to retrieve the ROWID of the last row inserted, updated, or
            // selected. SQLROWIDGET requires a context or NULL and a ROWID as its arguments"
            // (Pro*COBOL Programmer's Guide 10.2, 4-27).
            "SQLROWIDGET" => {
                let context = self.oracle_context(args[0], &at[0])?;
                if matches!(args[1].passing, Passing::Omitted) {
                    return Err(Problem::Text("CALL \"SQLROWIDGET\" needs a universal ROWID, not a null address (Pro*COBOL Programmer's Guide 10.2, 4-27)".into()));
                }
                let rowid = self.oracle_handle(args[1], &at[1], "the universal ROWID")?;
                self.sql.rowid_get(context, rowid).map_err(Problem::Text)?;
            }
            // "MSG-TEXT ... The field in which to store the error message. (Oracle9i blank-pads
            // to the end of this field.)", MSG-LENGTH "the actual length of the error message"
            // (Pro*COBOL Programmer's Guide 10.2, 8-9, 8-10).
            "SQLGLM" | "SQLGLS" if self.sql.unknown.is_some() => {
                let why = self.sql.unknown.clone().unwrap_or_default();
                return Err(Problem::Text(format!("CALL \"{routine}\" gives what is not known, as it comes from {why}")));
            }
            "SQLGLM" => {
                let max = self.oracle_argument(args[1], &at[1], "MAX-SIZE")?;
                let size = at[0].len();
                let message = self.sql.last_message.clone().unwrap_or_default();
                let limit = if max < 0 { 0 } else { usize::try_from(max).unwrap_or(usize::MAX).min(size).min(512) };
                if !matches!(&*args[0].place.kind, Kind::Text | Kind::RightText) {
                    return Err(Problem::Text(format!("CALL \"SQLGLM\": {} is not PIC X", args[0].place.name)));
                }
                // In bytes of the character set of NLS_LANG, as SQLERRMC (`sql::message_start_in`).
                let bytes = match self.described.as_ref().map(|d| d.description.clone()) {
                    Some(d) => sql::message_start_in(&d, &message, self.sql.last_message_chars.as_ref(), limit).map_err(Problem::Text)?,
                    None => prefix_text(&message, limit).as_bytes().to_vec(),
                };
                let range = at[0].clone();
                self.defines(&range);
                let kind = args[0].place.kind.clone();
                cobaltite_description::given::give_text_bytes(&args[0].place.name, &kind, &mut self.memory[range], &bytes, &message).map_err(|w| match w {
                    Wrong::Text(t) => Problem::Text(t),
                    Wrong::Fault(f) => Problem::Fault(f),
                })?;
                self.oracle_put(args[2], &at[2], bytes.len() as i128)?;
            }
            // "SQLSTM ... blank padded to the length of the buffer. STMLEN returns the actual
            // number of bytes in the returned statement text, not counting the blank padding.
            // However, STMLEN returns a zero if an error occurred. ... SQLFC ... the SQL
            // function code for the SQL command in the statement" (G 10.2, 8-16, 8-17).
            "SQLGLS" => {
                let stmlen_in = self.oracle_argument(args[1], &at[1], "STMLEN")?;
                let size = at[0].len();
                let valid = matches!(&*args[0].place.kind, Kind::Text | Kind::RightText) && stmlen_in >= 0 && (stmlen_in as usize) <= size;
                if !matches!(&*args[0].place.kind, Kind::Text | Kind::RightText) {
                    return Err(Problem::Text(format!("CALL \"SQLGLS\": {} is not PIC X", args[0].place.name)));
                }
                // The bytes which Pro*COBOL has for the text, with the codes of the source
                // (`sql::statement_start_in`).
                let (bytes, text, code) = match (valid, self.sql.last_statement.clone()) {
                    (true, Some(last)) => {
                        let limit = stmlen_in as usize;
                        let bytes = match self.described.as_ref().map(|d| d.description.clone()) {
                            Some(d) => sql::statement_start_in(&d, &last, limit).map_err(Problem::Text)?,
                            None => unreachable!("CALL \"SQLGLS\" after a statement, which needs a description of the input"),
                        };
                        (bytes, last.text, last.code)
                    }
                    _ => (Vec::new(), String::new(), 0),
                };
                let range = at[0].clone();
                self.defines(&range);
                let kind = args[0].place.kind.clone();
                cobaltite_description::given::give_text_bytes(&args[0].place.name, &kind, &mut self.memory[range], &bytes, &text).map_err(|w| match w {
                    Wrong::Text(t) => Problem::Text(t),
                    Wrong::Fault(f) => Problem::Fault(f),
                })?;
                self.oracle_put(args[1], &at[1], bytes.len() as i128)?;
                self.oracle_put(args[2], &at[2], code as i128)?;
            }
            _ => unreachable!("it is one of the routines"),
        }
        Ok(true)
    }

    pub(crate) fn sql(&mut self, s: &Sql, position: &Position) -> Result1<()> {
        let Some(d) = &mut self.described else { return Err(Problem::Text("EXEC SQL needs a description of the input".into())) };
        let description = d.description.clone();
        let mut given = std::mem::take(&mut d.answers);
        let recording = d.statements.is_some();
        let id = self.current.program;
        let programs = self.programs;
        let p = &programs[id];
        let cursor = s.action.cursor();
        let declared = cursor.filter(|_| matches!(s.action, SqlAction::Open { .. })).and_then(|c| declared_uses(programs, id, c));
        let program = sql::Program {
            source: p.source,
            cursor: cursor.map(|c| &p.cursors[c]),
            declared: declared.map(|all| all.iter().map(|h| h.name.clone()).collect()),
            area: &p.sql_area,
            uses: AreasUse::of(programs.iter().map(|p| &p.sql_area)),
        };
        let mut session = std::mem::take(&mut self.sql);
        let mut seen = None;
        let with = sql::With { memory: &mut *self, description: &description, session: &mut session, given: &mut given, seen: recording.then_some(&mut seen) };
        let result = sql::execute(with, &program, s);
        self.sql = session;
        let d = self.described.as_mut().expect("it is there");
        d.answers = given;
        if let (Some(all), Some(Seen { dynamic, executes, values, has_secret, code, partial, ending })) = (d.statements.as_mut(), seen) {
            // Who looks at the statements does not see a password.
            let shown = |t: &str| cobaltite_rules::password::in_statement_with(t, has_secret);
            let (position, text, dynamic, executes) = (position.clone(), shown(&s.text), dynamic.as_deref().map(shown), executes.as_deref().map(shown));
            all.push(Statement { program: id, position, step: s.step, text, dynamic, executes, values, code, partial, ending });
        }
        result.map_err(|w| match w {
            Wrong::Text(t) => Problem::Text(t),
            Wrong::Fault(f) => Problem::Fault(f),
        })
    }

    /// EXEC CICS SYNCPOINT is for the database as well.
    pub(crate) fn ends_unit(&mut self, rolls_back: bool) {
        self.sql.ends_unit(rolls_back);
    }

    /// The end of the run for OpenESQL through ODBC: what no COMMIT or ROLLBACK ended is rolled
    /// back, and refused at USQ055 unless that is accepted (`Session::odbc_ends`).
    pub(crate) fn odbc_ends(&mut self) -> Result<(), Problem> {
        self.sql.odbc_ends().map_err(Problem::Text)
    }
}
