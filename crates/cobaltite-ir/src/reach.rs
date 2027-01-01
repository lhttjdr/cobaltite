//! [MF] What a function of the user can reach of the unit which refers to it (design/mf-user-functions.md, "What a function which can call
//! reaches"): what shares storage with an argument BY REFERENCE, and, if a program can be called before the function comes back, also what that
//! program can change. The answers about units are those of [`cobaltite_semantics::given`].

use cobaltite_semantics as sem;
use sem::given::{kept_in_family, storage_of, Kept};
use sem::user_functions::Activation;
use sem::Section;

use crate::held::can_share;
use crate::lower::Lowerer;
use crate::{Area, Place};

/// What a reference to a function gives it, and what that can lead to.
pub(crate) struct Reached {
    /// The function stores into its returning item alone, a hidden item of the unit with the reference, which has no name and whose
    /// address nobody gets.
    changes_nothing: bool,
    /// The arguments BY REFERENCE.
    by_reference: Vec<Place>,
    /// [MF] The whole level 01 records of the arguments whose parameter the function can leave.
    leaves: Vec<Place>,
    /// The function can call a program.
    can_call: bool,
    /// The outermost unit around this one can be called again before it came back.
    is_entered_again: bool,
}

impl Lowerer<'_> {
    /// What the function of `a` can reach, whose arguments BY REFERENCE are at `by_reference`. `leaves`: the level 01 records of the
    /// arguments whose parameter the function can leave.
    pub(crate) fn reached_by(&self, a: &Activation, by_reference: &[Place], leaves: Vec<Place>) -> Reached {
        let is_entered_again = self.outwards().last().is_some_and(|l| l.is_recursive);
        Reached { changes_nothing: a.computes_only, by_reference: by_reference.to_vec(), leaves, can_call: a.can_call, is_entered_again }
    }

    /// What the family of this unit gives away, found once for all its units.
    fn family_keeps(&self) -> &Kept {
        let outermost = self.outwards().last().expect("the unit itself is one");
        outermost.kept.get_or_init(|| kept_in_family(self.model, outermost.id))
    }

    /// Whether a function which has `by` can change `p` before it comes back. What is in LINKAGE can be any storage, but not that of a result.
    pub(crate) fn is_reached(&self, p: &Place, by: &Reached) -> bool {
        if by.changes_nothing {
            return false;
        }
        let is_anywhere = matches!(p.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
        if is_anywhere || by.by_reference.iter().any(|a| can_share(p, a)) || by.leaves.iter().any(|a| can_share(p, a)) {
            return true;
        }
        if !by.can_call {
            return false;
        }
        // The level 01 of an argument of this reference is there too, if the function passes the parameter on: a program can describe it longer.
        let is_kept = match p.item {
            Some(item) => self.family_keeps().storages.contains(&storage_of(self.model, self.owner(p).id, item)),
            None => match self.index_at(p) {
                Some(index) => self.family_keeps().indexes.contains(&(self.owner(p).id, index)),
                None => self.family_keeps().registers.contains(&p.name.to_uppercase()),
            },
        };
        matches!(p.area, Area::External(_)) || is_kept || by.is_entered_again && !self.is_in_local_storage(p)
    }

    /// Which index of the unit that has it a place is. One of an EXTERNAL table with EXTINDEX is reached as what is EXTERNAL.
    fn index_at(&self, p: &Place) -> Option<usize> {
        let is_it = |&(area, address): &(Area, usize)| area == Area::Own && address == p.address;
        self.owner(p).indexes.iter().position(is_it).filter(|_| p.item.is_none() && matches!(p.area, Area::Own | Area::Outer(_)))
    }

    /// Whether each activation of a unit has its own `p`: an item of LOCAL-STORAGE, or an index of each call
    /// ([`cobaltite_semantics::Program::index_is_of_each_call`]).
    fn is_in_local_storage(&self, p: &Place) -> bool {
        let owner = self.owner(p);
        if p.item.is_none() {
            if let Some(i) = self.index_at(p) {
                return owner.program.index_is_of_each_call(i);
            }
        }
        let item = p.item.or_else(|| self.index_at(p).map(|i| owner.program.indexes[i].item));
        item.is_some_and(|i| owner.program.items[owner.program.record_of(i)].section == Section::LocalStorage)
    }
}
