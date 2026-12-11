//! Detecting compiler directives, source format and source listing
//! statements, and applying source format switches
//! (`koopa.cobol.sources.CompilerDirectives`).
//!
//! The Java class parses each line with `DirectivesGrammar`. That parse is
//! abstracted here as a [`DirectiveParser`] hook, which the parser layer
//! provides.

use std::any::Any;
use std::collections::VecDeque;
use std::rc::Rc;

use koopa_core::sources::{Source, Unseen};
use koopa_core::trees::Tree;
use koopa_core::{Data, Tag};

use super::{get_line, SourceFormat};

/// Tries to parse a compiler directive from a single source line.
///
/// It receives the raw line (as read from the source: line tokens and the
/// END_OF_LINE token, untagged by this stage) and the currently active
/// source format. It should return the directive's tree on success, `None`
/// otherwise.
///
/// The Java implementation does this as follows: it feeds the line through
/// `TagAll(format, PROGRAM_TEXT_AREA)` and `TokenSeparator`, then runs
/// `DirectivesGrammar.directive()` on the result with a `KoopaTreeBuilder`,
/// returning the built tree if the rule accepts. The returned tree is
/// inspected by name for `iso/instruction/source/format`,
/// `mf/set/sourceformat/parameter` and `listing`.
pub type DirectiveParser = Box<dyn FnMut(&[Data], SourceFormat) -> Option<Rc<Tree>>>;

/// A [`DirectiveParser`] which never finds a directive.
pub fn no_directives() -> DirectiveParser {
    Box::new(|_: &[Data], _: SourceFormat| None)
}

pub struct CompilerDirectives {
    source: Box<dyn Source>,
    unseen: Unseen,
    parser: DirectiveParser,
    format: SourceFormat,
    pending: VecDeque<Data>,
    handled: Vec<Rc<Tree>>,
}

impl CompilerDirectives {
    pub fn new(source: Box<dyn Source>, initial_format: SourceFormat, parser: DirectiveParser) -> CompilerDirectives {
        CompilerDirectives {
            source,
            unseen: Unseen::default(),
            parser,
            format: initial_format,
            pending: VecDeque::new(),
            handled: Vec::new(),
        }
    }

    /// The currently active source format.
    pub fn format(&self) -> SourceFormat {
        self.format
    }

    /// All directives found so far.
    pub fn handled_directives(&self) -> &[Rc<Tree>] {
        &self.handled
    }

    fn nxt1(&mut self) -> Option<Data> {
        if let Some(d) = self.pending.pop_front() {
            return Some(d);
        }

        // Grab a line from the source.
        let line: Vec<Data> = get_line(self.source.as_mut())?.into();

        // Check if it contains a compiler directive.
        let tagged = match (self.parser)(&line, self.format) {
            // If not, mark it all with the current active source format.
            None => {
                let format = self.format;
                self.tagged(line, format, &[])
            }
            // If so, handle it.
            Some(directive) => self.handle_compiler_directive(directive, line),
        };

        self.pending.extend(tagged);
        self.pending.pop_front()
    }

    fn handle_compiler_directive(&mut self, directive: Rc<Tree>, line: Vec<Data>) -> Vec<Data> {
        self.handled.push(directive.clone());

        if let Some(iso_source_format) = directive.descendant(&["iso", "instruction", "source", "format"]) {
            let value = iso_source_format.all_text().to_uppercase();
            return match SourceFormat::from_name(&value) {
                Some(declared) => self.source_format_directive(line, declared),
                None => self.compiler_directive(line),
            };
        }

        if let Some(mf_set) = directive.descendant(&["mf", "set"]) {
            let mut new_format = None;
            for t in mf_set.children_named("sourceformat") {
                let raw = t.child_named("parameter").map(|p| p.all_text()).unwrap_or_default();
                // Strip the surrounding quotes.
                let chars: Vec<char> = raw.chars().collect();
                let value: String = if chars.len() >= 2 {
                    chars[1..chars.len() - 1].iter().collect::<String>().to_uppercase()
                } else {
                    String::new()
                };
                if let Some(declared) = SourceFormat::from_name(&value) {
                    new_format = Some(declared);
                }
            }
            return match new_format {
                Some(f) => self.source_format_directive(line, f),
                None => self.compiler_directive(line),
            };
        }

        if directive.has_child("listing") {
            return self.source_listing_directive(line);
        }

        self.compiler_directive(line)
    }

    fn source_format_directive(&mut self, line: Vec<Data>, new_format: SourceFormat) -> Vec<Data> {
        self.tagged(line, new_format, &[Tag::COMPILER_DIRECTIVE, Tag::SOURCE_FORMAT_DIRECTIVE])
    }

    fn compiler_directive(&mut self, line: Vec<Data>) -> Vec<Data> {
        let format = self.format;
        self.tagged(line, format, &[Tag::COMPILER_DIRECTIVE])
    }

    fn source_listing_directive(&mut self, line: Vec<Data>) -> Vec<Data> {
        let format = self.format;
        self.tagged(line, format, &[Tag::COMPILER_DIRECTIVE, Tag::SOURCE_LISTING_DIRECTIVE])
    }

    /// Tags the line's tokens with the current format (and the given tags),
    /// except for the END_OF_LINE, which gets the new format. Then switches
    /// to the new format.
    fn tagged(&mut self, data: Vec<Data>, new_format: SourceFormat, tags: &[Tag]) -> Vec<Data> {
        let current = self.format.tag();
        let tagged = data
            .into_iter()
            .map(|d| match d {
                Data::Token(t) => {
                    if t.has_tag(Tag::END_OF_LINE) {
                        Data::Token(t.with_tags(&[new_format.tag()]))
                    } else {
                        Data::Token(t.with_tags(&[current]).with_tags(tags))
                    }
                }
                other => other,
            })
            .collect();
        self.format = new_format;
        tagged
    }
}

impl Source for CompilerDirectives {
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
