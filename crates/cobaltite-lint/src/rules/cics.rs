//! `EXEC CICS` commands (group `lint.cics`).

use std::rc::Rc;

use cobaltite_core::trees::Tree;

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

/// The command names which cannot return an exceptional condition, or which are the handling
/// itself: CICS TS API reference, the "Conditions" of each command. `ADDRESS`, `ASKTIME` and
/// `SUSPEND` have none; `ABEND`, `RETURN` and `XCTL` are the end or transfer of control, and
/// `HANDLE`, `IGNORE`, `PUSH` and `POP` set or save the handling. `DELAY`, `SYNCPOINT`, `WAIT`,
/// `WAITCICS`, `RESETBR`, `ENDBR`, `ENTER` and `EXTRACT` do have conditions.
const NO_CONDITION: &[&str] = &["ABEND", "ADDRESS", "ASKTIME", "HANDLE", "IGNORE", "POP", "PUSH", "RETURN", "SUSPEND", "XCTL"];

/// The first word of a node in upper case.
fn first_word(node: &Rc<Tree>) -> String {
    let text: String = node.tokens().iter().map(|t| t.text()).collect();
    text.trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect::<String>().to_uppercase()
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
            if handles || has("RESP") || has("RESP2") || has("NOHANDLE") || NO_CONDITION.contains(&command.as_str()) {
                continue;
            }
            let text = format!("EXEC CICS {command} has no RESP, RESP2 or NOHANDLE, and the program has no HANDLE CONDITION or IGNORE CONDITION");
            found.push((RESP_UNCHECKED, exec.clone(), text));
        }
    }
}
