//! Standard [`CobolProject`](crate::CobolProject) implementations
//! (`koopa.cobol.projects`).

mod basic;
mod standard;

pub use basic::BasicCobolProject;
pub use standard::StandardCobolProject;

/// `koopa.cobol.projects.IsCopybookNamed` is identical to the one in
/// `koopa.cobol.copybooks`.
pub use crate::copybooks::IsCopybookNamed;
