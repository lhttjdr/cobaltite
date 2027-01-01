//! Helpers for reading the syntax tree.

use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use cobaltite_core::data::{Tag, Token, TokenRef};
use cobaltite_core::trees::{is_left, Tree};
use cobaltite_rules::unspecified::{registry, Decision};

pub(crate) fn counts(t: &TokenRef) -> bool {
    // The part of a literal which is on a line of its own may be blank.
    t.has_tag(Tag::PROGRAM_TEXT_AREA)
        && !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED])
        && (t.has_tag(Tag::STRING) || !t.text().trim().is_empty())
}

/// The program text of a node, with comments and runs of whitespace as
/// single spaces. Words and literals continued on a next line are put together.
pub fn text_of(node: &Tree) -> String {
    join(&node.tokens_after_preprocessing(), &mut |_, _| {})
}

/// [`text_of`] a node, and where in it the text of each of `parts` is, nodes in it; `None` for one without text.
pub fn text_with_places(node: &Tree, parts: &[Rc<Tree>]) -> (String, Vec<Option<Range<usize>>>) {
    let mut places: HashMap<*const Token, Range<usize>> = HashMap::new();
    let text = join(&node.tokens_after_preprocessing(), &mut |t, place| {
        places.insert(Rc::as_ptr(t), place);
    });
    let place_of = |part: &Rc<Tree>| {
        let tokens = part.tokens_after_preprocessing();
        let mut all = tokens.iter().filter_map(|t| places.get(&Rc::as_ptr(t)));
        let first = all.next()?;
        Some(first.start..all.next_back().unwrap_or(first).end)
    };
    let places = parts.iter().map(place_of).collect();
    (text, places)
}

/// [MF] The word of a node as it is written, where IDENTIFIERLEN has cut it (GUID-E0DE015B); `None` where it has not.
pub fn whole_word_of(node: &Tree) -> Option<String> {
    let tokens = node.tokens_after_preprocessing();
    let is_cut = tokens.iter().any(|t| t.has_tag(Tag::CUT_OFF));
    is_cut.then(|| tokens.iter().filter(|t| counts(t) || t.has_tag(Tag::CUT_OFF)).map(|t| t.text()).collect())
}

/// The text of `tokens`, a part of the statement `statement` of EXEC SQL, with `***` for each password in it. Whether something is one is
/// known by the whole statement: `'U'; 'p'` alone is not known to be of OPENROWSET.
pub fn without_passwords(statement: &Tree, tokens: &[TokenRef]) -> String {
    let mut in_whole: HashMap<*const Token, Range<usize>> = HashMap::new();
    let whole = join(&statement.tokens_after_preprocessing(), &mut |t, place| {
        in_whole.insert(Rc::as_ptr(t), place);
    });
    let mut own: Vec<(Option<Range<usize>>, Range<usize>)> = Vec::new();
    let text = join(tokens, &mut |t, place| own.push((in_whole.get(&Rc::as_ptr(t)).cloned(), place)));
    let mut places: Vec<Range<usize>> = Vec::new();
    let of_whole = cobaltite_core::password::places(&whole);
    for hidden in &of_whole {
        let part = |(w, o): &(Option<Range<usize>>, Range<usize>)| {
            let w = w.as_ref()?;
            let (start, end) = (hidden.start.max(w.start), hidden.end.min(w.end));
            (start < end).then(|| o.start + start - w.start..o.start + end - w.start)
        };
        let mut parts = own.iter().filter_map(part);
        if let Some(first) = parts.next() {
            places.push(first.start..parts.last().map_or(first.end, |l| l.end));
        }
    }
    // What COPY or REPLACE changed is not in the whole statement: it is read alone, and if that has a password, each literal can be it.
    if own.iter().any(|(w, _)| w.is_none()) {
        places.extend(cobaltite_core::password::places_with(&text, !of_whole.is_empty()));
        places.sort_by_key(|p| (p.start, p.end));
        places.dedup_by(|p, before| p.start < before.end && { before.end = before.end.max(p.end); true });
    }
    cobaltite_core::password::with_places_hidden(&text, &places)
}

/// `placed` gets each token which is in the text, with its place there.
fn join(tokens: &[TokenRef], placed: &mut dyn FnMut(&TokenRef, Range<usize>)) -> String {
    let mut s = String::new();
    let mut space = false;
    let mut continued = false;
    // The part of a literal before this, and where in the text the literal starts.
    let mut part: Option<(&TokenRef, usize)> = None;
    for t in tokens {
        if t.has_tag(Tag::CUT_OFF) {
            // The end of a word: what follows is no part of it, also where the rest of the word is on a line of its own.
            (space, continued) = (false, false);
            continue;
        }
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
        let start = s.len();
        s.push_str(t.text());
        placed(t, start..s.len());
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
    const UNITS: [&str; 9] = [
        "sourceUnit",
        "factoryDefinition",
        "classObjectDefinition",
        "instanceDefinition",
        "methodDefinition",
        "iteratorDefinition",
        "propertyDefinition",
        "operatorDefinition",
        crate::class_body::INITIALIZATION,
    ];
    UNITS.iter().any(|u| node.is_node_named(u))
}

/// [MF managed COBOL] The symbol or word after OPERATOR-ID, in capitals and without EXTENSION: `+`, `<>`, `IMPLICIT`
/// (HRLHLHPDFX11). `None` for a unit which is no operator.
pub fn operator_symbol(unit: &Rc<Tree>) -> Option<String> {
    let paragraph = Some(unit).filter(|u| u.is_node_named("operatorDefinition")).and_then(|u| first_below(u, "operatorIdParagraph"))?;
    let words = paragraph.children().iter().map(|c| c.token().map(|t| t.text().trim().to_uppercase())).collect::<Vec<_>>();
    let after = words.into_iter().skip_while(|w| w.as_deref() != Some("OPERATOR-ID")).skip(1).filter(|w| w.as_deref() != Some(""));
    let symbol = after.skip_while(|w| w.as_deref() == Some("."));
    Some(symbol.map_while(|w| w.filter(|w| !matches!(w.as_str(), "(" | "." | "EXTENSION" | "RETURNING" | "YIELDING" | "IS"))).collect())
}

/// The number which an octal literal of HP COBOL stands for, in decimal digits: `%377` is
/// "255". `None` if cobc 3.2 does not take it: it has up to 22 octal digits.
pub fn octal_literal(text: &str) -> Option<String> {
    let digits = text.trim().strip_prefix('%')?;
    let is_octal = !digits.is_empty() && digits.len() <= 22 && digits.bytes().all(|b| (b'0'..=b'7').contains(&b));
    is_octal.then(|| u128::from_str_radix(digits, 8).ok()).flatten().map(|n| n.to_string())
}

/// [MF] Why the literal `o"52"` is refused: no page of native COBOL has it (UDT064, which no level accepts).
pub fn octal_literal_refused(text: &str, rules: &cobaltite_rules::Rules) -> String {
    let place = format!("not supported: the octal literal {text}; H\"nn\" is the same number in hexadecimal");
    refused_at(registry().decide("UDT064", &rules.unspecified), &place)
}

/// The refusal at a point of the registry which no level accepts.
fn refused_at(decision: Decision, place: &str) -> String {
    match decision.noted() {
        Err(refusal) => refusal.with(place),
        Ok(value) => unreachable!("a point without a value, which the registry accepts: {value}"),
    }
}

/// [MF] What an alphanumeric literal without a character is: "Nonnumeric literal has length of zero. One SPACE assumed" (message
/// 1010, emsynt of Server Express 4.0 SP2, COBCH1010 of Visual COBOL 12.0); "the literal is converted to a single character space"
/// (COBCH1178, son1742953227627). A control literal is an alphanumeric literal as well.
pub const EMPTY_LITERAL: &str = " ";

/// [MF] Why a control literal, given as `C"a\tb"`, is refused by a point of the registry, if it is: one with an escape sequence with
/// CHARSET"EBCDIC" (UDT062). No level accepts it.
pub fn control_literal_refused(text: &str, rules: &cobaltite_rules::Rules) -> Option<String> {
    let is_ebcdic = rules.storage.ebcdic == Some(true);
    (is_ebcdic && text.contains('\\')).then(|| refused_at(registry().decide("UDT062", &rules.unspecified), &format!("not supported: the control literal {text} with CHARSET\"EBCDIC\"")))
}

/// What a hexadecimal literal of characters with an odd number of digits, as `X"0"`, is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OddDigits {
    /// No literal.
    Refused,
    /// [MF] "The number of hexadecimal digits may be odd" (HRLHLHCLANU014F001 of Enterprise Developer 2.1, lrclan of Object
    /// COBOL 4.1 on): one zero is taken before them (message 1080, emsynt of Server Express 4.0 SP2). So `X"0"` is `X"00"`.
    ZeroBefore,
    /// [ACU] "The low-order 4 bits of the last character are treated as zeros" (iCfMDn2pcNIdSX2dqfx_6w of ACUCOBOL-GT
    /// 9.2.5; BKRFRFSTRCRF2.1.2.2 of Enterprise Developer 10.0).
    ZeroAfter,
}

impl OddDigits {
    pub fn of(settings: &cobaltite_rules::options::Settings) -> OddDigits {
        match settings.rules.odd_hexadecimal_digits {
            _ if settings.acu => OddDigits::ZeroAfter,
            Some(true) => OddDigits::ZeroBefore,
            _ => OddDigits::Refused,
        }
    }
}

/// The bytes which the digits of a hexadecimal literal of characters stand for, if they are right.
pub fn hexadecimal_bytes(digits: &str, odd: OddDigits) -> Option<Vec<u8>> {
    let mut digits: Vec<u8> = digits.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect::<Option<_>>()?;
    if digits.is_empty() {
        return None;
    }
    if digits.len() % 2 != 0 {
        match odd {
            OddDigits::Refused => return None,
            OddDigits::ZeroBefore => digits.insert(0, 0),
            OddDigits::ZeroAfter => digits.push(0),
        }
    }
    Some(digits.chunks(2).map(|d| d[0] << 4 | d[1]).collect())
}

/// [MF] The characters of a control literal, given as it is after its C: `"a\tb"` with the quotes. The backslash and the
/// character after it are one character, "and must be one of the following combinations", which "are case sensitive"
/// (8kfo6_Dgq24rHRNIhKKfRg of Visual COBOL 12.0). One without a character is [`EMPTY_LITERAL`]. `Err` says why it is none.
pub fn control_literal(quoted: &str) -> Result<String, String> {
    let page = "8kfo6_Dgq24rHRNIhKKfRg";
    let quote = quoted.chars().next().filter(|c| matches!(c, '"' | '\''));
    let Some((quote, inner)) = quote.and_then(|q| Some((q, quoted[1..].strip_suffix(q)?))) else {
        return Err(format!("it does not end with its quotation mark ({page})"));
    };
    let mut out = String::new();
    let mut rest = inner.chars();
    while let Some(c) = rest.next() {
        if c == quote {
            // Two of them are one, as in every literal.
            if rest.next() != Some(quote) {
                return Err(format!("it does not end with its quotation mark ({page})"));
            }
            out.push(quote);
            continue;
        }
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match rest.next() {
            Some(c @ ('\'' | '"' | '\\')) => c,
            Some('0') => '\0',
            Some('a') => '\u{07}',
            Some('b') => '\u{08}',
            Some('f') => '\u{0C}',
            Some('n') => '\n',
            Some('r') => '\r',
            Some('t') => '\t',
            Some('v') => '\u{0B}',
            Some(c) => return Err(format!("\\{c} is no escape sequence: they are \\' \\\" \\\\ \\0 \\a \\b \\f \\n \\r \\t \\v, in lower case ({page})")),
            None => return Err(format!("a backslash at its end is no escape sequence; a backslash is written \\\\ ({page})")),
        });
    }
    if out.is_empty() {
        out.push_str(EMPTY_LITERAL);
    }
    Ok(out)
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

/// The name of an operand itself, without what qualifies it: N of `N OF G` and of `G::N`, where the qualifiers come first, and of
/// `G(1)::N` ([`high_low_names`]), the last one of `SELF::G::N` ([`member_names`]). Of several names in the node that of the first one.
pub fn own_name(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    match node.name() {
        Some("dataName") => return Some(node.clone()),
        Some("qualifier") => return None,
        Some("managedExpression") => {
            if let Some((name, _)) = high_low_names(node).or_else(|| member_names(node)).and_then(|mut names| names.pop()) {
                return Some(name);
            }
        }
        _ => {}
    }
    node.children().iter().find_map(own_name)
}

/// What stands in an operand with a value of its own: its subscripts, the arguments of a function or method, and what is in its reference
/// modification. What is in one of these belongs to an operand there, and not to the one around it (HRLHLHCLANU045F005).
const WITHIN: [&str; 6] = ["subscript", "qualifiedSubscript", "plainSubscript", "argument", "managedArguments", "referenceModifier"];

/// Whether a node is one of [`WITHIN`].
pub(crate) fn is_within_operand(node: &Tree) -> bool {
    WITHIN.iter().any(|n| node.is_node_named(n))
}

/// The first node with one of these names which belongs to the operand itself: not one in a subscript, in an argument of a function or
/// method, or in the reference modification.
pub(crate) fn own_below(node: &Rc<Tree>, names: &[&str]) -> Option<Rc<Tree>> {
    node.children().iter().find_map(|c| {
        if names.iter().any(|n| c.is_node_named(n)) {
            Some(c.clone())
        } else if is_within_operand(c) {
            None
        } else {
            own_below(c, names)
        }
    })
}

/// The reference modification of the operand itself. That of a function stands behind its arguments, beside the node `function` or in
/// `functionWithoutKeyword`.
pub(crate) fn own_part(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    own_below(node, &["referenceModifier"])
}

/// Whether an operand has a reference modification of its own.
pub(crate) fn has_part(node: &Rc<Tree>) -> bool {
    own_part(node).is_some()
}

pub(crate) fn first_below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
    node.children().iter().find_map(|c| if c.is_node_named(name) { Some(c.clone()) } else { first_below(c, name) })
}

/// Whether a node is `ADDRESS OF PROGRAM` with the name of a program (HRLHLHCLANU045F012), and not `ADDRESS OF` an item: the word is one of its
/// own.
pub fn is_program_address(node: &Tree) -> bool {
    node.is_node_named("addressOf") && node.child_tokens().iter().any(|t| t.text().eq_ignore_ascii_case("PROGRAM"))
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

/// The COPY and REPLACE statements in a node which were left in the text ([`is_left`]), in their order, but not those of a
/// unit in it, which are its own.
pub(crate) fn left_below(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    fn walk(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
        for c in node.children() {
            if is_left(&c) {
                out.push(c.clone());
            } else if !is_unit(&c) {
                walk(&c, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(node, &mut out);
    out
}

/// The REPLACE statements left in the text of `around` before `unit`, which is in it. REPLACE holds up to the end of the
/// separately compiled program (HRLHLHCOMP03), so also in `unit`. One before or between programs makes a unit without a heading,
/// which has all programs behind it: there it ends with the first of these.
pub(crate) fn replaces_before(around: &Rc<Tree>, unit: &Rc<Tree>) -> Vec<Rc<Tree>> {
    /// Whether the unit was reached. `is_program`: whether the units in it are contained programs.
    fn walk(node: &Rc<Tree>, unit: &Rc<Tree>, is_program: bool, out: &mut Vec<Rc<Tree>>) -> bool {
        node.children().iter().any(|c| {
            if Rc::ptr_eq(c, unit) {
                return true;
            }
            if c.is_node_named("replaceStatement") && is_left(c) {
                out.push(c.clone());
            }
            let is_reached = walk(c, unit, is_program, out);
            if !is_reached && !is_program && is_unit(c) {
                out.clear();
            }
            is_reached
        })
    }
    let mut out = Vec::new();
    let is_program = ["programIdParagraph", "procedureDivision"].into_iter().any(|n| crate::build::part(around, n).is_some());
    walk(around, unit, is_program, &mut out);
    out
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
    /// Its text, for what is shown: `***` in a CONNECT of EXEC SQL, as it may be a password, and for the passwords of another
    /// statement of SQL (`cobaltite_core::password`).
    pub fn text(&self) -> String {
        if self.within.is_node_named("connectStatement") || self.within.ancestor("connectStatement").is_some() {
            return "***".into();
        }
        let is_sql = |n: &Rc<Tree>| n.is_node_named("execSQLStatement");
        match Some(self.within.clone()).filter(is_sql).or_else(|| self.within.ancestor("execSQLStatement")) {
            Some(statement) => without_passwords(&statement, &self.tokens),
            None => join(&self.tokens, &mut |_, _| {}),
        }
    }

    /// What a message adds to it: "; " and more, or nothing.
    pub fn advice(&self) -> String {
        cobaltite_core::placeholders::unfilled(&self.tokens).map_or_else(String::new, |p| format!("; {}", cobaltite_core::placeholders::advice(&p)))
    }

    /// Whether it is told by itself why it is refused, as the issue `check.syntax.text-behind-comment`.
    pub fn is_told_by_itself(&self) -> bool {
        self.within.is_node_named("textBehindComment")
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

/// The parameters of each CALL of EXEC SQL which has them without parentheses, with what follows them: "a comma separated list,
/// optionally enclosed in parentheses" (dbesql.htm of Net Express 5.1) is of OpenESQL alone, and not understood for the others.
pub fn sql_calls_without_parentheses(tree: &Rc<Tree>) -> Vec<NotUnderstood> {
    let mut out = Vec::new();
    collect_calls_without_parentheses(tree, &mut out);
    out
}

fn collect_calls_without_parentheses(node: &Rc<Tree>, out: &mut Vec<NotUnderstood>) {
    if let Some(at) = node.children().iter().position(|c| c.is_node_named("callArgument")).filter(|_| node.is_node_named("callStatement")) {
        let is_open = node.children()[..at].iter().any(|c| c.token().is_some_and(|t| t.text() == "("));
        let tokens: Vec<TokenRef> = node.children()[at..].iter().flat_map(|c| c.token().map_or_else(|| c.tokens(), |t| vec![t.clone()])).collect();
        if let (false, Some(first), Some(last)) = (is_open, tokens.iter().position(is_text), tokens.iter().rposition(is_text)) {
            out.push(NotUnderstood { within: node.clone(), tokens: tokens[first..=last].to_vec() });
        }
        return;
    }
    for c in node.children().iter().filter(|c| c.is_node()) {
        collect_calls_without_parentheses(c, out);
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_core::data::{Data, NodeName};
    use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

    /// OWP-057 (HRLHLHCLANU045F005): the reference modification which is the operand's own, for each form of an operand. A part in a subscript,
    /// in an argument or in the own part itself is not one of the operand.
    #[test]
    fn the_own_part_of_each_form_hrlhlhclanu045f005() {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        // The part of what stands between the first word (or USING) and TO.
        let part = |statement: &str, operand: &str| {
            let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n{statement}.\n");
            let results = parser.parse_string(&source);
            assert!(results.valid, "{:?}\n{source}", results.errors);
            let node = first_below(&results.tree.unwrap(), operand).unwrap_or_else(|| panic!("no {operand} in {statement}"));
            let own = own_part(&node);
            assert_eq!(has_part(&node), own.is_some(), "{statement}");
            own.map(|p| text_of(&p).replace(' ', ""))
        };
        let within = "FUNCTION NUMVAL (P (1:1))";
        for (operand, expected) in [
            ("T (@)", None),
            ("T (I) (1:2)", Some("(1:2)")),
            ("T (@) (1:2)", Some("(1:2)")),
            ("A (I (1):1)", Some("(I(1):1)")),
            ("N OF G (1:2)", Some("(1:2)")),
            ("N OF G (@)", None),
            ("FUNCTION TRIM (A) (1:3)", Some("(1:3)")),
            ("FUNCTION TRIM (A (1:3))", None),
            ("FUNCTION TRIM (A (1:3)) (2:1)", Some("(2:1)")),
            ("UPPER-CASE (\"abc\") (1:2)", Some("(1:2)")),
            ("TRIM (A (1:3))", None),
            ("G::N (1:2)", Some("(1:2)")),
            ("A (1)::B (1:2)", Some("(1:2)")),
            ("GX::X (@)", None),
            ("GX::X (@) (1:2)", Some("(1:2)")),
        ] {
            assert_eq!(part(&format!("MOVE {} TO Z", operand.replace('@', within)), "sending").as_deref(), expected, "{operand}");
        }
        for (operand, expected) in [("ADDRESS OF P (1:2)", Some("(1:2)")), ("LENGTH OF T (@)", None), ("LENGTH OF T (@) (1:2)", Some("(1:2)"))] {
            assert_eq!(part(&format!("CALL \"S\" USING {}", operand.replace('@', within)), "arg").as_deref(), expected, "{operand}");
        }
    }

    /// Each node with an operand of its own ends the search, but a name which is asked for is found before that. What is asked for can be
    /// a function too: that of the operand itself, not one in its part.
    #[test]
    fn what_is_within_an_operand_is_not_its_own() {
        let node = |name: &str, children: &[Rc<Tree>]| {
            let out = Tree::new(Data::Start(NodeName::new("", name)));
            children.iter().for_each(|c| out.add_child(c.clone()));
            out
        };
        for name in WITHIN {
            let inner = node("identifier", &[node(name, &[node("function", &[]), node("referenceModifier", &[])])]);
            assert!(own_below(&inner, &["function"]).is_none(), "{name}");
            assert_eq!(has_part(&inner), name == "referenceModifier", "{name}");
        }
        let whole = node("identifier", &[node("function", &[node("argument", &[node("referenceModifier", &[])])]), node("referenceModifier", &[])]);
        assert!(own_below(&whole, &["function"]).is_some() && has_part(&whole));
    }
}
