//! Binary items whose bytes can hold more than their PICTURE.
//!
//! A number stored in COMP is cut to its PICTURE where the rules say so (TRUNC of Micro Focus,
//! HRCDRHCDIR73, and TRUNC(STD) of IBM), but the item has the bytes of a binary number, and what
//! puts bytes there without storing a number, such as a MOVE to its group, can leave a larger
//! one. The interpreter reads all the bytes, so the field in Java needs the type and the bounds
//! which they give, not those of the PICTURE.
//!
//! Only these items get them ([`crate::nest::Program::filled`]); all others keep the type of
//! their PICTURE. They are:
//!
//! - what is in a `Cobol.Area` which something else can set (`Areas::filled`): with REDEFINES
//!   or RENAMES, in a group which gets characters, in the record of a file which is read, EXTERNAL,
//!   or where a pointer can point,
//! - what is in the LINKAGE SECTION, as the program which calls has described it otherwise,
//!   and what is given BY REFERENCE or gets what RETURNING gives,
//! - what is used before it is set, without a VALUE (`assigned.rs`),
//! - what EXEC SQL sees with all the bits of its bytes.

use std::collections::HashSet;

use cobaltite_ir::{End, Operation, Passing, Place, Returning};
use cobaltite_runtime::{Kind, Repr};
use cobaltite_semantics::{ItemId, Section};

use crate::data::number_of_item;
use crate::Translator;

impl Translator<'_> {
    /// What a CALL gives BY REFERENCE or sets, and what EXEC SQL sees with all its bits; and whether a program in this one
    /// reads a file.
    pub(crate) fn given_to_others(&self) -> (HashSet<ItemId>, bool) {
        let mut given: HashSet<ItemId> = HashSet::new();
        for l in self.lowered_below() {
            let mut of_sql = |q: &Place| {
                if matches!(&*q.kind, Kind::Number(n) if n.repr == Repr::WholeBinary) {
                    given.extend(q.item);
                }
            };
            for (o, _) in l.blocks.iter().flat_map(|b| &b.operations) {
                if let Operation::Sql(s) = o {
                    s.each_place(&mut of_sql);
                }
            }
            l.cursors.iter().for_each(|c| c.each_place(&mut of_sql));
            for b in &l.blocks {
                let End::Call { arguments, returning, .. } = &b.end else { continue };
                let by_reference = arguments.iter().filter(|a| matches!(a.passing, Passing::Reference) && !a.is_copy);
                given.extend(by_reference.filter_map(|a| a.place.item));
                if let Some(Returning::Item(to)) = returning {
                    given.extend(to.item);
                }
            }
        }
        // The files which programs in this one read, as `find_areas` looks at those which it reads itself.
        let inner = self.programs_below().into_iter().filter(|(id, _)| *id != self.id);
        let reads = |o: &Operation| matches!(o, Operation::Read { .. } | Operation::Return { .. });
        let is_read_inside = inner.into_iter().any(|(_, l)| l.blocks.iter().flat_map(|b| &b.operations).any(|(o, _)| reads(o)));
        (given, is_read_inside)
    }

    /// Finds those which this program has, also for the programs in it. After [`Translator::find_areas`].
    pub(crate) fn find_filled(&self) {
        let p = self.program;
        let (given, is_read_inside) = self.given_to_others();
        let mut filled = p.filled.borrow_mut();
        for item in p.own_items.clone() {
            if number_of_item(p, item).is_none_or(|n| n.repr != Repr::Binary) {
                continue;
            }
            let chain = self.fields.chain(p, item);
            let record = &p.items[chain[0]];
            let is_set = |i: &ItemId| self.fields.areas.filled.contains(i) || given.contains(i);
            if record.section == Section::Linkage || (is_read_inside && record.file.is_some()) || chain.iter().any(is_set) {
                filled.insert(item);
            }
        }
    }
}
