//! Syntax trees (`koopa.core.trees`).

use std::any::Any;
use std::cell::{Cell, OnceCell, RefCell};
use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use crate::data::{Access, Data, Mark, NodeName, Position, Tag, TokenRef};
use crate::targets::Target;

/// A node in a syntax tree. A tree node holds either a node marker
/// ([`Data::Start`]), a token, or a water marker ([`Data::InWater`]).
///
/// A tree is made for each token, so it is kept small: 64 bytes (test `tree_is_small`).
pub struct Tree {
    data: Data,
    /// A `Cell`, not a `RefCell`, which would be 8 bytes more for every node: the children are
    /// taken out while they are looked at, and put back ([`Tree::with_children`]).
    children: Cell<Vec<Rc<Tree>>>,
    /// A `Cell`, not a `RefCell`: see [`Tree::parent`].
    parent: Cell<Weak<Tree>>,
    /// Beside `is_applied`, `not_done` and `access`, in one word.
    child_index: Cell<i32>,
    is_applied: Cell<bool>,
    not_done: Cell<NotDone>,
    noted: OnceCell<Box<Noted>>,
    access: Cell<Option<Access>>,
}

/// Where the reading of a source left a step undone at a token, so that the program can have other text (design/program-structure.md,
/// "Text skipped in a data entry").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NotDone {
    #[default]
    Nothing,
    /// The text of the line is not known, such as a character across the end of an area.
    OfLine,
    /// What follows can be other text too, such as the branches of a condition without a value.
    FromHere,
}

/// Lines with a step which was not done: the file as its tokens have it, and the number.
pub type LinesNotDone = Vec<(Option<String>, i32, NotDone)>;

/// What the preprocessor notes of a statement which it did.
#[derive(Default)]
struct Noted {
    copybook: OnceCell<PathBuf>,
    replaced: RefCell<Vec<ReplacedText>>,
}

/// Text which a REPLACE statement took: what it was, and where it stood among the words of the program.
#[derive(Clone, Debug)]
pub struct ReplacedText {
    /// The text as it is written.
    pub text: String,
    /// Where it begins.
    pub start: Position,
    /// Whether a word of it is of a copybook of COPY.
    pub is_copied: bool,
    /// The last word before it which stands in the program as it is written, and how many words replacements wrote since.
    pub before: Option<TokenRef>,
    pub written_since: usize,
    /// Whether the word right before it is a period, or there is none.
    pub after_period: bool,
    /// What stands there now, and how many words that is.
    pub gives: String,
    pub written: usize,
}

impl Tree {
    pub fn new(data: Data) -> Rc<Tree> {
        Rc::new(Tree {
            data,
            children: Cell::new(Vec::new()),
            parent: Cell::new(Weak::new()),
            child_index: Cell::new(-1),
            is_applied: Cell::new(false),
            not_done: Cell::new(NotDone::Nothing),
            noted: OnceCell::new(),
            access: Cell::new(None),
        })
    }

    /// Notes that the preprocessor did what this statement says, such as a COPY
    /// of which the text follows. It then has no meaning of its own any more.
    pub fn set_applied(&self) {
        self.is_applied.set(true);
    }

    /// See [`NotDone`]: of a token.
    pub fn set_not_done(&self, what: NotDone) {
        self.not_done.set(what);
    }

    pub fn not_done(&self) -> NotDone {
        self.not_done.get()
    }

    /// Whether the preprocessor did what this statement says. Not if a copybook is
    /// missing, or without preprocessing.
    pub fn is_applied(&self) -> bool {
        self.is_applied.get()
    }

    /// Notes the file which the preprocessor took for this COPY statement, so that what is
    /// told about the statement names the file which the text after it came from.
    pub fn set_copybook(&self, file: &Path) {
        _ = self.noted.get_or_init(Default::default).copybook.set(file.to_path_buf());
    }

    /// The file which the preprocessor took for this COPY statement, if it took one.
    pub fn copybook(&self) -> Option<&Path> {
        self.noted.get()?.copybook.get().map(|f| f.as_path())
    }

    /// Notes text which this REPLACE statement took.
    pub fn note_replaced(&self, text: ReplacedText) {
        self.noted.get_or_init(Default::default).replaced.borrow_mut().push(text);
    }

    /// The text which this REPLACE statement took, in the order of the program.
    pub fn replaced(&self) -> Vec<ReplacedText> {
        self.noted.get().map(|n| n.replaced.borrow().clone()).unwrap_or_default()
    }

    pub fn data(&self) -> &Data {
        &self.data
    }

    /// A copy of the tree, with all that is noted in it, which is in no other one.
    pub fn copied(&self) -> Rc<Tree> {
        let made = Tree::new(self.data.clone());
        made.is_applied.set(self.is_applied.get());
        made.not_done.set(self.not_done.get());
        made.access.set(self.access.get());
        if let Some(file) = self.copybook() {
            made.set_copybook(file);
        }
        self.replaced().into_iter().for_each(|r| made.note_replaced(r));
        self.children().iter().for_each(|c| made.add_child(c.copied()));
        made
    }

    /// What the grammar says that the statement does with the items named in
    /// this node. That goes for the nodes in it as well, unless one has a mark
    /// of its own.
    pub fn access(&self) -> Option<Access> {
        self.access.get()
    }

    pub fn token(&self) -> Option<&TokenRef> {
        self.data.as_token()
    }

    pub fn node_name(&self) -> Option<&Rc<NodeName>> {
        match &self.data {
            Data::Start(n) => Some(n),
            _ => None,
        }
    }

    /// The node's name, if this is a node.
    pub fn name(&self) -> Option<&str> {
        self.node_name().map(|n| &*n.name)
    }

    pub fn namespace(&self) -> Option<&str> {
        self.node_name().map(|n| &*n.namespace)
    }

    /// The token's text, or "" for nodes.
    pub fn text(&self) -> &str {
        match &self.data {
            Data::Token(t) => t.text(),
            _ => "",
        }
    }

    pub fn is_node(&self) -> bool {
        matches!(self.data, Data::Start(_))
    }

    pub fn is_node_named(&self, name: &str) -> bool {
        self.name() == Some(name)
    }

    pub fn is_token(&self) -> bool {
        matches!(self.data, Data::Token(_))
    }

    pub fn is_water(&self) -> bool {
        matches!(self.data, Data::InWater)
    }

    // -- structure ----------------------------------------------------------

    /// The children, while `f` runs: they are taken out of the tree and put back after, so that
    /// `f` may look at the children of the nodes among them. This node's children are empty while
    /// `f` runs, which is nothing `f` asks of it.
    fn with_children<R>(&self, f: impl FnOnce(&mut Vec<Rc<Tree>>) -> R) -> R {
        let mut children = self.children.take();
        let r = f(&mut children);
        self.children.set(children);
        r
    }

    pub fn add_child(self: &Rc<Self>, child: Rc<Tree>) {
        self.with_children(|children| {
            child.child_index.set(index_of(children.len()));
            child.parent.set(Rc::downgrade(self));
            children.push(child);
        });
    }

    pub fn insert_child(self: &Rc<Self>, index: usize, child: Rc<Tree>) {
        self.with_children(|children| {
            child.parent.set(Rc::downgrade(self));
            children.insert(index, child);
            for (i, c) in children.iter().enumerate().skip(index) {
                c.child_index.set(index_of(i));
            }
        });
    }

    pub fn remove_child(&self, index: usize) -> Rc<Tree> {
        self.with_children(|children| {
            let child = children.remove(index);
            child.child_index.set(-1);
            child.parent.set(Weak::new());
            for (i, c) in children.iter().enumerate().skip(index) {
                c.child_index.set(index_of(i));
            }
            child
        })
    }

    pub fn child_count(&self) -> usize {
        self.with_children(|children| children.len())
    }

    pub fn has_children(&self) -> bool {
        self.child_count() > 0
    }

    /// The child at `i`; negative values count from the end.
    pub fn child(&self, i: isize) -> Option<Rc<Tree>> {
        self.with_children(|children| {
            let idx = if i >= 0 { i } else { children.len() as isize + i };
            if idx < 0 {
                return None;
            }
            children.get(idx as usize).cloned()
        })
    }

    pub fn children(&self) -> Vec<Rc<Tree>> {
        self.with_children(|children| children.clone())
    }

    pub fn parent(&self) -> Option<Rc<Tree>> {
        // Taken out and put back: a `Weak` is not `Copy`, and nothing runs in between.
        let parent = self.parent.take();
        let up = parent.upgrade();
        self.parent.set(parent);
        up
    }

    pub fn child_index(&self) -> isize {
        self.child_index.get() as isize
    }

    pub fn root(self: &Rc<Self>) -> Rc<Tree> {
        let mut t = self.clone();
        while let Some(p) = t.parent() {
            t = p;
        }
        t
    }

    pub fn depth(&self) -> usize {
        let mut d = 0;
        let mut p = self.parent();
        while let Some(t) = p {
            d += 1;
            p = t.parent();
        }
        d
    }

    /// First child node with the given name.
    pub fn child_named(&self, name: &str) -> Option<Rc<Tree>> {
        self.with_children(|children| children.iter().find(|c| c.is_node_named(name)).cloned())
    }

    pub fn has_child(&self, name: &str) -> bool {
        self.child_named(name).is_some()
    }

    pub fn children_named(&self, name: &str) -> Vec<Rc<Tree>> {
        self.with_children(|children| children.iter().filter(|c| c.is_node_named(name)).cloned().collect())
    }

    /// Follows a path of child names.
    pub fn descendant(self: &Rc<Self>, names: &[&str]) -> Option<Rc<Tree>> {
        let mut current = self.clone();
        for name in names {
            current = current.child_named(name)?;
        }
        Some(current)
    }

    pub fn ancestor(&self, name: &str) -> Option<Rc<Tree>> {
        let mut p = self.parent();
        while let Some(t) = p {
            if t.is_node_named(name) {
                return Some(t);
            }
            p = t.parent();
        }
        None
    }

    /// Finds the subtree holding the given token (by identity).
    pub fn find(self: &Rc<Self>, token: &TokenRef) -> Option<Rc<Tree>> {
        if let Data::Token(t) = &self.data {
            if Rc::ptr_eq(t, token) {
                return Some(self.clone());
            }
        }
        self.with_children(|children| {
            for c in children.iter() {
                if let Some(m) = c.find(token) {
                    return Some(m);
                }
            }
            None
        })
    }

    // -- tokens & text ------------------------------------------------------

    /// All tokens in this tree, depth first.
    pub fn tokens(&self) -> Vec<TokenRef> {
        let mut out = Vec::new();
        self.collect_tokens(&mut out, &|_| true);
        out
    }

    pub fn tokens_filtered(&self, filter: &dyn Fn(&TokenRef) -> bool) -> Vec<TokenRef> {
        let mut out = Vec::new();
        self.collect_tokens(&mut out, filter);
        out
    }

    /// All tokens in this tree, without those of statements in it which the
    /// preprocessor has applied.
    pub fn tokens_after_preprocessing(&self) -> Vec<TokenRef> {
        fn collect(tree: &Tree, out: &mut Vec<TokenRef>) {
            out.extend(tree.token().cloned());
            tree.with_children(|children| {
                for c in children.iter().filter(|c| !c.is_applied()) {
                    collect(c, out);
                }
            });
        }
        let mut out = Vec::new();
        collect(self, &mut out);
        out
    }

    fn collect_tokens(&self, out: &mut Vec<TokenRef>, filter: &dyn Fn(&TokenRef) -> bool) {
        if let Data::Token(t) = &self.data {
            if filter(t) {
                out.push(t.clone());
            }
        }
        self.with_children(|children| {
            for c in children.iter() {
                c.collect_tokens(out, filter);
            }
        });
    }

    /// Tokens which are direct children of this node.
    pub fn child_tokens(&self) -> Vec<TokenRef> {
        self.with_children(|children| children.iter().filter_map(|c| c.token().cloned()).collect())
    }

    /// The text of all program text tokens.
    pub fn program_text(&self) -> String {
        self.tokens_filtered(&|t| t.has_tag(Tag::PROGRAM_TEXT_AREA)).iter().map(|t| t.text()).collect()
    }

    /// The text of all tokens.
    pub fn all_text(&self) -> String {
        self.tokens().iter().map(|t| t.text()).collect()
    }

    // -- positions ----------------------------------------------------------

    /// The first non-comment token.
    pub fn start_token(&self) -> Option<TokenRef> {
        if let Data::Token(t) = &self.data {
            if !t.has_tag(Tag::COMMENT) {
                return Some(t.clone());
            }
        }
        self.with_children(|children| children.iter().find_map(|c| c.start_token()))
    }

    pub fn end_token(&self) -> Option<TokenRef> {
        if let Data::Token(t) = &self.data {
            if !t.has_tag(Tag::COMMENT) {
                return Some(t.clone());
            }
        }
        self.with_children(|children| children.iter().rev().find_map(|c| c.end_token()))
    }

    pub fn raw_start_token(&self) -> Option<TokenRef> {
        if let Data::Token(t) = &self.data {
            return Some(t.clone());
        }
        self.with_children(|children| children.iter().find_map(|c| c.raw_start_token()))
    }

    pub fn raw_end_token(&self) -> Option<TokenRef> {
        if let Data::Token(t) = &self.data {
            return Some(t.clone());
        }
        self.with_children(|children| children.iter().rev().find_map(|c| c.raw_end_token()))
    }

    pub fn start_position(&self) -> Option<Position> {
        self.start_token().map(|t| t.start().clone())
    }

    pub fn end_position(&self) -> Option<Position> {
        self.end_token().map(|t| t.end().clone())
    }

    pub fn raw_start(&self) -> Option<Position> {
        self.raw_start_token().map(|t| t.start().clone())
    }

    pub fn raw_end(&self) -> Option<Position> {
        self.raw_end_token().map(|t| t.end().clone())
    }

    pub fn line(&self) -> i32 {
        self.start_position().map(|p| p.linenumber).unwrap_or(0)
    }
}

impl fmt::Display for Tree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.data, f)
    }
}

impl fmt::Debug for Tree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.data, f)
    }
}

/// Builds trees from the markers and tokens in a parse stream
/// (`KoopaTreeBuilder` + `TreeBuildingTarget`).
#[derive(Default)]
pub struct TreeBuilder {
    hide_water: bool,
    in_water: bool,
    leading: Vec<Rc<Tree>>,
    parts: Vec<Rc<Tree>>,
    trees: Vec<Rc<Tree>>,
    /// The marks which we are in, each with the number of `parts` before it.
    marks: Vec<(Access, usize)>,
}

impl TreeBuilder {
    pub fn new(hide_water: bool) -> TreeBuilder {
        TreeBuilder { hide_water, ..Default::default() }
    }

    pub fn trees(&self) -> &[Rc<Tree>] {
        &self.trees
    }

    pub fn tree(&self) -> Option<Rc<Tree>> {
        self.trees.first().cloned()
    }

    fn down(&mut self, data: Data) {
        let tree = Tree::new(data);
        // Only for the outermost ones: what is below finds it there.
        tree.access.set(self.marks.last().filter(|m| m.1 == self.parts.len()).map(|m| m.0));
        if let Some(top) = self.parts.last() {
            top.add_child(tree.clone());
        } else {
            for l in self.leading.drain(..) {
                tree.add_child(l);
            }
        }
        self.parts.push(tree);
    }

    fn leaf(&mut self, data: Data) {
        self.subtree(Tree::new(data))
    }

    /// Adds a tree which was built before, such as that of a directive or a
    /// COPY statement.
    fn subtree(&mut self, tree: Rc<Tree>) {
        match self.parts.last() {
            Some(top) => top.add_child(tree),
            None => self.leading.push(tree),
        }
    }

    fn up(&mut self) {
        let tree = self.parts.pop().expect("unbalanced tree markers");
        // The node is done: no more children come to it. Its list gives back the room it took for
        // the children it never got (a `Vec` grown by pushing takes up to twice the size).
        tree.with_children(|children| children.shrink_to_fit());
        if self.parts.is_empty() {
            self.trees.push(tree);
        }
    }

    fn water(&mut self) {
        let tree = Tree::new(Data::InWater);
        if let Some(top) = self.parts.last() {
            top.add_child(tree.clone());
        }
        self.parts.push(tree);
    }
}

impl Target for TreeBuilder {
    fn push(&mut self, data: Data) {
        match &data {
            Data::StartMark(mark) => {
                if let Mark::Access(access) = &**mark {
                    self.marks.push((*access, self.parts.len()));
                }
                return;
            }
            Data::EndMark(mark) => {
                if matches!(&**mark, Mark::Access(_)) {
                    self.marks.pop();
                }
                return;
            }
            _ => {}
        }
        if self.in_water && matches!(data, Data::OnLand) {
            self.in_water = false;
            if !self.hide_water {
                self.up();
            }
        } else if !self.in_water && matches!(data, Data::InWater) {
            self.in_water = true;
            if !self.hide_water {
                self.water();
            }
        } else if !self.hide_water || !self.in_water {
            match data {
                Data::Start(_) => self.down(data),
                Data::End(_) => self.up(),
                Data::Token(_) => self.leaf(data),
                Data::Tree(tree) => self.subtree(tree),
                _ => {}
            }
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A source yielding the children of a tree: tokens as tokens, nodes as
/// whole trees (`TreeSource`).
pub struct TreeSource {
    tree: Rc<Tree>,
    next: usize,
    unseen: crate::sources::Unseen,
}

impl TreeSource {
    pub fn new(tree: Rc<Tree>) -> TreeSource {
        TreeSource { tree, next: 0, unseen: Default::default() }
    }
}

impl crate::sources::Source for TreeSource {
    fn next(&mut self) -> Option<Data> {
        if let Some(d) = self.unseen.pop() {
            return Some(d);
        }
        let child = self.tree.child(self.next as isize)?;
        self.next += 1;
        if child.is_token() {
            Some(child.data().clone())
        } else {
            Some(Data::Tree(child))
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.next = self.tree.child_count();
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// The place of a child among the children of its node. A node with more than `i32::MAX`
/// children does not fit in memory as trees here are.
fn index_of(i: usize) -> i32 {
    i32::try_from(i).expect("fewer children than i32::MAX")
}

/// Whether a node is a COPY statement whose text is not in the program, or a REPLACE which was not done. COPY RESOURCE
/// of ACUCOBOL-GT brings no text into the program (p. 2-15 of its Reference Manual of 8.1.3), and REPLACE OFF alone
/// changes nothing.
///
/// Also a block of EXEC with a COPY statement in its text ([`copy_left_in_block`]): without preprocessing, or where its copybook is missing.
pub fn is_left(node: &Tree) -> bool {
    match node.name() {
        Some(name) if BLOCKS.contains(&name) => copy_left_in_block(node).is_some(),
        Some("copyStatement") => !node.is_applied() && !node.has_child("copyResource"),
        Some("replaceStatement") => !node.is_applied() && !node.has_child("off"),
        _ => false,
    }
}

/// Whether a node is an EXEC SQL INCLUDE of a member which was not applied. The items of SQLCA and SQLDA are known without it.
pub fn is_include(node: &Tree) -> bool {
    if !node.is_node_named("execSQLStatement") || node.is_applied() {
        return false;
    }
    let text = node.program_text();
    let words: Vec<&str> = text.split_whitespace().collect();
    let is = |i: usize, all: &[&str]| words.get(i).is_some_and(|w| all.iter().any(|a| w.eq_ignore_ascii_case(a)));
    is(0, &["EXEC", "EXECUTE"]) && is(1, &["SQL"]) && is(2, &["INCLUDE"]) && !is(3, &["SQLCA", "SQLDA"])
}

/// [MF] The `-INC` or `++INCLUDE` statement of a directive (HRLHLHCOMP0G to 0I), applied or not.
pub fn library_include(directive: &Rc<Tree>) -> Option<Rc<Tree>> {
    directive.descendant(&["mf", "inc"]).or_else(|| directive.descendant(&["mf", "include"]))
}

/// Whether a node is a block from EXEC to END-EXEC.
pub fn is_block(node: &Tree) -> bool {
    node.name().is_some_and(|name| BLOCKS.contains(&name))
}

/// The nodes of the blocks from EXEC to END-EXEC.
const BLOCKS: [&str; 5] = ["execSQLStatement", "execCICSStatement", "execDLIStatement", "execHTMLStatement", "execTextDataStatement"];

/// The COPY statement in the text of a block: a word COPY, the name of a copybook, and a period with a space or the end of the line behind
/// it, at once or after a phrase of COPY. COPY is a word of the block else, as in LOB COPY or for a table of this name. With the place of
/// its word COPY, as the block can begin lines before it.
pub fn copy_left_in_block(block: &Tree) -> Option<(String, Position)> {
    let mut words: Vec<String> = Vec::new();
    let mut starts: Vec<Position> = Vec::new();
    let (mut is_open, mut line) = (false, 0);
    for t in block.tokens_after_preprocessing() {
        if t.has_tag(Tag::COMMENT) || !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.text().trim().is_empty() || t.start().linenumber != line {
            is_open = false;
            line = t.start().linenumber;
        }
        if t.has_tag(Tag::COMMENT) || !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.text().trim().is_empty() {
            continue;
        }
        match words.last_mut().filter(|_| is_open) {
            Some(word) => word.push_str(t.text()),
            None => {
                words.push(t.text().to_string());
                starts.push(t.start().clone());
            }
        }
        is_open = true;
    }
    const PHRASES: [&str; 8] = ["OF", "IN", "SUPPRESS", "REPLACING", "PREFIXING", "SUFFIXING", "JOINING", "DISJOINING"];
    let is_name = |w: &str| w.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '"' | '\''));
    let ends = |w: &str| w.ends_with('.');
    let at = (0..words.len()).filter(|&i| words[i].eq_ignore_ascii_case("COPY"));
    at.filter_map(|i| {
        let name = words.get(i + 1).filter(|w| is_name(w))?;
        let next = words.get(i + 2);
        let end = match next {
            _ if ends(name) => i + 1,
            Some(w) if w == "." => i + 2,
            Some(w) if PHRASES.iter().any(|p| w.eq_ignore_ascii_case(p)) => (i + 3..words.len()).find(|&k| ends(&words[k]))?,
            _ => return None,
        };
        Some((words[i..=end].join(" "), starts[i].clone()))
    })
    .next()
}

/// The name and the value, with its quotes, in the `constant` node of `$SET CONSTANT`: `NAME "value"`, `NAME(1)` and
/// `(NAME(1))` (HRCDRHCDIR24).
pub fn constant_of_directive(node: &Rc<Tree>) -> Option<(Rc<Tree>, String)> {
    let name = node.child_named("name")?;
    let text = |parts: &[Rc<Tree>]| parts.iter().map(|c| c.all_text()).collect::<String>();
    let children = node.children();
    let at = children.iter().position(|c| c.is_node_named("name"))?;
    let mut value = text(&children[at + 1..]);
    if text(&children[..at]).contains('(') {
        value.truncate(value.rfind(')')?);
    }
    let value = value.trim();
    let value = value.strip_prefix('(').and_then(|v| v.strip_suffix(')')).unwrap_or(value).trim();
    Some((name, value.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Position, Token};

    /// One tree is made for each token, so its size is most of what a tree takes: 64 bytes, not
    /// the 72 while `Data` was 24 (test `data_is_small` in data.rs), the 80 while the children
    /// were in a `RefCell`, nor the 96 with the parent in one too and the place among the
    /// children in an `isize`.
    #[test]
    fn tree_is_small() {
        assert!(std::mem::size_of::<Tree>() <= 64, "{}", std::mem::size_of::<Tree>());
    }

    /// The parent, and the place among the children, are kept as before, also after a child is
    /// put in front of others or taken away.
    #[test]
    fn parent_and_place() {
        let p = Position::new(None, 1, 1, 1);
        let leaf = |s: &str| Tree::new(Data::Token(Token::new(s, p.clone(), p.clone(), &[])));
        let root = Tree::new(Data::InWater);
        let (a, b, c) = (leaf("a"), leaf("b"), leaf("c"));
        root.add_child(a.clone());
        root.add_child(c.clone());
        root.insert_child(1, b.clone());
        assert_eq!((a.child_index(), b.child_index(), c.child_index()), (0, 1, 2));
        assert!(b.parent().is_some_and(|r| Rc::ptr_eq(&r, &root)));
        assert!(b.parent().is_some(), "parent() leaves it in place");
        let gone = root.remove_child(0);
        assert!(Rc::ptr_eq(&gone, &a) && a.parent().is_none() && a.child_index() == -1);
        assert_eq!((b.child_index(), c.child_index()), (0, 1));
        assert!(root.parent().is_none());
    }

    /// A copy has what is noted in the nodes, and is a tree of its own.
    #[test]
    fn copied_with_its_marks() {
        let (root, copy) = (Tree::new(Data::InWater), Tree::new(Data::InWater));
        copy.set_applied();
        copy.set_copybook(Path::new("A.cpy"));
        copy.access.set(Some(Access::Read));
        root.add_child(copy.clone());
        let made = root.copied();
        let child = &made.children()[0];
        assert!(!Rc::ptr_eq(child, &copy) && Rc::ptr_eq(&child.parent().unwrap(), &made));
        assert!(child.is_applied() && !made.is_applied());
        assert_eq!((child.copybook(), child.access()), (Some(Path::new("A.cpy")), Some(Access::Read)));
        assert_eq!(copy.parent().map(|p| Rc::ptr_eq(&p, &root)), Some(true));
    }
}
