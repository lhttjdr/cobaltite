//! The COBOL parser, ported from `koopa.cobol.parser` (Java).
//!
//! * [`CobolParser`] parses files or text with a [`ParserConfig`] (or any
//!   [`cobaltite_cobol::CobolProject`]) into [`ParseResults`]: validity, the
//!   syntax tree, errors and warnings, metrics.
//! * [`tokens::cobol_tokens`] is the token pipeline (`CobolTokens`),
//!   including preprocessing.
//! * [`preprocessing`] holds the COPY, REPLACE and EXEC SQL INCLUDE sources
//!   and the replacing phrases.
//!
//! Everything is single threaded (trees and tokens are reference counted);
//! use one parser per thread.

pub mod bad_bytes;
pub mod detect;
pub mod parser;
pub mod preprocessing;
pub mod tokens;

pub use cobaltite_cobol::{SourceFormat, TabStops};
pub use cobaltite_grammars::dialects::{CodeTarget, Dialect, Directives, Words, DIALECTS};
pub use parser::{CobolParser, ConfigError, KeptParse, LineCounts, Message, ParseResults, ParserConfig, Branches, Platforms};
pub use preprocessing::{Problem, ProblemPlace};
