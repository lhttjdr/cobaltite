//! `EXEC CICS` commands (group `lint.cics`).

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::flow::{Flow, StepKind};
use cobaltite_semantics::{text_of, Model};

use crate::Settings;

/// An `EXEC CICS` command which can return an exceptional condition, with no `RESP`, `RESP2` or
/// `NOHANDLE`, in a program which has no `HANDLE CONDITION` or `IGNORE CONDITION`. Without one of
/// them, the standard action of most conditions ends the task abnormally: CICS/MVS Version 2.1.2
/// Application Programmer's Reference (SC33-0512-1, 1991), Chapter 1.5, pp. 42-44. Style: the
/// condition is not handled.
pub const RESP_UNCHECKED: &str = "lint.cics.resp-unchecked";

/// An `EXEC CICS` command with `RESP2` but without `RESP`. `RESP2` can be specified only when
/// `RESP` is specified: CICS TS 6.x, "RESP and RESP2 options" (and the API reference of earlier
/// releases). Style: the command is wrong.
pub const RESP2_WITHOUT_RESP: &str = "lint.cics.resp2-without-resp";

/// An `EXEC CICS` command without `RESP`, `RESP2` or `NOHANDLE` which can run before any
/// `HANDLE CONDITION` or `IGNORE CONDITION` with operands is in effect: `HANDLE CONDITION` applies
/// to the commands which follow it (CICS Transaction Server for z/OS, HANDLE CONDITION), and
/// without `RESP`, `NOHANDLE` or `HANDLE CONDITION` the standard action of most conditions ends
/// the task (CICS/MVS Version 2.1.2 Application Programmer's Reference, SC33-0512-1, 1991,
/// Chapter 1.5, pp. 42-44). Style: the condition is not handled.
pub const HANDLE_AFTER_COMMAND: &str = "lint.cics.handle-after-command";

/// The command names which cannot return an exceptional condition, or which are the handling
/// itself: CICS TS API reference, the "Conditions" of each command. `ADDRESS`, `ASKTIME` and
/// `SUSPEND` have none; `ABEND` is the end of control, and `HANDLE`, `IGNORE`, `PUSH` and `POP`
/// set or save the handling: `POP HANDLE` has INVREQ, but only without a `PUSH HANDLE` before it, which is
/// a defect of the program and not a condition to handle. `XCTL` has some (CICS TS 5.3 Application Programming Reference,
/// SC34-7402-00, p. 882), and `RETURN` too ([`can_fail`]). `DELAY`, `SYNCPOINT`, `WAIT`,
/// `WAITCICS`, `RESETBR`, `ENDBR`, `ENTER` and `EXTRACT` do have conditions.
const NO_CONDITION: &[&str] = &["ABEND", "ADDRESS", "ASKTIME", "HANDLE", "IGNORE", "POP", "PUSH", "SUSPEND"];

/// Whether a command can return an exceptional condition. The conditions of `RETURN` are about its
/// options, `IMMEDIATE` too (SC34-7402-00, pp. 547-549, INVREQ with RESP2 2): without one it only ends the program.
fn can_fail(command: &str, options: &[String]) -> bool {
    match command {
        "RETURN" => options.iter().any(|o| matches!(o.as_str(), "TRANSID" | "COMMAREA" | "CHANNEL" | "INPUTMSG" | "IMMEDIATE")),
        _ => !NO_CONDITION.contains(&command),
    }
}

/// The first word of a node in upper case.
fn first_word(node: &Rc<Tree>) -> String {
    text_of(node).chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect::<String>().to_uppercase()
}

/// The command of an `EXEC CICS` statement and the names of its options.
fn command_and_options(exec: &Rc<Tree>) -> Option<(String, Vec<String>)> {
    fn find(node: &Rc<Tree>, name: &str) -> Option<Rc<Tree>> {
        if node.is_node_named(name) {
            return Some(node.clone());
        }
        node.children().into_iter().find_map(|c| find(&c, name))
    }
    let statement = find(exec, "cicsStatement")?;
    let command = statement.child_named("command")?;
    let options = statement.children_named("option").iter().map(first_word).collect();
    Some((first_word(&command), options))
}

/// Every `programDefinition` of the tree, the outermost and those nested in it.
fn programs(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    if node.is_node_named("programDefinition") {
        out.push(node.clone());
    }
    for c in node.children() {
        programs(&c, out);
    }
}

/// The `EXEC CICS` statements of a program, without those of the programs in it.
fn execs(root: &Rc<Tree>, node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children() {
        if !Rc::ptr_eq(&c, root) && c.is_node_named("programDefinition") {
            continue;
        }
        if c.is_node_named("execCICSStatement") {
            out.push(c.clone());
            continue;
        }
        execs(root, &c, out);
    }
}

/// What the rules of this group find in the tree.
pub(super) fn find(tree: &Rc<Tree>, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    let mut all = Vec::new();
    programs(tree, &mut all);
    for program in all {
        let mut commands = Vec::new();
        execs(&program, &program, &mut commands);
        // HANDLE CONDITION and IGNORE CONDITION with operands handle the conditions of the commands
        // which follow them; a program which uses them is not reported, as the rule looks at the
        // handling of a whole program. Without operands they reset the handling, which is no
        // handling.
        let handles = commands.iter().any(|exec| {
            command_and_options(exec).is_some_and(|(command, options)| {
                if !matches!(command.as_str(), "HANDLE" | "IGNORE") {
                    return false;
                }
                let Some(at) = options.iter().position(|o| o == "CONDITION") else { return false };
                at + 1 < options.len()
            })
        });
        for exec in &commands {
            let Some((command, options)) = command_and_options(exec) else { continue };
            let has = |name: &str| options.iter().any(|o| o == name);
            if has("RESP2") && !has("RESP") {
                found.push((RESP2_WITHOUT_RESP, exec.clone(), format!("EXEC CICS {command} has RESP2 without RESP")));
            }
            if handles || has("RESP") || has("RESP2") || has("NOHANDLE") || !can_fail(&command, &options) {
                continue;
            }
            let text = format!("EXEC CICS {command} has no RESP, RESP2 or NOHANDLE, and the program has no HANDLE CONDITION or IGNORE CONDITION");
            found.push((RESP_UNCHECKED, exec.clone(), text));
        }
    }
}

/// `HANDLE CONDITION` or `IGNORE CONDITION` with operands: it changes the handling of the
/// conditions of the commands which follow.
fn handles_conditions(command: &str, options: &[String]) -> bool {
    matches!(command, "HANDLE" | "IGNORE") && options.iter().position(|o| o == "CONDITION").is_some_and(|at| at + 1 < options.len())
}

/// The `EXEC CICS` statement of a step: its node, its command and its options.
fn step_cics(wrapper: &Rc<Tree>) -> Option<(Rc<Tree>, String, Vec<String>)> {
    let exec = wrapper.children().into_iter().find(|c| c.is_node())?;
    if !exec.is_node_named("execCICSStatement") {
        return None;
    }
    let (command, options) = command_and_options(&exec)?;
    Some((exec, command, options))
}

struct Frame {
    /// The last procedure of the PERFORM this frame runs, if any.
    last: Option<usize>,
    first: usize,
    parent: Option<usize>,
    /// Visited `(step, handled)` pairs, two bits for each step.
    seen: Vec<u64>,
    /// The frames and PERFORM steps which wait for this one to return.
    waiting: Vec<(usize, usize)>,
}

/// The program's flow followed with the state of the condition handling: whether a `HANDLE
/// CONDITION` or `IGNORE CONDITION` with operands has run on the path.
struct HandleWalk<'a> {
    flow: &'a Flow,
    frames: Vec<Frame>,
    todo: Vec<(usize, usize, bool)>,
    reported: HashSet<usize>,
    found: &'a mut Vec<(&'static str, Rc<Tree>, String)>,
}

impl HandleWalk<'_> {
    fn go(&mut self, frame: usize, step: usize, handled: bool) {
        let bit = step * 2 + handled as usize;
        let word = &mut self.frames[frame].seen[bit / 64];
        let mask = 1u64 << (bit % 64);
        if *word & mask == 0 {
            *word |= mask;
            self.todo.push((frame, step, handled));
        }
    }

    fn ancestor_has(&self, mut frame: usize, first: usize, last: usize) -> bool {
        loop {
            let f = &self.frames[frame];
            if f.last == Some(last) && f.first == first {
                return true;
            }
            match f.parent {
                Some(p) => frame = p,
                None => return false,
            }
        }
    }

    fn run(&mut self, entries: &[usize]) {
        let flow = self.flow;
        let words = (flow.steps.len() * 2).div_ceil(64);
        self.frames.push(Frame { last: None, first: 0, parent: None, seen: vec![0; words], waiting: Vec::new() });
        for &e in entries {
            self.go(0, e, false);
        }
        while let Some((frame, step, handled)) = self.todo.pop() {
            let kind = &flow.steps[step].kind;
            if let StepKind::Perform { first, last } = kind {
                let (first, last) = (*first, *last);
                if self.ancestor_has(frame, first, last) {
                    // A PERFORM which would run itself: the state goes on after it.
                    for &nxt in &flow.steps[step].next {
                        self.go(frame, nxt, handled);
                    }
                    continue;
                }
                let child = self.frames.len();
                self.frames.push(Frame { last: Some(last), first, parent: Some(frame), seen: vec![0; words], waiting: vec![(frame, step)] });
                if let Some(&(start, _)) = flow.procedures.get(first) {
                    self.go(child, start, handled);
                } else {
                    for &nxt in &flow.steps[step].next {
                        self.go(frame, nxt, handled);
                    }
                }
                continue;
            }
            if let StepKind::End(p) = kind {
                if self.frames[frame].last == Some(*p) {
                    let waiting = std::mem::take(&mut self.frames[frame].waiting);
                    for (caller, perform) in waiting {
                        for &nxt in &flow.steps[perform].next {
                            self.go(caller, nxt, handled);
                        }
                    }
                    continue;
                }
            }
            let mut handled = handled;
            if let StepKind::Statement(wrapper) = kind {
                if let Some((exec, command, options)) = step_cics(wrapper) {
                    let has = |name: &str| options.iter().any(|o| o == name);
                    if matches!(command.as_str(), "HANDLE" | "IGNORE") {
                        if let Some(at) = options.iter().position(|o| o == "CONDITION") {
                            if at + 1 < options.len() {
                                handled = true;
                            } else if command == "HANDLE" {
                                // HANDLE CONDITION without operands cancels the handling.
                                handled = false;
                            }
                        }
                    } else if command == "POP" && has("HANDLE") {
                        // The handling saved by PUSH HANDLE is not known here.
                        handled = true;
                    } else if !(has("RESP") || has("RESP2") || has("NOHANDLE") || !can_fail(&command, &options)) {
                        if !handled && self.reported.insert(Rc::as_ptr(&exec) as usize) {
                            let text = format!("EXEC CICS {command} has no RESP, RESP2 or NOHANDLE and can run before any HANDLE CONDITION or IGNORE CONDITION is in effect");
                            self.found.push((HANDLE_AFTER_COMMAND, exec.clone(), text));
                        }
                    }
                }
            }
            for &nxt in &flow.steps[step].next {
                self.go(frame, nxt, handled);
            }
        }
    }
}

/// What the rules of this group find in the model.
pub(super) fn model_rules(model: &Model, _settings: &Settings, found: &mut Vec<(&'static str, Rc<Tree>, String)>) {
    for p in &model.programs {
        let flow = &p.flow;
        if !flow.complete || flow.entries.is_empty() || !p.gaps.is_empty() {
            continue;
        }
        let any_handling = flow.steps.iter().any(|step| match &step.kind {
            StepKind::Statement(wrapper) => step_cics(wrapper).is_some_and(|(_, command, options)| handles_conditions(&command, &options)),
            _ => false,
        });
        if !any_handling {
            continue;
        }
        let mut walk = HandleWalk { flow, frames: Vec::new(), todo: Vec::new(), reported: HashSet::new(), found };
        walk.run(&flow.entries);
    }
}
