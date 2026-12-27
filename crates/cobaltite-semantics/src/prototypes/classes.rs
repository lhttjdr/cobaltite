//! [MF] The classes of object references (HRLHLHPDF40Q): whether two are of the same class (HRLHLHPDF620S004), and whether a SET of
//! one to the other is possible (HRLHLHPDFC03, format 9), by which the item after RETURNING of CALL ... AS conforms to that of the
//! header (HRLHLHPDF620S008).

use super::*;
use crate::inherited;

/// What an object reference has after OBJECT REFERENCE. Nothing of it is there for a universal one.
struct Reference {
    is_factory: bool,
    is_only: bool,
    is_active: bool,
    /// The name of the class or interface, in upper case.
    name: Option<String>,
    /// The file which CLASS-CONTROL gives the class: it names the class for all programs.
    file: Option<String>,
    is_interface: bool,
}

impl Reference {
    fn of(model: &Model, (program, item): (ProgramId, ItemId)) -> Reference {
        let usage = all_below(&model.programs[program].items[item].node, "usageClause").first().map(|u| text_of(u)).unwrap_or_default().to_uppercase();
        let words: Vec<&str> = usage.split_whitespace().skip_while(|w| *w != "REFERENCE").skip(1).filter(|w| *w != "OF").collect();
        let has = |word: &str| words.contains(&word);
        let rest: Vec<&str> = words.iter().copied().filter(|w| !["FACTORY", "ONLY", "ACTIVE-CLASS"].contains(w)).collect();
        let name = Some(rest.join(" ")).filter(|n| !n.is_empty());
        let around: Vec<&Program> = std::iter::successors(Some(program), |&i| model.programs[i].parent).map(|i| &model.programs[i]).collect();
        let file = name.as_ref().and_then(|n| around.iter().find_map(|p| inherited::file_of(&p.node, n)));
        let is_interface = name.as_ref().is_some_and(|n| around.iter().any(|p| p.others.iter().any(|o| o.kind == "interface" && o.name == *n)));
        Reference { is_factory: has("FACTORY"), is_only: has("ONLY"), is_active: has("ACTIVE-CLASS"), name, file, is_interface }
    }

    fn has_name_of(&self, other: &Reference) -> bool {
        match (&self.file, &other.file) {
            (Some(own), Some(other)) => own == other,
            _ => self.name == other.name && self.is_interface == other.is_interface,
        }
    }
}

/// Whether two object references are described with the same class, and both or none with FACTORY, ONLY and ACTIVE-CLASS.
pub(super) fn has_same_class(model: &Model, a: (ProgramId, ItemId), b: (ProgramId, ItemId)) -> bool {
    let (x, y) = (Reference::of(model, a), Reference::of(model, b));
    (x.is_factory, x.is_only, x.is_active) == (y.is_factory, y.is_only, y.is_active) && x.has_name_of(&y)
}

/// Whether the object reference `from` can be the sending one of a SET, and `to` the receiving one; an error tells why that is not
/// known. Where the source of the classes is not here, it is as with SET: the object is checked when it comes back.
pub(super) fn can_be_set(model: &Model, from: (ProgramId, ItemId), to: (ProgramId, ItemId)) -> Result<bool, String> {
    let (x, y) = (Reference::of(model, from), Reference::of(model, to));
    if y.name.is_none() && !y.is_active {
        return Ok(true);
    }
    if x.is_active || y.is_active {
        return Err("one of the two is described with ACTIVE-CLASS".into());
    }
    let (Some(own), Some(wanted)) = (&x.name, &y.name) else { return Ok(false) };
    if x.is_factory != y.is_factory {
        return Ok(false);
    }
    if x.has_name_of(&y) {
        return Ok(x.is_only || !y.is_only);
    }
    if y.is_interface {
        return Err(format!("whether {own} implements or inherits from the interface {wanted} is not followed"));
    }
    if x.is_interface || y.is_only {
        return Ok(false);
    }
    let (Some(file), Some(superclass)) = (&x.file, &y.file) else {
        return Err(format!("the CLASS-CONTROL paragraph does not have {own} or {wanted}"));
    };
    match inherits(model, file, superclass) {
        Some(it_does) => Ok(it_does),
        None if !x.is_factory => Ok(true),
        None => Err(format!("this source does not tell whether {own} inherits from {wanted}")),
    }
}

/// Whether a class inherits from another, both by their files; `None` if the source of a class between them is not here.
fn inherits(model: &Model, file: &str, superclass: &str) -> Option<bool> {
    let mut seen = vec![file.to_string()];
    loop {
        let units = model.programs.iter().filter(|p| p.parent.is_none()).map(|p| p.node.clone());
        match inherited::superclass(units, seen.last()?)? {
            None => return Some(false),
            Some(next) if next == superclass => return Some(true),
            // One which inherits from itself.
            Some(next) if seen.contains(&next) => return None,
            Some(next) => seen.push(next),
        }
    }
}
