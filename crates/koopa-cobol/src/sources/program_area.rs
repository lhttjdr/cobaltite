use std::any::Any;
use std::collections::VecDeque;

use koopa_core::data::tokens;
use koopa_core::sources::{Source, Unseen};
use koopa_core::{Data, Tag, TokenRef};

use super::SourceFormat;
use crate::util::{char_index_for_column, char_width_in_columns, width_in_columns, TabStops};

const AREA_TAGS: [Tag; 4] = [Tag::PROGRAM_TEXT_AREA, Tag::COMMENT, Tag::SKIPPED, Tag::COMPILER_DIRECTIVE];
const COBOL_AREA_TAGS: [Tag; 3] = [Tag::SEQUENCE_NUMBER_AREA, Tag::INDICATOR_AREA, Tag::IDENTIFICATION_AREA];

/// Takes individual lines and splits them up into the different program
/// areas, as defined by their [`SourceFormat`]
/// (`koopa.cobol.sources.ProgramArea`).
pub struct ProgramArea {
    source: Box<dyn Source>,
    unseen: Unseen,
    tab_length: i32,
    tab_stops: TabStops,
    pending_tokens: VecDeque<TokenRef>,
    cheap_tabs: bool,
}

/// Does the character, found in the indicator area, mark a comment line ?
pub fn indicates_comment(c: char) -> bool {
    matches!(c, '*' | '/' | '$' | 'D' | 'd')
}

/// Where the `>>D` starting a line ends, if there is one.
fn debugging_indicator_end(text: &str, program_text_from: usize) -> Option<usize> {
    let chars: Vec<char> = text.chars().collect();
    let start = chars.windows(2).position(|w| w == ['>', '>'])?;
    let blank_before = chars.get(program_text_from..start)?.iter().all(|c| c.is_whitespace());
    let is_d = matches!(chars.get(start + 2), Some('D' | 'd'));
    let blank_after = chars.get(start + 3).is_none_or(|c| c.is_whitespace());
    (blank_before && is_d && blank_after).then_some(start + 3)
}

impl ProgramArea {
    pub fn new(source: Box<dyn Source>, tab_length: i32, tab_stops: TabStops) -> ProgramArea {
        let cheap_tabs = tab_length == 1 && tab_stops.undefined();
        ProgramArea { source, unseen: Unseen::default(), tab_length, tab_stops, pending_tokens: VecDeque::new(), cheap_tabs }
    }

    fn nxt1(&mut self) -> Option<Data> {
        if let Some(t) = self.pending_tokens.pop_front() {
            return Some(Data::Token(t));
        }

        let d = self.source.next()?;
        let t = match &d {
            Data::Token(t) => t.clone(),
            _ => return Some(d),
        };

        // End of lines are marked as program text, as they count towards
        // whitespace.
        if t.has_tag(Tag::END_OF_LINE) {
            return Some(Data::Token(t.with_tags(&[Tag::PROGRAM_TEXT_AREA])));
        }

        // Anything which already has program area information gets passed
        // along as-is (e.g. parts of a line seen again after a COPY).
        if t.has_any_tag(&AREA_TAGS) || t.has_any_tag(&COBOL_AREA_TAGS) {
            return Some(d);
        }

        self.tokenize_line(&t);
        self.pending_tokens.pop_front().map(Data::Token)
    }

    fn tokenize_line(&mut self, line: &TokenRef) {
        let text = line.text();
        if text.is_empty() {
            // No text. Shouldn't really happen; but better safe than sorry.
            self.pending_tokens.push_back(line.clone());
            return;
        }

        let format = SourceFormat::for_token(line);

        // The debugging indicator of GnuCOBOL. It may be anywhere on the
        // line, and works in all formats. (Java did not know it.)
        if let Some(end) = debugging_indicator_end(text, if format == SourceFormat::FREE { 0 } else { 7 }) {
            let indicator = tokens::subtoken(line, 0, end);
            self.pending_tokens.push_back(indicator.with_tags(&[Tag::INDICATOR_AREA, format.tag()]));
            if end < line.len() {
                let rest = tokens::subtoken_from(line, end);
                self.pending_tokens.push_back(rest.with_tags(&[Tag::COMMENT, format.tag()]));
            }
            return;
        }

        match format {
            SourceFormat::FREE => {
                let mut chars = text.chars();
                let c = chars.next().unwrap_or(' ');
                if c == 'D' || c == 'd' {
                    // Only an indicator if followed by a space. (Java would
                    // throw on a line holding just "D"; here that line is
                    // program text.)
                    if chars.next() == Some(' ') {
                        self.extract(line, 0, 1, Tag::INDICATOR_AREA, format);
                        self.extract(line, 1, -1, Tag::COMMENT, format);
                    } else {
                        self.extract_all(line, Tag::PROGRAM_TEXT_AREA);
                    }
                } else if indicates_comment(c) {
                    self.extract(line, 0, 1, Tag::INDICATOR_AREA, format);
                    self.extract(line, 1, -1, Tag::COMMENT, format);
                } else {
                    self.extract_all(line, Tag::PROGRAM_TEXT_AREA);
                }
            }
            SourceFormat::FIXED | SourceFormat::VARIABLE => {
                self.extract(line, 0, 6, Tag::SEQUENCE_NUMBER_AREA, format);
                let indicator = self.extract(line, 6, 7, Tag::INDICATOR_AREA, format);
                let line_is_comment =
                    indicator.and_then(|i| i.char_at(0)).map(indicates_comment).unwrap_or(false);
                let area = if line_is_comment { Tag::COMMENT } else { Tag::PROGRAM_TEXT_AREA };
                if format == SourceFormat::FIXED {
                    self.extract(line, 7, 72, area, format);
                    self.extract(line, 72, -1, Tag::IDENTIFICATION_AREA, format);
                } else {
                    self.extract(line, 7, -1, area, format);
                }
            }
        }
    }

    fn extract(&mut self, line: &TokenRef, start: i32, end: i32, tag: Tag, format: SourceFormat) -> Option<TokenRef> {
        let columns = self.width_in_columns(line);
        if start >= columns {
            return None;
        }
        let start_index = self.character_index_for_column(line, start);
        let end_index = if end >= 0 { self.character_index_for_column(line, end) } else { line.len() };
        if end_index <= start_index {
            return None;
        }
        let extracted = tokens::subtoken(line, start_index, end_index).with_tags(&[tag, format.tag()]);
        self.pending_tokens.push_back(extracted.clone());
        Some(extracted)
    }

    fn extract_all(&mut self, line: &TokenRef, tag: Tag) {
        self.pending_tokens.push_back(line.with_tags(&[tag]));
    }

    /// How many columns wide is the line, applying tab stops and tab length
    /// to tab characters ? Tab stops take precedence.
    fn width_in_columns(&self, line: &TokenRef) -> i32 {
        let text = line.text();
        if self.cheap_tabs {
            return width_in_columns(text);
        }
        let mut columns = 0;
        for c in text.chars() {
            columns = self.advance(columns, c);
        }
        columns
    }

    fn advance(&self, columns: i32, c: char) -> i32 {
        if c == '\t' {
            let stop = self.tab_stops.tab_stop_after(columns);
            if stop > columns {
                stop
            } else {
                columns + self.tab_length
            }
        } else {
            columns + char_width_in_columns(c)
        }
    }

    /// The inverse of `width_in_columns`: which character index matches the
    /// given column ?
    fn character_index_for_column(&self, line: &TokenRef, column: i32) -> usize {
        if column <= 0 {
            return 0;
        }
        let text = line.text();
        if self.cheap_tabs {
            return if column < width_in_columns(text) { char_index_for_column(text, column) } else { line.len() };
        }
        let mut columns = 0;
        for (i, c) in text.chars().enumerate() {
            if column <= columns {
                return i;
            }
            columns = self.advance(columns, c);
        }
        line.len()
    }
}

impl Source for ProgramArea {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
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
