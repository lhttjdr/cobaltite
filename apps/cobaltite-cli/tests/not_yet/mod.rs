//! `no` in the cases of a table (`refused` in those of `arithmetic_cases.txt` and `strings_cases.txt`): that way refuses, as not yet
//! done, what the row has. The case has the words of its refusal in a line of its own, `--- not yet <words>`, or
//! `--- not yet (java) <words>` where the ways refuse it with different ones. Refused is a program with these words in the message,
//! the status 1 and nothing shown: a crash, or a refusal for another reason, fails the test. `java stops` in `directive_cases.txt` is a
//! program whose run stops there, with the status 3 and these words.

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
}

pub struct NotYet(Vec<Words>);

impl NotYet {
    /// Those of the cases of `tests/<file>` for each file. A line for a way which refuses nothing is one that was left.
    pub fn of(files: &[&str]) -> NotYet {
        let mut all = Vec::new();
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
                    let is_used = way.as_ref().map_or_else(|| ["run", "compiled", "java"].iter().any(|w| refuses(w)), |w| refuses(w));
                    assert!(is_used, "{id}: no way refuses it with \"{words}\"");
                    assert!(words.split_whitespace().count() > 1, "{id}: words which only this refusal has");
                    all.push(Words { id: id.to_string(), way, words: words.to_string() });
                }
            }
        }
        NotYet(all)
    }

    /// Why this is not the refusal which the case has for the way, `None` if it is.
    pub fn differs(&self, id: &str, way: &str, o: &Output) -> Option<String> {
        self.ends_otherwise(id, way, o, o.status.code() == Some(1) && o.stdout.is_empty())
    }

    /// The same for a program which is translated, and whose run stops, not yet.
    #[allow(dead_code, reason = "Not every table has such cases.")]
    pub fn stops_otherwise(&self, id: &str, way: &str, o: &Output) -> Option<String> {
        self.ends_otherwise(id, way, o, o.status.code() == Some(3))
    }

    fn ends_otherwise(&self, id: &str, way: &str, o: &Output, is_its_end: bool) -> Option<String> {
        let of_case = || self.0.iter().filter(|w| w.id == id);
        let words = of_case().find(|w| w.way.as_deref() == Some(way)).or_else(|| of_case().find(|w| w.way.is_none()));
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
