//! Writing the chat: order of checks, permissions, posting and reading (DESIGN.md, 16.2, 16.4 to 16.10).

use super::read::*;
use super::*;
use crate::mentions::{self, Strictness, Target};
use crate::permissions::Roles;
use crate::rows::{Fields, Tx};
use crate::work::text as field_text;
use crate::{Result, internal};
use pm_api::{Actor, Code, Refusal, Request};
use serde_json::{Value, json};

pub(crate) fn is_chat(request: &Request) -> bool {
    matches!(
        request,
        Request::ChatMessage { .. }
            | Request::ChatEdit { .. }
            | Request::ChatWithdraw { .. }
            | Request::ChatDecide { .. }
            | Request::ChatGive { .. }
            | Request::ChatRead { .. }
            | Request::ChatSettings { .. }
            | Request::ChatMove { .. }
            | Request::ChatDelivery { .. }
            | Request::ChatHook { .. }
    )
}

fn actor_row(_tx: &Tx<'_>, user: &Fields) -> Result<(String, String, String)> {
    Ok((
        field_text(user, "id").to_owned(),
        field_text(user, "kind").to_owned(),
        user["role"].as_str().unwrap_or_default().to_owned(),
    ))
}

pub(crate) fn is_pm(tx: &Tx<'_>, user: &Fields) -> Result<bool> {
    let (id, kind, role) = actor_row(tx, user)?;
    Ok(kind == "agent" && role == "pm" && id == pm_member_tx(tx)?)
}



fn member_id(tx: &Tx<'_>, word: &str) -> Result<Option<(String, Fields)>> {
    let rows = tx.query(
        "SELECT u.* FROM user u LEFT JOIN role r ON r.name = u.role WHERE u.kind = 'agent' AND (u.id = ?1 OR u.name = ?1 OR (r.single = 1 AND (r.short = ?1 OR r.name = ?1))) LIMIT 1",
        &[&word],
    )?;
    Ok(rows.into_iter().next().map(|u| (field_text(&u, "id").to_owned(), u)))
}

fn resolve_member_word(tx: &Tx<'_>, word: &str) -> Result<String> {
    if let Some((id, _)) = member_id(tx, word)? {
        return Ok(id);
    }
    if matches!(word, "pm" | "team-lead" | "main" | "coordinator") {
        return Ok(pm_member_tx(tx)?);
    }
    Ok(word.to_owned())
}

/// Resolve `to` of a post (16.4): a member, pm, user or short of a single role.
fn resolve_to(tx: &Tx<'_>, who: &Actor, to: &str) -> Result<String> {
    let word = to.trim();
    if word.is_empty() {
        return Err(Refusal::new(Code::NotFound, format!("There is no member {to}.")));
    }
    if matches!(word, "user" | "human" | "用户") {
        return Ok(HUMAN.to_owned());
    }
    if matches!(word, "pm" | "team-lead" | "main" | "coordinator") {
        return Ok(pm_member_tx(tx)?);
    }
    // An exact member id or name first.
    if let Some(u) = tx.query(
        "SELECT * FROM user WHERE kind = 'agent' AND (id = ?1 OR name = ?1) LIMIT 1",
        &[&word],
    )?.pop() {
        return Ok(field_text(&u, "id").to_owned());
    }
    // A single role by its short, id or label names its active member.
    if let Some(u) = tx.query(
        "SELECT u.* FROM user u JOIN role r ON r.name = u.role WHERE r.single = 1 AND u.kind = 'agent' AND u.active = 1 AND (r.short = ?1 OR r.name = ?1 OR r.label = ?1) LIMIT 1",
        &[&word],
    )?.pop() {
        return Ok(field_text(&u, "id").to_owned());
    }
    // A many-member role does not open a direct.
    if !tx.query("SELECT 1 AS x FROM role WHERE name = ?1 OR label = ?1 LIMIT 1", &[&word])?.is_empty() {
        return Err(Refusal::new(
            Code::BadRequest,
            format!("Give a member or a channel: @{word} in a message asks the PM to give it."),
        ));
    }
    let _ = who;
    Err(Refusal::new(Code::NotFound, format!("There is no member {to}.")))
}

fn direct_of(a: &str, b: &str) -> String {
    if a <= b { format!("direct:{a}:{b}") } else { format!("direct:{b}:{a}") }
}

/// Channel arguments take short forms, resolved relative to the caller (16.11).
pub(crate) fn normalize_channel(tx: &Tx<'_>, who: &Actor, raw: &str) -> Result<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(raw.to_owned());
    }
    if raw.contains(':') {
        return Ok(raw.to_owned());
    }
    let me = who.user.as_str();
    if raw == "sprint" {
        let day = crate::sprint::day_of(tx, tx.now)?;
        return Ok(format!("sprint:{day}"));
    }
    if raw.len() == 10 && raw.as_bytes()[4] == b'-' && raw.chars().all(|c| c.is_ascii_digit() || c == '-') {
        return Ok(format!("sprint:{raw}"));
    }
    if raw == "pm" {
        if me == HUMAN {
            return Ok(direct_of(HUMAN, &pm_member_tx(tx)?));
        }
        let pm = pm_member_tx(tx)?;
        if me == pm {
            return Ok(raw.to_owned());
        }
        return Ok(direct_of(me, &pm));
    }
    if let Some((id, _)) = member_id(tx, raw)? {
        if me == HUMAN {
            return Ok(direct_of(HUMAN, &id));
        }
        return Ok(direct_of(me, &id));
    }
    if let Some(item) = tx.row("item", json!({ "id": raw }))? {
        let kind = field_text(&item, "kind");
        match kind {
            "issue" => return Ok(format!("issue:{raw}")),
            "task" => return Ok(format!("task:{raw}")),
            "delivery" => return Ok(format!("delivery:{raw}")),
            "sprint" => return Ok(format!("sprint:{raw}")),
            _ => {}
        }
    }
    Ok(raw.to_owned())
}

pub(crate) struct RootInfo {
    pub key: String,
    pub channel: String,
    pub message: Option<Fields>,
    pub entry: Option<Fields>,
}

/// Resolve a root key `m<n>` or `e<n>` for a reply, read thread or messages/<key>.
pub(crate) fn resolve_root(tx: &Tx<'_>, key: &str, now: i64) -> Result<RootInfo> {
    let Some((k, n)) = parse_key(key) else {
        return Err(Refusal::new(Code::NotFound, format!("There is no message {key}.")));
    };
    if k == 'm' {
        let msg = tx.row("chat_message", json!({ "number": n }))?
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
        let Some(cid) = msg["channel"].as_str() else {
            return Err(bad_req(format!("{key} is not in a channel: pm chat move {key} <channel> first.")));
        };
        channel_of(tx, cid, now)?;
        // For a reply key, the root is its thread root.
        let root_key = root_key_of_msg(&msg);
        Ok(RootInfo { key: root_key, channel: cid.to_owned(), message: Some(msg), entry: None })
    } else {
        let e = tx.row("entry", json!({ "number": n }))?
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
        let item = field_text(&e, "item").to_owned();
        let item_row = tx.row("item", json!({ "id": item }))?;
        let cid = item_row.and_then(|it| item_channel_of_item_kind(&it));
        let Some(cid) = cid else {
            return Err(bad_req(format!("{key} is not in a channel.")));
        };
        let chan = channel_of(tx, &cid, now)?;
        let key = if let Some(r) = e["answers"].as_i64() { format!("e{r}") } else { key.to_owned() };
        Ok(RootInfo { key, channel: chan.id, message: None, entry: Some(e) })
    }
}

fn root_key_of_msg(msg: &Fields) -> String {
    if let Some(r) = msg["root"].as_i64() {
        format!("m{r}")
    } else if let Some(e) = msg["entry"].as_i64() {
        format!("e{e}")
    } else {
        format!("m{}", msg["number"].as_i64().unwrap_or(0))
    }
}

fn message_row(tx: &Tx<'_>, key: &str) -> Result<Option<Fields>> {
    let Some((k, n)) = parse_key(key) else { return Ok(None) };
    if k == 'm' { tx.row("chat_message", json!({ "number": n })) } else { Ok(None) }
}

fn the_message(tx: &Tx<'_>, key: &str) -> Result<Fields> {
    message_row(tx, key)?.ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))
}



fn chat_key_check(tx: &Tx<'_>, key: &str) -> Result<()> {
    let Some((k, n)) = parse_key(key) else {
        return Err(Refusal::new(Code::NotFound, format!("There is no message {key}.")));
    };
    if k == 'e' {
        if tx.row("entry", json!({ "number": n }))?.is_none() {
            return Err(Refusal::new(Code::NotFound, format!("There is no message {key}.")));
        }
        return Err(bad_req(format!("{key} is an entry: it is not a chat message.")));
    }
    if tx.row("chat_message", json!({ "number": n }))?.is_none() {
        return Err(Refusal::new(Code::NotFound, format!("There is no message {key}.")));
    }
    Ok(())
}

/// Step 2 of the order of checks (16.10): fills the channel and the root before the permission.
pub(crate) fn prepare(tx: &Tx<'_>, who: &Actor, request: &mut Request) -> Result<()> {
    match request {
        Request::ChatMessage { post } => {
            if post.channel.is_none() && post.to.is_none() && post.thread.is_none() {
                return Err(bad_req("Give a channel or to whom it goes: channel or to."));
            }
            if post.channel.is_some() && post.to.is_some() {
                return Err(bad_req("Give a channel or to whom it goes, not both."));
            }
            if post.thread.is_some() && post.to.is_some() {
                return Err(bad_req("Give a channel or a thread, not both."));
            }
            if let Some(to) = post.to.clone() {
                let target = resolve_to(tx, who, &to)?;
                if target == who.user {
                    return Err(bad_req("You cannot open a direct channel with yourself."));
                }
                if target == HUMAN && who.user != HUMAN && !{
                    let u = user_row(tx, &who.user)?.unwrap_or_default();
                    is_pm(tx, &u)?
                } {
                    return Err(not_allowed_words("Only the PM writes to the user directly: ask the PM to pass it on."));
                }
                post.channel = Some(direct_of(&who.user, &target));
            }
            if let Some(channel) = post.channel.clone() {
                let id = normalize_channel(tx, who, &channel)?;
                channel_of(tx, &id, tx.now)?;
                post.channel = Some(id);
            }
            if let Some(thread) = post.thread.clone() {
                let root = resolve_root(tx, &thread, tx.now)?;
                if let Some(channel) = post.channel.clone() {
                    if channel != root.channel {
                        return Err(bad_req(format!("{thread} is in #{}, not #{channel}.", root.channel)));
                    }
                } else {
                    post.channel = Some(root.channel);
                }
            }
        }
        Request::ChatEdit { edit } => {
            chat_key_check(tx, &edit.key)?;
            the_message(tx, &edit.key)?;
        }
        Request::ChatWithdraw { withdraw } => {
            chat_key_check(tx, &withdraw.key)?;
            the_message(tx, &withdraw.key)?;
        }
        Request::ChatDecide { decide } => {
            chat_key_check(tx, &decide.key)?;
            the_message(tx, &decide.key)?;
        }
        Request::ChatGive { give } => {
            chat_key_check(tx, &give.key)?;
            the_message(tx, &give.key)?;
        }
        Request::ChatRead { read } => {
            if let Some(keys) = &read.keys {
                if keys.is_empty() {
                    return Err(bad_req("No key is named."));
                }
                if read.channel.is_some() || read.thread.is_some() || read.following.is_some()
                    || read.up_to_chat.is_some() || read.up_to_entry.is_some() || read.muted.is_some()
                {
                    return Err(bad_req("Give keys, or a channel or a thread, not both."));
                }
                for key in keys {
                    key_channel(tx, key, tx.now)?;
                }
                return Ok(());
            }
            if read.channel.is_some() && read.thread.is_some() {
                return Err(bad_req("Give a channel or a thread, not both."));
            }
            if let Some(channel) = read.channel.clone() {
                let id = normalize_channel(tx, who, &channel)?;
                channel_of(tx, &id, tx.now)?;
                read.channel = Some(id);
                if read.following.is_some() {
                    return Err(bad_req("Following is of a thread."));
                }
            } else if let Some(thread) = read.thread.clone() {
                resolve_root(tx, &thread, tx.now)?;
                if read.up_to_chat.is_some() || read.up_to_entry.is_some() || read.muted.is_some() {
                    return Err(bad_req("A thread read knows only following."));
                }
            } else {
                if read.following.is_some() {
                    return Err(bad_req("Following is of a thread."));
                }
                if read.up_to_chat.is_some() {
                    return Err(bad_req("Up to chat needs a channel."));
                }
                if read.up_to_entry.is_some() {
                    return Err(bad_req("Up to entry needs a channel."));
                }
                if read.muted.is_some() {
                    return Err(bad_req("Muting needs a channel."));
                }
            }
        }
        Request::ChatSettings { settings } => {
            let id = normalize_channel(tx, who, &settings.channel)?;
            channel_of(tx, &id, tx.now)?;
            settings.channel = id;
        }
        Request::ChatMove { r#move } => {
            chat_key_check(tx, &r#move.key)?;
            let id = normalize_channel(tx, who, &r#move.channel)?;
            channel_of(tx, &id, tx.now)?;
            r#move.channel = id;
        }
        Request::ChatDelivery { .. } | Request::ChatHook { .. } => {}
        _ => {}
    }
    Ok(())
}

/// The channel of a key of `read {keys}` (prepared).
pub(crate) fn key_channel(tx: &Tx<'_>, key: &str, now: i64) -> Result<String> {
    let Some((k, n)) = parse_key(key) else {
        return Err(Refusal::new(Code::NotFound, format!("There is no message {key}.")));
    };
    if k == 'm' {
        let msg = tx.row("chat_message", json!({ "number": n }))?
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
        let Some(cid) = msg["channel"].as_str() else {
            return Err(bad_req(format!("{key} is not in a channel: pm chat move {key} <channel> first.")));
        };
        channel_of(tx, cid, now)?;
        Ok(cid.to_owned())
    } else {
        let e = tx.row("entry", json!({ "number": n }))?
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
        let item = field_text(&e, "item").to_owned();
        let item_row = tx.row("item", json!({ "id": item }))?;
        let cid = item_row.and_then(|it| item_channel_of_item_kind(&it));
        let Some(cid) = cid else {
            return Err(bad_req(format!("{key} is not in a channel.")));
        };
        Ok(channel_of(tx, &cid, now)?.id)
    }
}

/// Step 3: `--told-from` (16.7). Returns the key when the request carries one.
pub(crate) fn resolve_told(tx: &Tx<'_>, request: &mut Request) -> Result<Option<String>> {
    let key = match request {
        Request::SetFields { set, .. } => set.told_from.clone(),
        Request::SetFirst { told_from, .. } => told_from.clone(),
        Request::SetGoal { told_from, .. } => told_from.clone(),
        Request::CancelSprint { told_from, .. } => told_from.clone(),
        _ => None,
    };
    let Some(key) = key else { return Ok(None) };
    let key = key.trim().to_owned();
    let (k, n) = parse_key(&key).ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
    let (text, withdrawn) = if k == 'm' {
        let row = tx.row("chat_message", json!({ "number": n }))?
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
        let kind = field_text(&row, "kind").to_owned();
        if !matches!(kind.as_str(), "message" | "decision") || row["user"] != json!(HUMAN) {
            return Err(bad_req(format!("{key} is not a message of the user.")));
        }
        (field_text(&row, "text").to_owned(), row["withdrawn"].as_i64())
    } else {
        let row = tx.row("entry", json!({ "number": n }))?
            .ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
        if field_text(&row, "kind") != "comment" || row["user"] != json!(HUMAN) {
            return Err(bad_req(format!("{key} is not a message of the user.")));
        }
        (field_text(&row, "text").to_owned(), row["withdrawn"].as_i64())
    };
    if withdrawn.is_some() {
        return Err(Refusal::new(Code::BadTransition, format!("{key} was withdrawn: its words cannot be told.")));
    }
    let text_trim = text.trim().to_owned();
    let told_slot: &mut Option<String> = match request {
        Request::SetFields { set, .. } => &mut set.told,
        Request::SetFirst { told, .. } => told,
        Request::SetGoal { told, .. } => told,
        Request::CancelSprint { told, .. } => told,
        _ => unreachable!(),
    };
    let given = told_slot.as_deref().map(str::trim).unwrap_or_default().to_owned();
    if given.is_empty() {
        *told_slot = Some(text_trim);
    } else if !text_trim.contains(&given) {
        let first: String = text_trim.chars().take(120).collect();
        return Err(bad_req(format!("--told \"{given}\" is not the words of {key}: the message says \"{first}\".")));
    } else {
        *told_slot = Some(given);
    }
    Ok(Some(key))
}

/// Step 4: the permission of every chat request after `needed` (16.8).
pub(crate) fn may(tx: &Tx<'_>, user: &Fields, request: &Request) -> Result<()> {
    let (id, kind, role) = actor_row(tx, user)?;
    let pm = pm_member_tx(tx)?;
    let is_pm = kind == "agent" && role == "pm" && id == pm;
    let is_member = kind == "agent" && user["active"] == json!(1);
    let is_human_u = kind == "human" && id == HUMAN;
    let is_system = kind == "system";
    match request {
        Request::ChatMessage { post } => {
            if is_system || !(is_human_u || is_member) {
                return Err(not_allowed(user, "chat_message"));
            }
            let cid = post.channel.as_deref().unwrap_or_default();
            let chan = channel_of(tx, cid, tx.now)?;
            if chan.kind == "direct" {
                if chan.a != id && chan.b != id {
                    return Err(not_allowed_words(format!(
                        "#{} is between {} and {}.",
                        chan.id, chan.a, chan.b
                    )));
                }
                let other = if chan.a == id { &chan.b } else { &chan.a };
                if other == HUMAN && !is_human_u && !is_pm {
                    return Err(not_allowed_words("Only the PM writes to the user directly: ask the PM to pass it on."));
                }
            }
            Ok(())
        }
        Request::ChatEdit { .. } | Request::ChatWithdraw { .. } => {
            if is_system || !(is_human_u || is_member) {
                return Err(not_allowed(user, request.verb()));
            }
            Ok(())
        }
        Request::ChatDecide { .. } => {
            if !is_human_u {
                return Err(not_allowed_words("Only the user answers a question to him."));
            }
            Ok(())
        }
        Request::ChatGive { .. } => {
            if !is_pm { return Err(not_allowed(user, request.verb())); }
            Ok(())
        }
        Request::ChatSettings { .. } => {
            if !(is_human_u || is_pm) { return Err(not_allowed(user, request.verb())); }
            Ok(())
        }
        Request::ChatMove { .. } => {
            if !is_pm { return Err(not_allowed(user, request.verb())); }
            Ok(())
        }
        Request::ChatRead { read } => {
            if is_system || !(is_human_u || is_member) {
                return Err(not_allowed(user, request.verb()));
            }
            if let Some(channel) = &read.channel {
                may_read(tx, user, channel)?;
            } else if let Some(thread) = &read.thread {
                let root = resolve_root(tx, thread, tx.now)?;
                may_read(tx, user, &root.channel)?;
            } else if let Some(keys) = &read.keys {
                for key in keys {
                    let cid = key_channel(tx, key, tx.now)?;
                    may_read(tx, user, &cid)?;
                }
            }
            Ok(())
        }
        Request::ChatDelivery { .. } => {
            let is_conductor = is_system && id == "conductor";
            if !(is_pm || is_conductor) {
                return Err(not_allowed(user, request.verb()));
            }
            Ok(())
        }
        Request::ChatHook { .. } => {
            if !(is_system && id == "server") {
                return Err(not_allowed(user, "chat_hook"));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The one read check (16.8).
pub(crate) fn may_read(tx: &Tx<'_>, user: &Fields, channel: &str) -> Result<()> {
    let (id, kind, _role) = actor_row(tx, user)?;
    if kind == "human" {
        return Ok(());
    }
    if kind != "agent" {
        return Err(not_allowed(user, "chat_read"));
    }
    let chan = channel_of(tx, channel, tx.now)?;
    if chan.kind == "direct" && chan.a != id && chan.b != id {
        return Err(not_allowed_words(format!(
            "#{} is between {} and {}.",
            chan.id, chan.a, chan.b
        )));
    }
    Ok(())
}



/// The actor's own user row from its id.
pub(crate) fn user_of(tx: &Tx<'_>, id: &str) -> Result<Fields> {
    user_row(tx, id)?.ok_or_else(|| Refusal::new(Code::NoUser, format!("No user {id}.")))
}

fn char_len(s: &str) -> usize {
    s.chars().count()
}

/// Validate an ask of a message (16.7); returns the stored JSON.
fn ask_stored(ask: &ChatAsk) -> Result<String> {
    let options: Vec<String> = ask.options.clone().unwrap_or_default();
    if options.len() > 8 {
        return Err(bad_req("At most 8 options."));
    }
    let mut clean = Vec::new();
    for o in &options {
        let t = o.trim();
        if t.is_empty() {
            return Err(bad_req("An option is a text."));
        }
        clean.push(t.to_owned());
    }
    let recommend = ask.recommend.as_deref().map(str::trim).filter(|r| !r.is_empty()).map(str::to_owned);
    let mut v = json!({ "options": clean });
    if let Some(r) = recommend {
        v["recommend"] = json!(r);
    }
    Ok(v.to_string())
}

fn writer_is_pm_or_human(tx: &Tx<'_>, user_id: &str) -> Result<bool> {
    if user_id == HUMAN {
        return Ok(true);
    }
    let u = user_row(tx, user_id)?.unwrap_or_default();
    Ok(is_pm(tx, &u)?)
}

fn add_mention_rows(tx: &mut Tx<'_>, message: i64, scanned: &mentions::Scanned, writer: &str, now: i64) -> Result<()> {
    let _ = now;
    let pm_or_human = writer_is_pm_or_human(tx, writer)?;
    let mut seen: Vec<String> = Vec::new();
    for m in &scanned.mentions {
        match &m.target {
            Target::User(id) => {
                let key = format!("user:{id}");
                if seen.contains(&key) { continue; }
                seen.push(key);
                let given = if id == HUMAN {
                    if pm_or_human { Some("human".to_owned()) } else { None }
                } else {
                    Some(id.clone())
                };
                let by = given.as_ref().map(|_| writer.to_owned());
                let number = tx.next_number("chat_mention")?;
                tx.insert(
                    "chat_mention",
                    json!({ "number": number, "message": message, "word": m.word, "user": id, "role": null, "given_to": given, "by": by, "read_at": null }),
                )?;
            }
            Target::Role(role) => {
                let key = format!("role:{role}");
                if seen.contains(&key) { continue; }
                seen.push(key);
                let number = tx.next_number("chat_mention")?;
                tx.insert(
                    "chat_mention",
                    json!({ "number": number, "message": message, "word": m.word, "user": null, "role": role, "given_to": null, "by": null, "read_at": null }),
                )?;
            }
            Target::Item(_) => {}
        }
    }
    Ok(())
}

fn add_delivery(tx: &mut Tx<'_>, message: i64, to_user: &str, reason: &str, now: i64) -> Result<bool> {
    if to_user == HUMAN {
        return Ok(false);
    }
    let Some(u) = user_row(tx, to_user)? else { return Ok(false) };
    if u["kind"] != json!("agent") {
        return Ok(false);
    }
    let existing = tx.query(
        "SELECT number FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND reason = ?3",
        &[&message, &to_user, &reason],
    )?;
    if !existing.is_empty() {
        return Ok(false);
    }
    let number = tx.next_number("chat_delivery")?;
    tx.insert(
        "chat_delivery",
        json!({ "number": number, "message": message, "to_user": to_user, "reason": reason, "state": "pending", "tries": 0, "created": now }),
    )?;
    Ok(true)
}

fn root_author_of(tx: &Tx<'_>, msg: &Fields) -> Result<Option<String>> {
    if let Some(root) = msg["root"].as_i64() {
        if let Some(r) = tx.row("chat_message", json!({ "number": root }))? {
            return effective_author(tx, &r);
        }
    }
    if let Some(entry) = msg["entry"].as_i64() {
        if let Some(e) = tx.row("entry", json!({ "number": entry }))? {
            return Ok(e["user"].as_str().map(str::to_owned));
        }
    }
    Ok(None)
}

pub(crate) fn recipient_of_label(tx: &Tx<'_>, label: Option<&str>) -> Result<Option<String>> {
    let Some(word) = label else { return Ok(None) };
    let word = word.trim();
    if word.is_empty() { return Ok(None); }
    if matches!(word, "user" | "human") { return Ok(Some(HUMAN.to_owned())); }
    if let Some(u) = user_row(tx, word)? {
        if matches!(field_text(&u, "kind"), "agent" | "human") {
            return Ok(Some(field_text(&u, "id").to_owned()));
        }
    }
    if let Some((id, _)) = member_id(tx, word)? {
        return Ok(Some(id));
    }
    if matches!(word, "pm" | "team-lead" | "main" | "coordinator") {
        return Ok(Some(pm_member_tx(tx)?));
    }
    Ok(None)
}

pub(crate) fn root_answers_pm(tx: &Tx<'_>, msg: &Fields) -> Result<bool> {
    let pm = pm_member_tx(tx)?;
    Ok(root_author_of(tx, msg)?.as_deref() == Some(pm.as_str()))
}

/// All deliveries of a new message (16.5).
pub(crate) fn deliveries_for(tx: &mut Tx<'_>, msg: &Fields, chan: &Chan, mirror_recipient: Option<&str>) -> Result<()> {
    let number = msg["number"].as_i64().unwrap_or(0);
    let kind = field_text(msg, "kind");
    let author = effective_author(tx, msg)?;
    let placed = msg["channel"].is_string();
    let mentions = tx.query("SELECT * FROM chat_mention WHERE message = ?1 ORDER BY number", &[&number])?;
    if kind == "notice" {
        return Ok(());
    }
    let is_mirror = kind == "sendmessage";
    if !(is_mirror && !placed) {
        for m in &mentions {
            let Some(to) = m["given_to"].as_str() else { continue };
            if to == HUMAN || author.as_deref() == Some(to) {
                continue;
            }
            if is_mirror {
                if Some(to) == mirror_recipient {
                    continue;
                }
                add_delivery(tx, number, to, "mention", tx.now)?;
            } else if chan.kind == "direct" {
                if (chan.a == to || chan.b == to) && author.is_some() {
                    continue;
                }
                add_delivery(tx, number, to, "mention", tx.now)?;
            } else {
                add_delivery(tx, number, to, "mention", tx.now)?;
            }
        }
    }
    if is_mirror {
        return Ok(());
    }
    let author_id = author.clone().unwrap_or_default();
    if kind == "decision" {
        if let Some(ask) = msg["answers"].as_i64() {
            if let Some(q) = tx.row("chat_message", json!({ "number": ask }))? {
                if let Some(asker) = effective_author(tx, &q)? {
                    if asker != author_id && asker != HUMAN {
                        add_delivery(tx, number, &asker, "answer", tx.now)?;
                    }
                }
            }
        }
        return Ok(());
    }
    if kind != "message" {
        return Ok(());
    }
    let pm = pm_member_tx(tx)?;
    let author_row = user_row(tx, &author_id)?.unwrap_or_default();
    let author_is_human = author_id == HUMAN;
    let author_is_pm = author_id == pm && author_row["kind"] == json!("agent");
    if chan.kind == "direct" {
        let other = if chan.a == author_id { chan.b.clone() } else if chan.b == author_id { chan.a.clone() } else { String::new() };
        if !other.is_empty() && other != author_id && other != HUMAN {
            add_delivery(tx, number, &other, "direct", tx.now)?;
        }
        return Ok(());
    }
    let root_author = root_author_of(tx, msg)?;
    let reply = !msg["root"].is_null() || !msg["entry"].is_null();
    if author_is_human {
        let named_members: Vec<String> = mentions
            .iter()
            .filter_map(|m| m["user"].as_str().filter(|u| *u != HUMAN).map(str::to_owned))
            .collect();
        let roles_named = mentions.iter().any(|m| !m["role"].is_null());
        if named_members.is_empty() && !roles_named {
            // The user's word reaches the PM as `user`; a role mention is told in `pm wake` (16.5, 16.4).
            add_delivery(tx, number, &pm, "user", tx.now)?;
        }
        if reply {
            if let Some(ra) = root_author {
                if ra != author_id && ra != HUMAN && ra != pm && ra != "server" {
                    // the PM's own root is the user delivery above, not a reply row
                    add_delivery(tx, number, &ra, "reply", tx.now)?;
                }
            }
        }
        return Ok(());
    }
    // A member or the PM.
    let asks = !msg["asks"].is_null();
    if asks && !author_is_pm && msg["passed_on"].is_null() {
        add_delivery(tx, number, &pm, "ask", tx.now)?;
    }
    if reply {
        if let Some(ra) = root_author {
            if ra != author_id && ra != HUMAN && ra != "server" && ra != pm {
                add_delivery(tx, number, &ra, "reply", tx.now)?;
            } else if ra == pm && ra != author_id {
                add_delivery(tx, number, &ra, "reply", tx.now)?;
            }
        }
    }
    Ok(())
}

fn mention_rows_of(tx: &Tx<'_>, message: i64) -> Result<Vec<Fields>> {
    tx.query("SELECT * FROM chat_mention WHERE message = ?1 ORDER BY number", &[&message])
}

/// Post a message (16.10 chat_message apply a-h).
pub(crate) fn post(tx: &mut Tx<'_>, who: &Actor, post: &PostMessage) -> Result<crate::requests::Done> {
    let raw = post.text.trim();
    if raw.is_empty() {
        return Err(bad_req("The message is empty."));
    }
    let raw_len = char_len(raw);
    if raw_len > limits::MAX_TEXT {
        return Err(Refusal::new(Code::TooLong, format!("A chat message is at most 4000 characters; this one has {raw_len}.")));
    }
    let cid = post.channel.clone().ok_or_else(|| bad_req("Give a channel or to whom it goes: channel or to."))?;
    let chan = channel_of(tx, &cid, tx.now)?;
    let root = match post.thread.as_deref() {
        Some(key) => Some(resolve_root(tx, key, tx.now)?),
        None => None,
    };
    // (c) state of the channel
    if root.is_none() && effective_thread_only(tx, &chan)? {
        return Err(Refusal::new(Code::ThreadOnly, format!("#{} takes replies in threads only: give the thread of a message you answer.", chan.id)));
    }
    if chan.kind == "direct" {
        for p in [&chan.a, &chan.b] {
            if p != &who.user {
                if let Some(u) = user_row(tx, p)? {
                    if u["kind"] == json!("agent") && u["active"] != json!(1) {
                        return Err(Refusal::new(Code::UserRetired, format!("{p} has left: the direct channel stays readable.")));
                    }
                }
            }
        }
    }
    if let Some(r) = &root {
        // The root of the thread: a reply key joins the thread of its root, so the check is on the resolved root.
        let withdrawn = if let Some((k, n)) = parse_key(&r.key) {
            if k == 'm' {
                tx.row("chat_message", json!({ "number": n }))?.is_some_and(|m| !m["withdrawn"].is_null())
            } else {
                tx.row("entry", json!({ "number": n }))?.is_some_and(|e| !e["withdrawn"].is_null())
            }
        } else {
            false
        };
        if withdrawn {
            return Err(Refusal::new(Code::BadTransition, format!("{} was withdrawn: start a new message.", r.key)));
        }
    }
    // (d) rate and slow seconds (members only)
    let writer = user_of(tx, &who.user)?;
    if writer["kind"] == json!("agent") {
        if let Some((n, words)) = wait_refusal(tx, &who.user, &chan)? {
            let mut r = Refusal::new(Code::TooFast, words);
            r.retry_after = Some(n);
            return Err(r);
        }
    }
    // (e) mentions strict
    let roles = Roles::of(tx.connection())?;
    let scanned = mentions::scan(tx, &roles, raw, Strictness::Strict)?;
    let text = scanned.text.clone();
    // (f) normalized length
    let stored_len = char_len(&text);
    if stored_len > limits::MAX_TEXT {
        return Err(Refusal::new(Code::TooLong, format!("A chat message is at most 4000 characters; this one has {stored_len}.")));
    }
    // (g) ask
    let asks = match &post.ask {
        Some(a) => Some(ask_stored(a)?),
        None => None,
    };
    let pm_or_human = writer_is_pm_or_human(tx, &who.user)?;
    let passed_on = if asks.is_some() && pm_or_human { Some(tx.now) } else { None };
    // (h) insert
    ensure(tx, &chan)?;
    let number = tx.next_number("chat_message")?;
    let (root_num, entry_num) = match &root {
        Some(r) => {
            if let Some(m) = &r.message {
                if let Some(root_n) = m["root"].as_i64() {
                    (Some(root_n), None)
                } else if let Some(entry_n) = m["entry"].as_i64() {
                    (None, Some(entry_n))
                } else {
                    (Some(m["number"].as_i64().unwrap_or(0)), None)
                }
            } else if let Some(e) = &r.entry {
                (None, Some(e["answers"].as_i64().unwrap_or(e["number"].as_i64().unwrap_or(0))))
            } else {
                (None, None)
            }
        }
        None => (None, None),
    };
    tx.insert(
        "chat_message",
        json!({
            "number": number, "channel": chan.id, "root": root_num, "entry": entry_num, "at": tx.now,
            "user": who.user, "run": who.run, "agent": null, "kind": "message", "text": text,
            "source": "chat", "asks": asks, "passed_on": passed_on, "told": 0, "hidden": 0, "truncated": 0,
        }),
    )?;
    add_mention_rows(tx, number, &scanned, &who.user, tx.now)?;
    let msg = tx.row("chat_message", json!({ "number": number }))?.unwrap_or_default();
    deliveries_for(tx, &msg, &chan, None)?;
    // sender's own cursor
    if root.is_none() {
        let existing = tx.query("SELECT * FROM chat_read WHERE channel = ?1 AND user = ?2", &[&chan.id, &who.user])?.pop();
        if let Some(row) = existing {
            tx.update("chat_read", json!({ "channel": chan.id, "user": who.user }), json!({ "last_chat": number }))?;
            let _ = row;
        } else {
            tx.insert("chat_read", json!({ "channel": chan.id, "user": who.user, "last_chat": number, "last_entry": null, "muted": 0 }))?;
        }
    } else if let Some(r) = &root {
        ensure_thread_row(tx, &r.key, &who.user)?;
        tx.update("chat_thread_read", json!({ "root": r.key, "user": who.user }), json!({ "following": 1, "last_chat": number }))?;
    }
    let mut done = crate::requests::Done {
        id: format!("m{number}"),
        number: Some(number),
        ..Default::default()
    };
    done.more.insert("key".into(), json!(format!("m{number}")));
    done.more.insert("channel".into(), json!(chan.id));
    if let Some(r) = &root {
        done.more.insert("thread".into(), json!(r.key));
    }
    done.more.insert("at".into(), json!(tx.now));
    Ok(done)
}

fn ensure_thread_row(tx: &mut Tx<'_>, root: &str, user: &str) -> Result<()> {
    if tx.query("SELECT 1 AS x FROM chat_thread_read WHERE root = ?1 AND user = ?2", &[&root, &user])?.is_empty() {
        tx.insert("chat_thread_read", json!({ "root": root, "user": user, "last_chat": 0, "last_entry": 0, "following": 0 }))?;
    }
    Ok(())
}

/// Rates and slow seconds (16.6): `Some((N, words))` when the member must wait.
fn wait_refusal(tx: &Tx<'_>, user: &str, chan: &Chan) -> Result<Option<(i64, String)>> {
    let now = tx.now;
    let window_start = now - 60;
    let rows = tx.query("SELECT number, channel, at, kind, user, agent, run FROM chat_message WHERE at > ?1 AND at <= ?2", &[&window_start, &now])?;
    let mut mine_all: Vec<(i64, String)> = Vec::new();
    for row in &rows {
        let kind = field_text(row, "kind");
        if !matches!(kind, "message" | "sendmessage") {
            continue;
        }
        if effective_author(tx, row)?.as_deref() == Some(user) {
            mine_all.push((row["at"].as_i64().unwrap_or(0), field_text(row, "channel").to_owned()));
        }
    }
    let mine_chan: Vec<i64> = mine_all.iter().filter(|(_, c)| *c == chan.id).map(|(at, _)| *at).collect();
    let limit = limits::per_minute(&chan.kind);
    let slow = effective_slow(tx, chan)?;
    let mut violated: Vec<(i64, String)> = Vec::new();
    let mut all_sorted: Vec<i64> = mine_all.iter().map(|(at, _)| *at).collect();
    all_sorted.sort();
    let mut chan_sorted = mine_chan.clone();
    chan_sorted.sort();
    if (mine_chan.len() as i64) >= limit {
        let idx = (mine_chan.len() as i64 - limit) as usize; // (count - L + 1)-th oldest
        let at = *chan_sorted.get(idx).unwrap_or(&now);
        let n = (at + 60 - now).max(1);
        violated.push((n, format!("Too fast in #{}: wait {n} seconds (more than {limit} messages a minute).", chan.id)));
    }
    if all_sorted.len() >= 60 {
        let idx = (all_sorted.len() as i64 - 60) as usize;
        let at = *all_sorted.get(idx).unwrap_or(&now);
        let n = (at + 60 - now).max(1);
        violated.push((n, format!("Too fast: wait {n} seconds (more than 60 messages a minute).")));
    }
    if slow > 0 && !chan_sorted.is_empty() {
        let last = *chan_sorted.last().unwrap_or(&now);
        let n = (last + slow - now).max(1);
        if last + slow > now {
            violated.push((n, format!("Too fast in #{}: wait {n} seconds.", chan.id)));
        }
    }
    if violated.is_empty() {
        return Ok(None);
    }
    // The largest N; when a count and slow both are violated, the count's words.
    violated.sort_by_key(|(n, _)| *n);
    let max_n = violated.last().unwrap().0;
    let count_words = violated.iter().find(|(_, w)| w.contains("messages a minute"));
    let words = count_words.map_or_else(|| violated.last().unwrap().1.clone(), |(_, w)| w.replace(&format!("{} seconds", parse_wait(w)), &format!("{max_n} seconds")));
    Ok(Some((max_n, words)))
}

fn parse_wait(words: &str) -> i64 {
    let after = words.split("wait ").nth(1).unwrap_or_default();
    after.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

pub(crate) fn edit(tx: &mut Tx<'_>, who: &Actor, edit: &EditMessage) -> Result<crate::requests::Done> {
    let key = edit.key.clone();
    let msg = the_message(tx, &key)?;
    if field_text(&msg, "kind") != "message" || field_text(&msg, "source") != "chat" {
        return Err(bad_req(format!("{key} is not a chat message.")));
    }
    let number = msg["number"].as_i64().unwrap_or(0);
    let author = msg["user"].as_str().unwrap_or_default();
    if author != who.user {
        return Err(Refusal::new(Code::NotAllowed, format!("{key} is of {author}: write your own.")));
    }
    if !msg["withdrawn"].is_null() {
        return Err(Refusal::new(Code::BadTransition, format!("{key} was withdrawn.")));
    }
    if let Some(d) = tx.query("SELECT number FROM chat_message WHERE kind = 'decision' AND answers = ?1 AND withdrawn IS NULL ORDER BY number LIMIT 1", &[&number])?.pop() {
        return Err(Refusal::new(Code::BadTransition, format!("{key} is answered: m{}.", d["number"].as_i64().unwrap_or(0))));
    }
    let version = msg["version"].as_i64().unwrap_or(1);
    if edit.version != version {
        let mut r = Refusal::new(Code::VersionConflict, format!("Chat message {key} was changed (version {version}, yours {}).", edit.version));
        r.current = Some(json!({ "text": field_text(&msg, "text"), "version": version }));
        return Err(r);
    }
    let raw = edit.text.trim();
    if raw.is_empty() {
        return Err(bad_req("The message is empty."));
    }
    let raw_len = char_len(raw);
    if raw_len > limits::MAX_TEXT {
        return Err(Refusal::new(Code::TooLong, format!("A chat message is at most 4000 characters; this one has {raw_len}.")));
    }
    let roles = Roles::of(tx.connection())?;
    let scanned = mentions::scan(tx, &roles, raw, Strictness::Strict)?;
    let text = scanned.text.clone();
    let stored_len = char_len(&text);
    if stored_len > limits::MAX_TEXT {
        return Err(Refusal::new(Code::TooLong, format!("A chat message is at most 4000 characters; this one has {stored_len}.")));
    }
    let old_text = field_text(&msg, "text").to_owned();
    let en = tx.next_number("chat_edit")?;
    tx.insert("chat_edit", json!({ "number": en, "message": number, "at": tx.now, "text": old_text }))?;
    let new_version = version + 1;
    let chan_id = field_text(&msg, "channel").to_owned();
    let chan = channel_of(tx, &chan_id, tx.now)?;
    tx.update("chat_message", json!({ "number": number }), json!({ "text": text, "edited": tx.now, "version": new_version }))?;
    // Mentions anew: kept rows read_at null, removed rows deleted and their deliveries dropped, added rows and deliveries.
    let old_rows = mention_rows_of(tx, number)?;
    let mut wanted: Vec<(Option<String>, Option<String>, String)> = Vec::new();
    for m in &scanned.mentions {
        match &m.target {
            Target::User(id) => wanted.push((Some(id.clone()), None, m.word.clone())),
            Target::Role(role) => wanted.push((None, Some(role.clone()), m.word.clone())),
            Target::Item(_) => {}
        }
    }
    let mut kept: Vec<(String, String, String)> = Vec::new();
    for row in &old_rows {
        let user = row["user"].as_str().map(str::to_owned);
        let role = row["role"].as_str().map(str::to_owned);
        let same = wanted.iter().position(|(u, r, _)| *u == user && *r == role);
        match same {
            Some(at) => {
                let (_, _, word) = wanted.remove(at);
                let mut new = json!({ "word": word, "read_at": null });
                if user.as_deref() == Some(HUMAN) {
                    let by_pm_human = writer_is_pm_or_human(tx, &who.user)?;
                    if by_pm_human {
                        new["given_to"] = json!("human");
                        new["by"] = json!(who.user);
                    }
                }
                tx.update("chat_mention", json!({ "number": row["number"] }), new)?;
                kept.push((row["number"].to_string(), user.unwrap_or_default(), role.unwrap_or_default()));
            }
            None => {
                tx.delete("chat_mention", json!({ "number": row["number"] }))?;
                if let Some(to) = row["given_to"].as_str() {
                    if to != HUMAN && to != who.user {
                        drop_mention_delivery(tx, number, to)?;
                    }
                }
            }
        }
    }
    let _ = kept;
    // Add the remaining wanted rows.
    let mut remaining = mentions::Scanned { text: text.clone(), mentions: Vec::new() };
    for (u, r, word) in wanted {
        remaining.mentions.push(mentions::Mention {
            word,
            target: match (u, r) {
                (Some(id), _) => Target::User(id),
                (_, Some(role)) => Target::Role(role),
                _ => continue,
            },
            first: 0,
            last: 0,
        });
    }
    add_mention_rows(tx, number, &remaining, &who.user, tx.now)?;
    // Deliveries for the added mentions (mention reason only).
    let fresh = mention_rows_of(tx, number)?;
    let fresh_words: Vec<(Option<String>, Option<String>)> = fresh.iter().map(|m| (m["user"].as_str().map(str::to_owned), m["role"].as_str().map(str::to_owned))).collect();
    for m in &fresh {
        let user = m["user"].as_str().map(str::to_owned);
        let role = m["role"].as_str().map(str::to_owned);
        // Newly added row when no prior kept row held it.
        let was_kept = old_rows.iter().any(|o| o["user"].as_str().map(str::to_owned) == user && o["role"].as_str().map(str::to_owned) == role);
        if was_kept { continue; }
        let _ = (&fresh_words, role);
        if let Some(to) = m["given_to"].as_str() {
            if to != HUMAN && to != who.user {
                // In a direct, a mention of one of its two participants is only a row; a third member gets a delivery as in a post.
                let participant = chan.kind == "direct" && (chan.a == to || chan.b == to);
                if !participant {
                    add_delivery(tx, number, to, "mention", tx.now)?;
                }
            }
        }
    }
    let mut done = crate::requests::Done {
        id: key.clone(),
        version: Some(new_version),
        number: Some(number),
        ..Default::default()
    };
    done.more.insert("key".into(), json!(key));
    Ok(done)
}

fn drop_mention_delivery(tx: &mut Tx<'_>, message: i64, to: &str) -> Result<()> {
    let rows = tx.query("SELECT * FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND reason = 'mention'", &[&message, &to])?;
    for row in rows {
        let state = field_text(&row, "state");
        if matches!(state, "sent" | "seen") {
            continue;
        }
        tx.update("chat_delivery", json!({ "number": row["number"] }), json!({ "state": "dropped", "why": "mention removed" }))?;
    }
    Ok(())
}

pub(crate) fn withdraw(tx: &mut Tx<'_>, who: &Actor, withdraw: &WithdrawMessage) -> Result<crate::requests::Done> {
    let key = withdraw.key.clone();
    let msg = the_message(tx, &key)?;
    if field_text(&msg, "kind") != "message" || field_text(&msg, "source") != "chat" {
        return Err(bad_req(format!("{key} is not a chat message.")));
    }
    let number = msg["number"].as_i64().unwrap_or(0);
    let author = msg["user"].as_str().unwrap_or_default();
    if author != who.user {
        return Err(Refusal::new(Code::NotAllowed, format!("{key} is of {author}: write your own.")));
    }
    if !msg["withdrawn"].is_null() {
        return Err(Refusal::new(Code::BadTransition, format!("{key} was withdrawn.")));
    }
    if let Some(d) = tx.query("SELECT number FROM chat_message WHERE kind = 'decision' AND answers = ?1 AND withdrawn IS NULL ORDER BY number LIMIT 1", &[&number])?.pop() {
        return Err(Refusal::new(Code::BadTransition, format!("{key} is answered: m{}.", d["number"].as_i64().unwrap_or(0))));
    }
    let version = msg["version"].as_i64().unwrap_or(1);
    if withdraw.version != version {
        let mut r = Refusal::new(Code::VersionConflict, format!("Chat message {key} was changed (version {version}, yours {}).", withdraw.version));
        r.current = Some(json!({ "text": field_text(&msg, "text"), "version": version }));
        return Err(r);
    }
    let new_version = version + 1;
    tx.update("chat_message", json!({ "number": number }), json!({ "withdrawn": tx.now, "version": new_version }))?;
    for row in mention_rows_of(tx, number)? {
        tx.delete("chat_mention", json!({ "number": row["number"] }))?;
        if let Some(to) = row["given_to"].as_str() {
            if to != HUMAN && to != who.user {
                drop_mention_delivery(tx, number, to)?;
            }
        }
    }
    // The PM's ask delivery of an unanswered ask is seen.
    if !msg["asks"].is_null() {
        let pm = pm_member_tx(tx)?;
        for d in tx.query("SELECT * FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND reason = 'ask'", &[&number, &pm])? {
            if matches!(field_text(&d, "state"), "pending" | "claimed" | "sent") {
                tx.update("chat_delivery", json!({ "number": d["number"] }), json!({ "state": "seen", "seen_at": tx.now }))?;
            }
        }
    }
    let mut done = crate::requests::Done {
        id: key.clone(),
        version: Some(new_version),
        number: Some(number),
        ..Default::default()
    };
    done.more.insert("key".into(), json!(key));
    Ok(done)
}

pub(crate) fn decide(tx: &mut Tx<'_>, who: &Actor, decide: &DecideMessage) -> Result<crate::requests::Done> {
    let key = decide.key.clone();
    let msg = the_message(tx, &key)?;
    let number = msg["number"].as_i64().unwrap_or(0);
    let Some(asks_json) = msg["asks"].as_str() else {
        return Err(bad_req(format!("{key} is not a question.")));
    };
    if !msg["withdrawn"].is_null() {
        return Err(Refusal::new(Code::BadTransition, format!("{key} was withdrawn.")));
    }
    if let Some(d) = tx.query("SELECT number FROM chat_message WHERE kind = 'decision' AND answers = ?1 AND withdrawn IS NULL ORDER BY number LIMIT 1", &[&number])?.pop() {
        return Err(Refusal::new(Code::BadTransition, format!("{key} is answered: m{}.", d["number"].as_i64().unwrap_or(0))));
    }
    if msg["passed_on"].is_null() {
        return Err(Refusal::new(Code::NotAllowed, format!("{key} waits for the PM: only the PM passes it to the user.")));
    }
    let parsed: Value = serde_json::from_str(asks_json).unwrap_or_else(|_| json!({}));
    let options: Vec<String> = parsed["options"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let words = decide.words.as_deref().map(str::trim).unwrap_or_default();
    let choice = match decide.option {
        Some(i) => {
            if options.is_empty() {
                return Err(bad_req(format!("{key} has no options: write an answer.")));
            }
            if i < 0 || (i as usize) >= options.len() {
                return Err(bad_req(format!("{key} has {} options: give 0 to {}, or words.", options.len(), options.len() - 1)));
            }
            Some(i)
        }
        None => {
            if words.is_empty() {
                return Err(bad_req("Choose an option or write an answer."));
            }
            None
        }
    };
    let text = if words.is_empty() {
        options.get(choice.unwrap_or(0) as usize).cloned().unwrap_or_default()
    } else {
        words.to_owned()
    };
    let chan_id = field_text(&msg, "channel").to_owned();
    let chan = channel_of(tx, &chan_id, tx.now)?;
    let (root_num, entry_num) = if let Some(r) = msg["root"].as_i64() {
        (Some(r), msg["entry"].as_i64())
    } else if let Some(e) = msg["entry"].as_i64() {
        (None, Some(e))
    } else {
        (Some(number), None)
    };
    ensure(tx, &chan)?;
    let dec_number = tx.next_number("chat_message")?;
    tx.insert(
        "chat_message",
        json!({
            "number": dec_number, "channel": chan.id, "root": root_num, "entry": entry_num, "at": tx.now,
            "user": HUMAN, "run": null, "agent": null, "kind": "decision", "text": text,
            "source": "chat", "answers": number, "option": choice, "told": 1, "hidden": 0, "truncated": 0,
        }),
    )?;
    let dec = tx.row("chat_message", json!({ "number": dec_number }))?.unwrap_or_default();
    let _ = who;
    // delivery answer to the asker when it is a member or the PM
    if let Some(asker) = effective_author(tx, &msg)? {
        if asker != HUMAN && asker != who.user {
            add_delivery(tx, dec_number, &asker, "answer", tx.now)?;
        }
    }
    let pm = pm_member_tx(tx)?;
    for d in tx.query("SELECT * FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND reason = 'ask'", &[&number, &pm])? {
        if matches!(field_text(&d, "state"), "pending" | "claimed" | "sent") {
            tx.update("chat_delivery", json!({ "number": d["number"] }), json!({ "state": "seen", "seen_at": tx.now }))?;
        }
    }
    let dec_key = format!("m{dec_number}");
    let mut done = crate::requests::Done {
        id: dec_key.clone(),
        number: Some(dec_number),
        ..Default::default()
    };
    done.more.insert("key".into(), json!(dec_key));
    done.more.insert("answers".into(), json!(key));
    let _ = dec;
    Ok(done)
}

pub(crate) fn give(tx: &mut Tx<'_>, _who: &Actor, give: &GiveMention) -> Result<crate::requests::Done> {
    let key = give.key.clone();
    let msg = the_message(tx, &key)?;
    let number = msg["number"].as_i64().unwrap_or(0);
    let pm = pm_member_tx(tx)?;
    let to_raw = give.to.trim();
    let to = if matches!(to_raw, "user" | "human") {
        HUMAN.to_owned()
    } else {
        let Some((id, _)) = member_id(tx, to_raw)? else {
            // also accept an exact agent id that member_id may find; anything else unknown
            return Err(Refusal::new(Code::NotFound, format!("There is no member {to_raw}.")));
        };
        let u = user_row(tx, &id)?.unwrap_or_default();
        if u["kind"] != json!("agent") {
            return Err(Refusal::new(Code::NotFound, format!("There is no member {to_raw}.")));
        }
        if u["active"] != json!(1) {
            return Err(Refusal::new(Code::UserRetired, format!("{id} is retired.")));
        }
        id
    };
    if to == HUMAN {
        let mut changed = false;
        for row in mention_rows_of(tx, number)? {
            if row["user"] == json!(HUMAN) && row["given_to"].is_null() {
                tx.update("chat_mention", json!({ "number": row["number"] }), json!({ "given_to": HUMAN, "by": pm }))?;
                changed = true;
            }
        }
        let has_ask = !msg["asks"].is_null();
        if has_ask && msg["passed_on"].is_null() {
            tx.update("chat_message", json!({ "number": number }), json!({ "passed_on": tx.now }))?;
            for d in tx.query("SELECT * FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND reason = 'ask'", &[&number, &pm])? {
                if matches!(field_text(&d, "state"), "pending" | "claimed" | "sent") {
                    tx.update("chat_delivery", json!({ "number": d["number"] }), json!({ "state": "seen", "seen_at": tx.now }))?;
                }
            }
            changed = true;
        }
        let has_user_mention = mention_rows_of(tx, number)?.iter().any(|r| r["user"] == json!(HUMAN));
        if !changed && !has_ask && !has_user_mention {
            return Err(bad_req(format!("{key} names no user.")));
        }
    } else {
        let member = user_row(tx, &to)?.unwrap_or_default();
        let role = field_text(&member, "role").to_owned();
        let rows = mention_rows_of(tx, number)?;
        let role_rows: Vec<&Fields> = rows.iter().filter(|r| !r["role"].is_null()).collect();
        if role_rows.is_empty() {
            return Err(bad_req(format!("{key} names no role: {to} has none of these roles.")));
        }
        let matching: Vec<&Fields> = role_rows.iter().copied().filter(|r| r["role"] == json!(role)).collect();
        if matching.is_empty() {
            let names: Vec<String> = role_rows.iter().map(|r| field_text(r, "role").to_owned()).collect();
            return Err(bad_req(format!("{key} names {}: {to} has none of these roles.", names.join(", "))));
        }
        let pick = matching.iter().find(|r| r["given_to"] == json!(to)).copied()
            .or_else(|| matching.iter().find(|r| r["given_to"].is_null()).copied())
            .or_else(|| matching.iter().find(|r| r["given_to"].is_string()).copied());
        let Some(row) = pick else {
            return Err(bad_req(format!("{key} names no role: {to} has none of these roles.")));
        };
        if let Some(old) = row["given_to"].as_str() {
            if old != to {
                // Could another have read it?
                let read_at = !row["read_at"].is_null();
                let delivered = tx.query(
                    "SELECT state FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND reason = 'mention'",
                    &[&number, &old],
                )?.first().is_some_and(|d| matches!(field_text(d, "state"), "sent" | "seen"));
                if read_at || delivered {
                    return Err(Refusal::new(Code::BadTransition, format!("{key} was read by {old}: write a new message.")));
                }
                // retarget the delivery
                let old_del = tx.query(
                    "SELECT * FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND reason = 'mention'",
                    &[&number, &old],
                )?.pop();
                let exists_new = !tx.query(
                    "SELECT 1 AS x FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND reason = 'mention'",
                    &[&number, &to],
                )?.is_empty();
                if let Some(d) = old_del {
                    if exists_new {
                        tx.delete("chat_delivery", json!({ "number": d["number"] }))?;
                    } else {
                        tx.update(
                            "chat_delivery",
                            json!({ "number": d["number"] }),
                            json!({ "to_user": to, "state": "pending", "claimed_by": null, "claimed_at": null, "sent_at": null, "how": null, "seen_at": null, "why": null, "tries": 0 }),
                        )?;
                    }
                } else if !exists_new {
                    add_delivery(tx, number, &to, "mention", tx.now)?;
                }
            }
        }
        if row["given_to"] != json!(to) {
            let fresh = row["given_to"].is_null() || row["given_to"] == json!(HUMAN);
            tx.update("chat_mention", json!({ "number": row["number"] }), json!({ "given_to": to, "by": pm, "read_at": null }))?;
            if fresh {
                add_delivery(tx, number, &to, "mention", tx.now)?;
            }
        } else {
            // twice unchanged, but make sure a delivery exists
            add_delivery(tx, number, &to, "mention", tx.now)?;
        }
    }
    let mut done = crate::requests::Done {
        id: key.clone(),
        number: Some(number),
        ..Default::default()
    };
    done.more.insert("key".into(), json!(key));
    done.more.insert("to".into(), json!(to));
    Ok(done)
}

pub(crate) fn settings(tx: &mut Tx<'_>, settings: &ChatSettings) -> Result<crate::requests::Done> {
    if settings.slow_seconds.flatten().is_some_and(|s| s < 0) {
        return Err(bad_req("slow_seconds is a number, 0 or more."));
    }
    let cid = settings.channel.clone();
    let chan = channel_of(tx, &cid, tx.now)?;
    ensure(tx, &chan)?;
    let mut new = Map::new();
    match settings.thread_only {
        Some(Some(b)) => { new.insert("thread_only".into(), json!(if b { 1 } else { 0 })); }
        Some(None) => { new.insert("thread_only".into(), Value::Null); }
        None => {}
    }
    match settings.slow_seconds {
        Some(Some(s)) => { new.insert("slow_seconds".into(), json!(s)); }
        Some(None) => { new.insert("slow_seconds".into(), Value::Null); }
        None => {}
    }
    if !new.is_empty() {
        tx.update("chat_channel", json!({ "id": chan.id }), Value::Object(new))?;
    }
    let thread_only = effective_thread_only(tx, &chan)?;
    let slow_seconds = effective_slow(tx, &chan)?;
    let mut done = crate::requests::Done {
        id: chan.id.clone(),
        ..Default::default()
    };
    done.more.insert("channel".into(), json!(chan.id));
    done.more.insert("thread_only".into(), json!(thread_only));
    done.more.insert("slow_seconds".into(), json!(slow_seconds));
    Ok(done)
}

use serde_json::Map;

pub(crate) fn move_msg(tx: &mut Tx<'_>, who: &Actor, mv: &MoveMessage) -> Result<crate::requests::Done> {
    let key = mv.key.clone();
    let msg = the_message(tx, &key)?;
    if field_text(&msg, "kind") != "sendmessage" {
        return Err(bad_req(format!("{key} is not a mirror.")));
    }
    if let Some(ch) = msg["channel"].as_str() {
        return Err(Refusal::new(Code::BadTransition, format!("{key} is in #{ch}: not unplaced.")));
    }
    let number = msg["number"].as_i64().unwrap_or(0);
    let target_id = normalize_channel(tx, who, &mv.channel)?;
    let target = channel_of(tx, &target_id, tx.now)?;
    ensure(tx, &target)?;
    tx.update("chat_message", json!({ "number": number }), json!({ "channel": target.id }))?;
    // Deliveries of mentions of other members now that the message has a channel; none to the recipient.
    let placed = tx.row("chat_message", json!({ "number": number }))?.unwrap_or_default();
    let recipient = recipient_of_label(tx, placed["to_label"].as_str())?;
    let author = effective_author(tx, &placed)?;
    for m in mention_rows_of(tx, number)? {
        if let Some(to) = m["given_to"].as_str() {
            if to == HUMAN || to == author.as_deref().unwrap_or_default() || recipient.as_deref() == Some(to) {
                continue;
            }
            add_delivery(tx, number, to, "mention", tx.now)?;
        }
    }
    let mut done = crate::requests::Done {
        id: key.clone(),
        number: Some(number),
        ..Default::default()
    };
    done.more.insert("key".into(), json!(key));
    done.more.insert("channel".into(), json!(target.id));
    Ok(done)
}

fn thread_message_numbers(tx: &Tx<'_>, root_key: &str) -> Result<Vec<i64>> {
    let Some((k, n)) = parse_key(root_key) else { return Ok(Vec::new()) };
    let rows = if k == 'm' {
        tx.query("SELECT number FROM chat_message WHERE number = ?1 OR root = ?1 ORDER BY number", &[&n])?
    } else {
        tx.query("SELECT number FROM chat_message WHERE entry = ?1 ORDER BY number", &[&n])?
    };
    Ok(rows.iter().filter_map(|r| r["number"].as_i64()).collect())
}



fn mark_mentions_channel(tx: &mut Tx<'_>, reader: &str, channel: &str, up_to: i64) -> Result<()> {
    let rows = tx.query(
        "SELECT m.number FROM chat_mention m JOIN chat_message msg ON msg.number = m.message WHERE m.given_to = ?1 AND m.read_at IS NULL AND msg.channel = ?2 AND msg.number <= ?3 AND msg.withdrawn IS NULL",
        &[&reader, &channel, &up_to],
    )?;
    for r in rows {
        tx.update("chat_mention", json!({ "number": r["number"] }), json!({ "read_at": tx.now }))?;
    }
    Ok(())
}

fn mark_mentions_thread(tx: &mut Tx<'_>, reader: &str, root_key: &str, up_to: i64) -> Result<()> {
    for n in thread_message_numbers(tx, root_key)? {
        if n > up_to { continue; }
        let rows = tx.query(
            "SELECT number FROM chat_mention WHERE message = ?1 AND given_to = ?2 AND read_at IS NULL",
            &[&n, &reader],
        )?;
        for r in rows {
            tx.update("chat_mention", json!({ "number": r["number"] }), json!({ "read_at": tx.now }))?;
        }
    }
    Ok(())
}

fn mark_sent_channel(tx: &mut Tx<'_>, reader: &str, channel: &str, up_to: i64) -> Result<()> {
    let rows = tx.query(
        "SELECT d.number FROM chat_delivery d JOIN chat_message msg ON msg.number = d.message WHERE d.to_user = ?1 AND d.state = 'sent' AND msg.channel = ?2 AND msg.root IS NULL AND msg.entry IS NULL AND msg.number <= ?3",
        &[&reader, &channel, &up_to],
    )?;
    for r in rows {
        tx.update("chat_delivery", json!({ "number": r["number"] }), json!({ "state": "seen", "seen_at": tx.now }))?;
    }
    Ok(())
}

fn mark_sent_thread(tx: &mut Tx<'_>, reader: &str, root_key: &str, up_to: i64) -> Result<()> {
    for n in thread_message_numbers(tx, root_key)? {
        if n > up_to { continue; }
        let rows = tx.query(
            "SELECT number FROM chat_delivery WHERE message = ?1 AND to_user = ?2 AND state = 'sent'",
            &[&n, &reader],
        )?;
        for r in rows {
            tx.update("chat_delivery", json!({ "number": r["number"] }), json!({ "state": "seen", "seen_at": tx.now }))?;
        }
    }
    Ok(())
}

fn ack_masked_channel(tx: &mut Tx<'_>, reader: &str, channel: &str, up_to: i64) -> Result<()> {
    if reader != pm_member_tx(tx)? { return Ok(()); }
    let rows = tx.query(
        "SELECT number FROM chat_message WHERE channel = ?1 AND hidden > 0 AND masked_ack IS NULL AND number <= ?2",
        &[&channel, &up_to],
    )?;
    for r in rows {
        tx.update("chat_message", json!({ "number": r["number"] }), json!({ "masked_ack": tx.now }))?;
    }
    Ok(())
}

fn ack_masked_message(tx: &mut Tx<'_>, reader: &str, msg: &Fields) -> Result<()> {
    if reader != pm_member_tx(tx)? { return Ok(()); }
    if msg["hidden"].as_i64().unwrap_or(0) > 0 && msg["masked_ack"].is_null() {
        tx.update("chat_message", json!({ "number": msg["number"] }), json!({ "masked_ack": tx.now }))?;
    }
    Ok(())
}

fn latest_chat_in(tx: &Tx<'_>, channel: &str) -> Result<i64> {
    Ok(tx.query("SELECT coalesce(max(number), 0) AS n FROM chat_message WHERE channel = ?1", &[&channel])?
        .first().and_then(|r| r["n"].as_i64()).unwrap_or(0))
}

fn latest_entry_of_chan(tx: &Tx<'_>, chan: &Chan) -> Result<i64> {
    let Some(item) = &chan.item else { return Ok(0) };
    Ok(tx.query("SELECT coalesce(max(number), 0) AS n FROM entry WHERE item = ?1", &[item])?
        .first().and_then(|r| r["n"].as_i64()).unwrap_or(0))
}

fn set_channel_read(tx: &mut Tx<'_>, reader: &str, chan: &Chan, last_chat: Option<i64>, last_entry: Option<i64>, muted: Option<bool>) -> Result<(i64, i64)> {
    let existing = tx.query("SELECT * FROM chat_read WHERE channel = ?1 AND user = ?2", &[&chan.id, &reader])?.pop();
    let row = tx.row("chat_channel", json!({ "id": chan.id }))?.unwrap_or_default();
    let first_chat = row["first_chat"].as_i64().unwrap_or(0);
    let first_entry = row["first_entry"].as_i64().unwrap_or(0);
    match existing {
        Some(old) => {
            let mut new = Map::new();
            if let Some(c) = last_chat {
                if old["last_chat"] != json!(c) { new.insert("last_chat".into(), json!(c)); }
            }
            if let Some(e) = last_entry {
                if old["last_entry"] != json!(e) { new.insert("last_entry".into(), json!(e)); }
            }
            if let Some(m) = muted {
                let v = i64::from(m);
                if old["muted"] != json!(v) { new.insert("muted".into(), json!(v)); }
            }
            if !new.is_empty() {
                tx.update("chat_read", json!({ "channel": chan.id, "user": reader }), Value::Object(new))?;
            }
            Ok((
                last_chat.or(old["last_chat"].as_i64()).unwrap_or(first_chat),
                last_entry.or(old["last_entry"].as_i64()).unwrap_or(first_entry),
            ))
        }
        None => {
            tx.insert(
                "chat_read",
                json!({ "channel": chan.id, "user": reader, "last_chat": last_chat, "last_entry": last_entry, "muted": if muted.unwrap_or(false) { 1 } else { 0 } }),
            )?;
            Ok((
                last_chat.unwrap_or(first_chat),
                last_entry.unwrap_or(first_entry),
            ))
        }
    }
}

fn read_cursor(tx: &Tx<'_>, reader: &str, chan: &Chan) -> Result<(i64, i64)> {
    let row = tx.row("chat_channel", json!({ "id": chan.id }))?.unwrap_or_default();
    let first_chat = row["first_chat"].as_i64().unwrap_or(0);
    let first_entry = row["first_entry"].as_i64().unwrap_or(0);
    let read = tx.query("SELECT * FROM chat_read WHERE channel = ?1 AND user = ?2", &[&chan.id, &reader])?.pop();
    Ok(match read {
        Some(r) => (r["last_chat"].as_i64().unwrap_or(first_chat), r["last_entry"].as_i64().unwrap_or(first_entry)),
        None => (first_chat, first_entry),
    })
}

/// Read: the four forms of 16.2 in one transaction.
pub(crate) fn read_change(tx: &mut Tx<'_>, reader: &str, read: &ReadChat) -> Result<crate::requests::Done> {
    let (before, _mentions_before) = unread_total_(tx, reader, tx.now)?;
    let answer_unread: i64;
    let mut done_more = Map::new();
    if let Some(keys) = &read.keys {
        for key in keys {
            let (k, n) = parse_key(key).ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
            if k == 'm' {
                let msg = the_message(tx, key)?;
                let cid = msg["channel"].as_str().ok_or_else(|| bad_req(format!("{key} is not in a channel: pm chat move {key} <channel> first.")))?.to_owned();
                let chan = channel_of(tx, &cid, tx.now)?;
                let (root, entry) = (msg["root"].as_i64(), msg["entry"].as_i64());
                if root.is_none() && entry.is_none() {
                    ensure(tx, &chan)?;
                    let (present, _) = read_cursor(tx, reader, &chan)?;
                    let new = present.max(n);
                    set_channel_read(tx, reader, &chan, Some(new), None, None)?;
                    mark_mentions_channel(tx, reader, &chan.id, new)?;
                    mark_sent_channel(tx, reader, &chan.id, new)?;
                    ack_masked_message(tx, reader, &msg)?;
                } else {
                    let rk = root_key_of_msg(&msg);
                    ensure_thread_row(tx, &rk, reader)?;
                    let (present, _) = thread_cursor(tx, reader, &rk)?;
                    let new = present.max(n);
                    tx.update("chat_thread_read", json!({ "root": rk, "user": reader }), json!({ "last_chat": new }))?;
                    mark_mentions_thread(tx, reader, &rk, new)?;
                    mark_sent_thread(tx, reader, &rk, new)?;
                }
            } else {
                let e = tx.row("entry", json!({ "number": n }))?.ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {key}.")))?;
                if let Some(root) = e["answers"].as_i64() {
                    let rk = format!("e{root}");
                    ensure_thread_row(tx, &rk, reader)?;
                    let (_, present) = thread_cursor(tx, reader, &rk)?;
                    let new = present.max(n);
                    tx.update("chat_thread_read", json!({ "root": rk, "user": reader }), json!({ "last_entry": new }))?;
                } else {
                    let item = field_text(&e, "item").to_owned();
                    let item_row = tx.row("item", json!({ "id": item }))?;
                    let cid = item_row.and_then(|it| item_channel_of_item_kind(&it)).ok_or_else(|| bad_req(format!("{key} is not in a channel.")))?;
                    let chan = channel_of(tx, &cid, tx.now)?;
                    ensure(tx, &chan)?;
                    let (_, present) = read_cursor(tx, reader, &chan)?;
                    let new = present.max(n);
                    set_channel_read(tx, reader, &chan, None, Some(new), None)?;
                }
            }
        }
        let after = unread_total_(tx, reader, tx.now)?.0;
        answer_unread = after;
        done_more.insert("unread".into(), json!(after));
        done_more.insert("marked".into(), json!((before - after).max(0)));
        done_more.insert("keys".into(), json!(keys));
    } else if let Some(chid) = &read.channel {
        let chan = channel_of(tx, chid, tx.now)?;
        ensure(tx, &chan)?;
        let latest_c = latest_chat_in(tx, &chan.id)?;
        let latest_e = latest_entry_of_chan(tx, &chan)?;
        let c = read.up_to_chat.unwrap_or(latest_c).clamp(0, latest_c);
        let e = read.up_to_entry.unwrap_or(latest_e).clamp(0, latest_e);
        set_channel_read(tx, reader, &chan, Some(c), Some(e), read.muted)?;
        mark_mentions_channel(tx, reader, &chan.id, c)?;
        mark_sent_channel(tx, reader, &chan.id, c)?;
        ack_masked_channel(tx, reader, &chan.id, c)?;
        answer_unread = unread_for(tx, reader, &chan, tx.now)?.0;
        let after = unread_total_(tx, reader, tx.now)?.0;
        done_more.insert("unread".into(), json!(answer_unread));
        done_more.insert("marked".into(), json!((before - after).max(0)));
        done_more.insert("channel".into(), json!(chan.id));
    } else if let Some(thread) = &read.thread {
        let root = resolve_root(tx, thread, tx.now)?;
        let chan = channel_of(tx, &root.channel, tx.now)?;
        let rk = root.key.clone();
        ensure_thread_row(tx, &rk, reader)?;
        let (k, n) = parse_key(&rk).unwrap_or(('m', 0));
        let latest_c = if k == 'm' {
            let replies = tx.query("SELECT coalesce(max(number), 0) AS n FROM chat_message WHERE root = ?1", &[&n])?
                .first().and_then(|r| r["n"].as_i64()).unwrap_or(0);
            n.max(replies)
        } else {
            tx.query("SELECT coalesce(max(number), 0) AS n FROM chat_message WHERE entry = ?1", &[&n])?
                .first().and_then(|r| r["n"].as_i64()).unwrap_or(0)
        };
        let latest_e = if k == 'e' {
            tx.query("SELECT coalesce(max(number), 0) AS n FROM entry WHERE answers = ?1", &[&n])?
                .first().and_then(|r| r["n"].as_i64()).unwrap_or(0)
        } else { 0 };
        let mut upd = Map::new();
        upd.insert("last_chat".into(), json!(latest_c));
        upd.insert("last_entry".into(), json!(latest_e));
        if let Some(f) = read.following {
            upd.insert("following".into(), json!(i64::from(f)));
        }
        tx.update("chat_thread_read", json!({ "root": rk, "user": reader }), Value::Object(upd))?;
        mark_mentions_thread(tx, reader, &rk, latest_c)?;
        mark_sent_thread(tx, reader, &rk, latest_c)?;
        answer_unread = replies_view(tx, reader, &rk, &chan, tx.now)?.unread;
        let after = unread_total_(tx, reader, tx.now)?.0;
        done_more.insert("unread".into(), json!(answer_unread));
        done_more.insert("marked".into(), json!((before - after).max(0)));
        done_more.insert("thread".into(), json!(rk));
    } else {
        // {}: all watched channels and followed threads to the latest.
        let user = user_of(tx, reader)?;
        let is_member = user["kind"] == json!("agent");
        let pm = pm_member_tx(tx)?;
        let mut ids: Vec<String> = if !is_member {
            tx.query("SELECT id FROM chat_channel ORDER BY id", &[])?.iter().map(|r| field_text(r, "id").to_owned()).collect()
        } else if reader == pm {
            tx.query("SELECT id FROM chat_channel WHERE kind <> 'direct' OR a = ?1 OR b = ?1 ORDER BY id", &[&reader])?
                .iter().map(|r| field_text(r, "id").to_owned()).collect()
        } else {
            watched_ids_of(tx, reader)?.into_iter().collect()
        };
        ids.sort();
        ids.dedup();
        for id in ids {
            let Ok(chan) = channel_of(tx, &id, tx.now) else { continue };
            if may_read(tx, &user, &chan.id).is_err() { continue; }
            ensure(tx, &chan)?;
            let latest_c = latest_chat_in(tx, &chan.id)?;
            let latest_e = latest_entry_of_chan(tx, &chan)?;
            set_channel_read(tx, reader, &chan, Some(latest_c), Some(latest_e), None)?;
            mark_mentions_channel(tx, reader, &chan.id, latest_c)?;
            mark_sent_channel(tx, reader, &chan.id, latest_c)?;
            ack_masked_channel(tx, reader, &chan.id, latest_c)?;
        }
        let threads: Vec<String> = tx.query("SELECT root FROM chat_thread_read WHERE user = ?1 AND following = 1 ORDER BY root", &[&reader])?
            .iter().map(|r| field_text(r, "root").to_owned()).collect();
        for rk in threads {
            let (k, n) = parse_key(&rk).unwrap_or(('m', 0));
            let latest_c = if k == 'm' {
                let replies = tx.query("SELECT coalesce(max(number), 0) AS n FROM chat_message WHERE root = ?1", &[&n])?
                    .first().and_then(|r| r["n"].as_i64()).unwrap_or(0);
                n.max(replies)
            } else {
                tx.query("SELECT coalesce(max(number), 0) AS n FROM chat_message WHERE entry = ?1", &[&n])?
                    .first().and_then(|r| r["n"].as_i64()).unwrap_or(0)
            };
            let latest_e = if k == 'e' {
                tx.query("SELECT coalesce(max(number), 0) AS n FROM entry WHERE answers = ?1", &[&n])?
                    .first().and_then(|r| r["n"].as_i64()).unwrap_or(0)
            } else { 0 };
            tx.update("chat_thread_read", json!({ "root": rk, "user": reader }), json!({ "last_chat": latest_c, "last_entry": latest_e }))?;
            mark_mentions_thread(tx, reader, &rk, latest_c)?;
            mark_sent_thread(tx, reader, &rk, latest_c)?;
        }
        // all its sent deliveries seen and all its mentions read
        for d in tx.query("SELECT number FROM chat_delivery WHERE to_user = ?1 AND state = 'sent'", &[&reader])? {
            tx.update("chat_delivery", json!({ "number": d["number"] }), json!({ "state": "seen", "seen_at": tx.now }))?;
        }
        for m in tx.query("SELECT number FROM chat_mention WHERE given_to = ?1 AND read_at IS NULL", &[&reader])? {
            tx.update("chat_mention", json!({ "number": m["number"] }), json!({ "read_at": tx.now }))?;
        }
        let after = unread_total_(tx, reader, tx.now)?.0;
        answer_unread = after;
        done_more.insert("unread".into(), json!(after));
        done_more.insert("marked".into(), json!((before - after).max(0)));
    }
    let _ = answer_unread;
    let mut done = crate::requests::Done { id: "chat_read".into(), ..Default::default() };
    done.more.extend(done_more);
    Ok(done)
}

fn watched_ids_of(tx: &Tx<'_>, reader: &str) -> Result<BTreeSet<String>> {
    // The same watched set as read.rs.
    let mut ids = BTreeSet::new();
    for row in tx.query(
        "SELECT a.task, i.parent FROM assignment a JOIN item i ON i.id = a.task WHERE a.user = ?1 AND a.until IS NULL",
        &[&reader],
    )? {
        ids.insert(format!("task:{}", field_text(&row, "task")));
        if let Some(p) = row["parent"].as_str().filter(|p| !p.is_empty()) {
            ids.insert(format!("issue:{p}"));
        }
    }
    for row in tx.query("SELECT id FROM chat_channel WHERE kind = 'direct' AND (a = ?1 OR b = ?1)", &[&reader])? {
        ids.insert(field_text(&row, "id").to_owned());
    }
    for row in tx.query(
        "SELECT DISTINCT msg.channel FROM chat_mention m JOIN chat_message msg ON msg.number = m.message WHERE m.given_to = ?1 AND msg.channel IS NOT NULL AND msg.withdrawn IS NULL",
        &[&reader],
    )? {
        ids.insert(field_text(&row, "channel").to_owned());
    }
    for row in tx.query("SELECT root FROM chat_thread_read WHERE user = ?1 AND following = 1", &[&reader])? {
        if let Some((k, n)) = parse_key(field_text(&row, "root")) {
            let chan = if k == 'm' {
                tx.row("chat_message", json!({ "number": n }))?.and_then(|m| m["channel"].as_str().map(str::to_owned))
            } else {
                tx.row("entry", json!({ "number": n }))?
                    .and_then(|e| e["item"].as_str().map(str::to_owned))
                    .and_then(|item| tx.row("item", json!({ "id": item })).ok().flatten())
                    .and_then(|it| item_channel_of_item_kind(&it))
            };
            if let Some(c) = chan {
                ids.insert(c);
            }
        }
    }
    Ok(ids)
}

use std::collections::BTreeSet;

fn key_number(key: &str) -> Option<i64> {
    let key = key.trim();
    let key = if let Some(rest) = key.strip_prefix('#') { format!("m{rest}") } else { key.to_owned() };
    match parse_key(&key) {
        Some(('m', n)) => Some(n),
        _ => None,
    }
}

fn delivery_rows_of_key(tx: &Tx<'_>, key: &str) -> Result<Vec<Fields>> {
    let Some(n) = key_number(key) else { return Ok(Vec::new()) };
    tx.query("SELECT * FROM chat_delivery WHERE message = ?1 ORDER BY number", &[&n])
}

/// Delivery actions: claim, sent, failed, retry, drop (16.5, 16.10).
pub(crate) fn delivery_act(tx: &mut Tx<'_>, who: &Actor, act: &DeliveryAct) -> Result<crate::requests::Done> {
    let name = act.act.trim();
    match name {
        "claim" => {
            let Some(raw_user) = act.user.as_deref().map(str::trim).filter(|u| !u.is_empty()) else {
                return Err(bad_req("Claim needs a user."));
            };
            let user = resolve_member_word(tx, raw_user)?;
            let Some(u) = user_row(tx, &user)? else {
                return Err(Refusal::new(Code::NotFound, format!("There is no user {raw_user}.")));
            };
            if u["active"] != json!(1) {
                return Err(Refusal::new(Code::UserRetired, format!("{user} is retired.")));
            }
            let rows: Vec<Fields> = tx.query(
                "SELECT * FROM chat_delivery WHERE to_user = ?1 AND (state = 'pending' OR (state = 'claimed' AND claimed_at <= ?2)) ORDER BY number LIMIT 20",
                &[&user, &(tx.now - limits::CLAIM_SECONDS)],
            )?;
            if rows.is_empty() {
                return Err(Refusal::new(Code::BadTransition, format!("No pending delivery for {user}.")));
            }
            let mut claimed = Vec::new();
            let mut messages = Vec::new();
            for row in &rows {
                tx.update(
                    "chat_delivery",
                    json!({ "number": row["number"] }),
                    json!({ "state": "claimed", "claimed_by": who.user, "claimed_at": tx.now }),
                )?;
                let item = delivery_item(tx, row)?;
                claimed.push(item.key.clone());
                messages.push(item);
            }
            let mut done = crate::requests::Done { id: user.clone(), ..Default::default() };
            done.more.insert("user".into(), json!(user));
            done.more.insert("claimed".into(), json!(claimed));
            done.more.insert("messages".into(), json!(messages));
            Ok(done)
        }
        "sent" | "failed" | "retry" | "drop" => {
            let keys = act.keys.clone().unwrap_or_default();
            if keys.is_empty() {
                return Err(bad_req("No key is named."));
            }
            let now = tx.now;
            if name == "failed" && act.why.as_deref().map(str::trim).unwrap_or_default().is_empty() {
                return Err(bad_req("The reason is empty."));
            }
            if name == "drop" && act.why.as_deref().map(str::trim).unwrap_or_default().is_empty() {
                return Err(bad_req("The reason is empty."));
            }
            if name == "sent" && act.how.is_none() {
                return Err(bad_req("Give how: session, wake or manual."));
            }
            // validate all keys first
            let mut targets: Vec<(Fields, String)> = Vec::new();
            for key in &keys {
                let rows = delivery_rows_of_key(tx, key)?;
                let pick = match name {
                    "sent" | "failed" => rows.iter().find(|r| r["state"] == json!("claimed") && r["claimed_at"].as_i64().is_some_and(|c| c > now - limits::CLAIM_SECONDS))
                        .or_else(|| rows.iter().find(|r| r["state"] == json!("claimed")))
                        .or_else(|| rows.first()),
                    "retry" => rows.iter().find(|r| r["state"] == json!("failed")).or_else(|| rows.first()),
                    _ => rows.iter().find(|r| matches!(r["state"].as_str(), Some("pending" | "claimed" | "failed"))).or_else(|| rows.first()),
                };
                let Some(row) = pick else {
                    let words = match name {
                        "sent" | "failed" => format!("{key} is not claimed."),
                        "retry" => format!("{key} is not failed."),
                        _ => format!("{key} was already sent."),
                    };
                    return Err(Refusal::new(Code::BadTransition, words));
                };
                let state = field_text(row, "state").to_owned();
                match name {
                    "sent" | "failed" => {
                        if state != "claimed" {
                            return Err(Refusal::new(Code::BadTransition, format!("{key} is not claimed.")));
                        }
                        let expired = row["claimed_at"].as_i64().is_some_and(|c| c <= now - limits::CLAIM_SECONDS);
                        if name == "sent" && expired {
                            return Err(Refusal::new(Code::BadTransition, format!("The claim of {key} expired: claim again.")));
                        }
                    }
                    "retry" => {
                        if state != "failed" {
                            return Err(Refusal::new(Code::BadTransition, format!("{key} is not failed.")));
                        }
                    }
                    _ => {
                        if !matches!(state.as_str(), "pending" | "claimed" | "failed") {
                            return Err(Refusal::new(Code::BadTransition, format!("{key} was already sent.")));
                        }
                    }
                }
                targets.push((row.clone(), key.clone()));
            }
            let mut changed = 0_i64;
            for (row, _key) in &targets {
                let number = row["number"].clone();
                let tries = row["tries"].as_i64().unwrap_or(0) + 1;
                let new = match name {
                    "sent" => {
                        let mut m = Map::new();
                        m.insert("state".into(), json!("sent"));
                        m.insert("sent_at".into(), json!(now));
                        m.insert("how".into(), json!(act.how.unwrap().name()));
                        m.insert("tries".into(), json!(tries));
                        Value::Object(m)
                    }
                    "failed" => json!({ "state": "failed", "why": act.why.as_deref().map(str::trim).unwrap_or_default(), "tries": tries }),
                    "retry" => json!({ "state": "pending", "claimed_by": null, "claimed_at": null, "why": null }),
                    _ => json!({ "state": "dropped", "why": act.why.as_deref().map(str::trim).unwrap_or_default() }),
                };
                tx.update("chat_delivery", json!({ "number": number }), new)?;
                changed += 1;
            }
            let mut done = crate::requests::Done { id: "chat_delivery".into(), ..Default::default() };
            done.more.insert("keys".into(), json!(keys));
            done.more.insert("changed".into(), json!(changed));
            Ok(done)
        }
        other => Err(bad_req(format!("Unknown delivery act {other}."))),
    }
}

fn mask_hidden(text: &str, words: &[String]) -> (String, i64) {
    let found = crate::secrets::find(text, words);
    if found.is_empty() {
        return (text.to_owned(), 0);
    }
    let mut clean = String::with_capacity(text.len());
    let mut from = 0;
    for one in &found {
        clean.push_str(&text[from..one.at.start]);
        clean.push_str("▇▇▇");
        from = one.at.end;
    }
    clean.push_str(&text[from..]);
    let count = found.len() as i64;
    (clean, count)
}

/// Take up one SendMessage spool file (16.4). Ignored files return a Done without writes.
pub(crate) fn take_hook(tx: &mut Tx<'_>, who: &Actor, hook: &pm_api::ChatHook) -> Result<crate::requests::Done> {
    let tool = hook.tool_use_id.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let source_ref = tool.map(|t| format!("sendmessage:{t}"));
    if let Some(sr) = &source_ref {
        if !tx.query("SELECT 1 AS x FROM chat_message WHERE source_ref = ?1", &[&sr])?.is_empty() {
            return Ok(crate::requests::Done::default());
        }
    }
    let agent_id = hook.agent_id.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let session_id = hook.session_id.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let pm = pm_member_tx(tx)?;
    let (sender, run, agent): (Option<String>, Option<String>, Option<String>) = if let Some(a) = agent_id {
        if let Some(r) = tx.query("SELECT id, user FROM run WHERE agent_id = ?1 ORDER BY started DESC LIMIT 1", &[&a])?.pop() {
            (Some(field_text(&r, "user").to_owned()), Some(field_text(&r, "id").to_owned()), Some(a.to_owned()))
        } else {
            match tx.spawn_depth(a) {
                Some(1) => (None, None, Some(a.to_owned())),
                _ => return Ok(crate::requests::Done::default()),
            }
        }
    } else if let Some(s) = session_id {
        let pm_run = tx.query("SELECT id, agent_id FROM run WHERE user = ?1 AND ended IS NULL", &[&pm])?.pop();
        if let Some(r) = pm_run.filter(|r| r["agent_id"].as_str() == Some(s)) {
            (Some(pm.clone()), Some(field_text(&r, "id").to_owned()), Some(s.to_owned()))
        } else {
            let first: String = s.chars().take(8).collect();
            (None, None, Some(format!("session:{first}")))
        }
    } else {
        return Ok(crate::requests::Done::default());
    };
    let sender_is_pm = sender.as_deref() == Some(pm.as_str())
        && user_row(tx, &pm)?.is_some_and(|u| u["kind"] == json!("agent"));
    let to_raw = hook.to.clone().unwrap_or_default();
    let to_trim = to_raw.trim();
    let recipient: Option<String> = (|| -> Result<Option<String>> {
        if to_trim.is_empty() { return Ok(None); }
        if let Some(r) = tx.query("SELECT user FROM run WHERE agent_id = ?1 ORDER BY started DESC LIMIT 1", &[&to_trim])?.pop() {
            return Ok(Some(field_text(&r, "user").to_owned()));
        }
        if matches!(to_trim, "pm" | "team-lead" | "main" | "coordinator") {
            return Ok(Some(pm.clone()));
        }
        if matches!(to_trim, "user" | "human") {
            return Ok(sender_is_pm.then_some(HUMAN.to_owned()));
        }
        if let Some((id, _)) = member_id(tx, to_trim)? {
            return Ok(Some(id));
        }
        Ok(None)
    })()?;
    let direct_channel: Option<Chan> = if let (Some(sender_id), Some(rec)) = (&sender, &recipient) {
        let sender_row = user_row(tx, sender_id)?.unwrap_or_default();
        if sender_id != rec && sender_row["kind"] == json!("agent") {
            let cid = direct_of(sender_id, rec);
            Some(channel_of(tx, &cid, tx.now)?)
        } else {
            None
        }
    } else {
        None
    };
    let raw_text = hook.message.as_str();
    let truncated = raw_text.chars().count() > limits::MAX_MIRROR;
    let cut: String = raw_text.chars().take(limits::MAX_MIRROR).collect();
    let roles = Roles::of(tx.connection())?;
    let scanned = mentions::scan(tx, &roles, &cut, Strictness::Loose)?;
    let words = crate::words::listed_in(tx.connection())?;
    // Loose scan: known names are normalized to ids, unknown words stay as typed (16.4).
    let (masked, hidden) = mask_hidden(&scanned.text, &words);
    let to_label = recipient.clone().unwrap_or_else(|| to_raw.clone());
    if let Some(chan) = &direct_channel {
        ensure(tx, chan)?;
    }
    let number = tx.next_number("chat_message")?;
    tx.insert(
        "chat_message",
        json!({
            "number": number, "channel": direct_channel.as_ref().map(|c| c.id.clone()), "root": null, "entry": null,
            "at": hook.at.unwrap_or(tx.now), "user": sender, "agent": agent, "run": run,
            "kind": "sendmessage", "text": masked, "source": "hook", "source_ref": source_ref,
            "to_label": to_label, "hidden": hidden, "truncated": i64::from(truncated),
        }),
    )?;
    let writer_id = sender.clone().unwrap_or_else(|| "server".to_owned());
    add_mention_rows(tx, number, &scanned, &writer_id, tx.now)?;
    if let Some(chan) = &direct_channel {
        let msg = tx.row("chat_message", json!({ "number": number }))?.unwrap_or_default();
        deliveries_for(tx, &msg, chan, recipient.as_deref())?;
    }
    let _ = who;
    let mut done = crate::requests::Done {
        id: format!("m{number}"),
        number: Some(number),
        ..Default::default()
    };
    done.more.insert("key".into(), json!(format!("m{number}")));
    Ok(done)
}

/// The conductor user is added idempotently at open (16.5, 17.2).
pub(crate) fn ensure_conductor(tx: &mut Tx<'_>) -> Result<bool> {
    if tx.row("user", json!({ "id": "conductor" }))?.is_some() {
        return Ok(false);
    }
    tx.insert(
        "user",
        json!({ "id": "conductor", "kind": "system", "name": "调度器", "role": null, "active": 1, "created": tx.now }),
    )?;
    Ok(true)
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Before {
    pub task_from: Option<String>,
}

pub(crate) struct Notice {
    pub channel: String,
    pub text: String,
}

impl Notice {
    pub(crate) fn new(channel: impl Into<String>, text: impl Into<String>) -> Notice {
        Notice { channel: channel.into(), text: text.into() }
    }
}

/// The label of the task's state from `workflow.toml`, mapped as a task row maps.
pub(crate) fn item_state_label(tx: &Tx<'_>, item: &Fields) -> Result<String> {
    let kind = field_text(item, "kind");
    let flows = crate::workflow::Workflows::of(tx.connection())?;
    if kind == "task" {
        let key = tx.row("task", json!({ "item": field_text(item, "id") }))?.map(|r| field_text(&r, "key").to_owned()).unwrap_or_default();
        let flow = flows.for_kind(&key);
        let kept = item.get("workflow_state").and_then(Value::as_str).filter(|s| !s.is_empty() && flows.state(s).is_some());
        let state = kept.unwrap_or_else(|| crate::change::shown(flow, field_text(item, "state")));
        return Ok(flows.state(state).map_or_else(|| state.to_owned(), |s| s.label.clone()));
    }
    let state = field_text(item, "state");
    Ok(flows.state(state).map_or_else(|| state.to_owned(), |s| s.label.clone()))
}

fn item_channel(tx: &Tx<'_>, item: &str) -> Result<String> {
    let row = tx.row("item", json!({ "id": item }))?.ok_or_else(|| internal(format!("no item {item}")))?;
    match field_text(&row, "kind") {
        "task" => Ok(format!("task:{item}")),
        "issue" => Ok(format!("issue:{item}")),
        "delivery" => Ok(format!("delivery:{item}")),
        "sprint" => Ok(format!("sprint:{item}")),
        _ => Err(internal(format!("{item} has no channel"))),
    }
}

fn short_day(day: &str) -> String {
    day.get(5..).unwrap_or(day).to_owned()
}

fn actor_of(tx: &Tx<'_>, who: &Actor) -> Result<String> {
    actor_name(tx, &who.user)
}

/// Capture what a notice needs from before the change.
pub(crate) fn notice_before(tx: &Tx<'_>, request: &Request) -> Result<Before> {
    let task = match request {
        Request::Move { task, .. } | Request::Start { task } | Request::Submit { task, .. }
        | Request::Pass { task, .. } | Request::Return { task, .. }
        | Request::Reopen { task, .. } | Request::Skip { task, .. } => Some(task.as_str()),
        _ => None,
    };
    let task_from = match task {
        Some(t) => match tx.row("item", json!({ "id": t }))? {
            Some(row) => Some(item_state_label(tx, &row)?),
            None => None,
        },
        None => None,
    };
    Ok(Before { task_from })
}

/// Build the notice of a request (16.4) into `done.notices`; the wrapper writes them.
pub(crate) fn notice_after(tx: &Tx<'_>, roles: &Roles, user: &Fields, who: &Actor, request: &Request, before: &Before, done: &mut crate::requests::Done) -> Result<()> {
    let mut add = |chan: String, text: String| done.notices.push(Notice::new(chan, text));
    let transition = |task: &str| -> Result<Option<String>> {
        let item = tx.row("item", json!({ "id": task }))?.ok_or_else(|| internal(format!("no item {task}")))?;
        let to = item_state_label(tx, &item)?;
        let from = before.task_from.clone().unwrap_or_default();
        if from == to { return Ok(None); }
        let kind = kind_label_of(tx, task)?;
        let actor = actor_of(tx, who)?;
        Ok(Some(format!("{task} {kind}：{from} → {to}（{actor}）")))
    };
    match request {
        Request::Dispatch { dispatch } => {
            let name = done.more.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
            let uid = done.more.get("user").and_then(Value::as_str).unwrap_or_default().to_owned();
            let role = user_row(tx, &uid)?.map_or_else(String::new, |u| field_text(&u, "role").to_owned());
            let label = role_label(tx.connection(), &role)?;
            let run = done.more.get("run").and_then(Value::as_str).unwrap_or_default().to_owned();
            let task = &dispatch.task;
            let kind = kind_label_of(tx, task)?;
            add(item_channel(tx, task)?, format!("{name}（{label}）接手 {task} {kind}，运行 {run}"));
        }
        Request::Move { task, by } => {
            if done.id != *task && done.id.starts_with('B') {
                let delivery = &done.id;
                if done.more.get("commit").and_then(Value::as_str).is_some() {
                    let commit = done.more.get("commit").and_then(Value::as_str).unwrap_or_default();
                    add(format!("delivery:{delivery}"), format!("交付 {delivery} 推送完成 {commit}"));
                } else {
                    let why = by.why.as_deref().or(done.reason.as_deref()).unwrap_or_default();
                    add(format!("delivery:{delivery}"), format!("交付 {delivery} 放弃：{why}"));
                }
            } else if let Some(text) = transition(task)? {
                add(format!("task:{task}"), text);
            }
        }
        Request::Start { task } | Request::Submit { task, .. } | Request::Pass { task, .. }
        | Request::Reopen { task, .. } | Request::Skip { task, .. } => {
            if let Some(mut text) = transition(task)? {
                if matches!(request, Request::Skip { .. }) {
                    // shown already mapped; no extra
                }
                let _ = &mut text;
                add(item_channel(tx, task)?, text);
            }
        }
        Request::Return { task, points, .. } => {
            if let Some(mut text) = transition(task)? {
                let round = tx.row("task", json!({ "item": task }))?.and_then(|r| r["round"].as_i64()).unwrap_or(1);
                let first: String = points.lines().next().unwrap_or("").chars().take(120).collect();
                text.push_str(&format!("；第 {round} 轮：{first}"));
                add(format!("task:{task}"), text);
            }
        }
        Request::SetFlag { item, set } => {
            let why = set.why.as_deref().map(str::trim).unwrap_or_default();
            let for_ = set.r#for.as_deref().map(str::trim).unwrap_or_default();
            let text = if for_.is_empty() {
                format!("{item} 受阻：{why}")
            } else {
                format!("{item} 受阻：{why}（等 {for_}）")
            };
            add(item_channel(tx, item)?, text);
        }
        Request::TakeFlag { item, .. } => {
            add(item_channel(tx, item)?, format!("{item} 解除受阻"));
        }
        Request::SetState { item, why, .. } => {
            let row = tx.row("item", json!({ "id": item }))?.unwrap_or_default();
            let label = item_state_label(tx, &row)?;
            let text = match why.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
                Some(w) => format!("{item} → {label}（{w}）"),
                None => format!("{item} → {label}"),
            };
            add(format!("issue:{item}"), text);
        }
        Request::StartSprint { sprint, .. } => {
            let row = tx.row("sprint", json!({ "item": sprint }))?.unwrap_or_default();
            let goal = row["goal"].as_str().unwrap_or_default();
            let text = if goal.is_empty() {
                format!("Sprint {} 开始（还没有目标）", short_day(sprint))
            } else {
                format!("Sprint {} 开始，目标：{goal}", short_day(sprint))
            };
            add(format!("sprint:{sprint}"), text);
        }
        Request::SetGoal { sprint, goal, .. } => {
            add(format!("sprint:{sprint}"), format!("Sprint {} 目标改为：{goal}", short_day(sprint)));
        }
        Request::ChooseIssue { sprint, issue, why, .. } => {
            let mut text = format!("Sprint {} 加入 {issue}", short_day(sprint));
            if let Some(w) = why.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
                text.push_str(&format!("（{w}）"));
            }
            add(format!("sprint:{sprint}"), text);
        }
        Request::UnchooseIssue { sprint, issue, why, .. } => {
            let mut text = format!("Sprint {} 移出 {issue}", short_day(sprint));
            if let Some(w) = why.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
                text.push_str(&format!("（{w}）"));
            }
            add(format!("sprint:{sprint}"), text);
        }
        Request::EndSprint { sprint, reached, why, .. } => {
            let mut text = format!("Sprint {} 结束：{}", short_day(sprint), if *reached { "达到目标" } else { "未达到目标" });
            if let Some(w) = why.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
                text.push_str(&format!("（{w}）"));
            }
            add(format!("sprint:{sprint}"), text);
        }
        Request::CancelSprint { sprint, why, .. } => {
            add(format!("sprint:{sprint}"), format!("Sprint {} 取消（{why}）", short_day(sprint)));
        }
        Request::OpenDelivery { .. } => {
            add(format!("delivery:{}", done.id), format!("交付 {} 开始", done.id));
        }
        Request::AddToDelivery { delivery, issue } => {
            let text = format!("{issue} 加入交付 {delivery}");
            add(format!("delivery:{delivery}"), text.clone());
            add(format!("issue:{issue}"), text);
        }
        Request::TakeOutOfDelivery { delivery, issue, taken } => {
            let text = format!("{issue} 移出交付 {delivery}（{}）", taken.red);
            add(format!("delivery:{delivery}"), text.clone());
            add(format!("issue:{issue}"), text);
        }
        Request::PushDelivery { delivery, commit, .. } => {
            add(format!("delivery:{delivery}"), format!("交付 {delivery} 推送完成 {commit}"));
        }
        Request::GiveUpDelivery { delivery, why } => {
            add(format!("delivery:{delivery}"), format!("交付 {delivery} 放弃：{why}"));
        }
        Request::Clock { .. } => {
            // The clock pushes its notices in sprint::clock.
        }
        _ => {}
    }
    let _ = roles;
    let _ = user;
    Ok(())
}

/// Insert one notice row in the same transaction (16.4).
pub(crate) fn write_notice(tx: &mut Tx<'_>, notice: &Notice) -> Result<()> {
    let chan = channel_of(tx, &notice.channel, tx.now)?;
    ensure(tx, &chan)?;
    let number = tx.next_number("chat_message")?;
    tx.insert(
        "chat_message",
        json!({
            "number": number, "channel": chan.id, "root": null, "entry": null, "at": tx.now,
            "user": "server", "kind": "notice", "text": notice.text, "source": "server",
            "told": 0, "hidden": 0, "truncated": 0,
        }),
    )?;
    Ok(())
}
