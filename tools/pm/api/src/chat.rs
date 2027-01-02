//! The chat of the board (DESIGN.md, 16.10): bodies and answers.

use crate::board::{Head, Named};
use serde::{Deserialize, Deserializer, Serialize};

pub fn some_or_none<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Some(Option::<T>::deserialize(d)?))
}

macro_rules! chat_types {
    ($($(#[$doc:meta])* $name:ident { $($(#[$of:meta])* $field:ident: $type:ty),* $(,)? })*) => {
        $($(#[$doc])*
        #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
        #[cfg_attr(test, derive(ts_rs::TS))]
        #[serde(deny_unknown_fields)]
        pub struct $name { $($(#[$of])* pub $field: $type),* })*
    };
}

chat_types! {
    /// Who wrote a message.
    Author { kind: String, id: String, name: String, role: Option<Named> }
    /// The newest message of a channel.
    ChatLast { key: String, at: i64, author: Author, text: String }
    /// One chat channel as the list and the header show it.
    ChatChannel {
        id: String, kind: String, title: String, subtitle: Option<String>, item: Option<String>,
        r#with: Vec<Named>, state: Option<String>, state_label: Option<String>, closed: bool,
        thread_only: bool, muted: bool, unread: i64, mentions_unread: i64, last: Option<ChatLast>
    }
    Replies { count: i64, last_at: Option<i64>, last_author: Option<Author>, unread: i64, following: bool }
    /// A question to the user in a message.
    AskView { options: Vec<String>, recommend: Option<String>, passed_on: bool, state: String, answer: Option<String>, chosen: Option<i64>, chosen_text: Option<String> }
    /// One message, chat row or entry mirror.
    ChatMessage {
        key: String, number: Option<i64>, entry: Option<i64>, channel: String, root: Option<String>, at: i64,
        author: Author, kind: String, text: String, source: String, file: Option<String>, to_label: Option<String>,
        edited: Option<i64>, withdrawn: Option<i64>, truncated: bool, hidden: i64, replies: Replies,
        ask: Option<AskView>, answers: Option<String>, option: Option<i64>, told: bool, version: i64
    }
    Cursor { chat: i64, entry: i64 }
    IssueChannel { channel: ChatChannel, tasks: Vec<ChatChannel> }
    ChannelsAnswer { head: Head, me: Named, unread_total: i64, more: bool, direct: Vec<ChatChannel>, sprint: Vec<ChatChannel>, delivery: Vec<ChatChannel>, issues: Vec<IssueChannel> }
    ChannelAnswer { head: Head, channel: ChatChannel }
    MessagesAnswer { head: Head, channel: ChatChannel, messages: Vec<ChatMessage>, cursor: Cursor, more: bool }
    ThreadAnswer { head: Head, channel: ChatChannel, root: ChatMessage, replies: Vec<ChatMessage>, cursor: Cursor }
    UnreadChannel { id: String, unread: i64, mentions_unread: i64 }
    UnreadAnswer { head: Head, total: i64, mentions: i64, channels: Vec<UnreadChannel> }
    InboxAnswer { head: Head, messages: Vec<ChatMessage>, count: i64, more: bool }
    DeliveryItem { key: String, channel: Option<String>, at: i64, author: Author, text: String, reason: String }
    DeliveryGroup { user: Named, agent: Option<String>, run_open: bool, task: Option<String>, ready: bool, why_not: Option<String>, ready_at: Option<i64>, oldest: i64, count: i64, messages: Vec<DeliveryItem> }
    OutboxAnswer { head: Head, groups: Vec<DeliveryGroup> }
    UnplacedAnswer { head: Head, messages: Vec<ChatMessage> }
    ChatAsk { options: Option<Vec<String>>, recommend: Option<String> }
    PostMessage { channel: Option<String>, to: Option<String>, thread: Option<String>, text: String, ask: Option<ChatAsk> }
    EditMessage { #[serde(default)] key: String, text: String, version: i64 }
    WithdrawMessage { #[serde(default)] key: String, version: i64 }
    DecideMessage { #[serde(default)] key: String, option: Option<i64>, words: Option<String> }
    GiveMention { #[serde(default)] key: String, to: String }
    ReadChat { channel: Option<String>, thread: Option<String>, keys: Option<Vec<String>>, following: Option<bool>, up_to_chat: Option<i64>, up_to_entry: Option<i64>, muted: Option<bool> }
    MoveMessage { #[serde(default)] key: String, channel: String }
    DeliveryAct { act: String, user: Option<String>, keys: Option<Vec<String>>, how: Option<How>, why: Option<String> }
}

/// How a delivery was handed to the member.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum How {
    #[default]
    Session,
    Wake,
    Manual,
}

impl How {
    pub fn name(self) -> &'static str {
        match self {
            How::Session => "session",
            How::Wake => "wake",
            How::Manual => "manual",
        }
    }
}

/// `ChatSettings` with absent against null (DESIGN.md, 16.10).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ChatSettings {
    pub channel: String,
    pub thread_only: Option<Option<bool>>,
    pub slow_seconds: Option<Option<i64>>,
}

impl<'de> Deserialize<'de> for ChatSettings {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            #[serde(default)]
            channel: String,
            #[serde(default, deserialize_with = "some_or_none")]
            thread_only: Option<Option<bool>>,
            #[serde(default, deserialize_with = "some_or_none")]
            slow_seconds: Option<Option<i64>>,
        }
        let raw = Raw::deserialize(d)?;
        Ok(ChatSettings { channel: raw.channel, thread_only: raw.thread_only, slow_seconds: raw.slow_seconds })
    }
}

/// Chat types written into `web/src/api/types.ts` by the test of `board.rs`.
#[cfg(test)]
pub(crate) fn write_types(all: &mut String, config: &ts_rs::Config) {
    use ts_rs::TS;
    macro_rules! write {
        ($($name:ident)*) => { $(all.push_str(&format!("\n{}export {}\n", $name::docs().unwrap_or_default(), $name::decl(&config)));)* };
    }
    write!(Author ChatLast ChatChannel Replies AskView ChatMessage Cursor IssueChannel ChannelsAnswer ChannelAnswer MessagesAnswer ThreadAnswer UnreadChannel UnreadAnswer InboxAnswer DeliveryItem DeliveryGroup OutboxAnswer UnplacedAnswer ChatAsk PostMessage EditMessage WithdrawMessage DecideMessage GiveMention ReadChat MoveMessage DeliveryAct How);
    // The screen's type of an edited field: absent, null (the default again) or a value (16.10).
    let settings = ChatSettings::decl(&config)
        .replace("thread_only: boolean | null | null,", "thread_only?: boolean | null,")
        .replace("slow_seconds: number | null | null,", "slow_seconds?: number | null,");
    all.push_str(&format!("\n{}export {}\n", ChatSettings::docs().unwrap_or_default(), settings));
}
