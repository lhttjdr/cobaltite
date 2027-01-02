//! Control flow and data flow of one program through `cobaltite analyze` (DESIGN.md 7.9).

use super::{Leads, none};
use crate::{Hidden, Reader, Result, bad};
use pm_api::{Code, Refusal};
use serde_json::{Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const NODES: usize = 5000;
const EDGES: usize = 20000;
const MOST_BYTES: usize = 4 << 20;
const NOTICE: &str = "图太大，只显示前 5000 个顶点和 20000 个边。";

/// What the code screen asks the graph of.
#[derive(Clone, Debug)]
pub struct GraphAsked {
    pub path: String,
    pub tree: String,
    pub program: String,
}

/// The `cobaltite` program and where its graphs are made.
#[derive(Clone, Debug)]
pub struct GraphTool {
    pub program: PathBuf,
    /// `<database folder>/graphs/`
    pub graphs: PathBuf,
    pub timeout_secs: u64,
}

fn failed(words: impl Into<String>) -> Refusal {
    Refusal::new(Code::Internal, words)
}

fn bad_graph() -> Refusal {
    failed("cobaltite analyze 没有给出图。")
}

/// 1 to 200 characters, no control character, not beginning with `-`; everything else is allowed.
pub fn program_is_valid(program: &str) -> bool {
    let count = program.chars().count();
    (1..=200).contains(&count)
        && !program.starts_with('-')
        && program
            .chars()
            .all(|c| !(c < '\u{20}' || c == '\u{7f}'))
}

/// Nearest folder from the file's folder up to the place root with `cobaltite.toml`, else the file's folder.
pub fn project_root(root: &Path, path: &str) -> PathBuf {
    let file = root.join(path);
    let folder = file.parent().unwrap_or(root);
    let mut at = Some(folder);
    while let Some(dir) = at {
        if dir.join("cobaltite.toml").is_file() {
            return dir.to_path_buf();
        }
        if dir == root {
            break;
        }
        at = dir.parent();
    }
    folder.to_path_buf()
}

impl Leads {
    /// Checks the request and runs the analyze of one program.
    pub fn graph(&self, reader: &Reader, asked: &GraphAsked, tool: &GraphTool) -> Result<Value> {
        let place = self
            .place_root(&asked.tree)?
            .ok_or_else(|| none(format!("没有这个位置：{}。", asked.tree)))?;
        let path = asked.path.trim_start_matches("./");
        if !super::code::is_openable(path) {
            return Err(none("没有这个文件。"));
        }
        if !self.working_tree(&place.root)?.has(path) {
            return Err(none("没有这个文件。"));
        }
        if !program_is_valid(&asked.program) {
            return Err(bad("program 只能是 PROGRAM-ID。"));
        }
        let project = project_root(&place.root, path);
        let hidden = reader.hidden()?;
        let graph = run(tool, &place.root, &project, &asked.program, &hidden)?;
        Ok(json!({
            "path": asked.path,
            "place": asked.tree,
            "program": asked.program,
            "project": project.display().to_string(),
            "nodes": graph.0,
            "edges": graph.1,
            "counts": graph.2,
            "more": graph.3,
            "notice": graph.4,
        }))
    }
}

type GraphAnswer = (Vec<Value>, Vec<Value>, Value, bool, Option<&'static str>);

fn run(
    tool: &GraphTool,
    cwd: &Path,
    project: &Path,
    program: &str,
    hidden: &Hidden,
) -> Result<GraphAnswer> {
    std::fs::create_dir_all(&tool.graphs)
        .map_err(|e| failed(format!("没有建好图的临时目录：{e}")))?;
    let out = tempfile::Builder::new()
        .prefix("graph-")
        .tempdir_in(&tool.graphs)
        .map_err(|e| failed(format!("没有建好图的临时目录：{e}")))?;
    let project_text = project.display().to_string();
    let out_text = out.path().display().to_string();
    let mut child = Command::new(&tool.program)
        .args([
            "analyze",
            "--project",
            &project_text,
            "--program",
            program,
            "--compress",
            "none",
            "--jobs",
            "1",
            "-o",
            &out_text,
        ])
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| {
            failed(format!(
                "没有运行 cobaltite：找不到 {}（启动 pm-server 时用 --cobaltite 指定路径）。",
                tool.program.display()
            ))
        })?;
    let mut stderr_pipe = child.stderr.take();
    let stderr_reader = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(mut pipe) = stderr_pipe.take() {
            let _ = pipe.read_to_string(&mut text);
        }
        text
    });
    let deadline = Instant::now() + Duration::from_secs(tool.timeout_secs);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(failed(format!(
                        "cobaltite analyze 超时（{} 秒）。",
                        tool.timeout_secs
                    )));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(bad_graph());
            }
        }
    };
    let stderr = stderr_reader.join().unwrap_or_default();
    if !status.success() {
        let first = stderr.lines().next().unwrap_or("").trim();
        if first.is_empty() {
            let code = status.code().map_or("信号".to_owned(), |c| c.to_string());
            return Err(bad(format!("cobaltite analyze 失败（退出码 {code}）。")));
        }
        let masked = hidden.mask(first.to_owned());
        let first: String = masked.chars().take(300).collect();
        return Err(bad(format!("cobaltite analyze 失败：{first}")));
    }
    let file = out.path().join("graph.ndjson");
    let lines = std::fs::read_to_string(&file).map_err(|_| bad_graph())?;
    let (mut nodes, mut edges) = (Vec::new(), Vec::new());
    let (mut full_nodes, mut full_edges) = (0usize, 0usize);
    let mut size = 0usize;
    let mut omitted = false;
    for line in lines.lines() {
        let mut value: Value = serde_json::from_str(line).map_err(|_| bad_graph())?;
        let kind = value.get("type").and_then(Value::as_str).map(str::to_owned);
        if !matches!(kind.as_deref(), Some("node" | "relationship")) {
            return Err(bad_graph());
        }
        hidden.mask_all(&mut value);
        let bytes = serde_json::to_string(&value).map_or(0, |s| s.len());
        if kind.as_deref() == Some("node") {
            full_nodes += 1;
            if nodes.len() < NODES && size + bytes <= MOST_BYTES {
                size += bytes;
                nodes.push(value);
            } else {
                omitted = true;
            }
        } else {
            full_edges += 1;
            if edges.len() < EDGES && size + bytes <= MOST_BYTES {
                size += bytes;
                edges.push(value);
            } else {
                omitted = true;
            }
        }
    }
    let counts = json!({ "nodes": full_nodes, "edges": full_edges });
    let notice = omitted.then_some(NOTICE);
    Ok((nodes, edges, counts, omitted, notice))
}
