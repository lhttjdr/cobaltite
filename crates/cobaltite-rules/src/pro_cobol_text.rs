//! Which text of a program Pro*COBOL does not read, or reads otherwise than the compiler: that of COPY, of its REPLACING and of
//! REPLACE. The one answer for the blocks of EXEC SQL (cobaltite_parser) and for the entries of data items (cobaltite_semantics).

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::data::{Position, Tag, TokenRef};
use cobaltite_core::trees::Tree;

/// Whether a token is of a copybook of COPY, `-INC` or `++INCLUDE`, not of a member of EXEC SQL INCLUDE, or written over such text.
pub fn is_copied(t: &TokenRef) -> bool {
    has_place_in_copybook(t) || t.has_tag(Tag::OVER_COPYBOOK)
}

/// The same without the words which REPLACE or REPLACING wrote: their place is that of the operand.
fn has_place_in_copybook(t: &TokenRef) -> bool {
    t.replaced().is_some_and(|r| r.copybook().is_some())
}

/// Where statements begin and end in a file, and their start, by file.
type Places = HashMap<Option<Rc<str>>, Vec<(i32, i32, Position)>>;

/// The statement in whose text the token has its place. The last token of a statement is its period, so the end does not count.
fn around<'a>(places: &'a Places, t: &TokenRef) -> Option<&'a Position> {
    let at = t.start();
    let of_file = places.get(&at.resource().cloned())?;
    of_file.iter().find(|(start, end, _)| (*start..*end).contains(&at.position_in_file)).map(|c| &c.2)
}

/// The nodes of this name below another one, but for those in one of them.
fn all_below(node: &Rc<Tree>, name: &str) -> Vec<Rc<Tree>> {
    node.children().iter().flat_map(|c| if c.is_node_named(name) { vec![c.clone()] } else { all_below(c, name) }).collect()
}

/// The words of a node after the preprocessing, without comments.
fn words(node: &Tree) -> Vec<TokenRef> {
    let is_text = |t: &TokenRef| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && !t.text().trim().is_empty();
    node.tokens_after_preprocessing().into_iter().filter(is_text).collect()
}

/// The COPY and REPLACE statements of the source which were done. A word which REPLACING or REPLACE writes has its place in the
/// statement.
///
/// Pro*COBOL reads neither a copybook nor REPLACING: "Copy statements are not parsed by Pro*COBOL" (Programmer's Guide 26, 2.2.8,
/// GUID-0499C071). Whether it carries out REPLACE is told nowhere: the point USR013.
#[derive(Clone, Debug, Default)]
pub struct SourceStatements {
    copies: Places,
    replaces: Places,
}

impl SourceStatements {
    pub fn of(tree: &Rc<Tree>) -> SourceStatements {
        let places = |name: &str| {
            let mut found = Places::default();
            for statement in all_below(tree, name).into_iter().filter(|c| c.is_applied()) {
                if let (Some(start), Some(end)) = (statement.start_position(), statement.end_position()) {
                    found.entry(start.resource().cloned()).or_default().push((start.position_in_file, end.position_in_file, start));
                }
            }
            found
        };
        SourceStatements { copies: places("copyStatement"), replaces: places("replaceStatement") }
    }

    /// The start of the COPY statement whose REPLACING wrote the token.
    fn around(&self, t: &TokenRef) -> Option<&Position> {
        around(&self.copies, t)
    }

    /// Whether an entry or a clause begins with a word of a copybook of COPY or of REPLACING, so that Pro*COBOL reads nothing of its
    /// beginning.
    pub fn begin(&self, node: &Tree) -> bool {
        node.start_token().is_some_and(|t| is_copied(&t) || self.around(&t).is_some())
    }

    /// What Pro*COBOL does not read of an entry or a block, if there is anything. A COPY statement between two entries is below neither.
    pub fn unread(&self, entry: &Rc<Tree>) -> Option<Unread> {
        let words = words(entry);
        let unread: Vec<&TokenRef> = words.iter().filter(|t| is_copied(t) || self.around(t).is_some()).collect();
        let Some(&first) = unread.first() else {
            // An empty copybook, or one with comments only.
            let statement = all_below(entry, "copyStatement").into_iter().find(|c| c.is_applied())?.start_position()?;
            return Some(Unread { how: How::Goes, statement: Some(statement), word: None, replace: None });
        };
        // The statement in the program or in a member, not one in a copybook.
        let outermost = |t: &TokenRef| std::iter::successors(t.replaced(), |r| r.context.as_ref()).filter(|r| !r.by_precompiler).last().map(|r| r.start.clone());
        let below = || all_below(entry, "copyStatement").into_iter().find(|c| c.is_applied())?.start_position();
        let word = unread.iter().find(|t| has_place_in_copybook(t));
        let statement = outermost(first).or_else(|| self.around(first).cloned()).or_else(|| outermost(word?)).or_else(below);
        let word = word.map(|t| t.start().clone());
        let replace = unread.iter().find(|t| !has_place_in_copybook(t) && self.around(t).is_none()).map(|t| t.start().clone());
        let values = tokens_of_value(entry);
        let is_value = |t: &TokenRef| values.iter().any(|v| Rc::ptr_eq(v, t));
        let is_end = |t: &TokenRef| t.text() == "." && words.last().is_some_and(|l| Rc::ptr_eq(l, t));
        let how = match (self.begin(entry), has_place_in_copybook(first) || self.around(first).is_none()) {
            (true, true) => How::Copied,
            (true, false) => How::Written,
            _ if unread.iter().all(|t| is_value(t) || is_end(t)) => How::Goes,
            _ => How::Partly,
        };
        Some(Unread { how, statement, word, replace })
    }

    /// An entry of the program or of a member of which REPLACE changes the text: it writes a word or a part of one, or takes one away
    /// behind the first. Its place is that of its first word which stands there so, else that of the first word in REPLACE.
    pub fn rewritten(&self, entry: &Rc<Tree>) -> Option<Unread> {
        self.rewritten_where(entry, &|_| true)
    }

    /// The same without the words of the VALUE clause.
    pub fn rewritten_but_value(&self, entry: &Rc<Tree>) -> Option<Unread> {
        let values = tokens_of_value(entry);
        self.rewritten_where(entry, &|t| !values.iter().any(|v| Rc::ptr_eq(v, t)))
    }

    fn rewritten_where(&self, entry: &Rc<Tree>, counts: &dyn Fn(&TokenRef) -> bool) -> Option<Unread> {
        let words: Vec<TokenRef> = words(entry).into_iter().filter(|t| !is_copied(t) && self.around(t).is_none()).collect();
        let is_written = |t: &TokenRef| around(&self.replaces, t).is_some();
        let is_changed = |(i, t): (usize, &TokenRef)| is_written(t) || t.has_tag(Tag::PARTLY_REPLACED) || i > 0 && t.has_tag(Tag::AFTER_REMOVED);
        if !words.iter().enumerate().any(|(i, t)| counts(t) && is_changed((i, t))) {
            return None;
        }
        let place = words.iter().find(|t| !is_written(t)).or(words.first())?;
        Some(Unread { how: How::Rewritten, statement: Some(place.start().clone()), word: None, replace: None })
    }
}

fn tokens_of_value(entry: &Rc<Tree>) -> Vec<TokenRef> {
    all_below(entry, "valueClause").iter().flat_map(|v| v.tokens_after_preprocessing()).collect()
}

/// What Pro*COBOL does not read of an entry or a block ([`SourceStatements::unread`]), or perhaps reads otherwise.
pub struct Unread {
    pub how: How,
    /// The COPY statement in the program or in a member of EXEC SQL INCLUDE. None if REPLACE wrote the whole entry over a copybook.
    /// For [`How::Rewritten`] the entry.
    statement: Option<Position>,
    /// The first word of the entry which is of a copybook.
    word: Option<Position>,
    /// The first word which REPLACE wrote over a copybook: its place in the REPLACE statement.
    replace: Option<Position>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// It begins in the copybook.
    Copied,
    /// It begins with words of REPLACING.
    Written,
    /// It begins in the program, and a word of its description is not there: of PICTURE, USAGE, OCCURS and the like.
    Partly,
    /// Level, name and description are in the program. Of the COPY are only its VALUE clause, its period, or nothing at all.
    Goes,
    /// It is in the program, and REPLACE changes its text there.
    Rewritten,
}

impl Unread {
    /// `the COPY at a.cbl: line 6 (M.cpy: line 1)`; for [`How::Rewritten`] the line of the entry.
    pub fn place(&self) -> String {
        let word = self.word.as_ref().map(|w| format!(" ({})", line_of(w))).unwrap_or_default();
        match &self.statement {
            Some(s) if self.how == How::Rewritten => line_of(s),
            Some(s) => format!("the COPY at {}{word}", line_of(s)),
            None => format!("a copybook of COPY ({})", self.copied_word()),
        }
    }

    /// `M.cpy: line 1`, or where REPLACE has the word which it wrote over the copybook.
    pub fn copied_word(&self) -> String {
        match (&self.word, &self.replace, &self.statement) {
            (Some(w), ..) => line_of(w),
            (None, Some(r), _) => format!("its text is replaced by REPLACE at {}", line_of(r)),
            (None, None, s) => s.as_ref().map(line_of).unwrap_or_default(),
        }
    }
}

/// `a.cbl: line 6`.
fn line_of(p: &Position) -> String {
    format!("{}line {}", p.resource_name().map(|r| format!("{r}: ")).unwrap_or_default(), p.linenumber)
}

/// Why the blocks of EXEC SQL (or ORACLE, TOOLS, IAF) are refused of which Pro*COBOL does not read each word, from `EXEC` to
/// `END-EXEC`: the first of them, and how many more. `told`: the lines of copybooks where a block begins, by file and number, which are
/// refused already ([`crate::oracle::EXEC_IN_COPYBOOK`]).
///
/// "Copy statements are not parsed by Pro*COBOL" (Programmer's Guide 26, 2.2.8, GUID-0499C071): that holds for the words of a
/// REPLACING in the program too. That it might translate a block inside the pseudo-text is told nowhere.
pub fn blocks_not_read(tree: &Rc<Tree>, told: &[(Option<&str>, i32)]) -> Option<String> {
    let statements = SourceStatements::of(tree);
    let is_told = |t: &TokenRef| told.contains(&(t.start().resource_name(), t.start().linenumber));
    let mut found = Vec::new();
    for block in blocks(tree) {
        let Some(unread) = statements.unread(&block) else { continue };
        let words = words(&block);
        // Where REPLACE wrote over the line, no word of the block may have its place there.
        if words.iter().any(is_told) || !told.is_empty() && unread.replace.is_some() {
            continue;
        }
        let kind = words.iter().take(2).map(|t| t.text().to_uppercase()).collect::<Vec<_>>().join(" ");
        let at = || block.start_position().map(|p| line_of(&p)).unwrap_or_default();
        found.push(match unread.how {
            How::Copied => format!("{kind} in the text of a copybook of COPY ({})", unread.copied_word()),
            How::Written => format!("{kind} written by {}", unread.place()),
            How::Partly | How::Goes | How::Rewritten => format!("{kind} at {}, which is partly in {}", at(), unread.place()),
        });
    }
    let more = match found.len() {
        0 | 1 => String::new(),
        2 => " (and 1 more block)".to_string(),
        n => format!(" (and {} more blocks)", n - 1),
    };
    found.first().map(|first| said_of_block(&format!("{first}{more}")))
}

/// Why a block of EXEC SQL is refused of which a part is of COPY; `what`: the block and where that part is.
pub fn said_of_block(what: &str) -> String {
    format!(
        "not supported: {what}, which Pro*COBOL does not read: \"Copy statements are not parsed by Pro*COBOL\", neither the copybook nor \
         REPLACING (Programmer's Guide 26, 2.2.8, GUID-0499C071; 10.2, 2-10); write the whole block, from EXEC to END-EXEC, in the program or in a \
         member of EXEC SQL INCLUDE"
    )
}

/// The blocks which Pro*COBOL translates.
fn blocks(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let is_of_oracle = |n: &Rc<Tree>| {
        let name = n.child_named("textName").filter(|_| n.is_node_named("execTextDataStatement")).map(|t| t.program_text().trim().to_uppercase());
        name.is_some_and(|t| matches!(t.as_str(), "ORACLE" | "TOOLS" | "IAF"))
    };
    node.children().iter().flat_map(|c| if c.is_node_named("execSQLStatement") || is_of_oracle(c) { vec![c.clone()] } else { blocks(c) }).collect()
}
