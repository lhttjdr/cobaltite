//! [MF] Names with `#` after their first character. "You can use the "#" character at the start of a COBOL data name"
//! (MAiFIN4xY6iPJGWv~M5oZA of Visual COBOL 12.0); a word is made of letters, digits, the hyphen and the underscore
//! (HRLHLHCLANU005), and `#` is not in the character set (HRLHLHCLANU002). The grammar reads `a#c` as the two names `a` and
//! `#c`, and what follows from that would be told, so it is told here instead (docs/evidence/micro-focus.md#mf-hash-in-names).

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;

use crate::syntax::counts;
use crate::{data_entry, ids, Certainty, Model};

/// Text which the pages call a comment, though its tokens have no tag of one: comment entries (HRLHLHPDFX01) and the text of NOTE.
pub(crate) fn is_comment_text(node: &Tree) -> bool {
    ["commentEntry", "commentEntryAfterProgramName", "noteText", "paragraphNote"].into_iter().any(|name| node.is_node_named(name))
}

/// What has names or texts of its own: embedded languages, statements for the text itself, comment text, and
/// pictures, whose currency symbol can be `#`.
fn is_other(node: &Tree) -> bool {
    let is_named = |name: &str| node.is_node_named(name);
    node.is_applied()
        || node.name().is_some_and(|n| n.starts_with("exec"))
        || is_comment_text(node)
        || ["copyStatement", "replaceStatement", "replacementInstruction", "preprocessingDirective", "compilerDirective", "pictureString"].into_iter().any(is_named)
}

/// The words and symbols of the program, in the order of the source. One of an embedded language is `None`.
fn leaves(node: &Rc<Tree>, out: &mut Vec<Option<Rc<Tree>>>) {
    if let Some(t) = node.token() {
        if counts(t) {
            out.push((!t.has_tag(Tag::STRING)).then(|| node.clone()));
        }
        return;
    }
    if is_other(node) {
        return out.push(None);
    }
    for c in node.children() {
        leaves(&c, out);
    }
}

/// Whether `b` comes right after `a`, without a space.
fn touch(a: &TokenRef, b: &TokenRef) -> bool {
    a.end().resource() == b.start().resource() && a.end().position_in_file + 1 == b.start().position_in_file
}

fn is_part(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '#'))
}

/// Whether this is written as a number of ACUCOBOL-GT, such as `B#101`, `O#17`, `X#1F` and `H#1F`, which ACU allows
/// (GUID-E09B1605). Whether its digits are right is told where it is lowered.
fn is_acu_number(text: &str) -> bool {
    text.split_once('#').is_some_and(|(radix, _)| ["B", "O", "X", "H"].iter().any(|r| radix.eq_ignore_ascii_case(r)))
}

/// Tells each such name once in a program, at its first place, and takes away what only follows from reading it as two names.
pub(crate) fn check(model: &mut Model, tree: &Rc<Tree>) {
    let mut all = Vec::new();
    leaves(tree, &mut all);
    let part = |i: usize| all.get(i)?.as_ref().filter(|l| is_part(l.text()));
    let joined = |i: usize| part(i).zip(part(i + 1)).is_some_and(|(a, b)| a.token().zip(b.token()).is_some_and(|(a, b)| touch(a, b)));
    let mut start = 0;
    while start < all.len() {
        let mut end = start;
        while joined(end) {
            end += 1;
        }
        let word = &all[start..=end];
        start = end + 1;
        let text: String = word.iter().flatten().map(|l| l.text()).collect();
        // Those which are only at the start are for the names themselves.
        if !text.trim_start_matches('#').contains('#') {
            continue;
        }
        let Some(first) = word[0].as_ref() else { continue };
        let owner = std::iter::successors(Some(first.clone()), |n| n.parent()).find_map(|n| model.programs.iter().position(|p| Rc::ptr_eq(&p.node, &n)));
        let Some(p) = owner.map(|o| &mut model.programs[o]).filter(|p| p.settings.number_sign_is_only_first()) else { continue };
        if p.settings.acu && is_acu_number(&text) {
            continue;
        }
        let signs: Vec<&TokenRef> = word.iter().flatten().filter_map(|l| l.token()).filter(|t| t.text().contains('#')).collect();
        let is_of_word = |n: &Rc<Tree>| n.tokens().iter().any(|t| signs.iter().any(|s| s.start().resource() == t.start().resource() && s.start() == t.start()));
        // Skipped text is told at its first word or symbol, which need not be the sign: the entry around it has the sign.
        let is_of_entry = |n: &Rc<Tree>| data_entry(n).is_some_and(|entry| is_of_word(&entry));
        p.issues.retain(|i| match i.id {
            ids::NAMES_UNDEFINED | ids::LAYOUT_LENGTH => !is_of_word(&i.node),
            ids::SYNTAX_NOT_UNDERSTOOD => !is_of_entry(&i.node),
            _ => true,
        });
        let text = format!("{} is no name: a # can only be before a data name, as in #NAME, and is no character of a word (HRLHLHCLANU002, HRLHLHCLANU005)", text.to_uppercase());
        if !p.issues.iter().any(|i| i.id == ids::NAMES_NUMBER_SIGN && i.text == text) {
            p.issue(Certainty::Sure, ids::NAMES_NUMBER_SIGN, first, text);
        }
    }
}
