//! Which program copies which book: `COPY`, `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`, done or not (design/graph-inclusions.md).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::data::{Position, Token, TokenRef};
use cobaltite_core::trees::{copies_left_in_block, included_by_sql, is_block, left_as_words, library_include, Left, LeftKind, Tree};
use cobaltite_semantics::Model;
use serde_json::{json, Map, Value};

use crate::{name, Places, Source, BUILT_IN};

const COPY: &str = "COPY";
const INCLUDE: &str = "INCLUDE";
const LIBRARIAN: &str = "-INC";
const PANVALET: &str = "++INCLUDE";

/// The id of a `Copybook` vertex, and its properties.
type Book = (String, Map<String, Value>);

/// One statement which copies a book into a program.
pub(crate) struct Inclusion {
    form: &'static str,
    pub book: Book,
    /// Its position, with `unit`.
    at: Map<String, Value>,
    outside: bool,
}

impl Inclusion {
    /// The properties of its edge.
    pub fn properties(&self) -> Map<String, Value> {
        let mut p = self.at.clone();
        p.insert("form".into(), json!(self.form));
        p.insert("outside".into(), json!(self.outside));
        p
    }

    /// `file:line:column`, as in `copy`.
    fn place(&self) -> String {
        format!("{}:{}:{}", self.at["file"].as_str().unwrap_or_default(), self.at["line"], self.at["column"])
    }
}

/// The inclusions of a source.
pub(crate) struct Inclusions {
    /// Those of each program of the model, in the order of the text.
    pub of_program: Vec<Vec<Inclusion>>,
    /// Those which have no edge, as a program would be a guess ([`unplaced`]).
    pub unplaced: Vec<Value>,
}

/// Where a token is, from the outside: each statement by which it was copied in, then its own place.
type Path = Vec<(Option<Rc<str>>, i32, i32)>;

fn place(p: &Position) -> (Option<Rc<str>>, i32, i32) {
    (p.resource().cloned(), p.linenumber, p.position_in_line)
}

fn path(t: &Token) -> Path {
    let mut out: Path = std::iter::once(t.start()).chain(t.inclusions().map(|r| &r.start)).map(place).collect();
    out.reverse();
    out
}

/// A statement before it is known which program has it.
struct Statement {
    form: &'static str,
    book: Book,
    start: TokenRef,
    end: TokenRef,
}

impl Statement {
    /// One which the preprocessor parsed or the tree has as a node.
    fn of(form: &'static str, node: &Rc<Tree>, member: Option<String>, places: &Places) -> Option<Statement> {
        // The text of a comment line is a comment for `start_token`.
        let start = node.start_token().or_else(|| node.raw_start_token())?;
        let end = node.end_token().or_else(|| node.raw_end_token())?;
        let book = match (node.copybook(), member) {
            (Some(file), _) => {
                let path = places.relative(file);
                let mut props = Map::new();
                props.insert("path".into(), json!(path));
                props.insert("found".into(), json!(true));
                props.insert("builtin".into(), json!(path.starts_with(BUILT_IN)));
                (format!("copybook:{path}"), props)
            }
            (None, member) => missing(&member?, None)?,
        };
        Some(Statement { form, book, start, end })
    }

    fn of_copy(copy: &Rc<Tree>, places: &Places) -> Option<Statement> {
        let text = |n: &str| copy.child_named(n).map(|t| t.all_text());
        let found = Statement::of(COPY, copy, text("textName"), places)?;
        match (copy.copybook(), text("libraryName")) {
            (None, Some(library)) => Some(Statement { book: missing(&text("textName")?, Some(&library))?, ..found }),
            _ => Some(found),
        }
    }

    /// `-INC` or `++INCLUDE`. One which was applied without a file is ignored by level 1 of its directive (HRCDRHCDIR8W, HRCDRHCDIR93).
    fn of_library(statement: &Rc<Tree>, places: &Places) -> Option<Statement> {
        if statement.is_applied() && statement.copybook().is_none() {
            return None;
        }
        let text = statement.all_text();
        let text = text.trim();
        let form = if text.starts_with('-') { LIBRARIAN } else { PANVALET };
        // What is behind the name is a comment (HRLHLHCOMP0H, HRLHLHCOMP0I).
        let member = text.get(form.len()..).and_then(|rest| rest.split_whitespace().next()).map(str::to_string);
        Statement::of(form, statement, member, places)
    }

    fn of_words(left: Left) -> Option<Statement> {
        let form = match left.kind {
            LeftKind::Copy => COPY,
            LeftKind::Include => INCLUDE,
            LeftKind::Replace => return None,
        };
        Some(Statement { form, book: missing(&left.name, left.library.as_deref())?, start: left.start, end: left.end })
    }

    /// A statement which a stage of the preprocessor parsed.
    fn of_stage(tree: &Rc<Tree>, places: &Places) -> Option<Statement> {
        match tree.name() {
            Some("copyStatement") => (!tree.has_child("copyResource")).then(|| Statement::of_copy(tree, places)).flatten(),
            Some("inc" | "include") => Statement::of_library(tree, places),
            _ => Statement::of(INCLUDE, tree, member_name(tree), places),
        }
    }

    /// The statement which a node of the tree is.
    fn of_node(node: &Rc<Tree>, places: &Places) -> Option<Statement> {
        match node.name()? {
            "copyStatement" if !node.has_child("copyResource") => Statement::of_copy(node, places),
            "execSQLStatement" => Statement::of(INCLUDE, node, Some(included_by_sql(node)?), places),
            "directive" => Statement::of_library(&library_include(node)?, places),
            _ => None,
        }
    }
}

/// The member of an `EXEC SQL INCLUDE` as the preprocessor parses it.
fn member_name(node: &Rc<Tree>) -> Option<String> {
    match node.is_node_named("sqlIncludeTextName") {
        true => Some(node.all_text()),
        false => node.children().iter().find_map(member_name),
    }
}

/// The vertex of a book which was not found: `copybook:?<NAME>`, or `copybook:?<LIBRARY>/<NAME>`.
fn missing(book: &str, library: Option<&str>) -> Option<Book> {
    let book = Some(name(book)).filter(|b| !b.is_empty())?;
    let library = library.map(name).filter(|l| !l.is_empty());
    let mut props = Map::new();
    props.insert("name".into(), json!(book));
    props.insert("found".into(), json!(false));
    let id = match library {
        Some(library) => {
            props.insert("library".into(), json!(library));
            format!("copybook:?{library}/{book}")
        }
        None => format!("copybook:?{book}"),
    };
    Some((id, props))
}

/// The tokens of a tree in their order, each with the innermost program around it, and the statements which have a node, each with the
/// number of tokens before it.
#[derive(Default)]
struct Walk {
    tokens: Vec<(TokenRef, Option<usize>)>,
    statements: Vec<(usize, Option<usize>, Statement)>,
    /// Those of blocks, without preprocessing.
    in_blocks: Vec<Left>,
}

impl Walk {
    fn of(tree: &Rc<Tree>, model: &Model, places: &Places, preprocessed: bool) -> Walk {
        let programs: HashMap<*const Tree, usize> = model.programs.iter().enumerate().map(|(i, p)| (Rc::as_ptr(&p.node), i)).collect();
        let mut walk = Walk::default();
        let mut stack = vec![(tree.clone(), None)];
        while let Some((node, around)) = stack.pop() {
            if let Some(t) = node.token() {
                walk.tokens.push((t.clone(), around));
                continue;
            }
            let program = programs.get(&Rc::as_ptr(&node)).copied().or(around);
            if let Some(s) = Statement::of_node(&node, places) {
                walk.statements.push((walk.tokens.len(), program, s));
            }
            if !preprocessed && is_block(&node) {
                walk.in_blocks.extend(copies_left_in_block(&node));
            }
            stack.extend(node.children().into_iter().rev().map(|c| (c, program)));
        }
        walk
    }
}

/// Looks for the first token at a statement or behind it, on the path by which each was copied in. The statements are asked in the order of
/// the text, so the tokens are gone through once.
#[derive(Default)]
struct Search {
    from: usize,
}

impl Search {
    fn next(&mut self, tokens: &[(TokenRef, Option<usize>)], statement: &Token) -> Option<usize> {
        // From the outside: where the statement is, and the end of each one by which it was copied in.
        let mut steps: Vec<(&Position, Option<&Position>)> = std::iter::once((statement.start(), None)).chain(statement.inclusions().map(|r| (&r.start, Some(&r.end)))).collect();
        steps.reverse();
        let mut around = Vec::new();
        while let Some((t, _)) = tokens.get(self.from) {
            around.clear();
            around.extend(t.inclusions().map(|r| &r.start));
            around.reverse();
            around.push(t.start());
            if is_reached(&around, &steps) {
                return Some(self.from);
            }
            self.from += 1;
        }
        None
    }
}

/// Whether a token is at a statement or behind it.
fn is_reached(token: &[&Position], statement: &[(&Position, Option<&Position>)]) -> bool {
    let at = |p: &Position| (p.linenumber, p.position_in_line);
    for (i, (start, end)) in statement.iter().enumerate() {
        // The token is of the statement which copied the other one in.
        let Some(t) = token.get(i) else { return false };
        // Lines of two files stand among each other only with BASIS.
        if t.resource_name() != start.resource_name() || at(t) < at(start) {
            return false;
        }
        if at(t) > at(start) {
            // The words of REPLACING are before the text which they change.
            return end.is_none_or(|end| at(t) > at(end));
        }
    }
    // At its start, or in the text which it brings in.
    true
}

impl Inclusions {
    pub fn of(tree: &Rc<Tree>, model: &Model, source: &Source, places: &Places) -> Inclusions {
        let Walk { tokens, statements, in_blocks } = Walk::of(tree, model, places, source.inclusions.is_some());
        let with_node: HashSet<Path> = statements.iter().map(|(_, _, s)| path(&s.start)).collect();
        let has_node = |s: &Statement| with_node.contains(&path(&s.start));
        // Each with the token at or behind it, and the program of that one; those without a node before one which begins there.
        let mut all: Vec<(Option<usize>, Option<usize>, Statement)> = Vec::new();
        match source.inclusions {
            Some(parsed) => {
                let (mut of_copy, mut of_sql) = (Search::default(), Search::default());
                for s in parsed.iter().filter_map(|t| Statement::of_stage(t, places)).filter(|s| !has_node(s)) {
                    let search = if s.form == INCLUDE { &mut of_sql } else { &mut of_copy };
                    let at = search.next(&tokens, &s.start);
                    all.push((at, at.and_then(|i| tokens[i].1), s));
                }
            }
            None => {
                let index: HashMap<*const Token, usize> = tokens.iter().enumerate().map(|(i, (t, _))| (Rc::as_ptr(t), i)).collect();
                for s in in_blocks.into_iter().chain(left_as_words(tree)).filter_map(Statement::of_words).filter(|s| !has_node(s)) {
                    let at = index.get(&Rc::as_ptr(&s.start)).copied();
                    all.push((at, at.and_then(|i| tokens[i].1), s));
                }
            }
        }
        all.extend(statements.into_iter().map(|(at, program, s)| (Some(at), program, s)));
        all.sort_by_key(|(at, ..)| at.unwrap_or(usize::MAX));
        // The program of the first token with one from each token on.
        let mut following = vec![None; tokens.len() + 1];
        for (i, (_, program)) in tokens.iter().enumerate().rev() {
            following[i] = program.or(following[i + 1]);
        }
        let last = model.programs.iter().rposition(|p| p.parent.is_none()).filter(|_| !source.is_broken);
        let mut of_program: Vec<Vec<Inclusion>> = model.programs.iter().map(|_| Vec::new()).collect();
        let mut seen = HashSet::new();
        let mut left = Vec::new();
        for (at, within, s) in all {
            let program = within.or_else(|| following[at?]).or(last);
            // REPLACE can write one statement in two places: it stands once in the source.
            if !seen.insert((program, path(&s.start))) {
                continue;
            }
            match program {
                Some(p) => of_program[p].push(Inclusion { form: s.form, at: places.between(&s.start, &s.end), book: s.book, outside: within.is_none() }),
                None => left.push(s),
            }
        }
        Inclusions { of_program, unplaced: unplaced_of(left, places) }
    }
}

/// The inclusions of a source which gives no tree.
pub(crate) fn without_tree(source: &Source, places: &Places) -> Vec<Value> {
    unplaced_of(source.inclusions.unwrap_or_default().iter().filter_map(|t| Statement::of_stage(t, places)).collect(), places)
}

fn unplaced_of(mut statements: Vec<Statement>, places: &Places) -> Vec<Value> {
    statements.sort_by_cached_key(|s| path(&s.start));
    let entry = |s: &Statement| {
        let mut p = places.between(&s.start, &s.end);
        p.insert("form".into(), json!(s.form));
        unplaced(&p, &s.book.0)
    };
    statements.iter().map(entry).collect()
}

/// The entry in `unplaced_copies` for what an edge `COPIES` with these properties would tell of `book`.
pub fn unplaced(properties: &Map<String, Value>, book: &str) -> Value {
    let mut position = Map::new();
    for key in ["file", "line", "column", "end_line", "end_column"] {
        position.extend(properties.get(key).map(|v| (key.to_string(), v.clone())));
    }
    let step = |text: &str| {
        let mut parts = text.rsplitn(3, ':');
        let (column, line, file) = (parts.next(), parts.next(), parts.next());
        let number = |n: Option<&str>| n.and_then(|n| n.parse::<u32>().ok());
        json!({"file": file, "line": number(line), "column": number(column)})
    };
    let copy: Vec<Value> = properties.get("copy").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(step).collect();
    position.insert("copy".into(), Value::Array(copy));
    json!({"form": properties.get("form"), "book": book, "position": position})
}

/// The inclusions of a program by the id of their book.
pub(crate) fn by_book(all: &[Inclusion]) -> BTreeMap<&str, Vec<&Inclusion>> {
    let mut out: BTreeMap<&str, Vec<&Inclusion>> = BTreeMap::new();
    for i in all {
        out.entry(&i.book.0).or_default().push(i);
    }
    out
}

/// What the ids of the edges of a program to one book have for `COPIES`: its place where there are more than one, and by which statements it
/// was copied in where two have the same place.
pub(crate) fn in_ids(all: &[&Inclusion]) -> Vec<String> {
    if all.len() == 1 {
        return vec!["COPIES".to_string()];
    }
    let mut count: HashMap<String, usize> = HashMap::new();
    all.iter().for_each(|i| *count.entry(i.place()).or_default() += 1);
    all.iter()
        .map(|i| {
            let place = i.place();
            let chain = i.at["copy"].as_array().into_iter().flatten().filter(|_| count[&place] > 1).filter_map(Value::as_str);
            let steps: Vec<&str> = chain.chain([place.as_str()]).collect();
            format!("COPIES[{}]", steps.join(">"))
        })
        .collect()
}
