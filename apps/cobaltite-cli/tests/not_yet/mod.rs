//! `no` in the cases of a table (`refused` in those of `arithmetic_cases.txt` and `strings_cases.txt`): that way refuses, as not yet
//! done, what the row has. The case has the words of its refusal in a line of its own, `--- not yet <words>`, or
//! `--- not yet (java) <words>` where the ways refuse it with different ones. Refused is a program with these words in the message,
//! the status 1 and nothing shown: a crash, or a refusal for another reason, fails the test. `stops` is a program whose run stops that way,
//! with the status 3 and these words, and what it shows before that is the beginning of `--- out`. `--- not yet (java 255) <words>` is one
//! which ends as a run-time error of Micro Focus does (32 on Windows; design/exit-status.md).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Output;

const LINE: &str = "--- not yet ";

/// The cases of `tests/<file>` without these lines.
pub fn cases_of(file: &str) -> String {
    text(file).split_inclusive('\n').filter(|l| !l.starts_with(LINE)).collect()
}

fn text(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(file)).unwrap().replace("\r\n", "\n")
}

struct Words {
    id: String,
    way: Option<String>,
    words: String,
    /// With which status its run stops.
    status: i32,
}

pub struct NotYet {
    words: Vec<Words>,
    /// What is behind `--- out` in each case which has such words.
    out: BTreeMap<String, String>,
}

impl NotYet {
    /// Those of the cases of `tests/<file>` for each file. A line for a way which refuses nothing is one that was left.
    pub fn of(files: &[&str]) -> NotYet {
        let (mut all, mut out) = (Vec::new(), BTreeMap::new());
        for text in files.iter().map(|f| text(f)) {
            for case in text.split("=== ").skip(1) {
                let mut lines = case.lines();
                let id = lines.next().unwrap().split(' ').next().unwrap();
                // The options of a case can stand before its marks.
                let facts: Vec<&str> = lines.find(|l| l.starts_with("--- ") && l.contains(" java ")).unwrap().split(' ').collect();
                let refuses = |way: &str| facts.windows(2).any(|f| f[0] == way && ["no", "refused", "stops"].contains(&f[1]));
                for line in lines.filter_map(|l| l.strip_prefix(LINE)) {
                    let (way, words) = match line.strip_prefix('(').and_then(|l| l.split_once(") ")) {
                        Some((way, words)) => (Some(way.to_string()), words),
                        None => (None, line),
                    };
                    let (way, status) = match way.as_deref().and_then(|w| w.strip_suffix(" 255")) {
                        Some(way) => (Some(way.to_string()), if cfg!(windows) { 32 } else { 255 }),
                        None => (way, 3),
                    };
                    let is_used = way.as_ref().map_or_else(|| ["run", "compiled", "java"].iter().any(|w| refuses(w)), |w| refuses(w));
                    assert!(is_used, "{id}: no way refuses it with \"{words}\"");
                    assert!(words.split_whitespace().count() > 1, "{id}: words which only this refusal has");
                    out.entry(id.to_string()).or_insert_with(|| out_of(case));
                    all.push(Words { id: id.to_string(), way, words: words.to_string(), status });
                }
            }
        }
        NotYet { words: all, out }
    }

    /// Why this is not the refusal which the case has for the way, `None` if it is.
    pub fn differs(&self, id: &str, way: &str, o: &Output) -> Option<String> {
        self.ends_otherwise(id, way, o, o.status.code() == Some(1) && o.stdout.is_empty())
    }

    /// The same for a program which is translated or compiled, and whose run stops, not yet: what it shows before that has to be right.
    #[allow(dead_code, reason = "Not every table has such cases.")]
    pub fn stops_otherwise(&self, id: &str, way: &str, o: &Output) -> Option<String> {
        let status = self.words_of(id, way).map_or(3, |w| w.status);
        self.ends_otherwise(id, way, o, o.status.code() == Some(status)).or_else(|| {
            let shown = String::from_utf8_lossy(&o.stdout);
            (!is_beginning(&shown, &self.out[id])).then(|| format!("{way} stops as in the case, and shows something else before that:\n{shown}"))
        })
    }

    /// The words of the case for this way.
    fn words_of(&self, id: &str, way: &str) -> Option<&Words> {
        let of_case = || self.words.iter().filter(|w| w.id == id);
        of_case().find(|w| w.way.as_deref() == Some(way)).or_else(|| of_case().find(|w| w.way.is_none()))
    }

    fn ends_otherwise(&self, id: &str, way: &str, o: &Output, is_its_end: bool) -> Option<String> {
        let words = self.words_of(id, way);
        let told = String::from_utf8_lossy(&o.stderr);
        let why = match words {
            None => "the case has no line `--- not yet` for it".to_string(),
            Some(w) if !told.contains(w.words.as_str()) => format!("it is not refused with \"{}\"", w.words),
            Some(_) if !is_its_end => "it does not end so".to_string(),
            Some(_) => return None,
        };
        let shown = format!("{}{told}", String::from_utf8_lossy(&o.stdout));
        Some(format!("{way} is not yet done in the case, and {why}: {:?}\n{}", o.status.code(), shown.lines().take(30).collect::<Vec<_>>().join("\n")))
    }
}

/// The lines behind `--- out` of a case.
fn out_of(case: &str) -> String {
    let lines = case.lines().skip_while(|l| *l != "--- out").skip(1).take_while(|l| !l.starts_with("--- "));
    lines.collect::<Vec<_>>().join("\n")
}

/// Whether these are the first lines of the output of a case, all of them or none included.
fn is_beginning(shown: &str, out: &str) -> bool {
    let shown = shown.replace("\r\n", "\n");
    let shown = shown.trim_end_matches('\n');
    shown.is_empty() || out.strip_prefix(shown).is_some_and(|rest| rest.is_empty() || rest.starts_with('\n'))
}

#[test]
fn what_is_shown_before_a_stop_is_the_beginning_of_the_output() {
    let out = out_of("x-1 y (P)\n--- status 0 java stops\ndisplay 1\n--- out\n1\nP\n2\nX\n--- told\nz\n");
    assert_eq!(out, "1\nP\n2\nX");
    for shown in ["", "1\n", "1\r\nP\r\n2\r\n", "1\nP\n2\nX\n"] {
        assert!(is_beginning(shown, &out), "{shown}");
    }
    for shown in ["9\n", "1\nQ\n", "P\n", "1\nP\n2\nX\nY\n", "\n1\n"] {
        assert!(!is_beginning(shown, &out), "{shown}");
    }
    assert!(!is_beginning("1\n", "12"), "a part of a line");
}
