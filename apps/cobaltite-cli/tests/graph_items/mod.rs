//! `--- items` of a case: what the graph of `analyze` has to have for its program, parted by spaces.
//!
//! - `program:M/S1`, `paragraph:M/A1/P1`: the node with this id (docs/ai/graph-export/README.md);
//! - `data:S/G.A=4`, or `A=4` for an item of the program M at any level: with this length, the bytes of one occurrence;
//! - `data:M/P=?`: the item is there, and the graph tells no length: that of a pointer without a platform (design/mf-p64.md), of a group
//!   with OCCURS UNBOUNDED, which has no greatest one, or of any item of a version whose storage rules are not known;
//! - `data:M/N`: only that it is there, where the manual leaves the length to the implementor, or the entry itself is what is refused.
//!
//! The lengths are worked out from the pictures, usages and pages of the case. One which the graph does not have is a finding: the mark of
//! the case becomes `no` or `wrong`, and the length stays.

use std::collections::BTreeMap;

/// The nodes of a graph: id, and the length of an item.
pub type Nodes = BTreeMap<String, Option<i64>>;
/// The id or name of a node, and what the case tells of its length.
pub type Item = (String, Length);

/// What the case tells of the length of an item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    /// Nothing: only that the node is there.
    Any,
    Is(i64),
    /// That the graph does not tell it.
    Untold,
}

pub fn items(text: &str) -> Vec<Item> {
    let item = |i: &str| match i.split_once('=') {
        None => (i.to_string(), Length::Any),
        Some((name, "?")) => (name.to_string(), Length::Untold),
        Some((name, length)) => (name.to_string(), Length::Is(length.parse().unwrap_or_else(|_| panic!("{i}: no length")))),
    };
    text.split_whitespace().map(item).collect()
}

/// Those of a file `graph.ndjson`.
pub fn nodes(lines: &str) -> Nodes {
    let nodes = lines.lines().map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()).filter(|n| n["type"] == "node");
    nodes.map(|n| (n["id"].as_str().unwrap().to_string(), n["properties"]["length"].as_i64())).collect()
}

/// What the graph says of an item of the case: a node id, or the name of an item of the program M at any level.
fn node(graph: &Nodes, name: &str) -> Option<Option<i64>> {
    if name.contains(':') {
        return graph.get(name).copied();
    }
    let of_m = |id: &String| id.strip_prefix("data:M/").is_some_and(|path| path.rsplit('.').next() == Some(name));
    graph.iter().find(|(id, _)| of_m(id)).map(|(_, length)| *length)
}

/// The mark which the graph deserves, and what is not as in the case.
pub fn mark(nodes: &Nodes, items: &[Item]) -> (&'static str, String) {
    let is_wrong = |name: &String, wanted: &Length| match (node(nodes, name), wanted) {
        (None, _) => true,
        (Some(_), Length::Any) => false,
        (Some(length), Length::Untold) => length.is_some(),
        (Some(length), Length::Is(l)) => length != Some(*l),
    };
    let wrong: Vec<&Item> = items.iter().filter(|(name, wanted)| is_wrong(name, wanted)).collect();
    let mark = match wrong.first() {
        None => "yes",
        Some((name, _)) if node(nodes, name).flatten().is_some() => "wrong",
        _ => "no",
    };
    (mark, wrong.iter().map(|(name, wanted)| format!("{name}: {:?} for {wanted:?}", node(nodes, name))).collect::<Vec<_>>().join(", "))
}

#[test]
fn the_graph_is_compared_with_items() {
    let node = |id: &str, length: &str| format!("{{\"type\":\"node\",\"id\":\"{id}\",\"properties\":{{{length}}}}}\n");
    let all = nodes(&[node("program:M", ""), node("data:M/G.A", "\"length\":4"), node("data:M/P", ""), node("data:S/N", "\"length\":2"), "{\"type\":\"edge\"}\n".into()].concat());
    let mark = |text: &str| mark(&all, &items(text));
    assert_eq!(mark("program:M A=4 data:M/P=? data:S/N=2"), ("yes", String::new()));
    assert_eq!(mark("A=5 Q"), ("wrong", "A: Some(Some(4)) for Is(5), Q: None for Any".to_string()));
    assert_eq!(mark("A=?").0, "wrong", "it tells a length which it cannot know");
    assert_eq!(mark("data:M/P=8").0, "no", "it does not tell a length");
    // An item of another program is not one of M.
    assert_eq!(mark("N").0, "no");
}
