//! The cursor variables of Pro*COBOL: a block of PL/SQL, or a stored procedure which it calls,
//! opens one, and the program fetches from it and closes it (Pro*COBOL Programmer's Guide 10.2,
//! 6-23 to 6-27). The answer of the block gives the rows of its query in `opens`.

use super::*;

impl<'a, 'b, M: Memory> Executing<'a, 'b, M> {
    /// The handle of a cursor variable, which must be allocated: "Before you can FETCH from a
    /// cursor variable, the variable must be initialized" (6-25).
    pub(super) fn cursor_handle(&self, s: &Sql<M::Place>, h: &Host<M::Place>) -> Done<u64> {
        let handle = self.handle_of(h)?;
        if self.session.handles.get(&handle) != Some(&HandleKind::Cursor) {
            return wrong(format!("not supported: {}, as the cursor variable {} is not allocated: the manual says that it has to be, but not what happens then (Pro*COBOL Programmer's Guide 10.2, 6-23, 6-25)", short(&s.text), h.name));
        }
        Ok(handle)
    }

    /// Opens the cursor variables which the answer of a block of PL/SQL, or of CALL, names in
    /// `opens`, each with the rows of its query. Opening one which is open opens it again, as
    /// OPEN ... FOR of PL/SQL does.
    pub(super) fn open_variables(&mut self, s: &Sql<M::Place>, a: &Answer) -> Done<()> {
        for (item, rows) in &a.opens {
            let is_it = |h: &&Host<M::Place>| h.name.trim_start_matches(':').eq_ignore_ascii_case(item.text.trim_start_matches(':'));
            let Some(h) = s.uses.iter().find(is_it) else {
                return wrong(format!("this cannot open {}, as it is not one of its host variables: {}", item.text, short(&s.text)));
            };
            if h.handle != Some(HandleKind::Cursor) {
                return wrong(format!("the answer in line {} of the description of the input opens {}, which is not a cursor variable, of SQL-CURSOR", a.line, h.name));
            }
            let handle = self.cursor_handle(s, h)?;
            let database = self.at.as_ref().map(|(_, name)| name.clone());
            let open = Open { text: None, statement: None, rows: rows.clone(), at: vec![At::row(0)], size: 1, fetched: 0, holds: true, for_update: false, ended_by: None, closed: false, unsettled: false, stopped: false, database, query: None, connection: None, result_sets: Default::default(), nationals: None, executed: false, stale: false, releases: false };
            self.session.variables.insert(handle, open);
        }
        Ok(())
    }

    /// FETCH of a cursor variable: the next row, or the next rows into tables, with NOT FOUND
    /// when there are fewer; SQLERRD(3) counts all which were fetched (6-24, 8-6). An answer for
    /// the FETCH itself is taken first, as for a cursor.
    pub(super) fn fetch_variable(&mut self, s: &Sql<M::Place>, host: &Host<M::Place>, answer: Done<&Answer>) -> Done<Result2> {
        let description = self.description;
        let handle = self.cursor_handle(s, host)?;
        let is_table = s.into.iter().any(|h| h.occurs.is_some());
        let n = if is_table { Some(self.row_count(s, None)? as usize) } else { None };
        if let Ok(a) = answer {
            let mut result = match n {
                None => single_row(s, a, description)?,
                Some(n) => several_rows(s, a, n, description)?,
            };
            // An error at a row of host tables: the rows before it count (7-6).
            let stopped = result.ending.code < 0 && n.is_some() && has_rows_before(a);
            if stopped {
                result.ending.rows = None;
            }
            if result.ending.code >= 0 || result.count.is_some() {
                let open = self.session.variables.get_mut(&handle);
                result.count = Some(open.map_or(result.rows.len(), |o| {
                    o.fetched += result.rows.len();
                    o.fetched
                }));
            }
            return Ok(result);
        }
        match self.session.variables.get_mut(&handle) {
            None => wrong(format!(
                "not supported: {}, as the cursor variable {} is not open: the manual says that it cannot be fetched from then, but not what happens (Pro*COBOL Programmer's Guide 10.2, 6-25), and the description of the input has no answer for it",
                short(&s.text),
                host.name
            )),
            Some(Open { ended_by: Some(by), .. }) => wrong(format!(
                "whether the cursor variable {} is still open after {by} depends on the database: the description of the input needs an answer for {}",
                host.name,
                short(&s.text)
            )),
            Some(open) => {
                let wanted = n.unwrap_or(1);
                let start = open.fetched.min(open.rows.len());
                let end = (start + wanted).min(open.rows.len());
                let rows = open.rows[start..end].to_vec();
                open.fetched = start + rows.len();
                let ending = if rows.len() < wanted { Ending { code: not_found(description, s), ..Ending::default() } } else { Ending::default() };
                Ok(Result2 { rows, ending, count: Some(open.fetched), ..Result2::default() })
            }
        }
    }
}
