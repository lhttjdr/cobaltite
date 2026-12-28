//! Frontend-facing API for Cobaltite GUIs.
//!
//! This crate defines the JSON-serializable data model that a GUI (the Tauri
//! app in `apps/cobaltite-gui`) exchanges with a parsing backend, plus the
//! [`Backend`] trait that such a backend implements. A [`MockBackend`] is
//! provided so that GUIs can be developed before the real parser is ready.
//!
//! Conventions:
//! - All `start`/`end` offsets are **char offsets** (Unicode scalar values)
//!   into [`ParseResult::text`], half-open (`start..end`). The frontend is
//!   responsible for converting to UTF-16 if its editor needs that.
//! - Lines and columns are 1-based.
//! - Field names are serialized in `snake_case`; enums use lowercase tags.

mod backend;
mod mock;
mod types;

pub use backend::{Backend, CancelFlag, ClassSources, CLASS_SOURCES, PREPROCESSING_PROBLEMS};
pub use mock::MockBackend;
pub use types::*;
