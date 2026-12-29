//! The calls of the TX interface: TXOPEN, TXBEGIN and the others (PCBL0179 to PCBL0188 of 3000-3-D55-A0, which
//! translate the X/Open CAE Specification "The TX Specification"; 5.2 of プログラム作成の手引 3000-3-D51-A0, PROG0195 to
//! PROG0198). Their status is TX-STATUS, the last parameter. The transactions are those of CBLDCTRN
//! ([`super::Session`]), so that CBLDCRPC, CBLDCLCK, CBLDCDAM and CBLDCTAM join them.

use super::{accepted, before_open, begin_transaction, end_transaction, long_at, refusal, registry, set_long_at, sql_keeps, stop, too_short, Arguments, Around, Program, Session, State};

/// What a process has set by the calls of TX.
#[derive(Clone, Debug, Default)]
pub(super) struct Tx {
    /// TXOPEN or TXCLOSE was called, and which one last.
    pub(super) open: Option<bool>,
    /// transaction_control is TX-CHAINED; it starts as TX-UNCHAINED (PCBL0188).
    chained: bool,
    /// transaction_timeout as TXSETTIMEOUT set it.
    timeout: Option<i32>,
    /// The transaction which TXBEGIN began in the main program of an MHP, where a level accepts UTP032: the calls of TX in it
    /// are those of an SPP.
    in_mhp: Option<u64>,
    /// A call was made, so that CBLDCTRN cannot be used.
    pub(super) used: bool,
}

// TX-STATUS (TXSTATUS of PCBL0179).
const NOT_SUPPORTED: i32 = 1;
const OK: i32 = 0;
const ROLLBACK: i32 = -2;
const PROTOCOL_ERROR: i32 = -5;
const ERROR: i32 = -6;
const EINVAL: i32 = -8;

// TX-INFO-AREA (TXINFDEF of PCBL0179): XID-REC with FORMAT-ID, GTRID-LENGTH, BRANCH-LENGTH and XID-DATA, X(128).
const FORMAT_ID: usize = 0;
const GTRID_LENGTH: usize = 4;
const BRANCH_LENGTH: usize = 8;
const XID_DATA: usize = 12;
const TRANSACTION_MODE: usize = 140;
const COMMIT_RETURN: usize = 144;
const TRANSACTION_CONTROL: usize = 148;
const TRANSACTION_TIMEOUT: usize = 152;
const TRANSACTION_STATE: usize = 156;
const INFO_SIZE: usize = 160;

/// Whether the resource managers are open, which the calls need. With `atomic_update=Y` a UAP need not call TXOPEN; one
/// which calls it needs no attribute (5.2.2 (1) of 3000-3-D51-A0, PROG0196).
fn is_open(what: &str, session: &Session, around: &Around) -> Result<bool, String> {
    match (session.tx.open, around.atomic_update) {
        (Some(open), _) => Ok(open),
        (None, Some(true)) => Ok(true),
        (None, Some(false)) if !session.is_server() => Ok(false),
        (None, Some(false)) => stop(format!(
            "not supported: {what} in the process of a service group without the transaction attribute (atomic-update = false) depends on whether its main program called TXOPEN before CBLDCRSV('MAINLOOP') (PROG0196 of 3000-3-D51-A0), which the run does not execute; nothing of the call was executed"
        )),
        (None, None) => stop(format!(
            "{what} without TXOPEN before it depends on the transaction attribute of the UAP, atomic_update of its user service definition, which the description of the input does not tell: atomic-update in [opentp1] (PROG0196 of 3000-3-D51-A0)"
        )),
    }
}

/// Executes a call of TX. The number of its parameters is that of its page.
pub(super) fn execute(p: &Program, what: &str, args: &mut dyn Arguments, session: &mut Session, around: &mut Around) -> Result<(), String> {
    let policy = around.policy;
    let has_area = matches!(p.name, "TXINFORM" | "TXSETCOMMITRET" | "TXSETTIMEOUT" | "TXSETTRANCTL");
    let last = usize::from(has_area);
    if has_area {
        let has = args.bytes(0)?.len();
        if has < INFO_SIZE {
            return stop(too_short(args, policy, 0, has, INFO_SIZE, "TX-INFO-AREA with the items of TXINFDEF (PCBL0179)"));
        }
    }
    // Before anything is changed: TX-STATUS is there, as a binary item.
    long_at(args, policy, last, 0)?;
    // "OpenTP1 のトランザクション制御の関数（dc_trn_〜）と TX_関数は併用しないでください" (5.2.3 (1) of 3000-3-D51-A0, PROG0197): all
    // nine of table 5-6, also TXCLOSE and TXINFORM, whose pages do not have it.
    if session.trn_used {
        return stop(mixed(what, "CBLDCTRN", policy));
    }
    session.tx.used = true;
    if session.state == State::NotOpened {
        // "dc_rpc_open関数を呼び出さないでtx_open()を呼び出した場合は，TX_ERRORでエラーリターンします" (5.2.3 (2), PROG0197).
        if p.name == "TXOPEN" && !session.open_called {
            return set_long_at(args, last, 0, ERROR);
        }
        return stop(before_open(what, policy));
    }
    let begun_in_mhp = session.in_transaction && session.tx.in_mhp == Some(session.transaction);
    let is_mhp = session.is_mhp(around.opentp1) && !begun_in_mhp;
    let status = match p.name {
        "TXOPEN" if is_mhp => {
            return stop(refusal(registry().decide("UTP025", policy), format!("{what} in an MHP, where table 4-2 of the manual does not allow it (PCBL0163)")));
        }
        "TXBEGIN" if is_mhp && !session.in_transaction => {
            // "as-in-spp"
            accepted(registry().decide("UTP032", policy), format!("{what} in an MHP outside a transaction"))?;
            if is_open(what, session, around)? {
                begin_transaction(session);
                session.tx.in_mhp = Some(session.transaction);
                OK
            } else {
                PROTOCOL_ERROR
            }
        }
        // Table 4-2 has no place in an MHP for the others (PCBL0163), and the status for a call "適切でないコンテクストで" is on the
        // page of each. The state table of X/Open has it for every call from a state without an entry.
        _ if is_mhp => PROTOCOL_ERROR,
        "TXOPEN" if session.in_transaction => {
            return stop(refusal(registry().decide("UTP025", policy), format!("{what} in a transaction, where table 4-2 of the manual does not allow it (PCBL0163)")));
        }
        // "繰り返しTXOPENを呼び出しても正常にリターンしますが" nothing is opened again (PCBL0184).
        "TXOPEN" => {
            session.tx.open = Some(true);
            OK
        }
        "TXCLOSE" if session.in_transaction => PROTOCOL_ERROR,
        "TXCLOSE" => {
            session.tx.open = Some(false);
            OK
        }
        _ if !is_open(what, session, around)? => PROTOCOL_ERROR,
        "TXBEGIN" if session.in_transaction => PROTOCOL_ERROR,
        "TXBEGIN" => {
            session.controls_below_mhp(what, policy)?;
            begin_transaction(session);
            OK
        }
        // Only the UAP which began the transaction commits it (PCBL0182).
        "TXCOMMIT" if !session.in_transaction || session.branch => PROTOCOL_ERROR,
        "TXROLLBACK" if !session.in_transaction || session.branch && session.tx.chained => PROTOCOL_ERROR,
        // A branch other than the root only makes it roll back, and stays in it (PCBL0185).
        "TXROLLBACK" if session.branch => {
            session.controls_below_mhp(what, policy)?;
            session.can_only_roll_back();
            session.branch_rolled_back = true;
            OK
        }
        "TXCOMMIT" | "TXROLLBACK" => {
            sql_keeps(what, session, around)?;
            let chained = session.tx.chained;
            let rolled_back = end_transaction(session, around, p.name == "TXCOMMIT", chained)?;
            // The next one of a chain is as the one before it.
            if begun_in_mhp && chained {
                session.tx.in_mhp = Some(session.transaction);
            }
            if rolled_back { ROLLBACK } else { OK }
        }
        "TXINFORM" => inform(what, args, session, around)?,
        // Only a return after the second phase is there: 1, TX-COMMIT-DECISION-LOGGED, changes nothing (PCBL0186).
        "TXSETCOMMITRET" => match long_at(args, policy, 0, COMMIT_RETURN)? {
            0 => OK,
            1 => NOT_SUPPORTED,
            _ => EINVAL,
        },
        "TXSETTRANCTL" => match long_at(args, policy, 0, TRANSACTION_CONTROL)? {
            n @ (0 | 1) => {
                session.tx.chained = n == 1;
                OK
            }
            _ => EINVAL,
        },
        // The time of a transaction is not observed.
        "TXSETTIMEOUT" => match long_at(args, policy, 0, TRANSACTION_TIMEOUT)? {
            n if n < 0 => EINVAL,
            n => {
                session.tx.timeout = Some(n);
                OK
            }
        },
        _ => unreachable!("every call of TX is above"),
    };
    set_long_at(args, last, 0, status)
}

/// The refusal of a call of TX after CBLDCTRN in the process, and of CBLDCTRN after one.
pub(super) fn mixed(what: &str, other: &str, policy: &super::Policy) -> String {
    refusal(registry().decide("UTP024", policy), format!("{what} in a process which has called {other}, together with which it cannot be used (PROG0197 of 3000-3-D51-A0)"))
}

/// TXINFORM (PCBL0183): 1 in a transaction, 0 outside. The identifiers are those of the run: 16 digits for the global
/// transaction and 16 for the branch.
fn inform(what: &str, args: &mut dyn Arguments, session: &Session, around: &Around) -> Result<i32, String> {
    let inside = session.in_transaction;
    if inside && session.others_roll_back {
        return stop(refusal(registry().decide("UTP033", around.policy), format!("{what} in a branch of a transaction which another branch made only roll back")));
    }
    let timeout = match session.tx.timeout.or(around.opentp1.trn_expiration_time) {
        Some(n) => n,
        None if around.opentp1.xatmi.services.is_empty() => 0,
        None => {
            return stop(format!(
                "{what} gives trn_expiration_time of the system definition, which the description of the input does not tell: with XATMI it has to be another value than 0, trn-expiration-time in [opentp1] (PCBL0187; PROG0190 of 3000-3-D51-A0)"
            ));
        }
    };
    if inside {
        let ids = format!("{:016}{:016}", session.transaction, session.branch_id);
        set_long_at(args, 0, FORMAT_ID, 0)?;
        set_long_at(args, 0, GTRID_LENGTH, 16)?;
        set_long_at(args, 0, BRANCH_LENGTH, 16)?;
        args.set_bytes(0, XID_DATA, ids.as_bytes())?;
        // TX-ACTIVE or TX-ROLLBACK-ONLY.
        set_long_at(args, 0, TRANSACTION_STATE, if session.rollback_only { 2 } else { 0 })?;
    } else {
        // The null XID.
        set_long_at(args, 0, FORMAT_ID, -1)?;
    }
    set_long_at(args, 0, TRANSACTION_MODE, i32::from(inside))?;
    set_long_at(args, 0, COMMIT_RETURN, 0)?;
    set_long_at(args, 0, TRANSACTION_CONTROL, i32::from(session.tx.chained))?;
    set_long_at(args, 0, TRANSACTION_TIMEOUT, timeout)?;
    Ok(i32::from(inside))
}
