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

use super::copy_include::{is_being_expanded, not_read, replaced};
use super::statement::{self, Line};
use super::{Problem, ProblemPlace};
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
    /// See [`SqlInclude::inclusions`].
    inclusions: Vec<Rc<Tree>>,
    /// What the statements use of the syntax of some dialects, for strict mode.
    dialect_uses: Vec<DialectUse>,
    problems: Vec<Problem>,
    /// The bytes of the members which are no character of the encoding.
    bad_bytes: crate::bad_bytes::MemberBytes,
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
            inclusions: Vec::new(),
            dialect_uses: Vec::new(),
            problems: Vec::new(),
            bad_bytes: Default::default(),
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

    /// Each statement which was parsed, done or not ([`Tree::is_applied`]), in the order of the text: one which was not done stays in the
    /// text, where the grammar can have no place for it (design/graph-inclusions.md).
    pub fn inclusions(&self) -> &[Rc<Tree>] {
        &self.inclusions
    }

    /// Problems met while expanding statements (e.g. missing files).
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// The codes of the characters of the members read which the encoding has more than one code for,
    /// and of the other files whose codes it shares ([`Self::with_codes`]).
    pub fn source_bytes(&self) -> cobaltite_core::sources::SourceBytes {
        self.bad_bytes.codes.borrow().clone()
    }

    /// Notes the codes of the members it reads in these, which the other stages of the parse share
    /// ([`crate::tokens::cobol_tokens_with_codes`]).
    pub fn with_codes(mut self, codes: crate::bad_bytes::SharedCodes) -> Self {
        self.bad_bytes.codes = codes;
        self
    }

    /// The bytes of the members which are no character of the encoding, each with the token of its
    /// U+FFFD ([`crate::bad_bytes`]); each file once.
    pub fn bad_bytes(&self) -> &[(Option<cobaltite_core::TokenRef>, String)] {
        &self.bad_bytes.found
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
            self.inclusions.extend(tree.clone());
            let handled = match &tree {
                Some(tree) => self.handle_sql_include_statement(tree, &mut line),
                None => {
                    self.problems.push(Problem::of_data(format!("Could not parse {}", statement::text(&sql_include)), &sql_include));
                    false
                }
            };
            if !handled {
                self.pending.extend(sql_include);
                statement::unshift_all(self.source.as_mut(), line);
                return self.pending.pop_front();
            }
            // On success the statement is replaced by the included file.
            self.note_a_debugging_line();
        }
    }

    /// Marks the indicator of a debugging line on which the statement which was carried out stood, among what came of the line before it: the
    /// statement leaves no node, and it has to be known that the line was text (design/debugging-lines.md, "What was read wrongly is told").
    /// Not for RM/COBOL.
    fn note_a_debugging_line(&mut self) {
        if !super::debugging::column_8_counts(self.dialect) {
            return;
        }
        for d in self.pending.iter_mut() {
            if let Data::Token(t) = d {
                if t.has_tag(Tag::INDICATOR_AREA) && t.text().ends_with(['D', 'd']) {
                    *t = t.with_tags(&[Tag::INCLUDED_HERE]);
                }
            }
        }
    }

    fn anything_up_to_exec_sql_include_becomes_pending(&mut self, line: &mut Line) {
        let mut can_start_exec_here = true;
        while let Some(d) = line.front() {
            if let Data::Token(t) = d {
                let is_exec = t.has_tag(Tag::PROGRAM_TEXT_AREA) && (eq_ignore_case(t.text(), "exec") || eq_ignore_case(t.text(), "execute"));
                let is_start = statement::can_start_after(t, super::debugging::column_8_counts(self.dialect));
                if can_start_exec_here && is_exec && self.is_sql_include(line) {
                    return;
                }
                can_start_exec_here = is_start;
            }
            let d = line.pop_front().unwrap();
            // COPYEXT, which changes the order of the extensions after it.
            if let (Data::Tree(t), Some(dialect)) = (&d, self.dialect) {
                if let Some(directive) = as_directive(t).filter(|_| dialect.follows_directives_in_source()) {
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
        let at = || sql_include.start_position().as_ref().and_then(ProblemPlace::of);
        let Some(text_name) = statement::all_text_of(sql_include, "sqlIncludeTextName") else { return false };
        let text_name = statement::unquote(&text_name).to_string();

        let file = self.current_file();
        let extensions = self.dialect.map_or_else(Default::default, |d| d.sql_include_extensions());
        let first = self.dialect.map_or_else(Default::default, |d| d.sql_include_first_folder());
        let later = self.dialect.map_or_else(Default::default, |d| d.sql_include_later(self.project.cobcpy()));
        let working = self.project.working_folder();
        let levels = include_levels(self.project.sql_include_folders(), working.as_deref());
        let paths = search_paths(&levels, self.project.copybook_paths(), false);
        let include_file = match locate_sql_include_in_order(&text_name, file.as_deref(), first, working.as_deref(), paths.as_deref(), &extensions, &later) {
            Ok(found) => found,
            Err(why) => {
                self.problems.push(Problem::new(format!("EXEC SQL INCLUDE {text_name}: {why}"), at()));
                return false;
            }
        };
        // INCLUDE= at more than one level (a configuration, the command line): the guides order the
        // folders of the command line ("first in the current directory, then in the directory named by
        // path1, then ... path2", 19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4), and an option of
        // the command line overrides that of a configuration (14.3.1), but no page tells whether the
        // folders of the command line add to those of the configuration or replace them. Taken where
        // all three readings give the same file: added, lower level first or higher level first, and
        // replaced, with only the folders of the highest level. An error in one of them is no agreement.
        // Files which are the same member ([`same_member`]) are no difference: the system configuration
        // file of Oracle may name the directory of the standard files, which the built-in ones stand for.
        if levels.iter().filter(|l| !l.is_empty()).count() > 1 {
            let copybooks = self.project.copybook_paths();
            let highest: Vec<Vec<PathBuf>> = levels.iter().rev().find(|l| !l.is_empty()).cloned().into_iter().collect();
            let readings = [("added, the higher level first", search_paths(&levels, copybooks, true)), ("replaced by the highest level", search_paths(&highest, copybooks, false))];
            for (reading, other) in readings {
                let also = locate_sql_include_in_order(&text_name, file.as_deref(), first, working.as_deref(), other.as_deref(), &extensions, &later);
                let shown = |found: &Option<PathBuf>| found.as_ref().map_or_else(|| "not found".to_string(), |f| format!("{}", f.display()));
                let differs = match &also {
                    Ok(also) if *also == include_file => None,
                    Ok(Some(also)) if include_file.as_deref().is_some_and(|f| same_member(f, also)) => None,
                    Ok(also) => Some(shown(also)),
                    Err(why) => Some(why.clone()),
                };
                if let Some(also) = differs {
                    self.problems.push(Problem::new(format!(
                        "not supported: EXEC SQL INCLUDE {text_name}, which with INCLUDE= at more than one level is {} with the folders added, the lower level first, and {also} with them {reading}, as no page tells whether the folders of INCLUDE= of the command line add to those of a configuration or replace them (Pro*COBOL Programmer's Guide 19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4; 14.3.1): give the folders at one level",
                        shown(&include_file)
                    ), at()));
                    return false;
                }
            }
        }
        // Where the dialect does not look next to the program but a file of the name is there: the
        // folders which were looked in, why that file is not taken, and how to get it.
        let beside = || -> Option<String> {
            if first == FirstFolder::OfSource {
                return None;
            }
            let paths = paths.as_deref();
            let beside = locate_sql_include_in_order(&text_name, file.as_deref(), FirstFolder::OfSource, None, paths, &extensions, &Default::default()).ok()??;
            if beside.parent() != file.as_deref().and_then(std::path::Path::parent) {
                return None;
            }
            let why = self.dialect?.working_folder_why(true);
            Some(next_to_the_program(&beside, first, working.as_deref(), paths.unwrap_or_default(), why))
        };
        let Some(include_file) = include_file else {
            let hint = beside().unwrap_or_default();
            let is_known = ["SQLCA", "SQLDA"].iter().any(|name| text_name.eq_ignore_ascii_case(name));
            self.problems.push(Problem { is_known, ..Problem::new(format!("Missing SQL include file {text_name}{hint}"), at()) });
            return false;
        };
        // A built-in one stands in for that of the project, which the dialect does not look for there.
        if is_built_in(&include_file) {
            if let Some(hint) = beside() {
                self.problems.push(Problem::new(format!("EXEC SQL INCLUDE {text_name}: the built-in {} is taken{hint}", include_file.display()), at()));
            }
        }

        if is_being_expanded(sql_include, &include_file) {
            self.problems.push(Problem::new(format!("Recursive inclusion of SQL include file {}", include_file.display()), at()));
            return false;
        }

        let text = match self.bad_bytes.read(&include_file, self.cuts_ctrl_z, &self.project, self.dialect) {
            Ok(text) => text,
            Err(why) => {
                self.problems.push(Problem::new(not_read("SQL include file", &include_file, &why), at()));
                return false;
            }
        };

        let Some(replaced) = replaced(sql_include) else { return false };
        // Pro*COBOL copies the member in itself, so it reads its text (Replaced::by_precompiler).
        let replaced = Replaced::of_precompiler(replaced.start.clone(), replaced.end.clone(), replaced.context.clone());
        statement::before_copybook(self.source.as_mut(), line);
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
        sql_include.set_copybook(&include_file);
        self.handled.push(sql_include.clone());
        true
    }
}

/// Whether two files give the same text to the program: they have the same bytes, or both are standard ones
/// ([`is_standard`]) and one of them is built-in. Two folders `precomp/public`, as those of two releases, can
/// have other files of one name.
fn same_member(a: &std::path::Path, b: &std::path::Path) -> bool {
    if is_built_in(a) || is_built_in(b) {
        return is_standard(a) && is_standard(b);
    }
    [a, b].into_iter().for_each(cobaltite_core::inputs::file);
    matches!((std::fs::read(a), std::fs::read(b)), (Ok(a), Ok(b)) if a == b)
}

/// Whether `file` is one of "the directory for standard INCLUDE files" (2.3.3.2, GUID-29FE45D4), here
/// `precomp/public`, which has the files Oracle provides and which `pcbcfg.cfg` names in INCLUDE= (Getting
/// Started for Windows 10.2, 2-2), or a built-in one, which stands for it.
fn is_standard(file: &std::path::Path) -> bool {
    let mut folders = file.ancestors().skip(1).map(|f| f.file_name().unwrap_or_default());
    is_built_in(file) || (folders.next().is_some_and(|f| f.eq_ignore_ascii_case("public")) && folders.next().is_some_and(|f| f.eq_ignore_ascii_case("precomp")))
}

/// The folders of INCLUDE= by level ([`cobaltite_cobol::CobolProject::sql_include_folders`]), a
/// relative one in `working`, the folder which the precompiler would have as its current one: the
/// path "is system specific" (2.3.3.2, GUID-29FE45D4), and on the systems with directories a relative
/// path is of the current directory.
fn include_levels(levels: &[Vec<PathBuf>], working: Option<&std::path::Path>) -> Vec<Vec<PathBuf>> {
    let resolve = |p: &PathBuf| match working {
        Some(w) if p.is_relative() => w.join(p),
        _ => p.clone(),
    };
    levels.iter().map(|l| l.iter().map(resolve).collect()).collect()
}

/// Where EXEC SQL INCLUDE looks after the current folder: the folders of INCLUDE=, by level (the
/// highest first where `reversed`), then the copybook paths, which end with the folders of the
/// standard files (SQLCA, ORACA), "the directory for standard INCLUDE files", searched last
/// (19c, 14.7.24, GUID-FEDE115B). `None` where there are neither.
fn search_paths(levels: &[Vec<PathBuf>], copybook_paths: Option<&[PathBuf]>, reversed: bool) -> Option<Vec<PathBuf>> {
    let mut out: Vec<PathBuf> = Vec::new();
    let ordered: Vec<&Vec<PathBuf>> = if reversed { levels.iter().rev().collect() } else { levels.iter().collect() };
    out.extend(ordered.into_iter().flatten().cloned());
    if out.is_empty() {
        return copybook_paths.map(<[PathBuf]>::to_vec);
    }
    out.extend(copybook_paths.unwrap_or_default().iter().cloned());
    Some(out)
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
