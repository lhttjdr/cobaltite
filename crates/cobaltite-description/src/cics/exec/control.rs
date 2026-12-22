//! What HANDLE CONDITION, HANDLE AID, HANDLE ABEND, IGNORE CONDITION, PUSH HANDLE and POP HANDLE
//! say, where a condition or an abend goes, and ASSIGN. A label is the block of the program
//! where it is. What executes the program goes there, and gives up the programs which an abend
//! leaves: [`Control::exit_for`] tells which.

use std::collections::BTreeMap;

use cobaltite_runtime::cics::{CicsCommand, Command, Value};

use super::{by_default, has, option, raised, wrong, Containers, Done, Executes, Item, Tasks, IGNORED};
use crate::executing::Problem;

/// The block of a label.
pub type Label = usize;

/// What happens with a condition.
#[derive(Clone, Copy, PartialEq)]
pub enum Handle {
    Label(Label),
    Default,
    Ignore,
}

/// Where an abend goes: a label of the program, or a program, which runs at the link level of
/// the one which said HANDLE ABEND PROGRAM.
#[derive(Clone, PartialEq)]
pub enum Exit {
    Label(Label),
    Program(String),
}

#[derive(Default)]
pub struct Handling {
    pub conditions: BTreeMap<String, Handle>,
    pub keys: BTreeMap<String, Option<Label>>,
    /// Where an abend goes to, and whether it still does.
    pub exit: Option<(Exit, bool)>,
}

/// What a program says, which so many programs called.
pub struct Handles {
    pub depth: usize,
    pub now: Handling,
    /// By PUSH HANDLE.
    pub pushed: Vec<Handling>,
}

/// Where control goes after a condition.
pub enum Raise {
    /// To a label of the program.
    To(Label),
    /// After the command.
    On,
    /// The task abends, with this code and why.
    Abend(&'static str, String),
}

/// The name of a key which ANYKEY stands for.
pub const ANY_KEY: &str = "ANYKEY";

/// What executes a program goes to the labels of HANDLE.
pub trait Control: Executes {
    /// What the current program says, which is that of the programs which so many called.
    fn handling(&mut self) -> &mut Handles {
        let depth = self.depth();
        let all = &mut self.state_mut().handles;
        if all.last().is_none_or(|h| h.depth != depth) {
            all.push(Handles { depth, now: Handling::default(), pushed: Vec::new() });
        }
        all.last_mut().expect("there is one now")
    }

    fn handle(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let program = if c.command == CicsCommand::HandleAbend { self.name_in(c, "PROGRAM")? } else { None };
        let all = self.handling();
        let label = |v: &Value<Self::Parts>| if let Value::Label(b) = v { Some(*b) } else { None };
        match c.command {
            CicsCommand::Push => {
                let before = std::mem::take(&mut all.now);
                all.pushed.push(before);
            }
            CicsCommand::Pop => match all.pushed.pop() {
                Some(before) => all.now = before,
                None => return raised("INVREQ", 0),
            },
            CicsCommand::HandleAid => {
                for (key, value) in c.options.iter().filter(|o| o.0 != "AID") {
                    all.now.keys.insert(key.clone(), label(value));
                }
            }
            CicsCommand::HandleAbend => {
                all.now.exit = match option(c, "LABEL").map(label) {
                    _ if program.is_some() => program.map(|p| (Exit::Program(p.to_uppercase()), true)),
                    Some(Some(to)) => Some((Exit::Label(to), true)),
                    Some(None) => return wrong("not supported: HANDLE ABEND LABEL without a label"),
                    None if has(c, "RESET") => all.now.exit.take().map(|(to, _)| (to, true)),
                    None => None,
                };
            }
            _ => {
                let is_ignored = c.command == CicsCommand::IgnoreCondition;
                for (condition, value) in c.options.iter().filter(|o| o.0 != "CONDITION") {
                    let handle = match label(value) {
                        _ if is_ignored => Handle::Ignore,
                        Some(to) => Handle::Label(to),
                        None => Handle::Default,
                    };
                    all.now.conditions.insert(condition.clone(), handle);
                }
            }
        }
        Ok(())
    }

    /// Where HANDLE AID goes after this key was received.
    fn key_label(&mut self, key: &str) -> Option<Label> {
        let keys = &self.handling().now.keys;
        let is_any = key == "CLEAR" || key.starts_with("PA") || key.starts_with("PF");
        keys.get(key).or_else(|| keys.get(ANY_KEY).filter(|_| is_any)).copied().flatten()
    }

    /// What was handled in a program around the current one, which CICS cannot go to.
    fn is_handled_outside(&self, is_it: impl Fn(&Handling) -> bool) -> bool {
        let first = self.level_depths().last().copied().unwrap_or(0);
        let depths = first..self.depth();
        self.is_nested() && self.state().handles.iter().any(|h| depths.contains(&h.depth) && is_it(&h.now))
    }

    /// What HANDLE CONDITION says for a condition after a command, or else what CICS does by
    /// default.
    fn raising(&mut self, c: &Command<Self::Parts>, condition: &'static str) -> Result<Raise, Problem> {
        let now = &self.handling().now;
        let own = now.conditions.get(condition).copied();
        let error = now.conditions.get("ERROR").copied();
        if own.is_none() && error.is_none() && self.is_handled_outside(|h| h.conditions.contains_key(condition) || h.conditions.contains_key("ERROR")) {
            return wrong(format!("not supported: {condition} after {}, which a program around this one handles", c.text));
        }
        let handle = match own {
            Some(h) => h,
            None if IGNORED.contains(&condition) => Handle::Ignore,
            None => error.unwrap_or(Handle::Default),
        };
        Ok(match handle {
            Handle::Label(to) => Raise::To(to),
            Handle::Ignore => Raise::On,
            Handle::Default => match by_default(&c.text, condition)? {
                None => Raise::On,
                Some(code) => Raise::Abend(code, format!("{condition} after {}", c.text)),
            },
        })
    }

    /// Where an abend goes: the label of HANDLE ABEND of the current program, or of those which
    /// started it by LINK, with how many programs called that one. Without one the task ends.
    fn exit_for(&mut self, code: &str, cancels: bool, why: &str) -> Result<(usize, Exit), Problem> {
        if !cancels {
            let mut depth = self.depth();
            if self.is_handled_outside(|h| h.exit.is_some()) {
                return wrong(format!("not supported: the abend {code}, which a program around this one handles: {why}"));
            }
            let levels = self.level_depths();
            let mut levels = levels.iter().rev();
            loop {
                let found = self.state_mut().handles.iter_mut().find(|h| h.depth == depth).and_then(|h| h.now.exit.as_mut()).filter(|e| e.1);
                if let Some(exit) = found {
                    let to = exit.0.clone();
                    // So that another one does not come here again.
                    exit.1 = false;
                    self.state_mut().abend = code.to_string();
                    return Ok((depth, to));
                }
                match levels.next() {
                    Some(&d) if d > 0 => depth = d - 1,
                    _ => break,
                }
            }
        }
        wrong(format!("the task ends with the abend {code}: {why}"))
    }

    fn assigns(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let level = self.link_level();
        for (name, value) in &c.options {
            let Value::Target(p) = value else { continue };
            let known = match (name.as_str(), level) {
                ("ABCODE", _) => Some((self.state().abend.clone(), 4)),
                ("PROGRAM", Some(l)) => Some((self.program_of(l), 8)),
                ("INVOKINGPROG", Some(l)) => Some((self.invoked_by(l), 8)),
                ("RETURNPROG", Some(l)) => Some((l.checked_sub(1).map_or(String::new(), |l| self.program_of(l)), 8)),
                ("STARTCODE", _) if self.is_started() => self.start_code(c)?.map(|code| (code.to_string(), 2)),
                ("CHANNEL", _) => Some((self.current_channel().map_or(String::new(), |id| self.channel_name(id).to_string()), 16)),
                _ => None,
            };
            if let Some((text, size)) = known {
                self.puts_text_at(name, p, text.as_bytes(), size)?;
                continue;
            }
            let described = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.assigns.get(name));
            let Some(value) = described.cloned() else {
                return wrong(format!("the description of the input needs {name} in `cics.assign`: {}", c.text));
            };
            self.give_target(p, &value)?;
        }
        Ok(())
    }

    /// Puts a value of the description into an item.
    fn give_target(&mut self, p: &Item<Self>, value: &crate::Value) -> Result<(), Problem> {
        let (at, length) = self.target_at(p)?;
        let t = self.target(p);
        let (name, kind) = (t.name.to_string(), t.kind.clone());
        // With CHARSET"EBCDIC" a text of the description, which is ASCII, is put in EBCDIC: as CICS TS and an
        // Enterprise Server region in EBCDIC give it (HCOMCMJCLOS027 of Enterprise Developer 11.0).
        if let (crate::Value::Text(text), true) = (value, cobaltite_runtime::charset::ebcdic()) {
            if !matches!(kind, cobaltite_runtime::Kind::Text) || !text.is_ascii() {
                return wrong(format!(
                    "not supported: {name} gets {text:?} of the description of the input with CHARSET\"EBCDIC\", as a text is converted to EBCDIC here only when it is ASCII and the item alphanumeric"
                ));
            }
            if text.len() > length {
                return wrong(format!("{text:?} is too long for {name}, which has {length} bytes"));
            }
            let target = self.bytes_mut(at, length);
            target.fill(cobaltite_runtime::charset::local(b' '));
            target[..text.len()].copy_from_slice(&cobaltite_runtime::charset::from_ascii_bytes(text.as_bytes()));
            return Ok(());
        }
        // A number is put as for ASCII, which is right only where its bytes have no characters: binary and packed.
        // Bytes (`{ hex = ... }`) are put as they are given.
        let is_without_characters = |kind: &cobaltite_runtime::Kind| {
            use cobaltite_runtime::Repr::*;
            matches!(kind, cobaltite_runtime::Kind::Number(n) if matches!(n.repr, Packed | UnsignedPacked | Binary | WholeBinary))
        };
        if matches!(value, crate::Value::Number(_)) && cobaltite_runtime::charset::ebcdic() && !is_without_characters(&kind) {
            return wrong(format!(
                "not supported: {name} gets a number of the description of the input with CHARSET\"EBCDIC\", as a number is put here only into a binary or packed item then, not into one of characters"
            ));
        }
        crate::given::give(&name, &kind, self.bytes_mut(at, length), value)?;
        Ok(())
    }
}

impl<E: Executes + ?Sized> Control for E {}
