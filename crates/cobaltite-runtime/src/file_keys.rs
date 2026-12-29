//! [MF] The record of its keys which an indexed file begins with, so that an OPEN by other keys is found (KEYCHECK, HRCDRHCDIR3Z;
//! 39, HRLHLPDF613U907). The layout is our own, as no page has one which we may write: design/indexed-file-format.md.
//! `KeyedFile.java` reads and writes the same bytes.

use std::io::Read;
use std::path::Path;

use crate::files::{OpenMode, Organization};
use crate::keyed::Key;
use crate::run_records::{parse_description, Description};

/// What each version of such a file begins with, before its number.
const NAME: &[u8] = b"cobaltite indexed file ";
/// The beginning of a file with the record of its keys.
const RECORDED: &[u8; 32] = b"cobaltite indexed file 2\n\0\0\0\0\0\0\0";
/// The same where a key has SUPPRESS, whose records can have no place in the orders: a version which does not know this refuses the file as a later one.
const RECORDED_SPARSE: &[u8; 32] = b"cobaltite indexed file 3\n\0\0\0\0\0\0\0";
/// The same where a key has several parts, with SUPPRESS or not.
const RECORDED_SPLIT: &[u8; 32] = b"cobaltite indexed file 4\n\0\0\0\0\0\0\0";
/// The three, and what each is for.
const ALL_RECORDED: [&[u8; 32]; 3] = [RECORDED, RECORDED_SPARSE, RECORDED_SPLIT];

/// The beginning of a file with these keys.
fn recorded(description: &Description) -> &'static [u8; 32] {
    match () {
        _ if description.is_split() => RECORDED_SPLIT,
        _ if description.is_sparse() => RECORDED_SPARSE,
        _ => RECORDED,
    }
}
/// So many letters of the beginning are the word `cobaltite`: a shorter file can be a record of a file without the record.
const FEWEST: usize = 9;
/// Where the description of the keys is: after the text, the length of all in 4 bytes, whether the orders follow, and the smallest record in 8.
const DESCRIPTION: usize = 45;
/// The longest beginning there is, with some room.
const LONGEST: u64 = 20_000;

/// The attributes of an indexed file which are fixed when it is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileKeys {
    pub(crate) smallest: usize,
    pub(crate) largest: usize,
    pub(crate) organization: Organization,
    /// The record key first.
    pub(crate) keys: Vec<Key>,
}

/// How the content of an indexed file begins.
pub(crate) enum Start<'a> {
    /// Without the record of its keys.
    Without,
    /// A later version, which this one does not know.
    Later,
    /// Cut in the record of its keys, or with one which cannot be right.
    Broken,
    /// `rest` begins with the orders of the alternate keys if it has them.
    With { keys: FileKeys, has_orders: bool, rest: &'a [u8] },
}

impl FileKeys {
    fn description(&self) -> Description {
        crate::one_path::KeyedLayout { is_relative: false, organization: self.organization, largest: self.largest, keys: self.keys.clone() }.description()
    }

    /// What comes before the records: `orders` are those of the alternate keys, if the records alone do not tell them.
    pub(crate) fn beginning(&self, orders: Option<&[u8]>) -> Vec<u8> {
        let description = self.description();
        let name = recorded(&description);
        let description = description.bytes();
        let length = DESCRIPTION + description.len();
        let orders_length = orders.map_or(0, <[u8]>::len);
        // A version which does not know this takes a file whose length does not fit for no file of its own.
        let pad = usize::from(self.organization == Organization::Fixed && (length + orders_length).is_multiple_of(self.largest.max(1)));
        let mut out = Vec::with_capacity(length + pad + orders_length);
        out.extend(name);
        out.extend(((length + pad) as u32).to_be_bytes());
        out.push(u8::from(orders.is_some()));
        out.extend((self.smallest as u64).to_be_bytes());
        out.extend(description);
        out.resize(length + pad, 0);
        out.extend(orders.unwrap_or_default());
        out
    }

    fn read(content: &[u8]) -> Option<(FileKeys, bool, usize)> {
        let length = u32::from_be_bytes(content.get(32..36)?.try_into().ok()?) as usize;
        let has_orders = match content.get(36)? {
            0 => false,
            1 => true,
            _ => return None,
        };
        let smallest = usize::try_from(u64::from_be_bytes(content.get(37..DESCRIPTION)?.try_into().ok()?)).ok()?;
        let (description, used) = parse_description(content.get(DESCRIPTION..)?).ok()?;
        let largest = usize::try_from(description.largest).ok()?;
        let organization = match description.kind {
            1 => Organization::Fixed,
            2 => Organization::Varying,
            3 => Organization::Counted,
            4 => Organization::Headed,
            _ => return None,
        };
        let pad = length.checked_sub(DESCRIPTION + used)?;
        if pad > 1 || content.get(length - pad..length)?.iter().any(|&b| b != 0) {
            return None;
        }
        if !content.starts_with(recorded(&description)) {
            return None;
        }
        let keys = description.keys.iter().map(|k| {
            let part = |&(start, end): &(u64, u64)| {
                let (start, end) = (usize::try_from(start).ok()?, usize::try_from(end).ok()?);
                (start < end && end <= smallest).then_some(start..end)
            };
            Some(Key { place: part(&k.place)?, duplicates: k.duplicates, sparse: k.sparse, more: k.more.iter().map(part).collect::<Option<_>>()? })
        });
        let keys = keys.collect::<Option<Vec<Key>>>()?;
        let has_sizes = if organization == Organization::Fixed { smallest == largest } else { smallest <= largest };
        let is_right = !keys.is_empty() && !keys[0].duplicates && keys[0].sparse.is_none() && has_sizes;
        is_right.then_some((FileKeys { smallest, largest, organization, keys }, has_orders, length))
    }
}

pub(crate) fn start(content: &[u8]) -> Start<'_> {
    if content.len() < RECORDED.len() {
        let is_cut = content.len() >= FEWEST && (ALL_RECORDED.iter().any(|r| r.starts_with(content)) || crate::keyed::ORDERS.starts_with(content));
        return if is_cut { Start::Broken } else { Start::Without };
    }
    if ALL_RECORDED.iter().any(|r| content.starts_with(&r[..])) {
        return match FileKeys::read(content) {
            Some((keys, has_orders, length)) => Start::With { keys, has_orders, rest: &content[length..] },
            None => Start::Broken,
        };
    }
    let number = content.strip_prefix(NAME).map(|rest| &rest[..rest.iter().take_while(|b| b.is_ascii_digit()).count()]);
    let is_later = number.is_some_and(|n| !n.is_empty() && n != b"1" && content.get(NAME.len() + n.len()) == Some(&b'\n'));
    if is_later { Start::Later } else { Start::Without }
}

/// The first bytes of the file, in which the record of its keys is; empty if it cannot be read, which the OPEN itself tells.
pub(crate) fn first_bytes(path: &Path) -> Vec<u8> {
    let mut out = Vec::new();
    // What is no file, such as a pipe, is not looked into: that could wait.
    if path.metadata().is_ok_and(|m| m.is_file()) {
        let _ = std::fs::File::open(path).and_then(|f| f.take(LONGEST).read_to_end(&mut out));
    }
    out
}

/// Whether a file which is opened as a sequential one is an indexed one, by the record of its keys.
pub(crate) fn is_indexed(path: &Path) -> bool {
    matches!(start(&first_bytes(path)), Start::With { .. } | Start::Later | Start::Broken)
}

fn file_text(name: &str, path: &Path) -> String {
    format!("{name} ({})", path.display())
}

pub(crate) fn later_text(name: &str, path: &Path, mode: OpenMode) -> String {
    format!(
        "not supported: OPEN {} of {}: a later version of Cobaltite made it, whose record of the keys is not known here; it is left as it is",
        crate::one_path::shown(mode),
        file_text(name, path)
    )
}

/// UFI046.
pub(crate) fn lines_text(name: &str, path: &Path, mode: OpenMode) -> String {
    format!(
        "not supported: OPEN {} of {}: it is an indexed file, which begins with the record of its keys, and the program has it LINE SEQUENTIAL: \
         39 is only for the other organizations (HRLHLPDF613U907)",
        crate::one_path::shown(mode),
        file_text(name, path)
    )
}

/// UFI045.
pub(crate) fn sizes_text(name: &str, path: &Path, mode: OpenMode, file: (usize, usize), own: (usize, usize)) -> String {
    format!(
        "not supported: OPEN {} of {}: its records were described with {} to {} characters when it was made, and the program has {} to {}: \
         they are fixed attributes (HRLHLHGLOS01), and which of those an OPEN looks at is left to the system (HRLHLHPDFA07)",
        crate::one_path::shown(mode),
        file_text(name, path),
        file.0,
        file.1,
        own.0,
        own.1
    )
}

/// UFI047, for one which is damaged.
pub(crate) fn gnucobol_broken_text(name: &str, path: &Path, mode: OpenMode) -> String {
    format!(
        "not supported: OPEN {} of {}: a program of Micro Focus made it, and it is damaged",
        crate::one_path::shown(mode),
        file_text(name, path)
    )
}

/// UFI047 and UFI049, for a program which has another organization (`RELATIVE`).
pub(crate) fn gnucobol_organization_text(name: &str, path: &Path, mode: OpenMode, organization: &str) -> String {
    format!(
        "not supported: OPEN {} of {}: it is an indexed file, which a program of Micro Focus made and which begins with the record of its keys, \
         and this program of GnuCOBOL has it {organization}",
        crate::one_path::shown(mode),
        file_text(name, path)
    )
}

/// UFI047.
pub(crate) fn gnucobol_text(name: &str, path: &Path, mode: OpenMode) -> String {
    format!(
        "not supported: OPEN {} of {}: a program of Micro Focus made it, with other keys or record lengths than this program of GnuCOBOL has",
        crate::one_path::shown(mode),
        file_text(name, path)
    )
}

/// [MF] KEYCHECK was written, and the file does not tell its keys.
pub(crate) fn without_keys_text(name: &str, path: &Path) -> String {
    format!(
        "warning: the keys of {} cannot be checked, as KEYCHECK asks (HRCDRHCDIR3Z): the file does not have the record of its keys, \
         which one has that a program of Micro Focus makes here with OPEN OUTPUT: docs/using/indexed-files.md",
        file_text(name, path)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(organization: Organization, smallest: usize, largest: usize) -> FileKeys {
        let keys = vec![Key { place: 0..1, duplicates: false, sparse: None, more: Vec::new() }, Key { place: 1..3, duplicates: true, sparse: None, more: Vec::new() }];
        FileKeys { smallest, largest, organization, keys }
    }

    /// The bytes of design/indexed-file-format.md, which `KeyedFile.java` has too.
    #[test]
    fn the_layout_of_the_design_page() {
        let bytes = keys(Organization::Fixed, 6, 6).beginning(None);
        let mut expected = b"cobaltite indexed file 2\n".to_vec();
        expected.extend([0; 7]);
        expected.extend([0, 0, 0, 92, 0]);
        expected.extend([0, 0, 0, 0, 0, 0, 0, 6]);
        expected.extend([1, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 2]);
        expected.extend([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
        expected.extend([0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 3, 1]);
        assert_eq!(bytes, expected);
        // 92 is a multiple of 4, so one byte more: what does not know this finds no whole number of records.
        assert_eq!(keys(Organization::Fixed, 4, 4).beginning(None).len(), 93);
        assert_eq!(keys(Organization::Headed, 3, 4).beginning(None).len(), 92);
        assert_eq!(keys(Organization::Fixed, 6, 6).beginning(Some(&[0; 8])).len(), 100);
        assert_eq!(keys(Organization::Fixed, 5, 5).beginning(Some(&[0; 8])).len(), 101);
    }

    /// The same for a key with SUPPRESS "A" (fhmisc): number 3, and the character behind the byte of the duplicates.
    #[test]
    fn the_layout_with_a_suppressed_key() {
        let mut own = keys(Organization::Fixed, 6, 6);
        own.keys[1].sparse = Some(b'A');
        let bytes = own.beginning(None);
        let plain = keys(Organization::Fixed, 6, 6).beginning(None);
        let mut expected = plain.clone();
        (expected[23], expected[35], expected[91]) = (b'3', 93, 3);
        expected.push(b'A');
        assert_eq!(bytes, expected);
        let Start::With { keys: read, has_orders: false, rest: b"" } = start(&bytes) else { panic!("{}", bytes.escape_ascii()) };
        assert_eq!(read, own);
        // The number and the keys have to go together.
        for (of, number) in [(&bytes, b'2'), (&plain, b'3')] {
            let mut wrong = of.clone();
            wrong[23] = number;
            assert!(matches!(start(&wrong), Start::Broken), "{}", wrong.escape_ascii());
        }
        assert!((FEWEST..bytes.len()).all(|n| matches!(start(&bytes[..n]), Start::Broken)));
    }

    #[test]
    fn what_was_written_is_read() {
        for (organization, orders) in [(Organization::Fixed, None), (Organization::Varying, Some(&[7; 16][..])), (Organization::Counted, None), (Organization::Headed, None)] {
            let own = keys(organization, 4, 4);
            let mut bytes = own.beginning(orders);
            bytes.extend(b"1abc");
            let Start::With { keys, has_orders, rest } = start(&bytes) else { panic!("{organization:?}") };
            assert_eq!((keys, has_orders), (own, orders.is_some()));
            assert_eq!(rest, [orders.unwrap_or_default(), &b"1abc"[..]].concat());
        }
    }

    /// Each beginning of it from the word `cobaltite` on, and each value which cannot be, is a broken file (RT041).
    #[test]
    fn a_beginning_which_is_cut_or_wrong() {
        let bytes = keys(Organization::Fixed, 6, 6).beginning(None);
        for length in 0..bytes.len() {
            let is_broken = matches!(start(&bytes[..length]), Start::Broken);
            assert_eq!(is_broken, length >= FEWEST, "{length}");
        }
        assert!(matches!(start(&crate::keyed::ORDERS[..20]), Start::Broken));
        // The length, the flag, the smallest and the largest record, the kind, the number of keys, a key behind the smallest record, one without
        // characters, duplicates of the record key.
        for (at, value) in [(35, 90), (36, 2), (44, 2), (44, 7), (53, 9), (45, 0), (45, 5), (57, 0), (57, 1), (90, 9), (73, 0), (74, 1)] {
            let mut wrong = bytes.clone();
            wrong[at] = value;
            assert!(matches!(start(&wrong), Start::Broken), "{at}");
        }
    }

    #[test]
    fn versions_and_files_without_it() {
        assert!(matches!(start(b"cobaltite indexed file 4\nand what it has behind that"), Start::Later));
        assert!(matches!(start(b"cobaltite indexed file 12\nand what it has behind that"), Start::Later));
        for content in [&b""[..], b"c", b"cobaltit", b"cobalt blue", crate::keyed::ORDERS, b"cobaltite indexed file x\nand what it has behind that", b"1abc2abc"] {
            assert!(matches!(start(content), Start::Without), "{content:?}");
        }
        // As long as the text of the header, and the digits go on to its end.
        let digits = b"cobaltite indexed file 123456789";
        assert_eq!(digits.len(), RECORDED.len());
        assert!(matches!(start(digits), Start::Without));
    }
}
