//! A message control system (MCS), as the communication module of COBOL 85 needs
//! one: named queues with sub-queues, terminals and destinations, which can be
//! enabled and disabled with keys, and messages made of segments.
//!
//! It knows nothing of COBOL programs. [`Engine`] is all of the logic, without
//! files, clocks and threads. [`System`] adds the files which stand for
//! devices, and [`Local`] is one for a single process. [`Service`] is one for
//! several, which connect to it with [`Remote`], and keeps its messages in a
//! [`Journal`]. What a program or
//! terminal wants is a [`Request`], and [`Control`] is who gets it, so that it
//! makes no difference where the engine is.
//!
//! The statements and their status keys are those of the COBOL 85 standard,
//! as "The Communication Module" of the Micro Focus Object COBOL 4.1 manual
//! describes them. What is left to the implementor is in docs/execution/communication.md.

pub mod cd;
mod client;
mod codec;
mod config;
mod device;
mod engine;
mod journal;
mod message;
mod service;
mod system;

pub use client::Remote;
pub use config::{names, Configuration, ConfigurationError, Destination, Key, Queue, Route, Terminal};
pub use device::Page;
pub use engine::{Change, Engine, Spot, Unit};
pub use journal::Journal;
pub use message::{
    Advance, Answer, Data, End, From, Message, Moment, Names, Outcome, Paths, Position, Receipt, Request, Segment, Started, To, MOST_LINES,
};
pub use service::{Clock, Service};
pub use system::{Control, Local, System};

/// The most characters one RECEIVE or SEND can be about: TEXT LENGTH has four
/// digits.
pub const MOST_TEXT: usize = 9999;

/// The most characters of a message. A longer one does not fit in any queue.
pub const MOST_MESSAGE: usize = 1 << 20;

/// The most segments of one.
pub const MOST_SEGMENTS: usize = 100_000;

/// `ORDERS/EAST`: a queue and its sub-queues, as `--started-by` of `cobaltite run` and
/// `COBALTITE_STARTED_BY` of a compiled program give them.
///
/// The names go to items of 12 character positions (atcomm of Server Express 4.0 SP2) in the
/// encoding in which the source is read, which is not known here. So only characters are counted
/// here: whether a name fits in the 12 bytes of its item in that encoding is for [`cd::put_initial`],
/// which refuses one that does not, rather than cutting it.
pub fn queue_names(text: &str) -> Result<Names, String> {
    let mut out = Names::default();
    let all: Vec<&str> = text.split('/').collect();
    if all.len() > out.len() || all.iter().any(|n| n.is_empty() || n.chars().count() > 12) {
        return Err(format!("{text} must have 1 to 4 names of 1 to 12 characters, with / between them"));
    }
    out.iter_mut().zip(all).for_each(|(to, n)| *to = n.to_string());
    Ok(out)
}

/// Whether `--mcs` gives the address of a service, a host with a port, rather than a file.
pub fn is_address(text: &str) -> bool {
    text.rsplit_once(':').is_some_and(|(host, port)| !host.is_empty() && port.parse::<u16>().is_ok()) && !std::path::Path::new(text).exists()
}

/// The names as a text for people, such as `ORDERS/EAST`.
pub fn shown(names: &Names) -> String {
    let given: Vec<&str> = names.iter().map(String::as_str).take_while(|n| !n.is_empty()).collect();
    given.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use cd::{Cd, Direction};

    /// The names put in the area of a `CD FOR INITIAL INPUT` of a program read in `encoding`.
    fn put(text: &str, encoding: &str) -> Result<Vec<u8>, String> {
        let mut area = vec![0; Direction::Input.size()];
        let cd = Cd { name: "I", encoding: Some(encoding) };
        cd::put_initial(cd, Direction::Input, &mut area, Some(Started::Queue(queue_names(text)?)))?;
        Ok(area)
    }

    /// atcomm (Server Express 4.0 SP2): SYMBOLIC QUEUE and its sub-queues are PIC X(12) in the
    /// encoding of the source. `--started-by` counts characters, so a name of six kanji, 18 bytes in
    /// UTF-8 but 12 in Shift_JIS and EUC-JP, fits; one of seven, 14 bytes there, is refused when it
    /// is put in the area, with the bytes of the encoding.
    #[test]
    fn started_by_counts_the_bytes_of_the_encoding_of_the_source_atcomm() {
        let six = "受注処理東京";
        assert_eq!(six.len(), 18);
        assert_eq!(queue_names(&format!("{six}/EAST")).unwrap(), Names::from([six, "EAST", "", ""].map(String::from)));
        for encoding in ["Shift_JIS", "EUC-JP"] {
            let area = put(&format!("{six}/EAST"), encoding).unwrap();
            assert_eq!(cobaltite_core::util::decode_strict_with(&area[..12], Some(encoding)).unwrap(), six, "{encoding}");
            assert_eq!(&area[12..24], b"EAST        ", "{encoding}");
            assert_eq!(
                put("受注処理東京都", encoding).unwrap_err(),
                format!("not supported: the SYMBOLIC QUEUE of I: 受注処理東京都 has 14 bytes in {encoding}, the encoding in which the source is read, and the item 12")
            );
        }
        // Shift_JIS has 表 as X'955C', with a trail byte which is ASCII: six of them are 12 bytes.
        assert_eq!(&put("表表表表表表", "Shift_JIS").unwrap()[..12], b"\x95\x5C\x95\x5C\x95\x5C\x95\x5C\x95\x5C\x95\x5C");
    }

    /// More than 12 characters cannot fit in any encoding, so they are refused before the run, as are
    /// empty names and more than 4.
    #[test]
    fn started_by_has_1_to_4_names_of_1_to_12_characters_atcomm() {
        assert!(queue_names("ABCDEFGHIJKL").is_ok());
        let refused = |text: &str| assert_eq!(queue_names(text).unwrap_err(), format!("{text} must have 1 to 4 names of 1 to 12 characters, with / between them"));
        refused("ABCDEFGHIJKLM");
        refused("受注処理東京都受注処理東京都");
        refused("Q//A");
        refused("Q/A/B/C/D");
        refused("");
    }
}
