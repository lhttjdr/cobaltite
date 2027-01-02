//! `pm`: the command line of the service (DESIGN.md, section 8).
//!
//! Ends with 0 when it was done, 1 when it was refused, 2 when it was used wrongly, 3 when the service does not answer.

mod args;
mod brief;
mod client;
mod show;

use args::{Chat, Cli, Command, Delivery, File, Ground, Machine, Person, Run, Sprint, Stats, Task, Template};
use clap::Parser;
use client::{Client, Failed, part};
use serde_json::{Map, Value, json};
use show::{Clock, Cut, PATH, word};
use std::io::Read;
use std::process::ExitCode;

/// Why a command did not come to its end.
enum End {
    Failed(Failed),
    /// It was used wrongly.
    Wrong(String),
    /// Done, but what it gave is lost.
    Lost(String),
    /// Not done, and that has been said.
    No,
}

impl From<Failed> for End {
    fn from(failed: Failed) -> End {
        End::Failed(failed)
    }
}

type Done<T = ()> = Result<T, End>;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let client = match Client::new(cli.server, cli.token, cli.patience, cli.key) {
        Ok(client) => client,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(2);
        }
    };
    let pm = Pm {
        client,
        json: cli.json,
        all: cli.all,
    };
    match pm.run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(End::No) => ExitCode::from(1),
        Err(End::Failed(Failed::Refused(refusal))) => {
            if pm.json {
                show::out(&json!(refusal).to_string());
            }
            eprintln!("{}", refusal.message);
            let more = refusal.details.iter().filter(|d| **d != refusal.message);
            more.for_each(|d| eprintln!("  {d}"));
            if let Some(text) = refusal.current.as_ref().and_then(|c| c["text"].as_str()) {
                eprintln!("--- the text now ---\n{text}");
            }
            ExitCode::from(1)
        }
        Err(End::Lost(words)) => {
            eprintln!("{words}");
            ExitCode::from(1)
        }
        Err(End::Wrong(words)) => {
            eprintln!("{words}");
            ExitCode::from(2)
        }
        Err(End::Failed(Failed::Away(why))) => {
            eprintln!(
                "The service does not answer ({why}). {} Write nothing to a file instead.",
                match pm.client.asked_for_a_change() {
                    Some(key) => format!(
                        "It is not known whether anything was done. Give the same command again with --key {key}: what was done is not done twice."
                    ),
                    None => "Try again.".into(),
                }
            );
            ExitCode::from(3)
        }
    }
}

struct Pm {
    client: Client,
    json: bool,
    all: bool,
}

/// `-` stands for the standard input.
fn text(words: String) -> Done<String> {
    if words != "-" {
        return Ok(words);
    }
    let mut read = String::new();
    std::io::stdin()
        .read_to_string(&mut read)
        .map_err(|e| End::Wrong(format!("The standard input cannot be read: {e}")))?;
    Ok(read)
}

/// A new brief: the six fixed sections, or the refusal, before any request is sent (DESIGN.md, 5.1).
fn checked_brief(words: &str) -> Done {
    brief::check(words).map_err(|refusal| End::Failed(Failed::Refused(Box::new(refusal))))
}

/// Without the fields which were not given.
fn given(value: Value) -> Option<Value> {
    let Value::Object(mut map) = value else {
        return Some(value);
    };
    map.retain(|_, v| !v.is_null());
    Some(Value::Object(map))
}

fn strings<'v>(value: &'v Value, name: &str) -> Vec<&'v str> {
    value[name]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// An address with those of its questions which have an answer.
fn question(path: &str, asked: &[(&str, Option<String>)]) -> String {
    let words: Vec<_> = asked
        .iter()
        .filter_map(|(name, value)| Some(format!("{name}={}", part(value.as_ref()?))))
        .collect();
    format!("{path}?{}", words.join("&"))
}

impl Pm {
    /// The answer as JSON, or lines which say themselves what they leave out.
    fn lines(&self, answer: &Value, lines: impl FnOnce() -> Done<Vec<String>>) -> Done {
        if self.json {
            show::out(&answer.to_string());
        } else {
            lines()?.iter().for_each(|l| show::out(l));
        }
        Ok(())
    }

    /// A change: the answer as JSON, or one line.
    fn change(
        &self,
        method: &str,
        path: &str,
        body: Value,
        line: impl FnOnce(&Value) -> String,
    ) -> Done {
        let answer = self.client.send(method, path, given(body))?;
        if self.json {
            show::out(&answer.to_string());
            return Ok(());
        }
        let same = if answer.get("change").is_some_and(Value::is_null) {
            " (it was so already)"
        } else {
            ""
        };
        show::out(&format!("{}{same}", line(&answer)));
        strings(&answer, "warnings")
            .iter()
            .for_each(|w| show::out(&format!("  ! {w}")));
        Ok(())
    }

    fn post(&self, path: &str, body: Value, line: impl FnOnce(&Value) -> String) -> Done {
        self.change("POST", path, body, line)
    }

    /// `pm template brief`: the template of a task brief, without a token and without the service (DESIGN.md, 5.1).
    fn template_brief(&self) -> Done {
        if self.json {
            show::out(
                &json!({ "sections": brief::names(), "template": brief::TEMPLATE }).to_string(),
            );
        } else {
            brief::TEMPLATE.lines().for_each(show::out);
        }
        Ok(())
    }

    fn clock(&self) -> Done<Clock> {
        Ok(Clock(
            self.client.get("/api/health")?["zone"]
                .as_i64()
                .unwrap_or(0),
        ))
    }

    /// Something to read: the answer as JSON, or lines, of which the first are shown.
    fn read(
        &self,
        path: &str,
        most: usize,
        how: &str,
        lines: impl FnOnce(&Value, Clock, &Cut) -> Vec<String>,
    ) -> Done<Value> {
        let answer = self.client.get(path)?;
        self.shown(&answer, most, how, lines)?;
        Ok(answer)
    }

    /// `how`: the command which was given; with `--all` it leaves out nothing.
    fn shown(
        &self,
        answer: &Value,
        most: usize,
        how: &str,
        lines: impl FnOnce(&Value, Clock, &Cut) -> Vec<String>,
    ) -> Done {
        if self.json {
            show::out(&answer.to_string());
            return Ok(());
        }
        let cut = Cut::new(self.all, &format!("pm {how} --all"));
        let lines = lines(answer, self.clock()?, &cut);
        cut.lines(lines, most).iter().for_each(|l| show::out(l));
        Ok(())
    }

    /// Of a history the last 40 changes, or from the first one on.
    fn history(&self, of: &str) -> Done {
        // Users have small letters: java-b. Items do not: T1213, B307, 2027-01-01.
        let of_item = of.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit());
        let path = format!(
            "/api/changes?{}={}",
            if of_item { "item" } else { "user" },
            part(of)
        );
        // One more than is shown tells whether there are older ones.
        let mut found = self.client.get(&if self.all {
            path.clone()
        } else {
            format!("{path}&last=41")
        })?;
        while let Some(since) = found["next"].as_i64() {
            let mut more = self.client.get(&format!("{path}&since={since}"))?;
            if let (Some(all), Some(new)) = (
                found["changes"].as_array_mut(),
                more["changes"].as_array_mut(),
            ) {
                all.append(new);
            }
            found["next"] = more["next"].take();
        }
        let older = !self.all && found["changes"].as_array().is_some_and(|c| c.len() > 40);
        if older && let Some(changes) = found["changes"].as_array_mut() {
            changes.remove(0);
        }
        self.shown(
            &found,
            usize::MAX,
            &format!("history {of}"),
            |f, clock, cut| {
                let mut lines = show::history(f, clock, cut);
                if older {
                    lines.insert(0, cut.left_out("older changes"));
                }
                lines
            },
        )
    }

    /// `T1213-3` for `T1213-3`, `T1213.code` and `T1213 code`.
    fn task(&self, words: &[String]) -> Done<String> {
        let (issue, key) = match words {
            [one] => match one.rsplit_once(['-', '.', ' ']) {
                Some((issue, key)) => (issue, key),
                None => {
                    return Err(End::Wrong(format!(
                        "Which task of {one}? {one}-1, or {one} code."
                    )));
                }
            },
            [issue, key] => (issue.as_str(), key.as_str()),
            _ => return Err(End::Wrong("Name one task.".into())),
        };
        if key.bytes().all(|b| b.is_ascii_digit()) {
            let dot = issue.starts_with(|c: char| c.is_ascii_digit());
            return Ok(format!(
                "{}{}{key}",
                part(issue),
                if dot { '.' } else { '-' }
            ));
        }
        let item = self
            .client
            .get(&format!("/api/items/{}?with=tasks", part(issue)))?;
        let tasks = item["tasks"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let found = tasks
            .iter()
            .find(|s| word(s, "key") == key)
            .map(|s| word(s, "id").to_owned());
        let keys: Vec<_> = tasks.iter().map(|s| word(s, "key")).collect();
        found.ok_or_else(|| {
            End::Wrong(format!(
                "{issue} has no task {key}. Its tasks: {}.",
                keys.join(", ")
            ))
        })
    }

    /// The task of this token, or the one that was named.
    fn my_task(&self, named: Option<String>) -> Done<String> {
        match named {
            Some(task) => self.task(&[task]),
            None => self.mine("task", "Name the task: --task"),
        }
    }

    fn my_issue(&self, named: Option<String>) -> Done<String> {
        named.map_or_else(|| self.mine("issue", "Name the issue"), Ok)
    }

    /// What the token stands for. Without a token this is refused, as a change is.
    fn mine(&self, what: &str, instead: &str) -> Done<String> {
        let me = self.client.get("/api/me")?;
        me[what]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| End::Wrong(format!("{} has no work now. {instead}.", word(&me, "user"))))
    }

    /// Ages, waits and load in one view: `/api/ages` and `/api/load`.
    fn flow(&self) -> Done {
        let ages = self.client.get("/api/ages")?;
        let load = self.client.get("/api/load")?;
        if self.json {
            show::out(&json!({ "ages": ages, "load": load }).to_string());
            return Ok(());
        }
        let clock = self.clock()?;
        let cut = Cut::new(self.all, "pm stats flow --all");
        let mut lines = show::ages(&ages, clock, &cut);
        lines.extend(show::load(&load, clock, &cut));
        cut.lines(lines, 40).iter().for_each(|l| show::out(l));
        Ok(())
    }

    /// A progress report: `/api/burn` and `/api/wake`; with a delivery, its next figures.
    fn report(&self, delivery: Option<&str>) -> Done {
        let burn = self.client.get("/api/burn")?;
        let wake = self.client.get("/api/wake")?;
        let next = match delivery {
            Some(id) => Some(self.client.get(&format!("/api/next?delivery={}", part(id)))?),
            None => None,
        };
        if self.json {
            show::out(
                &json!({ "burn": burn, "wake": wake, "next": next }).to_string(),
            );
            return Ok(());
        }
        let clock = self.clock()?;
        let cut = Cut::new(self.all, "pm report --all");
        let lines = show::report(&burn, &wake, next.as_ref(), clock, &cut);
        cut.lines(lines, 40).iter().for_each(|l| show::out(l));
        Ok(())
    }

    fn run(&self, command: Command) -> Done {
        let skip_unread = matches!(&command, Command::Chat(Chat::Read { .. }));
        self.client.reset_chat_unread();
        let result = self.run_inner(command);
        if result.is_ok() && !skip_unread && !self.json && self.client.token.is_some() {
            // The answer's own `chat_unread` first; `/api/chat/unread` once only when it did not carry one (16.11).
            let n = match self.client.chat_unread() {
                Some(n) => Some(n),
                None => self.client.get("/api/chat/unread").ok().and_then(|a| a["total"].as_i64()),
            };
            if let Some(n) = n.filter(|n| *n > 0) {
                show::out(&format!("{n} new chat messages for you: pm chat read"));
            }
        }
        result
    }

    fn run_inner(&self, command: Command) -> Done {
        match command {
            Command::Brief => {
                let token = self.client.token.as_deref().unwrap_or_default();
                let path = if self.all { "/api/brief?all=true" } else { "/api/brief" };
                self.read(path, usize::MAX, &format!("-t {token} brief"), |b, clock, cut| {
                    let mut lines = show::brief(b, clock, token, cut);
                    lines.extend(show::brief_chat(b, &clock, cut));
                    lines
                }).map(drop)
            },
            Command::Start => {
                let task = self.my_task(None)?;
                let me = self.client.get("/api/me")?;
                let (clock, token) = (self.clock()?, self.client.token.as_deref().unwrap_or_default());
                self.post(&format!("/api/tasks/{task}/start"), json!({}), |_| {
                    let head = [word(&me, "name").into(), format!("{task} {}", word(&me, "key")), word(&me, "duty").into(), format!("round {}", me["round"]), format!("since {}", clock.time(&me["since"]))];
                    format!("{}\nRead: {PATH} -t {token} brief", head.join(" · "))
                })
            }
            Command::Log { text: words } => {
                let issue = self.my_issue(None)?;
                self.post(&format!("/api/items/{issue}/log"), json!({ "text": text(words)? }), |a| format!("{issue}: log {}", a["number"]))
            }
            Command::Block { reason } => {
                let task = self.my_task(None)?;
                self.post(&format!("/api/tasks/{task}/block"), json!({ "why": text(reason)? }), |_| format!("{task} is blocked. The PM decides; you keep it."))
            }
            Command::Submit { what, commit, confirm, only_try, for_user, task } => {
                let task = self.my_task(task)?;
                let body = json!({ "what": text(what)?, "commits": commit, "confirm": confirm, "for_user": for_user });
                if only_try {
                    return self.would_submit(&task, body);
                }
                self.post(&format!("/api/tasks/{task}/submit"), body, |a| {
                    let after = if a["state"] == "done" { "It needs no review: you are free." } else { "You keep the issue until the review is over." };
                    format!("{task} submitted (round {}). {after}", a["round"])
                })
            }
            Command::Stop => {
                let task = self.my_task(None)?;
                self.post(&format!("/api/tasks/{task}/stop"), json!({}), |_| format!("{task}: the time is ended; pm start goes on"))
            }
            Command::Result { text: words, version, append, section, item } => {
                if append && section == "Brief" {
                    return Err(End::Wrong(
                        "The brief is written whole: pm result --item <issue> --section Brief -".into(),
                    ));
                }
                let words = text(words)?;
                if !append && section == "Brief" {
                    checked_brief(&words)?;
                }
                let issue = self.my_issue(item)?;
                let path = format!("/api/items/{}/sections/{}", part(&issue), part(&section));
                let line = |a: &Value| format!("{section} of {issue}: version {}", a["version"]);
                if append {
                    self.post(&format!("{path}/append"), json!({ "text": words }), line)
                } else {
                    self.change("PUT", &path, json!({ "text": words, "version": version }), line)
                }
            }
            Command::Stands { text: words } => {
                // The own text of the author: read and written in one go.
                let (issue, words, name) = (self.my_issue(None)?, text(words)?, "Where it stands");
                let item = self.client.get(&format!("/api/items/{issue}?with=sections"))?;
                let old = item["sections"].as_array().into_iter().flatten().find(|s| s["name"] == name);
                let body = json!({ "text": words, "version": old.map(|s| s["version"].clone()) });
                self.change("PUT", &format!("/api/items/{issue}/sections/{}", part(name)), body, |a| format!("{issue}: where it stands, version {}", a["version"]))
            }
            Command::Comment { mut words } => {
                let said = text(words.pop().unwrap_or_default())?;
                let item = self.my_issue(words.pop())?;
                self.post(&format!("/api/items/{}/comments", part(&item)), json!({ "text": said }), |a| format!("{item}: comment {}", a["number"]))
            }
            Command::Link { target, kind, label, item } => {
                let issue = self.my_issue(item)?;
                let hex = (7..=40).contains(&target.len()) && target.bytes().all(|b| b.is_ascii_hexdigit());
                let kind = kind.unwrap_or_else(|| if hex { "commit" } else if target.contains("://") { "url" } else { "file" }.into());
                self.post(&format!("/api/items/{}/links", part(&issue)), json!({ "kind": kind, "target": target, "label": label }), |_| format!("{issue}: {kind} {target}"))
            }
            Command::Pass { what, task } => {
                let task = self.my_task(task)?;
                self.post(&format!("/api/tasks/{task}/pass"), json!({ "what": text(what)? }), |a| format!("{task} passed (round {}). Your run is over.", a["round"]))
            }
            Command::Return { points, fault, task } => {
                let task = self.my_task(task)?;
                self.post(&format!("/api/tasks/{task}/return"), json!({ "points": text(points)?, "fault": fault }), |a| {
                    let next = a["goes_on"].as_str().map_or("nobody has it: the PM dispatches it".into(), |u| format!("{u} goes on with it"));
                    format!("{task} returned, round {}. Open again: {}; {next}.", a["round"], strings(a, "reopened").join(", "))
                })
            }
            Command::Show { id } => self.show(&id),
            Command::List { state, user, sprint, delivery, kind, parent } => {
                self.list(&[("state", state), ("user", user), ("sprint", sprint), ("delivery", delivery), ("kind", Some(kind)), ("parent", parent)])
            }
            Command::Find { words, kind, within, lang, since } => {
                let most = self.all.then(|| "200".to_owned());
                let group = if matches!(kind.as_deref(), Some("issue" | "task" | "page")) { "kind" } else { "what" };
                let path = question("/api/find", &[("q", Some(words.join(" "))), (group, kind), ("in", within), ("first", Some("question".into())), ("lang", lang), ("since", since), ("most", most)]);
                let found = self.client.get(&path)?;
                self.lines(&found, || Ok(show::found(&found, self.clock()?, self.all)))
            }
            Command::Named { id } => {
                let found = self.client.get(&question("/api/named", &[("of", Some(id.clone()))]))?;
                self.lines(&found, || Ok(show::named(&found, self.clock()?, self.all)))
            }
            Command::Page { page, heading, lines } => {
                let one = |yes: bool| yes.then(|| "1".to_owned());
                let part_of_it = heading.is_some() || lines.is_some();
                let (all, headings) = (one(self.all && !part_of_it), one(!self.all && !part_of_it));
                let address = format!("/api/docs/{}", page.split('/').map(part).collect::<Vec<_>>().join("/"));
                let found = self.client.get(&question(&address, &[("part", heading), ("lines", lines), ("all", all), ("headings", headings)]))?;
                self.lines(&found, || Ok(show::page(&found, self.clock()?)))
            }
            Command::Files { id, kind, newest } => {
                let path = question(&format!("/api/items/{}/files", part(&id)), &[("kind", kind), ("newest", newest.then(|| "1".into()))]);
                self.read(&path, 40, &format!("files {id}"), |f, clock, _| show::files(f, clock)).map(drop)
            }
            Command::File(file) => self.file(file),
            Command::History { of } => self.history(&of),
            Command::Comments { id } => self.read(&format!("/api/items/{}?with=comments", part(&id)), 40, &format!("comments {id}"), |i, clock, _| show::comments(i, clock)).map(drop),
            Command::Team { role, retired } => {
                let path = role.map_or("/api/users".into(), |r| format!("/api/users?role={}", part(&r)));
                self.read(&path, 40, if retired { "team --retired" } else { "team" }, |t, clock, _| show::team(t, clock, retired)).map(drop)
            }
            Command::Wake => self.read("/api/wake", 40, "wake", show::wake).map(drop),
            Command::Report { delivery } => self.report(delivery.as_deref()),
            Command::Stats(Stats::Burn) => {
                self.read("/api/burn", 40, "stats burn", show::burn).map(drop)
            }
            Command::Stats(Stats::Flow) => self.flow(),
            Command::Stats(Stats::Returns) => {
                self.read("/api/returns", 40, "stats returns", show::returns).map(drop)
            }
            Command::Stats(Stats::Cost { day }) => {
                let path = question("/api/cost", &[("day", day)]);
                self.read(&path, 40, "stats cost", show::cost).map(drop)
            }
            Command::Path => self.read("/api/path", 40, "path", show::path).map(drop),
            Command::Tree { id } => self.read(
                "/api/wbs",
                40,
                "tree",
                |a, clock, cut| show::wbs(a, clock, cut, id.as_deref()),
            )
            .map(drop),
            Command::Notices {
                terms,
                state,
                task,
                issue,
                after,
                limit,
            } => self.notices(terms, state, task, issue, after, limit),
            Command::Next { delivery, points } => {
                let path = delivery.as_ref().map_or("/api/next".into(), |d| format!("/api/next?delivery={}", part(d)));
                let how = format!("next{}{}", delivery.map(|d| format!(" {d}")).unwrap_or_default(), if points { " --points" } else { "" });
                self.read(&path, 40, &how, |n, _, cut| show::next(n, points, cut)).map(drop)
            }
            Command::Tests { state } => {
                let path = state.map_or("/api/tests".into(), |s| format!("/api/tests?state={}", part(&s)));
                self.read(&path, 40, "tests", show::tests).map(drop)
            }
            Command::Machines => self.read("/api/machines/state", 40, "machines", show::machines).map(drop),
            Command::Machine(machine) => self.machine(machine),
            Command::Check { delivery, push, confirm } => self.check(&delivery, push, &confirm),
            Command::New { title, template, short, parent, brief: words, small } => {
                let brief = words.map(text).transpose()?;
                if let Some(words) = &brief {
                    checked_brief(words)?;
                }
                let body = json!({ "title": title, "template": template, "short": short, "parent": parent, "brief": brief, "small": small });
                let warn = brief.is_none();
                self.post("/api/items", body, |a| {
                    let id = word(a, "id");
                    let line = format!("{id} {title}");
                    if warn {
                        format!("{line}\n  ! no brief: pm result --item {id} --section Brief - (pm template brief)")
                    } else {
                        line
                    }
                })
            }
            Command::Set { id, fields, version, why, told, told_from } => self.set(&id, &fields, version, why, told, told_from),
            Command::After { id, on } => self.post(&format!("/api/items/{}/depends", part(&id)), json!({ "on": on, "kind": "order" }), |_| format!("{id} after {on}")),
            Command::State { id, to, why, until } => {
                self.post(&format!("/api/items/{}/state", part(&id)), json!({ "to": to, "why": why, "until": until }), |a| format!("{id} is {to}{}", tested_again(a)))
            }
            Command::Dispatch { task: Task { task }, role, user, duty, agent } => {
                let task = self.task(&task)?;
                let clock = self.clock()?;
                self.post("/api/dispatch", json!({ "task": task, "role": role, "user": user, "duty": duty, "agent": agent }), move |a| {
                    let who = format!("{} {} ({}: {})", word(a, "user"), word(a, "name"), word(a, "duty"), word(a, "why_this_user"));
                    let mut out = format!("{task} → {who}, run {}\n{}", word(a, "run"), first_line(a, word(a, "user")));
                    let notices = a["notices"].as_array().map(Vec::as_slice).unwrap_or_default();
                    if !notices.is_empty() {
                        let more = a["notices_more"].as_i64().unwrap_or(0);
                        out.push_str(&format!("\nNotices for {task} (they changed what it claims; name them in its brief):"));
                        for n in notices {
                            out.push_str(&format!("\n  {}", show::notice_line(n, clock)));
                            out.push_str(&format!("\n    {}", show::notice_line2(n).trim_start()));
                        }
                        if more > 0 {
                            out.push_str(&format!("\n  … {more} more: pm notices {}", word(a, "notices_term")));
                        }
                    }
                    out
                })
            }
            Command::Withdraw { user, why } => {
                let found = self.user_named(&user)?;
                let Some(task) = found["task"].as_str() else { return Err(End::Wrong(format!("{user} has no work."))) };
                self.post(&format!("/api/tasks/{task}/withdraw"), json!({ "user": user, "why": why }), |_| format!("{user} has {task} no more"))
            }
            Command::Resume { user, new } => self.post(&format!("/api/users/{}/resume", part(&user)), json!({ "new": new }), |a| {
                let run = word(a, "run");
                if new {
                    return format!("{user}: run {run}, the one before is over\n{}", first_line(a, &user));
                }
                let task = a["task"].as_str().unwrap_or("no task");
                match a["agent_id"].as_str() {
                    Some(agent) => format!("{user} ({task}): agent {agent}, run {run}: send it a message"),
                    None => format!("{user} ({task}): no agent has taken up run {run}; pm resume {user} --new gives a token for a new one"),
                }
            }),
            Command::Cause { mut words } => {
                let said = text(words.pop().unwrap_or_default())?;
                let task = self.task(&words)?;
                self.post(&format!("/api/tasks/{task}/cause"), json!({ "text": said }), |_| format!("{task}: the cause is written, the next round can begin"))
            }
            Command::Reopen { task: Task { task }, why } => {
                let task = self.task(&task)?;
                self.post(&format!("/api/tasks/{task}/reopen"), json!({ "why": why }), |a| format!("{task} is open again, round {}: dispatch it{}", a["round"], tested_again(a)))
            }
            Command::Skip { task: Task { task }, why } => {
                let task = self.task(&task)?;
                self.post(&format!("/api/tasks/{task}/skip"), json!({ "why": why }), |_| format!("{task} is left out"))
            }
            Command::Waive { id, rule, why } => self.post(&format!("/api/items/{}/waivers", part(&id)), json!({ "rule": rule, "why": why }), |_| format!("{id} is exempted from {rule}")),
            Command::Mark { id, c, m, r, g, u, ground } => {
                let body = json!({ "c": c, "m": m, "r": r, "g": g, "u": u, "ground": ground });
                self.post(&format!("/api/items/{}/marks", part(&id)), body, |a| format!("{id}: {} points", show::number(&a["points"])))
            }
            Command::First { id, words, told, told_from } => {
                if words.is_none() && told.is_none() && told_from.is_none() {
                    return Err(End::Wrong("Give the words, --told \"…\", or --told-from <key>.".into()));
                }
                // Nothing is put into the mouth of the user: who takes it back says with which words.
                let line = format!("{id} {}", if words.is_some() { "is first" } else { "is back in its order" });
                let told = told.or_else(|| words.clone());
                self.post(&format!("/api/items/{}/first", part(&id)), json!({ "words": words, "told": told, "told_from": told_from }), |_| line)
            }
            Command::Joined { id, commit } => self.post(&format!("/api/items/{}/join", part(&id)), json!({ "commit": commit }), |_| format!("{id} is joined into next: {commit}")),
            Command::Person(person) => self.person(person),
            Command::Run(Run::Link { run, agent }) => self.post(&format!("/api/runs/{}/link", part(&run)), json!({ "agent": agent }), |_| format!("{run} is agent {agent}")),
            Command::Sprint(sprint) => self.sprint(sprint),
            Command::Delivery(delivery) => self.delivery(delivery),
            Command::Hello { who, take_over } => {
                if who != "pm" {
                    return Err(End::Wrong("Only the PM registers itself: pm hello pm. Others get their token from the PM.".into()));
                }
                let session = std::env::var("CLAUDE_CODE_SESSION_ID").ok().filter(|s| !s.is_empty());
                let answer = self.client.send("POST", "/api/hello", Some(json!({ "take_over": take_over, "session": session })))?;
                let run = word(&answer, "run");
                // The first answer was lost, and a token is given only once.
                let Some(token) = answer["token"].as_str() else {
                    return Err(End::Lost(format!("You are registered as run {run}, but the answer with its token was lost, and it is given only once. Register again, in the place of {run}: pm hello pm --take-over")));
                };
                show::out(&if self.json { answer.to_string() } else { format!("pm, run {run}. Give this with every command:\n{PATH} -t {token}") });
                if !self.json {
                    let clock = self.clock()?;
                    for r in answer["replaced"].as_array().into_iter().flatten() {
                        show::out(&format!("  ! {}: a session became the PM {}. Was it you? If not, tell the user", clock.day(&r["at"]), word(r, "reason")));
                    }
                }
                Ok(())
            }
            Command::Template(Template::Load) => self.post("/api/templates/load", json!({}), |a| format!("from main: {}", strings(a, "loaded").join(", "))),
            Command::Template(Template::Brief) => self.template_brief(),
            Command::Chat(chat) => self.chat(chat),
        }
    }

    fn chat(&self, chat: Chat) -> Done {
        let key = |k: &str| -> String {
            if let Some(r) = k.strip_prefix('#') { format!("m{r}") } else { k.to_owned() }
        };
        match chat {
            Chat::List { all, q } => {
                let path = question("/api/chat/channels", &[("q", q), ("all", all.then(|| "1".into()))]);
                self.read(&path, 80, &format!("chat list{}", if all { " --all" } else { "" }), |a, clock, cut| {
                    let mut lines = Vec::new();
                    let group = |name: &str, items: &[Value], lines: &mut Vec<String>| {
                        if items.is_empty() { return; }
                        lines.push(name.to_owned());
                        for ch in items {
                            let excerpt = ch["last"]["text"].as_str().unwrap_or_default();
                            let who = ch["last"]["author"]["name"].as_str().unwrap_or_default();
                            lines.push(format!("  {}  {}  {}  unread {} @{}  {}{}", word(ch, "id"), word(ch, "title"), clock.time(&ch["last"]["at"]), ch["unread"], ch["mentions_unread"], if who.is_empty() { String::new() } else { format!("{who}: ") }, cut.text(excerpt, 60)));
                        }
                    };
                    group("直接消息", a["direct"].as_array().map(Vec::as_slice).unwrap_or_default(), &mut lines);
                    group("Sprint", a["sprint"].as_array().map(Vec::as_slice).unwrap_or_default(), &mut lines);
                    group("交付", a["delivery"].as_array().map(Vec::as_slice).unwrap_or_default(), &mut lines);
                    let issues = a["issues"].as_array().map(Vec::as_slice).unwrap_or_default();
                    if !issues.is_empty() {
                        lines.push("事项".into());
                        for it in issues {
                            let ch = &it["channel"];
                            lines.push(format!("  {}  {}  unread {} @{}", word(ch, "id"), word(ch, "title"), ch["unread"], ch["mentions_unread"]));
                            for t in it["tasks"].as_array().into_iter().flatten() {
                                lines.push(format!("    {}  {}  unread {} @{}", word(t, "id"), word(t, "title"), t["unread"], t["mentions_unread"]));
                            }
                        }
                    }
                    if a["more"] == json!(true) { lines.push(cut.left_out("more issues")); }
                    lines
                }).map(drop)
            }
            Chat::Show { what, thread, after } => {
                let is_key = what.starts_with('m') || what.starts_with('e');
                let path = if let Some(t) = thread.or(if is_key { Some(what.clone()) } else { None }) {
                    format!("/api/chat/messages/{}", part(&key(&t)))
                } else {
                    let mut asked: Vec<(&str, Option<String>)> = Vec::new();
                    if let Some(a) = after {
                        if let Some((k, n)) = break_key(&a) {
                            if k == 'm' { asked.push(("after_chat", Some(n.to_string()))); }
                            else { asked.push(("after_entry", Some(n.to_string()))); }
                        }
                    }
                    question(&format!("/api/chat/channels/{}/messages", part(&what)), &asked)
                };
                let path = if path.starts_with("/api/chat/messages/") { path } else { format!("{path}&limit=40") };
                self.read(&path, if self.all { usize::MAX } else { 40 }, &format!("chat show {what}"), |a, clock, cut| {
                    let mut lines = Vec::new();
                    if let Some(root) = a.get("root") {
                        lines.extend(show_chat_message(root, &clock, cut));
                        for r in a["replies"].as_array().into_iter().flatten() {
                            lines.extend(show_chat_message(r, &clock, cut));
                        }
                    } else {
                        for m in a["messages"].as_array().into_iter().flatten() {
                            lines.extend(show_chat_message(m, &clock, cut));
                        }
                    }
                    lines
                }).map(drop)
            }
            Chat::Unread => {
                self.read("/api/chat/unread", 40, "chat unread", |a, _clock, _cut| {
                    let mut lines = vec![format!("unread {}, mentions {}", a["total"], a["mentions"])];
                    for ch in a["channels"].as_array().into_iter().flatten() {
                        let u = ch["unread"].as_i64().unwrap_or(0);
                        let m = ch["mentions_unread"].as_i64().unwrap_or(0);
                        if u > 0 || m > 0 {
                            lines.push(format!("{}  unread {} @{}", word(ch, "id"), u, m));
                        }
                    }
                    lines
                }).map(drop)
            }
            Chat::Send { words, to, thread, options, recommend } => {
                let (channel, text) = match (to.is_some() || thread.is_some(), words.len()) {
                    (true, 1) => (None, words[0].clone()),
                    (_, 2) => (Some(words[0].clone()), words[1].clone()),
                    (false, 1) => (Some(words[0].clone()), String::new()),
                    _ => return Err(End::Wrong("Give a channel and the text, or --to and the text.".into())),
                };
                if text.is_empty() { return Err(End::Wrong("Give the text of the message.".into())); }
                let ask = if options.is_empty() && recommend.is_none() {
                    Value::Null
                } else {
                    let mut m = Map::new();
                    if !options.is_empty() { m.insert("options".into(), json!(options)); }
                    if let Some(r) = recommend { m.insert("recommend".into(), json!(r)); }
                    Value::Object(m)
                };
                let mut body = Map::new();
                if let Some(c) = channel { body.insert("channel".into(), json!(c)); }
                if let Some(t) = to { body.insert("to".into(), json!(t)); }
                if let Some(th) = thread { body.insert("thread".into(), json!(key(&th))); }
                body.insert("text".into(), json!(text));
                if !ask.is_null() { body.insert("ask".into(), ask); }
                self.chat_post("/api/chat/messages", Value::Object(body), |a| format!("{} #{}", word(a, "key"), word(a, "channel")))
            }
            Chat::Reply { key: k, text } => {
                self.chat_post("/api/chat/messages", json!({ "thread": key(&k), "text": text }), |a| format!("{} #{}", word(a, "key"), word(a, "channel")))
            }
            Chat::Inbox { all } => {
                let path = if all { "/api/chat/inbox?all=1" } else { "/api/chat/inbox" };
                let answer = self.client.get(path)?;
                if self.json {
                    show::out(&answer.to_string());
                    return Ok(());
                }
                let clock = self.clock()?;
                let mut lines = Vec::new();
                for m in answer["messages"].as_array().into_iter().flatten() {
                    let author = &m["author"];
                    let role = author["role"]["label"].as_str().map(|r| format!("（{r}）")).unwrap_or_default();
                    let tag = match word(m, "kind") {
                        "comment" => "评论 ", "log" => "日志 ", "report" => "报告 ",
                        "sendmessage" => "私信 ", "decision" => "决定 ", "notice" => "通知 ", _ => "",
                    };
                    let text = if m["withdrawn"].is_null() { word(m, "text").to_owned() } else { format!("~{}~", word(m, "text")) };
                    lines.push(format!("{} #{} {} {}{}: {tag}{text}", word(m, "key"), word(m, "channel"), clock.time(&m["at"]), word(author, "name"), role));
                }
                let shown = answer["messages"].as_array().map_or(0, Vec::len) as i64;
                let count = answer["count"].as_i64().unwrap_or(0);
                if count > shown {
                    lines.push(format!("… and {} more: pm chat read", count - shown));
                }
                lines.iter().for_each(|l| show::out(l));
                Ok(())
            }
            Chat::Read { keys } => {
                let keys: Vec<String> = keys.iter().map(|k| key(k)).collect();
                let body = if keys.is_empty() { json!({}) } else { json!({ "keys": keys }) };
                let answer = self.client.send("POST", "/api/chat/read", Some(body))?;
                if self.json {
                    show::out(&answer.to_string());
                } else {
                    show::out(&format!("marked {}", answer["marked"].as_i64().unwrap_or(0)));
                }
                Ok(())
            }
            Chat::Edit { key: k, text, version } => {
                let k = key(&k);
                self.chat_post(&format!("/api/chat/messages/{}/edit", part(&k)), json!({ "text": text, "version": version }), |a| format!("{} is changed (version {})", word(a, "key"), a["version"]))
            }
            Chat::Withdraw { key: k, version } => {
                let k = key(&k);
                self.chat_post(&format!("/api/chat/messages/{}/withdraw", part(&k)), json!({ "version": version }), |a| format!("{} is withdrawn", word(a, "key")))
            }
            Chat::Give { key: k, to } => {
                let k = key(&k);
                self.chat_post(&format!("/api/chat/messages/{}/give", part(&k)), json!({ "to": to }), |a| format!("{}: {}", word(a, "key"), word(a, "to")))
            }
            Chat::Move { key: k, channel } => {
                let k = key(&k);
                self.chat_post(&format!("/api/chat/messages/{}/move", part(&k)), json!({ "channel": channel }), |a| format!("{} in #{}", word(a, "key"), word(a, "channel")))
            }
            Chat::Settings { channel, thread_only, slow } => {
                let mut body = Map::new();
                if let Some(v) = thread_only {
                    match v.as_str() {
                        "on" | "true" => { body.insert("thread_only".into(), json!(true)); }
                        "off" | "false" => { body.insert("thread_only".into(), json!(false)); }
                        "default" => { body.insert("thread_only".into(), Value::Null); }
                        _ => return Err(End::Wrong("--thread-only is on, off or default.".into())),
                    }
                }
                if let Some(v) = slow {
                    if v == "default" { body.insert("slow_seconds".into(), Value::Null); }
                    else {
                        let n: i64 = v.parse().map_err(|_| End::Wrong("--slow is seconds or default.".into()))?;
                        body.insert("slow_seconds".into(), json!(n));
                    }
                }
                let answer = self.client.send("POST", &format!("/api/chat/channels/{}/settings", part(&channel)), Some(Value::Object(body)))?;
                if self.json {
                    show::out(&answer.to_string());
                } else {
                    show::out(&format!("#{}: 仅线程回复 {}, slow {}", word(&answer, "channel"), if answer["thread_only"] == json!(true) { "on" } else { "off" }, answer["slow_seconds"]));
                }
                Ok(())
            }
            Chat::Outbox => {
                self.read("/api/chat/outbox", 40, "chat outbox", |a, clock, cut| {
                    let mut lines = Vec::new();
                    for g in a["groups"].as_array().into_iter().flatten() {
                        let ready = if g["ready"] == json!(true) {
                            "ready".to_owned()
                        } else {
                            format!("{} until {}", word(g, "why_not"), g["ready_at"].as_i64().map_or_else(String::new, |t| clock.time(&json!(t))))
                        };
                        lines.push(format!("{} ({}) {} {}  {}  {} messages  oldest {}", word(&g["user"], "id"), word(&g["user"], "label"), g["agent"].as_str().unwrap_or("-"), if g["run_open"] == json!(true) { "run open" } else { "no run" }, ready, g["count"], clock.time(&g["oldest"])));
                        for m in g["messages"].as_array().into_iter().flatten() {
                            lines.push(format!("  {} #{} {}: {}: {}", word(m, "key"), word(m, "channel"), word(m, "reason"), cut.text(&word(m, "text").to_owned(), 120), word(m, "key")));
                        }
                    }
                    lines
                }).map(drop)
            }
            Chat::Claim { member } => {
                self.chat_post("/api/chat/deliveries/claim", json!({ "user": member }), |a| {
                    format!("claimed {} for {}: {}", a["claimed"].as_array().map_or(0, Vec::len), word(a, "user"), strings(a, "claimed").join(", "))
                })
            }
            Chat::Sent { keys, how } => {
                let how = match how.as_deref() {
                    Some("session") | Some("wake") | Some("manual") => how.unwrap(),
                    Some(other) => return Err(End::Wrong(format!("--how is session, wake or manual, not {other}."))),
                    None => return Err(End::Wrong("Give --how session, wake or manual.".into())),
                };
                let keys: Vec<String> = keys.iter().map(|k| key(k)).collect();
                self.chat_post("/api/chat/deliveries/sent", json!({ "keys": keys, "how": how }), |a| format!("sent {}", a["changed"]))
            }
            Chat::Failed { key: k, why } => {
                let k = key(&k);
                self.chat_post("/api/chat/deliveries/failed", json!({ "keys": [k], "why": why }), |a| format!("failed {}", a["changed"]))
            }
            Chat::Retry { key: k } => {
                let k = key(&k);
                self.chat_post("/api/chat/deliveries/retry", json!({ "keys": [k] }), |a| format!("retry {}", a["changed"]))
            }
            Chat::Drop { key: k, why } => {
                let k = key(&k);
                self.chat_post("/api/chat/deliveries/drop", json!({ "keys": [k], "why": why }), |a| format!("dropped {}", a["changed"]))
            }
        }
    }

    fn chat_post(&self, path: &str, body: Value, line: impl FnOnce(&Value) -> String) -> Done {
        let answer = self.client.send("POST", path, Some(body))?;
        if self.json {
            show::out(&answer.to_string());
        } else {
            show::out(&line(&answer));
        }
        Ok(())
    }

    fn would_submit(&self, task: &str, body: Value) -> Done {
        let answer = self.client.send(
            "POST",
            &format!("/api/tasks/{task}/submit/try"),
            given(body),
        )?;
        let missing = strings(&answer, "missing");
        if self.json {
            show::out(&answer.to_string());
        } else if missing.is_empty() {
            show::out(&format!(
                "{task}: the checks find nothing. It is not handed over yet."
            ));
        } else {
            show::out(&format!("{task} would not be handed over:"));
            missing.iter().for_each(|m| show::out(&format!("  {m}")));
        }
        if missing.is_empty() {
            Ok(())
        } else {
            Err(End::No)
        }
    }

    fn show(&self, id: &str) -> Done {
        // A sprint is called by its day.
        if id.len() == 10 && id.as_bytes()[0].is_ascii_digit() {
            return self
                .read(
                    &format!("/api/sprints/{}", part(id)),
                    40,
                    &format!("show {id}"),
                    show::sprint,
                )
                .map(drop);
        }
        if id.starts_with('B') && !id.contains('-') {
            return self
                .read(
                    &format!("/api/deliveries/{}", part(id)),
                    40,
                    &format!("show {id}"),
                    show::delivery,
                )
                .map(drop);
        }
        let path = format!(
            "/api/items/{}?with=sections,tasks,users,depends,claims,links,log,comments,reviews,waivers,notices",
            part(id)
        );
        self.read(&path, 40, &format!("show {id}"), show::item)
            .map(drop)
    }

    fn file(&self, file: File) -> Done {
        match file {
            File::Add { paths, at, kind } => {
                let item = match at {
                    Some(item) => item,
                    None => self.mine("task", "Name the task: --at")?,
                };
                for path in paths {
                    self.add_file(&path, &item, kind.as_deref())?;
                }
                Ok(())
            }
            File::Get { file, to, lines } => self.get_file(&file, to, lines),
            File::Move { file, id } => self.post(
                &format!("/api/files/{}/move", part(&file)),
                json!({ "item": id }),
                |_| format!("{file} is at {id}"),
            ),
            File::Withdraw { file } => self.post(
                &format!("/api/files/{}/withdraw", part(&file)),
                json!({}),
                |_| format!("{file} is withdrawn"),
            ),
        }
    }

    fn add_file(&self, path: &std::path::Path, item: &str, kind: Option<&str>) -> Done {
        let wrong = |why: &str| End::Wrong(format!("{}: {why}", path.display()));
        let ending = path.extension().unwrap_or_default().to_string_lossy();
        let kind = match (kind, ending.to_lowercase().as_str()) {
            (Some(kind), _) => kind,
            (None, "log" | "txt") => "log",
            (None, "patch" | "diff") => "patch",
            (None, "png" | "jpg" | "jpeg" | "webp") => "picture",
            _ => return Err(wrong("say what it is: --kind log, patch or picture.")),
        };
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let content = std::fs::read(path).map_err(|e| wrong(&e.to_string()))?;
        let made = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        let made = made
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        let address = question(
            &format!("/api/items/{}/files", part(item)),
            &[
                ("kind", Some(kind.into())),
                ("name", Some(name.to_string())),
                ("made", Some(made.to_string())),
            ],
        );
        let answer =
            self.client
                .send_bytes("POST", &address, "application/octet-stream", &content)?;
        let answer: Value = serde_json::from_slice(&answer).unwrap_or_default();
        if self.json {
            show::out(&answer.to_string());
            return Ok(());
        }
        show::out(&format!(
            "{} {kind} {name} at {item}",
            word(&answer, "file")
        ));
        strings(&answer, "warnings")
            .iter()
            .for_each(|w| show::out(&format!("  ! {w}")));
        Ok(())
    }

    fn get_file(&self, id: &str, to: Option<std::path::PathBuf>, lines: Option<String>) -> Done {
        /// Of a longer text the last ones.
        const FEW: usize = 200;
        let address = format!("/api/files/{}", part(id));
        let file = self.client.get(&address)?;
        let whole = to.is_some() || lines.is_some() || self.all;
        if to.is_none() && file["kind"] == "picture" {
            return Err(End::Wrong(format!("{id} is a picture: --to <path>.")));
        }
        let content = question(&format!("{address}/content"), &[("lines", lines)]);
        let content = self.client.send_bytes("GET", &content, "", b"")?;
        if let Some(path) = to {
            // Nothing of the one who asks is written over.
            let new = std::fs::File::options()
                .write(true)
                .create_new(true)
                .open(&path);
            new.and_then(|mut f| std::io::Write::write_all(&mut f, &content))
                .map_err(|e| End::Lost(format!("{}: {e}", path.display())))?;
            show::out(&format!(
                "{id} {} in {}",
                word(&file, "name"),
                path.display()
            ));
            return Ok(());
        }
        let text = String::from_utf8_lossy(&content);
        let all: Vec<_> = text.lines().collect();
        let from = if whole {
            0
        } else {
            all.len().saturating_sub(FEW)
        };
        if file["utf8"] == false {
            show::out(&format!("({id} is not UTF-8: --to <path> gives its bytes)"));
        }
        if from > 0 {
            show::out(&format!(
                "… {from} lines before these: pm file get {id} --all, or --lines 1-200"
            ));
        }
        all[from..].iter().for_each(|l| show::out(l));
        Ok(())
    }

    /// `pm notices [<term>…]`: what changed for what the claims touch.
    fn notices(
        &self,
        terms: Vec<String>,
        state: Option<String>,
        task: Option<String>,
        issue: Option<String>,
        after: Option<String>,
        limit: Option<String>,
    ) -> Done {
        let mut params: Vec<String> = terms.iter().map(|t| format!("q={}", part(t))).collect();
        for (name, value) in [
            ("state", &state),
            ("task", &task),
            ("issue", &issue),
            ("limit", &limit),
            ("after", &after),
        ] {
            if let Some(v) = value {
                params.push(format!("{name}={}", part(v)));
            }
        }
        let path = if params.is_empty() {
            "/api/notices".to_owned()
        } else {
            format!("/api/notices?{}", params.join("&"))
        };
        let answer = self.client.get(&path)?;
        if self.json {
            show::out(&answer.to_string());
            return Ok(());
        }
        let clock = self.clock()?;
        let list = answer["notices"].as_array().cloned().unwrap_or_default();
        if list.is_empty() {
            let line = if !terms.is_empty() {
                format!("No surface notice matches {}.", terms.join(" "))
            } else if state.is_some() || task.is_some() || issue.is_some() || after.is_some() {
                "No surface notice matches.".to_owned()
            } else {
                "No surface notices yet.".to_owned()
            };
            show::out(&line);
            return Ok(());
        }
        for n in &list {
            show::out(&show::notice_line(n, clock));
            show::out(&show::notice_line2(n));
        }
        if let Some(next) = answer["next"].as_i64() {
            let mut words: Vec<String> = vec!["pm".into(), "notices".into()];
            words.extend(terms.iter().cloned());
            for (name, value) in [("--state", &state), ("--task", &task), ("--issue", &issue)] {
                if let Some(v) = value {
                    words.push(name.to_owned());
                    words.push(v.clone());
                }
            }
            // The place of an `--after` already given (the order of the options of `pm notices`).
            if after.is_some() {
                words.push("--after".into());
                words.push(next.to_string());
            }
            if let Some(v) = &limit {
                words.push("--limit".into());
                words.push(v.clone());
            }
            if after.is_none() {
                words.push("--after".into());
                words.push(next.to_string());
            }
            show::out(&format!("… more: {}", words.join(" ")));
        }
        Ok(())
    }


    fn list(&self, filters: &[(&str, Option<String>)]) -> Done {
        let path = question("/api/items", filters);
        if !self.all || self.json {
            return self
                .read(&path, 40, "list …", |found, _, _| show::list(found))
                .map(drop);
        }
        let mut after = String::new();
        loop {
            let found = self.client.get(&format!("{path}{after}"))?;
            show::rows(&found).iter().for_each(|l| show::out(l));
            match found["next"].as_str() {
                Some(next) => after = format!("&after={}", part(next)),
                None => return Ok(()),
            }
        }
    }

    fn check(&self, delivery: &str, push: bool, confirm: &[String]) -> Done {
        if !push {
            let found = self.read(
                &format!("/api/next?delivery={}", part(delivery)),
                40,
                &format!("check {delivery}"),
                |n, _, cut| show::next(n, false, cut),
            )?;
            return if found["not_through"] == 0 {
                Ok(())
            } else {
                Err(End::No)
            };
        }
        let answer = self.client.send(
            "POST",
            &format!("/api/deliveries/{}/check", part(delivery)),
            Some(json!({ "confirm": confirm })),
        )?;
        let refused = &answer["refused"];
        if self.json {
            show::out(&answer.to_string());
        } else if refused.is_null() {
            show::out(&format!("{delivery} can be pushed."));
        } else {
            show::out(&format!(
                "The push would be refused: {}",
                word(refused, "message")
            ));
            strings(refused, "details")
                .iter()
                .filter(|d| **d != word(refused, "message"))
                .for_each(|d| show::out(&format!("  {d}")));
        }
        if refused.is_null() {
            Ok(())
        } else {
            Err(End::No)
        }
    }

    /// Fields, and the two lists which are no fields: `claims=` and `depends=` say all that should be there.
    fn set(
        &self,
        id: &str,
        pairs: &[String],
        version: Option<i64>,
        why: Option<String>,
        told: Option<String>,
        told_from: Option<String>,
    ) -> Done {
        let mut fields = Map::new();
        let mut lists: Vec<(&str, Vec<String>)> = Vec::new();
        for pair in pairs {
            let Some((name, value)) = pair.split_once('=') else {
                return Err(End::Wrong(format!("{pair} is no field: write name=value.")));
            };
            let value = value.trim();
            let set = match name {
                "claims" | "depends" => {
                    lists.push((
                        if name == "claims" {
                            "claims"
                        } else {
                            "depends"
                        },
                        parts(value),
                    ));
                    continue;
                }
                "small" => match value {
                    "true" | "yes" => json!(true),
                    "false" | "no" => json!(false),
                    _ => return Err(End::Wrong(format!("small is true or false, not {value}."))),
                },
                _ if value.is_empty() => Value::Null,
                "estimate_raw_h" | "estimate_h" | "estimate_low_h" | "estimate_high_h" => {
                    json!(value.parse::<f64>().map_err(|_| End::Wrong(format!(
                        "{name} is a number of hours, not {value}."
                    )))?)
                }
                _ => json!(value),
            };
            fields.insert(name.into(), set);
        }
        let path = format!("/api/items/{}", part(id));
        let item = self.client.get(&format!("{path}?with=claims,depends"))?;
        if !fields.is_empty() {
            let names = fields.keys().cloned().collect::<Vec<_>>().join(", ");
            fields.insert(
                "version".into(),
                version.map_or(item["version"].clone(), |v| json!(v)),
            );
            let words = [("why", why), ("told", told), ("told_from", told_from)]
                .into_iter()
                .filter_map(|(name, value)| Some((name.to_owned(), json!(value?))));
            fields.extend(words);
            // A field which is to be empty is sent as null: nothing is taken out here.
            let answer = self
                .client
                .send("PATCH", &path, Some(Value::Object(fields)))?;
            show::out(&if self.json {
                answer.to_string()
            } else {
                format!("{id}: {names} set, version {}", answer["version"])
            });
        }
        for (list, wanted) in lists {
            let claims = list == "claims";
            let rows = item[list].as_array().map(Vec::as_slice).unwrap_or_default();
            // What was set by `pm after` stays.
            let have: Vec<_> = rows
                .iter()
                .filter(|r| claims || r["kind"] == "finish")
                .map(|r| word(r, if claims { "pattern" } else { "on_item" }))
                .collect();
            // First what comes, so that a refusal leaves what was there. `docs/{a,b}.md` stands there as two claims: the
            // answer says which.
            let mut stays: Vec<String> = Vec::new();
            for new in &wanted {
                if !claims && have.contains(&new.as_str()) {
                    stays.push(new.clone());
                    continue;
                }
                let answer = self.client.send(
                    "POST",
                    &format!("{path}/{list}"),
                    Some(if claims {
                        json!({ "pattern": new })
                    } else {
                        json!({ "on": new, "kind": "finish" })
                    }),
                )?;
                match answer["patterns"].as_array() {
                    Some(all) => {
                        stays.extend(all.iter().filter_map(Value::as_str).map(str::to_owned))
                    }
                    None => stays.push(new.clone()),
                }
            }
            for old in have.iter().filter(|h| !stays.iter().any(|s| s == *h)) {
                self.client.send(
                    "DELETE",
                    &format!("{path}/{list}"),
                    Some(if claims {
                        json!({ "pattern": old })
                    } else {
                        json!({ "on": old })
                    }),
                )?;
            }
            show::out(&format!(
                "{id}: {list} {}",
                if wanted.is_empty() {
                    "none".into()
                } else {
                    wanted.join(", ")
                }
            ));
        }
        Ok(())
    }

    fn machine(&self, machine: Machine) -> Done {
        let act = |id: &str, verb: &str, delivery: Option<String>, ground: Ground, line: String| {
            let body =
                json!({ "delivery": delivery, "problem": ground.problem, "why": ground.why });
            self.post(&format!("/api/machines/{}/{verb}", part(id)), body, |_| {
                line
            })
        };
        match machine {
            Machine::Watch { owner, minutes } => self.watch(&owner, minutes),
            Machine::Problems { owner } => {
                let path = owner.map_or("/api/machines/problems".into(), |o| {
                    format!("/api/machines/problems?for={}", part(&o))
                });
                self.read(&path, 40, "machine problems", |p, clock, cut| {
                    show::problems(p, clock, cut)
                })
                .map(drop)
            }
            Machine::Take { problem } => {
                self.post(&format!("/api/problems/{problem}/take"), json!({}), |_| {
                    format!("problem {problem} is yours")
                })
            }
            Machine::Hold {
                machine,
                delivery,
                ground,
            } => {
                let line = format!("{machine} is held for {}", delivery.to_lowercase());
                act(&machine, "hold", Some(delivery), ground, line)
            }
            Machine::Free { machine, ground } => act(
                &machine,
                "free",
                None,
                ground,
                format!("{machine} is for all again"),
            ),
            Machine::Drain { machine, ground } => act(
                &machine,
                "drain",
                None,
                ground,
                format!("{machine} gets nothing new"),
            ),
            Machine::Undrain { machine, ground } => act(
                &machine,
                "undrain",
                None,
                ground,
                format!("{machine} gets runs again"),
            ),
            Machine::Tidy { machine, ground } => act(
                &machine,
                "tidy",
                None,
                ground,
                format!("{machine} is being tidied"),
            ),
            Machine::Propose {
                what: _,
                size,
                ground,
            } => {
                let body = json!({ "size": size, "problem": ground.problem, "why": ground.why });
                self.post("/api/machines/propose", body, |a| {
                    format!(
                        "the PM is told that a machine of {size} cores is needed: {}",
                        word(a, "limits")
                    )
                })
            }
        }
    }

    /// Ends with the first problem: its end wakes the agent in whose background it runs. A service which is away is waited for.
    fn watch(&self, owner: &str, minutes: Option<u64>) -> Done {
        let begun = std::time::Instant::now();
        loop {
            match self.client.get(&format!(
                "/api/machines/problems?wait=25&for={}",
                part(owner)
            )) {
                Ok(found) if found["problems"].as_array().is_some_and(|p| !p.is_empty()) => {
                    return self.shown(&found, 40, "machine problems", |p, clock, cut| {
                        show::problems(p, clock, cut)
                    });
                }
                Ok(_) => {}
                Err(Failed::Away(_)) => std::thread::sleep(std::time::Duration::from_secs(10)),
                Err(refused) => return Err(refused.into()),
            }
            if minutes.is_some_and(|m| begun.elapsed().as_secs() >= m * 60) {
                return Err(End::No);
            }
        }
    }

    fn user_named(&self, user: &str) -> Done<Value> {
        let team = self.client.get("/api/users")?;
        let found = team["users"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|u| u["id"] == json!(user) || u["called"] == json!(user))
            .cloned();
        found.ok_or_else(|| End::Wrong(format!("There is no member {user}: pm team.")))
    }

    fn person(&self, person: Person) -> Done {
        let path = |id: &str, verb: &str| format!("/api/people/{}{verb}", part(id));
        match person {
            Person::Add {
                id,
                name,
                role,
                good_at,
                why,
            } => {
                let body =
                    json!({ "id": id, "name": name, "role": role, "good_at": good_at, "why": why });
                self.post("/api/people", body, |_| format!("{id} {name} is a member"))
            }
            Person::Set {
                id,
                name,
                role,
                good_at,
                why,
            } => {
                let body = json!({ "name": name, "role": role, "good_at": good_at, "why": why });
                self.change("PATCH", &path(&id, ""), body, |_| {
                    format!("{id} is changed")
                })
            }
            Person::Retire { id, why } => {
                self.post(&path(&id, "/retire"), json!({ "why": why }), |_| {
                    format!("{id} has left")
                })
            }
            Person::Activate { id, why } => {
                self.post(&path(&id, "/activate"), json!({ "why": why }), |_| {
                    format!("{id} is back")
                })
            }
            Person::Show { id } => {
                let found = self.user_named(&id)?;
                if self.json {
                    show::out(&found.to_string());
                } else {
                    show::user(&found, self.clock()?)
                        .iter()
                        .for_each(|l| show::out(l));
                }
                Ok(())
            }
        }
    }

    fn sprint(&self, sprint: Sprint) -> Done {
        let path = |day: &str| format!("/api/sprints/{}", part(day));
        match sprint {
            Sprint::Goal { day, goal, told, told_from } => self.change(
                "PATCH",
                &path(&day),
                json!({ "goal": text(goal)?, "told": told, "told_from": told_from }),
                |_| format!("{day}: the goal is written"),
            ),
            Sprint::Choose { day, issues, why } => issues.iter().try_for_each(|issue| {
                self.post(
                    &format!("{}/choose", path(&day)),
                    json!({ "issue": issue, "why": why }),
                    |_| format!("{day}: with {issue}"),
                )
            }),
            Sprint::Remove { day, issue, why } => self.post(
                &format!("{}/remove", path(&day)),
                json!({ "issue": issue, "why": why }),
                |_| format!("{day}: without {issue}"),
            ),
            Sprint::Reached { day, reached, why } => {
                let yes = match reached.as_str() {
                    "yes" => true,
                    "no" => false,
                    other => {
                        return Err(End::Wrong(format!(
                            "Was the goal reached? yes or no, not {other}."
                        )));
                    }
                };
                self.change(
                    "PATCH",
                    &path(&day),
                    json!({ "reached": yes, "why": why }),
                    |_| {
                        format!(
                            "{day}: the goal was {}reached",
                            if yes { "" } else { "not " }
                        )
                    },
                )
            }
            Sprint::Cancel { day, why, told, told_from } => self.post(
                &format!("{}/cancel", path(&day)),
                json!({ "why": why, "told": told, "told_from": told_from }),
                |_| format!("{day} is cancelled, its issues are back in the backlog"),
            ),
            Sprint::Show { day } => self.show(&day),
        }
    }

    fn delivery(&self, delivery: Delivery) -> Done {
        let path = |id: &str| format!("/api/deliveries/{}", part(id));
        match delivery {
            Delivery::Open { issues, hours } => self.post(
                "/api/deliveries",
                json!({ "issues": issues, "hours": hours }),
                |a| {
                    format!(
                        "{} is open: {}",
                        word(a, "id"),
                        strings(a, "issues").join(" ")
                    )
                },
            ),
            Delivery::Add { delivery, issue } => self.post(
                &format!("{}/add", path(&delivery)),
                json!({ "issue": issue }),
                |_| format!("{delivery}: with {issue}"),
            ),
            Delivery::Remove {
                delivery,
                issue,
                red,
                cause,
                repeat,
            } => {
                let body = json!({ "issue": issue, "red": red, "cause": cause, "repeat": repeat });
                self.post(&format!("{}/remove", path(&delivery)), body, |_| {
                    format!("{delivery}: without {issue}, which keeps its red")
                })
            }
            Delivery::Push {
                delivery,
                commit,
                confirm,
            } => self.post(
                &format!("{}/push", path(&delivery)),
                json!({ "commit": commit, "confirm": confirm }),
                |a| {
                    format!(
                        "{delivery} is pushed, done: {}",
                        strings(a, "issues").join(" ")
                    )
                },
            ),
            Delivery::GiveUp { delivery, why } => self.post(
                &format!("{}/give-up", path(&delivery)),
                json!({ "why": why }),
                |_| format!("{delivery} is given up, its issues stay through"),
            ),
            Delivery::Show { delivery } => self.show(&delivery),
        }
    }
}

/// The parts of a list, separated by commas which stand in no braces: `docs/{a,b}.md, src`.
fn parts(value: &str) -> Vec<String> {
    let (mut found, mut depth) = (vec![String::new()], 0);
    for c in value.chars() {
        depth += i32::from(c == '{') - i32::from(c == '}');
        if c == ',' && depth == 0 {
            found.push(String::new());
        } else if let Some(last) = found.last_mut() {
            last.push(c);
        }
    }
    found
        .iter()
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty())
        .collect()
}

fn tested_again(answer: &Value) -> String {
    answer["delivery"]
        .as_str()
        .map(|d| format!(". {d} has to be tested again"))
        .unwrap_or_default()
}

/// What the PM puts into the first line of the brief of the agent.
fn first_line(answer: &Value, user: &str) -> String {
    match answer["token"].as_str() {
        Some(token) => format!("first line for its agent: {PATH} -t {token} brief"),
        None => format!("its token was given once; pm resume {user} --new gives another"),
    }
}

fn break_key(key: &str) -> Option<(char, i64)> {
    let key = if let Some(r) = key.strip_prefix('#') { format!("m{r}") } else { key.to_owned() };
    let mut chars = key.chars();
    let k = chars.next()?;
    if !matches!(k, 'm' | 'e') { return None; }
    let n: i64 = chars.as_str().parse().ok()?;
    Some((k, n))
}

fn show_chat_message(m: &Value, clock: &Clock, cut: &Cut) -> Vec<String> {
    let key = word(m, "key");
    let at = clock.time(&m["at"]);
    let author = &m["author"];
    let name = word(author, "name");
    let role = author["role"]["label"].as_str().map(|r| format!("（{r}）")).unwrap_or_default();
    let tag = match word(m, "kind") {
        "comment" => "评论 ",
        "log" => "日志 ",
        "report" => "报告 ",
        "sendmessage" => "私信 ",
        "decision" => "决定 ",
        "notice" => "通知 ",
        _ => "",
    };
    let mut marks = Vec::new();
    if !m["edited"].is_null() { marks.push("已编辑"); }
    if !m["withdrawn"].is_null() { marks.push("已撤回"); }
    if m["truncated"] == serde_json::json!(true) { marks.push("已截断（16000 字符）"); }
    let replies = m["replies"]["count"].as_i64().unwrap_or(0);
    let reply_part = if replies > 0 { format!("  [{replies} 条回复]") } else { String::new() };
    let mark_part = if marks.is_empty() { String::new() } else { format!("  [{}]", marks.join(", ")) };
    vec![format!(
        "{key} {at} {name}{role}: {tag}{}{}{}{}",
        if m["withdrawn"].is_null() { cut.text(&word(m, "text").to_owned(), 160) } else { format!("~{}~", word(m, "text")) },
        if m["to_label"].is_null() { String::new() } else { format!(" → {}", word(m, "to_label")) },
        mark_part,
        reply_part
    )]
}
