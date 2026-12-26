//! `koopa.core.sources.LineSplitter`.

use std::any::Any;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::line_endings::{self, LineEnding};
use super::{Source, Unseen};
use crate::data::{ColumnRule, Data, Position, Tag, Token};

/// The character Java ends up reading when it pushes back the result of a

/// Splits text into tokens which are either line endings (tagged
/// [`Tag::END_OF_LINE`]) or hold one line of text (without tags).
///
/// The line endings to use are given as a list of choices, tried in order.
/// When line endings are sticky the first one found is the only one
/// recognised for the rest of the text.
///
/// Positions are 1-based and count characters.
///
/// Unlike in Java, a text which ends in a partial line ending (e.g. a lone
/// trailing `\r` when `\r\n` is tried first) does not get an extra `U+FFFF`
/// character at its end.
pub struct LineSplitter {
    file: Option<PathBuf>,
    resource: Option<Rc<str>>,
    input: Vec<char>,
    next_index: usize,
    closed: bool,

    line_endings: Vec<LineEnding>,
    sticky_endings: bool,
    detected_line_ending: Option<usize>,

    linenumber: i32,
    position_in_file: i32,
    position_in_line: i32,
    start: Position,
    end: Position,
    column_rule: Option<ColumnRule>,

    unseen: Unseen,
}

impl LineSplitter {
    /// Uses [`line_endings::defaults`] and the global stickiness setting.
    pub fn new(resource: Option<Rc<str>>, text: &str) -> LineSplitter {
        LineSplitter::with_line_endings(resource, text, line_endings::defaults())
    }

    /// Uses the given line endings and the global stickiness setting.
    pub fn with_line_endings(resource: Option<Rc<str>>, text: &str, line_endings: Vec<LineEnding>) -> LineSplitter {
        LineSplitter::with_options(resource, text, line_endings, line_endings::are_sticky())
    }

    /// Fully explicit constructor.
    ///
    /// # Panics
    ///
    /// If no line endings are given, or if they are all empty (Java asserts
    /// the same).
    pub fn with_options(
        resource: Option<Rc<str>>,
        text: &str,
        line_endings: Vec<LineEnding>,
        sticky: bool,
    ) -> LineSplitter {
        assert!(!line_endings.is_empty(), "no line endings given");
        assert!(line_endings.iter().any(|l| !l.is_empty()), "all line endings are empty");
        LineSplitter {
            file: None,
            resource,
            input: text.chars().collect(),
            next_index: 0,
            closed: false,
            line_endings,
            sticky_endings: sticky,
            detected_line_ending: None,
            linenumber: 1,
            position_in_file: 1,
            position_in_line: 1,
            start: Position::zero(),
            end: Position::zero(),
            column_rule: None,
            unseen: Unseen::default(),
        }
    }

    /// For COBOL source read from a file. The resource name becomes the file's
    /// canonical path (falling back to its file name if that fails, as in
    /// Java). Uses the stickiness of COBOL source
    /// ([`line_endings::are_sticky_in_source`], not sticky by default: T0411).
    pub fn for_file(file: &Path, text: &str, line_endings: Vec<LineEnding>) -> LineSplitter {
        let sticky = line_endings::are_sticky_in_source();
        let mut splitter = LineSplitter::with_options(Some(canonical_name(file)), text, line_endings, sticky);
        splitter.file = Some(file.to_path_buf());
        splitter
    }

    /// For COBOL source, from a file or not: the configured
    /// [`line_endings::choices`] and the stickiness of COBOL source.
    pub fn for_source(file: Option<&Path>, text: &str) -> LineSplitter {
        match file {
            Some(f) => LineSplitter::for_file(f, text, line_endings::choices()),
            None => LineSplitter::with_options(None, text, line_endings::choices(), line_endings::are_sticky_in_source()),
        }
    }

    /// How wide characters are, for [`Position::column`]. Without this each
    /// takes one column.
    pub fn with_column_rule(mut self, rule: ColumnRule) -> LineSplitter {
        self.column_rule = Some(rule);
        self
    }

    /// The columns of the characters of a line, if any of these takes another
    /// number of columns than one.
    fn columns_of(&self, line: &str) -> Option<Rc<[i32]>> {
        let rule = self.column_rule.as_ref()?;
        if line.is_ascii() && !line.contains('\t') {
            return None;
        }
        let mut before = 0;
        let mut columns = Vec::with_capacity(line.len() + 1);
        for c in line.chars() {
            columns.push(before + 1);
            before = rule(before, c);
        }
        columns.push(before + 1);
        Some(columns.into())
    }

    /// The file given to [`LineSplitter::for_file`], if any.
    pub fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    pub fn resource(&self) -> Option<&Rc<str>> {
        self.resource.as_ref()
    }

    // -- reading ------------------------------------------------------------

    fn read(&mut self) -> Option<char> {
        let c = self.input.get(self.next_index).copied()?;
        self.next_index += 1;
        Some(c)
    }

    fn at_end_of_file(&self) -> bool {
        self.next_index >= self.input.len()
    }

    fn at_line_ending(&mut self) -> Option<usize> {
        if let (Some(detected), true) = (self.detected_line_ending, self.sticky_endings) {
            let ending = &self.line_endings[detected];
            return self.at_this_line_ending(ending).then_some(ending.len());
        }
        for i in 0..self.line_endings.len() {
            let ending = &self.line_endings[i];
            if self.at_this_line_ending(ending) {
                let len = ending.len();
                if self.sticky_endings {
                    self.detected_line_ending = Some(i);
                }
                return Some(len);
            }
        }
        None
    }

    fn at_this_line_ending(&self, expected: &[char]) -> bool {
        self.input[self.next_index..].starts_with(expected)
    }

    // -- positions ----------------------------------------------------------

    fn mark_start(&mut self) {
        self.start = Position::new(self.resource.clone(), self.position_in_file, self.linenumber, self.position_in_line);
    }

    fn mark_end(&mut self) {
        self.end =
            Position::new(self.resource.clone(), self.position_in_file - 1, self.linenumber, self.position_in_line - 1);
    }

    fn advance(&mut self, len: i32) {
        self.position_in_line += len;
        self.position_in_file += len;
    }

    fn nxt1(&mut self) -> Option<Data> {
        if self.closed || self.at_end_of_file() {
            return None;
        }
        let mut buffer = String::new();
        match self.at_line_ending() {
            Some(len) if len > 0 => {
                self.mark_start();
                for _ in 0..len {
                    // We just looked at the line ending, so this can't fail.
                    if let Some(c) = self.read() {
                        buffer.push(c);
                    }
                }
                self.advance(len as i32);
                self.mark_end();
                self.linenumber += 1;
                self.position_in_line = 1;
                Some(Data::Token(Token::new(buffer, self.start.clone(), self.end.clone(), &[Tag::END_OF_LINE])))
            }
            _ => {
                self.mark_start();
                while !self.at_end_of_file() && self.at_line_ending().unwrap_or(0) == 0 {
                    if let Some(c) = self.read() {
                        buffer.push(c);
                    }
                    self.advance(1);
                }
                self.mark_end();
                let columns = self.columns_of(&buffer);
                let (start, end) = (self.start.clone().with_columns(&columns), self.end.clone().with_columns(&columns));
                Some(Data::Token(Token::new(buffer, start, end, &[])))
            }
        }
    }
}

/// Java's `File.getCanonicalPath()`, falling back to the file name. This is
/// what [`LineSplitter::for_file`] calls a file. The file need not exist, if
/// its folder does.
pub fn canonical_name(file: &Path) -> Rc<str> {
    let in_folder = |_| Ok(std::fs::canonicalize(file.parent().unwrap_or(file))?.join(file.file_name().unwrap_or_default()));
    match std::fs::canonicalize(file).or_else(in_folder) as std::io::Result<std::path::PathBuf> {
        Ok(p) => {
            let s = p.to_string_lossy().into_owned();
            // Windows verbatim paths: Java never reports these.
            let s = match s.strip_prefix(r"\\?\UNC\") {
                Some(rest) => format!(r"\\{}", rest),
                None => s.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(s),
            };
            Rc::from(s)
        }
        Err(_) => Rc::from(file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
    }
}

/// The name of a file without the current folder, if it is in there. The current folder counts by its canonical name too,
/// which is that of the positions ([`canonical_name`]): on Windows the folder may have been entered by its short name
/// (`RUNNER~1`) or in other letters.
pub fn from_here(file: &str) -> String {
    std::env::current_dir().map_or_else(|_| file.to_string(), |here| below(file, &here))
}

/// [`from_here`] with `here` for the current folder.
fn below(file: &str, here: &Path) -> String {
    let path = Path::new(file);
    let rest = path.strip_prefix(here).or_else(|_| path.strip_prefix(&*canonical_name(here)));
    rest.map_or_else(|_| file.to_string(), |r| r.display().to_string())
}

impl Source for LineSplitter {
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
        self.closed = true;
        self.input = Vec::new();
        self.next_index = 0;
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dump(s: &mut dyn Source) -> Vec<String> {
        std::iter::from_fn(|| s.next()).map(|d| d.to_string()).collect()
    }

    /// The positions have canonical names of files, the current folder may be entered by another name: a symbolic link,
    /// or on Windows the folder in other letters.
    #[test]
    fn files_are_shown_from_the_current_folder_by_any_name_of_it() {
        let root = std::env::temp_dir().join(format!("cobaltite-from-here-{}", std::process::id()));
        let folder = root.join("folder");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("A.cbl"), "").unwrap();
        let file = canonical_name(&folder.join("A.cbl"));
        #[cfg(unix)]
        let other = {
            std::os::unix::fs::symlink(&folder, root.join("link")).unwrap();
            root.join("link")
        };
        #[cfg(not(unix))]
        let other = root.join("FOLDER");
        let (by_own, by_other) = (below(&file, Path::new(&*canonical_name(&folder))), below(&file, &other));
        let elsewhere = below(&file, &root.join("elsewhere"));
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!((by_own.as_str(), by_other.as_str()), ("A.cbl", "A.cbl"));
        assert_eq!(elsewhere, *file);
    }

    #[test]
    fn splits_lines() {
        let mut s = LineSplitter::with_options(Some(Rc::from("x.cbl")), "ab\r\ncd\n", line_endings::defaults(), true);
        assert_eq!(dump(&mut s), vec!["[x.cbl:1:1|ab|x.cbl:1:2]", "[x.cbl:1:3|\r\n|x.cbl:1:4] @END_OF_LINE", "[x.cbl:2:1|cd\n|x.cbl:2:3]"]);
    }

    #[test]
    fn non_sticky() {
        let mut s = LineSplitter::with_options(None, "ab\r\ncd\n", line_endings::defaults(), false);
        assert_eq!(dump(&mut s), vec!["[:1:1|ab|:1:2]", "[:1:3|\r\n|:1:4] @END_OF_LINE", "[:2:1|cd|:2:2]", "[:2:3|\n|:2:3] @END_OF_LINE"]);
    }

    #[test]
    fn trailing_partial_line_ending() {
        let mut s = LineSplitter::with_options(None, "a\r", line_endings::defaults(), true);
        assert_eq!(dump(&mut s), vec!["[:1:1|a|:1:1]", "[:1:2|\r|:1:2] @END_OF_LINE"]);
    }

    #[test]
    fn empty() {
        let mut s = LineSplitter::new(None, "");
        assert!(s.next().is_none());
    }

    #[test]
    fn close_stops() {
        let mut s = LineSplitter::new(None, "a\nb");
        assert!(s.next().is_some());
        s.close();
        assert!(s.next().is_none());
    }
}
