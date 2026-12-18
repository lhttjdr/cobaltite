use std::any::Any;

use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::{Data, Tag, TokenRef};

/// Marks the comments of SQL in `EXEC SQL ... END-EXEC` as comments: from `/*` up to `*/`, and
/// from `--` up to the end of the line, the styles of "Comments" (2.2.6) in the Pro*COBOL guide
/// (10.2 to 23) but those of COBOL, which are comments already.
/// The optimizer hints of Oracle, `/*+ ... */` and `--+ ...`, are such comments: "Comments" in the SQL
/// Language Reference of Oracle, which also says that the database ignores a hint it does not
/// understand. So the SQL grammar does not see them, wherever they are, nor does the text of
/// the statement have them.
pub struct SqlComments {
    source: Box<dyn Source>,
    unseen: Unseen,
    within: Within,
    in_comment: bool,
    /// In a comment from `--` up to the end of the line.
    in_line_comment: bool,
    /// The "*" of "/*" is next, which does not end it.
    opening: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Within {
    Cobol,
    /// After the word EXEC.
    Exec,
    Sql,
}

impl SqlComments {
    pub fn new(source: Box<dyn Source>) -> SqlComments {
        SqlComments { source, unseen: Unseen::default(), within: Within::Cobol, in_comment: false, in_line_comment: false, opening: false }
    }

    /// Whether the next data is a separator of the program text with this text, right after.
    fn next_is(&mut self, text: &str) -> bool {
        let Some(next) = self.source.next() else { return false };
        let is_it = matches!(&next, Data::Token(t) if t.has_tags(&[Tag::PROGRAM_TEXT_AREA, Tag::SEPARATOR]) && t.text() == text);
        self.source.unshift(next);
        is_it
    }

    fn nxt1(&mut self) -> Option<Data> {
        let data = self.source.next()?;
        let Data::Token(token) = &data else { return Some(data) };
        if self.in_line_comment && token.has_tag(Tag::END_OF_LINE) {
            self.in_line_comment = false;
        }
        if !token.has_tag(Tag::PROGRAM_TEXT_AREA) {
            return Some(data);
        }
        let token = token.clone();
        if self.in_line_comment {
            return Some(comment(&token));
        }
        if self.in_comment {
            // It ends with "*/".
            let is_opening = std::mem::take(&mut self.opening);
            if !is_opening && token.has_tag(Tag::SEPARATOR) && token.text() == "*" && self.next_is("/") {
                let end = self.source.next().expect("it was there");
                self.unseen.push(comment_of(end));
                self.in_comment = false;
            }
            return Some(comment(&token));
        }
        let is_word = |w: &str| token.has_tag(Tag::WORD) && token.text().eq_ignore_ascii_case(w);
        let is_space = token.has_tag(Tag::WHITESPACE) || token.has_tag(Tag::END_OF_LINE);
        self.within = match self.within {
            _ if is_word("END-EXEC") => Within::Cobol,
            Within::Sql => Within::Sql,
            Within::Exec if is_word("SQL") => Within::Sql,
            Within::Exec if is_space => Within::Exec,
            _ if is_word("EXEC") => Within::Exec,
            _ => Within::Cobol,
        };
        if self.within == Within::Sql && token.has_tag(Tag::SEPARATOR) && token.text() == "/" && self.next_is("*") {
            self.in_comment = true;
            self.opening = true;
            return Some(comment(&token));
        }
        if self.within == Within::Sql && token.has_tag(Tag::SEPARATOR) && token.text() == "-" && self.next_is("-") {
            self.in_line_comment = true;
            return Some(comment(&token));
        }
        Some(data)
    }
}

fn comment(token: &TokenRef) -> Data {
    Data::Token(token.with_tags(&[Tag::COMMENT]).without_tags(&[Tag::PROGRAM_TEXT_AREA]))
}

fn comment_of(data: Data) -> Data {
    match data {
        Data::Token(t) => comment(&t),
        other => other,
    }
}

impl Source for SqlComments {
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
