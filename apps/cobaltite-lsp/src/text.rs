//! Positions in a text. The parser counts characters, from the start of the
//! file or as a line and column from 1; LSP counts lines from 0 and, within a
//! line, UTF-16 code units.

use lsp_types::{Position, Range};

pub struct Text {
    chars: Vec<char>,
    /// Where each line starts, as LSP counts lines: a lone CR ends one too.
    lines: Vec<usize>,
    /// Where each line starts as the parser counts lines, whose places [`Text::offset_at`] takes: a lone CR ends
    /// none (`cobaltite_core::sources::line_endings::source_endings`, T0411), unless the file is read with one ending a
    /// line (`cr_ends_lines`, Micro Focus with USR001 accepted).
    source_lines: Vec<std::ops::Range<usize>>,
}

impl Text {
    /// `cr_ends_lines` as the parser reads the file (`cobaltite_backend::session::cr_ends_lines`), given rather than
    /// taken from the thread, which need not be that of the parse (T0429).
    pub fn new(text: &str, cr_ends_lines: bool) -> Text {
        let chars: Vec<char> = text.chars().collect();
        let ends_line = |i: usize| chars[i] == '\n' || (chars[i] == '\r' && chars.get(i + 1) != Some(&'\n'));
        let lines = std::iter::once(0).chain((0..chars.len()).filter(|&i| ends_line(i)).map(|i| i + 1)).collect();
        let mut source_lines = Vec::new();
        let mut start = 0;
        for (at, len) in cobaltite_core::sources::line_endings::source_endings_for(&chars, cr_ends_lines) {
            source_lines.push(start..at);
            start = at + len;
        }
        source_lines.push(start..chars.len());
        Text { chars, lines, source_lines }
    }

    /// A line, counted from 0, without its end.
    fn line(&self, line: usize) -> std::ops::Range<usize> {
        let Some(&start) = self.lines.get(line) else { return self.chars.len()..self.chars.len() };
        let mut end = self.lines.get(line + 1).copied().unwrap_or(self.chars.len());
        while end > start && matches!(self.chars[end - 1], '\r' | '\n') {
            end -= 1;
        }
        start..end
    }

    fn line_of(&self, offset: usize) -> usize {
        self.lines.partition_point(|&start| start <= offset) - 1
    }

    pub fn position(&self, offset: usize) -> Position {
        let number = self.line_of(offset.min(self.chars.len()));
        let line = self.line(number);
        let before = &self.chars[line.start..offset.clamp(line.start, line.end)];
        Position::new(number as u32, before.iter().map(|c| c.len_utf16() as u32).sum())
    }

    pub fn range(&self, start: usize, end: usize) -> Range {
        Range::new(self.position(start), self.position(end.max(start)))
    }

    pub fn offset(&self, position: Position) -> usize {
        let line = self.line(position.line as usize);
        let mut units = 0;
        for i in line.clone() {
            units += self.chars[i].len_utf16() as u32;
            if units > position.character {
                return i;
            }
        }
        line.end
    }

    /// The offset of a line and column which count from 1. The column is the position of a
    /// character in its line, as the places of the backend have it (`position_in_line`), not the
    /// column of the reader, which counts tabs to their stop, two for a character of full width,
    /// and bytes of the encoding where the dialect says so (`Dialect::counts_bytes`).
    /// The line is one of the parser, which a lone CR does not end, unlike a line of LSP (T0411).
    pub fn offset_at(&self, line: u32, column: u32) -> usize {
        let Some(line) = self.source_lines.get(line.saturating_sub(1) as usize) else { return self.chars.len() };
        (line.start + column.saturating_sub(1) as usize).min(line.end)
    }

    /// The text between two offsets.
    pub fn slice(&self, start: usize, end: usize) -> String {
        let end = end.min(self.chars.len());
        self.chars[start.min(end)..end].iter().collect()
    }

    /// The end of the word at an offset, or of the one character there.
    pub fn word_end(&self, start: usize) -> usize {
        let end = self.line(self.line_of(start)).end.max(start);
        let is_word = |c: &char| c.is_alphanumeric() || matches!(c, '-' | '_');
        let length = self.chars[start..end].iter().take_while(|c| is_word(c)).count();
        (start + length.max(1)).min(end)
    }

    /// What is in a line up to an offset, without the spaces around it.
    pub fn line_before(&self, offset: usize) -> (usize, usize) {
        let offset = offset.min(self.chars.len());
        let line = self.line(self.line_of(offset));
        let end = offset.min(line.end);
        let start = (line.start..end).find(|&i| !self.chars[i].is_whitespace()).unwrap_or(line.start);
        (start, self.trim_end(start, end))
    }

    /// The end of the line of an offset, without spaces, but not beyond `end`.
    pub fn line_end(&self, start: usize, end: usize) -> usize {
        self.trim_end(start, end.min(self.line(self.line_of(start)).end).max(start))
    }

    fn trim_end(&self, start: usize, end: usize) -> usize {
        (start..end).rev().find(|&i| !self.chars[i].is_whitespace()).map_or(start, |i| i + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_utf_16_and_all_line_ends() {
        // 𠮷 takes two code units.
        let t = Text::new("a𠮷b\r\n日本 X\rlast\n", false);
        for (offset, line, character) in [(0, 0, 0), (2, 0, 3), (3, 0, 4), (5, 1, 0), (8, 1, 3), (10, 2, 0), (15, 3, 0)] {
            let p = Position::new(line, character);
            assert_eq!(t.position(offset), p);
            assert_eq!(t.offset(p), offset);
        }
        // Within the surrogates, and beyond the end of a line and of the text.
        assert_eq!(t.offset(Position::new(0, 2)), 1);
        assert_eq!(t.offset(Position::new(0, 99)), 3);
        assert_eq!(t.offset(Position::new(99, 0)), 15);
        assert_eq!(t.position(4), Position::new(0, 4));
        assert_eq!(t.position(99), Position::new(3, 0));
        assert_eq!(t.offset_at(2, 4), 8);
    }

    /// The places of the parser count lines as it does, where a lone CR ends none and LF and CR LF mix; LSP
    /// counts a lone CR as the end of a line, so a place after one is on a later line of the editor (T0411).
    #[test]
    fn places_of_the_parser_after_a_lone_cr_and_mixed_endings() {
        // Lines of the parser: "a", "b\rc", "d", "e"; of LSP: "a", "b", "c", "d", "e".
        let t = Text::new("a\r\nb\rc\nd\r\ne", false);
        assert_eq!(t.offset_at(2, 3), 5);
        assert_eq!(t.position(t.offset_at(2, 3)), Position::new(2, 0));
        assert_eq!(t.offset_at(3, 1), 7);
        assert_eq!(t.position(t.offset_at(3, 1)), Position::new(3, 0));
        assert_eq!(t.position(t.offset_at(4, 1)), Position::new(4, 0));
        // Beyond the end of a line of the parser, and of the text.
        assert_eq!(t.offset_at(2, 9), 6);
        assert_eq!(t.offset_at(9, 1), 11);
    }

    /// A file read with a lone CR ending a line (Micro Focus with USR001 accepted, GUID-69AC447D) has the lines of LSP
    /// as the parser counts them, whichever thread builds the text (T0429).
    #[test]
    fn places_of_the_parser_where_a_cr_ends_a_line_usr001_guid_69ac447d() {
        // Lines of the parser and of LSP alike: "a", "b", "c", "d", "e".
        for on in [false, true] {
            cobaltite_core::sources::line_endings::set_thread_cr_ends_lines(on);
            let t = Text::new("a\r\nb\rc\nd\r\ne", true);
            assert_eq!(t.offset_at(3, 1), 5);
            assert_eq!(t.position(t.offset_at(3, 1)), Position::new(2, 0));
            assert_eq!(t.offset_at(5, 1), 10);
            assert_eq!(t.position(t.offset_at(5, 1)), Position::new(4, 0));
        }
        cobaltite_core::sources::line_endings::set_thread_cr_ends_lines(false);
    }

    #[test]
    fn words_and_lines() {
        let t = Text::new("  MOVE A-1 TO B.  \nX", false);
        assert_eq!(t.word_end(7), 10);
        assert_eq!(t.word_end(15), 16);
        assert_eq!(t.word_end(20), 20);
        assert_eq!(t.line_before(17), (2, 16));
        assert_eq!(t.line_end(2, 99), 16);
        assert_eq!(t.slice(7, 10), "A-1");
        assert_eq!(t.slice(18, 99), "\nX");
        assert_eq!(Text::new("", false).position(0), Position::new(0, 0));
    }
}
