//! COBOL support for Koopa, ported from `koopa.cobol` (Java).
//!
//! This crate holds the parser-independent parts: the COBOL token sources
//! (source formats, program areas, continuation lines, ...), file and word
//! configuration, and copybook lookup. Anything which needs a grammar is
//! abstracted behind a hook (see [`sources::compiler_directives`]).

pub mod copybooks;
pub mod files;
pub mod project;
pub mod projects;
pub mod sources;
pub mod util;
pub mod words;

pub use copybooks::{is_built_in, library_folders, locate_in_library, locate_in_order, next_to_the_program, CopybookLocator, Copybooks, DefaultCopybookLocator, Extensions, FirstFolder, IsCopybookNamed, Later, LibraryFolder, NameCase, PathsOrder};
pub use files::{CobolFiles, CobolFilesConfig};
pub use project::{CobolProject, CopybookPaths, ParserKind};
pub use projects::{BasicCobolProject, StandardCobolProject};
pub use sources::SourceFormat;
pub use util::{column_rule, TabStops};
pub use words::{CobolWords, CobolWordsConfig};
