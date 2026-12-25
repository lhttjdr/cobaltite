//! The reserved words which completion offers: those of the dialect of the settings, as the parser
//! has them (`Dialect::reserves` of cobaltite-grammars). The parser has no list of them,
//! only a test of each word; so every word of its lists is tested, and those it reserves are kept.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

use cobaltite_api::ParserSettings;

/// The lists of reserved words of the parser (`crates/cobaltite-grammars/words`), by their path in
/// that folder. A test checks that none is missing.
const LISTS: &[(&str, &str)] = &[
    ("FUJITSU.txt", include_str!("../../../crates/cobaltite-grammars/words/FUJITSU.txt")),
    ("GC.txt", include_str!("../../../crates/cobaltite-grammars/words/GC.txt")),
    ("IBM.txt", include_str!("../../../crates/cobaltite-grammars/words/IBM.txt")),
    ("ILE.txt", include_str!("../../../crates/cobaltite-grammars/words/ILE.txt")),
    ("ISO1985.txt", include_str!("../../../crates/cobaltite-grammars/words/ISO1985.txt")),
    ("ISO2002.txt", include_str!("../../../crates/cobaltite-grammars/words/ISO2002.txt")),
    ("ISO2014.txt", include_str!("../../../crates/cobaltite-grammars/words/ISO2014.txt")),
    ("MF-ANS74.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-ANS74.txt")),
    ("MF-ANS85.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-ANS85.txt")),
    ("MF-BS2000.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-BS2000.txt")),
    ("MF-COBOL370.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-COBOL370.txt")),
    ("MF-DOSVS.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-DOSVS.txt")),
    ("MF-ENTCOBOL.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-ENTCOBOL.txt")),
    ("MF-ISO2002.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-ISO2002.txt")),
    ("MF-MANAGED.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-MANAGED.txt")),
    ("MF-MS.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-MS.txt")),
    ("MF-MVS.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-MVS.txt")),
    ("MF-OS390.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-OS390.txt")),
    ("MF-OSVS.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-OSVS.txt")),
    ("MF-SAA.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-SAA.txt")),
    ("MF-VSC2.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-VSC2.txt")),
    ("MF-WINDOW1.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-WINDOW1.txt")),
    ("MF-XOPEN.txt", include_str!("../../../crates/cobaltite-grammars/words/MF-XOPEN.txt")),
    ("RM.txt", include_str!("../../../crates/cobaltite-grammars/words/RM.txt")),
    ("TANDEM.txt", include_str!("../../../crates/cobaltite-grammars/words/TANDEM.txt")),
    ("gnucobol/acu.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/acu.txt")),
    ("gnucobol/bs2000.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/bs2000.txt")),
    ("gnucobol/cobol2002.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/cobol2002.txt")),
    ("gnucobol/cobol2014.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/cobol2014.txt")),
    ("gnucobol/cobol85.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/cobol85.txt")),
    ("gnucobol/gcos.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/gcos.txt")),
    ("gnucobol/ibm.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/ibm.txt")),
    ("gnucobol/mf.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/mf.txt")),
    ("gnucobol/mvs.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/mvs.txt")),
    ("gnucobol/realia.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/realia.txt")),
    ("gnucobol/rm.txt", include_str!("../../../crates/cobaltite-grammars/words/gnucobol/rm.txt")),
    ("mf/10.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/10.0.txt")),
    ("mf/11.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/11.0.txt")),
    ("mf/2.1.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/2.1.txt")),
    ("mf/2.3.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/2.3.txt")),
    ("mf/3.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/3.0.txt")),
    ("mf/6.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/6.0.txt")),
    ("mf/8.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/8.0.txt")),
    ("mf/3.2.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/3.2.txt")),
    ("mf/9.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/9.0.txt")),
    ("mf/MPE5.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/MPE5.0.txt")),
    ("mf/NE3.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/NE3.0.txt")),
    ("mf/NE3.1.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/NE3.1.txt")),
    ("mf/NE4.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/NE4.0.txt")),
    ("mf/NE5.0.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/NE5.0.txt")),
    ("mf/NX6.0WP2.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/NX6.0WP2.txt")),
    ("mf/OC4.1.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/OC4.1.txt")),
    ("mf/SX4.0SP1.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/SX4.0SP1.txt")),
    ("mf/SX4.0SP2.txt", include_str!("../../../crates/cobaltite-grammars/words/mf/SX4.0SP2.txt")),
];

/// Every word in the lists, in upper case and sorted.
fn candidates() -> &'static BTreeSet<&'static str> {
    static ALL: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    let words = || LISTS.iter().flat_map(|(_, text)| text.lines()).filter_map(|l| l.split(' ').next());
    ALL.get_or_init(|| words().filter(|w| !w.is_empty()).collect())
}

/// The words which the syntax of the settings reserves, without those which it reserves only in
/// some contexts, and with those which the directives from outside the source add (ADDRSV, ADDSYN,
/// MAKESYN in `cobol.dir`, `-freserved` in rules). Empty if its reserved words are not known
/// (`Dialect::reserves` gives `None`), as for ISO 2023:
/// nothing is offered rather than a guess. Directives in the source ($SET, >>SET) are not taken
/// into account.
///
/// The dialect is found anew each time (`syntax_of` keeps it while `cobol.dir`, COBDIR and COBOPT
/// do not change), and the words are kept by the dialect, so that a change to these shows at once.
pub fn reserved(settings: &ParserSettings) -> Arc<Vec<String>> {
    /// So many dialects at most; then all are dropped, as `cobol.dir` may be edited often.
    const MOST: usize = 64;
    static KEPT: OnceLock<Mutex<HashMap<String, Arc<Vec<String>>>>> = OnceLock::new();
    // Settings which cannot be used are reported with the diagnostics.
    let Ok(dialect) = cobaltite_project::syntax_of(settings) else { return Arc::default() };
    // The dialect has no hash; what it prints has all of it, the words of the directives too.
    let key = format!("{dialect:?}");
    let kept = KEPT.get_or_init(Default::default);
    if let Some(found) = kept.lock().ok().and_then(|k| k.get(&key).cloned()) {
        return found;
    }
    let added = dialect.words.into_iter().flat_map(|w| w.keys()).map(String::as_str);
    let all: BTreeSet<&str> = candidates().iter().copied().chain(added).collect();
    let mut words = Vec::new();
    for word in all {
        match dialect.reserves(word) {
            Some(true) => words.push(word.to_string()),
            Some(false) => {}
            None => {
                words.clear();
                break;
            }
        }
    }
    let words = Arc::new(words);
    if let Ok(mut k) = kept.lock() {
        if k.len() >= MOST {
            k.clear();
        }
        k.insert(key, words.clone());
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list added to the parser is to be offered too.
    #[test]
    fn has_every_list_of_the_parser() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/cobaltite-grammars/words");
        let mut on_disk = Vec::new();
        for entry in walk(&folder) {
            let relative = entry.strip_prefix(&folder).unwrap().to_string_lossy().replace('\\', "/");
            if relative.ends_with(".txt") {
                on_disk.push(relative);
            }
        }
        on_disk.sort();
        let mut here: Vec<String> = LISTS.iter().map(|(name, _)| name.to_string()).collect();
        here.sort();
        assert_eq!(here, on_disk);
    }

    fn walk(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                out.extend(walk(&path));
            } else {
                out.push(path);
            }
        }
        out
    }
}
