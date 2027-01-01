//! The ledger of files, `.claude/ledger`: taking it over, following it while it still rules, and writing it back
//! (DESIGN.md, section 11).

mod apply;
mod export;
pub(crate) mod gates;
mod model;
mod parse;
mod side;
mod snapshot;

pub(crate) use model::state as known_state;
pub(crate) use parse::{IssueFile, TimeLine, sessions, unquoted};

pub use apply::Pass;
pub(crate) use apply::{pass, read};
pub use export::Export;
pub(crate) use export::{commit, foreign, waits, write_all, write_changed};
pub(crate) use parse::claims;
pub use snapshot::{MARK, Snapshot};

use crate::rows::Tx;
use crate::{Result, bad};
use pm_api::{Code, Mode, Refusal, Request};
use serde_json::json;

/// Do the files rule?
pub(crate) fn mirrors(tx: &Tx<'_>) -> Result<bool> {
    is_mode(tx, Mode::Mirror)
}

/// Is this the mode which was set last?
pub(crate) fn is_mode(tx: &Tx<'_>, mode: Mode) -> Result<bool> {
    let row = tx.query(
        "SELECT text FROM setting WHERE name = 'mode' ORDER BY version DESC LIMIT 1",
        &[],
    )?;
    Ok(row.first().is_some_and(|r| r["text"] == json!(mode.name())))
}

/// In mirror mode only what belongs to the service is changed by requests: the team, settings, goals and results.
pub(crate) fn may_change(tx: &Tx<'_>, request: &Request) -> Result<()> {
    let of_service = matches!(
        request,
        Request::LoadRoles { .. }
            | Request::LoadTemplate { .. }
            | Request::LoadWords { .. }
            | Request::LoadWorkflow { .. }
            | Request::LoadSurfaces { .. }
            | Request::SetMode { .. }
            | Request::Hello { .. }
            | Request::LoadPeople { .. }
            | Request::LoadEpics { .. }
            | Request::AddPerson { .. }
            | Request::SetPerson { .. }
            | Request::RetirePerson { .. }
            | Request::ActivatePerson { .. }
            | Request::SetGoal { .. }
            | Request::SetReached { .. }
            | Request::Machine { .. }
    );
    if of_service || !mirrors(tx)? {
        return Ok(());
    }
    Err(Refusal::new(
        Code::Mirror,
        "The files of .claude/ledger still rule, and this service only follows them: change the file, as before.",
    ))
}

/// Sections of an issue file which are tables of their own here: a text of that name would take their place in the file.
const TAKEN: [&str; 2] = ["Log", "Time"];

/// Refuses a name of a text which the file of an issue could not hold as it is.
pub(crate) fn name_of_text(name: &str) -> Result<()> {
    if TAKEN.contains(&name) {
        return Err(bad(format!(
            "{name} is no text: use pm {}.",
            if name == "Log" {
                "log"
            } else {
                "start and pm stop"
            }
        )));
    }
    if name.contains(char::is_control) || name.starts_with('#') || name == parse::BEFORE {
        return Err(bad("The name of a text is one line, without # before it."));
    }
    Ok(())
}

/// `T0001` to `T9999…`
pub(crate) fn is_issue(id: &str) -> bool {
    id.strip_prefix('T')
        .is_some_and(|n| n.len() >= 4 && n.bytes().all(|b| b.is_ascii_digit()))
}

pub(crate) fn io(error: std::io::Error) -> Refusal {
    bad(format!("The ledger cannot be read: {error}"))
}
