//! The pages of the manuals which the docs cite (the Markdown files under docs/ in English, Chinese and
//! Japanese, and the translations of the README, but the search records in docs/evidence/, the open items of
//! todo.md and the generated syntax-diagrams.md with its pages)
//! are each named by a test or by the code: what they tell is pinned there. A page which only says
//! where something comes from, with nothing which a test can show, is in `manual_pages_exempt.tsv`,
//! with the reason; so is one still to be pinned ("pending:").
//!
//! A page is named by its ID, in one of the forms which the docs cite:
//! - Micro Focus: `HR…`, `BK…`, `HH…` and `HCOM…` as they are (8 characters or more, capitals and
//!   digits; not `HRLHLHPDF…` with an ellipsis, which names a group of pages), and `GUID-` with the
//!   first 8 hexadecimal digits of the GUID, as the docs mostly write them;
//! - Rocket Software (Visual COBOL and Enterprise Developer 12.0): three small letters and the 13
//!   digits of a time, such as `abc1700000000001`;
//! - Hitachi (OpenTP1, itpfdoc.hitachi.co.jp): the name of the HTML page, `PCBL` or `TCPI` and four
//!   digits, such as `PCBL9999`.
//!
//! Not checked:
//! - the part numbers of IBM and Oracle (`SC27-8713-03`, `A96113-04`), which name a book, with a
//!   page or section written in many ways after them;
//! - the topic IDs of IBM Documentation (`dfhp4_sendmap`, `dfha2_…`), which are small letters,
//!   digits and `_` like many words of code;
//! - the page names of Server Express and of older Micro Focus books (`rhesql16`, `cyadir`), small
//!   letters which the same pages of later books have as `HR…` IDs.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const EXEMPT: &str = "manual_pages_exempt.tsv";

/// The docs which are not checked: open items, and pages made from the specs.
const NOT_CITING: [&str; 2] = ["todo.md", "syntax-diagrams.md"];

/// The folders under docs/ which are not checked: the search records, and the pages made from the specs.
const NOT_CITING_FOLDERS: [&str; 2] = ["evidence", "syntax-diagrams"];

/// The translations of the README, at the root of the repository.
const README_TRANSLATIONS: [&str; 2] = ["README.zh.md", "README.ja.md"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The ID of a page at the start of `rest`, which follows no letter, digit or `_`.
fn id_at(rest: &[char]) -> Option<String> {
    let is_word = |c: &char| c.is_ascii_alphanumeric() || *c == '_';
    let starts = |prefix: &str| rest.iter().take(prefix.len()).copied().eq(prefix.chars());
    let ends_at = |n: usize| !rest.get(n).is_some_and(is_word);
    let text = |n: usize| rest[..n].iter().collect::<String>();
    if starts("GUID-") {
        let digits = rest[5..].iter().take_while(|c| c.is_ascii_hexdigit()).count();
        return (digits >= 8).then(|| format!("GUID-{}", text(13)[5..].to_ascii_uppercase()));
    }
    if ["HR", "BK", "HH", "HCOM"].iter().any(|p| starts(p)) {
        let n = rest.iter().take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).count();
        return (n >= 8 && ends_at(n) && rest.get(n) != Some(&'…')).then(|| text(n));
    }
    if starts("PCBL") || starts("TCPI") {
        let digits = rest[4..].iter().take_while(|c| c.is_ascii_digit()).count();
        return (digits == 4 && ends_at(8)).then(|| text(8));
    }
    let letters = rest.iter().take_while(|c| c.is_ascii_lowercase()).count();
    let digits = rest.iter().skip(letters).take_while(|c| c.is_ascii_digit()).count();
    (letters == 3 && digits == 13 && rest[3] == '1' && ends_at(16)).then(|| text(16))
}

/// The IDs of pages in a text.
fn ids(text: &str) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    (0..chars.len()).filter(|&i| i == 0 || !is_word(chars[i - 1])).filter_map(|i| id_at(&chars[i..])).collect()
}

/// Those in the files under `folder`, but for the list of exemptions and what is built.
fn ids_below(folder: &Path, out: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name != "target" && name != "node_modules" {
                ids_below(&path, out);
            }
        } else if name != EXEMPT {
            if let Ok(bytes) = fs::read(&path) {
                out.extend(ids(&String::from_utf8_lossy(&bytes)));
            }
        }
    }
}

/// The exemptions: an ID, a tab and why.
fn exempt() -> BTreeMap<String, String> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(EXEMPT)).unwrap();
    let mut out = BTreeMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let (id, why) = line.split_once('\t').unwrap_or((line, ""));
        assert!(!why.trim().is_empty(), "{EXEMPT}: {id} has no reason");
        assert!(out.insert(id.to_string(), why.to_string()).is_none(), "{EXEMPT}: {id} is there twice");
    }
    out
}

/// The docs which cite pages: the Markdown files under docs/ (the chapter folders, docs/zh and docs/ja), but
/// [`NOT_CITING`] and [`NOT_CITING_FOLDERS`], and [`README_TRANSLATIONS`].
fn citing_docs() -> Vec<PathBuf> {
    fn below(folder: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if !NOT_CITING_FOLDERS.contains(&name.as_str()) {
                    below(&path, out);
                }
            } else if name.ends_with(".md") && !NOT_CITING.contains(&name.as_str()) {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    below(&root().join("docs"), &mut out);
    out.extend(README_TRANSLATIONS.iter().map(|r| root().join(r)));
    out.sort();
    out
}

#[test]
fn cited_pages_are_tested() {
    let docs = citing_docs();
    assert!(docs.iter().any(|d| d.ends_with("dialects/compatibility/README.md")) && docs.iter().any(|d| d.ends_with("using/input/README.md")), "{docs:?}");
    let cited: BTreeSet<String> = docs.iter().flat_map(|d| ids(&fs::read_to_string(d).unwrap())).collect();
    let mut named = BTreeSet::new();
    ids_below(&root().join("crates"), &mut named);
    ids_below(&root().join("apps"), &mut named);
    let exempt = exempt();
    let missing: Vec<&String> = cited.iter().filter(|id| !named.contains(*id) && !exempt.contains_key(*id)).collect();
    assert!(missing.is_empty(), "pages which the docs cite, but no test or code names, nor {EXEMPT}: {missing:?}");
    let stale: Vec<&String> = exempt.keys().filter(|id| named.contains(*id) || !cited.contains(*id)).collect();
    assert!(stale.is_empty(), "in {EXEMPT}, but named by a test or the code, or no longer cited: {stale:?}");
}

#[test]
fn ids_of_pages() {
    let text = "HRCDRHCDIR4E, GUID-134d0d5e-BF9B and (GUID-9B910ADC); not XHRLHLHPDF60A, HRX or GUID-12";
    let found: Vec<String> = ids(text).into_iter().collect();
    assert_eq!(found, ["GUID-134D0D5E", "GUID-9B910ADC", "HRCDRHCDIR4E"]);
}

/// The other forms: HH… and HCOM… of Micro Focus, the IDs of Rocket Software 12.0 and the pages of
/// Hitachi OpenTP1; not a group of pages with an ellipsis, a longer number, or one inside a word.
#[test]
fn ids_of_pages_in_other_forms() {
    let text = "HHABCDEF01; HCOMABCDEF007 (abc1700000000001 of 12.0), PCBL9998 to PCBL9999 and TCPI9999. \
                Not HRLHLHPDF…, HHX, HCOM12, xabc1700000000001, abc17000000000010, ab1700000000001, PCBL99980, \
                XPCBL9998, PCBL999 or TCPI99A9; nor SC27-8713-03 or A96113-04.";
    let found: Vec<String> = ids(text).into_iter().collect();
    assert_eq!(found, ["HCOMABCDEF007", "HHABCDEF01", "PCBL9998", "PCBL9999", "TCPI9999", "abc1700000000001"]);
}
