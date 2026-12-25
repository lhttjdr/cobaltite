//! Preprocessing (`koopa.cobol.parser.preprocessing` and the preprocessing
//! sources of `koopa.cobol.sources`): COPY, REPLACE and EXEC SQL INCLUDE
//! statements, and the replacing phrases they define.

pub(crate) mod basis;
mod copy_include;
mod replace;
pub mod replacing;
mod sql_include;
mod statement;

pub use basis::BasisFindings;
pub use copy_include::CopyInclude;
pub use replace::Replace;
pub use sql_include::SqlInclude;
