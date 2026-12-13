//! Declaratives: the sections for errors of files.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::lower::Lowerer;
use crate::syntax::{error, nodes, only, parts, unsupported, upper, Result};
use crate::*;

type Part = crate::syntax::Part;

impl Lowerer<'_> {
    /// Finds out which sections are for which files.
    pub fn describe_declaratives(&mut self, declaratives: &Rc<Tree>) -> Result<()> {
        // With the name of the file, or with a mode for all others.
        let (mut by_file, mut by_mode): (Vec<(FileId, Declarative)>, Vec<Declarative>) = (Vec::new(), Vec::new());
        for &section in &self.program.flow.declaratives {
            let node = &self.program.procedures[section].node;
            let first = nodes(node).into_iter().find(|n| n.is_node_named("sentence"));
            let Some(using) = first.and_then(|s| s.descendant(&["statement", "useStatement"])) else { continue };
            let clause = only(&using)?;
            if !clause.is_node_named("errorDeclarative") {
                return unsupported(&using);
            }
            let (mut mode, mut files) = (None, Vec::new());
            for p in parts(&clause) {
                match p {
                    Part::Word(w) => match w.as_str() {
                        "AFTER" | "STANDARD" | "ERROR" | "EXCEPTION" | "PROCEDURE" | "ON" => {}
                        "INPUT" => mode = Some(OpenMode::Input),
                        "OUTPUT" => mode = Some(OpenMode::Output),
                        "I-O" => mode = Some(OpenMode::Both),
                        "EXTEND" => mode = Some(OpenMode::Extend),
                        _ => return unsupported(&using),
                    },
                    Part::Node(n) if n.is_node_named("fileName") => files.push((self.file(&n)?, n)),
                    Part::Node(_) => return unsupported(&using),
                }
            }
            if files.is_empty() && mode.is_none() {
                return unsupported(&using);
            }
            let new = Declarative { mode, first: self.starts[section], last: section };
            if mode.is_some() {
                if by_mode.iter().any(|d| d.mode == mode) {
                    return error(&using, "there are several declaratives for this mode");
                }
                by_mode.push(new.clone());
            }
            for (file, name) in files {
                if by_file.iter().any(|d| d.0 == file) {
                    return error(&name, format!("there are several declaratives for {}", upper(&name)));
                }
                by_file.push((file, new.clone()));
            }
        }
        if self.program.flow.declaratives.len() != declaratives.children_named("declarativeSection").len() {
            return unsupported(declaratives);
        }
        for (i, file) in self.files.iter_mut().enumerate() {
            let Some(file) = file.as_mut().filter(|f| !f.is_for_sort) else { continue };
            file.declaratives = match by_file.iter().find(|d| d.0 == i) {
                Some((_, d)) => vec![d.clone()],
                None => by_mode.clone(),
            };
        }
        Ok(())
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
            self.end(End::Jump(then), s, then);
        }
    }

    /// The section of the declaratives which a procedure is or is in.
    pub fn declarative_of(&self, procedure: Option<ProcedureId>) -> Option<ProcedureId> {
        let section = procedure.map(|p| self.program.procedures[p].section.unwrap_or(p))?;
        self.program.flow.declaratives.contains(&section).then_some(section)
    }
}
