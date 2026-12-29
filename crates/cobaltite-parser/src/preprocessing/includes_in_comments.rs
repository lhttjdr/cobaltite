//! `++INCLUDE` in a comment line of a source which is read without preprocessing.

use std::any::Any;

use cobaltite_core::data::NodeName;
use cobaltite_core::sources::{Source, Unseen};
use cobaltite_core::trees::Tree;
use cobaltite_core::{Data, Tag};
use cobaltite_grammars::dialects::{as_directive, Dialect, WordDirectives};
use std::rc::Rc;

/// The `++INCLUDE` in a comment line which PANVALET"2" with PANVALET-INCLUDES-IN-COMMENTS, its default, takes
/// (GUID-5E14B067).
pub(super) struct IncludeInComment {
    /// The directive which it is, for the tree of the program.
    pub directive: Rc<Tree>,
    /// The part of it which gets applied.
    pub include: Rc<Tree>,
    /// Where it begins: the pages have it in column 8.
    pub column: usize,
}

/// A comment line has its text from column 8 on in one token. The Language References have
/// ++INCLUDE begin in column 8 (HRLHLHCOMP0I of Visual COBOL 11.0, HETE0En8QamYlmViTKEfDA of 12.0;
/// lrcomp of Object COBOL 4.1 and Mainframe Express 2.5), the pages of PANVALET in area A or B
/// (HRCDRHCDIR93, J4cMXaAKOg3eOwXUuYa1dg of 12.0; cyadir of Object COBOL 4.1): column 8 is
/// taken, another column of the comment is refused.
pub(super) fn include_in_comment(d: &Data, w: &WordDirectives) -> Option<IncludeInComment> {
    let Data::Token(t) = d else { return None };
    if w.panvalet != Some(2) || w.no_panvalet_in_comments || !t.has_tag(Tag::COMMENT) || t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.start().column() != 8 {
        return None;
    }
    let text = t.text();
    let trimmed = text.trim_start();
    if !trimmed.strip_prefix("++INCLUDE").is_some_and(|r| r.starts_with([' ', '\t'])) {
        return None;
    }
    let column = 8 + text.len() - trimmed.len();
    let node = |name: &'static str| Tree::new(Data::Start(NodeName::new("Directives", name)));
    let (include, mf, directive) = (node("include"), node("mf"), node("directive"));
    include.add_child(Tree::new(Data::Token(t.clone())));
    mf.add_child(include.clone());
    directive.add_child(mf);
    Some(IncludeInComment { directive, include, column })
}

/// Makes the directive of such a comment line, which is not applied, so that the program is refused as one with
/// `++INCLUDE` in a line of program text (HRCDRHCDIR93). The directives in the source count from their line on, as in
/// `CopyInclude`, which does this with preprocessing.
pub struct IncludesInComments {
    source: Box<dyn Source>,
    unseen: Unseen,
    dialect: Dialect,
}

impl IncludesInComments {
    pub fn new(source: Box<dyn Source>, dialect: Dialect) -> IncludesInComments {
        IncludesInComments { source, unseen: Unseen::default(), dialect }
    }
}

impl Source for IncludesInComments {
    fn next(&mut self) -> Option<Data> {
        if let Some(d) = self.unseen.pop() {
            return Some(d);
        }
        let d = self.source.next()?;
        if let Data::Tree(t) = &d {
            if let Some(directive) = as_directive(t).filter(|_| self.dialect.follows_directives_in_source()) {
                self.dialect = self.dialect.with_directives([directive]);
            }
        }
        let found = self.dialect.directives_of_libraries().and_then(|w| include_in_comment(&d, &w));
        Some(found.map_or(d, |f| Data::Tree(f.directive)))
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
