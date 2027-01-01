//! The paths of one place, found by what people write of them.

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Files which are never shown or named, wherever they lie: keys, passwords, and the list of the private words.
pub fn is_secret(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    let ends = [".env", ".pem", ".key", ".p12", ".pfx", ".jks", ".keystore"];
    let begins = ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519", ".env."];
    ends.iter().any(|e| name.ends_with(e))
        || begins.iter().any(|b| name.starts_with(b))
        || matches!(
            name.as_str(),
            ".env"
                | ".netrc"
                | ".npmrc"
                | ".pgpass"
                | ".git-credentials"
                | "credentials"
                | "credentials.json"
                | "settings.local.json"
                | "private-words.txt"
                | "pool.token"
        )
}

/// `*` is anything.
fn fits(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let mut parts: Vec<_> = parts.collect();
    let Some(last) = parts.pop() else {
        return rest.is_empty();
    };
    for part in parts {
        let Some(at) = rest.find(part) else {
            return false;
        };
        rest = &rest[at + part.len()..];
    }
    rest.ends_with(last)
}

#[derive(Debug, Default)]
pub struct Tree {
    /// Name of a file -> its paths.
    by: BTreeMap<String, BTreeSet<String>>,
    /// Path -> the id of its content; only of a commit.
    contents: HashMap<String, String>,
}

impl Tree {
    pub fn of(paths: impl Iterator<Item = String>) -> Tree {
        let mut tree = Tree::default();
        for path in paths.filter(|p| !p.is_empty() && !is_secret(p)) {
            let name = path.rsplit('/').next().unwrap_or(&path).to_owned();
            tree.by.entry(name).or_default().insert(path);
        }
        tree
    }

    /// Of a commit: each path with the id of its content.
    pub fn of_commit(files: impl Iterator<Item = (String, String)>) -> Tree {
        let contents: HashMap<String, String> = files.collect();
        Tree {
            contents: contents.clone(),
            ..Tree::of(contents.into_keys())
        }
    }

    /// Do both have this file with another content?
    pub fn differs(&self, other: &Tree, path: &str) -> bool {
        let ids = (self.contents.get(path), other.contents.get(path));
        matches!(ids, (Some(a), Some(b)) if a != b)
    }

    pub fn has(&self, path: &str) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        self.by.get(name).is_some_and(|all| all.contains(path))
    }

    /// Every path of the list, in byte order.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.by
            .values()
            .flat_map(|all| all.iter().map(String::as_str))
    }

    /// The files which a word can mean: the path itself, else those which end with it, else those which have its folders in
    /// this order. `…`, `...` and `*` stand for anything; `ir/undefined.rs` is found in `crates/cobaltite-ir/src`.
    pub fn fit(&self, word: &str) -> Vec<&str> {
        if self.has(word) {
            let name = word.rsplit('/').next().unwrap_or(word);
            return self.by[name]
                .get(word)
                .map(String::as_str)
                .into_iter()
                .collect();
        }
        let word = word.replace("...", "*").replace('…', "*");
        let (folders, name) = word.rsplit_once('/').unwrap_or(("", &word));
        let folders: Vec<_> = folders.split('/').filter(|f| !f.is_empty()).collect();
        let named: Vec<&String> = match name.split_once('*') {
            None => self.by.get(name).into_iter().flatten().collect(),
            // Enough has to be there to mean something.
            Some((begin, _)) if begin.chars().count() < 3 => Vec::new(),
            Some((begin, _)) => {
                let from = self.by.range(begin.to_owned()..);
                let some = from.take_while(|(n, _)| n.starts_with(begin));
                some.filter(|(n, _)| fits(name, n))
                    .flat_map(|(_, all)| all)
                    .collect()
            }
        };
        let end = format!("/{}/", folders.join("/"));
        let folder = |path: &str| {
            path.rsplit_once('/')
                .map_or("/".into(), |(f, _)| format!("/{f}/"))
        };
        let ending = |path: &&&String| folders.is_empty() || folder(path).ends_with(&end);
        let mut found: Vec<&str> = named.iter().filter(ending).map(|p| p.as_str()).collect();
        if found.is_empty() {
            let in_order = |path: &&&String| {
                let mut parts = path.rsplit_once('/').map_or("", |(f, _)| f).split('/');
                folders.iter().all(|f| {
                    f.contains('*')
                        || parts
                            .any(|p| p == *f || p.strip_suffix(f).is_some_and(|b| b.ends_with('-')))
                })
            };
            found = named.iter().filter(in_order).map(|p| p.as_str()).collect();
        }
        found.sort_unstable();
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_finds_its_files() {
        let paths = [
            "a/x-ir/src/m.rs",
            "a/x-ir/tests/m.rs",
            "b/ir/m.rs",
            "tasks/T1-a.md",
            "tasks/T1-b[1].md",
            "config/.env",
        ];
        let tree = Tree::of(paths.iter().map(|p| (*p).to_owned()));
        for (word, found) in [
            ("m.rs", &paths[..3]),
            ("ir/m.rs", &["b/ir/m.rs"]),
            ("x-ir/m.rs", &["a/x-ir/src/m.rs", "a/x-ir/tests/m.rs"]),
            ("src/ir/m.rs", &[]),
            ("tasks/T1-*.md", &["tasks/T1-a.md", "tasks/T1-b[1].md"]),
            ("T1-b[1]….md", &["tasks/T1-b[1].md"]),
            ("a/**/m.rs", &["a/x-ir/src/m.rs", "a/x-ir/tests/m.rs"]),
            ("a/.../m.rs", &["a/x-ir/src/m.rs", "a/x-ir/tests/m.rs"]),
            ("…md", &[]),
            (".env", &[]),
            ("", &[]),
        ] {
            assert_eq!(tree.fit(word), found, "{word}");
        }
    }

    #[test]
    fn secrets_have_names() {
        for path in [
            ".env",
            "deploy/prod.env",
            "a/.env.local",
            "a/b.PEM",
            "id_rsa",
            "x/id_ed25519.pub",
            "tools/pm/private-words.txt",
            "credentials",
        ] {
            assert!(is_secret(path), "{path}");
        }
        for path in [
            "core/src/secrets.rs",
            "a/environment.rs",
            "keys.md",
            "a.env.md",
        ] {
            assert!(!is_secret(path), "{path}");
        }
    }
}
