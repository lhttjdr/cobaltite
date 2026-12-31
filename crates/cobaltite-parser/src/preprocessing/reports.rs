//! What the reading of a source reported, noted in the tree: behind it the text of the program may be another (design/program-structure.md, "Text
//! skipped in a data entry").

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::{Report, SourceLine};
use cobaltite_core::trees::Tree;
use cobaltite_core::TokenRef;

use super::Problem;

/// The lines of the messages which have no token. A message which is not here counts for the whole source, so that none is forgotten.
#[derive(Default)]
pub struct Reported {
    lines: HashMap<String, Option<SourceLine>>,
    /// Messages on bytes which are no character: the token with them tells it itself (U+FFFD).
    bytes: HashSet<String>,
}

impl Reported {
    pub fn saw(&mut self, report: &Report) {
        // One text of two lines counts for the whole source.
        let line = self.lines.entry(report.text.clone()).or_insert_with(|| report.line.clone());
        if *line != report.line {
            *line = None;
        }
    }

    pub fn saw_bytes(&mut self, text: &str) {
        self.bytes.insert(text.to_string());
    }

    /// Notes at the tokens of `tree` the lines of all `messages` of its parse, of its `preprocessing`, and of `more`, of which no message tells.
    pub fn note<'a>(&self, tree: &Rc<Tree>, messages: impl Iterator<Item = &'a (Option<TokenRef>, String)>, preprocessing: &[Problem], more: &[SourceLine]) {
        let of_message = |(token, text): &(Option<TokenRef>, String)| match token {
            Some(t) => Some(t.start().line_of_file()),
            None => self.lines.get(text).cloned().flatten(),
        };
        let told = messages.filter(|(_, text)| !self.bytes.contains(text)).map(of_message);
        let of_problem = |p: &Problem| p.place.as_ref().and_then(|at| Some((Some(at.file.clone()), i32::try_from(at.line).ok()?)));
        let all: Vec<Option<SourceLine>> = told.chain(preprocessing.iter().filter(|p| !p.is_known).map(of_problem)).chain(more.iter().cloned().map(Some)).collect();
        let mut lines = Lines::default();
        for (file, line) in all.iter().flatten() {
            lines.numbers.insert(*line);
            let next = lines.all.len();
            lines.all.entry((file.as_deref(), *line)).or_insert(next);
        }
        let mut found = HashSet::new();
        note(tree, &lines, &mut found);
        // One whose line is not in the tree can be before all of it.
        if all.contains(&None) || found.len() < lines.all.len() {
            first(tree).unwrap_or_else(|| tree.clone()).set_reported(true);
        }
    }
}

/// The lines which are looked for, each with a number of its own. Their numbers in the files alone tell most tokens that they are in none.
#[derive(Default)]
struct Lines<'a> {
    numbers: HashSet<i32>,
    all: HashMap<(Option<&'a str>, i32), usize>,
}

/// Each token is set, as one which the editor keeps from the parse before can have another note.
fn note(node: &Rc<Tree>, lines: &Lines, found: &mut HashSet<usize>) {
    if let Some(t) = node.token() {
        let start = t.start();
        let line = if lines.numbers.contains(&start.linenumber) { lines.all.get(&(start.resource_name(), start.linenumber)) } else { None };
        node.set_reported(line.is_some());
        found.extend(line);
    }
    node.children().iter().for_each(|c| note(c, lines, found));
}

fn first(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    if node.is_token() {
        return Some(node.clone());
    }
    node.children().iter().find_map(first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_core::data::{Data, NodeName, Position, Token};

    /// The tokens A in line 1 and B in line 2 which are noted, for one message without a token whose report has `line`, or for one of which nothing is known.
    fn noted(line: Option<Option<SourceLine>>) -> [bool; 2] {
        let tree = Tree::new(Data::Start(NodeName::new("Cobol", "group")));
        for (text, line) in [("A", 1), ("B", 2)] {
            let at = Position::new(None, line, line, 1);
            tree.add_child(Tree::new(Data::Token(Token::new(text, at.clone(), at, &[]))));
        }
        let mut reported = Reported::default();
        if let Some(line) = line {
            reported.saw(&Report { text: "why".into(), line });
        }
        reported.note(&tree, [(None, "why".to_string())].iter(), &[], &[]);
        [0, 1].map(|i| tree.child(i).unwrap().is_reported())
    }

    /// STR-359: a report counts from its line on; one without a line, one whose line is not in the tree and one of which nobody gave a report count
    /// for the whole source.
    #[test]
    fn a_report_without_a_line_counts_for_the_whole_source() {
        assert_eq!(noted(Some(Some((None, 2)))), [false, true]);
        assert_eq!(noted(Some(None)), [true, false]);
        assert_eq!(noted(Some(Some((None, 3)))), [true, false]);
        assert_eq!(noted(None), [true, false]);
        let mut twice = Reported::default();
        [1, 2].into_iter().for_each(|line| twice.saw(&Report { text: "why".into(), line: Some((None, line)) }));
        assert_eq!(twice.lines["why"], None);
        // A message with a token counts from the line of the token on.
        let tree = Tree::new(Data::Start(NodeName::new("Cobol", "group")));
        let tokens = [1, 2].map(|line| Token::new("A", Position::new(None, line, line, 1), Position::new(None, line, line, 1), &[]));
        tokens.iter().for_each(|t| tree.add_child(Tree::new(Data::Token(t.clone()))));
        Reported::default().note(&tree, [(Some(tokens[1].clone()), "why".to_string())].iter(), &[], &[]);
        assert_eq!([0, 1].map(|i| tree.child(i).unwrap().is_reported()), [false, true]);
    }
}
