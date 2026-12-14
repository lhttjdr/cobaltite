//! What goes to a message control system, and what comes back.

/// The symbolic names of a queue and its sub-queues, without the spaces at their
/// end. Those which are not given are empty.
pub type Names = [String; 4];

/// The date as YYMMDD, and the time as HHMMSSTT, where the last two are
/// hundredths of a second.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moment {
    pub date: u32,
    pub time: u32,
}

/// Where a message or segment is put on a device with lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    /// The device advances after the text, not before it.
    pub before: bool,
    pub advance: Advance,
    /// What is on the line already is replaced, not only written over.
    pub replaces: bool,
}

/// The most lines which SEND can advance.
pub const MOST_LINES: u32 = 9999;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Advance {
    Lines(u32),
    Page,
}

impl Default for Position {
    /// AFTER ADVANCING 1 LINE
    fn default() -> Position {
        Position { before: false, advance: Advance::Lines(1), replaces: false }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Segment {
    pub text: Vec<u8>,
    pub position: Position,
}

/// A complete one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    /// The terminal it is from; empty if that is not known.
    pub source: String,
    /// When it got into its queue.
    pub arrived: Moment,
    /// At least one.
    pub segments: Vec<Segment>,
    /// It is the last one of a group.
    pub ends_group: bool,
}

impl Message {
    pub fn len(&self) -> usize {
        self.segments.iter().map(|s| s.text.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// What comes at the end of a text which is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum End {
    /// More of the same segment follows.
    Nothing,
    /// ESI
    Segment,
    /// EMI
    Message,
    /// EGI
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    Queue(Names),
    /// For an input-output CD.
    Terminal(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum To {
    /// Empty if the count of destinations is not valid.
    Destinations(Vec<String>),
    /// For an input-output CD.
    Terminal(String),
}

/// What ENABLE and DISABLE are for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Paths {
    /// INPUT: from all terminals to these queues.
    Queue(Names),
    /// INPUT TERMINAL: from this one to all queues.
    Source(String),
    /// I-O TERMINAL
    Terminal(String),
    /// OUTPUT
    Destinations(Vec<String>),
}

#[derive(Clone, PartialEq, Eq)]
pub enum Request {
    /// RECEIVE: at most `size` characters.
    Receive { from: From, segment: bool, size: usize, waits: bool },
    /// ACCEPT MESSAGE COUNT
    Count { queue: Names },
    /// SEND. `text` is `None` if there is no FROM. `too_long`: the length was not
    /// possible for what is after FROM.
    Send { to: To, text: Option<Vec<u8>>, too_long: bool, end: End, position: Position },
    Purge { to: To },
    /// ENABLE and DISABLE
    Switch { on: bool, paths: Paths, key: String },
    /// A terminal puts in a message. `source` is empty if it does not tell its
    /// name.
    Put { to: From, source: String, segments: Vec<Vec<u8>>, ends_group: bool },
    /// A terminal takes the next message which was sent to it.
    Take { from: To, waits: bool },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// The STATUS KEY, as a number.
    pub status: u8,
    /// The ERROR KEY for each destination.
    pub keys: Vec<u8>,
    pub data: Data,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Data {
    #[default]
    Nothing,
    /// There is no message.
    NoData,
    Receipt(Receipt),
    Count(u32),
    /// For a terminal.
    Message(Message),
    /// Why what a terminal wants is not possible.
    Refused(String),
}

/// What RECEIVE gets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Receipt {
    /// Of the queue it was in; all empty for a terminal.
    pub queue: Names,
    pub arrived: Moment,
    pub source: String,
    pub text: Vec<u8>,
    /// The END KEY, as a number.
    pub end: u8,
}

/// Why a program was started, for a CD with INITIAL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Started {
    Queue(Names),
    Terminal(String),
}

/// What became of a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Done(Answer),
    /// There is no message yet, and the request says to wait for one.
    Waits,
}
