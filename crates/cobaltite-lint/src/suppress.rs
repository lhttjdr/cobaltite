//! Suppression by comments (docs/using/lint.md, "Suppression in the source"): `cobaltite-lint:` and one of
//! `allow`, `allow-next`, `allow-paragraph` and `allow-file`, with the IDs of the rules. They are
//! ordinary comments, which every compiler ignores.

use std::cell::Cell;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::Model;

use super::{lines, select, Finding, Place, Settings, BAD_ALLOW, UNUSED_ALLOW};

const MARK: &str = "cobaltite-lint:";

/// Where a suppression holds.
#[derive(Debug)]
enum Scope {
    /// From this line to that one, both in.
    Lines(i32, i32),
    File,
}

#[derive(Debug)]
struct Allow {
    /// Of the comment, where it is reported if it turns off nothing.
    at: Place,
    scope: Scope,
    rules: Vec<&'static str>,
    /// The names, codes and starts of codes as the comment has them.
    said: Vec<String>,
    used: Cell<bool>,
}

/// The suppression comments of a source, and what is wrong with them.
#[derive(Debug, Default)]
pub struct Suppressions {
    allows: Vec<Allow>,
    wrong: Vec<(Place, String)>,
}

impl Suppressions {
    /// Those of the comments of a tree: `model` has the paragraphs and sections of `allow-paragraph`.
    pub fn of(tree: &Tree, model: &Model) -> Suppressions {
        let mut out = Suppressions::default();
        let lines = lines(tree);
        // The lines of each paragraph and section, in the resource where it begins.
        let procedures: Vec<(Option<String>, i32, i32)> = model
            .programs
            .iter()
            .flat_map(|p| &p.procedures)
            .filter_map(|p| {
                let (start, end) = (p.node.raw_start()?, p.node.raw_end()?);
                (start.resource() == end.resource()).then(|| (start.resource().map(|r| r.to_string()), start.linenumber, end.linenumber))
            })
            .collect();
        for line in lines.values() {
            let (Some(start), Some((_, said))) = (&line.comment_at, line.comment.split_once(MARK)) else { continue };
            let at = Place::of_token(start);
            let mut words = said.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty());
            let form = words.next().unwrap_or_default();
            let (mut rules, mut unknown, mut named) = (Vec::new(), Vec::new(), Vec::new());
            for w in words {
                match select(w) {
                    Ok(found) => {
                        rules.extend(found.iter().map(|r| r.id));
                        named.push(w.to_string());
                    }
                    Err(_) => unknown.push(w),
                }
            }
            if !unknown.is_empty() {
                out.wrong.push((at.clone(), format!("{} is not a rule of the linter, nor the start of codes of rules", unknown.join(", "))));
            }
            if rules.is_empty() && unknown.is_empty() {
                out.wrong.push((at, format!("{MARK} {form} names no rule: the IDs are written out")));
                continue;
            }
            let scope = match form {
                "allow" => Scope::Lines(at.line, at.line),
                "allow-next" => {
                    let after = lines.range((at.resource.clone(), at.line + 1)..).take_while(|((r, _), _)| *r == at.resource);
                    match after.filter(|(_, l)| l.code).map(|((_, n), _)| *n).next() {
                        Some(n) => Scope::Lines(n, n),
                        None => {
                            out.wrong.push((at, "allow-next comes after the last line".into()));
                            continue;
                        }
                    }
                }
                "allow-paragraph" => {
                    // The innermost: a paragraph rather than its section.
                    let within = procedures.iter().filter(|(r, s, e)| *r == at.resource && (*s..=*e).contains(&at.line));
                    match within.min_by_key(|(_, s, e)| e - s) {
                        Some(&(_, s, e)) => Scope::Lines(s, e),
                        None => {
                            out.wrong.push((at, "allow-paragraph is not in a paragraph or section".into()));
                            continue;
                        }
                    }
                }
                "allow-file" => Scope::File,
                other => {
                    let text = format!("{MARK} {other} is not known: it can be allow, allow-next, allow-paragraph or allow-file");
                    out.wrong.push((at, text));
                    continue;
                }
            };
            if !rules.is_empty() {
                out.allows.push(Allow { at, scope, rules, said: named, used: Cell::new(false) });
            }
        }
        out
    }

    /// Whether a comment turns off `rule` at `place`; that comment is then used.
    pub fn allows(&mut self, rule: &str, place: &Place) -> bool {
        let holds = |a: &&Allow| {
            a.at.resource == place.resource
                && a.rules.contains(&rule)
                && match a.scope {
                    Scope::Lines(s, e) => (s..=e).contains(&place.line),
                    Scope::File => true,
                }
        };
        let mut any = false;
        for a in self.allows.iter().filter(holds) {
            a.used.set(true);
            any = true;
        }
        any
    }

    /// The findings of the comments themselves: those which are wrong, and, when all other findings
    /// have been asked for, those which turned off nothing. One for rules which the settings have off is not
    /// among them: it holds for those who have them on.
    pub fn findings(&self, settings: &Settings) -> Vec<Finding> {
        let wrong = self.wrong.iter().map(|(at, text)| (BAD_ALLOW, at, text.clone()));
        let is_on = |rule: &&'static str| settings.severity(rule) != super::Severity::Off;
        let unused = self.allows.iter().filter(|a| !a.used.get() && a.rules.iter().any(is_on)).map(|a| (UNUSED_ALLOW, &a.at, format!("this turns off nothing of {}", a.said.join(", "))));
        let all = wrong.chain(unused).map(|(rule, at, text)| Finding { rule, severity: settings.severity(rule), text, place: Some(at.clone()) });
        all.filter(|f| f.severity != super::Severity::Off).collect()
    }
}
