//! `/api/lsp`: one WebSocket per language session, bridged to `<lsp> --stdio` (DESIGN.md 7.9, 9.14).

use crate::{Answered, Service};
use actix_web::HttpRequest;
use actix_web::web::{self, Data};
use actix_ws::{AggregatedMessage, CloseCode, CloseReason, MessageStream, ProtocolError, Session};
use pm_api::{Code, Refusal};
use serde::Deserialize;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::process::ChildStdin;
use tokio::sync::{mpsc, oneshot};

const FULL: &str = "语言服务已满（最多 4 个连接），稍后再试。";
const NOT_JSON: &str = "消息不是 JSON。";
const TOO_BIG: &str = "消息太大。";
const BAD_MESSAGE: &str = "语言服务器的消息不对。";
const EXITED: &str = "语言服务退出了。";
const ONLY_PAGE: &str = "The language service answers only to the page of this service.";
const NO_SPAWN: &str = "语言服务没有启动：找不到";
const MAX_TEXT: usize = 8 << 20;
const MAX_HEADER: usize = 8 << 10;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LspQuestion {
    place: String,
}

pub(crate) fn routes(config: &mut web::ServiceConfig) {
    config.route("/lsp", web::get().to(lsp));
}

async fn lsp(service: Data<Service>, http: HttpRequest, body: web::Payload) -> Answered {
    let q: LspQuestion = crate::question(&http)?;
    let leads = service.leads.clone();
    let place = q.place.clone();
    let root = web::block(move || leads.place_root(&place))
        .await
        .map_err(crate::stopped)??;
    let Some(place) = root else {
        return Err(Refusal::new(Code::NotFound, format!("没有这个位置：{}。", q.place)).into());
    };
    let host = http
        .headers()
        .get("Host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let origin = http.headers().get("Origin").and_then(|v| v.to_str().ok());
    let own = format!("http://{host}");
    if origin != Some(own.as_str()) {
        return Err(Refusal::new(Code::NotAllowed, ONLY_PAGE).into());
    }
    let (response, session, stream) = actix_ws::handle(&http, body).map_err(|error| {
        Refusal::new(Code::BadRequest, format!("只接受 WebSocket：{error}"))
    })?;
    let lsp = service.tools.lsp.clone();
    let slots = service.lsp_slots.clone();
    actix_web::rt::spawn(async move {
        let _slot = match slots.try_acquire_owned() {
            Ok(slot) => slot,
            Err(_) => {
                let reason = CloseReason {
                    code: CloseCode::Again,
                    description: Some(FULL.to_owned()),
                };
                let _ = session.close(Some(reason)).await;
                return;
            }
        };
        serve(session, stream, place.root, lsp).await;
    });
    Ok(response)
}

#[derive(Debug)]
enum Event {
    Frame(String),
    Bad,
    OutEnd,
    Exited,
    Killed,
}

enum Fault {
    Bad,
}

async fn read_frame<R: AsyncRead + Unpin>(reader: &mut R) -> Result<Option<String>, Fault> {
    let mut header = Vec::new();
    let mut one = [0_u8; 1];
    loop {
        match reader.read(&mut one).await {
            Ok(0) => {
                return if header.is_empty() {
                    Ok(None)
                } else {
                    Err(Fault::Bad)
                };
            }
            Ok(_) => {
                header.push(one[0]);
                if header.len() > MAX_HEADER {
                    return Err(Fault::Bad);
                }
                if header.ends_with(b"\r\n\r\n") {
                    break;
                }
            }
            Err(_) => return Err(Fault::Bad),
        }
    }
    let head = std::str::from_utf8(&header).map_err(|_| Fault::Bad)?;
    let mut length: Option<usize> = None;
    for line in head.split("\r\n").filter(|l| !l.is_empty()) {
        let Some((name, value)) = line.split_once(':') else {
            return Err(Fault::Bad);
        };
        if name.trim().eq_ignore_ascii_case("content-length") {
            let parsed = value.trim().parse::<usize>().map_err(|_| Fault::Bad)?;
            length = Some(parsed);
        }
    }
    let length = length.ok_or(Fault::Bad)?;
    if length > MAX_TEXT {
        return Err(Fault::Bad);
    }
    let mut body = vec![0_u8; length];
    reader.read_exact(&mut body).await.map_err(|_| Fault::Bad)?;
    String::from_utf8(body).map(Some).map_err(|_| Fault::Bad)
}

async fn write_message(stdin: &mut ChildStdin, text: &str) -> bool {
    let mut out = format!("Content-Length: {}\r\n\r\n", text.len()).into_bytes();
    out.extend_from_slice(text.as_bytes());
    stdin.write_all(&out).await.is_ok() && stdin.flush().await.is_ok()
}

async fn serve(mut session: Session, stream: MessageStream, root: PathBuf, lsp: PathBuf) {
    let spawned = tokio::process::Command::new(&lsp)
        .arg("--stdio")
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(_) => {
            let reason = CloseReason {
                code: CloseCode::Error,
                description: Some(format!(
                    "{NO_SPAWN} {}（启动 pm-server 时用 --lsp 指定路径）。",
                    lsp.display()
                )),
            };
            let _ = session.close(Some(reason)).await;
            return;
        }
    };
    let mut stdin = match child.stdin.take() {
        Some(stdin) => stdin,
        None => return,
    };
    let mut stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => return,
    };
    let (events_tx, mut events_rx) = mpsc::unbounded_channel::<Event>();
    let (kill_tx, kill_rx) = oneshot::channel::<()>();
    let ended = events_tx.clone();
    let child_task = actix_web::rt::spawn(async move {
        let mut child = child;
        tokio::select! {
            _ = child.wait() => { let _ = ended.send(Event::Exited); }
            _ = kill_rx => {
                let _ = child.kill().await;
                let _ = ended.send(Event::Killed);
            }
        }
    });
    let incoming = events_tx.clone();
    let reader_task = actix_web::rt::spawn(async move {
        loop {
            match read_frame(&mut stdout).await {
                Ok(Some(text)) => {
                    if incoming.send(Event::Frame(text)).is_err() {
                        break;
                    }
                }
                Ok(None) => {
                    let _ = incoming.send(Event::OutEnd);
                    break;
                }
                Err(Fault::Bad) => {
                    let _ = incoming.send(Event::Bad);
                    break;
                }
            }
        }
    });

    let mut page = stream
        .max_frame_size(MAX_TEXT + 4096)
        .aggregate_continuations()
        .max_continuation_size(MAX_TEXT);
    let mut page_closed = false;
    let reason: Option<(CloseCode, Option<&'static str>)> = loop {
        tokio::select! {
            next = page.recv() => match next {
                None => {
                    page_closed = true;
                    break None;
                }
                Some(Ok(AggregatedMessage::Text(text))) => {
                    if text.len() > MAX_TEXT {
                        break Some((CloseCode::Size, Some(TOO_BIG)));
                    }
                    if serde_json::from_str::<serde_json::Value>(text.as_str()).is_err() {
                        break Some((CloseCode::Policy, Some(NOT_JSON)));
                    }
                    if !write_message(&mut stdin, text.as_str()).await {
                        break Some((CloseCode::Error, Some(EXITED)));
                    }
                }
                Some(Ok(AggregatedMessage::Binary(_))) => {
                    break Some((CloseCode::Unsupported, None));
                }
                Some(Ok(AggregatedMessage::Ping(bytes))) => {
                    let _ = session.pong(&bytes).await;
                }
                Some(Ok(AggregatedMessage::Pong(_))) => {}
                Some(Ok(AggregatedMessage::Close(_))) => {
                    page_closed = true;
                    break None;
                }
                Some(Err(ProtocolError::Overflow)) => {
                    break Some((CloseCode::Size, Some(TOO_BIG)));
                }
                Some(Err(_)) => {
                    break Some((CloseCode::Protocol, None));
                }
            },
            event = events_rx.recv() => match event {
                Some(Event::Frame(text)) => {
                    if session.text(text).await.is_err() {
                        page_closed = true;
                        break None;
                    }
                }
                Some(Event::Bad) => break Some((CloseCode::Error, Some(BAD_MESSAGE))),
                Some(Event::OutEnd) | Some(Event::Exited) => {
                    break Some((CloseCode::Error, Some(EXITED)));
                }
                Some(Event::Killed) | None => {
                    page_closed = true;
                    break None;
                }
            },
        }
    };

    let _ = kill_tx.send(());
    let _ = child_task.await;
    reader_task.abort();
    if let Some((code, words)) = reason {
        let close = CloseReason {
            code,
            description: words.map(str::to_owned),
        };
        let _ = session.close(Some(close)).await;
    } else if page_closed {
        let _ = session.close(None).await;
    }
    drop(stdin);
}
