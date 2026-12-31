//! `koopa.cobol.sources.Replace`: detects REPLACE statements.

use std::any::Any;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::ReplacementData;
use cobaltite_cobol::util::eq_ignore_case;
use cobaltite_core::data::DialectUse;
use cobaltite_core::grammar::Grammars;
use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::trees::Tree;
use cobaltite_grammars::dialects::OperandRules;
use cobaltite_core::{Data, Tag};

use cobaltite_cobol::sources::Places;
use super::replacing::{all_phrases_from, refused_operand, PhrasesOf};
use super::statement::{self, Block, Line};
use super::Problem;

/// Detects REPLACE statements in the token stream. Each one is passed on as
/// a [`Data::Tree`], followed by the in-band [`ReplacementData`] which a
/// downstream [`cobaltite_cobol::sources::Replacing`] applies.
pub struct Replace {
    source: Box<dyn Source>,
    unseen: Unseen,
    grammars: Arc<Grammars>,
    grammar: &'static str,
    debugging_lines: bool,
    column_8: bool,
    /// The codes of the files of the parse, which its phrases compare ([`crate::bad_bytes::SharedCodes`]).
    codes: crate::bad_bytes::SharedCodes,
    pending: VecDeque<Data>,
    handled: Vec<Rc<Tree>>,
    /// What the statements use of the syntax of some dialects, for strict mode.
    dialect_uses: Vec<DialectUse>,
    problems: Vec<Problem>,
    /// Where a block is, in which REPLACE is a word of its own: CREATE OR REPLACE, the function, or REPLACE of DL/I.
    block: Block,
    /// Where comment-entries are, in which REPLACE is a word of the comment, and where programs end.
    places: Places,
    /// Whether REPLACE ends with the separately compiled program (HRLHLHCOMP03), see [`Replace::ending_with_unit`].
    ends_with_unit: bool,
    /// See [`cobaltite_cobol::sources::Replacing::with_words_of_micro_focus`].
    words_of_micro_focus: bool,
    /// Whose rules about the operands count.
    operand_rules: Option<OperandRules>,
}

impl Replace {
    /// `grammar` names the grammar whose `replaceStatement` rule is used.
    /// `debugging_lines` tells whether the words of these count in the text to
    /// replace.
    pub fn new(source: Box<dyn Source>, grammars: Arc<Grammars>, grammar: &'static str, debugging_lines: bool) -> Replace {
        Replace {
            source,
            unseen: Unseen::default(),
            grammars,
            grammar,
            debugging_lines,
            codes: Default::default(),
            pending: VecDeque::new(),
            handled: Vec::new(),
            dialect_uses: Vec::new(),
            problems: Vec::new(),
            block: Block::default(),
            places: Places::default(),
            ends_with_unit: false,
            words_of_micro_focus: false,
            operand_rules: None,
            column_8: true,
        }
    }

    /// Whether REPLACE can begin in column 8 of a debugging line.
    pub fn with_column_8(self, column_8: bool) -> Replace {
        Replace { column_8, ..self }
    }

    /// With the rules of Micro Focus for text-words.
    pub fn of_micro_focus(self, words_of_micro_focus: bool) -> Replace {
        Replace { words_of_micro_focus, ..self }
    }

    /// Whether REPLACE holds until the end of the separately compiled program, and not of the source
    /// ([`cobaltite_grammars::dialects::Dialect::replace_ends_with_unit`]).
    pub fn ending_with_unit(self, ends_with_unit: bool) -> Replace {
        Replace { ends_with_unit, ..self }
    }

    /// Whose rules about the operands count.
    pub fn with_operand_rules(self, operand_rules: Option<OperandRules>) -> Replace {
        Replace { operand_rules, ..self }
    }

    /// The codes of the files of the parse, which its phrases compare.
    pub fn with_codes(self, codes: crate::bad_bytes::SharedCodes) -> Replace {
        Replace { codes, ..self }
    }

    /// REPLACE statements which could not be handled.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// All REPLACE statements which got handled, in syntax tree form.
    /// What the statements which were parsed use of the syntax of some dialects.
    pub fn dialect_uses(&self) -> &[DialectUse] {
        &self.dialect_uses
    }

    pub fn handled_directives(&self) -> &[Rc<Tree>] {
        &self.handled
    }

    fn nxt1(&mut self) -> Option<Data> {
        loop {
            if let Some(d) = self.pending.pop_front() {
                return Some(d);
            }

            let mut line = statement::get_line(self.source.as_mut())?;
            self.anything_up_to_replace_becomes_pending(&mut line);

            if line.is_empty() {
                return self.pending.pop_front();
            }

            let Some(replace_statement) = statement::get_dotted_statement(self.source.as_mut(), &mut line, true) else {
                self.pending.extend(line);
                return self.pending.pop_front();
            };

            let replace =
                statement::parse_statement(&self.grammars, self.grammar, "replaceStatement", &replace_statement, false, &mut self.dialect_uses);
            // An operand which the dialect does not allow.
            let refused = replace.as_ref().zip(self.operand_rules).and_then(|(r, rules)| refused_operand(&statement::replacement_instructions(r), PhrasesOf::Replace, rules));
            let handled = refused.is_none() && replace.is_some_and(|r| self.handle_replace_statement(r));
            if !handled {
                // (Java dropped the statement.)
                let why = refused.map_or_else(|| format!("Could not parse {}", statement::text(&replace_statement)), |why| format!("not supported: REPLACE {why}"));
                self.problems.push(Problem::of_data(why, &replace_statement));
                self.pending.extend(replace_statement);
            }
            // What stands behind it is read as a line of its own, whether it is done or not.
            self.places.begins_line();
            self.block.begins_line();
            statement::unshift_all(self.source.as_mut(), line);
        }
    }

    fn anything_up_to_replace_becomes_pending(&mut self, line: &mut Line) {
        // "A REPLACE statement shall be preceded by a space except when it
        // is the first statement in a compilation group."
        let mut can_start_replace_here = true;
        while let Some(d) = line.front() {
            if let Data::Token(t) = d {
                let in_comment_entry = self.places.in_comment_entry(t);
                if can_start_replace_here && !in_comment_entry && !self.block.inside && t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && eq_ignore_case(t.text(), "replace") && statement::is_space(line, 1) {
                    return;
                }
                can_start_replace_here = statement::can_start_after(t, self.column_8);
                self.block.see(t);
            }
            let d = line.pop_front().unwrap();
            let mut ended = false;
            if let Data::Token(t) = &d {
                self.places.see(t);
                ended = self.places.unit_ended();
            }
            self.pending.push_back(d);
            // REPLACE holds until the next one, or the end of the compilation unit (HRLHLHCOMP03), where the dialect has it so.
            if ended && self.ends_with_unit && !self.handled.is_empty() {
                self.pending.push_back(Data::from(ReplacementData::new(false, true, Rc::new(Vec::new()))));
            }
        }
    }

    fn handle_replace_statement(&mut self, replace: Rc<Tree>) -> bool {
        let data = if replace.has_child("off") {
            let last = replace.descendant(&["off", "last"]).is_some();
            ReplacementData::new(false, !last, Rc::new(Vec::new()))
        } else if replace.has_child("replacing") {
            let also = replace.descendant(&["replacing", "also"]).is_some();
            let instructions = statement::replacement_instructions(&replace);
            ReplacementData::new(true, !also, all_phrases_from(&instructions, self.debugging_lines, &self.codes, self.words_of_micro_focus)).of_statement(replace.clone())
        } else {
            // Something strange is afoot, like someone messing with the
            // grammar.
            return false;
        };
        replace.set_applied();
        self.pending.push_back(Data::Tree(replace.clone()));
        self.pending.push_back(Data::from(data));
        self.handled.push(replace);
        true
    }
}

impl Source for Replace {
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
