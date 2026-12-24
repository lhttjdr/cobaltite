//! The table of contents of the docs (`docs/README.md`, `docs/zh/README.md`, `docs/ja/README.md`,
//! T0125, T0343): every doc is in it, every entry in it exists, the three languages list the same
//! docs, and every doc opens with a Related line.
//!
//! A doc is any `.md` below the folder of a language. A part of a split document (a file in a
//! chapter folder next to its `README.md`, or a page in `syntax-diagrams/` next to
//! `syntax-diagrams.md`) counts as listed when the contents list its index and the part can be
//! reached from the index by links between the files of that folder (a section nested in another
//! part is linked from that part). `docs/todo.md` exists in English only.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

const LANGS: [(&str, &str, &str); 3] = [("docs", "Related: ", ""), ("docs/zh", "相关：", "zh"), ("docs/ja", "関連：", "ja")];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `path` relative to the root of the repository, with `/`, `.` and `..` resolved.
fn normal(path: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    parts.join("/")
}

/// The docs of a language: every `.md` below `dir`, without the folders of the other languages.
fn docs(dir: &str) -> BTreeSet<String> {
    fn below(root: &Path, folder: &Path, top: bool, out: &mut BTreeSet<String>) {
        for entry in fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if !(top && (name == "zh" || name == "ja")) {
                    below(root, &path, false, out);
                }
            } else if name.ends_with(".md") {
                out.insert(normal(path.strip_prefix(root).unwrap()));
            }
        }
    }
    let root = root();
    let mut out = BTreeSet::new();
    below(&root, &root.join(dir), true, &mut out);
    out
}

/// The targets of the relative Markdown links of `file` (a path from the root), without anchors,
/// resolved from its folder. Links to the same page (`#anchor`) and to the web are left out.
fn links(file: &str) -> Vec<String> {
    let text = fs::read_to_string(root().join(file)).unwrap();
    let folder = Path::new(file).parent().unwrap();
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("](") {
        rest = &rest[at + 2..];
        let Some(end) = rest.find(')') else { break };
        let url = rest[..end].trim();
        let url = url.split('#').next().unwrap();
        if !url.is_empty() && !url.contains("://") && !url.starts_with("mailto:") {
            out.push(normal(&folder.join(url)));
        }
    }
    out
}

/// The files of `folder` reached from `index` by links, following only files of that folder.
fn reached(index: &str, folder: &str) -> BTreeSet<String> {
    let inside = |f: &str| f.ends_with(".md") && Path::new(f).parent().map(normal).as_deref() == Some(folder);
    let mut seen = BTreeSet::new();
    let mut todo: Vec<String> = links(index);
    while let Some(f) = todo.pop() {
        if inside(&f) && root().join(&f).exists() && seen.insert(f.clone()) {
            todo.extend(links(&f));
        }
    }
    seen
}

/// The listed docs of each language, relative to the folder of the language.
fn listed(dir: &str) -> (BTreeSet<String>, Vec<String>) {
    let toc = format!("{dir}/README.md");
    let all = docs(dir);
    let mut problems = Vec::new();
    let entries = links(&toc);
    for e in &entries {
        if !root().join(e).exists() {
            problems.push(format!("{toc}: the entry {e} does not exist"));
        }
    }
    let entries: BTreeSet<String> = entries.into_iter().collect();
    let mut covered = BTreeSet::new();
    for doc in &all {
        if *doc == toc || entries.contains(doc) {
            covered.insert(doc.clone());
            continue;
        }
        // A part: listed through the index of its folder, from which it must be reached.
        let folder = Path::new(doc).parent().unwrap();
        let index = [normal(&folder.join("README.md")), format!("{}.md", normal(folder))];
        if let Some(index) = index.iter().find(|i| *i != doc && entries.contains(*i)) {
            if reached(index, &normal(folder)).contains(doc) {
                covered.insert(doc.clone());
            } else {
                problems.push(format!("{doc}: its index {index} is in the contents, but it cannot be reached from there"));
            }
        } else {
            problems.push(format!("{doc}: not in the contents {toc}"));
        }
    }
    let prefix = format!("{dir}/");
    let rel = covered.iter().map(|d| d.strip_prefix(&prefix).unwrap().to_string()).collect();
    (rel, problems)
}

#[test]
fn every_doc_is_in_the_contents_and_every_entry_exists() {
    let mut problems = Vec::new();
    let mut by_lang = BTreeMap::new();
    for (dir, _, lang) in LANGS {
        let (rel, mut p) = listed(dir);
        assert!(rel.len() > 50, "{dir}: only {} docs found", rel.len());
        problems.append(&mut p);
        by_lang.insert(lang, rel);
    }
    // The translations list the same docs; only todo.md is in English alone.
    let mut en = by_lang[""].clone();
    en.remove("todo.md");
    for lang in ["zh", "ja"] {
        for d in en.symmetric_difference(&by_lang[lang]) {
            let side = if en.contains(d) { "missing in" } else { "only in" };
            problems.push(format!("{d}: {side} docs/{lang}"));
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

#[test]
fn every_doc_opens_with_a_related_line() {
    let mut problems = Vec::new();
    for (dir, related, _) in LANGS {
        for doc in docs(dir) {
            // The pages of the dialects in syntax-diagrams/ are generated tables, linked from
            // syntax-diagrams.md, which has the Related line (crates/cobaltite-parser/tests/diagrams.rs).
            if doc.contains("/syntax-diagrams/") {
                continue;
            }
            let text = fs::read_to_string(root().join(&doc)).unwrap();
            if !text.lines().take(15).any(|l| l.starts_with(related) || l.contains(&format!(" {related}")) || l.contains(&format!("。{related}"))) {
                problems.push(format!("{doc}: no Related line ({related:?}) in its first 15 lines"));
            }
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

/// Parts and generated pages count through their index, and are not listed directly (guards
/// against a test that passes because it finds nothing).
#[test]
fn parts_count_through_their_index() {
    let (rel, problems) = listed("docs");
    assert!(problems.is_empty(), "{problems:?}");
    assert!(rel.contains("dialects/compatibility/README.md"));
    assert!(rel.contains("dialects/compatibility/screens.md"), "a part, through its index");
    assert!(rel.contains("dialects/syntax-diagrams/mf.md"), "a generated page, through syntax-diagrams.md");
    let entries: BTreeSet<String> = links("docs/README.md").into_iter().collect();
    assert!(!entries.contains("docs/dialects/compatibility/screens.md"), "parts are not listed directly");
}
