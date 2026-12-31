//! Which text of a program Pro*COBOL does not read, or reads otherwise than the compiler: that of COPY, of its REPLACING and of
//! REPLACE. The one answer for the blocks of EXEC SQL (cobaltite_parser) and for the entries of data items (cobaltite_semantics).

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::data::{Position, Report, SourceLine, Tag, TokenRef};
use cobaltite_core::trees::{copy_left_in_block, ReplacedText, Tree};

/// Whether a token has its place in a copybook of COPY, `-INC` or `++INCLUDE`, not in a member of EXEC SQL INCLUDE.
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

fn is_word(t: &TokenRef) -> bool {
    t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && !t.text().trim().is_empty()
}

/// The words of a node after the preprocessing, without comments.
fn words(node: &Tree) -> Vec<TokenRef> {
    node.tokens_after_preprocessing().into_iter().filter(is_word).collect()
}

/// The COPY and REPLACE statements of the source which were done, and what the latter changed. A word which REPLACING or REPLACE writes
/// has its place in the statement.
///
/// Pro*COBOL reads neither a copybook nor REPLACING: "Copy statements are not parsed by Pro*COBOL" (Programmer's Guide 26, 2.2.8,
/// GUID-0499C071). Whether it carries out REPLACE is told nowhere: the point USR013. A REPLACE statement of a copybook it does not see.
#[derive(Clone, Debug, Default)]
pub struct SourceStatements {
    copies: Places,
    replaces: Places,
    /// Where the words of each node are among those of the program, if a REPLACE changed anything: the first, and the one behind the last.
    words: HashMap<*const Tree, (usize, usize)>,
    changes: Vec<Change>,
    /// The words before SECTION and DIVISION, with which the entries before them end.
    headers: Vec<usize>,
}

/// Text which REPLACE took or changed, by the words of the program: before which one of those which are there now it stood, and how many
/// are there in its place.
#[derive(Clone, Debug)]
pub struct Change {
    pub at: usize,
    written: usize,
    /// What was there, word by word in capitals, a literal as one word.
    pub taken: Vec<String>,
    /// What is there now.
    pub gives: Vec<String>,
    after_period: bool,
    start: Position,
    /// The REPLACE statement, if it is in a copybook of COPY.
    of_copybook: Option<Position>,
}

impl Change {
    /// The level-numbers of the entries which begin in the text.
    pub fn levels(&self) -> Vec<u32> {
        let mut begins = self.after_period;
        let mut found = Vec::new();
        for word in &self.taken {
            let is_number = word.len() <= 2 && word.chars().all(|c| c.is_ascii_digit());
            found.extend(word.parse::<u32>().ok().filter(|_| begins && is_number));
            begins = word.ends_with('.');
        }
        found
    }

    /// Whether the text taken is a VALUE clause or a value in one: `VALUE 1`, `VALUE IS "A"`, or a word where one is.
    fn takes_value(&self, is_in_value: bool) -> bool {
        let words: Vec<&str> = self.taken.iter().map(|w| w.trim_end_matches('.')).filter(|w| !w.is_empty()).collect();
        let begins = words.first().is_some_and(|w| matches!(*w, "VALUE" | "VALUES"));
        let rest = words.iter().skip(usize::from(begins)).filter(|w| !matches!(**w, "IS" | "ARE")).count();
        (begins || is_in_value) && rest <= 1
    }

    /// The change as an [`Unread`] of its own.
    pub fn unread(&self) -> Unread {
        let how = if self.of_copybook.is_some() { How::ByCopybook } else { How::Rewritten };
        Unread { how, statement: Some(self.start.clone()), word: self.of_copybook.clone(), replace: None, is_of_entries: true }
    }
}

/// The words of a text in capitals, a literal as one.
fn split(text: &str) -> Vec<String> {
    let (mut found, mut word, mut quote) = (Vec::new(), String::new(), None);
    for c in text.chars() {
        match quote {
            None if c.is_whitespace() => found.extend((!word.is_empty()).then(|| std::mem::take(&mut word))),
            None => {
                quote = Some(c).filter(|c| matches!(c, '"' | '\''));
                word.extend(c.to_uppercase());
            }
            Some(q) => {
                quote = Some(q).filter(|_| c != q);
                word.push(c);
            }
        }
    }
    found.extend((!word.is_empty()).then_some(word));
    found
}

/// Where a word of the program is, also where it is one of a member which is there twice.
fn key(t: &TokenRef) -> (Option<Rc<str>>, i32, *const cobaltite_core::data::Replaced) {
    (t.start().resource().cloned(), t.start().position_in_file, t.replaced().map_or(std::ptr::null(), Rc::as_ptr))
}

impl SourceStatements {
    pub fn of(tree: &Rc<Tree>) -> SourceStatements {
        let done = |name: &str| all_below(tree, name).into_iter().filter(|c| c.is_applied()).collect::<Vec<_>>();
        let places = |statements: &[Rc<Tree>]| {
            let mut found = Places::default();
            for statement in statements {
                if let (Some(start), Some(end)) = (statement.start_position(), statement.end_position()) {
                    found.entry(start.resource().cloned()).or_default().push((start.position_in_file, end.position_in_file, start));
                }
            }
            found
        };
        let replaces = done("replaceStatement");
        let mut found = SourceStatements { copies: places(&done("copyStatement")), replaces: places(&replaces), ..SourceStatements::default() };
        found.note_changes(tree, &replaces);
        found
    }

    /// Finds the changes of these statements among the words of the program. Text of a copybook is none of the program.
    fn note_changes(&mut self, tree: &Rc<Tree>, replaces: &[Rc<Tree>]) {
        fn walk(node: &Rc<Tree>, words: &mut Vec<TokenRef>, nodes: &mut HashMap<*const Tree, (usize, usize)>) {
            words.extend(node.token().filter(|t| is_word(t)).cloned());
            let from = words.len();
            node.children().iter().filter(|c| !c.is_applied()).for_each(|c| walk(c, words, nodes));
            if node.is_node() {
                nodes.insert(Rc::as_ptr(node), (from, words.len()));
            }
        }
        let all: Vec<(&Rc<Tree>, ReplacedText)> = replaces.iter().flat_map(|r| r.replaced().into_iter().map(move |t| (r, t))).filter(|(_, t)| !t.is_copied).collect();
        if all.is_empty() {
            return;
        }
        let mut words = Vec::new();
        walk(tree, &mut words, &mut self.words);
        let is_header = |w: &[TokenRef]| ["SECTION", "DIVISION"].iter().any(|h| w[1].text().eq_ignore_ascii_case(h)) && !w[0].text().eq_ignore_ascii_case("DECLARE");
        self.headers = words.windows(2).enumerate().filter(|(_, w)| is_header(w)).map(|(i, _)| i).collect();
        let places: HashMap<_, usize> = words.iter().enumerate().map(|(i, t)| (key(t), i)).collect();
        for (statement, text) in all {
            let before = text.before.as_ref().map_or(Some(0), |t| places.get(&key(t)).map(|i| i + 1));
            // A word which is in no node of the tree: the program was not parsed whole, and is refused for that.
            let Some(before) = before else { continue };
            let of_copybook = statement.start_token().filter(has_place_in_copybook).map(|t| t.start().clone());
            self.changes.push(Change {
                at: before + text.written_since,
                written: text.written,
                taken: split(&text.text),
                gives: split(&text.gives),
                after_period: text.after_period,
                start: text.start,
                of_copybook,
            });
        }
        self.changes.sort_by_key(|c| c.at);
    }

    /// All that REPLACE changed in the text of the program, in its order.
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// Where the words of a node are: the first, and the one behind the last. None if REPLACE changed nothing in the program.
    pub fn words_of(&self, node: &Rc<Tree>) -> Option<(usize, usize)> {
        self.words.get(&Rc::as_ptr(node)).copied()
    }

    /// The first header of a section or division from this word on.
    pub fn next_header(&self, from: usize) -> Option<usize> {
        self.headers.iter().copied().find(|h| *h >= from)
    }

    /// The changes in a node: before its first word there is none of it.
    pub fn changes_in(&self, node: &Rc<Tree>) -> impl Iterator<Item = &Change> {
        let (from, to) = self.words_of(node).unwrap_or_default();
        self.changes.iter().filter(move |c| if c.written == 0 { from < c.at && c.at < to } else { c.at < to && c.at + c.written > from })
    }

    /// Whether a token is of a copybook of COPY or written over such text. A word of a REPLACE statement of a copybook which stands in
    /// the text of the program is none.
    fn is_copied(&self, t: &TokenRef) -> bool {
        t.has_tag(Tag::OVER_COPYBOOK) || has_place_in_copybook(t) && around(&self.replaces, t).is_none()
    }

    /// The start of the COPY statement whose REPLACING wrote the token.
    fn around(&self, t: &TokenRef) -> Option<&Position> {
        around(&self.copies, t)
    }

    /// Whether an entry or a clause begins with a word of a copybook of COPY or of REPLACING, so that Pro*COBOL reads nothing of its
    /// beginning.
    pub fn begin(&self, node: &Tree) -> bool {
        node.start_token().is_some_and(|t| self.is_copied(&t) || self.around(&t).is_some())
    }

    /// What Pro*COBOL does not read of an entry or a block, if there is anything. A COPY statement between two entries is below neither.
    pub fn unread(&self, entry: &Rc<Tree>) -> Option<Unread> {
        let words = words(entry);
        let unread: Vec<&TokenRef> = words.iter().filter(|t| self.is_copied(t) || self.around(t).is_some()).collect();
        let Some(&first) = unread.first() else {
            // An empty copybook, or one with comments only.
            let statement = all_below(entry, "copyStatement").into_iter().find(|c| c.is_applied())?.start_position()?;
            return Some(Unread { how: How::Goes, statement: Some(statement), word: None, replace: None, is_of_entries: false });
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
        Some(Unread { how, statement, word, replace, is_of_entries: false })
    }

    /// How REPLACE changes the text of an entry or a block which stands in the program or in a member, if it does: it writes a word or
    /// a part of one, or takes one away behind the first. One for the statements of the program and one for those of copybooks. The
    /// place is that of the first word which stands there so, else of the first word in REPLACE.
    pub fn rewritten(&self, entry: &Rc<Tree>) -> Vec<Unread> {
        self.rewritten_where(entry, &|_| true)
    }

    /// The same without what only changes the VALUE clause.
    pub fn rewritten_but_value(&self, entry: &Rc<Tree>) -> Vec<Unread> {
        let values: Vec<(usize, usize)> = all_below(entry, "valueClause").iter().filter_map(|v| self.words_of(v)).collect();
        self.rewritten_where(entry, &|c| {
            let is_written_there = c.gives.iter().all(|w| w == ".") || values.iter().any(|(from, to)| *from <= c.at && c.at + c.written <= *to);
            !(is_written_there && c.takes_value(values.iter().any(|(from, to)| *from < c.at && c.at < *to)))
        })
    }

    fn rewritten_where(&self, entry: &Rc<Tree>, counts: &dyn Fn(&Change) -> bool) -> Vec<Unread> {
        let mut found: Vec<Unread> = Vec::new();
        for change in self.changes_in(entry).filter(|c| counts(c)) {
            let mut unread = Unread { is_of_entries: false, ..change.unread() };
            if found.iter().any(|u| u.how == unread.how) {
                continue;
            }
            let words = words(entry);
            unread.statement = words.iter().find(|t| around(&self.replaces, t).is_none()).or(words.first()).map(|t| t.start().clone()).or(unread.statement);
            found.push(unread);
        }
        found
    }
}

fn tokens_of_value(entry: &Rc<Tree>) -> Vec<TokenRef> {
    all_below(entry, "valueClause").iter().flat_map(|v| v.tokens_after_preprocessing()).collect()
}

/// What Pro*COBOL does not read of an entry or a block ([`SourceStatements::unread`]), or perhaps reads otherwise.
pub struct Unread {
    pub how: How,
    /// The COPY statement in the program or in a member of EXEC SQL INCLUDE. None if REPLACE wrote the whole entry over a copybook.
    /// For [`How::Rewritten`] and [`How::ByCopybook`] the entry, or where the text was which made entries of it.
    statement: Option<Position>,
    /// The first word of the entry which is of a copybook. For [`How::ByCopybook`] the REPLACE statement.
    word: Option<Position>,
    /// The first word which REPLACE wrote over a copybook: its place in the REPLACE statement.
    replace: Option<Position>,
    /// Whether REPLACE changes which entries there are, and not the entry itself.
    pub is_of_entries: bool,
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
    /// The same by a REPLACE statement of a copybook of COPY, which Pro*COBOL does not see.
    ByCopybook,
}

impl Unread {
    /// `the COPY at a.cbl: line 6 (M.cpy: line 1)`; for [`How::Rewritten`] the line of the entry, for
    /// [`How::ByCopybook`] with the REPLACE statement.
    pub fn place(&self) -> String {
        let word = self.word.as_ref().map(|w| format!(" ({})", line_of(w))).unwrap_or_default();
        match &self.statement {
            Some(s) if self.how == How::Rewritten => line_of(s),
            Some(s) if self.how == How::ByCopybook => format!("{}, by a REPLACE statement of a copybook of COPY{word}", line_of(s)),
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
pub fn blocks_not_read(tree: &Rc<Tree>, told: &[(Option<&str>, i32)]) -> Option<Report> {
    let statements = SourceStatements::of(tree);
    let is_told = |t: &TokenRef| told.contains(&(t.start().resource_name(), t.start().linenumber));
    let mut found: Vec<(String, bool, Option<SourceLine>)> = Vec::new();
    for block in blocks(tree) {
        let by_copybook = || statements.rewritten(&block).into_iter().find(|u| u.how == How::ByCopybook);
        let line = block.start_position().map(|p| p.line_of_file());
        let at = || block.start_position().map(|p| line_of(&p)).unwrap_or_default();
        let Some(unread) = statements.unread(&block).or_else(by_copybook) else {
            // One which was not done: without preprocessing, or its copybook is missing.
            found.extend(copy_left_in_block(&block).map(|(copy, _)| (format!("EXEC SQL at {} with {copy} in it", at()), false, line)));
            continue;
        };
        let words = words(&block);
        // Where REPLACE wrote over the line, no word of the block may have its place there.
        if words.iter().any(is_told) || !told.is_empty() && unread.replace.is_some() {
            continue;
        }
        let kind = words.iter().take(2).map(|t| t.text().to_uppercase()).collect::<Vec<_>>().join(" ");
        let what = match unread.how {
            How::Copied => format!("{kind} in the text of a copybook of COPY ({})", unread.copied_word()),
            How::Written => format!("{kind} written by {}", unread.place()),
            How::ByCopybook | How::Rewritten => format!("{kind}, changed at {}", unread.place()),
            How::Partly | How::Goes => format!("{kind} at {}, which is partly in {}", at(), unread.place()),
        };
        found.push((what, unread.how == How::ByCopybook, line));
    }
    let more = match found.len() {
        0 | 1 => String::new(),
        2 => " (and 1 more block)".to_string(),
        n => format!(" (and {} more blocks)", n - 1),
    };
    found.first().map(|(first, by_copybook, line)| Report { text: said_of_block(&format!("{first}{more}"), *by_copybook), line: line.clone() })
}

/// What to do where a REPLACE statement of a copybook changes the text of the program.
pub const AGAINST_REPLACE_OF_COPYBOOK: &str = "write REPLACE OFF in the program before it, and the text as it is to be";

/// Why a block of EXEC SQL is refused of which a part is of COPY, or changed by a REPLACE statement of a copybook; `what`: the block and
/// where that part is.
pub fn said_of_block(what: &str, by_copybook: bool) -> String {
    let (neither, remedy) = match by_copybook {
        true => ("so it does not see a REPLACE statement there", AGAINST_REPLACE_OF_COPYBOOK),
        false => ("neither the copybook nor REPLACING", "write the whole block, from EXEC to END-EXEC, in the program or in a member of EXEC SQL INCLUDE"),
    };
    format!(
        "not supported: {what}, which Pro*COBOL does not read: \"Copy statements are not parsed by Pro*COBOL\", {neither} (Programmer's Guide \
         26, 2.2.8, GUID-0499C071; 10.2, 2-10); {remedy}"
    )
}

/// Why a program for Db2 is refused which has a COPY statement between EXEC SQL and END-EXEC, done or not: the first one, and in how many
/// more blocks. A block which REPLACING of a COPY around it writes whole has none.
pub fn copy_in_blocks_of_db2(tree: &Rc<Tree>) -> Option<Report> {
    let copy_in = |block: &Rc<Tree>| all_below(block, "copyStatement").first().map(|c| c.program_text().split_whitespace().collect::<Vec<_>>().join(" ")).or_else(|| copy_left_in_block(block).map(|(copy, _)| copy));
    let found: Vec<(String, Option<Position>)> = all_below(tree, "execSQLStatement").iter().filter_map(|b| Some((copy_in(b)?, b.start_position()))).collect();
    let (copy, start) = found.first()?;
    let at = start.as_ref().map(line_of).unwrap_or_default();
    let more = match found.len() {
        1 => String::new(),
        n => format!(" (and in {} more)", n - 1),
    };
    let text = format!(
        "not supported: {copy} in the block of EXEC SQL at {at}{more}: between EXEC SQL and END-EXEC \"COBOL statements, such as COPY or REPLACE, are not allowed\" \
         (Db2 12 Application Programming and SQL Guide, SC27-8845-02, p. 289); write the text of the copybook in the block"
    );
    Some(Report { text, line: start.as_ref().map(|p| p.line_of_file()) })
}

/// The blocks which Pro*COBOL translates.
fn blocks(node: &Rc<Tree>) -> Vec<Rc<Tree>> {
    let is_of_oracle = |n: &Rc<Tree>| {
        let name = n.child_named("textName").filter(|_| n.is_node_named("execTextDataStatement")).map(|t| t.program_text().trim().to_uppercase());
        name.is_some_and(|t| matches!(t.as_str(), "ORACLE" | "TOOLS" | "IAF"))
    };
    node.children().iter().flat_map(|c| if c.is_node_named("execSQLStatement") || is_of_oracle(c) { vec![c.clone()] } else { blocks(c) }).collect()
}
