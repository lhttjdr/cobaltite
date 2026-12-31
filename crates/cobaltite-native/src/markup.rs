//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE, with
//! `cobaltite_description::markup`, which the interpreter uses too. As for EXEC CICS, the code
//! gives with each statement a function of its own, which finds where an item of it is, or the
//! value of a number ([`MarkupLocate`]); an item of a group is found by the numbers of its
//! occurrences, which the runtime gives it.

use std::io::Write as _;
use std::ops::Range;

use cobaltite_description::executing::Problem;
use cobaltite_description::markup::{Executes, Markups, XmlReading};
use cobaltite_runtime::markup::{Generate, ParseJson, ParseXml, Parts};
use cobaltite_runtime::{figurative_bytes, statements, Collation, Decimal, Figurative, Kind};
use serde::{Deserialize, Serialize};

use crate::cics::{CicsPlace, NUMBER, PLACE};
use crate::{bytes, bytes_mut, Ctx, Outcome, Performs};

/// Finds place `which` of a statement, as [`crate::cics::CicsLocate`] does, but with the
/// numbers of its occurrences: the first `count` subscripts of the place are those at
/// `numbers`, each less one, and the rest are those of the statement.
pub type MarkupLocate = unsafe extern "C" fn(*mut Ctx, *const u8, u32, u32, *const u64, u64, *mut *mut u8, *mut u64);

/// What the statements have in a compiled program: indexes into [`MarkupMeta::places`], which
/// [`MarkupLocate`] finds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Located;

impl Parts for Located {
    type Item = u32;
    type Text = MarkupText;
    type Table = MarkupTable;
}

/// The namespace of XML GENERATE, or its prefix.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MarkupText {
    Item(u32),
    /// A literal, and whether it is of national characters.
    Bytes(Vec<u8>, bool),
    Figurative(Figurative),
}

/// A table of a group: the place which has the number of its occurrences now, and how many it
/// can have.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarkupTable {
    pub count: u32,
    pub min: u64,
    pub max: u64,
    /// Whether a number below `min` is the point URR060.
    pub is_point: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MarkupStatement {
    Generate(Generate<Located>),
    ParseJson(ParseJson<Located>),
    /// With the block which looks for the next event.
    ParseXml(ParseXml<Located>, u32),
}

/// A statement, whose places are indexes into [`MarkupMeta::places`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarkupMeta {
    pub statement: MarkupStatement,
    /// The program which has it.
    pub program: u32,
    pub places: Vec<CicsPlace>,
    /// For the places whose subscripts are used as numbers of occurrences: the places of the
    /// values of their subscripts.
    pub subscripts: Vec<(u32, Vec<u32>)>,
}

/// A document which XML PARSE is at.
pub(crate) struct Document {
    /// How many programs have called this one.
    depth: usize,
    /// The block which looks for the next event.
    ask: u32,
    reading: XmlReading,
}

/// What executes a statement: with the function of the program which finds its places.
struct MarkupRun<'a> {
    ctx: *mut Ctx,
    meta: &'a MarkupMeta,
    locate: MarkupLocate,
    env: *const u8,
}

impl MarkupRun<'_> {
    fn ctx(&self) -> &Ctx {
        // SAFETY: see `cbl_markup`.
        unsafe { &*self.ctx }
    }

    #[allow(clippy::mut_from_ref)]
    fn ctx_mut(&self) -> &mut Ctx {
        // SAFETY: see `cbl_markup`: a statement is executed by one function at a time.
        unsafe { &mut *self.ctx }
    }

    /// What [`MarkupLocate`] puts at its last two pointers for place `which`.
    fn located(&self, which: u32, mode: u32, numbers: &[usize]) -> (*mut u8, u64) {
        let numbers: Vec<u64> = numbers.iter().map(|n| *n as u64).collect();
        let (mut ptr, mut len) = (std::ptr::null_mut(), 0);
        // SAFETY: the function of the program for this statement, with what it gets.
        unsafe { (self.locate)(self.ctx, self.env, which, mode, numbers.as_ptr(), numbers.len() as u64, &mut ptr, &mut len) };
        (ptr, len)
    }

    fn value(&self, which: u32) -> Decimal {
        let (_, h) = self.located(which, NUMBER, &[]);
        self.ctx().decimal(h as u32)
    }

    fn place(&self, i: u32) -> &CicsPlace {
        &self.meta.places[i as usize]
    }
}

impl Executes for MarkupRun<'_> {
    type Parts = Located;

    fn markup_is_gnucobol(&self) -> bool {
        self.ctx().rules(self.meta.program).markup_is_gnucobol
    }

    fn name<'a>(&'a self, i: &'a u32) -> &'a str {
        &self.place(*i).name
    }

    fn kind<'a>(&'a self, i: &'a u32) -> &'a Kind {
        self.ctx().kind(self.place(*i).kind)
    }

    fn collation(&self) -> Option<&Collation> {
        self.ctx().meta.programs[self.meta.program as usize].collation.as_ref()
    }

    fn span(&mut self, i: &u32) -> Result<Range<usize>, Problem> {
        let (ptr, len) = self.located(*i, PLACE, &[]);
        Ok(ptr as usize..ptr as usize + len as usize)
    }

    /// They are numbers, as the place was found. One which is not from 1 to the number of occurrences (NOBOUND) keeps its sign:
    /// [`cbl_given_occurrence`] reads it so.
    fn numbers(&mut self, i: &u32) -> Result<Vec<usize>, Problem> {
        let Some((_, values)) = self.meta.subscripts.iter().find(|s| s.0 == *i) else { return Ok(Vec::new()) };
        Ok(values.iter().map(|v| statements::outside(self.value(*v).to_integer().expect("it was found")) as usize).collect())
    }

    fn bytes(&mut self, i: &u32, numbers: &[usize]) -> Result<Vec<u8>, Problem> {
        let (ptr, len) = self.located(*i, PLACE, numbers);
        let policy = &self.ctx().meta.programs[self.meta.program as usize].unspecified;
        self.ctx().undefined.check_read(ptr, len as usize, self.name(i), policy).map_err(Problem::Text)?;
        // SAFETY: what the program found, which goes on for so many bytes.
        Ok(unsafe { bytes(ptr, len) }.to_vec())
    }

    fn length_of(&mut self, i: &u32, numbers: &[usize]) -> Result<usize, Problem> {
        Ok(self.located(*i, PLACE, numbers).1 as usize)
    }

    fn put_first(&mut self, i: &u32, put: &[u8]) -> Result<(), Problem> {
        let (ptr, len) = self.located(*i, PLACE, &[]);
        assert!(put.len() as u64 <= len, "internal error: more than the item has");
        self.ctx_mut().undefined.defines(ptr, put.len() as u64);
        // SAFETY: as `bytes`, of which it is the start.
        unsafe { bytes_mut(ptr, put.len() as u64) }.copy_from_slice(put);
        Ok(())
    }

    fn change<R>(&mut self, i: &u32, numbers: &[usize], f: impl FnOnce(&mut [u8]) -> R) -> Result<R, Problem> {
        let (ptr, len) = self.located(*i, PLACE, numbers);
        self.ctx_mut().undefined.defines(ptr, len);
        // SAFETY: as `bytes`.
        Ok(f(unsafe { bytes_mut(ptr, len) }))
    }

    fn occurrences(&mut self, t: &MarkupTable, name: &str) -> Result<usize, Problem> {
        statements::occurrences_of_table(self.value(t.count).to_integer(), t.min, t.max, t.is_point, name).map_err(Problem::Text)
    }

    fn text(&mut self, t: &MarkupText) -> Result<(Vec<u8>, bool), Problem> {
        Ok(match t {
            MarkupText::Item(i) => (self.bytes(i, &[])?, self.kind(i).is_national()),
            MarkupText::Bytes(b, is_national) => (b.clone(), *is_national),
            MarkupText::Figurative(f) => (figurative_bytes(f, 1), false),
        })
    }

    fn number_in(&mut self, i: &u32) -> Result<Decimal, Problem> {
        let bytes = self.bytes(i, &[])?;
        match self.kind(i) {
            // Only the special register XML-CODE is read so (`xml_event`), a binary number, which any bytes are: a fault here
            // is an internal error. The items of XML GENERATE and JSON GENERATE are read by cobaltite-description.
            Kind::Number(n) => n.get(&bytes).map_err(|f| Problem::Text(format!("internal error: {} is not read: {f}", self.name(i)))),
            _ => unreachable!("is a number"),
        }
    }

    /// As `cbl_store`.
    fn put_number(&mut self, i: &u32, n: i128) -> Result<(), Problem> {
        let (ptr, len) = self.located(*i, PLACE, &[]);
        self.ctx_mut().undefined.defines(ptr, len);
        let kind = self.kind(i).clone();
        // SAFETY: as `bytes`.
        statements::put_number(&kind, unsafe { bytes_mut(ptr, len) }, Decimal::new(n, 0), false, false)?;
        Ok(())
    }

    fn tell(&mut self, line: &str) -> Result<(), Problem> {
        writeln!(self.ctx_mut().errors, "{line}").map_err(Problem::Output)
    }

    fn leave_untold(&mut self, i: &u32, text: &str) -> Result<(), Problem> {
        let (ptr, len) = self.located(*i, PLACE, &[]);
        self.ctx_mut().undefined.mark_untold(ptr, len, text);
        Ok(())
    }

    fn set_failed(&mut self, failed: bool) {
        self.ctx_mut().outcome = if failed { Outcome::Failed } else { Outcome::Succeeded };
    }
}

impl Ctx {
    /// The run ends as the interpreter's does.
    fn markup_ends(&mut self, p: Problem) -> ! {
        match p {
            Problem::Text(t) => self.fail(&t),
            Problem::Fault(f) => self.fault(f),
            Problem::Output(e) => self.fail(&cobaltite_runtime::end_of_run::io_text(&e)),
        }
    }
}

/// JSON GENERATE, JSON PARSE and XML GENERATE: statement `index` of the metadata, with the
/// function which finds its places, and what that gets.
///
/// # Safety
///
/// `locate` is the function of the statement, and `env` what it gets.
#[no_mangle]
pub unsafe extern "C" fn cbl_markup(ctx: *mut Ctx, index: u32, locate: MarkupLocate, env: *const u8) {
    let all = &(*ctx).meta;
    let meta = &all.markup[index as usize];
    let mut run = MarkupRun { ctx, meta, locate, env };
    let done = match &meta.statement {
        MarkupStatement::Generate(g) => run.generate(g),
        MarkupStatement::ParseJson(p) => run.parse_json(p),
        MarkupStatement::ParseXml(..) => unreachable!("XML PARSE has its own functions"),
    };
    if let Err(p) = done {
        (*ctx).markup_ends(p);
    }
}

fn xml_of(meta: &MarkupMeta) -> (&ParseXml<Located>, u32) {
    match &meta.statement {
        MarkupStatement::ParseXml(p, ask) => (p, *ask),
        _ => unreachable!("is XML PARSE"),
    }
}

/// Starts XML PARSE, as the interpreter does; `perf` is the stack of PERFORM of the call of the
/// program.
///
/// # Safety
///
/// As [`cbl_markup`].
#[no_mangle]
pub unsafe extern "C" fn cbl_xml_start(ctx: *mut Ctx, perf: *mut Performs, index: u32, locate: MarkupLocate, env: *const u8) {
    let all = &(*ctx).meta;
    let meta = &all.markup[index as usize];
    let (p, ask) = xml_of(meta);
    let depth = (*ctx).callers.len();
    let performs = &*perf;
    (*ctx).documents.retain(|d| d.depth < depth || d.depth == depth && performs.all.iter().any(|p| p.by == d.ask));
    if (*ctx).documents.iter().any(|d| d.depth == depth) {
        (*ctx).fail("XML PARSE is executed by the processing procedure of another one");
    }
    let mut run = MarkupRun { ctx, meta, locate, env };
    match run.start_xml(p) {
        Ok(reading) => (*ctx).documents.push(Document { depth, ask, reading }),
        Err(p) => (*ctx).markup_ends(p),
    }
}

/// The next event of XML PARSE, at the end of the block `at`: whether there is one, for which
/// the program performs the processing procedure, or the statement ended.
///
/// # Safety
///
/// As [`cbl_xml_start`].
#[no_mangle]
pub unsafe extern "C" fn cbl_xml_event(ctx: *mut Ctx, perf: *mut Performs, at: u32, index: u32, locate: MarkupLocate, env: *const u8) -> bool {
    let all = &(*ctx).meta;
    let meta = &all.markup[index as usize];
    let (p, _) = xml_of(meta);
    let depth = (*ctx).callers.len();
    (*ctx).documents.retain(|d| d.depth <= depth);
    // It can have left the procedure by a GO TO.
    let performs = &mut *perf;
    if let Some(i) = performs.all.iter().position(|x| x.by == at) {
        performs.cut(i);
    }
    let mut document = (*ctx).documents.pop().expect("XML PARSE has started it");
    let mut run = MarkupRun { ctx, meta, locate, env };
    match run.xml_event(&mut document.reading, p) {
        Ok(true) => {
            (*ctx).documents.push(document);
            true
        }
        Ok(false) => false,
        Err(p) => (*ctx).markup_ends(p),
    }
}

/// The number of an occurrence which the runtime gave a function of a statement, from 0, as a
/// subscript is checked: from 1 to `max`. Where the place may be outside its table, `noted` is
/// not null, and is told of the first number which is not, for `cbl_reached`.
///
/// # Safety
///
/// `ctx` is that of the run, and `noted` null or the two numbers of the place.
#[no_mangle]
pub unsafe extern "C" fn cbl_given_occurrence(ctx: *mut Ctx, n: i64, max: u64, name: u32, noted: *mut [i64; 2], is_asked: bool) -> i64 {
    let ctx = &mut *ctx;
    if ctx.skips() {
        return 0;
    }
    let n = n as i128 + 1;
    if !noted.is_null() && (n < 1 || n > max as i128) {
        return crate::note_outside(n, max, &mut *noted);
    }
    match statements::occurrence_of(Some(n), max, ctx.text(name), is_asked) {
        Ok(n) => n as i64,
        Err(text) => ctx.fail(&text),
    }
}
