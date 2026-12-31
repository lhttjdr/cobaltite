//! What some characters of a source are, as the directives EOF-1A, NULL-ESCAPE, SOURCETABSTOP and
//! CONVSPACE of Micro Focus tell: a character x"1A" ends the source file (GUID-F58A04C3 of Visual COBOL
//! 11.0), a character x"00" is an escape character for other characters which cannot be printed
//! (GUID-4B78F3D5), a tab is padded with spaces to its stop (HRCDRHCDIRCE), and with NODBSPACE a
//! double-byte space is two single-byte spaces (HRCDRHCDIR26).
//!
//! It reads the lines as they are split, before the directives: [`CompilerDirectives`](super::CompilerDirectives)
//! changes what it does after each `$SET` through the [`Characters`] which both share.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use cobaltite_core::trees::{LinesNotDone, NotDone};
use cobaltite_core::data::tokens;
use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::{Data, Replaced, Tag, TokenRef};

/// What the directives tell of the characters of a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Characters {
    /// EOF-1A: a character x"1A" ends the source file; `None` if it is not known, as the default depends on
    /// the platform (GUID-F58A04C3) and it is not known either.
    pub ends_at_1a: Option<bool>,
    /// NULL-ESCAPE: a character x"00" stands for the one after it, which is taken as it is.
    pub null_escapes: bool,
    /// SOURCETABSTOP: what a tab is.
    pub tabs: Tabs,
    /// CONVSPACE: a double-byte space becomes single-byte spaces, if DBSPACE is off.
    pub converts_spaces: bool,
    /// DBSPACE: the double-byte space is that of the system, not two single-byte spaces.
    pub dbcs_space: bool,
    /// A directive has turned DBSPACE on or off, so that it is no longer the default.
    pub dbcs_space_given: bool,
    /// The characters are to be written back, as the formatter does, so none is taken away: a character x"00"
    /// stays before the one which it escapes, and a double-byte space stays one. What ends the source ends it.
    pub as_written: bool,
}

/// The characters as they are.
impl Default for Characters {
    fn default() -> Characters {
        Characters { ends_at_1a: Some(false), null_escapes: false, tabs: Tabs::default(), converts_spaces: false, dbcs_space: true, dbcs_space_given: false, as_written: false }
    }
}

impl Characters {
    /// Whether a double-byte space of the source is read as single-byte spaces: CONVSPACE "converts
    /// double-byte space characters in COBOL source files to single-byte spaces on input", and "only has
    /// an effect when the DBSPACE Compiler directive is off" (HRCDRHCDIR26; the same in cyadir of Object
    /// COBOL 4.1, Server Express 2.0 and 4.0 SP2). Two in a DBCS code, as with NODBSPACE "the double-byte
    /// space character was two ASCII space characters (x"2020")" (HRCDRHCDIR2J; cyadir of Server Express
    /// 2.0), which keeps the bytes and the columns of the line. In a source in UTF-8 U+3000 has three
    /// bytes, and so three columns ([`crate::util::byte_encoding`]); no page tells how many single-byte
    /// spaces it becomes there, so it is refused where that number matters ([`crate::sources::ProgramArea::problems`], T0218). Everywhere in
    /// the source, as the pages make no exception.
    pub fn splits_spaces(self) -> bool {
        self.converts_spaces && !self.dbcs_space && !self.as_written
    }
}

/// What a tab of a source is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tabs {
    /// As the tab length and tab stops of the project tell.
    #[default]
    AsTheProject,
    /// The same, and padded with spaces to that stop, in literals too, before anything else of the line is read: GnuCOBOL
    /// (cobc 3.2, measured; `--tab-length` is its `-ftab-width`). The stops are those of
    /// [`SourceCharacters::with_stops_of_project`], and their columns bytes of the source, as cobc counts them.
    PaddedAsTheProject,
    /// SOURCETABSTOP"n": padded with spaces to the next stop, every n columns from the first. The columns
    /// are bytes of the source ([`crate::util::byte_encoding`]), as Micro Focus, whose directive this is,
    /// counts them (HRCDRHCDIRCH, HRLHLHINTR01U999): a character of two bytes before a tab takes two.
    Stops(usize),
    /// NO-SOURCETABSTOP: a tab as it is, x"09", in one column.
    OneColumn,
}

impl Tabs {
    /// What [`tokens::with_tab_stops`] takes, unless the stops are those of the project.
    fn every(self) -> Option<Option<usize>> {
        match self {
            Tabs::AsTheProject | Tabs::PaddedAsTheProject => None,
            Tabs::Stops(n) => Some(Some(n)),
            Tabs::OneColumn => Some(None),
        }
    }
}

pub struct SourceCharacters {
    source: Box<dyn Source>,
    unseen: Unseen,
    characters: Rc<Cell<Characters>>,
    /// The file which a character x"1A" ended: the copybook, or none for the source itself.
    ended: Option<Option<Rc<Replaced>>>,
    /// Whether the end of the line where it ended is still to come, which ends it as other lines.
    ends_line: bool,
    problems: Vec<String>,
    not_done: LinesNotDone,
    /// The encoding whose bytes are the columns ([`crate::util::byte_encoding`]), once for the source.
    encoding: Option<Rc<str>>,
    /// Whether it is UTF-8, where a double-byte space is kept ([`SourceCharacters::mark_kept_spaces`]).
    in_utf8: bool,
    /// The encoding of the source, which a file without one of its own has, and that of the file at hand
    /// ([`crate::util::byte_encoding_of`]): a copybook may have one of its own.
    source_encoding: Option<String>,
    last_file: crate::util::LastFile,
    /// The tab length and tab stops of the project, for [`Tabs::PaddedAsTheProject`].
    stops_of_project: (i32, crate::util::TabStops),
}

impl SourceCharacters {
    pub fn new(source: Box<dyn Source>, characters: Rc<Cell<Characters>>) -> SourceCharacters {
        let encoding: Option<Rc<str>> = crate::util::byte_encoding().map(Rc::from);
        let in_utf8 = cobaltite_core::util::is_utf8(encoding.as_deref());
        SourceCharacters { source, unseen: Unseen::default(), characters, ended: None, ends_line: false, problems: Vec::new(), not_done: Vec::new(), source_encoding: encoding.as_deref().map(str::to_string), encoding, in_utf8, last_file: Default::default(), stops_of_project: (1, crate::util::TabStops::new()) }
    }

    /// With the tab length and the tab stops of the project.
    pub fn with_stops_of_project(self, tab_length: i32, tab_stops: crate::util::TabStops) -> SourceCharacters {
        SourceCharacters { stops_of_project: (tab_length, tab_stops), ..self }
    }

    /// What cannot be read as it is not known what Micro Focus does: a NUL character which is not before a
    /// control character, or before a tab or the end of a line.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// Their lines. A character x"1A" may end the source.
    pub fn lines_not_done(&self) -> &LinesNotDone {
        &self.not_done
    }

    /// The line as it is read, with [`Tag::KEPT_DOUBLE_BYTE_SPACES`] if CONVSPACE and NODBSPACE would convert a
    /// double-byte space, U+3000, of a source in UTF-8. CONVSPACE "converts double-byte space characters in
    /// COBOL source files to single-byte spaces on input" (HRCDRHCDIR26), and with NODBSPACE "the double-byte
    /// space character was two ASCII space characters (x"2020")" (HRCDRHCDIR2J): two bytes for the two of a
    /// DBCS code. In UTF-8 U+3000 has three bytes, and so three columns; neither page, in Visual COBOL 8.0
    /// and 11.0, Enterprise Developer 12.0 or cyadir of Object COBOL 4.1 and Server Express 2.0 and 4.0 SP2,
    /// nor any other found, tells how many single-byte spaces it becomes there (docs/evidence/README.md,
    /// convspace-utf8). The space stays as it is, and [`crate::sources::ProgramArea`] refuses it where the
    /// number matters, once the areas of the line are known.
    fn mark_kept_spaces(characters: Characters, in_utf8: bool, read: Data) -> Data {
        let kept = match &read {
            Data::Token(t) if characters.splits_spaces() && in_utf8 && t.text().contains('\u{3000}') => Some(t.with_tags(&[Tag::KEPT_DOUBLE_BYTE_SPACES])),
            _ => None,
        };
        kept.map_or(read, Data::Token)
    }

    fn read(&mut self) -> Option<Data> {
        loop {
            let d = self.source.next()?;
            let Data::Token(t) = &d else { return Some(d) };
            let file = t.replaced().cloned();
            if let Some(ended) = &self.ended {
                let is_same = match (ended, &file) {
                    (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => false,
                };
                if is_same {
                    if self.ends_line && t.has_tag(Tag::END_OF_LINE) {
                        self.ends_line = false;
                        return Some(d);
                    }
                    continue;
                }
                self.ended = None;
            }
            if t.has_tag(Tag::END_OF_LINE) {
                return Some(d);
            }
            let characters = self.characters.get();
            // The double-byte spaces before the tabs, whose stops count the columns. In UTF-8 they stay,
            // tagged for ProgramArea (`Characters::splits_spaces`, `SourceCharacters::mark_kept_spaces`).
            // A count of references, not a copy of the name, for each line.
            let own = self.last_file.byte_encoding(t.start().resource(), &self.source_encoding);
            let (encoding, in_utf8) = match own == self.source_encoding {
                true => (self.encoding.clone(), self.in_utf8),
                false => (own.as_deref().map(Rc::from), cobaltite_core::util::is_utf8(own.as_deref())),
            };
            let (tab_length, tab_stops) = &self.stops_of_project;
            let columns_of = |c| crate::util::source_columns(c, encoding.as_deref()) as usize;
            let tabs = |t: TokenRef| {
                let t = if characters.splits_spaces() && !in_utf8 && t.text().contains('\u{3000}') { tokens::with_single_byte_spaces(&t) } else { t };
                match characters.tabs.every() {
                    Some(every) if t.text().contains('\t') => tokens::with_tab_stops(&t, every, columns_of),
                    None if characters.tabs == Tabs::PaddedAsTheProject && t.text().contains('\t') => {
                        let spaces = |column: usize| crate::util::column_after(column as i32 - 1, '\t', *tab_length, tab_stops, None) as usize + 1 - column;
                        tokens::with_padded_tabs(&t, Some(spaces), columns_of)
                    }
                    _ => t,
                }
            };
            if characters.ends_at_1a == Some(false) && !characters.null_escapes {
                let read = match characters.tabs {
                    Tabs::AsTheProject if !characters.splits_spaces() => d,
                    _ => Data::Token(tabs(t.clone())),
                };
                return Some(Self::mark_kept_spaces(characters, in_utf8, read));
            }
            let text: Vec<char> = t.text().chars().collect();
            let (mut left_out, mut end) = (Vec::new(), None);
            let mut i = 0;
            while i < text.len() {
                match text[i] {
                    '\0' if characters.null_escapes && characters.as_written => {
                        i += 2;
                        continue;
                    }
                    '\0' if characters.null_escapes => {
                        let problem = match text.get(i + 1) {
                            None => Some("the end of a line"),
                            Some('\t') => Some("a tab"),
                            Some(&c) if !c.is_control() => Some("a character which can be printed"),
                            Some(_) => None,
                        };
                        if let Some(what) = problem {
                            let at = t.start();
                            let file = at.resource_name().map(|r| format!("{r}: ")).unwrap_or_default();
                            self.not_done.push((at.resource_name().map(str::to_string), at.linenumber, NotDone::OfLine));
                            self.problems.push(format!(
                                "{file}line {}: not supported: a NUL character before {what} with NULL-ESCAPE, as GUID-4B78F3D5 \
                                 only tells that it escapes other characters which cannot be printed",
                                at.linenumber
                            ));
                        }
                        left_out.push(i);
                        // The one after it is taken as it is.
                        i += 2;
                        continue;
                    }
                    '\u{1A}' if characters.ends_at_1a == Some(true) => {
                        end = Some(i);
                        break;
                    }
                    '\u{1A}' if characters.ends_at_1a.is_none() => {
                        let at = t.start();
                        let file = at.resource_name().map(|r| format!("{r}: ")).unwrap_or_default();
                        self.not_done.push((at.resource_name().map(str::to_string), at.linenumber, NotDone::FromHere));
                        self.problems.push(format!(
                            "{file}line {}: not supported: a character x\"1A\", which ends the source with EOF-1A, the default \
                             on Windows, and not with NOEOF-1A, that of UNIX (GUID-F58A04C3), when the platform is not \
                             known: set `platform = 'windows'` or `'unix'` in a rule file, given by `--rules` or by `rules = [...]` in \
                             cobaltite.toml, or EOF-1A or NOEOF-1A",
                            at.linenumber
                        ));
                    }
                    _ => {}
                }
                i += 1;
            }
            // Of a line with nothing but a NUL character nothing is left: it is an empty line, which has only its end.
            let rest_of = |t: &TokenRef| match left_out.is_empty() {
                true => Some(t.clone()),
                false => tokens::without(t, &left_out),
            };
            let Some(end) = end else {
                let Some(rest) = rest_of(t) else { continue };
                return Some(Self::mark_kept_spaces(characters, in_utf8, Data::Token(tabs(rest))));
            };
            // The rest of the file is not there, but for the end of this line.
            self.ended = Some(file);
            self.ends_line = true;
            if end == 0 {
                continue;
            }
            let Some(rest) = rest_of(&tokens::subtoken(t, 0, end)) else { continue };
            return Some(Self::mark_kept_spaces(characters, in_utf8, Data::Token(tabs(rest))));
        }
    }
}

impl Source for SourceCharacters {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.read(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
