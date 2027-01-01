#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Writes selfcheck/T1444-matrix.tsv: combinations of the chat design (DESIGN 16, cases PC1-PC65).
Every sub-case variable is written into a column; nothing is lost in a loop. Last column: the PC row(s) that answer it."""
OUT = "/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1444-matrix.tsv"
HEAD = ("# dimensions: what | where | way | message state | channel state | actor | mode | time window | outcome | answered by (PC rows)\n"
        "# run / compiled / Java / check / graph: not applicable to tools/pm (Rust + React/TypeScript); the tests are cargo test, vitest, node --test and Playwright (DESIGN 16.13)\n"
        "what\twhere\tway\tmessage state\tchannel state\tactor\tmode\ttime window\toutcome\tanswered by\n")
rows = []
seen = set()

def add(what, where, way, msg, chan, actor, mode, time, outcome, pc):
    row = (what, where, way, msg, chan, actor, mode, time, outcome, pc)
    assert all(c and "\t" not in c for c in row), row
    assert pc and not pc.startswith("none"), row
    key = row[:-1]
    assert key not in seen, ("duplicate", row)
    seen.add(key)
    rows.append(row)

# A. channels, ids, list
for chan, out in [("sprint:running", "ok:200"), ("sprint:planned", "ok:200"), ("sprint:closed", "ok:200"),
                  ("sprint:tomorrow_norow", "ok:200"), ("sprint:old_unknown", "404"), ("issue:open", "ok:200"),
                  ("issue:closed", "ok:200"), ("task:open", "ok:200"), ("delivery:open", "ok:200"),
                  ("direct:human_member_norow", "ok:200"), ("direct:member_member_norow", "ok:200"),
                  ("direct:unsorted", "404"), ("direct:self", "404"), ("direct:unknown_user", "404"),
                  ("foo:malformed", "404"), ("issue:task_id_wrong_kind", "404"), ("delivery:issue_wrong_kind", "404")]:
    add("GET channel", "core+api", "API", "none", chan, "human", "service", "none", out,
        "PC2" if out == "404" or chan.startswith("direct:") or chan.startswith("sprint:tomorrow") else "PC2, PC3")
for actor, out in [("human", "ok:200"), ("pm", "ok:200"), ("member", "ok:200"), ("no_token", "ok:200:human"), ("retired_member", "401")]:
    add("GET channels list", "core+api", "API", "none", "all_visible", actor, "service", "none", out, "PC3, PC13, PC47")
    add("GET channels list", "core+api", "API", "none", "all_visible", actor, "mirror", "none", ("401" if actor == "retired_member" else ("ok:200:human" if actor == "no_token" else "ok:200")), "PC3, PC12, PC13")
for q, out in [("id", "ok:200"), ("title", "ok:200"), ("assignee_member", "ok:200"), ("direct_participant", "ok:200"), ("all=1", "ok:200"), ("q_and_all", "ok:200"), ("none_matched", "ok:200:empty")]:
    add("GET channels q", "core+api", "API", "none", "issue_list:" + q, "human", "service", "none", out, "PC3, PC61")
for actor, out in [("human", "ok:200"), ("member", "ok:200"), ("pm", "ok:200")]:
    add("list grouping order cap", "core+api+web", "API", "none", "issues_1000", actor, "service", "none", out, "PC3, PC50, PC61")
add("GET channel direct other's", "core+api", "API", "none", "direct:member_member", "member_other", "service", "none", "403", "PC6, PC47")
add("GET channel direct other's", "core+api", "API", "none", "direct:agent_agent", "human", "service", "none", "ok:200", "PC3, PC6, PC47")
add("GET channel direct other's", "core+api", "API", "none", "direct:agent_agent", "member_other", "service", "none", "403", "PC6, PC47")
add("GET channels list", "core+api", "API", "none", "direct:agent_agent", "human", "service", "none", "ok:200:unread0", "PC3, PC18, PC33")

# B. post
for way, actor in [("API", "human"), ("API", "pm"), ("API", "member"), ("CLI", "member"), ("CLI", "pm")]:
    add("post top-level", "core+api+cli", way, "message", "issue:open", actor, "service", "rate_under", "ok:201", "PC9, PC45")
for chan, out in [("sprint:closed", "409"), ("issue:closed", "409"), ("task:closed", "409"), ("delivery:closed", "409"),
                  ("sprint:running", "ok:201"), ("issue:open", "ok:201"), ("task:open", "ok:201"), ("delivery:open", "ok:201"),
                  ("direct:human_member", "ok:201"), ("direct:member_member", "ok:201")]:
    add("post top-level thread-only", "core+api", "API", "message", chan, "member", "service", "rate_under", out,
        "PC16" if out == "409" else "PC9")
for actor, out in [("no_token", "401"), ("retired_member", "401"), ("system_set", "403"), ("unlinked_agent", "401")]:
    add("post auth and Comment", "core+api", "API", "message", "issue:open", actor, "service", "none", out, "PC9, PC13, PC47")
for actor, out in [("human", "ok:201"), ("pm", "ok:201"), ("member", "ok:201"), ("member_other", "403")]:
    add("post reply thread", "core+api", "API", "message", "issue:open", actor, "service", "rate_under", out, "PC5, PC9, PC47")
add("post reply to moved root", "core+api", "API", "sendmessage_moved", "issue:open", "member", "service", "rate_under", "ok:201", "PC5")
for sub, out in [("thread_only", "ok:201"), ("thread_same_channel", "ok:201"), ("thread_other_channel", "400"),
                 ("thread_and_to", "400"), ("no_dest", "400"), ("channel_and_to", "400"), ("unplaced_root", "400"),
                 ("withdrawn_root", "409"), ("group_entry_root", "400"), ("to_user_by_member", "403"),
                 ("to_role_many", "400"), ("to_unknown", "404"), ("to_self", "400"), ("to_retired", "409"),
                 ("to_pm_single_role", "ok:201")]:
    add("post destination and root " + sub, "core+api", "API", "message", "issue:open", "member", "service", "rate_under", out, "PC5, PC6, PC9")
for chan, actor, out in [("direct:human_member", "member", "ok:201"), ("direct:human_shenyan", "pm", "ok:201"),
                         ("direct:human_linzhou", "human", "ok:201"), ("direct:retired_other", "human", "409"),
                         ("direct:member_member", "member_not_in", "403")]:
    add("post direct", "core+api", "API", "message", chan, actor, "service", "rate_under", out, "PC6, PC30, PC47")
for text, out in [("empty", "400"), ("spaces", "400"), ("4000", "ok:201"), ("4001", "413"), ("unicode_astral_4000", "ok:201"),
                  ("raw_below_4000_norm_above", "413")]:
    add("post text length", "core+api", "API", "message:" + text, "issue:open", "member", "service", "rate_under", out, "PC10")
add("post raw length before closed", "core+api", "API", "4001 chars", "issue:closed", "member", "service", "rate_under", "413", "PC46")
add("post closed before too fast", "core+api", "API", "message", "issue:closed", "member", "service", "rate_over", "409", "PC46")
add("post too fast before unknown mention", "core+api", "API", "message_unknown_mention", "issue:open", "member", "service", "rate_over", "429", "PC46")
add("post unknown channel before permission", "core+api", "API", "message", "issue:unknown", "member_not_assigned", "service", "none", "404", "PC46")
add("post permission before words", "core+api", "API", "message_private_word", "issue:open", "system_set", "service", "none", "403", "PC46")
add("post words before mirror", "core+api", "API", "message_private_word", "issue:open", "member", "mirror", "none", "422", "PC46")
add("post mirror", "core+api", "API", "message", "issue:open", "member", "mirror", "rate_under", "423", "PC12")
add("post idempotent", "core+api", "API", "message_idempotent", "issue:open", "member", "service", "history_24h", "ok:201:one", "PC9")
add("post private word", "core+api", "API", "message_private_word", "issue:open", "member", "service", "rate_under", "422", "PC11")
for t, out in [("under_12", "ok:201"), ("at_12", "ok:201"), ("13th_sprint", "429"), ("21st_issue", "429"), ("31st_direct", "429"), ("61st_all", "429")]:
    add("post rate per kind and all", "core+api", "API", "message", "sprint:running" if "sprint" in t or "all" in t else ("issue:open" if "issue" in t else "direct:human_member"), "member", "service", t, out, "PC17")
for ch, t, out in [("sprint:running", "slow_under_5s", "429"), ("sprint:running", "slow_at_5s", "ok:201"),
                   ("issue:open", "slow_default_0", "ok:201"), ("issue:open", "slow_override_3_wait", "429"),
                   ("issue:closed", "thread_only_and_slow", "409")]:
    add("post slow seconds", "core+api", "API", "message", ch, "member", "service", t, out, "PC17")
for sub, out in [("human_all_channels", "ok:201"), ("human_slow", "ok:201"), ("decision_not_counted", "ok:201"), ("notice_not_counted", "ok:201")]:
    add("post not throttled", "core+api", "API", sub, "sprint:running", "human", "service", "rate_over", out, "PC17")

# C. edit / withdraw
for what, actor, msg, chan, out in [
    ("edit own", "member", "message", "issue:open", "ok:200"),
    ("edit wrong version", "member", "message", "issue:open", "409"),
    ("edit another", "member_other", "message", "issue:open", "403"),
    ("edit mirror", "member", "sendmessage", "direct:member_member", "400"),
    ("edit decision", "human", "decision", "issue:open", "400"),
    ("edit notice", "human", "notice", "issue:open", "400"),
    ("edit entry key", "member", "comment", "issue:open", "400"),
    ("edit withdrawn", "member", "message_withdrawn", "issue:open", "409"),
    ("edit answered ask", "member", "ask_answered", "issue:open", "409"),
    ("edit private word", "member", "message_private_word", "issue:open", "422"),
    ("edit mirror mode", "member", "message", "issue:open", "423"),
    ("edit empty", "member", "empty", "issue:open", "400"),
    ("withdraw own", "member", "message", "issue:open", "ok:200"),
    ("withdraw twice", "member", "message_withdrawn", "issue:open", "409"),
    ("withdraw another", "member_other", "message", "issue:open", "403"),
    ("withdraw decision", "human", "decision", "issue:open", "400"),
    ("withdraw notice", "human", "notice", "issue:open", "400"),
    ("withdraw mirror", "pm", "sendmessage", "direct:member_member", "400"),
    ("withdraw entry", "member", "comment", "issue:open", "400"),
    ("withdraw answered ask", "member", "ask_answered", "issue:open", "409"),
    ("withdraw mirror mode", "member", "message", "issue:open", "423"),
    ("withdraw mention removed", "member", "message_with_mention", "issue:open", "ok:200:drop"),
]:
    mode = "mirror" if "mirror mode" in what else "service"
    add(what, "core+api", "API", msg, chan, actor, mode, "none", out, "PC14" if what.startswith("edit") else "PC15")
for what, out in [("edit version conflict current", "409"), ("edit mentions added removed", "ok:200"), ("edit kept mention unread", "ok:200")]:
    add(what, "core", "API", "message", "issue:open", "member", "service", "none", out, "PC14, PC20")

# D. asks, decide, give
for sub, actor, msg, out in [
    ("ask 8 options", "member", "none", "ok:201"), ("ask 9 options", "member", "none", "400"),
    ("ask empty option", "member", "none", "400"), ("ask empty recommend", "member", "none", "ok:201"),
    ("ask unknown field", "member", "none", "400"), ("ask by human passed", "human", "none", "ok:201"),
    ("ask by pm passed", "pm", "none", "ok:201"), ("ask by member waits", "member", "none", "ok:201:ask_delivery"),
    ("ask on reply", "member", "none", "ok:201"), ("decide option", "human", "ask_open", "ok:200"),
    ("decide words", "human", "ask_open", "ok:200"), ("decide both", "human", "ask_open", "ok:200"),
    ("decide out of range", "human", "ask_open", "400"), ("decide none", "human", "ask_open", "400"),
    ("decide not ask", "human", "message", "400"), ("decide not passed", "human", "ask_asked", "403"),
    ("decide answered", "human", "ask_answered", "409"), ("decide withdrawn", "human", "ask_withdrawn", "409"),
    ("decide by member", "member", "ask_open", "403"), ("decide by pm", "pm", "ask_open", "403"),
    ("decide asker human no delivery", "human", "ask_open_human_asked", "ok:200"),
    ("decide asker pm delivery", "human", "ask_open_pm_asked", "ok:200:delivery_answer"),
]:
    chan = "issue:open"
    add(sub, "core+api", "API", msg, chan, actor, "service", "none", out,
        "PC35" if sub.startswith("decide") else "PC34")
for sub, actor, out in [("give user on ask waiting", "pm", "ok:200"), ("give user on ask already passed", "pm", "ok:200:unchanged"),
                        ("give user plain no mention", "pm", "400"), ("give user role only", "pm", "400"),
                        ("give member right role", "pm", "ok:200"), ("give member wrong role", "pm", "400"),
                        ("give member no role", "pm", "400"), ("give member retired", "pm", "409"),
                        ("give member twice same", "pm", "ok:200:unchanged"), ("give member after read", "pm", "409"),
                        ("give two role mentions one row", "pm", "ok:200"), ("give by member", "member", "403"),
                        ("give by human", "human", "403"), ("give in mirror mode", "pm", "423")]:
    mode = "mirror" if "mirror mode" in sub else "service"
    add(sub, "core+api", "API", "message_with_mention" if "role" in sub else "ask_asked", "issue:open", actor, mode, "none", out, "PC21, PC22, PC36")
for sub, out in [("wake role line", "ok:line"), ("wake user line", "ok:line"), ("wake ask line", "ok:line"), ("give clears line", "ok:line")]:
    add(sub, "core+wake", "CLI", "message_with_mention", "issue:open", "pm", "service", "none", out, "PC37")
add("ask delivery to PM", "core", "API", "ask_asked", "issue:open", "pm", "service", "none", "ok:delivery_ask", "PC34, PC37")
add("ask delivery seen on give", "core", "API", "ask_asked", "issue:open", "pm", "service", "none", "ok:delivery_seen", "PC36")
add("ask delivery seen on withdraw", "core", "API", "ask_asked", "issue:open", "member", "service", "none", "ok:delivery_seen", "PC15, PC31, PC37")
for sub, actor, msg in [
    ("decide option", "human", "ask_open"), ("decide words", "human", "ask_open"),
    ("decide both", "human", "ask_open"), ("decide out of range", "human", "ask_open"),
    ("decide none", "human", "ask_open"), ("decide not ask", "human", "message"),
    ("decide not passed", "human", "ask_asked"), ("decide answered", "human", "ask_answered"),
    ("decide withdrawn", "human", "ask_withdrawn"), ("decide by member", "member", "ask_open"),
    ("decide by pm", "pm", "ask_open"), ("decide asker human no delivery", "human", "ask_open_human_asked"),
    ("decide asker pm delivery", "human", "ask_open_pm_asked"),
]:
    add(sub + " mirror mode", "core+api", "API", msg, "issue:open", actor, "mirror", "none",
        "423" if actor == "human" else "403", "PC12, PC35" if actor == "human" else "PC12, PC35, PC47")
for sub, actor in [("ask by member waits", "member"), ("ask by human passed", "human")]:
    add(sub + " mirror mode", "core+api", "API", "none", "issue:open", actor, "mirror", "none", "423", "PC12, PC34")

# E. read, unread
for what, chan, actor, msg, out in [
    ("read channel latest", "issue:open", "human", "message", "ok:200"),
    ("read channel up_to", "issue:open", "member", "message", "ok:200"),
    ("read channel clamps", "issue:open", "member", "message", "ok:200:clamped"),
    ("read channel muted", "issue:open", "human", "message", "ok:200:muted"),
    ("read thread follow", "issue:open", "member", "message_reply", "ok:200"),
    ("read thread unfollow", "issue:open", "member", "message_reply", "ok:200"),
    ("read all", "issue:open", "member", "message", "ok:200:all"),
    ("read keys top-level", "issue:open", "member", "message", "ok:200:key"),
    ("read keys reply", "issue:open", "member", "message_reply", "ok:200:key"),
    ("read keys top-level entry", "issue:open", "member", "comment", "ok:200:key"),
    ("read keys top-level message no row", "issue:old_no_row", "member", "message", "ok:200:key_ensure"),
    ("read keys top-level entry old no row", "issue:old_no_row", "member", "comment", "ok:200:key_ensure"),
    ("read keys top-level entry new no row", "issue:new_no_row", "member", "comment", "ok:200:key_ensure"),
    ("read thread moved root", "issue:open", "member", "sendmessage_moved", "ok:200"),
    ("read keys reply entry", "issue:open", "member", "comment_reply", "ok:200:key"),
    ("read keys unplaced", "issue:open", "member", "sendmessage_unplaced", "400"),
    ("read keys group entry", "group:open", "member", "comment", "400"),
    ("read keys with channel", "issue:open", "member", "message", "400"),
    ("read keys empty", "issue:open", "member", "message", "400"),
    ("read keys unknown", "issue:open", "member", "message", "404"),
    ("read keys other's direct", "direct:member_member", "member_other", "message", "403"),
    ("read keys top-level mirror mode", "issue:open", "member", "message", "423"),
    ("read keys reply mirror mode", "issue:open", "member", "message_reply", "423"),
    ("read thread mirror mode", "issue:open", "member", "message_reply", "423"),
    ("read all mirror mode", "issue:open", "member", "message", "423"),
    ("read thread entry root", "issue:open", "member", "comment_reply", "ok:200"),
    ("read channel other's direct", "direct:member_member", "member_other", "message", "403"),
    ("read direct participant", "direct:member_member", "member", "message", "ok:200"),
    ("read thread withdrawn root", "issue:open", "member", "message_withdrawn", "200? no"),
    ("read channel mirror mode", "issue:open", "human", "message", "423"),
    ("read channel and thread", "issue:open", "human", "message", "400"),
    ("read following with channel", "issue:open", "human", "message", "400"),
    ("read up_to with thread", "issue:open", "human", "message", "400"),
    ("read muted with neither", "issue:open", "human", "message", "400"),
    ("read thread unplaced root", "issue:open", "human", "sendmessage_unplaced", "400"),
    ("read thread group entry", "group:open", "human", "comment", "400"),
    ("read following no dest", "issue:open", "human", "message", "400"),
    ("read up_to_chat no dest", "issue:open", "human", "message", "400"),
    ("read up_to_entry no dest", "issue:open", "human", "message", "400"),
    ("read channel masked ack", "issue:open", "pm", "sendmessage_secret", "ok:200:masked_ack"),
    ("read keys masked ack", "issue:open", "pm", "sendmessage_secret", "ok:200:masked_ack"),
]:
    mode = "mirror" if "mirror mode" in what else "service"
    out = "ok:200" if out == "200? no" else out
    pcs = ("PC12" if mode == "mirror" else ("PC11, PC37" if "masked" in what
           else ("PC4, PC18" if "no row" in what else "PC18")))
    add(what, "core+api", "API", msg, chan, actor, mode, "none", out, pcs)
for sub, chan, actor, out in [
    ("unread counted kinds", "issue:open", "human", "ok:200"),
    ("unread thread follower", "issue:open", "member", "ok:200"),
    ("unread thread non-follower", "issue:open", "member_other", "ok:200:0"),
    ("unread reply read in thread leaves channel", "issue:open", "member", "ok:200:0"),
    ("unread muted unread0 mentions kept", "issue:open", "human", "ok:200:muted"),
    ("unread human agent-agent direct wrote there", "direct:agent_agent", "human", "ok:200"),
    ("unread human agent-agent direct only named", "direct:agent_agent", "human", "ok:200:named"),
    ("unread human agent-agent direct ask open", "direct:agent_agent", "human", "ok:200:ask"),
    ("unread member watched set only", "issue:open", "member", "ok:200:watched"),
    ("unread mentions by given_to only", "issue:open", "human", "ok:200:given_to"),
    ("unread fence no row", "issue:old_no_row", "human", "ok:200:0"),
    ("unread own post cursor", "issue:open", "member", "ok:200:own"),
    ("unread entry reply by last_entry", "issue:open", "member", "ok:200"),
]:
    add(sub, "core+api+web", "API", "message", chan, actor, "service", "none", out, "PC4, PC18, PC54")
add("GET unread", "core+api", "API", "message", "all_visible", "member", "mirror", "none", "ok:200:head", "PC12, PC54")
add("GET unread", "core+api", "API", "message", "all_visible", "human", "service", "none", "ok:200:head", "PC18, PC54")
add("GET inbox", "core+api+cli", "API", "message", "watched", "member", "service", "none", "ok:200", "PC44")
add("GET inbox", "core+api+cli", "API", "message", "watched", "no_token", "service", "none", "401", "PC45")
add("GET inbox 9 unread", "core+api+cli", "API", "message", "watched", "member", "service", "none", "ok:200:8+more", "PC44")
add("GET brief chat", "core+api+cli", "API", "message", "watched", "member", "service", "none", "ok:200:section", "PC44")
add("GET channel", "core+api", "API", "none", "issue:open", "human", "mirror", "none", "ok:200", "PC12")
add("GET channel", "core+api", "API", "none", "issue:unknown", "human", "mirror", "none", "404", "PC2, PC12")
add("GET messages", "core+api", "API", "message", "issue:open", "human", "service", "none", "ok:200", "PC46")
add("GET messages", "core+api", "API", "message", "issue:open", "human", "mirror", "none", "ok:200", "PC12")
add("GET messages", "core+api", "API", "message", "issue:unknown", "human", "service", "none", "404", "PC2, PC46")
add("GET messages", "core+api", "API", "message", "direct:member_member", "member_other", "service", "none", "403", "PC6, PC47")
add("GET thread", "core+api", "API", "message_reply", "issue:open", "human", "service", "none", "ok:200", "PC5, PC46")
add("GET thread", "core+api", "API", "sendmessage_moved", "issue:open", "human", "service", "none", "ok:200", "PC5")
add("GET thread", "core+api", "API", "message_reply", "issue:open", "human", "mirror", "none", "ok:200", "PC12")
add("GET thread", "core+api", "API", "message_unknown", "issue:open", "human", "service", "none", "404", "PC5")
add("GET thread", "core+api", "API", "sendmessage_unplaced", "issue:open", "human", "service", "none", "400", "PC5")
add("GET thread", "core+api", "API", "comment_group", "group:open", "human", "service", "none", "400", "PC5")
add("GET thread", "core+api", "API", "message_withdrawn", "issue:open", "human", "service", "none", "ok:200", "PC5")
add("GET unplaced", "core+api", "API", "sendmessage_unplaced", "all", "pm", "service", "none", "ok:200", "PC29, PC46")
add("GET unplaced", "core+api", "API", "sendmessage_unplaced", "all", "pm", "mirror", "none", "ok:200", "PC12")
add("GET unplaced", "core+api", "API", "sendmessage_unplaced", "all", "human", "service", "none", "403", "PC47")
add("GET unplaced", "core+api", "API", "sendmessage_unplaced", "all", "member", "service", "none", "403", "PC47")
add("GET inbox", "core+api+cli", "API", "message", "watched", "member", "mirror", "none", "ok:200", "PC12, PC44")
add("GET unread", "core+api", "API", "message", "all_visible", "human", "mirror", "none", "ok:200:head", "PC12, PC54")

# F. settings and thread-only
for sub, actor, chan, msg, out in [
    ("settings thread_only on", "human", "issue:open", "none", "ok:200"),
    ("settings thread_only off", "pm", "issue:closed", "none", "ok:200"),
    ("settings thread_only null default", "pm", "issue:closed", "none", "ok:200"),
    ("settings thread_only absent", "pm", "issue:open", "none", "ok:200:unchanged"),
    ("settings slow value", "human", "issue:open", "none", "ok:200"),
    ("settings slow null default", "pm", "issue:open", "none", "ok:200"),
    ("settings slow negative", "pm", "issue:open", "none", "400"),
    ("settings member", "member", "issue:open", "none", "403"),
    ("settings mirror mode", "pm", "issue:open", "none", "423"),
    ("settings unknown channel", "pm", "issue:unknown", "none", "404"),
    ("settings no row makes row", "pm", "issue:new_no_row", "none", "ok:200"),
]:
    mode = "mirror" if "mirror mode" in sub else "service"
    add(sub, "core+api+cli", "API", msg, chan, actor, mode, "none", out, "PC16, PC62")
for chan, out in [("sprint:closed", "thread_only"), ("delivery:closed", "thread_only"), ("issue:closed", "thread_only"),
                  ("task:closed", "thread_only"), ("issue:open", "open"), ("direct:human_member", "open"),
                  ("issue:closed_explicit_off", "off"), ("issue:open_explicit_on", "thread_only")]:
    add("thread-only default and explicit", "core+api+web", "API", "message", chan, "member", "service", "none", "409" if out == "thread_only" else "ok:201", "PC16, PC53")

# G. delivery, outbox, claim
for reason, ready in [("direct", "ready"), ("mention", "ready"), ("ask", "ready"), ("answer", "ready"), ("reply", "ready"),
                      ("user_new", "digest"), ("user_answers_pm", "ready")]:
    add("delivery ready " + reason, "core", "API", "message", "issue:open", "human" if reason != "mention" else "member", "service", "digest_wait" if ready == "digest" else "none", "ok:" + ready, "PC31, PC32, PC33, PC41")
for sub, actor, mode, out in [
    ("claim pending 20", "conductor", "service", "ok:200"), ("claim second claimer", "pm", "service", "409"),
    ("claim expired 300s", "pm", "service", "ok:200"), ("claim retired", "pm", "service", "409"),
    ("claim by member", "member", "service", "403"), ("claim by human", "human", "service", "403"),
    ("claim in mirror", "pm", "mirror", "423"), ("claim without token CLI", "no_token", "service", "401"),
    ("sent session wake manual", "pm", "service", "ok:200"), ("sent expired", "pm", "service", "409"),
    ("sent not claimed", "pm", "service", "409"), ("sent bad how", "pm", "service", "400"),
    ("failed with why", "conductor", "service", "ok:200"), ("failed empty why", "pm", "service", "400"),
    ("failed not claimed", "pm", "service", "409"), ("retry failed", "pm", "service", "ok:200"),
    ("retry not failed", "pm", "service", "409"), ("drop pending", "pm", "service", "ok:200"),
    ("drop failed", "pm", "service", "ok:200"), ("drop sent", "pm", "service", "409"),
    ("drop empty why", "pm", "service", "400"), ("claim no user", "pm", "service", "400"),
    ("claim unknown user", "pm", "service", "404"), ("claim no pending", "pm", "service", "409"),
    ("delivery keys empty", "pm", "service", "400"),
]:
    add(sub, "core+api+cli", "API", "delivery_pending", "delivery", actor, mode, "claim_300" if "expired" in sub else "none", out, "PC31, PC42, PC43, PC45")
for sub, actor in [("claim pending 20", "conductor"), ("sent session wake manual", "pm"), ("failed with why", "conductor"),
                   ("retry failed", "pm"), ("drop pending", "pm"), ("sent bad how", "pm")]:
    add(sub + " mirror mode", "core+api+cli", "API", "delivery_pending", "delivery", actor, "mirror", "none", "423", "PC12, PC42, PC45")
add("delivery ready reply_human_member_root", "core", "API", "message_reply", "issue:open", "human", "service", "none", "ok:reply_to_root", "PC31, PC32")
add("delivery ready reply_human_pm_root", "core", "API", "message_reply", "issue:open", "human", "service", "none", "ok:user_at_once", "PC31, PC32")
add("delivery ready reply_in_direct", "core", "API", "message_reply", "direct:human_member", "human", "service", "none", "ok:direct_only", "PC31, PC32")
for sub, out in [("retire marks pending failed", "ok:200:failed"), ("retire marks claimed failed", "ok:200:failed"),
                 ("sent stays after retire", "ok:200:sent"), ("claim retired writes nothing", "409:nothing")]:
    add(sub, "core+api", "API", "delivery_pending", "delivery", "pm", "service", "none", out, "PC64")
add("outbox read", "core+api+cli", "API", "delivery_pending", "delivery", "pm", "service", "none", "ok:200", "PC31, PC43")
add("outbox read", "core+api+cli", "API", "delivery_pending", "delivery", "human", "service", "none", "403", "PC47")
add("outbox read", "core+api+cli", "API", "delivery_pending", "delivery", "pm", "mirror", "none", "ok:200", "PC12, PC43")
add("outbox in-process conductor", "core", "in-process", "delivery_pending", "delivery", "conductor", "service", "none", "ok:200", "PC42")
for t, out in [("wake_59", "ok:wake"), ("wake_61", "ok:wake"), ("group_20", "ok:wake"), ("group_10000_chars", "ok:wake")]:
    add("wake coalesce and cap", "core", "API", "delivery_pending", "issue:open", "member", "service", t, out, "PC41")
for sub, out in [("user word wake", "ok:line"), ("heard by pm reply", "ok:line_gone"), ("heard by pm change", "ok:line_gone"),
                 ("heard by told-from", "ok:line_gone"), ("not heard by read", "ok:line"), ("direct not channel word", "ok:no_line")]:
    add("user word heard " + sub, "core+wake", "CLI", "message", "issue:open", "human", "service", "none", out, "PC40")
for sub, out in [("CHAT for member no run", "ok:line"), ("CHAT for member open run", "ok:line"),
                 ("CHAT for PM outbox", "ok:line"), ("CHAT-UNPLACED", "ok:line"), ("CHAT not delivered", "ok:line"),
                 ("CHAT masked", "ok:line"), ("CHAT mirror flood", "ok:line"), ("CHAT bad file", "ok:line"),
                 ("CHAT retired not woken", "ok:no_line")]:
    add(sub, "core+wake", "CLI", "delivery_pending" if "delivered" in sub or "former" in sub else "sendmessage", "delivery", "pm", "service", "none", out, "PC37, PC43")
add("pm wake kinds order", "core+wake", "CLI", "sendmessage", "delivery", "pm", "service", "none", "ok:KINDS", "PC43")
add("CHAT masked unplaced via move", "core+wake", "CLI", "sendmessage_unplaced_secret", "delivery", "pm", "service", "none", "ok:line_gone_after_move", "PC11, PC37, PC43")
add("CHAT masked unplaced via move cursor ahead", "core+wake", "CLI", "sendmessage_unplaced_secret_cursor_ahead", "delivery", "pm", "service", "none", "ok:line_then_gone_ahead", "PC11, PC37, PC43")
add("manual fallback deliver by hand", "core+cli", "CLI", "delivery_pending", "delivery", "pm", "service", "none", "ok:200", "PC43")

# H. mentions scanner and rows
for word, mode, out in [("@lin-zhou", "strict", "ok:user:lin-zhou"), ("@林舟", "strict", "ok:user:lin-zhou"),
                        ("@java-engineer", "strict", "ok:role:java-engineer"), ("@Java 工程师", "strict", "ok:role:java-engineer"),
                        ("@pm", "strict", "ok:user:shen-yan"), ("@项目经理", "strict", "ok:user:shen-yan"),
                        ("@user", "strict", "ok:user:human"), ("@用户", "strict", "ok:user:human"),
                        ("@T1444", "strict", "ok:item:T1444"), ("@T1444-1", "strict", "ok:item:T1444-1"),
                        ("@B313", "strict", "ok:item:B313"), ("@nobody", "strict", "404"),
                        ("@林舟 retired", "strict", "409"), ("@T9999", "strict", "404"), ("@lin-zhou-x", "strict", "404"),
                        ("x@lin-zhou", "strict", "ok:none"), ("@@lin-zhou", "strict", "ok:none"),
                        ("name@example.com", "strict", "ok:none"), ("`@lin-zhou`", "strict", "ok:none"),
                        ("```@lin-zhou```", "strict", "ok:none"), ("> @lin-zhou", "strict", "ok:none"),
                        ("@nobody", "loose", "ok:none"), ("@林舟 retired", "loose", "ok:none"),
                        ("@T9999", "loose", "ok:none"), ("@lin-zhou", "loose", "ok:user:lin-zhou"),
                        ("@T1444", "loose", "ok:item:T1444")]:
    add("mentions::scan " + word, "core", "API", "message:" + mode, "issue:open", "member", "service", "none", out, "PC19, PC24, PC65")
add("mention item makes no row", "core", "API", "message_with_item_mention", "issue:open", "member", "service", "none", "ok:no_row", "PC23")
add("mention member self", "core", "API", "message", "issue:open", "member", "service", "none", "ok:no_delivery", "PC20")
add("mention member delivery", "core", "API", "message", "issue:open", "member", "service", "none", "ok:delivery", "PC20")
add("mention read clears", "core", "API", "message", "issue:open", "member", "service", "none", "ok:200", "PC20")
add("mention edit unread again", "core", "API", "message_edited", "issue:open", "member", "service", "none", "ok:200", "PC20")
add("mention mirror of recipient", "core", "API", "sendmessage", "direct:member_member", "member", "service", "none", "ok:no_delivery", "PC29")
add("mention mirror of other member", "core", "API", "sendmessage", "direct:member_member", "member", "service", "none", "ok:delivery", "PC29")
add("mention search not indexed", "core+search", "search", "message", "issue:open", "member", "service", "none", "ok:not_found", "PC23, PC48")

# I. SendMessage hook, intake, sender, recipient, move
for sub in ["fields and 0600", "atomic tmp rename", "64KB cut", "exit0 broken input", "folder missing 0700", "no transcript", "no summary"]:
    add("pm-chat.mjs " + sub, "hooks", "hook", "sendmessage", "n/a", "hook", "service", "none", "ok:file", "PC25")
for sub, mode, out in [("files at start", "service", "ok:stored"), ("within 500ms", "service", "ok:stored"),
                       ("same tool_use_id twice", "service", "ok:one_row"), ("delete after row", "service", "ok:deleted"),
                       ("bad file to chat/bad", "service", "ok:bad+wake"), ("file behind bad goes on", "service", "ok:stored"),
                       ("mirror mode leaves file", "mirror", "ok:left"), ("crash between row and delete", "service", "ok:one_row"),
                       ("tmp ignored", "service", "ok:ignored"), ("tmp older 24h removed", "service", "ok:removed")]:
    add("hook intake " + sub, "server+hooks", "hook", "sendmessage", "spool", "server", mode, "none", out, "PC26")
for sub, out in [("agent id of run", "ok:member"), ("unlinked top-level agent", "ok:agent_nouser"),
                 ("pm hello session", "ok:pm:shen-yan"), ("other session", "ok:unplaced:session"),
                 ("helper spawnDepth 2", "ok:ignored"), ("no meta.json", "ok:ignored"),
                 ("no agent_id no session", "ok:ignored"), ("old hello without session", "ok:unplaced"),
                 ("session first 8", "ok:session8")]:
    add("mirror sender " + sub, "core+server", "hook", "sendmessage", "direct", "hook", "service", "none", out, "PC27")
for sub, out in [("agent id", "ok:member"), ("member id", "ok:member"), ("member name", "ok:member"),
                 ("single role short pm", "ok:pm"), ("team-lead/main/coordinator", "ok:pm"), ("user from pm", "ok:direct:human:shen-yan"),
                 ("user from member", "ok:unplaced"), ("unknown", "ok:unplaced:label"), ("itself", "ok:unplaced"),
                 ("left member", "ok:member_left"), ("wbs dispatcher coach", "ok:member")]:
    add("mirror recipient " + sub, "core+server", "hook", "sendmessage", "direct", "hook", "service", "none", out, "PC28")
for sub, out in [("move unplaced by PM", "ok:200"), ("move placed", "409"), ("move non-mirror", "400"),
                 ("move unknown channel", "404"), ("move by member", "403"), ("move by human", "403"), ("move in mirror", "423")]:
    mode = "mirror" if "in mirror" in sub else "service"
    add("move mirror " + sub, "core+api+cli", "API", "sendmessage_unplaced", "issue:open", "pm" if "by member" not in sub and "by human" not in sub else ("member" if "by member" in sub else "human"), mode, "none", out, "PC29, PC43")
add("mirror row text 16000 cut", "core", "API", "sendmessage", "direct:member_member", "member", "service", "none", "ok:truncated", "PC29")
add("mirror row secret masked", "core", "API", "sendmessage_secret", "direct:member_member", "member", "service", "none", "ok:hidden", "PC11, PC29")
add("mirror row unplaced masked", "core", "API", "sendmessage_unplaced_secret", "direct", "pm", "service", "none", "ok:hidden_unplaced", "PC11, PC29")
add("mirror row edit refused", "core", "API", "sendmessage", "direct:member_member", "member", "service", "none", "400", "PC29")
add("mirror row withdraw refused", "core", "API", "sendmessage", "direct:member_member", "member", "service", "none", "400", "PC29")
add("mirror row decide refused", "core", "API", "sendmessage", "direct:member_member", "member", "service", "none", "400", "PC29")
add("mirror never refused hooks off", "hooks", "hook", "sendmessage", "n/a", "hook", "service", "none", "ok:agent_works", "PC58, PC60")

# J. entries and notices
for kind, item, out in [("comment", "issue", "ok:shown"), ("comment", "task", "ok:shown"), ("log", "issue", "ok:shown"),
                        ("log", "task", "ok:shown"), ("comment", "delivery", "ok:shown"), ("comment", "sprint", "ok:shown"),
                        ("report_file", "issue", "ok:file"), ("comment", "group", "ok:no_channel")]:
    add("entry mirror " + kind, "core+web", "API", kind, item + ":open", "human", "service", "none", out, "PC7")
add("entry edited at issue reflected", "core+web", "API", "comment", "issue:open", "human", "service", "none", "ok:at_once", "PC7")
add("entry withdrawn at issue reflected", "core+web", "API", "comment_withdrawn", "issue:open", "human", "service", "none", "ok:at_once", "PC7")
for verb in ["Dispatch", "Move", "Start", "Submit", "Pass", "Return", "Reopen", "Skip", "SetFlag", "TakeFlag", "SetState",
             "StartSprint", "SetGoal", "ChooseIssue", "UnchooseIssue", "EndSprint", "CancelSprint", "OpenDelivery",
             "AddToDelivery", "TakeOutOfDelivery", "PushDelivery", "GiveUpDelivery"]:
    add("notice verb " + verb, "core", "API", "notice", "item_channel", "member", "service", "none", "ok:notice", "PC8, PC49")
for verb in ["Block", "Join", "SetReached", "Cause", "Stop", "Withdraw", "SetFields", "SetMark", "SetFirst", "AddClaim", "AddLink", "Waive", "WriteSection", "Comment", "Log"]:
    add("no notice verb " + verb, "core", "API", "none", "item_channel", "member", "service", "none", "ok:no_notice", "PC8, PC49, PC63")
add("notice bypass thread-only", "core", "API", "notice", "issue:closed", "member", "service", "none", "ok:notice", "PC8, PC16")
add("notice not unread no delivery", "core", "API", "notice", "issue:open", "human", "service", "none", "ok:not_unread", "PC8, PC18")

# K. --told-from
for req, field, actor in [("SetFields priority", "priority_told", "pm"), ("SetFirst", "first+reason", "pm"),
                          ("SetGoal", "reason", "pm"), ("CancelSprint", "reason", "pm")]:
    add("told-from fills " + req, "core+api+cli", "API" if req != "SetFields priority" else "API", "message", "issue:open", actor, "service", "none", "ok:200", "PC38, PC45")
    add("told-from with told " + req, "core+api", "API", "decision", "issue:open", actor, "service", "none", "ok:200", "PC38")
    add("told-from comment key " + req, "core+api", "API", "comment", "issue:open", actor, "service", "none", "ok:200", "PC38")
for sub, out in [("unknown key", "404"), ("agent message", "400"), ("notice key", "400"), ("mirror key", "400"),
                 ("withdrawn message", "409"), ("words not in message", "400"), ("old user entry", "400"), ("log entry", "400"),
                 ("mirror mode", "423")]:
    mode = "mirror" if "mirror" in sub else "service"
    add("told-from refused " + sub, "core", "API", "message", "issue:open", "pm", mode, "none", out, "PC39")
add("told-from resolve before permission", "core", "API", "message", "issue:open", "pm", "service", "none", "ok:200", "PC38, PC46")
add("told-from record answer history", "core+cli", "CLI", "decision", "issue:open", "pm", "service", "none", "ok:200:told_from", "PC38")

# L. privacy, export, migration, search
for sub, way, out in [("export no chat text", "export", "ok:none"), ("export commit no chat", "export", "ok:none"),
                      ("search index no chat", "search", "ok:none"), ("pm named no chat", "search", "ok:none"),
                      ("server log no text", "API", "ok:none"), ("transcript not read", "hook", "ok:none"),
                      ("spool deleted after row", "hook", "ok:deleted"), ("hourly backup has chat db", "cargo", "ok:backup"),
                      ("private word refused post", "API", "422"), ("secret masked in mirror", "hook", "ok:hidden")]:
    add("privacy " + sub, "core+export+search", way, "message", "issue:open", "member", "service", "none", out, "PC48, PC11")
for sub, out in [("migration main form 5 to 6", "ok"), ("merged tree next free", "ok"), ("seven tables", "ok"),
                 ("TABLES 32 item none", "ok"), ("MIGRATIONS literal", "ok"), ("NO_WORK 13", "ok"), ("replay history same", "ok"),
                 ("no old table changed", "ok"), ("ledger side TABLES unchanged", "ok")]:
    add(sub, "core", "cargo", "none", "migration", "server", "service", "none", out, "PC1")

# M. CLI and web
for cmd, actor, out in [("list", "no_token", "ok:200"), ("show", "no_token", "ok:200"), ("unread", "no_token", "ok:200"),
                        ("inbox", "no_token", "401"), ("read", "member", "ok:200"), ("send", "member", "ok:201"),
                        ("reply", "member", "ok:201"), ("edit", "member", "ok:200"), ("withdraw", "member", "ok:200"),
                        ("give", "pm", "ok:200"), ("move", "pm", "ok:200"), ("settings", "pm", "ok:200"),
                        ("outbox", "pm", "ok:200"), ("claim", "pm", "ok:200"), ("sent", "pm", "ok:200"),
                        ("failed", "pm", "ok:200"), ("retry", "pm", "ok:200"), ("drop", "pm", "ok:200"),
                        ("short pm from human", "human", "ok:direct:human:shen-yan"),
                        ("short pm from member", "member", "ok:direct:lin-zhou:shen-yan"),
                        ("short member from member", "member", "ok:direct:lin-zhou:ye-qing"),
                        ("short T1444", "human", "ok:issue:T1444"), ("short B313", "human", "ok:delivery:B313"),
                        ("short sprint", "human", "ok:sprint:running"), ("#77 key", "human", "ok:m77")]:
    add("cli " + cmd, "cli", "CLI", "delivery_pending" if cmd in ("outbox", "claim", "sent", "failed", "retry", "drop") else "message", "chat", actor, "service", "none", out, "PC45" if cmd not in ("inbox", "read") else "PC44, PC45")
add("cli chat_unread suffix once", "cli+server", "CLI", "message", "watched", "member", "service", "none", "ok:suffix", "PC44")
add("cli read keys", "cli", "CLI", "message", "chat", "member", "service", "none", "ok:200:key", "PC44, PC45")
add("cli brief section chat", "cli+server", "CLI", "message", "watched", "member", "service", "none", "ok:section", "PC44")
add("cli exit codes", "cli", "CLI", "message", "issue:closed", "member", "service", "none", "ok:1/2/3", "PC45")
for sub, out in [("list groups and unread", "ok"), ("new direct menu", "ok"), ("menu 聊天 mark", "ok"),
                 ("author badge pair while loading", "ok"), ("message tags and Text links", "ok"),
                 ("entry link only on entry", "ok"), ("ask states", "ok"), ("thread panel", "ok"),
                 ("composer MentionArea written key", "ok"), ("poll 2s 10s", "ok"), ("hidden tab unread", "ok"),
                 ("narrow one pane", "ok"), ("a11y labels", "ok"), ("issue/task 聊天 link", "ok"),
                 ("trial.py e2e", "ok"), ("more.test.tsx:36 20 links", "ok"), ("screens.test.tsx slices", "ok"),
                 ("sidebar.spec.ts icons 21", "ok"), ("unread answer in mocks", "ok"), ("mirror mode no read", "ok")]:
    add("web " + sub, "web", "web", "message", "chat", "human", "service", "none", out, "PC50, PC51, PC52, PC53, PC54, PC55, PC56, PC57")
add("web mirror mode no read", "web", "web", "message", "chat", "human", "mirror", "none", "ok", "PC12, PC54")
add("install chat folder 0700", "install.sh", "install", "none", "home", "server", "service", "none", "ok:0700", "PC58")
add("install does not edit settings.json", "install.sh", "install", "none", "home", "server", "service", "none", "ok:unchanged", "PC58")
add("install_test chat folder", "install_test.py", "install", "none", "home", "server", "service", "none", "ok", "PC58, PC59")
add("slices claims and dependencies", "DESIGN", "cargo", "none", "slices", "PM", "service", "none", "ok", "PC59")
add("valid look-alikes", "core+server+web", "API", "message", "all", "all", "service", "none", "ok", "PC60")

with open(OUT, "w", encoding="utf-8") as f:
    f.write(HEAD)
    for r in rows:
        f.write("\t".join(r) + "\n")
print(len(rows), "rows,", len(seen), "distinct")
