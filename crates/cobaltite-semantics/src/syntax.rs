//! Helpers for reading the syntax tree.

use std::rc::Rc;

use cobaltite_core::data::{Tag, TokenRef};
use cobaltite_core::trees::Tree;

pub(crate) fn counts(t: &TokenRef) -> bool {
    // The part of a literal which is on a line of its own may be blank.
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED])
        && (t.has_tag(Tag::STRING) || !t.text().trim().is_empty())
}

/// The program text of a node, with comments and runs of whitespace as
/// single spaces. Words and literals continued on a next line are put together.
pub fn text_of(node: &Tree) -> String {
    join(&node.tokens_after_preprocessing())
}

fn join(tokens: &[TokenRef]) -> String {
    let mut s = String::new();
    let mut space = false;
    let mut continued = false;
    // The part of a literal before this, and where in the text the literal starts.
    let mut part: Option<(&TokenRef, usize)> = None;
    for t in tokens {
        if !counts(t) {
            // The `"-` at the end of a line: the literal ends just before it.
            if !continued && t.has_tag(Tag::SKIPPED) && matches!(t.text(), "\"-" | "'-") {
                part = None;
            }
            space = true;
            continued |= t.has_tag(Tag::SKIPPED);
            continue;
        }
        if t.has_tag(Tag::STRING) {
            match part.filter(|_| continued) {
                Some((before, start)) => {
                    if is_open(&s[start..]) {
                        s.extend(std::iter::repeat_n(' ', spaces_after(before)));
                    }
                    part = Some((t, start));
                }
                None => part = Some((t, s.len() + usize::from(space && !continued && !s.is_empty()))),
            }
        } else {
            part = None;
        }
        if space && !continued && !s.is_empty() {
            s.push(' ');
        }
        space = false;
        continued = false;
        s.push_str(t.text());
    }
    s
}

/// Whether the end of a literal is missing. Quotes in it are doubled.
fn is_open(literal: &str) -> bool {
    let quote = literal.chars().next().filter(|c| matches!(c, '"' | '\''));
    quote.is_some_and(|q| literal.chars().filter(|c| *c == q).count() % 2 == 1)
}

/// A literal which goes on on the next line has "all spaces at the end of the
/// continued line (through column 72)", also if the file has the line without
/// these. In the format VARIABLE cobc 3.2 goes up to column 250.
/// With ALPHA-LIT-CONT"CR" of Micro Focus it ends at the end of the line instead, with
/// nothing put after it (GUID-134D0D5E of Visual COBOL 11.0).
fn spaces_after(part: &TokenRef) -> usize {
    let last = match () {
        _ if part.has_tag(Tag::LINE_END_LITERALS) => return 0,
        _ if part.has_tag(Tag::FIXED) => 72,
        _ if part.has_tag(Tag::VARIABLE) => 250,
        _ => return 0,
    };
    usize::try_from(last + 1 - part.end().offset_by(1).column()).unwrap_or(0)
}

/// The literals which go on on the next line in fixed format with ALPHA-LIT-CONT"CR", where
/// that line has text after the right margin: the page (GUID-134D0D5E) does not tell whether
/// the end of the line then takes it into the literal, as the margin no longer ends it.
pub(crate) fn line_end_literals_past_margin(tokens: &[TokenRef]) -> Vec<TokenRef> {
    let mut out = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        let is_part = t.has_tag(Tag::STRING) && t.has_tag(Tag::LINE_END_LITERALS) && t.has_tag(Tag::FIXED) && counts(t) && is_open(t.text());
        if !is_part {
            continue;
        }
        let rest = tokens[i + 1..].iter().take_while(|n| !n.has_tag(Tag::END_OF_LINE) && !counts(n));
        if rest.into_iter().any(|n| n.has_tag(Tag::IDENTIFICATION_AREA) && !n.text().trim().is_empty()) {
            out.push(t.clone());
        }
    }
    out
}

/// Whether a node has its own data and procedures, such as a program.
pub(crate) fn is_unit(node: &Tree) -> bool {
    const UNITS: [&str; 7] = [
        "sourceUnit",
        "factoryDefinition",
        "classObjectDefinition",
        "instanceDefinition",
        "methodDefinition",
        "iteratorDefinition",
        "propertyDefinition",
    ];
    UNITS.iter().any(|u| node.is_node_named(u))
}

/// The number which an octal literal of HP COBOL stands for, in decimal digits: `%377` is
/// "255". `None` if cobc 3.2 does not take it: it has up to 22 octal digits.
pub fn octal_literal(text: &str) -> Option<String> {
    let digits = text.trim().strip_prefix('%')?;
    let is_octal = !digits.is_empty() && digits.len() <= 22 && digits.bytes().all(|b| (b'0'..=b'7').contains(&b));
    is_octal.then(|| u128::from_str_radix(digits, 8).ok()).flatten().map(|n| n.to_string())
}

/// The names in the qualifier of a qualified data name, innermost first: those after OF or IN as
/// they come, those before `::` (format 5 of Micro Focus, HRLHLHCLANU045F001 of 9.0), which come
/// outermost first, the other way round.
pub fn qualifier_names(qualifier: &Tree) -> Vec<Rc<Tree>> {
    let mut names = qualifier.children_named("dataName");
    if qualifier.child_tokens().iter().any(|t| t.text() == ":") {
        names.reverse();
    }
    names
}

/// [MF] Qualification format 5 with subscripts, as `DN3(1)::DN4(2)` or `T1::DN3(3)::DN4(2)`
/// (Qualification, MINrWe_o30Xc_kMAiR6GUg of the English pages of Visual COBOL 10.0;
/// rdKjEpNx2UUJISRjn3bDAA of 12.0), which the parser reads as the access of members of managed COBOL
/// (`managedExpression`), as only what the names stand for tells the two apart: the names, highest
/// first, each with its subscripts, `subscript` nodes for the first name and `argument` nodes for
/// the others. `None` if the expression has anything else, as an empty list of arguments or one with
/// BY, or a name which is no word.
pub fn high_low_names(node: &Tree) -> Option<Vec<(Rc<Tree>, Vec<Rc<Tree>>)>> {
    let own = |n: &Tree| n.children().into_iter().filter(|c| !c.is_token()).collect::<Vec<_>>();
    if !node.is_node_named("managedExpression") {
        return None;
    }
    let parts = own(node);
    let (first, members) = parts.split_first()?;
    if members.is_empty() || !first.is_node_named("identifier_format2") || !members.iter().all(|m| m.is_node_named("memberAccess")) {
        return None;
    }
    let [qualified] = own(first).try_into().ok()?;
    if !qualified.is_node_named("qualifiedDataName") || qualified.has_child("qualifier") {
        return None;
    }
    let mut out = vec![(qualified.child_named("dataName")?, qualified.children_named("subscript"))];
    out.extend(members_with_subscripts(members, false)?);
    Some(out)
}

/// [MF] The names after `SELF::`, `TYPE C::` or `C::`, as those of [`high_low_names`] without the first. They are data only if
/// the last one is resolved to an item, a condition or a constant. After SELF a name can be a literal, as in `self::"gpa"` (GUID-C5989ABA of
/// Enterprise Developer 11.0). `None` if there is anything else, as a subscript in square brackets.
pub fn member_names(node: &Tree) -> Option<Vec<(Rc<Tree>, Vec<Rc<Tree>>)>> {
    if !node.is_node_named("managedExpression") {
        return None;
    }
    let parts: Vec<Rc<Tree>> = node.children().into_iter().filter(|c| !c.is_token()).collect();
    let (first, members) = parts.split_first()?;
    let is_base = ["type", "identifier_format2", "identifier_format6"].iter().any(|n| first.is_node_named(n));
    if members.is_empty() || !is_base || !members.iter().all(|m| m.is_node_named("memberAccess")) {
        return None;
    }
    members_with_subscripts(members, first.is_node_named("identifier_format6"))
}

/// The names of `memberAccess` nodes, each with its subscripts.
fn members_with_subscripts(members: &[Rc<Tree>], takes_literals: bool) -> Option<Vec<(Rc<Tree>, Vec<Rc<Tree>>)>> {
    let own = |n: &Tree| n.children().into_iter().filter(|c| !c.is_token()).collect::<Vec<_>>();
    let mut out = Vec::new();
    for (i, m) in members.iter().enumerate() {
        // A reference modification after the last one (see [`high_low_modifier`]).
        let mut parts = own(m);
        if i == members.len() - 1 && parts.len() > 1 && parts[parts.len() - 1].is_node_named("referenceModifier") {
            parts.pop();
        }
        let (member, arguments) = match parts.as_slice() {
            [n] => (n.clone(), Vec::new()),
            [n, list] if list.is_node_named("managedArguments") => {
                let arguments: Vec<Rc<Tree>> = own(list)
                    .iter()
                    .map(|a| match own(a).as_slice() {
                        [arg] if a.is_node_named("managedArgument") && !has_own_text(a) && arg.is_node_named("argument") && !has_own_text(arg) && own(arg).len() == 1 => Some(arg.clone()),
                        _ => None,
                    })
                    .collect::<Option<_>>()?;
                if arguments.is_empty() {
                    return None;
                }
                (n.clone(), arguments)
            }
            _ => return None,
        };
        if !member.is_node_named("memberName") || !takes_literals && !is_word(&text_of(&member)) {
            return None;
        }
        out.push((member, arguments));
    }
    Some(out)
}

/// The reference modification after the last name of [`high_low_names`], as
/// `ptr1::array1(2)(2:1)` (Pointer Dereferencing, la9sNSuv1cVrJ577_SFSKA of Visual COBOL 10.0).
pub fn high_low_modifier(node: &Tree) -> Option<Rc<Tree>> {
    let last = node.children().into_iter().rfind(|c| c.is_node_named("memberAccess"))?;
    last.child_named("referenceModifier")
}

/// The text of a name.
pub(crate) fn name_of(node: &Tree) -> String {
    text_of(node).to_uppercase()
}

/// Whether the text can be a name, and not a literal.
pub(crate) fn is_word(text: &str) -> bool {
    text.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '#' | '$' | '@')) && text.chars().any(|c| c.is_alphabetic())
}

pub(crate) fn has_text(node: &Tree) -> bool {
    node.tokens().iter().any(is_text)
}

fn is_text(t: &TokenRef) -> bool {
    counts(t) && !matches!(t.text().trim(), "," | ";" | ".")
}

/// Whether there is text in the node itself, outside of its child nodes.
pub(crate) fn has_own_text(node: &Tree) -> bool {
    node.child_tokens().iter().any(is_text)
}

/// The topmost nodes with the given name below `node`.
pub(crate) fn all_below(node: &Rc<Tree>, name: &str) -> Vec<Rc<Tree>> {
    let mut out = Vec::new();
    for c in node.children() {
        if c.is_node_named(name) {
            out.push(c.clone());
        } else {
            out.extend(all_below(&c, name));
        }
    }
    out
}

pub(crate) fn first_below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    node.children().iter().find_map(|c| if c.is_node_named(name) { Some(c.clone()) } else { first_below(c, name) })
}

/// Whether a method, property or iterator has the name, which METHOD-ID can give as a literal (HRLHLHPDFX06).
pub fn is_member_called(p: &crate::Program, name: &str) -> bool {
    let of_literal = || {
        let heading = first_below(&p.node, "methodIdParagraph")?;
        let literal = heading.child_named("alphanumericLiteral")?;
        Some(name_of(&literal).trim_matches(['"', '\'']).to_string())
    };
    let own = Some(p.name.trim()).filter(|n| !n.is_empty()).map(String::from).or_else(of_literal);
    own.is_some_and(|own| own.eq_ignore_ascii_case(name))
}

/// Whether a word is in the node's text.
pub(crate) fn says(node: &Tree, word: &str) -> bool {
    text_of(node).split_whitespace().any(|w| w.trim_end_matches('.').eq_ignore_ascii_case(word))
}

/// Whether the text of a COPY statement is in the program: it was copied, or it copies a resource
/// into the object file and no text into the program (format 2 of COPY of ACUCOBOL-GT, p. 2-15 of
/// its Reference Manual of 8.1.3).
pub fn is_copied(copy: &Tree) -> bool {
    copy.is_applied() || copy.has_child("copyResource")
}

/// Text which the grammar skipped without giving it a node.
pub(crate) fn is_skipped_text(t: &Tree) -> bool {
    t.token().is_some_and(|t| t.has_tag(Tag::WATER) && is_text(t))
}

/// A piece of text which the grammar does not know.
pub struct NotUnderstood {
    /// The node which has it, as far as it was understood.
    pub within: Rc<Tree>,
    pub tokens: Vec<TokenRef>,
}

impl NotUnderstood {
    /// Its text, for what is shown: `***` in a CONNECT of EXEC SQL, as it may be a password (`cobaltite_core::password`).
    pub fn text(&self) -> String {
        if self.within.is_node_named("connectStatement") || self.within.ancestor("connectStatement").is_some() {
            return "***".into();
        }
        join(&self.tokens)
    }

    /// What a message adds to it: "; " and more, or nothing.
    pub fn advice(&self) -> String {
        cobaltite_core::placeholders::unfilled(&self.tokens).map_or_else(String::new, |p| format!("; {}", cobaltite_core::placeholders::advice(&p)))
    }

    pub fn word_count(&self) -> usize {
        self.tokens.iter().filter(|t| is_text(t)).count()
    }
}

/// The places where the grammar only skipped the text: `unknown` nodes, and
/// what was passed over in other nodes. In document order.
pub fn not_understood(tree: &Rc<Tree>) -> Vec<NotUnderstood> {
    let mut out = Vec::new();
    collect_not_understood(tree, &mut out);
    out
}

fn collect_not_understood(node: &Rc<Tree>, out: &mut Vec<NotUnderstood>) {
    let mut run: Vec<TokenRef> = Vec::new();
    let finish = |run: &mut Vec<TokenRef>, out: &mut Vec<NotUnderstood>| {
        let tokens = std::mem::take(run);
        if let (Some(first), Some(last)) = (tokens.iter().position(is_text), tokens.iter().rposition(is_text)) {
            out.push(NotUnderstood { within: node.clone(), tokens: tokens[first..=last].to_vec() });
        }
    };
    for c in node.children() {
        if c.is_node_named("unknown") {
            run.extend(c.tokens());
            finish(&mut run, out);
        } else if let Some(t) = c.token() {
            if t.has_tag(Tag::WATER) {
                run.push(t.clone());
            } else {
                finish(&mut run, out);
            }
        } else {
            finish(&mut run, out);
            collect_not_understood(&c, out);
        }
    }
    finish(&mut run, out);
}

/// The number of words and symbols in a node, without comments, spaces and
/// punctuation.
pub fn word_count(node: &Tree) -> usize {
    node.tokens().iter().filter(|t| is_text(t)).count()
}

/// [MF] The `dtAtPositioning` right after the operand of DISPLAY or ACCEPT in `parent`, which is
/// Pointer Dereferencing if it has a pointer (see [`at_pointer`]).
pub fn screen_at(operand: &Rc<Tree>, parent: &Tree) -> Option<Rc<Tree>> {
    let mut after = parent.children().into_iter().filter(|c| !c.is_token()).skip_while(|c| !Rc::ptr_eq(c, operand)).skip(1);
    after.next().filter(|n| n.is_node_named("dtAtPositioning"))
}

/// The name after AT, if it is a name alone, which may be a pointer.
pub fn at_pointer(at: &Tree) -> Option<Rc<Tree>> {
    let own = |n: &Tree| n.children().into_iter().filter(|c| !c.is_token()).collect::<Vec<_>>();
    let [identifier] = own(at).try_into().ok()?;
    let [format2] = own(&identifier).try_into().ok()?;
    let [qualified] = own(&format2).try_into().ok()?;
    let [name] = own(&qualified).try_into().ok()?;
    let plain = identifier.is_node_named("identifier") && format2.is_node_named("identifier_format2") && qualified.is_node_named("qualifiedDataName");
    plain.then_some(name).filter(|n| n.is_node_named("dataName"))
}
