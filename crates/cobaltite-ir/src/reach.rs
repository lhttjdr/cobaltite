//! [MF] What a function of the user can reach of the unit which refers to it (design/mf-user-functions.md, "What a function which can call
//! reaches"): what shares storage with an argument BY REFERENCE, and, if a program can be called before the function comes back, also what that
//! program can change. The answers about units are those of [`cobaltite_semantics::given`].

use cobaltite_core::trees::Tree;
use cobaltite_semantics as sem;
use sem::given::{family, kept_in_family, storage_of, Kept};
use sem::user_functions::{header, Activation, Way};
use sem::Section;

use crate::held::can_share;
use crate::lower::{hidden, Lowerer};
use crate::nested::seen_from;
use crate::syntax::{unsupported, Result};
use crate::{Area, Place};

/// What a reference to a function gives it, and what that can lead to.
pub(crate) struct Reached {
    /// The arguments BY REFERENCE, with those which parameters that are left out keep from another reference.
    by_reference: Vec<Place>,
    /// How many of them this reference gives itself; those behind them are kept.
    given: usize,
    /// The function can call a program.
    can_call: bool,
    /// The outermost unit around this one can be called again before it came back.
    is_entered_again: bool,
}

impl Reached {
    /// What the function still has from another reference, as this one leaves the parameters out.
    pub(crate) fn kept(&self) -> &[Place] {
        &self.by_reference[self.given..]
    }
}

impl Lowerer<'_> {
    /// What the function of `a` can reach, whose arguments BY REFERENCE are at `by_reference`.
    pub(crate) fn reached_by(&self, a: &Activation, by_reference: &[Place]) -> Result<Reached> {
        let mut all = by_reference.to_vec();
        all.extend(self.kept_links(a)?);
        let is_entered_again = self.outwards().last().is_some_and(|l| l.is_recursive);
        Ok(Reached { by_reference: all, given: by_reference.len(), can_call: a.can_call, is_entered_again })
    }

    /// With STICKY-LINKAGE"2" in the function a parameter which this reference leaves out is still the argument of one before (HRCDRHCDIR6S):
    /// each item which a unit of the family gives for it, as this unit sees it, with all its occurrences.
    fn kept_links(&self, a: &Activation) -> Result<Vec<Place>> {
        let function = &self.model.programs[a.function];
        let mut out = Vec::new();
        if !function.settings.keeps_all_links {
            return Ok(out);
        }
        let left_out: Vec<sem::ItemId> = header(function).parameters.iter().skip(a.arguments.len()).filter_map(|q| q.item).collect();
        for unit in family(self.model, self.id) {
            // An item of a unit which is not around this one cannot be named here: an argument is one of the unit which gives it.
            let Some((up, l)) = self.around(unit) else { continue };
            for b in l.program.activations.iter().filter(|b| b.function == a.function) {
                for argument in b.arguments.iter().filter(|x| x.way == Way::Reference && left_out.contains(&x.parameter)) {
                    let place = l.whole_item(&argument.node)?;
                    out.push(if up == 0 { place } else { seen_from(place, up) });
                }
            }
        }
        Ok(out)
    }

    /// The item of this unit which an argument BY REFERENCE names, with all its occurrences and without its subscripts. Semantics has found
    /// that it is an item of WORKING-STORAGE.
    fn whole_item(&self, argument: &std::rc::Rc<Tree>) -> Result<Place> {
        let name = self.name(&sem::user_functions::alone(argument))?;
        let Some(sem::Target { definition: sem::Definition::Item(item), .. }) = self.resolved(&name.node)? else { return unsupported(argument) };
        let layout = self.layout(item, &name.node)?;
        let Some(&(area, record)) = self.records.get(&self.program.record_of(item)) else { return unsupported(argument) };
        let more: usize = self.tables(item)?.iter().map(|&(_, stride, max)| stride * (max.max(1) as usize - 1)).sum();
        Ok(Place { area, item: Some(item), size: layout.size as usize + more, ..hidden(&name.node.all_text(), record + layout.offset as usize, 0) })
    }

    /// What the family of this unit gives away, found once for all its units.
    fn family_keeps(&self) -> &Kept {
        let outermost = self.outwards().last().expect("the unit itself is one");
        outermost.kept.get_or_init(|| kept_in_family(self.model, outermost.id))
    }

    /// Whether a function which has `by` can change `p` before it comes back. What is in LINKAGE can be any storage.
    pub(crate) fn is_reached(&self, p: &Place, by: &Reached) -> bool {
        let is_anywhere = matches!(p.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
        if is_anywhere || by.by_reference.iter().any(|a| can_share(p, a)) {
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

    /// Whether each activation of a unit has its own `p`: an item of LOCAL-STORAGE, or the index of a table there.
    fn is_in_local_storage(&self, p: &Place) -> bool {
        let owner = self.owner(p);
        let item = p.item.or_else(|| self.index_at(p).map(|i| owner.program.indexes[i].item));
        item.is_some_and(|i| owner.program.items[owner.program.record_of(i)].section == Section::LocalStorage)
    }
}
