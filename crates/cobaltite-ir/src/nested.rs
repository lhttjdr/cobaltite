//! What a program uses of those around it: GLOBAL data and files.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics as sem;
use sem::{Definition, ProgramId, Target};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::syntax::{error, upper, Result};
use crate::*;

/// The program around another one, if there is one.
pub(crate) type Outer<'a> = Option<Rc<Lowerer<'a>>>;

/// A place in a program, as the one sees it which is so many programs further
/// in. EXTERNAL records are the same there. The subscripts are not changed.
pub(crate) fn seen_from(mut place: Place, inside: usize) -> Place {
    fn counts(cut: &mut Cut, inside: usize) {
        if let Expression::Item(count) = &cut.count {
            cut.count = Expression::Item(seen_from(count.clone(), inside));
        }
        cut.within.iter_mut().for_each(|c| counts(c, inside));
    }
    place.cut.iter_mut().for_each(|c| counts(c, inside));
    if let Some(s) = &mut place.slides {
        s.before.iter_mut().chain(s.strides.iter_mut().flatten()).chain(&mut s.size).for_each(|c| counts(c, inside));
    }
    place.area = match place.area {
        Area::Own => Area::Outer(inside),
        Area::Parameter(n) => Area::OuterParameter(inside, n),
        Area::External(n) => Area::External(n),
        Area::Outer(up) => Area::Outer(up + inside),
        Area::OuterParameter(up, n) => Area::OuterParameter(up + inside, n),
        Area::Based(n) => Area::OuterBased(inside, n),
        Area::OuterBased(up, n) => Area::OuterBased(up + inside, n),
        Area::Address(a) => Area::Address(a),
    };
    place
}

impl<'a> Lowerer<'a> {
    /// This program, and those around it.
    pub fn outwards(&self) -> impl Iterator<Item = &Lowerer<'a>> {
        std::iter::successors(Some(self), |l| l.outer.as_deref())
    }

    /// How many programs further out one is, and what is known of it.
    pub fn around(&self, id: ProgramId) -> Option<(usize, &Lowerer<'a>)> {
        self.outwards().enumerate().find(|(_, l)| l.id == id)
    }

    /// The program which has a place.
    pub fn owner(&self, place: &Place) -> &Lowerer<'a> {
        let up = match place.area {
            Area::Own | Area::Parameter(_) | Area::Based(_) | Area::Address(_) => 0,
            Area::Outer(up) | Area::OuterParameter(up, _) | Area::OuterBased(up, _) => up,
            // Each has those of the programs around it first.
            Area::External(n) => self.outwards().skip(1).take_while(|l| n.own < l.externals.len()).count(),
        };
        self.outwards().nth(up).expect("there are as many")
    }

    /// What a name stands for, also in the programs around this one. `None` if
    /// it is built in.
    pub fn resolved(&self, name: &Tree) -> Result<Option<Target>> {
        match self.outcome(name) {
            Some(&sem::Outcome::Resolved(t)) if self.around(t.program).is_some() => {
                self.one_for_the_class(name, t)?;
                Ok(Some(t))
            }
            _ => Ok(self.definition(name)?.map(|definition| Target { program: self.id, definition })),
        }
    }

    /// [MF] `C::N` and `N OF C` are the one item N of the class C. The data of its CLASS-OBJECT and OBJECT paragraphs is not
    /// one: each class which inherits C has that of the class object again ([`Unit::Factory`]), and each object its own, so
    /// that the statement would take the copy of the class or the object which got the message.
    fn one_for_the_class(&self, name: &Tree, t: Target) -> Result<()> {
        let is_item = matches!(t.definition, Definition::Item(_) | Definition::Condition(_));
        let of_paragraph = |l: &Lowerer| ["factoryDefinition", "classObjectDefinition", "instanceDefinition"].iter().any(|n| l.program.node.is_node_named(n));
        if is_item && self.around(t.program).is_some_and(|(_, l)| of_paragraph(l)) && self.is_named_by_class(name) {
            return error(name, format!("not supported: {} by the name of its class, as it is in the CLASS-OBJECT or OBJECT paragraph, of whose data there can be more than one", upper(name)));
        }
        Ok(())
    }

    /// [MF] A reference modifier in parentheses after `C::N` or `SELF::N` is refused: the pages have it after a name with `::` of a
    /// group (Pointer dereferencing, SxqxYvQ3NfNo9YB4zwNvCw of Visual COBOL 10.0), and after a member only `[offset:length]`
    /// (GUID-CF8F85BD of Enterprise Developer 11.0); see docs/evidence/README.md.
    pub(crate) fn modified_member(&self, name: &Tree, modifier: &Option<Rc<Tree>>) -> Result<()> {
        if modifier.is_some() && self.is_member(name) {
            return error(name, format!("not supported: a reference modifier after {} with SELF or the name of a class, which no page shows: write it without", upper(name)));
        }
        Ok(())
    }

    /// Whether a name is written as a member of the class or the object: `C::N`, `N OF C` or `SELF::N`.
    pub(crate) fn is_member(&self, name: &Tree) -> bool {
        let of_self = || {
            let expression = name.parent().filter(|p| p.is_node_named("memberAccess")).and_then(|p| p.parent());
            expression.and_then(|m| m.child_named("identifier_format6")).is_some_and(|base| upper(&base) == "SELF")
        };
        self.is_micro_focus_objects() && (self.is_named_by_class(name) || of_self())
    }

    /// Whether the class of a name is written with it: `C::N`, `TYPE C::N`, `SELFCLASS::N` or `N OF C`.
    fn is_named_by_class(&self, name: &Tree) -> bool {
        let is_data = |n: &Rc<Tree>| matches!(self.outcome(n), Some(sem::Outcome::Resolved(t)) if !matches!(t.definition, Definition::Other(_)));
        let is_class = |n: &Rc<Tree>| !is_data(n) && self.outwards().any(|l| l.program.node.has_child("classDefinition") && l.program.name.trim().eq_ignore_ascii_case(&upper(n)));
        let Some(parent) = name.parent() else { return false };
        if parent.is_node_named("memberAccess") {
            let Some(base) = parent.parent().and_then(|m| m.children().into_iter().find(|c| c.is_node())) else { return false };
            return base.is_node_named("type")
                || base.is_node_named("identifier_format6") && upper(&base) == "SELFCLASS"
                || crate::syntax::below(&base, "dataName").is_some_and(|n| base.is_node_named("identifier_format2") && is_class(&n));
        }
        parent.children_named("qualifier").iter().any(|q| q.children_named("dataName").iter().any(is_class))
    }

    /// An item or an index of this program or one around it, with subscripts, and the length for what it is used for.
    pub fn place_in(&self, target: Option<Target>, name: &Tree, subscripts: Vec<Expression>, length: Length) -> Result<Place> {
        let place = match target.and_then(|t| Some((self.around(t.program)?, t.definition))) {
            Some(((up, l), definition)) if up > 0 => l.place_by_count(Some(definition), name, subscripts)?.seen_from(up),
            _ => self.place_by_count(target.map(|t| t.definition), name, subscripts)?,
        };
        self.by_length(place, length, name).map(|p| self.with_unset(p))
    }

    /// A special register which is the same in all programs of a source unit.
    /// `None` if this is the outermost one.
    pub fn shared(&self, register: impl Fn(&Lowerer<'a>) -> Option<Place>) -> Option<Place> {
        let (up, l) = self.outwards().enumerate().last().filter(|l| l.0 > 0)?;
        register(l).map(|p| seen_from(p, up))
    }

    /// A place in a program which is so many further out, as this one sees it.
    pub fn seen(&self, place: Place, up: usize) -> Place {
        if up == 0 { place } else { seen_from(place, up) }
    }

    // -- files ---------------------------------------------------------------

    /// [MF] The file in whose record area the item is, if that area is there only while the file is open (HOSTFD).
    fn area_while_open_of(&self, item: usize) -> Option<usize> {
        let file = self.program.items[self.program.record_of(item)].file?;
        self.files[file].as_ref().is_some_and(|f| f.area_while_open).then_some(file)
    }

    /// Adds the files of other programs which this one uses.
    pub fn describe_outer_files(&mut self) {
        for r in &self.program.references {
            let &sem::Outcome::Resolved(t) = &r.outcome else { continue };
            let Some((up, l)) = self.around(t.program).filter(|a| a.0 > 0) else { continue };
            let file = match t.definition {
                Definition::File(f) => Some(f),
                // WRITE has the name of a record.
                Definition::Item(i) if l.program.items[i].parent.is_none() => l.program.items[i].file,
                // [MF] HOSTFD (HRCDRHCDIR8S): a field, or a condition-name of one, reaches the record area too.
                Definition::Item(i) => l.area_while_open_of(i),
                Definition::Condition(c) => l.area_while_open_of(l.program.conditions[c].item),
                _ => None,
            };
            let Some(file) = file.filter(|&f| !self.outer_files.contains(&(t.program, f))) else { continue };
            // [MF] HOSTFD: the length of an item which does not vary is known without its record area.
            if let Definition::Item(i) = t.definition {
                let is_fixed = !l.program.items[i].occurs.is_some_and(|o| o.variable) && !l.varies(i);
                if is_fixed && l.area_while_open_of(i).is_some() && is_measured(&r.node) {
                    continue;
                }
            }
            let see = |p: Place| seen_from(p, up);
            let seen = |e: Expression| if let Expression::Item(p) = e { Expression::Item(see(p)) } else { e };
            let seen = l.files[file].clone().map(|f| File {
                outer: Some((up, file)),
                assigned: match f.assigned {
                    Operand::Item(p) => Operand::Item(see(p)),
                    other => other,
                },
                record: see(f.record),
                length: f.length.map(see),
                length_read: f.length_read.map(see),
                record_word: f.record_word.map(see),
                status: f.status.map(see),
                linage: f.linage.map(|l| Linage {
                    lines: seen(l.lines),
                    footing: l.footing.map(seen),
                    top: seen(l.top),
                    bottom: seen(l.bottom),
                    counter: see(l.counter),
                }),
                keyed: f.keyed.map(|k| Keyed { number: k.number.map(see), ..k }),
                ..f
            });
            // [MF] HOSTFD (HRCDRHCDIR8S): the record area of a GLOBAL file is that of the program around this one, and
            // whether the file is open is tracked there; which this program does with it is not followed.
            if let Some(f) = seen.as_ref().filter(|f| f.area_while_open && !crate::hostfd::accepted_as_without(&self.program.settings.rules.unspecified)) {
                let text = format!(
                    "not supported: the GLOBAL file {} of {}, whose record area is there only while it is open (HOSTFD, HRCDRHCDIR8S), used in the program {} inside it, which is not followed; --unspecified UFI039=unguaranteed UFI040=unguaranteed UFI041=unguaranteed accepts it, as without HOSTFD",
                    f.name, l.program.name, self.program.name
                );
                let e = Error { position: crate::syntax::position(&r.node), text };
                if !self.errors.iter().any(|x| x.position == e.position && x.text == e.text) {
                    self.errors.push(e);
                }
            }
            self.outer_files.push((t.program, file));
            self.files.push(seen);
        }
    }

    /// The file of a program, as one of [`Program::files`] of this one.
    pub fn file_in(&self, program: ProgramId, file: FileId) -> FileId {
        if program == self.id {
            return file;
        }
        let found = self.outer_files.iter().position(|&f| f == (program, file));
        self.program.files.len() + found.expect("all which are used were described")
    }

    /// Where a file is described: in which program, and which one it is there.
    pub fn described(&self, file: FileId) -> (ProgramId, &'a sem::File) {
        let own = self.program;
        match own.files.get(file) {
            Some(f) => (self.id, f),
            None => {
                let (program, f) = self.outer_files[file - own.files.len()];
                let there = self.around(program).expect("it is around this one").1.program;
                (program, &there.files[f])
            }
        }
    }
}

/// How records are kept in a GLOBAL file depends on the statements of all
/// programs which use it. Gives whether something was changed.
pub(crate) fn agree_on_files(programs: &mut [Program]) -> bool {
    let mut all = Vec::new();
    for (i, p) in programs.iter().enumerate() {
        for (f, file) in p.files.iter().enumerate() {
            let Some((up, there)) = file.outer else { continue };
            let home = (0..up).fold(i, |at, _| programs[at].parent.expect("there are as many"));
            all.push(((i, f), (home, there)));
        }
    }
    let mut changed = false;
    // To the program which has it, and then from there to the others.
    for ((i, f), (j, g)) in all.iter().copied().chain(all.iter().map(|&(a, b)| (b, a))) {
        let is_print = |p: &Program, f: FileId| p.files[f].organization == Organization::Print;
        if is_print(&programs[i], f) && !is_print(&programs[j], g) {
            programs[j].files[g].organization = Organization::Print;
            changed = true;
        }
    }
    changed
}

/// For a name which is neither in this program, nor in one around it.
pub(crate) fn elsewhere<T>(name: &Tree) -> Result<T> {
    error(name, format!("not supported: {}, which belongs to another program", upper(name)))
}

/// Whether only the length of what the name is for is asked: LENGTH OF, BYTE-LENGTH OF, or the function LENGTH or
/// BYTE-LENGTH. Not a name in a subscript or reference modification there.
fn is_measured(node: &Rc<Tree>) -> bool {
    let mut at = node.parent();
    while let Some(n) = at.filter(|n| !n.is_node_named("statement")) {
        match n.name().unwrap_or_default() {
            "subscript" | "referenceModifier" => return false,
            "lengthOf" | "byteLengthOf" => return true,
            // The grammar takes LENGTH OF for a number where it may be one (`Lowerer::length_of`).
            "numericLiteral" | "literalValue" if ["LENGTH ", "BYTE-LENGTH "].iter().any(|w| upper(&n).starts_with(w)) => return true,
            "function" | "functionWithoutKeyword" => return n.child_named("functionName").is_some_and(|f| ["LENGTH", "BYTE-LENGTH"].contains(&upper(&f).as_str())),
            _ => {}
        }
        at = n.parent();
    }
    false
}
