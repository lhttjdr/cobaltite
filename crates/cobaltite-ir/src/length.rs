//! Which length a group with OCCURS DEPENDING ON has for a statement: the one place which decides it.
//!
//! An item is made with the length by the number of its occurrences ([`ByCount`]). Whoever wants it says what it is for, by a
//! [`Length`], as the dialects have another length for each use. The rows of `design/cases/tables-sort.tsv` have the pages.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::{AfterTable, InitializeDepending, UnboundedReceiver};
use cobaltite_runtime::Decimal;

use crate::lower::Lowerer;
use crate::nested::seen_from;
use crate::syntax::{error, Result};
use crate::*;

/// What an item is for. It only matters for a group with OCCURS DEPENDING ON: any other item has one length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Length {
    /// It is sent, compared, or examined: the length by the number of occurrences there is. Also INSPECT, which treats its item as a
    /// sending one for the length, whatever it replaces (Kp29mOgq4tk4dBri1FfUww of Visual COBOL 11.0).
    Sent,
    /// It gets something by a MOVE, written or not, as READ INTO, WRITE FROM, each MOVE of CORRESPONDING, and SET of a condition-name to
    /// TRUE or FALSE: "If the group is a receiving item, the maximum length of the group is used" where the number is in it (HRLHLHPDF40F),
    /// and by the number where that is elsewhere.
    Received,
    /// It gets something by another statement, such as ACCEPT and UNSTRING: as [`Received`](Self::Received), but by the number for GnuCOBOL.
    Changed,
    /// [MF] It is after RETURNING or GIVING of CALL, or RETURNING of INVOKE: "the maximum length is used" (HRLHLHPDF620S007), wherever the
    /// number is.
    Returned,
    /// Its storage is passed BY REFERENCE: all of it, wherever the number is and whatever it is.
    Passed,
    /// Only where it starts counts, as for ADDRESS OF.
    Start,
}

/// An item with the length by the number of its occurrences. [`Lowerer::by_length`] makes a place of it.
pub(crate) struct ByCount(Place);

impl ByCount {
    pub(crate) fn new(place: Place) -> Self {
        ByCount(place)
    }

    /// The same, seen from a program which is `up` programs below that of the item.
    pub(crate) fn seen_from(self, up: usize) -> Self {
        ByCount(seen_from(self.0, up))
    }
}

impl Lowerer<'_> {
    pub(crate) fn by_length(&self, item: ByCount, length: Length, node: &Tree) -> Result<Place> {
        self.with_length(item.0, length, node)
    }

    /// `place`, which was made with [`Length::Sent`], with another length: for an operand of which only later is known what it is for.
    pub(crate) fn with_length(&self, place: Place, length: Length, node: &Tree) -> Result<Place> {
        match length {
            Length::Sent => Ok(place),
            Length::Changed if self.rules.only_moves_fill_groups => Ok(place),
            Length::Received | Length::Changed => self.received(place, node),
            Length::Returned => Ok(whole(place)),
            Length::Passed => Ok(self.passed_whole(place)),
            Length::Start if place.part.is_none() => Ok(without_counts(place)),
            Length::Start => Ok(place),
        }
    }

    /// [`Length::Received`]
    fn received(&self, mut place: Place, node: &Tree) -> Result<Place> {
        self.needs_address_size(&place, node)?;
        if self.is_unbounded_group(&place) {
            self.unbounded_received(&place, node)?;
            return Ok(place);
        }
        if self.after_table() == Some(AfterTable::MovesAsGnuCobol) {
            return Ok(place);
        }
        // IBM: the actual length "if the group item is followed by a nonsubordinate item" (Enterprise COBOL 6.4 Language Reference, p. 206).
        // Micro Focus has no such exception, also not with ODOSLIDE, where the item behind is nearer than the greatest length ends
        // (HRLHLHPDF40F, HRCDRHCDIR18).
        let is_kept = !self.owner(&place).program.settings.rules.mf_odoslide() && self.is_followed(&place);
        if place.cut.as_ref().is_some_and(|c| c.is_inside) && !is_kept {
            place.cut = None;
        }
        if let Some(mut slides) = place.slides.take() {
            if !is_kept {
                // A table whose number is elsewhere has its occurrences by that number, also beside one whose number is in the group.
                slides.size = filled(slides.size);
            }
            place.slides = depends_on_counts(&slides).then_some(slides);
        }
        Ok(place)
    }

    /// Refuses a group with OCCURS UNBOUNDED as a receiver if the number of its occurrences is in it and no page tells its length
    /// then. Also for the areas of EXEC CICS and EXEC DLI which get something.
    pub(crate) fn unbounded_received(&self, place: &Place, node: &Tree) -> Result<()> {
        if !self.is_unbounded_group(place) {
            return Ok(());
        }
        let mut inside = Vec::new();
        place.cut.iter().for_each(|c| c.are_inside(&mut inside));
        place.slides.iter().flat_map(|s| &s.size).for_each(|c| c.are_inside(&mut inside));
        if !inside.contains(&true) {
            return Ok(());
        }
        let changed = format!("not supported: changing {}, which has OCCURS UNBOUNDED and the number of its occurrences in it", place.name);
        match self.program.settings.rules.unbounded_receiver {
            Some(UnboundedReceiver::ActualLength) => Ok(()),
            Some(UnboundedReceiver::BeyondStorage) => error(node, format!("{changed}: cobc 3.2 writes behind its storage")),
            // [MF] A receiver has the maximum length then (HRLHLHPDF40F), and this one has none.
            Some(UnboundedReceiver::NotTold) | None => match self.decide("URR069", &changed) {
                Ok(_) => Ok(()),
                Err(text) => error(node, text),
            },
        }
    }

    /// `place` where only its storage counts and not its length, as BY REFERENCE of CALL: a group with an OCCURS DEPENDING ON
    /// has all it has room for, wherever the number is, "therefore, the object of the OCCURS DEPENDING ON clause does not need
    /// to be set" (Enterprise COBOL 6.4 Language Reference, p. 206), and Micro Focus gives the program which is called the same
    /// storage (HRLHLHPDF804). IBM says that only of a group which nothing follows; Micro Focus has no such condition. Where the
    /// group itself is behind a table, its place still follows from the number there.
    fn passed_whole(&self, place: Place) -> Place {
        match place.part.is_none() && (self.program.settings.rules.mf_odoslide() || !self.is_followed(&place)) {
            true => without_counts(place),
            false => place,
        }
    }

    /// What INITIALIZE changes: all that a group with the number of its
    /// occurrences in it has room for, and where `run.initialize-depending` says so one with the number elsewhere too. That
    /// number is not in the place then, but has to be one of the table all the same: what is left out by it. It sets each item in the
    /// group, so the size of an address in it does not show.
    pub fn initialized(&self, node: &Rc<Tree>) -> Result<(Place, Option<Box<crate::Cut>>)> {
        let mut unused = None;
        let mut place = self.changeable(node, Length::Sent)?;
        // What shares its storage with an address gets other bytes of it.
        if place.item.is_some_and(|id| !self.owner(&place).program.has_untold_address(id)) {
            self.needs_address_size(&place, node)?;
        }
        let name = &place.name;
        self.can_initialize(&place, node)?;
        // Whether all occurrences there can be are set, wherever their number is.
        let is_outside = place.cut.as_ref().is_some_and(|c| !c.is_inside) && place.part.is_none();
        let sets_all = self.rules.initialize_depending == InitializeDepending::All;
        match &place.slides {
            // The manual does not allow it.
            Some(_) if self.after_table() == Some(AfterTable::Moves) => {
                return error(node, format!("INITIALIZE cannot be used for {name}, whose place or length depends on an OCCURS DEPENDING ON"));
            }
            Some(s) if !s.size.is_empty() => {
                return error(node, format!("not supported: INITIALIZE of {name}, as there is something after an OCCURS DEPENDING ON in it"));
            }
            _ => {}
        }
        // A part of the group is within its length by the number, as anywhere else.
        if place.cut.as_ref().is_some_and(|c| c.is_inside) || sets_all && is_outside {
            if self.is_followed(&place) {
                return error(node, format!("not supported: INITIALIZE of {name}, which has an OCCURS DEPENDING ON, and something after it"));
            }
            unused = place.cut.take().filter(|_| is_outside);
        }
        Ok((place, unused))
    }

    /// Whether something is after an item in its record, which would not stay
    /// there if the item got all it has room for.
    fn is_followed(&self, place: &Place) -> bool {
        let owner = self.owner(place);
        if matches!(owner.after_table(), None | Some(AfterTable::Stays)) {
            return false;
        }
        let items = &owner.program.items;
        std::iter::successors(place.item, |&i| items[i].parent).any(|i| {
            let Some(parent) = items[i].parent else { return false };
            items[parent].children.iter().skip_while(|&&c| c != i).skip(1).any(|&c| items[c].redefines.is_none())
        })
    }
}

/// `place` with all occurrences there can be. Where it starts still follows from the tables before it.
fn whole(mut place: Place) -> Place {
    place.cut = None;
    place.slides.iter_mut().for_each(|s| s.size.clear());
    place.slides = place.slides.filter(|s| depends_on_counts(s));
    place
}

/// Whether a place or its length follows from any number of occurrences.
fn depends_on_counts(slides: &Slides) -> bool {
    !slides.before.is_empty() || !slides.size.is_empty() || slides.strides.iter().any(|s| !s.is_empty())
}

/// What `cuts` leave out of a group if the tables whose numbers are in it have all their occurrences.
fn filled(cuts: Vec<Cut>) -> Vec<Cut> {
    let filled = |mut cut: Cut| {
        cut.within = filled(cut.within);
        if cut.is_inside {
            cut.count = Expression::Number(Decimal::new(i128::from(cut.max), 0));
            (cut.least, cut.is_point, cut.is_inside) = (0, false, false);
        }
        // Then only what is left out within its occurrences counts.
        (!cut.within.is_empty() || !matches!(cut.count, Expression::Number(_))).then_some(cut)
    };
    cuts.into_iter().filter_map(filled).collect()
}

/// `place` without a look at the numbers of occurrences in it, for what needs only where it starts. In storage which another
/// program or an address gives, which can be shorter than the table has room for, only what is there without any occurrence
/// has to be in it.
fn without_counts(mut place: Place) -> Place {
    let is_given = matches!(place.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
    let none = |c: &mut Cut| {
        c.count = Expression::Number(Decimal::new(0, 0));
        (c.least, c.is_point) = (0, false);
        c.within.clear();
    };
    match is_given {
        true => {
            place.cut.iter_mut().for_each(|c| none(c));
            place.slides.iter_mut().flat_map(|s| &mut s.size).for_each(none);
        }
        false => place = whole(place),
    }
    place
}
