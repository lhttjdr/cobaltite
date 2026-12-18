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
pub fn column_after(columns: i32, c: char, tab_length: i32, tab_stops: &TabStops) -> i32 {
    if c != '\t' {
        return columns + char_width_in_columns(c);
    }
    let stop = tab_stops.tab_stop_after(columns);
    if stop > columns {
        stop
    } else {
        (columns / tab_length + 1) * tab_length
    }
}

/// [`column_after`] for a `LineSplitter`.
pub fn column_rule(tab_length: i32, tab_stops: TabStops) -> ColumnRule {
    Rc::new(move |columns, c| column_after(columns, c, tab_length, &tab_stops))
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
pub fn find(paths_in_order: &[PathBuf], filter: &dyn FilenameFilter, selector: Select<'_>) -> Option<PathBuf> {
    for path in paths_in_order {
        // Also one which is not there: a copybook can come there.
        cobaltite_core::inputs::folder(path);
        let entries = match std::fs::read_dir(path) {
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
}
