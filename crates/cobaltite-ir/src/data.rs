//! The items of a program by their names, for what is put into them from
//! outside.

use std::rc::Rc;

use crate::lower::Lowerer;
use crate::*;

/// An item, or a group. Only those which are supported, and have storage.
#[derive(Clone, Debug)]
pub struct Datum {
    /// Upper case, as are `groups`. `FILLER` if it has none.
    pub name: String,
    /// The groups it is in, the innermost first.
    pub groups: Vec<String>,
    /// It is this one of the items of the semantic model's program.
    pub item: cobaltite_semantics::ItemId,
    /// Of the first occurrence.
    pub area: Area,
    pub address: usize,
    /// Of one occurrence. The longest, if there is an OCCURS DEPENDING ON in it.
    pub size: usize,
    pub kind: Rc<Kind>,
    /// The tables it is in, from the outermost: the bytes of an occurrence,
    /// and how many there are.
    pub tables: Vec<(usize, u64)>,
    pub is_group: bool,
    /// It redefines something, or a group around it does.
    pub redefines: bool,
}

impl Lowerer<'_> {
    pub fn data(&self) -> Vec<Datum> {
        (0..self.program.items.len()).filter_map(|i| self.datum(i)).collect()
    }

    fn datum(&self, id: cobaltite_semantics::ItemId) -> Option<Datum> {
        let items = &self.program.items;
        let item = &items[id];
        if item.renames.is_some() || self.program.is_in_type(id) {
            return None;
        }
        let (area, record) = self.record_at(id)?;
        let around = || std::iter::successors(Some(id), |&i| items[i].parent);
        let layout = self.layout(id, &item.node).ok()?;
        // It is not always at the same place, nor are all occurrences as long.
        if self.slides(id, &item.node).ok()?.1.is_some() {
            return None;
        }
        let name = |i: usize| items[i].name.as_deref().unwrap_or("FILLER").to_uppercase();
        Some(Datum {
            name: name(id),
            groups: around().skip(1).map(name).collect(),
            item: id,
            area,
            address: record + layout.offset as usize,
            size: layout.size as usize,
            kind: Rc::new(self.kind_of(id).ok()?),
            tables: self.tables(id).ok()?.into_iter().map(|(_, stride, max)| (stride, max)).collect(),
            is_group: item.is_group(),
            redefines: around().any(|i| items[i].redefines.is_some()),
        })
    }
}
