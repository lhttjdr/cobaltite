//! Which entries can have BLANK WHEN ZERO, and which pictures can have S, for every dialect (design/data-descriptions.md, "BLANK
//! WHEN ZERO"). The clause is for elementary items which are numeric without S, or numeric-edited, of USAGE DISPLAY: for any
//! other the item would be as long as its picture and USAGE say, and what is put into it as long as the edited number.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::unspecified::registry;
use cobaltite_rules::{BlankWhenZero, Screens};

use crate::build::{name_of_item, part};
use crate::picture::{string_of, Category, Picture};
use crate::syntax::{all_below, first_below, name_of, says, text_of};
use crate::{ids, Certainty, DataItem, Issue, Program, Usage};

/// What is wrong with an entry, without the page.
struct Wrong {
    id: &'static str,
    node: Rc<Tree>,
    text: String,
    page: Page,
}

enum Page {
    /// By the dialect.
    Of(BlankWhenZero),
    /// It is in the text already, as with a point of the registry.
    InText,
}

/// S beside other symbols than 9, V and P.
fn has_wrong_sign(picture: &Picture) -> bool {
    picture.text.starts_with('S') && picture.category != Category::Numeric
}

fn is_number(picture: &Picture) -> bool {
    matches!(picture.category, Category::Numeric | Category::NumericEdited)
}

/// `signed` of an edited picture is also set by `+`, `-`, CR and DB, which are allowed.
fn has_sign(picture: &Picture) -> bool {
    picture.category == Category::Numeric && picture.signed
}

fn wrong_sign(name: &str, picture: &Picture, node: Rc<Tree>) -> Wrong {
    let text = format!(
        "the picture {} of {name} has S, which is only for a picture of 9, V and P: write - or + for the sign of an edited number, such as -ZZ9, or leave S out",
        picture.text
    );
    Wrong { id: ids::DATA_PICTURE, node, text, page: Page::Of(BlankWhenZero::EditedSign) }
}

fn of_clause(name: &str, why: &str, clause: &Rc<Tree>, which: BlankWhenZero) -> Wrong {
    Wrong { id: ids::DATA_BLANK_WHEN_ZERO, node: clause.clone(), text: format!("{name} cannot have BLANK WHEN ZERO, as {why}"), page: Page::Of(which) }
}

fn of_group(name: &str, clause: &Rc<Tree>) -> Wrong {
    let why = "it has items in it, and the clause is only for elementary items: write it at each number in the group";
    of_clause(name, why, clause, BlankWhenZero::Clause)
}

fn of_no_number(name: &str, picture: &str, clause: &Rc<Tree>) -> Wrong {
    let why = format!("{picture} is neither numeric nor numeric-edited: leave the clause out, or write the picture of a number, such as ZZ9");
    of_clause(name, &why, clause, BlankWhenZero::Clause)
}

fn is_at(issue: &Issue, id: &str, node: &Rc<Tree>) -> bool {
    issue.id == id && Rc::ptr_eq(&issue.node, node)
}

/// Whether the USAGE, its own or that of the nearest group with one, is COMP-1 or COMP-2: some settings make another one of these
/// (`Rules::storage`, `comp_1` and `comp_2`).
fn is_floating(p: &Program, item: &DataItem) -> bool {
    let around = std::iter::successors(Some(item), |i| i.parent.map(|g| &p.items[g]));
    let usage = around.into_iter().find_map(|i| i.node.child_named("usageClause")).and_then(|c| first_below(&c, "usageOperand")).map(|u| name_of(&u));
    let is_named = matches!(usage.as_deref(), Some("COMP-1" | "COMPUTATIONAL-1" | "COMP-2" | "COMPUTATIONAL-2"));
    is_named || matches!(item.usage, Usage::Float | Usage::Double)
}

impl Program {
    /// For an item with S in its picture.
    fn sign_with_blank(&self, name: &str, picture: &Picture, clause: &Rc<Tree>) -> Wrong {
        let remedy = "write a picture which shows the sign, such as -99 or +99";
        if self.settings.rules.blank_when_zero_with_sign_is_untold() {
            let place = format!("not supported: BLANK WHEN ZERO of {name}, whose picture {} has the sign S: {remedy}", picture.text);
            let text = match registry().decide("UDT072", &self.settings.rules.unspecified).noted() {
                Err(refusal) => refusal.with(&place),
                Ok(value) => unreachable!("UDT072 has no value, so the registry accepts none: {value}"),
            };
            return Wrong { id: ids::DATA_BLANK_WHEN_ZERO, node: clause.clone(), text, page: Page::InText };
        }
        of_clause(name, &format!("its picture {} has the sign S: {remedy}", picture.text), clause, BlankWhenZero::Sign)
    }

    fn has_star_told(&self, clause: &Rc<Tree>) -> bool {
        self.issues.iter().any(|i| is_at(i, ids::DATA_BWZ_STAR, clause))
    }

    /// The first thing which is wrong with an item, in the order of the design.
    fn wrong_item(&self, item: &DataItem) -> Option<Wrong> {
        let node = &item.node;
        let usage = node.child_named("usageClause");
        // These have their message, for the picture and for the clause: a picture which is wrong for its USAGE or missing, and a type
        // which is not found, as a missing copybook can have a number in it. A length which is only not known changes nothing.
        let has_wrong_length = self.issues.iter().any(|i| i.certainty == Certainty::Sure && is_at(i, ids::LAYOUT_LENGTH, node));
        let names_type = usage.as_ref().is_some_and(|u| first_below(u, "typedefName").is_some() && !says(u, "POINTER"));
        if has_wrong_length || names_type && item.type_of.is_none() {
            return None;
        }
        let name = name_of_item(item);
        let picture = item.picture.clone();
        let own = node.child_named("pictureClause");
        if let Some(own) = &own {
            // That of `PIC X(n) VARYING` is at NAME-ARR.
            let of_part = || item.children.iter().map(|&c| &self.items[c]).filter(|c| c.is_varying_part() && c.usage == Usage::Display).find_map(|c| c.picture.clone());
            if let Some(x) = picture.clone().or_else(of_part).filter(has_wrong_sign) {
                return Some(wrong_sign(name, &x, first_below(own, "pictureString").unwrap_or_else(|| own.clone())));
            }
        }
        let clause = node.child_named("blankWhenZeroClause")?;
        // The items of class NCHAR are refused with their own page (HRLHLHEDBC0O).
        let is_nchar = match &item.usage {
            Usage::Other(u) => matches!(u.as_str(), "NCHAR" | "JAPANESE"),
            Usage::Display1 => self.settings.nchar,
            _ => false,
        };
        if self.has_star_told(&clause) || is_nchar {
            return None;
        }
        if item.is_group() {
            return Some(of_group(name, &clause));
        }
        if let Some(x) = picture.as_ref().filter(|x| !is_number(x)) {
            let by_value = own.is_none() && item.type_of.is_none() && item.value_clause.is_some() && !usage.is_some_and(|u| first_below(&u, "sqlType").is_some());
            let what = if by_value { format!("the picture {}, which its VALUE gives it,", x.text) } else { format!("its picture {}", x.text) };
            return Some(of_no_number(name, &what, &clause));
        }
        let is_shown = match item.usage {
            Usage::Display => true,
            Usage::National => !self.settings.rules.blank_when_zero_is_not_national(),
            _ => false,
        };
        if !is_shown {
            let has_number = picture.is_some() || own.is_some() || is_floating(self, item);
            let remedy = if has_number { "show the number through an item with an edited picture, such as ZZ9 BLANK WHEN ZERO" } else { "leave the clause out" };
            let why = format!("its USAGE, its own or that of a group around it, is not DISPLAY: {remedy}");
            return Some(of_clause(name, &why, &clause, BlankWhenZero::Clause));
        }
        picture.filter(has_sign).map(|x| self.sign_with_blank(name, &x, &clause))
    }

    /// Whether BLANK WHEN ZERO "would be allowed" in the description of an item of the screen with this picture, which is in the
    /// group with the clause (HRLHLHPDF501): it is numeric without S, or numeric-edited (HRLHLHPDF506), and has no `*` where
    /// NOBWZSTAR rejects the clause for it (HRCDRHCDIR1L). For any other item the clause of the group does nothing.
    pub fn takes_blank_when_zero_of_group(&self, picture: &Picture, clause: &Rc<Tree>) -> bool {
        let is_rejected = picture.text.contains('*') && !self.settings_at(clause).flags.bwz_star;
        is_number(picture) && !has_sign(picture) && !is_rejected
    }

    /// The entries of the Report and Screen Sections, which are no items. `counts_below`: by the rules of Micro Focus the clause of
    /// a group counts for the items in it, see [`Program::takes_blank_when_zero_of_group`].
    fn wrong_entries(&self, entries: &[Rc<Tree>], name_of_entry: &str, counts_below: bool, out: &mut Vec<Wrong>) {
        let level = |e: &Rc<Tree>| e.child_named("levelNumber").and_then(|n| text_of(&n).parse::<u32>().ok()).unwrap_or_default();
        let string = |e: &Rc<Tree>| e.child_named("pictureClause").and_then(|c| first_below(&c, "pictureString"));
        // One which cannot be read is told where the entries are lowered.
        let picture = |e: &Rc<Tree>| string(e).and_then(|s| Picture::parse(&string_of(&s, &self.pictures, &|_| None), &self.pictures).ok());
        let clause = |e: &Rc<Tree>| ["blankWhenZeroClause", "blankWhenZero"].iter().find_map(|c| first_below(e, c));
        for (i, entry) in entries.iter().enumerate() {
            let name = entry.child_named(name_of_entry).map_or_else(|| "FILLER".to_string(), |n| name_of(&n));
            let picture_of_entry = picture(entry);
            if let Some((x, node)) = picture_of_entry.as_ref().filter(|x| has_wrong_sign(x)).zip(string(entry)) {
                out.push(wrong_sign(&name, x, node));
                continue;
            }
            let Some(clause_of_entry) = clause(entry).filter(|c| !self.has_star_told(c)) else { continue };
            let has_items = entries.get(i + 1).is_some_and(|e| level(e) > level(entry));
            if has_items {
                if !counts_below {
                    out.push(of_group(&name, &clause_of_entry));
                } else if !self.settings.rules.source_is_of_micro_focus() {
                    let below = entries[i + 1..].iter().take_while(|e| level(e) > level(entry));
                    let can_have_it = |e: &Rc<Tree>| clause(e).is_none() && picture(e).is_some_and(|x| self.takes_blank_when_zero_of_group(&x, &clause_of_entry));
                    if below.into_iter().any(can_have_it) {
                        let text = format!("not yet: BLANK WHEN ZERO of the screen group {name}, which counts for the items in it: write it at each number in the group (HRLHLHPDF501)");
                        out.push(Wrong { id: ids::DATA_BLANK_WHEN_ZERO, node: clause_of_entry, text, page: Page::InText });
                    }
                }
                // [MF] Else the lowering of the screen hands it down to the items (HRLHLHPDF501), so nothing is wrong with it.
            } else if let Some(x) = picture_of_entry {
                if !is_number(&x) {
                    out.push(of_no_number(&name, &format!("its picture {}", x.text), &clause_of_entry));
                } else if has_sign(&x) {
                    out.push(self.sign_with_blank(&name, &x, &clause_of_entry));
                }
            }
        }
    }
}

/// Tells each clause and each picture once, where it is written: what an item has by a type, or as a copy, has no node of its own.
/// Called after the layout, which gives an item without PICTURE the one of its VALUE.
pub(crate) fn check(p: &mut Program) {
    let mut wrong: Vec<Wrong> = p.items.iter().filter(|i| i.copy_of.is_none()).filter_map(|i| p.wrong_item(i)).collect();
    // [MF] JUSTIFIED is invalid with an external floating-point item: "The following clauses are invalid with external
    // floating-point items: BLANK WHEN ZERO JUSTIFIED VALUE" (HRLHLHPDF40G), and "JUSTIFIED cannot be specified for
    // external or internal floating-point items" (HRLHLHPDF40B).
    if p.settings.rules.run.surroundings == Some(cobaltite_rules::Surroundings::MicroFocus) {
        for item in p.items.iter().filter(|i| i.copy_of.is_none() && i.justified) {
            let Some(picture) = item.picture.as_ref().filter(|x| x.category == Category::ExternalFloat) else { continue };
            let name = name_of_item(item);
            let node = item.node.child_named("justifiedClause").unwrap_or_else(|| item.node.clone());
            let text = format!("{name} cannot have JUSTIFIED, as its picture {} is an external floating-point item: leave the clause out", picture.text);
            wrong.push(Wrong { id: ids::DATA_JUSTIFIED, node, text, page: Page::InText });
        }
    }
    if let Some(data) = part(&p.node, "dataDivision") {
        let counts_below = p.settings.rules.run.screens == Some(Screens::MicroFocus);
        p.wrong_entries(&all_below(&data, "reportGroupDescriptionEntry"), "dataName", false, &mut wrong);
        p.wrong_entries(&all_below(&data, "screenDescriptionEntry"), "screenName", counts_below, &mut wrong);
    }
    for Wrong { id, node, text, page } in wrong {
        let (text, has_page) = match page {
            Page::InText => (text, true),
            Page::Of(which) => match p.settings.rules.page_of_blank_when_zero(which) {
                Some(page) => (format!("{text} ({page})"), true),
                None => (text, false),
            },
        };
        // What is missing in a gap can be a clause or a level.
        let certainty = if has_page && p.gaps.is_empty() { Certainty::Sure } else { Certainty::Unsure };
        // That no clause can be given beside a type is said by this too. The other one can become uncertain (`Program::doubt`).
        if id == ids::DATA_BLANK_WHEN_ZERO && certainty == Certainty::Sure {
            p.issues.retain(|i| !is_at(i, ids::TYPES_REFUSED, &node));
        }
        p.issue(certainty, id, &node, text);
    }
}
