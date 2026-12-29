//! CICS: PUT and GET CONTAINER (`Container`, WRITES and READS), RETURN TRANSID and START
//! (`Transaction`, STARTS), and names that are data items (`cics-dynamic`).

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{Case, StepKind};
use cobaltite_semantics::{text_of, Program};
use serde_json::json;

use super::{Graph, Places};

/// The command and its options of an EXEC CICS statement, as the text gives them: `PUT` with
/// `CONTAINER('RATES')`, `FROM(WS-RATES)`, `LENGTH(4)`, `CHANNEL('PAYCHAN')`.
#[derive(Clone, Debug)]
pub(crate) struct Cics {
    pub command: String,
    pub options: Vec<(String, String)>,
}

impl Cics {
    pub fn option(&self, name: &str) -> Option<&str> {
        self.options.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
}

/// A literal option, without its quotes; `None` if it is a data item.
fn literal(value: &str) -> Option<String> {
    let v = value.trim();
    if (v.starts_with('\'') && v.ends_with('\'')) || (v.starts_with('"') && v.ends_with('"')) {
        return Some(v[1..v.len() - 1].replace("''", "'").replace("\"\"", "\""));
    }
    None
}

pub(crate) fn parse(exec: &Rc<Tree>) -> Option<Cics> {
    fn below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
        if node.is_node_named(name) {
            return Some(node.clone());
        }
        node.children().iter().find_map(|c| below(c, name))
    }
    let s = below(exec, "cicsStatement")?;
    // Without comments: their words are no options.
    let chars: Vec<char> = text_of(&*s).chars().collect();
    let word_char = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let mut i = 0;
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    let start = i;
    while i < chars.len() && word_char(chars[i]) {
        i += 1;
    }
    let command: String = chars[start..i].iter().collect::<String>().to_uppercase();
    let mut options = Vec::new();
    while i < chars.len() {
        if chars[i].is_ascii_alphabetic() && (i == 0 || !word_char(chars[i - 1])) {
            let begin = i;
            while i < chars.len() && word_char(chars[i]) {
                i += 1;
            }
            let name: String = chars[begin..i].iter().collect::<String>().to_uppercase();
            let mut k = i;
            while k < chars.len() && chars[k].is_whitespace() {
                k += 1;
            }
            if k < chars.len() && chars[k] == '(' {
                let mut depth = 0;
                let mut end = k;
                while end < chars.len() {
                    if chars[end] == '(' {
                        depth += 1;
                    } else if chars[end] == ')' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    end += 1;
                }
                let value: String = chars[k + 1..end.min(chars.len())].iter().collect();
                options.push((name, value.trim().to_string()));
                i = end + 1;
                continue;
            }
            continue;
        }
        i += 1;
    }
    Some(Cics { command, options })
}

/// What a source file's programs use of CICS: containers, transactions, and whether a name was a
/// data item.
#[derive(Default, Clone, Debug)]
pub(crate) struct Used {
    /// Channel, container, whether it is read, whether it is written.
    pub containers: Vec<(String, String, bool, bool)>,
    pub transactions: Vec<String>,
    pub dynamic: bool,
}

fn uses_of(cics: &Cics, out: &mut Used) {
    let mut dynamic = false;
    let mut container = |name: &str, channel: Option<&str>, read: bool, write: bool| {
        let Some(n) = literal(name) else {
            dynamic = true;
            return;
        };
        let channel = match channel {
            Some(c) => match literal(c) {
                Some(ch) => ch.to_uppercase(),
                None => {
                    dynamic = true;
                    return;
                }
            },
            None => String::new(),
        };
        let (ch, n) = (channel, n.to_uppercase());
        if let Some(e) = out.containers.iter_mut().find(|e| e.0 == ch && e.1 == n) {
            e.2 |= read;
            e.3 |= write;
        } else {
            out.containers.push((ch, n, read, write));
        }
    };
    match cics.command.as_str() {
        "GET" => {
            if let Some(c) = cics.option("CONTAINER") {
                container(c, cics.option("CHANNEL"), true, false);
            }
        }
        "PUT" | "DELETE" => {
            if let Some(c) = cics.option("CONTAINER") {
                container(c, cics.option("CHANNEL"), false, true);
            }
        }
        "MOVE" => {
            if let Some(c) = cics.option("CONTAINER") {
                container(c, cics.option("CHANNEL"), true, false);
            }
            if let Some(c) = cics.option("AS") {
                let target = cics.option("TOCHANNEL").or_else(|| cics.option("CHANNEL"));
                container(c, target, false, true);
            }
        }
        "START" | "RETURN" => {
            if let Some(t) = cics.option("TRANSID") {
                match literal(t) {
                    Some(name) => {
                        let name = name.to_uppercase();
                        if !out.transactions.contains(&name) {
                            out.transactions.push(name);
                        }
                    }
                    None => dynamic = true,
                }
            }
        }
        _ => {}
    }
    if cics.command == "LINK" || cics.command == "XCTL" || cics.command == "START" {
        for opt in ["PROGRAM", "CHANNEL", "CONTAINER"] {
            if let Some(v) = cics.option(opt) {
                if literal(v).is_none() {
                    dynamic = true;
                }
            }
        }
    }
    out.dynamic |= dynamic;
}

/// The statements of a program that are EXEC CICS, with what each uses.
pub(crate) fn analyze_program(p: &Program) -> Vec<(usize, Cics, Used)> {
    let mut out = Vec::new();
    for (step, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(t) = &s.kind else { continue };
        fn below(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
            if node.is_node_named(name) {
                return Some(node.clone());
            }
            node.children().iter().find_map(|c| below(c, name))
        }
        let Some(exec) = below(t, "execCICSStatement") else { continue };
        let Some(cics) = parse(&exec) else { continue };
        let mut used = Used::default();
        uses_of(&cics, &mut used);
        out.push((step, cics, used));
    }
    out
}

/// The reasons `cics-dynamic`, `abend`, `abend-program`, `handle-label` and `handle-condition` of the statements of a program, by their node.
pub(crate) fn unknowns(p: &Program) -> HashMap<*const Tree, Vec<&'static str>> {
    let mut out: HashMap<*const Tree, Vec<&'static str>> = HashMap::new();
    for (step, cics, used) in analyze_program(p) {
        let StepKind::Statement(t) = &p.flow.steps[step].kind else { continue };
        let mut tell = |why| out.entry(Rc::as_ptr(t)).or_default().push(why);
        if used.dynamic {
            tell("cics-dynamic");
        }
        if cics.command == "HANDLE" {
            // The program gets control after an abend, at any statement.
            if cics.option("PROGRAM").is_some() {
                tell("abend-program");
            }
            let is_there = |label: &str| p.procedures.iter().any(|x| x.name.eq_ignore_ascii_case(label));
            if cics.options.iter().any(|(name, label)| !["PROGRAM", "RESP", "RESP2"].contains(&&name[..]) && !is_there(label)) {
                tell("handle-label");
            }
        }
        if super::handles::names_unknown_condition(t) {
            tell("handle-condition");
        }
    }
    // The exit which HANDLE ABEND RESET makes active again can be this program itself, which has no edge to its entry for that.
    for step in super::handles::resets_of_outside(&p.flow) {
        if let StepKind::Statement(t) = &p.flow.steps[step].kind {
            out.entry(Rc::as_ptr(t)).or_default().push("abend-program");
        }
    }
    // HANDLE ABEND LABEL: any statement may end with a program check (SC34-7401-00, p. 372), and only
    // the commands have an edge to the label.
    for s in &p.flow.steps {
        if let (StepKind::Statement(t), true) = (&s.kind, s.cases.iter().any(|c| matches!(&c.1, Case::Cics(n) if n == "ABEND"))) {
            out.entry(Rc::as_ptr(t)).or_default().push("abend");
        }
    }
    out
}

/// WRITES and READS of Containers and STARTS of Transactions.
pub(crate) fn edges(g: &mut Graph, places: &Places, p: &Program, statement_ids: &HashMap<usize, String>) {
    for (step, cics, used) in analyze_program(p) {
        let Some(sid) = statement_ids.get(&step) else { continue };
        for (channel, name, read, write) in &used.containers {
            let id = format!("container:{channel}/{name}");
            let mut props = places.unit();
            props.insert("channel".into(), json!(channel));
            props.insert("name".into(), json!(name));
            if *read {
                g.edge("READS", ("Statement", sid), ("Container", &id), props.clone());
            }
            if *write {
                g.edge("WRITES", ("Statement", sid), ("Container", &id), props.clone());
            }
        }
        for transaction in &used.transactions {
            let id = format!("transaction:{transaction}");
            let mut props = places.unit();
            props.insert("name".into(), json!(transaction));
            g.edge("STARTS", ("Statement", sid), ("Transaction", &id), props);
        }
        let _ = &cics;
    }
}
