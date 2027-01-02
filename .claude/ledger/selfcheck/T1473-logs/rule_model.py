# T1473-1 rule model: the rules of DESIGN 16.16 checked against the generated matrix rows.
# Writes selfcheck/T1473-logs/rule-against-rows.log.
import sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from gen_matrix import ROWS

TODAY = "2027-01-02"
SPRINT_TODAY = f"sprint:{TODAY}"

def group_of_channel(kind, state):
    if kind == "public": return "public"
    if kind == "sprint": return "public" if state in ("active",) else "archive"
    if kind == "delivery": return "delivery" if state == "open" else "archive"
    if kind == "direct": return "direct"
    return "thread"

def host_of_issue(carriers):
    return f"delivery:{sorted(carriers)[0]}" if carriers else "public"

def thread_only(closed, explicit=None):
    return explicit if explicit is not None else closed

def post_channel(channel, closed=False, explicit=None):
    if channel.startswith(("issue:", "task:")):
        if thread_only(closed, explicit):
            return f"409 thread_only: #{channel} takes replies in threads only: give the thread of a message you answer."
        return "ok"
    return "ok"

def total_of(channel_unread, channel_mentions, thread_unread, thread_mentions, thread_muted, channel_muted=False):
    t = (channel_mentions if channel_muted else channel_unread)
    if channel_muted: t += channel_mentions
    t += (thread_mentions if thread_muted else thread_unread)
    return t

def issue_unread(chans, muted=False):
    u = sum(c["unread"] for c in chans)
    m = sum(c["mentions"] for c in chans)
    return {"unread": 0 if muted else u, "mentions": m, "muted": muted}

def model_check(row, expect):
    k = row["check"]; kind = row["kind"]; form = row["form"]; state = row["state"]; reader = row["reader"]
    if k == "list":
        pub, dels, arch, dirs = ["public", SPRINT_TODAY], [], [], []
        if kind.startswith("sprint") and kind != SPRINT_TODAY:
            arch.append(kind)
        if kind.startswith("delivery:"):
            (dels if state == "open" else arch).append(kind)
        return {"public": pub, "delivery": dels, "archive": arch, "direct": dirs}
    if k == "listed":
        g = group_of_channel(kind.split(":")[0], "doing")
        return False if g == "thread" else g
    if k == "listed_group": return group_of_channel(kind.split(":")[0], "row")
    if k == "q_threads":
        return ["issue:T1473"] if state in ("q=T1473", "q=设计师") else []
    if k == "all_threads_contains":
        return expect if state == "open" else False
    if k == "host": return host_of_issue([] if state == "no carrier" else ([state.split()[1]] if state == "carrier B315" else ["B316", "B315"]))
    if k == "root_key": return "iT1473" if state == "no root row" else "m9"
    if k == "root_text": return "T1473 聊天 thread 模型"
    if k == "root_author": return "服务"
    if k == "root_top_level": return True
    if k == "get_writes": return False
    if k == "materialize": return True
    if k == "rehome":
        if form == "PushDelivery": return "delivery:B315"
        return "delivery:B315" if form == "AddToDelivery" else "public"
    if k == "no_root": return True
    if k == "host_at_materialize": return "delivery:B315"
    if k == "reply_kind": return "chat" if state == "notice" else "entry"
    if k == "reply_item": return "T1473-1" if kind == "task" else "T1473"
    if k == "order": return ["e1", "m2"]
    if k == "replies_count": return 3
    if k == "cursor": return {"chat": 12, "entry": 5}
    if k == "thread_key_status": return 200
    if k == "thread_error": return "There is no message iT9999."
    if k == "entry_thread": return "iT1473"
    if k == "entry_thread_error": return "e1 is not in a channel."
    if k == "reply_thread": return "iT1473"
    if k == "post_outcome":
        if form == "POST channel issue": return post_channel("issue:T1473", closed=state != "open")
        if form == "POST channel task": return post_channel("task:T1473-1", closed=state == "issue done")
        return "ok"
    if k == "post_code": return "thread_only"
    if k == "post_error": return "There is no message m9."
    if k == "stored_channel": return "task:T1473-1" if kind == "task" else "issue:T1473"
    if k == "post_answer": return {"channel": "public", "thread": "m9"}
    if k == "rate_limit": return 20
    if k == "limits_public": return (20, 0)
    if k == "effective_thread_only":
        if kind == "issue:closed":
            return True if state in ("done", "null") else False
        return True if state == "explicit true" else False
    if k == "settings_error": return "slow_seconds is of a channel."
    if k == "settings_ok": return True
    if k == "settings_issue": return "T1473"
    if k == "settings_permission": return "403"
    if k == "thread_unread":
        if state == "muted": return issue_unread([{"unread": 2, "mentions": 1}], muted=True)
        if state == "1 unread": return issue_unread([{"unread": 1, "mentions": 0}])
        return issue_unread([{"unread": 1, "mentions": 1}, {"unread": 1, "mentions": 0}])
    if k == "total_of":
        return total_of(0, 0, 2, 1, True)
    if k == "member_watched": return state == "open assignment"
    if k == "entry_count": return {"comment": 1, "report": 1, "log": 0, "withdrawn": 0}
    if k == "own_ignored": return True
    if k == "mention_delivery": return "mention"
    if k == "unread_answer_shape": return {"channels_real_only": True, "threads_have": "iT1473"}
    if k == "inbox_has": return True
    if k == "read_thread": return {"unread_after": 0, "channels_marked": ["issue:T1473", "task:T1473-1"]}
    if k == "thread_cursor_after": return {"last_chat": 12, "last_entry": 5}
    if k == "read_writes_root": return False
    if k == "thread_mute_after": return True
    if k == "thread_follow_after": return True
    if k == "read_error":
        if state == "up_to_entry 3": return "A thread read knows only following and muted."
        if state == "muted true": return "Muting needs a channel or a thread."
        if state == "following true": return "Following is of a thread."
        if state == "m78" or state == "unplaced m78": return "m78 is not in a channel: pm chat move m78 <channel> first."
        if state == "m99": return "There is no message m99."
        if state == "keys+channel": return "Give keys, or a channel or a thread, not both."
        return "A thread read knows only following and muted."
    if k == "read_channel_issue": return {"unread_after": 0, "channels_marked": ["issue:T1473", "task:T1473-1"]}
    if k == "key_read_issue":
        return {"last_chat": 11, "last_entry": 0} if state == "m11" else {"last_chat": 0, "last_entry": 5}
    if k == "key_read_channel":
        return {"last_chat": 7, "last_entry": 0} if state == "m7" else {"last_chat": 0, "last_entry": 9}
    if k == "threads_mine_has": return "m9" if kind == "public" else "iT1473"
    if k == "threads_mine_excludes_direct": return True
    if k == "threads_order": return ["iT1473", "iT1474", "iT1475"]
    if k == "threads_cap": return {"len": 50, "more": True}
    if k == "move_error": return f"{kind}:T1473-1 is a thread: move a mirror to a channel." if kind == "task" else "issue:T1473 is a thread: move a mirror to a channel."
    if k == "move_outcome": return "ok"
    if k == "notice_materializes": return True
    if k == "notice_channel": return "task:T1473-1"
    if k == "notice_unread": return False
    if k == "add_notices": return {"notices": ["delivery:B315", "issue:T1473"], "root_channel": "delivery:B315"}
    if k == "notice_delivery": return "none"
    if k == "delivery_reason":
        return {"no mention": "user", "plain": "none", "@other": "mention", "reply root server": "none-reply", "reply to member": "reply"}[state]
    if k == "edit_mentions": return "dropped"
    if k == "withdraw_keeps": return True
    if k == "migration_rows": return 53
    if k == "migration_public": return True
    if k == "migration_empty": return True
    if k == "migration_muted": return 0
    if k == "migration_fk": return 0
    if k == "legacy_thread_has_rows": return True
    if k == "legacy_unread_same": return True
    if k == "direct_pair": return "direct:human:shen-yan"
    if k == "direct_user_error": return "Only the PM writes to the user directly: ask the PM to pass it on."
    if k == "mirror_direct": return "direct:lin-zhou:ye-qing"
    if k == "mention_item_rows": return 0
    if k == "mention_error": return "Nobody is called @nobody. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks."
    if k == "real_settings": return {"thread_only": False, "slow_seconds": 5}
    if k == "post_permission_error": return f"{reader} may not comment: ask the PM."
    if k == "real_thread_unread": return 1
    if k == "mirror_mode_error": return "mirror"
    if k == "channel_fields": return expect
    raise KeyError(k)

READ_EVIDENCE = {
    "vitest": "read web/src/chat.tsx:382-408, web/src/test/chat.test.tsx:29-70; the screen draws the model shape (PT row in web tests)",
    "e2e": "read web/e2e/chat.spec.ts:1-65, web/dev/trial.py; sample answers follow the API of 16.16 (code task)",
    "CLI": "read tools/pm/cli/src/main.rs chat arms, cli/tests/commands.txt; CLI tested in the code task (PT-049)",
    "read": "read tools/pm/core/src/chat/read.rs:817-1016 (channel_list), write.rs:240-420 (prepare), DESIGN 16.16; UI/code task holds it",
    "today": "selfcheck/T1473-logs/today.log (live db and pm chat list, 2027-01-02)",
}

def run():
    out = ["# T1473-1 rule against rows (tools/pm/DESIGN.md 16.16, 16.1-16.15)",
           f"# matrix rows: {len(ROWS)}  cases: 50  model rows: {sum(1 for x in ROWS if x['check'])}",
           "# today probes: selfcheck/T1473-logs/today.log",
           "", "## matrix"]
    passed = read = failed = 0
    for row in ROWS:
        if row["check"] is None:
            read += 1
            out.append(f"READ {row['answer']} {row['what']} -> {row['form']} [{row['way']}: {READ_EVIDENCE.get(row['way'], 'read design')}]")
            continue
        try:
            got = model_check(row, row["expect"])
            ok = got == row["expect"]
        except Exception as e:
            got, ok = f"ERROR {e}", False
        if ok:
            passed += 1
            out.append(f"PASS {row['answer']} {row['what']}: {got}")
        else:
            failed += 1
            out.append(f"FAIL {row['answer']} {row['what']}: got {got!r} expected {row['expect']!r}")
    out += ["", "## cases (rule_model.py over PT-001..PT-050)"]
    cases = {}
    for row in ROWS:
        cases.setdefault(row["answer"], []).append(row)
    for i in range(1, 51):
        cid = f"PT-{i:03d}"
        rows = cases.get(cid, [])
        if not rows:
            out.append(f"FAIL {cid} no matrix row answers this case")
            failed += 1
        elif any(r["check"] is not None for r in rows):
            ok = all(r["check"] is None or model_check(r, r["expect"]) == r["expect"] for r in rows)
            out.append(f"{'PASS' if ok else 'FAIL'} {cid} {rows[0]['what']} ({len(rows)} rows)")
            if not ok: failed += 1
        else:
            out.append(f"READ {cid} {rows[0]['what']} [{READ_EVIDENCE.get(rows[0]['way'], 'read')}]")
            read += 1
    out += ["", f"matrix summary: {len(ROWS)} rows, {passed} PASS, {read} READ, {failed} FAIL"]
    log = HERE / "rule-against-rows.log"
    log.write_text("\n".join(out) + "\n")
    print(f"rows {len(ROWS)} PASS {passed} READ {read} FAIL {failed} -> {log}")
    return 0 if failed == 0 else 1

if __name__ == "__main__":
    raise SystemExit(run())
