//! `koopa.cobol.sources.SqlInclude`: expands `EXEC SQL INCLUDE` statements.

use std::any::Any;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::{locate_sql_include_in_order, PrecompilerMembers};
use cobaltite_cobol::util::eq_ignore_case;
use cobaltite_cobol::{is_built_in, next_to_the_program, CobolProject, FirstFolder};
use cobaltite_core::data::{DialectUse, Replaced};
use cobaltite_core::grammar::Grammars;
use cobaltite_core::sources::{line_endings, AsReplacing, LineSplitter, ListSource, Source, StackOfSources, Unseen};
use cobaltite_core::trees::Tree;
use cobaltite_core::{Data, Tag};
use cobaltite_grammars::dialects::{as_directive, Dialect};

use super::copy_include::{is_being_expanded, replaced};
use super::statement::{self, Line};
use crate::tokens::columns_for;

/// Detects `EXEC SQL INCLUDE name END-EXEC.` statements and replaces them by
/// the contents of the included file (pushed onto the input
/// [`StackOfSources`], which must be upstream of this source). Unlike COPY
/// statements, the statement itself is not passed on.
pub struct SqlInclude {
    source: Box<dyn Source>,
    unseen: Unseen,
    grammars: Arc<Grammars>,
    grammar: &'static str,
    project: Rc<dyn CobolProject>,
    pending: VecDeque<Data>,
    handled: Vec<Rc<Tree>>,
    /// What the statements use of the syntax of some dialects, for strict mode.
    dialect_uses: Vec<DialectUse>,
    problems: Vec<String>,
    /// Whether the Ctrl-Z after the text of an included file is cut, see
    /// [`cobaltite_core::util::read_source_file_with`].
    cuts_ctrl_z: bool,
    /// Which tells in which order the extensions are tried, with the directives so far.
    dialect: Option<Dialect>,
    /// Where each member is added, see [`SqlInclude::with_members`].
    members: Option<PrecompilerMembers>,
}

impl SqlInclude {
    /// `grammar` names the grammar whose `execSqlIncludeStatement` rule is
    /// used.
    pub fn new(
        source: Box<dyn Source>,
        grammars: Arc<Grammars>,
        grammar: &'static str,
        project: Rc<dyn CobolProject>,
        cuts_ctrl_z: bool,
    ) -> SqlInclude {
        SqlInclude {
            source,
            unseen: Unseen::default(),
            grammars,
            grammar,
            project,
            pending: VecDeque::new(),
            handled: Vec::new(),
            dialect_uses: Vec::new(),
            problems: Vec::new(),
            cuts_ctrl_z,
            dialect: None,
            members: None,
        }
    }

    /// Adds each member to `members` before its lines are read, as a precompiler copies it in itself:
    /// for the check of its lines ([`cobaltite_cobol::sources::CompilerDirectives::with_precompiler_members`]).
    pub fn with_members(self, members: PrecompilerMembers) -> SqlInclude {
        SqlInclude { members: Some(members), ..self }
    }

    pub fn with_dialect(self, dialect: Option<Dialect>) -> SqlInclude {
        SqlInclude { dialect, ..self }
    }

    /// All EXEC SQL INCLUDE statements which got handled, in syntax tree
    /// form.
    /// What the statements which were parsed use of the syntax of some dialects.
    pub fn dialect_uses(&self) -> &[DialectUse] {
        &self.dialect_uses
    }

    pub fn handled_directives(&self) -> &[Rc<Tree>] {
        &self.handled
    }

    /// Problems met while expanding statements (e.g. missing files).
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    fn nxt1(&mut self) -> Option<Data> {
        loop {
            if let Some(d) = self.pending.pop_front() {
                return Some(d);
            }

            let mut line = statement::get_line(self.source.as_mut())?;
            self.anything_up_to_exec_sql_include_becomes_pending(&mut line);

            if line.is_empty() {
                return self.pending.pop_front();
            }

            let Some(sql_include) = self.get_sql_include_statement(&mut line) else {
                self.pending.extend(line);
                return self.pending.pop_front();
            };

            let tree =
                statement::parse_statement(&self.grammars, self.grammar, "execSqlIncludeStatement", &sql_include, true, &mut self.dialect_uses);
            let handled = match &tree {
                Some(tree) => self.handle_sql_include_statement(tree, &mut line),
                None => false,
            };
            if !handled {
                self.pending.extend(sql_include);
                self.pending.extend(line);
                return self.pending.pop_front();
            }
            // On success the statement is replaced by the included file.
        }
    }

    fn anything_up_to_exec_sql_include_becomes_pending(&mut self, line: &mut Line) {
        let mut can_start_exec_here = true;
        while let Some(d) = line.front() {
            if let Data::Token(t) = d {
                let is_exec = t.has_tag(Tag::PROGRAM_TEXT_AREA) && (eq_ignore_case(t.text(), "exec") || eq_ignore_case(t.text(), "execute"));
                let is_blank = statement::is_blank_text(t.text());
                if can_start_exec_here && is_exec && self.is_sql_include(line) {
                    return;
                }
                can_start_exec_here = is_blank;
            }
            let d = line.pop_front().unwrap();
            // COPYEXT, which changes the order of the extensions after it.
            if let (Data::Tree(t), Some(dialect)) = (&d, self.dialect) {
                if let Some(directive) = as_directive(t).filter(|_| dialect.name == "MF") {
                    self.dialect = Some(dialect.with_directives([directive]));
                }
            }
            self.pending.push_back(d);
        }
    }

    /// Whether SQL INCLUDE follows the EXEC at the start of `line`, also on the next lines.
    fn is_sql_include(&mut self, line: &mut Line) -> bool {
        for (i, expected) in ["sql", "include"].into_iter().enumerate() {
            while word(line, i + 1).is_none() {
                match statement::get_line(self.source.as_mut()) {
                    Some(next) => line.extend(next),
                    None => return false,
                }
            }
            if !word(line, i + 1).is_some_and(|w| eq_ignore_case(w, expected)) {
                return false;
            }
        }
        true
    }

    fn get_sql_include_statement(&mut self, line: &mut Line) -> Option<Vec<Data>> {
        let mut statement: Vec<Data> = Vec::new();
        let mut seen_end_exec = false;
        loop {
            if line.is_empty() {
                match statement::get_line(self.source.as_mut()) {
                    Some(next) => line.extend(next),
                    None => {
                        while let Some(d) = statement.pop() {
                            line.push_front(d);
                        }
                        return None;
                    }
                }
            }
            let d = line.pop_front().unwrap();
            let (end_exec, dot) = match &d {
                Data::Token(t) => (
                    t.has_tag(Tag::PROGRAM_TEXT_AREA) && eq_ignore_case(t.text(), "end-exec"),
                    t.text() == ".",
                ),
                _ => (false, false),
            };
            statement.push(d);
            if seen_end_exec {
                // After END-EXEC we look for the period.
                if dot {
                    return Some(statement);
                }
            } else if end_exec {
                // Within a sentence there is none.
                if word(line, 0) != Some(".") {
                    return Some(statement);
                }
                seen_end_exec = true;
            }
        }
    }

    fn current_file(&mut self) -> Option<PathBuf> {
        let stack: &mut dyn Source = self.source.find_source::<StackOfSources>()?;
        stack.find_source::<LineSplitter>().and_then(|s| s.file().map(|f| f.to_path_buf()))
    }

    fn handle_sql_include_statement(&mut self, sql_include: &Rc<Tree>, line: &mut Line) -> bool {
        let Some(text_name) = statement::all_text_of(sql_include, "sqlIncludeTextName") else { return false };
        let text_name = statement::unquote(&text_name).to_string();

        let file = self.current_file();
        let extensions = self.dialect.map_or_else(Default::default, |d| d.sql_include_extensions());
        let first = self.dialect.map_or_else(Default::default, |d| d.sql_include_first_folder());
        let working = self.project.working_folder();
        let include_file = match locate_sql_include_in_order(&text_name, file.as_deref(), first, working.as_deref(), self.project.copybook_paths(), &extensions) {
            Ok(found) => found,
            Err(why) => {
                self.problems.push(format!("EXEC SQL INCLUDE {text_name}: {why}"));
                return false;
            }
        };
        // Where the dialect does not look next to the program but a file of the name is there: the
        // folders which were looked in, why that file is not taken, and how to get it.
        let beside = || -> Option<String> {
            if first == FirstFolder::OfSource {
                return None;
            }
            let paths = self.project.copybook_paths();
            let beside = locate_sql_include_in_order(&text_name, file.as_deref(), FirstFolder::OfSource, None, paths, &extensions).ok()??;
            if beside.parent() != file.as_deref().and_then(std::path::Path::parent) {
                return None;
            }
            let why = self.dialect?.working_folder_why(true);
            Some(next_to_the_program(&beside, first, working.as_deref(), paths.unwrap_or_default(), why))
        };
        let Some(include_file) = include_file else {
            let hint = beside().unwrap_or_default();
            self.problems.push(format!("Missing SQL include file {text_name}{hint}"));
            return false;
        };
        // A built-in one stands in for that of the project, which the dialect does not look for there.
        if is_built_in(&include_file) {
            if let Some(hint) = beside() {
                self.problems.push(format!("EXEC SQL INCLUDE {text_name}: the built-in {} is taken{hint}", include_file.display()));
            }
        }

        if is_being_expanded(sql_include, &include_file) {
            self.problems.push(format!("Recursive inclusion of SQL include file {}", include_file.display()));
            return false;
        }

        let text = match cobaltite_core::util::read_source_file_with(&include_file, self.cuts_ctrl_z) {
            Ok(text) => text,
            Err(_) => {
                self.problems.push(format!("IOException while opening SQL include file {}", include_file.display()));
                return false;
            }
        };

        let Some(replaced) = replaced(sql_include) else { return false };
        // Pro*COBOL copies the member in itself, so it reads its text (Replaced::by_precompiler).
        let replaced = Replaced::of_precompiler(replaced.start.clone(), replaced.end.clone(), replaced.context.clone());
        let Some(stack) = self.source.find_source::<StackOfSources>() else { return false };
        if let Some(members) = &self.members {
            members.borrow_mut().push(replaced.clone());
        }

        if !line.is_empty() {
            stack.push(Box::new(ListSource::new(line.drain(..))));
        }
        let splitter = LineSplitter::for_file(&include_file, &text, line_endings::choices())
            .with_column_rule(columns_for(&self.project, Some(&include_file), self.dialect));
        stack.push(Box::new(AsReplacing::new(Box::new(splitter), replaced)));

        sql_include.set_applied();
        self.handled.push(sql_include.clone());
        true
    }
}

/// The word at this place in the program text, if there are so many.
fn word(line: &Line, n: usize) -> Option<&str> {
    let words = line.iter().filter_map(|d| d.as_token()).filter(|t| {
        t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_any_tag(&[Tag::WHITESPACE, Tag::COMMENT]) && !statement::is_blank_text(t.text())
    });
    words.map(|t| t.text()).nth(n)
}

impl Source for SqlInclude {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        self.source.close()
    }

    fn inner(&mut self) -> Option<&mut dyn Source> {
        Some(self.source.as_mut())
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
