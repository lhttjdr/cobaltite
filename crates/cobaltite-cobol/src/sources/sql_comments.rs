use std::any::Any;

use cobaltite_core::data::tokens::{join, subtoken};
use cobaltite_core::sources::{ListSource, Source, TokenSeparationLogic, Unseen};
use cobaltite_core::{Data, Tag, TokenRef};

use super::{InlineComments, Places};

/// Marks the comments of SQL in `EXEC SQL ... END-EXEC` as comments: from `/*` up to `*/`, and
/// from `--` up to the end of the line, the styles of "Comments" (2.2.6) in the Pro*COBOL guide
/// (10.2 to 23) but those of COBOL, which are comments already.
/// The optimizer hints of Oracle, `/*+ ... */` and `--+ ...`, are such comments: "Comments" in the SQL
/// Language Reference of Oracle, which also says that the database ignores a hint it does not
/// understand. So the SQL grammar does not see them, wherever they are, nor does the text of
/// the statement have them.
///
/// `--` right after a word starts a comment too, as in `:N--(note)` and `COL--note`, though the tokens have the hyphens in the word: a word of
/// COBOL does not end with a hyphen (ISO/IEC FCD 1989:2001 8.3.1.1, p. 68), and a name of SQL has none. Inside a name of COBOL they are a part of it:
/// one with a colon, `:A--B`, or one where a statement has such a name without a colon ([`SqlComments::has_cobol_name_after`]). The lowering refuses
/// a text for the database which has `--` from one of these.
pub struct SqlComments {
    source: Box<dyn Source>,
    unseen: Unseen,
    within: Within,
    in_comment: bool,
    /// In a comment from `--` up to the end of the line.
    in_line_comment: bool,
    /// The "*" of "/*" is next, which does not end it.
    opening: bool,
    /// Whether what comes next can belong to a name of COBOL.
    host: Host,
    /// In the list after INTO, which can have more such names.
    in_list: bool,
    /// The first word of the statement, after AT and FOR, in upper case: BEGIN for a block of PL/SQL.
    verb: Option<String>,
    /// The statement starts with AT, FOR or a prefix of OpenESQL.
    has_prefix: bool,
    /// The last word of the statement, in upper case.
    last_word: Option<String>,
    /// Where comment-entries are, whose words start no statement.
    places: Places,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Host {
    No,
    /// After its colon, or a dot in it.
    Start,
    /// Where it has no colon.
    Bare,
    Name,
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
        SqlComments {
            source,
            unseen: Unseen::default(),
            within: Within::Cobol,
            in_comment: false,
            in_line_comment: false,
            opening: false,
            host: Host::No,
            in_list: false,
            verb: None,
            has_prefix: false,
            last_word: None,
            places: Places::default(),
        }
    }

    /// Whether a name of COBOL without a colon comes after `word`, as the grammar has it (`bareHostParameterName` and `descriptorName` of SQL.kg): the
    /// item of VAR, the host variables of INTO in a query and in FETCH, and a descriptor. In a block of PL/SQL, and after the INTO of INSERT, MERGE
    /// and LOG ERRORS, there is none.
    fn has_cobol_name_after(&self, word: &str) -> bool {
        let verb = self.verb.as_deref().unwrap_or_default();
        match word {
            "VAR" => verb == "VAR",
            "INTO" => matches!(verb, "SELECT" | "WITH" | "FETCH" | "DESCRIBE" | "PREPARE"),
            "DESCRIPTOR" => matches!(verb, "FETCH" | "OPEN" | "EXECUTE" | "DESCRIBE" | "ALLOCATE" | "DEALLOCATE" | "GET" | "SET"),
            _ => false,
        }
    }

    /// Whether all words are names of COBOL: the paragraphs of WHENEVER and the member of INCLUDE.
    fn has_only_cobol_names(&self) -> bool {
        matches!(self.verb.as_deref(), Some("WHENEVER" | "INCLUDE"))
    }

    fn take_verb(&mut self, word: &str) {
        const PREFIXES: [&str; 5] = ["AT", "FOR", "NOPLAN", "MAINFRAME", "NODIALECT"];
        // After a prefix, which can have a name.
        const VERBS: [&str; 23] = [
            "ALLOCATE", "BEGIN", "CALL", "CREATE", "DEALLOCATE", "DECLARE", "DELETE", "DESCRIBE", "EXECUTE", "FETCH", "GET", "INCLUDE", "INSERT", "MERGE", "OPEN",
            "PREPARE", "SELECT", "SET", "UPDATE", "VALUES", "VAR", "WHENEVER", "WITH",
        ];
        match self.verb.as_deref() {
            None if PREFIXES.contains(&word) => self.has_prefix = true,
            None if !self.has_prefix || VERBS.contains(&word) => self.verb = Some(word.to_string()),
            Some("EXECUTE") if self.last_word.as_deref() == Some("EXECUTE") && matches!(word, "BEGIN" | "DECLARE") => self.verb = Some("BEGIN".to_string()),
            _ => {}
        }
    }

    /// Follows the text of a statement after `token`.
    fn follow(&mut self, token: &TokenRef) {
        if token.has_tag(Tag::WORD) {
            let word = token.text().to_uppercase();
            self.host = match self.host {
                Host::Bare if matches!(word.as_str(), "SQL" | "DESCRIPTOR" | "GLOBAL" | "LOCAL") => Host::Bare,
                Host::No => {
                    self.take_verb(&word);
                    let is_next = self.has_cobol_name_after(&word);
                    self.in_list = is_next && word == "INTO";
                    if is_next { Host::Bare } else { Host::No }
                }
                _ => Host::Name,
            };
            self.last_word = Some(word);
            return;
        }
        self.host = match (token.text(), self.host) {
            (":", _) => Host::Start,
            (",", _) if self.in_list => Host::Bare,
            (".", Host::Name) => Host::Start,
            ("-" | "_" | "$" | "#", Host::Name) => Host::Name,
            (_, Host::Start | Host::Bare | Host::Name) if token.has_tag(Tag::NUMBER) => Host::Name,
            (_, h @ (Host::Start | Host::Bare)) if token.has_tag(Tag::WHITESPACE) => h,
            _ => Host::No,
        };
    }

    /// Where a comment starts in this word of SQL, if one does.
    fn comment_in(&mut self, word: &TokenRef) -> Option<usize> {
        let text: Vec<char> = word.text().chars().collect();
        let end = text.iter().rposition(|c| *c != '-').map_or(0, |i| i + 1);
        // The hyphen of `->` is a token of its own.
        let hyphens = text.len() - end + usize::from(end < text.len() && self.next_is("-"));
        if self.host != Host::No || self.has_only_cobol_names() {
            return (hyphens > 1 && !self.goes_on()).then_some(end);
        }
        let inside = text.windows(2).position(|w| w == ['-', '-']);
        inside.or((hyphens > 1).then_some(end))
    }

    /// Whether a digit or an underscore is next, so that a word before it goes on.
    fn goes_on(&mut self) -> bool {
        let Some(next) = self.source.next() else { return false };
        let is_part = matches!(&next, Data::Token(t) if t.has_tag(Tag::PROGRAM_TEXT_AREA) && (t.has_tag(Tag::NUMBER) || t.text() == "_"));
        self.source.unshift(next);
        is_part
    }

    /// Whether the next data is a separator of the program text with this text, right after.
    fn next_is(&mut self, text: &str) -> bool {
        let Some(next) = self.source.next() else { return false };
        let is_it = matches!(&next, Data::Token(t) if t.has_tags(&[Tag::PROGRAM_TEXT_AREA, Tag::SEPARATOR]) && t.text() == text);
        self.source.unshift(next);
        is_it
    }

    /// The rest of a line from a quotation mark in a comment on: the comment up to `*/`, and the text after it separated anew.
    fn rest_after_quote(&mut self, first: TokenRef) -> Option<Data> {
        self.opening = false;
        let mut rest = vec![first];
        while let Some(d) = self.source.next() {
            match &d {
                Data::Token(t) if !t.has_tag(Tag::END_OF_LINE) && t.has_any_tag(&[Tag::PROGRAM_TEXT_AREA, Tag::COMMENT]) => rest.push(t.clone()),
                _ => {
                    self.source.unshift(d);
                    break;
                }
            }
        }
        let format = [Tag::FIXED, Tag::VARIABLE, Tag::FREE].into_iter().filter(|f| rest[0].has_tag(*f));
        let line = join(&rest, &format.chain([Tag::PROGRAM_TEXT_AREA]).collect::<Vec<_>>());
        let text: Vec<char> = line.text().chars().collect();
        let Some(end) = text.windows(2).position(|w| w == ['*', '/']).map(|at| at + 2) else { return Some(comment(&line)) };
        self.in_comment = false;
        if end < text.len() {
            let separated = TokenSeparationLogic::apply(&subtoken(&line, end, text.len())).into_iter().map(Data::Token);
            let mut again = InlineComments::new(Box::new(ListSource::new(separated)));
            let again: Vec<Data> = std::iter::from_fn(|| again.next()).collect();
            again.into_iter().rev().for_each(|d| self.source.unshift(d));
        }
        Some(comment(&subtoken(&line, 0, end)))
    }

    fn nxt1(&mut self) -> Option<Data> {
        let data = self.source.next()?;
        let Data::Token(token) = &data else { return Some(data) };
        let in_entry = self.places.in_comment_entry(token);
        self.places.see(token);
        if in_entry && self.within != Within::Sql {
            return Some(data);
        }
        if self.in_line_comment && token.has_tag(Tag::END_OF_LINE) {
            self.in_line_comment = false;
        }
        if !token.has_tag(Tag::PROGRAM_TEXT_AREA) {
            if token.has_tag(Tag::END_OF_LINE) && self.host == Host::Name {
                self.host = Host::No;
            }
            return Some(data);
        }
        let token = token.clone();
        if self.in_line_comment {
            return Some(comment(&token));
        }
        // A quotation mark in the comment, as in `/* it's */`, starts no literal, so what comes after it on the line are not the tokens
        // which it was taken for.
        if self.in_comment && token.has_tag(Tag::STRING) {
            return self.rest_after_quote(token);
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
        let before = self.within;
        self.within = match self.within {
            _ if is_word("END-EXEC") => Within::Cobol,
            Within::Sql => Within::Sql,
            Within::Exec if is_word("SQL") => Within::Sql,
            Within::Exec if is_space => Within::Exec,
            _ if is_word("EXEC") => Within::Exec,
            _ => Within::Cobol,
        };
        if self.within == Within::Sql && before != Within::Sql {
            (self.host, self.in_list, self.verb, self.has_prefix, self.last_word) = (Host::No, false, None, false, None);
            return Some(data);
        }
        if self.within == Within::Sql && token.has_tag(Tag::SEPARATOR) && token.text() == "/" && self.next_is("*") {
            self.in_comment = true;
            self.opening = true;
            return Some(comment(&token));
        }
        if self.within == Within::Sql && token.has_tag(Tag::SEPARATOR) && token.text() == "-" && self.next_is("-") {
            self.in_line_comment = true;
            return Some(comment(&token));
        }
        if self.within != Within::Sql {
            return Some(data);
        }
        let start = if token.has_tag(Tag::WORD) { self.comment_in(&token) } else { None };
        let Some(at) = start else {
            self.follow(&token);
            return Some(data);
        };
        let word = subtoken(&token, 0, at);
        self.follow(&word);
        self.unseen.push(comment(&subtoken(&token, at, token.len())));
        self.in_line_comment = true;
        Some(Data::Token(word))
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
