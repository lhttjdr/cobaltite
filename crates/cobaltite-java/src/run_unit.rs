//! The rules which hold for a whole run unit, not for each program in it.
//!
//! Programs translated together can come from sources with different dialects or rules. Each class
//! is translated by the rules of its own program, as the interpreter executes each program by its
//! own rules, but for two rules the interpreter takes those of the first program of the run, for all
//! programs of it (`cobaltite_interp::run_in`):
//!
//! - how it reads numbers of USAGE DISPLAY whose characters are not digits (`run.invalid-zoned`):
//!   `main` sets `Cobol.readsLowBits` and `Cobol.stopsWith163` by it, and which storage has to be an
//!   area depends on it (`areas.rs`);
//! - how it moves numeric items of USAGE DISPLAY to others (`run.zoned-moves`), which
//!   `Translator::zoned_move_guard` follows.
//!
//! In Java a run starts with the `main` of a class whose program nobody calls (`World::starts`), or,
//! for a test suite, with the class which runs it. A program which another one calls is translated by
//! the rules of the programs which can start the runs that reach it. Where these differ, what it does
//! depends on where the run started, which its Java code cannot know: that is refused.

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
    fn differences(self, other: RunRules) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.invalid_zoned != other.invalid_zoned {
            out.push("run.invalid-zoned");
        }
        if self.zoned_moves != other.zoned_moves {
            out.push("run.zoned-moves");
        }
        out
    }
}

/// The rules of the runs of each program of the world, by its index.
pub(crate) fn rules_of_runs(world: &World) -> Result<Vec<RunRules>, Vec<ir::Error>> {
    let count = world.all.len();
    // The programs which a run starts with: for a test suite, the first, which the runner calls.
    let firsts: Vec<usize> = (0..count).filter(|&s| world.starts(s) || (world.unit_test && s == 0)).collect();
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    for i in 0..count {
        let (program, lowered) = world.all[i];
        let mut starting = firsts.iter().copied().filter(|&s| s == i || world.reached[s].contains(&i));
        // One which no run reaches by a name which is known keeps its own.
        let Some(first) = starting.next() else {
            out.push(RunRules::of(lowered));
            continue;
        };
        let rules = RunRules::of(world.all[first].1);
        if let Some(other) = starting.find(|&s| RunRules::of(world.all[s].1) != rules) {
            let text = format!(
                "not supported in Java: {} can be called in a run which starts with {} and in one which starts with {}, which have \
                 different {}: a run has those of the program it starts with, as the interpreter does, which the Java code of {} \
                 cannot know",
                lowered.name,
                world.all[first].1.name,
                world.all[other].1.name,
                rules.differences(RunRules::of(world.all[other].1)).join(" and "),
                lowered.name
            );
            errors.extend(syntax::error::<()>(&program.node, text).err());
        }
        out.push(rules);
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}
