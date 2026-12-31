//! `cobaltite coverage report`: the reports of the files of `cobaltite run --coverage`, in the formats
//! which CI tools and editors read: LCOV, the XML of JaCoCo, Cobertura, HTML with the source marked
//! line by line, and a summary in text. Lines are those of the statements and of the branches, by the
//! file of their position (a copybook for what it copied); a line is covered when a statement on it
//! was executed. A branch of a statement which was never executed is shown as not taken (`-` in
//! LCOV). Functions are the sections and paragraphs.

use crate::targets::{self, Made};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;

/// How the coverage of a file is shown.
#[derive(Default, Clone)]
struct Line {
    /// Each statement on the line, by its id, and the most times it was executed in any session.
    statements: BTreeMap<String, u64>,
    /// For each branch on the line: its statement and case, whether its statement was executed, and how often
    /// it was taken. The same branch of two sessions is one, with their counts added.
    branches: Vec<(String, String, bool, u64)>,
}

impl Line {
    /// The most times a statement on the line was executed.
    fn hits(&self) -> u64 {
        self.statements.values().copied().max().unwrap_or(0)
    }

    /// How many statements on the line were never executed, and how many were.
    fn missed(&self) -> u64 {
        self.statements.values().filter(|&&n| n == 0).count() as u64
    }

    fn covered(&self) -> u64 {
        self.statements.values().filter(|&&n| n > 0).count() as u64
    }
}

#[derive(Default, Clone)]
struct Function {
    /// `SHOP/MAIN/FIRST-PARA`
    name: String,
    line: u32,
    count: u64,
}

#[derive(Default)]
struct FileCov {
    lines: BTreeMap<u32, Line>,
    functions: Vec<Function>,
}

/// The files, with the lines of each, of these entries; only those of `session` if given.
fn aggregate(files: &[Value], session: Option<&str>) -> BTreeMap<String, FileCov> {
    let mut out: BTreeMap<String, FileCov> = BTreeMap::new();
    for all in files {
        for p in all["programs"].as_array().into_iter().flatten() {
            if let Some(s) = session {
                if p["session"].as_str() != Some(s) {
                    continue;
                }
            }
            // Statements, by id: how often each was executed.
            let mut statement_counts: std::collections::HashMap<&str, u64> = std::collections::HashMap::new();
            let mut statements: Vec<(&Value, u64)> = Vec::new();
            for s in p["statements"].as_array().into_iter().flatten() {
                let n = s["count"].as_u64().unwrap_or(0);
                if let Some(id) = s["id"].as_str() {
                    statement_counts.insert(id, n);
                }
                statements.push((s, n));
            }
            for (s, n) in &statements {
                let at = &s["position"];
                let Some(file) = at["file"].as_str() else { continue };
                let line = at["line"].as_u64().unwrap_or(0) as u32;
                let entry = out.entry(file.to_string()).or_default().lines.entry(line).or_default();
                let id = s["id"].as_str().unwrap_or_default().to_string();
                let slot = entry.statements.entry(id).or_insert(0);
                *slot = (*slot).max(*n);
            }
            // Branches, in the order of their statements.
            for b in p["branches"].as_array().into_iter().flatten() {
                let at = &b["position"];
                let Some(file) = at["file"].as_str() else { continue };
                let line = at["line"].as_u64().unwrap_or(0) as u32;
                let statement = b["statement"].as_str().unwrap_or_default();
                let case = b["case"].as_str().unwrap_or_default();
                let evaluated = statement_counts.get(statement).copied().unwrap_or(0) > 0;
                let count = b["count"].as_u64().unwrap_or(0);
                let entry = out.entry(file.to_string()).or_default().lines.entry(line).or_default();
                match entry.branches.iter_mut().find(|(s, c, _, _)| s == statement && c == case) {
                    Some(existing) => {
                        existing.2 |= evaluated;
                        existing.3 += count;
                    }
                    None => entry.branches.push((statement.to_string(), case.to_string(), evaluated, count)),
                }
            }
            for f in p["procedures"].as_array().into_iter().flatten() {
                let at = &f["position"];
                let Some(file) = at["file"].as_str() else { continue };
                let name = f["id"].as_str().unwrap_or_default();
                // Without the kind; the rest can have `:`, as the signature of a method does (docs/ai/graph-export/README.md).
                let name = name.split_once(':').map_or(name, |(_, rest)| rest).to_string();
                let functions = &mut out.entry(file.to_string()).or_default().functions;
                let count = f["count"].as_u64().unwrap_or(0);
                let line = at["line"].as_u64().unwrap_or(0) as u32;
                // Of two sessions, one function, with their counts added.
                match functions.iter_mut().find(|g| g.name == name) {
                    Some(g) => g.count += count,
                    None => functions.push(Function { name, line, count }),
                }
            }
        }
    }
    out
}

struct Totals {
    lines: u64,
    covered: u64,
    branches: u64,
    branches_taken: u64,
    functions: u64,
    functions_hit: u64,
}

fn totals(f: &FileCov) -> (u64, u64, u64, u64, u64, u64) {
    let lines = f.lines.len() as u64;
    let covered = f.lines.values().filter(|l| l.hits() > 0).count() as u64;
    let branches: u64 = f.lines.values().map(|l| l.branches.len() as u64).sum();
    let branches_taken: u64 = f.lines.values().flat_map(|l| &l.branches).filter(|(_, _, _, c)| *c > 0).count() as u64;
    let functions = f.functions.len() as u64;
    let functions_hit = f.functions.iter().filter(|f| f.count > 0).count() as u64;
    (lines, covered, branches, branches_taken, functions, functions_hit)
}

fn all_totals(all: &BTreeMap<String, FileCov>) -> Totals {
    let mut t = Totals { lines: 0, covered: 0, branches: 0, branches_taken: 0, functions: 0, functions_hit: 0 };
    for f in all.values() {
        let (l, c, b, bt, fn_, fh) = totals(f);
        t.lines += l;
        t.covered += c;
        t.branches += b;
        t.branches_taken += bt;
        t.functions += fn_;
        t.functions_hit += fh;
    }
    t
}

fn percent(part: u64, whole: u64) -> String {
    if whole == 0 {
        "100.0%".into()
    } else {
        format!("{:.1}%", part as f64 * 100.0 / whole as f64)
    }
}

fn xml(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The summary in text.
fn text_report(all: &BTreeMap<String, FileCov>, out: &mut String) {
    out.push_str(&format!("{:<40} {:>12} {:>14} {:>14}\n", "File", "Lines", "Branches", "Functions"));
    for (file, f) in all {
        let (l, c, b, bt, fn_, fh) = totals(f);
        out.push_str(&format!("{:<40} {:>5}/{:<5} {:>5}/{:<5} {:>5}/{:<5}\n", file, c, l, bt, b, fh, fn_));
    }
    let t = all_totals(all);
    out.push_str(&format!(
        "Total: lines {} ({}), branches {} ({}), functions {} ({})\n",
        percent(t.covered, t.lines),
        format!("{}/{}", t.covered, t.lines),
        percent(t.branches_taken, t.branches),
        format!("{}/{}", t.branches_taken, t.branches),
        percent(t.functions_hit, t.functions),
        format!("{}/{}", t.functions_hit, t.functions),
    ));
}

/// LCOV: for each file `SF`, its functions, branches and lines.
fn lcov_report(all: &BTreeMap<String, FileCov>, session: Option<&str>) -> String {
    let mut out = String::new();
    for (file, f) in all {
        out.push_str(&format!("TN:{}\nSF:{}\n", session.unwrap_or("-"), file));
        for func in &f.functions {
            out.push_str(&format!("FN:{},{}\n", func.line, func.name));
        }
        for func in &f.functions {
            out.push_str(&format!("FNDA:{},{}\n", func.count, func.name));
        }
        let (_, _, b, bt, fn_, fh) = totals(f);
        out.push_str(&format!("FNF:{fn_}\nFNH:{fh}\n"));
        for (line, l) in &f.lines {
            for (i, (_, _, evaluated, count)) in l.branches.iter().enumerate() {
                let taken = if *evaluated { count.to_string() } else { "-".into() };
                out.push_str(&format!("BRDA:{},{},0,{}\n", line, i, taken));
            }
        }
        out.push_str(&format!("BRF:{b}\nBRH:{bt}\n"));
        for (line, l) in &f.lines {
            out.push_str(&format!("DA:{},{}\n", line, l.hits()));
        }
        let (lines, covered, _, _, _, _) = totals(f);
        out.push_str(&format!("LF:{lines}\nLH:{covered}\nend_of_record\n"));
    }
    out
}

/// JaCoCo XML, as `report.dtd` of JaCoCo 0.8.
fn jacoco_report(all: &BTreeMap<String, FileCov>, sessions: &[String]) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<!DOCTYPE report PUBLIC \"-//JACOCO//DTD Report 1.1//EN\" \"report.dtd\">\n");
    out.push_str("<report name=\"cobaltite\">\n");
    for s in sessions {
        out.push_str(&format!("  <sessioninfo id=\"{}\" start=\"0\" dump=\"0\"/>\n", xml(s)));
    }
    // By package: the folder of each file.
    let mut packages: BTreeMap<String, Vec<(&String, &FileCov)>> = BTreeMap::new();
    for (file, f) in all {
        let dir = match file.rfind('/') {
            Some(i) => &file[..i],
            None => "",
        };
        packages.entry(dir.replace('/', ".")).or_default().push((&file, f));
    }
    for (pkg, files) in &packages {
        out.push_str(&format!("  <package name=\"{}\">\n", xml(pkg)));
        for (file, f) in files {
            let name = file.rsplit('/').next().unwrap_or(file);
            out.push_str(&format!("    <sourcefile name=\"{}\">\n", xml(name)));
            for (line, l) in &f.lines {
                let mb = l.branches.len() as u64 - l.branches.iter().filter(|(_, _, _, c)| *c > 0).count() as u64;
                let cb = l.branches.iter().filter(|(_, _, _, c)| *c > 0).count() as u64;
                out.push_str(&format!("      <line nr=\"{line}\" mi=\"{}\" ci=\"{}\" mb=\"{mb}\" cb=\"{cb}\"/>\n", l.missed(), l.covered()));
            }
            let (lines, covered, b, bt, _, _) = totals(f);
            out.push_str(&format!("      <counter type=\"INSTRUCTION\" missed=\"{}\" covered=\"{}\"/>\n", all_missed_ins(f), all_cov_ins(f)));
            out.push_str(&format!("      <counter type=\"LINE\" missed=\"{}\" covered=\"{}\"/>\n", lines - covered, covered));
            out.push_str(&format!("      <counter type=\"BRANCH\" missed=\"{}\" covered=\"{}\"/>\n", b - bt, bt));
            out.push_str("    </sourcefile>\n");
        }
        let mut t = Totals { lines: 0, covered: 0, branches: 0, branches_taken: 0, functions: 0, functions_hit: 0 };
        for (_, f) in files {
            let (l, c, b, bt, fn_, fh) = totals(f);
            t.lines += l;
            t.covered += c;
            t.branches += b;
            t.branches_taken += bt;
            t.functions += fn_;
            t.functions_hit += fh;
        }
        out.push_str(&format!("    <counter type=\"LINE\" missed=\"{}\" covered=\"{}\"/>\n", t.lines - t.covered, t.covered));
        out.push_str(&format!("    <counter type=\"BRANCH\" missed=\"{}\" covered=\"{}\"/>\n", t.branches - t.branches_taken, t.branches_taken));
        out.push_str("  </package>\n");
    }
    let all_missed: u64 = all.values().map(all_missed_ins).sum();
    let all_cov: u64 = all.values().map(all_cov_ins).sum();
    let t = all_totals(all);
    out.push_str(&format!("  <counter type=\"INSTRUCTION\" missed=\"{all_missed}\" covered=\"{all_cov}\"/>\n"));
    out.push_str(&format!("  <counter type=\"LINE\" missed=\"{}\" covered=\"{}\"/>\n", t.lines - t.covered, t.covered));
    out.push_str(&format!("  <counter type=\"BRANCH\" missed=\"{}\" covered=\"{}\"/>\n", t.branches - t.branches_taken, t.branches_taken));
    out.push_str("</report>\n");
    out
}

fn all_missed_ins(f: &FileCov) -> u64 {
    f.lines.values().map(|l| l.missed()).sum()
}

fn all_cov_ins(f: &FileCov) -> u64 {
    f.lines.values().map(|l| l.covered()).sum()
}

fn rate(part: u64, whole: u64) -> String {
    if whole == 0 {
        "1".into()
    } else {
        format!("{:.4}", part as f64 / whole as f64)
    }
}

/// Cobertura XML, as `coverage-04.dtd`.
fn cobertura_report(all: &BTreeMap<String, FileCov>, timestamp: u64) -> String {
    let t = all_totals(all);
    let mut out = String::from("<?xml version=\"1.0\" ?>\n<!DOCTYPE coverage SYSTEM \"http://cobertura.sourceforge.net/xml/coverage-04.dtd\">\n");
    out.push_str(&format!(
        "<coverage line-rate=\"{}\" branch-rate=\"{}\" lines-covered=\"{}\" lines-valid=\"{}\" branches-covered=\"{}\" branches-valid=\"{}\" complexity=\"0\" version=\"cobaltite\" timestamp=\"{timestamp}\">\n",
        rate(t.covered, t.lines),
        rate(t.branches_taken, t.branches),
        t.covered,
        t.lines,
        t.branches_taken,
        t.branches
    ));
    out.push_str("  <sources>\n    <source>.</source>\n  </sources>\n  <packages>\n");
    let mut packages: BTreeMap<String, Vec<(&String, &FileCov)>> = BTreeMap::new();
    for (file, f) in all {
        let dir = match file.rfind('/') {
            Some(i) => &file[..i],
            None => "",
        };
        packages.entry(dir.to_string()).or_default().push((file, f));
    }
    for (pkg, files) in &packages {
        let mut pt = Totals { lines: 0, covered: 0, branches: 0, branches_taken: 0, functions: 0, functions_hit: 0 };
        for (_, f) in files {
            let (l, c, b, bt, fn_, fh) = totals(f);
            pt.lines += l;
            pt.covered += c;
            pt.branches += b;
            pt.branches_taken += bt;
            pt.functions += fn_;
            pt.functions_hit += fh;
        }
        out.push_str(&format!(
            "    <package name=\"{}\" line-rate=\"{}\" branch-rate=\"{}\" complexity=\"0\">\n      <classes>\n",
            xml(pkg),
            rate(pt.covered, pt.lines),
            rate(pt.branches_taken, pt.branches)
        ));
        for (file, f) in files {
            let (l, c, b, bt, _, _) = totals(f);
            let name = file.rsplit('/').next().unwrap_or(file);
            out.push_str(&format!(
                "        <class name=\"{}\" filename=\"{}\" line-rate=\"{}\" branch-rate=\"{}\" complexity=\"0\">\n          <methods/>\n          <lines>\n",
                xml(name),
                xml(file),
                rate(c, l),
                rate(bt, b)
            ));
            for (line, ln) in &f.lines {
                let total = ln.branches.len() as u64;
                let taken = ln.branches.iter().filter(|(_, _, _, c)| *c > 0).count() as u64;
                let (branch_attr, coverage) = if total > 0 {
                    (format!(" branch=\"true\" condition-coverage=\"{}% ({}/{})\"", taken * 100 / total, taken, total), String::new())
                } else {
                    (String::new(), String::new())
                };
                out.push_str(&format!("            <line number=\"{line}\" hits=\"{}\"{branch_attr}{coverage}/>\n", ln.hits()));
            }
            out.push_str("          </lines>\n        </class>\n");
        }
        out.push_str("      </classes>\n    </package>\n");
    }
    out.push_str("  </packages>\n</coverage>\n");
    out
}

/// HTML: `index.html` with the summary, and one page for each file with its source marked line by line:
/// `hit` (green) for a line which was executed, `miss` (red) for one which was not, and branches
/// shown at the end of the line.
fn html_report(all: &BTreeMap<String, FileCov>, folder: &Path) -> std::io::Result<()> {
    const STYLE: &str = "body{font-family:monospace}table{border-collapse:collapse}td,th{padding:2px 6px;text-align:right}.hit{background:#c8f7c5}.miss{background:#f7c5c5}.na{background:#eee;color:#888}pre{margin:0;white-space:pre-wrap}.branch{color:#a60;margin-left:1em}";
    let mut index = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Coverage</title><style>{STYLE}</style></head><body><h1>Coverage</h1><table><tr><th>File</th><th>Lines</th><th>Branches</th><th>Functions</th></tr>\n"
    );
    let mut pages = Vec::new();
    for (i, (file, f)) in all.iter().enumerate() {
        let (l, c, b, bt, fn_, fh) = totals(f);
        let page = format!("f{i}.html");
        index.push_str(&format!(
            "<tr><td><a href=\"{page}\">{}</a></td><td>{} ({})</td><td>{} ({})</td><td>{} ({})</td></tr>\n",
            xml(file),
            format!("{c}/{l}"),
            percent(c, l),
            format!("{bt}/{b}"),
            percent(bt, b),
            format!("{fh}/{fn_}"),
            percent(fh, fn_)
        ));
        let source = std::fs::read_to_string(file).unwrap_or_default();
        let mut page_html = format!("<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>{}</title><style>{STYLE}</style></head><body><p><a href=\"index.html\">Index</a> {}</p><table>\n", xml(file), xml(file));
        let count = source.lines().count().max(f.lines.keys().map(|&k| k as usize).max().unwrap_or(0));
        for n in 1..=count {
            let n32 = n as u32;
            let line = f.lines.get(&n32);
            let class = match line {
                Some(l) if l.hits() > 0 => "hit",
                Some(_) => "miss",
                None => "na",
            };
            let text = source.lines().nth(n - 1).unwrap_or("");
            let mut right = String::new();
            if let Some(l) = line {
                if !l.branches.is_empty() {
                    let no = l.branches.len();
                    let yes = l.branches.iter().filter(|(_, _, _, c)| *c > 0).count();
                    let cases: Vec<String> = l.branches.iter().map(|(_, _, e, c)| if *e { c.to_string() } else { "-".into() }).collect();
                    right = format!("<span class=\"branch\">branches {yes}/{no} [{}]</span>", cases.join(" "));
                }
            }
            page_html.push_str(&format!("<tr><td>{n}</td><td class=\"{class}\" data-hits=\"{}\"><pre>{}</pre></td><td>{right}</td></tr>\n", line.map_or(0, |l| l.hits()), xml(text)));
        }
        page_html.push_str("</table></body></html>\n");
        pages.push((folder.join(&page), page_html));
    }
    let t = all_totals(all);
    index.push_str(&format!(
        "</table><p>Lines {} ({}/{}), branches {} ({}/{}), functions {} ({}/{})</p></body></html>\n",
        percent(t.covered, t.lines),
        t.covered,
        t.lines,
        percent(t.branches_taken, t.branches),
        t.branches_taken,
        t.branches,
        percent(t.functions_hit, t.functions),
        t.functions_hit,
        t.functions
    ));
    pages.push((folder.join("index.html"), index));
    let known: Vec<_> = pages.iter().map(|(path, _)| (path.clone(), Made::Shape("<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>".into(), "<style>body{font-family:monospace}table{"))).collect();
    targets::checked(&known, &[]).map_err(std::io::Error::other)?;
    std::fs::create_dir_all(folder)?;
    pages.iter().try_for_each(|(path, text)| targets::write(path, text.as_bytes()))
}

/// `cobaltite coverage merge|report ...`
pub fn cmd_coverage(args: &[String]) -> ExitCode {
    let Some((sub, rest)) = args.split_first() else {
        eprintln!("usage: cobaltite coverage merge -o <out> <files> | report [--format text|lcov|jacoco|cobertura|html] [-o <path>] [--session <name>] <files> | dump [--reset] [--address host:port] [-o <file>] | jacoco <report.xml> <classes> [--record <file>] [-o <file>] [options] <sources>");
        return ExitCode::from(2);
    };
    match sub.as_str() {
        "merge" => crate::coverage::cmd_merge(rest),
        "dump" => crate::coverage::cmd_dump(rest),
        "report" => report(&rest.iter().map(String::as_str).collect::<Vec<_>>()),
        "jacoco" => crate::coverage_java::cmd_jacoco(rest),
        other => {
            eprintln!("cobaltite coverage: unknown subcommand {other} (merge, report, dump or jacoco)");
            ExitCode::from(2)
        }
    }
}

fn report(args: &[&str]) -> ExitCode {
    let mut format = "text".to_string();
    let mut output: Option<PathBuf> = None;
    let mut session: Option<String> = None;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i] {
            "--format" | "-f" if i + 1 < args.len() => {
                format = args[i + 1].to_string();
                i += 2;
            }
            "--output" | "-o" if i + 1 < args.len() => {
                output = Some(PathBuf::from(args[i + 1]));
                i += 2;
            }
            "--session" if i + 1 < args.len() => {
                session = Some(args[i + 1].to_string());
                i += 2;
            }
            a if a.starts_with('-') => {
                eprintln!("cobaltite coverage report: unknown option {a}");
                return ExitCode::from(2);
            }
            a => {
                files.push(PathBuf::from(a));
                i += 1;
            }
        }
    }
    if files.is_empty() {
        files.push(PathBuf::from(crate::coverage::COVERAGE_FILE));
    }
    if let Some(Err(e)) = output.as_ref().filter(|_| format != "html").map(|to| targets::checked(&[(to.clone(), Made::Named)], &files)) {
        eprintln!("cobaltite coverage report: {e}");
        return ExitCode::from(2);
    }
    let merged = match crate::coverage::merge(&files) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("cobaltite coverage report: {e}");
            return ExitCode::from(3);
        }
    };
    let all = aggregate(std::slice::from_ref(&merged), session.as_deref());
    let mut sessions: Vec<String> = merged["programs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| p["session"].as_str().map(String::from))
        .collect();
    sessions.sort();
    sessions.dedup();
    if sessions.is_empty() {
        sessions.push(String::from("cobaltite"));
    }
    let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let result: std::io::Result<()> = match format.as_str() {
        "text" => {
            let mut text = String::new();
            text_report(&all, &mut text);
            match &output {
                Some(path) => std::fs::write(path, text),
                None => {
                    print!("{text}");
                    Ok(())
                }
            }
        }
        "lcov" => {
            let text = lcov_report(&all, session.as_deref());
            match &output {
                Some(path) => std::fs::write(path, text),
                None => {
                    print!("{text}");
                    Ok(())
                }
            }
        }
        "jacoco" => {
            let text = jacoco_report(&all, &sessions);
            match &output {
                Some(path) => std::fs::write(path, text),
                None => {
                    print!("{text}");
                    Ok(())
                }
            }
        }
        "cobertura" => {
            let text = cobertura_report(&all, timestamp);
            match &output {
                Some(path) => std::fs::write(path, text),
                None => {
                    print!("{text}");
                    Ok(())
                }
            }
        }
        "html" => html_report(&all, output.as_deref().unwrap_or(Path::new("coverage-html"))),
        other => {
            eprintln!("cobaltite coverage report: unknown format {other} (text, lcov, jacoco, cobertura or html)");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cobaltite coverage report: {e}");
            ExitCode::from(3)
        }
    }
}
