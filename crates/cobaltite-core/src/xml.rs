//! XML serialization of syntax trees (`koopa.core.trees.XMLSerializer`).
//!
//! The output is byte-identical to the Java implementation. Java toggles the
//! positioning attributes with the `koopa.xml.include_positioning` system
//! property; here it is an explicit parameter.

use std::fmt::Write as _;
use std::io;
use std::path::Path;

use crate::data::{Data, Position, Replaced};
use crate::trees::Tree;

/// Serializes a tree (or an empty document for `None`) to a string.
pub fn serialize(tree: Option<&Tree>, include_positioning: bool) -> String {
    let mut out = String::new();
    out.push_str("<?xml version='1.0' encoding='UTF-8'?>\n");
    out.push_str("<koopa>\n");
    if let Some(tree) = tree {
        walk(&mut out, tree, "  ", include_positioning);
    }
    out.push_str("</koopa>\n");
    out
}

/// Serializes a tree to a file, encoded as UTF-8.
pub fn serialize_to_file(tree: Option<&Tree>, path: impl AsRef<Path>, include_positioning: bool) -> io::Result<()> {
    std::fs::write(path, serialize(tree, include_positioning))
}

fn walk(out: &mut String, tree: &Tree, dent: &str, include_positioning: bool) {
    match tree.data() {
        Data::Start(start) => {
            out.push_str(dent);
            out.push('<');
            out.push_str(&start.name);
            if include_positioning {
                write_positions(out, tree);
            }
            if tree.child_count() == 0 {
                out.push_str(" />\n");
            } else {
                out.push_str(">\n");
                let child_dent = format!("{}  ", dent);
                for child in tree.children() {
                    walk(out, &child, &child_dent, include_positioning);
                }
                out.push_str(dent);
                out.push_str("</");
                out.push_str(&start.name);
                out.push_str(">\n");
            }
        }
        Data::Token(token) => {
            if token.has_tag(crate::data::Tag::COMMENT) {
                // '--' is not allowed in XML comments.
                let _ = writeln!(out, "{}<!-- {} -->", dent, tree.text().replace("--", "-_"));
            } else {
                let _ = writeln!(out, "{}<t><![CDATA[{}]]></t>", dent, tree.text().replace("]]>", "]]]]><![CDATA[>"));
            }
        }
        // Water and other markers (and their children) are not serialized.
        _ => {}
    }
}

fn write_positions(out: &mut String, tree: &Tree) {
    let mut start: Option<Position> = tree.start_position();
    let mut end: Option<Position> = tree.end_position();
    let start_token = tree.start_token();
    let end_token = tree.end_token();

    // When start and end come from different resources (e.g. after copybook
    // expansion), normalise both to the coordinates of the replaced text.
    let start_resource = start.as_ref().and_then(|p| p.resource_name());
    let end_resource = end.as_ref().and_then(|p| p.resource_name());
    let different_resources = start_resource != end_resource;
    if different_resources && (start_token.is_some() || end_token.is_some()) {
        let end_replaced = end_token.as_ref().and_then(|t| t.replaced()).map(|r| r.end.clone());
        let start_replaced = start_token.as_ref().and_then(|t| t.replaced()).map(|r| r.start.clone());
        if let Some(e) = end_replaced {
            end = Some(e);
        }
        if let Some(s) = start_replaced {
            start = Some(s);
        }
    }

    let file = start
        .as_ref()
        .and_then(|p| p.resource_name())
        .or_else(|| end.as_ref().and_then(|p| p.resource_name()));
    if let Some(file) = file {
        let _ = write!(out, " file=\"{}\"", file);
    }

    let replaced: Option<&Replaced> = start_token
        .as_ref()
        .and_then(|t| t.replaced())
        .or_else(|| end_token.as_ref().and_then(|t| t.replaced()))
        .map(|r| &**r);
    if let Some(replaced) = replaced {
        let rs = &replaced.start;
        if let Some(f) = rs.resource_name() {
            let _ = write!(out, " replaced-file=\"{}\"", f);
        }
        let _ = write!(out, " replaced-from=\"{}\"", rs.position_in_file);
        let _ = write!(out, " replaced-from-line=\"{}\"", rs.linenumber);
        let _ = write!(out, " replaced-from-column=\"{}\"", rs.position_in_line);
        let re = &replaced.end;
        let _ = write!(out, " replaced-to=\"{}\"", re.position_in_file);
        let _ = write!(out, " replaced-to-line=\"{}\"", re.linenumber);
        let _ = write!(out, " replaced-to-column=\"{}\"", re.position_in_line);
    }

    if let Some(s) = &start {
        let _ = write!(out, " from=\"{}\"", s.position_in_file);
        let _ = write!(out, " from-line=\"{}\"", s.linenumber);
        let _ = write!(out, " from-column=\"{}\"", s.position_in_line);
    }
    if let Some(e) = &end {
        let _ = write!(out, " to=\"{}\"", e.position_in_file);
        let _ = write!(out, " to-line=\"{}\"", e.linenumber);
        let _ = write!(out, " to-column=\"{}\"", e.position_in_line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{NodeName, Tag, Token};

    #[test]
    fn escaping() {
        let root = Tree::new(Data::Start(NodeName::new("ns", "root")));
        let p = Position::new(None, 1, 1, 1);
        root.add_child(Tree::new(Data::Token(Token::new("a ]]> b", p.clone(), p.clone(), &[]))));
        root.add_child(Tree::new(Data::Token(Token::new("x---y", p.clone(), p.clone(), &[Tag::COMMENT]))));
        root.add_child(Tree::new(Data::Start(NodeName::new("ns", "empty"))));
        assert_eq!(
            serialize(Some(&root), false),
            "<?xml version='1.0' encoding='UTF-8'?>\n<koopa>\n  <root>\n    <t><![CDATA[a ]]]]><![CDATA[> b]]></t>\n    <!-- x-_-y -->\n    <empty />\n  </root>\n</koopa>\n"
        );
        assert_eq!(serialize(None, true), "<?xml version='1.0' encoding='UTF-8'?>\n<koopa>\n</koopa>\n");
    }
}
