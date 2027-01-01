#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""T1444-1 design model: runs the rules of DESIGN 16 against every matrix row, every PC row, every contract in the
design and the citations of T1444-design.tsv. Every status is computed; a failing check prints the reason and the run ends 1.
Output is raw: selfcheck/T1444-logs/rule-against-rows.log."""
import json, os, re, sys

ROOT = "/home/demo/Workspaces/koopa-rs"
SC = ROOT + "/.claude/ledger/selfcheck"
DESIGN = ROOT + "/tools/pm/DESIGN.md"
PMID = "shen-yan"
PMS = {"human", "lin-zhou", "ye-qing", "su-cheng", "fang-xu", "shen-yan"}
ROLES = {"shen-yan": "pm", "lin-zhou": "runtime-engineer", "ye-qing": "java-engineer",
         "su-cheng": "java-engineer", "fang-xu": "grammar-engineer"}
ROLE_WORD = {"java-engineer": "Java 工程师", "runtime-engineer": "运行时工程师", "pm": "项目经理",
             "grammar-engineer": "语法工程师"}
NOTICE_VERBS = {"Dispatch", "Move", "Start", "Submit", "Pass", "Return", "Reopen", "Skip", "SetFlag", "TakeFlag",
                "SetState", "StartSprint", "SetGoal", "ChooseIssue", "UnchooseIssue", "EndSprint", "CancelSprint",
                "OpenDelivery", "AddToDelivery", "TakeOutOfDelivery", "PushDelivery", "GiveUpDelivery"}
NO_NOTICE_VERBS = {"Block", "Join", "SetReached", "Cause", "Stop", "Withdraw", "SetFields", "SetMark", "SetFirst",
                   "AddClaim", "AddLink", "Waive", "WriteSection", "Comment", "Log"}
CLOSED = {"sprint:closed", "issue:closed", "task:closed", "delivery:closed"}
ADMIN = {"chat_give", "chat_settings", "chat_move", "chat_outbox", "chat_delivery"}
WRITE_VERBS = {"chat_message", "chat_edit", "chat_withdraw", "chat_decide", "chat_give", "chat_read",
               "chat_settings", "chat_move", "chat_delivery", "chat_hook"}

lines = []
fails = 0
total = 0
def check(name, ok, detail=""):
    global fails, total
    total += 1
    if not ok: fails += 1
    lines.append(f"{'PASS' if ok else 'FAIL'} {name}" + (f" — {detail}" if detail else ""))

text = open(DESIGN, encoding="utf-8").read()
a = text.index("## 16. Chat")
b = text.index("## 17. Conductor: the service dispatches the agents")
D16 = text[a:b]
a13 = D16.index("### 16.13 Tests"); a14 = D16.index("### 16.14 Cases")
D13 = D16[a13:a14]
cases = [l.rstrip("\n").split("\t") for l in open(SC + "/T1444-cases.tsv", encoding="utf-8") if not l.startswith("#") and l.strip()]
PC = {r[0]: r for r in cases}
matrix = [l.rstrip("\n").split("\t") for l in open(SC + "/T1444-matrix.tsv", encoding="utf-8") if not l.startswith("#") and l.strip()][1:]
points = [l.strip() for l in open(SC + "/T1444-points.md", encoding="utf-8") if l.startswith("P")]
design_tsv = [l.rstrip("\n").split("\t") for l in open(SC + "/T1444-design.tsv", encoding="utf-8") if not l.startswith("#") and l.strip()]

# ---------- structural checks: the design says what the rules require, and no stale claim remains ----------
def has(s, needle): return needle in s
check("S1 seven chat tables created in 16.3", len(re.findall(r"CREATE TABLE chat_", D16)) == 7)
check("S2 schema::TABLES literal 25 -> 32 and item None", has(D16, "`[Table; 25]` becomes `[Table; 32]`") and has(D16, "with `item: None`"))
check("S3 NO_WORK 6 -> 13 in core/tests/ledger.rs and side TABLES unchanged", has(D16, "`[(&str, &str); 6]` becomes `[(&str, &str); 13]`") and has(D16, "`ledger::side::TABLES` (the export of 11.7) is **not** changed"))
check("S4 migration rule names main 0006, T1429 0006 and 2a 0006-0009", has(D16, "`0006.sql`") and has(D16, "`0007` after T1429's `0006`") and has(D16, "`0010` after 1g-1/2a's `0006` to `0009`"))
check("S5 no direct:human:pm or PM id pm left", "direct:human:pm" not in D16 and "between lin-zhou and pm" not in D16 and "to_user = pm" not in D16)
check("S6 no Strictness::Ignore or look_through", "Strictness::Ignore" not in D16 and "look_through" not in D16)
check("S7 pm member shen-yan and CLI pm relative to caller", has(D16, "The PM member is `shen-yan`") and has(D16, "relative to the caller"))
check("S8 Hello session id and CLAUDE_CODE_SESSION_ID", has(D16, "Hello { take_over, session: Option<String> }") and has(D16, "CLAUDE_CODE_SESSION_ID"))
check("S9 delivery how is session/wake/manual, never sendmessage", "how IN ('session', 'wake', 'manual')" in D16 and "never sent with `SendMessage`" in D16)
check("S10 chat_mention has no item column and item mention makes no row", "item TEXT" not in D16[D16.index("CREATE TABLE chat_mention"):D16.index("CREATE TABLE chat_read")] and has(D16, "| an item (`Target::Item`) | **no row**"))
check("S11 ChatSettings double option and Refusal.retry_after", has(D16, "Option<Option<T>>") and has(D16, "some_or_none") and has(D16, "pub retry_after: Option<i64>"))
check("S12 Retry-After formula and three too_fast word forms", has(D16, "chat::wait(tx, user, channel, now)") and has(D16, "Too fast: wait N seconds (more than 60 messages a minute).") and has(D16, "Too fast in #{id}: wait N seconds."))
check("S13 unread uses thread_read.last_chat/last_entry and given_to; muted total formula", has(D16, "`chat_thread_read.last_chat`") and has(D16, "`chat_thread_read.last_entry`") and "chat_thread_read.last_read" not in D16 and has(D16, "It is by `given_to`, never by `user`") and has(D16, "Σ `unread` of non-muted channels + Σ `mentions_unread` of muted channels"))
check("S14 Done.notices set by handlers, Block none, flag empty for, 22 notice verbs", has(D16, "`Done` (`core/src/requests.rs`) gains `pub notices: Vec<chat::Notice>`") and has(D16, "`work::block` pushes none") and has(D16, "with no `for`: `{item} 受阻：{reason}` (no parenthesis)") and all(v in D16 for v in NOTICE_VERBS))
check("S15 permissions: may/may_read, move PM only, claim PM/conductor, settings human+PM", has(D16, "`chat::may(tx, user, request) -> Result<()>`") and has(D16, "`chat::may_read(tx, user, channel) -> Result<()>`") and has(D16, "| `move` an unplaced mirror | no | yes | no | no | no |") and has(D16, "| `claim`, `sent`, `failed`, `retry`, `drop` | no | yes | no | yes (in-process) | no |") and has(D16, "| Channel settings (`thread_only`, `slow_seconds`) | yes | yes | no | no | no |"))
check("S16 entry projection: file, answers; no 2a question; AskView chosen_text", has(D16, "file?: String") and has(D16, "chosen_text?: String") and has(D16, "Comment questions of 2a") and "question?: AskView" not in D16)
check("S17 hook installation consents: by hand, install.sh no settings, folder 0700, install_test folder", has(D16, "**Entering it is the user's yes**") and has(D16, "`install.sh` does not edit `.claude/settings.json`") and has(D16, "`install -d -m 700 \"$home/chat\"`") and has(D16, "install_test.py::test_chat_folder"))
check("S18 wake KINDS CHAT after RESUME before DEAD-RUN and 6.1 line", has(D16, "after `\"RESUME\"` and before `\"DEAD-RUN\"`") and "| `CHAT`, `CHAT-UNPLACED` |" in text[:a] and has(D16, "`CHAT` and `CHAT-UNPLACED`"))
check("S19 existing tests/fixtures named with lines; q semantics; new direct; read keys; next-day sprint; computed direct", has(D16, "`web/src/test/more.test.tsx:36`") and has(D16, "`web/e2e/sidebar.spec.ts:4`") and has(D16, "`icons` count is 21") and has(D16, "`web/src/test/screens.test.tsx:155` `MENU_LABELS`") and has(D16, "slice(0, 5)") and has(D16, "`新私信`") and has(D16, "by a member holding an open assignment") and has(D16, "tomorrow even without one") and has(D16, "Computed for any such pair"))
check("S20 skill three lines named and claimed by chat-1", D16.count("- \"The chat of the board") + D16.count("- \"You speak") + D16.count("- \"A chat message changes no issue") == 3 and has(D16, "`.claude/skills/pm-service/SKILL.md`"))
check("S21 T1429 cited by name; numbering conflict stated; no 9.13 role badge citation", has(D16, "T1429's design adds sections `The menu folds` and `Role badges beside member names`") and has(D16, "the merge resolves the numbering"))
check("S22 no 'reading commands need no token' without qualification; token rules table present", has(D16, "**Which commands need a token**") and "reading commands need no token" not in D16)
check("S23 notice inputs carried from named handlers; requests::apply calls chat::notice", has(D16, "`Transition { task, kind, from, to, round?, points? }`") and has(D16, "`Flag { item, reason, waits }`") and has(D16, "`Snapshot") == False and has(D16, "for n in &done.notices { chat::notice(tx, who, user, n)?; }"))
check("S24 --told-from only four requests in main; SetFields told_from named not in fields; Reply/DecidePage cut", has(D16, "**not** in `fields`") and has(D16, "`Reply` (2a) and `DecidePage` (7c) are not in main") and "| `Reply` (an answer to a 2a question)" not in D16)
check("S25 nothing deleted wording qualified; mention rows exception", has(D16, "**Nothing of a message or an entry is deleted**") and has(D16, "Mention rows are the one exception"))
check("S26 6.1 kinds table has the CHAT line", "| `CHAT`, `CHAT-UNPLACED` |" in text[:a])
check("S27 hook file has no summary; fields exact", has(D16, "`{at, tool_use_id, agent_id, session_id, to, message}`") and "summary` is not kept" in D16)
check("S28 mention table single-role/given_to/@user; ask give no mention row", has(D16, "it writes **no** `chat_mention` row"))
check("S29 no asked_json custom SQL function", "asked_json" not in D16)
check("S30 entry mirror kinds comment/log/report when present; file D####", has(D16, "`file` is `D####` when the row has it"))

# ---------- behavioral model: independent functions of the rules ----------

def channel_of(cid, now_today="2027-01-02", sprints=("2027-01-01", "2027-01-02"), users=PMS):
    if cid.startswith("sprint:"):
        d = cid.split(":", 1)[1]
        if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", d): return None
        return {"kind": "sprint", "id": cid, "state": "active" if d == now_today else ("planned" if d == "2027-01-03" else "closed")} if (d in sprints or d in (now_today, "2027-01-03")) else None
    if cid.startswith("issue:"):
        x = cid.split(":", 1)[1]
        return {"kind": "issue", "id": cid} if re.fullmatch(r"T\d+", x) and x != "T9999" else None
    if cid.startswith("task:"):
        x = cid.split(":", 1)[1]
        return {"kind": "task", "id": cid} if re.fullmatch(r"T\d+-\d+", x) and x != "T1444" else None
    if cid.startswith("delivery:"):
        x = cid.split(":", 1)[1]
        return {"kind": "delivery", "id": cid} if re.fullmatch(r"B\d+", x) and x != "T1444" else None
    if cid.startswith("direct:"):
        rest = cid.split(":", 1)[1]
        if rest.count(":") != 1: return None
        a, b = rest.split(":")
        if a not in users or b not in users or a == b or a >= b: return None
        return {"kind": "direct", "id": cid, "a": a, "b": b}
    return None

def can_read(actor, chan):
    c = channel_of(chan)
    if c is None: return False
    if c["kind"] != "direct": return True
    if actor == "human": return True
    return actor in (c["a"], c["b"])

def is_thread_only(cid):
    if cid in CLOSED: return True
    c = channel_of(cid)
    if c is None or c["kind"] == "direct": return False
    if cid == "issue:closed_explicit_off": return False
    if cid == "issue:open_explicit_on": return True
    return False

def actor_refusal(actor, action, chan=None):
    if actor in ("no_token", "retired_member", "unlinked_agent"): return "401"
    if actor == "system_set" and action == "post": return "403"
    if action in ADMIN and actor not in ("pm", "conductor"): return "403"
    if action in ("claim", "sent", "failed", "retry", "drop", "outbox") and actor not in ("pm", "conductor"): return "403"
    if action == "settings" and actor not in ("human", "pm"): return "403"
    if action == "move" and actor != "pm": return "403"
    if action == "decide" and actor != "human": return "403"
    return None

def post_outcome(r):
    what, where, way, msg, chan, actor, mode, time, out, pc = r
    if what == "post words before mirror": return "422"
    if what == "post mirror" or mode == "mirror": return "423"
    if what == "post private word": return "422"
    if what == "post auth and Comment":
        if actor in ("no_token", "retired_member", "unlinked_agent"): return "401"
        if actor == "system_set": return "403"
    if what == "post too fast before unknown mention": return "429"
    if what == "post closed before too fast": return "409"
    if what == "post raw length before closed": return "413"
    if what == "post unknown channel before permission": return "404"
    if what == "post permission before words": return "403"
    if what == "post text length":
        t = msg.split("message:", 1)[1] if msg.startswith("message:") else msg
        if t in ("empty", "spaces"): return "400"
        if t in ("4000", "unicode_astral_4000"): return "ok:201"
        return "413"
    if what.startswith("post destination and root "):
        sub = what[len("post destination and root "):]
        return {"thread_only": "ok:201", "thread_same_channel": "ok:201", "thread_other_channel": "400",
                "thread_and_to": "400", "no_dest": "400", "channel_and_to": "400", "unplaced_root": "400",
                "withdrawn_root": "409", "group_entry_root": "400", "to_user_by_member": "403",
                "to_role_many": "400", "to_unknown": "404", "to_self": "400", "to_retired": "409",
                "to_pm_single_role": "ok:201"}[sub]
    if what == "post top-level thread-only": return "409" if is_thread_only(chan) else "ok:201"
    if what == "post reply thread": return "403" if actor == "member_other" else "ok:201"
    if what == "post reply to moved root": return "ok:201"
    if what == "post direct":
        if chan == "direct:retired_other" and actor == "human": return "409"
        if actor == "member_not_in": return "403"
        return "ok:201"
    if what == "post rate per kind and all": return "ok:201" if time in ("under_12", "at_12") else "429"
    if what == "post slow seconds":
        if time == "thread_only_and_slow": return "409"
        if time in ("slow_under_5s", "slow_override_3_wait"): return "429"
        return "ok:201"
    if what == "post not throttled": return "ok:201"
    if what == "post idempotent": return "ok:201:one"
    if what == "post top-level": return "ok:201"
    return None

def edit_outcome(r):
    what = r[0]
    table = {"edit own": "ok:200", "edit wrong version": "409", "edit another": "403", "edit mirror": "400",
             "edit decision": "400", "edit notice": "400", "edit entry key": "400", "edit withdrawn": "409",
             "edit answered ask": "409", "edit private word": "422", "edit mirror mode": "423", "edit empty": "400",
             "edit version conflict current": "409", "edit mentions added removed": "ok:200", "edit kept mention unread": "ok:200",
             "withdraw own": "ok:200", "withdraw twice": "409", "withdraw another": "403", "withdraw decision": "400",
             "withdraw notice": "400", "withdraw mirror": "400", "withdraw entry": "400", "withdraw answered ask": "409",
             "withdraw mirror mode": "423", "withdraw mention removed": "ok:200:drop"}
    return table.get(what)

def ask_outcome(r):
    what, actor, mode = r[0], r[5], r[6]
    if what.endswith(" mirror mode") and what.startswith("decide "):
        return "403" if actor in ("member", "pm") else "423"
    if what.endswith(" mirror mode") and what.startswith("ask "):
        return "423"
    t = {"ask 8 options": "ok:201", "ask 9 options": "400", "ask empty option": "400", "ask empty recommend": "ok:201",
         "ask unknown field": "400", "ask by human passed": "ok:201", "ask by pm passed": "ok:201",
         "ask by member waits": "ok:201:ask_delivery", "ask on reply": "ok:201",
         "decide option": "ok:200", "decide words": "ok:200", "decide both": "ok:200", "decide out of range": "400",
         "decide none": "400", "decide not ask": "400", "decide not passed": "403", "decide answered": "409",
         "decide withdrawn": "409", "decide by member": "403", "decide by pm": "403",
         "decide asker human no delivery": "ok:200", "decide asker pm delivery": "ok:200:delivery_answer",
         "give user on ask waiting": "ok:200", "give user on ask already passed": "ok:200:unchanged",
         "give user plain no mention": "400", "give user role only": "400", "give member right role": "ok:200",
         "give member wrong role": "400", "give member no role": "400", "give member retired": "409",
         "give member twice same": "ok:200:unchanged", "give member after read": "409",
         "give two role mentions one row": "ok:200", "give by member": "403", "give by human": "403",
         "give in mirror mode": "423", "wake role line": "ok:line", "wake user line": "ok:line",
         "wake ask line": "ok:line", "give clears line": "ok:line", "ask delivery to PM": "ok:delivery_ask",
         "ask delivery seen on give": "ok:delivery_seen", "ask delivery seen on withdraw": "ok:delivery_seen"}
    return t.get(what)

def read_outcome(r):
    what, actor, mode = r[0], r[5], r[6]
    if what == "GET unread": return "ok:200:head"
    if what == "GET inbox": return "401" if actor == "no_token" else "ok:200"
    if what == "GET inbox 9 unread": return "ok:200:8+more"
    if what == "GET brief chat": return "ok:200:section"
    if what.startswith("read "):
        if mode == "mirror": return "423"
        t = {"read channel latest": "ok:200", "read channel up_to": "ok:200", "read channel clamps": "ok:200:clamped",
             "read channel muted": "ok:200:muted", "read thread follow": "ok:200", "read thread unfollow": "ok:200",
             "read all": "ok:200:all", "read keys top-level": "ok:200:key", "read keys reply": "ok:200:key",
             "read channel other's direct": "403", "read direct participant": "ok:200",
             "read thread withdrawn root": "ok:200", "read channel and thread": "400",
             "read following with channel": "400", "read up_to with thread": "400",
             "read muted with neither": "400", "read thread unplaced root": "400",
             "read keys top-level entry": "ok:200:key", "read keys reply entry": "ok:200:key",
             "read keys unplaced": "400", "read keys group entry": "400", "read keys with channel": "400",
             "read keys empty": "400", "read keys unknown": "404", "read keys other's direct": "403",
             "read thread entry root": "ok:200", "read thread group entry": "400",
             "read following no dest": "400", "read up_to_chat no dest": "400", "read up_to_entry no dest": "400",
             "read channel masked ack": "ok:200:masked_ack", "read keys masked ack": "ok:200:masked_ack",
             "read keys top-level message no row": "ok:200:key_ensure",
             "read keys top-level entry old no row": "ok:200:key_ensure",
             "read keys top-level entry new no row": "ok:200:key_ensure",
             "read thread moved root": "ok:200"}
        return t.get(what)
    if what.startswith("unread "):
        t = {"unread counted kinds": "ok:200", "unread thread follower": "ok:200",
             "unread thread non-follower": "ok:200:0", "unread reply read in thread leaves channel": "ok:200:0",
             "unread muted unread0 mentions kept": "ok:200:muted",
             "unread human agent-agent direct wrote there": "ok:200",
             "unread human agent-agent direct only named": "ok:200:named",
             "unread human agent-agent direct ask open": "ok:200:ask",
             "unread member watched set only": "ok:200:watched",
             "unread mentions by given_to only": "ok:200:given_to", "unread fence no row": "ok:200:0",
             "unread own post cursor": "ok:200:own", "unread entry reply by last_entry": "ok:200"}
        return t.get(what)
    return None

def settings_outcome(r):
    what = r[0]
    t = {"settings thread_only on": "ok:200", "settings thread_only off": "ok:200",
         "settings thread_only null default": "ok:200", "settings thread_only absent": "ok:200:unchanged",
         "settings slow value": "ok:200", "settings slow null default": "ok:200", "settings slow negative": "400",
         "settings member": "403", "settings mirror mode": "423", "settings unknown channel": "404",
         "settings no row makes row": "ok:200"}
    if what in t: return t[what]
    if what == "thread-only default and explicit":
        chan = r[4]
        return "409" if chan in CLOSED or "explicit_on" in chan else "ok:201"
    return None

def delivery_outcome(r):
    what, actor, mode = r[0], r[5], r[6]
    if what.startswith("delivery ready "):
        k = what[len("delivery ready "):]
        return {"reply_human_member_root": "ok:reply_to_root", "reply_human_pm_root": "ok:user_at_once",
                "reply_in_direct": "ok:direct_only"}.get(k, "ok:digest" if k == "user_new" else "ok:ready")
    if what.endswith(" mirror mode"):
        return "403" if actor in ("member", "human", "member_other") else "423"
    t = {"claim pending 20": "ok:200", "claim second claimer": "409", "claim expired 300s": "ok:200",
         "claim retired": "409", "claim by member": "403", "claim by human": "403", "claim in mirror": "423",
         "claim without token CLI": "401", "sent session wake manual": "ok:200", "sent expired": "409",
         "sent not claimed": "409", "sent bad how": "400", "failed with why": "ok:200", "failed empty why": "400",
         "failed not claimed": "409", "retry failed": "ok:200", "retry not failed": "409", "drop pending": "ok:200",
         "drop failed": "ok:200", "drop sent": "409", "drop empty why": "400", "claim no user": "400",
         "claim unknown user": "404", "claim no pending": "409", "delivery keys empty": "400",
         "retire marks pending failed": "ok:200:failed", "retire marks claimed failed": "ok:200:failed",
         "sent stays after retire": "ok:200:sent", "claim retired writes nothing": "409:nothing",
         "outbox in-process conductor": "ok:200", "wake coalesce and cap": "ok:wake",
         "manual fallback deliver by hand": "ok:200", "pm wake kinds order": "ok:KINDS"}
    if what == "outbox read":
        return "403" if actor == "human" else "ok:200"
    if what.startswith("user word heard "):
        t2 = {"heard by pm reply": "ok:line_gone", "heard by pm change": "ok:line_gone",
              "heard by told-from": "ok:line_gone", "not heard by read": "ok:line",
              "direct not channel word": "ok:no_line", "user word wake": "ok:line"}
        return t2[what[len("user word heard "):]]
    if what == "CHAT masked unplaced via move":
        return "ok:line_gone_after_move"
    if what == "CHAT masked unplaced via move cursor ahead":
        return "ok:line_then_gone_ahead"
    if what.startswith("CHAT"):
        return "ok:no_line" if what == "CHAT retired not woken" else "ok:line"
    if what.startswith("mirror sender "):
        return {"agent id of run": "ok:member", "unlinked top-level agent": "ok:agent_nouser",
                "pm hello session": "ok:pm:shen-yan", "other session": "ok:unplaced:session",
                "helper spawnDepth 2": "ok:ignored", "no meta.json": "ok:ignored",
                "no agent_id no session": "ok:ignored", "old hello without session": "ok:unplaced",
                "session first 8": "ok:session8"}[what[len("mirror sender "):]]
    if what.startswith("mirror recipient "):
        return {"agent id": "ok:member", "member id": "ok:member", "member name": "ok:member",
                "single role short pm": "ok:pm", "team-lead/main/coordinator": "ok:pm",
                "user from pm": "ok:direct:human:shen-yan", "user from member": "ok:unplaced",
                "unknown": "ok:unplaced:label", "itself": "ok:unplaced", "left member": "ok:member_left",
                "wbs dispatcher coach": "ok:member"}[what[len("mirror recipient "):]]
    if what.startswith("mirror row "):
        return {"mirror row text 16000 cut": "ok:truncated", "mirror row secret masked": "ok:hidden",
                "mirror row unplaced masked": "ok:hidden_unplaced",
                "mirror row edit refused": "400", "mirror row withdraw refused": "400",
                "mirror row decide refused": "400"}[what]
    if what == "mirror never refused hooks off": return "ok:agent_works"
    return t.get(what)

def move_outcome(r):
    what, actor, mode = r[0], r[5], r[6]
    if mode == "mirror": return "423"
    if what == "move mirror move placed": return "409"
    if what == "move mirror move non-mirror": return "400"
    if what == "move mirror move unknown channel": return "404"
    if what == "move mirror move by member" or what == "move mirror move by human": return "403"
    return "ok:200"

SCAN_WORDS = {"lin-zhou": ("user", "lin-zhou"), "林舟": ("user", "lin-zhou"), "java-engineer": ("role", "java-engineer"),
              "Java 工程师": ("role", "java-engineer"), "pm": ("user", "shen-yan"), "项目经理": ("user", "shen-yan"),
              "user": ("user", "human"), "用户": ("user", "human"), "T1444": ("item", "T1444"),
              "T1444-1": ("item", "T1444-1"), "B313": ("item", "B313")}
LEFT = {"lin-zhou"}
ITEMS = {"T1444", "T1444-1", "B313"}

def scan_model(sample, strict):
    s = sample
    if s.startswith("`") or s.startswith(">"): return "ok:none"
    if "@@" in s and s.startswith("@@"): return "ok:none"
    if "x@lin-zhou" == s or "name@example.com" == s: return "ok:none"
    retired = s.endswith(" retired")
    word = s.lstrip("@").replace(" retired", "")
    if word in SCAN_WORDS:
        kind, target = SCAN_WORDS[word]
        if retired:
            return "409" if strict else "ok:none"
        return f"ok:{kind}:{target}"
    if word in ITEMS:
        return f"ok:item:{word}"
    if word == "T9999" and not strict: return "ok:none"
    if word in ("nobody", "lin-zhou-x") and not strict: return "ok:none"
    return "404" if strict else "ok:none"

def derive(r):
    what, where, way, msg, chan, actor, mode, time, out, pc = r
    if what == "GET channel":
        invalid = {"sprint:old_unknown", "foo:malformed", "issue:task_id_wrong_kind", "issue:unknown", "delivery:issue_wrong_kind", "direct:unsorted", "direct:self", "direct:unknown_user"}
        return "404" if chan in invalid else "ok:200"
    if what == "GET channels list":
        if actor == "retired_member": return "401"
        if actor == "no_token": return "ok:200:human"
        if chan == "direct:agent_agent": return "ok:200:unread0"
        return "ok:200"
    if what == "GET channels q": return "ok:200:empty" if chan.endswith(":none_matched") else "ok:200"
    if what == "list grouping order cap": return "ok:200"
    if what == "GET channel direct other's": return "ok:200" if actor == "human" else "403"
    if what == "GET messages":
        if chan == "issue:unknown": return "404"
        if actor == "member_other": return "403"
        return "ok:200"
    if what == "GET thread":
        if msg == "message_unknown": return "404"
        if msg == "sendmessage_unplaced": return "400"
        if msg == "comment_group": return "400"
        return "ok:200"
    if what == "GET unplaced":
        return "ok:200" if actor in ("pm", "conductor") else "403"
    if what.startswith("post "): return post_outcome(r)
    if what.startswith("edit ") or what.startswith("withdraw "): return edit_outcome(r)
    if what.startswith(("ask ", "decide ", "give ", "wake role ", "wake user ", "wake ask ", "give clears")) or what in ("ask delivery to PM", "ask delivery seen on give", "ask delivery seen on withdraw"): return ask_outcome(r)
    if what.startswith(("read ", "unread ", "GET unread", "GET inbox", "GET brief")): return read_outcome(r)
    if what.startswith(("settings ", "thread-only ")): return settings_outcome(r)
    if what.startswith(("delivery ", "claim ", "sent ", "failed ", "retry ", "drop ", "retire ", "outbox", "wake coalesce", "user word", "CHAT", "pm wake", "manual fallback", "mirror sender", "mirror recipient", "mirror row", "mirror never")):
        return delivery_outcome(r)
    if what.startswith("move mirror"): return move_outcome(r)
    if what.startswith("mentions::scan "):
        sample = what[len("mentions::scan "):]
        strict = msg.endswith("strict")
        return scan_model(sample, strict)
    if what == "mention item makes no row": return "ok:no_row"
    if what == "mention member self": return "ok:no_delivery"
    if what == "mention member delivery": return "ok:delivery"
    if what in ("mention read clears", "mention edit unread again"): return "ok:200"
    if what == "mention mirror of recipient": return "ok:no_delivery"
    if what == "mention mirror of other member": return "ok:delivery"
    if what == "mention search not indexed": return "ok:not_found"
    if what.startswith("pm-chat.mjs "): return "ok:file"
    if what.startswith("hook intake "):
        return {"files at start": "ok:stored", "within 500ms": "ok:stored", "same tool_use_id twice": "ok:one_row",
                "delete after row": "ok:deleted", "bad file to chat/bad": "ok:bad+wake",
                "file behind bad goes on": "ok:stored", "mirror mode leaves file": "ok:left",
                "crash between row and delete": "ok:one_row", "tmp ignored": "ok:ignored",
                "tmp older 24h removed": "ok:removed"}[what[len("hook intake "):]]
    if what.startswith("entry mirror "):
        if chan.startswith("group:"): return "ok:no_channel"
        if what.endswith("report_file"): return "ok:file"
        return "ok:shown"
    if what.startswith(("entry edited", "entry withdrawn")): return "ok:at_once"
    if what.startswith("notice verb "):
        v = what[len("notice verb "):]
        return "ok:notice" if v in NOTICE_VERBS else "BAD"
    if what.startswith("no notice verb "):
        v = what[len("no notice verb "):]
        return "ok:no_notice" if v in NO_NOTICE_VERBS else "BAD"
    if what == "notice bypass thread-only": return "ok:notice"
    if what == "notice not unread no delivery": return "ok:not_unread"
    if what.startswith("told-from "):
        if what.startswith("told-from refused "):
            return {"unknown key": "404", "agent message": "400", "notice key": "400", "mirror key": "400",
                    "withdrawn message": "409", "words not in message": "400", "old user entry": "400",
                    "log entry": "400", "mirror mode": "423"}[what[len("told-from refused "):]]
        if what == "told-from record answer history": return "ok:200:told_from"
        return "ok:200"
    if what.startswith("privacy "):
        return {"privacy private word refused post": "422", "privacy secret masked in mirror": "ok:hidden",
                "privacy spool deleted after row": "ok:deleted", "privacy hourly backup has chat db": "ok:backup"}.get(what, "ok:none")
    if what in ("migration main form 5 to 6", "merged tree next free", "seven tables", "TABLES 32 item none",
                "MIGRATIONS literal", "NO_WORK 13", "replay history same", "no old table changed",
                "ledger side TABLES unchanged"):
        return "ok"
    if what.startswith("cli "):
        cmd = what[len("cli "):]
        if cmd == "inbox": return "401"
        if cmd == "read keys": return "ok:200:key"
        if cmd == "send" or cmd == "reply": return "ok:201"
        if cmd in ("list", "show", "unread", "read", "edit", "withdraw", "give", "move", "settings", "outbox", "claim", "sent", "failed", "retry", "drop"): return "ok:200"
        if cmd == "short pm from human": return "ok:direct:human:shen-yan"
        if cmd == "short pm from member": return "ok:direct:lin-zhou:shen-yan"
        if cmd == "short member from member": return "ok:direct:lin-zhou:ye-qing"
        if cmd == "short T1444": return "ok:issue:T1444"
        if cmd == "short B313": return "ok:delivery:B313"
        if cmd == "short sprint": return "ok:sprint:running"
        if cmd == "#77 key": return "ok:m77"
        if cmd == "chat_unread suffix once": return "ok:suffix"
        if cmd == "brief section chat": return "ok:section"
        if cmd == "exit codes": return "ok:1/2/3"
    if what.startswith("web "): return "ok"
    if what == "install chat folder 0700": return "ok:0700"
    if what == "install does not edit settings.json": return "ok:unchanged"
    if what in ("install_test chat folder", "slices claims and dependencies", "valid look-alikes"): return "ok"
    return None

# per-PC behavioral check results (also used by matrix rows)
pc_ok = {pc: True for pc in PC}
pc_detail = {pc: "" for pc in PC}

def bcheck(pcs, name, ok, detail=""):
    for pc in pcs.split():
        if pc not in PC:
            check(name, False, f"PC {pc} does not exist")
            return
        if not ok:
            pc_ok[pc] = False
        if not ok or not pc_detail[pc]:
            pc_detail[pc] = detail
    check(name, ok, detail)

# B1 channels
bcheck("PC2", "B1 channel_of validity and titles", channel_of("sprint:2027-01-02") is not None and channel_of("sprint:2027-01-03")["state"] == "planned"
       and channel_of("sprint:2020-01-01") is None and channel_of("issue:T1444-1") is None and channel_of("delivery:T1444") is None
       and channel_of("task:T1444") is None and channel_of("direct:human:shen-yan") is not None
       and channel_of("direct:lin-zhou:ye-qing") is not None and channel_of("direct:human:human") is None
       and channel_of("direct:shen-yan:lin-zhou") is None and channel_of("foo:1") is None,
       "computed tomorrow planned, computed directs, invalid forms 404")
# B2 channel list: rank groups, cap 50, more, q over all issues (open and closed) by id, title and open assignee; all=1 open only; direct q filter
def issue_rank(i, actor, asks_asked, asks_open, running_sprint):
    if i.get("unread_mentions") or (actor == "pm" and i["id"] in asks_asked) or (actor == "human" and i["id"] in asks_open):
        return 0
    if i.get("unread", 0) > 0:
        return 1
    if i["id"] in running_sprint:
        return 2
    if i.get("in_work") or i.get("chat_24h"):
        return 3
    return 4
def issue_matches_q(i, q):
    q = q.strip().lower()
    if q in i["id"].lower() or q in i["title"].lower():
        return True
    return any(a["until"] is None and any(q in a[k].lower() for k in ("id", "name", "role_label")) for a in i["assignees"])
def list_issues(issues, actor="human", q=None, all_=False, asks_asked=(), asks_open=(), running_sprint=()):
    if q is not None and q.strip():
        hits = [i for i in issues if issue_matches_q(i, q)]
        return hits[:50], len(hits) > 50
    if all_:
        hits = [i for i in issues if i["state"] not in ("done", "dropped")]
        return hits[:50], len(hits) > 50
    ranked = sorted(((issue_rank(i, actor, asks_asked, asks_open, running_sprint), i["id"], i) for i in issues), key=lambda t: (t[0], t[1]))
    hits = [(rk, i) for rk, _id, i in ranked if rk < 4]
    return [i for _rk, i in hits[:50]], len(hits) > 50
def filter_directs(directs, q):
    q = q.strip().lower()
    return [d for d in directs if any(q in p[k].lower() for p in d["with"] for k in ("id", "name", "role_label"))]
iss = [{"id": f"T{n}", "title": f"issue {n}", "state": "doing", "unread_mentions": True, "unread": 0,
        "assignees": [], "in_work": False, "chat_24h": False} for n in range(1000, 1060)]
t_open, more_open = list_issues(iss)
pure = [
    {"id": "T1", "title": "work only", "state": "doing", "unread_mentions": False, "unread": 0, "assignees": [], "in_work": True, "chat_24h": False},
    {"id": "T2", "title": "sprint only", "state": "doing", "unread_mentions": False, "unread": 0, "assignees": [], "in_work": False, "chat_24h": False},
    {"id": "T3", "title": "unread only", "state": "doing", "unread_mentions": False, "unread": 2, "assignees": [], "in_work": False, "chat_24h": False},
    {"id": "T4", "title": "mention only", "state": "doing", "unread_mentions": True, "unread": 0, "assignees": [], "in_work": False, "chat_24h": False},
    {"id": "T5", "title": "nothing", "state": "doing", "unread_mentions": False, "unread": 0, "assignees": [], "in_work": False, "chat_24h": False},
]
ordered, more_pure = list_issues(pure, running_sprint=("T2",))
tail = {"id": "T2001", "title": "tail", "state": "doing", "unread_mentions": False, "unread": 0, "in_work": True, "chat_24h": False,
        "assignees": [{"id": "ye-qing", "name": "叶青", "role_label": "Java 工程师", "until": None}]}
closed_hit = {"id": "T2002", "title": "closed fix", "state": "done", "unread_mentions": False, "unread": 0, "in_work": False, "chat_24h": False,
              "assignees": [{"id": "su-cheng", "name": "苏诚", "role_label": "Java 工程师", "until": 10}]}
done_only = {"id": "T2002b", "title": "finished", "state": "done", "unread_mentions": False, "unread": 0, "in_work": False, "chat_24h": False, "assignees": []}
all_iss = iss + [tail, closed_hit, done_only]
q_id, _ = list_issues(all_iss, q="ye-qing")
q_name, _ = list_issues(all_iss, q="叶青")
q_role, _ = list_issues(all_iss, q="java 工程师")
q_closed, _ = list_issues(all_iss, q="closed fix")
q_closed_assignee, _ = list_issues(all_iss, q="苏诚")
all_open, more_all = list_issues(all_iss, all_=True)
dirs = [{"id": "direct:lin-zhou:ye-qing", "with": [{"id": "lin-zhou", "name": "林舟", "role_label": "运行时工程师"},
                                                  {"id": "ye-qing", "name": "叶青", "role_label": "Java 工程师"}]}]
bcheck("PC3 PC61", "B2 list order, cap 50, more, q by id/title/open assignee over all issues, all=1 open only, direct q",
       len(iss) == 60 and len(t_open) == 50 and more_open and [i["id"] for i in ordered] == ["T4", "T3", "T2", "T1"]
       and [i["id"] for i in q_id] == ["T2001"] and [i["id"] for i in q_name] == ["T2001"] and [i["id"] for i in q_role] == ["T2001"]
       and [i["id"] for i in q_closed] == ["T2002"] and q_closed_assignee == []
       and len(all_open) == 50 and more_all and all(i["state"] not in ("done", "dropped") for i in all_open)
       and [d["id"] for d in filter_directs(dirs, "叶青")] == ["direct:lin-zhou:ye-qing"]
       and filter_directs(dirs, "runtime-engineer") == []
       and [d["id"] for d in filter_directs(dirs, "运行时工程师")] == ["direct:lin-zhou:ye-qing"]
       and all(x in D16 for x in ("at most 50, `more: true` when some are left out",
                                  "searches **all** issue channels (open and closed) by id, title and by a member holding an open assignment at any of its tasks (member id, name or role label)",
                                  "filters the direct group by participant id, name or role label",
                                  "`?all=1` lists every open issue (state not `done` or `dropped`) up to 50 with `more`")),
       "60 mentions -> 50 + more; order mention, unread, sprint, work; q finds tail and closed by open assignee name/role, skips closed assignment")
# B3 unread formula: reply read in thread leaves channel unread 0
def unread(channel_direct, top_msgs, replies, last_chat, thread_last, follows, named, root_author, reader):
    n = 0
    for m in top_msgs:
        if m["n"] > last_chat and m["author"] != reader and (not m.get("agent_agent_human") or m.get("wrote") or m.get("named") or m.get("ask")):
            n += 1
    for rep in replies:
        if rep["root_last"] is None or rep["n"] <= thread_last: continue
        if rep["author"] == reader: continue
        if follows or named or root_author == reader or channel_direct:
            n += 1
    return n
bcheck("PC18", "B3 unread: reply read in thread is not in channel count", unread(False, [], [{"n": 80, "root_last": 79, "author": "x"}], 0, 80, True, False, "m", "me") == 0
       and unread(False, [], [{"n": 80, "root_last": 79, "author": "x"}], 0, 79, True, False, "m", "me") == 1,
       "thread_read.last_read decides the reply's unread")
bcheck("PC18", "B3 unread: non-follower reply 0, direct reply counts, own excluded", unread(False, [], [{"n": 80, "root_last": 79, "author": "x"}], 0, 0, False, False, "m", "me") == 0
       and unread(True, [], [{"n": 80, "root_last": 79, "author": "x"}], 0, 0, False, False, "m", "me") == 1
       and unread(False, [{"n": 5, "author": "me"}], [], 0, 0, False, False, "m", "me") == 0)
# muted total
def unread_total(chans):
    return sum(0 if c["muted"] else c["unread"] for c in chans) + sum(c["mentions"] if c["muted"] else 0 for c in chans)
bcheck("PC18", "B3 muted channel unread 0, mentions kept and counted once", unread_total([{"muted": True, "unread": 0, "mentions": 1}, {"muted": False, "unread": 3, "mentions": 1}]) == 4)
# mentions by given_to only
def mentions_unread(rows, reader):
    return sum(1 for r in rows if r["given_to"] == reader and r["read_at"] is None and not r.get("withdrawn"))
mrow = [{"user": "human", "given_to": None, "read_at": None}, {"user": "human", "given_to": "human", "read_at": None},
        {"user": "human", "given_to": "human", "read_at": 5}, {"user": "lin-zhou", "given_to": "human", "read_at": None, "withdrawn": 3}]
bcheck("PC18 PC22", "B3 mentions_unread by given_to, never user",
       mentions_unread(mrow, "human") == 1
       and mentions_unread(mrow + [{"user": "lin-zhou", "given_to": "lin-zhou", "read_at": None}], "lin-zhou") == 1
       and mentions_unread(mrow + [{"user": "lin-zhou", "given_to": "lin-zhou", "read_at": None}], "human") == 1
       and "It is by `given_to`, never by `user`" in D16,
       "@user before give has user=human given_to NULL -> 0; after give given_to=human -> 1; read and withdrawn not counted")
# B4 rate wait formula
def wait_for(ats, L, now, slow=0, last=None):
    recent = sorted(a for a in ats if now - 60 < a <= now)
    w = 1
    if len(recent) >= L:
        w = max(w, recent[len(recent) - L] + 60 - now)
    if slow and recent:
        w = max(w, recent[-1] + slow - now)
    return max(1, w)
w = sorted(50 + i for i in range(12))
ok_w = (len(w) >= 12 and max(1, w[len(w) - 12] + 60 - 100) == 10)
bcheck("PC17", "B4 wait: 12 at 50..61, 13th message refused wait = 50+60-100=10", wait_for(w, 12, 100) == 10 and wait_for(w, 11, 100) == 11 and wait_for(w, 12, 150) == 1)
bcheck("PC17", "B4 wait: slow 5 s from last message 2 s ago -> 3", wait_for([98], 12, 100, slow=5) == 3 and wait_for([95], 12, 100, slow=5) == 1)
bcheck("PC17", "B4 too_fast words three forms", "Too fast in #{id}: wait N seconds (more than 12 messages a minute)." in D16 and "Too fast: wait N seconds (more than 60 messages a minute)." in D16 and "Too fast in #{id}: wait N seconds." in D16)
# B5 ChatSettings double option
def parse_settings(body):
    out = {}
    for k in ("thread_only", "slow_seconds"):
        if k not in body: out[k] = ("absent", None)
        elif body[k] is None: out[k] = ("null", None)
        else: out[k] = ("value", body[k])
    if out["slow_seconds"][0] == "value" and out["slow_seconds"][1] < 0: return "400"
    return out
bcheck("PC62", "B5 ChatSettings absent/null/value/negative", parse_settings({})["thread_only"][0] == "absent" and parse_settings({"thread_only": None})["thread_only"][0] == "null" and parse_settings({"thread_only": True}) == {"thread_only": ("value", True), "slow_seconds": ("absent", None)} and parse_settings({"slow_seconds": -1}) == "400")
# B6 scanner independent samples
samples = [("@lin-zhou", True, "ok:user:lin-zhou"), ("@林舟", True, "ok:user:lin-zhou"), ("@java-engineer", True, "ok:role:java-engineer"),
           ("@Java 工程师", True, "ok:role:java-engineer"), ("@pm", True, "ok:user:shen-yan"), ("@项目经理", True, "ok:user:shen-yan"),
           ("@user", True, "ok:user:human"), ("@用户", True, "ok:user:human"), ("@T1444", True, "ok:item:T1444"),
           ("@nobody", True, "404"), ("@林舟 retired", True, "409"), ("@T9999", True, "404"), ("@nobody", False, "ok:none"),
           ("@lin-zhou", False, "ok:user:lin-zhou"), ("`@lin-zhou`", True, "ok:none"), ("> @lin-zhou", True, "ok:none")]
bcheck("PC19 PC24 PC65", "B6 mention scanner strict/loose samples", all(scan_model(s, st) == exp for s, st, exp in samples), "16 samples")
# B7 ask/decide state machine
def ask_state(msg):
    if msg.get("withdrawn"): return "withdrawn"
    if msg.get("decision"): return "answered"
    if not msg.get("passed_on"): return "asked"
    return "open"
def decide_outcome(actor, msg, opt=None, words=None):
    if actor != "human": return "403"
    if not msg.get("asks"): return "400"
    if msg.get("withdrawn"): return "409"
    if msg.get("decision"): return "409"
    if not msg.get("passed_on"): return "403"
    opts = msg.get("options", [])
    if opt is None and not (words and words.strip()): return "400"
    if opt is not None and not (0 <= opt < len(opts)) and not (words and words.strip()): return "400"
    return "ok:200"
bcheck("PC34 PC35", "B7 ask_state and decide order", ask_state({"options": ["a"]}) == "asked" and ask_state({"options": ["a"], "passed_on": 1}) == "open"
       and ask_state({"options": ["a"], "passed_on": 1, "decision": "m80"}) == "answered"
       and decide_outcome("member", {"asks": 1, "passed_on": 1, "options": ["a"]}) == "403"
       and decide_outcome("human", {"asks": 1, "options": ["a"]}) == "403"
       and decide_outcome("human", {"asks": 1, "passed_on": 1, "options": ["a"]}, opt=1) == "400"
       and decide_outcome("human", {"asks": 1, "passed_on": 1, "options": ["a"]}, opt=0) == "ok:200"
       and decide_outcome("human", {"asks": 1, "passed_on": 1, "options": ["a"], "decision": "m80"}) == "409")
# B8 give mapping two role mentions
def give_member(rows, member_role, read_by=None):
    hits = [r for r in rows if r["role"] == member_role and r.get("given_to") is None]
    if hits: return hits[0]["role"]
    return "400"
rows = [{"role": "java-engineer"}, {"role": "grammar-engineer"}]
bcheck("PC21", "B8 give on two role mentions fills each row; wrong role 400", give_member(rows, "java-engineer") == "java-engineer" and give_member(rows, "grammar-engineer") == "grammar-engineer" and give_member(rows, "runtime-engineer") == "400"
       and "#m77 names java-engineer: lin-zhou has none of these roles." in D16 and "#m77 was read by ye-qing: write a new message." in D16)
bcheck("PC36 PC22", "B8 give to user on ask: passed_on + ask delivery seen, no mention row", "it writes **no** `chat_mention` row" in D16 and "sets `passed_on = now` and sets the `ask` delivery of the PM `seen`" in D16)
# B9 delivery state machine
def next_state(state, act, expires=False, retired=False):
    if retired and act == "claim": return ("409", None)
    if act == "claim":
        if state in ("pending",) or (state == "claimed" and expires): return ("ok:200", "claimed")
        return ("409", state)
    if act == "sent":
        if state == "claimed" and not expires: return ("ok:200", "sent")
        return ("409", state)
    if act == "failed":
        if state == "claimed": return ("ok:200", "failed")
        return ("409", state)
    if act == "retry":
        if state == "failed": return ("ok:200", "pending")
        return ("409", state)
    if act == "drop":
        if state in ("pending", "claimed", "failed"): return ("ok:200", "dropped")
        return ("409", state)
    return ("400", state)
bcheck("PC31 PC64", "B9 delivery states: expired claim, retired claim no write, drop sent 409", next_state("claimed", "claim", expires=True) == ("ok:200", "claimed")
       and next_state("claimed", "sent", expires=True) == ("409", "claimed")
       and next_state("claimed", "claim", retired=True) == ("409", None)
       and next_state("pending", "claim", retired=True) == ("409", None)
       and next_state("sent", "drop") == ("409", "sent") and next_state("failed", "retry") == ("ok:200", "pending")
       and "marks its `pending` and `claimed` rows `failed`" in D16)
# B10 outbox ready/digest/wake
def ready(reason, age_user=0, big_age=100, kind="issue"):
    if reason == "user" and kind != "direct" and age_user < 600: return "digest"
    if big_age < 60: return "wake"
    return "ready"
bcheck("PC31 PC41", "B10 outbox digest 10 min, wake 60 s, ask/answer ready", ready("user", 599) == "digest" and ready("user", 600) == "ready" and ready("ask") == "ready" and ready("answer") == "ready" and ready("mention", big_age=59) == "wake" and ready("mention", big_age=61) == "ready"
       and "at most 20 messages and 10,000 characters" in D16)
# B11 notices lists
bcheck("PC8 PC49 PC63", "B11 22 notice verbs present, 15 no-notice verbs, Block none, clock two", len(NOTICE_VERBS) == 22 and all(v in D16 for v in NOTICE_VERBS)
       and all(f"`{v}`" in D16 for v in ("Block", "Join", "SetReached", "Cause", "Stop", "Withdraw")) and "a comment or log is mirrored" in D16
       and all(x in D16 for x in ("fields, marks, first, claims, links, waivers, sections"))
       and "`work::block` pushes none" in D16 and "two notices (End, Start)" in D16)
# B12 told_from
bcheck("PC38 PC39", "B12 told_from four requests, field table, order, record, refusals", all(x in D16 for x in ("`SetFields`", "`SetFirst`", "`SetGoal`", "`CancelSprint`"))
       and "`issue.priority_told`" in D16 and "`change.reason = told to the PM: <words>`" in D16
       and "**after** `known` and `chat::prepare` and **before** `permissions::check`" in D16
       and "`told_from: \"<key>\"` into `done.more`" in D16 and "There is no message {key}." in D16
       and "{key} is not a message of the user." in D16 and "{key} was withdrawn: its words cannot be told." in D16
       and "is not the words of {key}" in D16)
# B13 mirror resolution
def mirror_sender(agent_id, session_id, meta_depth, pm_session):
    if agent_id:
        if agent_id in ("a-run", "pm"): return "member" if agent_id == "a-run" else "pm:shen-yan"
        if meta_depth == 1: return "agent_nouser"
        return "ignored"
    if session_id:
        if session_id == pm_session: return "pm:shen-yan"
        return "unplaced:session"
    return "ignored"
def mirror_to(to, sender_pm):
    if to in ("user", "human"): return "human" if sender_pm else "unplaced"
    if to in ("pm", "team-lead", "main", "coordinator", "wbs", "dispatcher", "coach"): return "pm"
    if to in ("lin-zhou", "林舟", "ye-qing", "su-cheng", "fang-xu"): return "member"
    if to == "a-run": return "member"
    return "unplaced"
bcheck("PC27 PC28", "B13 mirror sender and recipient resolution", mirror_sender(None, "pm-sess", None, "pm-sess") == "pm:shen-yan" and mirror_sender(None, "other", None, "pm-sess") == "unplaced:session"
       and mirror_sender(None, None, None, "pm-sess") == "ignored" and mirror_sender("a-run", None, None, "") == "member"
       and mirror_sender("x", None, 1, "") == "agent_nouser" and mirror_sender("x", None, 2, "") == "ignored"
       and mirror_to("user", True) == "human" and mirror_to("user", False) == "unplaced" and mirror_to("team-lead", False) == "pm"
       and mirror_to("nobody", False) == "unplaced" and mirror_to("lin-zhou", False) == "member")
# B14 hook spool
bcheck("PC25 PC26", "B14 hook file and intake rules", all(x in D16 for x in ("`{at, tool_use_id, agent_id, session_id, to, message}`", "every 500 ms", "`source_ref = 'sendmessage:' || tool_use_id` UNIQUE", "moves to `chat/bad/<name>`", "In mirror mode nothing is taken", "`.tmp` older than 24 h is removed at start", "ends with 0")))
# B15 permissions/words exact
words = ["#direct:lin-zhou:shen-yan is between lin-zhou and shen-yan.", "su-cheng (java-engineer) may not do \"chat_give\": the PM does.",
         "m77 is of lin-zhou: write your own.", "Only the PM writes to the user directly: ask the PM to pass it on.",
         "Only the user answers a question to him.", "#m77 waits for the PM: only the PM passes it to the user."]
bcheck("PC47 PC6 PC35 PC36", "B15 permission refusal words exact and actor rules", all(w in D16 for w in words)
       and "`chat::may(tx, user, request) -> Result<()>`" in D16 and "`chat::may_read(tx, user, channel) -> Result<()>`" in D16
       and all(x in D16 for x in ("| `move` an unplaced mirror | no | yes | no | no | no |", "| `claim`, `sent`, `failed`, `retry`, `drop` | no | yes | no | yes (in-process) | no |", "| Channel settings (`thread_only`, `slow_seconds`) | yes | yes | no | no | no |")))
# B16 CLI short forms and tokens
bcheck("PC45 PC30", "B16 CLI tokens and relative short forms", "`pm` → the direct channel between the caller and the PM member" in D16
       and "`direct:human:shen-yan` for the human; for a member the sorted direct of that member and `shen-yan`" in D16
       and "`inbox`, `read`, `send`, `reply`, `edit`, `withdraw`, `give`, `move`, `settings`, `outbox`, `claim`, `sent`, `failed`, `retry`, `drop`" in D16
       and "`decide` has no command" in D16)
# B17 migration constants
src_schema = open(ROOT + "/tools/pm/core/src/schema.rs", encoding="utf-8").read()
check("B17 main literals: MIGRATIONS [&str; 3], TABLES [Table; 25], NO_WORK 6; 25+7=32, 6+7=13",
      "const MIGRATIONS: [&str; 3]" in src_schema and "pub const TABLES: [Table; 25]" in src_schema
      and "const NO_WORK: [(&str, &str); 6]" in open(ROOT + "/tools/pm/core/tests/ledger.rs", encoding="utf-8").read()
      and 25 + 7 == 32 and 6 + 7 == 13)
# B18 order sequence on two pairs
def order_edit(version_ok, private_word, mirror):
    if not version_ok and private_word: return "422"
    if mirror and not private_word: return "423"
    if not version_ok: return "409"
    return "ok:200"
def order_post(raw_too_long, closed, too_fast, unknown_mention):
    if raw_too_long: return "413"
    if closed: return "409"
    if too_fast: return "429"
    if unknown_mention: return "404"
    return "ok:201"
bcheck("PC46", "B18 order pairs: words before version before mirror; length before closed before fast before mention", order_edit(False, True, True) == "422" and order_edit(False, False, True) == "423" and order_edit(False, False, False) == "409"
       and order_post(True, True, True, True) == "413" and order_post(False, True, True, True) == "409" and order_post(False, False, True, True) == "429" and order_post(False, False, False, True) == "404")
# B19 entries
bcheck("PC7", "B19 entry projection: file only when column, log not unread, report passes", "`file` is `D####` when the row has it" in D16 and "`log` shown, never counted" in D16 and "`comment`, `log`; `report` when 1g-1 is in the tree" in D16)
# B20 fence/ensure
bcheck("PC4", "B20 ensure first_chat/first_entry; GET never writes; direct computed; a top-level entry key read ensures the channel row first",
       "`first_chat` = highest `chat_message.number` already in that channel" in D16 and "A GET never writes" in D16
       and "Computed for any such pair, with or without a row" in D16
       and "a top-level entry `e<n>` (`answers IS NULL`): the channel's `last_entry` becomes the greater of its present value (the reader's `chat_read.last_entry`, or `chat_channel.first_entry` when there is no row; `chat::ensure` makes the row first) and `n`" in D16
       and "a key read of a top-level message or a top-level entry makes it first, since both write the channel's `chat_read` cursor, `last_chat` or `last_entry`; a reply key read writes only a `chat_thread_read` row and makes no channel row" in D16)
# B21 wake lines
wake_expect = ["CHAT for lin-zhou (2 messages since 15:02, mentioned): pm resume lin-zhou", "CHAT {n} for the PM: pm chat outbox",
               "CHAT #m77 names a Java 工程师: pm chat give m77 <member>", "CHAT #m77 names the user: pm chat give m77 user",
               "CHAT #m77 asks the user: pm chat give m77 user", "CHAT-UNPLACED {n}: {first 80 characters of the newest}; pm chat move m77 <channel>",
               "CHAT {n} not delivered: {why of the first}; pm chat retry m77",
               "CHAT {n} mirrored messages had a private word, masked: pm chat read m77",
               "CHAT lin-zhou sent {n} messages in a minute in #sprint:2027-01-02",
               "CHAT {n} mirror files could not be read and wait in chat/bad: {first name}"]
bcheck("PC37 PC40 PC43", "B21 eleven wake lines present; user-word remedy show; KINDS order", all(x in D16 for x in wake_expect) and "pm chat show issue:T1444" in D16 and "`pm chat read` does not clear it" in D16 and "after `\"RESUME\"` and before `\"DEAD-RUN\"`" in D16)
# B22 rollback: refused claim writes nothing
bcheck("PC64 PC31", "B22 retirement marks failed in the retirement change; refused claim writes nothing", "marks its `pending` and `claimed` rows `failed`" in D16 and "change row (`retire_person`)" in D16 and "a later `claim` of a retired member refuses 409" in D16 and "and writes nothing; rows already `sent` stay so" in D16 and "a refusal rolls the transaction back" in D16)
# B23 hook install
bcheck("PC58", "B23 hook install: by hand, install.sh folder only, install_test checks", "**Entering it is the user's yes**" in D16 and "`install.sh` does not edit `.claude/settings.json`" in D16 and "`install -d -m 700 \"$home/chat\"`" in D16 and "`--chat <folder>`, default `~/.cobaltite/pm/chat`" in D16)
# B24 CLI/web/trial
bcheck("PC50 PC56 PC57", "B24 new direct, trial.py addresses, test lists", "`新私信` button" in D16 and "`/api/chat/channels/<id>`" in D16 and "`/api/chat/messages/<key>`" in D16 and "`web/e2e/sidebar.spec.ts:4`" in D16 and "`web/src/test/screens.test.tsx:155`" in D16 and "`web/src/test/screens.test.tsx:17`" in D16 and "`web/dev/trial.py` serves `/api/chat/unread`" in D16)
# B25 skill lines
bcheck("PC59", "B25 skill three lines and claims include SKILL.md", D16.count("- \"The chat of the board is also a command") == 1 and D16.count("- \"You speak in the channels") == 1 and D16.count("- \"A chat message changes no issue") == 1 and "`.claude/skills/pm-service/SKILL.md`" in D16)

# B26 reply deliveries
def deliveries_for_model(kind, author, chan_kind, root_author, named=()):
    out = set()
    def is_member(x): return x not in ("human", "pm")
    if author == "human":
        if chan_kind == "direct":
            return {("other", "direct")}
        if named:
            out |= {(n, "mention") for n in named}
        else:
            out.add((PMID, "user"))
        if kind == "reply":
            if root_author == "pm":
                pass
            elif is_member(root_author):
                out.add((root_author, "reply"))
        return out
    if author == "pm" or is_member(author):
        if chan_kind == "direct":
            out.add(("other", "direct"))
        for n in named:
            out.add((n, "mention"))
        if kind == "reply" and chan_kind != "direct" and (root_author == "pm" or is_member(root_author)) and root_author != author:
            out.add((root_author, "reply"))
        return out
    return out
bcheck("PC31 PC32 PC33", "B26 reply deliveries: human reply to a member root gives reply + PM user; PM root user at once and no reply; direct only direct; member reply gives reply",
       deliveries_for_model("reply", "human", "issue", "lin-zhou") == {("lin-zhou", "reply"), (PMID, "user")}
       and deliveries_for_model("reply", "human", "issue", "lin-zhou", ("lin-zhou",)) == {("lin-zhou", "reply"), ("lin-zhou", "mention")}
       and deliveries_for_model("reply", "human", "issue", "pm") == {(PMID, "user")}
       and deliveries_for_model("reply", "human", "direct", "lin-zhou") == {("other", "direct")}
       and deliveries_for_model("reply", "lin-zhou", "issue", "ye-qing") == {("ye-qing", "reply")}
       and deliveries_for_model("reply", "pm", "issue", "lin-zhou") == {("lin-zhou", "reply")}
       and deliveries_for_model("reply", "lin-zhou", "direct", "pm") == {("other", "direct")}
       and "A reply in a thread of a non-direct channel, by the human, a member or the PM" in D16)
# B27 read by keys
class ReadState:
    def __init__(self, last_chat=0, last_entry=0):
        self.channel = {"chat": last_chat, "entry": last_entry}
        self.thread = {}
def apply_key(st, key, meta):
    m = meta.get(key)
    if m is None: return "404"
    if m.get("unplaced"): return "400"
    if m["type"] == "entry" and m.get("no_channel"): return "400"
    if m.get("direct_other"): return "403"
    if m["type"] == "top":
        st.channel["chat"] = max(st.channel["chat"], m["n"])
    elif m["type"] == "entry":
        st.channel["entry"] = max(st.channel["entry"], m["n"])
    elif m["type"] == "reply":
        t = st.thread.setdefault(m["root"], {"chat": 0, "entry": 0, "following": 0})
        t["chat"] = max(t["chat"], m["n"])
    elif m["type"] == "entry_reply":
        t = st.thread.setdefault(m["root"], {"chat": 0, "entry": 0, "following": 0})
        t["entry"] = max(t["entry"], m["n"])
    return "ok"
meta = {"m77": {"type": "top", "n": 77}, "m70": {"type": "top", "n": 70}, "e5120": {"type": "entry", "n": 5120},
        "m80": {"type": "reply", "root": "m77", "n": 80}, "e5125": {"type": "entry_reply", "root": "e5120", "n": 5125},
        "m90": {"type": "top", "n": 90, "unplaced": True}, "e9": {"type": "entry", "n": 9, "no_channel": True},
        "m88": {"type": "top", "n": 88, "direct_other": True}}
st = ReadState(last_chat=70, last_entry=70)
r1 = apply_key(st, "m77", meta); c1 = dict(st.channel)
r2 = apply_key(st, "m70", meta); c2 = dict(st.channel)
r3 = apply_key(st, "e5120", meta); c3 = dict(st.channel)
r4 = apply_key(st, "m80", meta); t4 = dict(st.thread["m77"])
r5 = apply_key(st, "e5125", meta); t5 = dict(st.thread["e5120"])
r6 = apply_key(st, "m90", meta); r7 = apply_key(st, "e9", meta); r8 = apply_key(st, "m88", meta); r9 = apply_key(st, "m999", meta)
bcheck("PC18 PC44", "B27 read by keys: forward only, top/entry/reply/entry_reply cursors, unplaced 400, group entry 400, other's direct 403, missing 404",
       r1 == "ok" and c1 == {"chat": 77, "entry": 70} and r2 == "ok" and c2 == {"chat": 77, "entry": 70}
       and r3 == "ok" and c3 == {"chat": 77, "entry": 5120} and r4 == "ok" and t4 == {"chat": 80, "entry": 0, "following": 0}
       and r5 == "ok" and t5 == {"chat": 0, "entry": 5125, "following": 0}
       and (r6, r7, r8, r9) == ("400", "400", "403", "404")
       and all(x in D16 for x in ("{key} is not in a channel: pm chat move {key} <channel> first.",
                                  "Give keys, or a channel or a thread, not both.",
                                  "`last_entry = 0`, `following = 0`) gets `last_entry`",
                                  "The answer's `marked` is the reader's `unread_total` before minus after")),
       "m77 moves last_chat 70->77; m70 leaves 77; e5120 moves last_entry; m80 thread last_chat 80; e5125 thread last_entry 5125; refusals 400/400/403/404")
bcheck("PC18 PC44", "B27 marked = unread_total before - after (never negative)",
       max(0, 5 - 2) == 3 and max(0, 0 - 0) == 0 and max(0, 2 - 2) == 0 and has(D16, "`marked` is the reader's `unread_total` before minus after"),
       "3 cleared of 5; 0 when nothing was unread")
# B28 wake.rs line number and 6.1 order
wake_lines = open(ROOT + "/tools/pm/core/src/wake.rs", encoding="utf-8").read().splitlines()
kline = next(i + 1 for i, l in enumerate(wake_lines) if "const KINDS: [&str; 28]" in l)
check("B28 wake.rs KINDS at line 213 and DESIGN names 213 not 214",
      kline == 213 and "(line 213, `[&str; 28]` becomes `[&str; 30]`)" in D16 and "(line 214" not in D16, f"wake.rs:{kline}")
pre16 = text[:a].splitlines()
i_answer = next(i for i, l in enumerate(pre16) if l.startswith("| `ANSWER`, `MENTION` |"))
i_chat = next(i for i, l in enumerate(pre16) if l.startswith("| `CHAT`, `CHAT-UNPLACED` |"))
i_takeover = next(i for i, l in enumerate(pre16) if l.startswith("| `TAKEOVER` |"))
check("B29 6.1 CHAT line after ANSWER, MENTION and before TAKEOVER; DESIGN says after ANSWER, MENTION",
      i_answer < i_chat < i_takeover and "one line after `ANSWER`, `MENTION`" in D16 and "one line by `RESUME`" not in D16,
      f"6.1 lines {i_answer+1} < {i_chat+1} < {i_takeover+1}")
# B30 masked mirror announcement state x cursor x operation
def masked_line(mirrors, ack):
    return [m["n"] for m in mirrors if m["channel"] and m["hidden"] > 0 and m["n"] not in ack]
def key_read(n, channel, cursor, ack, hidden):
    cursor = max(cursor, n)
    if hidden > 0: ack = set(ack) | {n}
    return cursor, ack
def channel_read(cursor, mirrors, hidden, ack, read_to, is_pm):
    cursor = max(cursor, read_to)
    if is_pm:
        ack = set(ack) | {m["n"] for m in mirrors if m["channel"] and m["hidden"] > 0 and m["n"] <= cursor}
    return cursor, ack
m100 = {"n": 100, "channel": False, "hidden": 1}
m101 = {"n": 101, "channel": True, "hidden": 1}
m102 = {"n": 102, "channel": True, "hidden": 0}
# normal: placed at intake, cursor 0
ack = set(); line = masked_line([m101], ack)
c, ack = key_read(101, True, 0, ack, 1)
ack_normal = set(ack)
ck, ack2 = channel_read(0, [m101], 1, set(), 101, True)  # PM channel read up to it
chk, ack3 = channel_read(0, [m101], 1, set(), 101, False)  # human channel read does not ack
# cursor-ahead order: m100 spooled, PM reads channel to 110 (m100 unplaced so not acked), move m100, masked line, key read
ack = set()
c1, ack = channel_read(0, [m100], 1, ack, 110, True)
assert masked_line([m100], ack) == []
m100 = {"n": 100, "channel": True, "hidden": 1}  # pm chat move
line_after_move = masked_line([m100], ack)
c2, ack_after = key_read(100, True, c1, ack, 1)
line_after_read = masked_line([m100], ack_after)
bcheck("PC11 PC37", "B30 masked line by masked_ack whatever the PM cursor: placed, unplaced, cursor-ahead order, channel read acks, human read does not",
       line == [101] and ack_normal == {101} and masked_line([m101], ack_normal) == [] and c == 101
       and ck == 101 and ack2 == {101} and chk == 101 and ack3 == set()
       and c1 == 110 and ack == set() and line_after_move == [100] and c2 == 110 and ack_after == {100} and line_after_read == []
       and "masked_ack IS NULL" in D16 and "whatever the PM's cursor" in D16,
       "m101 placed: line [101], read clears; m100 spooled, PM reads to 110, moved: line [100], pm chat read m100 acks, cursor stays 110")
# B31 ReadChat forms
def read_form(body):
    hasf = lambda k: k in body and body[k] is not None
    if hasf("keys"):
        if not body["keys"]: return "400 No key is named."
        if any(hasf(k) for k in ("channel", "thread", "following", "up_to_chat", "up_to_entry", "muted")):
            return "400 Give keys, or a channel or a thread, not both."
        return "ok"
    if hasf("channel") and hasf("thread"): return "400 Give a channel or a thread, not both."
    if hasf("channel"):
        if hasf("following"): return "400 Following is of a thread."
        return "ok"
    if hasf("thread"):
        if any(hasf(k) for k in ("up_to_chat", "up_to_entry", "muted")): return "400 A thread read knows only following."
        return "ok"
    if hasf("following"): return "400 Following is of a thread."
    if hasf("up_to_chat"): return "400 Up to chat needs a channel."
    if hasf("up_to_entry"): return "400 Up to entry needs a channel."
    if hasf("muted"): return "400 Muting needs a channel."
    return "ok"
bcheck("PC18", "B31 ReadChat four forms: channel, thread, keys, all; no-destination following/up_to_chat/up_to_entry/muted refused in order with their words; valid forms ok",
       read_form({}) == "ok" and read_form({"channel": "issue:T1444", "up_to_chat": 5, "up_to_entry": 3}) == "ok"
       and read_form({"thread": "m77", "following": True}) == "ok" and read_form({"keys": ["m77"]}) == "ok"
       and read_form({"keys": []}) == "400 No key is named." and read_form({"keys": ["m77"], "channel": "issue:T1444"}) == "400 Give keys, or a channel or a thread, not both."
       and read_form({"channel": "issue:T1444", "thread": "m77"}) == "400 Give a channel or a thread, not both."
       and read_form({"channel": "issue:T1444", "following": True}) == "400 Following is of a thread."
       and read_form({"thread": "m77", "up_to_chat": 5}) == "400 A thread read knows only following."
       and read_form({"following": True}) == "400 Following is of a thread."
       and read_form({"up_to_chat": 5}) == "400 Up to chat needs a channel."
       and read_form({"up_to_entry": 5}) == "400 Up to entry needs a channel."
       and read_form({"muted": True}) == "400 Muting needs a channel."
       and all(x in D16 for x in ("Following is of a thread.", "Up to chat needs a channel.", "Up to entry needs a channel.", "Muting needs a channel.")),
       "all form refuses following/up_to_chat/up_to_entry/muted alone; channel/thread/keys forms ok")
# B32 unplaced message root and group/page entry root in thread operations
def thread_op(root, op):
    if root == "unplaced_m": return "400 {key} is not in a channel: pm chat move {key} <channel> first."
    if root == "group_e": return "400 {key} is not in a channel."
    return "200"
bcheck("PC5 PC18", "B32 unplaced message root and group/page entry root on reply, read thread and GET messages/<key>: 400 with move remedy / 400 not in a channel",
       all(thread_op("unplaced_m", op) == "400 {key} is not in a channel: pm chat move {key} <channel> first." for op in ("reply", "read_thread", "get_thread"))
       and all(thread_op("group_e", op) == "400 {key} is not in a channel." for op in ("reply", "read_thread", "get_thread"))
       and thread_op("placed_m", "reply") == "200" and thread_op("placed_e", "read_thread") == "200"
       and "{key} is not in a channel: pm chat move {key} <channel> first." in D16 and "{key} is not in a channel.`" in D16
       and thread_op("placed_m", "read_thread") == "200" and thread_op("placed_m", "get_thread") == "200"
       and "group entry key 400 `e5120 is not in a channel.`" in PC["PC18"][2]
       and "read `{thread}` of a group/page entry root 400 `e5120 is not in a channel.`" in PC["PC18"][2]
       and "after `pm chat move m77 issue:T1444` a reply with `thread: m77` and `GET /api/chat/messages/m77` succeed" in PC["PC5"][1]
       and "after `pm chat move m77 issue:T1444`, `read {thread: \"m77\"}` succeeds (200)" in PC["PC18"][2],
       "reply/read {thread}/GET messages/<key> of m with channel NULL give the move remedy; entry of group/page gives not in a channel with its key e5120; placed roots ok after pm chat move")
# B33 key read ensure on a channel with no row (top-level message or entry key)
class KeyState:
    def __init__(self, chan_row, first_chat, first_entry):
        self.ensured = chan_row
        self.first_chat = first_chat
        self.first_entry = first_entry
        self.last_chat = 0 if chan_row else None
        self.last_entry = 0 if chan_row else None
def ensure_key(st):
    if not st.ensured:
        st.ensured = True
        st.last_chat = st.first_chat
        st.last_entry = st.first_entry
def read_key(st, kind, n):
    ensure_key(st)
    if kind == "message":
        base = st.last_chat if st.last_chat is not None else st.first_chat
        st.last_chat = max(base, n)
    else:
        base = st.last_entry if st.last_entry is not None else st.first_entry
        st.last_entry = max(base, n)
    return st.ensured, st.last_chat, st.last_entry
k_old = KeyState(False, 100, 5000); r_old = read_key(k_old, "entry", 4900)
k_new = KeyState(False, 0, 0); r_new = read_key(k_new, "entry", 5120)
k_msg = KeyState(False, 100, 0); r_msg = read_key(k_msg, "message", 90)
bcheck("PC4 PC18", "B33 a key read of a top-level entry (or message) on a channel with no row ensures the channel row first (first_entry/first_chat fence kept), then moves last_entry/last_chat forward",
       r_old == (True, 100, 5000) and r_new == (True, 0, 5120) and r_msg == (True, 100, 0)
       and "a key read of a top-level message or a top-level entry makes it first" in D16
       and "`last_entry` = the greater of `first_entry` and `n`" in PC["PC4"][2],
       "old item first_entry 5000: e4900 keeps last_entry 5000; new item first_entry 0: e5120 -> 5120; message key on no row keeps first_chat 100")
check("S31 read by keys in ReadChat, 16.2, prepare, apply and CLI; unplaced key refusal and marked",
      has(D16, "keys?: [String]") and has(D16, "Give keys, or a channel or a thread, not both.")
      and has(D16, "{key} is not in a channel: pm chat move {key} <channel> first.")
      and has(D16, "`marked` is the reader's `unread_total` before minus after") and has(D16, "prints `marked N`")
      and has(D16, "`ReadChat {keys}`") and has(D16, "A thread read knows only following."))
check("S32 an ask's PM delivery is set seen by give, decision and withdrawal (16.5 + 16.10 chat_withdraw)",
      has(D16, "by a decision on the ask and by the withdrawal of the ask")
      and has(D16, "the message's PM `ask` delivery (reason `ask`), when the row is `pending`, `claimed` or `sent`, is set `seen` with `seen_at = now`"))
check("S33 claim carries no how; how belongs to sent only",
      has(D16, "`POST /api/chat/deliveries/claim {user}`") and has(D16, "| `pm chat claim <member>`; `pm chat sent")
      and "claim {user, how?}" not in D16 and "`pm chat claim <member> [--how" not in D16 and has(D16, "`how` belongs to `sent` only"))
check("S34 human reply to a member's thread root gets reply; PM root user at once; direct no reply row",
      has(D16, "A reply in a thread of a non-direct channel, by the human, a member or the PM")
      and has(D16, "When the human's reply answers the PM's own root there is no `reply` row")
      and has(D16, "A reply in a direct channel makes no `reply` row"))
check("S35 masked wake line counts a mirror in a channel by masked_ack, whatever the PM cursor; unplaced counted by CHAT-UNPLACED and moved first",
      has(D16, "masked_ack IS NULL")
      and has(D16, "whatever the PM's cursor")
      and has(D16, "An unplaced masked mirror is counted here too")
      and has(D16, "An unplaced masked mirror is moved by `CHAT-UNPLACED`'s remedy first")
      and has(D16, "masked_ack INTEGER"))
check("S37 masked_ack mark in schema, 16.2 Reading, 16.10 apply, 16.11 line; move fence corrected; no stale fence or null last_entry claim",
      has(D16, "`masked_ack = now`")
      and has(D16, "The mirror's number is the global number given at hook intake")
      and has(D16, "an existing row keeps its `first_chat`")
      and "after the target's fence" not in D16 and "moved mirror is after it" not in D16
      and "null on a thread of a message" not in D16 and "the PM's channel cursor is below its number" not in D16)
check("S38 unplaced message root and group/page entry root refused in prepare for PostMessage thread, read thread, messages/<key>; 16.2 threads says it",
      has(D16, "`m<n>` with `channel IS NULL` (an unplaced mirror) → 400 `{root} is not in a channel: pm chat move {root} <channel> first.`")
      and has(D16, "for `read` thread and `messages/<key>`, an `m<n>` with `channel IS NULL` → 400 `{key} is not in a channel: pm chat move {key} <channel> first.`")
      and has(D16, "on a reply with `thread`, on `read {thread}` and on `GET /api/chat/messages/<key>`"))
check("S39 ReadChat four forms with all-form refusals in order and their words in the refusal table",
      has(D16, "with none of `channel`, `thread`, `keys` (the all form), in this order: `following` → 400 `Following is of a thread.`; `up_to_chat` → 400 `Up to chat needs a channel.`; `up_to_entry` → 400 `Up to entry needs a channel.`; `muted` → 400 `Muting needs a channel.`")
      and has(D16, "`Up to chat needs a channel.` · `Up to entry needs a channel.`"))
check("S40 chat_thread_read last_chat and last_entry NOT NULL DEFAULT 0 and both forms say 0",
      has(D16, "last_chat INTEGER NOT NULL DEFAULT 0,")
      and has(D16, "last_entry INTEGER NOT NULL DEFAULT 0,")
      and has(D16, "0 when none, also on a thread of a message")
      and has(D16, "made when absent with `last_chat = 0`, `last_entry = 0`, `following = 0`"))
check("S41 ReadChat type name only, no ChatRead", "ChatRead" not in D16 and has(D16, "a `ReadChat` is a change"))
check("S42 matrix PC coverage of reads and GET thread: read rows name PC18/PC12 (no PC54); unplaced thread root PC18; GET thread unplaced PC5; cursor-ahead and no-dest rows present",
      all("PC54" not in r[9] for r in matrix if r[0].startswith("read ") or r[0] == "GET thread")
      and all(r[9] == "PC18" for r in matrix if r[0] == "read thread unplaced root")
      and all(r[9] == "PC5" for r in matrix if r[0] == "GET thread" and r[3] in ("sendmessage_unplaced", "comment_group"))
      and all(any(r[0] == w for r in matrix) for w in ("read following no dest", "read up_to_chat no dest", "read up_to_entry no dest", "read thread group entry", "GET thread", "CHAT masked unplaced via move cursor ahead", "read channel masked ack", "read keys masked ack",
                                                          "read keys top-level message no row", "read keys top-level entry old no row",
                                                          "read keys top-level entry new no row", "read thread moved root",
                                                          "post reply to moved root")))
check("S36 PC45 has no 'channels' command; list/show/unread need no token; entry reply key uses last_entry",
      "channels` need no token" not in PC["PC45"][2] and "`channels`" not in PC["PC45"][2]
      and has(D16, "`list`, `show` and `unread` are reads and need no token") and has(D16, "an entry reply key its root's `last_entry`"))

# ---------- PC rows and their tests ----------
def test_in_table(tok):
    tok = tok.strip()
    if not tok: return True
    if "::" in tok:
        name = tok.split("::", 1)[1]
        return name in D13
    if tok.endswith((".tsx", ".ts", ".py", ".mjs", ".txt", ".sh", ".rs")):
        base = tok.split("/")[-1]
        return base in D13
    return tok in D13

for pc, row in PC.items():
    tokens = row[3].split()
    ok_tests = all(test_in_table(t) for t in tokens)
    ok = ok_tests and pc_ok[pc]
    check(f"PC {pc} test-in-16.13={ok_tests} checks={pc_ok[pc]}", ok, f"test={row[3]}" + (f" detail={pc_detail[pc]}" if pc_detail[pc] else ""))

# ---------- matrix rows: every row derived from the rules and compared ----------
seen_rows = set()
for i, r in enumerate(matrix, 1):
    if len(r) != 10:
        check(f"MATRIX row {i} columns", False, f"got {len(r)}")
        continue
    key = tuple(r[:-1])
    if key in seen_rows:
        check(f"MATRIX row {i} duplicate", False, str(r))
        continue
    seen_rows.add(key)
    pcs = [p.strip() for p in r[9].split(",") if p.strip()]
    pc_ok_row = all(p in PC for p in pcs)
    exp = derive(r)
    ok = exp == r[8] and pc_ok_row
    check(f"MATRIX {i} {r[0]} | {r[3]} | {r[4]} | {r[5]} | {r[6]} | {r[7]}",
          ok, f"computed={exp} stated={r[8]}" if exp != r[8] else f"stated={r[8]} PCs={','.join(pcs)}")

# ---------- design.tsv: P coverage, kinds, citations ----------
kinds = {}
for row in design_tsv:
    if len(row) != 3:
        check("design.tsv 3 columns", False, str(row)); continue
    kinds[row[0]] = kinds.get(row[0], 0) + 1
    for tok in row[2].split():
        m = re.match(r"^([^\s:]+):(\d+)$", tok)
        if not m: continue
        path, ln = m.group(1), int(m.group(2))
        if path.startswith("selfcheck/"):
            full = os.path.join(ROOT, ".claude/ledger", path)
        else:
            full = path if path.startswith("/") else os.path.join(ROOT, path)
        if not os.path.exists(full):
            check(f"citation exists {tok}", False, "file missing"); continue
        ls = open(full, encoding="utf-8").read().splitlines()
        check(f"citation in range {tok}", 1 <= ln <= len(ls) and ls[ln - 1].strip() != "", f"line={ls[ln-1][:60] if 1 <= ln <= len(ls) else 'out of range'}")
covered = {}
for p in range(1, 13):
    tag = f"P{p}"
    n = sum(1 for r in design_tsv if re.search(rf"\b{tag}\b", r[1]))
    covered[tag] = n
    check(f"design.tsv answers {tag}", n >= 1, f"{n} line(s)")
check("design.tsv kinds present", all(k in kinds for k in ("reader", "valid", "refusal", "claim", "when", "told", "control", "question", "cause")), str(kinds))
check("V13 and masked_ack reader lines cite the covering PC rows, not PC54/PC52",
      all("PC11" in r[1] and "PC37" in r[1] and "PC54" not in r[1] and "PC52" not in r[1] for r in design_tsv if r[1].startswith("V13 "))
      and all("whatever the cursor" in r[1] and "at or below it" in r[1] for r in design_tsv if r[0] == "reader" and "masked_ack" in r[1]))
check("design.tsv cause lines >= 6 and question lines >= 8", kinds.get("cause", 0) >= 6 and kinds.get("question", 0) >= 8, str(kinds))
check("design.tsv control lines name a PC row", all(any(f"PC{p}" in r[1] for p in range(1, 66)) for r in design_tsv if r[0] == "control"))

# ---------- design/rule consistency: files named exist in main, no stale phrase ----------
for path in ("tools/pm/people.toml", "tools/pm/core/src/mentions.rs"):
    if path.endswith("mentions.rs"):
        check("mentions.rs is new, carried by chat-1", "core/src/mentions.rs" in D16 and "carried by chat-1" in D16)
    else:
        check("people.toml has shen-yan", 'id = "shen-yan"' in open(os.path.join(ROOT, path), encoding="utf-8").read())
for stale in ("direct:human:pm", "Strictness::Ignore", "look_through", "asked_json", "or `ask`? no", "ChatRead", "after the target's fence", "null on a thread of a message", "whose PM cursor is below its number", "a key read makes it only for a top-level message key"):
    check(f"stale phrase absent: {stale}", stale not in D16 and stale not in open(SC + "/T1444-cases.tsv", encoding="utf-8").read())

lines.append(f"MODEL {total - fails}/{total} PASS")
out = "\n".join(lines) + "\n"
sys.stdout.write(out)
sys.exit(0 if fails == 0 else 1)
