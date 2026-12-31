import sys
r='/home/demo/.cobaltite/scratch-moved/t1338-design/koopa-rs-t1338d/crates/'
def sub(f,a,b):
    s=open(r+f,encoding='utf8').read(); assert s.count(a)==1,(f,a[:60],s.count(a)); open(r+f,'w',encoding='utf8').write(s.replace(a,b))
u='cobaltite-semantics/src/user_functions.rs'
c='cobaltite-semantics/src/prototypes/called_as.rs'
p='cobaltite-semantics/src/prototypes.rs'
h='cobaltite-ir/src/held.rs'; R='cobaltite-ir/src/reach.rs'; A='cobaltite-ir/src/activations.rs'
M='std::env::var("MUT").as_deref() == Ok("%s")'
# --- places
sub(u,'''        let place = match record.section {
            _ if record.external => Some(" but EXTERNAL"),
            _ if target.program != self.id => Some(" of this program"),
            _ if record.global => Some(" but GLOBAL"),
            Section::WorkingStorage => None,
            Section::Linkage => Some(" but in LINKAGE"),
            Section::File => Some(" but in the FILE SECTION"),
            _ => Some(""),
        };
        if let Some(place) = place {
            self.not_yet(a, name, &format!("with {own} as argument, which is not in WORKING-STORAGE{place}"), "MOVE it to an item of WORKING-STORAGE, and give that");
            return None;
        }
''','''        if !matches!(record.section, Section::WorkingStorage | Section::LocalStorage | Section::Linkage | Section::File) {
            let above = std::iter::successors(record.node.parent(), |n| n.parent()).find(|n| n.name().is_some_and(|s| s.ends_with("Section")) && has_text(n));
            let words = above.map(|n| text_of(&n).to_uppercase()).unwrap_or_default();
            let place = match words.split_whitespace().next() {
                Some(first) if words.split_whitespace().nth(1).is_some_and(|w| w.starts_with("SECTION")) => format!("in the {first} SECTION"),
                _ => "declared in the procedure division".to_string(),
            };
            self.not_yet(a, name, &format!("with {own} as argument, which is {place}"), "MOVE it to an item of WORKING-STORAGE, and give that");
            return None;
        }
''')
# --- groups
sub(u,'''        if is_taken && !crate::prototypes::has_same_definition(''','''        if is_taken && (i.is_group() || f.items[parameter].is_group()) {
            use crate::prototypes::called_as::{as_group, characters_of, AsGroup};
            let is_element = !w.children_named("subscript").is_empty();
            let has = characters_of(owner, item, is_element);
            let rule = "where one of the two is a group";
            match as_group(&f.items[parameter], has) {
                AsGroup::Conforms => {}
                AsGroup::NoText => {
                    let text = format!("{own} is described as {}, and the parameter {} of {name} as {}: {rule}, the other has to be a group or an elementary alphanumeric item (HRLHLHPDF620S002); MOVE it to an item described as the parameter, and give that", description(i), q.name, description(&f.items[parameter]));
                    self.wrong(a, ids::FUNCTIONS_ARGUMENT, text);
                    return None;
                }
                AsGroup::Shorter(has, wanted) => {
                    let text = format!("{own} has {has} bytes, fewer than the {wanted} of the parameter {} of {name}: {rule}, the parameter has as many character positions as the argument, or fewer (HRLHLHPDF620S002); MOVE it to an item described as the parameter, and give that", q.name);
                    self.wrong(a, ids::FUNCTIONS_ARGUMENT, text);
                    return None;
                }
                AsGroup::Unknown => {
                    self.not_yet(a, name, &format!("with {own} as argument, as it is not known before the run whether it is at least as long as the parameter {} (HRLHLHPDF620S002)", q.name), "MOVE it to an item described as the parameter, and give that");
                    return None;
                }
            }
        } else if is_taken && !crate::prototypes::has_same_definition(''')
sub(u,'''fn result_refused(p: &Program, item: ItemId) -> Option<String> {
    let i = &p.items[item];
    if !i.is_group() || i.section != Section::Linkage || i.level != 1 {
        return kind_refused(p, item);
    }
''','''fn result_refused(p: &Program, item: ItemId) -> Option<String> {
    let i = &p.items[item];
    if !i.is_group() || i.section != Section::Linkage || i.level != 1 {
        return kind_refused(p, item);
    }
    group_refused(p, item)
}

fn parameter_refused(p: &Program, item: ItemId) -> Option<String> {
    let i = &p.items[item];
    if !i.is_group() || i.section != Section::Linkage || i.level != 1 {
        return kind_refused(p, item);
    }
    group_refused(p, item).or_else(|| crate::calls::varies(p, item).then(|| "a group with OCCURS DEPENDING ON".into()))
}

fn group_refused(p: &Program, item: ItemId) -> Option<String> {
    let i = &p.items[item];
''')
sub(u,'''            if let Some(kind) = kind_refused(p, item) {
                let what = if kind == "a group" { format!("with the group {}", q.name) } else { format!("with {}, which is {kind}", q.name) };
                self.not_yet(&q.node, name, &what, "describe the parameter as an elementary number or as PIC X in LINKAGE");
            } else if let Some(clause) = clause_refused(i) {''','''            if let Some(kind) = parameter_refused(p, item) {
                let what = format!("with {}, which is {kind}", q.name);
                self.not_yet(&q.node, name, &what, "describe the parameter as a number, as PIC X or as a group in LINKAGE");
            } else if let Some(clause) = clause_refused(i).filter(|_| !i.is_group()) {''')
sub(u,'let is_taken = kind_refused(f, parameter).is_none() && !q.by_value;','let is_taken = parameter_refused(f, parameter).is_none() && !q.by_value;')
sub(p,'mod called_as;','pub(crate) mod called_as;')
sub(c,'''impl Checker<'_> {
    /// How `call` tells''','''/// The bytes which an argument has: at least, and at most if that is known.
#[derive(Clone, Copy)]
pub(crate) struct Characters { pub least: Option<u64>, pub most: Option<u64> }
pub(crate) enum AsGroup { Conforms, NoText, Shorter(u64, u64), Unknown }

pub(crate) fn characters_of(p: &Program, item: ItemId, is_element: bool) -> Option<Characters> {
    if !is_text(&p.items[item]) { return None; }
    let least = least_length(p, item, is_element);
    let most = if is_element { p.items[item].layout.filter(|_| !p.is_unbounded(item)).map(|l| l.size) } else { p.greatest_length(item) };
    let moves = p.settings.rules.mf_odoslide() && std::env::var("MUT").as_deref() != Ok("slide");
    Some(match most {
        Some(_) if !moves => Characters { least: most, most },
        _ => Characters { least, most },
    })
}

pub(crate) fn as_group(parameter: &DataItem, given: Option<Characters>) -> AsGroup {
    let Some(given) = given.filter(|_| is_text(parameter)) else { return AsGroup::NoText };
    let Some(wanted) = parameter.layout.map(|l| l.total()) else { return AsGroup::Unknown };
    match (given.least, given.most) {
        (Some(least), _) if least >= wanted => AsGroup::Conforms,
        (_, Some(most)) if most < wanted => AsGroup::Shorter(most, wanted),
        _ => AsGroup::Unknown,
    }
}

impl Checker<'_> {
    /// How `call` tells''')
sub(c,'''            let Some((own, is_exact)) = characters.filter(|_| is_text(parameter)) else {
                out.push(wrong("where one of the two is a group, the other has to be a group or an elementary alphanumeric item (HRLHLHPDF620S002)"));
                return as_is;
            };
            match (own, wanted) {
                (Some(own), Some(wanted)) if own >= wanted => {
                    if parameter.justified && own > wanted && passing == Passing::Content {
                        out.push(unknown("the parameter is JUSTIFIED and shorter than the group"));
                    }
                }
                (Some(own), Some(wanted)) if is_exact => out.push(wrong(&format!("it has {own} bytes, fewer than the {wanted} of the parameter (HRLHLHPDF620S002)"))),
                _ => out.push(unknown("it is not known before the run whether it is at least as long as the parameter (HRLHLHPDF620S002)")),
            }
''','''            let is_element = first_below(node, "subscript").is_some();
            let has = match argument {
                Some((program, item, false)) => characters_of(&self.model.programs[program], item, is_element),
                _ => characters.map(|(least, is_exact)| Characters { least, most: least.filter(|_| is_exact) }),
            };
            match as_group(parameter, has) {
                AsGroup::NoText => out.push(wrong("where one of the two is a group, the other has to be a group or an elementary alphanumeric item (HRLHLHPDF620S002)")),
                AsGroup::Conforms => {
                    // Where the least length is that of the parameter it ran before.
                    let least = characters.and_then(|c| c.0);
                    if parameter.justified && passing == Passing::Content && least != wanted {
                        out.push(unknown(if least > wanted { "the parameter is JUSTIFIED and shorter than the group" } else { "the parameter is JUSTIFIED, and the length of the group varies" }));
                    }
                }
                AsGroup::Shorter(own, wanted) => out.push(wrong(&format!("it has {own} bytes, fewer than the {wanted} of the parameter (HRLHLHPDF620S002)"))),
                AsGroup::Unknown => out.push(unknown("it is not known before the run whether it is at least as long as the parameter (HRLHLHPDF620S002)")),
            }
''')
# --- reach
sub(h,'''    let is_anywhere = |p: &Place| matches!(p.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
    (is_anywhere(a)''','''    (is_anywhere(a)''')
sub(h,'''/// Whether where a place is, or how long, depends on what `changed` has.''','''/// Whether a place can be any storage: a parameter, and what a pointer says.
pub(crate) fn is_anywhere(p: &Place) -> bool {
    matches!(p.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_))
}

/// Whether where a place is, or how long, depends on what `changed` has.''')
sub(R,'use crate::held::can_share;','use crate::held::{is_anywhere, overlap};')
sub(R,'use crate::{Area, Place};','use crate::{Area, Place};\nfn mutant(n: &str) -> bool { std::env::var("MUT").as_deref() == Ok(n) }')
sub(R,'''        let is_anywhere = matches!(p.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..) | Area::Address(_));
        if is_anywhere || by.by_reference.iter().any(|a| can_share(p, a)) {
            return true;
        }
        if !by.can_call {
            return false;
        }
''','''        if is_anywhere(p) || by.by_reference.iter().any(|a| overlap(p, a)) {
            return true;
        }
        if !by.goes_outside() {
            return false;
        }
''')
sub(R,'matches!(p.area, Area::External(_)) || is_kept || by.is_entered_again &&','matches!(p.area, Area::External(_)) && !(mutant("ext") && !by.can_call) || is_kept && !(mutant("kept") && !by.can_call) || by.can_call && by.is_entered_again &&')
sub(R,'''impl Lowerer<'_> {
    /// What the function of `a` can reach''','''impl Reached {
    pub(crate) fn goes_outside(&self) -> bool {
        self.can_call || !mutant("any") && self.by_reference.iter().any(is_anywhere)
    }
}

impl Lowerer<'_> {
    /// What the function of `a` can reach''')
sub(A,'true if a.can_call && self.section_value(c).is_none() => self.any_place(c, Length::Sent).ok(),','true if (a.can_call || reached.goes_outside() && std::env::var("MUT").as_deref() != Ok("index")) && self.section_value(c).is_none() => self.any_place(c, Length::Sent).ok(),')

sub(R,"by.by_reference.iter().any(|a| overlap(p, a))","by.by_reference.iter().any(|a| self.overlaps(p, a))")
sub(R,"""    /// Which index of the unit that has it a place is.""","""    fn overlaps(&self, p: &Place, a: &Place) -> bool {
        if overlap(p, a) { return true; }
        let (Area::External(n), Area::External(m)) = (p.area, a.area) else { return false };
        if n == m || mutant("same") { return false; }
        let (e, x) = (&self.externals[n], &self.externals[m]);
        let rules = &self.rules;
        let is_one = x.of_file == e.of_file && match e.of_file {
            true if rules.external_files_have_case => x.name == e.name,
            false if rules.external_records_have_case => x.external_name == e.external_name,
            _ => x.name.eq_ignore_ascii_case(&e.name),
        };
        let (y, z) = (p.extent(), a.extent());
        is_one && y.start < z.end && z.start < y.end
    }

    /// Which index of the unit that has it a place is.""")
sub(u,"""Definition::Constant(_) => return Some(Way::Content),
            Definition::Other(o) if""","""Definition::Constant(_) => return Some(Way::Content),
            Definition::Other(o) if owner.others[o].kind != "function" && owner.others[o].kind != "intrinsic function" => {
                self.not_yet(a, name, &format!("with {own} as argument, which is no data item but a {}", owner.others[o].kind), "give an item of WORKING-STORAGE with its value");
                return None;
            }
            Definition::Other(o) if""")
