//! CICS web support, for CICS as an HTTP server: WEB EXTRACT, READ, STARTBROWSE, READNEXT and
//! ENDBROWSE of FORMFIELD, HTTPHEADER and QUERYPARM, RECEIVE, SEND, WRITE HTTPHEADER, RETRIEVE and
//! PARSE URL of the API reference of CICS TS 5.3 (SC34-7402-00). The request is `cics.web` of the
//! description, for the first task; a task which START started has none. Its texts are in the
//! characters of the program, as CICS gives them "in the EBCDIC code page specified by the
//! LOCALCCSID system initialization parameter"; with no conversion option, "no code page conversion
//! takes place" of the body (WEB RECEIVE). What is sent goes to the standard output.
//!
//! Those of CICS as an HTTP client (WEB OPEN, CONVERSE, CLOSE, and SESSTOKEN) are refused: there is
//! no server in the description.

use cobaltite_runtime::cics::{CicsCommand, Command, Value};
use cobaltite_runtime::Decimal;

use super::documents::Document;
use super::{decide, has, is_container_name, option, quoted, raised, unsettled, wrong, Containers, Docs, Done, Executes};
use crate::cics::{Http, Request};
use crate::executing::Problem;

// "CVDAs and numeric values" of the documentation.
const HTTPYES: i128 = 1033;
const HTTPNO: i128 = 1034;
const HOSTNAME: i128 = 302;
const IPV4: i128 = 300;
const IPV6: i128 = 301;
const NOTAPPLIC: i128 = 1;
const HTTP: i128 = 1096;
const HTTPS: i128 = 1029;
const IMMEDIATE: i128 = 2;
const EVENTUAL: i128 = 3;
const CHUNKNO: i128 = 735;
const CHUNKYES: i128 = 736;
const CHUNKEND: i128 = 737;
const SRVCONVERT: i128 = 738;
const NOSRVCONVERT: i128 = 739;
const CLOSE: i128 = 741;
const NOCLOSE: i128 = 742;

/// The browses, of form fields, HTTP headers and query parameters.
const FORMS: usize = 0;
const HEADERS: usize = 1;
const QUERY: usize = 2;

/// Pairs of names and values.
type Pairs = Vec<(Vec<u8>, Vec<u8>)>;

#[derive(Default)]
pub struct Web {
    /// The task is one which START started, which has no request.
    pub(super) no_request: bool,
    /// How much of the body WEB RECEIVE gave.
    received: usize,
    has_received: bool,
    /// The address of what WEB RECEIVE SET gave last: "valid until the next receive command".
    receive_copy: Option<u64>,
    /// The pairs and the next of each browse.
    browses: [Option<(Pairs, usize)>; 3],
    /// What WEB WRITE HTTPHEADER wrote for the response.
    headers: Pairs,
    /// A response of ACTION(EVENTUAL), which is sent "at end of task".
    eventual: Option<Response>,
    sent: Sent,
    /// What WEB RETRIEVE gives: nothing before a WEB SEND, and the document which the last WEB SEND
    /// sent with ACTION(EVENTUAL), as it was then.
    last_send: Option<Option<([u8; 16], Document)>>,
}

impl Web {
    /// That of a task which START started.
    pub(super) fn without_request() -> Web {
        Web { no_request: true, ..Default::default() }
    }
}

#[derive(Default, PartialEq, Clone, Copy)]
enum Sent {
    #[default]
    Nothing,
    Chunking,
    Done,
}

pub struct Response {
    /// Of HTTP, or a message of the USER protocol.
    is_http: bool,
    status: i128,
    text: Option<Vec<u8>>,
    headers: Pairs,
    body: Vec<u8>,
}

pub trait Webs: Executes {
    fn web(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let client = ["SESSTOKEN", "URIMAP", "REALM", "REALMLEN"].into_iter().find(|o| has(c, o));
        let client = client.or_else(|| match c.command {
            CicsCommand::WebReceive => ["STATUSCODE", "STATUSTEXT", "STATUSLEN"].into_iter().find(|o| has(c, o)),
            _ => None,
        });
        if let Some(o) = client {
            return wrong(format!("not supported: {o}, which is of CICS as an HTTP client, as the description has no server: {}", c.text));
        }
        use CicsCommand::*;
        match c.command {
            WebParseUrl => self.parses_url(c),
            WebExtract => self.extracts(c),
            WebReadFormField => {
                let pairs = self.form(c, "LENGERR")?;
                self.reads_pair(c, &pairs, "FORMFIELD")
            }
            WebReadQueryParm => {
                let pairs = self.query(c)?;
                self.reads_pair(c, &pairs, "QUERYPARM")
            }
            WebReadHttpHeader => self.reads_header(c),
            WebStartBrowseFormField => {
                let pairs = self.form(c, "INVREQ")?;
                self.starts_browse(c, FORMS, pairs, "FORMFIELD")
            }
            WebStartBrowseQueryParm => {
                let pairs = self.query(c)?;
                self.starts_browse(c, QUERY, pairs, "QUERYPARM")
            }
            WebStartBrowseHttpHeader => {
                let pairs = self.headers()?;
                self.starts_browse(c, HEADERS, pairs, "HTTPHEADER")
            }
            WebReadNextFormField => self.reads_next(c, FORMS, "FORMFIELD"),
            WebReadNextQueryParm => self.reads_next(c, QUERY, "QUERYPARM"),
            WebReadNextHttpHeader => self.reads_next(c, HEADERS, "HTTPHEADER"),
            WebEndBrowseFormField | WebEndBrowseQueryParm | WebEndBrowseHttpHeader => {
                self.http()?;
                let which = match c.command {
                    WebEndBrowseFormField => FORMS,
                    WebEndBrowseQueryParm => QUERY,
                    _ => HEADERS,
                };
                // "The command is being issued before a WEB STARTBROWSE command is issued."
                match self.state_mut().web.browses[which].take() {
                    Some(_) => Ok(()),
                    None => raised("INVREQ", 4),
                }
            }
            WebReceive => self.receives_body(c),
            WebSend => self.sends_response(c),
            WebWriteHttpHeader => self.writes_header(c),
            _ => self.retrieves_sent(c),
        }
    }

    /// The request: "INVREQ 1: The command is being issued in a non-CICS Web support application."
    fn request(&self) -> Done<Request> {
        let web = self.description().and_then(|d| d.cics.as_ref()).and_then(|c| c.web.clone());
        match web {
            Some(r) if !self.state().web.no_request => Ok(r),
            _ => raised("INVREQ", 1),
        }
    }

    /// The request, which is one of HTTP: "INVREQ 3: The command is being issued for a non-HTTP
    /// request."
    fn http(&self) -> Done<(Request, Http)> {
        let request = self.request()?;
        match request.http.clone() {
            Some(h) => Ok((request, h)),
            None => raised("INVREQ", 3),
        }
    }

    /// Code pages: those of the program are the only ones.
    fn no_conversion(&self, c: &Command<Self::Parts>) -> Done<()> {
        for o in ["CHARACTERSET", "CLNTCODEPAGE", "HOSTCODEPAGE", "SRVCONVERT"] {
            if has(c, o) {
                return wrong(format!("not supported: {o}, as the conversions of code pages are not in the description: {}", c.text));
            }
        }
        Ok(())
    }

    /// The fields of a form: "The Web client sends form data in a query string when the GET method
    /// is used, and in the entity body when the POST method is used." `unknown` is the condition of
    /// "The form type is unknown", which is LENGERR for READ and INVREQ for STARTBROWSE.
    fn form(&self, c: &Command<Self::Parts>, unknown: &'static str) -> Done<Pairs> {
        let (request, http) = self.http()?;
        self.no_conversion(c)?;
        // The query string is in the bytes of the program, a body as the client sends it.
        let (data, encoding) = match http.method.as_str() {
            "GET" => (self.text_in_program("the query string of `cics.web`", http.query.as_deref().unwrap_or_default())?, self.source_encoding()),
            "POST" => match content_type(&http).as_deref().map(media_type) {
                Some(t) if t.eq_ignore_ascii_case("application/x-www-form-urlencoded") => (request.body, None),
                Some(t) if t.eq_ignore_ascii_case("multipart/form-data") => {
                    return unsettled(decide("UCI037"), format!("not supported: forms of multipart/form-data, as the API reference does not say what WEB READ FORMFIELD gives for the headers and files of their parts: {}", c.text));
                }
                _ => return raised(unknown, 153),
            },
            m => {
                return wrong(format!("not supported: the form fields of a request with the method {m}, as WEB READ FORMFIELD has them only in the query string of GET and the body of POST: {}", c.text));
            }
        };
        // "No forms data has been supplied in the HTTP request."
        if data.is_empty() {
            return raised("INVREQ", 13);
        }
        // "Invalid forms data was found in the input message."
        pairs(&data, encoding).map_or_else(|| raised("INVREQ", 17), Ok)
    }

    /// The parameters of the query string, "for all HTTP methods".
    fn query(&self, c: &Command<Self::Parts>) -> Done<Pairs> {
        let (_, http) = self.http()?;
        self.no_conversion(c)?;
        let data = self.text_in_program("the query string of `cics.web`", http.query.as_deref().unwrap_or_default())?;
        // "No keyword parameters were supplied in the HTTP request."
        if data.is_empty() {
            return raised("INVREQ", 13);
        }
        pairs(&data, self.source_encoding()).map_or_else(|| raised("INVREQ", 17), Ok)
    }

    /// The HTTP headers of the request: "INVREQ 43: No HTTP headers found."
    fn headers(&self) -> Done<Pairs> {
        let (_, http) = self.http()?;
        if http.headers.is_empty() {
            return raised("INVREQ", 43);
        }
        // In the characters of the program, as CICS gives them (see the top): those of the encoding of the source.
        let text = |what: &str, t: &str| self.text_in_program(&format!("{what} of `cics.web`"), t);
        http.headers.iter().map(|(n, v)| Ok((text("the name of an HTTP header", n)?, text(&format!("the HTTP header {n}"), v)?))).collect()
    }

    /// The name which an option has, of NAMELENGTH bytes, or as many as it has: "LENGERR 1: The
    /// length in NAMELENGTH ... is less than or equal to zero."
    fn given_name(&self, c: &Command<Self::Parts>, name: &str) -> Done<Vec<u8>> {
        let n = match self.count(c, "NAMELENGTH")? {
            Some(n) if n <= 0 => return raised("LENGERR", 1),
            Some(n) => n as usize,
            None => self.area_in(c, name)?.unwrap_or(0),
        };
        Ok(self.sent_bytes(c, name, self.part_of(c, name, n)?, n)?.to_vec())
    }

    /// Puts as much of `data` as there is `room` for into the area of an option, and sets the option
    /// of its length to the length of the data if `whole`, or else to that of what was put. Gives
    /// whether it was truncated.
    fn puts_part(&mut self, c: &Command<Self::Parts>, area: &str, length: &str, room: usize, data: &[u8], whole: bool) -> Result<bool, Problem> {
        let n = data.len().min(room);
        let at = self.part_of(c, area, n)?;
        self.bytes_mut(at, n).copy_from_slice(&data[..n]);
        self.sets_length(c, length, if whole { data.len() } else { n })?;
        Ok(data.len() > room)
    }

    fn sets_length(&mut self, c: &Command<Self::Parts>, length: &str, n: usize) -> Result<(), Problem> {
        if let Some(Value::Number(e)) = option(c, length) {
            self.set_count(e, Decimal::new(n as i128, 0))?;
        }
        Ok(())
    }

    /// A copy which SET addresses.
    fn copy_for_set(&mut self, c: &Command<Self::Parts>, data: &[u8]) -> Done<u64> {
        let Some((at, address)) = self.copy_storage(data.len().max(1) as u128) else {
            return wrong(format!("not supported: {}, as it is not known whether there is room for it", c.text));
        };
        self.bytes_mut(at, data.len()).copy_from_slice(data);
        let Some(Value::Target(p)) = option(c, "SET") else { unreachable!("SET is there") };
        self.put_pointer(p, address)?;
        Ok(address)
    }

    /// WEB READ FORMFIELD and QUERYPARM. The name "is not case sensitive"; "The actual length of the
    /// value is returned" in VALUELENGTH.
    fn reads_pair(&mut self, c: &Command<Self::Parts>, pairs: &Pairs, name: &str) -> Done<()> {
        if has(c, "VALUE") == has(c, "SET") {
            return wrong(format!("{} needs either VALUE or SET", c.text));
        }
        let wanted = self.given_name(c, name)?;
        let room = self.count(c, "VALUELENGTH")?.expect("VALUELENGTH is there");
        if has(c, "VALUE") && room <= 0 {
            return raised("LENGERR", 1);
        }
        // "The form field with the given name cannot be found."
        let Some((_, value)) = pairs.iter().find(|(n, _)| same_name(n, &wanted, self.source_encoding())) else { return raised("NOTFND", 1) };
        if has(c, "SET") {
            // "The pointer reference is valid until the end of the task."
            self.copy_for_set(c, value)?;
            self.sets_length(c, "VALUELENGTH", value.len())?;
            return Ok(());
        }
        // "The form field value has been truncated during a read operation."
        if self.puts_part(c, "VALUE", "VALUELENGTH", room as usize, value, true)? { raised("LENGERR", 5) } else { Ok(()) }
    }

    /// WEB READ HTTPHEADER: VALUELENGTH "is set to the actual length of the data returned".
    fn reads_header(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let pairs = self.headers()?;
        if self.count(c, "NAMELENGTH")?.is_some_and(|n| n <= 0) {
            return wrong(format!("not supported: NAMELENGTH which is not more than zero, as the API reference has a condition for it only for CICS as an HTTP client: {}", c.text));
        }
        let wanted = self.given_name(c, "HTTPHEADER")?;
        let room = self.count(c, "VALUELENGTH")?.expect("VALUELENGTH is there");
        // "The length in VALUELENGTH is not greater than zero (CICS as an HTTP server)."
        if room <= 0 {
            return raised("LENGERR", 1);
        }
        // The names of header fields are "case-insensitive" (RFC 7230, 3.2).
        let found: Vec<&Vec<u8>> = pairs.iter().filter(|(n, _)| same_name(n, &wanted, self.source_encoding())).map(|(_, v)| v).collect();
        match found[..] {
            [] => raised("NOTFND", 1),
            [value] => {
                let value = value.clone();
                if self.puts_part(c, "VALUE", "VALUELENGTH", room as usize, &value, false)? { raised("LENGERR", 2) } else { Ok(()) }
            }
            _ => unsettled(decide("UCI039"), format!("not supported: WEB READ HTTPHEADER of a header which the request has {} times, as the API reference does not say which it gives: {}", found.len(), c.text)),
        }
    }

    /// WEB STARTBROWSE: "If a name is not specified, browsing starts at the first name and value
    /// pair."
    fn starts_browse(&mut self, c: &Command<Self::Parts>, which: usize, pairs: Pairs, name: &str) -> Done<()> {
        // "A browse of form fields is already in progress", or "An HTTP header browse".
        if self.state().web.browses[which].is_some() {
            return raised("ILLOGIC", if which == HEADERS { 10 } else { 5 });
        }
        let mut next = 0;
        if let Some(Value::Area(_)) = option(c, name) {
            // "This field must be specified if a name data-area is specified."
            if !has(c, "NAMELENGTH") {
                return wrong(format!("{} needs NAMELENGTH with the name", c.text));
            }
            let wanted = self.given_name(c, name)?;
            match pairs.iter().position(|(n, _)| same_name(n, &wanted, self.source_encoding())) {
                Some(i) => next = i,
                None => return raised("NOTFND", 1),
            }
        }
        self.state_mut().web.browses[which] = Some((pairs, next));
        Ok(())
    }

    /// WEB READNEXT. Of form fields and query parameters, "The actual length of the name is returned"
    /// and that of the value; of headers, the lengths are "set to the actual length of the data
    /// returned".
    fn reads_next(&mut self, c: &Command<Self::Parts>, which: usize, name: &str) -> Done<()> {
        self.http()?;
        let Some((pairs, next)) = self.state().web.browses[which].clone() else { return raised("INVREQ", 4) };
        let name_room = self.count(c, "NAMELENGTH")?.expect("NAMELENGTH is there");
        let value_room = self.count(c, "VALUELENGTH")?.expect("VALUELENGTH is there");
        if name_room <= 0 || value_room <= 0 {
            return raised("LENGERR", 1);
        }
        // "The end of the list of name-value pairs has been reached."
        let Some((n, v)) = pairs.get(next) else { return raised("ENDFILE", 0) };
        if let Some((_, at)) = self.state_mut().web.browses[which].as_mut() {
            *at += 1;
        }
        let whole = which != HEADERS;
        let name_cut = self.puts_part(c, name, "NAMELENGTH", name_room as usize, n, whole)?;
        let value_cut = self.puts_part(c, "VALUE", "VALUELENGTH", value_room as usize, v, whole)?;
        match (name_cut, value_cut) {
            (true, _) => raised("LENGERR", 4),
            (_, true) => raised("LENGERR", 5),
            _ => Ok(()),
        }
    }

    /// WEB EXTRACT, of CICS as an HTTP server.
    fn extracts(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let request = self.request()?;
        let Some(http) = request.http else {
            // "This command is set only if one or more of HTTPMETHOD, HTTPVERSION, or PATH is
            // specified and the request is a non-HTTP request."
            if ["HTTPMETHOD", "HTTPVERSION", "PATH"].iter().any(|o| has(c, o)) {
                return raised("INVREQ", 3);
            }
            if let Some(o) = ["SCHEME", "HOST", "HOSTTYPE", "PORTNUMBER", "QUERYSTRING"].into_iter().find(|o| has(c, o)) {
                return unsettled(decide("UCI040"), format!("not supported: {o} of a message of the USER protocol, as the API reference does not say what it gives: {}", c.text));
            }
            return Ok(self.puts_number(c, "REQUESTTYPE", HTTPNO, 4)?);
        };
        self.puts_number(c, "SCHEME", if http.is_https { HTTPS } else { HTTP }, 4)?;
        // "NOTAPPLIC: An incorrect host address was returned (HOST=0.0.0.0)."
        let kind = if http.host == "0.0.0.0" { NOTAPPLIC } else { host_type(&http.host) };
        self.puts_number(c, "HOSTTYPE", kind, 4)?;
        // "If the port number is not present in the URL, the command identifies and returns it based
        // on the scheme."
        let port = http.port.map_or(if http.is_https { 443 } else { 80 }, i128::from);
        self.puts_number(c, "PORTNUMBER", port, 4)?;
        self.puts_number(c, "REQUESTTYPE", HTTPYES, 4)?;
        let query = http.query.clone().unwrap_or_default();
        let parts: [(&str, &str, &str, Option<i32>, i32); 5] = [
            ("HOST", "HOSTLENGTH", &http.host, Some(21), 29),
            ("HTTPMETHOD", "METHODLENGTH", &http.method, None, 4),
            ("HTTPVERSION", "VERSIONLEN", &http.version, Some(7), 6),
            ("PATH", "PATHLENGTH", &http.path, Some(5), 30),
            ("QUERYSTRING", "QUERYSTRLEN", &query, None, 8),
        ];
        self.puts_parts(c, &parts)
    }

    /// Texts with the options of their lengths, "set to the length of the data returned to the
    /// application", and the RESP2 of LENGERR when the length is not more than zero and when the
    /// text is truncated. The first which is wrong is raised.
    fn puts_parts(&mut self, c: &Command<Self::Parts>, parts: &[(&str, &str, &str, Option<i32>, i32)]) -> Done<()> {
        let mut first = None;
        for &(area, length, text, not_positive, truncated) in parts {
            if !has(c, area) {
                continue;
            }
            let Some(room) = self.count(c, length)? else { return wrong(format!("{area} needs {length}: {}", c.text)) };
            if room <= 0 {
                match not_positive {
                    Some(resp2) => {
                        first.get_or_insert(resp2);
                        continue;
                    }
                    None => {
                        return wrong(format!("not supported: {length} which is not more than zero, as the API reference has no condition for it: {}", c.text));
                    }
                }
            }
            let text = self.text_in_program(&format!("{area} of `cics.web`"), text)?;
            if self.puts_part(c, area, length, room as usize, &text, false)? {
                first.get_or_insert(truncated);
            }
        }
        first.map_or(Ok(()), |resp2| raised("LENGERR", resp2))
    }

    /// WEB PARSE URL, which needs no request.
    fn parses_url(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let n = self.count(c, "URLLENGTH")?.expect("URLLENGTH is there");
        let n = usize::try_from(n).unwrap_or(0);
        let url = self.sent_bytes(c, "URL", self.part_of(c, "URL", n)?, n)?;
        // A URL has only ASCII characters (RFC 3986, 2); the API reference does not say what WEB PARSE
        // URL does with other bytes, which would also be read as no character or as another one.
        if !url.is_ascii() {
            return unsettled(decide("UCI041"), format!("not supported: a URL with the bytes {}, which are not ASCII, as a URL has only ASCII characters (RFC 3986, 2) and the API reference does not say what WEB PARSE URL does with others: {}", hex_of(url), c.text));
        }
        let url = String::from_utf8(url.to_vec()).expect("it is ASCII");
        if url.contains('#') {
            return unsettled(decide("UCI042"), format!("not supported: a URL with a fragment, as the API reference does not say what WEB PARSE URL does with it: {}", c.text));
        }
        // "Incorrect URL."
        let Some((scheme, rest)) = url.split_once("://") else { return raised("INVREQ", 28) };
        if scheme.is_empty() || !scheme.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b)) {
            return raised("INVREQ", 28);
        }
        // "Bad escape sequence": "the percent character (%) followed by two hexadecimal characters".
        let bytes = url.as_bytes();
        for (i, _) in url.match_indices('%') {
            if !(bytes.len() > i + 2 && bytes[i + 1].is_ascii_hexdigit() && bytes[i + 2].is_ascii_hexdigit()) {
                return raised("INVREQ", 65);
            }
        }
        let end = rest.find(['/', '?']).unwrap_or(rest.len());
        let (authority, rest) = rest.split_at(end);
        let (path, query) = match rest.split_once('?') {
            Some((p, q)) => (p, q),
            None => (rest, ""),
        };
        if path.is_empty() {
            return unsettled(decide("UCI043"), format!("not supported: a URL without a path, as the API reference does not say what WEB PARSE URL gives for it: {}", c.text));
        }
        // "If you specify an IPv6 address in a URL, for example, http://[::a:b:c:d]:80, HOST returns
        // the address without brackets."
        let (host, port) = match authority.strip_prefix('[') {
            Some(inside) => {
                let Some((host, after)) = inside.split_once(']') else { return raised("INVREQ", 28) };
                match after {
                    "" => (host, None),
                    a => match a.strip_prefix(':') {
                        Some(p) => (host, Some(p)),
                        None => return raised("INVREQ", 28),
                    },
                }
            }
            None => match authority.rsplit_once(':') {
                Some((h, p)) => (h, Some(p)),
                None => (authority, None),
            },
        };
        if host.is_empty() {
            return raised("INVREQ", 28);
        }
        let scheme = scheme.to_uppercase();
        let port: i128 = match port {
            Some(p) if !p.is_empty() && p.len() <= 5 && p.bytes().all(|b| b.is_ascii_digit()) => p.parse().expect("it has digits"),
            Some(_) => return raised("INVREQ", 28),
            // "For HTTP, the well-known port number is 80, and, for HTTPS, the well-known port number
            // is 443."
            None if scheme == "HTTP" => 80,
            None if scheme == "HTTPS" => 443,
            None => {
                return wrong(format!("not supported: a URL of the scheme {scheme} without a port, as the API reference gives the ports only of HTTP and HTTPS: {}", c.text));
            }
        };
        // "Returns the scheme component of the URL, as a 16-character data area ... always returned
        // in uppercase."
        if has(c, "SCHEMENAME") {
            if scheme.len() > 16 {
                return wrong(format!("not supported: a scheme of more than 16 characters, as SCHEMENAME has 16: {}", c.text));
            }
            let at = self.part_of(c, "SCHEMENAME", 16)?;
            let area = self.bytes_mut(at, 16);
            area.fill(b' ');
            area[..scheme.len()].copy_from_slice(scheme.as_bytes());
        }
        self.puts_number(c, "HOSTTYPE", host_type(host), 4)?;
        self.puts_number(c, "PORTNUMBER", port, 4)?;
        let parts: [(&str, &str, &str, Option<i32>, i32); 3] =
            [("HOST", "HOSTLENGTH", host, None, 29), ("PATH", "PATHLENGTH", path, None, 30), ("QUERYSTRING", "QUERYSTRLEN", query, None, 8)];
        self.puts_parts(c, &parts)
    }

    /// WEB RECEIVE, of CICS as an HTTP server.
    fn receives_body(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let request = self.request()?;
        match self.count(c, "SERVERCONV")? {
            None | Some(NOSRVCONVERT) => {}
            Some(SRVCONVERT) => return wrong(format!("not supported: SERVERCONV(SRVCONVERT), as the conversions of code pages are not in the description: {}", c.text)),
            // "The SERVERCONV option is invalid."
            Some(_) => return raised("INVREQ", 46),
        }
        self.no_conversion(c)?;
        let content_type = request.http.as_ref().and_then(content_type);
        let charset = content_type.as_deref().and_then(charset);
        self.puts_number(c, "TYPE", if request.http.is_some() { HTTPYES } else { HTTPNO }, 4)?;
        if has(c, "MEDIATYPE") {
            let Some(t) = &content_type else {
                return unsettled(decide("UCI044"), format!("not supported: MEDIATYPE of a request without a Content-Type header, as the API reference does not say what it gives then: {}", c.text));
            };
            self.puts_padded(c, "MEDIATYPE", media_type(t).as_bytes(), 56)?;
        }
        if has(c, "TOCONTAINER") {
            return self.receives_into_container(c, &request, content_type.as_deref(), charset.as_deref());
        }
        // "If the INTO or SET option is specified, and the HTTP body is not converted, CICS returns
        // the character set specified in the Content-Type header. If character set information is
        // not available, blanks are returned."
        if has(c, "BODYCHARSET") {
            self.puts_padded(c, "BODYCHARSET", charset.unwrap_or_default().as_bytes(), 40)?;
        }
        if !has(c, "INTO") && !has(c, "SET") {
            return wrong(format!("{} needs INTO, SET or TOCONTAINER", c.text));
        }
        if !has(c, "LENGTH") {
            return wrong(format!("{} needs LENGTH with INTO or SET", c.text));
        }
        let rest = request.body[self.state().web.received.min(request.body.len())..].to_vec();
        let most = match self.count(c, "MAXLENGTH")? {
            // "The MAXLENGTH option value was less than or equal to zero."
            Some(n) if n <= 0 => return raised("LENGERR", 16),
            Some(n) => n as usize,
            // "A single RECEIVE command using the SET option and without the MAXLENGTH option
            // receives all the remaining data."
            None if has(c, "SET") => rest.len(),
            None => {
                return wrong(format!("not supported: INTO without MAXLENGTH, as the API reference says that it is INVREQ with RESP2 16, which its list of conditions does not have: {}", c.text));
            }
        };
        let n = rest.len().min(most);
        if has(c, "SET") {
            let address = self.copy_for_set(c, &rest[..n])?;
            if let Some(old) = self.state_mut().web.receive_copy.replace(address) {
                self.give_back_copy(old);
            }
        } else {
            let at = self.part_of(c, "INTO", n)?;
            self.bytes_mut(at, n).copy_from_slice(&rest[..n]);
        }
        self.sets_length(c, "LENGTH", n)?;
        let web = &mut self.state_mut().web;
        web.has_received = true;
        if rest.len() <= n {
            web.received += n;
            return Ok(());
        }
        if has(c, "NOTRUNCATE") {
            // "Partial response body returned. Use additional RECEIVEs to obtain remainder."
            web.received += n;
            raised("LENGERR", 36)
        } else {
            // "The response body exceeds the length specified, and the remainder of the body has
            // been discarded."
            web.received = request.body.len();
            raised("LENGERR", 57)
        }
    }

    /// "The HTTP request Content-Type header media type information determines whether the named
    /// container is re-created as a BIT or CHAR container": text media types, "a type that begins
    /// with text/ or a type that contains +xml" ("IANA media types and character sets", CICS TS 5.4),
    /// or none, give CHAR, of ISO-8859-1 unless the charset is another.
    fn receives_into_container(&mut self, c: &Command<Self::Parts>, request: &Request, content_type: Option<&str>, charset: Option<&str>) -> Done<()> {
        // "The TOCONTAINER option can only be specified on the first WEB RECEIVE command."
        if self.state().web.has_received {
            return raised("INVREQ", 149);
        }
        // "User protocol is not supported for containers."
        if request.http.is_none() {
            return raised("INVREQ", 148);
        }
        for o in ["INTO", "SET", "LENGTH", "MAXLENGTH", "NOTRUNCATE", "SERVERCONV", "NOSRVCONVERT"] {
            if has(c, o) {
                return wrong(format!("{o} cannot be there with TOCONTAINER: {}", c.text));
            }
        }
        let name = self.name_in(c, "TOCONTAINER")?.unwrap_or_default();
        if !is_container_name(&name, false) {
            return raised("CONTAINERERR", 1);
        }
        let channel = match self.channel_for(c, "TOCHANNEL", false)? {
            Some(id) => id,
            // "Channel was not specified, and there is no current channel."
            None => self.current_channel().map_or_else(|| raised("INVREQ", 145), Ok)?,
        };
        let is_text = content_type.map(media_type).map_or(true, |t| t.to_ascii_lowercase().starts_with("text/") || t.to_ascii_lowercase().contains("+xml"));
        let ccsid = match (is_text, charset) {
            (false, _) => None,
            // ISO-8859-1 is CCSID 819.
            (true, None) => Some(819),
            (true, Some(s)) if s.eq_ignore_ascii_case("ISO-8859-1") => Some(819),
            (true, Some(s)) => {
                return wrong(format!("not supported: the charset {s} of a CHAR container, as which CCSID it is is not in the description: {}", c.text));
            }
        };
        if has(c, "BODYCHARSET") {
            let set = if is_text { charset.unwrap_or("ISO-8859-1") } else { "" };
            self.puts_padded(c, "BODYCHARSET", set.as_bytes(), 40)?;
        }
        self.makes_container(channel, name, request.body.clone(), is_text, ccsid);
        let web = &mut self.state_mut().web;
        web.has_received = true;
        web.received = request.body.len();
        Ok(())
    }

    /// Puts a text into an area of `size` bytes, "padded to the right with blanks" or truncated.
    fn puts_padded(&mut self, c: &Command<Self::Parts>, name: &str, text: &[u8], size: usize) -> Result<(), Problem> {
        let at = self.part_of(c, name, size)?;
        let area = self.bytes_mut(at, size);
        area.fill(b' ');
        let n = text.len().min(size);
        area[..n].copy_from_slice(&text[..n]);
        Ok(())
    }

    /// WEB SEND, of CICS as an HTTP server: "One response only can be sent during a task."
    fn sends_response(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let request = self.request()?;
        if has(c, "DOCSTATUS") {
            return wrong(format!("not supported: DOCSTATUS, as the values of DOCDELETE and NODOCDELETE are not in the lists of CVDAs; DOCDELETE and NODOCDELETE can be written instead: {}", c.text));
        }
        let no_conversion = match self.count(c, "SERVERCONV")? {
            None => has(c, "NOSRVCONVERT"),
            Some(NOSRVCONVERT) => true,
            Some(SRVCONVERT) => return wrong(format!("not supported: SERVERCONV(SRVCONVERT), as the conversions of code pages are not in the description: {}", c.text)),
            Some(_) => return raised("INVREQ", 46),
        };
        if no_conversion && has(c, "CHARACTERSET") {
            return raised("INVREQ", 80);
        }
        if no_conversion && has(c, "HOSTCODEPAGE") {
            return raised("INVREQ", 81);
        }
        self.no_conversion(c)?;
        let chunking = match self.count(c, "CHUNKING")? {
            Some(n @ (CHUNKNO | CHUNKYES | CHUNKEND)) => n,
            // "The CHUNKING option is invalid."
            Some(_) => return raised("INVREQ", 120),
            None if has(c, "CHUNKYES") => CHUNKYES,
            None if has(c, "CHUNKEND") => CHUNKEND,
            None => CHUNKNO,
        };
        let is_chunk = chunking != CHUNKNO;
        let action = match self.count(c, "ACTION")? {
            Some(n @ (IMMEDIATE | EVENTUAL)) => n,
            // "Action code invalid."
            Some(_) => return raised("INVREQ", 11),
            // "If CHUNKING is specified, the IMMEDIATE option is assumed ... For message sends that
            // do not use chunked transfer-coding, EVENTUAL is the default."
            None if has(c, "IMMEDIATE") || is_chunk => IMMEDIATE,
            None => EVENTUAL,
        };
        let close = match self.count(c, "CLOSESTATUS")? {
            Some(n @ (CLOSE | NOCLOSE)) => n == CLOSE,
            // "Close status invalid."
            Some(_) => return raised("INVREQ", 13),
            None => has(c, "CLOSE"),
        };
        let Some(http) = request.http else {
            if is_chunk {
                // "Chunking cannot be used with non-HTTP messages."
                return raised("INVREQ", 85);
            }
            if has(c, "CONTAINER") {
                return raised("INVREQ", 148);
            }
            if let Some(o) = ["STATUSCODE", "STATUSTEXT", "STATUSLEN", "LENGTH", "MEDIATYPE", "CLOSESTATUS", "CLOSE", "NOCLOSE"].into_iter().find(|o| has(c, o)) {
                return unsettled(decide("UCI045"), format!("not supported: {o} of a message of the USER protocol, as the API reference does not say what it does then: {}", c.text));
            }
            let body = self.body(c, chunking)?;
            return self.responds(c, Response { is_http: false, status: 0, text: None, headers: Vec::new(), body }, action);
        };
        let state = self.state().web.sent;
        if state == Sent::Done {
            return wrong(format!("not supported: a second response after one with IMMEDIATE, as the API reference says only that \"an error is returned\": {}", c.text));
        }
        if is_chunk && matches!(http.version.as_str(), "HTTP/1.0" | "1.0") {
            // "Chunking cannot be used with HTTP/1.0 clients."
            return raised("INVREQ", 86);
        }
        if state == Sent::Chunking {
            if !is_chunk {
                return unsettled(decide("UCI046"), format!("not supported: WEB SEND without CHUNKING during a chunked response, as the API reference does not say what it does: {}", c.text));
            }
            for (options, resp2) in [
                (&["STATUSCODE", "STATUSTEXT"][..], 90),
                (&["CHARACTERSET", "CLNTCODEPAGE"], 91),
                (&["HOSTCODEPAGE"], 92),
                (&["MEDIATYPE"], 93),
                (&["CLOSESTATUS", "CLOSE", "NOCLOSE"], 94),
                (&["SERVERCONV", "SRVCONVERT", "NOSRVCONVERT"], 95),
            ] {
                if options.iter().any(|o| has(c, o)) {
                    return raised("INVREQ", resp2);
                }
            }
        }
        if is_chunk && (has(c, "DOCTOKEN") || has(c, "CONTAINER")) {
            return wrong(format!("not supported: a chunked response from a document or a container, which the API reference says cannot be: {}", c.text));
        }
        if chunking == CHUNKEND && state != Sent::Chunking {
            return unsettled(decide("UCI047"), format!("not supported: CHUNKEND without a chunk before it, as the API reference does not say what it does: {}", c.text));
        }
        let body = self.body(c, chunking)?;
        if state == Sent::Chunking {
            return self.sends_chunk((chunking == CHUNKYES).then_some(body));
        }
        let status = self.count(c, "STATUSCODE")?.unwrap_or(200);
        // "For status codes 204, 205, and 304, a message body is not allowed."
        if matches!(status, 204 | 205 | 304) {
            return raised("INVREQ", 72);
        }
        let text = if has(c, "STATUSTEXT") {
            let n = match self.count(c, "STATUSLEN")?.or(self.count(c, "LENGTH")?) {
                Some(n) => usize::try_from(n).unwrap_or(0),
                None => self.area_in(c, "STATUSTEXT")?.unwrap_or(0),
            };
            Some(self.sent_bytes(c, "STATUSTEXT", self.part_of(c, "STATUSTEXT", n)?, n)?.to_vec())
        } else {
            None
        };
        let mut headers = std::mem::take(&mut self.state_mut().web.headers);
        let written = |headers: &Pairs, name: &str| headers.iter().any(|(n, _)| n.eq_ignore_ascii_case(name.as_bytes()));
        if has(c, "MEDIATYPE") {
            let n = self.area_in(c, "MEDIATYPE")?.unwrap_or(0).min(56);
            let given = self.sent_bytes(c, "MEDIATYPE", self.part_of(c, "MEDIATYPE", n)?, n)?.to_vec();
        // "up to 56 alphanumeric characters, including appropriate punctuation": the media types of
        // RFC 6838 (4.2) are ASCII; what CICS does with other bytes is not told.
        if !given.is_ascii() {
            return unsettled(decide("UCI048"), format!("not supported: a MEDIATYPE with the bytes {}, which are not ASCII, as media types are ASCII (RFC 6838, 4.2) and the API reference does not say what CICS does with others: {}", hex_of(&given), c.text));
        }
        let given = String::from_utf8(given).expect("it is ASCII").trim_end().to_string();
            // "CICS checks that the format of the media type is correct": "up to 56 alphanumeric
            // characters, including appropriate punctuation, but not spaces".
            if !is_media_type(&given) {
                return raised("INVREQ", 32);
            }
            // "if the header is appropriate for a response, CICS does not overwrite it, but allows
            // the application's version to be used."
            if !written(&headers, "Content-Type") {
                headers.push((b"Content-Type".to_vec(), given.into_bytes()));
            }
        }
        // "CICS writes a Connection header with the "close" connection option."
        if close && !written(&headers, "Connection") {
            headers.push((b"Connection".to_vec(), b"close".to_vec()));
        }
        if is_chunk {
            self.state_mut().web.eventual = None;
            self.state_mut().web.last_send = Some(None);
            self.shows(&Response { is_http: true, status, text, headers, body: Vec::new() })?;
            self.state_mut().web.sent = Sent::Chunking;
            return self.sends_chunk(Some(body));
        }
        let response = Response { is_http: true, status, text, headers, body };
        self.responds(c, response, action)
    }

    /// The body of a WEB SEND which is not CHUNKEND, from FROM, DOCTOKEN or CONTAINER.
    fn body(&mut self, c: &Command<Self::Parts>, chunking: i128) -> Done<Vec<u8>> {
        let length = self.count(c, "FROMLENGTH")?;
        match chunking {
            CHUNKEND if has(c, "FROM") => return raised("INVREQ", 129),
            CHUNKEND if length.is_some() => return raised("INVREQ", 130),
            CHUNKEND => return Ok(Vec::new()),
            // "CHUNKYES specified, FROM option required", and FROMLENGTH.
            CHUNKYES if !has(c, "FROM") => return raised("INVREQ", 127),
            CHUNKYES if length.is_none() => return raised("INVREQ", 128),
            _ => {}
        }
        let is_no = has(c, "CHUNKING") || has(c, "CHUNKNO");
        if has(c, "FROM") {
            let n = match length {
                // "CHUNKING option not specified, FROMLENGTH option required", or "CHUNKNO specified".
                None => return raised("INVREQ", if is_no { 126 } else { 124 }),
                // "FROMLENGTH option specified as zero."
                Some(0) => return raised("INVREQ", 131),
                // "The FROMLENGTH option value was not greater than zero."
                Some(n) if n < 0 => return raised("LENGERR", 50),
                Some(n) => n as usize,
            };
            return Ok(self.sent_bytes(c, "FROM", self.part_of(c, "FROM", n)?, n)?.to_vec());
        }
        if length.is_some() {
            // "CHUNKNO specified, FROM option required", or "FROM option required".
            return raised("INVREQ", if is_no { 125 } else { 122 });
        }
        if has(c, "DOCTOKEN") {
            let token = self.token_in(c, "DOCTOKEN")?;
            // "The document has not been created, or has been deleted."
            let Some(data) = self.document_data(&token) else { return raised("NOTFND", 1) };
            return Ok(data);
        }
        if has(c, "CONTAINER") {
            let channel = match self.name_in(c, "CHANNEL")? {
                // "The channel specified by the CHANNEL option could not be found."
                Some(name) => self.channel_named(&name).map_or_else(|| raised("CHANNELERR", 2), Ok)?,
                None => self.current_channel().map_or_else(|| raised("INVREQ", 145), Ok)?,
            };
            let name = self.name_in(c, "CONTAINER")?.unwrap_or_default();
            // "The container specified by the CONTAINER option could not be found."
            return self.container_data(channel, &name).map_or_else(|| raised("CONTAINERERR", 2), Ok);
        }
        // "No message body specified. Use FROM, DOCTOKEN or CHUNKEND."
        raised("INVREQ", 123)
    }

    /// A response which is not chunked: "If the EVENTUAL option was used for the first response, the
    /// second response overwrites the components of the previous response."
    fn responds(&mut self, c: &Command<Self::Parts>, response: Response, action: i128) -> Done<()> {
        // "the Web domain keeps a copy of the information for a document after it is sent" with
        // ACTION(EVENTUAL), unless DOCDELETE.
        let mut kept = None;
        if has(c, "DOCTOKEN") {
            let token = self.token_in(c, "DOCTOKEN")?;
            if action == EVENTUAL && !has(c, "DOCDELETE") {
                kept = self.copy_of_document(&token).map(|d| (token, d));
            }
            // "CICS deletes the document after the document contents are saved for sending."
            if has(c, "DOCDELETE") {
                self.deletes_document(&token);
            }
        }
        self.state_mut().web.last_send = Some(kept);
        if action == EVENTUAL {
            self.state_mut().web.eventual = Some(response);
            return Ok(());
        }
        self.state_mut().web.eventual = None;
        self.shows(&response)?;
        self.state_mut().web.sent = Sent::Done;
        Ok(())
    }

    /// A chunk, or the end of the chunks.
    fn sends_chunk(&mut self, chunk: Option<Vec<u8>>) -> Done<()> {
        match chunk {
            Some(data) => writeln!(self.out(), "WEB response chunk\n    {}", quoted(&data)).map_err(Problem::from)?,
            None => {
                writeln!(self.out(), "WEB response end of chunks").map_err(Problem::from)?;
                self.state_mut().web.sent = Sent::Done;
            }
        }
        Ok(())
    }

    /// What is sent: the status line, the headers and the body of a response of HTTP, of which
    /// CICS adds others, such as Date and Content-Length; or the data of a message.
    fn shows(&mut self, r: &Response) -> Result<(), Problem> {
        let out = self.out();
        if !r.is_http {
            writeln!(out, "WEB message\n    {}", quoted(&r.body))?;
            return Ok(());
        }
        match &r.text {
            Some(t) => writeln!(out, "WEB response {} {}", r.status, quoted(t))?,
            None => writeln!(out, "WEB response {}", r.status)?,
        }
        for (n, v) in &r.headers {
            let mut header = n.clone();
            header.extend_from_slice(b": ");
            header.extend_from_slice(v);
            writeln!(out, "    {}", quoted(&header))?;
        }
        if !r.body.is_empty() {
            writeln!(out, "    {}", quoted(&r.body))?;
        }
        Ok(())
    }

    /// WEB WRITE HTTPHEADER, of a response.
    fn writes_header(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        if self.request()?.http.is_none() {
            return wrong(format!("not supported: WEB WRITE HTTPHEADER for a message of the USER protocol, which has no headers: {}", c.text));
        }
        let web = &self.state().web;
        if web.sent != Sent::Nothing {
            return unsettled(decide("UCI049"), format!("not supported: WEB WRITE HTTPHEADER after the response was sent, which would be a trailing header, as the API reference does not say which headers are \"not allowed as a trailing header\": {}", c.text));
        }
        if web.eventual.is_some() {
            return unsettled(decide("UCI050"), format!("not supported: WEB WRITE HTTPHEADER after WEB SEND ACTION(EVENTUAL), as the API reference does not say whether the header is of that response: {}", c.text));
        }
        // "The length in NAMELENGTH is not greater than zero", and "The length in VALUELENGTH is not
        // greater than zero or greater than 32000".
        let name_length = match self.count(c, "NAMELENGTH")? {
            Some(n) => n,
            None => self.area_in(c, "HTTPHEADER")?.unwrap_or(0) as i128,
        };
        if name_length <= 0 {
            return raised("LENGERR", 35);
        }
        let value_length = match self.count(c, "VALUELENGTH")? {
            Some(n) => n,
            None => self.area_in(c, "VALUE")?.unwrap_or(0) as i128,
        };
        if !(1..=32000).contains(&value_length) {
            return raised("LENGERR", 55);
        }
        let name = self.sent_bytes(c, "HTTPHEADER", self.part_of(c, "HTTPHEADER", name_length as usize)?, name_length as usize)?.to_vec();
        let value = self.sent_bytes(c, "VALUE", self.part_of(c, "VALUE", value_length as usize)?, value_length as usize)?.to_vec();
        self.state_mut().web.headers.push((name, value));
        Ok(())
    }

    /// WEB RETRIEVE: "the document that is retrieved is the document that was sent, and it does not
    /// include any changes that might have occurred up to the time when the RETRIEVE command is
    /// issued."
    fn retrieves_sent(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        self.request()?;
        match self.state().web.last_send.clone() {
            // "A WEB SEND command has not been issued."
            None => raised("INVREQ", 2),
            // "the last WEB SEND specified DOCSTATUS(DOCDELETE) or the last WEB SEND was not a SEND
            // for a document with ACTION(EVENTUAL)."
            Some(None) => raised("NOTFND", 1),
            Some(Some((token, document))) => {
                self.restores_document(token, document);
                let Some(Value::Target(p)) = option(c, "DOCTOKEN") else { unreachable!("DOCTOKEN is there") };
                Ok(self.puts_text_at("DOCTOKEN", p, &token, 16)?)
            }
        }
    }

    /// When the task ends: a response of ACTION(EVENTUAL) is sent; "If all of the chunks are sent
    /// successfully but the application does not issue the final WEB SEND command with the CHUNKEND
    /// option, the transaction is abended with abend code AWBP."
    fn ends_web(&mut self) -> Result<(), Problem> {
        if self.state().web.sent == Sent::Chunking {
            return Err(Problem::Text("the task ends with the abend AWBP: a chunked response without WEB SEND CHUNKEND".into()));
        }
        if let Some(r) = self.state_mut().web.eventual.take() {
            self.shows(&r)?;
        }
        Ok(())
    }
}

impl<E: Executes + ?Sized> Webs for E {}

/// The value of the first Content-Type header.
fn content_type(http: &Http) -> Option<String> {
    http.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case("Content-Type")).map(|(_, v)| v.clone())
}

/// The media type of a Content-Type, without its parameters.
fn media_type(content_type: &str) -> &str {
    content_type.split(';').next().unwrap_or_default().trim()
}

/// The charset parameter of a Content-Type.
fn charset(content_type: &str) -> Option<String> {
    content_type.split(';').skip(1).find_map(|p| {
        let (name, value) = p.split_once('=')?;
        name.trim().eq_ignore_ascii_case("charset").then(|| value.trim().trim_matches('"').to_string())
    })
}

/// A type and a subtype, and maybe parameters, with no spaces.
fn is_media_type(t: &str) -> bool {
    let kind = t.split(';').next().unwrap_or_default();
    match kind.split_once('/') {
        Some((a, b)) => !a.is_empty() && !b.is_empty() && !b.contains('/') && !t.contains(' ') && t.len() <= 56,
        None => false,
    }
}

/// Whether two names, in the bytes of `encoding` (that of the source), are the same without regard to case: the
/// letters of ASCII of single-byte characters are folded, the bytes of a character of more than one byte are compared
/// as they are, as the second byte of one of Shift_JIS can be a letter (ア X'8341', ヂ X'8361'). In ISO-2022-JP all
/// bytes are of ASCII, also those of a kanji after ESC $ B (WHATWG Encoding Standard 12.2.1): チ is ESC $ B %A ESC ( B
/// and メ ESC $ B %a ESC ( B, so its names are read by their characters even when all their bytes are of ASCII.
fn same_name(a: &[u8], b: &[u8], encoding: Option<&str>) -> bool {
    if a.len() != b.len() {
        return false;
    }
    if a.is_ascii() && b.is_ascii() && !encoding.is_some_and(crate::screens::is_iso_2022_jp) {
        return a.eq_ignore_ascii_case(b);
    }
    let (ca, cb) = (cobaltite_core::util::characters_with(a, encoding), cobaltite_core::util::characters_with(b, encoding));
    ca.len() == cb.len()
        && ca.iter().zip(&cb).all(|((ra, _), (rb, _))| {
            ra == rb && if ra.len() == 1 { a[ra.clone()].eq_ignore_ascii_case(&b[rb.clone()]) } else { a[ra.clone()] == b[rb.clone()] }
        })
}

/// "HOSTNAME: The HOST option contains a character host name. IPV4: The address is a dotted
/// decimal IPv4 address. IPV6: The address is a colon hexadecimal IPv6 address."
fn host_type(host: &str) -> i128 {
    let parts: Vec<&str> = host.split('.').collect();
    let is_byte = |p: &&str| !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u16>().is_ok_and(|n| n <= 255);
    if host.contains(':') {
        IPV6
    } else if parts.len() == 4 && parts.iter().all(is_byte) {
        IPV4
    } else {
        HOSTNAME
    }
}

/// The pairs of a query string or of a form of application/x-www-form-urlencoded, unescaped: `+` is
/// a space, and `%` with two hexadecimal digits a byte. `None` if one is not a name and a value with
/// `=` between, or has a wrong escape. The bytes are in `encoding` (None: as they are): only characters
/// of ASCII separate and escape, not the bytes of a kanji of ISO-2022-JP (see [`ascii_characters`]).
fn pairs(data: &[u8], encoding: Option<&str>) -> Option<Pairs> {
    let ascii = ascii_characters(data, encoding);
    let is = |i: usize, b: u8| ascii[i] && data[i] == b;
    let mut all = Vec::new();
    let mut start = 0;
    for end in (0..=data.len()).filter(|&i| i == data.len() || is(i, b'&')) {
        let at = (start..end).find(|&i| is(i, b'='))?;
        all.push((unescape(&data[start..at], &ascii[start..at])?, unescape(&data[at + 1..end], &ascii[at + 1..end])?));
        start = end + 1;
    }
    Some(all)
}

/// Whether each byte is a character of ASCII by itself in `encoding`. In ISO-2022-JP every byte is
/// one of ASCII, also those of a kanji after ESC $ B and of the escape sequences (WHATWG Encoding
/// Standard 12.2.1): ア is ESC $ B %" ESC ( B, whose % is no escape, and 界 ESC $ B 3& ESC ( B,
/// whose & separates no pairs. No byte of a character of more than one byte is a byte of ASCII
/// below X'40' in Shift_JIS, EUC-JP or UTF-8.
fn ascii_characters(data: &[u8], encoding: Option<&str>) -> Vec<bool> {
    if !encoding.is_some_and(crate::screens::is_iso_2022_jp) {
        return data.iter().map(u8::is_ascii).collect();
    }
    let mut all = vec![false; data.len()];
    for (range, c) in cobaltite_core::util::characters_with(data, encoding) {
        if range.len() == 1 && c == Some(data[range.start] as char) {
            all[range.start] = true;
        }
    }
    all
}

/// Unescapes a name or a value, of which `ascii` tells which bytes are characters of ASCII.
fn unescape(text: &[u8], ascii: &[bool]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        match text[i] {
            b'+' if ascii[i] => out.push(b' '),
            b'%' if ascii[i] => {
                let hex = text.get(i + 1..i + 3).filter(|h| h.iter().all(u8::is_ascii_hexdigit))?;
                out.push(u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?);
                i += 2;
            }
            b => out.push(b),
        }
        i += 1;
    }
    Some(out)
}

/// The bytes which are not ASCII in some bytes, as X'..' of COBOL, for messages.
fn hex_of(bytes: &[u8]) -> String {
    format!("X'{}'", bytes.iter().filter(|b| !b.is_ascii()).map(|b| format!("{b:02X}")).collect::<String>())
}
