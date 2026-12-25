//! The statements of LOBs with a database, `[database]` with `connect`: a locator refers to a
//! LOB of the database, which keeps it by the handle of the locator, and each statement is done
//! there (Pro*COBOL Programmer's Guide 10.2, chapter 13). What the database says is an error is
//! the SQLCODE; what the program does wrong by the manual is refused as with the answers.

use super::*;
use crate::sql::database::{state_of_ora, Chars, Failed, LobData, LobDone, LobOp, Texts};
use crate::sql::to_database::lob_kind;

impl<'a, 'b, M: Memory> Executing<'a, 'b, M> {
    /// Whether the LOBs are those of the database of `[database]`.
    pub(in crate::sql) fn lobs_on_database(&self) -> bool {
        self.description.database.as_ref().is_some_and(|d| d.connect.is_some())
    }

    /// The handle of a locator which has a LOB of the database, and its type.
    fn held(&self, s: &Sql<M::Place>, h: &Host<M::Place>) -> Done<(u64, HandleKind)> {
        let (handle, kind) = self.locator(s, h)?;
        if !self.session.locators[&handle].database {
            let why = "no statement gave it a LOB of the database: ALLOCATE gives none, and FREE TEMPORARY takes it (Pro*COBOL Programmer's Guide 10.2, 13-5, 13-13)";
            return wrong(format!("not supported with a database: {}, as {} has no LOB, as {why}", short(&s.text), h.name));
        }
        Ok((handle, kind))
    }

    pub(in crate::sql) fn set_held(&mut self, handle: u64, held: bool) {
        if let Some(locator) = self.session.locators.get_mut(&handle) {
            locator.database = held;
        }
    }

    /// Does `op` on the database: an error of the database is the ending of the statement, with
    /// its message as characters ([`Texts`]).
    pub(in crate::sql) fn on_database(&mut self, s: &Sql<M::Place>, op: LobOp) -> Done<Result<LobDone, Ending>> {
        let texts = Texts::of(self.description);
        // A text for a LOB, as for a statement (GUID-372A5104).
        self.as_they_are()?;
        let Some(db) = self.session.database.as_mut() else {
            return wrong(format!("not supported with a database: {} before CONNECT", short(&s.text)));
        };
        match db.lob(op) {
            Ok(done) => Ok(Ok(done)),
            Err(Failed::Database { code, message }) => Ok(Err(Ending {
                code: -code,
                state: Some(state_of_ora(code).into()),
                message: Some(texts.message(&message)),
                // As bytes only from a connection in the set of NLS_LANG (see `Back` of to_database.rs).
                message_chars: self.exact().then_some(message),
                ..Ending::default()
            })),
            Err(Failed::Refused(why)) => wrong(format!("not supported with a database yet: {why}: {}", short(&s.text))),
        }
    }

    /// The statements of LOBs (13-8 to 13-19), with a database.
    pub(super) fn lob_on_database(&mut self, s: &Sql<M::Place>, l: &LobStatement<M::Place>) -> Done<Result2> {
        let source = Self::role(l, LobRole::Source);
        let target = Self::role(l, LobRole::Target);
        let ended = |ending: Ending| Ok(Result2 { ending, ..Result2::default() });
        // Each arm gives the operation, and what becomes of the locator which it changes.
        let (op, changes): (LobOp, Option<(u64, bool)>) = match l.verb {
            LobVerb::Append => {
                let (src, dst) = (source.expect("APPEND has a source"), target.expect("APPEND has a target"));
                self.same_kind(s, src, dst, "13-8")?;
                let (from, _) = self.held(s, src)?;
                let (to, _) = self.held(s, dst)?;
                (LobOp::Append { from, to }, None)
            }
            LobVerb::Assign => {
                let (src, dst) = (source.expect("ASSIGN has a source"), target.expect("ASSIGN has a target"));
                self.same_kind(s, src, dst, "13-9")?;
                let (from, kind) = self.held(s, src)?;
                let (to, _) = self.locator(s, dst)?;
                (LobOp::Assign { from, to, kind: lob_kind(kind).expect("a locator of a LOB") }, Some((to, true)))
            }
            LobVerb::Close => (LobOp::Close(self.held(s, source.expect("CLOSE has a source"))?.0), None),
            LobVerb::Copy | LobVerb::Load => {
                let (src, dst) = (source.expect("it has a source"), target.expect("it has a target"));
                let amount = self.lob_number(s, Self::role(l, LobRole::Amount).expect("it has an amount"))?;
                let from_at = self.offset(s, Self::role(l, LobRole::SourceAt))?;
                let to_at = self.offset(s, Self::role(l, LobRole::TargetAt))?;
                let (from, from_kind) = self.held(s, src)?;
                let (to, to_kind) = self.held(s, dst)?;
                if l.verb == LobVerb::Copy {
                    self.same_kind(s, src, dst, "13-10")?;
                    (LobOp::Copy { from, to, amount, from_at, to_at }, None)
                } else {
                    if from_kind != HandleKind::Bfile {
                        return self.lob_error(s, &format!("{} is not a BFILE", src.name), "13-7, 13-14");
                    }
                    if to_kind == HandleKind::Bfile {
                        return self.lob_error(s, "a BFILE cannot be written", "13-14");
                    }
                    // An amount of 0 from a BFILE which its locator did not open: refused as with the answers.
                    if amount == 0 {
                        match self.on_database(s, LobOp::IsOpen(from))? {
                            Ok(LobDone::Flag(false)) => return Self::nothing_loaded(s, src),
                            Ok(LobDone::Flag(true)) => {}
                            Ok(_) => unreachable!("ISOPEN is a flag"),
                            Err(ending) => return ended(ending),
                        }
                    }
                    (LobOp::Load { from, to, amount, from_at, to_at }, None)
                }
            }
            LobVerb::CreateTemporary => {
                let src = source.expect("CREATE TEMPORARY has a source");
                let (handle, kind) = self.locator(s, src)?;
                if kind == HandleKind::Bfile {
                    return self.lob_error(s, &format!("{} is a BFILE, and a temporary LOB is a BLOB, CLOB or NCLOB", src.name), "13-10");
                }
                (LobOp::CreateTemporary(handle, lob_kind(kind).expect("a locator of a LOB")), Some((handle, true)))
            }
            LobVerb::Describe => return self.lob_describe_on_database(s, l),
            LobVerb::DisableBuffering | LobVerb::EnableBuffering | LobVerb::FlushBuffer => {
                let why = "the LOB Buffering Subsystem (Pro*COBOL Programmer's Guide 10.2, 13-7), which ODPI-C, through which the database is reached, does not have";
                return wrong(format!("not supported with a database: {}, as it is of {why}", short(&s.text)));
            }
            LobVerb::Erase => {
                let src = source.expect("ERASE has a source");
                let amount_host = Self::role(l, LobRole::Amount).expect("ERASE has an amount");
                let amount = self.lob_number(s, amount_host)?;
                let at = self.offset(s, Self::role(l, LobRole::SourceAt))?;
                let (handle, _) = self.held(s, src)?;
                return match self.on_database(s, LobOp::Erase { handle, amount, at })? {
                    Ok(LobDone::Count(n)) => {
                        self.put_number(amount_host, n)?;
                        Ok(Result2::default())
                    }
                    Ok(_) => unreachable!("ERASE gives how much it erased"),
                    Err(ending) => ended(ending),
                };
            }
            LobVerb::FileCloseAll => (LobOp::FileCloseAll, None),
            LobVerb::FileSet => {
                let file = target.expect("FILE SET has a file");
                let (handle, kind) = self.locator(s, file)?;
                if kind != HandleKind::Bfile {
                    return self.lob_error(s, &format!("{} is not a BFILE", file.name), "13-13");
                }
                let directory = self.host_text(&Self::role(l, LobRole::Directory).expect("FILE SET has an alias").value)?;
                let filename = self.host_text(&Self::role(l, LobRole::Filename).expect("FILE SET has a file name").value)?;
                if directory.len() > ALIAS || filename.len() > FILENAME {
                    return self.lob_error(s, "the alias of the DIRECTORY is longer than 30 bytes, or the FILENAME longer than 255", "13-13");
                }
                (LobOp::FileSet { handle, directory, filename }, Some((handle, true)))
            }
            LobVerb::FreeTemporary => {
                let (handle, _) = self.held(s, source.expect("FREE TEMPORARY has a source"))?;
                // The locator is not initialized then (13-13).
                (LobOp::FreeTemporary(handle), Some((handle, false)))
            }
            LobVerb::Open { write } => {
                let (handle, kind) = self.held(s, source.expect("OPEN has a source"))?;
                if kind == HandleKind::Bfile && write {
                    return self.lob_error(s, "a BFILE cannot be written, so it cannot be opened READ WRITE", "13-14");
                }
                (LobOp::Open { handle, write }, None)
            }
            LobVerb::Read => return self.lob_read_on_database(s, l),
            LobVerb::Trim => {
                let length = self.lob_number(s, Self::role(l, LobRole::Length).expect("TRIM has a length"))?;
                let (handle, _) = self.held(s, source.expect("TRIM has a source"))?;
                (LobOp::Trim { handle, length }, None)
            }
            LobVerb::Write { append, piece } => return self.lob_write_on_database(s, l, append, piece),
        };
        match self.on_database(s, op)? {
            Ok(_) => {
                if let Some((handle, held)) = changes {
                    self.set_held(handle, held);
                }
                Ok(Result2::default())
            }
            Err(ending) => ended(ending),
        }
    }

    /// READ, as with the answers (`lob_read`), of the LOB of the database.
    fn lob_read_on_database(&mut self, s: &Sql<M::Place>, l: &LobStatement<M::Place>) -> Done<Result2> {
        let src = Self::role(l, LobRole::Source).expect("READ has a source");
        let buffer = Self::role(l, LobRole::Buffer).expect("READ has a buffer");
        let amount_host = Self::role(l, LobRole::Amount).expect("READ has an amount");
        let amount = self.lob_number(s, amount_host)?;
        let at = self.offset(s, Self::role(l, LobRole::SourceAt))?;
        let room = self.buffer_room(s, l, buffer)?;
        let (handle, kind) = self.held(s, src)?;
        let length = match self.on_database(s, LobOp::Length(handle))? {
            Ok(LobDone::Count(n)) => n,
            Ok(_) => unreachable!("the length is a number"),
            Err(ending) => return Ok(Result2 { ending, ..Result2::default() }),
        };
        let reading = self.session.locators[&handle].reading;
        let polling = reading.is_some() || amount == 0 || amount as usize > room;
        let start = reading.unwrap_or(at);
        let left = length.saturating_sub(start - 1);
        let wanted = if polling { left } else { left.min(amount) };
        // At most as many as the buffer has bytes, as each takes one at least.
        let asked = wanted.min(room as u64);
        // Nothing left of a BFILE which its locator did not open: the database still gives ORA-22289
        // (USQ008, measured on Oracle Database Free 23.26.4: DBMS_LOB.READ beyond the end of an
        // unopened BFILE), so it is asked for one byte, which it refuses.
        let unopened = asked == 0
            && kind == HandleKind::Bfile
            && match self.on_database(s, LobOp::IsOpen(handle))? {
                Ok(LobDone::Flag(open)) => !open,
                Ok(_) => unreachable!("ISOPEN is a flag"),
                Err(ending) => return Ok(Result2 { ending, ..Result2::default() }),
            };
        let data = match asked {
            0 if !unopened => LobData::Bytes(Vec::new()),
            _ => match self.on_database(s, LobOp::Read { handle, at: start, amount: asked.max(1) })? {
                Ok(LobDone::Data(d)) => d,
                Ok(_) => unreachable!("READ gives data"),
                Err(ending) => return Ok(Result2 { ending, ..Result2::default() }),
            },
        };
        // As many as fit into the buffer, a character in the bytes of the client.
        let (bytes, taken) = match data {
            LobData::Bytes(b) => {
                let n = b.len().min(room);
                (b[..n].to_vec(), n as u64)
            }
            // A CLOB as the bytes of the client, as they are, each code a character (12.2, 4-33).
            LobData::Chars(c) if self.exact() => {
                let (n, codes) = crate::sql::nls::fitting(Texts::of(self.description).0, &c.0, room);
                (c.0[..n].to_vec(), codes as u64)
            }
            // That of a connection which does not carry the bytes of NLS_LANG as its characters, as
            // an NCLOB: UTF-8 without NLS_LANG or with one which is not supported, where one which
            // is not ASCII is refused (`host_bytes`), or the set of NLS_LANG, in which the
            // interpreter of PL/SQL gives its texts (see `Texts::received`).
            LobData::Chars(_) | LobData::National(_) => {
                let t = match data {
                    LobData::Chars(c) => Texts::of(self.description).received(&c).or_else(|why| wrong(format!("{why}: {}", short(&s.text))))?,
                    LobData::National(t) => t,
                    LobData::Bytes(_) => unreachable!("a text"),
                };
                let mut bytes = Vec::new();
                let mut taken = 0;
                for c in t.chars() {
                    let b = if c.is_ascii() { vec![c as u8] } else { self.host_bytes(c.encode_utf8(&mut [0; 4]), &buffer.name)? };
                    if bytes.len() + b.len() > room {
                        break;
                    }
                    bytes.extend_from_slice(&b);
                    taken += 1;
                }
                (bytes, taken)
            }
        };
        if taken == 0 && wanted > 0 {
            return wrong(format!("not supported: {}, as {} has no room for a character", short(&s.text), buffer.name));
        }
        let at_end = taken == left;
        let locator = self.session.locators.get_mut(&handle).expect("it is allocated");
        locator.reading = if polling && !at_end { Some(start + taken) } else { None };
        if taken > 0 {
            self.put_buffer(buffer, &bytes, kind == HandleKind::Clob || kind == HandleKind::Nclob)?;
        }
        self.put_number(amount_host, taken)?;
        // The end is NOT FOUND when polling, or when there was nothing to read (13-15).
        if left == 0 || polling && at_end {
            let ending = Ending { code: not_found(self.description, s), message: Some("ORA-01403: no data found".into()), ..Ending::default() };
            return Ok(Result2 { ending, ..Result2::default() });
        }
        Ok(Result2::default())
    }

    /// WRITE, as with the answers (`lob_write`), into the LOB of the database.
    fn lob_write_on_database(&mut self, s: &Sql<M::Place>, l: &LobStatement<M::Place>, append: bool, piece: LobPiece) -> Done<Result2> {
        let dst = Self::role(l, LobRole::Target).expect("WRITE has a target");
        let buffer = Self::role(l, LobRole::Buffer).expect("WRITE has a buffer");
        let amount_host = Self::role(l, LobRole::Amount).expect("WRITE has an amount");
        let amount = self.lob_number(s, amount_host)?;
        let given_at = Self::role(l, LobRole::TargetAt);
        let (handle, kind) = self.held(s, dst)?;
        if kind == HandleKind::Bfile {
            return self.lob_error(s, "a BFILE cannot be written", "13-14");
        }
        let data = self.buffer_data(s, l, buffer, kind)?;
        let writing = self.session.locators[&handle].writing.as_ref().map(|w| (w.at, w.written, w.wanted));
        let at = match (piece, writing) {
            (LobPiece::One | LobPiece::First, Some(_)) => {
                let place = format!("not supported: {}, as a WRITE by polling is not ended by LAST: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-17)", short(&s.text));
                return wrong(refused_at(self.decide("USQ001"), place));
            }
            (LobPiece::Next | LobPiece::Last, None) => {
                let place = format!("not supported: {}, as there is no WRITE FIRST before it: the manual does not say what happens then (Pro*COBOL Programmer's Guide 10.2, 13-17)", short(&s.text));
                return wrong(refused_at(self.decide("USQ002"), place));
            }
            (LobPiece::Next | LobPiece::Last, Some(_)) if given_at.is_some() => {
                let place = format!("not supported: {}, as it has an offset, which the manual does not have for NEXT and LAST, whose data follow those of the WRITE before (Pro*COBOL Programmer's Guide 10.2, 13-20)", short(&s.text));
                return wrong(refused_at(self.decide("USQ003"), place));
            }
            (_, Some((at, ..))) => at,
            _ if append => match self.on_database(s, LobOp::Length(handle))? {
                Ok(LobDone::Count(n)) => n + 1,
                Ok(_) => unreachable!("the length is a number"),
                Err(ending) => return Ok(Result2 { ending, ..Result2::default() }),
            },
            _ => self.offset(s, given_at)?,
        };
        let units: &[u32] = match piece {
            LobPiece::One if data.len() < amount as usize => {
                return self.lob_error(s, &format!("the buffer has {} units, less than the amount {amount}", data.len()), "13-17");
            }
            LobPiece::One => &data[..amount as usize],
            _ => &data,
        };
        let text = || -> String { units.iter().map(|&u| char::from_u32(u).unwrap_or(char::REPLACEMENT_CHARACTER)).collect() };
        let sent = match kind {
            HandleKind::Blob => LobData::Bytes(units.iter().map(|&u| u as u8).collect()),
            // An NCLOB in UTF-8; a CLOB as the bytes of the buffer, in the character set of the
            // client, in which the connection is made (Pro*COBOL Programmer's Guide 12.2, 4-33;
            // GUID-372A5104): those of the characters of AMOUNT (13-17).
            HandleKind::Nclob => LobData::National(text()),
            _ => {
                let bytes = self.buffer_bytes(s, l, buffer)?;
                // `units` are the characters of `sent_text` (T0454): with `decode` where it reads the
                // bytes, so the bytes are cut as it reads them (X'822041' is two characters of
                // three bytes; X'4182' one, A, whose dropped X'82' is never sent), and with
                // `decode_shown`, one code each, where it refuses them (`bytes_of_sent_chars`).
                let n = crate::sql::nls::bytes_of_sent_chars(Texts::of(self.description).0, &bytes, units.len());
                LobData::Chars(Chars(bytes[..n].to_vec()))
            }
        };
        if let Err(ending) = self.on_database(s, LobOp::Write { handle, at: Some(at), data: sent })? {
            return Ok(Result2 { ending, ..Result2::default() });
        }
        let n = units.len() as u64;
        let locator = self.session.locators.get_mut(&handle).expect("it is allocated");
        match piece {
            LobPiece::One => self.put_number(amount_host, n)?,
            LobPiece::First => locator.writing = Some(Writing { at: at + n, written: n, wanted: amount }),
            LobPiece::Next => locator.writing = Some(Writing { at: at + n, written: writing.map_or(0, |w| w.1) + n, wanted: writing.map_or(0, |w| w.2) }),
            LobPiece::Last => {
                locator.writing = None;
                let (written, wanted) = (writing.map_or(0, |w| w.1) + n, writing.map_or(0, |w| w.2));
                self.put_number(amount_host, written)?;
                if written < wanted {
                    return self.lob_error(s, &format!("it wrote {written} in all, less than the amount {wanted} of WRITE FIRST"), "13-17");
                }
            }
        }
        Ok(Result2::default())
    }

    /// DESCRIBE, as with the answers (`lob_describe`), of the LOB of the database.
    fn lob_describe_on_database(&mut self, s: &Sql<M::Place>, l: &LobStatement<M::Place>) -> Done<Result2> {
        let src = Self::role(l, LobRole::Source).expect("DESCRIBE has a source");
        let (handle, kind) = self.held(s, src)?;
        let into: Vec<&Host<M::Place>> = l.hosts.iter().filter(|(r, _)| *r == LobRole::Into).map(|(_, h)| h).collect();
        let is_file = kind == HandleKind::Bfile;
        for (&attribute, &h) in l.attributes.iter().zip(&into) {
            let (name, for_files) = Self::attribute(attribute);
            if for_files.is_some_and(|f| f != is_file) {
                let what = if is_file { "BLOBs, CLOBs and NCLOBs" } else { "BFILEs" };
                return self.lob_error(s, &format!("{name} is only for {what}, and {} is a {}", src.name, kind_name(kind)), "Table 13-3");
            }
            let op = match attribute {
                LobAttribute::ChunkSize => LobOp::ChunkSize(handle),
                LobAttribute::Directory | LobAttribute::FileName => LobOp::FileName(handle),
                LobAttribute::FileExists => LobOp::FileExists(handle),
                LobAttribute::IsOpen => LobOp::IsOpen(handle),
                LobAttribute::IsTemporary => LobOp::IsTemporary(handle),
                LobAttribute::Length => LobOp::Length(handle),
            };
            let value = match self.on_database(s, op)? {
                Ok(LobDone::Count(n)) => Value::Number(Decimal::new(n as i128, 0)),
                Ok(LobDone::Flag(f)) => Value::Number(Decimal::new(f as i128, 0)),
                Ok(LobDone::Names(d, f)) => Value::Text(if attribute == LobAttribute::Directory { d } else { f }),
                Ok(_) => unreachable!("an attribute is a number, a flag or a name"),
                Err(ending) => return Ok(Result2 { ending, ..Result2::default() }),
            };
            self.put_attribute(h, &value)?;
        }
        Ok(Result2 { count: Some(l.attributes.len()), ..Result2::default() })
    }
}

