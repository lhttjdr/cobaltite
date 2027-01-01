//! JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE, with `cobaltite_description::markup`,
//! which compiled programs use too. Here is what the interpreter gives it, and the processing
//! procedure of XML PARSE.

use std::ops::Range;

use cobaltite_description::markup::{Executes, Markups, XmlReading};
use cobaltite_ir::{unknown, BlockId, InProgram, Markup, Operand, ParseXml, Place, Table};
use cobaltite_runtime::{statements, Collation, Decimal, Kind};

use crate::memory::STORAGE;
use crate::{Machine, Outcome, Performed, Problem, Result1};

/// A document which XML PARSE is at.
pub(crate) struct Reading {
    /// How many programs have called this one.
    depth: usize,
    ask: BlockId,
    reading: XmlReading,
}

impl<'m> Executes for Machine<'m> {
    type Parts = InProgram;

    fn markup_is_gnucobol(&self) -> bool {
        self.rules().markup_is_gnucobol
    }

    fn name<'a>(&'a self, i: &'a Place) -> &'a str {
        &i.name
    }

    fn kind<'a>(&'a self, i: &'a Place) -> &'a Kind {
        &i.kind
    }

    fn collation(&self) -> Option<&Collation> {
        Machine::collation(self)
    }

    fn span(&mut self, i: &Place) -> Result1<Range<usize>> {
        self.range(i)
    }

    /// They are numbers, as the place was found. One which is not from 1 to the number of occurrences (NOBOUND) keeps its sign: `within`
    /// reads it so. A subscript which is an index of each call is looked at as in `within` (T1350).
    fn numbers(&mut self, i: &Place) -> Result1<Vec<usize>> {
        let mut all = Vec::with_capacity(i.subscripts.len());
        for s in &i.subscripts {
            let prev = self.quiet_index.replace(s.index.is_some());
            let n = self.evaluate(&s.value).map(|d| d.to_integer());
            self.quiet_index.set(prev);
            let n = n?.expect("it was found");
            if let Some(index) = &s.index {
                self.check_unset_subscript(index, Some(n), s.max, s.is_asked, &i.name)?;
            }
            all.push(statements::outside(n) as usize);
        }
        Ok(all)
    }

    fn bytes(&mut self, i: &Place, numbers: &[usize]) -> Result1<Vec<u8>> {
        let range = self.known_range_at(i, numbers)?;
        // An item which READ left undefined, which only its use tells: INDICATING leaves some out.
        self.check_defined(&range, &i.name)?;
        Ok(self.memory.during(STORAGE, || self.memory[range].to_vec()))
    }

    fn change<R>(&mut self, i: &Place, numbers: &[usize], f: impl FnOnce(&mut [u8]) -> R) -> Result1<R> {
        let range = self.range_at(i, numbers)?;
        self.defines(&range);
        Ok(f(&mut self.memory[range]))
    }

    fn length_of(&mut self, i: &Place, numbers: &[usize]) -> Result1<usize> {
        Ok(self.range_at(i, numbers)?.len())
    }

    fn put_first(&mut self, i: &Place, bytes: &[u8]) -> Result1<()> {
        let start = self.range(i)?.start;
        let range = start..start + bytes.len();
        self.defines(&range);
        self.memory[range].copy_from_slice(bytes);
        Ok(())
    }

    fn occurrences(&mut self, t: &Table, name: &str) -> Result1<usize> {
        self.check_known(&unknown::expression_uses(&t.count))?;
        let n = self.memory.counting(|| self.evaluate(&t.count))?.to_integer();
        statements::occurrences_of_table(n, t.min, t.max, t.is_point, name).map_err(Problem::Text)
    }

    fn text(&mut self, t: &Operand) -> Result1<(Vec<u8>, bool)> {
        let is_national = match t {
            Operand::National(_) => true,
            Operand::Item(p) => p.kind.is_national(),
            _ => false,
        };
        self.check_known(&unknown::operand_uses(t))?;
        Ok((self.characters(t, 1)?, is_national))
    }

    fn number_in(&mut self, i: &Place) -> Result1<Decimal> {
        self.check_known(&unknown::place_uses(i))?;
        self.memory.during(STORAGE, || self.number(i))
    }

    fn put_number(&mut self, i: &Place, n: i128) -> Result1<()> {
        self.put(i, Decimal::new(n, 0), false, false)
    }

    fn tell(&mut self, line: &str) -> Result1<()> {
        writeln!(self.errors, "{line}")?;
        Ok(())
    }

    fn leave_untold(&mut self, i: &Place, text: &str) -> Result1<()> {
        let range = self.range(i)?;
        self.undefined.mark_untold(range, text);
        Ok(())
    }

    fn set_failed(&mut self, failed: bool) {
        self.outcome = if failed { Outcome::Failed } else { Outcome::Succeeded };
    }
}

impl Machine<'_> {
    pub(crate) fn markup(&mut self, what: &Markup) -> Result1<()> {
        match what {
            Markup::Generate(g) => self.generate(g),
            Markup::ParseJson(p) => self.parse_json(p),
            Markup::StartXml(p) => {
                let depth = self.callers.len();
                self.documents.retain(|d| d.depth < depth || d.depth == depth && self.current.performs.iter().any(|p| p.by == d.ask));
                if self.documents.iter().any(|d| d.depth == depth) {
                    return Err(Problem::Text("XML PARSE is executed by the processing procedure of another one".into()));
                }
                let reading = self.start_xml(&p.items)?;
                self.documents.push(Reading { depth, ask: p.ask, reading });
                Ok(())
            }
        }
    }

    /// Where the program goes on: in the processing procedure, if there is another event.
    pub(crate) fn xml_event(&mut self, at: BlockId, p: &ParseXml) -> Result1<BlockId> {
        let depth = self.callers.len();
        self.documents.retain(|d| d.depth <= depth);
        // It can have left the procedure by a GO TO.
        if let Some(i) = self.current.performs.iter().position(|x| x.by == at) {
            self.current.performs.truncate(i);
        }
        let mut reading = self.documents.pop().expect("XML PARSE has started it");
        if !Markups::xml_event(self, &mut reading.reading, &p.items)? {
            return Ok(p.done);
        }
        self.documents.push(reading);
        self.start_perform(Performed { by: at, last: p.last, then: p.ask, debugs: None });
        Ok(p.first)
    }
}
