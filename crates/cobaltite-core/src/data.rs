//! Core data model: positions, tokens, tags and markers.
//!
//! Mirrors `koopa.core.data` from the Java implementation.

use std::any::Any;
use std::cell::Cell;
use std::cmp::Ordering;
use std::fmt;
use std::rc::Rc;
use std::sync::atomic::AtomicU32;

use crate::trees::Tree;

// ---------------------------------------------------------------------------
// Position / Range
// ---------------------------------------------------------------------------

/// What comes after a character: the columns to the left of it, and the
/// character, to the columns to the left of the next one.
pub type ColumnRule = Rc<dyn Fn(i32, char) -> i32>;

/// Where positions are: the resource, and the columns of the line if these differ from the
/// positions of their characters. Shared in an `Rc` by the positions which are there; without it a
/// `Position` takes 48 bytes, with it 24.
#[derive(Debug)]
struct Place {
    resource: Option<Rc<str>>,
    /// The columns of the characters of the line. Only there if these differ
    /// from their positions.
    columns: Option<Rc<[i32]>>,
    /// The positions in the line of the tabs which were padded with spaces to their stops, so that a
    /// tab is known also where it became one space ([`Position::is_tab`]).
    tabs: Option<Rc<[i32]>>,
}

/// A position in a resource. All counters are 1-based, and counted in
/// characters (not bytes). See also [`Position::column`].
#[derive(Clone, Debug)]
pub struct Position {
    place: Option<Rc<Place>>,
    pub position_in_file: i32,
    pub linenumber: i32,
    pub position_in_line: i32,
}

/// A line: its file, as the tokens have it, and its number.
pub type SourceLine = (Option<String>, i32);

/// What the reading of a source has to tell: something in it is refused, unclear, missing or not done. The text of the program behind it may be
/// another than that of the tree (design/program-structure.md, "Text skipped in a data entry").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub text: String,
    /// `None`: no line is known, so it counts for the whole source.
    pub line: Option<SourceLine>,
}

impl Report {
    pub fn at(start: &Position, text: String) -> Report {
        Report { text, line: Some(start.line_of_file()) }
    }
}

impl Position {
    pub const fn zero() -> Position {
        Position { place: None, position_in_file: 0, linenumber: 0, position_in_line: 0 }
    }

    pub fn new(
        resource: Option<Rc<str>>,
        position_in_file: i32,
        linenumber: i32,
        position_in_line: i32,
    ) -> Position {
        let place = resource.map(|resource| Rc::new(Place { resource: Some(resource), columns: None, tabs: None }));
        Position { place, position_in_file, linenumber, position_in_line }
    }

    /// The column, from 1, at which the character shows. Unlike
    /// `position_in_line` this takes the width of tabs into account. A tab
    /// counts as being in the first of its columns.
    ///
    /// Past the end of the line, where no character is, each further place takes one column after
    /// the last one the line has: the columns of a line end with that of the place after its last
    /// character ([`tokens::with_tab_stops`], `LineSplitter`). So `offset_by(1)` of the last
    /// character of a line with tabs or characters of more than one column is the column after it,
    /// and not its place in the line, as it was before T0218 (the end of a literal continued in
    /// fixed format, 72 + 1 minus that column, `spaces_after` of the semantics).
    pub fn column(&self) -> i32 {
        let Some(columns) = self.place.as_ref().and_then(|p| p.columns.as_ref()) else { return self.position_in_line };
        let Ok(i) = usize::try_from(self.position_in_line - 1) else { return self.position_in_line };
        match (columns.get(i), columns.last()) {
            (Some(c), _) => *c,
            (None, Some(last)) => last + i32::try_from(i + 1 - columns.len()).unwrap_or(i32::MAX - last),
            (None, None) => self.position_in_line,
        }
    }

    /// Whether this is the place of a tab which was padded with spaces to its stop
    /// ([`tokens::with_tab_stops`]): each of its spaces starts there, also where it is only one.
    pub fn is_tab(&self) -> bool {
        self.place.as_ref().and_then(|p| p.tabs.as_ref()).is_some_and(|t| t.contains(&self.position_in_line))
    }

    pub(crate) fn with_columns(self, columns: &Option<Rc<[i32]>>) -> Position {
        if columns.is_none() && self.place.as_ref().is_none_or(|p| p.columns.is_none()) {
            return self;
        }
        let resource = self.resource().cloned();
        let place = if resource.is_none() && columns.is_none() {
            None
        } else {
            let tabs = self.place.as_ref().and_then(|p| p.tabs.clone());
            Some(Rc::new(Place { resource, columns: columns.clone(), tabs }))
        };
        Position { place, ..self }
    }

    /// The same position, in the same place as this one: used when many positions are given the
    /// same columns, as the characters of a line with tabs are.
    fn with_place(mut self, place: &Rc<Place>) -> Position {
        self.place = Some(place.clone());
        self
    }

    pub fn line_of_file(&self) -> SourceLine {
        (self.resource_name().map(str::to_string), self.linenumber)
    }

    pub fn resource_name(&self) -> Option<&str> {
        self.resource().map(|r| &**r)
    }

    pub fn resource(&self) -> Option<&Rc<str>> {
        self.place.as_ref().and_then(|p| p.resource.as_ref())
    }

    pub fn offset_by(&self, offset: i32) -> Position {
        Position {
            place: self.place.clone(),
            position_in_file: self.position_in_file + offset,
            linenumber: self.linenumber,
            position_in_line: self.position_in_line + offset,
        }
    }
}

impl PartialEq for Position {
    fn eq(&self, other: &Self) -> bool {
        if let Some(r) = self.resource() {
            if other.resource_name() != Some(&**r) {
                return false;
            }
        }
        self.position_in_file == other.position_in_file
    }
}

impl PartialOrd for Position {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.position_in_file.cmp(&other.position_in_file))
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = self.resource_name().map(crate::util::file_name).unwrap_or("");
        write!(f, "{}:{}:{}", prefix, self.linenumber, self.position_in_line)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

impl Range {
    pub fn new(start: Position, end: Position) -> Range {
        Range { start, end }
    }

    pub fn len(&self) -> i32 {
        self.end.position_in_file - self.start.position_in_file + 1
    }
}

// ---------------------------------------------------------------------------
// Tags
// ---------------------------------------------------------------------------

/// All token tags known to Koopa. In Java these were spread over several
/// enums (`AreaTag`, `SyntacticTag`, `IslandTag`, `CobolAreaTag`, `CobolTag`,
/// `SourceFormat`); here they live in one closed set so that a token's tags
/// fit in a single bit set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
#[allow(non_camel_case_types)]
pub enum Tag {
    // AreaTag
    PROGRAM_TEXT_AREA,
    COMMENT,
    SKIPPED,
    COMPILER_DIRECTIVE,
    // SyntacticTag
    STRING,
    NUMBER,
    WORD,
    SEPARATOR,
    WHITESPACE,
    END_OF_LINE,
    INCOMPLETE,
    // IslandTag
    LAND,
    WATER,
    // CobolAreaTag
    SEQUENCE_NUMBER_AREA,
    INDICATOR_AREA,
    IDENTIFICATION_AREA,
    // CobolTag
    SOURCE_FORMAT_DIRECTIVE,
    SOURCE_LISTING_DIRECTIVE,
    // SourceFormat
    FIXED,
    FREE,
    VARIABLE,
    TANDEM,
    // A continued alphanumeric literal ends at the end of the line, not at the right margin:
    // ALPHA-LIT-CONT"CR" of Micro Focus (GUID-134D0D5E of Visual COBOL 11.0).
    LINE_END_LITERALS,
    // The double-byte spaces, U+3000, of the line which CONVSPACE and NODBSPACE of Micro Focus would
    // convert to single-byte spaces, kept as they are in a source in UTF-8, where no page tells how many
    // (HRCDRHCDIR26, HRCDRHCDIR2J): `ProgramArea` refuses them where that number matters (T0218).
    KEPT_DOUBLE_BYTE_SPACES,
    // The rest of a COBOL word after what counts of it with IDENTIFIERLEN of Micro Focus (GUID-E0DE015B): it is
    // SKIPPED too, and no program text.
    CUT_OFF,
    // A word which REPLACE or REPLACING wrote over text of a copybook of COPY. Its place and `Replaced` can be those of the operand; Pro*COBOL does not read it, as it reads no copybook (Programmer's Guide 26, 2.2.8, GUID-0499C071).
    OVER_COPYBOOK,
    // On the indicator of a debugging line: an EXEC SQL INCLUDE of that line was carried out, which leaves nothing else there, so it is
    // known that the line was program text.
    INCLUDED_HERE,
}

impl Tag {
    pub const ALL: [Tag; 27] = [
        Tag::PROGRAM_TEXT_AREA,
        Tag::COMMENT,
        Tag::SKIPPED,
        Tag::COMPILER_DIRECTIVE,
        Tag::STRING,
        Tag::NUMBER,
        Tag::WORD,
        Tag::SEPARATOR,
        Tag::WHITESPACE,
        Tag::END_OF_LINE,
        Tag::INCOMPLETE,
        Tag::LAND,
        Tag::WATER,
        Tag::SEQUENCE_NUMBER_AREA,
        Tag::INDICATOR_AREA,
        Tag::IDENTIFICATION_AREA,
        Tag::SOURCE_FORMAT_DIRECTIVE,
        Tag::SOURCE_LISTING_DIRECTIVE,
        Tag::FIXED,
        Tag::FREE,
        Tag::VARIABLE,
        Tag::TANDEM,
        Tag::LINE_END_LITERALS,
        Tag::KEPT_DOUBLE_BYTE_SPACES,
        Tag::CUT_OFF,
        Tag::OVER_COPYBOOK,
        Tag::INCLUDED_HERE,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tag::PROGRAM_TEXT_AREA => "PROGRAM_TEXT_AREA",
            Tag::COMMENT => "COMMENT",
            Tag::SKIPPED => "SKIPPED",
            Tag::COMPILER_DIRECTIVE => "COMPILER_DIRECTIVE",
            Tag::STRING => "STRING",
            Tag::NUMBER => "NUMBER",
            Tag::WORD => "WORD",
            Tag::SEPARATOR => "SEPARATOR",
            Tag::WHITESPACE => "WHITESPACE",
            Tag::END_OF_LINE => "END_OF_LINE",
            Tag::INCOMPLETE => "INCOMPLETE",
            Tag::LAND => "LAND",
            Tag::WATER => "WATER",
            Tag::SEQUENCE_NUMBER_AREA => "SEQUENCE_NUMBER_AREA",
            Tag::INDICATOR_AREA => "INDICATOR_AREA",
            Tag::IDENTIFICATION_AREA => "IDENTIFICATION_AREA",
            Tag::SOURCE_FORMAT_DIRECTIVE => "SOURCE_FORMAT_DIRECTIVE",
            Tag::SOURCE_LISTING_DIRECTIVE => "SOURCE_LISTING_DIRECTIVE",
            Tag::FIXED => "FIXED",
            Tag::FREE => "FREE",
            Tag::VARIABLE => "VARIABLE",
            Tag::TANDEM => "TANDEM",
            Tag::LINE_END_LITERALS => "LINE_END_LITERALS",
            Tag::KEPT_DOUBLE_BYTE_SPACES => "KEPT_DOUBLE_BYTE_SPACES",
            Tag::CUT_OFF => "CUT_OFF",
            Tag::OVER_COPYBOOK => "OVER_COPYBOOK",
            Tag::INCLUDED_HERE => "INCLUDED_HERE",
        }
    }

    pub fn from_name(name: &str) -> Option<Tag> {
        Tag::ALL.iter().copied().find(|t| t.name() == name)
    }

    fn bit(self) -> u32 {
        1u32 << (self as u8)
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A set of tags.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Tags(u32);

impl Tags {
    pub const EMPTY: Tags = Tags(0);

    pub fn of(tags: &[Tag]) -> Tags {
        let mut t = Tags(0);
        for tag in tags {
            t.0 |= tag.bit();
        }
        t
    }

    pub fn contains(self, tag: Tag) -> bool {
        self.0 & tag.bit() != 0
    }

    pub fn contains_all(self, other: Tags) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn intersects(self, other: Tags) -> bool {
        self.0 & other.0 != 0
    }

    pub fn union(self, other: Tags) -> Tags {
        Tags(self.0 | other.0)
    }

    pub fn minus(self, other: Tags) -> Tags {
        Tags(self.0 & !other.0)
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    pub fn iter(self) -> impl Iterator<Item = Tag> {
        Tag::ALL.into_iter().filter(move |t| self.contains(*t))
    }
}

impl fmt::Debug for Tags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

// ---------------------------------------------------------------------------
// Replaced
// ---------------------------------------------------------------------------

/// Tracks which original source range a replacement token stands in for.
#[derive(Debug)]
pub struct Replaced {
    pub start: Position,
    pub end: Position,
    pub context: Option<Rc<Replaced>>,
    /// Whether a precompiler copies the text in itself, as Pro*COBOL each member of EXEC SQL INCLUDE,
    /// rather than the compiler, as for COPY: Pro*COBOL reads only the former ("Copy statements are not
    /// parsed by Pro*COBOL", Programmer's Guide 26, 2.2.8, GUID-0499C071).
    pub by_precompiler: bool,
}

impl Replaced {
    pub fn new(start: Position, end: Position, context: Option<Rc<Replaced>>) -> Rc<Replaced> {
        Rc::new(Replaced { start, end, context, by_precompiler: false })
    }

    /// The same, for text which a precompiler copies in itself (see [`Replaced::by_precompiler`]).
    pub fn of_precompiler(start: Position, end: Position, context: Option<Rc<Replaced>>) -> Rc<Replaced> {
        Rc::new(Replaced { start, end, context, by_precompiler: true })
    }

    /// The first text, from this one outwards, which the compiler copied in (COPY), not a precompiler:
    /// a precompiler which runs first does not see what is in it.
    pub fn copybook(self: &Rc<Replaced>) -> Option<&Rc<Replaced>> {
        std::iter::successors(Some(self), |r| r.context.as_ref()).find(|r| !r.by_precompiler)
    }
}

// ---------------------------------------------------------------------------
// Token
// ---------------------------------------------------------------------------

/// The ranges of a token: one, which is usual, is kept in the token itself; more, as for text
/// which continues on another line, in an `Rc`. Before, a token had an `Rc<[Range]>` of its own
/// even for one range: 64 bytes and an allocation for each of the tokens.
#[derive(Clone)]
pub(crate) enum Ranges {
    One(Range),
    Many(Rc<[Range]>),
    /// Text which was joined of parts that were not copied in alike, as a word whose start REPLACING LEADING writes: for each range
    /// what [`Token::replaced`] is for the first.
    Joined(Rc<[Range]>, Rc<[Option<Rc<Replaced>>]>),
}

impl Ranges {
    fn one(range: Range) -> Ranges {
        Ranges::One(range)
    }

    fn from_vec(mut ranges: Vec<Range>) -> Ranges {
        debug_assert!(!ranges.is_empty());
        match ranges.len() {
            1 => Ranges::One(ranges.pop().expect("one range")),
            _ => Ranges::Many(Rc::from(ranges)),
        }
    }

    fn slice(&self) -> &[Range] {
        match self {
            Ranges::One(range) => std::slice::from_ref(range),
            Ranges::Many(ranges) | Ranges::Joined(ranges, _) => ranges,
        }
    }

    /// The same places, for text which was copied in as a whole.
    fn alike(&self) -> Ranges {
        match self {
            Ranges::Joined(ranges, _) => Ranges::Many(ranges.clone()),
            ranges => ranges.clone(),
        }
    }
}

/// A part of the text of a token: where it is, and by which statement it was copied in.
type Piece = (Range, Option<Rc<Replaced>>);

static NEXT_RANGE_ID: AtomicU32 = AtomicU32::new(1);

/// The number of a new token's ranges: the same on the copies of the token, which shared the
/// `Rc` of the ranges before ([`Token::range_id`]).
fn next_range_id() -> u32 {
    NEXT_RANGE_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// A token. Tokens are immutable, except for the `skipped` flag which the
/// parse stream uses for bookkeeping, and `island`, which the `WaterTagger`
/// sets, see [`Token::with_island`]. Token identity (not equality of
/// content) matters to the parser; tokens are therefore always shared via
/// [`Rc`] and compared by pointer.
pub struct Token {
    text: Rc<str>,
    char_len: u32,
    ranges: Ranges,
    /// Which ranges these are: the same number on the copies of a token, as they shared the `Rc`
    /// of their ranges before. See [`Token::range_id`].
    range_id: u32,
    /// The tags which do not change after the token is made. `LAND` and `WATER`
    /// are here only where a token is made with them; see `island`.
    tags: Tags,
    /// `LAND` or `WATER`, set after the token is made, without copying it.
    island: Cell<Option<Tag>>,
    replaced: Option<Rc<Replaced>>,
    skipped: Cell<bool>,
}

pub type TokenRef = Rc<Token>;

impl Token {
    pub fn new(text: impl Into<Rc<str>>, start: Position, end: Position, tags: &[Tag]) -> TokenRef {
        let text = text.into();
        Rc::new(Token {
            char_len: token_char_len(&text),
            text,
            ranges: Ranges::one(Range::new(start, end)),
            range_id: next_range_id(),
            tags: Tags::of(tags),
            island: Cell::new(None),
            replaced: None,
            skipped: Cell::new(false),
        })
    }

    pub(crate) fn from_parts(
        text: impl Into<Rc<str>>,
        ranges: Ranges,
        tags: Tags,
        replaced: Option<Rc<Replaced>>,
    ) -> TokenRef {
        Token::with_ranges(text, ranges, next_range_id(), tags, replaced)
    }

    /// A token of these pieces, of which there is at least one. **Everything that joins or cuts tokens makes them here**, so that no
    /// part of a text loses by which statement it was copied in: `replaced` and the place are those of the first piece.
    fn from_pieces(text: impl Into<Rc<str>>, pieces: Vec<Piece>, tags: Tags) -> TokenRef {
        let (ranges, replaced): (Vec<Range>, Vec<Option<Rc<Replaced>>>) = pieces.into_iter().unzip();
        let first = replaced[0].clone();
        let is_first = |r: &Option<Rc<Replaced>>| r.as_ref().map(Rc::as_ptr) == first.as_ref().map(Rc::as_ptr);
        let ranges = match replaced.iter().all(is_first) {
            true => Ranges::from_vec(ranges),
            false => Ranges::Joined(Rc::from(ranges), Rc::from(replaced)),
        };
        Token::from_parts(text, ranges, tags, first)
    }

    /// The range `i`, or a part of it, as a piece.
    fn piece(&self, i: usize, range: Range) -> Piece {
        let replaced = match &self.ranges {
            Ranges::Joined(_, replaced) => replaced[i].clone(),
            Ranges::One(_) | Ranges::Many(_) => self.replaced.clone(),
        };
        (range, replaced)
    }

    fn pieces(&self) -> impl Iterator<Item = Piece> + '_ {
        self.ranges().iter().enumerate().map(|(i, range)| self.piece(i, range.clone()))
    }

    fn with_ranges(
        text: impl Into<Rc<str>>,
        ranges: Ranges,
        range_id: u32,
        tags: Tags,
        replaced: Option<Rc<Replaced>>,
    ) -> TokenRef {
        let text = text.into();
        debug_assert!(!ranges.slice().is_empty());
        let (tags, island) = split_island(tags);
        Rc::new(Token {
            char_len: token_char_len(&text),
            text,
            ranges,
            range_id,
            tags,
            island: Cell::new(island),
            replaced,
            skipped: Cell::new(false),
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Length in characters.
    pub fn len(&self) -> usize {
        self.char_len as usize
    }

    pub fn is_empty(&self) -> bool {
        self.char_len == 0
    }

    pub fn char_at(&self, index: usize) -> Option<char> {
        self.text.chars().nth(index)
    }

    pub fn start(&self) -> &Position {
        &self.ranges.slice()[0].start
    }

    pub fn end(&self) -> &Position {
        let ranges = self.ranges.slice();
        &ranges[ranges.len() - 1].end
    }

    pub fn ranges(&self) -> &[Range] {
        self.ranges.slice()
    }

    /// Which ranges these are: the same number on the copies of a token (which were made by
    /// tagging it), as these shared the `Rc` of the ranges. `Words` of the grammars tells its
    /// tokens by it.
    pub fn range_id(&self) -> u32 {
        self.range_id
    }


    pub fn tags(&self) -> Tags {
        match self.island.get() {
            Some(tag) => Tags(self.tags.0 | tag.bit()),
            None => self.tags,
        }
    }

    /// The tags which the token was made with, without `LAND` or `WATER` which
    /// the `WaterTagger` sets on it later by [`Token::with_island`]. Those are not
    /// tags of the source: what is kept of a parse compares these, for the tokens
    /// of a source do not get them.
    pub fn fixed_tags(&self) -> Tags {
        self.tags
    }

    pub fn has_tag(&self, tag: Tag) -> bool {
        self.tags.contains(tag) || self.island.get() == Some(tag)
    }

    pub fn has_tags(&self, tags: &[Tag]) -> bool {
        let all = self.tags();
        tags.iter().all(|t| all.contains(*t))
    }

    pub fn has_any_tag(&self, tags: &[Tag]) -> bool {
        let all = self.tags();
        tags.iter().any(|t| all.contains(*t))
    }

    pub fn replaced(&self) -> Option<&Rc<Replaced>> {
        self.replaced.as_ref()
    }

    /// The statements by which this text was copied in, the innermost first: COPY, EXEC SQL INCLUDE, `-INC` and `++INCLUDE` alike. Everything
    /// which tells where copied text came from asks this (design/copied-text.md).
    pub fn inclusions(&self) -> impl Iterator<Item = &Rc<Replaced>> {
        std::iter::successors(self.replaced(), |r| r.context.as_ref())
    }

    pub fn is_replacement(&self) -> bool {
        self.replaced.is_some()
    }

    pub fn is_skipped(&self) -> bool {
        self.skipped.get()
    }

    pub fn set_skipped(&self, skipped: bool) {
        self.skipped.set(skipped)
    }

    fn with_tag_set(self: &Rc<Self>, tags: Tags) -> TokenRef {
        let (tags, island) = split_island(tags);
        Rc::new(Token {
            text: self.text.clone(),
            char_len: self.char_len,
            ranges: self.ranges.clone(),
            range_id: self.range_id,
            tags,
            island: Cell::new(island),
            replaced: self.replaced.clone(),
            skipped: Cell::new(false),
        })
    }

    /// As [`Token::with_tags`], for a token which was just made: if nobody else
    /// has it, there is no need for another one.
    pub fn tagged(mut self: Rc<Self>, tags: &[Tag]) -> TokenRef {
        match Rc::get_mut(&mut self) {
            Some(token) => {
                let (static_tags, island) = split_island(token.tags().union(Tags::of(tags)));
                token.tags = static_tags;
                token.island.set(island);
                self
            }
            None => self.with_tags(tags),
        }
    }

    /// Returns a token with the given tags added. Returns `self` when nothing
    /// changes.
    pub fn with_tags(self: &Rc<Self>, tags: &[Tag]) -> TokenRef {
        let add = Tags::of(tags);
        let all = self.tags();
        if all.contains_all(add) {
            return self.clone();
        }
        self.with_tag_set(all.union(add))
    }

    pub fn without_tags(self: &Rc<Self>, tags: &[Tag]) -> TokenRef {
        let remove = Tags::of(tags);
        let all = self.tags();
        if !all.intersects(remove) {
            return self.clone();
        }
        self.with_tag_set(all.minus(remove))
    }

    /// Sets `LAND` or `WATER` on a token without making another one: the
    /// `WaterTagger` does so to every token it passes on. The tag is kept in a
    /// `Cell` beside the others, so a token which is shared gets it too. The
    /// result is as [`Token::with_tags`] gave it before: `skipped` is false, as
    /// on the copy it made, and then too one can only be made by a copy.
    pub fn with_island(self: &Rc<Self>, tag: Tag) -> TokenRef {
        debug_assert!(matches!(tag, Tag::LAND | Tag::WATER));
        let other = if tag == Tag::LAND { Tag::WATER } else { Tag::LAND };
        // Made with one of the two already, as a replacing token on land is: `with_tags` gave
        // this one as it is, or added the other.
        if self.tags.intersects(Tags::of(&[tag, other])) {
            if self.tags.contains(tag) {
                return self.clone();
            }
            return self.with_tag_set(self.tags().union(Tags::of(&[tag])));
        }
        match self.island.get() {
            None => {
                self.island.set(Some(tag));
                self.skipped.set(false);
                self.clone()
            }
            Some(existing) if existing == tag => {
                self.skipped.set(false);
                self.clone()
            }
            // The other was set here already: a copy with this one alone, as before, so that this
            // token keeps the other.
            Some(_) => Rc::new(Token {
                text: self.text.clone(),
                char_len: self.char_len,
                ranges: self.ranges.clone(),
                range_id: self.range_id,
                tags: self.tags,
                island: Cell::new(Some(tag)),
                replaced: self.replaced.clone(),
                skipped: Cell::new(false),
            }),
        }
    }

    /// The same token, at the same place, with another text.
    pub fn with_text(self: &Rc<Self>, text: impl Into<Rc<str>>) -> TokenRef {
        Token::with_ranges(text, self.ranges.clone(), self.range_id, self.tags(), self.replaced.clone())
    }

    pub fn replacing_tag(self: &Rc<Self>, old: Tag, new: Tag) -> TokenRef {
        self.with_tag_set(self.tags().minus(Tags::of(&[old])).union(Tags::of(&[new])))
    }

    /// The token as text which this statement copied in, as a whole.
    pub fn as_replacing(self: &Rc<Self>, replacing: Option<&Rc<Replaced>>) -> TokenRef {
        match replacing {
            None => self.clone(),
            Some(r) => Token::with_ranges(self.text.clone(), self.ranges.alike(), self.range_id, self.tags(), Some(r.clone())),
        }
    }
}

/// The length of a token's text in characters: fewer than 2^32 of them.
fn token_char_len(text: &str) -> u32 {
    u32::try_from(text.chars().count()).expect("fewer than 2^32 characters")
}

/// Moves `LAND` or `WATER` from a set of tags to the `island` cell, when it
/// has one of them alone: see [`Token::with_island`]. With both they stay.
fn split_island(tags: Tags) -> (Tags, Option<Tag>) {
    let island = Tags::of(&[Tag::LAND, Tag::WATER]);
    let (land, water) = (tags.contains(Tag::LAND), tags.contains(Tag::WATER));
    if land ^ water {
        (tags.minus(island), Some(if land { Tag::LAND } else { Tag::WATER }))
    } else {
        (tags, None)
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (open, close) = if self.replaced.is_none() { ('[', ']') } else { ('{', '}') };
        write!(f, "{}{}|{}|{}{}", open, self.start(), self.text, self.end(), close)?;
        for tag in self.tags().iter() {
            write!(f, " @{}", tag)?;
        }
        Ok(())
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Helpers mirroring `koopa.core.data.Tokens`.
pub mod tokens {
    use super::*;

    fn byte_index(text: &str, char_index: usize) -> usize {
        text.char_indices().nth(char_index).map(|(i, _)| i).unwrap_or(text.len())
    }

    fn char_slice(text: &str, begin: usize, end: usize) -> &str {
        let b = byte_index(text, begin);
        let e = byte_index(text, end);
        &text[b..e]
    }

    fn slice(token: &Token, begin: usize, end: usize) -> &str {
        let text = token.text();
        // Then each character is one byte.
        if text.len() == token.len() {
            return &text[begin.min(text.len())..end.min(text.len())];
        }
        char_slice(text, begin, end)
    }

    /// Everything from `begin` (a character index) onwards.
    pub fn subtoken_from(token: &TokenRef, begin: usize) -> TokenRef {
        let len = token.len();
        assert!(begin <= len, "Start position ({}) falls outside the token's bounds [0, {}[.", begin, len);
        if begin == 0 {
            return token.clone();
        }
        if begin == len {
            let end = token.end().clone();
            return Token::from_pieces("", vec![token.piece(token.ranges().len() - 1, Range::new(end.clone(), end))], token.tags());
        }
        let text = slice(token, begin, len);
        let mut index = begin as i32;
        if let [range] = token.ranges() {
            if index < range.len() {
                let range = Range::new(range.start.offset_by(index), range.end.clone());
                return Token::from_parts(text, Ranges::one(range), token.tags(), token.replaced().cloned());
            }
        }
        let mut pieces = Vec::new();
        for (i, range) in token.ranges().iter().enumerate() {
            if index == 0 {
                pieces.push(token.piece(i, range.clone()));
                continue;
            }
            let length = range.len();
            if index < length {
                pieces.push(token.piece(i, Range::new(range.start.offset_by(index), range.end.clone())));
                index = 0;
                continue;
            }
            index -= length;
        }
        Token::from_pieces(text, pieces, token.tags())
    }

    /// Characters `[begin, end)`.
    pub fn subtoken(token: &TokenRef, begin: usize, end: usize) -> TokenRef {
        if begin == 0 && end == token.len() {
            return token.clone();
        }
        let text = slice(token, begin, end);
        let mut b = begin as i32;
        let mut e = end as i32;
        if let [range] = token.ranges() {
            let length = range.len();
            if b <= length {
                let start = if b > 0 { range.start.offset_by(b) } else { range.start.clone() };
                let stop = if e < length { range.start.offset_by(e - 1) } else { range.end.clone() };
                return Token::from_parts(text, Ranges::one(Range::new(start, stop)), token.tags(), token.replaced().cloned());
            }
        }
        let mut pieces: Vec<Piece> = Vec::new();
        for (i, range) in token.ranges().iter().enumerate() {
            if e < 0 {
                break;
            }
            // The next character may have the same place, as those of `put_around`: it is no part of the cut.
            if e == 0 && pieces.last().is_some_and(|(l, _)| l.end == range.start) {
                break;
            }
            let length = range.len();
            // A cut which starts where this range ends starts in the next one. Java Koopa (Tokens.subtoken)
            // took the place after this range instead, which is that of the next one only where the two are
            // next to each other: not for the single-byte spaces of a double-byte space, which share its
            // place (`with_single_byte_spaces`, T0218), nor after a line break.
            if b > length || (b == length && e > b) {
                b -= length;
                e -= length;
                continue;
            }
            if b <= 0 && e >= length {
                pieces.push(token.piece(i, range.clone()));
                b -= length;
                e -= length;
                continue;
            }
            let mut start = range.start.clone();
            let mut stop = range.end.clone();
            if b > 0 {
                start = range.start.offset_by(b);
            }
            if e < length {
                stop = range.start.offset_by(e - 1);
            }
            pieces.push(token.piece(i, Range::new(start, stop)));
            b -= length;
            e -= length;
        }
        Token::from_pieces(text, pieces, token.tags())
    }

    /// The token without the characters at `left_out`, in their order: the ranges of the rest tell where they
    /// were. `None` if none is left: there is no token without a place.
    pub fn without(token: &TokenRef, left_out: &[usize]) -> Option<TokenRef> {
        let mut parts = Vec::new();
        let mut from = 0;
        for &i in left_out.iter().chain([&token.len()]) {
            if i > from {
                parts.push(subtoken(token, from, i.min(token.len())));
            }
            from = i + 1;
        }
        if parts.is_empty() {
            return None;
        }
        let text: String = parts.iter().map(|p| p.text()).collect();
        Some(Token::from_pieces(text, parts.iter().flat_map(|p| p.pieces()).collect(), token.tags()))
    }

    /// The line with each tab padded with spaces to the next stop, every `every` columns from the
    /// first, or with `None` kept as one column: SOURCETABSTOP and NO-SOURCETABSTOP of Micro Focus
    /// (HRCDRHCDIRCE). Each space has the place of its tab, and the columns of the places of the line
    /// are those which the stops give.
    ///
    /// `columns_of` gives the columns of each character which is not a tab: the stops are counted in
    /// them. Micro Focus counts a column of fixed and variable format as a byte of the source (FLAGEUC,
    /// message 1092, HRCDRHCDIRCH; HRLHLHINTR01U999), and its tab stops are columns of those lines (the
    /// tabs are expanded before the areas are told, Upgrading to Visual COBOL for Visual Studio 10.0,
    /// p. 15), so a character of two bytes before a tab takes two of the columns up to its stop.
    pub fn with_tab_stops(line: &TokenRef, every: Option<usize>, columns_of: impl Fn(char) -> usize) -> TokenRef {
        with_padded_tabs(line, every.map(|n| move |column| n - (column - 1) % n), columns_of)
    }

    /// The same with other stops: `spaces` gives how many a tab in this column, from 1, becomes.
    pub fn with_padded_tabs(line: &TokenRef, spaces: Option<impl Fn(usize) -> usize>, columns_of: impl Fn(char) -> usize) -> TokenRef {
        let chars: Vec<char> = line.text().chars().collect();
        let places: Vec<Position> = (0..chars.len()).map(|i| subtoken(line, i, i + 1).start().clone()).collect();
        let last = places.iter().map(|p| p.position_in_line).max().unwrap_or(0).max(0);
        // The places before the token keep the columns which the line gives them.
        let mut columns: Vec<i32> = match places.first() {
            Some(first) => (1..=last).map(|p| first.offset_by(p - first.position_in_line).column()).collect(),
            None => Vec::new(),
        };
        let (mut text, mut ranges) = (String::new(), Vec::<Range>::new());
        // In the columns of the line, as what is before the token on it counts them.
        let mut column = places.first().map_or(1, Position::column);
        let mut was_padded = true;
        let mut tabs = Vec::new();
        let mut previous = None;
        for (&c, place) in chars.iter().zip(&places) {
            // A place once, at its first character: the single-byte spaces of a double-byte space
            // ([`tokens::with_single_byte_spaces`]) all have its place, which is in the column of the first.
            let first_there = previous != Some(place.position_in_line);
            previous = Some(place.position_in_line);
            if let Some(slot) = usize::try_from(place.position_in_line - 1).ok().and_then(|i| columns.get_mut(i)).filter(|_| first_there) {
                *slot = column;
            }
            let padded = c == '\t' && spaces.is_some();
            if padded {
                tabs.push(place.position_in_line);
            }
            // The spaces of a padded tab, else the character once.
            let copies = spaces.as_ref().filter(|_| padded).map_or(1, |spaces| spaces(column as usize));
            for _ in 0..copies {
                text.push(if padded { ' ' } else { c });
                match ranges.last_mut() {
                    Some(r) if !padded && !was_padded && r.end.position_in_file + 1 == place.position_in_file => r.end = place.clone(),
                    _ => ranges.push(Range::new(place.clone(), place.clone())),
                }
            }
            was_padded = padded;
            let width = if c == '\t' { copies } else { columns_of(c) };
            column += width as i32;
        }
        // The column of the place after the last character, as `LineSplitter` has it too, so that
        // [`Position::column`] is right past the end of the line.
        if places.last().is_some_and(|p| p.position_in_line == last) {
            columns.push(column);
        }
        let columns = Rc::new(Place { resource: line.start().resource().cloned(), columns: Some(Rc::from(columns)), tabs: Some(Rc::from(tabs)) });
        let ranges: Vec<Range> = ranges.into_iter().map(|r| Range::new(r.start.with_place(&columns), r.end.with_place(&columns))).collect();
        Token::from_parts(text, Ranges::from_vec(ranges), line.tags(), line.replaced().cloned())
    }

    /// The line with each double-byte space, U+3000, as two single-byte spaces: CONVSPACE of Micro Focus
    /// (HRCDRHCDIR26). Both have the place of the double-byte space, which takes two columns in a DBCS
    /// code, so the columns of the rest of the line stay as they were. In UTF-8, where it takes three,
    /// the caller refuses it instead (T0218).
    pub fn with_single_byte_spaces(line: &TokenRef) -> TokenRef {
        let chars: Vec<char> = line.text().chars().collect();
        let (mut text, mut ranges) = (String::new(), Vec::<Range>::new());
        let mut was_space = true;
        for i in 0..chars.len() {
            let place = subtoken(line, i, i + 1).start().clone();
            if chars[i] == '\u{3000}' {
                for _ in 0..2 {
                    text.push(' ');
                    ranges.push(Range::new(place.clone(), place.clone()));
                }
                was_space = true;
                continue;
            }
            text.push(chars[i]);
            match ranges.last_mut() {
                Some(r) if !was_space && r.end.position_in_file + 1 == place.position_in_file => r.end = place,
                _ => ranges.push(Range::new(place.clone(), place)),
            }
            was_space = false;
        }
        Token::from_parts(text, Ranges::from_vec(ranges), line.tags(), line.replaced().cloned())
    }

    /// The token with `before` and `after` put around its text, as COPY PREFIXING and SUFFIXING do with a name
    /// (HRLHLHCOMP02): each of their characters has the place of the first or last character of the token, so that every
    /// part of the text has a place wherever it is cut.
    pub fn put_around(token: &TokenRef, before: &str, after: &str) -> TokenRef {
        let at = |range: usize, place: &Position, text: &str| vec![token.piece(range, Range::new(place.clone(), place.clone())); text.chars().count()];
        let pieces = [at(0, token.start(), before), token.pieces().collect(), at(token.ranges().len() - 1, token.end(), after)].concat();
        Token::from_pieces(format!("{before}{}{after}", token.text()), pieces, token.tags())
    }

    pub fn split(token: &TokenRef, cut: usize) -> (Option<TokenRef>, Option<TokenRef>) {
        if cut == 0 {
            return (None, Some(token.clone()));
        }
        if cut >= token.len() {
            return (Some(token.clone()), None);
        }
        (Some(subtoken(token, 0, cut)), Some(subtoken_from(token, cut)))
    }

    /// One token of these, at least one, with these tags. Each part keeps its place and the statement which copied it in; the whole has
    /// those of the first.
    pub fn join(tokens: &[TokenRef], tags: &[Tag]) -> TokenRef {
        if tokens.len() == 1 {
            return tokens[0].with_tags(tags);
        }
        let text: String = tokens.iter().map(|t| t.text()).collect();
        Token::from_pieces(text, tokens.iter().flat_map(|t| t.pieces()).collect(), Tags::of(tags))
    }
}

// ---------------------------------------------------------------------------
// Markers & Data
// ---------------------------------------------------------------------------

/// The name of a grammar node: a namespace plus a rule name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NodeName {
    pub namespace: Rc<str>,
    pub name: Rc<str>,
}

impl NodeName {
    pub fn new(namespace: impl Into<Rc<str>>, name: impl Into<Rc<str>>) -> Rc<NodeName> {
        Rc::new(NodeName { namespace: namespace.into(), name: name.into() })
    }
}

/// Data defined outside cobaltite-core which flows through a stream. In Java any
/// class could implement `Data` (e.g. `koopa.cobol.sources.ReplacementData`);
/// here such data travels as [`Data::Custom`]. Implemented for every
/// `'static` type with a `Debug` representation.
pub trait CustomData: Any + fmt::Debug {
    fn as_any(&self) -> &dyn Any;
}

impl<T: Any + fmt::Debug> CustomData for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// What `%only(...)` and `%except(...)` in a grammar say: this syntax is not
/// for everybody.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialectMark {
    /// The dialects, as the grammar has them: `IBM`, or `ISO<2002` and
    /// `ISO>=2002` for some versions only. What these mean is not known here.
    pub dialects: Vec<Rc<str>>,
    /// These dialects do not have this syntax (`%except`), rather than only
    /// these (`%only`).
    pub except: bool,
    /// The rule this is part of.
    pub rule: Rc<str>,
}

impl fmt::Display for DialectMark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = if self.except { "%except" } else { "%only" };
        write!(f, "{}({})", what, self.dialects.join(" "))
    }
}

/// What a statement does with an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Its value is used.
    Read,
    /// It is given a value, which does not depend on the one before.
    Write,
    /// It is given a value which depends on the one before, as by ADD 1 TO.
    Update,
    /// Its value is used, and then it is given another one.
    ReadWrite,
    /// Only how long it is matters, not its value.
    Length,
    /// It depends on something else than the statement, such as the program
    /// which is called with it; or its address or length is used.
    Any,
}

impl Access {
    pub const ALL: [Access; 6] = [Access::Read, Access::Write, Access::Update, Access::ReadWrite, Access::Length, Access::Any];

    /// As a mark in a grammar has it: `read` for `%read`.
    pub fn name(self) -> &'static str {
        match self {
            Access::Read => "read",
            Access::Write => "write",
            Access::Update => "update",
            Access::ReadWrite => "readwrite",
            Access::Length => "length",
            Access::Any => "any",
        }
    }
}

/// What a grammar says about a part of a rule, which does not change what
/// that matches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    Dialects(Rc<DialectMark>),
    /// What is done with the items which are named there, e.g. `%read`.
    /// See [`Tree::access`].
    Access(Access),
}

impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mark::Dialects(m) => fmt::Display::fmt(m, f),
            Mark::Access(a) => write!(f, "%{}", a.name()),
        }
    }
}

/// Text which only some dialects have.
#[derive(Debug, Clone)]
pub struct DialectUse {
    pub mark: Rc<DialectMark>,
    pub first: TokenRef,
    pub last: TokenRef,
    /// The use this one is part of, by index.
    pub within: Option<usize>,
}

impl DialectUse {
    /// Adds the uses which another parse found, such as that of a compiler
    /// directive, to `into`: what each is part of stays the same.
    pub fn append(into: &mut Vec<DialectUse>, from: &[DialectUse]) {
        let offset = into.len();
        into.extend(from.iter().map(|u| DialectUse { within: u.within.map(|w| w + offset), ..u.clone() }));
    }
}

/// A custom value of [`Data::Custom`], behind one pointer: a `Rc<dyn CustomData>` is two words,
/// which would make every [`Data`] 24 bytes instead of 16. One is made for each value of
/// [`Data::custom`], as the `Rc` was before.
#[derive(Clone)]
pub struct CustomDataRef(Rc<CustomDataCell>);

struct CustomDataCell(Box<dyn CustomData>);

impl CustomDataRef {
    fn as_any(&self) -> &dyn Any {
        (*self.0 .0).as_any()
    }
}

impl fmt::Debug for CustomDataRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.0 .0, f)
    }
}

/// Everything which can flow through a parse stream.
#[derive(Clone)]
pub enum Data {
    Token(TokenRef),
    /// Start of a node (`koopa.core.data.markers.Start`).
    Start(Rc<NodeName>),
    /// End of a node (`koopa.core.data.markers.End`).
    End(Rc<NodeName>),
    InWater,
    OnLand,
    /// Start and end of text which has a mark in the grammar. Those about
    /// dialects do not reach the targets: see [`crate::parse::Parse::dialect_uses`].
    StartMark(Rc<Mark>),
    EndMark(Rc<Mark>),
    /// A whole tree, used when parsing over syntax trees.
    Tree(Rc<Tree>),
    /// Any other data (see [`CustomData`]). Not a marker, and not a token:
    /// like in Java, consumers which don't know it ignore or pass it on.
    Custom(CustomDataRef),
}

impl Data {
    pub fn is_marker(&self) -> bool {
        matches!(
            self,
            Data::Start(_) | Data::End(_) | Data::InWater | Data::OnLand | Data::StartMark(_) | Data::EndMark(_)
        )
    }

    /// Wraps a custom value as data.
    pub fn custom<T: CustomData>(value: T) -> Data {
        Data::Custom(CustomDataRef(Rc::new(CustomDataCell(Box::new(value)))))
    }

    /// The custom value of type `T`, if this is one.
    pub fn as_custom<T: Any>(&self) -> Option<&T> {
        match self {
            // `(**c)`: the `Box` itself is `CustomData` too (blanket impl).
            Data::Custom(c) => c.as_any().downcast_ref::<T>(),
            _ => None,
        }
    }

    pub fn as_token(&self) -> Option<&TokenRef> {
        match self {
            Data::Token(t) => Some(t),
            _ => None,
        }
    }

    /// Identity comparison, as used by the Java implementation (`==`).
    pub fn same(&self, other: &Data) -> bool {
        match (self, other) {
            (Data::Token(a), Data::Token(b)) => Rc::ptr_eq(a, b),
            (Data::Tree(a), Data::Tree(b)) => Rc::ptr_eq(a, b),
            (Data::Custom(a), Data::Custom(b)) => Rc::ptr_eq(&a.0, &b.0),
            (Data::Start(a), Data::Start(b)) => a == b,
            (Data::End(a), Data::End(b)) => a == b,
            (Data::InWater, Data::InWater) => true,
            (Data::OnLand, Data::OnLand) => true,
            (Data::StartMark(a), Data::StartMark(b)) => Rc::ptr_eq(a, b),
            (Data::EndMark(a), Data::EndMark(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }

    /// A key usable for identity-based maps.
    pub fn identity(&self) -> DataKey {
        match self {
            Data::Token(t) => DataKey::Ptr(Rc::as_ptr(t) as *const () as usize),
            Data::Tree(t) => DataKey::Ptr(Rc::as_ptr(t) as *const () as usize),
            Data::Custom(c) => DataKey::Ptr(Rc::as_ptr(&c.0) as *const () as usize),
            Data::Start(n) => DataKey::Start(n.clone()),
            Data::End(n) => DataKey::End(n.clone()),
            Data::InWater => DataKey::InWater,
            Data::OnLand => DataKey::OnLand,
            // Markers are never looked up by where they are.
            Data::StartMark(_) | Data::EndMark(_) => DataKey::None,
        }
    }
}

pub fn same_opt(a: Option<&Data>, b: Option<&Data>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.same(b),
        _ => false,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum DataKey {
    None,
    Ptr(usize),
    Start(Rc<NodeName>),
    End(Rc<NodeName>),
    InWater,
    OnLand,
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Data::Token(t) => fmt::Display::fmt(t, f),
            Data::Start(n) => write!(f, "<{}:{}>", n.namespace, n.name),
            Data::End(n) => write!(f, "</{}:{}>", n.namespace, n.name),
            Data::InWater => f.write_str("[WATER["),
            Data::OnLand => f.write_str("]LAND]"),
            Data::StartMark(m) => write!(f, "[{}[", m),
            Data::EndMark(m) => write!(f, "]{}]", m),
            Data::Tree(t) => write!(f, "{}", t),
            Data::Custom(c) => write!(f, "{:?}", c),
        }
    }
}

impl fmt::Debug for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl From<TokenRef> for Data {
    fn from(t: TokenRef) -> Data {
        Data::Token(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Note(u32);

    /// design/copied-text.md, Steps: each statement around a token, the innermost first, and none for text of the program itself.
    #[test]
    fn inclusions_of_a_token() {
        let at = |line: i32| Position::new(None, line * 80, line, 12);
        let outer = Replaced::of_precompiler(at(7), at(8), None);
        let inner = Replaced::new(at(1), at(2), Some(outer.clone()));
        let lines = |replaced: Option<Rc<Replaced>>| -> Vec<i32> {
            let token = Token::from_parts("X", Ranges::one(Range::new(at(3), at(3))), Tags::default(), replaced);
            token.inclusions().map(|r| r.start.linenumber).collect()
        };
        assert_eq!((lines(None), lines(Some(outer)), lines(Some(inner))), (vec![], vec![7], vec![1, 7]));
    }

    /// design/copied-text.md, Data: joined tokens keep by which statement they were copied in, each part its own where they differ, and
    /// place and statement are always of the same part, wherever the text is cut again.
    #[test]
    fn joined_tokens_keep_their_inclusions() {
        let at = |line: i32, column: i32| Position::new(None, line * 80 + column, line, column);
        let by = |line: i32| Some(Replaced::new(at(line, 12), at(line, 20), None));
        let part = |text: &str, line: i32, replaced: Option<&Rc<Replaced>>| Token::new(text, at(line, 1), at(line, text.len() as i32), &[]).as_replacing(replaced);
        let place = |t: &TokenRef| (t.text().to_string(), t.start().linenumber, t.replaced().map(|r| r.start.linenumber));
        let of = |text: &str, line: i32, by: Option<i32>| (text.to_string(), line, by);
        let copy = by(7);
        // Of one text which was copied in.
        let alike = tokens::join(&[part("'B'", 1, copy.as_ref()), part(". X", 2, copy.as_ref())], &[]);
        assert_eq!(place(&alike), of("'B'. X", 1, Some(7)));
        assert_eq!(place(&tokens::subtoken_from(&alike, 5)), of("X", 2, Some(7)));
        // A word whose start was written by a phrase of the program, and one whose end was.
        let leading = tokens::join(&[part("NEW-", 7, None), part("PARA", 1, copy.as_ref())], &[]);
        let trailing = tokens::join(&[part("PARA", 1, copy.as_ref()), part("-NEW", 7, None)], &[]);
        assert_eq!((place(&leading), place(&trailing)), (of("NEW-PARA", 7, None), of("PARA-NEW", 1, Some(7))));
        assert_eq!(place(&tokens::subtoken_from(&leading, 4)), of("PARA", 1, Some(7)));
        assert_eq!(place(&tokens::subtoken_from(&leading, 8)), of("", 1, Some(7)));
        assert_eq!((place(&tokens::subtoken(&trailing, 2, 8)), place(&tokens::subtoken(&trailing, 5, 8))), (of("RA-NEW", 1, Some(7)), of("NEW", 7, None)));
        assert_eq!(place(&tokens::without(&leading, &[0, 1, 2, 3]).unwrap()), of("PARA", 1, Some(7)));
        let around = tokens::put_around(&leading, "A", "Z");
        assert_eq!((place(&around), place(&tokens::subtoken(&around, 9, 10))), (of("ANEW-PARAZ", 7, None), of("Z", 1, Some(7))));
        let again = tokens::join(&[part("X", 9, by(8).as_ref()), leading.clone()], &[]);
        assert_eq!((place(&again), place(&tokens::subtoken(&again, 1, 5)), place(&tokens::subtoken(&again, 5, 9))), (of("XNEW-PARA", 9, Some(8)), of("NEW-", 7, None), of("PARA", 1, Some(7))));
        // With a tag, or as the text of another statement as a whole.
        assert_eq!(place(&tokens::subtoken_from(&leading.with_tags(&[Tag::WORD]), 4)), of("PARA", 1, Some(7)));
        assert_eq!(place(&tokens::subtoken_from(&leading.as_replacing(by(5).as_ref()), 4)), of("PARA", 1, Some(5)));
    }

    #[test]
    fn custom_data() {
        let d = Data::custom(Note(7));
        assert_eq!(d.as_custom::<Note>(), Some(&Note(7)));
        assert_eq!(d.as_custom::<u32>(), None);
        assert!(!d.is_marker() && d.as_token().is_none());
        assert!(d.same(&d.clone()) && !d.same(&Data::custom(Note(7))));
        assert_eq!(d.identity(), d.clone().identity());
        assert_eq!(d.to_string(), "Note(7)");
    }

    /// A range is in every token: 2 positions, each 24 bytes, not 48 as with the resource and the
    /// columns in the position itself.
    #[test]
    fn position_is_small() {
        assert!(std::mem::size_of::<Position>() <= 24, "{}", std::mem::size_of::<Position>());
        assert!(std::mem::size_of::<Range>() <= 48, "{}", std::mem::size_of::<Range>());
    }

    /// Every [`Data`] is 16 bytes: a handle of custom data is one pointer, not a `Rc<dyn>` of two.
    /// So each of the stream which the parser keeps until the parse commits, and the `Data` of
    /// each tree node, takes 16 bytes, not 24 (a tree was 72 bytes then, not 80; 64 since the
    /// children are in a `Cell`, test `tree_is_small`).
    #[test]
    fn data_is_small() {
        assert!(std::mem::size_of::<Data>() <= 16, "{}", std::mem::size_of::<Data>());
    }

    /// A token is 96 bytes with its `Rc`, and was 136 with the `Rc<[Range]>` it had for one range:
    /// one range is in the token itself (`Ranges::One`).
    #[test]
    fn token_is_small() {
        assert!(std::mem::size_of::<Range>() <= 48, "{}", std::mem::size_of::<Range>());
        assert!(std::mem::size_of::<Ranges>() <= 56, "{}", std::mem::size_of::<Ranges>());
        assert!(std::mem::size_of::<Token>() <= 96, "{}", std::mem::size_of::<Token>());
    }

    /// `LAND` and `WATER` are set on the token itself by `with_island`, as `WaterTagger` does, so
    /// that it is not copied; the other tags stay as they are.
    #[test]
    fn island_without_copy() {
        let pos = |i| Position::new(None, i - 1, 1, i);
        let t = Token::new("A", pos(1), pos(2), &[Tag::WORD]);
        let land = t.with_island(Tag::LAND);
        assert!(Rc::ptr_eq(&t, &land));
        assert!(land.has_tag(Tag::LAND) && land.has_tags(&[Tag::WORD, Tag::LAND]) && !land.has_tag(Tag::WATER));
        assert_eq!(land.tags(), Tags::of(&[Tag::WORD, Tag::LAND]));
        assert!(land.to_string().contains("@LAND"));
        // Already on land: the same token again.
        assert!(Rc::ptr_eq(&land, &land.with_island(Tag::LAND)));
        // Copies keep it, and new tags come beside it.
        let more = land.with_tags(&[Tag::COMMENT]);
        assert!(more.has_tags(&[Tag::WORD, Tag::LAND, Tag::COMMENT]));
        let no_more = more.without_tags(&[Tag::COMMENT]);
        assert!(no_more.has_tags(&[Tag::WORD, Tag::LAND]) && !no_more.has_tag(Tag::COMMENT));
        assert!(no_more.with_text("B").has_tag(Tag::LAND));
        // The other of the two: a copy with this one alone, as `with_tags` gave before.
        let water = land.with_island(Tag::WATER);
        assert!(!Rc::ptr_eq(&land, &water));
        assert!(water.has_tag(Tag::WATER) && !water.has_tag(Tag::LAND));
        assert!(land.has_tag(Tag::LAND) && !land.has_tag(Tag::WATER));
        // Made with it already, as replacing.rs makes tokens on land: both can be there.
        let both = Token::new("C", pos(1), pos(2), &[Tag::LAND]).with_island(Tag::WATER);
        assert!(both.has_tags(&[Tag::LAND, Tag::WATER]));
    }

    /// The stops of SOURCETABSTOP (HRCDRHCDIRCE) are counted in the columns which `columns_of` gives:
    /// with Micro Focus bytes of the source (HRCDRHCDIRCH, HRLHLHINTR01U999). あ is three bytes of UTF-8,
    /// so the tab after it is in column 4 and takes the five columns up to 8, where it takes seven when
    /// each character is one column; X is in column 9 either way, as the stop is the same.
    #[test]
    fn tab_stops_count_the_columns_of_the_characters_hrcdrhcdirce() {
        let pos = |i| Position::new(None, i - 1, 1, i);
        let line = Token::new("\u{3042}\tX", pos(1), pos(3), &[]);
        let column_of_x = |t: &TokenRef| tokens::subtoken(t, t.len() - 1, t.len()).start().column();
        let bytes = tokens::with_tab_stops(&line, Some(8), char::len_utf8);
        assert_eq!(bytes.text(), "\u{3042}     X");
        assert_eq!(column_of_x(&bytes), 9);
        // Each space has the place of the tab, in column 4, which is a tab.
        let space = tokens::subtoken(&bytes, 1, 2);
        assert!(space.start().is_tab() && space.start().column() == 4);
        let one_each = tokens::with_tab_stops(&line, Some(8), |_| 1);
        assert_eq!(one_each.text(), "\u{3042}       X");
        assert_eq!(column_of_x(&one_each), 9);
        // Stops every 4: the tab in column 4 takes that one column up to the stop, and X is in 5.
        assert_eq!(tokens::with_tab_stops(&line, Some(4), char::len_utf8).text(), "\u{3042} X");
        // NO-SOURCETABSTOP: the tab stays, one column after the three of あ.
        let kept = tokens::with_tab_stops(&line, None, char::len_utf8);
        assert_eq!(kept.text(), "\u{3042}\tX");
        assert_eq!(column_of_x(&kept), 5);
    }

    /// Past the end of a line with tabs padded to their stops (SOURCETABSTOP, HRCDRHCDIRCE) the column
    /// is the one after the last character, and one more for each place after it; before T0218 it was
    /// the place in the line. The end of a literal continued in fixed format is told so (72 + 1 minus
    /// that column, GUID-134D0D5E with ALPHA-LIT-CONT"margin").
    #[test]
    fn columns_past_the_end_of_the_line_hrcdrhcdirce() {
        let pos = |i| Position::new(None, i - 1, 1, i);
        let line = Token::new("\t\tAB", pos(1), pos(4), &[]);
        let padded = tokens::with_tab_stops(&line, Some(8), |_| 1);
        assert_eq!(padded.text(), format!("{}AB", " ".repeat(16)));
        let b = padded.end();
        assert_eq!((b.position_in_line, b.column()), (4, 18));
        assert_eq!(b.offset_by(1).column(), 19);
        assert_eq!(b.offset_by(3).column(), 21);
        // A line without columns of its own: its places.
        assert_eq!(line.end().offset_by(1).column(), 5);
    }

    /// A cut which starts where a range ends starts in the next range, also where the two are not next to
    /// each other, as the parts of a literal continued on the next line (T0218): Java Koopa took the place
    /// after the first range, here line 1, place 3.
    #[test]
    fn subtoken_at_the_end_of_a_range() {
        let a = Token::new("AB", Position::new(None, 0, 1, 1), Position::new(None, 1, 1, 2), &[]);
        let b = Token::new("CD", Position::new(None, 10, 2, 5), Position::new(None, 11, 2, 6), &[]);
        let joined = tokens::join(&[a, b], &[]);
        let c = tokens::subtoken(&joined, 2, 3);
        assert_eq!(c.text(), "C");
        assert_eq!((c.start().linenumber, c.start().position_in_line), (2, 5));
        let bc = tokens::subtoken(&joined, 1, 3);
        assert_eq!((bc.start().linenumber, bc.start().position_in_line, bc.end().linenumber, bc.end().position_in_line), (1, 2, 2, 5));
    }

    /// The characters which are left keep their places, and there is no token when none is left, as of a line with
    /// only the x"00" which NULL-ESCAPE leaves out (GUID-4B78F3D5).
    #[test]
    fn without_characters_guid_4b78f3d5() {
        let pos = |i| Position::new(None, i - 1, 1, i);
        let line = Token::new("\0A\0B", pos(1), pos(4), &[]);
        let left = tokens::without(&line, &[0, 2]).unwrap();
        let places: Vec<i32> = (0..2).map(|i| tokens::subtoken(&left, i, i + 1).start().position_in_line).collect();
        assert_eq!((left.text(), places), ("AB", vec![2, 4]));
        assert_eq!(tokens::without(&line, &[]).unwrap().text(), line.text());
        assert!(tokens::without(&Token::new("\0", pos(1), pos(1), &[]), &[0]).is_none());
        assert!(tokens::without(&line, &[0, 1, 2, 3]).is_none());
    }

    /// A text with words put before and after it: its characters keep their places, wherever it is cut and also after it was
    /// joined with others; those of the words have the place of its first and of its last character.
    #[test]
    fn put_around_keeps_the_places_hrlhlhcomp02() {
        let pos = |i| Position::new(None, i - 1, 1, i);
        let name = tokens::put_around(&Token::new("AB", pos(4), pos(5), &[]), "LONG", "XY");
        let place = |t: &TokenRef| (t.start().position_in_line, t.end().position_in_line);
        assert_eq!((name.text(), place(&name)), ("LONGABXY", (4, 5)));
        let whole = tokens::join(&[Token::new("CD", pos(8), pos(9), &[]), name.clone()], &[]);
        for (token, from) in [(&name, 0), (&whole, 2)] {
            for (i, column) in [4, 4, 4, 4, 4, 5, 5, 5].into_iter().enumerate() {
                assert_eq!(place(&tokens::subtoken(token, from + i, from + i + 1)), (column, column), "{i}");
                assert_eq!(place(&tokens::subtoken_from(token, from + i)), (column, 5), "{i}");
                assert_eq!(place(&tokens::subtoken(token, from, from + i + 1)), (4, column), "{i}");
            }
        }
        assert_eq!(place(&tokens::subtoken(&whole, 1, 2)).0, 9);
        // Around a text of several places, as a name continued on the next line.
        let two = tokens::join(&[Token::new("A", pos(4), pos(4), &[]), Token::new("B", pos(20), pos(20), &[])], &[]);
        let name = tokens::put_around(&two, "P", "");
        assert_eq!((0..3).map(|i| place(&tokens::subtoken(&name, i, i + 1)).0).collect::<Vec<_>>(), [4, 4, 20]);
    }

    /// CONVSPACE (HRCDRHCDIR26): a double-byte space of a DBCS code becomes two single-byte spaces, x"2020"
    /// of NODBSPACE (HRCDRHCDIR2J). Both have its place, in the column of the first, also where a tab
    /// after them is padded to its stop; before T0218 the place took the column of the second. The
    /// tab is then in column 3 and X in 9, as in the source.
    #[test]
    fn double_byte_spaces_keep_their_columns_hrcdrhcdir26() {
        let pos = |i| Position::new(None, i - 1, 1, i);
        let line = Token::new("\u{3000}\tX", pos(1), pos(3), &[]);
        let two = tokens::with_single_byte_spaces(&line);
        assert_eq!(two.text(), "  \tX");
        assert!((0..2).all(|i| tokens::subtoken(&two, i, i + 1).start().position_in_line == 1));
        let padded = tokens::with_tab_stops(&two, Some(8), |_| 1);
        assert_eq!(padded.text(), format!("{}X", " ".repeat(8)));
        let at = |i: usize| tokens::subtoken(&padded, i, i + 1).start().column();
        assert_eq!((at(0), at(1), at(2), at(8)), (1, 1, 3, 9));
        assert_eq!(padded.end().offset_by(1).column(), 10);
    }
}
