//! The reader of the syntax diagrams in `tests/diagrams/<book>/*.ebnf` (the format is in
//! `tests/diagrams/README.md`): what is after `---` as a tree. Used by `diagrams.rs`, which checks
//! the grammar with them, and by `every_form.rs` of cobaltite-rules, which lists their forms.

/// The dialects whose icon a box of a diagram can have.
pub const ICONS: &[&str] = &["ANS85", "OSVS", "VSC2", "COB370", "OS390", "ENT", "XOPEN", "ISO2002", "MF", "NET", "JVM"];

#[derive(Debug, Clone)]
pub enum Element {
    /// A word or a character of the language.
    Word(String),
    /// What the programmer writes: `identifier-1`.
    Name(String),
    Sequence(Vec<Element>),
    /// `{ a | b }`, or `[ a | b ]` with `optional`.
    Choice(Vec<Element>, bool),
    /// `{| a | b |}`: one or more, each once, in any order.
    Some(Vec<Element>),
    /// `x ...`; `x <MF: ...>` with the icons of a box around the ellipsis, which only a second
    /// time goes through.
    Repeat(Box<Element>, Vec<String>),
    /// A box with the icons at its edge. With `omit` (`<omit ANS85: [ x ]>`) it is drawn
    /// around the brackets of an optional part: leaving the part out is what the icons have,
    /// and writing it is of the standard of 1974 (HRLHLHNOTN).
    Boxed(Vec<String>, bool, Box<Element>),
}

/// The diagram after `---` of a spec; `name` is the file, for the messages.
pub fn diagram(body: &str, name: &str) -> Element {
    let body: String = body.lines().map(|l| l.split_once("(*").map_or(l, |(a, _)| a)).collect::<Vec<_>>().join("\n");
    let tokens = lex(&body, name);
    let mut at = 0;
    let diagram = alternatives(&tokens, &mut at, name);
    assert_eq!(at, tokens.len(), "{name}: left over: {:?}", &tokens[at..]);
    diagram
}

pub fn lex(text: &str, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            chars.next();
            let mut s = String::from("\"");
            for c in chars.by_ref() {
                if c == '"' {
                    break;
                }
                s.push(c);
            }
            out.push(s);
        } else if c == '{' || c == '|' {
            chars.next();
            let pair = chars.peek().copied();
            match (c, pair) {
                ('{', Some('|')) => {
                    chars.next();
                    out.push("{|".into());
                }
                ('|', Some('}')) => {
                    chars.next();
                    out.push("|}".into());
                }
                _ => out.push(c.into()),
            }
        } else if "}[]()<>".contains(c) {
            chars.next();
            out.push(c.into());
        } else if c == '.' && text.contains("...") && chars.clone().take(3).collect::<String>() == "..." {
            chars.nth(2);
            out.push("...".into());
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() || "{}[]()<>|\"".contains(c) || (c == '.' && chars.clone().take(3).collect::<String>() == "...") {
                    break;
                }
                s.push(c);
                chars.next();
            }
            assert!(!s.is_empty(), "{name}: cannot read at {c:?}");
            out.push(s);
        }
    }
    out
}

pub fn alternatives(t: &[String], at: &mut usize, name: &str) -> Element {
    let mut alts = vec![sequence(t, at, name)];
    while t.get(*at).is_some_and(|s| s == "|") {
        *at += 1;
        alts.push(sequence(t, at, name));
    }
    if alts.len() == 1 {
        alts.pop().unwrap()
    } else {
        Element::Choice(alts, false)
    }
}

fn sequence(t: &[String], at: &mut usize, name: &str) -> Element {
    let mut items = Vec::new();
    while let Some(s) = t.get(*at) {
        let item = match s.as_str() {
            "|" | "|}" | "}" | "]" | ")" | ">" => break,
            "[" | "{" | "{|" | "(" => {
                let close = match s.as_str() {
                    "[" => "]",
                    "{" => "}",
                    "{|" => "|}",
                    _ => ")",
                };
                let open = s.clone();
                *at += 1;
                let inner = alternatives(t, at, name);
                assert_eq!(t.get(*at).map(String::as_str), Some(close), "{name}: {open} not closed");
                *at += 1;
                let alts = match inner {
                    Element::Choice(a, _) => a,
                    e => vec![e],
                };
                match open.as_str() {
                    "[" => Element::Choice(alts, true),
                    "{|" => Element::Some(alts),
                    _ if alts.len() == 1 => alts.into_iter().next().unwrap(),
                    _ => Element::Choice(alts, false),
                }
            }
            "<" => {
                *at += 1;
                let mut icons = Vec::new();
                let omit = t.get(*at).is_some_and(|w| w == "omit");
                if omit {
                    *at += 1;
                }
                while let Some(w) = t.get(*at).filter(|w| !w.ends_with(':')) {
                    icons.push(w.clone());
                    *at += 1;
                }
                let last = t.get(*at).unwrap_or_else(|| panic!("{name}: a box needs `<ICONS: ...>`"));
                icons.push(last.trim_end_matches(':').to_string());
                icons.retain(|i| !i.is_empty());
                for i in &icons {
                    assert!(ICONS.contains(&i.as_str()), "{name}: no icon {i}");
                }
                *at += 1;
                if t.get(*at).is_some_and(|w| w == "...") {
                    // A box around the ellipsis of what is before it.
                    assert_eq!(t.get(*at + 1).map(String::as_str), Some(">"), "{name}: box not closed");
                    *at += 2;
                    let last = items.pop().unwrap_or_else(|| panic!("{name}: a boxed ... after nothing"));
                    items.push(Element::Repeat(Box::new(last), icons));
                    continue;
                }
                let inner = alternatives(t, at, name);
                assert_eq!(t.get(*at).map(String::as_str), Some(">"), "{name}: box not closed");
                *at += 1;
                assert!(!omit || matches!(inner, Element::Choice(_, true)), "{name}: omit is for a box around brackets");
                Element::Boxed(icons, omit, Box::new(inner))
            }
            "..." => {
                let last = items.pop().unwrap_or_else(|| panic!("{name}: ... after nothing"));
                *at += 1;
                items.push(Element::Repeat(Box::new(last), vec![]));
                continue;
            }
            w if w.starts_with('"') => {
                *at += 1;
                Element::Word(w[1..].to_string())
            }
            w if w.chars().any(|c| c.is_ascii_lowercase()) => {
                *at += 1;
                Element::Name(w.to_string())
            }
            w => {
                *at += 1;
                Element::Word(w.to_string())
            }
        };
        items.push(item);
    }
    if items.len() == 1 {
        items.pop().unwrap()
    } else {
        Element::Sequence(items)
    }
}
