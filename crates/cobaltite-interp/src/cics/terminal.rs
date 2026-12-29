//! The fields of maps.

use std::ops::Range;

use cobaltite_ir::{Area, Datum};
use cobaltite_runtime::{display_as, Kind};

use super::quoted;
use crate::memory::STORAGE;
use crate::{Machine, Result1};

impl Machine<'_> {
    /// The fields of a map which have something in them, as `NAME = 'A'`. Those
    /// with LOW-VALUES are not sent.
    pub(super) fn fields(&self, area: Area, record: &str, range: Range<usize>) -> Result1<Vec<String>> {
        let start = self.area_of(area)?.0;
        // As the program has it which it belongs to.
        let (up, own) = match area {
            Area::Outer(up) => (up, Area::Own),
            Area::OuterParameter(up, n) => (up, Area::Parameter(n)),
            other => (0, other),
        };
        let mut all: Vec<(usize, bool, String, &Datum)> = Vec::new();
        for d in self.programs[self.outer(up)].data.iter().filter(|d| d.area == own && !d.is_group && d.name != "FILLER") {
            let mut places = vec![(start + d.address, String::new())];
            for &(stride, max) in &d.tables {
                let mut next = Vec::new();
                for (a, subscripts) in &places {
                    let comma = if subscripts.is_empty() { "" } else { ", " };
                    next.extend((0..max as usize).map(|i| (a + i * stride, format!("{subscripts}{comma}{}", i + 1))));
                }
                places = next;
            }
            for (a, subscripts) in places.into_iter().filter(|p| p.0 >= range.start && p.0 + d.size <= range.end) {
                let name = if subscripts.is_empty() { d.name.clone() } else { format!("{}({subscripts})", d.name) };
                all.push((a, d.groups.last().is_none_or(|g| g != record), name, d));
            }
        }
        // Where several are at the same place, that of the record itself.
        all.sort_by_key(|x| (x.0, x.1));
        let (mut lines, mut end) = (Vec::new(), 0);
        for (a, _, name, d) in all {
            if a < end {
                continue;
            }
            // Exactly the bytes of the fields which are read are sent, not FILLER: those which a
            // shorter record left undefined are refused, as by `sent` of other commands.
            self.check_defined(&(a..a + d.size), record)?;
            self.check_known_at(&(a..a + d.size), &d.name)?;
            let bytes = self.memory.during(STORAGE, || &self.memory[a..a + d.size]);
            if bytes.iter().all(|b| *b == 0) {
                continue;
            }
            end = a + d.size;
            let shown = match &*d.kind {
                Kind::Number(_) => match display_as(cobaltite_ir::style(self.rules()), &d.kind, bytes) {
                    Ok(t) => String::from_utf8_lossy(&t).into_owned(),
                    Err(_) => quoted(bytes),
                },
                _ => quoted(bytes),
            };
            lines.push(format!("{name} = {shown}"));
        }
        Ok(lines)
    }

    /// Whether any of the programs uses a field of the EIB.
    pub(super) fn is_eib_used(&self, field: &str) -> bool {
        self.programs.iter().any(|p| p.cics.as_ref().is_some_and(|a| a.uses.contains(&field)))
    }
}
