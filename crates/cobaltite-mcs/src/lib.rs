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
//! describes them. What is left to the implementor is in docs/communication.md.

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

/// The names as a text for people, such as `ORDERS/EAST`.
pub fn shown(names: &Names) -> String {
    let given: Vec<&str> = names.iter().map(String::as_str).take_while(|n| !n.is_empty()).collect();
    given.join("/")
}
