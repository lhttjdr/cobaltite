//! The ledger of files, `.claude/ledger`: taking it over, following it while it still rules, and writing it back
//! (DESIGN.md, section 11).

mod apply;
mod export;
mod gates;
mod model;
mod parse;
mod snapshot;

pub use apply::Pass;
pub(crate) use apply::{pass, read};
pub use export::Export;
pub(crate) use export::{commit, foreign, write_all, write_changed};
pub use snapshot::Snapshot;

use crate::rows::Tx;
use crate::{Result, bad};
use pm_api::{Code, Refusal, Request};
use serde_json::json;

/// Do the files rule?
pub(crate) fn mirrors(tx: &Tx<'_>) -> Result<bool> {
    let row = tx.query(
        "SELECT text FROM setting WHERE name = 'mode' ORDER BY version DESC LIMIT 1",
        &[],
    )?;
    Ok(row.first().is_some_and(|r| r["text"] == json!("mirror")))
}

/// In mirror mode only what belongs to the service is changed by requests: the team, settings, goals and results.
pub(crate) fn may_change(tx: &Tx<'_>, request: &Request) -> Result<()> {
    let of_service = matches!(
        request,
        Request::LoadRoles { .. }
            | Request::LoadTemplate { .. }
            | Request::LoadWords { .. }
            | Request::SetMode { .. }
            | Request::Hello { .. }
            | Request::NewUser { .. }
            | Request::RetireUser { .. }
            | Request::ActivateUser { .. }
            | Request::SetGoal { .. }
            | Request::SetReached { .. }
    );
    if of_service || !mirrors(tx)? {
        return Ok(());
    }
    Err(Refusal::new(
        Code::Mirror,
        "The files of .claude/ledger still rule, and this service only follows them: change the file, as before.",
    ))
}

/// `T0001` to `T9999…`
pub(crate) fn is_task(id: &str) -> bool {
    id.strip_prefix('T')
        .is_some_and(|n| n.len() >= 4 && n.bytes().all(|b| b.is_ascii_digit()))
}

pub(crate) fn io(error: std::io::Error) -> Refusal {
    bad(format!("The ledger cannot be read: {error}"))
}
