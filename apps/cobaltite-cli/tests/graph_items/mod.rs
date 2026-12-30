//! `--- items` of a case: what the graph of `analyze` has to have for its program, parted by spaces.
//!
//! - `program:M/S1`, `paragraph:M/A1/P1`: the node with this id (docs/ai/graph-export/README.md);
//! - `data:S/G.A=4`, or `A=4` for an item of the program M at any level: with this length, the bytes of one occurrence;
//! - `data:M/P=?`: the item is there, and the graph has no length and says that it does not know it (`unknown`): that of a pointer without a
//!   platform (design/mf-p64.md), of any item of a version whose storage rules are not known, of an array of .NET (OCCURS ANY, OCCURS 2 3:
//!   HRLHLHPDF40F maps it to a native array and gives no length), or of a group with OCCURS UNBOUNDED where its description is refused;
//! - `data:M/L=unbounded`: a group with OCCURS UNBOUNDED: the graph has no length and says that there is no greatest one (`unbounded`);
//! - `data:M/N`: only that it is there, where the manual leaves the length to the implementor.
//!
//! The lengths are worked out from the pictures, usages and pages of the case. One which the graph does not have is a finding, also where the
//! description is refused: the mark of the case becomes `no` or `wrong`, and the length stays.

use std::collections::BTreeMap;

/// The nodes of a graph by id.
pub type Nodes = BTreeMap<String, Node>;

/// What a node tells of the length of its item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    length: Option<i64>,
    /// `unknown` has `layout` or `storage-rules`.
    is_unknown: bool,
    is_unbounded: bool,
}

/// The id or name of a node, and what the case tells of its length.
pub type Item = (String, Length);

/// What the case tells of the length of an item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    /// Nothing: only that the node is there.
    Any,
    Is(i64),
    /// That the graph does not tell it, and says so.
    Untold,
    /// That there is no greatest one, and the graph says so.
    Unbounded,
}

pub fn items(text: &str) -> Vec<Item> {
    let item = |i: &str| match i.split_once('=') {
        None => (i.to_string(), Length::Any),
        Some((name, "?")) => (name.to_string(), Length::Untold),
        Some((name, "unbounded")) => (name.to_string(), Length::Unbounded),
        Some((name, length)) => (name.to_string(), Length::Is(length.parse().unwrap_or_else(|_| panic!("{i}: no length")))),
    };
    text.split_whitespace().map(item).collect()
}

/// Those of a file `graph.ndjson`.
pub fn nodes(lines: &str) -> Nodes {
    let nodes = lines.lines().map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()).filter(|n| n["type"] == "node");
    let node = |p: &serde_json::Value| Node {
        length: p["length"].as_i64(),
        is_unknown: p["unknown"].as_array().is_some_and(|all| all.iter().any(|u| u == "layout" || u == "storage-rules")),
        is_unbounded: p["unbounded"] == true,
    };
    nodes.map(|n| (n["id"].as_str().unwrap().to_string(), node(&n["properties"]))).collect()
}

/// What the graph says of an item of the case: a node id, or the name of an item of the program M at any level.
fn node(graph: &Nodes, name: &str) -> Option<Node> {
    if name.contains(':') {
        return graph.get(name).copied();
    }
    let of_m = |id: &String| id.strip_prefix("data:M/").is_some_and(|path| path.rsplit('.').next() == Some(name));
    graph.iter().find(|(id, _)| of_m(id)).map(|(_, node)| *node)
}

/// The mark which the graph deserves, and what is not as in the case.
pub fn mark(nodes: &Nodes, items: &[Item]) -> (&'static str, String) {
    let is_wrong = |name: &String, wanted: &Length| match (node(nodes, name), wanted) {
        (None, _) => true,
        (Some(_), Length::Any) => false,
        (Some(n), Length::Untold) => n.length.is_some() || !n.is_unknown,
        (Some(n), Length::Unbounded) => n.length.is_some() || !n.is_unbounded,
        (Some(n), Length::Is(l)) => n.length != Some(*l),
    };
    let wrong: Vec<&Item> = items.iter().filter(|(name, wanted)| is_wrong(name, wanted)).collect();
    let mark = match wrong.first() {
        None => "yes",
        Some((name, _)) if node(nodes, name).is_some_and(|n| n.length.is_some()) => "wrong",
        _ => "no",
    };
    (mark, wrong.iter().map(|(name, wanted)| format!("{name}: {} for {wanted:?}", node(nodes, name).map_or("no node".to_string(), |n| format!("{n:?}")))).collect::<Vec<_>>().join(", "))
}

#[test]
fn the_graph_is_compared_with_items() {
    let node = |id: &str, length: &str| format!("{{\"type\":\"node\",\"id\":\"{id}\",\"properties\":{{{length}}}}}\n");
    let all = nodes(&[node("program:M", ""), node("data:M/G.A", "\"length\":4"), node("data:M/P", "\"unknown\":[\"layout\"]"), node("data:M/V", "\"unknown\":[\"storage-rules\"]"), node("data:M/U", "\"unbounded\":true"), node("data:M/Q", "\"unknown\":[\"register\"]"), node("data:S/N", "\"length\":2"), "{\"type\":\"edge\"}\n".into()].concat());
    let mark = |text: &str| mark(&all, &items(text));
    assert_eq!(mark("program:M A=4 data:M/P=? data:M/V=? data:M/U=unbounded data:S/N=2"), ("yes", String::new()));
    assert_eq!(mark("A=5 Z"), ("wrong", "A: Node { length: Some(4), is_unknown: false, is_unbounded: false } for Is(5), Z: no node for Any".to_string()));
    assert_eq!(mark("A=?").0, "wrong", "it tells a length which it cannot know");
    assert_eq!(mark("data:M/P=8").0, "no", "it does not tell a length");
    assert_eq!((mark("Q=?").0, mark("U=?").0), ("no", "no"), "it does not say that it does not know the length");
    assert_eq!((mark("P=unbounded").0, mark("A=unbounded").0), ("no", "wrong"), "it does not say that there is no greatest one");
    // An item of another program is not one of M.
    assert_eq!(mark("N").0, "no");
}
