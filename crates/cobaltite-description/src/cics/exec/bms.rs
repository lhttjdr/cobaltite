//! SEND MAP with the macros of the mapset: the screen of the terminal, as BMS builds it.

use cobaltite_runtime::cics::{Command, Value};

use super::{has, option, raised, wrong, Control, Done, Executes, Handle, Store, Stop, Tasks};
use crate::executing::Problem;
use crate::cics::bms::{attribute_bits, bits, Fit, Map, Mapset, Page, Place, Placed, Screen, Symbolic};
use crate::cics::{Entered, Input, Paging};
use crate::{ItemName, Value as Given};

/// The flag bytes of RECEIVE MAP, which are no attribute bytes in the record of SEND MAP
/// (dfhp3c3).
const FLAGS: [u8; 4] = [0x00, 0x80, 0x02, 0x82];

/// The options of SEND MAP for the write control character: with one of them CTRL of the
/// map is not looked at (dfhp3c5).
const WCC: [&str; 8] = ["FREEKB", "ALARM", "FRSET", "PRINT", "L40", "L64", "L80", "HONEOM"];

pub trait Maps: Executes {
    /// The mapset of SEND MAP or RECEIVE MAP, if the description has mapsets. MAPSET is the
    /// name of MAP if it is not there (dfhp4_sendmap).
    fn mapset_of(&self, c: &Command<Self::Parts>) -> Done<Option<Mapset>> {
        let Some(all) = self.description().and_then(|d| d.cics.as_ref()).map(|c| &c.mapsets) else { return Ok(None) };
        if all.is_empty() {
            return Ok(None);
        }
        let name = match self.name_in(c, "MAPSET")? {
            Some(n) => n,
            None => self.name_in(c, "MAP")?.unwrap_or_default(),
        };
        match all.get(&name.to_uppercase()) {
            Some(m) => {
                if let Some((map, field)) = m.text_in_other_encoding(self.source_encoding()) {
                    return wrong(format!(
                        "not supported: INITIAL of {} in the map {} of the mapset {name}, which is in {}, has characters which are not ASCII, but the source of the program is read in {}: their bytes would not be those of the program; give the mapset the encoding of the source as `encoding`: {}",
                        field.name.as_deref().unwrap_or("a constant field"),
                        map.name,
                        m.encoding.as_deref().unwrap_or("UTF-8"),
                        self.source_encoding().unwrap_or("UTF-8"),
                        c.text
                    ));
                }
                Ok(Some(m.clone()))
            }
            None => wrong(format!("the description of the input has no mapset {name}: {}", c.text)),
        }
    }

    /// SEND MAP, which writes the map onto the screen and shows it, or with ACCUM onto the
    /// page of the logical message.
    fn sends_map(&mut self, c: &Command<Self::Parts>, mapset: &Mapset) -> Done<()> {
        let wanted = self.name_in(c, "MAP")?.unwrap_or_default().to_uppercase();
        let Some(map) = mapset.maps.iter().find(|m| m.name == wanted) else {
            return wrong(format!("the mapset {} has no map {wanted}: {}", mapset.name, c.text));
        };
        if has(c, "PRINT") {
            return wrong(format!("not supported: PRINT, which copies the screen to a printer: {}", c.text));
        }
        if has(c, "ALTERNATE") {
            return wrong(format!("not supported: ALTERNATE, as the description gives only DEFSCREEN, as `screen`: {}", c.text));
        }
        let (is_map_only, is_data_only) = (has(c, "MAPONLY"), has(c, "DATAONLY"));
        // The symbolic map, which is the record of FROM.
        let record = match option(c, "FROM") {
            Some(Value::Area(a)) if !is_map_only => {
                let size = self.area_size(a)?;
                let (at, length) = self.area_at(a, size)?;
                let (_, needed) = map.symbolic();
                if length != needed {
                    return wrong(format!(
                        "the record of FROM has {length} bytes, but the symbolic map of {} in the mapset {} has {needed}: {}",
                        map.name, mapset.name, c.text
                    ));
                }
                self.sent(a, at, length)?;
                Some(self.bytes(at, length).to_vec())
            }
            _ => None,
        };
        if record.is_some() && !is_data_only && !map.fields.iter().any(|f| f.name.is_some()) {
            // "the map has no fields", with FROM and without DATAONLY (dfhp4_sendmap)
            return raised("INVREQ", 0);
        }
        if has(c, "PAGING") && !has(c, "ACCUM") {
            return wrong(format!("not supported: PAGING without ACCUM, as the pages read describe the pages of PAGING only for ACCUM: {}", c.text));
        }
        if has(c, "ACCUM") {
            return self.accumulates(c, mapset, map, record.as_deref());
        }
        if self.state().message.is_some() {
            // A logical message has ACCUM on all its commands (APG 5.3, "BMS logical messages").
            return raised("INVREQ", 0);
        }
        let (lines, columns) = self.screen_size();
        let (top, left) = placed(map, lines, columns, &c.text)?;
        let mut screen = match self.state_mut().screen.take() {
            // The screen keeps what was on it, unless ERASE (dfhp3c3).
            Some(s) if !has(c, "ERASE") && s.lines == lines && s.columns == columns => s,
            _ => Screen::new(lines, columns),
        };
        if has(c, "ERASEAUP") {
            screen.erase_unprotected();
        }
        let ctrl = if WCC.iter().any(|o| has(c, o)) { None } else { map.ctrl.or(Some(mapset.ctrl)) };
        if has(c, "FRSET") || ctrl.is_some_and(|c| c.frset) {
            screen.reset_modified();
        }
        let ic = write_fields(&mut screen, None, map, record.as_deref(), (top, left), (is_map_only, is_data_only), &c.text)?;
        screen.cursor = match self.cursor_given(c, map, record.as_deref(), (top, left), &screen)? {
            Some(at) => at,
            None => ic.unwrap_or(0),
        };
        let mut shown = screen.shown(self.source_encoding());
        shown.push(format!("cursor {:02},{:02}", screen.cursor / columns + 1, screen.cursor % columns + 1));
        self.state_mut().screen = Some(screen);
        Ok(self.tells(c, &shown)?)
    }

    /// DEFSCREEN of the terminal.
    fn screen_size(&self) -> (usize, usize) {
        self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.screen).unwrap_or((24, 80))
    }

    /// Where CURSOR puts the cursor, if the command has it: a number from 0, or without one
    /// the first field whose length is -1 (dfhp326), else `ic`.
    fn cursor_given(&self, c: &Command<Self::Parts>, map: &Map, record: Option<&[u8]>, (top, left): (usize, usize), screen: &Screen) -> Done<Option<usize>> {
        let (lines, columns) = (screen.lines, screen.columns);
        let n = lines * columns;
        Ok(match option(c, "CURSOR") {
            None => None,
            Some(Value::None) => record.and_then(|r| {
                map.symbolic().0.into_iter().find(|s| r[s.length_at..s.length_at + 2] == [0xFF, 0xFF]).map(|s| {
                    let f = &map.fields[s.field];
                    ((top + f.at.0) * columns + left + f.at.1 + s.occurrence * (f.length + 1) + 1) % n
                })
            }),
            Some(_) => {
                let at = self.count(c, "CURSOR")?.unwrap_or_default();
                if !(0..n as i128).contains(&at) {
                    return wrong(format!("CURSOR({at}) is not on the screen of {lines} lines and {columns} columns: {}", c.text));
                }
                Some(at as usize)
            }
        })
    }

    /// SEND MAP ACCUM: the map goes onto the page of the logical message, by the placement
    /// rules (dfhp332) and the overflow of dfhp331; a page which is full goes to the terminal.
    fn accumulates(&mut self, c: &Command<Self::Parts>, mapset: &Mapset, map: &Map, record: Option<&[u8]>) -> Done<()> {
        let Some(size) = map.size else {
            // "SIZE ... must be specified ... if the map is used with SEND MAP ACCUM" (dfhp47g)
            return wrong(format!("the map {} needs SIZE for ACCUM: {}", map.name, c.text));
        };
        let page_size = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.page).unwrap_or((24, 80));
        // Intercepted: HANDLE CONDITION OVERFLOW, or NOFLUSH with RESP or NOHANDLE (dfhp331).
        let is_intercepted = matches!(self.handling().now.conditions.get("OVERFLOW"), Some(Handle::Label(_))) || (has(c, "NOFLUSH") && c.handled);
        let trailer = mapset.maps.iter().filter(|m| m.is_trailer).filter_map(|m| m.size).map(|s| s.0).max().unwrap_or(0);
        let is_paging = has(c, "PAGING");
        let reqid = self.name_in(c, "REQID")?.unwrap_or_else(|| "**".into());
        let state = self.state_mut();
        let message = state.message.get_or_insert_with(|| Message::new(page_size, is_paging, reqid.clone()));
        // The prefix of REQID is that of the first command, `**` by default (dfhp4_sendmap).
        if message.reqid != reqid {
            return raised("IGREQID", 0);
        }
        message.is_changed |= message.is_paging != is_paging;
        // Overflow processing lasts until a map which is neither header nor trailer (dfhp331).
        if !map.is_header && !map.is_trailer {
            message.is_overflowing = false;
        }
        message.erases |= has(c, "ERASE");
        let mut out = Vec::new();
        loop {
            let message = self.state_mut().message.as_mut().expect("it is there");
            // Room for the largest trailer, unless this is one, or nothing intercepts, or in
            // overflow processing (dfhp331).
            let reserved = if !map.is_trailer && is_intercepted && !message.is_overflowing { trailer } else { 0 };
            match message.page.place(map, size, reserved) {
                Fit::TooWide => return raised("INVMPSZ", 0),
                Fit::At(line, column) => {
                    let page = &mut message.page;
                    let ic = write_fields(&mut page.screen, Some(&mut page.written), map, record, (line, column), (has(c, "MAPONLY"), has(c, "DATAONLY")), &c.text)?;
                    let in_overflow = message.is_overflowing && map.is_header;
                    page.take(Placed { line, column, lines: size.0, columns: size.1, is_right: map.is_right, is_header: map.is_header, is_trailer: map.is_trailer, in_overflow });
                    message.ic = ic.or(message.ic);
                    // CURSOR and the WCC are those of the last command (APG 5.3, "BMS logical messages").
                    let ctrl = if WCC.iter().any(|o| has(c, o)) { None } else { map.ctrl.or(Some(mapset.ctrl)) };
                    message.frsets = has(c, "FRSET") || ctrl.is_some_and(|c| c.frset);
                    let screen = message.page.screen.clone();
                    let cursor = self.cursor_given(c, map, record, (line, column), &screen)?;
                    self.state_mut().message.as_mut().expect("it is there").cursor = cursor;
                    return Ok(self.tells(c, &out)?);
                }
                Fit::NewPage if is_intercepted && !message.is_overflowing => {
                    // The map is not sent (dfhp331).
                    message.is_overflowing = true;
                    if !out.is_empty() {
                        self.tells(c, &out)?;
                    }
                    return raised("OVERFLOW", 0);
                }
                Fit::NewPage if message.page.maps.is_empty() => {
                    if is_intercepted {
                        // INVMPSZ also if it is too long while overflow is intercepted (dfhp4_sendmap).
                        return raised("INVMPSZ", 0);
                    }
                    return wrong(format!("not supported: the map {} is longer than the page, which no page says what BMS does with: {}", map.name, c.text));
                }
                Fit::NewPage => out.extend(self.sends_page()?),
            }
        }
    }

    /// The page of the logical message is complete, and a new one begins. With TERMINAL it goes
    /// to the terminal: what is shown of it; with PAGING into temporary storage (dfhp37j).
    fn sends_page(&mut self) -> Done<Vec<String>> {
        let (lines, columns) = self.screen_size();
        let message = self.state_mut().message.as_mut().expect("there is a logical message");
        let page = std::mem::replace(&mut message.page, Page::new(message.size.0, message.size.1));
        if (page.screen.lines, page.screen.columns) != (lines, columns) {
            return wrong(format!("not supported: a page of {} lines and {} columns on a screen of {lines} and {columns}", page.screen.lines, page.screen.columns));
        }
        message.pages += 1;
        let cursor = message.cursor.or(message.ic).unwrap_or(0);
        message.ic = None;
        let (number, erases, frsets) = (message.pages, message.erases, message.frsets);
        if message.is_paging {
            message.stored.push((page, cursor));
            return Ok(Vec::new());
        }
        Ok(self.shows_page(&page, cursor, erases, frsets, number))
    }

    /// A page goes onto the screen: what is shown of it.
    fn shows_page(&mut self, page: &Page, cursor: usize, erases: bool, frsets: bool, number: usize) -> Vec<String> {
        let (lines, columns) = (page.screen.lines, page.screen.columns);
        let mut screen = match self.state_mut().screen.take() {
            Some(s) if !erases && s.lines == lines && s.columns == columns => s,
            _ => Screen::new(lines, columns),
        };
        if frsets {
            screen.reset_modified();
        }
        for (i, _) in page.written.iter().enumerate().filter(|(_, w)| **w) {
            screen.data[i] = page.screen.data[i];
            screen.attributes[i] = page.screen.attributes[i];
        }
        screen.cursor = cursor;
        let mut out = vec![format!("page {number}")];
        out.extend(screen.shown(self.source_encoding()));
        out.push(format!("cursor {:02},{:02}", cursor / columns + 1, cursor % columns + 1));
        self.state_mut().screen = Some(screen);
        out
    }

    /// SEND PAGE: the last page of the logical message is complete, and the message ends
    /// (dfhp37j). With TERMINAL it goes to the terminal; with PAGING CSPG shows the pages
    /// (dfhp320). `None` if there is no logical message of ACCUM.
    fn sends_last_page(&mut self, c: &Command<Self::Parts>) -> Option<Done<()>> {
        let message = self.state().message.as_ref()?;
        let is_paging = message.is_paging;
        // INVREQ: the disposition changed, or TRAILER on a message of SEND MAP only
        // (dfhp4_sendpage), which all of them are here.
        if message.is_changed || has(c, "TRAILER") {
            return Some(raised("INVREQ", 0));
        }
        Some(self.ends_message(c, is_paging))
    }

    fn ends_message(&mut self, c: &Command<Self::Parts>, is_paging: bool) -> Done<()> {
        for (a, b) in [("RETAIN", "RELEASE"), ("AUTOPAGE", "NOAUTOPAGE")] {
            if has(c, a) && has(c, b) {
                return wrong(format!("SEND PAGE has either {a} or {b}: {}", c.text));
            }
        }
        if has(c, "TRANSID") && !has(c, "RELEASE") {
            return wrong(format!("TRANSID of SEND PAGE is for RELEASE (dfhp320): {}", c.text));
        }
        if !is_paging {
            if let Some(o) = ["RETAIN", "RELEASE", "OPERPURGE", "AUTOPAGE", "NOAUTOPAGE"].into_iter().find(|o| has(c, o)) {
                return wrong(format!("not supported: {o} for a logical message of TERMINAL, as the pages read describe it for PAGING: {}", c.text));
            }
        }
        let out = self.sends_page()?;
        let message = self.state_mut().message.take().expect("there is a logical message");
        if !is_paging {
            return Ok(self.tells(c, &out)?);
        }
        let chain = self.state_mut().paged.take();
        // In a transaction which the chain request started, the message makes a new level, or
        // is queued (SC33-0511-1 (1991) pp. 127-128).
        let is_chaining = chain.as_ref().is_some_and(|c| c.is_chaining);
        if chain.is_some() && !is_chaining {
            self.state_mut().paged = chain;
            return wrong(format!("not supported: a second logical message of PAGING, while CSPG has not shown the first: {}", c.text));
        }
        let mut chain = chain.unwrap_or_default();
        let Some(codes) = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.paging.clone()) else {
            return wrong(format!("PAGING needs `cics.paging` in the description, with the codes of CSPG: {}", c.text));
        };
        // AUTOPAGE and NOAUTOPAGE are not for 3270 displays (dfhp4_sendpage).
        let paged = Paged { pages: message.stored, erases: message.erases, frsets: message.frsets, shown: None, operpurge: has(c, "OPERPURGE") };
        if has(c, "RETAIN") || has(c, "RELEASE") {
            // "If the new transaction uses BMS in PAGING mode, and RETAIN or RELEASE is specified
            // in the SEND PAGE command in the application program, the output will be chained to
            // existing output, and a new level of chaining will be created" (SC33-0511-1 (1991)
            // p. 127).
            let top = chain.levels.len();
            chain.levels.push(paged);
            chain.current = top;
            // The first page goes to the terminal at once (dfhp320).
            let mut out = self.shows(&mut chain.levels[top], 0);
            if has(c, "RELEASE") {
                // The task ends, and CSPG shows the others (dfhp320).
                self.tells(c, &out)?;
                self.state_mut().paged = Some(chain);
                return Ok(());
            }
            // RETAIN: what CSPG does, within the task, until the message is purged (dfhp320,
            // dfhp322).
            chain.retained = Some(top);
            while chain.levels.len() > top {
                let Some(input) = self.next_input() else {
                    self.tells(c, &out)?;
                    return wrong(format!("SEND PAGE RETAIN waits for the operator, but the description has no more inputs: {}", c.text));
                };
                out.push(typed(&input, self.source_encoding()));
                match self.cspg(&mut chain, &input, &codes, &c.text)? {
                    Request::Done(shown) => out.extend(shown),
                    Request::Chained => unreachable!("CSPG refuses the chain request while RETAIN waits"),
                    // "A transaction is displaying pages at the terminal. Before the operator can
                    // continue with the transaction, the message must be purged" (DFHTP4115).
                    Request::Other if chain.levels[top].operpurge => out.push("DFHTP4115".into()),
                    Request::Other if top > 0 => {
                        self.tells(c, &out)?;
                        return wrong(format!("not supported: the input in line {}, which is no request of CSPG, while there are levels of the chain below that of RETAIN: SC33-0511-1 (1991) p. 128 says only that the levels above the current one are deleted, and no page says what becomes of the others: {}", input.line, c.text));
                    }
                    // It deletes the message, and the program receives it (dfhp322).
                    Request::Other => {
                        chain.levels.pop();
                        self.gives_back_input();
                    }
                }
            }
            chain.retained = None;
            if !chain.levels.is_empty() || !chain.queued.is_empty() || chain.is_chaining {
                self.state_mut().paged = Some(chain);
            }
            return Ok(self.tells(c, &out)?);
        }
        let pages = paged.pages.len();
        if is_chaining {
            // "If neither RETAIN nor RELEASE is specified, the output from the second transaction
            // is queued as a new message for the terminal, and is not received until all earlier
            // messages have been terminated" (SC33-0511-1 (1991) p. 128).
            chain.queued.push(paged);
        } else {
            chain.levels.push(paged);
        }
        self.state_mut().paged = Some(chain);
        Ok(self.tells(c, &[format!("{pages} pages for CSPG")])?)
    }

    /// PURGE MESSAGE: the logical message is gone, with the pages in temporary storage
    /// (dfhp4_purgemessage).
    fn purges_message(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        if self.state_mut().message.take().is_none() {
            return wrong(format!("not supported: PURGE MESSAGE without a logical message, which no page says what CICS does with: {}", c.text));
        }
        Ok(self.tells(c, &[])?)
    }

    /// The page of the message, from 0, goes onto the screen.
    fn shows(&mut self, paged: &mut Paged, n: usize) -> Vec<String> {
        paged.shown = Some(n);
        let (page, cursor) = paged.pages[n].clone();
        self.shows_page(&page, cursor, paged.erases, paged.frsets, n + 1)
    }

    /// The next input of the description, if there is one.
    fn next_input(&mut self) -> Option<Input> {
        let (d, taken) = self.taken()?;
        let input = d.cics.as_ref()?.inputs.as_ref()?.get(taken.inputs).cloned()?;
        taken.inputs += 1;
        Some(input)
    }

    fn gives_back_input(&mut self) {
        if let Some((_, taken)) = self.taken() {
            taken.inputs -= 1;
        }
    }

    /// What CSPG does with an input: a request to retrieve a page, to purge a message, to chain
    /// a transaction or to copy the page (dfha72e, dfha72c; SC33-0511-1 (1991) pp. 123-131),
    /// which begins with the code of PGRET, PGPURGE, PGCHAIN or PGCOPY, after ENTER. The chain
    /// has a level.
    fn cspg(&mut self, chain: &mut Chain, input: &Input, codes: &Paging, text: &str) -> Done<Request> {
        let typed = match &input.what {
            Entered::Text(t) if input.key.0 == "ENTER" => self.typed_text(t, input.line)?.trim_end().to_string(),
            _ => return Ok(Request::Other),
        };
        let line = input.line;
        let refused = |what: &str| wrong(format!("not supported: the request {typed} of CSPG in line {line}, {what}: {text}"));
        // A message of CSPG on the screen; the paging goes on ("Other processing continues").
        let tells = |message: &str| Ok(Request::Done(vec![message.to_string()]));
        let is_shown = chain.levels[chain.current].shown.is_some();
        // The number of a message is made up by CICS, and only the display of P/Q, which no page
        // shows, tells it (SC33-0511-1 (1991) p. 126).
        let names_message = "which names a message by the number which CICS gives it";
        if let Some(rest) = typed.strip_prefix(&codes.purge) {
            if rest.contains(',') {
                return refused(names_message);
            }
            let mut out = vec!["purged".to_string()];
            match rest {
                // "Terminate all logical messages destined for and being displayed on that
                // terminal" (SC33-0511-1 (1991) p. 130); DFHTP4122.
                "A" => {
                    chain.levels.clear();
                    chain.queued.clear();
                    out.push("DFHTP4122".into());
                }
                // "The logical message being displayed on that terminal and all logical messages
                // chained to it" (p. 130).
                "B" => chain.levels.clear(),
                // "Terminate the current (level) logical message and any messages chained below
                // it" (p. 130).
                "C" => chain.levels.truncate(chain.current),
                // "Terminate all logical messages chained to the base logical message" (p. 130).
                "H" if chain.levels.len() == 1 => out.clear(),
                "H" => chain.levels.truncate(1),
                // "Terminate all logical messages queued for immediate delivery (routed) to the
                // terminal" (p. 130): none are, as ROUTE is refused and CMSG is not there.
                "R" if !is_shown => return refused("before a page is shown, when no page is being displayed which it shows again"),
                "R" => out.clear(),
                // "Page PURGE function must be A, B, C, H, or R" (DFHTP4111).
                _ => return tells("DFHTP4111"),
            }
            // "After an erase, the last message still in the chain is displayed" (p. 129); with
            // H "the page of the base message that was most recently displayed", with R "the page
            // that was being displayed" (p. 130).
            if !chain.levels.is_empty() {
                if rest != "R" {
                    chain.current = chain.levels.len() - 1;
                }
                let level = &mut chain.levels[chain.current];
                if let Some(n) = level.shown {
                    out.extend(self.shows(level, n));
                }
            }
            return Ok(Request::Done(out));
        }
        if let Some(rest) = codes.chain.as_deref().and_then(|c| typed.strip_prefix(c)) {
            // "If RETAIN is specified, no further chaining ... can be performed until the second
            // logical message has been terminated. Further chaining requests are rejected"
            // (p. 127).
            if chain.retained.is_some() {
                return refused("while SEND PAGE RETAIN waits, when \"further chaining requests are rejected\" (SC33-0511-1 (1991) p. 127) with a message which no page names");
            }
            // "You can chain a new transaction only while you are viewing the last logical level"
            // (p. 129).
            if !is_shown {
                return refused("before a page is shown, as one chains \"while you are viewing\" a level (SC33-0511-1 (1991) p. 129)");
            }
            let transaction = rest.split(' ').next().unwrap_or_default().to_uppercase();
            // Up to 4 bytes in the encoding of the source, which is checked below: '取引' is 4 in Shift_JIS.
            if transaction.is_empty() || transaction.chars().count() > 4 {
                return refused("which names no transaction, as no page says what CSPG does then");
            }
            // "Messages at levels higher than the current level are automatically purged (if
            // OPERPURGE has not been specified ...), or you will be asked to purge them" (p. 127).
            if chain.levels[chain.current + 1..].iter().any(|p| p.operpurge) {
                return refused("below a level of OPERPURGE, when \"you will be asked to purge them\" (SC33-0511-1 (1991) p. 127) in a way which no page shows");
            }
            let cics = self.description().and_then(|d| d.cics.as_ref());
            let Some(terminal) = cics.and_then(|c| c.terminal.clone()) else {
                return refused("as the description has no `terminal`, at which the transaction is started");
            };
            let name = cics.and_then(|c| c.transactions.get(&transaction)).cloned();
            let Some((program, has_cics)) = name.and_then(|n| self.program_named(&n)) else {
                return refused("as `transactions` of the description gives no program of the sources for the transaction");
            };
            if !has_cics {
                return refused("whose program has nothing of CICS");
            }
            let transaction_bytes = self.text_in_program("the transaction of the chain request of CSPG", &transaction)?;
            let terminal_bytes = self.text_in_program("`cics.terminal`", &terminal)?;
            if transaction_bytes.len() > 4 {
                return refused("whose transaction has more than 4 bytes in the encoding in which the source is read");
            }
            chain.levels.truncate(chain.current + 1);
            chain.is_chaining = true;
            self.chains(transaction_bytes, program, (terminal, terminal_bytes));
            return Ok(Request::Chained);
        }
        if let Some(to) = codes.copy.as_deref().and_then(|c| typed.strip_prefix(c)) {
            // "The terminal identifier termid is unknown or is not supported" (DFHTP4112): the
            // description has one terminal.
            let own = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.terminal.clone());
            return match own {
                Some(own) if own.trim_end() != to.trim_end() => tells("DFHTP4112"),
                Some(_) => refused("which copies the page to the terminal itself, as no page says what CSPG does then"),
                None => refused("as the description has no `terminal`, which it copies to if it is that one"),
            };
        }
        let Some(mut rest) = typed.strip_prefix(&codes.retrieve) else { return Ok(Request::Other) };
        let is_number = |r: &str| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit());
        let starts_number = |r: &str| r.starts_with(|c: char| c.is_ascii_digit() || c == '+' || c == '-');
        // The level of the chain, in parentheses: n, +n, -n, P, C (the default), N or L
        // (SC33-0511-1 (1991) p. 124).
        let mut level = chain.current;
        if let Some(after) = rest.strip_prefix('(') {
            let Some((a, b)) = after.split_once(')') else { return refused("whose level has no `)`") };
            let current = chain.current + 1;
            let signed = a.strip_prefix(['+', '-']).unwrap_or(a);
            let wanted = match a {
                "C" => Some(current),
                "P" => current.checked_sub(1),
                "N" => Some(current + 1),
                "L" => Some(chain.levels.len()),
                // "The system expected a decimal value (for a page or chain number)" (DFHTP4127).
                _ if starts_number(a) && !is_number(signed) => return tells("DFHTP4127"),
                _ if is_number(a) => a.parse().ok(),
                _ if a.starts_with('+') => signed.parse().ok().map(|n: usize| current + n),
                _ if a.starts_with('-') => signed.parse().ok().and_then(|n| current.checked_sub(n)),
                _ => return refused("whose level is none of n, +n, -n, P, C, N and L (SC33-0511-1 (1991) p. 124), as no page says what CSPG tells then"),
            };
            // "Chain value chain is less than 1 or greater than the level of chaining allowed"
            // (DFHTP4107).
            match wanted {
                Some(n) if (1..=chain.levels.len()).contains(&n) => level = n - 1,
                _ => return tells("DFHTP4107"),
            }
            rest = b;
        }
        // "Your message request cannot be done while another message is being displayed"
        // (DFHTP4116): a message by its number, or the display of P/Q.
        if rest.contains(',') || rest == "Q" {
            return match (is_shown, rest) {
                (true, _) => tells("DFHTP4116"),
                (false, "Q") => refused("which lists the messages for the terminal, in pages which no page shows (SC33-0511-1 (1991) p. 126, DFHTP4117)"),
                (false, _) => refused(names_message),
            };
        }
        let last = chain.levels[level].pages.len();
        let shown = chain.levels[level].shown;
        let signed = rest.strip_prefix(['+', '-']).unwrap_or(rest);
        let wanted = match (rest, shown) {
            ("", _) => return refused("which has no operation (dfha72e)"),
            ("X", _) => return Ok(Request::Other),
            ("A", _) => return refused("which is for printers"),
            // "The system expected a decimal value for a page or chain number" (DFHTP4127).
            (_, _) if starts_number(rest) && !is_number(signed) => return tells("DFHTP4127"),
            // "Page RETRIEVE function must be A, C, L, N, P, Q, or a number" (DFHTP4110).
            (_, _) if !matches!(rest, "C" | "L" | "N" | "P") && !is_number(signed) => return tells("DFHTP4110"),
            ("L", _) => Some(last),
            (_, _) if is_number(rest) => rest.parse::<usize>().ok(),
            (_, None) => return refused("before a page is shown, which no page says what it shows"),
            ("N", Some(n)) => Some(n + 2),
            ("P", Some(n)) => Some(n),
            ("C", Some(n)) => {
                // The screen is cleared, and the page shown again (dfha72e).
                self.state_mut().screen = None;
                Some(n + 1)
            }
            (_, Some(n)) => match (rest.as_bytes().first(), rest[1..].parse::<usize>()) {
                (Some(b'+'), Ok(k)) if rest[1..].bytes().all(|b| b.is_ascii_digit()) => Some(n + 1 + k),
                (Some(b'-'), Ok(k)) if rest[1..].bytes().all(|b| b.is_ascii_digit()) => (n + 1).checked_sub(k),
                _ => return refused("which is none of n, +n, -n, N, P, C and L (dfha72e)"),
            },
        };
        match wanted {
            Some(p) if (1..=last).contains(&p) => {
                chain.current = level;
                Ok(Request::Done(self.shows(&mut chain.levels[level], p - 1)))
            }
            // "Requested page pageno does not exist (it is less than 1 or more than the number
            // of pages in the message)": "The last valid page displayed is still the current
            // page" (DFHTP4108).
            _ => tells("DFHTP4108"),
        }
    }

    /// The message which comes next: when all levels of the chain are terminated, the first one
    /// queued ("not received until all earlier messages have been terminated", SC33-0511-1
    /// (1991) p. 128). CSPG shows its first page by itself with ATI, else at a request of the
    /// operator (dfhp320).
    fn comes_next(&mut self, chain: &mut Chain, codes: &Paging, out: &mut Vec<String>) -> Result<(), Problem> {
        if chain.levels.is_empty() && !chain.queued.is_empty() {
            chain.levels.push(chain.queued.remove(0));
            chain.current = 0;
        }
        let Some(level) = chain.levels.get_mut(chain.current) else { return Ok(()) };
        if level.shown.is_none() {
            match codes.ati {
                Some(true) => out.extend(self.shows(level, 0)),
                Some(false) => {}
                None => return Err(Problem::Text("the description needs `ati` in `cics.paging`, as CSPG starts by itself at the end of the task only with ATI (dfhp320)".into())),
            }
        }
        Ok(())
    }

    /// The task ended: CSPG shows the pages of the messages of PAGING which SEND PAGE left, as
    /// the inputs after the task ask (dfhp320, dfha724). After a chain request it waits for the
    /// transaction, and goes on when that has ended: "When the new transaction terminates,
    /// anything else you enter will be interpreted as a paging command" (SC33-0511-1 (1991)
    /// p. 127).
    fn cspg_after_task(&mut self) -> Result<(), Problem> {
        let Some(mut chain) = self.state_mut().paged.take() else { return Ok(()) };
        chain.is_chaining = false;
        let codes = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.paging.clone()).expect("SEND PAGE looked for it");
        let mut out = Vec::new();
        self.comes_next(&mut chain, &codes, &mut out)?;
        while let Some(input) = self.next_input() {
            out.push(typed(&input, self.source_encoding()));
            if chain.levels.is_empty() {
                let typed = match &input.what {
                    Entered::Text(t) if input.key.0 == "ENTER" => self.typed_text(t, input.line)?.trim_end().to_string(),
                    _ => String::new(),
                };
                // "Attempting to PURGE, COPY or CHAIN, but no pages are currently connected to this
                // terminal" (DFHTP4103).
                let others = [Some(&codes.purge), codes.chain.as_ref(), codes.copy.as_ref()];
                if others.into_iter().flatten().any(|c| typed.starts_with(c.as_str())) {
                    out.push("DFHTP4103".into());
                    continue;
                }
                match typed.strip_prefix(&codes.retrieve) {
                    Some("Q") => {
                        return Err(Problem::Text(format!("not supported: the request {typed} of CSPG in line {}, which lists the messages for the terminal, in pages which no page shows (SC33-0511-1 (1991) p. 126, DFHTP4117)", input.line)));
                    }
                    // No pages are waiting (dfha7p5, DFHTP4104).
                    Some(_) => out.push("DFHTP4104".into()),
                    None => break,
                }
                continue;
            }
            match self.cspg(&mut chain, &input, &codes, "after the task").map_err(problem)? {
                Request::Done(shown) => {
                    out.extend(shown);
                    self.comes_next(&mut chain, &codes, &mut out)?;
                }
                // The transaction is started, and CSPG goes on after it.
                Request::Chained => break,
                // "While messages were being displayed at the terminal, the operator entered data
                // that was not a paging command ... at least one of the messages on the terminal is
                // marked that the operator must specifically purge it" (DFHTP4114).
                Request::Other if chain.levels.iter().any(|p| p.operpurge) => out.push("DFHTP4114".into()),
                Request::Other if chain.levels.len() > 1 => {
                    return Err(Problem::Text(format!("not supported: the input in line {}, which is no request of CSPG, while the chain has levels: SC33-0511-1 (1991) p. 128 says only that the levels above the current one are deleted, and no page says what becomes of the others", input.line)));
                }
                Request::Other if !chain.queued.is_empty() => {
                    return Err(Problem::Text(format!("not supported: the input in line {}, which is no request of CSPG, while a message is queued, as no page says when that comes then", input.line)));
                }
                // It deletes the message (dfhp322); what comes after is for another task.
                Request::Other => {
                    out.push("purged".into());
                    break;
                }
            }
        }
        writeln!(self.out(), "CSPG")?;
        for l in out {
            writeln!(self.out(), "    {l}")?;
        }
        if chain.is_chaining {
            self.state_mut().paged = Some(chain);
        }
        Ok(())
    }

    /// RECEIVE MAP with the macros of the mapset: the fields which the input has, and those
    /// whose modified data tag is on, into the symbolic map.
    fn receives_map(&mut self, c: &Command<Self::Parts>, mapset: &Mapset, input: &Input) -> Done<()> {
        let line = input.line;
        let wanted = self.name_in(c, "MAP")?.unwrap_or_default().to_uppercase();
        let Some(map) = mapset.maps.iter().find(|m| m.name == wanted) else {
            return wrong(format!("the mapset {} has no map {wanted}: {}", mapset.name, c.text));
        };
        let values: &[(ItemName, Given)] = match &input.what {
            Entered::Nothing => &[],
            Entered::Text(_) => return wrong(format!("the input in line {line} of the description of the input has no `values` for a map: {}", c.text)),
            Entered::Fields(m, values) => {
                if m.as_ref().is_some_and(|m| !m.eq_ignore_ascii_case(&wanted)) {
                    return wrong(format!("the input in line {line} of the description of the input is for another map: {}", c.text));
                }
                values
            }
        };
        // CLEAR and the PA keys send only the AID (dfhp31g), which is MAPFAIL (dfhp31o).
        if input.key.0 == "CLEAR" || input.key.0.starts_with("PA") {
            return raised("MAPFAIL", 0);
        }
        let (lines, columns) = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.screen).unwrap_or((24, 80));
        let (top, left) = placed(map, lines, columns, &c.text)?;
        let n = lines * columns;
        let (symbolic, needed) = map.symbolic();
        let size = self.area_in(c, "INTO")?.expect("it was added");
        if size != needed {
            return wrong(format!("the record of INTO has {size} bytes, but the symbolic map of {} in the mapset {} has {needed}: {}", map.name, mapset.name, c.text));
        }
        let place = |s: &Symbolic| {
            let f = &map.fields[s.field];
            ((top + f.at.0) * columns + left + f.at.1 + s.occurrence * (f.length + 1)) % n
        };
        let mut screen = self.state_mut().screen.take().filter(|s| s.lines == lines && s.columns == columns);
        let mut got: Vec<Option<Vec<u8>>> = vec![None; symbolic.len()];
        let mut flags = vec![0u8; symbolic.len()];
        for (name, value) in values {
            let wrong_name = || wrong(format!("in the input in line {line} of the description of the input, {} is not the data of a field of the map {}, such as NAMEI: {}", name.text, map.name, c.text));
            let Some(field) = name.name.strip_suffix('I') else { return wrong_name() };
            let occurrence = match name.subscripts.as_slice() {
                [] => 0,
                [k] if *k >= 1 => *k as usize - 1,
                _ => return wrong_name(),
            };
            let Some(i) = symbolic.iter().position(|s| map.fields[s.field].name.as_deref() == Some(field) && s.occurrence == occurrence) else { return wrong_name() };
            let f = &map.fields[symbolic[i].field];
            let at = place(&symbolic[i]);
            let attribute = screen.as_ref().and_then(|s| s.attributes[at]).unwrap_or(f.attribute);
            if attribute & bits::PROTECTED != 0 {
                return wrong(format!("in the input in line {line} of the description of the input, {} is protected, so nothing can be typed into it: {}", name.text, c.text));
            }
            let data = match value {
                // Typed into the screen in the characters of the program: those of the encoding in which
                // its source is read, as the literals of the program, so the length of the field and NAMEL
                // count these bytes.
                Given::Text(t) => self.text_in_program(&format!("{} in the input in line {line} of the description of the input", name.text), t)?,
                Given::Bytes(b) => b.clone(),
                Given::Chars(_) => unreachable!("only a database gives the bytes of a text"),
                Given::Number(_) | Given::Long(_) => return wrong(format!("in the input in line {line} of the description of the input, {} is a number, but what is typed is a text: {}", name.text, c.text)),
            };
            if data.len() > f.length {
                return wrong(format!("in the input in line {line} of the description of the input, {} has {} characters, but the field has {}: {}", name.text, data.len(), f.length, c.text));
            }
            if data.is_empty() {
                // The field was erased: DFHBMEOF (dfhp31j).
                flags[i] |= 0x80;
            }
            if let Some(s) = screen.as_mut() {
                for k in 0..f.length {
                    s.data[(at + 1 + k) % n] = data.get(k).copied().unwrap_or(0);
                }
                if let Some(a) = s.attributes[at].as_mut() {
                    *a |= bits::MODIFIED;
                }
            }
            got[i] = Some(data);
        }
        // The fields whose modified data tag is on come as well, without their nulls (dfhp31g).
        if let Some(s) = &screen {
            for (i, sym) in symbolic.iter().enumerate() {
                if got[i].is_some() {
                    continue;
                }
                let at = place(sym);
                if s.attributes[at].is_some_and(|a| a & bits::MODIFIED != 0) {
                    let length = map.fields[sym.field].length;
                    got[i] = Some((0..length).map(|k| s.data[(at + 1 + k) % n]).filter(|&b| b != 0).collect());
                }
            }
        }
        // CURSLOC=YES: the field with the cursor has DFHBMCUR, and comes even if nothing was
        // typed into it (dfhp47g).
        if let (true, Some(cursor)) = (map.cursloc, input.cursor) {
            if let Some(i) = symbolic.iter().position(|s| {
                let at = place(s);
                (1..=map.fields[s.field].length).any(|k| (at + k) % n == cursor as usize)
            }) {
                flags[i] |= 0x02;
                got[i].get_or_insert_with(Vec::new);
            }
        }
        if let Some(s) = screen {
            self.state_mut().screen = Some(s);
        }
        if got.iter().all(Option::is_none) {
            // The record is not cleared then (dfhp31o).
            return raised("MAPFAIL", 0);
        }
        let record = self.part_of(c, "INTO", size)?;
        let bytes = self.bytes_mut(record, size);
        bytes.fill(0);
        for (i, data) in got.iter().enumerate() {
            let Some(data) = data else { continue };
            let s = &symbolic[i];
            let f = &map.fields[s.field];
            bytes[s.length_at..s.length_at + 2].copy_from_slice(&(data.len() as i16).to_be_bytes());
            bytes[s.attribute_at] = flags[i];
            if data.is_empty() {
                continue;
            }
            // JUSTIFY: to the left with blanks, or to the right with zeros (dfhp473).
            let field = &mut bytes[s.data_at..s.data_at + f.length];
            field.fill(if f.is_zero { b'0' } else { b' ' });
            let start = if f.is_right { f.length - data.len() } else { 0 };
            field[start..start + data.len()].copy_from_slice(data);
        }
        Ok(())
    }
}

impl<E: Executes + ?Sized> Maps for E {}

/// Where a map goes on the screen without ACCUM: its first line and column, from 0. Such a map
/// is alone on its page (dfhp330), so NEXT is the first line or column.
fn placed(map: &Map, lines: usize, columns: usize, text: &str) -> Done<(usize, usize)> {
    let (map_lines, map_columns) = map.size.unwrap_or((0, 0));
    let number = |p: Place, what: &str| -> Done<usize> {
        match p {
            Place::Number(n) => Ok(n - 1),
            Place::Next => Ok(0),
            Place::Same => wrong(format!("not supported: {what}=SAME without ACCUM, as no map is before it on its page (dfhp330): {text}")),
        }
    };
    let (line, column) = (number(map.line, "LINE")?, number(map.column, "COLUMN")?);
    let top = if map.is_bottom { lines.saturating_sub(map_lines) } else { line };
    if column + map_columns > columns {
        // "the map is too wide for the terminal" (dfhp4_sendmap)
        return raised("INVMPSZ", 0);
    }
    if top + map_lines > lines {
        return wrong(format!("not supported: the map {} goes below the screen of {lines} lines, which no page says what BMS does with without ACCUM: {text}", map.name));
    }
    let left = if map.is_right { columns - column - map_columns } else { column };
    Ok((top, left))
}

/// Writes the fields of a map onto a screen or page, as dfhp3c3 has it, and marks the places
/// written: the place of the cursor by IC, if a field has it.
fn write_fields(
    screen: &mut Screen,
    mut written: Option<&mut Vec<bool>>,
    map: &Map,
    record: Option<&[u8]>,
    (top, left): (usize, usize),
    (_, is_data_only): (bool, bool),
    text: &str,
) -> Done<Option<usize>> {
    let columns = screen.columns;
    let n = screen.lines * columns;
    let mut cursor = None;
    let symbolic = map.symbolic().0;
    for (i, f) in map.fields.iter().enumerate() {
        for occurrence in 0..f.occurs {
            let at = ((top + f.at.0) * columns + left + f.at.1 + occurrence * (f.length + 1)) % n;
            let given = match (record, f.name.is_some()) {
                (Some(r), true) => {
                    let s = symbolic.iter().find(|s| s.field == i && s.occurrence == occurrence).expect("a named field is in the symbolic map");
                    Some((r[s.attribute_at], &r[s.data_at..s.data_at + f.length]))
                }
                _ => None,
            };
            let attribute = match given {
                Some((a, _)) if !FLAGS.contains(&a) => match attribute_bits(a) {
                    Some(bits) => Some(bits),
                    None => {
                        let name = f.name.as_deref().unwrap_or_default();
                        return wrong(format!("{name}A has X'{a:02X}', which is not an attribute byte of a 3270: {text}"));
                    }
                },
                _ if is_data_only => None,
                _ => Some(f.attribute),
            };
            if let Some(a) = attribute {
                screen.attributes[at] = Some(a);
                screen.data[at] = 0;
                if let Some(w) = written.as_deref_mut() {
                    w[at] = true;
                }
            }
            // The data of the program if its first byte is not null, else that of the map.
            let data: Option<Vec<u8>> = match given {
                Some((_, d)) if d.first().is_some_and(|&b| b != 0) => Some(d.to_vec()),
                _ if is_data_only => None,
                _ => {
                    let mut d = f.initial.clone();
                    d.resize(f.length, 0);
                    Some(d)
                }
            };
            for (k, b) in data.into_iter().flatten().enumerate() {
                let p = (at + 1 + k) % n;
                screen.data[p] = b;
                screen.attributes[p] = None;
                if let Some(w) = written.as_deref_mut() {
                    w[p] = true;
                }
            }
            if f.is_cursor && occurrence == 0 {
                cursor = Some((at + 1) % n);
            }
        }
    }
    Ok(cursor)
}

/// A condition is not raised after the task.
fn problem(s: Stop) -> Problem {
    match s {
        Stop::Problem(p) => p,
        Stop::Raised(condition, _) => Problem::Text(format!("the condition {condition} after the task")),
    }
}

/// A logical message of ACCUM, which begins at its first command (APG 5.3, "BMS logical
/// messages"). With the disposition TERMINAL its pages go to the terminal, with PAGING into
/// temporary storage, for CSPG (dfhp4_sendmap).
#[derive(Clone, Debug)]
pub struct Message {
    /// PAGESIZE of the terminal.
    pub size: (usize, usize),
    pub page: Page,
    /// How many are complete.
    pub pages: usize,
    /// After OVERFLOW, until a map which is neither header nor trailer (dfhp331).
    pub is_overflowing: bool,
    /// ERASE of any command, FRSET and CURSOR of the last one.
    pub erases: bool,
    pub frsets: bool,
    pub cursor: Option<usize>,
    /// The last field with IC on the page.
    pub ic: Option<usize>,
    /// PAGING on its first command.
    pub is_paging: bool,
    /// A later command had the other disposition, which SEND PAGE refuses (dfhp4_sendpage).
    pub is_changed: bool,
    /// The complete pages, with PAGING, and where the cursor goes on each.
    pub stored: Vec<(Page, usize)>,
    /// The prefix of REQID of its commands (dfhp4_sendmap).
    pub reqid: String,
}

impl Message {
    pub fn new(size: (usize, usize), is_paging: bool, reqid: String) -> Message {
        Message {
            size,
            page: Page::new(size.0, size.1),
            pages: 0,
            is_overflowing: false,
            erases: false,
            frsets: false,
            cursor: None,
            ic: None,
            is_paging,
            is_changed: false,
            stored: Vec::new(),
            reqid,
        }
    }
}

/// A logical message of PAGING which SEND PAGE completed, which CSPG shows (dfhp320, dfha724).
#[derive(Clone, Debug)]
pub struct Paged {
    pub pages: Vec<(Page, usize)>,
    pub erases: bool,
    pub frsets: bool,
    /// The page which is shown, from 0.
    pub shown: Option<usize>,
    /// OPERPURGE: only the request to purge deletes it (dfhp4_sendpage).
    pub operpurge: bool,
}

/// What CSPG keeps for the terminal: the logical messages of the chain, from the base, and those
/// queued after them (SC33-0511-1 (1991) pp. 127-129).
#[derive(Clone, Debug, Default)]
pub struct Chain {
    pub levels: Vec<Paged>,
    /// The level which is viewed, from 0.
    pub current: usize,
    /// Messages of PAGING without RETAIN or RELEASE which a chained transaction left.
    pub queued: Vec<Paged>,
    /// The level of SEND PAGE RETAIN, while its task waits.
    pub retained: Option<usize>,
    /// The transaction which the chain request named is running.
    pub is_chaining: bool,
}

/// What CSPG did with an input.
pub enum Request {
    /// It showed a page, purged messages or told a message: what is shown.
    Done(Vec<String>),
    /// It started the transaction of a chain request.
    Chained,
    /// It is no request of CSPG.
    Other,
}

/// What the operator did: the key, and what was typed.
fn typed(input: &Input, encoding: Option<&str>) -> String {
    match &input.what {
        Entered::Text(t) => match cobaltite_core::util::decode_strict_with(t, encoding) {
            Ok(text) => format!("{} {text}", input.key.0),
            Err(_) => format!("{} X'{}'", input.key.0, t.iter().map(|b| format!("{b:02X}")).collect::<String>()),
        },
        _ => input.key.0.to_string(),
    }
}
