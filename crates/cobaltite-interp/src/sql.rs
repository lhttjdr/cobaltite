//! EXEC SQL. There is no database: a description of the input has the answers. What a
//! statement does is in `cobaltite_description::sql`, which compiled programs use too; here is
//! where the interpreter has the host variables.

use std::ops::Range;
use std::rc::Rc;

use cobaltite_description::sql::{self, Memory, Seen};
use cobaltite_ir::{declared_uses, Address, AreasUse, Expression, Place, Position, Sql, SqlAction, Subscript};
use cobaltite_runtime::statements::Wrong;
use cobaltite_runtime::{Decimal, Kind};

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
}

fn to_wrong(p: Problem) -> Wrong {
    match p {
        Problem::Text(t) => Wrong::Text(t),
        Problem::Fault(f) => Wrong::Fault(f),
        Problem::Output(e) => Wrong::Text(e.to_string()),
    }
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
        Ok(&self.memory[range])
    }

    fn bytes_mut(&mut self, p: &Place) -> Result<&mut [u8], Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        self.defines(&range);
        Ok(&mut self.memory[range])
    }

    fn text_bytes(&self, p: &Place) -> Result<(&[u8], Vec<Range<usize>>), Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        let unknown = self.unknown.within(&range).into_iter().map(|(r, _)| r).collect();
        Ok((&self.memory[range], unknown))
    }

    fn not_known(&mut self, p: &Place, why: &str) -> Result<(), Wrong> {
        let range = self.range(p).map_err(to_wrong)?;
        self.unknown.mark(range, why);
        Ok(())
    }

    fn hexadecimal(&self, p: &Place) -> Result<Decimal, Wrong> {
        self.unknown.check(self.range(p).map_err(to_wrong)?, &p.name).map_err(Wrong::Text)?;
        self.evaluate(&Expression::Item(p.clone())).map_err(to_wrong)
    }

    fn at_address(&self, pointer: &Place, size: usize, kind: Kind, name: &str) -> Result<Place, Wrong> {
        let address = self.address(&Address::In(pointer.clone())).map_err(to_wrong)?;
        self.place_at(address, size, kind, name).map_err(to_wrong)
    }

    fn part_of(&self, p: &Place, offset: usize, size: usize, kind: Kind) -> Place {
        Place { address: p.address + offset, size, kind: Rc::new(kind), ..p.clone() }
    }

    fn table(&self, p: &Place, count: u64, size: usize, kind: Kind) -> Place {
        let first = Subscript { value: Expression::Number(Decimal::new(1, 0)), max: count, stride: size };
        Place { size, kind: Rc::new(kind), subscripts: vec![first], ..p.clone() }
    }
}

impl Machine<'_> {
    pub(crate) fn sql(&mut self, s: &Sql, position: &Position) -> Result1<()> {
        let Some(d) = &mut self.described else { return Err(Problem::Text("EXEC SQL needs a description of the input".into())) };
        let description = d.description.clone();
        let mut given = std::mem::take(&mut d.answers);
        let recording = d.statements.is_some();
        let id = self.current.program;
        let programs = self.programs;
        let p = &programs[id];
        let cursor = match s.action {
            SqlAction::Open { cursor } | SqlAction::Fetch { cursor, .. } | SqlAction::Close { cursor } => Some(cursor),
            _ => None,
        };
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
        if let (Some(all), Some(Seen { dynamic, executes, values, code, partial })) = (d.statements.as_mut(), seen) {
            let (position, text) = (position.clone(), s.text.clone());
            all.push(Statement { program: id, position, step: s.step, text, dynamic, executes, values, code, partial });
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
}
