//! Utilities used by the COBOL sources and projects.
//!
//! These are ports of a few `koopa.core.util` classes (`TabStops`, parts of
//! `Strings`, `Files` and `FilenameFilters`) which the COBOL side needs, but
//! which are not (yet) part of `cobaltite-core`.

use std::fmt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::str::FromStr;

use cobaltite_core::data::ColumnRule;

// ---------------------------------------------------------------------------
// TabStops
// ---------------------------------------------------------------------------

/// Support for tab stops (`koopa.core.util.TabStops`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TabStops {
    stops: Vec<i32>,
}

impl TabStops {
    pub fn new() -> TabStops {
        TabStops::default()
    }

    /// True if no tab stops are defined.
    pub fn undefined(&self) -> bool {
        self.stops.is_empty()
    }

    /// The smallest tab stop which is greater than the given position, or
    /// `-1` if there is none.
    pub fn tab_stop_after(&self, position: i32) -> i32 {
        self.stops.iter().copied().find(|s| *s > position).unwrap_or(-1)
    }

    /// Parses tab stops from a comma separated list of ascending numbers
    /// (`TabStops.fromString`).
    pub fn from_csv(csv: &str) -> Result<TabStops, String> {
        let csv = csv.trim();
        if csv.is_empty() {
            return Ok(TabStops::default());
        }
        let mut stops: Vec<i32> = Vec::new();
        for value in csv.split(',') {
            let stop: i32 =
                value.parse().map_err(|_| "Tab stops must be all numeric values.".to_string())?;
            if let Some(last) = stops.last() {
                if stop < *last {
                    return Err("Tab stops must be in ascending order.".to_string());
                }
            }
            stops.push(stop);
        }
        Ok(TabStops { stops })
    }
}

/// The columns to the left of what follows a character, given those to the
/// left of the character itself. Tab stops take precedence over the tab length.
/// `encoding` as [`byte_encoding`]: the columns of a character are its bytes there.
pub fn column_after(columns: i32, c: char, tab_length: i32, tab_stops: &TabStops, encoding: Option<&str>) -> i32 {
    if c != '\t' {
        return columns + source_columns(c, encoding);
    }
    let stop = tab_stops.tab_stop_after(columns);
    if stop > columns {
        stop
    } else {
        (columns / tab_length + 1) * tab_length
    }
}

/// [`column_after`] for a `LineSplitter`; with `bytes`, where the dialect counts a column as a byte, in
/// the [`byte_encoding`] of now (as [`crate::sources::ProgramArea::with_byte_columns`]).
pub fn column_rule(tab_length: i32, tab_stops: TabStops, bytes: bool) -> ColumnRule {
    let encoding = if bytes { byte_encoding() } else { None };
    Rc::new(move |columns, c| column_after(columns, c, tab_length, &tab_stops, encoding.as_deref()))
}

/// The encoding of the source (`--encoding`, [`cobaltite_core::util::source_encoding`]), `UTF-8` when it
/// is UTF-8 or none is given: where the dialect says so ([`crate::sources::ProgramArea::with_byte_columns`])
/// the columns of fixed and variable format count its bytes. Micro Focus counts a column as a byte: a
/// half-width katakana of Shift_JIS, two bytes in EUC, "moves source code" (FLAGEUC, message 1092, Visual
/// COBOL 8.0, HRCDRHCDIRCH), a line of variable format has "250 single-byte or 125 double-byte characters"
/// (HRLHLHINTR01U999), and a column is a character position, the storage of one character of USAGE
/// DISPLAY (glossary, HRLHLHGLOS01, UlZubuEfG3a7MzmmzMWEYg); docs/evidence/micro-focus.md, euc-halfwidth-kana-columns. In
/// UTF-8 too, on indirect evidence: its only measure of a line of a Unicode source is "256 bytes of source
/// when represented in UTF8 encoding" (free format, Visual COBOL 12.0, qEqyn_rdUHZxTI1S~ofKyA;
/// HRLHLHINTR01U008 from 3.0); docs/evidence/README.md, utf8-source-columns. IBM: a column is "a byte position within a
/// print line or within a reference format line" (Enterprise COBOL 6.4 Language Reference, SC27-8713-03,
/// glossary, p. 809), and so in COBOL for Linux on x86 1.2, which compiles a source in the code page of the
/// locale, UTF-8 among them (SC28-3117-01, p. 648; SC28-3118-01, pp. 201 and 205). cobc 3.2 of GnuCOBOL with
/// -std=default, mf and ibm counts bytes of Shift_JIS, EUC and UTF-8, measured. Pro*COBOL counts bytes as
/// well (the user's decision of 2026-12-22); from 11.1 on it refuses any character of UTF-8 which is not
/// ASCII anyway.
pub fn byte_encoding() -> Option<String> {
    as_byte_encoding(cobaltite_core::util::source_encoding())
}

fn as_byte_encoding(encoding: Option<String>) -> Option<String> {
    match cobaltite_core::util::is_utf8(encoding.as_deref()) {
        true => Some("UTF-8".to_string()),
        false => encoding,
    }
}

/// The encodings of files of their own, by their paths (`file_encodings` of the settings, from the
/// `[[override]]`s of a project): `None` for a file which has none, which is read in the encoding of the
/// source ([`cobaltite_core::util::source_encoding`]).
pub type FileEncodings = Rc<dyn Fn(&Path) -> Option<String>>;

thread_local! {
    static FILE_ENCODINGS: std::cell::RefCell<Option<FileEncodings>> = const { std::cell::RefCell::new(None) };
}

/// Sets the encodings of files of their own for this thread, which reads them while it parses: each
/// copybook and member in its own (see [`file_encoding`]). Gives back those it had, to be set again after.
pub fn set_thread_file_encodings(encodings: Option<FileEncodings>) -> Option<FileEncodings> {
    FILE_ENCODINGS.replace(encodings)
}

/// The encoding in which a file of this thread is read: its own, of [`set_thread_file_encodings`], if it
/// has one, else that of the source ([`cobaltite_core::util::source_encoding`]). By its name as the parser
/// gives it to its tokens; `None` (no file) is the source.
pub fn file_encoding(file: Option<&str>) -> Option<String> {
    own_file_encoding(file).or_else(cobaltite_core::util::source_encoding)
}

/// Why a file has an encoding of its own ([`own_file_encoding_why`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnEncoding {
    /// It began with the byte order mark of UTF-8, which overrides SOURCE-ENCODING (GUID-8D8BB85B).
    ByteOrderMark,
    /// The project gives it one (an `[[override]]` of `cobaltite.toml`, [`set_thread_file_encodings`]).
    Project,
    /// That of the sources, as it has no byte order mark, where the program file has one and so is read in
    /// UTF-8 ([`set_thread_members_encoding`]).
    OfTheSources,
}

/// The encoding which a file has of its own, if any: UTF-8 where it began with the byte order mark of UTF-8
/// when it was read ([`cobaltite_core::util::was_read_with_byte_order_mark`]) and the sources are in another
/// encoding, as the mark overrides SOURCE-ENCODING (GUID-8D8BB85B of Visual COBOL 11.0); else that of
/// [`project_file_encoding`].
pub fn own_file_encoding(file: Option<&str>) -> Option<String> {
    own_file_encoding_why(file).map(|(e, _)| e)
}

/// As [`own_file_encoding`], with why the file has it.
pub fn own_file_encoding_why(file: Option<&str>) -> Option<(String, OwnEncoding)> {
    let file = file?;
    if cobaltite_core::util::was_read_with_byte_order_mark(Path::new(file)) {
        let source = cobaltite_core::util::source_encoding();
        return (!cobaltite_core::util::is_utf8(source.as_deref())).then(|| ("UTF-8".to_string(), OwnEncoding::ByteOrderMark));
    }
    project_file_encoding_why(file)
}

/// The encoding in which a file is to be read, whatever its byte order mark when it was read before (the reader
/// finds the one it has now): that which the project gives it ([`set_thread_file_encodings`]), else, where the
/// program file has a byte order mark, that of the sources ([`set_thread_members_encoding`]); `None` where it is
/// that of the program.
pub fn project_file_encoding(file: Option<&str>) -> Option<String> {
    project_file_encoding_why(file?).map(|(e, _)| e)
}

fn project_file_encoding_why(file: &str) -> Option<(String, OwnEncoding)> {
    let source = cobaltite_core::util::source_encoding();
    // Under a program file with a byte order mark the encoding of the program is UTF-8, and one of UTF-8 is none of
    // its own (the project gives none which is that of the program by another label otherwise).
    let other = |e: &String| !(cobaltite_core::util::is_utf8(Some(e)) && cobaltite_core::util::is_utf8(source.as_deref()));
    let given = FILE_ENCODINGS.with_borrow(|f| f.as_ref().and_then(|f| f(Path::new(file)))).map(|e| e.trim().to_string()).filter(|e| !e.is_empty());
    if let Some(given) = given {
        return other(&given).then_some((given, OwnEncoding::Project));
    }
    MEMBERS_ENCODING.with_borrow(Clone::clone).filter(other).map(|e| (e, OwnEncoding::OfTheSources))
}

thread_local! {
    static MEMBERS_ENCODING: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Sets, for this thread, the encoding of the files which have none of their own other than the program file: that
/// of the sources, where the program file begins with the byte order mark of UTF-8, which makes it, and so the
/// program, UTF-8, while the mark of a file does not change the encoding of the others (GUID-8D8BB85B). Gives back
/// what it had, to be set again after.
pub fn set_thread_members_encoding(encoding: Option<String>) -> Option<String> {
    MEMBERS_ENCODING.replace(encoding.map(|e| e.trim().to_string()).filter(|e| !e.is_empty()))
}

/// [`byte_encoding`] of a file: the encoding whose bytes are its columns, in its own encoding
/// ([`file_encoding`]). Micro Focus, IBM and GnuCOBOL count the bytes of the file as it is.
pub fn byte_encoding_of(file: Option<&str>) -> Option<String> {
    as_byte_encoding(file_encoding(file))
}

/// Remembers the encoding of the last file asked for, as lines come file by file.
#[derive(Default)]
pub(crate) struct LastFile {
    name: Option<Rc<str>>,
    encoding: Option<String>,
}

impl LastFile {
    /// [`byte_encoding_of`] the file, or `source` (the byte encoding of the source, as it was when it
    /// was set) where the file has none of its own. None where `source` is none: columns which are no bytes.
    pub(crate) fn byte_encoding(&mut self, file: Option<&Rc<str>>, source: &Option<String>) -> Option<String> {
        let none = FILE_ENCODINGS.with_borrow(Option::is_none) && MEMBERS_ENCODING.with_borrow(Option::is_none) && !cobaltite_core::util::any_read_with_byte_order_mark();
        if source.is_none() || file.is_none() || none {
            return source.clone();
        }
        if self.name.as_ref().map(|n| &**n) != file.map(|f| &**f) {
            self.name = file.cloned();
            self.encoding = own_file_encoding(file.map(|f| &**f));
        }
        match &self.encoding {
            Some(own) => as_byte_encoding(Some(own.clone())),
            None => source.clone(),
        }
    }
}

/// The columns of a character which is not a tab: in a [`byte_encoding`] its bytes there, else
/// [`char_width_in_columns`]. A character whose bytes are not known there (U+FFFD for bytes which
/// were no character, one which the encoding does not have, or one which sequences of different
/// lengths stand for) keeps [`char_width_in_columns`], so that the line can still be read; a program
/// with it before the end of the last area of the line is not executed
/// ([`crate::sources::ProgramArea::problems`]), and neither is one with it in a literal, or any line of
/// Pro*COBOL with it (docs/using/input/README.md, the encoding of the source).
pub fn source_columns(c: char, encoding: Option<&str>) -> i32 {
    match encoding {
        Some(_) if !c.is_ascii() => match cobaltite_core::util::encoded_length(c, encoding) {
            Some(bytes) => bytes as i32,
            None => char_width_in_columns(c),
        },
        _ => char_width_in_columns(c),
    }
}

/// [`width_in_columns`] in a [`byte_encoding`].
pub fn width_in_source_columns(text: &str, encoding: Option<&str>) -> i32 {
    text.chars().map(|c| source_columns(c, encoding)).sum()
}

/// [`char_index_for_column`] in a [`byte_encoding`].
pub fn char_index_for_source_column(text: &str, column: i32, encoding: Option<&str>) -> usize {
    let mut c = 0;
    let mut count = 0;
    for (i, ch) in text.chars().enumerate() {
        c += source_columns(ch, encoding);
        count = i + 1;
        if c >= column {
            return i + 1;
        }
    }
    count
}

/// Whether the encoding is UTF-16, of either byte order: each character there has two or four bytes.
pub fn is_utf16(encoding: &str) -> bool {
    let is_a = |bytes: &[u8]| cobaltite_core::util::decode_bytes_with(bytes, Some(encoding)) == "A";
    is_a(b"A\0") || is_a(b"\0A")
}

impl FromStr for TabStops {
    type Err = String;

    fn from_str(s: &str) -> Result<TabStops, String> {
        TabStops::from_csv(s)
    }
}

impl fmt::Display for TabStops {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, s) in self.stops.iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            write!(f, "{}", s)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Strings
// ---------------------------------------------------------------------------

/// How many columns a single character takes up ("half width" characters
/// take one, "full width" ones take two). `Strings.getWidthInColumns(char)`.
pub fn char_width_in_columns(c: char) -> i32 {
    let c = c as u32;
    if c <= 0xFF || (0xFF61..=0xFFDC).contains(&c) || (0xFFE8..=0xFFEE).contains(&c) {
        1
    } else {
        2
    }
}

/// `Strings.getWidthInColumns(String)`.
pub fn width_in_columns(text: &str) -> i32 {
    text.chars().map(char_width_in_columns).sum()
}

/// Given a column number, which character index matches it ?
/// `Strings.getCharIndexForColumn`.
pub fn char_index_for_column(text: &str, column: i32) -> usize {
    let mut c = 0;
    let mut count = 0;
    for (i, ch) in text.chars().enumerate() {
        c += char_width_in_columns(ch);
        count = i + 1;
        if c >= column {
            return i + 1;
        }
    }
    count
}

/// Java's `String.equalsIgnoreCase`.
pub fn eq_ignore_case(a: &str, b: &str) -> bool {
    let mut x = a.chars();
    let mut y = b.chars();
    loop {
        match (x.next(), y.next()) {
            (None, None) => return true,
            (Some(c), Some(d)) => {
                if c != d {
                    let (cu, du) = (c.to_uppercase().next(), d.to_uppercase().next());
                    if cu != du && c.to_lowercase().next() != d.to_lowercase().next() {
                        return false;
                    }
                }
            }
            _ => return false,
        }
    }
}

/// Equivalent of Java's `s.trim().length() > 0`: does the text hold any
/// character above U+0020 ?
pub fn is_not_blank(text: &str) -> bool {
    text.chars().any(|c| c > ' ')
}

// ---------------------------------------------------------------------------
// Files / FilenameFilters
// ---------------------------------------------------------------------------

/// The "name" part of a file name: everything up to the final dot
/// (`Files.getName`).
pub fn name_of(file_name: &str) -> &str {
    cobaltite_core::util::base_name(file_name)
}

/// The extension of a file name: everything after the final dot, or ""
/// (`Files.getExtension`).
pub fn extension_of(file_name: &str) -> &str {
    cobaltite_core::util::extension(file_name)
}

/// The file name of a path, as a string ("" if there is none).
pub fn file_name_of(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// `java.io.FilenameFilter`: decides whether a file with the given name in
/// the given folder is acceptable.
pub trait FilenameFilter {
    fn accept(&self, dir: &Path, name: &str) -> bool;
}

impl<F: Fn(&Path, &str) -> bool> FilenameFilter for F {
    fn accept(&self, dir: &Path, name: &str) -> bool {
        self(dir, name)
    }
}

/// A filter accepting all files except the given one
/// (`FilenameFilters.exclude`).
pub fn exclude(file: Option<&Path>) -> Box<dyn FilenameFilter> {
    match file {
        None => Box::new(|_: &Path, _: &str| true),
        Some(file) => {
            let folder = file.parent().map(Path::to_path_buf);
            let file_name = file_name_of(file);
            Box::new(move |path: &Path, name: &str| {
                folder.as_deref() != Some(path) || !eq_ignore_case(name, &file_name)
            })
        }
    }
}

/// A filter accepting files accepted by all given filters
/// (`FilenameFilters.and`). No filters means nothing is accepted.
pub fn and(filters: Vec<Box<dyn FilenameFilter>>) -> Box<dyn FilenameFilter> {
    if filters.is_empty() {
        return Box::new(|_: &Path, _: &str| false);
    }
    Box::new(move |dir: &Path, name: &str| filters.iter().all(|f| f.accept(dir, name)))
}

/// `Files.offset(String, File)`.
pub fn offset_path(relative: Option<&str>, path: Option<&Path>) -> Vec<PathBuf> {
    match (path, relative) {
        (None, _) => Vec::new(),
        (Some(p), None) => vec![p.to_path_buf()],
        (Some(p), Some(r)) => vec![p.join(r)],
    }
}

/// `Files.offset(String, List<File>)`.
pub fn offset_paths(relative: Option<&str>, paths: &[PathBuf]) -> Vec<PathBuf> {
    match relative {
        None => paths.to_vec(),
        Some(r) => paths.iter().map(|p| p.join(r)).collect(),
    }
}

/// Picks one file out of a list of candidates (`koopa.core.util.Select`).
pub type Select<'a> = &'a dyn Fn(&[PathBuf]) -> Option<PathBuf>;

/// Selects the first candidate.
pub fn first(list: &[PathBuf]) -> Option<PathBuf> {
    list.first().cloned()
}

/// Looks in each of the given paths for files matching the filter, and asks
/// the selector which one to return (`Files.find`).
///
/// Unlike Java's `File.listFiles`, whose order is unspecified, candidates in
/// each folder are sorted by name, so results are deterministic.
///
/// An empty path is the current folder: it is the folder of a file named without one, as
/// `MAIN.cbl` on the command line, whose `parent()` is `""`, which cannot be listed. So Micro
/// Focus finds a copybook in "the folder which has the main source program" (コピーブックの検索順序,
/// HHBUCHCOMP0D of Visual COBOL 11.0) also when the program is named so. The files found keep the
/// path as given (`X.cpy`, not `./X.cpy`).
pub fn find(paths_in_order: &[PathBuf], filter: &dyn FilenameFilter, selector: Select<'_>) -> Option<PathBuf> {
    for path in paths_in_order {
        let listed = if path.as_os_str().is_empty() { Path::new(".") } else { path.as_path() };
        // Also one which is not there: a copybook can come there.
        cobaltite_core::inputs::folder(listed);
        let entries = match std::fs::read_dir(listed) {
            Ok(e) => e,
            Err(_) => continue,
        };
        let mut matches: Vec<PathBuf> = entries
            .filter_map(|e| e.ok())
            .filter(|e| filter.accept(path, &e.file_name().to_string_lossy()))
            .map(|e| path.join(e.file_name()))
            .collect();
        if matches.is_empty() {
            continue;
        }
        matches.sort();
        if let Some(m) = selector(&matches) {
            return Some(m);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_stops() {
        let t = TabStops::from_csv("4,8,12").unwrap();
        assert!(!t.undefined());
        assert_eq!(t.tab_stop_after(0), 4);
        assert_eq!(t.tab_stop_after(4), 8);
        assert_eq!(t.tab_stop_after(12), -1);
        assert_eq!(t.to_string(), "4,8,12");
        assert!(TabStops::from_csv("8,4").is_err());
        assert!(TabStops::from_csv("a").is_err());
        assert!(TabStops::from_csv(" ").unwrap().undefined());
    }

    #[test]
    fn columns() {
        assert_eq!(width_in_columns("abc"), 3);
        assert_eq!(width_in_columns("a\u{4e2d}b"), 4);
        assert_eq!(char_index_for_column("a\u{4e2d}b", 2), 2);
        assert_eq!(char_index_for_column("a\u{4e2d}b", 3), 2);
        assert_eq!(char_index_for_column("abc", 7), 3);
    }

    /// In an encoding other than UTF-8 a column is a byte, as Micro Focus counts it: a half-width
    /// katakana of Shift_JIS has two bytes in EUC and "moves source code" (FLAGEUC, message 1092,
    /// HRCDRHCDIRCH); "250 single-byte or 125 double-byte characters" (HRLHLHINTR01U999).
    #[test]
    fn source_columns_count_bytes_of_the_encoding() {
        let (sjis, euc) = (Some("Shift_JIS"), Some("EUC-JP"));
        // ｱ: one byte in Shift_JIS, two in EUC; テ two in both; § one column, two bytes in Shift_JIS.
        assert_eq!((source_columns('ｱ', None), source_columns('ｱ', sjis), source_columns('ｱ', euc)), (1, 1, 2));
        assert_eq!((source_columns('テ', None), source_columns('テ', sjis), source_columns('テ', euc)), (2, 2, 2));
        assert_eq!((source_columns('§', None), source_columns('§', sjis)), (1, 2));
        assert_eq!(width_in_source_columns("Aｱｱテ", euc), 7);
        assert_eq!(width_in_source_columns("Aｱｱテ", sjis), 5);
        assert_eq!(char_index_for_source_column("Aｱｱテ", 3, euc), 2);
        assert_eq!(char_index_for_source_column("Aｱｱテ", 3, sjis), 3);
        assert_eq!(column_after(5, '\t', 8, &TabStops::new(), euc), 8);
        assert_eq!(column_after(5, 'ｱ', 8, &TabStops::new(), euc), 7);
        // U+FFFD: its bytes are not known, so the columns of Koopa; a program with it before the end of
        // the last area is not executed (ProgramArea::problems).
        assert_eq!(source_columns('\u{FFFD}', euc), 2);
    }

    /// In UTF-8 a column is a byte as well where the dialect counts bytes: Micro Focus (256 bytes of
    /// UTF8, qEqyn_rdUHZxTI1S~ofKyA; glossary UlZubuEfG3a7MzmmzMWEYg), IBM (SC28-3117-01, p. 648),
    /// cobc 3.2 measured. Without a byte encoding the columns of Koopa stay.
    #[test]
    fn source_columns_count_bytes_of_utf_8() {
        let utf8 = Some("UTF-8");
        assert_eq!((source_columns('é', utf8), source_columns('あ', utf8), source_columns('𠮷', utf8)), (2, 3, 4));
        assert_eq!((source_columns('é', None), source_columns('あ', None)), (1, 2));
        assert_eq!(width_in_source_columns("Aéあ", utf8), 6);
        assert_eq!(char_index_for_source_column("Aéあ", 3, utf8), 2);
        // Bytes which were no character of UTF-8 are not known (ProgramArea::problems refuses them).
        assert_eq!(source_columns('\u{FFFD}', utf8), 2);
    }

    /// UTF-16, in which a column of fixed format is not known where the columns are bytes (MF
    /// HRLHLHINTR01U999; SOURCE-ENCODING"UTF16", GUID-8D8BB85B, says nothing of columns).
    #[test]
    fn utf_16_of_either_byte_order() {
        for e in ["UTF-16LE", "UTF-16BE", "utf-16"] {
            assert!(is_utf16(e), "{e}");
        }
        for e in ["UTF-8", "Shift_JIS", "EUC-JP", "ISO-8859-1", "US-ASCII", "windows-1252"] {
            assert!(!is_utf16(e), "{e}");
        }
    }
}
