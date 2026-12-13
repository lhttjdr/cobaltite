//! Test support: loading trees dumped by `tools/golden-xpath` and printing
//! results in the same format as the Java golden generator.

#![allow(dead_code)]

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_core::{Data, NodeName, Position, Tag, Token};
use cobaltite_xpath::{Error, Node, Value};

pub fn data_path(name: &str) -> String {
    format!("{}/tests/data/{}", env!("CARGO_MANIFEST_DIR"), name)
}

pub fn read(name: &str) -> String {
    std::fs::read_to_string(data_path(name)).unwrap_or_else(|e| panic!("reading {}: {}", name, e))
}

fn pos(line: i32) -> Position {
    Position::new(None, 0, line, 0)
}

pub fn token(text: &str, line: i32, tags: &[Tag]) -> Rc<Tree> {
    Tree::new(Data::Token(Token::new(text, pos(line), pos(line), tags)))
}

pub fn node(name: &str) -> Rc<Tree> {
    Tree::new(Data::Start(NodeName::new("cobol", name)))
}

pub fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(o) => out.push(o),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// A tree loaded from the lossless `.tree` dump, plus the line number the
/// Java side reported for every element (in preorder).
pub struct Loaded {
    pub tree: Rc<Tree>,
    pub expected_lines: Vec<(Rc<Tree>, i32)>,
}

/// Loads the `.tree` dump: `N line ns name`, `W line`, `T line tags text`,
/// indented by two spaces per level.
pub fn load_tree_dump(text: &str) -> Loaded {
    let mut stack: Vec<Rc<Tree>> = Vec::new();
    let mut root = None;
    let mut expected_lines = Vec::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.is_empty() {
            continue;
        }
        let body = line.trim_start_matches(' ');
        let depth = (line.len() - body.len()) / 2;
        let (kind, rest) = body.split_at(1);
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        let (num, rest) = rest.split_once(' ').unwrap_or((rest, ""));
        let lineno: i32 = num.parse().expect("line number");
        let tree = match kind {
            "N" => {
                let (ns, name) = rest.split_once(' ').expect("ns name");
                let t = Tree::new(Data::Start(NodeName::new(ns, name)));
                expected_lines.push((t.clone(), lineno));
                t
            }
            "W" => {
                let t = Tree::new(Data::InWater);
                expected_lines.push((t.clone(), lineno));
                t
            }
            "T" => {
                let (tags, text) = rest.split_once(' ').unwrap_or((rest, ""));
                let tags: Vec<Tag> = if tags == "-" {
                    vec![]
                } else {
                    tags.split(',').map(|t| Tag::from_name(t).unwrap_or_else(|| panic!("unknown tag {}", t))).collect()
                };
                token(&unescape(text), lineno, &tags)
            }
            k => panic!("unknown dump line kind {}", k),
        };
        stack.truncate(depth);
        match stack.last() {
            Some(parent) => parent.add_child(tree.clone()),
            None => {
                assert!(root.is_none(), "several roots");
                root = Some(tree.clone());
            }
        }
        stack.push(tree);
    }
    Loaded { tree: root.expect("empty dump"), expected_lines }
}

/// Loads `XMLSerializer` output: elements become `Start` nodes (namespace
/// unknown, so ""), `<t>` CDATA becomes tokens without tags, `<!-- -->`
/// becomes comment tokens. Positions are dummies (line 0), and water and
/// tags are lost, as the XML does not carry them.
pub fn load_xml(xml: &str) -> Rc<Tree> {
    let mut stack: Vec<Rc<Tree>> = Vec::new();
    let mut root: Option<Rc<Tree>> = None;
    let mut rest = xml;
    let attach = |stack: &Vec<Rc<Tree>>, root: &mut Option<Rc<Tree>>, t: Rc<Tree>| match stack.last() {
        Some(p) => p.add_child(t),
        None => *root = Some(t),
    };
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        if let Some(r) = rest.strip_prefix("<?") {
            rest = &r[r.find("?>").unwrap() + 2..];
        } else if let Some(r) = rest.strip_prefix("<!--") {
            let end = r.find("-->").unwrap();
            let content = &r[..end];
            let content = content.strip_prefix(' ').unwrap_or(content);
            let content = content.strip_suffix(' ').unwrap_or(content);
            attach(&stack, &mut root, token(content, 0, &[Tag::COMMENT]));
            rest = &r[end + 3..];
        } else if let Some(r) = rest.strip_prefix("<t>") {
            let end = r.find("</t>").unwrap();
            let mut inner = &r[..end];
            let mut text = String::new();
            while let Some(i) = inner.find("<![CDATA[") {
                let after = &inner[i + 9..];
                let close = after.find("]]>").unwrap();
                text.push_str(&after[..close]);
                inner = &after[close + 3..];
            }
            attach(&stack, &mut root, token(&text, 0, &[]));
            rest = &r[end + 4..];
        } else if let Some(r) = rest.strip_prefix("</") {
            let end = r.find('>').unwrap();
            let name = &r[..end];
            if name != "koopa" {
                let t = stack.pop().unwrap();
                assert_eq!(t.name(), Some(name));
            }
            rest = &r[end + 1..];
        } else if let Some(r) = rest.strip_prefix('<') {
            let end = r.find('>').unwrap();
            let tag = &r[..end];
            rest = &r[end + 1..];
            let empty = tag.ends_with('/');
            let name = tag.trim_end_matches('/').split_whitespace().next().unwrap();
            if name == "koopa" {
                continue;
            }
            let t = Tree::new(Data::Start(NodeName::new("", name)));
            attach(&stack, &mut root, t.clone());
            if !empty {
                stack.push(t);
            }
        } else {
            panic!("unexpected XML at: {}", &rest[..rest.len().min(40)]);
        }
    }
    root.expect("empty XML")
}

/// The child-index path of a tree, as printed by the Java tool.
pub fn path(t: &Rc<Tree>) -> String {
    if t.parent().is_none() {
        return "/".into();
    }
    let mut parts = Vec::new();
    let mut cur = t.clone();
    while let Some(p) = cur.parent() {
        parts.push(cur.child_index().to_string());
        cur = p;
    }
    parts.reverse();
    format!("/{}", parts.join("/"))
}

pub fn print_node(n: &Node) -> String {
    match n {
        Node::Attribute(a) => format!("A {} {}={}", path(a.owner()), a.name(), escape(a.value())),
        Node::Tree(t) => match t.data() {
            Data::Token(tok) => format!("T {} {}", path(t), escape(tok.text())),
            Data::Start(n) => format!("E {} {}", path(t), n.name),
            Data::InWater => format!("E {} water", path(t)),
            _ => format!("? {}", path(t)),
        },
    }
}

/// Prints a result in the golden file format.
pub fn print_result(r: &Result<Value, Error>) -> Vec<String> {
    match r {
        Err(e) => vec![format!("error {}", e.java_exception())],
        Ok(Value::NodeSet(nodes)) => {
            let mut out = vec![format!("nodeset {}", nodes.len())];
            out.extend(nodes.iter().map(|n| format!("  {}", print_node(n))));
            out
        }
        Ok(Value::Number(n)) => vec![format!("number {}", n)],
        Ok(Value::String(s)) => vec![format!("string {}", escape(s))],
        Ok(Value::Boolean(b)) => vec![format!("boolean {}", b)],
        Ok(Value::Null) => vec!["null-string".into()],
    }
}

/// Golden file entries: (expression, result lines).
pub fn parse_golden(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(e) = line.strip_prefix("=== ") {
            out.push((e.to_string(), Vec::new()));
        } else if !line.is_empty() {
            // Texts are escaped, so result lines are never empty.
            out.last_mut().expect("result before expression").1.push(line.to_string());
        }
    }
    out
}

/// Normalises result lines for comparison: numbers are compared as numbers,
/// and attributes of one owner are compared as a multiset (Java iterates a
/// token's tags in `HashSet` order, which is not deterministic).
pub fn normalise(lines: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = &lines[i];
        if let Some(n) = l.strip_prefix("number ") {
            let v: f64 = n.parse().unwrap_or_else(|_| panic!("bad number {}", n));
            out.push(if v.is_nan() { "number NaN".into() } else { format!("number {:?}", v + 0.0) });
            i += 1;
        } else if l.starts_with("  A ") {
            let owner = l.split(' ').nth(3).unwrap().to_string();
            let mut group = Vec::new();
            while i < lines.len() && lines[i].starts_with("  A ") && lines[i].split(' ').nth(3) == Some(&owner) {
                group.push(lines[i].clone());
                i += 1;
            }
            group.sort();
            out.extend(group);
        } else {
            out.push(l.clone());
            i += 1;
        }
    }
    out
}

/// ```text
/// unit
///   name            "PROG" (line 1)
///   * comment       (line 2)
///   body
///     stmt          "MOVE" " " "X" (line 3)
///     water         "junk" (line 4, WATER)
///     stmt          "STOP" (line 5)
///     empty
///   "." (line 6)
/// ```
pub fn sample() -> Rc<Tree> {
    let unit = node("unit");
    let name = node("name");
    name.add_child(token("PROG", 1, &[Tag::WORD, Tag::PROGRAM_TEXT_AREA]));
    unit.add_child(name);
    unit.add_child(token("comment", 2, &[Tag::COMMENT]));
    let body = node("body");
    let s1 = node("stmt");
    s1.add_child(token("MOVE", 3, &[Tag::WORD]));
    s1.add_child(token(" ", 3, &[Tag::WHITESPACE]));
    s1.add_child(token("X", 3, &[Tag::WORD]));
    body.add_child(s1);
    let water = Tree::new(Data::InWater);
    water.add_child(token("junk", 4, &[Tag::WATER]));
    body.add_child(water);
    let s2 = node("stmt");
    s2.add_child(token("STOP", 5, &[Tag::WORD]));
    body.add_child(s2);
    body.add_child(node("empty"));
    unit.add_child(body);
    unit.add_child(token(".", 6, &[Tag::SEPARATOR]));
    unit
}
