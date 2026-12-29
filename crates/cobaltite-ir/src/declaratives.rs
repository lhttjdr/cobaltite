//! Declaratives: the sections for errors of files.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::options::Settings;
use cobaltite_semantics::{Definition, Target};

use crate::lower::Lowerer;
use crate::syntax::{error, nodes, only, parts, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

impl Lowerer<'_> {
    /// Finds out which sections are for which files.
    pub fn describe_declaratives(&mut self, declaratives: &Rc<Tree>) -> Result<()> {
        for &section in &self.program.flow.declaratives {
            // See `describe_debugging`.
            if self.is_for_debugging(section) {
                continue;
            }
            let node = &self.program.procedures[section].node;
            let first = nodes(node).into_iter().find(|n| n.is_node_named("sentence"));
            let Some(using) = first.and_then(|s| s.descendant(&["statement", "useStatement"])) else { continue };
            let clause = only(&using)?;
            if clause.is_node_named("beforeReportingDeclarative") {
                self.describe_reporting(&clause, section)?;
                continue;
            }
            if !clause.is_node_named("errorDeclarative") {
                return unsupported(&using);
            }
            let (mut mode, mut files, mut is_global) = (None, Vec::new(), false);
            for p in parts(&clause) {
                match p {
                    Part::Word(w) => match w.as_str() {
                        "AFTER" | "STANDARD" | "ERROR" | "EXCEPTION" | "PROCEDURE" | "ON" => {}
                        "GLOBAL" => is_global = true,
                        "INPUT" => mode = Some(OpenMode::Input),
                        "OUTPUT" => mode = Some(OpenMode::Output),
                        "I-O" => mode = Some(OpenMode::Both),
                        "EXTEND" => mode = Some(OpenMode::Extend),
                        _ => return unsupported(&using),
                    },
                    Part::Node(n) if n.is_node_named("fileName") => {
                        self.file(&n)?;
                        files.push(n);
                    }
                    Part::Node(_) => return unsupported(&using),
                }
            }
            if files.is_empty() && mode.is_none() {
                return unsupported(&using);
            }
            let mut first = self.starts[section];
            if self.debugging.is_some() {
                let before = std::mem::replace(&mut self.current, self.blocks.len());
                first = self.block();
                self.because("USE PROCEDURE", &using);
                self.end(End::Jump(self.starts[section]), &using, before);
            }
            let new = Declarative { mode, outer: 0, first, last: section };
            if mode.is_some() {
                // They matter for what is done with a file which is closed.
                self.needs("run.files.declaratives-after-close", &using)?;
                if self.by_mode.iter().any(|d| d.0.mode == mode) {
                    return error(&using, "there are several declaratives for this mode");
                }
                self.by_mode.push((new.clone(), is_global));
            }
            for name in files {
                let Some(Target { program, definition: Definition::File(file) }) = self.resolved(&name)? else { continue };
                if self.by_file.iter().any(|d| d.0 == (program, file)) {
                    return error(&name, format!("there are several declaratives for {}", upper(&name)));
                }
                self.by_file.push(((program, file), new.clone(), is_global));
            }
        }
        if self.program.flow.declaratives.len() != declaratives.children_named("declarativeSection").len() {
            return unsupported(declaratives);
        }
        Ok(())
    }

    /// Gives each file those which are for it: one for the file, or else those
    /// for modes. After these come the GLOBAL ones of the program around this
    /// one, and so on, unless one for the file is first wherever it is.
    pub fn assign_declaratives(&mut self) {
        let mut wrong = None;
        let mut reads = Vec::new();
        reads_below(&self.program.node, &mut reads);
        for i in 0..self.files.len() {
            let Some(file) = self.files[i].as_ref().filter(|f| !f.is_for_sort) else { continue };
            let which = (self.described(i).0, file.outer.map_or(i, |o| o.1));
            let mut all = Vec::new();
            for (outer, l) in self.outwards().enumerate() {
                let is_seen = |is_global: bool| is_global || outer == 0;
                if let Some((_, d, _)) = l.by_file.iter().find(|d| d.0 == which && is_seen(d.2)) {
                    if !all.is_empty() {
                        wrong = wrong.or(self.needs("run.files.first-declarative", &self.program.node).err());
                    }
                    if self.rules.finds_files_before_modes {
                        all.clear();
                    }
                    all.push(Declarative { mode: None, outer, ..*d });
                    break;
                }
                all.extend(l.by_mode.iter().filter(|d| is_seen(d.1)).map(|(d, _)| Declarative { outer, ..*d }));
            }
            // [MF] RETRYLOCK, "$SET: 任意", is for READ statements (HRCDRHCDIR5P): that of those which name the file.
            let of_file = |r: &&Rc<Tree>| r.child_named("fileName").is_some_and(|n| upper(&n).eq_ignore_ascii_case(&file.name));
            let settings: Vec<&Settings> = reads.iter().filter(of_file).map(|r| self.program.settings_at(r)).collect();
            if file.record_locks.is_some() && settings.iter().any(|s| s.retries_locks != settings[0].retries_locks) {
                let at = reads.iter().find(of_file).unwrap_or(&self.program.node);
                let text = format!("not supported: READ statements for {} both with RETRYLOCK and with NORETRYLOCK in one program, which Cobaltite keeps for the file (HRCDRHCDIR5P)", file.name);
                wrong = wrong.or(error::<()>(at, text).err());
            }
            let settings = settings.first().copied().unwrap_or(&self.program.settings);
            if let Some(file) = &mut self.files[i] {
                // [MF] A USE for a mode names no file (HRCDRHCDIR5P).
                let is_declared = all.iter().any(|d| d.mode.is_none());
                if let Some(locks) = &mut file.record_locks {
                    locks.retries = settings.repeats_reads(file.status.is_some(), is_declared);
                }
                file.declaratives = all;
            }
        }
        if let Some(e) = wrong {
            self.fail(e);
        }
    }

    /// After an operation with a file: performs a declarative if one is
    /// needed. Gives the block to go on with after that, for
    /// [`declared`](Self::declared). What is added until then is left out.
    pub fn declare(&mut self, file: FileId, s: &Tree) -> Option<BlockId> {
        self.files[file].as_ref().filter(|f| !f.declaratives.is_empty())?;
        let (then, otherwise) = (self.block(), self.block());
        self.end(End::Declare { file, then, otherwise }, s, otherwise);
        Some(then)
    }

    /// The end of a statement with [`declare`](Self::declare).
    pub fn declared(&mut self, then: Option<BlockId>, s: &Tree) {
        if let Some(then) = then {
            self.back_at(s);
            self.end(End::Jump(then), s, then);
        }
    }

    /// The section of the declaratives which a procedure is or is in.
    pub fn declarative_of(&self, procedure: Option<ProcedureId>) -> Option<ProcedureId> {
        let section = procedure.map(|p| self.program.procedures[p].section.unwrap_or(p))?;
        self.program.flow.declaratives.contains(&section).then_some(section)
    }
}

/// The READ statements of a program, also those in other statements, without those of the programs in it.
fn reads_below(node: &Rc<Tree>, out: &mut Vec<Rc<Tree>>) {
    for c in node.children().into_iter().filter(|c| c.is_node() && !c.is_node_named("sourceUnit")) {
        if c.is_node_named("readStatement") {
            out.push(c.clone());
        }
        reads_below(&c, out);
    }
}
