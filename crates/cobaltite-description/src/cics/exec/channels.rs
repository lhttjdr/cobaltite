//! Channels and their containers: PUT, GET, MOVE and DELETE CONTAINER, and
//! CHANNEL of LINK, XCTL, RETURN, START and ASSIGN.
//!
//! After "Channels and containers" in the documentation of CICS: a program's
//! current channel is the one it was started with, and it can use that one, those
//! which its own link level made and DFHTRANSACTION. Those which a link level
//! made are gone when it is. LINK passes the channel itself, so the program which
//! called sees what was changed in it; START passes a copy.

use std::collections::BTreeMap;

use cobaltite_rules::unspecified::Decision;
use cobaltite_runtime::cics::{Command, Value};
use cobaltite_runtime::Decimal;

use super::{decide, has, option, quoted, raised, unsettled, wrong, Done, Executes, Stop};
use crate::executing::Problem;

/// The channel which all programs of the task can use.
const TRANSACTION: &str = "DFHTRANSACTION";

/// DFHVALUE(CHAR) and DFHVALUE(BIT).
const CHAR: i128 = 1019;
const BIT: i128 = 1020;
/// DFHVALUE(NOCONVERT), the only value of CONVERTST ("CVDAs and numeric values", dfha813).
const NOCONVERT: i128 = 734;

/// The IANA names which CICS takes for code pages, and their CCSIDs: the column "IANA character
/// set name" of "CICS-supported conversions" (dfht8kn), Intercommunication Guide 5.3,
/// SC34-7415-00, chapter 35, tables 33 to 69, pages 361 to 373. "No distinction is made between
/// use of upper and lower case letters" in these names (the IANA registry "Character Sets").
const CODE_PAGES: &[(&str, i128)] = &[
    // Arabic
    ("ibm864", 864), ("iso-8859-6", 1089), ("iso_8859-6", 1089), ("windows-1256", 1256), ("ibm420", 420),
    // Baltic Rim
    ("windows-1257", 1257),
    // Cyrillic
    ("ibm855", 855), ("ibm866", 866), ("iso-8859-5", 915), ("iso_8859-5", 915), ("windows-1251", 1251),
    // Greek
    ("iso-8859-7", 813), ("iso_8859-7", 813), ("ibm869", 869), ("windows-1253", 1253),
    // Hebrew
    ("ibm862", 862), ("iso-8859-8", 916), ("iso_8859-8", 916), ("windows-1255", 1255), ("ibm424", 424),
    // Japanese
    ("shift-jis", 943), ("x-sjis", 943), ("euc-jp", 954),
    // Korean
    ("euc-kr", 970),
    // Latin-1 and Latin-9
    ("ibm437", 437), ("iso-8859-1", 819), ("iso_8859-1", 819), ("ibm850", 850), ("ibm00858", 858),
    ("iso-8859-15", 923), ("iso_8859-15", 923), ("ibm00924", 924), ("windows-1252", 1252),
    ("ibm037", 37), ("ibm273", 273), ("ibm277", 277), ("ibm278", 278), ("ibm280", 280), ("ibm284", 284),
    ("ibm285", 285), ("ibm297", 297), ("ibm500", 500), ("ibm871", 871),
    ("ibm01140", 1140), ("ibm01141", 1141), ("ibm01142", 1142), ("ibm01143", 1143), ("ibm01144", 1144),
    ("ibm01145", 1145), ("ibm01146", 1146), ("ibm01147", 1147), ("ibm01148", 1148), ("ibm01149", 1149),
    // Latin-2
    ("ibm852", 852), ("iso-8859-2", 912), ("iso_8859-2", 912), ("windows-1250", 1250), ("ibm870", 870),
    // Latin-5
    ("ibm857", 857), ("iso-8859-9", 920), ("iso_8859-9", 920), ("windows-1254", 1254), ("ibm1026", 1026),
    // Simplified and Traditional Chinese
    ("gb2312", 1381), ("gb18030", 5488), ("big5", 950),
    // Urdu
    ("ibm868", 868), ("ibm918", 918),
    // Vietnamese
    ("windows-1258", 1258),
    // Unicode
    ("utf-16", 1200), ("utf-8", 1208), ("iso-10646-ucs-2", 13488),
];

/// The range of CCSIDs. The pages of PUT and GET CONTAINER only say "outside the range of valid
/// CCSID values" (CCSIDERR 1); for code pages CICS "accepts any decimal number of up to 8 digits
/// ... in the range 1 to 65535 as a code page name" (HOSTCODEPAGE of DOCUMENT CREATE, API reference
/// 5.3, SC34-7402-00, page 174; also WEB OPEN, page 780).
const CCSIDS: std::ops::RangeInclusive<i128> = 1..=65535;

/// The CCSID of a code page of FROMCODEPAGE or INTOCODEPAGE: an IANA name, or "the CCSID in
/// alphanumeric characters" (PUT CONTAINER, GET CONTAINER).
fn code_page_ccsid(name: &str) -> Option<i128> {
    if !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit()) {
        return name.parse().ok().filter(|n| CCSIDS.contains(n));
    }
    CODE_PAGES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, ccsid)| *ccsid)
}

/// The CCSIDs of UTF-16 which CICS converts between itself ("Handling CCSID 1200", dfhp3_dcprep).
const UTF16: [i128; 3] = [1200, 1201, 1202];

/// Converts between two different CCSIDs of [`UTF16`], which CICS does "without calling the z/OS
/// conversion services" ("Handling CCSID 1200", Application Programming Guide 5.3, dfhp3_dcprep,
/// page 296). Or says why it is refused.
///
/// - 1201 is "Unicode UTF-16 big-endian" and 1202 "Unicode UTF-16 little-endian" (CICS TS 5.3
///   Internet Guide SC34-7416-00, Appendix A, Table 27, page 396; 5.6 dfhtldy). IBM's CCSID
///   documents say the same (encoding schemes 7200 and 720B), and that 1200 is big-endian too and
///   differs from 1201 only in the defaults of the private use area. So 1200 data without a byte
///   order mark and 1201 have the same bytes, and to or from 1202 each 16-bit unit is swapped.
/// - Data which starts with a byte order mark (FE FF or FF FE) is refused:
///   - 1200: "CICS respects the byte order marker for inbound conversions, but is not able to
///     retain that information when handling a related outbound conversion" (dfhp3_dcprep) says
///     which byte order the rest has, but not whether the mark itself is given on. The Unicode
///     Standard (15.0, chapter 3, D98) drops it in the UTF-16 encoding scheme ("The BOM is not
///     considered part of the content of the text"), but keeps it as U+FEFF in UTF-16BE (D96), and
///     IBM's CCSID 1200 document gives it encoding scheme 7200, "Big Endian order", not 720F,
///     whose "endianness is determined by byte order mark". The sources do not agree.
///   - 1201 and 1202: no page says what a mark does there.
/// - No page says what CICS does with an odd number of bytes; that is refused too.
fn utf16_converted(mut data: Vec<u8>, from: i128, to: i128) -> Result<Vec<u8>, (Decision<'static>, &'static str)> {
    if data.len() % 2 != 0 {
        return Err((decide("UCI003"), "the pages of CICS do not say what it does with UTF-16 data of an odd number of bytes"));
    }
    if matches!(data.get(..2), Some([0xFE, 0xFF] | [0xFF, 0xFE])) {
        return Err((decide("UCI004"), match from {
            1200 => "the pages of CICS do not say whether it gives on a byte order mark at the start of data of CCSID 1200, and IBM's CCSID 1200 (encoding scheme 7200) and the Unicode Standard (D96, D98) do not settle it",
            _ => "the pages of CICS say nothing of a byte order mark in data of CCSID 1201 or 1202",
        }));
    }
    if (from == 1202) != (to == 1202) {
        for unit in data.chunks_exact_mut(2) {
            unit.swap(0, 1);
        }
    }
    Ok(data)
}

#[derive(Default)]
pub struct Channels {
    all: BTreeMap<u64, Channel>,
    next: u64,
}

struct Channel {
    name: String,
    /// The link level which made it, or `None` for DFHTRANSACTION.
    owner: Option<usize>,
    containers: BTreeMap<String, Container>,
}

pub struct Container {
    data: Vec<u8>,
    is_char: bool,
    /// Of one of characters, if it is not that of the region.
    ccsid: Option<i128>,
    /// The address of the copy which GET CONTAINER SET gave last.
    copy: Option<u64>,
}

/// A copy of a channel, which START passes to the task it starts.
pub struct Passed {
    name: String,
    containers: BTreeMap<String, Container>,
}

/// Whether a name of a channel or container has only what it can have. Those of PUT
/// CONTAINER cannot have `&` and `<`.
fn is_name(name: &str, for_put: bool) -> bool {
    let more: &[u8] = if for_put { b"" } else { b"&<" };
    let is_allowed = |b: u8| b.is_ascii_alphanumeric() || b"$@#/%?!:|\"=,;>.-_".contains(&b) || more.contains(&b);
    !name.is_empty() && name.len() <= 16 && name.bytes().all(is_allowed)
}

/// The same, for those which other commands make.
pub(super) fn is_container_name(name: &str, for_put: bool) -> bool {
    is_name(name, for_put)
}

/// The commands of channels and containers.
pub trait Containers: Executes {
    fn channel_name(&self, id: u64) -> &str {
        &self.state().channels.all[&id].name
    }

    /// The channel of that name which the program can use.
    fn channel_named(&self, name: &str) -> Option<u64> {
        let level = self.link_level();
        let all = &self.state().channels.all;
        let current = self.current_channel().filter(|id| all[id].name == name);
        let is_it = |c: &Channel| c.name == name && (c.owner.is_none() || c.owner == level);
        current.or_else(|| all.iter().find(|(_, c)| is_it(c)).map(|(id, _)| *id))
    }

    /// The same, which is made if there is none, for a name which an option has.
    fn channel_for(&mut self, c: &Command<Self::Parts>, option_name: &str, for_put: bool) -> Done<Option<u64>> {
        let Some(name) = self.name_in(c, option_name)? else { return Ok(None) };
        if !is_name(&name, for_put) {
            return raised("CHANNELERR", 1);
        }
        if let Some(id) = self.channel_named(&name) {
            return Ok(Some(id));
        }
        let owner = if name == TRANSACTION { None } else { self.link_level() };
        let channels = &mut self.state_mut().channels;
        let id = channels.next;
        channels.next += 1;
        channels.all.insert(id, Channel { name, owner, containers: BTreeMap::new() });
        Ok(Some(id))
    }

    /// The channel which a command names and which has to be there, or the current one.
    fn channel_there(&self, c: &Command<Self::Parts>, option_name: &str) -> Done<u64> {
        match self.name_in(c, option_name)? {
            Some(name) => self.channel_named(&name).map_or_else(|| raised("CHANNELERR", 2), Ok),
            // Without one it would be a command of BTS.
            None => self.current_channel().map_or_else(|| raised("INVREQ", 4), Ok),
        }
    }

    fn container_name(&self, c: &Command<Self::Parts>, option_name: &str) -> Done<String> {
        Ok(self.name_in(c, option_name)?.expect("it has a container"))
    }

    fn container(&mut self, id: u64, name: &str) -> Done<&mut Container> {
        let containers = &mut self.state_mut().channels.all.get_mut(&id).expect("it is there").containers;
        containers.get_mut(name).map_or_else(|| raised("CONTAINERERR", 10), Ok)
    }

    /// Makes a container anew, as WEB RECEIVE TOCONTAINER does: "If the named container was created
    /// by the user application before the WEB RECEIVE command was issued, the container is deleted
    /// and re-created."
    fn makes_container(&mut self, id: u64, name: String, data: Vec<u8>, is_char: bool, ccsid: Option<i128>) {
        let containers = &mut self.state_mut().channels.all.get_mut(&id).expect("it is there").containers;
        let old = containers.insert(name, Container { data, is_char, ccsid, copy: None });
        self.forget_copy(old.and_then(|c| c.copy));
    }

    /// What a container of a channel holds, if it is there.
    fn container_data(&self, id: u64, name: &str) -> Option<Vec<u8>> {
        self.state().channels.all[&id].containers.get(name).map(|c| c.data.clone())
    }

    /// Gives back the copy of GET CONTAINER SET.
    fn forget_copy(&mut self, copy: Option<u64>) {
        if let Some(address) = copy {
            self.give_back_copy(address);
        }
    }

    /// The channels which the link level made are gone, but `kept`.
    fn leave_channels(&mut self, level: usize, kept: Option<u64>) {
        let all = &self.state().channels.all;
        let gone: Vec<u64> = all.iter().filter(|(id, c)| c.owner == Some(level) && Some(**id) != kept).map(|(id, _)| *id).collect();
        for id in gone {
            let channel = self.state_mut().channels.all.remove(&id).expect("it is there");
            channel.containers.into_values().for_each(|c| self.forget_copy(c.copy));
        }
    }

    /// A copy of the channel as it is now.
    fn pass(&self, id: u64) -> Passed {
        let channel = &self.state().channels.all[&id];
        let copy = |c: &Container| Container { data: c.data.clone(), is_char: c.is_char, ccsid: c.ccsid, copy: None };
        Passed { name: channel.name.clone(), containers: channel.containers.iter().map(|(n, c)| (n.clone(), copy(c))).collect() }
    }

    /// All channels of the task are gone, and the next one starts with this one.
    fn new_channels(&mut self, passed: Option<Passed>) -> Option<u64> {
        let channels = &mut self.state_mut().channels;
        channels.all.clear();
        let Passed { name, containers } = passed?;
        let id = channels.next;
        channels.next += 1;
        // That of the first link level, which is gone with it.
        channels.all.insert(id, Channel { name, owner: Some(0), containers });
        Some(id)
    }

    /// The lines which tell what a channel has, for RETURN and START.
    fn told_containers(&self, id: Option<u64>) -> Vec<String> {
        let Some(id) = id else { return Vec::new() };
        self.state().channels.all[&id].containers.iter().map(|(name, c)| format!("{name} = {}", quoted(&c.data))).collect()
    }

    fn put_length(&mut self, c: &Command<Self::Parts>, length: usize) -> Done<()> {
        if let Some(Value::Number(n)) = option(c, "FLENGTH") {
            self.set_count(n, Decimal::new(length as i128, 0))?;
        }
        Ok(())
    }

    /// Whether two CCSIDs are the same, where none is that of the region.
    fn same_ccsid(&self, a: Option<i128>, b: Option<i128>, c: &Command<Self::Parts>) -> Result<bool, Problem> {
        if a == b {
            return Ok(true);
        }
        Ok(self.ccsid_of(a, c)? == self.ccsid_of(b, c)?)
    }

    fn ccsid_of(&self, ccsid: Option<i128>, c: &Command<Self::Parts>) -> Result<i128, Problem> {
        if let Some(n) = ccsid {
            return Ok(n);
        }
        match self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.ccsid) {
            Some(n) => Ok(n.into()),
            None => wrong(format!("the description of the input needs `ccsid` in `cics`, the CCSID of the region: {}", c.text)),
        }
    }

    /// The CCSID of FROMCCSID or INTOCCSID, if the command has it; one outside [`CCSIDS`] is
    /// CCSIDERR 1.
    fn ccsid_in(&self, c: &Command<Self::Parts>, option_name: &str) -> Done<Option<i128>> {
        match self.count(c, option_name)? {
            Some(n) if !CCSIDS.contains(&n) => raised("CCSIDERR", 1),
            n => Ok(n),
        }
    }

    /// The CCSID of FROMCODEPAGE or INTOCODEPAGE, if the command has it. One which CICS does not
    /// take is CODEPAGEERR 1, "The code page specified ... is not supported".
    fn code_page(&self, c: &Command<Self::Parts>, option_name: &str) -> Done<Option<i128>> {
        let Some(name) = self.name_in(c, option_name)? else { return Ok(None) };
        code_page_ccsid(&name).map_or_else(|| raised("CODEPAGEERR", 1), |n| Ok(Some(n)))
    }

    /// The characters of `data` in the CCSID `to`, from `from`. Data whose CCSID is the same is
    /// not converted. Which other pairs CICS converts between, and how, are its own tables and
    /// those of "the z/OS conversion services" ("Preparing for code page conversion with
    /// channels", dfhp3_dcprep), which the description does not have, so they are refused, except
    /// for the CCSIDs of UTF-16 which CICS converts between itself ([`utf16_converted`]).
    fn converted(&self, data: Vec<u8>, from: Option<i128>, to: Option<i128>, c: &Command<Self::Parts>, verb: &str) -> Result<Vec<u8>, Problem> {
        if self.same_ccsid(from, to, c)? {
            return Ok(data);
        }
        let (from, to) = (self.ccsid_of(from, c)?, self.ccsid_of(to, c)?);
        if UTF16.contains(&from) && UTF16.contains(&to) {
            return utf16_converted(data, from, to)
                .or_else(|(decision, why)| unsettled(decision, format!("not supported: {verb} which converts from CCSID {from} to {to}, as {why}: {}", c.text)));
        }
        wrong(format!("not supported: {verb} which converts from CCSID {from} to {to}, as which of them CICS converts between is not in the description: {}", c.text))
    }

    fn put_container(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let by_code_page = has(c, "FROMCODEPAGE");
        let from = match by_code_page {
            true => self.code_page(c, "FROMCODEPAGE")?,
            false => self.ccsid_in(c, "FROMCCSID")?,
        };
        let is_char = match self.count(c, "DATATYPE")? {
            // "This is the default value, unless FROMCCSID or FROMCODEPAGE option is specified"
            None if from.is_some() => Some(true),
            None => None,
            Some(CHAR) => Some(true),
            // "A data-type of BIT is invalid with a CCSID", which FROMCODEPAGE gives too.
            Some(BIT) if from.is_some() => return raised("INVREQ", 34),
            Some(BIT) => Some(false),
            Some(_) => return raised("INVREQ", 32),
        };
        let id = match self.channel_for(c, "CHANNEL", true)?.or(self.current_channel()) {
            Some(id) => id,
            // RESP2 1 is for DATATYPE, 2 for FROMCCSID, and 4 for any command without a channel;
            // FROMCODEPAGE has none of its own.
            None => match (has(c, "DATATYPE"), has(c, "FROMCCSID")) {
                (false, false) => return raised("INVREQ", 4),
                (true, false) => return raised("INVREQ", 1),
                (false, true) => return raised("INVREQ", 2),
                (true, true) => return unsettled(decide("UCI005"), format!("not supported: {}, without a channel, as the API reference does not say whether that is INVREQ 1 or 2", c.text)),
            },
        };
        let name = self.container_name(c, "CONTAINER")?;
        if !is_name(&name, true) {
            return raised("CONTAINERERR", 18);
        }
        let length = match self.count(c, "FLENGTH")? {
            Some(n) if n < 0 => return raised("LENGERR", 1),
            Some(n) => n as usize,
            None => self.area_in(c, "FROM")?.unwrap_or(0),
        };
        let mut data = self.sent_bytes(c, "FROM", self.part_of(c, "FROM", length)?, length)?.to_vec();
        // "The CCSID specified on the FROMCCSID option and the CCSID of the container": that of the
        // first PUT.
        let old = self.state().channels.all[&id].containers.get(&name).map(|o| (o.is_char, o.ccsid));
        if let Some((true, ccsid)) = old {
            if is_char != Some(false) {
                data = self.converted(data, from, ccsid, c, "PUT CONTAINER")?;
            }
        }
        let containers = &mut self.state_mut().channels.all.get_mut(&id).expect("it is there").containers;
        match containers.get_mut(&name) {
            Some(old) if is_char.is_some_and(|x| x != old.is_char) => return raised("INVREQ", 33),
            Some(old) if has(c, "APPEND") => old.data.extend(data),
            Some(old) => old.data = data,
            None => {
                containers.insert(name, Container { data, is_char: is_char.unwrap_or(false), ccsid: from, copy: None });
            }
        }
        Ok(())
    }

    fn get_container(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        // "The INTOCCSID option was specified without the CHANNEL option, and there is no current
        // channel"
        if has(c, "INTOCCSID") && !has(c, "CHANNEL") && self.current_channel().is_none() {
            return raised("INVREQ", 2);
        }
        let id = self.channel_there(c, "CHANNEL")?;
        let name = self.container_name(c, "CONTAINER")?;
        let (data, is_char, ccsid) = {
            let container = self.container(id, &name)?;
            (container.data.clone(), container.is_char, container.ccsid)
        };
        // "The container data is retrieved without being converted."
        let no_conversion = match self.count(c, "CONVERTST")? {
            None => false,
            Some(NOCONVERT) => true,
            Some(_) => return raised("INVREQ", 5),
        };
        let by_code_page = has(c, "INTOCODEPAGE");
        let into = match by_code_page {
            true => self.code_page(c, "INTOCODEPAGE")?,
            false => self.ccsid_in(c, "INTOCCSID")?,
        };
        if no_conversion && into.is_some() {
            return unsettled(decide("UCI006"), format!("not supported: {}, as the API reference does not say what CONVERTST(NOCONVERT) does with a CCSID to convert into", c.text));
        }
        // "The data was created with a data type of BIT. Code page conversion is not possible. The
        // data was returned without any code page conversion."
        let late = (!is_char && into.is_some()).then_some(if by_code_page { "CODEPAGEERR" } else { "CCSIDERR" });
        let data = match is_char && !no_conversion {
            true => self.converted(data, ccsid, into, c, "GET CONTAINER")?,
            false => data,
        };
        if has(c, "CCSID") {
            // "returns zero for BIT"
            let n = if is_char { self.ccsid_of(ccsid, c)? } else { 0 };
            self.puts_number(c, "CCSID", n, 4)?;
        }
        match (self.give_container(c, id, &name, &data), late) {
            (done, None) => done,
            (Ok(()), Some(condition)) => raised(condition, 3),
            (Err(Stop::Raised(..)), Some(condition)) => {
                unsettled(decide("UCI007"), format!("not supported: {}, as the API reference does not say which condition comes first, this or {condition} 3", c.text))
            }
            (Err(e), Some(_)) => Err(e),
        }
    }

    /// Gives what GET CONTAINER gets: into an area, by SET, or only its length with NODATA.
    fn give_container(&mut self, c: &Command<Self::Parts>, id: u64, name: &str, data: &[u8]) -> Done<()> {
        if has(c, "NODATA") {
            return self.put_length(c, data.len());
        }
        let offset = match self.count(c, "BYTEOFFSET")? {
            Some(n) if n.max(0) as usize >= data.len() => return raised("LENGERR", 12),
            Some(n) => Some(n.max(0) as usize),
            None => None,
        };
        let rest = &data[offset.unwrap_or(0)..];
        if let Some(Value::Target(pointer)) = option(c, "SET") {
            // It stays until the next GET SET of the container, or until it is gone.
            let Some((at, address)) = self.copy_storage(rest.len().max(1) as u128) else {
                return wrong(format!("not supported: {}, as it is not known whether there is room for it", c.text));
            };
            self.bytes_mut(at, rest.len()).copy_from_slice(rest);
            let old = self.container(id, name)?.copy.replace(address);
            self.forget_copy(old);
            self.put_pointer(pointer, address)?;
            return self.put_length(c, rest.len());
        }
        let most = match self.count(c, "FLENGTH")? {
            Some(n) => n.max(0) as usize,
            None => self.area_in(c, "INTO")?.unwrap_or(0),
        };
        if offset.is_some() && rest.len() > most {
            return unsettled(decide("UCI009"), format!("not supported: {}, as the API reference does not say whether LENGERR is raised when BYTEOFFSET leaves more than there is room for", c.text));
        }
        let n = rest.len().min(most);
        let at = self.part_of(c, "INTO", n)?;
        self.bytes_mut(at, n).copy_from_slice(&rest[..n]);
        self.put_length(c, if offset.is_some() { n } else { data.len() })?;
        if rest.len() > most { raised("LENGERR", 11) } else { Ok(()) }
    }

    fn delete_container(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let id = self.channel_there(c, "CHANNEL")?;
        let name = self.container_name(c, "CONTAINER")?;
        self.container(id, &name)?;
        let gone = self.state_mut().channels.all.get_mut(&id).expect("it is there").containers.remove(&name).expect("it is there");
        self.forget_copy(gone.copy);
        Ok(())
    }

    fn move_container(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let from = self.channel_there(c, "CHANNEL")?;
        let to = match self.channel_for(c, "TOCHANNEL", false)?.or(self.current_channel()) {
            Some(id) => id,
            None => return raised("INVREQ", 4),
        };
        let (name, new_name) = (self.container_name(c, "CONTAINER")?, self.container_name(c, "AS")?);
        if !is_name(&new_name, false) {
            return raised("CONTAINERERR", 18);
        }
        self.container(from, &name)?;
        if from == to && name == new_name {
            return Ok(());
        }
        let mut moved = self.state_mut().channels.all.get_mut(&from).expect("it is there").containers.remove(&name).expect("it is there");
        self.forget_copy(moved.copy.take());
        let old = self.state_mut().channels.all.get_mut(&to).expect("it is there").containers.insert(new_name, moved);
        self.forget_copy(old.and_then(|o| o.copy));
        Ok(())
    }
}

impl<E: Executes + ?Sized> Containers for E {}
