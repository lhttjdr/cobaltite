//! The spaces of 知识: which text stands where, and what it is called (`pages.toml`).

use super::sources::{self, Issue, LEDGER};
use crate::{Result, bad};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

const WITHOUT: &str = "已完成的和其他的";
/// What the ends of names in the ledger mean: `B306-results.md`.
const ENDS: [(&str, &str); 6] = [
    ("results", "结果"),
    ("review", "审查"),
    ("reply", "答复"),
    ("docs", "文档"),
    ("notes", "备注"),
    ("draft", "草稿"),
];

#[derive(Debug, Default, Deserialize)]
pub struct Tree {
    space: Vec<Space>,
    #[serde(default)]
    label: HashMap<String, String>,
    /// Issue -> its 大目标, from `epics.toml`.
    #[serde(skip)]
    epics: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct Space {
    id: String,
    label: String,
    node: Vec<Node>,
}

#[derive(Debug, Deserialize)]
struct Node {
    label: String,
    paths: Vec<String>,
    by: Option<By>,
    #[serde(default)]
    newest: bool,
    #[serde(default)]
    closed: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum By {
    Epic,
    Tree,
}

#[derive(Deserialize)]
struct Epics {
    epic: Vec<Epic>,
    issues: HashMap<String, String>,
}

#[derive(Deserialize)]
struct Epic {
    id: String,
    label: String,
}

/// A text as the tree knows it.
#[derive(Clone, Debug)]
pub struct Known {
    pub path: String,
    /// The path of the English one of a doc.
    pub together: String,
    pub lang: Option<String>,
    pub title: String,
    pub at: Option<i64>,
}

impl Tree {
    pub fn parse(pages: &str, epics: &str) -> Result<Tree> {
        let mut tree: Tree = toml::from_str(pages).map_err(|e| bad(format!("pages.toml: {e}")))?;
        for node in tree.space.iter_mut().flat_map(|s| &mut s.node) {
            for path in &mut node.paths {
                if let Some(below) = path.strip_prefix("ledger:") {
                    *path = format!("{LEDGER}{below}");
                }
            }
        }
        let epics: Epics = toml::from_str(epics).map_err(|e| bad(format!("epics.toml: {e}")))?;
        let labels: HashMap<_, _> = epics.epic.into_iter().map(|e| (e.id, e.label)).collect();
        let named = epics.issues.into_iter();
        tree.epics = named
            .filter_map(|(issue, epic)| Some((issue, labels.get(&epic)?.clone())))
            .collect();
        Ok(tree)
    }

    /// Is it a past record, which a search gives last?
    pub fn is_closed(&self, together: &str) -> bool {
        self.nodes()
            .find(|n| n.has(together).is_some())
            .is_some_and(|n| n.closed)
    }

    fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.space.iter().flat_map(|s| &s.node)
    }

    /// What a text is called: in Chinese where a name is known.
    pub fn label(
        &self,
        path: &str,
        together: &str,
        title: &str,
        issues: &HashMap<String, Issue>,
    ) -> String {
        if let Some(label) = self.label.get(together) {
            return label.clone();
        }
        let name = path.rsplit('/').next().unwrap_or(path);
        let name = name.strip_suffix(".md").unwrap_or(name);
        let mut words = name.split('-').filter(|w| !w.is_empty());
        let id = words.next().unwrap_or_default();
        if !path.starts_with(LEDGER) || !sources::is_issue(id) {
            return title.to_owned();
        }
        let end: String = words
            .map(|w| {
                format!(
                    " {}",
                    ENDS.iter().find(|(e, _)| *e == w).map_or(w, |(_, l)| l)
                )
            })
            .collect();
        match (id.strip_prefix('B'), issues.get(id)) {
            (Some(number), _) => format!("交付 {number}{end}"),
            (None, Some(issue)) => format!("{id} {}{end}", issue.title),
            (None, None) => title.to_owned(),
        }
    }

    /// The spaces with their nodes. A node has a label and children, a page has a path. Each doc is there once.
    pub fn spaces(&self, texts: &[Known], issues: &HashMap<String, Issue>) -> Value {
        let mut left: BTreeMap<&str, &Known> = BTreeMap::new();
        for text in texts {
            // In Chinese where it is there, else in English.
            let is_chinese = |t: &Known| t.lang.as_deref() == Some("zh");
            if text.lang.as_deref() != Some("ja") {
                let had = left.entry(&text.together).or_insert(text);
                if is_chinese(text) && !is_chinese(had) {
                    *had = text;
                }
            }
        }
        let page = |t: &Known| json!({ "label": self.label(&t.path, &t.together, &t.title, issues), "path": t.path });
        let mut spaces = Vec::new();
        for space in &self.space {
            let mut nodes = Vec::new();
            for node in &space.node {
                let mut mine: Vec<_> = left
                    .iter()
                    .filter_map(|(path, text)| {
                        Some((
                            (node.has(path)?, !path.ends_with("README.md"), *path),
                            *text,
                        ))
                    })
                    .collect();
                mine.sort_by_key(|(order, _)| *order);
                left.retain(|path, _| !mine.iter().any(|((.., p), _)| p == path));
                if node.newest {
                    mine.reverse();
                }
                let mine: Vec<_> = mine
                    .into_iter()
                    .map(|((.., path), text)| (path, text))
                    .collect();
                let children = match node.by {
                    Some(By::Epic) => self.by_epic(&mine, &page),
                    Some(By::Tree) => {
                        self.folders(&mine, node.paths[0].trim_end_matches("/**"), &page)
                    }
                    None => mine.iter().map(|(_, t)| page(t)).collect(),
                };
                if node.label.is_empty() {
                    nodes.extend(children);
                } else if !children.is_empty() {
                    nodes.push(json!({ "label": node.label, "children": children }));
                }
            }
            spaces.push(json!({ "id": space.id, "label": space.label, "children": nodes }));
        }
        json!(spaces)
    }

    fn by_epic(&self, mine: &[(&str, &Known)], page: &impl Fn(&Known) -> Value) -> Vec<Value> {
        let mut groups = BTreeMap::<(bool, &str), Vec<Value>>::new();
        for (path, text) in mine.iter().rev() {
            let name = path.rsplit('/').next().unwrap_or(path);
            let epic = self
                .epics
                .get(name.get(..5).unwrap_or(name))
                .map_or(WITHOUT, String::as_str);
            groups
                .entry((epic == WITHOUT, epic))
                .or_default()
                .push(page(text));
        }
        let groups = groups.into_iter();
        groups
            .map(|((_, label), children)| json!({ "label": label, "children": children }))
            .collect()
    }

    /// The pages of a folder, then the folders in it.
    fn folders(
        &self,
        mine: &[(&str, &Known)],
        top: &str,
        page: &impl Fn(&Known) -> Value,
    ) -> Vec<Value> {
        let (mut here, mut below) = (Vec::new(), Vec::<(&str, Vec<(&str, &Known)>)>::new());
        for (path, text) in mine {
            match path[top.len() + 1..].split_once('/') {
                None => here.push(page(text)),
                Some((folder, _)) => match below.iter_mut().find(|(name, _)| *name == folder) {
                    Some((_, inside)) => inside.push((path, text)),
                    None => below.push((folder, vec![(path, text)])),
                },
            }
        }
        for (folder, inside) in below {
            let path = format!("{top}/{folder}");
            let label = self.label.get(&path).map_or(folder, String::as_str);
            here.push(json!({ "label": label, "children": self.folders(&inside, &path, page) }));
        }
        here
    }
}

/// The labels on the way to a page.
pub fn place(spaces: &Value, path: &str) -> Vec<String> {
    let list = |v| Value::as_array(v).map(Vec::as_slice).unwrap_or_default();
    for node in list(spaces) {
        let label = node["label"].as_str().unwrap_or_default().to_owned();
        let children = &node["children"];
        if list(children).iter().any(|c| c["path"] == path) {
            return vec![label];
        }
        let inside = place(children, path);
        if !inside.is_empty() {
            return std::iter::once(label).chain(inside).collect();
        }
    }
    Vec::new()
}

impl Node {
    /// The number of its first pattern which has the path.
    fn has(&self, path: &str) -> Option<usize> {
        self.paths.iter().position(|p| fits(p, path))
    }
}

/// `*` is anything but `/`, `[0-9]` one of these, `/**` at the end everything below.
fn fits(pattern: &str, path: &str) -> bool {
    if let Some(folder) = pattern.strip_suffix("**") {
        return path.starts_with(folder);
    }
    let (Some(p), rest) = (pattern.chars().next(), path.chars().next()) else {
        return path.is_empty();
    };
    if p == '*' {
        return fits(&pattern[1..], path)
            || rest.is_some_and(|c| c != '/' && fits(pattern, &path[c.len_utf8()..]));
    }
    let Some(c) = rest else { return false };
    if p == '['
        && let Some((set, after)) = pattern[1..].split_once(']')
    {
        let signs: Vec<char> = set.chars().collect();
        let within = match signs[..] {
            [from, '-', to] => (from..=to).contains(&c),
            _ => signs.contains(&c),
        };
        return within && fits(after, &path[c.len_utf8()..]);
    }
    p == c && fits(&pattern[p.len_utf8()..], &path[c.len_utf8()..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns() {
        for (pattern, path, fit) in [
            ("docs/*.md", "docs/a.md", true),
            ("docs/*.md", "docs/a/b.md", false),
            ("docs/**", "docs/a/b.md", true),
            ("docs/**", "docsa.md", false),
            ("it/B[0-9][0-9].md", "it/B12.md", true),
            ("it/B[0-9][0-9].md", "it/Bx2.md", false),
            ("it/B[0-9][0-9].md", "it/B123.md", false),
            ("a*b*c", "a--b-c", true),
            ("a", "ab", false),
            ("设*", "设计.md", true),
        ] {
            assert_eq!(fits(pattern, path), fit, "{pattern} {path}");
        }
    }

    /// The files beside this program are those which hold when `main` has none.
    #[test]
    fn the_files_of_this_folder_can_be_read() {
        let tree = Tree::parse(
            include_str!("../../../pages.toml"),
            include_str!("../../../epics.toml"),
        )
        .unwrap();
        assert!(tree.space.len() == 4 && tree.epics.len() > 100);
        assert!(tree.is_closed(".claude/ledger/ec2.md") && !tree.is_closed("docs/a.md"));
    }
}
