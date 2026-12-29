//! Compiles the intermediate representation of `cobaltite-ir` to LLVM IR, as text, which clang
//! makes into a native program with the runtime of `cobaltite-native`. docs/translation/native.md tells how.
//!
//! The program has its data as global arrays, as the intermediate representation lays them
//! out, and its flow of control as the blocks of each of its programs. For what statements do it
//! calls the runtime, which does it with the same functions as the interpreter. What is not
//! compiled yet is refused, with the position of the statement.

mod emit;

use std::collections::HashMap;

use cobaltite_ir::{Position, Program};
use cobaltite_native::{Constant, Meta};
use cobaltite_runtime::Kind;

/// Why programs cannot be compiled.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    pub position: Position,
    pub text: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.position.line, self.position.column, self.text)
    }
}

/// The programs as LLVM IR. The first one is the main program, which the others are called by.
/// `sources` has the file of each program, as positions in it are to be shown; the positions of
/// errors have it too. `switches` are what UPSI-0 or SWITCH-0 and those after it are at first.
pub fn compile(programs: &[Program], sources: &[String], switches: &[bool], coverage: &[String]) -> Result<String, Vec<Error>> {
    let mut g = emit::Gen::new(programs, sources);
    g.t.meta.coverage = coverage.to_vec();
    g.t.meta.coverage_decisions = programs.iter().map(|p| p.decisions.iter().map(|d| d.conditions.len() as u32).collect()).collect();
    let all = switches.iter().copied().chain(std::iter::repeat(false));
    g.t.meta.switches = all.take(cobaltite_ir::LAST_SWITCH as usize + 1).collect();
    g.all();
    if !g.errors.is_empty() {
        return Err(std::mem::take(&mut g.errors));
    }
    Ok(g.finish())
}

/// What [`compile`] refuses of the programs, for `cobaltite check --for compile`: without what it refuses only as the
/// first of them starts the run, since these need not be a whole run.
pub fn refused(programs: &[Program], sources: &[String]) -> Vec<Error> {
    let mut g = emit::Gen::new(programs, sources);
    g.first_starts = false;
    g.t.meta.switches = vec![false; cobaltite_ir::LAST_SWITCH as usize + 1];
    g.all();
    std::mem::take(&mut g.errors)
}

/// What the program refers to by index, and has in [`Meta`].
#[derive(Default)]
pub(crate) struct Tables {
    pub meta: Meta,
    texts: HashMap<String, u32>,
    positions: HashMap<(u32, i32, i32), u32>,
    places: HashMap<(String, bool), u32>,
}

impl Tables {
    pub fn kind(&mut self, k: &Kind) -> u32 {
        match self.meta.kinds.iter().position(|x| x == k) {
            Some(i) => i as u32,
            None => {
                self.meta.kinds.push(k.clone());
                self.meta.kinds.len() as u32 - 1
            }
        }
    }

    pub fn text(&mut self, t: &str) -> u32 {
        if let Some(&i) = self.texts.get(t) {
            return i;
        }
        self.meta.texts.push(t.to_string());
        let i = self.meta.texts.len() as u32 - 1;
        self.texts.insert(t.to_string(), i);
        i
    }

    pub fn constant(&mut self, c: Constant) -> u32 {
        self.meta.constants.push(c);
        self.meta.constants.len() as u32 - 1
    }

    /// The file of the first program goes first: a message without a position has its name, as it was given.
    pub fn of_sources(sources: &[String]) -> Tables {
        let mut t = Tables::default();
        if let Some(first) = sources.first() {
            t.place((first.clone(), false));
        }
        t
    }

    fn place(&mut self, place: (String, bool)) -> u32 {
        let next = self.places.len() as u32;
        *self.places.entry(place.clone()).or_insert_with(|| {
            self.meta.places.push(place);
            next
        })
    }

    pub fn position(&mut self, p: &Position, source: &str) -> u32 {
        let place = self.place(match &p.file {
            Some(f) => (f.to_string(), true),
            None => (source.to_string(), false),
        });
        let key = (place, p.line, p.column);
        let next = self.positions.len() as u32;
        *self.positions.entry(key).or_insert_with(|| {
            self.meta.positions.push(key);
            next
        })
    }
}
