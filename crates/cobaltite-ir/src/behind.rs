//! The bytes behind the first description of a record of data which a longer one redefines at level 01 or 77.
//!
//! They are data without a VALUE as those before them: where `run.data-without-value` is one byte they have it. DEFAULTBYTE of
//! Micro Focus "initializes each otherwise undefined byte" of the WORKING-STORAGE SECTION (HRCDRHCDIR2L). `Lowerer::cleared` gives it to the
//! first description only (cobc 3.2 too, so GnuCOBOL keeps X"00" behind it), and what can be behind that is known when all programs are lowered: a record which a subscript can reach
//! beyond its table (NOBOUND and NOBOUNDOPT) keeps X"00" there, also if the subscript is in a program inside this one. The
//! translation to Java asks the same of the same places ([`crate::places`]).

use std::collections::HashSet;

use cobaltite_semantics::{self as sem, first_there, ItemId};

use crate::nested::Outer;
use crate::places::{places, reaches_record};
use crate::{Area, Program};

/// Fills them in the storage which each program starts with. `lowered` has where each program of the model is in `programs`.
pub(crate) fn fill(programs: &mut [Program], model: &sem::Model, lowered: &[Option<usize>], lowerers: &[Outer]) {
    for (id, l) in lowerers.iter().enumerate() {
        let (Some(at), Some(l)) = (lowered[id], l) else { continue };
        let Some(byte) = l.first_byte else { continue };
        let items = &model.programs[id].items;
        // Where the first description of a record ends, and the longest one.
        let mut behind: Vec<(ItemId, std::ops::Range<usize>)> = Vec::new();
        for (&i, &(area, start)) in &l.records {
            if area != Area::Own || items[i].file.is_some() || items[i].redefines.is_some() {
                continue;
            }
            let end = start + items[i].layout.map_or(0, |l| l.total() as usize);
            if let Some(&longest) = l.extents.get(&start).filter(|&&e| e > end) {
                behind.push((i, end..longest));
            }
        }
        if behind.is_empty() {
            continue;
        }
        let reached = reached(programs, at, &model.programs[id]);
        let memory = &mut programs[at].memory;
        for (_, bytes) in behind.into_iter().filter(|(i, _)| !reached.contains(i)) {
            let given = l.given.iter().map(|g| g.start.max(bytes.start)..g.end.min(bytes.end)).filter(|g| g.start < g.end);
            let given: Vec<(usize, Vec<u8>)> = given.map(|g| (g.start, memory[g].to_vec())).collect();
            memory[bytes].fill(byte);
            for (start, value) in given {
                memory[start..start + value.len()].copy_from_slice(&value);
            }
        }
    }
}

/// The first descriptions of the records of the program at `at` which a subscript can lead out of a table of, there or in a program
/// inside it.
fn reached(programs: &[Program], at: usize, p: &sem::Program) -> HashSet<ItemId> {
    let mut out = HashSet::new();
    for inner in 0..programs.len() {
        // Itself, and those around it.
        let around: Vec<usize> = std::iter::successors(Some(inner), |&i| programs[i].parent).collect();
        let Some(up) = around.iter().position(|&i| i == at) else { continue };
        let is_of_it = |area: Area| match area {
            Area::Outer(n) | Area::OuterParameter(n, _) | Area::OuterBased(n, _) => n == up,
            _ => up == 0,
        };
        let there = places(&programs[inner]).into_iter().filter(|q| is_of_it(q.area) && reaches_record(q));
        out.extend(there.filter_map(|q| q.item).map(|i| first_there(p, p.record_of(i))));
    }
    out
}
