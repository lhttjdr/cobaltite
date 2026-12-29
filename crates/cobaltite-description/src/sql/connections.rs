//! OpenESQL: which cursors a statement closes with its connection, and what the statements get once no connection is left, with
//! the answers of a description. Design: design/opentp1-openesql.md. Through ODBC the driver knows both (to_odbc.rs), and which connection is
//! the current one ([`Session::connection_at`]).

use std::collections::{HashMap, HashSet};

use super::*;

/// The name of a connection, `None` for the one without a name (DEFAULT).
type Name = Option<String>;

/// The connections of a run, as far as its statements tell them.
pub(super) struct Connections {
    names: HashSet<Name>,
    /// Those which ended and which no CONNECT made again.
    gone: HashSet<Name>,
    /// There may be others: a statement succeeded before any CONNECT, or the value of a host variable is not known.
    others: bool,
    /// The last one is gone.
    pub(super) none: bool,
    /// The one which the last CONNECT or SET CONNECTION made the current one; `None` when it is not known.
    current: Option<Name>,
    /// The current one is gone while others are left, or may be: no page says which one is current then.
    current_gone: bool,
    /// The connection of each prepared statement of OpenESQL, and those whose connection ended, with what ended it.
    prepared: HashMap<(usize, String), Option<Name>>,
    unprepared: HashMap<(usize, String), &'static str>,
}

impl Default for Connections {
    fn default() -> Self {
        Connections {
            names: HashSet::new(),
            gone: HashSet::new(),
            others: false,
            none: false,
            current: Some(None),
            current_gone: false,
            prepared: HashMap::new(),
            unprepared: HashMap::new(),
        }
    }
}

/// The name behind AT, as the names of [`Connections`].
pub(super) fn at_name(name: &str) -> Name {
    Some(connection_name(name)).filter(|n| n != "DEFAULT")
}

/// Whether two connections are the same, or may be, as one of them is not known.
pub(super) fn may_be(a: &Option<Name>, b: &Option<Name>) -> bool {
    a.is_none() || b.is_none() || a == b
}

impl Connections {
    fn begins(&mut self, name: Option<Name>) {
        match name {
            Some(name) => {
                self.gone.remove(&name);
                self.names.insert(name);
            }
            None => {
                self.gone.clear();
                self.others = true;
            }
        }
        self.none = false;
    }

    /// Whether there is certainly no connection of this name: it ended, or CONNECT of the run named every connection and not this one.
    fn is_missing(&self, name: &Name) -> bool {
        self.none || self.gone.contains(name) || !self.others && !self.names.is_empty() && !self.names.contains(name)
    }
}

/// `what` with the values of its host variables in place of them, so that it names the connections: a name in a host variable is
/// written as `connection_name` has it. A host variable without a value stays.
fn with_values(what: &[String], values: &[(String, Option<String>)]) -> Vec<String> {
    let hosts = what.iter().filter(|w| *w == ":").count();
    if hosts != values.len() {
        return what.to_vec();
    }
    let mut values = values.iter();
    let mut out = Vec::with_capacity(what.len());
    let mut words = what.iter().peekable();
    while let Some(w) = words.next() {
        match (w == ":").then(|| values.next()).flatten() {
            Some((name, Some(value))) => {
                // The words of the name of the host variable, which `words` may have split at a hyphen or a period.
                let mut rest = name.trim_start_matches(':').to_uppercase();
                while let Some(next) = words.peek().filter(|n| !rest.is_empty() && rest.starts_with(n.to_uppercase().as_str())) {
                    rest = rest[next.len()..].to_string();
                    words.next();
                }
                let value = connection_name(value);
                out.push(if value == "DEFAULT" { value } else { format!("'{value}'") });
            }
            _ => out.push(w.clone()),
        }
    }
    out
}

impl<P> Session<P> {
    /// The connection of a statement with this AT, or the current one; `None` when it is not known. Through ODBC the driver has the
    /// current one, as [`Executing::connections_after`] follows only the answers of a description.
    pub(super) fn connection_at(&self, at: Option<&String>) -> Option<Name> {
        match (at, self.odbc.as_deref()) {
            (Some(name), _) => Some(at_name(name)),
            (None, Some(db)) => db.current().map(|name| at_name(&name)),
            (None, None) if self.connections.current_gone => None,
            (None, None) => self.connections.current.clone(),
        }
    }

    /// Ends a connection, or one which is not known: all its cursors are closed, also those WITH HOLD ("all cursors opened for
    /// that connection are automatically closed", DISCONNECT, iij1742952484981 of Visual COBOL 12.0).
    fn connection_ends(&mut self, name: Option<Name>, by: &'static str) {
        for open in self.open.values_mut().filter(|o| may_be(&name, &o.connection)) {
            open.ended_by = Some(by);
            open.closed |= name.is_some() && name == open.connection;
        }
        let current = self.connection_at(None);
        if may_be(&name, &current) {
            self.connections.current_gone = true;
        }
        for (key, of) in &self.connections.prepared {
            if may_be(&name, of) {
                self.connections.unprepared.insert(key.clone(), by);
            }
        }
        match &name {
            Some(name) => {
                self.connections.names.remove(name);
                self.connections.gone.insert(name.clone());
            }
            None => self.connections.others = true,
        }
        if self.connections.names.is_empty() && !self.connections.others {
            self.no_connection_left();
        }
    }

    fn no_connection_left(&mut self) {
        let old = std::mem::take(&mut self.connections);
        self.connections = Connections { none: true, prepared: old.prepared, unprepared: old.unprepared, ..Connections::default() };
    }
}

impl<M: Memory> Executing<'_, '_, M> {
    /// After a statement of OpenESQL which succeeded, with the answers of a description: the connections which it begins or ends,
    /// and the cursors which it closes with them.
    /// - DISCONNECT and CONNECT RESET close those of the connection (iij1742952484981, bcj1764777205979 of Visual COBOL 12.0);
    /// - COMMIT and ROLLBACK with RELEASE close the connection (vky1742952484548), and so all its cursors;
    /// - RESET CONNECTION "closes all open cursors" (epa1742952516327);
    /// - SYNCPOINT closes those which are not WITH HOLD (zzu1742952517334).
    pub(super) fn connections_after(&mut self, s: &Sql<M::Place>, what: &[String], values: &[(String, Option<String>)]) {
        let what = &with_values(what, values)[..];
        let word = |i: usize| what.get(i).map_or("", String::as_str);
        let at = self.at.as_ref().map(|(_, name)| name.clone());
        let session = &mut *self.session;
        match (word(0), word(1)) {
            ("RESET", "CONNECTION") => session.open.values_mut().for_each(|o| (o.ended_by, o.closed) = (Some("RESET CONNECTION"), true)),
            ("SYNCPOINT", _) => session.open.values_mut().filter(|o| !o.holds).for_each(|o| (o.ended_by, o.closed) = (Some("SYNCPOINT"), true)),
            (verb @ ("COMMIT" | "ROLLBACK"), _) if what.last().is_some_and(|w| w == "RELEASE") => {
                let name = session.connection_at(at.as_ref());
                session.connection_ends(name, if verb == "COMMIT" { "COMMIT RELEASE" } else { "ROLLBACK RELEASE" });
            }
            _ => match connection_change(what) {
                Some(Change::Connect(name)) => {
                    session.connections.begins(name.clone());
                    session.connections.current = name;
                    session.connections.current_gone = false;
                }
                // It chooses one of the connections and makes none: a connection which ended stays so.
                Some(Change::Set(name)) => {
                    if !name.as_ref().is_some_and(|name| session.connections.is_missing(name)) && !session.connections.none {
                        session.connections.begins(name.clone());
                        session.connections.current = name;
                        session.connections.current_gone = false;
                    }
                }
                Some(Change::ConnectAt) => session.connections.begins(at.as_ref().map(|name| at_name(name))),
                Some(Change::Disconnect(which)) => {
                    let by = if word(0) == "CONNECT" { "CONNECT RESET" } else { "DISCONNECT" };
                    match which {
                        Disconnected::All => {
                            session.connection_ends(None, by);
                            session.open.values_mut().for_each(|o| o.closed = true);
                            session.no_connection_left();
                        }
                        Disconnected::Current => {
                            let name = session.connection_at(None);
                            session.connection_ends(name, by);
                        }
                        Disconnected::Named(name) => session.connection_ends(Some(name), by),
                        Disconnected::Host => session.connection_ends(None, by),
                    }
                }
                // One is there which no CONNECT of the run made.
                None if session.connections.names.is_empty() && !session.connections.none && to_odbc::needs_connection(&s.text) => session.connections.others = true,
                None => {}
            },
        }
        if let SqlAction::Prepare { name, .. } = &s.action {
            let key = (self.program.source, name.clone());
            let connection = self.session.connection_at(at.as_ref());
            self.session.connections.unprepared.remove(&key);
            self.session.connections.prepared.insert(key, connection);
        }
    }

    /// What a statement of OpenESQL gets for the connection which it needs, where no answer tells its SQLCODE:
    /// - without any connection -19701, or -19702 when it ends one, for "attempting to execute an Embedded SQL statement [...]
    ///   after all connections have been disconnected" (SQLCODE Values of the messages of Visual COBOL 12.0);
    /// - SET CONNECTION or AT with the name of none: the point USQ072, as SET CONNECTION is through ODBC; DISCONNECT and
    ///   CONNECT RESET of one: -19702, "Attempt to close non-existent connection";
    /// - without AT after the current one ended while others are left: the point USQ130, as through ODBC.
    fn without_its_connection(&self, s: &Sql<M::Place>, values: &[(String, Option<String>)]) -> Done<Option<Answer>> {
        let connections = &self.session.connections;
        let what = with_values(&words(&s.text), values);
        let change = matches!(s.action, SqlAction::Execute).then(|| connection_change(&what)).flatten();
        let text = short(&s.text);
        let own = |code: i32, message: &str| -> Done<Option<Answer>> {
            if self.program.uses.state {
                return wrong(format!(
                    "{}, so SQLCODE is {code}, for which the page gives no SQLSTATE (SQLCODE Values of the messages of Visual COBOL 12.0), and the program uses SQLSTATE: the description of the input needs an answer with `sqlcode` and `sqlstate` for {text}",
                    if connections.none { "no connection is left" } else { "there is no such connection" }
                ));
            }
            self.own_code(s, code, message).map(Some)
        };
        let named = |name: &Name, by: &str| -> Done<Option<Answer>> {
            let shown = name.as_deref().unwrap_or("DEFAULT");
            let place = to_odbc::no_connection_of_the_name(by, shown, &text);
            match self.decide("USQ072") {
                Ok(Decision::Accept { notice, .. }) => cobaltite_rules::unspecified::note(&notice),
                decision => return wrong(refused_at(decision, place)),
            }
            own(-19701, "Connection name not found")
        };
        if let Some(Change::Set(Some(name))) = &change {
            return if connections.is_missing(name) { named(name, "SET CONNECTION to") } else { Ok(None) };
        }
        if connections.none && (!matches!(s.action, SqlAction::Execute) || to_odbc::needs_connection(&s.text)) {
            return match what.first().map(String::as_str) {
                Some("DISCONNECT" | "CONNECT") => own(-19702, "Attempt to close non-existent connection"),
                _ => own(-19701, "NULL connection name"),
            };
        }
        // A FETCH or CLOSE goes to the connection of its cursor, which tells itself whether that ended.
        if s.action.at_its_cursor() || matches!(s.action, SqlAction::FetchVariable { .. } | SqlAction::CloseVariable { .. }) {
            return Ok(None);
        }
        match (change, &self.at) {
            (Some(Change::Disconnect(Disconnected::Named(name))), _) if connections.is_missing(&name) => own(-19702, "Attempt to close non-existent connection"),
            (Some(Change::Disconnect(Disconnected::Current)), _) if connections.current_gone => self.no_current(&text),
            (Some(_), _) => Ok(None),
            (None, Some((_, name))) if connections.is_missing(&at_name(name)) => named(&at_name(name), "a statement AT"),
            (None, None) if connections.current_gone && (!matches!(s.action, SqlAction::Execute) || to_odbc::needs_connection(&s.text)) => self.no_current(&text),
            _ => Ok(None),
        }
    }

    /// The point USQ130.
    pub(super) fn no_current<T>(&self, text: &str) -> Done<T> {
        wrong(refused_at(self.decide("USQ130"), to_odbc::no_current(text)))
    }

    /// The point USQ131: EXECUTE or DESCRIBE of a statement whose connection ended after its PREPARE, or OPEN of a cursor for it.
    pub(super) fn prepared_before_its_connection_ended(&self, name: &str, text: &str) -> Done<()> {
        let Some(by) = self.session.connections.unprepared.get(&(self.program.source, name.to_string())) else { return Ok(()) };
        wrong(refused_at(
            self.decide("USQ131"),
            format!("not supported: {text}, as {by} ended the connection of the statement {name} after its PREPARE, and no page of OpenESQL says whether it is still prepared or what this gives; prepare it again after CONNECT"),
        ))
    }

    /// The prepared statements of these names are of a connection which ended ([`Self::prepared_before_its_connection_ended`]), through ODBC.
    pub(super) fn unprepared(&mut self, key: (usize, String), by: &'static str) {
        self.session.connections.unprepared.insert(key, by);
    }

    /// Of a statement with the answers of a description whose answer tells no SQLCODE of its own.
    pub(super) fn by_its_connection(&self, s: &Sql<M::Place>, values: &[(String, Option<String>)]) -> Done<Option<Answer>> {
        // An `other-sql` with an error is what the statements get.
        let of_cursor = s.action.at_its_cursor() || matches!(s.action, SqlAction::Open { .. });
        if !of_cursor && self.description.other_sql.as_ref().is_some_and(|e| e.code < 0) {
            return Ok(None);
        }
        if let Some(answer) = self.without_its_connection(s, values)? {
            return Ok(Some(answer));
        }
        let name = match &s.action {
            SqlAction::ExecutePrepared { name } | SqlAction::Describe { name, .. } => name,
            SqlAction::Open { .. } => match &self.cursor().query {
                Query::Prepared(name) => name,
                Query::Text { .. } => return Ok(None),
            },
            _ => return Ok(None),
        };
        self.prepared_before_its_connection_ended(name, &short(&s.text)).map(|()| None)
    }

    /// The point USQ064 for a statement of OpenESQL which has no answer of its own, where `other-sql` would say that it succeeded:
    /// dynamic SQL which the pages do not allow.
    pub(super) fn without_an_answer(&self, s: &Sql<M::Place>, other: Option<&str>) -> Done<()> {
        let of_cursor = s.action.at_its_cursor() || matches!(s.action, SqlAction::Open { .. });
        let others = self.description.other_sql.as_ref().filter(|_| !of_cursor);
        if others.is_some_and(|e| e.code < 0) {
            return Ok(());
        }
        // The text of PREPARE is not `other` (`Executing::sql`).
        let prepares = self.seen.as_ref().and_then(|seen| seen.dynamic.as_deref()).filter(|_| matches!(s.action, SqlAction::Prepare { .. }));
        if let (Some(_), Some(text)) = (others, prepares.or(other)) {
            match s.action {
                SqlAction::Prepare { .. } => self.text_allowed(s, text, "PREPARE")?,
                SqlAction::ExecuteImmediate { .. } => self.text_allowed(s, text, "EXECUTE IMMEDIATE")?,
                SqlAction::ExecutePrepared { .. } => self.markers_match(s, text, "EXECUTE", "xhp1742952515067 of Visual COBOL 12.0, HRDBRHESQL0G of 11.0")?,
                _ => {}
            }
        }
        Ok(())
    }
}

/// Why DESCRIBE CURSOR of a cursor which is not open for certain is refused: the page has "the name of an open cursor", and no SQLCODE
/// for another (elf1742952514882). `ended`: what closed it, and whether that is certain; `None` where it was never opened, or CLOSE
/// closed it.
pub(super) fn not_described(cursor: &str, ended: Option<(&str, bool)>, text: &str) -> String {
    let state = match ended {
        None => "which is not open".to_string(),
        Some((by, true)) => format!("which {by} closed"),
        Some((by, false)) => format!("which {by} may have closed"),
    };
    format!("not supported: DESCRIBE CURSOR of the cursor {cursor}, {state}, as the page describes the result set of an open cursor and gives no SQLCODE for another (elf1742952514882): {text}")
}

/// What `Open::ended_by` has after an OPEN of an open cursor of OpenESQL which failed.
pub(super) const FAILED_OPEN: &str = "the failed OPEN";

/// Why FETCH or CLOSE of a cursor of OpenESQL which `by` closed needs an answer of its own.
pub(super) fn closed_with_connection(cursor: &str, by: &str, text: &str, fetches: bool) -> Option<String> {
    let tells = match fetches {
        true => "the pages of OpenESQL tell what a FETCH of a closed cursor gives only with ANSI92ENTRY (pih1742952490398)",
        false => "a cursor \"must be declared and opened before it can be closed\" (CLOSE, upl1742952514415), and no page tells what a CLOSE gives else",
    };
    if by == FAILED_OPEN {
        return Some(format!("{by} closed the cursor {cursor}, as OPEN of an open cursor closes it and then opens it again (ssm1742952490517), and {tells}: the description of the input needs an answer for {text}"));
    }
    ["DISCONNECT", "CONNECT RESET", "COMMIT RELEASE", "ROLLBACK RELEASE", "RESET CONNECTION", "SYNCPOINT"].contains(&by).then(|| {
        format!("{by} closed the cursor {cursor}, or may have where it is not known which connection it ends, and {tells}: the description of the input needs an answer for {text}")
    })
}
