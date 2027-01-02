# Generates selfcheck/T1473-matrix.tsv for T1473-1 (few channels, issue/task threads, @mention).
# Dimensions: kind (channel kind / thread / legacy rows) | form (GET channels / q / all / GET channel / GET messages /
# GET thread / GET threads / POST channel / POST thread / read / settings / move / notice / entry / delivery / inbox /
# migration) | reader (human / pm / member-assigned / member-other / direct-pair / system / conductor / member channels
# list / PM in an issue thread) | state (open / closed / closed task with open issue / muted / thread-muted / mention /
# legacy thread_only+slow+muted / unread / following / no row) | way (model = rule evaluated by rule_model.py / read =
# read from code or DESIGN / today = measured on the live copy or service) | answer (PT id).
from pathlib import Path

ROWS = []


def r(what, kind, form, reader, state, way, answer, check=None, inp=None, expect=None):
    ROWS.append(dict(what=what, kind=kind, form=form, reader=reader, state=state, way=way, answer=answer, check=check, inp=inp or {}, expect=expect))


T = "2027-01-02"
R0 = {"count": 0, "last_at": None, "last_author": None, "unread": 0, "following": False}
SRV = {"kind": "server", "id": "server", "name": "服务", "role": None}

# --- channel list ---------------------------------------------------------------
r("public channel pinned first, computed", "public", "GET channels", "human", "no row", "model", "PT-002", "list_groups",
  {"today": T, "active": None, "channels": [{"id": "public", "kind": "public"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": [], "archive": [], "direct": []})
r("running sprint beside public", "sprint:2027-01-02", "GET channels", "human", "active", "model", "PT-001", "list_groups",
  {"today": T, "active": T, "channels": [{"id": "public", "kind": "public"}, {"id": "sprint:2027-01-02", "kind": "sprint", "day": T, "state": "active"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": [], "archive": [], "direct": []})
r("closed sprint day folded to archive", "sprint:2027-01-01", "GET channels", "human", "closed", "model", "PT-003", "list_groups",
  {"today": T, "active": T, "channels": [{"id": "public", "kind": "public"}, {"id": "sprint:2027-01-02", "kind": "sprint", "day": T, "state": "active"}, {"id": "sprint:2027-01-01", "kind": "sprint", "day": "2027-01-01", "state": "closed"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": [], "archive": ["sprint:2027-01-01"], "direct": []})
r("planned tomorrow sprint folded to archive", "sprint:2027-01-03", "GET channels", "human", "planned", "model", "PT-003", "list_groups",
  {"today": T, "active": None, "channels": [{"id": "public", "kind": "public"}, {"id": "sprint:2027-01-03", "kind": "sprint", "day": "2027-01-03", "state": "planned"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": [], "archive": ["sprint:2027-01-03"], "direct": []})
r("open delivery in delivery group", "delivery:B312", "GET channels", "human", "open", "model", "PT-001", "list_groups",
  {"today": T, "active": None, "channels": [{"id": "public", "kind": "public"}, {"id": "delivery:B312", "kind": "delivery", "state": "open"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": ["delivery:B312"], "archive": [], "direct": []})
r("pushed delivery folded to archive", "delivery:B315", "GET channels", "human", "pushed", "model", "PT-003", "list_groups",
  {"today": T, "active": None, "channels": [{"id": "public", "kind": "public"}, {"id": "delivery:B315", "kind": "delivery", "state": "pushed", "pushed_day": "2027-01-02"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": [], "archive": ["delivery:B315"], "direct": []})
r("given_up delivery folded to archive", "delivery:B311", "GET channels", "human", "given_up", "model", "PT-003", "list_groups",
  {"today": T, "active": None, "channels": [{"id": "public", "kind": "public"}, {"id": "delivery:B311", "kind": "delivery", "state": "given_up", "closed_day": "2027-01-01"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": [], "archive": ["delivery:B311"], "direct": []})
r("issue channel not listed as a channel", "issue:T1473", "GET channels", "human", "doing", "model", "PT-001", "group_of", {"kind": "issue"}, "thread")
r("task channel not listed as a channel", "task:T1473-1", "GET channels", "human", "doing", "model", "PT-001", "group_of", {"kind": "task"}, "thread")
r("direct kept in API direct group", "direct:human:shen-yan", "GET channels", "human", "row", "model", "PT-004", "list_groups",
  {"today": T, "active": None, "channels": [{"id": "public", "kind": "public"}, {"id": "direct:human:shen-yan", "kind": "direct", "a": "human", "b": "shen-yan"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": [], "archive": [], "direct": ["direct:human:shen-yan"]})
r("member channels list: no issue/task, own directs only", "member-list", "GET channels", "member-other", "rows", "model", "PT-061", "member_channel_list",
  {"reader": "m1", "channels": [{"id": "public", "kind": "public"}, {"id": "sprint:2027-01-02", "kind": "sprint"}, {"id": "delivery:B1", "kind": "delivery"}, {"id": "direct:human:m1", "kind": "direct", "a": "human", "b": "m1"}, {"id": "direct:human:m2", "kind": "direct", "a": "human", "b": "m2"}, {"id": "direct:m1:m2", "kind": "direct", "a": "m1", "b": "m2"}, {"id": "issue:T1", "kind": "issue"}, {"id": "task:T1-1", "kind": "task"}]},
  ["public", "sprint:2027-01-02", "delivery:B1", "direct:human:m1", "direct:m1:m2"])
r("q search returns issue threads in threads field", "issue:T1473", "GET channels?q", "human", "q=T1473", "model", "PT-027", "thread_search",
  {"q": "T1473", "all": False, "issues": [{"id": "T1473", "state": "doing", "title": "聊天 thread 模型", "assignees": [{"id": "lin-shu", "name": "林舒", "role_label": "设计师"}]}, {"id": "T1198", "state": "doing", "title": "other", "assignees": []}]},
  ["issue:T1473"])
r("q by assignee role label", "issue:T1473", "GET channels?q", "human", "q=设计师", "model", "PT-027", "thread_search",
  {"q": "设计师", "all": False, "issues": [{"id": "T1473", "state": "doing", "title": "聊天 thread 模型", "assignees": [{"id": "lin-shu", "name": "林舒", "role_label": "设计师"}]}, {"id": "T1198", "state": "doing", "title": "other", "assignees": []}]},
  ["issue:T1473"])
r("all=1 returns open issue threads", "issue:T1198", "GET channels?all=1", "human", "open", "model", "PT-027", "thread_search",
  {"q": "", "all": True, "issues": [{"id": "T1198", "state": "doing", "title": "open", "assignees": []}, {"id": "T1000", "state": "done", "title": "closed", "assignees": []}]},
  ["issue:T1198"])
r("closed issue not in all=1 threads", "issue:T1000", "GET channels?all=1", "human", "done", "model", "PT-027", "thread_search",
  {"q": "", "all": True, "issues": [{"id": "T1000", "state": "done", "title": "closed", "assignees": []}]},
  [])
r("q empty all false threads empty", "issue:T1198", "GET channels", "human", "no q", "model", "PT-027", "thread_search",
  {"q": "", "all": False, "issues": [{"id": "T1198", "state": "doing", "title": "open", "assignees": []}]}, [])
r("delivery order id asc, archive order (day,id) desc", "delivery/archive", "GET channels", "human", "mixed days", "model", "PT-059", "list_groups",
  {"today": T, "active": None, "channels": [{"id": "public", "kind": "public"}, {"id": "delivery:B312", "kind": "delivery", "state": "open"}, {"id": "delivery:B310", "kind": "delivery", "state": "open"}, {"id": "delivery:B315", "kind": "delivery", "state": "pushed", "pushed_day": "2027-01-02"}, {"id": "delivery:B311", "kind": "delivery", "state": "given_up", "closed_day": "2027-01-01"}, {"id": "sprint:2027-01-01", "kind": "sprint", "day": "2027-01-01", "state": "closed"}, {"id": "sprint:2027-01-03", "kind": "sprint", "day": "2027-01-03", "state": "planned"}]},
  {"public": ["public", "sprint:2027-01-02"], "delivery": ["delivery:B310", "delivery:B312"], "archive": ["sprint:2027-01-03", "delivery:B315", "sprint:2027-01-01", "delivery:B311"], "direct": []})

# --- host, root, rehome ----------------------------------------------------------
r("host public when no open delivery", "issue", "GET thread", "human", "no carrier", "model", "PT-008", "host", {"issue": "T1473", "links": [], "items": {}}, "public")
r("host delivery:B315 when carried open", "issue", "GET thread", "human", "carrier B315", "model", "PT-008", "host",
  {"issue": "T1473", "links": [{"from": "B315", "to": "T1473", "kind": "contains", "planned": 0, "until": None}], "items": {"B315": "open"}}, "delivery:B315")
r("host oldest when two open", "issue", "GET thread", "human", "carriers B316,B315", "model", "PT-008", "host",
  {"issue": "T1473", "links": [{"from": "B316", "to": "T1473", "kind": "contains", "planned": 0, "until": None}, {"from": "B315", "to": "T1473", "kind": "contains", "planned": 0, "until": None}], "items": {"B315": "open", "B316": "open"}}, "delivery:B315")
r("host ignores planned=1 link (live B312->T1390)", "issue", "GET thread", "human", "planned=1", "model", "PT-008", "host",
  {"issue": "T1390", "links": [{"from": "B312", "to": "T1390", "kind": "contains", "planned": 1, "until": None}], "items": {"B312": "open"}}, "public")
r("host ignores ended link", "issue", "GET thread", "human", "until set", "model", "PT-008", "host",
  {"issue": "T1473", "links": [{"from": "B315", "to": "T1473", "kind": "contains", "planned": 0, "until": 99}], "items": {"B315": "open"}}, "public")
r("virtual root key iT1473", "issue", "GET thread", "human", "no root row", "model", "PT-006", "root_key", {"issue": "T1473", "materialized": False, "root_num": 9}, "iT1473")
r("materialized root key m9", "issue", "GET thread", "human", "root row", "model", "PT-006", "root_key", {"issue": "T1473", "materialized": True, "root_num": 9}, "m9")
r("virtual root fields incl at, author, source, item", "issue", "GET thread", "human", "no root row", "model", "PT-006", "virtual_root",
  {"issue": "T1473", "title": "聊天 thread 模型", "created_at": 100, "host": "public", "replies": R0},
  {"key": "iT1473", "number": None, "entry": None, "channel": "public", "root": None, "at": 100, "author": SRV, "kind": "notice", "text": "T1473 聊天 thread 模型", "source": "server", "file": None, "to_label": None, "edited": None, "withdrawn": None, "truncated": False, "hidden": 0, "replies": R0, "ask": None, "answers": None, "option": None, "told": False, "version": 1, "item": "T1473"})
r("materialized root view item and replies", "issue", "GET thread", "human", "root row", "model", "PT-007", "materialized_root",
  {"issue": "T1473", "title": "聊天 thread 模型", "number": 9, "host": "public", "at": 500, "replies": R0},
  {"key": "m9", "number": 9, "channel": "public", "at": 500, "author": SRV, "kind": "notice", "source": "server", "text": "T1473 聊天 thread 模型", "item": "T1473", "replies": R0})
r("GET never writes root or chat_issue", "issue", "GET thread", "human", "no rows", "model", "PT-007", "materialize", {"root_exists": False, "trigger": "GET"}, False)
r("first comment materializes root", "issue", "entry comment", "human", "no root", "model", "PT-007", "materialize", {"root_exists": False, "trigger": "before_entry_issue"}, True)
r("settings on issue materializes root", "issue", "settings issue", "human", "no root", "model", "PT-017", "materialize", {"root_exists": False, "trigger": "settings_issue_task"}, True)
r("AddToDelivery rehomes root to delivery", "issue", "AddToDelivery", "pm", "root in public", "model", "PT-009", "rehome",
  {"root_channel": "public", "action": "AddToDelivery", "host_after": "delivery:B315", "has_root": True}, "delivery:B315")
r("TakeOutOfDelivery rehomes root to public", "issue", "TakeOutOfDelivery", "pm", "root in delivery:B315", "model", "PT-009", "rehome",
  {"root_channel": "delivery:B315", "action": "TakeOutOfDelivery", "host_after": "public", "has_root": True}, "public")
r("PushDelivery leaves root in delivery archive", "issue", "PushDelivery", "pm", "root in delivery:B315", "model", "PT-009", "rehome",
  {"root_channel": "delivery:B315", "action": "PushDelivery", "host_after": "public", "has_root": True}, "delivery:B315")
r("AddToDelivery before root: no root created", "issue", "AddToDelivery", "pm", "no root", "model", "PT-030", "rehome",
  {"root_channel": "none", "action": "AddToDelivery", "host_after": "delivery:B315", "has_root": False}, "none")
r("first comment after AddToDelivery materializes in delivery", "issue", "entry comment", "pm", "carried open B315", "model", "PT-030", "host",
  {"issue": "T1473", "links": [{"from": "B315", "to": "T1473", "kind": "contains", "planned": 0, "until": None}], "items": {"B315": "open"}}, "delivery:B315")

# --- thread content, keys, latest -------------------------------------------------
r("entries before chat at same time, item per source", "issue", "GET thread", "human", "same at", "model", "PT-010", "thread_rows",
  {"entries": [{"at": 10, "number": 1, "key": "e1", "item": "T1473-1"}], "chats": [{"at": 10, "number": 2, "key": "m2", "item": "T1473"}]},
  [{"key": "e1", "item": "T1473-1"}, {"key": "m2", "item": "T1473"}])
r("task notice in issue thread carries item T1473-1", "task", "GET thread", "human", "notice", "model", "PT-011", "thread_rows",
  {"chats": [{"at": 20, "number": 3, "key": "m3", "item": "T1473-1"}]}, [{"key": "m3", "item": "T1473-1"}])
r("root replies count and last", "issue", "GET thread", "human", "2e+1m", "model", "PT-013", "replies_summary",
  {"mode": "announcement", "reader": "human", "human": True, "thread": {"last_chat": 0, "last_entry": 0, "following": False, "muted": 0},
   "channels": [{"id": "issue:T1473", "row": True, "first_chat": 0, "first_entry": 0, "read": {}, "entries": [{"at": 10, "number": 1, "kind": "comment", "user": "a", "withdrawn": None}, {"at": 20, "number": 2, "kind": "comment", "user": "b", "withdrawn": None}], "msgs": [{"at": 30, "number": 12, "kind": "message", "user": "a", "withdrawn": None, "in_thread": True}]}]},
  {"count": 3, "last_key": "m12", "unread": 3, "following": False})
r("thread cursor chat max incl root, entry max", "issue", "GET thread", "human", "root m9 e5 m12", "model", "PT-041", "cursor_of", {"chat_numbers": [9, 12], "entry_numbers": [5]}, {"chat": 12, "entry": 5})
W = {"items": {"T1473": "issue", "T1473-1": "task", "B315": "delivery", "G1": "group"}, "tasks": {"T1473-1": "T1473"},
     "messages": {"m9": {"issue": "T1473"}, "m12": {"issue": "T1473", "reply": True}, "m99": None, "m78": {"unplaced": True}, "m7": {}},
     "entries": {"e5": {"item": "T1473-1"}, "e9": {"item": "B315"}, "e1": {"item": "G1"}}}
r("messages/iT1473 resolves virtual thread", "issue", "GET thread i", "human", "no root", "model", "PT-041", "resolve_key", {"key": "iT1473", "world": W}, "iT1473")
r("messages/iT9999 unknown 404", "issue", "GET thread i", "human", "no item", "model", "PT-041", "resolve_key", {"key": "iT9999", "world": W}, "404 not_found: There is no message iT9999.")
r("messages/e5 of task entry returns issue thread", "task", "GET thread e", "human", "entry", "model", "PT-041", "resolve_key", {"key": "e5", "world": W}, "iT1473")
r("group entry keeps not-in-channel refusal", "group", "GET thread e", "human", "group item", "model", "PT-041", "resolve_key", {"key": "e1", "world": W}, "400 bad_request: e1 is not in a channel.")
r("issue root m9 resolves to iT1473", "issue", "GET thread m", "human", "root", "model", "PT-041", "resolve_key", {"key": "m9", "world": W}, "iT1473")
r("reply key m12 resolves to iT1473", "issue", "GET thread reply", "human", "reply", "model", "PT-041", "resolve_key", {"key": "m12", "world": W}, "iT1473")
r("delivery entry e9 keeps entry root", "delivery", "GET thread e", "human", "entry", "model", "PT-021", "resolve_key", {"key": "e9", "world": W}, "e9")
r("missing key m99 404", "issue", "GET thread m", "human", "missing", "model", "PT-021", "resolve_key", {"key": "m99", "world": W}, "404 not_found: There is no message m99.")
r("unplaced message m78 400 with move remedy", "issue", "GET thread m", "pm", "unplaced", "model", "PT-021", "resolve_key", {"key": "m78", "world": W}, "400 bad_request: m78 is not in a channel: pm chat move m78 <channel> first.")
r("issue channel last = newest thread reply", "issue", "GET channel issue", "human", "reply", "model", "PT-060", "latest_of",
  {"chan_kind": "issue", "entries": [{"key": "e5", "at": 10, "number": 5, "answers": None}], "chats": [{"key": "m9", "at": 1, "number": 9, "is_announcement_root": True}, {"key": "m12", "at": 20, "number": 12, "withdrawn": None}]},
  "m12")
r("real channel last stays newest top-level", "public", "GET channel public", "human", "top-level", "model", "PT-040", "latest_of",
  {"chan_kind": "public", "chats": [{"key": "m7", "at": 10, "number": 7, "root": None, "entry": None, "withdrawn": None}], "entries": [{"key": "e9", "at": 20, "number": 9, "answers": None, "withdrawn": None}]},
  "e9")

# --- posting --------------------------------------------------------------------
r("post top-level to open issue accepted", "issue:open", "POST channel issue", "member", "open", "model", "PT-015", "post_outcome", {"channel": "issue:T1473", "thread": False, "issue_state": "doing"}, "ok")
r("post top-level to open task accepted", "task:open", "POST channel task", "member", "open", "model", "PT-015", "post_outcome", {"channel": "task:T1473-1", "thread": False, "issue_state": "doing"}, "ok")
r("post top-level to done issue refused 409", "issue:closed", "POST channel issue", "member", "done", "model", "PT-016", "post_outcome", {"channel": "issue:T1473", "thread": False, "issue_state": "done"}, "409 thread_only: #issue:T1473 takes replies in threads only: give the thread of a message you answer.")
r("post top-level to dropped issue refused 409", "issue:closed", "POST channel issue", "member", "dropped", "model", "PT-016", "post_outcome", {"channel": "issue:T1473", "thread": False, "issue_state": "dropped"}, "409 thread_only: #issue:T1473 takes replies in threads only: give the thread of a message you answer.")
r("post top-level to closed task refused asked id", "task:closed", "POST channel task", "member", "issue done", "model", "PT-016", "post_outcome", {"channel": "task:T1473-1", "thread": False, "issue_state": "done"}, "409 thread_only: #task:T1473-1 takes replies in threads only: give the thread of a message you answer.")
r("post top-level to done task of open issue accepted", "task:open-issue", "POST channel task", "member", "closed task with open issue", "model", "PT-055", "post_outcome", {"channel": "task:T1473-1", "thread": False, "issue_state": "doing"}, "ok")
r("explicit thread_only true on open issue refused", "issue:open", "POST channel issue", "member", "explicit true", "model", "PT-017", "post_outcome", {"channel": "issue:T1473", "thread": False, "issue_state": "doing", "chat_issue_thread_only": True}, "409 thread_only: #issue:T1473 takes replies in threads only: give the thread of a message you answer.")
r("explicit thread_only false on closed issue accepted", "issue:closed", "POST channel issue", "member", "explicit false", "model", "PT-017", "post_outcome", {"channel": "issue:T1473", "thread": False, "issue_state": "done", "chat_issue_thread_only": False}, "ok")
r("legacy chat_channel.thread_only=1 ignored on open issue", "issue:legacy", "POST channel issue", "member", "legacy thread_only+slow", "model", "PT-054", "post_outcome", {"channel": "issue:T1473", "thread": False, "issue_state": "doing", "legacy_thread_only": True}, "ok")
r("reply to closed issue thread accepted", "issue:closed", "POST thread i", "member", "done", "model", "PT-016", "post_outcome", {"channel": "issue:T1473", "thread": True, "issue_state": "done"}, "ok")
r("reply to issue root m<n> accepted", "issue:closed", "POST thread m", "human", "done", "model", "PT-014", "post_outcome", {"channel": "issue:T1473", "thread": True, "issue_state": "doing", "root_key": "m9"}, "ok")
r("reply to task entry accepted", "task:closed", "POST thread e", "member", "done", "model", "PT-014", "post_outcome", {"channel": "task:T1473-1", "thread": True, "issue_state": "done"}, "ok")
r("reply to withdrawn root refused 409", "issue", "POST thread root", "member", "withdrawn", "model", "PT-014", "post_outcome", {"channel": "issue:T1473", "thread": True, "issue_state": "doing", "root_withdrawn": True, "root_key": "m9"}, "409 bad_transition: m9 was withdrawn: start a new message.")
r("reply stored in issue channel for root reply", "issue", "POST thread i", "member", "open", "model", "PT-014", "stored_channel", {"destination": "thread_i", "issue_channel": "issue:T1473"}, "issue:T1473")
r("reply stored in task channel for task entry", "task", "POST thread e", "member", "open", "model", "PT-014", "stored_channel", {"destination": "thread_entry", "entry_channel": "task:T1473-1"}, "task:T1473-1")
r("post response channel host, thread iT1473", "issue", "POST thread i", "member", "open", "model", "PT-042", "post_answer", {"destination_kind": "issue_thread", "host": "public", "root_key": "iT1473"}, {"channel": "public", "thread": "iT1473"})
r("post response real top-level has no thread", "public", "POST channel public", "member", "open", "model", "PT-042", "post_answer", {"destination_kind": "real_top", "host": "public", "root_key": None}, {"channel": "public", "thread": None})
r("CLI prints thread on post answer", "issue", "POST thread i", "member", "open", "model", "PT-042", "post_line", {"key": "m77", "channel": "public", "thread": "iT1473"}, "m77 #public thread iT1473")
r("CLI prints no thread on real-channel post", "public", "POST channel public", "member", "open", "model", "PT-042", "post_line", {"key": "m77", "channel": "public", "thread": None}, "m77 #public")
r("posting rate kind issue 20/min", "issue", "POST channel issue", "member", "21st", "model", "PT-038", "limits", {"kind": "issue"}, {"per_minute": 20, "slow_seconds": 0})
r("public rate 20/min slow 0", "public", "POST channel public", "member", "limits", "model", "PT-038", "limits", {"kind": "public"}, {"per_minute": 20, "slow_seconds": 0})
r("legacy slow_seconds=5 on task ignored (slow 0)", "task:legacy", "POST channel task", "member", "legacy slow", "model", "PT-054", "limits", {"kind": "task"}, {"per_minute": 20, "slow_seconds": 0})

# --- thread-only and settings -----------------------------------------------------
r("closed issue default thread_only true", "issue:closed", "settings effective", "human", "done", "model", "PT-016", "thread_only", {"issue_state": "done", "chat_issue_thread_only": None}, True)
r("open issue default thread_only false", "issue:open", "settings effective", "human", "doing", "model", "PT-016", "thread_only", {"issue_state": "doing", "chat_issue_thread_only": None}, False)
r("explicit thread_only false on closed issue", "issue:closed", "settings effective", "human", "explicit false", "model", "PT-017", "thread_only", {"issue_state": "done", "chat_issue_thread_only": False}, False)
r("explicit thread_only true on open issue", "issue:open", "settings effective", "human", "explicit true", "model", "PT-017", "thread_only", {"issue_state": "doing", "chat_issue_thread_only": True}, True)
r("null thread_only returns to default", "issue:closed", "settings effective", "human", "null", "model", "PT-017", "thread_only", {"issue_state": "done", "chat_issue_thread_only": None}, True)
r("legacy thread_only=1 ignored on open issue", "issue:legacy", "settings effective", "human", "legacy set", "model", "PT-054", "thread_only", {"issue_state": "doing", "chat_issue_thread_only": None, "legacy_thread_only": True}, False)
r("done task of open issue is not thread-only", "task:done-issue-open", "settings effective", "human", "closed task with open issue", "model", "PT-055", "thread_only", {"issue_state": "doing", "chat_issue_thread_only": None}, False)
r("settings on issue with slow_seconds refused", "issue:open", "settings issue", "human", "slow 3", "model", "PT-017", "settings_apply", {"channel": "issue:T1473", "slow_present": True, "asked_to": "absent", "issue_state": "doing"}, "400 bad_request: slow_seconds is of a channel.")
r("settings on issue without slow_seconds works", "issue:open", "settings issue", "human", "thread_only true", "model", "PT-017", "settings_apply", {"channel": "issue:T1473", "slow_present": False, "asked_to": True, "issue_state": "doing", "root_exists": False}, {"channel": "issue:T1473", "thread_only": True, "slow_seconds": 0, "materialize_root": True})
r("settings on task id resolves issue thread", "task:open", "settings task", "human", "thread_only true", "model", "PT-017", "settings_apply", {"channel": "task:T1473-1", "slow_present": False, "asked_to": True, "issue_state": "doing", "root_exists": True}, {"channel": "task:T1473-1", "thread_only": True, "slow_seconds": 0, "materialize_root": False})
r("settings public thread_only true slow 5", "public", "settings public", "human", "stored", "model", "PT-038", "settings_apply", {"channel": "public", "asked_to": True, "slow_present": True, "slow_value": 5}, {"channel": "public", "thread_only": True, "slow_seconds": 5})
r("settings public null returns to defaults false/0", "public", "settings public", "human", "null", "model", "PT-052", "settings_apply", {"channel": "public", "asked_to": "null", "slow_present": True, "asked_slow": "null"}, {"channel": "public", "thread_only": False, "slow_seconds": 0})
r("real channel settings unchanged absent/null/value", "sprint", "settings", "human", "value", "model", "PT-038", "settings_apply", {"channel": "sprint:2027-01-02", "asked_to": True, "slow_present": True, "slow_value": 5}, {"channel": "sprint:2027-01-02", "thread_only": True, "slow_seconds": 5})
r("member cannot set thread settings 403", "issue:open", "settings issue", "member", "admin verb", "model", "PT-039", "permission", {"kind": "member", "verb": "chat_settings"}, "403")

# --- unread / mention / mute ------------------------------------------------------
def ch(id="issue:T1473", entries=None, msgs=None, read=None, first_chat=0, first_entry=0, row=True):
    return {"id": id, "row": row, "first_chat": first_chat, "first_entry": first_entry, "read": read or {}, "entries": entries or [], "msgs": msgs or []}


def e(num, kind="comment", user="a", withdrawn=None):
    return {"number": num, "kind": kind, "user": user, "withdrawn": withdrawn}


def m(num, kind="message", user="a", mentions=None, delivered=True, withdrawn=None):
    return {"number": num, "kind": kind, "user": user, "withdrawn": withdrawn, "delivered": delivered, "mentions": mentions or []}


TH0 = {"last_chat": 0, "last_entry": 0, "following": 0, "muted": 0}
CH18 = [ch(entries=[e(1)], msgs=[m(10, mentions=["m1"])]), ch("task:T1473-1", entries=[e(2, "log", "b")])]
r("issue thread unread sums issue+task rows", "issue", "GET unread", "member-assigned", "2 unread", "model", "PT-018", "unread_thread", {"reader": "m1", "watched": ["issue:T1473", "task:T1473-1"], "thread": TH0, "channels": CH18}, {"unread": 2, "mentions": 1, "muted": False})
r("muted thread unread 0, mentions kept", "issue", "GET unread", "member-assigned", "thread-muted", "model", "PT-018", "unread_thread", {"reader": "m1", "watched": ["issue:T1473", "task:T1473-1"], "thread": {"last_chat": 0, "last_entry": 0, "following": 0, "muted": 1}, "channels": CH18}, {"unread": 0, "mentions": 1, "muted": True})
r("total adds mentions only of muted thread", "issue", "GET unread total", "member-assigned", "muted+mention", "model", "PT-018", "total_unread", {"real": [], "threads": [{"unread": 0, "mentions": 1, "muted": True}]}, {"total": 1, "mentions": 1})
r("human counts unread issue thread", "issue", "GET unread", "human", "1 unread", "model", "PT-018", "unread_thread", {"reader": "human", "human": True, "thread": TH0, "channels": CH18}, {"unread": 2, "mentions": 0, "muted": False})
r("unassigned member counts no issue thread", "issue", "GET unread", "member-other", "1 unread", "model", "PT-024", "unread_thread", {"reader": "m2", "watched": [], "thread": TH0, "channels": CH18}, {"unread": 0, "mentions": 0, "muted": False})
r("assigned member watches task and issue thread", "task", "GET unread", "member-assigned", "open assignment", "model", "PT-024", "watched_ids", {"assignments": [{"task": "T1473-1", "issue": "T1473"}]}, ["issue:T1473", "task:T1473-1"])
r("member watched set with followed iT1460 and mention and direct", "issue", "GET unread", "member-other", "watched", "model", "PT-024", "watched_ids",
  {"assignments": [{"task": "T1473-1", "issue": "T1473"}], "directs": ["direct:human:m1"], "mention_channels": ["public"], "followed_roots": ["iT1460", "m9"], "tasks": {"T1460-1": "T1460"}, "channel_rows": ["issue:T1460", "task:T1460-1"], "root_channels": {"m9": "public"}},
  ["direct:human:m1", "issue:T1460", "issue:T1473", "public", "task:T1460-1", "task:T1473-1"])
r("log not unread, report counted, withdrawn ignored", "issue", "GET unread", "member-assigned", "entries", "model", "PT-034", "entry_count",
  {"entries": [{"label": "comment", "kind": "comment"}, {"label": "log", "kind": "log"}, {"label": "report", "kind": "report"}, {"label": "withdrawn", "kind": "comment", "withdrawn": 5}, {"label": "own", "kind": "comment", "own": True}]},
  {"comment": 1, "report": 1, "log": 0, "withdrawn": 0, "own": 0})
r("own entry not unread", "issue", "GET unread", "member-assigned", "own entry", "model", "PT-018", "unread_thread",
  {"reader": "m1", "watched": ["issue:T1473"], "thread": TH0, "channels": [ch(entries=[e(1, user="m1")])]}, {"unread": 0, "mentions": 0, "muted": False})
r("mention in thread reply creates delivery", "issue", "POST thread i", "member", "@other", "model", "PT-005", "delivery_reason", {"author": "member", "mentions": ["other"], "reply_to": None}, "mention")
r("unread_answer lists real channels and threads", "issue", "GET unread", "human", "thread unread", "model", "PT-023", "unread_answer",
  {"real_channels": [{"id": "public", "kind": "public", "unread": 1, "mentions": 0}, {"id": "issue:T1473", "kind": "issue", "unread": 2, "mentions": 1}], "threads": [{"root": "iT1473", "unread": 2, "mentions": 1, "muted": False}, {"root": "iT1474", "unread": 0, "mentions": 0, "muted": False}]},
  {"channels": ["public"], "threads": ["iT1473"]})
r("inbox includes watched thread entries", "issue", "GET inbox", "member-assigned", "1 comment", "model", "PT-024", "entry_in_watched", {"watched": ["issue:T1473", "task:T1473-1"], "tasks": {"T1473-1": "T1473"}, "item": "T1473-1"}, True)
r("PM in issue thread counts delivered chat rows only", "issue", "GET unread", "PM in issue thread", "PM", "model", "PT-061", "unread_thread",
  {"reader": "shen-yan", "pm": True, "watched": ["issue:T1473"], "thread": TH0, "channels": [ch(entries=[e(5)], msgs=[m(11, delivered=False), m(12, delivered=True)])]},
  {"unread": 1, "mentions": 0, "muted": False})
r("legacy chat_read.muted=1 on task ignored for thread unread", "task:legacy", "GET unread", "member-assigned", "legacy muted", "model", "PT-054", "unread_thread",
  {"reader": "m1", "watched": ["task:T1473-1"], "thread": TH0, "channels": [ch("task:T1473-1", entries=[e(1)], read={"last_chat": 0, "last_entry": 0, "muted": 1})]},
  {"unread": 1, "mentions": 0, "muted": False})
r("old cursors drive thread unread before read", "issue", "GET unread", "member-assigned", "legacy cursors", "model", "PT-033", "unread_thread",
  {"reader": "m1", "watched": ["issue:T1473", "task:T1473-1"], "thread": TH0, "channels": [ch(entries=[e(1), e(2)], read={"last_chat": 0, "last_entry": 0}), ch("task:T1473-1", entries=[e(3), e(4)], read={"last_chat": 0, "last_entry": 0})]},
  {"unread": 4, "mentions": 0, "muted": False})
r("after thread read unread is 0 with old cursors untouched", "issue", "GET unread", "member-assigned", "after read", "model", "PT-033", "unread_thread",
  {"reader": "m1", "watched": ["issue:T1473", "task:T1473-1"], "thread": {"last_chat": 12, "last_entry": 4, "following": 0, "muted": 0}, "channels": [ch(entries=[e(1), e(2)], read={"last_chat": 0, "last_entry": 0}), ch("task:T1473-1", entries=[e(3), e(4)], read={"last_chat": 0, "last_entry": 0})]},
  {"unread": 0, "mentions": 0, "muted": False})
r("old issue/task rows in virtual thread", "issue", "GET thread", "human", "legacy rows", "model", "PT-032", "thread_rows",
  {"entries": [{"at": 10, "number": 1, "key": "e1", "item": "T1473"}], "chats": [{"at": 20, "number": 10, "key": "m10", "item": "T1473-1"}]},
  [{"key": "e1", "item": "T1473"}, {"key": "m10", "item": "T1473-1"}])

# --- read -------------------------------------------------------------------------
r("read thread iT1473 clears existing issue+task channels", "issue", "read thread", "member-assigned", "2 unread", "model", "PT-019", "read_thread_apply",
  {"existing_channels": ["issue:T1473", "task:T1473-1"], "latest_by_channel": {"issue:T1473": [12, 5], "task:T1473-1": [0, 5]}, "thread_latest": [12, 5], "following": None, "muted": None},
  {"channels_marked": ["issue:T1473", "task:T1473-1"], "channel_rows_created": 0, "root_created": False, "channels": {"issue:T1473": [12, 5], "task:T1473-1": [0, 5]}, "thread": {"last_chat": 12, "last_entry": 5, "following": False, "muted": False}})
r("read untouched thread writes only chat_thread_read", "issue", "read thread", "member-other", "followed no rows", "model", "PT-020", "read_thread_apply",
  {"existing_channels": [], "latest_by_channel": {}, "thread_latest": [0, 0], "following": True, "muted": None},
  {"channels_marked": [], "channel_rows_created": 0, "root_created": False, "channels": {}, "thread": {"last_chat": 0, "last_entry": 0, "following": True, "muted": False}})
r("read thread muted sets muted on iT1473", "issue", "read thread muted", "member-assigned", "muted true", "model", "PT-020", "read_thread_apply",
  {"existing_channels": ["issue:T1473"], "latest_by_channel": {"issue:T1473": [12, 5]}, "thread_latest": [12, 5], "following": None, "muted": True},
  {"channels_marked": ["issue:T1473"], "channel_rows_created": 0, "root_created": False, "channels": {"issue:T1473": [12, 5]}, "thread": {"last_chat": 12, "last_entry": 5, "following": False, "muted": True}})
r("read thread following toggles", "issue", "read thread following", "member-assigned", "following true", "model", "PT-020", "read_thread_apply",
  {"existing_channels": ["issue:T1473"], "latest_by_channel": {"issue:T1473": [12, 5]}, "thread_latest": [12, 5], "following": True, "muted": None},
  {"channels_marked": ["issue:T1473"], "channel_rows_created": 0, "root_created": False, "channels": {"issue:T1473": [12, 5]}, "thread": {"last_chat": 12, "last_entry": 5, "following": True, "muted": False}})
r("read thread with up_to_chat refused", "issue", "read thread", "human", "up_to_chat 3", "model", "PT-020", "read_prepare", {"thread": "iT1473", "up_to_chat": 3, "world": W}, "400 bad_request: A thread read knows only following and muted.")
r("read thread with up_to_entry refused", "issue", "read thread", "human", "up_to_entry 3", "model", "PT-020", "read_prepare", {"thread": "iT1473", "up_to_entry": 3, "world": W}, "400 bad_request: A thread read knows only following and muted.")
r("read {} with muted alone refused", "any", "read all", "human", "muted true", "model", "PT-020", "read_prepare", {"muted": True}, "400 bad_request: Muting needs a channel or a thread.")
r("read {} with following alone refused", "any", "read all", "human", "following true", "model", "PT-020", "read_prepare", {"following": True}, "400 bad_request: Following is of a thread.")
r("read channel issue:T1473 behaves as thread read", "issue", "read channel", "member-assigned", "unread 2", "model", "PT-022", "read_thread_apply",
  {"existing_channels": ["issue:T1473", "task:T1473-1"], "latest_by_channel": {"issue:T1473": [12, 5], "task:T1473-1": [0, 5]}, "thread_latest": [12, 5], "following": None, "muted": None},
  {"channels_marked": ["issue:T1473", "task:T1473-1"], "channel_rows_created": 0, "root_created": False, "channels": {"issue:T1473": [12, 5], "task:T1473-1": [0, 5]}, "thread": {"last_chat": 12, "last_entry": 5, "following": False, "muted": False}})
r("read channel issue with up_to_chat caps channel and thread cursors", "issue", "read channel", "member-assigned", "up_to_chat 3", "model", "PT-022", "read_thread_apply",
  {"existing_channels": ["issue:T1473", "task:T1473-1"], "latest_by_channel": {"issue:T1473": [12, 5], "task:T1473-1": [0, 5]}, "thread_latest": [12, 5], "up_to_chat": 3, "following": None, "muted": None},
  {"channels_marked": ["issue:T1473", "task:T1473-1"], "channel_rows_created": 0, "root_created": False, "channels": {"issue:T1473": [3, 5], "task:T1473-1": [0, 5]}, "thread": {"last_chat": 3, "last_entry": 5, "following": False, "muted": False}})
r("read channel issue with following refused", "issue", "read channel", "member-assigned", "following true", "model", "PT-022", "read_prepare", {"channel": "issue:T1473", "following": True}, "400 bad_request: Following is of a thread.")
r("read channel issue with muted sets thread mute", "issue", "read channel", "member-assigned", "muted true", "model", "PT-022", "read_thread_apply",
  {"existing_channels": ["issue:T1473"], "latest_by_channel": {"issue:T1473": [12, 5]}, "thread_latest": [12, 5], "following": None, "muted": True},
  {"channels_marked": ["issue:T1473"], "channel_rows_created": 0, "root_created": False, "channels": {"issue:T1473": [12, 5]}, "thread": {"last_chat": 12, "last_entry": 5, "following": False, "muted": True}})
r("read keys: reply m11 of issue thread", "issue", "read keys", "member-assigned", "m11", "model", "PT-021", "read_keys_apply",
  {"key": "m11", "n": 11, "thread_current": [0, 0], "channels": {"issue:T1473": {"current": [5, 0], "latest_chat": 12, "latest_entry_of_item": 5}, "task:T1473-1": {"current": [0, 0], "latest_chat": 0, "latest_entry_of_item": 5}}},
  {"thread": [11, 0], "channels": {"issue:T1473": [11, 0], "task:T1473-1": [0, 0]}})
r("read keys: entry e5 of task sets last_entry", "issue", "read keys", "member-assigned", "e5", "model", "PT-021", "read_keys_apply",
  {"key": "e5", "n": 5, "thread_current": [0, 0], "channels": {"issue:T1473": {"current": [5, 0], "latest_chat": 12, "latest_entry_of_item": 5}, "task:T1473-1": {"current": [0, 0], "latest_chat": 0, "latest_entry_of_item": 5}}},
  {"thread": [0, 5], "channels": {"issue:T1473": [5, 5], "task:T1473-1": [0, 5]}})
r("read keys: iT1473 whole thread read", "issue", "read keys", "member-assigned", "iT1473", "model", "PT-021", "read_keys_apply",
  {"key": "iT1473", "n": 0, "thread_current": [0, 0], "thread_latest": [12, 5], "channels": {"issue:T1473": {"current": [5, 0], "latest_chat": 12, "latest_entry_of_item": 5}, "task:T1473-1": {"current": [0, 0], "latest_chat": 0, "latest_entry_of_item": 5}}},
  {"thread": [12, 5], "channels": {"issue:T1473": [12, 5], "task:T1473-1": [0, 5]}})
r("read keys: top-level m7 of public sets channel cursor", "public", "read keys", "human", "m7", "model", "PT-021", "key_real", {"kind": "top", "n": 7, "current": [2, 0]}, {"last_chat": 7, "last_entry": 0})
r("read keys: e9 of delivery keeps old entry rule", "delivery", "read keys", "human", "e9", "model", "PT-021", "key_real", {"kind": "entry", "n": 9, "current": [0, 3]}, {"last_chat": 0, "last_entry": 9})
r("read keys: unplaced message 400 with move remedy", "issue", "read keys", "pm", "unplaced m78", "model", "PT-021", "read_prepare", {"keys": ["m78"], "world": W}, "400 bad_request: m78 is not in a channel: pm chat move m78 <channel> first.")
r("read keys: missing key 404", "issue", "read keys", "human", "m99", "model", "PT-021", "read_prepare", {"keys": ["m99"], "world": W}, "404 not_found: There is no message m99.")
r("read keys with another field 400", "issue", "read keys", "human", "keys+channel", "model", "PT-021", "read_prepare", {"keys": ["iT1473"], "channel": "public", "world": W}, "400 bad_request: Give keys, or a channel or a thread, not both.")
r("read keys empty 400", "issue", "read keys", "human", "keys empty", "model", "PT-020", "read_prepare", {"keys": []}, "400 bad_request: No key is named.")
r("read channel public accepted (channel read)", "public", "read channel", "human", "public", "model", "PT-052", "read_prepare", {"channel": "public"}, "ok")
r("read {} clears followed issue thread, watched real and existing thread channels", "issue", "read all", "member-assigned", "all form", "model", "PT-051", "read_all",
  {"before": 3, "watched_real": ["public"], "watched_issue_channels": ["issue:T1473", "task:T1473-1"], "followed": ["iT1460", "m9"], "channel_rows": {"public": False, "issue:T1473": True, "task:T1473-1": True, "iT1460": False}},
  {"marked": 3, "unread": 0, "followed_cleared": ["iT1460", "m9"], "rows_created": ["public"], "thread_channel_rows_created": 0})

# --- threads of mine ----------------------------------------------------------------
def issue(id, **kw):
    d = {"id": id, "state": "doing"}
    d.update(kw)
    return d


r("threads of mine: follows untouched iT1460 (only chat_thread_read)", "issue", "GET threads", "member-other", "following", "model", "PT-057", "threads_mine",
  {"reader": "m1", "issues": [issue("T1460", state="done", thread_reads=[{"user": "m1", "following": True}])]}, {"keys": ["iT1460"], "more": False})
r("threads of mine: follows iT1473", "issue", "GET threads", "member-other", "following", "model", "PT-025", "threads_mine",
  {"reader": "m1", "issues": [issue("T1473", thread_reads=[{"user": "m1", "following": True}])]}, {"keys": ["iT1473"], "more": False})
r("threads of mine: named in reply", "issue", "GET threads", "member-other", "mention", "model", "PT-025", "threads_mine",
  {"reader": "m1", "issues": [issue("T1473", has_chat_issue=True, named=["m1"], mentions=1)]}, {"keys": ["iT1473"], "more": False})
r("threads of mine: wrote entry or chat", "issue", "GET threads", "member-other", "wrote", "model", "PT-025", "threads_mine",
  {"reader": "m1", "issues": [issue("T1473", has_chat_issue=True, wrote=["m1"])]}, {"keys": ["iT1473"], "more": False})
r("threads of mine: open assignment with no channel rows", "issue", "GET threads", "member-other", "assignment", "model", "PT-057", "threads_mine",
  {"reader": "m1", "issues": [issue("T1480", assignments=[{"user": "m1", "issue": "T1480", "until": None}])]}, {"keys": ["iT1480"], "more": False})
r("threads of mine: followed message-root thread with no reply", "public", "GET threads", "member-other", "follows m9", "model", "PT-057", "threads_mine",
  {"reader": "m1", "message_threads": [{"key": "m9", "channel_kind": "public", "replies": 0, "follows": ["m1"]}]}, {"keys": ["m9"], "more": False})
r("threads of mine includes message-root thread in real channel", "public", "GET threads", "member-other", "replies", "model", "PT-025", "threads_mine",
  {"reader": "m1", "message_threads": [{"key": "m9", "channel_kind": "public", "replies": 1, "follows": ["m1"]}]}, {"keys": ["m9"], "more": False})
r("threads of mine excludes direct message threads", "direct", "GET threads", "human", "direct reply", "model", "PT-025", "threads_mine",
  {"reader": "human", "message_threads": [{"key": "m9", "channel_kind": "direct:human:m1", "replies": 1, "follows": ["human"]}]}, {"keys": [], "more": False})
r("threads of mine excludes entry-root e<n> threads", "delivery", "GET threads", "human", "entry root", "model", "PT-057", "threads_mine",
  {"reader": "human", "entry_threads": [{"key": "e7", "channel_kind": "delivery:B315", "replies": 2, "wrote": ["human"]}]}, {"keys": [], "more": False})
r("threads of mine order mentions then unread then last_at desc", "issue", "GET threads", "human", "3 threads", "model", "PT-025", "threads_mine",
  {"reader": "m1", "issues": [issue("T1474", has_chat_issue=True, wrote=["m1"], unread=3, last_at=300), issue("T1475", has_chat_issue=True, wrote=["m1"], last_at=400), issue("T1473", has_chat_issue=True, wrote=["m1"], unread=2, mentions=1, last_at=100)]},
  {"keys": ["iT1473", "iT1474", "iT1475"], "more": False})
CAP55 = [issue(f"T{i:04d}", assignments=[{"user": "m1", "issue": f"T{i:04d}", "until": None}]) for i in range(1, 56)]
r("threads of mine cap 50 more", "issue", "GET threads", "member-other", "55 candidates", "model", "PT-025", "threads_len",
  {"reader": "m1", "issues": CAP55}, {"len": 50, "more": True})
r("threads all=1 lists all candidates cap 50", "issue", "GET threads", "member-other", "all=1 55", "model", "PT-026", "threads_len",
  {"reader": "m1", "all": True, "issues": CAP55}, {"len": 50, "more": True})

# --- move ---------------------------------------------------------------------------
r("move mirror to issue thread refused", "issue", "move", "pm", "target issue:T1473", "model", "PT-028", "move_error", {"target": "issue:T1473", "actor_role": "pm"}, "400 bad_request: #issue:T1473 is a thread: move a mirror to a channel.")
r("move mirror to task thread refused", "task", "move", "pm", "target task:T1473-1", "model", "PT-028", "move_error", {"target": "task:T1473-1", "actor_role": "pm"}, "400 bad_request: #task:T1473-1 is a thread: move a mirror to a channel.")
r("move by member to thread refused in prepare before permission", "issue", "move", "member", "target issue:T1473", "model", "PT-028", "move_error", {"target": "issue:T1473", "actor_role": "member"}, "400 bad_request: #issue:T1473 is a thread: move a mirror to a channel.")
r("move mirror to public succeeds", "public", "move", "pm", "target public", "model", "PT-028", "move_error", {"target": "public", "actor_role": "pm"}, "ok")
r("move mirror to delivery succeeds", "delivery", "move", "pm", "target delivery:B315", "model", "PT-028", "move_error", {"target": "delivery:B315", "actor_role": "pm"}, "ok")

# --- notices ------------------------------------------------------------------------
r("notice on task materializes root first", "task", "notice", "server", "Dispatch", "model", "PT-029", "materialize", {"root_exists": False, "trigger": "write_notice_task"}, True)
r("notice row stays in task channel and shows in thread", "task", "notice", "server", "Move", "model", "PT-029", "notice_channel", {"kind": "task", "item": "T1473-1"}, "task:T1473-1")
r("notice is not unread", "issue", "notice", "member-assigned", "SetState", "model", "PT-029", "unread_thread",
  {"reader": "m1", "watched": ["issue:T1473"], "thread": TH0, "channels": [ch(msgs=[m(20, kind="notice")])]}, {"unread": 0, "mentions": 0, "muted": False})
r("AddToDelivery two notices + rehome", "issue", "AddToDelivery", "pm", "root exists", "model", "PT-029", "add_notices", {"delivery": "B315", "issue": "T1473"}, {"notices": ["delivery:B315", "issue:T1473"], "root_channel": "delivery:B315"})
r("notice of issue does not create reply delivery", "issue", "notice", "member-assigned", "SetState", "model", "PT-029", "delivery_reason", {"author": "server", "mentions": []}, "none")

# --- deliveries from a thread -------------------------------------------------------
r("human message in thread no mention delivers PM user", "issue", "deliveries", "human-to-pm", "no mention", "model", "PT-044", "delivery_reason", {"author": "human", "mentions": [], "reply_to": None}, "user")
r("member plain reply in thread delivers none", "issue", "deliveries", "member", "plain", "model", "PT-044", "delivery_reason", {"author": "member", "mentions": [], "reply_to": None}, "none")
r("mention in thread delivers mention", "issue", "deliveries", "member", "@other", "model", "PT-044", "delivery_reason", {"author": "member", "mentions": ["other"], "reply_to": None}, "mention")
r("reply to server root makes no reply row", "issue", "deliveries", "human", "reply root server", "model", "PT-044", "delivery_reason", {"author": "human", "mentions": [], "reply_to": "server"}, "none-reply")
r("human reply to member reply delivers member reply", "issue", "deliveries", "human", "reply to member", "model", "PT-044", "delivery_reason", {"author": "human", "mentions": [], "reply_to": "member"}, "reply")

# --- migration 0010 in memory (the SQL is read from DESIGN 16.16.3) ------------------
MIG_ROWS = [
    {"id": "delivery:B1", "kind": "delivery", "created": 1},
    {"id": "direct:a:b", "kind": "direct", "a": "a", "b": "b", "created": 2},
    {"id": "issue:T1", "kind": "issue", "created": 3},
    {"id": "issue:T2", "kind": "issue", "created": 4, "thread_only": 1, "slow_seconds": 5},
    {"id": "sprint:2027-01-02", "kind": "sprint", "created": 5},
    {"id": "task:T1-1", "kind": "task", "created": 6, "slow_seconds": 7},
]
MIG = {"rows": MIG_ROWS, "reads": [{"channel": "task:T1-1", "user": "m1", "muted": 1}, {"channel": "issue:T1", "user": "m1"}], "threads": [{"root": "m9", "user": "m1"}], "messages": [{"number": 1, "channel": "delivery:B1"}, {"number": 2, "channel": "task:T1-1"}], "users": ["m1"]}
r("migration keeps every chat_channel row and column", "chat_channel", "migration", "system", "form 9 rows", "model", "PT-031", "migration_eval", dict(MIG, sel="channels_kept"),
  [["delivery:B1", "delivery", "", "", 1, 0, 0, None, None], ["direct:a:b", "direct", "a", "b", 2, 0, 0, None, None], ["issue:T1", "issue", "", "", 3, 0, 0, None, None], ["issue:T2", "issue", "", "", 4, 0, 0, 1, 5], ["sprint:2027-01-02", "sprint", "", "", 5, 0, 0, None, None], ["task:T1-1", "task", "", "", 6, 0, 0, None, 7]])
r("migration foreign_key_check 0 with references to chat_channel", "chat_channel", "migration", "system", "refs", "model", "PT-031", "migration_eval", dict(MIG, sel="fk_rows"), 0)
r("migration accepts kind public", "chat_channel", "migration", "system", "insert public", "model", "PT-031", "migration_eval", dict(MIG, sel="public_accepts"), True)
r("migration rejects kind outside the six", "chat_channel", "migration", "system", "insert bogus", "model", "PT-031", "migration_eval", dict(MIG, sel="bad_kind_rejected"), True)
r("migration creates chat_issue empty", "chat_issue", "migration", "system", "form 9", "model", "PT-031", "migration_eval", dict(MIG, sel="chat_issue"), {"cols": ["issue", "root", "thread_only", "created"], "rows": 0})
r("migration adds chat_thread_read.muted default 0", "chat_thread_read", "migration", "system", "column", "model", "PT-031", "migration_eval", dict(MIG, sel="muted_values"), [0])
r("migration keeps chat_read and chat_message rows", "chat_read", "migration", "system", "rows kept", "model", "PT-031", "migration_eval", dict(MIG, sel="read_rows_kept"), 2)
r("migration keeps legacy thread_only and slow_seconds values", "chat_channel", "migration", "system", "legacy set", "model", "PT-054", "migration_eval", dict(MIG, sel="legacy"), [["issue:T2", 1, 5], ["task:T1-1", None, 7]])
r("migration keeps legacy chat_read.muted values", "chat_read", "migration", "system", "legacy muted", "model", "PT-054", "migration_eval", dict(MIG, sel="legacy_read_muted"), [["issue:T1", "m1", 0], ["task:T1-1", "m1", 1]])

# --- permissions, mentions, directs -------------------------------------------------
r("member cannot move a mirror 403", "issue", "move", "member", "admin verb", "model", "PT-039", "permission", {"kind": "member", "verb": "chat_move"}, "403")
r("member cannot give a mention 403", "issue", "give", "member", "admin verb", "model", "PT-039", "permission", {"kind": "member", "verb": "chat_give"}, "403")
r("permission system cannot post comment", "public", "POST channel", "system", "no Comment", "model", "PT-039", "permission", {"kind": "system", "verb": "comment"}, "403 not_allowed: system may not comment: ask the PM.")
r("conductor cannot post", "public", "POST channel", "conductor", "no Comment", "model", "PT-039", "permission", {"kind": "conductor", "verb": "comment"}, "403 not_allowed: conductor may not comment: ask the PM.")
r("member to user direct still refused", "direct", "POST to user", "member", "to user", "model", "PT-036", "direct_user_error", {"actor_role": "member", "target": "user"}, "403 not_allowed: Only the PM writes to the user directly: ask the PM to pass it on.")
r("PM to user direct allowed", "direct", "POST to user", "pm", "to user", "model", "PT-036", "direct_user_error", {"actor_role": "pm", "target": "user"}, "ok")
r("direct pair order computed", "direct", "GET channel", "human", "pair", "model", "PT-036", "direct_of", {"a": "shen-yan", "b": "human"}, "direct:human:shen-yan")
r("SendMessage mirror direct sorted pair", "direct", "hook mirror", "member", "to member", "model", "PT-036", "direct_of", {"a": "ye-qing", "b": "lin-zhou"}, "direct:lin-zhou:ye-qing")
r("mention @item no chat_mention row", "public", "POST channel", "human", "@T1473", "model", "PT-037", "mention_scan", {"word": "T1473", "kind": "issue", "known": True}, 0)
r("mention unknown refused strict", "public", "POST channel", "human", "@nobody", "model", "PT-037", "mention_scan", {"word": "nobody", "kind": "member", "known": False}, "404 not_found: Nobody is called @nobody. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks.")
r("mirror mode chat change 423 unchanged", "public", "POST channel", "human", "mirror mode", "model", "PT-038", "mirror_check", {"mode": "mirror", "is_read": False}, "423 mirror")
r("chat read works in mirror mode", "public", "read", "human", "mirror mode", "model", "PT-038", "mirror_check", {"mode": "mirror", "is_read": True}, "ok")
r("real channel thread reply rule unchanged", "public", "unread", "member-other", "reply followed", "model", "PT-035", "replies_summary",
  {"mode": "message", "root_num": 9, "chan_kind": "public", "reader": "m1", "thread": {"last_chat": 0, "following": True}, "msgs": [{"number": 10, "root": 9, "kind": "message", "user": "a", "withdrawn": None, "mentions": []}]},
  {"count": 1, "last_key": "m10", "unread": 1, "following": True})

# --- channel view, thread summary, inbox, wake line ---------------------------------
CV = {"asked": "issue:T1473", "issue": "T1473", "host": "public", "root_exists": False, "root_num": None, "issue_state": "doing", "chat_issue_thread_only": None, "legacy_thread_only": None, "legacy_muted": True, "unread": 2, "mentions": 1, "thread_muted": False, "last": "m12"}
r("channel_answer issue view fields", "issue", "GET channel issue", "human", "thread", "model", "PT-040", "channel_view", CV,
  {"pinned": False, "root": "iT1473", "host": "public", "thread_item": "T1473", "item": "T1473", "kind": "issue", "thread_only": False, "muted": False, "unread": 2, "mentions_unread": 1, "last": "m12"})
r("channel_answer task resolves issue thread", "task", "GET channel task", "human", "thread", "model", "PT-040", "channel_view", dict(CV, asked="task:T1473-1"),
  {"pinned": False, "root": "iT1473", "host": "public", "thread_item": "T1473", "item": "T1473-1", "kind": "task", "thread_only": False, "muted": False, "unread": 2, "mentions_unread": 1, "last": "m12"})
r("channel_answer public pinned", "public", "GET channel", "human", "channel", "model", "PT-040", "channel_view", {"asked": "public"},
  {"pinned": True, "root": None, "host": None, "thread_item": None, "item": None, "kind": "public", "thread_only": False, "muted": False, "unread": 0, "mentions_unread": 0, "last": None})
r("channel_answer materialized root m9", "issue", "GET channel issue", "human", "root row", "model", "PT-040", "channel_view", dict(CV, root_exists=True, root_num=9),
  {"pinned": False, "root": "m9", "host": "public", "thread_item": "T1473", "item": "T1473", "kind": "issue", "thread_only": False, "muted": False, "unread": 2, "mentions_unread": 1, "last": "m12"})
r("channel_answer closed issue thread_only true, legacy ignored", "issue:closed", "GET channel issue", "human", "done+legacy", "model", "PT-016", "channel_view", dict(CV, issue_state="done", last=None),
  {"pinned": False, "root": "iT1473", "host": "public", "thread_item": "T1473", "item": "T1473", "kind": "issue", "thread_only": True, "muted": False, "unread": 2, "mentions_unread": 1, "last": None})
r("ThreadSummary issue title, item, channel", "issue", "GET threads", "human", "issue thread", "model", "PT-058", "thread_summary",
  {"kind": "issue", "id": "T1473", "title": "聊天 thread 模型", "channel": "public", "channel_title": "全员", "last_at": None, "last_text": None},
  {"title": "T1473 聊天 thread 模型", "item": "T1473", "channel": "public", "channel_title": "全员", "last_at": None, "last_text": None})
r("ThreadSummary message-root title first_120 of root text", "public", "GET threads", "human", "message root", "model", "PT-058", "thread_summary",
  {"kind": "message", "root_text": "x" * 130, "channel": "public", "channel_title": "全员", "last_at": 20, "last_text": "hello"},
  {"title": "x" * 120 + "…", "item": None, "channel": "public", "channel_title": "全员", "last_at": 20, "last_text": "hello"})
r("inbox issue-thread entry carries host channel and item", "issue", "GET inbox", "member-assigned", "entry", "model", "PT-053", "inbox_shape",
  {"channel": "issue:T1473", "item": "T1473", "host": "public"}, {"channel": "public", "item": "T1473"})
r("inbox task entry carries host delivery and item", "task", "GET inbox", "member-assigned", "entry", "model", "PT-053", "inbox_shape",
  {"channel": "task:T1473-1", "item": "T1473-1", "host": "delivery:B315"}, {"channel": "delivery:B315", "item": "T1473-1"})
r("inbox real-channel message keeps channel, no item", "public", "GET inbox", "human", "message", "model", "PT-053", "inbox_shape",
  {"channel": "public", "item": None, "host": "public"}, {"channel": "public", "item": None})
r("wake line: human message in task channel grouped to iT1473", "issue", "wake", "pm", "unhearded", "model", "PT-056", "human_unheard",
  {"messages": [{"number": 1, "user": "human", "kind": "message", "channel": "task:T1473-1", "issue": "T1473", "root": None, "at": 100, "text": "请看一下\n第二行"}]},
  ["CHAT 1 from the user in #T1473: 请看一下; pm chat show iT1473"])
r("wake line: PM reply in issue channel marks heard", "issue", "wake", "pm", "heard", "model", "PT-056", "human_unheard",
  {"messages": [{"number": 1, "user": "human", "kind": "message", "channel": "task:T1473-1", "issue": "T1473", "root": None, "at": 100, "text": "请看一下"}],
   "pm_messages": [{"number": 2, "user": "shen-yan", "channel": "issue:T1473", "issue": "T1473", "root": None, "at": 110}]},
  [])
r("wake line: two channels of the issue count together", "issue", "wake", "pm", "grouped", "model", "PT-056", "human_unheard",
  {"messages": [{"number": 1, "user": "human", "kind": "message", "channel": "issue:T1473", "issue": "T1473", "root": None, "at": 100, "text": "第一条"},
                {"number": 2, "user": "human", "kind": "message", "channel": "task:T1473-1", "issue": "T1473", "root": None, "at": 90, "text": "第二条\nmore"}]},
  ["CHAT 2 from the user in #T1473: 第一条; pm chat show iT1473"])
r("wake line: real channel line kept", "public", "wake", "pm", "real", "model", "PT-056", "human_unheard",
  {"messages": [{"number": 1, "user": "human", "kind": "message", "channel": "public", "display": "public", "at": 50, "text": "hi"}]},
  ["CHAT 1 from the user in #public: hi; pm chat show public"])
r("wake line: PM change at the issue marks heard", "issue", "wake", "pm", "change", "model", "PT-056", "human_unheard",
  {"messages": [{"number": 1, "user": "human", "kind": "message", "channel": "task:T1473-1", "issue": "T1473", "root": None, "at": 100, "text": "x"}],
   "pm_changes": [{"issue": "T1473", "at": 120}]},
  [])

# --- today probes (read from today.log) and read rows -------------------------------
r("live today: 31 delivery rows listed + 8 issue + 30 task", "delivery", "today", "human", "live", "today", "PT-001")
r("live today: 3 direct rows and 3 sprint rows", "direct", "today", "human", "live", "today", "PT-004")
r("live today: 95 chat_read, 0 chat_thread_read, 0 chat_mention", "chat_read", "today", "member", "live", "today", "PT-033")
r("live today: form 9, 233 chat rows by channel kind", "chat_message", "today", "human", "live", "today", "PT-031")
r("live today: migration 0010 on copy keeps 54 channel rows, fk 0, muted present", "chat_channel", "migration", "system", "live copy", "today", "PT-031")
r("live today: B312->T1390 planned=1 not a carrier (host public)", "issue", "today", "human", "live", "today", "PT-008")
r("read one issue thread leaves reply key thread same", "issue", "read thread", "member-assigned", "iT1473", "read", "PT-019")
r("task link opens issue thread", "task", "web route", "human", "c=task:T1473-1", "read", "PT-012")
r("issue link opens issue thread", "issue", "web route", "human", "c=issue:T1473", "read", "PT-012")
r("web issue thread shows task tag and item link", "task", "vitest", "human", "reply", "read", "PT-046")
r("web thread composer posts thread root", "issue", "vitest", "human", "reply", "read", "PT-046")
r("web threads of mine view and search", "issue", "vitest", "human", "view", "read", "PT-047")
r("web public pinned at top", "public", "vitest", "human", "list", "read", "PT-045")
r("web direct group collapsed", "direct", "vitest", "human", "list", "read", "PT-045")
r("web archive folded with count", "delivery", "vitest", "human", "archive", "read", "PT-045")
r("e2e way through chat", "public", "e2e", "human", "trial.py", "read", "PT-048")
r("trial.py serves new shape incl threads, iT0000 and announcement root", "public", "e2e", "human", "sample", "read", "PT-048")
r("CLI list groups public/delivery/archive/direct", "public", "CLI", "human", "list", "read", "PT-049")
r("CLI threads command", "issue", "CLI", "human", "threads", "read", "PT-049")
r("CLI show T1473 thread", "issue", "CLI", "human", "show", "read", "PT-049")
r("CLI send T1473 thread reply", "issue", "CLI", "member", "send", "read", "PT-049")
r("CLI send 全员 -> public", "public", "CLI", "member", "send", "read", "PT-049")
r("CLI settings T1473 --thread-only", "issue", "CLI", "pm", "settings", "read", "PT-049")
r("CLI unread lists channels and threads", "issue", "CLI", "human", "unread", "read", "PT-049")
r("CLI inbox and brief print host channel and item", "issue", "CLI", "member", "inbox", "read", "PT-053")
r("edit reply re-parses mentions and drops removed", "issue", "edit", "member", "mention removed", "read", "PT-043")
r("withdraw reply keeps row struck", "issue", "withdraw", "member", "own reply", "read", "PT-043")
r("message-root thread follow and mute stored under m<n>", "public", "read thread", "member-other", "m9", "read", "PT-035")
r("skill line updated for threads/mentions/directs", "skill", "read", "member", "SKILL.md", "read", "PT-050")
r("design 16.16 cites all PT rows", "design", "read", "reviewer", "DESIGN", "read", "PT-050")

head = ("# dimensions: kind (public / sprint running / sprint other / delivery open / delivery pushed|given_up archive / direct / "
        "issue thread virtual / issue thread materialized / issue thread closed / task entry in issue thread / message thread in real channel / "
        "legacy issue/task rows) | form (GET channels / q / all / GET channel / GET messages / GET thread / GET threads / POST channel / "
        "POST thread / read / settings / move / notice / entry / delivery / inbox / migration) | reader (human / pm / member-assigned / "
        "member-other / direct-pair / system / conductor / member channels list / PM in an issue thread) | state (open / closed / "
        "closed task with open issue / muted / thread-muted / mention / legacy thread_only+slow+muted / unread / following / no row) | "
        "way (model = rule evaluated by rule_model.py / read = read from code or DESIGN / today = measured on the live copy or service) | "
        "answer (PT id; the test that holds the row after chat-3/chat-4 is named in T1473-cases.tsv)")
lines = [head, "what\tkind\tform\treader\tstate\tway\tanswer"]
for row in ROWS:
    lines.append("\t".join([row["what"], row["kind"], row["form"], row["reader"], row["state"], row["way"], row["answer"]]))
Path("/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1473-matrix.tsv").write_text("\n".join(lines) + "\n")
print(len(ROWS), "matrix rows")
