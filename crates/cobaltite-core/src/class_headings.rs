//! What the bytes of a source say of its classes, so that not every source of a project is parsed to find one.

use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Headings {
    /// It has a CLASS-ID, or can get one from a copybook, as it has no PROGRAM-ID; or it is in UTF-16.
    pub may_have_classes: bool,
    /// The words after CLASS-ID, in upper case.
    classes: Vec<String>,
    /// The files which CLASS-CONTROL gives its classes themselves, in lower case; `None` if only parsing it tells them all.
    files: Option<Vec<String>>,
}

impl Headings {
    /// Those of a file. One which cannot be read is told when it is parsed, so it may have classes.
    pub fn of(path: &Path) -> Headings {
        match std::fs::read(path) {
            Ok(bytes) => Headings::in_text(&bytes),
            Err(_) => Headings { may_have_classes: true, classes: Vec::new(), files: None },
        }
    }

    pub fn in_text(bytes: &[u8]) -> Headings {
        let text = String::from_utf8_lossy(bytes).to_ascii_uppercase();
        let classes: Vec<String> = text.split("CLASS-ID").skip(1).map(|after| word_of(after).to_string()).collect();
        let is_wide = bytes.contains(&0);
        let may_have_classes = !classes.is_empty() || !text.contains("PROGRAM-ID") || is_wide;
        let files = if may_have_classes && !is_wide { files_in(&columns_of(bytes)) } else { None };
        Headings { may_have_classes, classes, files }
    }

    /// Whether a CLASS-ID names this class, which is in upper case.
    pub fn names(&self, class: &str) -> bool {
        self.classes.iter().any(|c| c == class)
    }

    /// Whether the source may have the class of this file, which is in lower case.
    pub fn may_have(&self, file: &str) -> bool {
        self.may_have_classes && self.files.as_ref().is_none_or(|files| files.iter().any(|f| f == file))
    }
}

/// The word after CLASS-ID and its period.
fn word_of(after: &str) -> &str {
    let after = after.trim_start_matches(|c: char| c == '.' || c.is_whitespace());
    after.split(|c: char| c == '.' || c.is_whitespace()).next().unwrap_or_default()
}

/// The text in upper case with one character for each byte, as the bytes are the columns of a line for Micro Focus, whose classes
/// these are: U+FFFD for one which is not ASCII. The second byte of a character of Shift_JIS can be a letter in it, but no
/// asterisk, slash, quote, period or space. A byte order mark of UTF-8 is no column.
fn columns_of(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    bytes.iter().map(|b| if b.is_ascii() { char::from(b.to_ascii_uppercase()) } else { char::REPLACEMENT_CHARACTER }).collect()
}

/// See [`Headings::files`]; `text` is that of [`columns_of`]. The format of the source is not known here, so whatever could be
/// read in two ways gives `None`.
fn files_in(text: &str) -> Option<Vec<String>> {
    // `++INCLUDE` is done in a comment too, with PANVALET; whether a CR alone ends a line is a point of its own (USR001).
    if text.contains("REPLACE") || text.contains("++INCLUDE") || text.replace("\r\n", "\n").contains('\r') {
        return None;
    }
    let mut code = String::new();
    for line in text.lines() {
        // A comment in fixed format, and one in free format.
        let (fixed, free) = (matches!(line.chars().nth(6), Some('*' | '/')), line.trim_start().starts_with('*'));
        // An asterisk after digits or spaces in columns 1 to 6 makes the line a comment, whatever comes after it.
        // Not covered: in free format it can be code, and `   100* X. COPY SECOND.` has a COPY which is not seen then.
        let is_numbered = line.chars().take(6).all(|c| c == ' ' || c.is_ascii_digit()) && line.chars().nth(6) == Some('*');
        if fixed != free && !is_numbered && (line.contains("CLASS-ID") || line.contains("CLASS-CONTROL") || line.contains('$') || copies(line)) {
            return None;
        }
        if !fixed && !free {
            code.push_str(without_comment(line));
        }
        code.push('\n');
    }
    // BASIS brings a whole source.
    if code.match_indices("BASIS").any(|(at, word)| is_word(&code, at, word)) {
        return None;
    }
    let starts: Vec<usize> = code.match_indices("CLASS-ID").map(|(at, _)| at).filter(|&at| is_word(&code, at, "CLASS-ID")).collect();
    let Some(&first) = starts.first() else {
        // As for `may_have_classes`: a program is not taken for one which gets a class from a copybook.
        return code.contains("PROGRAM-ID").then(Vec::new);
    };
    if copies(&code[..first]) {
        return None;
    }
    let ends = starts.iter().skip(1).copied().chain([code.len()]);
    let file_of = |(&start, end): (&usize, usize)| {
        let class = &code[start + "CLASS-ID".len()..end];
        // A copybook after the end of a class can have another one, and so can one before it, if the end is that of another class.
        let words: Vec<&str> = class.split_whitespace().collect();
        let end = words.windows(2).position(|w| w[0] == "END" && w[1].trim_end_matches('.') == "CLASS")?;
        if words.get(end + 2)?.trim_end_matches('.') != word_of(class) {
            return None;
        }
        if words[end..].iter().any(|w| is_copy(w)) { None } else { file_in(class) }
    };
    starts.iter().zip(ends).map(file_of).collect()
}

/// The file which its CLASS-CONTROL paragraph gives a class; `class` is its text after CLASS-ID.
fn file_in(class: &str) -> Option<String> {
    let name = word_of(class);
    if name.is_empty() || !name.is_ascii() {
        return None;
    }
    let (heading, paragraph) = class.split_once("CLASS-CONTROL")?;
    // What stands before it can have another one, or tell which one is taken.
    let is_plain = |line: &str| !is_unclear(line) && !line.split_whitespace().any(brings_text);
    if paragraph.contains("CLASS-CONTROL") || heading.split_whitespace().any(brings_text) || !heading.lines().skip(1).all(is_plain) {
        return None;
    }
    let mut lines = paragraph.lines();
    if !matches!(lines.next()?.trim(), "" | ".") {
        return None;
    }
    // How much there is of `name IS CLASS "file"`.
    let (mut has_name, mut has_class) = (false, false);
    for line in lines {
        if is_unclear(line) {
            return None;
        }
        for token in tokens(line)? {
            match token {
                Token::Literal(file) if has_class => return file.is_ascii().then(|| file.to_ascii_lowercase()),
                Token::Word("IS") if has_name && !has_class => {}
                Token::Word("CLASS") if has_name && !has_class => has_class = true,
                _ if has_name => return None,
                Token::Word(w) if w == name => has_name = true,
                Token::Word(w) if brings_text(w) => return None,
                Token::Period => return None,
                _ => {}
            }
        }
    }
    None
}

enum Token<'a> {
    Word(&'a str),
    /// Without its quotes.
    Literal(&'a str),
    Period,
}

/// `None` where a literal does not end, or has its quote in it.
fn tokens(line: &str) -> Option<Vec<Token<'_>>> {
    let mut all = Vec::new();
    let mut rest = line.trim_start();
    while let Some(c) = rest.chars().next() {
        if c == '"' || c == '\'' {
            let (text, after) = rest[1..].split_once(c)?;
            if after.starts_with(c) {
                return None;
            }
            all.push(Token::Literal(text));
            rest = after;
        } else if c == '.' {
            all.push(Token::Period);
            rest = &rest[1..];
        } else {
            let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '.')).unwrap_or(rest.len());
            all.push(Token::Word(&rest[..end]));
            rest = &rest[end..];
        }
        rest = rest.trim_start();
    }
    Some(all)
}

/// Whether the text at this place is a word of its own, not a part of a longer one.
fn is_word(text: &str, at: usize, word: &str) -> bool {
    let is_part = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    !text[..at].ends_with(is_part) && !text[at + word.len()..].starts_with(is_part)
}

fn copies(text: &str) -> bool {
    text.split_whitespace().any(is_copy)
}

fn is_copy(word: &str) -> bool {
    word.contains("COPY") || word.contains("INCLUDE") || word == "-INC"
}

/// Whether the word can bring text of a copybook, or is a directive, which can leave text out.
fn brings_text(word: &str) -> bool {
    is_copy(word) || word == "EXEC" || word.starts_with(['$', '@', '>'])
}

/// The line up to `*>`, where that is not in a literal.
fn without_comment(line: &str) -> &str {
    let is_code = |at: usize| line[..at].matches('"').count() % 2 == 0 && line[..at].matches('\'').count() % 2 == 0;
    line.match_indices("*>").find(|&(at, _)| is_code(at)).map_or(line, |(at, _)| &line[..at])
}

/// Whether what the line has depends on the format: it can have an indicator in column 7, or text after column 72. After a tab
/// which does not begin the line, column 7 depends on SOURCETABSTOP.
fn is_unclear(line: &str) -> bool {
    let indicator = line.chars().nth(6).unwrap_or(' ');
    let is_after_mark = line.chars().take(6).all(|c| c == ' ' || c.is_ascii_digit() || !c.is_ascii());
    let width = line.trim_end().chars().count() + 7 * line.matches('\t').count();
    let start: String = line.chars().take(6).collect();
    let has_inner_tab = start.trim_start().contains('\t');
    has_inner_tab || matches!(indicator, '-' | 'D' | '$') || is_after_mark && !indicator.is_whitespace() || width > 72
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> Headings {
        Headings::in_text(text.as_bytes())
    }

    #[test]
    fn classes_by_their_headings() {
        let class = of("       class-id. Account data is protected.\n");
        assert!(class.may_have_classes && class.names("ACCOUNT") && !class.names("BASE"));
        assert!(!of("       PROGRAM-ID. P.\n").may_have_classes);
        // The heading can come from a copybook.
        assert!(of("       COPY HEAD.\n").may_have_classes);
        assert!(Headings::in_text(b"P\0R\0").may_have_classes);
        assert!(Headings::of(Path::new("not/there.cbl")).may_have_classes);
    }

    /// The file of a class is the literal which its own name has in CLASS-CONTROL (HRLHLHOOXT04), not those of the others there.
    #[test]
    fn files_of_classes_hrlhlhooxt04() {
        let control = |entries: &str| format!("       CLASS-ID. Account\n           INHERITS FROM Base.\n       CLASS-CONTROL.\n{entries}\n       OBJECT.\n       END OBJECT.\n       END CLASS Account.\n");
        let known = [
            "           Base IS CLASS \"base\"\n           Account IS CLASS \"Acct\".",
            "000100     Account IS CLASS 'acct'.",
            "           Account\n             is class\n             \"acct\"\n           Base is class \"base\".",
            "      * Account IS CLASS \"old\"\n           Account IS CLASS \"acct\". *> COPY",
            "    Account CLASS \"acct\".",
            "\tBase IS CLASS \"base\"\n  \tAccount IS CLASS \"acct\".",
        ];
        for entries in known {
            let h = of(&control(entries));
            assert!(h.may_have("acct") && !h.may_have("base") && !h.may_have("old") && !h.may_have("account"), "{entries}");
        }
        // Two classes in a source, and names of data like the heading.
        // END CLASS-OBJECT is not the end of the class.
        assert!(!of(&control(known[0]).replace("       OBJECT.\n", "       CLASS-OBJECT.\n       END CLASS-OBJECT.\n       OBJECT.\n           COPY DATA1.\n")).may_have("other"));
        let two = of(&(control(known[0]) + &control("           Account IS CLASS \"second\".") + "       01 WS-CLASS-ID PIC X.\n"));
        assert!(two.may_have("acct") && two.may_have("second") && !two.may_have("third"));
        let program = of("       PROGRAM-ID. P.\n           COPY DATA1.\n       01 WS-CLASS-ID PIC X.\n");
        assert!(program.may_have_classes && !program.may_have("acct"));
        assert!(!of("       PROGRAM-ID. P.\n").may_have("acct"));
    }

    /// Where the text can be read in two ways, or is not all there is, the source may have any class.
    #[test]
    fn unclear_files_of_classes() {
        let control = |entries: &str| format!("       CLASS-ID. Account.\n       CLASS-CONTROL.\n{entries}\n       OBJECT.\n       END OBJECT.\n       END CLASS Account.\n");
        let unclear = [
            "           COPY CLASSES.\n           Account IS CLASS \"acct\".",
            "           EXEC SQL INCLUDE CLASSES END-EXEC.\n           Account IS CLASS \"acct\".",
            "      $IF A DEFINED\n           Account IS CLASS \"acct\".",
            "      D    Account IS CLASS \"acct\".",
            "           Account IS CLASS \"ac\n      -    \"ct\".",
            "           Account IS CLASS \"ac\"\"ct\".",
            "           Account IS CLASS \"acct\".                                            NEW",
            "           Account IS CLASS \u{30af}\u{30e9}\u{30b9}.",
            "           Account IS CLASS \"\u{30af}\".",
            "      $IF OLD DEFINED\n           Account IS CLASS \"acct\".\n      $ELSE\n           Account IS CLASS \"other\".\n      $END",
            "00\t*    Account IS CLASS \"old\"\n           Account IS CLASS \"acct\".",
            "           Base IS CLASS \"base\".",
        ];
        for entries in unclear {
            assert!(of(&control(entries)).may_have("other"), "{entries}");
        }
        let plain = control("           Account IS CLASS \"acct\".");
        assert!(!of(&plain).may_have("other"));
        for text in [format!("       COPY FIRST.\n{plain}"), format!("{plain}       COPY SECOND.\n"), format!("       REPLACE ==A== BY ==B==.\n{plain}"), plain.replace("CLASS-CONTROL.", "OPTIONS.")] {
            assert!(of(&text).may_have("other"), "{text}");
        }
        // Before CLASS-CONTROL, which can be another one then.
        for before in ["      $IF OLD DEFINED\n", "           COPY CONTROL.\n", "       CLASS-CONTROL.\n           Account IS CLASS \"acct\".\n"] {
            let text = plain.replace("       CLASS-CONTROL.\n", &format!("{before}       CLASS-CONTROL.\n"));
            assert!(text != plain && of(&text).may_have("other"), "{text}");
        }
        // The end of the class with more spaces, and none.
        let wide = plain.replace("END CLASS", "END  CLASS");
        assert!(!of(&wide).may_have("other") && of(&format!("{wide}       COPY SECOND.\n")).may_have("other"));
        assert!(of(&plain.replace("       END CLASS Account.\n", "")).may_have("other"));
        // Comments in one of the formats only: an asterisk in column 1, and a seventh character in free format.
        for line in ["*      COPY SECOND.\n", "*      CLASS-ID. Second.\n", "COPY a/first.\n", "ABC100* CLASS-ID. Second.\n"] {
            assert!(of(&format!("{plain}{line}")).may_have("other") && of(&format!("{line}{plain}")).may_have("other"), "{line}");
        }
        assert!(!of(&format!("      * COPY SECOND.\n000100* CLASS-ID. Second.\nABC100* A remark.\n{plain}")).may_have("other"));
        assert!(of("       COPY HEAD.\n").may_have("other") && Headings::in_text(b"P\0R\0").may_have("other"));
    }

    /// What brings a class in ways which are rare: a library member named in a comment (PANVALET), BASIS, what comes after a CR
    /// alone, and a copybook with the end of this class and the start of the one whose end is here.
    #[test]
    fn rare_ways_to_another_class() {
        let plain = "       CLASS-ID. Account.\n       CLASS-CONTROL.\n           Account IS CLASS \"acct\".\n       OBJECT.\n       END OBJECT.\n       END CLASS Account.\n";
        assert!(!of(plain).may_have("other") && !of(&plain.replace('\n', "\r\n")).may_have("other"));
        for line in ["      *++INCLUDE CLASSES\n", "       BASIS SECOND\n", "000100 BASIS \"SECOND\".\n", "      * A remark.\r       COPY SECOND.\n"] {
            assert!(of(&format!("{plain}{line}")).may_have("other") && of(&format!("{line}{plain}")).may_have("other"), "{line:?}");
        }
        let across = plain.replace("       END OBJECT.\n       END CLASS Account.\n", "           COPY MIDDLE.\n       END OBJECT.\n       END CLASS Second.\n");
        assert!(across != plain && of(&across).may_have("other"));
    }

    /// The columns are bytes: a mark in Japanese in columns 1 to 6, in Shift_JIS with characters of one and of two bytes and in
    /// UTF-8, before the asterisk of a comment, and before code.
    #[test]
    fn marks_in_japanese() {
        let sjis = |text: &str| encoding_rs::SHIFT_JIS.encode(text).0.into_owned();
        let half = sjis("\u{ff83}\u{ff7d}\u{ff84}   ");
        let full = sjis("\u{6f22}\u{5b57}  ");
        let utf8 = "\u{6f22}\u{5b57}".as_bytes().to_vec();
        for mark in [half, full, utf8] {
            assert_eq!(mark.len(), 6);
            let with = |rest: &str| {
                let head = b"       CLASS-ID. Account.\n       CLASS-CONTROL.\n".to_vec();
                let tail = b"       OBJECT.\n       END OBJECT.\n       END CLASS Account.\n";
                let line = [&mark[..], rest.as_bytes(), b"\n"].concat();
                Headings::in_text(&[&head[..], &line, b"           Account IS CLASS \"acct\".\n", tail].concat())
            };
            let comment = with("*    Account IS CLASS \"old\"");
            assert!(comment.may_have("acct") && !comment.may_have("old"), "{mark:?}");
            let code = with("     Base IS CLASS \"base\"");
            assert!(code.may_have("acct") && !code.may_have("base"), "{mark:?}");
            // The indicator can be another one, and a comment can be code in free format.
            assert!(with("D    Account IS CLASS \"old\"").may_have("acct"), "{mark:?}");
            assert!(with("*    COPY CLASSES.").may_have("other"), "{mark:?}");
            // Column 72 is counted in bytes too: 6 of the mark, and the text up to column 73.
            assert!(with(&format!("     Base IS CLASS \"base\"{}X", " ".repeat(41))).may_have("other"), "{mark:?}");
            assert!(!with(&format!("     Base IS CLASS \"base\"{}X", " ".repeat(40))).may_have("other"), "{mark:?}");
        }
        // A character of two bytes across the end of column 6.
        let across = [&b"       CLASS-ID. Account.\n       CLASS-CONTROL.\n     "[..], &sjis("\u{6f22}"), b"    Account IS CLASS \"acct\".\n       END CLASS Account.\n"].concat();
        assert!(Headings::in_text(&across).may_have("other"));
    }

    /// Japanese in comments, in literals and in the text after the headings does not make a source unclear.
    #[test]
    fn a_source_in_japanese_is_clear() {
        let text = "      *\u{3053}\u{306e}\u{30af}\u{30e9}\u{30b9}\u{306f} COPY \u{53e5}\u{3092}\u{4f7f}\u{3046} CLASS-ID
000100*\u{5909}\u{66f4} COPY \u{53e5}
       CLASS-ID. Account.
      *\u{53e3}\u{5ea7}\u{306e}\u{30af}\u{30e9}\u{30b9}\u{306e}\u{4e00}\u{89a7}\u{ff08}\u{9577}\u{3044}\u{6ce8}\u{8a18}\u{ff09}\u{53e3}\u{5ea7}\u{306e}\u{30af}\u{30e9}\u{30b9}\u{306e}\u{4e00}\u{89a7}\u{53e3}\u{5ea7}\u{306e}\u{30af}\u{30e9}\u{30b9}\u{306e}\u{4e00}\u{89a7}
       CLASS-CONTROL.
           Account IS CLASS \"acct\". *> \u{53e3}\u{5ea7}\u{306e}\u{30af}\u{30e9}\u{30b9}\u{3001}\u{9577}\u{3044}\u{6ce8}\u{8a18}\u{3001}\u{53e3}\u{5ea7}\u{306e}\u{30af}\u{30e9}\u{30b9}
       OBJECT.
       01 \u{9805}\u{76ee} PIC N(2) VALUE N\"\u{6f22}\u{5b57}\".
       END OBJECT.
       END CLASS Account.
";
        for bytes in [text.as_bytes().to_vec(), encoding_rs::SHIFT_JIS.encode(text).0.into_owned()] {
            let h = Headings::in_text(&bytes);
            assert!(h.may_have("acct") && !h.may_have("other"));
        }
        // The first line is a comment with a byte order mark before it too.
        let marked = Headings::in_text(format!("\u{feff}{text}").as_bytes());
        assert!(marked.may_have("acct") && !marked.may_have("other"));
    }
}
