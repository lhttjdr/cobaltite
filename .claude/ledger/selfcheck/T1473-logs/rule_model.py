# T1473-1 rule model: implements the rules of DESIGN 16.16 and tries every matrix row against them.
# The rows (gen_matrix.py) carry input data and a literal expected value; this file computes the
# output from the input with the rule (it never reads a row's expected value) and compares.
# Writes selfcheck/T1473-logs/rule-against-rows.log.
import sqlite3
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from gen_matrix import ROWS  # noqa: E402

ROOT = HERE.parents[3]
DESIGN = ROOT / "tools/pm/DESIGN.md"
MIGRATION_0009 = ROOT / "tools/pm/core/migrations/0009.sql"
TODAY = "2027-01-02"
STATUS = {"bad_request": 400, "not_found": 404, "not_allowed": 403, "bad_transition": 409, "thread_only": 409, "too_fast": 429, "mirror": 423}
SERVER_AUTHOR = {"kind": "server", "id": "server", "name": "服务", "role": None}
TRIGGERS = {"before_entry_issue", "before_entry_task", "write_notice_issue", "write_notice_task", "post_to_issue_task", "post_to_thread", "reply_to_entry", "settings_issue_task"}
PER_MIN = {"public": 20, "sprint": 12, "delivery": 20, "issue": 20, "task": 20, "direct": 30}
SLOW = {"public": 0, "sprint": 5, "delivery": 0, "issue": 0, "task": 0, "direct": 0}


def r(code, words):
    return f"{STATUS[code]} {code}: {words}"


def first_120(text):
    t = text.strip()
    out = t[:120]
    return out + "…" if len(t) > 120 else out


def kind_of(chan):
    return chan.split(":", 1)[0]


def group_of(kind, state=""):
    return {"public": "public", "direct": "direct", "issue": "thread", "task": "thread"}.get(kind, "public" if state == "active" else ("delivery" if kind == "delivery" and state == "open" else "archive"))


# ---- channels list -------------------------------------------------------------
def list_groups(inp):
    today, active = inp["today"], inp.get("active")
    chans = inp.get("channels", [])
    pub_day = active or today
    pub = ["public", f"sprint:{pub_day}"]
    delivery = sorted(c["id"] for c in chans if c.get("kind") == "delivery" and c.get("state") == "open")
    arch = []
    for c in chans:
        if c.get("kind") == "delivery" and c.get("state") in ("pushed", "given_up"):
            day = c.get("pushed_day") if c.get("state") == "pushed" else c.get("closed_day")
            arch.append((day or "0000-00-00", c["id"]))
        elif c.get("kind") == "sprint":
            day = c.get("day") or c["id"].split(":", 1)[1]
            if f"sprint:{day}" != f"sprint:{pub_day}":
                arch.append((day, c["id"]))
    arch.sort(reverse=True)
    direct = [c["id"] for c in chans if c.get("kind") == "direct"]
    return {"public": pub, "delivery": delivery, "archive": [i for _, i in arch], "direct": direct}


def member_channel_list(inp):
    reader = inp["reader"]
    out = []
    for c in inp.get("channels", []):
        k = c.get("kind")
        if k in ("issue", "task"):
            continue
        if k == "direct" and reader not in (c.get("a"), c.get("b")):
            continue
        out.append(c["id"])
    return out


def thread_search(inp):
    q = (inp.get("q") or "").strip().lower()
    out = []
    for it in inp.get("issues", []):
        if q:
            hay = [it["id"].lower(), it.get("title", "").lower()]
            for a in it.get("assignees", []):
                hay += [a.get("id", "").lower(), a.get("name", "").lower(), a.get("role_label", "").lower()]
            if not any(q in h for h in hay):
                continue
        elif not inp.get("all"):
            continue
        elif it.get("state") in ("done", "dropped"):
            continue
        out.append(f"issue:{it['id']}")
    return out[:50]


# ---- host, root, rehome --------------------------------------------------------
def host_of_issue(inp):
    issue = inp["issue"]
    carriers = []
    for l in inp.get("links", []):
        if l["to"] != issue or l["kind"] != "contains" or l.get("planned", 0) != 0 or l.get("until") is not None:
            continue
        if inp.get("items", {}).get(l["from"]) == "open":
            carriers.append(l["from"])
    return f"delivery:{min(carriers)}" if carriers else "public"


def thread_only_effective(inp):
    ex = inp.get("chat_issue_thread_only")
    if ex is not None:
        return bool(ex)
    return inp.get("issue_state") in ("done", "dropped")


def root_key(inp):
    return f"i{inp['issue']}" if not inp.get("materialized") else f"m{inp['root_num']}"


def virtual_root(inp):
    i = inp["issue"]
    return {"key": f"i{i}", "number": None, "entry": None, "channel": inp["host"], "root": None,
            "at": inp["created_at"], "author": dict(SERVER_AUTHOR), "kind": "notice",
            "text": f"{i} {inp['title']}", "source": "server", "file": None, "to_label": None,
            "edited": None, "withdrawn": None, "truncated": False, "hidden": 0,
            "replies": inp["replies"], "ask": None, "answers": None, "option": None,
            "told": False, "version": 1, "item": i}


def materialized_root(inp):
    i = inp["issue"]
    return {"key": f"m{inp['number']}", "number": inp["number"], "channel": inp["host"], "at": inp["at"],
            "author": dict(SERVER_AUTHOR), "kind": "notice", "source": "server",
            "text": f"{i} {inp['title']}", "item": i, "replies": inp["replies"]}


def materialize(inp):
    if inp.get("root_exists"):
        return True
    return inp.get("trigger") in TRIGGERS


def rehome(inp):
    if inp["action"] in ("AddToDelivery", "TakeOutOfDelivery") and inp.get("has_root"):
        return inp["host_after"]
    return inp["root_channel"]


# ---- thread content, replies, latest, cursor ----------------------------------
def thread_rows(inp):
    items = []
    for e in inp.get("entries", []):
        items.append((e["at"], 0, e["number"], {"key": e["key"], "item": e["item"]}))
    for m in inp.get("chats", []):
        items.append((m["at"], 1, m["number"], {"key": m["key"], "item": m["item"]}))
    items.sort(key=lambda x: (x[0], x[1], x[2]))
    return [x[3] for x in items]


def cursor_of(inp):
    return {"chat": max(inp.get("chat_numbers") or [0]), "entry": max(inp.get("entry_numbers") or [0])}


def replies_summary(inp):
    if inp["mode"] == "announcement":
        unread = unread_thread({"reader": inp["reader"], "human": inp.get("human", False), "pm": inp.get("pm", False),
                                "watched": inp.get("watched"), "thread": inp["thread"], "channels": inp["channels"]})
        items = []
        keys_by = {}
        for ch in inp["channels"]:
            for e in ch.get("entries", []):
                items.append((e["at"], 0, e["number"]))
                keys_by[(0, e["number"])] = f"e{e['number']}"
            for m in ch.get("msgs", []):
                if m.get("root") == "announcement" or m.get("in_thread", True):
                    items.append((m["at"], 1, m["number"]))
                    keys_by[(1, m["number"])] = f"m{m['number']}"
        items.sort()
        count = len(items)
        last = keys_by[(items[-1][1], items[-1][2])] if items else None
        return {"count": count, "last_key": last, "unread": unread["unread"], "following": bool(inp["thread"].get("following"))}
    # message thread m<n> of a real channel (16.2)
    root_n = inp["root_num"]
    replies = [m for m in inp.get("msgs", []) if m.get("root") == root_n]
    unread = 0
    following = bool(inp["thread"].get("following"))
    for m in replies:
        if m.get("withdrawn") is not None or m["user"] == inp["reader"]:
            continue
        if m["kind"] not in ("message", "sendmessage", "decision"):
            continue
        counts = following or inp["reader"] in m.get("mentions", []) or m.get("root_wrote_by_reader", False) or inp.get("chan_kind") == "direct"
        if counts and m["number"] > inp["thread"].get("last_chat", 0):
            unread += 1
    replies.sort(key=lambda m: m["number"])
    return {"count": len(replies), "last_key": f"m{replies[-1]['number']}" if replies else None,
            "unread": unread, "following": following}


def latest_of(inp):
    k = inp["chan_kind"]
    if k in ("issue", "task"):
        cand = []
        for e in inp.get("entries", []):
            cand.append((e["at"], 0, e["number"], e["key"]))
        for m in inp.get("chats", []):
            if m.get("is_announcement_root"):
                continue
            if m.get("withdrawn") is not None:
                continue
            cand.append((m["at"], 1, m["number"], m["key"]))
        if not cand:
            return None
        return sorted(cand, key=lambda x: (x[0], x[1], x[2]))[-1][3]
    cand = []
    for m in inp.get("chats", []):
        if m.get("root") is None and m.get("entry") is None and m.get("withdrawn") is None:
            cand.append((m["at"], 1, m["number"], m["key"]))
    for e in inp.get("entries", []):
        if e.get("answers") is None and e.get("withdrawn") is None:
            cand.append((e["at"], 0, e["number"], e["key"]))
    if not cand:
        return None
    return sorted(cand, key=lambda x: (x[0], x[1], x[2]))[-1][3]


# ---- keys and read ------------------------------------------------------------
def resolve_key(key, world):
    if key.startswith("i"):
        item = key[1:]
        return f"i{item}" if world.get("items", {}).get(item) == "issue" else r("not_found", f"There is no message {key}.")
    kind, num = key[0], key[1:]
    if kind == "m":
        msg = world.get("messages", {}).get(key)
        if msg is None:
            return r("not_found", f"There is no message {key}.")
        if msg.get("unplaced"):
            return r("bad_request", f"{key} is not in a channel: pm chat move {key} <channel> first.")
        if msg.get("issue"):
            return f"i{msg['issue']}"
        return key
    entry = world.get("entries", {}).get(key)
    if entry is None:
        return r("not_found", f"There is no message {key}.")
    ik = world.get("items", {}).get(entry["item"])
    if ik == "issue":
        return f"i{entry['item']}"
    if ik == "task":
        return f"i{world['tasks'][entry['item']]}"
    if ik in ("delivery", "sprint"):
        return key
    return r("bad_request", f"{key} is not in a channel.")


def post_outcome(inp):
    if inp.get("root_withdrawn"):
        return r("bad_transition", f"{inp['root_key']} was withdrawn: start a new message.")
    chan = inp["channel"]
    if not inp.get("thread") and kind_of(chan) in ("issue", "task"):
        if thread_only_effective(inp):
            return r("thread_only", f"#{chan} takes replies in threads only: give the thread of a message you answer.")
    return "ok"


def stored_channel(inp):
    if inp["destination"] in ("thread_i", "thread_root"):
        return inp["issue_channel"]
    if inp["destination"] == "thread_entry":
        return inp["entry_channel"]
    return inp["channel"]


def post_answer(inp):
    if inp["destination_kind"] == "real_top":
        return {"channel": inp["host"], "thread": None}
    return {"channel": inp["host"], "thread": inp["root_key"]}


def post_line(inp):
    if inp.get("thread"):
        return f"{inp['key']} #{inp['channel']} thread {inp['thread']}"
    return f"{inp['key']} #{inp['channel']}"


def limits(kind):
    return {"per_minute": PER_MIN[kind], "slow_seconds": SLOW[kind]}


def settings_apply(inp):
    chan = inp["channel"]
    k = kind_of(chan)
    asked = inp.get("asked_to", "absent")
    slow_present = inp.get("slow_present", False)
    if k in ("issue", "task"):
        if slow_present:
            return r("bad_request", "slow_seconds is of a channel.")
        state = {"issue_state": inp.get("issue_state", "doing"), "chat_issue_thread_only": inp.get("chat_issue_thread_only")}
        if asked == "absent":
            eff = thread_only_effective(state)
        elif asked == "null":
            eff = inp.get("issue_state") in ("done", "dropped")
            state["chat_issue_thread_only"] = None
        else:
            state["chat_issue_thread_only"] = asked
            eff = bool(asked)
        return {"channel": chan, "thread_only": eff, "slow_seconds": 0, "materialize_root": not inp.get("root_exists", False)}
    base_to = False
    base_slow = SLOW[k]
    eff = base_to if asked == "absent" else (base_to if asked == "null" else bool(asked))
    slow = base_slow if not slow_present else (base_slow if inp.get("asked_slow") == "null" else inp.get("slow_value", base_slow))
    return {"channel": chan, "thread_only": eff, "slow_seconds": slow}


def move_error(inp):
    target = inp["target"]
    if kind_of(target) in ("issue", "task"):
        return r("bad_request", f"#{target} is a thread: move a mirror to a channel.")
    if inp.get("actor_role") != "pm":
        return "403 not_allowed: chat_move is the PM's"
    return "ok"


def read_prepare(inp):
    world = inp.get("world", {})
    if "keys" in inp:
        keys = inp["keys"]
        if not keys:
            return r("bad_request", "No key is named.")
        if any(k in inp for k in ("channel", "thread", "following", "up_to_chat", "up_to_entry", "muted")):
            return r("bad_request", "Give keys, or a channel or a thread, not both.")
        for key in keys:
            res = resolve_key(key, world)
            if res.startswith(("4")):
                return res
        return "ok"
    if "channel" in inp and "thread" in inp:
        return r("bad_request", "Give a channel or a thread, not both.")
    if "channel" in inp:
        if inp.get("following") is not None:
            return r("bad_request", "Following is of a thread.")
        return "ok"
    if "thread" in inp:
        res = resolve_key(inp["thread"], world)
        if res.startswith("4"):
            return res
        if inp.get("up_to_chat") is not None or inp.get("up_to_entry") is not None:
            return r("bad_request", "A thread read knows only following and muted.")
        return "ok"
    if inp.get("following") is not None:
        return r("bad_request", "Following is of a thread.")
    if inp.get("up_to_chat") is not None:
        return r("bad_request", "Up to chat needs a channel.")
    if inp.get("up_to_entry") is not None:
        return r("bad_request", "Up to entry needs a channel.")
    if inp.get("muted") is not None:
        return r("bad_request", "Muting needs a channel or a thread.")
    return "ok"


def read_thread_apply(inp):
    existing = list(inp.get("existing_channels", []))
    latest = inp.get("latest_by_channel", {})
    tl = inp["thread_latest"]
    uc, ue = inp.get("up_to_chat"), inp.get("up_to_entry")
    tc = tl[0] if uc is None else min(tl[0], uc)
    te = tl[1] if ue is None else min(tl[1], ue)
    cur = inp.get("current_thread", {"last_chat": 0, "last_entry": 0, "following": False, "muted": False})
    channels = {}
    for cid in existing:
        la = latest.get(cid, [0, 0])
        c = la[0] if uc is None else min(la[0], uc)
        e = la[1] if ue is None else min(la[1], ue)
        channels[cid] = [c, e]
    follow = inp["following"] if inp.get("following") is not None else bool(cur.get("following"))
    muted = inp["muted"] if inp.get("muted") is not None else bool(cur.get("muted"))
    return {"channels_marked": sorted(existing), "channel_rows_created": 0, "root_created": False,
            "channels": channels, "thread": {"last_chat": tc, "last_entry": te, "following": bool(follow), "muted": bool(muted)}}


def read_keys_apply(inp):
    key = inp["key"]
    tc, te = inp.get("thread_current", [0, 0])
    chans = inp["channels"]
    if key.startswith("i"):
        tl = inp["thread_latest"]
        return {"thread": [tl[0], tl[1]], "channels": {cid: [c["latest_chat"], c["latest_entry_of_item"]] for cid, c in chans.items()}}
    n = inp["n"]
    if key.startswith("m"):
        out = {}
        for cid, c in chans.items():
            cur_c, cur_e = c["current"]
            out[cid] = [max(cur_c, min(c["latest_chat"], n)), cur_e]
        return {"thread": [max(tc, n), te], "channels": out}
    out = {}
    for cid, c in chans.items():
        cur_c, cur_e = c["current"]
        out[cid] = [cur_c, max(cur_e, min(c["latest_entry_of_item"], n))]
    return {"thread": [tc, max(te, n)], "channels": out}


def key_real(inp):
    cur = inp.get("current", [0, 0])
    if inp["kind"] == "top":
        return {"last_chat": max(cur[0], inp["n"]), "last_entry": cur[1]}
    return {"last_chat": cur[0], "last_entry": max(cur[1], inp["n"])}


def read_all(inp):
    rows = inp.get("channel_rows", {})
    created = sorted(c for c in inp.get("watched_real", []) if not rows.get(c, False))
    return {"marked": inp["before"], "unread": 0, "followed_cleared": sorted(inp.get("followed", [])),
            "rows_created": created, "thread_channel_rows_created": 0}


# ---- unread -------------------------------------------------------------------
def unread_thread(inp):
    reader = inp["reader"]
    human = inp.get("human", False)
    pm = inp.get("pm", False)
    watched = None if human else inp.get("watched", [])
    thread = inp.get("thread", {"last_chat": 0, "last_entry": 0, "following": 0, "muted": 0})
    unread = 0
    mentions = 0
    for ch in inp.get("channels", []):
        if watched is not None and ch["id"] not in watched:
            continue
        if not ch.get("row", True):
            continue
        read = ch.get("read") or {}
        rl = read.get("last_chat")
        c = max(rl if rl is not None else ch.get("first_chat", 0), thread.get("last_chat", 0))
        rle = read.get("last_entry")
        e = max(rle if rle is not None else ch.get("first_entry", 0), thread.get("last_entry", 0))
        for m in ch.get("msgs", []):
            if m["kind"] not in ("message", "sendmessage", "decision") or m.get("withdrawn") is not None:
                continue
            if m["user"] == reader:
                continue
            if pm and not m.get("delivered", True):
                continue
            if m["number"] > c:
                unread += 1
            if reader in m.get("mentions", []):
                mentions += 1
        if not pm:
            for en in ch.get("entries", []):
                if en["kind"] not in ("comment", "report") or en.get("withdrawn") is not None:
                    continue
                if en["user"] == reader:
                    continue
                if en["number"] > e:
                    unread += 1
    muted = bool(thread.get("muted"))
    return {"unread": 0 if muted else unread, "mentions": mentions, "muted": muted}


def entry_count(inp):
    out = {}
    for en in inp.get("entries", []):
        counts = en["kind"] in ("comment", "report") and en.get("withdrawn") is None and not en.get("own", False)
        out[en["label"]] = 1 if counts else 0
    return out


def total_unread(inp):
    total = 0
    mentions = 0
    for g in inp.get("real", []) + inp.get("threads", []):
        mentions += g["mentions"]
        total += g["mentions"] if g["muted"] else g["unread"]
    return {"total": total, "mentions": mentions}


def unread_answer(inp):
    channels = [c["id"] for c in inp.get("real_channels", []) if c.get("kind", "public") not in ("issue", "task") and (c["unread"] > 0 or c["mentions"] > 0)]
    threads = [t["root"] for t in inp.get("threads", []) if t["unread"] > 0 or t["mentions"] > 0]
    return {"channels": channels, "threads": threads}


def watched_ids(inp):
    ids = set()
    for a in inp.get("assignments", []):
        ids.add(f"task:{a['task']}")
        if a.get("issue"):
            ids.add(f"issue:{a['issue']}")
    ids.update(inp.get("directs", []))
    ids.update(inp.get("mention_channels", []))
    for root in inp.get("followed_roots", []):
        if root.startswith("i"):
            issue = root[1:]
            for row in inp.get("channel_rows", []):
                if row == f"issue:{issue}":
                    ids.add(row)
                elif row.startswith("task:") and inp.get("tasks", {}).get(row.split(":", 1)[1]) == issue:
                    ids.add(row)
        elif root.startswith("m"):
            c = inp.get("root_channels", {}).get(root)
            if c:
                ids.add(c)
    if inp.get("pm"):
        ids.update(inp.get("delivery_channels", []))
    return sorted(ids)


def entry_in_watched(inp):
    item = inp["item"]
    if item in inp.get("tasks", {}):
        want = f"task:{item}"
    else:
        want = f"issue:{item}"
    return want in inp.get("watched", [])


# ---- views --------------------------------------------------------------------
def channel_view(inp):
    asked = inp["asked"]
    if asked == "public":
        return {"pinned": True, "root": None, "host": None, "thread_item": None, "item": None, "kind": "public",
                "thread_only": bool(inp.get("thread_only", False)), "muted": bool(inp.get("thread_muted")),
                "unread": inp.get("unread", 0), "mentions_unread": inp.get("mentions", 0), "last": inp.get("last")}
    issue = inp["issue"]
    root = f"i{issue}" if not inp.get("root_exists") else f"m{inp['root_num']}"
    asked_kind = kind_of(asked)
    return {"pinned": False, "root": root, "host": inp["host"], "thread_item": issue, "item": asked.split(":", 1)[1],
            "kind": asked_kind, "thread_only": thread_only_effective(inp), "muted": bool(inp.get("thread_muted")),
            "unread": inp.get("unread", 0), "mentions_unread": inp.get("mentions", 0), "last": inp.get("last")}


def thread_summary(inp):
    if inp["kind"] == "issue":
        title, item = f"{inp['id']} {inp['title']}", inp["id"]
    else:
        title, item = first_120(inp["root_text"]), None
    return {"title": title, "item": item, "channel": inp["channel"], "channel_title": inp.get("channel_title", ""),
            "last_at": inp.get("last_at"), "last_text": inp.get("last_text")}


def inbox_shape(inp):
    if kind_of(inp["channel"]) in ("issue", "task"):
        return {"channel": inp["host"], "item": inp["item"]}
    return {"channel": inp["channel"], "item": None}


def human_unheard(inp):
    groups = {}
    pm_msgs = inp.get("pm_messages", [])
    changes = inp.get("pm_changes", [])
    for msg in inp.get("messages", []):
        if msg.get("withdrawn") is not None or msg.get("user") != "human" or msg.get("kind") != "message":
            continue
        chan = msg["channel"]
        if chan.startswith("direct:"):
            continue
        in_issue = kind_of(chan) in ("issue", "task")
        if in_issue:
            issue = msg["issue"]
            key, display = f"i{issue}", issue
            heard = any(p.get("issue") == issue and p["at"] > msg["at"] for p in pm_msgs)
            heard = heard or any(c.get("issue") == issue and c["at"] > msg["at"] for c in changes)
        else:
            key, display = chan, msg.get("display", chan)
            root = msg.get("root")

            def same(p):
                return p.get("channel") == chan and (root is None or p.get("root") == root)

            heard = any(same(p) and p["at"] > msg["at"] for p in pm_msgs)
            if msg.get("item"):
                heard = heard or any(c.get("item") == msg["item"] and c["at"] > msg["at"] for c in changes)
        heard = heard or any(c.get("told_from") == f"m{msg['number']}" for c in changes)
        if heard:
            continue
        g = groups.setdefault(key, {"key": key, "display": display, "count": 0, "at": 10**18, "text": "", "text_at": -1})
        g["count"] += 1
        g["at"] = min(g["at"], msg["at"])
        if msg["at"] >= g["text_at"]:
            g["text"] = msg["text"]
            g["text_at"] = msg["at"]
    lines = []
    for g in sorted(groups.values(), key=lambda x: (x["at"], x["key"])):
        first = g["text"].splitlines()[0][:80]
        lines.append(f"CHAT {g['count']} from the user in #{g['display']}: {first}; pm chat show {g['key']}")
    return lines


def threads_mine(inp):
    reader = inp["reader"]
    all_ = inp.get("all", False)
    cands = []
    for it in inp.get("issues", []):
        issue = it["id"]
        open_a = [a for a in it.get("assignments", []) if a.get("until") is None and a.get("issue") == issue]
        cand = it.get("has_chat_issue") or bool(it.get("channel_rows")) or bool(it.get("thread_reads")) or bool(open_a)
        if not cand:
            continue
        mine = any(t["user"] == reader and t.get("following") for t in it.get("thread_reads", []))
        mine = mine or reader in it.get("named", []) or reader in it.get("wrote", [])
        mine = mine or any(a["user"] == reader for a in open_a) or it.get("unread", 0) > 0 or it.get("mentions", 0) > 0
        if all_ or mine:
            cands.append({"root": f"i{issue}", "unread": it.get("unread", 0), "mentions": it.get("mentions", 0), "last_at": it.get("last_at")})
    for m in inp.get("message_threads", []):
        if str(m.get("channel_kind", "")).startswith("direct"):
            continue
        follows = m.get("follows", [])
        if not (m.get("replies", 0) > 0 or follows):
            continue
        mine = reader in follows or reader in m.get("named", []) or reader in m.get("wrote", [])
        mine = mine or m.get("unread", 0) > 0 or m.get("mentions", 0) > 0
        if all_ or mine:
            cands.append({"root": m["key"], "unread": m.get("unread", 0), "mentions": m.get("mentions", 0), "last_at": m.get("last_at")})
    cands.sort(key=lambda x: (0 if x["mentions"] > 0 else 1, 0 if x["unread"] > 0 else 1, 0 if x["last_at"] is not None else 1, -(x["last_at"] or 0), x["root"]))
    return {"keys": [c["root"] for c in cands[:50]], "more": len(cands) > 50}


# ---- deliveries, mentions, directs, permissions, notices ----------------------
def delivery_reason(inp):
    author = inp.get("author")
    if author not in ("human", "member", "pm"):
        return "none"
    if inp.get("mentions"):
        return "mention"
    if inp.get("reply_to") == "server":
        return "none-reply"
    if author == "human" and inp.get("reply_to") == "member":
        return "reply"
    if author == "human":
        return "user"
    return "none"


def mention_scan(inp):
    w = inp["word"]
    if not inp.get("known"):
        return r("not_found", f"Nobody is called @{w}. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks.")
    return 0 if inp.get("kind") in ("issue", "task") else 1


def direct_of(inp):
    a, b = sorted([inp["a"], inp["b"]])
    return f"direct:{a}:{b}"


def direct_user_error(inp):
    if inp.get("actor_role") != "pm" and inp.get("target") == "user":
        return r("not_allowed", "Only the PM writes to the user directly: ask the PM to pass it on.")
    return "ok"


def permission(inp):
    kind, verb = inp["kind"], inp["verb"]
    if verb in ("chat_settings", "chat_move", "chat_give"):
        return "403" if kind == "member" else "ok"
    if verb == "comment" and kind in ("system", "conductor"):
        return r("not_allowed", f"{kind} may not comment: ask the PM.")
    return "ok"


def mirror_check(inp):
    if inp.get("mode") == "mirror" and not inp.get("is_read"):
        return "423 mirror"
    return "ok"


def notice_channel(inp):
    return f"{inp['kind']}:{inp['item']}"


def add_notices(inp):
    d, i = inp["delivery"], inp["issue"]
    return {"notices": [f"delivery:{d}", f"issue:{i}"], "root_channel": f"delivery:{d}"}


def design_0010():
    text = DESIGN.read_text()
    i = text.index("#### 16.16.3")
    j = text.index("```sql", i)
    k = text.index("```", j + 6)
    return text[j + 6:k].strip()


def migration_eval(inp):
    sql10 = design_0010()
    sql09 = MIGRATION_0009.read_text()
    con = sqlite3.connect(":memory:", isolation_level=None)
    con.execute("PRAGMA foreign_keys = OFF")
    con.execute("CREATE TABLE user (id TEXT PRIMARY KEY) STRICT")
    con.execute("CREATE TABLE item (id TEXT PRIMARY KEY) STRICT")
    con.executescript(sql09)
    for u in inp.get("users", []):
        con.execute("INSERT OR IGNORE INTO user (id) VALUES (?)", (u,))
    for row in inp.get("rows", []):
        con.execute("INSERT INTO chat_channel (id,kind,a,b,created,first_chat,first_entry,thread_only,slow_seconds) VALUES (?,?,?,?,?,?,?,?,?)",
                    (row["id"], row["kind"], row.get("a", ""), row.get("b", ""), row.get("created", 1), row.get("first_chat", 0), row.get("first_entry", 0), row.get("thread_only"), row.get("slow_seconds")))
    for row in inp.get("reads", []):
        con.execute("INSERT INTO chat_read (channel,user,last_chat,last_entry,muted) VALUES (?,?,?,?,?)",
                    (row["channel"], row["user"], row.get("last_chat", 0), row.get("last_entry", 0), row.get("muted", 0)))
    for row in inp.get("threads", []):
        con.execute("INSERT INTO chat_thread_read (root,user,last_chat,last_entry,following) VALUES (?,?,?,?,?)",
                    (row["root"], row["user"], row.get("last_chat", 0), row.get("last_entry", 0), row.get("following", 0)))
    for msg in inp.get("messages", []):
        con.execute("INSERT INTO chat_message (number,channel,at,agent,kind,text,source) VALUES (?,?,?,?,?,?,?)",
                    (msg["number"], msg["channel"], msg.get("at", 1), "a", "message", "x", "chat"))

    def snapshot():
        return [[x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]] for x in con.execute(
            "SELECT id,kind,a,b,created,first_chat,first_entry,thread_only,slow_seconds FROM chat_channel ORDER BY id")]

    before = snapshot()
    con.execute("BEGIN")
    for stmt in [s.strip() for s in sql10.split(";") if s.strip()]:
        con.execute(stmt)
    con.execute("PRAGMA user_version = 10")
    after = snapshot()
    fk_rows = con.execute("SELECT count(*) FROM pragma_foreign_key_check").fetchone()[0]
    muted_values = [x[0] for x in con.execute("SELECT muted FROM chat_thread_read ORDER BY root, user")]
    cols = [x[1] for x in con.execute("PRAGMA table_info(chat_issue)")]
    ci_rows = con.execute("SELECT count(*) FROM chat_issue").fetchone()[0]

    def try_sql(sql, args=()):
        con.execute("SAVEPOINT t")
        try:
            con.execute(sql, args)
            ok = True
        except sqlite3.Error:
            ok = False
        con.execute("ROLLBACK TO t")
        con.execute("RELEASE t")
        return ok

    public_ok = try_sql("INSERT INTO chat_channel (id,kind,a,b,created) VALUES ('public','public','','',1)")
    bad_rejected = not try_sql("INSERT INTO chat_channel (id,kind,a,b,created) VALUES ('x','bogus','','',1)")
    legacy = [[x[0], x[1], x[2]] for x in con.execute(
        "SELECT id,thread_only,slow_seconds FROM chat_channel WHERE thread_only IS NOT NULL OR slow_seconds IS NOT NULL ORDER BY id")]
    legacy_read = [[x[0], x[1], x[2]] for x in con.execute("SELECT channel,user,muted FROM chat_read ORDER BY channel,user")]
    read_rows = con.execute("SELECT count(*) FROM chat_read").fetchone()[0]
    msg_rows = con.execute("SELECT count(*) FROM chat_message").fetchone()[0]
    con.execute("ROLLBACK")
    sel = inp["sel"]
    return {
        "channels_kept": after,
        "channels_before_after": [before, after],
        "fk_rows": fk_rows,
        "muted_values": muted_values,
        "chat_issue": {"cols": cols, "rows": ci_rows},
        "public_accepts": public_ok,
        "bad_kind_rejected": bad_rejected,
        "legacy": legacy,
        "legacy_read_muted": legacy_read,
        "read_rows_kept": read_rows,
        "messages_kept": msg_rows,
    }[sel]


CHECK = {
    "list_groups": list_groups,
    "group_of": lambda inp: group_of(inp["kind"], inp.get("state", "")),
    "member_channel_list": member_channel_list,
    "thread_search": thread_search,
    "host": host_of_issue,
    "thread_only": thread_only_effective,
    "root_key": root_key,
    "virtual_root": virtual_root,
    "materialized_root": materialized_root,
    "materialize": materialize,
    "rehome": rehome,
    "thread_rows": thread_rows,
    "cursor_of": cursor_of,
    "replies_summary": replies_summary,
    "latest_of": latest_of,
    "resolve_key": lambda inp: resolve_key(inp["key"], inp["world"]),
    "post_outcome": post_outcome,
    "stored_channel": stored_channel,
    "post_answer": post_answer,
    "post_line": post_line,
    "limits": lambda inp: limits(inp["kind"]),
    "settings_apply": settings_apply,
    "move_error": move_error,
    "read_prepare": read_prepare,
    "read_thread_apply": read_thread_apply,
    "read_keys_apply": read_keys_apply,
    "key_real": key_real,
    "read_all": read_all,
    "unread_thread": unread_thread,
    "entry_count": entry_count,
    "total_unread": total_unread,
    "unread_answer": unread_answer,
    "watched_ids": watched_ids,
    "entry_in_watched": entry_in_watched,
    "channel_view": channel_view,
    "thread_summary": thread_summary,
    "inbox_shape": inbox_shape,
    "human_unheard": human_unheard,
    "threads_mine": threads_mine,
    "threads_len": lambda inp: {"len": len(threads_mine(inp)["keys"]), "more": threads_mine(inp)["more"]},
    "delivery_reason": delivery_reason,
    "mention_scan": mention_scan,
    "direct_of": direct_of,
    "direct_user_error": direct_user_error,
    "permission": permission,
    "mirror_check": mirror_check,
    "notice_channel": notice_channel,
    "add_notices": add_notices,
    "migration_eval": migration_eval,
}

READ_EVIDENCE = {
    "read": "read DESIGN 16.16 and the named code/test files (reader lines of T1473-design.tsv); the code task holds the test",
    "today": "selfcheck/T1473-logs/today.log (live service database and CLI, 2027-01-02)",
    "web": "read web/src/chat.tsx, web/src/api/chat.ts, web/src/test/chat.test.tsx, more.test.tsx, screens.test.tsx, web/e2e/chat.spec.ts, web/dev/trial.py",
    "cli": "read tools/pm/cli/src/main.rs chat arms, cli/tests/commands.txt",
}


def run():
    out = ["# T1473-1 rule against rows (tools/pm/DESIGN.md 16.16, 16.1-16.15)",
           f"# matrix rows: {len(ROWS)}; cases PT-001..PT-061; model rows: {sum(1 for x in ROWS if x['check'])}",
           "# today probes: selfcheck/T1473-logs/today.log", "", "## matrix"]
    passed = read = failed = 0
    by_case = {}
    for row in ROWS:
        by_case.setdefault(row["answer"], []).append(row)
        if row["check"] is None:
            read += 1
            out.append(f"READ {row['answer']} {row['what']} -> {row['form']} [{row['way']}: {READ_EVIDENCE.get(row['way'], 'read')}]")
            continue
        try:
            got = CHECK[row["check"]](row["inp"])
            ok = got == row["expect"]
        except Exception as e:  # a check that cannot run is a failure, never a pass
            got, ok = f"ERROR {type(e).__name__}: {e}", False
        if ok:
            passed += 1
            out.append(f"PASS {row['answer']} {row['what']}: {got!r}")
        else:
            failed += 1
            out.append(f"FAIL {row['answer']} {row['what']}: got {got!r} expected {row['expect']!r}")
    out += ["", f"matrix summary: {len(ROWS)} rows = {passed} PASS + {read} READ + {failed} FAIL"]
    assert passed + read + failed == len(ROWS)
    out += ["", "## cases (PT-001..PT-061, counted from the matrix rows)"]
    c_pass = c_read = c_fail = 0
    for i in range(1, 62):
        cid = f"PT-{i:03d}"
        rows = by_case.get(cid, [])
        model = [r for r in rows if r["check"] is not None]
        if not rows:
            out.append(f"FAIL {cid} no matrix row answers this case")
            c_fail += 1
            continue
        bad = 0
        for r in model:
            try:
                if CHECK[r["check"]](r["inp"]) != r["expect"]:
                    bad += 1
            except Exception:
                bad += 1
        if bad:
            out.append(f"FAIL {cid} {rows[0]['what']} ({len(rows)} rows, {bad} model rows fail)")
            c_fail += 1
        elif model:
            out.append(f"PASS {cid} {rows[0]['what']} ({len(rows)} rows: {len(model)} model, {len(rows) - len(model)} read)")
            c_pass += 1
        else:
            out.append(f"READ {cid} {rows[0]['what']} ({len(rows)} rows) [{rows[0]['way']}]")
            c_read += 1
    out += ["", f"cases summary: 61 cases = {c_pass} PASS + {c_read} READ + {c_fail} FAIL"]
    log = HERE / "rule-against-rows.log"
    log.write_text("\n".join(out) + "\n")
    print(f"rows {len(ROWS)}: {passed} PASS, {read} READ, {failed} FAIL; cases 61: {c_pass} PASS, {c_read} READ, {c_fail} FAIL -> {log}")
    return 0 if failed == 0 and c_fail == 0 else 1


if __name__ == "__main__":
    raise SystemExit(run())
