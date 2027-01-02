//! OpenESQL: what the pages tell of a FETCH which does not get its row, or gets a NULL without an indicator, and of the rows of
//! EXECUTE IMMEDIATE. Design: design/opentp1-openesql.md. The Java runtime has the same in CobolSql.java.

use super::*;

/// FETCH of a cursor which is not open, with ANSI92ENTRY: SQLSTATE 24000 (pih1742952490398 of Visual COBOL 12.0), and SQLCODE -19519,
/// which the pages of the SQLCODE mappings give for -501 of Db2 (rbd1742951809525, doc1742951802502, xkm1742952785860 of Enterprise
/// Developer 12.0), "the cursor identified in a FETCH or CLOSE statement is not open" (Db2 12 for z/OS, Application Programming and SQL
/// Guide SC27-8845-02, page 215 of the file). No page has its text.
pub(super) fn not_open(text: &str) -> Ending {
    let why = format!("SQLERRMC after SQLCODE -19519, for which no page of OpenESQL gives a text (hqm1742952528237 of the messages of Visual COBOL 12.0): {}", short(text));
    Ending { code: -19519, state: Some("24000".into()), message_not_known: Some(why), ..Ending::default() }
}

/// EXECUTE IMMEDIATE whose answer has rows: "any results returned from this statement are discarded", and "if any rows are returned,
/// SQLCODE is set to +1" (ezh1742952515167 of Visual COBOL 12.0). The answer may give the SQLCODE itself; the SQLSTATE of the +1 no page
/// tells, so `Executing::tell` asks for it where the program looks at it.
pub(super) fn rows_discarded(a: &Answer) -> Result2 {
    let mut ending = a.ending.clone();
    if !a.tells_code && a.rows.as_ref().is_some_and(|r| !r.is_empty()) {
        ending.code = 1;
    }
    Result2 { ending, ..Result2::default() }
}

impl<M: Memory> Executing<'_, '_, M> {
    /// Whether the cursor of a FETCH of OpenESQL with ANSI92ENTRY is not open for certain: never opened, closed by CLOSE, or by another
    /// statement ([`Open::closed`]).
    pub(super) fn not_open_with_ansi92(&self, s: &Sql<M::Place>, key: &(usize, String)) -> bool {
        s.open_esql.is_some_and(|o| o.ansi92_entry) && self.session.open.get(key).is_none_or(|o| o.closed)
    }

    /// After a FETCH of OpenESQL which got a NULL for a host variable without an indicator: "If ANSI92ENTRY is set, then attempting to
    /// fetch a null value will set SQLCODE to -19425 [...]. If ANSI92ENTRY is not set, SQLCODE will be 0. In both cases, SQLSTATE will be
    /// 22002 and SQLWARN2 will be W" (wyi1742952484157 of Visual COBOL 12.0). An SQLCODE which
    /// an answer of the description tells stays, also 0.
    pub(super) fn null_fetched(&mut self, s: &Sql<M::Place>, result: &mut Result2) -> Done<()> {
        let text = short(&s.text);
        let ansi92 = s.open_esql.is_some_and(|o| o.ansi92_entry);
        let ending = &mut result.ending;
        if ending.code != 0 && ending.from_database {
            let place = format!(
                "not supported: a FETCH which gives SQLCODE {}, SQLSTATE {} and also a NULL without an indicator, as no page says which SQLCODE and SQLSTATE come then (wyi1742952484157, iaf1742952518103 of Visual COBOL 12.0): {text}",
                ending.code,
                ending.state.as_deref().unwrap_or("")
            );
            return wrong(refused_at(self.decide("USQ084"), place));
        }
        if ansi92 && ending.code == 0 && !self.code_told {
            let why = |field: &str| Some(format!("{field} after SQLCODE -19425, a NULL without an indicator, for which no page of OpenESQL gives it (wyi1742952484157, hqm1742952528237 of Visual COBOL 12.0): {text}"));
            let from_database = ending.from_database;
            let ending = Ending {
                code: -19425,
                state: Some("22002".into()),
                warnings: vec![2],
                rows_not_known: why("SQLERRD(3)"),
                // The column Message of the SQLCODE table in dbdata.htm of Server Express 2.0 and 4.0 SP2; that of 12.0 has no line for it.
                message: Some("NULL value returned but no indicator variable supplied".into()),
                from_database,
                ..Ending::default()
            };
            *result = Result2 { ending, ..Result2::default() };
            return Ok(());
        }
        if ending.from_database || ending.state.is_none() {
            ending.state = Some("22002".into());
        }
        if !ending.warnings.contains(&2) {
            ending.warnings.push(2);
        }
        Ok(())
    }
}
