//! Syntax trees (`koopa.core.trees`).

use std::any::Any;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use crate::data::{Access, Data, Mark, NodeName, Position, Tag, Token, TokenRef};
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
    /// Beside `is_applied`, `is_reported` and `access`, in one word.
    child_index: Cell<i32>,
    is_applied: Cell<bool>,
    is_reported: Cell<bool>,
    noted: OnceCell<Box<Noted>>,
    access: Cell<Option<Access>>,
}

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
            is_reported: Cell::new(false),
            noted: OnceCell::new(),
            access: Cell::new(None),
        })
    }

    /// Notes that the preprocessor did what this statement says, such as a COPY
    /// of which the text follows. It then has no meaning of its own any more.
    pub fn set_applied(&self) {
        self.is_applied.set(true);
    }

    /// Notes whether the reading of the source reported something at this token ([`crate::data::Report`]).
    pub fn set_reported(&self, is: bool) {
        self.is_reported.set(is);
    }

    pub fn is_reported(&self) -> bool {
        self.is_reported.get()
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
        made.is_reported.set(self.is_reported.get());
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

/// The member of an EXEC SQL INCLUDE which was not applied, as it is written but without its quotation marks. The words are asked, not the
/// node `includeStatement`: a literal does not make one. Empty where the statement names none.
pub fn included_by_sql(node: &Tree) -> Option<String> {
    if !node.is_node_named("execSQLStatement") || node.is_applied() {
        return None;
    }
    let text = node.program_text();
    let words: Vec<&str> = text.split_whitespace().collect();
    let is = |i: usize, all: &[&str]| words.get(i).is_some_and(|w| all.iter().any(|a| w.eq_ignore_ascii_case(a)));
    if !(is(0, &["EXEC", "EXECUTE"]) && is(1, &["SQL"]) && is(2, &["INCLUDE"])) {
        return None;
    }
    let member: Vec<&str> = words[3..].iter().copied().take_while(|w| !w.trim_end_matches('.').eq_ignore_ascii_case("END-EXEC")).collect();
    Some(without_quotes(&member.join(" ")).to_string())
}

/// Whether a node is an EXEC SQL INCLUDE of a member which was not applied. The items of SQLCA and SQLDA are known without it.
pub fn is_include(node: &Tree) -> bool {
    included_by_sql(node).is_some_and(|member| !is_sql_area(&member))
}

/// Whether the member of an EXEC SQL INCLUDE is an area whose items are known without its file.
pub fn is_sql_area(member: &str) -> bool {
    ["SQLCA", "SQLDA"].iter().any(|area| member.eq_ignore_ascii_case(area))
}

/// A name without the quotation marks around it.
fn without_quotes(name: &str) -> &str {
    ['"', '\''].iter().find_map(|&q| name.strip_prefix(q)?.strip_suffix(q)).unwrap_or(name)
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

/// Text which the pages call a comment, though its tokens have no tag of one: comment entries (HRLHLHPDFX01) and the text of NOTE.
pub fn is_comment_text(node: &Tree) -> bool {
    ["commentEntry", "commentEntryAfterProgramName", "noteText", "paragraphNote"].into_iter().any(|name| node.is_node_named(name))
}

/// What a statement which the grammar left as words is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftKind {
    Copy,
    Include,
    Replace,
}

/// A statement of the preprocessor which stands in the tree as words, not as a node of its own.
#[derive(Clone, Debug)]
pub struct Left {
    pub kind: LeftKind,
    /// Its words, with a space between them.
    pub text: String,
    /// What COPY or INCLUDE names, without quotation marks. Empty for REPLACE.
    pub name: String,
    pub library: Option<String>,
    pub start: TokenRef,
    pub end: TokenRef,
}

/// The statements of a source which bring in the text of a file: COPY, EXEC SQL INCLUDE, `-INC` and `++INCLUDE`. One can be in two of the
/// lists, and have a node in the tree too: by its place and by which statements it was copied in it is the same.
#[derive(Debug, Default)]
pub struct Inclusions {
    /// As the preprocessor parsed them, done or not ([`Tree::is_applied`]): COPY, `-INC` and `++INCLUDE`, then EXEC SQL INCLUDE, each in the
    /// order of the text. `None` without preprocessing.
    pub parsed: Option<Vec<Rc<Tree>>>,
    /// Each COPY, INCLUDE and REPLACE which stands in the text that the parser got ([`written_in`]), wherever that is.
    pub written: Vec<Left>,
    /// Each `-INC` and `++INCLUDE` of that text, without preprocessing.
    pub library: Vec<Rc<Tree>>,
}

/// Tokens with nothing between them, as they are read: `MY-COPY`, `NOPE.` and `M.cpy.` are one.
struct Glued {
    text: String,
    start: TokenRef,
    end: TokenRef,
}

impl Glued {
    fn is(&self, word: &str) -> bool {
        self.text.eq_ignore_ascii_case(word)
    }

    fn is_name(&self) -> bool {
        self.text.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '"' | '\''))
    }

    /// The name which it is, where a period can follow at once.
    fn name(&self) -> String {
        without_quotes(self.text.strip_suffix('.').unwrap_or(&self.text).trim_end_matches([',', ';'])).to_string()
    }
}

/// The words of the program text in `tokens`, those on two lines apart.
fn glued(tokens: impl IntoIterator<Item = TokenRef>) -> Vec<Glued> {
    let mut out: Vec<Glued> = Vec::new();
    let (mut is_open, mut line) = (false, 0);
    for t in tokens {
        let is_word = !t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED]) && t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.text().trim().is_empty();
        if !is_word || t.start().linenumber != line {
            is_open = false;
            line = t.start().linenumber;
        }
        if !is_word {
            continue;
        }
        // The first of two periods ends the statement, the other one what is around it: `VALUE COPY M..`
        match out.last_mut().filter(|w| is_open && !(w.text.ends_with('.') && t.text() == ".")) {
            Some(word) => {
                word.text.push_str(t.text());
                word.end = t;
            }
            None => out.push(Glued { text: t.text().to_string(), start: t.clone(), end: t }),
        }
        is_open = true;
    }
    out
}

/// The word with the period which ends a statement, from this one on. One in pseudo-text ends nothing.
fn period_from(words: &[Glued], from: usize) -> Option<usize> {
    let mut in_pseudo = false;
    (from..words.len()).find(|&i| {
        in_pseudo ^= words[i].text.matches("==").count() % 2 == 1;
        !in_pseudo && words[i].text.ends_with('.')
    })
}

/// The COPY which begins at a word, and its last word.
fn copy_at(words: &[Glued], i: usize, last: usize) -> (Left, usize) {
    let named = words[i + 1].text.ends_with('.');
    let library = words.get(i + 2).filter(|w| !named && (w.is("OF") || w.is("IN"))).and_then(|_| words.get(i + 3)).filter(|w| w.is_name());
    let left = Left {
        kind: LeftKind::Copy,
        text: joined(&words[i..=last]),
        name: words[i + 1].name(),
        library: library.map(Glued::name),
        start: words[i].start.clone(),
        end: words[last].end.clone(),
    };
    (left, last)
}

fn joined(words: &[Glued]) -> String {
    words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ")
}

/// The COPY statements in the text of a block: a word COPY, the name of a copybook, and a period with a space or the end of the line behind
/// it, at once or after a phrase of COPY. COPY is a word of the block else, as in LOB COPY or for a table of this name. A COPY in the
/// REPLACING of another one is none.
pub fn copies_left_in_block(block: &Tree) -> Vec<Left> {
    copies_in(&glued(block.tokens_after_preprocessing()))
}

/// The last word of the COPY statement at a word: that with its period, at once behind the name or behind a phrase of COPY.
fn end_of_copy(words: &[Glued], i: usize) -> Option<usize> {
    const PHRASES: [&str; 8] = ["OF", "IN", "SUPPRESS", "REPLACING", "PREFIXING", "SUFFIXING", "JOINING", "DISJOINING"];
    let name = words.get(i + 1).filter(|w| words[i].is("COPY") && w.is_name())?;
    match words.get(i + 2) {
        _ if name.text.ends_with('.') => Some(i + 1),
        Some(w) if w.text == "." => Some(i + 2),
        Some(w) if PHRASES.iter().any(|p| w.is(p)) => period_from(words, i + 3),
        _ => None,
    }
}

fn copies_in(words: &[Glued]) -> Vec<Left> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < words.len() {
        if let Some(last) = end_of_copy(words, i) {
            let (left, last) = copy_at(words, i, last);
            out.push(left);
            i = last;
        }
        i += 1;
    }
    out
}

/// The first of [`copies_left_in_block`], with the place of its word COPY, as the block can begin lines before it.
pub fn copy_left_in_block(block: &Tree) -> Option<(String, Position)> {
    copies_left_in_block(block).into_iter().next().map(|c| (c.text, c.start.start().clone()))
}

/// The COPY, REPLACE and EXEC SQL INCLUDE statements which the grammar left as words, in the order of the text: in text which it skips, as
/// `88 X COPY M.`, or in no node of their own, as a REPLACE before an FD. Not in a block ([`copies_left_in_block`]), in a statement which
/// has a node, in comment text, nor in the REPLACING of another COPY. COPY RESOURCE of ACUCOBOL-GT brings in no text, and REPLACE OFF alone
/// changes nothing.
pub fn left_as_words(tree: &Rc<Tree>) -> Vec<Left> {
    fn collect(node: &Tree, out: &mut Vec<TokenRef>) {
        out.extend(node.token().cloned());
        node.with_children(|children| {
            for c in children {
                let has_own = c.is_applied() || is_block(c) || is_comment_text(c) || matches!(c.name(), Some("copyStatement" | "replaceStatement" | "directive"));
                match has_own {
                    // Its words are its own; those before it do not go on behind it.
                    true => out.extend(c.raw_end_token().map(|t| t.with_tags(&[Tag::COMMENT]))),
                    false => collect(c, out),
                }
            }
        });
    }
    let mut tokens = Vec::new();
    collect(tree, &mut tokens);
    statements_in(&glued(tokens), &|_| false, false)
}

/// Every COPY, REPLACE and EXEC SQL INCLUDE in the text of a source, in its order, however the parser took it. `entries` are the tokens of
/// comment-entries: a COPY there is one where `takes_copy_there`, by the page of the dialect, and an INCLUDE always is, as `SqlInclude` does it:
/// no page of a precompiler tells. A COPY in a block from EXEC to END-EXEC needs its period ([`copies_left_in_block`]); an INCLUDE behind a
/// block without its END-EXEC is one all the same. COPY RESOURCE of ACUCOBOL-GT brings in no text.
pub fn written_in(tokens: &[TokenRef], entries: &HashSet<*const Token>, takes_copy_there: bool) -> Vec<Left> {
    // Most sources have none, and they can be long.
    if !tokens.iter().any(|t| ["COPY", "INCLUDE", "REPLACE"].iter().any(|w| t.text().eq_ignore_ascii_case(w))) {
        return Vec::new();
    }
    statements_in(&glued(tokens.iter().cloned()), &|w| entries.contains(&Rc::as_ptr(&w.start)), takes_copy_there)
}

fn statements_in(words: &[Glued], is_in_entry: &dyn Fn(&Glued) -> bool, takes_copy_there: bool) -> Vec<Left> {
    let is = |i: usize, all: &[&str]| words.get(i).is_some_and(|w| all.iter().any(|a| w.is(a)));
    let left = |kind, i: usize, last: usize, name: String| Left { kind, text: joined(&words[i..=last]), name, library: None, start: words[i].start.clone(), end: words[last].end.clone() };
    let mut out = Vec::new();
    let mut in_block = false;
    let mut i = 0;
    while i < words.len() {
        let in_entry = is_in_entry(&words[i]);
        let is_exec = is(i, &["EXEC", "EXECUTE"]);
        if is_exec && is(i + 1, &["SQL"]) && is(i + 2, &["INCLUDE"]) && words.get(i + 3).is_some_and(Glued::is_name) {
            let last = if is(i + 4, &["END-EXEC", "END-EXEC."]) { i + 4 } else { i + 3 };
            out.push(left(LeftKind::Include, i, last, words[i + 3].name()));
            (i, in_block) = (last, false);
        } else if is(i, &["COPY"]) && words.get(i + 1).is_some_and(Glued::is_name) && !is(i + 1, &["RESOURCE"]) {
            let end = end_of_copy(words, i);
            // Elsewhere COPY is a reserved word, so one which goes on otherwise is a statement with a mistake.
            if let Some(last) = end.or((!in_block && !in_entry).then_some(i + 1)).filter(|_| !in_entry || takes_copy_there) {
                out.push(copy_at(words, i, last).0);
                i = last;
            }
        } else if in_entry {
            // Text.
        } else if is_exec && is(i + 1, &["SQL", "CICS", "DLI", "ORACLE", "TOOLS", "IAF", "HTML"]) {
            (i, in_block) = (i + 1, true);
        } else if in_block {
            in_block = !is(i, &["END-EXEC", "END-EXEC."]);
        } else if is(i, &["REPLACE"]) && !is(i + 1, &["OFF", "OFF."]) {
            // Its operands are text, in which a COPY is none.
            let has_operand = |k: usize| words.get(k).is_some_and(|w| w.text.starts_with("=="));
            let operand = has_operand(i + 1) || is(i + 1, &["ALSO", "LEADING", "TRAILING"]) && (has_operand(i + 2) || has_operand(i + 3));
            let last = period_from(words, i + 1).filter(|_| operand).unwrap_or(i);
            out.push(left(LeftKind::Replace, i, last, String::new()));
            i = last;
        }
        i += 1;
    }
    out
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
