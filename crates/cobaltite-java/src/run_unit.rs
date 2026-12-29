//! The rules which hold for a whole run unit, not for each program in it.
//!
//! Programs translated together can come from sources with different dialects or rules. Each class
//! is translated by the rules of its own program, as the interpreter executes each program by its
//! own rules, but for two rules the interpreter takes those of the first program of the run, for all
//! programs of it (`cobaltite_interp::run_in`, cobaltite-interp lib.rs:252-253):
//!
//! - how it reads numbers of USAGE DISPLAY whose characters are not digits (`run.invalid-zoned`):
//!   `main` sets `Cobol.readsLowBits` and `Cobol.stopsWith163` by it, and which storage has to be an
//!   area depends on it (`areas.rs`);
//! - how it moves numeric items of USAGE DISPLAY to others (`run.zoned-moves`), which
//!   `Translator::zoned_move_guard` follows.
//!
//! In Java a run starts with the `main` of a class whose program nobody calls (`World::starts`), or,
//! for a test suite, with the class which runs it. A program which another one calls, or a class
//! which it invokes, is translated by the rules of the programs which can start the runs that reach
//! it. Where these differ, what it does depends on where the run started, which its Java code cannot
//! know: that is refused.
//!
//! A program which no such run reaches is started by a program which is not translated with it, whose
//! rules are not known: it keeps its own, and so do those which it reaches, which therefore have to
//! have the same; where they do not, no run can have both, and that is refused too.

use std::collections::BTreeSet;

use cobaltite_ir as ir;
use cobaltite_runtime::{InvalidZoned, ZonedMoves};

use crate::calls::World;
use crate::syntax;

/// The rules of the whole run, see the module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RunRules {
    pub invalid_zoned: InvalidZoned,
    pub zoned_moves: ZonedMoves,
}

impl RunRules {
    pub fn of(program: &ir::Program) -> RunRules {
        RunRules { invalid_zoned: program.rules.invalid_zoned, zoned_moves: program.rules.zoned_moves }
    }

    /// What the translation reads of `cobaltite_runtime` follows these rules: whether bytes are a
    /// number (`set_invalid_zoned`).
    pub fn in_force(self) {
        cobaltite_runtime::set_invalid_zoned(self.invalid_zoned);
    }

    /// The rules in which `self` and `other` differ, by their names in the rule files.
    fn differences(self, other: RunRules) -> String {
        let mut out = Vec::new();
        if self.invalid_zoned != other.invalid_zoned {
            out.push("run.invalid-zoned");
        }
        if self.zoned_moves != other.zoned_moves {
            out.push("run.zoned-moves");
        }
        out.join(" and ")
    }
}

/// All which each program can make run: what it can execute (`Sharing::reached`), and [MF] for one with an
/// INVOKE every class with its methods, as the object of a reference, a callback or the class library
/// can be of any; also through those.
fn reach(world: &World) -> Vec<BTreeSet<usize>> {
    let count = world.all.len();
    let in_class = |i: usize| std::iter::successors(Some(i), |&j| world.parents[j]).any(|j| matches!(world.all[j].1.unit, ir::Unit::Class { .. }));
    let of_classes: BTreeSet<usize> = (0..count).filter(|&i| in_class(i)).collect();
    let invokes = |i: usize| world.all[i].1.blocks.iter().any(|b| matches!(b.end, ir::End::Invoke(_)));
    let next = |i: usize| -> BTreeSet<usize> {
        let sharing = &world.sharing;
        let mut out: BTreeSet<usize> = sharing.reached(i).iter().map(|&piece| sharing.piece(piece).program).collect();
        if invokes(i) {
            out.extend(&of_classes);
        }
        out
    };
    (0..count)
        .map(|i| {
            let (mut reached, mut stack) = (BTreeSet::new(), vec![i]);
            while let Some(j) = stack.pop() {
                stack.extend(next(j).into_iter().filter(|&k| reached.insert(k)));
            }
            reached
        })
        .collect()
}

/// The rules of the runs of each program of the world, by its index, or the errors, with that of the program which they are
/// about.
pub(crate) fn rules_of_runs(world: &World) -> Result<Vec<RunRules>, Vec<(usize, ir::Error)>> {
    let count = world.all.len();
    let reach = reach(world);
    // The programs which a run starts with: for a test suite, the first, which the runner calls.
    let firsts: Vec<usize> = (0..count).filter(|&s| world.starts(s) || (world.unit_test && s == 0)).collect();
    let (mut out, mut errors, mut unreached) = (Vec::new(), Vec::new(), Vec::new());
    let name = |i: usize| &world.all[i].1.name;
    for i in 0..count {
        let (program, lowered) = world.all[i];
        let mut starting = firsts.iter().copied().filter(|&s| s == i || reach[s].contains(&i));
        let Some(first) = starting.next() else {
            unreached.push(i);
            out.push(RunRules::of(lowered));
            continue;
        };
        let rules = RunRules::of(world.all[first].1);
        if let Some(other) = starting.find(|&s| RunRules::of(world.all[s].1) != rules) {
            let text = format!(
                "not supported in Java: {} can be called in a run which starts with {} and in one which starts with {}, which have \
                 different {}: a run has those of the program it starts with, as the interpreter does, which the Java code of {} \
                 cannot know",
                name(i),
                name(first),
                name(other),
                rules.differences(RunRules::of(world.all[other].1)),
                name(i)
            );
            errors.extend(syntax::error::<()>(&program.node, text).err().map(|e| (i, e)));
        }
        out.push(rules);
    }
    // One which no run of these programs reaches, with the programs it reaches.
    for &i in &unreached {
        if let Some(&j) = reach[i].iter().find(|&&j| out[j] != out[i]) {
            let text = format!(
                "not supported in Java: {}, whose runs start with a program which is not translated with it, can call {}, which is \
                 translated by other {}: a run has those of the program it starts with, as the interpreter does, so that the two \
                 cannot be in one run",
                name(i),
                name(j),
                out[i].differences(out[j])
            );
            errors.extend(syntax::error::<()>(&world.all[i].0.node, text).err().map(|e| (i, e)));
        }
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}
