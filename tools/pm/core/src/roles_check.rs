//! The check of `roles.toml` and `.claude/agents/*.md` as a whole (DESIGN.md, 2.7).

use crate::permissions::Roles;
use crate::{Result, bad};
use pm_api::AgentFile;
use std::collections::{BTreeMap, HashMap, HashSet};

/// The agent types of Claude Code which this service knows (2.7).
pub(crate) const BUILTINS: [&str; 1] = ["general-purpose"];

/// The metadata of one agent file, to be kept in the `agent` table.
pub(crate) struct NewAgent {
    pub name: String,
    pub path: String,
    pub description: String,
    pub tools: Option<Vec<String>>,
    pub model: Option<String>,
    pub skills: Vec<String>,
}

/// One entry of `roles.toml`, its line and its effective agent type.
struct Entry<'a> {
    name: &'a str,
    line: usize,
    effective: String,
    builtin: bool,
}

/// Checks the roles and agent files together; Ok: what the good load writes. Err: all differences, sorted.
pub(crate) fn check(
    roles_text: &str,
    roles: &Roles,
    files: &[AgentFile],
    missing_roles: &[String],
) -> Result<Vec<NewAgent>> {
    let mut faults: Vec<String> = Vec::new();
    for role in missing_roles {
        faults.push(format!(
            "roles.toml: the role {role} is missing. It has users or a history: leave it in, and retire them."
        ));
    }
    let lines = role_lines(roles_text);
    let mut entries: Vec<(usize, &str)> = roles
        .role
        .keys()
        .map(|name| (lines.get(name).copied().unwrap_or(1), name.as_str()))
        .collect();
    entries.sort();

    // Effective types of all roles, valid or not: a file belongs to a role when its name is one of them.
    let mut owned: HashSet<String> = HashSet::new();
    // The first role of each valid type (by entry line), for the `runs as` and missing-file lines.
    let mut first: BTreeMap<String, (String, usize)> = BTreeMap::new();
    let mut file_stems: HashSet<String> = files.iter().map(|f| stem_of(&f.path)).collect();
    file_stems.retain(|s| !s.is_empty());

    for (line, name) in entries {
        let role = &roles.role[name];
        let agent = role.agent.as_deref();
        let effective_owned = agent.unwrap_or(name).to_owned();
        owned.insert(effective_owned.clone());
        // A bad `agent` gets that line only.
        if let Some(value) = agent {
            let bad_char = !value
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            if value.trim().is_empty() || bad_char {
                if value.trim().is_empty() {
                    faults.push(format!(
                        "tools/pm/roles.toml line {line}: agent is empty"
                    ));
                } else {
                    faults.push(format!(
                        "tools/pm/roles.toml line {line}: agent {value} has a character other than small letters, digits and dashes"
                    ));
                }
                continue;
            }
        }
        let entry = Entry {
            name,
            line,
            effective: effective_owned.clone(),
            builtin: role.builtin,
        };
        let is_builtin = BUILTINS.contains(&entry.effective.as_str());
        if entry.builtin {
            if !is_builtin {
                faults.push(format!(
                    "tools/pm/roles.toml line {}: {} is not a built-in agent type of Claude Code (only general-purpose)",
                    entry.line, entry.effective
                ));
                // Not counted for duplicate types and expects no file; a file of that type still belongs to it.
                continue;
            }
            // A built-in role is counted for duplicate types and expects no file.
            duplicate(&mut first, &entry, &mut faults);
            continue;
        }
        if is_builtin {
            faults.push(format!(
                "tools/pm/roles.toml line {}: {} is a built-in agent type of Claude Code: write builtin = true",
                entry.line, entry.effective
            ));
            duplicate(&mut first, &entry, &mut faults);
            continue;
        }
        duplicate(&mut first, &entry, &mut faults);
    }

    // A missing file is told once for each non-built-in type which a role without `builtin` expects, as the first such role.
    for (effective, (name, line)) in &first {
        if BUILTINS.contains(&effective.as_str()) {
            continue;
        }
        if !file_stems.contains(effective) {
            faults.push(format!(
                "tools/pm/roles.toml line {line}: {name} runs as {effective}, but .claude/agents/{effective}.md is not there"
            ));
        }
    }

    let missing: HashSet<&str> = missing_roles.iter().map(String::as_str).collect();
    let mut parsed_files: Vec<NewAgent> = Vec::new();
    for file in files {
        let stem = stem_of(&file.path);
        let (file_faults, meta) = parse_file(&file.path, &file.text, &stem);
        if meta.is_none() && file_faults.iter().any(|l| l.ends_with(": no frontmatter")) && file_faults.len() == 1 {
            faults.extend(file_faults);
            continue;
        }
        if BUILTINS.contains(&stem.as_str()) {
            faults.push(format!(
                "{}: shadows the built-in {stem}",
                file.path
            ));
        } else if !owned.contains(&stem) && !missing.contains(stem.as_str()) {
            faults.push(format!(
                "{}: this agent belongs to no role in roles.toml",
                file.path
            ));
        }
        faults.extend(file_faults);
        if let Some(agent) = meta {
            parsed_files.push(agent);
        }
    }

    if faults.is_empty() {
        return Ok(parsed_files);
    }
    faults.sort();
    faults.dedup();
    let message = faults[0].clone();
    let mut refusal = bad(message);
    refusal.details = faults;
    Err(refusal)
}

fn duplicate(first: &mut BTreeMap<String, (String, usize)>, entry: &Entry<'_>, faults: &mut Vec<String>) {
    if let Some((first_name, first_line)) = first.get(&entry.effective) {
        faults.push(format!(
            "tools/pm/roles.toml line {}: {} runs as {}, which {first_name} already runs as at line {first_line}",
            entry.line, entry.name, entry.effective
        ));
    } else {
        first.insert(entry.effective.clone(), (entry.name.to_owned(), entry.line));
    }
}

/// The name of a file without a folder and `.md`.
fn stem_of(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    base.strip_suffix(".md").unwrap_or(base).to_owned()
}

/// The line of each role in `roles.toml`: `<name> = {…` under `[role]`, or the `[role.<name>]` header.
fn role_lines(text: &str) -> HashMap<String, usize> {
    let mut found = HashMap::new();
    let mut in_role = false;
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with('[') {
            if line == "[role]" {
                in_role = true;
            } else if let Some(rest) = line.strip_prefix("[role.").and_then(|r| r.strip_suffix(']')) {
                let name = rest.trim().trim_matches('"').trim_matches('\'');
                found.entry(name.to_owned()).or_insert(index + 1);
                in_role = false;
            } else {
                in_role = false;
            }
            continue;
        }
        if in_role {
            if let Some((key, _)) = line.split_once('=') {
                let key = key.trim().trim_matches('"').trim_matches('\'');
                found.entry(key.to_owned()).or_insert(index + 1);
            }
        } else if let Some(rest) = line.strip_prefix("role.") {
            if let Some((key, _)) = rest.split_once('=') {
                let key = key.trim().trim_matches('"').trim_matches('\'');
                found.entry(key.to_owned()).or_insert(index + 1);
            }
        }
    }
    found
}

/// The value of one key of the frontmatter.
enum Value {
    Scalar(String),
    List(Vec<String>),
}

const SCALAR: [&str; 3] = ["name", "description", "model"];
const LIST: [&str; 2] = ["tools", "skills"];

/// Parses one agent file: its frontmatter faults, the required keys and its metadata. `meta` is None when there is no frontmatter.
fn parse_file(path: &str, text: &str, stem: &str) -> (Vec<String>, Option<NewAgent>) {
    let lines: Vec<&str> = text.lines().collect();
    if lines.first().copied() != Some("---") {
        return (vec![format!("{path}: no frontmatter")], None);
    }
    let Some(close) = lines[1..].iter().position(|l| *l == "---").map(|p| p + 1) else {
        return (vec![format!("{path}: no frontmatter")], None);
    };
    let mut faults: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let (mut name, mut description) = (None::<String>, None::<String>);
    let mut tools: Option<Vec<String>> = None;
    let mut model: Option<String> = None;
    let mut skills: Vec<String> = Vec::new();

    let mut at = 1;
    while at < close {
        let line = lines[at];
        let number = at + 1;
        if line.trim().is_empty() || line.starts_with('#') {
            at += 1;
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            faults.push(format!("{path} line {number}: not key: value"));
            at += 1;
            continue;
        }
        let Some((left, raw)) = line.split_once(':') else {
            faults.push(format!("{path} line {number}: not key: value"));
            at += 1;
            continue;
        };
        let key = left.trim();
        if key.is_empty() {
            faults.push(format!("{path} line {number}: not key: value"));
            at += 1;
            continue;
        }
        // The block: the lines after it which begin with a space or a tab, with blank lines between them allowed.
        let mut next = at + 1;
        let mut block: Vec<&str> = Vec::new();
        while next < close {
            let other = lines[next];
            if other.trim().is_empty() {
                next += 1;
                continue;
            }
            if other.starts_with(' ') || other.starts_with('\t') {
                block.push(other);
                next += 1;
            } else {
                break;
            }
        }
        at = next;
        if seen.contains(key) {
            faults.push(format!("{path} line {number}: {key} is given twice"));
            continue;
        }
        seen.insert(key.to_owned());
        let is_scalar = SCALAR.contains(&key);
        if !is_scalar && !LIST.contains(&key) {
            continue;
        }
        match parse_value(key, raw, &block) {
            Err(why) => faults.push(format!("{path} line {number}: {key} {why}")),
            Ok(Value::Scalar(value)) => match key {
                "name" => {
                    if value.trim().is_empty() {
                        faults.push(format!("{path} line {number}: name is empty"));
                    } else if value != stem {
                        faults.push(format!(
                            "{path} line {number}: name is {value}, the file is {stem}.md"
                        ));
                    } else {
                        name = Some(value);
                    }
                }
                "description" => {
                    if value.trim().is_empty() {
                        faults.push(format!("{path} line {number}: description is empty"));
                    } else {
                        description = Some(value);
                    }
                }
                "model" => {
                    if !value.trim().is_empty() {
                        model = Some(value);
                    }
                }
                _ => {}
            },
            Ok(Value::List(items)) => match key {
                "tools" => tools = Some(items),
                "skills" => skills = items,
                _ => {}
            },
        }
    }
    if !seen.contains("name") {
        faults.push(format!("{path}: name is missing"));
    }
    if !seen.contains("description") {
        faults.push(format!("{path}: description is missing"));
    }
    let meta = description.map(|description| NewAgent {
        name: name.unwrap_or_else(|| stem.to_owned()),
        path: path.to_owned(),
        description,
        tools,
        model,
        skills,
    });
    (faults, meta)
}

fn parse_value(key: &str, raw: &str, block: &[&str]) -> std::result::Result<Value, String> {
    let scalar = SCALAR.contains(&key);
    let trimmed = raw.trim();
    if scalar {
        if !block.is_empty() {
            return Err("is not a single value".into());
        }
        if raw.is_empty() {
            return Err("has no value".into());
        }
        if trimmed.is_empty() {
            // `name:   ` and the like are empty values for name and description.
            if key == "model" {
                return Err("has no value".into());
            }
            return Ok(Value::Scalar(String::new()));
        }
        if trimmed.starts_with('[') || trimmed.starts_with('{') {
            return Err("is not a single value".into());
        }
        if trimmed.starts_with('"') || trimmed.starts_with('\'') {
            let value = quoted(trimmed).map_err(str::to_owned)?;
            return Ok(Value::Scalar(value));
        }
        if split_items(trimmed).len() > 1 {
            return Err("is not a single value".into());
        }
        return Ok(Value::Scalar(trimmed.to_owned()));
    }

    // tools and skills
    if !block.is_empty() {
        let mut items = Vec::new();
        let mut empty = false;
        for line in block {
            let text = line.trim();
            let Some(rest) = text.strip_prefix('-') else {
                return Err("is not a list".into());
            };
            if !(rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t')) {
                return Err("is not a list".into());
            }
            let item = rest.trim();
            if item.is_empty() {
                empty = true;
            } else {
                items.push(item.to_owned());
            }
        }
        if empty {
            return Err("has an empty item".into());
        }
        return Ok(Value::List(items));
    }
    if trimmed.is_empty() {
        return Err("has no value".into());
    }
    if let Some(inner) = trimmed.strip_prefix('[') {
        let Some(inner) = inner.strip_suffix(']') else {
            return Err("has no closing bracket".into());
        };
        if inner.trim().is_empty() {
            return Ok(Value::List(Vec::new()));
        }
        return list_items(inner).map(Value::List);
    }
    if trimmed.starts_with('{') {
        return Err("is not a list".into());
    }
    if trimmed.starts_with('"') || trimmed.starts_with('\'') {
        let value = quoted(trimmed).map_err(str::to_owned)?;
        if value.trim().is_empty() {
            return Err("has an empty item".into());
        }
        return Ok(Value::List(vec![value]));
    }
    list_items(trimmed).map(Value::List)
}

fn list_items(text: &str) -> std::result::Result<Vec<String>, String> {
    let mut items = Vec::new();
    for part in split_items(text) {
        let item = part.trim();
        if item.is_empty() {
            return Err("has an empty item".into());
        }
        if item.starts_with('"') || item.starts_with('\'') {
            items.push(quoted(item).map_err(str::to_owned)?);
        } else {
            items.push(item.to_owned());
        }
    }
    Ok(items)
}

/// Splits a comma list, commas inside quotes kept.
fn split_items(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(c) = chars.next() {
        match quote {
            Some('"') => {
                current.push(c);
                if c == '\\' {
                    if let Some(next) = chars.next() {
                        current.push(next);
                    }
                } else if c == '"' {
                    quote = None;
                }
            }
            Some(_) => {
                current.push(c);
                if c == '\'' {
                    if chars.peek() == Some(&'\'') {
                        current.push(chars.next().unwrap_or('\''));
                    } else {
                        quote = None;
                    }
                }
            }
            None => {
                if c == ',' {
                    parts.push(std::mem::take(&mut current));
                } else {
                    if c == '"' || c == '\'' {
                        quote = Some(c);
                    }
                    current.push(c);
                }
            }
        }
    }
    parts.push(current);
    parts
}

/// A quoted scalar: `"…"` with `\\` and `\"`, or `'…'` with `''`.
fn quoted(text: &str) -> std::result::Result<String, &'static str> {
    if let Some(rest) = text.strip_prefix('"') {
        let mut value = String::new();
        let mut chars = rest.chars();
        let mut closed = false;
        while let Some(c) = chars.next() {
            match c {
                '"' => {
                    closed = true;
                    break;
                }
                '\\' => match chars.next() {
                    Some('\\') => value.push('\\'),
                    Some('"') => value.push('"'),
                    Some(other) => {
                        value.push('\\');
                        value.push(other);
                    }
                    None => return Err("has no closing quote"),
                },
                other => value.push(other),
            }
        }
        if !closed {
            return Err("has no closing quote");
        }
        return Ok(value);
    }
    if let Some(rest) = text.strip_prefix('\'') {
        let mut value = String::new();
        let mut chars = rest.chars().peekable();
        let mut closed = false;
        while let Some(c) = chars.next() {
            if c == '\'' {
                if chars.peek() == Some(&'\'') {
                    value.push('\'');
                    chars.next();
                } else {
                    closed = true;
                    break;
                }
            } else {
                value.push(c);
            }
        }
        if !closed {
            return Err("has no closing quote");
        }
        return Ok(value);
    }
    Ok(text.to_owned())
}
