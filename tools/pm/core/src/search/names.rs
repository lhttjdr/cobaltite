//! Names of tasks, deliveries, rows and files in a text (DESIGN.md, 15.4). Nobody writes a special form for them.

/// The paths below which a text of the repository is shown, and those which the ledger writes from its own folder.
const SHOWN: [&str; 5] = [
    "docs/",
    "design/",
    ".claude/rules/",
    ".claude/skills/",
    ".claude/ledger/",
];
const OF_LEDGER: [&str; 2] = ["studies/", "it/"];

/// Of the root of the repository these are shown.
pub fn is_readme(path: &str) -> bool {
    matches!(path, "README.md" | "README.zh.md")
}

/// What the letters of an id may be followed by: at least so many digits.
const IDS: [(u8, usize); 8] = [
    (b'T', 4),
    (b'B', 3),
    (b'K', 4),
    (b'D', 4),
    (b'F', 4),
    (b'Q', 4),
    (b'R', 4),
    (b'P', 4),
];

/// The lines outside of fenced code, from 1 on, each with whether it is one of them.
pub fn lines(text: &str) -> impl Iterator<Item = (usize, &str, bool)> {
    let mut fence: Option<(char, usize)> = None;
    text.lines().enumerate().map(move |(n, line)| {
        let begin = line.trim_start();
        let sign = begin.chars().next().filter(|c| matches!(c, '`' | '~'));
        let count = sign.map_or(0, |s| begin.chars().take_while(|c| *c == s).count());
        let outside = match (fence, sign) {
            (None, Some(s)) if count >= 3 && !begin[count..].contains('`') => {
                fence = Some((s, count));
                false
            }
            (Some((s, least)), Some(t))
                if s == t && count >= least && begin[count..].trim().is_empty() =>
            {
                fence = None;
                false
            }
            (open, _) => open.is_none(),
        };
        (n + 1, line, outside)
    })
}

/// All names in a text with their lines. `at`: the path of the text, for its links to files beside it.
pub fn in_text(text: &str, at: Option<&str>) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    for (number, line, _) in lines(text).filter(|(.., outside)| *outside) {
        let mut one = |name: String| found.push((name, number));
        in_line(line, &mut one);
        if let Some(at) = at {
            links(line, at, &mut one);
        }
    }
    found.sort();
    found.dedup();
    found
}

fn in_line(line: &str, found: &mut impl FnMut(String)) {
    let of_run = |b: u8| b.is_ascii_alphanumeric() || b"._/-".contains(&b);
    for run in line.split(|c: char| !u8::try_from(c).is_ok_and(of_run)) {
        // A sign at the end closes the sentence. At the beginning only a point belongs to a path.
        let run = run
            .trim_end_matches(['.', '-', '/'])
            .trim_start_matches(['-', '/']);
        if run.contains('/') {
            let run = run.trim_start_matches("../").trim_start_matches("./");
            if SHOWN.iter().any(|s| run.starts_with(s)) {
                found(run.to_owned());
            } else if OF_LEDGER.iter().any(|s| run.starts_with(s)) {
                found(format!(".claude/ledger/{run}"));
            }
        }
        ids(run.as_bytes(), found);
    }
}

/// `T1213`, `T1213.2`, `B308`, `FILES-1278`, `2027-01-01`, each as a whole word of a run.
fn ids(run: &[u8], found: &mut impl FnMut(String)) {
    let digits = |from: usize| {
        run[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let inside = |at: usize| {
        run.get(at)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
    };
    let mut at = 0;
    while at < run.len() {
        if at > 0 && inside(at - 1) {
            at += 1;
            continue;
        }
        let end = id(run, at, &digits)
            .or_else(|| row(run, at, &digits))
            .or_else(|| day(run, at, &digits))
            .filter(|end| !inside(*end));
        if let Some(end) = end {
            // `T1213.2` is the older way to write `T1213-2`.
            found(String::from_utf8_lossy(&run[at..end]).replace('.', "-"));
        }
        at = end.unwrap_or(at + 1);
    }
}

fn id(run: &[u8], at: usize, digits: &impl Fn(usize) -> usize) -> Option<usize> {
    let (_, least) = IDS.iter().find(|(letter, _)| *letter == run[at])?;
    let count = digits(at + 1);
    if count < *least || count > 6 {
        return None;
    }
    let end = at + 1 + count;
    let step = if matches!(run.get(end), Some(b'.' | b'-')) {
        digits(end + 1)
    } else {
        0
    };
    // `T1213-2`, not the name of a file behind it.
    let has_step = matches!(run[at], b'T' | b'B')
        && (1..=2).contains(&step)
        && !run
            .get(end + 1 + step)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'-');
    Some(if has_step { end + 1 + step } else { end })
}

/// The id of a row in a table of cases: `FILES-1278`.
fn row(run: &[u8], at: usize, digits: &impl Fn(usize) -> usize) -> Option<usize> {
    let letters = run[at..]
        .iter()
        .take_while(|b| b.is_ascii_uppercase())
        .count();
    let dash = at + letters;
    if !(2..=12).contains(&letters) || run.get(dash) != Some(&b'-') {
        return None;
    }
    let count = digits(dash + 1);
    (3..=5).contains(&count).then_some(dash + 1 + count)
}

fn day(run: &[u8], at: usize, digits: &impl Fn(usize) -> usize) -> Option<usize> {
    let is = digits(at) == 4
        && run.get(at + 4) == Some(&b'-')
        && digits(at + 5) == 2
        && run.get(at + 7) == Some(&b'-')
        && digits(at + 8) == 2;
    is.then_some(at + 10)
}

/// The targets of `[words](../files.md#place)`, from the root of the repository on.
fn links(line: &str, at: &str, found: &mut impl FnMut(String)) {
    for (from, _) in line.match_indices("](") {
        let rest = &line[from + 2..];
        let end = rest.find([')', ' ', '#']).unwrap_or(rest.len());
        let target = &rest[..end];
        if target.is_empty() || target.contains(':') || target.starts_with('/') {
            continue;
        }
        let mut path: Vec<&str> = at.split('/').collect();
        path.pop();
        let mut leads_out = false;
        for step in target.split('/') {
            match step {
                "" | "." => {}
                ".." => leads_out |= path.pop().is_none(),
                step => path.push(step),
            }
        }
        let path = path.join("/");
        if !leads_out && (SHOWN.iter().any(|s| path.starts_with(s)) || is_readme(&path)) {
            found(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(text: &str) -> Vec<String> {
        in_text(text, None).into_iter().map(|(n, _)| n).collect()
    }

    #[test]
    fn each_kind_of_name() {
        for (text, names) in [
            ("T1213", vec!["T1213"]),
            ("见T1213的设计", vec!["T1213"]),
            (
                "（T1213.2）和B308。T1214-3",
                vec!["B308", "T1213-2", "T1214-3"],
            ),
            (
                "K0012 D0400 F0088 Q0031 R0412 P0003",
                vec!["D0400", "F0088", "K0012", "P0003", "Q0031", "R0412"],
            ),
            (
                "T1213/T1214, T1215–T1216.",
                vec!["T1213", "T1214", "T1215", "T1216"],
            ),
            ("tasks/T0007-java-parity.md", vec!["T0007"]),
            ("row FILES-1278: x", vec!["FILES-1278"]),
            ("sprint 2027-01-01.", vec!["2027-01-01"]),
            (
                "see `docs/using/input/README.md#sql`.",
                vec!["docs/using/input/README.md"],
            ),
            ("../design/cases/files.tsv", vec!["design/cases/files.tsv"]),
            (
                "studies/T1213.md",
                vec![".claude/ledger/studies/T1213.md", "T1213"],
            ),
            (".claude/rules/docs.md", vec![".claude/rules/docs.md"]),
            // None of them is one.
            (
                "XT1213 T12131234 T121 T1213x T1213_a UTF-8 COMP-5 B30 AT1213-1 12027-01-01 crates/a.rs",
                vec![],
            ),
        ] {
            assert_eq!(of(text), names, "{text}");
        }
    }

    #[test]
    fn fenced_code_names_nothing() {
        let text =
            "T0001\n```sh\nT0002\n```\nT0003 `T0004`\n~~~~\nT0005\n~~~\n```\nT0006\n~~~~\nT0007";
        assert_eq!(
            in_text(text, None),
            [("T0001", 1), ("T0003", 5), ("T0004", 5), ("T0007", 12)]
                .map(|(n, l)| (n.to_owned(), l))
        );
    }

    #[test]
    fn links_lead_from_the_place_of_the_text() {
        let links = |text: &str, at: &str| {
            in_text(text, Some(at))
                .into_iter()
                .map(|(n, _)| n)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            links(
                "[a](../input/README.md#x) [b](guide.md) [c](https://e.com/docs/a.md) [d](../../../../x.md) [e](#f)",
                "docs/using/run/README.md"
            ),
            ["docs/using/input/README.md", "docs/using/run/guide.md"]
        );
        assert_eq!(
            links("[B298](B298.md)", ".claude/ledger/it/B299.md"),
            [".claude/ledger/it/B298.md", "B298"]
        );
    }
}
