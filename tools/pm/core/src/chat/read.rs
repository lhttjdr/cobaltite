//! Reading the chat: channels, messages, threads, unread, inbox and outbox (DESIGN.md, 16.2, 16.5, 16.10).

use super::*;
use crate::rows::Tx;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn parse_key(key: &str) -> Option<(char, i64)> {
    let mut chars = key.chars();
    let kind = chars.next()?;
    let rest: String = chars.collect();
    if !matches!(kind, 'm' | 'e') || rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: i64 = rest.parse().ok()?;
    (n > 0).then_some((kind, n))
}

/// A channel's effective thread-only and slow seconds, with the row if it has one.
fn settings_of(tx: &Tx<'_>, chan: &Chan) -> Result<(Option<Fields>, bool, i64)> {
    let row = tx.row("chat_channel", json!({ "id": chan.id }))?;
    let stored_t = row.as_ref().and_then(|r| r["thread_only"].as_i64()).map(|v| v == 1);
    let stored_s = row.as_ref().and_then(|r| r["slow_seconds"].as_i64());
    let thread_only = stored_t.unwrap_or(chan.closed) && chan.kind != "direct";
    let slow = stored_s.unwrap_or_else(|| limits::slow_seconds(&chan.kind));
    Ok((row, thread_only, slow))
}

pub(crate) fn effective_thread_only(tx: &Tx<'_>, chan: &Chan) -> Result<bool> {
    Ok(settings_of(tx, chan)?.1)
}

pub(crate) fn effective_slow(tx: &Tx<'_>, chan: &Chan) -> Result<i64> {
    Ok(settings_of(tx, chan)?.2)
}

fn read_row(tx: &Tx<'_>, reader: &str, channel: &str) -> Result<Option<Fields>> {
    Ok(tx.query("SELECT * FROM chat_read WHERE channel = ?1 AND user = ?2", &[&channel, &reader])?.pop())
}

/// The human wrote any message in this direct (16.2, the human in a direct of two agents).
fn human_wrote_any(tx: &Tx<'_>, channel: &str) -> Result<bool> {
    Ok(!tx.query("SELECT 1 AS x FROM chat_message WHERE channel = ?1 AND user = 'human' AND withdrawn IS NULL LIMIT 1", &[&channel])?.is_empty())
}

/// An ask of this message passed on to the human and still unanswered.
fn ask_open_to_human(tx: &Tx<'_>, msg: &Fields) -> Result<bool> {
    if msg["asks"].is_null() || msg["passed_on"].is_null() || !msg["withdrawn"].is_null() {
        return Ok(false);
    }
    let number = msg["number"].as_i64().unwrap_or(0);
    let answered = !tx.query("SELECT 1 AS x FROM chat_message d WHERE d.kind = 'decision' AND d.answers = ?1 LIMIT 1", &[&number])?.is_empty();
    Ok(!answered)
}

/// Whether a message is one the PM is owed a delivery of (16.5).
fn delivered_to(tx: &Tx<'_>, user: &str, message: i64) -> Result<bool> {
    Ok(!tx.query("SELECT 1 AS x FROM chat_delivery WHERE message = ?1 AND to_user = ?2 LIMIT 1", &[&message, &user])?.is_empty())
}

/// Whether one chat row counts unread for the reader (16.2), against the channel cursor `c`.
/// For the PM in a channel which is not its own direct only a message with a delivery to it counts (16.5).
fn chat_row_unread(tx: &Tx<'_>, reader: &str, chan: &Chan, msg: &Fields, c: i64, special_human: bool, wrote_any: bool, pm_non_direct: bool) -> Result<bool> {
    let kind = msg["kind"].as_str().unwrap_or_default();
    if !matches!(kind, "message" | "sendmessage" | "decision") || !msg["withdrawn"].is_null() {
        return Ok(false);
    }
    if effective_author(tx, msg)?.as_deref() == Some(reader) {
        return Ok(false);
    }
    let number = msg["number"].as_i64().unwrap_or(0);
    if pm_non_direct && !delivered_to(tx, reader, number)? {
        return Ok(false);
    }
    let (root, entry) = (msg["root"].as_i64(), msg["entry"].as_i64());
    if root.is_none() && entry.is_none() {
        if special_human && !(wrote_any || named_in(tx, number, reader)? || ask_open_to_human(tx, msg)?) {
            return Ok(false);
        }
        Ok(number > c)
    } else {
        let root_key = root.map_or_else(|| format!("e{}", entry.unwrap_or(0)), |n| format!("m{n}"));
        let counts = follows(tx, reader, &root_key)?
            || named_in(tx, number, reader)?
            || wrote_root(tx, root, entry, reader)?
            || (chan.kind == "direct" && !special_human);
        Ok(counts && number > thread_cursor(tx, reader, &root_key)?.0)
    }
}

/// Whether one entry mirror counts unread for the reader (16.2), against the entry cursor `e`.
fn entry_unread(tx: &Tx<'_>, reader: &str, en: &Fields, e: i64) -> Result<bool> {
    let kind = en["kind"].as_str().unwrap_or_default();
    if !matches!(kind, "comment" | "report") || !en["withdrawn"].is_null() {
        return Ok(false);
    }
    if en["user"].as_str() == Some(reader) {
        return Ok(false);
    }
    let number = en["number"].as_i64().unwrap_or(0);
    if let Some(root) = en["answers"].as_i64() {
        let key = format!("e{root}");
        let counts = follows(tx, reader, &key)? || wrote_root(tx, None, Some(root), reader)?;
        Ok(counts && number > thread_cursor(tx, reader, &key)?.1)
    } else {
        Ok(number > e)
    }
}

fn follows(tx: &Tx<'_>, reader: &str, root_key: &str) -> Result<bool> {
    let rows = tx.query("SELECT following FROM chat_thread_read WHERE root = ?1 AND user = ?2", &[&root_key, &reader])?;
    Ok(rows.first().is_some_and(|r| r["following"] == json!(1)))
}

pub(crate) fn thread_cursor(tx: &Tx<'_>, reader: &str, root_key: &str) -> Result<(i64, i64)> {
    let rows = tx.query("SELECT last_chat, last_entry FROM chat_thread_read WHERE root = ?1 AND user = ?2", &[&root_key, &reader])?;
    Ok(rows.first().map_or((0, 0), |r| (r["last_chat"].as_i64().unwrap_or(0), r["last_entry"].as_i64().unwrap_or(0))))
}

fn named_in(tx: &Tx<'_>, message: i64, reader: &str) -> Result<bool> {
    Ok(!tx.query(
        "SELECT 1 AS x FROM chat_mention m JOIN chat_message msg ON msg.number = m.message WHERE m.message = ?1 AND m.given_to = ?2 AND msg.withdrawn IS NULL LIMIT 1",
        &[&message, &reader],
    )?.is_empty())
}

fn wrote_root(tx: &Tx<'_>, root: Option<i64>, entry: Option<i64>, reader: &str) -> Result<bool> {
    if let Some(n) = root {
        if let Some(m) = tx.row("chat_message", json!({ "number": n }))? {
            return Ok(effective_author(tx, &m)?.as_deref() == Some(reader));
        }
    }
    if let Some(n) = entry {
        if let Some(e) = tx.row("entry", json!({ "number": n }))? {
            return Ok(e["user"] == json!(reader));
        }
    }
    Ok(false)
}

/// Unread of one channel for a reader: (unread, mentions_unread, muted).
pub(crate) fn unread_for(tx: &Tx<'_>, reader: &str, chan: &Chan, now: i64) -> Result<(i64, i64, bool)> {
    let _ = now;
    let Some(row) = tx.row("chat_channel", json!({ "id": chan.id }))? else {
        return Ok((0, 0, false));
    };
    let read = read_row(tx, reader, &chan.id)?;
    let muted = read.as_ref().is_some_and(|r| r["muted"] == json!(1));
    let first_chat = row["first_chat"].as_i64().unwrap_or(0);
    let first_entry = row["first_entry"].as_i64().unwrap_or(0);
    let c = read.as_ref().and_then(|r| r["last_chat"].as_i64()).unwrap_or(first_chat);
    let e = read.as_ref().and_then(|r| r["last_entry"].as_i64()).unwrap_or(first_entry);

    let mentions: i64 = tx.query(
        "SELECT count(*) AS n FROM chat_mention m JOIN chat_message msg ON msg.number = m.message WHERE msg.channel = ?1 AND m.given_to = ?2 AND m.read_at IS NULL AND msg.withdrawn IS NULL",
        &[&chan.id, &reader],
    )?.first().and_then(|r| r["n"].as_i64()).unwrap_or(0);

    let mut unread = 0_i64;
    let special_human = chan.kind == "direct" && reader == HUMAN && chan.a != HUMAN && chan.b != HUMAN;
    let wrote_any = if special_human { human_wrote_any(tx, &chan.id)? } else { false };
    let is_pm = pm_member_tx(tx).is_ok_and(|p| p == reader);
    let pm_non_direct = is_pm && !(chan.kind == "direct" && (chan.a == reader || chan.b == reader));
    for msg in tx.query("SELECT * FROM chat_message WHERE channel = ?1 ORDER BY number", &[&chan.id])? {
        if chat_row_unread(tx, reader, chan, &msg, c, special_human, wrote_any, pm_non_direct)? {
            unread += 1;
        }
    }
    if !pm_non_direct {
        if let Some(item) = &chan.item {
            for en in tx.query("SELECT * FROM entry WHERE item = ?1 ORDER BY number", &[&item])? {
                if entry_unread(tx, reader, &en, e)? {
                    unread += 1;
                }
            }
        }
    }
    Ok((if muted { 0 } else { unread }, mentions, muted))
}

/// A member's watched channel ids: open assignments, own direct rows, mentions, followed threads.
fn watched_ids(tx: &Tx<'_>, reader: &str) -> Result<BTreeSet<String>> {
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
    for row in tx.query(
        "SELECT id FROM chat_channel WHERE kind = 'direct' AND (a = ?1 OR b = ?1)",
        &[&reader],
    )? {
        ids.insert(field_text(&row, "id").to_owned());
    }
    for row in tx.query(
        "SELECT DISTINCT msg.channel FROM chat_mention m JOIN chat_message msg ON msg.number = m.message WHERE m.given_to = ?1 AND msg.channel IS NOT NULL AND msg.withdrawn IS NULL",
        &[&reader],
    )? {
        ids.insert(field_text(&row, "channel").to_owned());
    }
    for row in tx.query(
        "SELECT root FROM chat_thread_read WHERE user = ?1 AND following = 1",
        &[&reader],
    )? {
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
    if let Ok(pm) = pm_member_tx(tx) {
        if reader == pm {
            // Deliveries which the PM is owed (an ask, a mention, an answer, a reply, the user's word): never another's direct.
            for row in tx.query(
                "SELECT DISTINCT msg.channel FROM chat_delivery d JOIN chat_message msg ON msg.number = d.message WHERE d.to_user = ?1 AND msg.channel IS NOT NULL AND msg.withdrawn IS NULL",
                &[&reader],
            )? {
                let cid = field_text(&row, "channel").to_owned();
                if cid.starts_with("direct:") {
                    if let Ok(chan) = channel_of(tx, &cid, tx.now) {
                        if chan.a != reader && chan.b != reader {
                            continue;
                        }
                    }
                }
                ids.insert(cid);
            }
        }
    }
    Ok(ids)
}

/// The reader's unread total and mentions (16.2).
pub(crate) fn unread_total_(tx: &Tx<'_>, reader: &str, now: i64) -> Result<(i64, i64)> {
    let user = user_row(tx, reader)?.unwrap_or_default();
    let is_member = user["kind"] == json!("agent");
    let watched = watched_ids(tx, reader)?;
    let ids: Vec<String> = if is_member {
        watched.into_iter().collect()
    } else {
        tx.query("SELECT id FROM chat_channel ORDER BY id", &[])?.iter().map(|r| field_text(r, "id").to_owned()).collect()
    };
    let mut total = 0_i64;
    let mut mentions = 0_i64;
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id.clone()) {
            continue;
        }
        let Ok(chan) = channel_of(tx, &id, now) else { continue };
        if is_member {
            // Only non-direct channels of the watched set; a direct is watched only when it is the member's own.
            if chan.kind == "direct" && chan.a != reader && chan.b != reader {
                continue;
            }
        }
        let (u, m, muted) = unread_for(tx, reader, &chan, now)?;
        mentions += m;
        if muted {
            total += m;
        } else {
            total += u;
        }
    }
    Ok((total, mentions))
}

/// The channel's title and the pair list for a reader.
fn titles(tx: &Tx<'_>, chan: &Chan, reader: &str) -> Result<(String, Vec<Named>, Option<String>)> {
    let item_title = |id: &str| -> Result<String> {
        Ok(tx.row("item", json!({ "id": id }))?.map_or_else(String::new, |i| field_text(&i, "title").to_owned()))
    };
    let short_day = |day: &str| day.get(5..).unwrap_or(day).to_owned();
    match chan.kind.as_str() {
        "sprint" => {
            let day = chan.item.clone().unwrap_or_default();
            let title = match chan.goal.as_deref().filter(|g| !g.trim().is_empty()) {
                Some(goal) => format!("Sprint {} · 目标：{goal}", short_day(&day)),
                None => format!("Sprint {}", short_day(&day)),
            };
            Ok((title, Vec::new(), None))
        }
        "delivery" => {
            let id = chan.item.clone().unwrap_or_default();
            Ok((format!("{id} 交付：{}", item_title(&id)?), Vec::new(), Some("交付".into())))
        }
        "issue" => {
            let id = chan.item.clone().unwrap_or_default();
            Ok((format!("{id} {}", item_title(&id)?), Vec::new(), Some("事项".into())))
        }
        "task" => {
            let id = chan.item.clone().unwrap_or_default();
            let kind = kind_label_of(tx, &id)?;
            Ok((format!("{id} {kind}：{}", item_title(&id)?), Vec::new(), Some("任务".into())))
        }
        _ => {
            let (a, b) = (chan.a.clone(), chan.b.clone());
            let name_of = |id: &str| -> Result<String> {
                let u = user_row(tx, id)?.unwrap_or_default();
                let name = field_text(&u, "name").to_owned();
                if u["kind"] == json!("agent") {
                    let label = role_label(tx.connection(), field_text(&u, "role"))?;
                    Ok(format!("{name} {label}"))
                } else if id == HUMAN {
                    Ok(if reader == HUMAN { "您".into() } else { name })
                } else {
                    Ok(name)
                }
            };
            let mut with = Vec::new();
            for id in [&a, &b] {
                with.push(Named { id: id.clone(), label: user_row(tx, id)?.map_or_else(|| id.clone(), |u| field_text(&u, "name").to_owned()) });
            }
            let title = if reader == HUMAN && a != HUMAN && b != HUMAN {
                let (na, nb) = (name_of(&a)?, name_of(&b)?);
                format!("{na}、{nb}")
            } else if reader == a {
                name_of(&b)?
            } else {
                name_of(&a)?
            };
            Ok((title, with, None))
        }
    }
}

pub(crate) fn channel_view(tx: &Tx<'_>, reader: &str, chan: &Chan, now: i64) -> Result<ChatChannel> {
    let (title, with, subtitle) = titles(tx, chan, reader)?;
    let (_, thread_only, _) = settings_of(tx, chan)?;
    let (unread, mentions_unread, muted) = unread_for(tx, reader, chan, now)?;
    let state_label = match &chan.state {
        Some(s) => Some(state_label(tx, s)?),
        None => None,
    };
    let last = latest_of(tx, chan)?;
    Ok(ChatChannel {
        id: chan.id.clone(),
        kind: chan.kind.clone(),
        title,
        subtitle,
        item: chan.item.clone(),
        r#with: with,
        state: chan.state.clone(),
        state_label,
        closed: chan.closed,
        thread_only,
        muted,
        unread,
        mentions_unread,
        last,
    })
}

fn latest_of(tx: &Tx<'_>, chan: &Chan) -> Result<Option<ChatLast>> {
    let mut best: Option<(i64, i64, ChatLast)> = None; // at, order, value
    for msg in tx.query("SELECT * FROM chat_message WHERE channel = ?1 AND root IS NULL AND entry IS NULL AND withdrawn IS NULL", &[&chan.id])? {
        let at = msg["at"].as_i64().unwrap_or(0);
        let n = msg["number"].as_i64().unwrap_or(0);
        let author = author(tx, msg["user"].as_str(), msg["agent"].as_str(), msg["run"].as_str())?;
        let text = field_text(&msg, "text");
        let item = ChatLast { key: format!("m{n}"), at, author, text: first_120(&text) };
        if best.as_ref().is_none_or(|(b_at, _, _)| (at, 1) >= (*b_at, 1)) {
            best = Some((at, n, item));
        }
    }
    if let Some(item_id) = &chan.item {
        for e in tx.query("SELECT * FROM entry WHERE item = ?1 AND answers IS NULL AND withdrawn IS NULL", &[&item_id])? {
            let at = e["at"].as_i64().unwrap_or(0);
            let n = e["number"].as_i64().unwrap_or(0);
            let author = entry_author(tx, &e)?;
            let text = field_text(&e, "text");
            let item = ChatLast { key: format!("e{n}"), at, author, text: first_120(&text) };
            if best.as_ref().is_none_or(|(b_at, _, _)| at >= *b_at) {
                best = Some((at, 0, item));
            }
        }
    }
    Ok(best.map(|(_, _, v)| v))
}

pub(crate) fn first_120(text: &str) -> String {
    let trimmed = text.trim();
    let mut s: String = trimmed.chars().take(120).collect();
    if trimmed.chars().count() > 120 {
        s.push('…');
    }
    s
}

pub(crate) fn first_line_80(text: &str) -> String {
    let line = text.lines().next().unwrap_or("");
    line.chars().take(80).collect()
}

fn entry_author(tx: &Tx<'_>, e: &Fields) -> Result<Author> {
    match e["user"].as_str() {
        Some(id) => match user_row(tx, id)? {
            Some(u) => author_of_row(tx, &u),
            None => Ok(Author { kind: "agent".into(), id: id.into(), name: id.into(), role: None }),
        },
        None => Ok(Author { kind: "agent".into(), id: String::new(), name: String::new(), role: None }),
    }
}

fn entry_file(tx: &Tx<'_>, e: &Fields) -> Result<Option<String>> {
    let has = !tx.query("SELECT 1 AS x FROM pragma_table_info('entry') WHERE name = 'file'", &[])?.is_empty();
    if has {
        if let Some(n) = e["file"].as_i64() {
            return Ok(Some(format!("D{n:04}")));
        }
    }
    Ok(None)
}

fn ask_view(tx: &Tx<'_>, msg: &Fields) -> Result<Option<AskView>> {
    let Some(asks) = msg["asks"].as_str() else { return Ok(None) };
    let v: Value = serde_json::from_str(asks).unwrap_or_else(|_| json!({}));
    let options: Vec<String> = v["options"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let recommend = v["recommend"].as_str().filter(|r| !r.is_empty()).map(str::to_owned);
    let number = msg["number"].as_i64().unwrap_or(0);
    let decision = tx.query("SELECT * FROM chat_message WHERE kind = 'decision' AND answers = ?1 AND withdrawn IS NULL ORDER BY number LIMIT 1", &[&number])?.pop();
    let state = if !msg["withdrawn"].is_null() {
        "withdrawn".to_owned()
    } else if let Some(d) = &decision {
        let _ = d;
        "answered".to_owned()
    } else if msg["passed_on"].is_null() {
        "asked".to_owned()
    } else {
        "open".to_owned()
    };
    let passed_on = !msg["passed_on"].is_null();
    let (answer, chosen, chosen_text) = match decision {
        Some(d) => (
            Some(format!("m{}", d["number"].as_i64().unwrap_or(0))),
            d["option"].as_i64(),
            d["option"].as_i64().map(|i| options.get(i as usize).cloned().unwrap_or_default()).or_else(|| if d["option"].is_null() { Some(field_text(&d, "text").to_owned()) } else { None }),
        ),
        None => (None, None, None),
    };
    Ok(Some(AskView { options, recommend, passed_on, state, answer, chosen, chosen_text }))
}

pub(crate) fn replies_view(tx: &Tx<'_>, reader: &str, root_key: &str, chan: &Chan, now: i64) -> Result<Replies> {
    let Some((k, n)) = parse_key(root_key) else { return Ok(Replies::default()) };
    let mut replies: Vec<(i64, i64, Fields, bool)> = Vec::new();
    if k == 'm' {
        for m in tx.query("SELECT * FROM chat_message WHERE root = ?1 ORDER BY number", &[&n])? {
            replies.push((m["at"].as_i64().unwrap_or(0), m["number"].as_i64().unwrap_or(0), m.clone(), true));
        }
    } else {
        for m in tx.query("SELECT * FROM chat_message WHERE entry = ?1 ORDER BY number", &[&n])? {
            replies.push((m["at"].as_i64().unwrap_or(0), m["number"].as_i64().unwrap_or(0), m.clone(), true));
        }
        for e in tx.query("SELECT * FROM entry WHERE answers = ?1 ORDER BY number", &[&n])? {
            replies.push((e["at"].as_i64().unwrap_or(0), e["number"].as_i64().unwrap_or(0), e.clone(), false));
        }
    }
    replies.sort_by_key(|(at, num, _, _)| (*at, *num));
    let count = replies.len() as i64;
    let last = replies.last();
    let last_at = last.map(|r| r.0);
    let last_author = match last {
        Some((_, _, row, true)) => Some(author(tx, row["user"].as_str(), row["agent"].as_str(), row["run"].as_str())?),
        Some((_, _, row, false)) => Some(entry_author(tx, row)?),
        None => None,
    };
    let following = follows(tx, reader, root_key)?;
    let (last_chat, last_entry) = thread_cursor(tx, reader, root_key)?;
    let (root_msg, root_entry) = if k == 'm' { (Some(n), None) } else { (None, Some(n)) };
    let special_human = chan.kind == "direct" && reader == HUMAN && chan.a != HUMAN && chan.b != HUMAN;
    let mut unread = 0_i64;
    for (_, _, row, is_chat) in &replies {
        if !row["withdrawn"].is_null() {
            continue;
        }
        if *is_chat {
            if effective_author(tx, row)?.as_deref() == Some(reader) {
                continue;
            }
            let number = row["number"].as_i64().unwrap_or(0);
            let counts = following
                || named_in(tx, number, reader)?
                || wrote_root(tx, root_msg, root_entry, reader)?
                || (chan.kind == "direct" && !special_human);
            if counts && number > last_chat {
                unread += 1;
            }
        } else {
            if row["user"].as_str() == Some(reader) {
                continue;
            }
            let number = row["number"].as_i64().unwrap_or(0);
            let counts = following || wrote_root(tx, None, root_entry, reader)?;
            if counts && number > last_entry {
                unread += 1;
            }
        }
    }
    let _ = now;
    Ok(Replies { count, last_at, last_author, unread, following })
}

pub(crate) fn view_chat_row(tx: &Tx<'_>, reader: &str, msg: &Fields, chan: &Chan, now: i64) -> Result<ChatMessage> {
    let number = msg["number"].as_i64().unwrap_or(0);
    let (root, entry) = (msg["root"].as_i64(), msg["entry"].as_i64());
    let root_key = root.map(|n| format!("m{n}")).or_else(|| entry.map(|n| format!("e{n}")));
    let replies = if root_key.is_none() {
        replies_view(tx, reader, &format!("m{number}"), chan, now)?
    } else {
        Replies::default()
    };
    let ask = ask_view(tx, msg)?;
    let answers = if msg["kind"] == json!("decision") {
        msg["answers"].as_i64().map(|n| format!("m{n}"))
    } else {
        None
    };
    Ok(ChatMessage {
        key: format!("m{number}"),
        number: Some(number),
        entry: None,
        channel: chan.id.clone(),
        root: root_key,
        at: msg["at"].as_i64().unwrap_or(0),
        author: author(tx, msg["user"].as_str(), msg["agent"].as_str(), msg["run"].as_str())?,
        kind: field_text(msg, "kind").to_owned(),
        text: field_text(msg, "text").to_owned(),
        source: field_text(msg, "source").to_owned(),
        file: None,
        to_label: msg["to_label"].as_str().map(str::to_owned),
        edited: msg["edited"].as_i64(),
        withdrawn: msg["withdrawn"].as_i64(),
        truncated: msg["truncated"] == json!(1),
        hidden: msg["hidden"].as_i64().unwrap_or(0),
        replies,
        ask,
        answers,
        option: msg["option"].as_i64(),
        told: msg["told"] == json!(1),
        version: msg["version"].as_i64().unwrap_or(1),
    })
}

pub(crate) fn view_entry(tx: &Tx<'_>, reader: &str, e: &Fields, chan: &Chan, now: i64) -> Result<ChatMessage> {
    let number = e["number"].as_i64().unwrap_or(0);
    let answers = e["answers"].as_i64();
    let root_key = answers.map(|n| format!("e{n}"));
    let replies = if root_key.is_none() {
        replies_view(tx, reader, &format!("e{number}"), chan, now)?
    } else {
        Replies::default()
    };
    Ok(ChatMessage {
        key: format!("e{number}"),
        number: None,
        entry: Some(number),
        channel: chan.id.clone(),
        root: root_key,
        at: e["at"].as_i64().unwrap_or(0),
        author: entry_author(tx, e)?,
        kind: field_text(e, "kind").to_owned(),
        text: field_text(e, "text").to_owned(),
        source: "entry".into(),
        file: entry_file(tx, e)?,
        to_label: None,
        edited: e["edited"].as_i64(),
        withdrawn: e["withdrawn"].as_i64(),
        truncated: false,
        hidden: 0,
        replies,
        ask: None,
        answers: answers.map(|n| format!("e{n}")),
        option: None,
        told: false,
        version: e["version"].as_i64().unwrap_or(1),
    })
}

struct Item {
    at: i64,
    kind: u8,
    number: i64,
    row: Fields,
}

fn channel_items(tx: &Tx<'_>, chan: &Chan) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    for msg in tx.query("SELECT * FROM chat_message WHERE channel = ?1 AND root IS NULL AND entry IS NULL ORDER BY number", &[&chan.id])? {
        items.push(Item { at: msg["at"].as_i64().unwrap_or(0), kind: 1, number: msg["number"].as_i64().unwrap_or(0), row: msg });
    }
    if let Some(item) = &chan.item {
        for e in tx.query("SELECT * FROM entry WHERE item = ?1 AND answers IS NULL ORDER BY number", &[&item])? {
            items.push(Item { at: e["at"].as_i64().unwrap_or(0), kind: 0, number: e["number"].as_i64().unwrap_or(0), row: e });
        }
    }
    items.sort_by_key(|i| (i.at, i.kind, i.number));
    Ok(items)
}

pub(crate) fn cursor_of(tx: &Tx<'_>, chan: &Chan) -> Result<Cursor> {
    let chat = tx.query("SELECT coalesce(max(number), 0) AS n FROM chat_message WHERE channel = ?1", &[&chan.id])?
        .first().and_then(|r| r["n"].as_i64()).unwrap_or(0);
    let entry = match &chan.item {
        Some(item) => tx.query("SELECT coalesce(max(number), 0) AS n FROM entry WHERE item = ?1", &[item])?
            .first().and_then(|r| r["n"].as_i64()).unwrap_or(0),
        None => 0,
    };
    Ok(Cursor { chat, entry })
}

pub(crate) fn messages_page(
    tx: &Tx<'_>,
    reader: &str,
    chan: &Chan,
    after_chat: Option<i64>,
    after_entry: Option<i64>,
    before_chat: Option<i64>,
    before_entry: Option<i64>,
    limit: i64,
    now: i64,
) -> Result<(Vec<ChatMessage>, Cursor, bool)> {
    let limit = limit.clamp(1, 200) as usize;
    let after = after_chat.is_some() || after_entry.is_some();
    let before = before_chat.is_some() || before_entry.is_some();
    let mut items = channel_items(tx, chan)?;
    if after {
        // A poll reads only the kinds whose cursor it names.
        items.retain(|i| if i.kind == 1 { after_chat.is_some_and(|c| i.number > c) } else { after_entry.is_some_and(|e| i.number > e) });
    } else if before {
        items.retain(|i| if i.kind == 1 { before_chat.is_some_and(|c| i.number < c) } else { before_entry.is_some_and(|e| i.number < e) });
    }
    let mut more = false;
    let cursor;
    if after {
        // A poll: the oldest new ones first, at most `limit`; the cursor stops at the last one returned so nothing is skipped.
        if items.len() > limit {
            more = true;
            items.truncate(limit);
        }
        let mut chat_max = after_chat.unwrap_or(0);
        let mut entry_max = after_entry.unwrap_or(0);
        for i in &items {
            if i.kind == 1 {
                chat_max = chat_max.max(i.number);
            } else {
                entry_max = entry_max.max(i.number);
            }
        }
        cursor = Cursor { chat: chat_max, entry: entry_max };
    } else {
        if items.len() > limit {
            more = true;
            let start = items.len() - limit;
            items = items.split_off(start);
        }
        cursor = cursor_of(tx, chan)?;
    }
    let mut messages = Vec::new();
    for item in &items {
        if item.kind == 1 {
            messages.push(view_chat_row(tx, reader, &item.row, chan, now)?);
        } else {
            messages.push(view_entry(tx, reader, &item.row, chan, now)?);
        }
    }
    Ok((messages, cursor, more))
}

pub(crate) fn thread_of(tx: &Tx<'_>, reader: &str, root_key: &str, now: i64) -> Result<(Chan, ChatMessage, Vec<ChatMessage>, Cursor)> {
    let asked = root_key.to_owned();
    let (k, n) = parse_key(&asked).ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {asked}.")))?;
    let (chan_id, root_msg, root_entry) = if k == 'm' {
        let msg = tx.row("chat_message", json!({ "number": n }))?.ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {asked}.")))?;
        // A reply key shows the thread of its root.
        let real = root_key_of(&msg);
        if real != asked {
            return thread_of(tx, reader, &real, now);
        }
        let Some(cid) = msg["channel"].as_str().map(str::to_owned) else {
            return Err(bad_req(format!("{asked} is not in a channel: pm chat move {asked} <channel> first.")));
        };
        (cid, Some(msg), None)
    } else {
        let e = tx.row("entry", json!({ "number": n }))?.ok_or_else(|| Refusal::new(Code::NotFound, format!("There is no message {asked}.")))?;
        if let Some(r) = e["answers"].as_i64() {
            let key = format!("e{r}");
            if key != asked {
                return thread_of(tx, reader, &key, now);
            }
        }
        let item = field_text(&e, "item").to_owned();
        let item_row = tx.row("item", json!({ "id": item }))?.ok_or_else(|| bad_req(format!("{asked} is not in a channel.")))?;
        let cid = item_channel_of_item_kind(&item_row).ok_or_else(|| bad_req(format!("{asked} is not in a channel.")))?;
        (cid, None, Some(e))
    };
    let chan = channel_of(tx, &chan_id, now)?;
    let root = if let Some(msg) = root_msg {
        view_chat_row(tx, reader, &msg, &chan, now)?
    } else if let Some(e) = root_entry {
        view_entry(tx, reader, &e, &chan, now)?
    } else {
        unreachable!()
    };
    let mut rows: Vec<(i64, i64, ChatMessage)> = Vec::new();
    if k == 'm' {
        for m in tx.query("SELECT * FROM chat_message WHERE root = ?1 ORDER BY number", &[&n])? {
            let v = view_chat_row(tx, reader, &m, &chan, now)?;
            rows.push((v.at, v.number.unwrap_or(0), v));
        }
    } else {
        for m in tx.query("SELECT * FROM chat_message WHERE entry = ?1 ORDER BY number", &[&n])? {
            let v = view_chat_row(tx, reader, &m, &chan, now)?;
            rows.push((v.at, v.number.unwrap_or(0), v));
        }
        for e in tx.query("SELECT * FROM entry WHERE answers = ?1 ORDER BY number", &[&n])? {
            let v = view_entry(tx, reader, &e, &chan, now)?;
            rows.push((v.at, v.entry.unwrap_or(0), v));
        }
    }
    rows.sort_by_key(|(at, num, _)| (*at, *num));
    let replies: Vec<ChatMessage> = rows.into_iter().map(|(_, _, v)| v).collect();
    let mut chat_max = if k == 'm' { n } else { 0 };
    let mut entry_max = if k == 'e' { n } else { 0 };
    for r in &replies {
        if let Some(c) = r.number {
            chat_max = chat_max.max(c);
        }
        if let Some(e) = r.entry {
            entry_max = entry_max.max(e);
        }
    }
    Ok((chan, root, replies, Cursor { chat: chat_max, entry: entry_max }))
}

fn root_key_of(msg: &Fields) -> String {
    if let Some(r) = msg["root"].as_i64() {
        format!("m{r}")
    } else if let Some(e) = msg["entry"].as_i64() {
        format!("e{e}")
    } else {
        format!("m{}", msg["number"].as_i64().unwrap_or(0))
    }
}

fn open_assignment_matches(tx: &Tx<'_>, issue: &str, q: &str) -> Result<bool> {
    let like = format!("%{}%", q.to_lowercase());
    let rows = tx.query(
        "SELECT 1 AS x FROM assignment a JOIN item t ON t.id = a.task JOIN user u ON u.id = a.user
         LEFT JOIN role r ON r.name = u.role
         WHERE a.until IS NULL AND (t.id = ?1 OR t.parent = ?1)
           AND (lower(u.id) LIKE ?2 OR lower(u.name) LIKE ?2 OR lower(coalesce(r.label, '')) LIKE ?2 OR lower(coalesce(r.name, '')) LIKE ?2)
         LIMIT 1",
        &[&issue, &like],
    )?;
    Ok(!rows.is_empty())
}

fn ask_waiting(tx: &Tx<'_>, chan_id: &str, human: bool) -> Result<bool> {
    let rows = if human {
        tx.query(
            "SELECT 1 AS x FROM chat_message m WHERE m.channel = ?1 AND m.asks IS NOT NULL AND m.passed_on IS NOT NULL AND m.withdrawn IS NULL AND m.kind = 'message' AND NOT EXISTS (SELECT 1 FROM chat_message d WHERE d.kind = 'decision' AND d.answers = m.number) LIMIT 1",
            &[&chan_id],
        )?
    } else {
        tx.query(
            "SELECT 1 AS x FROM chat_message m WHERE m.channel = ?1 AND m.asks IS NOT NULL AND m.passed_on IS NULL AND m.withdrawn IS NULL AND m.kind = 'message' AND NOT EXISTS (SELECT 1 FROM chat_message d WHERE d.kind = 'decision' AND d.answers = m.number) LIMIT 1",
            &[&chan_id],
        )?
    };
    Ok(!rows.is_empty())
}

fn recent_chat(tx: &Tx<'_>, issue: &str, now: i64) -> Result<bool> {
    let since = now - 24 * 3600;
    let rows = tx.query(
        "SELECT 1 AS x FROM chat_message WHERE at >= ?2 AND (channel = ?1 OR channel IN (SELECT 'task:' || id FROM item WHERE parent = ?3)) LIMIT 1",
        &[&format!("issue:{issue}"), &since, &issue],
    )?;
    Ok(!rows.is_empty())
}

fn in_running_sprint(tx: &Tx<'_>, issue: &str) -> Result<bool> {
    let Some(day) = crate::sprint::running(tx)? else { return Ok(false) };
    let rows = tx.query(
        "SELECT 1 AS x FROM sprint_issue WHERE sprint = ?1 AND issue = ?2 AND outcome IS NULL LIMIT 1",
        &[&day, &issue],
    )?;
    if !rows.is_empty() {
        return Ok(true);
    }
    let row = tx.row("issue", json!({ "item": issue }))?;
    Ok(row.is_some_and(|r| r["sprint"] == json!(day)))
}

pub(crate) struct ChannelList {
    pub me: Named,
    pub unread_total: i64,
    pub more: bool,
    pub direct: Vec<ChatChannel>,
    pub sprint: Vec<ChatChannel>,
    pub delivery: Vec<ChatChannel>,
    pub issues: Vec<IssueChannel>,
}

pub(crate) fn channel_list(tx: &Tx<'_>, reader: &str, q: Option<&str>, all: bool, now: i64) -> Result<ChannelList> {
    let user = user_row(tx, reader)?.unwrap_or_default();
    let is_human = user["kind"] == json!("human");
    let pm = pm_member_tx(tx)?;
    let is_pm = reader == pm;
    let me = Named {
        id: reader.into(),
        label: if is_human { "您".into() } else { field_text(&user, "name").to_owned() },
    };
    let (total, _mentions) = unread_total_(tx, reader, now)?;
    let q_trim = q.map(str::trim).filter(|s| !s.is_empty());
    let q_low = q_trim.map(str::to_lowercase);

    // Direct messages
    let mut directs: Vec<ChatChannel> = Vec::new();
    let mut direct_ids: Vec<String> = Vec::new();
    if is_human && !is_pm {
        let id = format!("direct:{}:{}", if HUMAN < pm.as_str() { HUMAN.to_owned() } else { pm.clone() }, if HUMAN < pm.as_str() { pm.clone() } else { HUMAN.to_owned() });
        direct_ids.push(id);
    }
    let mut rows = tx.query("SELECT id FROM chat_channel WHERE kind = 'direct' ORDER BY id", &[])?;
    rows.sort_by_key(|r| {
        let id = field_text(r, "id").to_owned();
        let at = tx.query("SELECT coalesce(max(at), 0) AS a FROM chat_message WHERE channel = ?1", &[&id]).ok().and_then(|v| v.first().and_then(|x| x["a"].as_i64())).unwrap_or(0);
        std::cmp::Reverse(at)
    });
    for r in rows {
        let id = field_text(&r, "id").to_owned();
        let chan = match channel_of(tx, &id, now) { Ok(c) => c, Err(_) => continue };
        if !is_human && chan.a != reader && chan.b != reader {
            continue;
        }
        if !direct_ids.contains(&id) {
            direct_ids.push(id);
        }
    }
    for id in direct_ids {
        let chan = match channel_of(tx, &id, now) { Ok(c) => c, Err(_) => continue };
        let view = channel_view(tx, reader, &chan, now)?;
        if let Some(q) = &q_low {
            let matches = chan.a.to_lowercase().contains(q) || chan.b.to_lowercase().contains(q) || view.r#with.iter().any(|n| {
                n.id.to_lowercase().contains(q) || n.label.to_lowercase().contains(q) || {
                    user_row(tx, &n.id).ok().flatten().and_then(|u| u["role"].as_str().map(str::to_owned)).map(|role| role.to_lowercase().contains(q) || role_label(tx.connection(), &role).ok().is_some_and(|l| l.to_lowercase().contains(q))).unwrap_or(false)
                }
            });
            if !matches {
                continue;
            }
        }
        directs.push(view);
    }

    // Sprints
    let today = crate::sprint::day_of(tx, now)?;
    let tomorrow = tx.query("SELECT date(?1, 'unixepoch', 'localtime', '-9 hours', '+1 day') AS d", &[&now])?.first().and_then(|r| r["d"].as_str().map(str::to_owned)).unwrap_or_default();
    let cut = tx.query("SELECT date(?1, '-7 day') AS d", &[&today])?.first().and_then(|r| r["d"].as_str().map(str::to_owned)).unwrap_or_default();
    let mut sprint_ids: Vec<(i64, String)> = Vec::new();
    let mut seen_sprint = BTreeSet::new();
    let sprint_rows = tx.query("SELECT i.id, i.state FROM item i WHERE i.kind = 'sprint' ORDER BY i.id", &[])?;
    for r in &sprint_rows {
        let id = field_text(r, "id").to_owned();
        let state = field_text(r, "state");
        let day = id.clone();
        let order = match state {
            "active" => (0, id.clone()),
            "planned" => (1, id.clone()),
            "closed" | "cancelled" if day >= cut => (2, id.clone()),
            _ => continue,
        };
        sprint_ids.push((order.0, id.clone()));
        seen_sprint.insert(id);
    }
    for day in [today.clone(), tomorrow.clone()] {
        if !day.is_empty() && !seen_sprint.contains(&day) {
            sprint_ids.push((if day == today { 0 } else { 1 }, day.clone()));
            seen_sprint.insert(day);
        }
    }
    sprint_ids.sort_by(|a, b| {
        a.0.cmp(&b.0).then_with(|| if a.0 == 2 { b.1.cmp(&a.1) } else { a.1.cmp(&b.1) })
    });
    let mut sprint = Vec::new();
    for (_, day) in sprint_ids {
        let id = format!("sprint:{day}");
        if let Ok(chan) = channel_of(tx, &id, now) {
            sprint.push(channel_view(tx, reader, &chan, now)?);
        }
    }

    // Deliveries
    let mut delivery = Vec::new();
    let mut dels = tx.query("SELECT i.id, i.state FROM item i WHERE i.kind = 'delivery' ORDER BY i.id", &[])?;
    let since = now - 7 * 86400;
    dels.retain(|r| {
        let id = field_text(r, "id");
        let state = field_text(r, "state");
        if state == "open" {
            return true;
        }
        let pushed = tx.row("delivery", json!({ "item": id })).ok().flatten().and_then(|d| d["pushed"].as_i64().or_else(|| d["opened"].as_i64()));
        pushed.is_some_and(|p| p >= since)
    });
    dels.sort_by_key(|r| {
        let id = field_text(r, "id").to_owned();
        let state = field_text(r, "state").to_owned();
        let pushed = tx.row("delivery", json!({ "item": id })).ok().flatten().and_then(|d| d["pushed"].as_i64()).unwrap_or(0);
        (if state == "open" { 0 } else { 1 }, if state == "open" { id } else { format!("{:020}", i64::MAX - pushed) })
    });
    for r in dels {
        let id = format!("delivery:{}", field_text(&r, "id"));
        if let Ok(chan) = channel_of(tx, &id, now) {
            delivery.push(channel_view(tx, reader, &chan, now)?);
        }
    }

    // Issues
    let mut issues_rows = tx.query("SELECT id, state FROM item WHERE kind = 'issue' ORDER BY id", &[])?;
    struct Ranked { key: (u8, String), view: IssueChannel }
    let mut ranked: Vec<Ranked> = Vec::new();
    let rank = |tx: &Tx<'_>, id: &str, state: &str| -> Result<Option<(u8, String)>> {
        if let Some(q) = &q_low {
            let title = tx.row("item", json!({ "id": id }))?.map_or_else(String::new, |i| field_text(&i, "title").to_owned());
            let matches = id.to_lowercase().contains(q) || title.to_lowercase().contains(q) || open_assignment_matches(tx, id, q)?;
            if !matches {
                return Ok(None);
            }
        } else if matches!(state, "done" | "dropped") {
            // Only ?q searches open and closed issues; the list with all=1 still lists open ones only (16.2).
            return Ok(None);
        }
        let chan_id = format!("issue:{id}");
        let chan = channel_of(tx, &chan_id, now)?;
        let mut has_mention = false;
        let mut has_unread = false;
        let issue_view = channel_view(tx, reader, &chan, now)?;
        if issue_view.mentions_unread > 0 { has_mention = true; }
        if issue_view.unread > 0 { has_unread = true; }
        if is_pm && ask_waiting(tx, &chan_id, false)? { has_mention = true; }
        if is_human && ask_waiting(tx, &chan_id, true)? { has_mention = true; }
        let mut tasks = Vec::new();
        for t in tx.query("SELECT id FROM item WHERE parent = ?1 AND kind = 'task' ORDER BY position", &[&id])? {
            let tid = field_text(&t, "id");
            let cid = format!("task:{tid}");
            if let Ok(tc) = channel_of(tx, &cid, now) {
                let tv = channel_view(tx, reader, &tc, now)?;
                if tv.mentions_unread > 0 { has_mention = true; }
                if tv.unread > 0 { has_unread = true; }
                if is_pm && ask_waiting(tx, &cid, false)? { has_mention = true; }
                if is_human && ask_waiting(tx, &cid, true)? { has_mention = true; }
                tasks.push(tv);
            }
        }
        let bucket = if has_mention {
            0
        } else if has_unread {
            1
        } else if in_running_sprint(tx, id)? {
            2
        } else if matches!(state, "doing" | "blocked" | "merge-queue") || recent_chat(tx, id, now)? {
            3
        } else if q_low.is_some() || all {
            4
        } else {
            return Ok(None);
        };
        Ok(Some((bucket, id.to_owned())))
    };
    issues_rows.sort_by_key(|r| {
        let id = field_text(r, "id").to_owned();
        (id.len(), id)
    });
    for r in &issues_rows {
        let id = field_text(r, "id").to_owned();
        let state = field_text(r, "state").to_owned();
        let Some(key) = rank(tx, &id, &state)? else { continue };
        let chan_id = format!("issue:{id}");
        let chan = channel_of(tx, &chan_id, now)?;
        let channel = channel_view(tx, reader, &chan, now)?;
        let mut tasks = Vec::new();
        for t in tx.query("SELECT id FROM item WHERE parent = ?1 AND kind = 'task' ORDER BY position", &[&id])? {
            let tid = field_text(&t, "id");
            if let Ok(tc) = channel_of(tx, &format!("task:{tid}"), now) {
                tasks.push(channel_view(tx, reader, &tc, now)?);
            }
        }
        ranked.push(Ranked { key, view: IssueChannel { channel, tasks } });
    }
    ranked.sort_by(|a, b| a.key.cmp(&b.key));
    let more = ranked.len() > 50;
    ranked.truncate(50);
    Ok(ChannelList {
        me,
        unread_total: total,
        more,
        direct: directs,
        sprint,
        delivery,
        issues: ranked.into_iter().map(|r| r.view).collect(),
    })
}

pub(crate) struct UnreadView {
    pub total: i64,
    pub mentions: i64,
    pub channels: Vec<UnreadChannel>,
}

pub(crate) fn unread_view(tx: &Tx<'_>, reader: &str, now: i64) -> Result<UnreadView> {
    let user = user_row(tx, reader)?.unwrap_or_default();
    let is_member = user["kind"] == json!("agent");
    let watched = watched_ids(tx, reader)?;
    let ids: Vec<String> = if is_member {
        // A member token's unread takes only from the watched set (16.2, 16.5).
        watched.into_iter().collect()
    } else {
        tx.query("SELECT id FROM chat_channel ORDER BY id", &[])?.iter().map(|r| field_text(r, "id").to_owned()).collect()
    };
    let mut seen = BTreeSet::new();
    let mut channels = Vec::new();
    let mut total = 0_i64;
    let mut mentions = 0_i64;
    for id in ids {
        if !seen.insert(id.clone()) {
            continue;
        }
        let Ok(chan) = channel_of(tx, &id, now) else { continue };
        if is_member && chan.kind == "direct" && chan.a != reader && chan.b != reader {
            continue;
        }
        let (u, m, muted) = unread_for(tx, reader, &chan, now)?;
        if u == 0 && m == 0 {
            continue;
        }
        mentions += m;
        if muted { total += m } else { total += u }
        channels.push(UnreadChannel { id, unread: u, mentions_unread: m });
    }
    Ok(UnreadView { total, mentions, channels })
}

pub(crate) fn inbox_view(tx: &Tx<'_>, reader: &str, all: bool, now: i64) -> Result<(Vec<ChatMessage>, i64, bool)> {
    let watched = watched_ids(tx, reader)?;
    let mut found: Vec<(i64, i64, ChatMessage)> = Vec::new();
    for id in &watched {
        let Ok(chan) = channel_of(tx, id, now) else { continue };
        if chan.kind == "direct" && reader != HUMAN && chan.a != reader && chan.b != reader {
            continue;
        }
        let Some(row) = tx.row("chat_channel", json!({ "id": chan.id }))? else { continue };
        let read = read_row(tx, reader, &chan.id)?;
        let first_chat = row["first_chat"].as_i64().unwrap_or(0);
        let first_entry = row["first_entry"].as_i64().unwrap_or(0);
        let c = read.as_ref().and_then(|r| r["last_chat"].as_i64()).unwrap_or(first_chat);
        let e = read.as_ref().and_then(|r| r["last_entry"].as_i64()).unwrap_or(first_entry);
        let special_human = chan.kind == "direct" && reader == HUMAN && chan.a != HUMAN && chan.b != HUMAN;
        let wrote_any = if special_human { human_wrote_any(tx, &chan.id)? } else { false };
        let is_pm = pm_member_tx(tx).is_ok_and(|p| p == reader);
        let pm_non_direct = is_pm && !(chan.kind == "direct" && (chan.a == reader || chan.b == reader));
        for msg in tx.query("SELECT * FROM chat_message WHERE channel = ?1 ORDER BY number", &[&chan.id])? {
            if chat_row_unread(tx, reader, &chan, &msg, c, special_human, wrote_any, pm_non_direct)? {
                let n = msg["number"].as_i64().unwrap_or(0);
                let v = view_chat_row(tx, reader, &msg, &chan, now)?;
                found.push((v.at, n, v));
            }
        }
        if !pm_non_direct {
            if let Some(item) = &chan.item {
                for en in tx.query("SELECT * FROM entry WHERE item = ?1 ORDER BY number", &[&item])? {
                    if entry_unread(tx, reader, &en, e)? {
                        let number = en["number"].as_i64().unwrap_or(0);
                        let v = view_entry(tx, reader, &en, &chan, now)?;
                        found.push((v.at, number, v));
                    }
                }
            }
        }
    }
    found.sort_by_key(|(at, num, _)| (*at, *num));
    let count = found.len() as i64;
    let take = if all { found.len() } else { found.len().min(8) };
    let more = count > take as i64;
    let messages: Vec<ChatMessage> = found.into_iter().take(take).map(|(_, _, v)| v).collect();
    Ok((messages, count, more))
}

pub(crate) fn delivery_item(tx: &Tx<'_>, row: &Fields) -> Result<DeliveryItem> {
    let n = row["message"].as_i64().unwrap_or(0);
    let msg = tx.row("chat_message", json!({ "number": n }))?.unwrap_or_default();
    let author = author(tx, msg["user"].as_str(), msg["agent"].as_str(), msg["run"].as_str())?;
    Ok(DeliveryItem {
        key: format!("m{n}"),
        channel: msg["channel"].as_str().map(str::to_owned),
        at: msg["at"].as_i64().unwrap_or(0),
        author,
        text: field_text(&msg, "text").to_owned(),
        reason: field_text(row, "reason").to_owned(),
    })
}

fn eligible_deliveries(tx: &Tx<'_>, user: &str, now: i64) -> Result<Vec<Fields>> {
    Ok(tx.query(
        "SELECT * FROM chat_delivery WHERE to_user = ?1 AND (state = 'pending' OR (state = 'claimed' AND claimed_at <= ?2)) ORDER BY number",
        &[&user, &(now - limits::CLAIM_SECONDS)],
    )?)
}

fn digest_minutes(_tx: &Tx<'_>, msg: &Fields) -> Result<i64> {
    let chan_id = msg["channel"].as_str().unwrap_or_default();
    if chan_id.starts_with("direct:") {
        return Ok(0);
    }
    Ok(limits::DIGEST_MINUTES)
}

pub(crate) fn outbox_groups(tx: &Tx<'_>, now: i64) -> Result<Vec<DeliveryGroup>> {
    let mut users: Vec<String> = tx.query("SELECT DISTINCT to_user FROM chat_delivery WHERE state = 'pending' OR (state = 'claimed' AND claimed_at <= ?1) ORDER BY to_user", &[&(now - limits::CLAIM_SECONDS)])?
        .iter().map(|r| field_text(r, "to_user").to_owned()).collect();
    users.sort();
    let mut groups = Vec::new();
    for user in users {
        let rows = eligible_deliveries(tx, &user, now)?;
        if rows.is_empty() { continue; }
        let u = user_row(tx, &user)?.unwrap_or_default();
        let name = candidate_name(&u);
        let open_run = tx.query("SELECT * FROM run WHERE user = ?1 AND ended IS NULL LIMIT 1", &[&user])?.pop();
        let run_open = open_run.is_some();
        let agent = if let Some(r) = &open_run {
            r["agent_id"].as_str().map(str::to_owned)
        } else {
            tx.query("SELECT agent_id FROM run WHERE user = ?1 AND agent_id IS NOT NULL ORDER BY started DESC LIMIT 1", &[&user])?
                .first().and_then(|r| r["agent_id"].as_str().map(str::to_owned))
        };
        let task = tx.query("SELECT task FROM assignment WHERE user = ?1 AND until IS NULL ORDER BY since LIMIT 1", &[&user])?
            .first().map(|r| field_text(r, "task").to_owned());
        let mut oldest = i64::MAX;
        let mut count = 0_i64;
        let mut digest_wait: Option<i64> = None;
        let mut digest_limit = 0_i64;
        let mut pending_any = false;
        let mut expired_any = false;
        for row in &rows {
            count += 1;
            let msg = tx.row("chat_message", json!({ "number": row["message"] }))?.unwrap_or_default();
            let at = msg["at"].as_i64().unwrap_or(row["created"].as_i64().unwrap_or(0));
            oldest = oldest.min(at);
            if row["state"] == "claimed" {
                expired_any = true;
                continue;
            }
            pending_any = true;
            if row["reason"] == "user" && !root_answers_pm(tx, &msg)? {
                let mins = digest_minutes(tx, &msg)?;
                if mins > 0 {
                    let due = at + mins * 60;
                    if due > now {
                        digest_limit = digest_limit.max(mins);
                        digest_wait = Some(digest_wait.map_or(due, |v| v.max(due)));
                    }
                }
            }
        }
        let last_wake: Option<i64> = tx.query(
            "SELECT max(sent_at) AS s FROM chat_delivery WHERE to_user = ?1 AND how = 'wake' AND sent_at > ?2",
            &[&user, &(now - limits::WAKE_SECONDS)],
        )?.first().and_then(|r| r["s"].as_i64());
        let mut why = Vec::new();
        let mut ready_at: Option<i64> = None;
        if pending_any {
            if let Some(due) = digest_wait {
                why.push("digest");
                ready_at = Some(ready_at.map_or(due, |v| v.max(due)));
            }
            if let Some(sent) = last_wake {
                why.push("wake");
                let due = sent + limits::WAKE_SECONDS;
                ready_at = Some(ready_at.map_or(due, |v| v.max(due)));
            }
        }
        let ready = why.is_empty();
        let why_not = (!why.is_empty()).then(|| why.join(" and "));
        // Messages in this group: at most 20 and 10,000 characters, at least one.
        let mut messages = Vec::new();
        let mut chars = 0_usize;
        for row in &rows {
            if messages.len() >= limits::MOST_MESSAGES {
                break;
            }
            let item = delivery_item(tx, row)?;
            let len = item.text.chars().count();
            if !messages.is_empty() && chars + len > limits::MOST_CHARS {
                break;
            }
            chars += len;
            messages.push(item);
        }
        let _ = (digest_limit, expired_any);
        groups.push(DeliveryGroup {
            user: Named { id: user.clone(), label: name },
            agent,
            run_open,
            task,
            ready,
            why_not,
            ready_at,
            oldest: if oldest == i64::MAX { 0 } else { oldest },
            count,
            messages,
        });
    }
    Ok(groups)
}

fn candidate_name(u: &Fields) -> String {
    let id = field_text(u, "id");
    if id == HUMAN { "您".into() } else { field_text(u, "name").to_owned() }
}

pub(crate) fn unplaced_view(tx: &Tx<'_>, reader: &str, now: i64) -> Result<Vec<ChatMessage>> {
    let mut found = Vec::new();
    for msg in tx.query("SELECT * FROM chat_message WHERE channel IS NULL ORDER BY number", &[])? {
        let mut v = view_chat_row(tx, reader, &msg, &Chan { id: String::new(), kind: "direct".into(), a: String::new(), b: String::new(), item: None, state: None, closed: false, goal: None, title: String::new(), item_kind: None }, now)?;
        v.channel = String::new();
        found.push(v);
    }
    Ok(found)
}

// Public entry points for the server (Reader connection, no private types).
pub fn channels_answer(connection: &Connection, reader: &str, q: Option<&str>, all: bool, now: i64, head: Head) -> Result<ChannelsAnswer> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let list = channel_list(&tx, reader, q, all, now)?;
    Ok(ChannelsAnswer { head, me: list.me, unread_total: list.unread_total, more: list.more, direct: list.direct, sprint: list.sprint, delivery: list.delivery, issues: list.issues })
}

pub fn channel_answer(connection: &Connection, reader: &str, id: &str, now: i64, head: Head) -> Result<ChannelAnswer> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let chan = channel_of(&tx, id, now)?;
    may_read(&tx, &user_row(&tx, reader)?.unwrap_or_default(), &chan.id)?;
    let channel = channel_view(&tx, reader, &chan, now)?;
    Ok(ChannelAnswer { head, channel })
}

pub fn messages_answer(connection: &Connection, reader: &str, id: &str, after_chat: Option<i64>, after_entry: Option<i64>, before_chat: Option<i64>, before_entry: Option<i64>, limit: i64, now: i64, head: Head) -> Result<MessagesAnswer> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let chan = channel_of(&tx, id, now)?;
    may_read(&tx, &user_row(&tx, reader)?.unwrap_or_default(), &chan.id)?;
    let (messages, cursor, more) = messages_page(&tx, reader, &chan, after_chat, after_entry, before_chat, before_entry, limit, now)?;
    let channel = channel_view(&tx, reader, &chan, now)?;
    Ok(MessagesAnswer { head, channel, messages, cursor, more })
}

pub fn thread_answer(connection: &Connection, reader: &str, key: &str, now: i64, head: Head) -> Result<ThreadAnswer> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let (chan, root, replies, cursor) = thread_of(&tx, reader, key, now)?;
    may_read(&tx, &user_row(&tx, reader)?.unwrap_or_default(), &chan.id)?;
    let channel = channel_view(&tx, reader, &chan, now)?;
    Ok(ThreadAnswer { head, channel, root, replies, cursor })
}

pub fn unread_answer(connection: &Connection, reader: &str, now: i64, head: Head) -> Result<UnreadAnswer> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let view = unread_view(&tx, reader, now)?;
    Ok(UnreadAnswer { head, total: view.total, mentions: view.mentions, channels: view.channels })
}

pub fn inbox_answer(connection: &Connection, reader: &str, all: bool, now: i64, head: Head) -> Result<InboxAnswer> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let (messages, count, more) = inbox_view(&tx, reader, all, now)?;
    Ok(InboxAnswer { head, messages, count, more })
}

pub fn outbox_answer(connection: &Connection, now: i64, head: Head) -> Result<OutboxAnswer> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let groups = outbox_groups(&tx, now)?;
    Ok(OutboxAnswer { head, groups })
}

pub fn unplaced_answer(connection: &Connection, reader: &str, now: i64, head: Head) -> Result<UnplacedAnswer> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let messages = unplaced_view(&tx, reader, now)?;
    Ok(UnplacedAnswer { head, messages })
}

/// Human messages in non-direct channels which the PM has not heard (16.5, 16.11).
pub(crate) fn human_unheard(tx: &Tx<'_>, pm: &str, now: i64) -> Result<Vec<(String, String, i64, String, i64)>> {
    let rows = tx.query(
        "SELECT * FROM chat_message WHERE user = 'human' AND kind = 'message' AND withdrawn IS NULL AND channel IS NOT NULL AND channel NOT LIKE 'direct:%' ORDER BY number",
        &[],
    )?;
    let mut by_channel: BTreeMap<String, Vec<Fields>> = BTreeMap::new();
    for msg in rows {
        let number = msg["number"].as_i64().unwrap_or(0);
        let at = msg["at"].as_i64().unwrap_or(0);
        let cid = field_text(&msg, "channel").to_owned();
        let chan = match channel_of(tx, &cid, now) { Ok(c) => c, Err(_) => continue };
        let item = chan.item.clone().unwrap_or_default();
        let root_key = root_key_of(&msg);
        let is_reply = !msg["root"].is_null() || !msg["entry"].is_null();
        // Heard: a PM message in the channel or thread afterwards.
        let pm_msg = if is_reply {
            tx.query(
                "SELECT 1 AS x FROM chat_message WHERE user = ?1 AND number > ?2 AND channel = ?3 AND ((root IS NOT NULL AND ('m' || root) = ?4) OR (entry IS NOT NULL AND ('e' || entry) = ?4)) LIMIT 1",
                &[&pm, &number, &cid, &root_key],
            )?
        } else {
            tx.query(
                "SELECT 1 AS x FROM chat_message WHERE user = ?1 AND number > ?2 AND channel = ?3 LIMIT 1",
                &[&pm, &number, &cid],
            )?
        };
        if !pm_msg.is_empty() {
            continue;
        }
        // Heard: a PM change at the item or a task of it afterwards.
        if !item.is_empty() {
            let like = format!("{item}-%");
            let change = tx.query(
                "SELECT 1 AS x FROM change WHERE user = ?1 AND at > ?2 AND (item = ?3 OR item LIKE ?4 OR instr(items, ' ' || ?3 || ' ') > 0 OR instr(items, ' ' || ?3 || '-') > 0) LIMIT 1",
                &[&pm, &at, &item, &like],
            )?;
            if !change.is_empty() {
                continue;
            }
        }
        // Heard: a PM change whose answer carries told_from of it.
        let told = format!("%\"told_from\":\"m{number}\"%");
        if !tx.query("SELECT 1 AS x FROM change WHERE user = ?1 AND at > ?2 AND answer LIKE ?3 LIMIT 1", &[&pm, &at, &told])?.is_empty() {
            continue;
        }
        by_channel.entry(cid).or_default().push(msg);
    }
    let mut found = Vec::new();
    for (cid, msgs) in by_channel {
        let chan = match channel_of(tx, &cid, now) { Ok(c) => c, Err(_) => continue };
        let display = chan.item.clone().unwrap_or_else(|| cid.clone());
        let count = msgs.len() as i64;
        let oldest = msgs.iter().filter_map(|m| m["at"].as_i64()).min().unwrap_or(0);
        let newest = msgs.last().cloned().unwrap_or_default();
        let text = first_line_80(&field_text(&newest, "text"));
        found.push((cid, display, count, text, oldest));
    }
    Ok(found)
}


pub(crate) fn effective_author_pub(tx: &Tx<'_>, msg: &Fields) -> Result<Option<String>> {
    effective_author(tx, msg)
}

/// The reader's unread total over its watched set (or all channels for the human).
pub fn unread_total(connection: &Connection, reader: &str, now: i64) -> Result<i64> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    Ok(unread_total_(&tx, reader, now)?.0)
}

pub fn is_pm_user(connection: &Connection, user: &str) -> Result<bool> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, 0)?;
    match user_row(&tx, user)? {
        Some(u) => is_pm(&tx, &u),
        None => Ok(false),
    }
}

/// The chat part of `pm brief`: unread total, at most 8 whole messages, the count and more.
pub fn brief_chat(connection: &Connection, reader: &str, now: i64) -> Result<(i64, Vec<ChatMessage>, i64, bool)> {
    let outside = crate::rows::Outside::default();
    let tx = Tx::look(connection, &outside, now)?;
    let (total, _) = unread_total_(&tx, reader, now)?;
    let (messages, count, more) = inbox_view(&tx, reader, false, now)?;
    Ok((total, messages, count, more))
}
