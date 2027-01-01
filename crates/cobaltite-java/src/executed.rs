//! What can be executed while a program or method is.
//!
//! That is what it calls and invokes, and the GLOBAL declaratives of the programs around it which are performed when
//! one of its operations with a file fails, with what these perform and call. A declarative is a piece of its own, as
//! the rest of its program is not executed with it. [MF] While an INVOKE is executed the class library can call any program
//! or method of the run, where the run uses one of its classes which call (`World::calls_back`).
//!
//! All which asks what happens during a CALL asks here: what is shared (`sharing.rs`), whether a subscript or a register
//! can change (`calls.rs`), and whether a program can be called or cancelled while it is running ([`Running`]). The one
//! question before it is which programs call each other without a declarative or an INVOKE (`World::reached`), as these
//! are refused as a whole.

use std::collections::{BTreeSet, HashMap, HashSet};

use cobaltite_ir as ir;
use cobaltite_ir::{BlockId, End, Operand, Operation, ProcedureId};

use crate::calls::World;

/// A program or method, or a GLOBAL declarative which a program in its one performs. Those of the programs come first,
/// with the numbers of these.
pub(crate) struct Piece {
    pub program: usize,
    /// The blocks of a declarative, with those which it performs.
    only: Option<BTreeSet<BlockId>>,
}

/// What can happen to a program while it is running, by the program with the statement and the one it is for.
#[derive(Default)]
pub(crate) struct Running {
    /// A CALL there can be for one which is running.
    pub called: HashSet<(usize, usize)>,
    /// The same of a CANCEL.
    cancelled: HashSet<(usize, usize)>,
    /// [MF] The class library can call it while it is running (an entryCallback, clentr08).
    entered: HashSet<usize>,
    /// The programs which `Cobol.enters` counts, as the run ends if one of these statements comes while they are running.
    counted: BTreeSet<usize>,
}

impl Running {
    pub fn is_counted(&self, program: usize) -> bool {
        self.counted.contains(&program)
    }

    pub fn is_entered(&self, program: usize) -> bool {
        self.entered.contains(&program)
    }

    pub fn is_cancelled(&self, by: usize, program: usize) -> bool {
        self.cancelled.contains(&(by, program))
    }
}

impl<'a> World<'a> {
    /// Finds [`Running`] from the pieces with what each makes run itself (`next`), and also through others and the class library
    /// (`reached`).
    pub fn find_running(&self, pieces: &[Piece], next: &[BTreeSet<usize>], reached: &[BTreeSet<usize>]) -> Running {
        let mut out = Running::default();
        let programs: Vec<usize> = (0..self.all.len()).filter(|&i| matches!(self.all[i].1.unit, ir::Unit::Program)).collect();
        for (n, piece) in pieces.iter().enumerate() {
            let by = piece.program;
            let is_entered = self.is_library_calling(piece);
            for &id in programs.iter().filter(|&id| (is_entered || next[n].contains(id)) && reached[*id].contains(&n)) {
                if next[n].contains(&id) {
                    out.called.insert((by, id));
                }
                if is_entered {
                    out.entered.insert(id);
                }
                // Every one which can run again while it is running is counted: a call of it keeps a
                // frame of its own only while an activation of it is running, and else keeps what it
                // left, as the interpreter does (`Cobol.isRunning` in `saveFrame`).
                out.counted.insert(id);
            }
            for (o, _) in self.blocks_of(piece).into_iter().flat_map(|b| &b.operations) {
                let Operation::Cancel { programs: names } = o else { continue };
                for id in names.iter().flat_map(|name| self.cancelled_by(by, name)) {
                    // It is running where one in it is, and where it cancels itself.
                    if self.is_in(by, id) || (0..self.all.len()).any(|i| self.is_in(i, id) && reached[i].contains(&n)) {
                        out.cancelled.insert((by, id));
                        out.counted.insert(id);
                    }
                }
            }
        }
        out
    }

    /// Whether the class library can call programs and methods of the run while a piece is executed.
    pub fn is_library_calling(&self, piece: &Piece) -> bool {
        self.calls_back && self.blocks_of(piece).iter().any(|b| matches!(b.end, End::Invoke(_)))
    }

    pub fn blocks_of(&self, piece: &Piece) -> Vec<&'a ir::Block> {
        let all: &'a [ir::Block] = &self.all[piece.program].1.blocks;
        match &piece.only {
            None => all.iter().collect(),
            Some(only) => only.iter().map(|&b| &all[b]).collect(),
        }
    }

    /// All pieces, with those which each makes run itself. `calls` has what each program calls.
    pub fn find_pieces(&self, calls: &[BTreeSet<usize>]) -> (Vec<Piece>, Vec<BTreeSet<usize>>) {
        let count = self.all.len();
        let mut pieces: Vec<Piece> = (0..count).map(|program| Piece { program, only: None }).collect();
        let mut next = calls.to_vec();
        let mut known: HashMap<(usize, BlockId, ProcedureId), usize> = HashMap::new();
        let mut i = 0;
        while i < pieces.len() {
            let program = pieces[i].program;
            let mut run = next.get(i).cloned().unwrap_or_default();
            for b in self.blocks_of(&pieces[i]) {
                match &b.end {
                    End::Call { program: Operand::Item(_), .. } if i >= count => run.extend(self.called_by_item(program)),
                    End::Call { .. } if i >= count => run.extend(self.called_by_literal(program, &b.end)),
                    End::Invoke(invoke) => run.extend(self.methods_invoked(program, invoke)),
                    End::Declare { file, .. } => {
                        for d in self.all[program].1.files[*file].declaratives.iter().filter(|d| d.outer > 0) {
                            let owner = self.owner(program, ir::Area::Outer(d.outer));
                            let piece = *known.entry((owner, d.first, d.last)).or_insert_with(|| {
                                pieces.push(Piece { program: owner, only: Some(blocks_from(self.all[owner].1, d.first, d.last)) });
                                pieces.len() - 1
                            });
                            run.insert(piece);
                        }
                    }
                    _ => {}
                }
            }
            if i < count {
                next[i] = run;
            } else {
                next.push(run);
            }
            i += 1;
        }
        (pieces, next)
    }
}

/// Whether a program uses pointers, or has records which are where a pointer says: the interpreter has no storage for a call
/// of such a one while it is running.
pub(crate) fn has_addresses(p: &ir::Program) -> bool {
    p.uses_pointers || !p.based.is_empty()
}

/// The blocks from `first` to the end of the procedure `last`, and those of what is performed there.
fn blocks_from(p: &ir::Program, first: BlockId, last: ProcedureId) -> BTreeSet<BlockId> {
    let operations = || p.blocks.iter().flat_map(|b| &b.operations).map(|(o, _)| o);
    let mut found = BTreeSet::new();
    let mut known = HashSet::from([(first, last)]);
    let mut left = vec![(first, last)];
    while let Some((first, last)) = left.pop() {
        let (mut here, mut stack) = (HashSet::from([first]), vec![first]);
        while let Some(b) = stack.pop() {
            found.insert(b);
            let mut performed = Vec::new();
            let next = match &p.blocks[b].end {
                End::Jump(to) => vec![*to],
                End::Branch { yes, no, .. } => vec![*yes, *no],
                End::Altered { paragraph, otherwise } => {
                    let altered = operations().filter_map(|o| match o {
                        Operation::Alter { paragraph: of, to } if of == paragraph => Some(*to),
                        _ => None,
                    });
                    altered.chain([*otherwise]).collect()
                }
                End::Switch { targets, otherwise, .. } => targets.iter().copied().chain([*otherwise]).collect(),
                End::Perform { first, last, then, .. } | End::Debug { first, last, then, .. } => {
                    performed.push((*first, *last));
                    vec![*then]
                }
                End::Return { procedure, .. } if *procedure == last => Vec::new(),
                End::Return { next, .. } => vec![*next],
                End::Declare { file, then, otherwise } => {
                    // Those of programs around this one are pieces of their own.
                    performed.extend(p.files[*file].declaratives.iter().filter(|d| d.outer == 0).map(|d| (d.first, d.last)));
                    vec![*then, *otherwise]
                }
                End::StopSort { file, next, .. } => {
                    let after = operations().filter_map(|o| match o {
                        Operation::SortBegin { file: of, after } if of == file => Some(*after),
                        _ => None,
                    });
                    after.chain([*next]).collect()
                }
                End::XmlEvent(x) => {
                    performed.push((x.first, x.last));
                    vec![x.ask, x.done]
                }
                End::Call { then, otherwise, .. } => otherwise.iter().copied().chain([*then]).collect(),
                // Refused before.
                End::Activate { then, .. } => vec![*then],
                End::Invoke(i) => i.otherwise.iter().copied().chain([i.then]).collect(),
                End::Leave { or, .. } => or.iter().copied().collect(),
                End::Stop { .. } => Vec::new(),
                End::Chain { otherwise, .. } => otherwise.iter().copied().collect(),
                // They can go to any label which HANDLE names.
                End::Cics { .. } | End::Dli { .. } => return (0..p.blocks.len()).collect(),
            };
            stack.extend(next.into_iter().filter(|&to| here.insert(to)));
            left.extend(performed.into_iter().filter(|&x| known.insert(x)));
        }
    }
    found
}
