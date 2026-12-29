//! Resolving continuation lines (`koopa.cobol.sources.ContinuationOfLines`).
//!
//! The Java implementation marks fixed continuation indicators it has
//! already dealt with by adding a private `StatusOfIndicator.HANDLED` tag to
//! them, which is stripped again before the token leaves this source. The
//! Rust tag set is closed, so here every piece of data travelling through
//! this source's internal buffers carries a `handled` flag instead, with the
//! same semantics (it survives re-tagging and is dropped on output). The
//! same flag also marks a floating-continuation literal whose continuation
//! was given up on, which Java would retry forever (see
//! `handle_floating_continuation_indicator`).

use std::any::Any;
use std::collections::VecDeque;

use cobaltite_core::data::tokens;
use cobaltite_core::sources::{Source, TokenSeparationLogic, Unseen};
use cobaltite_core::{Data, Tag, TokenRef};

use super::{get_line, SourceFormat};
use crate::util::is_not_blank;

/// Data plus the internal "indicator has been handled" status.
#[derive(Clone)]
struct Item {
    data: Data,
    handled: bool,
}

impl Item {
    fn new(data: Data) -> Item {
        Item { data, handled: false }
    }

    fn token(t: TokenRef) -> Item {
        Item::new(Data::Token(t))
    }

    fn as_token(&self) -> Option<&TokenRef> {
        self.data.as_token()
    }
}

type Line = VecDeque<Item>;

pub struct ContinuationOfLines {
    source: Box<dyn Source>,
    unseen: Unseen,
    pending: VecDeque<Item>,
    /// Lines read ahead. `None` stands for the end of the input having been
    /// reached (Java stored `null` in this list).
    pending_lines: VecDeque<Option<Line>>,
    joins_closed_literals: bool,
}

impl ContinuationOfLines {
    pub fn new(source: Box<dyn Source>) -> ContinuationOfLines {
        ContinuationOfLines {
            source,
            unseen: Unseen::default(),
            pending: VecDeque::new(),
            pending_lines: VecDeque::new(),
            joins_closed_literals: false,
        }
    }

    /// Whether `"x"` continued by `"y"` is the literal `"x""y"`, as with Micro Focus: the first character of the line with the hyphen
    /// follows the last one of the line before, and only a literal without its closing quotation mark takes the mark away
    /// (HRLHLHCPRO01U070). GnuCOBOL 3.2 joins the two without the mark (measured).
    pub fn joining_closed_literals(self, joins: bool) -> ContinuationOfLines {
        ContinuationOfLines { joins_closed_literals: joins, ..self }
    }

    fn nxt1(&mut self) -> Option<Data> {
        if self.pending.is_empty() {
            let line = self.get_logical_line()?;
            self.pending.extend(line);
        }
        // The internal status never leaks: only the data is returned.
        self.pending.pop_front().map(|i| i.data)
    }

    fn get_logical_line(&mut self) -> Option<Line> {
        loop {
            // No more lines ?
            let mut line = self.get_pending_line()?;

            // A blank line is returned as is.
            if is_blank(&line) {
                return Some(line);
            }

            // Does the line have an incomplete literal, or one with a
            // floating continuation indicator ?
            if has_incomplete_token(&line) {
                // We need the next (non-empty, non-comment) source line to
                // build the continuation.
                let continuation = match self.grab_next_source_line() {
                    Some(c) => c,
                    // There isn't one ? Then we just bail out. (Java logged
                    // an error: "No next source line, so can not continue
                    // (wrong source format ?)".)
                    None => return Some(line),
                };

                // Resolve the continuation, then make the entire line
                // pending for another pass.
                let resolved = self.handle_incomplete_token(&mut line, continuation);
                self.pending_lines.push_front(Some(resolved));
                continue;
            }

            // The next (non-empty, non-comment) source line may still choose
            // to continue this one.
            let next_source_line = self.grab_next_source_line();
            if let Some(next) = next_source_line {
                let indicator = find_fixed_indicator(&next);
                if indicator.map(is_fixed_continuation_indicator).unwrap_or(false) {
                    let resolved = self.handle_fixed_continuation(line, next);
                    self.pending_lines.push_front(Some(resolved));
                    continue;
                }
                self.pending_lines.push_back(Some(next));
            } else {
                self.pending_lines.push_back(None);
            }

            // The line neither wants to be continued, nor is continued.
            return Some(line);
        }
    }

    fn handle_incomplete_token(&mut self, continued_line: &mut Line, continuing_line: Line) -> Line {
        let mut logical_line = Line::new();

        let incomplete = shift_to_incomplete_token(continued_line, &mut logical_line)
            .expect("line was checked to hold an incomplete token");

        if is_literal_with_floating_continuation_indicator(&incomplete) {
            self.handle_floating_continuation_indicator(logical_line, incomplete, continued_line, continuing_line)
        } else {
            self.handle_incomplete_string_literal(logical_line, incomplete, continued_line, continuing_line)
        }
    }

    fn handle_floating_continuation_indicator(
        &mut self,
        mut logical_line: Line,
        incomplete: TokenRef,
        continued_line: &mut Line,
        mut continuing_line: Line,
    ) -> Line {
        // "In the case of continuation with [a] floating literal continuation
        // indicator, the next line that is not a comment line or a blank line
        // is the continuation line. The first nonspace character in the
        // program-text area of the continuation line shall be a quotation
        // symbol matching the quotation symbol used in the opening delimiter.
        // The continuation starts with the character immediately after the
        // quotation symbol in the continuation line."

        let mut skipped = Line::new();
        let first_non_blank = shift_to_first_non_blank(&mut continuing_line, &mut skipped);

        let first_non_blank = match first_non_blank {
            Some(f) if f.as_token().map(|t| t.has_tag(Tag::STRING)).unwrap_or(false) => f,
            other => {
                // We need a string to continue the floating one. We ignore
                // the continuation and try to carry on.
                if let Some(f) = other {
                    continuing_line.push_front(f);
                }
                while let Some(s) = skipped.pop_back() {
                    continuing_line.push_front(s);
                }
                self.pending_lines.push_back(Some(continuing_line));

                // Deviation (infinite-loop guard): Java pushes the token back
                // still tagged INCOMPLETE, so `get_logical_line` finds it
                // again, grabs the same non-string continuing line again, and
                // loops forever. Here the token is marked as handled: it is
                // emitted exactly as it came in (still `STRING INCOMPLETE`,
                // the `-` included), no further continuation is attempted for
                // it, and the continuing line is processed normally
                // afterwards.
                logical_line.push_back(Item { data: Data::Token(incomplete), handled: true });
                logical_line.append(continued_line);
                return logical_line;
            }
        };
        let first_non_blank = first_non_blank.as_token().cloned().expect("token");

        let position_of_floating_indicator = incomplete.len() - 2;
        let start_of_literal =
            tokens::subtoken(&incomplete, 0, position_of_floating_indicator).without_tags(&[Tag::INCOMPLETE]);

        let floating_indicator = tokens::subtoken_from(&incomplete, position_of_floating_indicator)
            .without_tags(&[Tag::PROGRAM_TEXT_AREA, Tag::INCOMPLETE])
            .with_tags(&[Tag::SKIPPED]);

        let leading_quote = tokens::subtoken(&first_non_blank, 0, 1)
            .with_tags(&[Tag::SKIPPED])
            .without_tags(&[Tag::INCOMPLETE, Tag::PROGRAM_TEXT_AREA]);
        let continuation_of_literal = tokens::subtoken_from(&first_non_blank, 1);

        logical_line.push_back(Item::token(start_of_literal));
        logical_line.push_back(Item::token(floating_indicator));
        shift_all_and_skip(continued_line, &mut logical_line);
        shift_all_and_skip(&mut skipped, &mut logical_line);
        logical_line.push_back(Item::token(leading_quote));
        logical_line.push_back(Item::token(continuation_of_literal));
        logical_line.append(&mut continuing_line);

        logical_line
    }

    fn handle_incomplete_string_literal(
        &mut self,
        mut logical_line: Line,
        incomplete: TokenRef,
        continued_line: &mut Line,
        mut continuing_line: Line,
    ) -> Line {
        // This can only occur in FIXED or VARIABLE format.
        let format = SourceFormat::for_token(&incomplete);

        // The continuation line should have a fixed continuation indicator.
        let has_indicator = find_fixed_indicator(&continuing_line).map(is_fixed_continuation_indicator).unwrap_or(false);

        if !has_indicator {
            // No continuation indicator ? That's unexpected, but not
            // impossible (e.g. incomplete string literals inside pseudo
            // text).
            self.handle_missing_continuation(&mut logical_line, &incomplete, continued_line, continuing_line);
            return logical_line;
        }

        // 'The continuation line must contain a hyphen in the indicator area,
        // and the first nonblank character must be a quotation mark. The
        // continuation of the literal begins with the character immediately
        // following the quotation mark.'

        let mut skipped = Line::new();
        let continuation = shift_to_first_non_blank(&mut continuing_line, &mut skipped);

        let continuation = match continuation {
            Some(c) if c.as_token().map(|t| t.has_tag(Tag::STRING)).unwrap_or(false) => c,
            other => {
                // Not according to spec. We ignore the continuation and try
                // to carry on: first restore the continuing line, then handle
                // the problem.
                if let Some(c) = other {
                    continuing_line.push_front(c);
                }
                while let Some(s) = skipped.pop_back() {
                    continuing_line.push_front(s);
                }
                self.handle_missing_continuation(&mut logical_line, &incomplete, continued_line, continuing_line);
                return logical_line;
            }
        };

        self.compose_full_literal(
            format,
            &mut logical_line,
            &incomplete,
            continued_line,
            &mut skipped,
            continuation.as_token().cloned().expect("token"),
            continuing_line,
        );

        logical_line
    }

    fn handle_missing_continuation(
        &mut self,
        logical_line: &mut Line,
        incomplete: &TokenRef,
        continued_line: &mut Line,
        continuing_line: Line,
    ) {
        // Split off the opening quote, and split the rest of the incomplete
        // literal into tokens. Then push everything we have, except for the
        // next source line, as the logical line.

        // If the incomplete literal is itself a continuation with nothing but
        // a quote, that quote was skipped already, and nothing is left to
        // split. (Java throws here.)
        if !incomplete.is_empty() {
            let opening_quote =
                tokens::subtoken(incomplete, 0, 1).with_tags(&[Tag::SEPARATOR]).without_tags(&[Tag::INCOMPLETE]);
            logical_line.push_back(Item::token(opening_quote));

            let rest = tokens::subtoken_from(incomplete, 1).without_tags(&[Tag::INCOMPLETE]);
            for t in TokenSeparationLogic::apply(&rest) {
                logical_line.push_back(Item::token(t));
            }
        }

        // The remainder of the line.
        logical_line.append(continued_line);

        // The line we expected to have a continuation is made pending, as it
        // may still contain something to be continued itself.
        self.pending_lines.push_back(Some(continuing_line));
    }

    #[allow(clippy::too_many_arguments)]
    fn compose_full_literal(
        &mut self,
        _format: SourceFormat,
        logical_line: &mut Line,
        incomplete: &TokenRef,
        continued_line: &mut Line,
        skipped: &mut Line,
        continuation: TokenRef,
        mut continuing_line: Line,
    ) {
        let leading_quote = tokens::subtoken(&continuation, 0, 1)
            .with_tags(&[Tag::SKIPPED])
            .without_tags(&[Tag::INCOMPLETE, Tag::PROGRAM_TEXT_AREA]);
        let continuation_of_literal = tokens::subtoken_from(&continuation, 1);

        logical_line.push_back(Item::token(incomplete.without_tags(&[Tag::INCOMPLETE])));
        shift_all_and_skip(continued_line, logical_line);
        // (Java would throw on a pending end-of-input marker here; it is
        // skipped instead.)
        // These are blank lines and comments. The line ends must not end the
        // literal, as they do in Java.
        while let Some(line) = self.pending_lines.pop_front() {
            for mut d in line.into_iter().flatten() {
                if let Some(t) = d.as_token().filter(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA)) {
                    d.data = Data::Token(t.with_tags(&[Tag::SKIPPED]).without_tags(&[Tag::PROGRAM_TEXT_AREA]));
                }
                logical_line.push_back(d);
            }
        }
        shift_all_and_skip(skipped, logical_line);
        logical_line.push_back(Item::token(leading_quote));
        logical_line.push_back(Item::token(continuation_of_literal));
        logical_line.append(&mut continuing_line);
    }

    fn handle_fixed_continuation(&mut self, mut continued_line: Line, continuing_line: Line) -> Line {
        // 'If there is a hyphen in the indicator area of a line, the first
        // nonblank character of the continuation line immediately follows the
        // last nonblank character of the continued line without an
        // intervening space.'
        //
        // Except that: 'If an alphanumeric or national literal that is to be
        // continued on the next line has as its last character a quotation
        // mark in column 72, the continuation line must start with two
        // consecutive quotation marks.'

        let last_token = find_last_program_text_other_than_eoln(&continued_line);
        match last_token {
            None => {
                // Continuing an empty line ? Ignore the continuation.
                self.pending_lines.push_back(Some(continuing_line));
                continued_line
            }
            Some(t) if !t.has_tag(Tag::STRING) => {
                handle_basic_non_blank_continuation(&mut continued_line, continuing_line)
            }
            Some(_) => self.handle_closed_literal_continuation(continued_line, continuing_line),
        }
    }

    fn handle_closed_literal_continuation(&mut self, mut continued_line: Line, mut continuing_line: Line) -> Line {
        let mut end_of_continued_line = Line::new();
        let closed_literal = unshift_to_last_program_text_other_than_eoln(&mut continued_line, &mut end_of_continued_line)
            .expect("continued line was checked to hold program text");

        // The condition on column 72 is ignored (tabs; VARIABLE format).

        let mut start_of_continuing_line = Line::new();
        let first_non_blank = shift_to_first_non_blank(&mut continuing_line, &mut start_of_continuing_line);

        // The first non-blank must be two consecutive quotation marks, which
        // the token separation makes a string of length two.
        let ok = first_non_blank
            .as_ref()
            .and_then(|i| i.as_token())
            .map(|t| t.has_tag(Tag::STRING) && t.len() == 2)
            .unwrap_or(false);

        // The mark at the end of the one and that at the start of the other are the two which stand for one in a literal.
        let opens_as_closed = |i: &Item| {
            let (Some(first), Some(closed)) = (i.as_token(), closed_literal.as_token()) else { return false };
            first.has_tag(Tag::STRING) && first.text().chars().next() == closed.text().chars().last() && closed.len() > 1
        };
        if !ok && self.joins_closed_literals && first_non_blank.as_ref().is_some_and(opens_as_closed) {
            continued_line.push_back(closed_literal);
            shift_all_and_skip(&mut end_of_continued_line, &mut continued_line);
            mark_fixed_indicator_as_handled(&mut start_of_continuing_line);
            shift_all_and_skip(&mut start_of_continuing_line, &mut continued_line);
            continued_line.extend(first_non_blank);
            continued_line.append(&mut continuing_line);
            return continued_line;
        }

        if !ok {
            // Not according to spec. We ignore the continuation and try to
            // carry on.
            continued_line.push_back(closed_literal);
            continued_line.append(&mut end_of_continued_line);

            // Still mark the continuation indicator as handled, so we don't
            // try to handle it again.
            mark_fixed_indicator_as_handled(&mut start_of_continuing_line);

            if let Some(f) = first_non_blank {
                continuing_line.push_front(f);
            }
            while let Some(s) = start_of_continuing_line.pop_back() {
                continuing_line.push_front(s);
            }
            self.pending_lines.push_back(Some(continuing_line));

            return continued_line;
        }

        let first_non_blank = first_non_blank.and_then(|i| i.as_token().cloned()).expect("token");

        // The initial quote was meant to be discarded, so the entire line
        // was separated the wrong way. Redo that, with the quote removed.

        let first_quote = tokens::subtoken(&first_non_blank, 0, 1)
            .with_tags(&[Tag::SKIPPED])
            .without_tags(&[Tag::INCOMPLETE, Tag::PROGRAM_TEXT_AREA]);

        let second_quote = tokens::subtoken_from(&first_non_blank, 1).without_tags(&[Tag::PROGRAM_TEXT_AREA]);

        let mut end_of_continuing_line = Line::new();
        if let Some(last_text) =
            unshift_to_last_program_text_other_than_eoln(&mut continuing_line, &mut end_of_continuing_line)
        {
            continuing_line.push_back(last_text);
        }
        continuing_line.push_front(Item::token(second_quote));

        let format = SourceFormat::for_token(&first_non_blank);

        let line_tokens: Vec<TokenRef> = continuing_line.iter().filter_map(|i| i.as_token().cloned()).collect();
        let continuing_program_text = tokens::join(&line_tokens, &[format.tag(), Tag::PROGRAM_TEXT_AREA]);

        let mut continuing_tokens: VecDeque<TokenRef> = TokenSeparationLogic::apply(&continuing_program_text).into();
        let further_literal = continuing_tokens.pop_front().expect("at least the second quote");

        continued_line.push_back(closed_literal);
        shift_all_and_skip(&mut end_of_continued_line, &mut continued_line);

        mark_fixed_indicator_as_handled(&mut start_of_continuing_line);

        continuing_line.clear();
        shift_all_and_skip(&mut start_of_continuing_line, &mut continuing_line);
        continuing_line.push_back(Item::token(first_quote));
        continuing_line.push_back(Item::token(further_literal));
        continuing_line.extend(continuing_tokens.into_iter().map(Item::token));
        continuing_line.append(&mut end_of_continuing_line);

        self.pending_lines.push_back(Some(continuing_line));

        continued_line
    }

    fn grab_next_source_line(&mut self) -> Option<Line> {
        // Check the pending lines for a source line.
        let found = self.pending_lines.iter().position(|l| match l {
            None => true,
            Some(l) => !is_blank(l),
        });
        if let Some(i) = found {
            return self.pending_lines.remove(i).flatten();
        }

        // If there isn't one, grab more from the source.
        loop {
            let next = self.read_line();
            match next {
                None => return None,
                Some(l) if !is_blank(&l) => return Some(l),
                Some(l) => self.pending_lines.push_back(Some(l)),
            }
        }
    }

    fn get_pending_line(&mut self) -> Option<Line> {
        match self.pending_lines.pop_front() {
            None => self.read_line(),
            Some(l) => l,
        }
    }

    fn read_line(&mut self) -> Option<Line> {
        get_line(self.source.as_mut()).map(|l| l.into_iter().map(Item::new).collect())
    }
}

fn handle_basic_non_blank_continuation(continued_line: &mut Line, mut continuing_line: Line) -> Line {
    let mut skipped = Line::new();
    let last_non_blank = unshift_to_last_non_blank(continued_line, &mut skipped);
    let first_non_blank = shift_to_first_non_blank(&mut continuing_line, &mut skipped);

    let mut full_line = Line::new();
    full_line.append(continued_line);
    full_line.extend(last_non_blank);
    shift_all_and_skip(&mut skipped, &mut full_line);
    full_line.extend(first_non_blank);
    full_line.append(&mut continuing_line);
    full_line
}

/// Program text which is neither a comment nor blank ?
fn is_non_blank_text(i: &Item) -> bool {
    i.as_token()
        .map(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && is_not_blank(t.text()))
        .unwrap_or(false)
}

/// Program text which is neither a comment nor an end of line ?
fn is_program_text_other_than_eoln(i: &Item) -> bool {
    i.as_token()
        .map(|t| t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::COMMENT, Tag::END_OF_LINE]))
        .unwrap_or(false)
}

fn shift_to_incomplete_token(line: &mut Line, skipped: &mut Line) -> Option<TokenRef> {
    while let Some(d) = line.pop_front() {
        if is_incomplete_token(&d) {
            return d.as_token().cloned();
        }
        skipped.push_back(d);
    }
    None
}

/// Moves everything to `skipped`, marking tokens as SKIPPED rather than
/// program text.
fn shift_all_and_skip(line: &mut Line, skipped: &mut Line) {
    while let Some(mut d) = line.pop_front() {
        if let Data::Token(t) = &d.data {
            d.data = Data::Token(t.with_tags(&[Tag::SKIPPED]).without_tags(&[Tag::PROGRAM_TEXT_AREA]));
        }
        skipped.push_back(d);
    }
}

fn shift_to_first_non_blank(line: &mut Line, skipped: &mut Line) -> Option<Item> {
    while let Some(d) = line.pop_front() {
        if is_non_blank_text(&d) {
            return Some(d);
        }
        skipped.push_back(d);
    }
    None
}

fn unshift_to_last_non_blank(line: &mut Line, unshifted: &mut Line) -> Option<Item> {
    while let Some(d) = line.pop_back() {
        if is_non_blank_text(&d) {
            return Some(d);
        }
        unshifted.push_front(d);
    }
    None
}

fn unshift_to_last_program_text_other_than_eoln(line: &mut Line, unshifted: &mut Line) -> Option<Item> {
    while let Some(d) = line.pop_back() {
        if is_program_text_other_than_eoln(&d) {
            return Some(d);
        }
        unshifted.push_front(d);
    }
    None
}

fn has_incomplete_token(line: &Line) -> bool {
    line.iter().rev().any(is_incomplete_token)
}

fn find_fixed_indicator(line: &Line) -> Option<&Item> {
    line.iter().find(|d| is_fixed_indicator(d))
}

fn find_last_program_text_other_than_eoln(line: &Line) -> Option<TokenRef> {
    line.iter().rev().find(|d| is_program_text_other_than_eoln(d)).and_then(|d| d.as_token().cloned())
}

fn is_blank(line: &Line) -> bool {
    !line.iter().any(is_non_blank_text)
}

/// An incomplete token still awaiting continuation (`handled` ones were
/// given up on; see `handle_floating_continuation_indicator`).
fn is_incomplete_token(d: &Item) -> bool {
    !d.handled
        && d.as_token()
        .map(|t| t.has_tags(&[Tag::PROGRAM_TEXT_AREA, Tag::INCOMPLETE]) && !t.has_tag(Tag::COMMENT))
        .unwrap_or(false)
}

fn is_fixed_indicator(d: &Item) -> bool {
    d.as_token().map(|t| t.has_tag(Tag::INDICATOR_AREA)).unwrap_or(false)
}

/// A fixed indicator holding a dash, which has not been handled yet.
fn is_fixed_continuation_indicator(d: &Item) -> bool {
    is_fixed_indicator(d) && !d.handled && d.as_token().map(|t| t.text() == "-").unwrap_or(false)
}

fn is_literal_with_floating_continuation_indicator(t: &TokenRef) -> bool {
    let chars: Vec<char> = t.text().chars().collect();
    let n = chars.len();
    if n < 2 {
        return false;
    }
    chars[n - 1] == '-' && (chars[n - 2] == '"' || chars[n - 2] == '\'')
}

/// Marks all fixed continuation indicators in the line as handled.
fn mark_fixed_indicator_as_handled(line: &mut Line) {
    for d in line.iter_mut() {
        if is_fixed_continuation_indicator(d) {
            d.handled = true;
        }
    }
}

impl Source for ContinuationOfLines {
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
