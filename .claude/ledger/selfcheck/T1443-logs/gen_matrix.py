#!/usr/bin/env python3
"""Writes selfcheck/T1443-matrix.tsv (the table of combinations before the page and the rows).
Dimensions: what (event or act) | where (part) | state (conductor, slots, budget, session, PM run) | version | tried or read | answer (CD rows).
Run: python3 gen_matrix.py ../T1443-matrix.tsv
"""
import sys
V = "claude 2.1.358; node 26.15.1; rust 1.100.1; tools/pm suite"
rows = []
def a(what, where, state, tried, answer):
    rows.append((what, where, state, V, tried, answer))

# config / identity / tables
a("load conductor.toml from main", "pm-server conductor (load.rs)", "absent / enabled=false / enabled=true", "read: code load.rs:34-38, machines.toml; model §config", "CD1")
a("load conductor.toml fault", "pm-server conductor", "unknown key / wrong type / out of range / all at once", "model §config fault rows", "CD2, CD58")
a("conductor user row", "pm-server core (store open, set_up)", "fresh DB / form-5 DB / replay / people load", "read: store.rs:375-384, migrations; model", "CD3")
a("conductor permission set", "core permissions::set_of, roles.toml", "allowed assign/comment/machines/chat_delivery; refused others", "read: roles.toml, permissions.rs:126-160; model", "CD4")
a("new tables conductor_session, conductor_note", "core schema + history + export", "migrate up / replay / export / search", "read: schema.rs:20-60, 16.3; model", "CD5")
a("CONDUCTOR wake line", "core wake.rs KINDS + Reader::wake", "open notes / closed notes / conductor off", "read: wake.rs:212-232; live /api/wake has none today", "CD6, CD8")
a("pm conductor status|sessions|notes|close", "cli + server /api/conductor", "PM token / human / member / closed note", "read: cli/src/args.rs, server lib.rs routes; model", "CD7, CD58")
# dispatch and review loops
a("task submit → reviewer dispatch", "conductor → Request::Dispatch (core work.rs:467) → claude start", "conductor on; slot free; reviewer free", "model §dispatch; read work.rs dispatch + templates", "CD9, CD10")
a("submit, no free reviewer / no member of role", "conductor → conductor_note no_member", "all fitting roles busy / role empty; member added later", "model §dispatch no_member; read work.rs fits/choose", "CD11, CD18")
a("review pass → next task author dispatch", "conductor → dispatch next task → start", "next task todo, before_done; free author", "model §dispatch next; read workflow.toml before_done", "CD12, CD13")
a("review pass, all tasks done", "conductor leaves CLOSE to PM wake", "issue / delivery", "model §dispatch close; read wake.rs owner_lines", "CD13, CD20")
a("review return → resume author session", "conductor → claude --resume", "author bound; session not running; 1st or 2nd w/ cause", "model §dispatch return; read 2.2/2.3 + wake.rs RETURNED", "CD14, CD15")
a("second return, no cause", "conductor leaves CAUSE to PM; no resume", "review count>1, cause null", "model §dispatch cause; live wake CAUSE row read", "CD15, CD16")
a("returned, author withdrawn/none", "conductor → dispatch new author (returned accepted)", "task returned, author none", "model §dispatch return_no_author; read work.rs dispatch duty", "CD16")
a("new run vs same run", "conductor session choice", "new dispatch → new uuid; same run → resume", "model §session; read 2.3 memory rule", "CD17, CD30")
a("roles with many / no member / pm", "conductor never dispatches; PM wake", "pm, wbs, dispatcher, sprint result", "model §dispatch many; read roles.toml many", "CD18, CD19")
a("issue in todo / new work", "conductor does not choose", "issue todo, task turn, next head", "model §dispatch none; read 6.1 next", "CD19")
a("delivery chain itdesign/merge/it/docscheck/push", "conductor dispatches by template; push to PM", "delivery issue in work; free roles", "model §dispatch delivery; read delivery.toml, task-flow", "CD20")
a("sprint boundary 09:00 Tokyo", "service closes sprint and makes 收尾 issue; conductor dispatches retro coach; GOAL to PM", "result passed / not; coach free", "model §dispatch sprint; read 4.4, sprint.toml", "CD21")
a("blocked / paused issue", "conductor starts nothing; PM wake", "flag stops / wait dependency / withdrawn author", "model §dispatch blocked; live wake BLOCKED/PAUSED read", "CD22")
a("mention relay (comments 4.7)", "conductor resumes member session or leaves MENTION", "running / idle conductor session / no run / role / PM / user", "model §relay; read 4.7 table", "CD23")
a("DEAD-RUN relay", "conductor resumes session with line", "run open, session not running / running", "model §relay deadrun; read wake.rs DEAD-RUN", "CD24")
# sessions
a("invocation command line", "pm-server spawn claude -p; stdin prompt file", "specialist / PM; new / resume; flags per config", "read: cli-reference.md flags, headless.md; probe stream-json init", "CD25, CD26")
a("prompt and token", "conductor prompt file 0600", "new run token line; resume no token", "read: cli main.rs:1051-1054 first line; probe", "CD26")
a("system/init permissionMode", "claude -p stream-json child", "auto / default (auto unavailable) / missing init", "probe: init permissionMode=auto; model §session init", "CD27, CD59")
a("link run at start", "conductor → Request::LinkRun as conductor", "session new / taken by another member / manual subagent", "read: work.rs link_run, agents.rs find; model", "CD28, CD52")
a("agent ended sign / last activity", "core Agents::find overlay + team + wake", "running / ended; review/doing/returned; quiet 30/120 min", "read: agents.rs:54-72, 286-330; read.rs team; wake.rs", "CD29, CD41")
a("resume same session / new run", "conductor → claude --resume or --session-id", "same run not running / running / run ended", "model §session; read sessions.md resume", "CD30")
a("report from result", "conductor → 4.9 report intake (file + comment)", "subtype success non-empty / PM result / error / no task", "model §report; read 4.9, 16.4 author lookup", "CD31, CD52")
a("lost / crashed / failed start retry", "conductor retry table → resume or restart", "LOST sign; no result; no init; retry 0..2; then note", "model §retry; read wake.rs LOST; probe", "CD32")
a("result subtypes", "conductor reads result.subtype/is_error", "error_max_turns / error_max_budget / error_during / is_error true / stopped", "read: agent-loop.md table; probe keys", "CD33, CD34")
a("permission_denials", "conductor reads result.permission_denials", "empty / non-empty (auto denial)", "probe: denials [] on allowed Bash; read permission-modes.md", "CD34, CD35")
# permissions/hooks
a("auto mode + prompts none", "claude -p child", "routine Bash allowed / denied call / auto unavailable", "probe auto.jsonl: Bash echo ran, denials []; read permission-modes.md", "CD35, CD27")
a("hook agent test with PM_CONDUCTOR", "hooks guard.mjs, pm-hello.mjs", "agent_id set / PM_CONDUCTOR=1 agent_type != pm / PM agent_type pm / manual", "today: hooks test agent_id only; node --test new cases (hooks.log)", "CD35")
a("deny rules + worktree + add-dir", "conductor settings.json + claude cwd/add-dir", "in worktree / ledger add-dir / reference read / outside edit", "read permission-modes.md:589,656; model §permission", "CD36, CD37")
a("worktree field or folder missing", "conductor → note no_worktree", "empty / folder gone / old branch no agent file", "read: requests.rs:419 worktree field; model", "CD37")
# budget/concurrency/retry/stuck
a("daily token budget", "conductor sum over conductor_session (Tokyo day)", "0 / 79 % / 80 % / 99 % / 100 % / 101 % / next day / limit raised", "model §budget; read 6.4 day rule; probe modelUsage tokens", "CD38, CD39, CD58")
a("daily USD budget + price", "conductor + price table", "all models priced / one unpriced / daily_usd=0", "model §budget usd; read 6.4 price rule; probe costUSD", "CD38")
a("concurrency limit + order", "conductor queue", "6+1 slots; 7th pending; slot freed; order", "model §concurrency; read 1f/6.4 queue priority", "CD40, CD58")
a("wall clock / quiet stop", "conductor watches transcript mtime + pid", "30 min quiet / 120 min / test run goes_on / max_hours", "model §stuck; read 6.3 goes_on, 2.3 STALE, headless SIGINT/SIGTERM", "CD41")
a("stuck → PM/user note", "conductor_note → CONDUCTOR wake → PM wake", "each note kind; state changed closes; no auto restart", "model §stuck; read 6.3 to_the_pm", "CD42, CD60")
a("server restart adoption", "unit KillMode=process + conductor startup scan", "child alive / gone with result / gone without result", "read: units/pm-server.service, headless.md exit/SIGTERM; model", "CD43, CD59")
# PM/chat
a("PM wake items and prompt", "conductor → PM session (--agent pm)", "not running / running / no PM run / manual takeover", "model §pm; read 6.1 wake kinds, 16.5", "CD44, CD46")
a("PM dedupe and restart", "conductor memory set of told keys", "same line next round / gone and back / restart / PM no action", "model §pm dedupe; read 16.5 digest/wake", "CD45")
a("PM run token ownership", "hello request as pm + memory", "no run / own session / manual PM session / restart", "read: work.rs:349-390 hello; model", "CD46")
a("chat outbox member", "conductor → chat::claim/sent/failed (16.5)", "ready false / idle session / running / no session / no run / retired", "model §chat; read 16.5, 16.10", "CD47, CD48, CD57")
a("chat outbox PM", "conductor → PM wake", "ready / digest not due / PM running", "model §chat pm; read 16.6 digest", "CD49, CD56")
a("user talks to PM from chat", "chat → outbox → PM prompt → pm chat send", "direct / channel / decision answer", "model §chat pm; read 16.5, 16.7", "CD56")
a("dispatcher duties machines", "conductor → machine requests (6.3)", "reporter/memory/disk/delivery/long_wait/near_end/held_idle vs PM-owned", "read: 6.3 table, machines.rs problems.rs; live MACHINE line", "CD50")
a("fallback conductor off / on", "conductor enabled flag in conductor.toml", "off at start / on→off / off→on / manual PM session", "model §fallback; read 6.3 to_the_pm, 16.5 manual delivery", "CD51, CD52")
a("cost audit + usage mapping", "conductor_session.tokens + usage import", "success / crash no modelUsage / session file same id", "read: 6.4 usage rule, usage.py; probe modelUsage keys", "CD53")
a("refused request starts nothing", "conductor order: request then process", "dispatch refusal / budget / slot / worktree / hook denial", "model §order; read store.rs send transaction", "CD54")
a("texts and docs today", "DESIGN 6, 8.1, 12, 13, 16.5/16.8; skills; agents", "manual mode today vs conductor on", "grep recorded in T1443-design.tsv told lines; live wake today", "CD55")
a("limits at edges", "conductor config and rules", "boundaries (0.79/0.80, at/above, retry 0/1/2, missing toml)", "model §limits; read load.rs, machines.rs Limits::parse", "CD58")
a("install and auth of the service", "install.sh, unit EnvironmentFile, PATH", "auth present / absent / claude missing / rehearsal unit", "read: units/pm-server.service, install.sh; claude auth status; env names", "CD59")
# what is not applicable
a("run / compiled / Java / check / graph of COBOL programs", "not applicable: tools/pm is Rust + web + node hooks, tested by cargo test and node --test (DESIGN 16.13)", "n/a", "n/a", "none: not a COBOL area")
a("dialect / manual page IDs", "not applicable: the manual here is the Claude Code documentation (read 2027-01-02) and measurements of claude 2.1.358", "n/a", "T1443.md study", "none: tool design")
header = ("# dimensions: what (event or act) | where (part) | state (conductor, slots, budget, session, PM run) | version | tried or read | answer (CD rows)\n"
          "# run / compiled / Java / check / graph: not applicable - tools/pm is a Rust service with node hooks (DESIGN 16.13, 17.12)\n")
with open(sys.argv[1], "w") as f:
    f.write(header)
    f.write("what\twhere\tstate\tversion\ttried or read\tanswer\n")
    for row in rows:
        f.write("\t".join(row) + "\n")
print(len(rows), "rows")
