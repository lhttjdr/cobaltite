//! `koopa.cobol.sources.SqlInclude`: expands `EXEC SQL INCLUDE` statements.

use std::any::Any;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;

use cobaltite_cobol::sources::locate_sql_include_file;
use cobaltite_cobol::util::eq_ignore_case;
use cobaltite_cobol::CobolProject;
use cobaltite_core::grammar::Grammars;
use cobaltite_core::sources::{line_endings, AsReplacing, LineSplitter, ListSource, Source, StackOfSources, Unseen};
use cobaltite_core::trees::Tree;
use cobaltite_core::{Data, Tag};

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
    grammars: Rc<Grammars>,
    grammar: &'static str,
    project: Rc<dyn CobolProject>,
    pending: VecDeque<Data>,
    handled: Vec<Rc<Tree>>,
    problems: Vec<String>,
}

impl SqlInclude {
    /// `grammar` names the grammar whose `execSqlIncludeStatement` rule is
    /// used.
    pub fn new(
        source: Box<dyn Source>,
        grammars: Rc<Grammars>,
        grammar: &'static str,
        project: Rc<dyn CobolProject>,
    ) -> SqlInclude {
        SqlInclude {
            source,
            unseen: Unseen::default(),
            grammars,
            grammar,
            project,
            pending: VecDeque::new(),
            handled: Vec::new(),
            problems: Vec::new(),
        }
    }

    /// All EXEC SQL INCLUDE statements which got handled, in syntax tree
    /// form.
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
                statement::parse_statement(&self.grammars, self.grammar, "execSqlIncludeStatement", &sql_include, true);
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
                if can_start_exec_here
                    && t.has_tag(Tag::PROGRAM_TEXT_AREA)
                    && (eq_ignore_case(t.text(), "exec") || eq_ignore_case(t.text(), "execute"))
                    && check_next_is_sql(line)
                    && check_next_is_include(line)
                {
                    return;
                }
                can_start_exec_here = statement::is_blank_text(t.text());
            }
            let d = line.pop_front().unwrap();
            self.pending.push_back(d);
        }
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
        let Some(include_file) = locate_sql_include_file(&text_name, file.as_deref(), self.project.copybook_paths())
        else {
            self.problems.push(format!("Missing SQL include file {}", text_name));
            return false;
        };

        if is_being_expanded(sql_include, &include_file) {
            self.problems.push(format!("Recursive inclusion of SQL include file {}", include_file.display()));
            return false;
        }

        let text = match cobaltite_core::util::read_source_file(&include_file) {
            Ok(text) => text,
            Err(_) => {
                self.problems.push(format!("IOException while opening SQL include file {}", include_file.display()));
                return false;
            }
        };

        let Some(replaced) = replaced(sql_include) else { return false };
        let Some(stack) = self.source.find_source::<StackOfSources>() else { return false };

        if !line.is_empty() {
            stack.push(Box::new(ListSource::new(line.drain(..))));
        }
        let splitter = LineSplitter::for_file(&include_file, &text, line_endings::choices())
            .with_column_rule(columns_for(&self.project, Some(&include_file)));
        stack.push(Box::new(AsReplacing::new(Box::new(splitter), replaced)));

        sql_include.set_applied();
        self.handled.push(sql_include.clone());
        true
    }
}

/// Is the first non-whitespace token after the EXEC (at index 0) SQL ?
fn check_next_is_sql(line: &Line) -> bool {
    for d in line.iter().skip(1) {
        let Data::Token(t) = d else { continue };
        if t.has_tag(Tag::PROGRAM_TEXT_AREA) {
            if t.has_tag(Tag::WHITESPACE) {
                continue;
            }
            return eq_ignore_case(t.text(), "sql");
        } else if !t.has_tag(Tag::WHITESPACE) {
            return false;
        }
    }
    false
}

/// Is the EXEC (at index 0) followed by SQL INCLUDE ?
fn check_next_is_include(line: &Line) -> bool {
    let mut found_sql = false;
    for d in line.iter().skip(1) {
        let Data::Token(t) = d else { continue };
        if t.has_tag(Tag::PROGRAM_TEXT_AREA) {
            if t.has_tag(Tag::WHITESPACE) {
                continue;
            }
            if !found_sql && eq_ignore_case(t.text(), "sql") {
                found_sql = true;
                continue;
            }
            return found_sql && eq_ignore_case(t.text(), "include");
        } else if !t.has_tag(Tag::WHITESPACE) {
            return false;
        }
    }
    false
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
