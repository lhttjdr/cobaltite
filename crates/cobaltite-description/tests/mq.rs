//! IBM MQ: `[mq]` of the description of the input and what the mode "ibm-mq" does with each call
//! of the MQI (`cobaltite_description::mq`), with a client which stands for the C client of IBM
//! MQ, so that these run without a queue manager. Each test names the page of the IBM MQ 9.4.x
//! reference it rests on; `apps/cobaltite-cli/tests/mq_mode.rs` runs programs against a real queue
//! manager.

use std::path::Path;

use cobaltite_description::mq::{self, Arguments, Client, Codes, Mode, Mq, Orders, MQGMO, MQMD, MQOD, MQPMO};
use cobaltite_description::Description;

fn read(text: &str) -> Result<Description, String> {
    Description::parse(text, "in.toml", Path::new(".")).map_err(|e| e.to_string())
}

#[test]
fn mq_mode_ibm_mq() {
    let d = read("format = 1\n[mq]\nmode = \"ibm-mq\"\n").unwrap();
    assert_eq!(d.mq, Some(Mq { mode: Mode::IbmMq }));
    assert_eq!(read("format = 1\n").unwrap().mq, None);
    let e = read("format = 1\n[mq]\nmode = \"mock\"\n").unwrap_err();
    assert!(e.contains("the mode of mq mock is not known: it can be \"ibm-mq\""), "{e}");
    let e = read("format = 1\n[mq]\n").unwrap_err();
    assert!(e.contains("mq needs mode"), "{e}");
    let e = read("format = 1\n[mq]\nmode = \"ibm-mq\"\nconnect = \"x\"\n").unwrap_err();
    assert!(e.contains("connect is not something which mq has"), "{e}");
}

/// Each call of the MQI with its page and the number of parameters of its COBOL invocation, as
/// `cobaltite_graph::mq::CALLS` has them (T0138, T0149, T0588): MQBACK
/// q101690_, MQBEGIN q101700_, MQBUFMH q101710_, MQCB q101720_, MQCLOSE q101740_, MQCMIT q101750_,
/// MQCONN q101760_, MQCONNX q101770_, MQCRTMH q101780_, MQCTL q101790_, MQDISC q101800_, MQDLTMH
/// q101810_, MQDLTMP q101820_, MQGET q101830_, MQINQ q101840_, MQINQMP q101850_, MQMHBUF q101860_,
/// MQOPEN q101870_, MQPUT q101880_, MQPUT1 q101890_, MQSET q101900_, MQSETMP q101910_, MQSTAT
/// q101920_, MQSUB q101930_, MQSUBRQ q101940_. Those made: MQCONN, MQCONNX, MQDISC, MQOPEN, MQCLOSE,
/// MQPUT, MQPUT1, MQGET, MQCMIT, MQBACK, MQINQ, MQSET.
#[test]
fn calls_q101640_and_their_pages() {
    let expected = [
        ("MQBACK", "q101690_", 3, true),
        ("MQBEGIN", "q101700_", 4, false),
        ("MQBUFMH", "q101710_", 9, false),
        ("MQCB", "q101720_", 8, false),
        ("MQCLOSE", "q101740_", 5, true),
        ("MQCMIT", "q101750_", 3, true),
        ("MQCONN", "q101760_", 4, true),
        ("MQCONNX", "q101770_", 5, true),
        ("MQCRTMH", "q101780_", 5, false),
        ("MQCTL", "q101790_", 5, false),
        ("MQDISC", "q101800_", 3, true),
        ("MQDLTMH", "q101810_", 5, false),
        ("MQDLTMP", "q101820_", 6, false),
        ("MQGET", "q101830_", 9, true),
        ("MQINQ", "q101840_", 10, true),
        ("MQINQMP", "q101850_", 11, false),
        ("MQMHBUF", "q101860_", 10, false),
        ("MQOPEN", "q101870_", 6, true),
        ("MQPUT", "q101880_", 8, true),
        ("MQPUT1", "q101890_", 8, true),
        ("MQSET", "q101900_", 10, true),
        ("MQSETMP", "q101910_", 10, false),
        ("MQSTAT", "q101920_", 5, false),
        ("MQSUB", "q101930_", 6, false),
        ("MQSUBRQ", "q101940_", 6, false),
    ];
    assert_eq!(mq::CALLS.len(), expected.len());
    for (name, page, count, made) in expected {
        let c = mq::call(&name.to_lowercase()).unwrap_or_else(|| panic!("{name}"));
        assert_eq!((c.name, c.page, c.parameters, c.refused.is_none()), (name, format!("IBM MQ 9.4 {page}").as_str(), count, made), "{name}");
    }
    assert!(mq::call("MQX").is_none());
}

// -- a program's arguments and a client without a queue manager --------------

#[derive(Clone, Debug, PartialEq)]
enum Arg {
    Int(i64),
    Bytes(Vec<u8>),
    /// Bytes of items declared COMP-5, least significant byte first.
    Comp5(Vec<u8>),
    Omitted,
}

struct Args(Vec<Arg>);

impl Arguments for Args {
    fn count(&self) -> usize {
        self.0.len()
    }
    fn is_omitted(&self, i: usize) -> bool {
        self.0[i] == Arg::Omitted
    }
    fn long(&self, i: usize) -> Result<i32, String> {
        match &self.0[i] {
            Arg::Int(n) => Ok(*n as i32),
            other => Err(format!("{other:?} is no integer")),
        }
    }
    fn set_long(&mut self, i: usize, value: i32) -> Result<(), String> {
        self.0[i] = Arg::Int(value.into());
        Ok(())
    }
    fn bytes(&self, i: usize) -> Result<Vec<u8>, String> {
        match &self.0[i] {
            Arg::Bytes(b) | Arg::Comp5(b) => Ok(b.clone()),
            other => Err(format!("{other:?} has no bytes")),
        }
    }
    fn set_bytes(&mut self, i: usize, offset: usize, bytes: &[u8]) -> Result<(), String> {
        let (Arg::Bytes(b) | Arg::Comp5(b)) = &mut self.0[i] else { return Err("no bytes".into()) };
        b[offset..offset + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }
    fn name(&self, i: usize) -> String {
        format!("ARG-{}", i + 1)
    }
    fn is_little(&self, i: usize, _offset: usize, _size: usize) -> Result<bool, String> {
        Ok(matches!(self.0[i], Arg::Comp5(_)))
    }
}

/// One queue, what the calls got, as the C client would.
#[derive(Default)]
struct Fake {
    calls: Vec<String>,
    queue: Vec<(Vec<u8>, Vec<u8>)>,
    /// The MQMD of the last MQPUT, as the C client got it.
    put_md: Vec<u8>,
    /// A DataLength which MQGET gives instead.
    data_length: Option<i32>,
}

fn ne(c: &[u8], at: usize) -> i32 {
    i32::from_ne_bytes(c[at..at + 4].try_into().unwrap())
}

impl Client for Fake {
    fn connect(&mut self, queue_manager: &[u8; 48], options: i32) -> (i32, Codes) {
        self.calls.push(format!("connect {} {options}", String::from_utf8_lossy(queue_manager).trim_end()));
        (7, (0, 0))
    }
    fn disconnect(&mut self, hconn: i32) -> (i32, Codes) {
        self.calls.push(format!("disconnect {hconn}"));
        (-1, (0, 0))
    }
    fn open(&mut self, hconn: i32, object: &mut [u8], options: i32) -> (i32, Codes) {
        self.calls.push(format!("open {hconn} {} {} {options}", ne(object, 8), String::from_utf8_lossy(&object[12..60]).trim_end()));
        object[60..68].copy_from_slice(b"QM1     ");
        (3, (0, 0))
    }
    fn close(&mut self, hconn: i32, hobj: i32, options: i32) -> (i32, Codes) {
        self.calls.push(format!("close {hconn} {hobj} {options}"));
        (-1, (0, 0))
    }
    fn put(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &[u8]) -> Codes {
        self.calls.push(format!("put {hconn} {hobj} {} {}", ne(message, 4), ne(options, 8)));
        self.put_md = message.to_vec();
        message[48..72].copy_from_slice(&[0xAB; 24]);
        self.queue.push((message.to_vec(), buffer.to_vec()));
        (0, 0)
    }
    fn put1(&mut self, hconn: i32, _object: &mut [u8], message: &mut [u8], options: &mut [u8], buffer: &[u8]) -> Codes {
        self.put(hconn, 0, message, options, buffer)
    }
    fn get(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &mut [u8]) -> (i32, Codes) {
        self.calls.push(format!("get {hconn} {hobj} {} {}", ne(options, 4), ne(options, 12)));
        if self.queue.is_empty() {
            // MQCC_FAILED, MQRC_NO_MSG_AVAILABLE
            return (0, (2, 2033));
        }
        let (md, data) = self.queue.remove(0);
        message[..364].copy_from_slice(&md[..364]);
        let n = data.len().min(buffer.len());
        buffer[..n].copy_from_slice(&data[..n]);
        (self.data_length.unwrap_or(data.len() as i32), (0, 0))
    }
    fn commit(&mut self, hconn: i32) -> Codes {
        self.calls.push(format!("commit {hconn}"));
        (0, 0)
    }
    fn back_out(&mut self, hconn: i32) -> Codes {
        self.calls.push(format!("back {hconn}"));
        (0, 0)
    }
    fn inquire(&mut self, hconn: i32, hobj: i32, selectors: &[i32], integers: &mut [i32], characters: &mut [u8]) -> Codes {
        self.calls.push(format!("inquire {hconn} {hobj} {selectors:?}"));
        integers.iter_mut().enumerate().for_each(|(i, n)| *n = 100 + i as i32);
        characters.fill(b'C');
        (0, 0)
    }
    fn set(&mut self, hconn: i32, hobj: i32, selectors: &[i32], integers: &[i32], characters: &[u8]) -> Codes {
        self.calls.push(format!("set {hconn} {hobj} {selectors:?} {integers:?} {}", String::from_utf8_lossy(characters)));
        (0, 0)
    }
}

fn be(n: i32) -> [u8; 4] {
    n.to_be_bytes()
}

fn long(b: &[u8], at: usize) -> i32 {
    i32::from_be_bytes(b[at..at + 4].try_into().unwrap())
}

/// An MQMD as COPY CMQMDV declares it (IBM MQ 9.4 q097390_), BINARY most significant byte first.
fn mqmd(version: i32, encoding: i32) -> Vec<u8> {
    let mut b = vec![b' '; 364];
    b[..4].copy_from_slice(b"MD  ");
    for (at, n) in [(4, version), (8, 0), (12, 8), (16, -1), (20, 0), (24, encoding), (28, 1208), (40, -1), (44, 2), (96, 0), (272, 0), (348, 1), (352, 0), (356, 0), (360, -1)] {
        b[at..at + 4].copy_from_slice(&be(n));
    }
    b[48..96].fill(0);
    b[32..40].copy_from_slice(b"MQSTR   ");
    b
}

fn mqod(version: i32, name: &str) -> Vec<u8> {
    let mut b = vec![b' '; 400];
    b[..4].copy_from_slice(b"OD  ");
    b[4..8].copy_from_slice(&be(version));
    b[8..12].copy_from_slice(&be(1));
    b[12..12 + name.len()].copy_from_slice(name.as_bytes());
    b
}

fn mqpmo(version: i32, options: i32) -> Vec<u8> {
    let mut b = vec![0; 128];
    b[..4].copy_from_slice(b"PMO ");
    b[4..8].copy_from_slice(&be(version));
    b[8..12].copy_from_slice(&be(options));
    b[12..16].copy_from_slice(&be(-1));
    b[32..128].fill(b' ');
    b
}

fn mqgmo(version: i32, options: i32, wait: i32) -> Vec<u8> {
    let mut b = vec![0; 112];
    b[..4].copy_from_slice(b"GMO ");
    b[4..8].copy_from_slice(&be(version));
    b[8..12].copy_from_slice(&be(options));
    b[12..16].copy_from_slice(&be(wait));
    b[24..72].fill(b' ');
    b
}

fn name48(name: &str) -> Vec<u8> {
    format!("{name:<48}").into_bytes()
}

/// MQMD (IBM MQ 9.4 q097390_): Encoding at 24, Format at 32, MsgId at 48, CorrelId at 72; version 1
/// ends at 324 and version 2 at 364. The C client gets the BINARY fields in the order of the
/// machine, the characters as they are, and the program gets them back as BINARY.
#[test]
fn mqmd_offsets_q097390_() {
    let mut cobol = mqmd(2, 546);
    cobol[72..96].copy_from_slice(&[0x11; 24]);
    assert_eq!(mq::version_of(&MQMD, &cobol, false, "MD").unwrap(), (2, 364));
    let c = mq::to_c(&MQMD, &cobol, 364, &Orders::binary(&MQMD, 364));
    assert_eq!(ne(&c, 4), 2);
    assert_eq!(ne(&c, 24), 546);
    assert_eq!(&c[32..40], b"MQSTR   ");
    assert_eq!(&c[48..72], &[0; 24]);
    assert_eq!(&c[72..96], &[0x11; 24]);
    assert_eq!(ne(&c, 360), -1);
    assert_eq!(mq::from_c(&MQMD, &c, 364, &Orders::binary(&MQMD, 364)), cobol);
    let mut v1 = mqmd(1, 546);
    v1.truncate(324);
    assert_eq!(mq::version_of(&MQMD, &v1, false, "MD").unwrap(), (1, 324));
    let e = mq::version_of(&MQMD, &mqmd(2, 546)[..324], false, "MD").unwrap_err();
    assert!(e.contains("MD has 324 bytes, but MQMD version 2 has 364 (IBM MQ 9.4 q097390_)"), "{e}");
    let e = mq::version_of(&MQMD, &mqmd(3, 546), false, "MD").unwrap_err();
    assert!(e.contains("not supported: MQMD version 3 in MD (IBM MQ 9.4 q097390_)"), "{e}");
    // A version which is no BINARY of COBOL, as one in the order of an Intel machine, is no version.
    let mut swapped = mqmd(2, 546);
    swapped[4..8].copy_from_slice(&2i32.to_le_bytes());
    assert!(mq::version_of(&MQMD, &swapped, false, "MD").unwrap_err().contains("version 33554432"));
}

/// MQPMO (IBM MQ 9.4 q098650_): version 1 ends at 128, and version 2 adds pointers. MQGMO (IBM MQ
/// 9.4 q096710_, q096715_): versions 1 to 4 end at 72, 80, 100 and 112. MQOD (IBM MQ 9.4
/// q098100_): version 1 ends at 168, version 2 adds pointers.
#[test]
fn structure_versions_q098650_q096710_q096715_q098100_() {
    assert_eq!(MQPMO.versions, &[(1, 128)]);
    assert_eq!(MQGMO.versions, &[(1, 72), (2, 80), (3, 100), (4, 112)]);
    assert_eq!(MQOD.versions, &[(1, 168)]);
    let e = mq::version_of(&MQPMO, &mqpmo(2, 0), false, "PMO").unwrap_err();
    assert!(e.contains("not supported: MQPMO version 2 in PMO (IBM MQ 9.4 q098650_)") && e.contains("pointers"), "{e}");
    let e = mq::version_of(&MQOD, &mqod(2, "Q"), false, "OD").unwrap_err();
    assert!(e.contains("not supported: MQOD version 2 in OD (IBM MQ 9.4 q098100_)") && e.contains("pointers"), "{e}");
    for (v, end) in [(1, 72), (2, 80), (3, 100), (4, 112)] {
        assert_eq!(mq::version_of(&MQGMO, &mqgmo(v, 0, 0), false, "GMO").unwrap(), (v, end));
    }
    // MsgHandle, S9(18) BINARY at 104, is MQINT64 for the C client.
    let mut g = mqgmo(4, 0, 0);
    g[104..112].copy_from_slice(&5i64.to_be_bytes());
    let c = mq::to_c(&MQGMO, &g, 112, &Orders::binary(&MQGMO, 112));
    assert_eq!(i64::from_ne_bytes(c[104..112].try_into().unwrap()), 5);
}

/// Encoding is made of one constant of each kind (IBM MQ 9.4 q103990_); MQENC_NATIVE has 546 on
/// Linux on x86 and 17 for Micro Focus COBOL on Windows, and no value for Micro Focus COBOL on Linux
/// (IBM MQ 9.4 q091390_), so an MQPUT whose MQMD-ENCODING is no encoding, as four spaces, is refused
/// and not made.
#[test]
fn encoding_q091390_q103990_() {
    for e in [0, 17, 273, 546, 785, 1 + 16 + 1024] {
        assert!(mq::is_encoding(e), "{e}");
    }
    for e in [0x2020_2020, 3, 48, 1280, 4096, -1] {
        assert!(!mq::is_encoding(e), "{e}");
    }
    let mut fake = Fake::default();
    let spaces = i32::from_be_bytes(*b"    ");
    let mut a = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Bytes(mqmd(1, spaces)), Arg::Bytes(mqpmo(1, 0)), Arg::Int(2), Arg::Bytes(b"HI".to_vec()), Arg::Int(9), Arg::Int(9)]);
    let e = mq::execute("MQPUT", &mut a, &mut fake).unwrap_err();
    assert!(e.contains("not supported: MQMD-ENCODING 538976288 in ARG-3 of CALL 'MQPUT' is no encoding") && e.contains("q091390_"), "{e}");
    assert!(fake.calls.is_empty());
    assert_eq!(a.0[6], Arg::Int(9));
}

/// MQCONN (IBM MQ 9.4 q101760_), MQOPEN (q101870_), MQPUT (q101880_), MQGET (q101830_), MQCLOSE
/// (q101740_) and MQDISC (q101800_), with their parameters in the order and direction of the pages:
/// Hconn and Hobj come back, CompCode and Reason are set, MQMD and MQPMO are given back after the
/// call, and MQGET puts DataLength bytes of the message into Buffer.
#[test]
fn put_and_get_q101760_q101870_q101880_q101830_q101740_q101800_() {
    let mut fake = Fake::default();
    let mut conn = Args(vec![Arg::Bytes(name48("QM1")), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQCONN", &mut conn, &mut fake).unwrap();
    assert_eq!(conn.0[1..], [Arg::Int(7), Arg::Int(0), Arg::Int(0)]);
    // MQOO_OUTPUT 16
    let mut open = Args(vec![Arg::Int(7), Arg::Bytes(mqod(1, "CBL.Q")), Arg::Int(16), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQOPEN", &mut open, &mut fake).unwrap();
    assert_eq!(open.0[3..], [Arg::Int(3), Arg::Int(0), Arg::Int(0)]);
    let Arg::Bytes(od) = &open.0[1] else { panic!() };
    assert_eq!(&od[60..68], b"QM1     ");
    let mut put = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Bytes(mqmd(2, 546)), Arg::Bytes(mqpmo(1, 4)), Arg::Int(5), Arg::Bytes(b"HELLO WORLD".to_vec()), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQPUT", &mut put, &mut fake).unwrap();
    assert_eq!(ne(&fake.put_md, 24), 546);
    let Arg::Bytes(md) = &put.0[2] else { panic!() };
    assert_eq!(&md[48..72], &[0xAB; 24], "MsgId comes back");
    assert_eq!(long(md, 4), 2);
    assert_eq!(put.0[6..], [Arg::Int(0), Arg::Int(0)]);
    let mut get = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Bytes(mqmd(2, 0)), Arg::Bytes(mqgmo(2, 1, 1000)), Arg::Int(3), Arg::Bytes(b"........".to_vec()), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQGET", &mut get, &mut fake).unwrap();
    assert_eq!(get.0[5], Arg::Bytes(b"HEL.....".to_vec()));
    assert_eq!(get.0[6..], [Arg::Int(5), Arg::Int(0), Arg::Int(0)]);
    let Arg::Bytes(md) = &get.0[2] else { panic!() };
    assert_eq!(long(md, 24), 546);
    mq::execute("MQGET", &mut get, &mut fake).unwrap();
    assert_eq!(get.0[7..], [Arg::Int(2), Arg::Int(2033)]);
    let mut close = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQCLOSE", &mut close, &mut fake).unwrap();
    assert_eq!(close.0[1], Arg::Int(-1));
    let mut disc = Args(vec![Arg::Int(7), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQDISC", &mut disc, &mut fake).unwrap();
    assert_eq!(disc.0[0], Arg::Int(-1));
    assert_eq!(fake.calls, ["connect QM1 0", "open 7 1 CBL.Q 16", "put 7 3 2 4", "get 7 3 2 1000", "get 7 3 2 1000", "close 7 3 0", "disconnect 7"]);
}

/// MQPUT1 (IBM MQ 9.4 q101890_), MQCMIT (q101750_), MQBACK (q101690_), MQINQ (q101840_) and MQSET
/// (q101900_): the arrays of MQINQ and MQSET are of PIC S9(9) BINARY.
#[test]
fn put1_units_and_attributes_q101890_q101750_q101690_q101840_q101900_() {
    let mut fake = Fake::default();
    let mut put1 = Args(vec![Arg::Int(7), Arg::Bytes(mqod(1, "CBL.Q")), Arg::Bytes(mqmd(1, 546)), Arg::Bytes(mqpmo(1, 0)), Arg::Int(1), Arg::Bytes(b"X".to_vec()), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQPUT1", &mut put1, &mut fake).unwrap();
    mq::execute("MQCMIT", &mut Args(vec![Arg::Int(7), Arg::Int(9), Arg::Int(9)]), &mut fake).unwrap();
    mq::execute("MQBACK", &mut Args(vec![Arg::Int(7), Arg::Int(9), Arg::Int(9)]), &mut fake).unwrap();
    let selectors: Vec<u8> = [3, 20].iter().flat_map(|n: &i32| n.to_be_bytes()).collect();
    let mut inq = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Int(2), Arg::Bytes(selectors.clone()), Arg::Int(2), Arg::Bytes(vec![0; 8]), Arg::Int(4), Arg::Bytes(b"....".to_vec()), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQINQ", &mut inq, &mut fake).unwrap();
    assert_eq!(inq.0[5], Arg::Bytes([100i32, 101].iter().flat_map(|n| n.to_be_bytes()).collect()));
    assert_eq!(inq.0[7], Arg::Bytes(b"CCCC".to_vec()));
    let mut set = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Int(1), Arg::Bytes(selectors), Arg::Int(1), Arg::Bytes(5i32.to_be_bytes().to_vec()), Arg::Int(0), Arg::Bytes(Vec::new()), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQSET", &mut set, &mut fake).unwrap();
    assert_eq!(fake.calls[1..], ["commit 7", "back 7", "inquire 7 3 [3, 20]", "set 7 3 [3] [5] "]);
    let mut too_many = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Int(3), Arg::Bytes(vec![0; 8]), Arg::Int(0), Arg::Bytes(Vec::new()), Arg::Int(0), Arg::Bytes(Vec::new()), Arg::Int(9), Arg::Int(9)]);
    let e = mq::execute("MQINQ", &mut too_many, &mut fake).unwrap_err();
    assert!(e.contains("the count 3 is more than the 2 integers of ARG-4") && e.contains("q101840_"), "{e}");
}

/// What the pages do not settle, or the mode does not do, is refused and no call is made: MQCNO of
/// MQCONNX past version 1 (IBM MQ 9.4 q095410_; the MQCSP of versions 5 and later past Reserved2,
/// q095610_, q095615_), MQSUB, whose MQSD has no usable COBOL declaration (q100010_), a message
/// handle in MQGMO version 4 (q096715_), a BufferLength longer than Buffer (q101880_), and another
/// number of arguments than the page gives.
#[test]
fn refusals_q095410_q095610_q095615_q100010_q096715_() {
    let mut fake = Fake::default();
    let cno = |v: i32| {
        let mut b = vec![0; 200];
        b[..4].copy_from_slice(b"CNO ");
        b[4..8].copy_from_slice(&be(v));
        b
    };
    let connx = |v: i32| Args(vec![Arg::Bytes(name48("QM1")), Arg::Bytes(cno(v)), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQCONNX", &mut connx(1), &mut fake).unwrap();
    let e = mq::execute("MQCONNX", &mut connx(5), &mut fake).unwrap_err();
    assert!(e.contains("not supported: MQCNO version 5") && e.contains("q095410_") && e.contains("q095610_, q095615_"), "{e}");
    let e = mq::execute("MQCONNX", &mut connx(6), &mut fake).unwrap_err();
    assert!(e.contains("not supported: MQCNO version 6") && e.contains("no PIC"), "{e}");
    let sub = Args(vec![Arg::Int(7), Arg::Bytes(vec![0; 400]), Arg::Int(0), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    let e = mq::execute("MQSUB", &mut Args(sub.0), &mut fake).unwrap_err();
    assert!(e.contains("not supported: CALL 'MQSUB' in the mode \"ibm-mq\" (IBM MQ 9.4 q101930_)") && e.contains("q100010_"), "{e}");
    let mut gmo = mqgmo(4, 0, 0);
    gmo[104..112].copy_from_slice(&1i64.to_be_bytes());
    let mut get = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Bytes(mqmd(2, 0)), Arg::Bytes(gmo), Arg::Int(1), Arg::Bytes(vec![0; 1]), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    assert!(mq::execute("MQGET", &mut get, &mut fake).unwrap_err().contains("MQGMO-MSGHANDLE"));
    let mut put = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Bytes(mqmd(1, 546)), Arg::Bytes(mqpmo(1, 0)), Arg::Int(9), Arg::Bytes(b"HI".to_vec()), Arg::Int(9), Arg::Int(9)]);
    let e = mq::execute("MQPUT", &mut put, &mut fake).unwrap_err();
    assert!(e.contains("BufferLength 9 is more than the 2 bytes of ARG-6") && e.contains("q101880_"), "{e}");
    let e = mq::execute("MQCMIT", &mut Args(vec![Arg::Int(7), Arg::Int(9)]), &mut fake).unwrap_err();
    assert!(e.contains("CALL 'MQCMIT' has 2 arguments, but IBM MQ 9.4 q101750_ gives it 3 parameters"), "{e}");
    let e = mq::execute("MQCMIT", &mut Args(vec![Arg::Int(7), Arg::Omitted, Arg::Int(9)]), &mut fake).unwrap_err();
    assert!(e.contains("argument 2 is omitted"), "{e}");
    // An MQLONG which is no integer of 4 bytes of binary is refused before the call.
    let e = mq::execute("MQDISC", &mut Args(vec![Arg::Int(7), Arg::Bytes(vec![0; 4]), Arg::Int(9)]), &mut fake).unwrap_err();
    assert!(e.contains("CALL 'MQDISC'") && e.contains("q101800_"), "{e}");
    assert_eq!(fake.calls, ["connect QM1 0"]);
}

/// Without the feature mq the mode cannot run, and says so before anything runs.
#[cfg(not(all(feature = "mq", target_os = "linux")))]
#[test]
fn ibm_mq_needs_the_feature() {
    let e = mq::open_client(&Mq { mode: Mode::IbmMq }).err().unwrap();
    assert!(e.contains("needs cobaltite built with the feature mq"), "{e}");
}

/// MQINQ (IBM MQ 9.4 q101840_) and MQSET (q101900_) take arrays of MQLONG: an array the program
/// declares COMP-5 is read and given back in the order of COMP-5, and a structure declared so is
/// read so (IBM MQ 9.4 q097390_), not as BINARY.
#[test]
fn comp5_arrays_and_fields_q101840_q101900_q097390_() {
    let mut fake = Fake::default();
    let selectors: Vec<u8> = [3, 20].iter().flat_map(|n: &i32| n.to_le_bytes()).collect();
    let mut inq = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Int(2), Arg::Comp5(selectors), Arg::Int(2), Arg::Comp5(vec![0; 8]), Arg::Int(0), Arg::Bytes(Vec::new()), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQINQ", &mut inq, &mut fake).unwrap();
    assert_eq!(fake.calls, ["inquire 7 3 [3, 20]"]);
    assert_eq!(inq.0[5], Arg::Comp5([100i32, 101].iter().flat_map(|n| n.to_le_bytes()).collect()));
    let mut md = mqmd(2, 546);
    for at in [4, 8, 12, 16, 20, 24, 28, 40, 44, 96, 272, 348, 352, 356, 360] {
        md[at..at + 4].reverse();
    }
    let mut put = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Comp5(md), Arg::Bytes(mqpmo(1, 0)), Arg::Int(1), Arg::Bytes(b"X".to_vec()), Arg::Int(9), Arg::Int(9)]);
    mq::execute("MQPUT", &mut put, &mut fake).unwrap();
    assert_eq!((ne(&fake.put_md, 4), ne(&fake.put_md, 24), ne(&fake.put_md, 28)), (2, 546, 1208));
    let Arg::Comp5(back) = &put.0[2] else { panic!() };
    assert_eq!(i32::from_le_bytes(back[24..28].try_into().unwrap()), 546);
}

/// CodedCharSetId MQCCSI_Q_MGR (0, the initial value of MQMD, IBM MQ 9.4 q097390_) and the other
/// special values leave the CCSID to the C client, which takes one from its environment: an MQPUT
/// with them, or an MQGET with MQGMO_CONVERT, is refused and not made.
#[test]
fn ccsid_of_the_client_is_refused_q097390_() {
    let mut fake = Fake::default();
    for ccsid in [0, -1, -2, -3, -4] {
        let mut md = mqmd(1, 546);
        md[28..32].copy_from_slice(&be(ccsid));
        let mut put = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Bytes(md), Arg::Bytes(mqpmo(1, 0)), Arg::Int(1), Arg::Bytes(b"X".to_vec()), Arg::Int(9), Arg::Int(9)]);
        let e = mq::execute("MQPUT", &mut put, &mut fake).unwrap_err();
        assert!(e.contains(&format!("MQMD-CODEDCHARSETID {ccsid} in ARG-3 of CALL 'MQPUT' is no CCSID")) && e.contains("q097390_"), "{e}");
    }
    let mut md = mqmd(2, 0);
    md[28..32].copy_from_slice(&be(0));
    // MQGMO_CONVERT
    let mut get = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Bytes(md), Arg::Bytes(mqgmo(1, 16384, 0)), Arg::Int(1), Arg::Bytes(vec![0; 1]), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    let e = mq::execute("MQGET", &mut get, &mut fake).unwrap_err();
    assert!(e.contains("with MQGMO_CONVERT is no CCSID"), "{e}");
    assert!(fake.calls.is_empty());
}

/// MQCB (IBM MQ 9.4 q101720_) is refused: the callback would be a program of the run called from
/// the C client, with the parameters that MQCB_FUNCTION (q101730_) describes ("No entry point
/// called MQCB_FUNCTION is provided by the queue manager").
#[test]
fn mqcb_refusal_names_q101730_() {
    let mut fake = Fake::default();
    let mut cb = Args((0..8).map(|_| Arg::Int(0)).collect());
    let e = mq::execute("MQCB", &mut cb, &mut fake).unwrap_err();
    assert!(e.contains("not supported: CALL 'MQCB' in the mode \"ibm-mq\" (IBM MQ 9.4 q101720_)") && e.contains("MQCB_FUNCTION, q101730_, only describes the parameters"), "{e}");
    assert!(fake.calls.is_empty());
}

/// A negative DataLength from the C client (MQGET, IBM MQ 9.4 q101830_: DataLength is the length of
/// the message) is an error, not 0 bytes.
#[test]
fn negative_data_length_is_an_error_q101830_() {
    let mut fake = Fake { data_length: Some(-1), ..Fake::default() };
    fake.queue.push((mq::to_c(&MQMD, &mqmd(2, 546), 364, &Orders::binary(&MQMD, 364)), b"AB".to_vec()));
    let mut get = Args(vec![Arg::Int(7), Arg::Int(3), Arg::Bytes(mqmd(2, 0)), Arg::Bytes(mqgmo(1, 0, 0)), Arg::Int(2), Arg::Bytes(vec![0; 2]), Arg::Int(0), Arg::Int(9), Arg::Int(9)]);
    let e = mq::execute("MQGET", &mut get, &mut fake).unwrap_err();
    assert!(e.contains("the C client gave DataLength -1, which is negative (IBM MQ 9.4 q101830_)"), "{e}");
}

/// UCA040: "No parameter is returned as the value of the function" (IBM MQ 9.4 Developing Applications Reference, p. 201), so
/// the item after RETURNING of a CALL of the MQI gets nothing (HRLHLHPDF804): refused at each level but `unguaranteed`, whose
/// notice names the point. The other routines of the run-time system have reasons of their own.
#[test]
fn returning_of_a_call_of_the_mqi_uca040_hrlhlhpdf804_p201() {
    let of = |name: &str, level: Option<&str>| {
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        if let Some(l) = level {
            policy.take(l).unwrap();
        }
        cobaltite_description::services::returning_from(name, "R", &policy).map(|n| n.code)
    };
    for level in [None, Some("measured"), Some("UCA040=measured")] {
        for name in ["MQCONN", "mqput  "] {
            let e = of(name, level).unwrap_err();
            let place = format!("not supported: R after RETURNING of CALL {:?}, a routine of the run-time system, which gives no value back: no parameter of the MQI comes back as the value of the call (IBM MQ 9.4 Developing Applications Reference, p. 201) (UCA040 ", name.trim().to_uppercase());
            assert!(e.starts_with(&place), "{e}");
            assert_eq!(e.contains("measured was asked"), level.is_some(), "{e}");
        }
    }
    assert_eq!(of("MQCONN", Some("unguaranteed")), Ok("UCA040".to_string()));
}
