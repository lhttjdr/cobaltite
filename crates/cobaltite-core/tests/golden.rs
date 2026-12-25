//! Compares the token sources and the XML serializer with golden output
//! produced by the Java implementation (see `tools/golden/regen.sh`).

use std::path::PathBuf;
use std::rc::Rc;

use cobaltite_core::data::{Data, NodeName, Position, Replaced, Token, TokenRef};
use cobaltite_core::sources::{self, line_endings, AsReplacing, BashStyleComments, BasicTokens, LineSplitter, Source};
use cobaltite_core::trees::Tree;
use cobaltite_core::xml;

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/golden")
}

fn pos(p: &Position) -> String {
    format!("{}:{}:{}", p.position_in_file, p.linenumber, p.position_in_line)
}

fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{:04X}", unit));
                }
            }
            c => out.push(c),
        }
    }
    out
}

/// Same format as `GoldenTokens.dump` on the Java side.
fn dump(t: &TokenRef) -> String {
    let (open, close) = if t.is_replacement() { ('{', '}') } else { ('[', ']') };
    let mut s = format!("{}{}|{}|{}{}", open, t.start(), t.text(), t.end(), close);
    let mut tags: Vec<&str> = t.tags().iter().map(|t| t.name()).collect();
    tags.sort();
    for tag in tags {
        s.push_str(" @");
        s.push_str(tag);
    }
    s.push_str(" ranges=");
    let ranges: Vec<String> = t.ranges().iter().map(|r| format!("{}-{}", pos(&r.start), pos(&r.end))).collect();
    s.push_str(&ranges.join(";"));
    escape(&s)
}

fn source_for(mode: &str, resource: Rc<str>, text: &str) -> Box<dyn Source> {
    match mode {
        "basic" => BasicTokens::new_source(Some(resource), text),
        "lines" => Box::new(LineSplitter::with_options(Some(resource), text, line_endings::defaults(), true)),
        "lines-nonsticky" => Box::new(LineSplitter::with_options(Some(resource), text, line_endings::defaults(), false)),
        "bash" => sources::bash_style_tokens(Some(resource), text),
        _ => unreachable!(),
    }
}

#[test]
fn tokens_match_java() {
    let dir = golden_dir();
    let mut checked = 0;
    let mut entries: Vec<_> = std::fs::read_dir(dir.join("inputs")).unwrap().map(|e| e.unwrap().path()).collect();
    entries.sort();
    for input in entries {
        let name = input.file_name().unwrap().to_str().unwrap().to_string();
        let stem = name.trim_end_matches(".txt");
        let text = std::fs::read_to_string(&input).unwrap();
        for mode in ["basic", "lines", "lines-nonsticky", "bash"] {
            // Where Java is wrong, `<stem>.<mode>.corrected` has the tokens instead (T0480): in
            // quotes.txt, "abc"- with more text after it on the line is no floating literal
            // continuation indicator, which ends its line (ISO/IEC FCD 1989:2001 6.2.4, p. 25);
            // in fullwidth.txt, WORD-WITH-DASHES- before a space and more text ends at its last
            // letter, as a word does not end with a hyphen (8.3.1.1, p. 68).
            let file = dir.join("expected").join(format!("{}.{}", stem, mode));
            let corrected = file.with_file_name(format!("{}.{}.corrected", stem, mode));
            let expected = std::fs::read_to_string(&corrected).or_else(|_| std::fs::read_to_string(&file)).unwrap();
            let mut source = source_for(mode, Rc::from(name.as_str()), &text);
            let mut actual = String::new();
            // Java adds this character to texts ending in a partial line
            // ending. We do not.
            if expected.contains("\\uFFFF") {
                let mut all = String::new();
                while let Some(d) = source.next() {
                    all.push_str(d.as_token().unwrap().text());
                }
                assert_eq!(all, text, "{} ({})", name, mode);
                checked += 1;
                continue;
            }
            while let Some(d) = source.next() {
                match d {
                    Data::Token(t) => {
                        actual.push_str(&dump(&t));
                        actual.push('\n');
                    }
                    other => panic!("unexpected {}", other),
                }
            }
            assert_eq!(actual, expected, "{} ({})", name, mode);
            checked += 1;
        }
    }
    assert!(checked >= 40, "only {} golden files checked", checked);
}

/// Mirrors `GoldenTokens.xml` on the Java side.
fn xml_tree(resource: &str, text: &str) -> Rc<Tree> {
    let res: Rc<str> = Rc::from(resource);
    let mut source = BashStyleComments::new(BasicTokens::new_source(Some(res.clone()), text));
    let root = Tree::new(Data::Start(NodeName::new("test", "root")));
    while let Some(line) = sources::get_line(&mut source) {
        let node = Tree::new(Data::Start(NodeName::new("test", "line")));
        for d in line {
            node.add_child(Tree::new(d));
        }
        root.add_child(node);
    }
    root.add_child(Tree::new(Data::Start(NodeName::new("test", "empty"))));
    let water = Tree::new(Data::InWater);
    let p = |pif, line, col| Position::new(Some(res.clone()), pif, line, col);
    water.add_child(Tree::new(Data::Token(Token::new("hidden", p(1, 1, 1), p(6, 1, 6), &[]))));
    root.add_child(water);

    let replaced = Replaced::new(p(3, 1, 3), p(9, 1, 9), None);
    let mut copy = AsReplacing::new(BasicTokens::new_source(Some(Rc::from("COPYBOOK.cpy")), "COPIED ]]> TEXT"), replaced.clone());
    let copied = Tree::new(Data::Start(NodeName::new("test", "copied")));
    while let Some(d) = copy.next() {
        copied.add_child(Tree::new(d));
    }
    root.add_child(copied);

    let mixed = Tree::new(Data::Start(NodeName::new("test", "mixed")));
    mixed.add_child(Tree::new(Data::Token(Token::new("A", p(1, 1, 1), p(1, 1, 1), &[]))));
    let cp = Position::new(Some(Rc::from("COPYBOOK.cpy")), 4, 1, 4);
    mixed.add_child(Tree::new(Data::Token(Token::new("B", cp.clone(), cp, &[]).as_replacing(Some(&replaced)))));
    root.add_child(mixed);
    root
}

#[test]
fn xml_matches_java() {
    let dir = golden_dir();
    let text = std::fs::read_to_string(dir.join("inputs/xml.txt")).unwrap();
    let tree = xml_tree("xml.txt", &text);
    let expected = std::fs::read_to_string(dir.join("expected/xml.xml")).unwrap();
    assert_eq!(xml::serialize(Some(&tree), false), expected);
    let expected = std::fs::read_to_string(dir.join("expected/xml.pos.xml")).unwrap();
    assert_eq!(xml::serialize(Some(&tree), true), expected);
}
