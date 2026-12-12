//! The COBOL parser, ported from `koopa.cobol.parser` (Java).
//!
//! * [`CobolParser`] parses files or text with a [`ParserConfig`] (or any
//!   [`koopa_cobol::CobolProject`]) into [`ParseResults`]: validity, the
//!   syntax tree, errors and warnings, metrics.
//! * [`tokens::cobol_tokens`] is the token pipeline (`CobolTokens`),
//!   including preprocessing.
//! * [`preprocessing`] holds the COPY, REPLACE and EXEC SQL INCLUDE sources
//!   and the replacing phrases.
//!
//! Everything is single threaded (trees and tokens are reference counted);
//! use one parser per thread.

pub mod parser;
pub mod preprocessing;
pub mod tokens;

pub use koopa_cobol::{SourceFormat, TabStops};
pub use koopa_grammars::dialects::{Dialect, DIALECTS};
pub use parser::{CobolParser, ConfigError, LineCounts, Message, ParseResults, ParserConfig};
