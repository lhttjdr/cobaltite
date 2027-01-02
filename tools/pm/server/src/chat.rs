//! The chat addresses (DESIGN.md, 16.10) and the SendMessage hook spool (16.4).

use crate::{Answered, Refused, Service, bad, body, question, server};
use actix_web::HttpRequest;
use actix_web::web::{self, Bytes, Data, Path};
use pm_api::chat::*;
use pm_api::{Actor, Request};
use pm_core::chat as core_chat;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::fs;
use std::path::Path as StdPath;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChannelsQuestion {
    q: Option<String>,
    all: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MessageQuestion {
    after_chat: Option<i64>,
    after_entry: Option<i64>,
    before_chat: Option<i64>,
    before_entry: Option<i64>,
    limit: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InboxQuestion {
    all: Option<String>,
}

fn val<T: serde::Serialize>(t: T) -> pm_core::Result<Value> {
    serde_json::to_value(t).map_err(|e| pm_api::Refusal::new(pm_api::Code::Internal, e.to_string()))
}

fn truthy(v: &Option<String>) -> bool {
    matches!(v.as_deref(), Some("1") | Some("true") | Some("yes") | Some(""))
}

impl Service {
    fn chat_now() -> i64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
    }

    fn chat_head(&self, reader: &pm_core::Reader, now: i64) -> pm_core::Result<pm_api::board::Head> {
        core_chat::default_head(
            reader.connection(),
            now,
            self.workflow_fault(),
            self.roles_fault(),
        )
    }

    fn chat_reader(&self, http: &HttpRequest) -> Result<Actor, Refused> {
        if http.headers().contains_key("Authorization") {
            self.open(http).map_err(Refused::from)
        } else {
            Ok(Actor {
                user: "human".into(),
                run: None,
            })
        }
    }

    fn with_unread(actor: &Actor, now: i64, reader: &pm_core::Reader, mut value: Value) -> pm_core::Result<Value> {
        if actor.run.is_some() {
            let n = core_chat::unread_total(reader.connection(), &actor.user, now)?;
            if let Some(o) = value.as_object_mut() {
                o.insert("chat_unread".into(), json!(n));
            }
        }
        Ok(value)
    }

    /// Takes up the SendMessage mirror files waiting in `chat/` (16.4).
    pub fn take_chat_hook(&self) -> pm_core::Result<usize> {
        take_hook_files(&self.store, &self.chat_path)
    }

    pub(crate) fn clean_chat_tmp(&self) {
        let folder = &self.chat_path;
        let now = Self::chat_now();
        let Ok(entries) = fs::read_dir(folder.as_path()) else { return };
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "tmp") {
                continue;
            }
            let old = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).is_some_and(|d| now - d.as_secs() as i64 > 24 * 3600);
            if old {
                let _ = fs::remove_file(&path);
            }
        }
    }

    pub(crate) fn chat_bad_line(&self) -> Option<(&'static str, String)> {
        let bad = self.chat_path.join("bad");
        let mut names: Vec<String> = fs::read_dir(&bad)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.file_name().to_str().map(str::to_owned))
            .collect();
        if names.is_empty() {
            return None;
        }
        names.sort();
        Some((
            "CHAT",
            format!("CHAT {} mirror files could not be read and wait in chat/bad: {}", names.len(), names[0]),
        ))
    }
}

pub(crate) fn take_hook_files(store: &std::sync::Arc<std::sync::Mutex<pm_core::Store>>, folder: &StdPath) -> pm_core::Result<usize> {
    if !folder.is_dir() {
        return Ok(0);
    }
    if store.lock().map(|mut s| s.mirrors().unwrap_or(false)).unwrap_or(false) {
        return Ok(0); // mirror mode: files stay until service mode
    }
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file() && e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .collect();
    names.sort();
    let mut taken = 0;
    for name in names {
        let path = folder.join(&name);
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(_) => continue,
        };
        let hook: pm_api::ChatHook = match serde_json::from_slice(&bytes) {
            Ok(h) => h,
            Err(_) => {
                move_bad(folder, &name, &path);
                continue;
            }
        };
        let request = Request::ChatHook { hook };
        match pm_core::send(store, &server(), None, &request) {
            Ok(_) => {
                let _ = fs::remove_file(&path);
                taken += 1;
            }
            Err(_) => {
                move_bad(folder, &name, &path);
            }
        }
    }
    Ok(taken)
}

fn move_bad(folder: &StdPath, name: &str, path: &StdPath) {
    let bad = folder.join("bad");
    if fs::create_dir_all(&bad).is_ok() {
        let _ = fs::rename(path, bad.join(name));
    }
}

async fn channels(service: Data<Service>, http: HttpRequest) -> Answered {
    let ChannelsQuestion { q, all } = question(&http)?;
    let actor = service.chat_reader(&http)?;
    let now = Service::chat_now();
    let svc = service.clone();
    service
        .read(move |r| {
            let head = svc.chat_head(&r, now)?;
            let answer = core_chat::channels_answer(r.connection(), &actor.user, q.as_deref(), truthy(&all), now, head)?;
            Service::with_unread(&actor, now, &r, val(answer)?)
        })
        .await
}

async fn channel(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    let actor = service.chat_reader(&http)?;
    let now = Service::chat_now();
    let svc = service.clone();
    let id = id.into_inner();
    service
        .read(move |r| {
            let head = svc.chat_head(&r, now)?;
            let answer = core_chat::channel_answer(r.connection(), &actor.user, &id, now, head)?;
            Service::with_unread(&actor, now, &r, val(answer)?)
        })
        .await
}

async fn messages(service: Data<Service>, http: HttpRequest, id: Path<String>) -> Answered {
    let q: MessageQuestion = question(&http)?;
    let actor = service.chat_reader(&http)?;
    let now = Service::chat_now();
    let svc = service.clone();
    let id = id.into_inner();
    service
        .read(move |r| {
            let head = svc.chat_head(&r, now)?;
            let answer = core_chat::messages_answer(
                r.connection(),
                &actor.user,
                &id,
                q.after_chat,
                q.after_entry,
                q.before_chat,
                q.before_entry,
                q.limit.unwrap_or(50),
                now,
                head,
            )?;
            Service::with_unread(&actor, now, &r, val(answer)?)
        })
        .await
}

async fn thread(service: Data<Service>, http: HttpRequest, key: Path<String>) -> Answered {
    let actor = service.chat_reader(&http)?;
    let now = Service::chat_now();
    let svc = service.clone();
    let key = key.into_inner();
    service
        .read(move |r| {
            let head = svc.chat_head(&r, now)?;
            let answer = core_chat::thread_answer(r.connection(), &actor.user, &key, now, head)?;
            Service::with_unread(&actor, now, &r, val(answer)?)
        })
        .await
}

async fn unread(service: Data<Service>, http: HttpRequest) -> Answered {
    let actor = service.chat_reader(&http)?;
    let now = Service::chat_now();
    let svc = service.clone();
    service
        .read(move |r| {
            let head = svc.chat_head(&r, now)?;
            let answer = core_chat::unread_answer(r.connection(), &actor.user, now, head)?;
            Service::with_unread(&actor, now, &r, val(answer)?)
        })
        .await
}

async fn inbox(service: Data<Service>, http: HttpRequest) -> Answered {
    let actor = service.open(&http)?;
    let q: InboxQuestion = question(&http)?;
    let now = Service::chat_now();
    let svc = service.clone();
    service
        .read(move |r| {
            let head = svc.chat_head(&r, now)?;
            let answer = core_chat::inbox_answer(r.connection(), &actor.user, truthy(&q.all), now, head)?;
            Service::with_unread(&actor, now, &r, val(answer)?)
        })
        .await
}

fn require_pm(service: &Service, actor: &Actor, verb: &str) -> Result<(), Refused> {
    let reader = pm_core::Reader::open(&*service.path).map_err(Refused::from)?;
    let rows = pm_core::chat::is_pm_user(reader.connection(), &actor.user).map_err(Refused::from)?;
    if rows {
        Ok(())
    } else {
        Err(Refused::from(pm_core::chat::permission_refusal(reader.connection(), &actor.user, verb).map_err(Refused::from)?))
    }
}

async fn outbox(service: Data<Service>, http: HttpRequest) -> Answered {
    let actor = service.open(&http)?;
    require_pm(&service, &actor, "chat_outbox")?;
    let now = Service::chat_now();
    let svc = service.clone();
    service
        .read(move |r| {
            let head = svc.chat_head(&r, now)?;
            let answer = core_chat::outbox_answer(r.connection(), now, head)?;
            Ok(val(answer)?)
        })
        .await
}

async fn unplaced(service: Data<Service>, http: HttpRequest) -> Answered {
    let actor = service.open(&http)?;
    require_pm(&service, &actor, "chat_unplaced")?;
    let now = Service::chat_now();
    let svc = service.clone();
    service
        .read(move |r| {
            let head = svc.chat_head(&r, now)?;
            let answer = core_chat::unplaced_answer(r.connection(), &actor.user, now, head)?;
            Ok(val(answer)?)
        })
        .await
}

fn change_json<F: FnOnce(&mut Map<String, Value>)>(answer: pm_api::Answer, fill: F) -> Value {
    let mut out = Map::new();
    fill(&mut out);
    out.insert("change".into(), json!(answer.change));
    Value::Object(out)
}

fn copy(answer: &pm_api::Answer, out: &mut Map<String, Value>, key: &str) {
    if let Some(v) = answer.more.get(key) {
        if !v.is_null() {
            out.insert(key.into(), v.clone());
        }
    }
}

async fn post_message(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    let post: PostMessage = body(&bytes)?;
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatMessage { post }).await?;
    Ok(actix_web::HttpResponse::Created().json(change_json(answer.clone(), |o| {
        copy(&answer, o, "key");
        copy(&answer, o, "channel");
        copy(&answer, o, "thread");
        copy(&answer, o, "at");
        if let Some(n) = answer.number { o.insert("number".into(), json!(n)); }
    })))
}

async fn edit(service: Data<Service>, http: HttpRequest, key: Path<String>, bytes: Bytes) -> Answered {
    let mut edit: EditMessage = body(&bytes)?;
    edit.key = key.into_inner();
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatEdit { edit }).await?;
    let out = change_json(answer.clone(), |o| {
        copy(&answer, o, "key");
        if let Some(v) = answer.version { o.insert("version".into(), json!(v)); }
    });
    Ok(actix_web::HttpResponse::Ok().json(out))
}

async fn withdraw(service: Data<Service>, http: HttpRequest, key: Path<String>, bytes: Bytes) -> Answered {
    let mut w: WithdrawMessage = body(&bytes)?;
    w.key = key.into_inner();
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatWithdraw { withdraw: w }).await?;
    let out = change_json(answer.clone(), |o| {
        copy(&answer, o, "key");
        if let Some(v) = answer.version { o.insert("version".into(), json!(v)); }
    });
    Ok(actix_web::HttpResponse::Ok().json(out))
}

async fn decide(service: Data<Service>, http: HttpRequest, key: Path<String>, bytes: Bytes) -> Answered {
    let mut d: DecideMessage = body(&bytes)?;
    d.key = key.into_inner();
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatDecide { decide: d }).await?;
    let out = change_json(answer.clone(), |o| {
        copy(&answer, o, "key");
        copy(&answer, o, "answers");
        if let Some(n) = answer.number { o.insert("number".into(), json!(n)); }
    });
    Ok(actix_web::HttpResponse::Ok().json(out))
}

async fn give(service: Data<Service>, http: HttpRequest, key: Path<String>, bytes: Bytes) -> Answered {
    let mut g: GiveMention = body(&bytes)?;
    g.key = key.into_inner();
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatGive { give: g }).await?;
    let out = change_json(answer.clone(), |o| {
        copy(&answer, o, "key");
        copy(&answer, o, "to");
    });
    Ok(actix_web::HttpResponse::Ok().json(out))
}

async fn move_message(service: Data<Service>, http: HttpRequest, key: Path<String>, bytes: Bytes) -> Answered {
    let mut m: MoveMessage = body(&bytes)?;
    m.key = key.into_inner();
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatMove { r#move: m }).await?;
    let out = change_json(answer.clone(), |o| {
        copy(&answer, o, "key");
        copy(&answer, o, "channel");
    });
    Ok(actix_web::HttpResponse::Ok().json(out))
}

async fn read(service: Data<Service>, http: HttpRequest, bytes: Bytes) -> Answered {
    let read: ReadChat = body(&bytes)?;
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatRead { read }).await?;
    let out = change_json(answer.clone(), |o| {
        copy(&answer, o, "channel");
        copy(&answer, o, "thread");
        copy(&answer, o, "keys");
        copy(&answer, o, "unread");
        copy(&answer, o, "marked");
    });
    Ok(actix_web::HttpResponse::Ok().json(out))
}

async fn settings(service: Data<Service>, http: HttpRequest, id: Path<String>, bytes: Bytes) -> Answered {
    let mut s: ChatSettings = body(&bytes)?;
    s.channel = id.into_inner();
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatSettings { settings: s }).await?;
    let out = change_json(answer.clone(), |o| {
        copy(&answer, o, "channel");
        copy(&answer, o, "thread_only");
        copy(&answer, o, "slow_seconds");
    });
    Ok(actix_web::HttpResponse::Ok().json(out))
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct DeliveryBody {
    #[allow(dead_code)]
    act: Option<String>,
    user: Option<String>,
    keys: Option<Vec<String>>,
    how: Option<How>,
    why: Option<String>,
}

async fn delivery_act(service: Data<Service>, http: HttpRequest, act: Path<String>, bytes: Bytes) -> Answered {
    let d: DeliveryBody = body(&bytes)?;
    let name = act.into_inner();
    if !matches!(name.as_str(), "claim" | "sent" | "failed" | "retry" | "drop") {
        return Err(bad(format!("Unknown delivery act {name}.")).into());
    }
    let delivery = DeliveryAct { act: name.clone(), user: d.user, keys: d.keys, how: d.how, why: d.why };
    let who = service.who(&http)?;
    let answer = service.change_answer(who, &http, Request::ChatDelivery { delivery }).await?;
    let out = change_json(answer.clone(), |o| {
        for k in ["user", "claimed", "messages", "keys", "changed"] {
            copy(&answer, o, k);
        }
    });
    Ok(actix_web::HttpResponse::Ok().json(out))
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config
        .route("/chat/channels", web::get().to(channels))
        .route("/chat/channels/{id}", web::get().to(channel))
        .route("/chat/channels/{id}/messages", web::get().to(messages))
        .route("/chat/channels/{id}/settings", web::post().to(settings))
        .route("/chat/messages", web::post().to(post_message))
        .route("/chat/messages/{key}", web::get().to(thread))
        .route("/chat/messages/{key}/edit", web::post().to(edit))
        .route("/chat/messages/{key}/withdraw", web::post().to(withdraw))
        .route("/chat/messages/{key}/decide", web::post().to(decide))
        .route("/chat/messages/{key}/give", web::post().to(give))
        .route("/chat/messages/{key}/move", web::post().to(move_message))
        .route("/chat/read", web::post().to(read))
        .route("/chat/unread", web::get().to(unread))
        .route("/chat/inbox", web::get().to(inbox))
        .route("/chat/outbox", web::get().to(outbox))
        .route("/chat/unplaced", web::get().to(unplaced))
        .route("/chat/deliveries/{act}", web::post().to(delivery_act));
}
