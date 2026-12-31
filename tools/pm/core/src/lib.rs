//! The data of the PM service and the one way to change it (DESIGN.md, section 3). No HTTP here.
//!
//! [`Store::change`] is the only function which changes anything. It writes the rows and one row of history in the same
//! transaction, and refuses to commit when a row was written which the history does not have.

mod history;
mod names;
mod read;
mod requests;
mod rows;
mod schema;
mod store;

pub use history::{Tables, dump, replay};
pub use read::{ItemFilter, Reader};
pub use schema::{TABLES, Table};
pub use store::Store;

use pm_api::{Code, Refusal};

pub type Result<T> = std::result::Result<T, Refusal>;

/// A failure of the database or a defect here: nothing was changed.
pub(crate) fn internal(error: impl std::fmt::Display) -> Refusal {
    Refusal::new(
        Code::Internal,
        format!("The service failed, nothing was changed: {error}"),
    )
}

pub(crate) fn bad(message: impl Into<String>) -> Refusal {
    Refusal::new(Code::BadRequest, message)
}
