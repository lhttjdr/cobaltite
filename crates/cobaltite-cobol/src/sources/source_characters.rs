//! What some characters of a source are, as the directives EOF-1A, NULL-ESCAPE and SOURCETABSTOP of
//! Micro Focus tell: a character x"1A" ends the source file (GUID-F58A04C3 of Visual COBOL 11.0), a
//! character x"00" is an escape character for other characters which cannot be printed
//! (GUID-4B78F3D5), and a tab is padded with spaces to its stop (HRCDRHCDIRCE).
//!
//! It reads the lines as they are split, before the directives: [`CompilerDirectives`](super::CompilerDirectives)
//! changes what it does after each `$SET` through the [`Characters`] which both share.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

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
}

/// The characters as they are.
impl Default for Characters {
    fn default() -> Characters {
        Characters { ends_at_1a: Some(false), null_escapes: false, tabs: Tabs::default() }
    }
}

/// What a tab of a source is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tabs {
    /// As the tab length and tab stops of the project tell.
    #[default]
    AsTheProject,
    /// SOURCETABSTOP"n": padded with spaces to the next stop, every n columns from the first.
    Stops(usize),
    /// NO-SOURCETABSTOP: a tab as it is, x"09", in one column.
    OneColumn,
}

impl Tabs {
    /// What [`tokens::with_tab_stops`] takes, unless the project tells.
    fn every(self) -> Option<Option<usize>> {
        match self {
            Tabs::AsTheProject => None,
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
}

impl SourceCharacters {
    pub fn new(source: Box<dyn Source>, characters: Rc<Cell<Characters>>) -> SourceCharacters {
        SourceCharacters { source, unseen: Unseen::default(), characters, ended: None, ends_line: false, problems: Vec::new() }
    }

    /// What cannot be read as it is not known what Micro Focus does: a NUL character which is not before a
    /// control character, or before a tab or the end of a line.
    pub fn problems(&self) -> &[String] {
        &self.problems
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
            let tabs = |t: TokenRef| match characters.tabs.every() {
                Some(every) if t.text().contains('\t') => tokens::with_tab_stops(&t, every),
                _ => t,
            };
            if characters.ends_at_1a == Some(false) && !characters.null_escapes {
                return Some(match characters.tabs {
                    Tabs::AsTheProject => d,
                    _ => Data::Token(tabs(t.clone())),
                });
            }
            let text: Vec<char> = t.text().chars().collect();
            let (mut left_out, mut end) = (Vec::new(), None);
            let mut i = 0;
            while i < text.len() {
                match text[i] {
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
            let Some(end) = end else {
                return Some(Data::Token(tabs(if left_out.is_empty() { t.clone() } else { tokens::without(t, &left_out) })));
            };
            // The rest of the file is not there, but for the end of this line.
            self.ended = Some(file);
            self.ends_line = true;
            if end == 0 {
                continue;
            }
            let head = tokens::subtoken(t, 0, end);
            return Some(Data::Token(tabs(if left_out.is_empty() { head } else { tokens::without(&head, &left_out) })));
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
