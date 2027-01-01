//! The data of the PM service and the one way to change it (DESIGN.md, section 3). No HTTP here.
//!
//! [`Store::change`] is the only function which changes anything. It writes the rows and one row of history in the same
//! transaction, and refuses to commit when a row was written which the history does not have.

mod agents;
pub mod backup;
pub mod board;
mod carry;
mod change;
pub mod chat;
pub mod charts;
mod checks;
mod claims;
mod delivery;
mod facts;
mod hidden;
mod history;
mod keep;
pub mod leads;
mod ledger;
pub mod machines;
mod members;
pub mod mentions;
mod names;
mod people;
mod permissions;
mod points;
pub mod programs;
mod read;
pub mod reports;
mod requests;
mod roles_check;
mod rows;
mod schema;
mod screens;
pub mod search;
#[allow(dead_code, reason = "the files of slice 1g use the rest of it")]
mod secrets;
mod spool;
mod sprint;
mod store;
mod switch;
mod templates;
mod times;
mod wake;
mod words;
mod work;
pub mod workflow;

pub use agents::{Agent, Agents, Sign, sign};
pub use carry::{Renewed, renew};
pub use checks::{Checks, Places, Proof};
pub use hidden::Hidden;
pub use history::{Tables, dump, replay};
pub use keep::Kept;
pub use ledger::{Export, MARK, Pass, Snapshot};
pub use permissions::{Permission, Roles, Scope};
pub use read::{ItemFilter, Reader, STANDS};
pub use schema::{TABLES, Table};
pub use screens::{BacklogQuestion, BoardQuestion};
pub use spool::{LastRun, Spool, is_script};
pub use store::{Config, Store, send};
pub use switch::Given;
pub use templates::{Finish, Template};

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
