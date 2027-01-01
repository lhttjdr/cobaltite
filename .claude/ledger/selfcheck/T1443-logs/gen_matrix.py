#!/usr/bin/env python3
"""Writes selfcheck/T1443-matrix.tsv (the table of combinations before the page and the rows).
Dimensions: what (event or act) | who (specialist session / PM session / manual PM / manual subagent / human) | where (part) |
state (conductor, budget at limit, slots, session, PM run, hook env) | version | tried or read | answer (CD rows).
The round-2 dimension added: "who" (specialist vs PM session vs manual subagent/top-level) and "at a limit/boundary" (budget
limit with the PM wake due, slot full, quiet/stop threshold, init wait).
The round-3 dimensions: PM run state (none / own linked with token in memory / own unlinked / restart without token / manual
another session / manual null agent_id) and the 09:00 day boundary (running and ended sessions across it).
The round-4 dimension: place of the delivery way: the manual PM's CLI row (pm chat claim/sent in 16.11) against the API's
How (16.10), 16.4 item 8, 16.5 and 17.9, for wake, manual and session.
Run: python3 gen_matrix.py ../T1443-matrix.tsv
"""
import sys
V = "claude 2.1.358; node 26.15.1; rust 1.100.1; tools/pm suite"
rows = []
def a(what, where, state, tried, answer):
    rows.append((what, where, state, V, tried, answer))

# config / identity / tables
a("load conductor.toml and settings.json from main", "pm-server conductor (load.rs)", "absent / enabled=false / enabled=true / settings copied to ~/.cobaltite/pm/conductor (0600) / dirty main checkout", "read: code load.rs:34-38, machines.toml; model §config", "CD1")
a("load conductor.toml fault", "pm-server conductor", "unknown key / wrong type / out of range (quiet_minutes, stop_minutes) / all at once; own_line not note", "model §config fault rows", "CD2, CD58")
a("conductor user row", "pm-server core (store open, set_up)", "fresh DB / form-5 DB / replay / people load", "read: store.rs:375-384, migrations; model", "CD3")
a("conductor permission set and PM id", "core permissions::set_of, roles.toml; SQL user id", "set_of -> conductor; all 15 Permissions: 3 allowed (assign, comment, machines) + 12 refused; chat via chat::may (16.8 column): read outbox only + claim/sent/failed/retry/drop, no move/unplaced/messages; PM user shen-yan not 'pm'", "read: roles.toml, permissions.rs:13-31,144-147; 16.8/16.10; model CD4", "CD4, CD69")
a("new tables conductor_session, conductor_note", "core schema + history + export", "migrate at merged-tree number (0006..0010 listed) / model,version columns / at vs began / partial unique running / note act columns", "read: schema.rs:20-60, 16.3; model", "CD5, CD53")
a("CONDUCTOR wake line", "core wake.rs KINDS + Reader::wake", "open notes / closed notes / conductor off / config fault own_line", "read: wake.rs:212-232; live /api/wake has none today", "CD6, CD8")
a("pm conductor status|sessions|notes|close|resume --new", "cli + server /api/conductor", "PM member / human / specialist with Comment / closed note / act=new_run", "read: cli/src/args.rs, server lib.rs routes, 16.8 admin wording; model", "CD7, CD58, CD67")
# dispatch and review loops
a("task submit -> reviewer dispatch", "conductor -> Request::Dispatch (core work.rs:467) -> claude start", "conductor on; slot free; reviewer free", "model §dispatch; read work.rs dispatch + templates", "CD9, CD10")
a("submit, no free reviewer / no member of role; several fitting roles", "conductor -> conductor_note no_member", "all fitting roles busy with members / one role empty / many roles skipped", "model §dispatch no_member; read work.rs fits/choose", "CD11, CD18, CD66")
a("review pass -> next task author dispatch", "conductor -> dispatch next task -> start", "next task todo, before_done; free author", "model §dispatch next; read workflow.toml before_done", "CD12, CD13")
a("review pass, all tasks done", "conductor leaves CLOSE to PM wake", "issue / delivery", "model §dispatch close; read wake.rs owner_lines", "CD13, CD20")
a("review return -> resume author session", "conductor -> claude --resume (probe 6)", "author bound conductor session; session not running; 1st or 2nd w/ cause", "model §dispatch return; read 2.2/2.3 + wake.rs RETURNED; probe 6", "CD14, CD15")
a("second return, no cause + RETURNED line", "conductor leaves CAUSE to PM; no resume", "review count>1, cause null; wake.rs prints RETURNED too", "model §dispatch cause; live wake CAUSE row read", "CD15, CD62")
a("returned, author withdrawn/none", "conductor -> dispatch new author (returned accepted); cd-1 reach", "task returned, author none", "model §dispatch return_no_author; read work.rs dispatch duty", "CD16")
a("new run vs same run", "conductor session choice", "new dispatch -> new uuid; same run -> resume; run with no invocation yet", "model §session; read 2.3 memory rule; probes 5-6", "CD17, CD30")
a("roles with many / no member / pm", "conductor never dispatches; PM wake", "pm, wbs, dispatcher many=true; process-coach single many=false", "model §dispatch many; read roles.toml many", "CD18, CD19, CD21")
a("issue in todo / new work", "conductor does not choose", "issue todo, task turn, next head", "model §dispatch none; read 6.1 next", "CD19")
a("delivery chain itdesign/merge/it/docscheck/push", "conductor dispatches by template; push to PM", "delivery issue in work; free roles; docscheck incl pm", "model §dispatch delivery; read delivery.toml, task-flow", "CD20")
a("sprint boundary 09:00 Tokyo", "service closes sprint and makes 收尾 issue; conductor dispatches retro coach; GOAL to PM", "result passed / not; coach free (single)", "model §dispatch sprint; read 4.4, sprint.toml", "CD21")
a("blocked / paused issue", "conductor starts nothing; PM wake", "flag stops / wait dependency / withdrawn author", "model §dispatch blocked; live wake BLOCKED/PAUSED read", "CD22")
a("mention relay (comments 4.7)", "conductor resumes member session or leaves MENTION", "running / idle conductor session / no run / role / PM / user", "model §relay; read 4.7 table", "CD23")
a("DEAD-RUN relay", "conductor resumes session with line", "run open, session not running / running", "model §relay deadrun; read wake.rs DEAD-RUN", "CD24")
# sessions
a("invocation command line", "pm-server spawn claude -p; stdin prompt file", "specialist / PM; new (--session-id) / resume (--resume) / flags per config; settings materialized from main", "read: cli-reference.md flags, headless.md; probes 5-6 real flags", "CD25, CD26")
a("prompt and token", "conductor prompt file 0600 deleted after init; transcript", "new run token line + task statement / PM already registered / resume no token; token in transcript", "read: cli main.rs:1051-1054; probes 5-6 transcript 0600 first user line; model", "CD26, CD64")
a("system/init permissionMode and init wait", "claude -p stream-json child, synchronous wait <=20s", "auto / default (auto unavailable) / no init 20s / exit before init", "probes 5-6 init first line permissionMode auto; model §session init", "CD27, CD59, CD65")
a("link run at start", "conductor -> Request::LinkRun as conductor", "session new / taken by another member / manual subagent", "read: work.rs link_run, agents.rs find; model", "CD28, CD52")
a("agent ended sign / last activity / board holder", "Agents shared snapshot: find + since -> team, wake, board has_it", "running / ended; across the 09:00 day change: running rows stay, ended rows of open runs stay (LOST/RETURNED), closed-run ended rows of yesterday drop; ended rows of the day; review/doing/returned; quiet after quiet_minutes 30, STALE after stop_minutes 120; alive/seen; shared Arc in service.config.agents and Outside, borrowed by Around and &Agents methods", "read: agents.rs:19, 54-72, 286-330; rows.rs:197; board.rs:101,284; read.rs:381; wake.rs:284; 17.5; model CD29, CD73", "CD29, CD41, CD69, CD73")
a("resume same session / new run", "conductor -> claude --resume or --session-id", "same run not running / running / run ended / new run by PM order", "model §session; probe 6 --resume --agent accepted; sessions.md", "CD30")
a("report from result", "conductor -> 4.9 report intake (file + comment)", "subtype success non-empty / PM result / error / no task / intake failure", "model §report; read 4.9, 16.4 author lookup", "CD31, CD52, CD63")
a("lost / crashed / failed start / reviewer LOST / returned not resubmitted / LOST no agent", "conductor retry table -> resume or restart", "LOST sign; no result; no init; missing agent file; retry 0..2; then note", "model §retry; read wake.rs LOST; probe", "CD32, CD62")
a("result subtypes and PM session stop", "conductor reads result.subtype/is_error", "error_max_turns / error_max_budget / error_during / is_error true / stopped / PM stopped / auth error", "read: agent-loop.md table; probe keys", "CD33, CD34")
a("permission_denials", "conductor reads result.permission_denials", "empty / non-empty (auto denial)", "probe: denials [] on allowed Bash; read permission-modes.md", "CD34, CD35")
# permissions/hooks
a("auto mode + prompts none", "claude -p child", "routine Bash allowed / denied call / auto unavailable", "probe 5: Bash echo ran, denials []; read permission-modes.md", "CD35, CD27")
a("hook agent test with PM_CONDUCTOR and who", "hooks guard.mjs, pm-hello.mjs", "agent_id set (manual subagent: box.sh up/down/destroy denied) / PM_CONDUCTOR=1 agent_type != pm (conductor specialist, start & resume: box.sh destroy denied too) / PM session agent_type pm (with PM_CONDUCTOR=1: up/down pass, box.sh destroy asks) / manual top-level (no env: destroy asks)", "measured probes 5-6 real hook inputs in probes.log; node --test guard.mjs today (agent_id destroy = deny, no agent destroy = ask); node --test new cases; model", "CD35, CD70")
a("deny rules + worktree + add-dir", "conductor settings.json from main + ~/.cobaltite/pm/conductor/** deny", "in worktree / ledger add-dir / reference read / conductor prompt dir / outside edit", "read permission-modes.md; model §permission", "CD36, CD37")
a("worktree field or folder missing; agent file missing", "conductor -> note no_worktree / pre-check note error", "empty / folder gone / non-git not checked / old branch no agent file (no spawn, no retry)", "read: requests.rs:419 worktree field; model", "CD37")
# budget/concurrency/retry/stuck
a("daily token budget", "conductor sum over conductor_session (day 09:00-09:00 Tokyo, sprint::day_of)", "0 / 79 % / 80 % / 99 % / 100 % / 101 % / warn words tokens, money, both (one note a day) / unknown rows {} / day no rows / 09:00 day change / limit raised", "model §budget; read 6.4 day rule, sprint.rs:16-25; probe modelUsage tokens", "CD38, CD39, CD58")
a("budget limit with the PM wake due", "conductor gate: specialists stopped, PM session exempt", "tokens limit / USD limit / PM not running / note + PM item due / limit raised", "model §budget pm-exempt; read 17.4 order, 17.7, 17.8", "CD61")
a("daily USD budget + price words", "conductor USD gate and notes", "all models priced / one unpriced / unknown rows / daily_usd=0 / tokens vs usd key and words (spent and money limit two decimals) / warn money and both", "model §budget usd; read 6.4 price rule; probe costUSD", "CD38, CD39, CD61")
a("concurrency limit + order + claim timing", "conductor evaluate -> slots -> execute", "6+1 slots; 7th pending; slot freed; order; chat claim only right before start; 10-min note", "model §concurrency (one slot busy, slot freed, pending order); read 1f/6.4", "CD40, CD58")
a("wall clock / quiet stop thresholds", "conductor watches transcript mtime + pid; sign()/wake.rs thresholds", "29/30/31 quiet; 119/120/121 stop -> STALE; test run goes_on; max_hours; config quiet_minutes/stop_minutes", "model §stuck; read 6.3 goes_on, 2.3 table, agents.rs sign, wake.rs; probe exit/SIGTERM", "CD41")
a("stuck -> PM/user note and remedies", "conductor_note -> CONDUCTOR wake -> PM wake; pm conductor resume --new", "each note kind; specialist vs PM words; note close auto/PM; act=new_run -> NewRun token -> start; no auto restart", "model §stuck; read 6.3 to_the_pm; work.rs resume refuses pm", "CD42, CD60, CD67")
a("server restart adoption", "unit KillMode=process + conductor startup scan + partial index", "child alive / gone with result / gone without result / two rows running one session", "read: units/pm-server.service, headless.md exit/SIGTERM; model", "CD43, CD53, CD59")
# PM/chat
a("PM wake items and prompt", "conductor -> PM session (--agent pm); PM user shen-yan", "not running / running / no PM run / manual takeover / new prompt already registered / chat keys failed on start failure", "model §pm; read 6.1 wake kinds, 16 intro (shen-yan), 16.5", "CD44, CD46, CD64")
a("PM dedupe and restart", "conductor memory set of told keys", "same line next round / gone and back / restart / PM no action", "model §pm dedupe; read 16.5 digest/wake", "CD45")
a("PM run token ownership", "hello request as pm (the_member -> shen-yan) + memory + transcript", "no open run (hello, new session, no TAKEOVER) / own run linked + token in memory (second wake: no hello, resume, prompt alone, no TAKEOVER) / own run agent_id null + token in memory (start failed before init: no hello, same session) / restart (no token memory, own session or null: hello take_over, new session, TAKEOVER) / manual run another session (no hello, no wake) / manual null agent_id (hello take_over) / token in transcript", "read: work.rs:349-390 hello, store.rs the_member; 17.8; model CD46, CD71, CD72, CD64", "CD46, CD71, CD72, CD64")
a("chat outbox member", "conductor -> chat::claim/sent/failed (16.5, 16.8 column)", "ready false / idle session / run no invocation / running / non-conductor run / no run / retired", "model §chat; read 16.5, 16.8, 16.10", "CD47, CD48, CD57")
a("chat outbox PM", "conductor -> PM wake, claim in same step", "ready / digest not due / PM running / PM start fails after claim", "model §chat pm; read 16.6 digest", "CD49, CD56")
a("manual PM chat delivery how", "manual PM session -> pm chat claim/sent (16.5, 16.11)", "claim no --how; sent --how wake / manual / session (API and CLI How keep session; neither conductor nor manual PM sets it; manual PM sets only wake or manual)", "model CD57; read 16.4 item 8, 16.5, 16.10, 16.11, 17.9; grep --how in DESIGN", "CD57, CD51")
a("user talks to PM from chat", "chat -> outbox -> PM prompt -> pm chat send", "direct / channel / decision answer", "model §chat pm; read 16.5, 16.7", "CD56")
a("dispatcher duties machines", "conductor -> Service::machine_act (same fn as HTTP), Problem typed act", "reporter/network/memory/disk/delivery/long_wait/near_end/held_idle vs PM-owned silent/idle/money; stuck owner user/PM", "read: 6.3 table, machines.rs:173-247, problems.rs:20-50, 136-142, 203-215; live MACHINE line", "CD50, CD68")
a("fallback conductor off / on", "conductor enabled flag in conductor.toml", "off at start / on->off / off->on / manual PM session", "model §fallback; read 6.3 to_the_pm, 16.5 manual delivery", "CD51, CD52")
a("cost audit + usage mapping + audit table", "conductor_session.tokens, model, claude_code_version, at/began + usage import", "success / crash no modelUsage / session file same id / running unique", "read: 6.4 usage rule, usage.py; probe modelUsage keys", "CD53")
a("refused request starts nothing; one order", "conductor order: endings, dispatcher, budget, evaluate, slots, execute", "dispatch refusal / budget / slot / worktree / agent file / hook denial", "model §order; read store.rs send transaction", "CD54")
a("texts and docs today", "DESIGN 6, 8.1, 12, 13, 16.5/16.8; skills; agents pm.md", "manual mode today vs conductor on; cd-2 pm.md hello/dispatch lines, cd-3 chat lines", "grep recorded in T1443-design.tsv told lines; live wake today", "CD55")
a("limits at edges", "conductor config and rules", "boundaries (0.79/0.80, at/above, retry 0/1/2, quiet/stop, missing toml = off)", "model §limits; read load.rs, machines.rs Limits::parse", "CD58")
a("install and auth of the service", "install.sh, unit EnvironmentFile %h/.config/cobaltite/claude.env 0600, PATH", "auth present / absent / claude missing / rehearsal unit / words of note config", "read: units/pm-server.service, install.sh; claude auth status; env names; model", "CD59")
a("report lines NO-REPORT/UNPLACED/FILES", "wake.rs lines vs conductor sessions", "conductor session / non-conductor run / intake failure", "model §report; read 4.9 lines", "CD63")
# what is not applicable
a("run / compiled / Java / check / graph of COBOL programs", "not applicable: tools/pm is Rust + web + node hooks, tested by cargo test and node --test (DESIGN 16.13)", "n/a", "n/a", "none: not a COBOL area")
a("dialect / manual page IDs", "not applicable: the manual here is the Claude Code documentation (read 2027-01-02) and measurements of claude 2.1.358", "n/a", "T1443.md study", "none: tool design")
header = ("# dimensions: what (event or act) | where (part) | state (conductor, budget at limit, slots, session, PM run, hook env) | version | tried or read | answer (CD rows)\n"
          "# round-2 dimension added: who (specialist session / PM session / manual PM / manual subagent / manual top-level / human) and at a limit or boundary; the table below carries both in 'state'\n"
          "# round-3 dimension added: PM run state (none / own linked / own unlinked / restart / manual / manual null) and the 09:00 Tokyo day boundary; carried in 'state'\n"
          "# round-4 dimension added: place of the delivery way (manual PM's CLI row 16.11 against the API's How, 16.4 item 8, 16.5, 17.9) for wake / manual / session; carried in 'state'\n"
          "# run / compiled / Java / check / graph: not applicable - tools/pm is a Rust service with node hooks (DESIGN 16.13, 17.12)\n")
with open(sys.argv[1], "w") as f:
    f.write(header)
    f.write("what\twhere\tstate\tversion\ttried or read\tanswer\n")
    for row in rows:
        f.write("\t".join(row) + "\n")
print(len(rows), "rows")
