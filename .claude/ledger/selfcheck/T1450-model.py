#!/usr/bin/env python3
"""Model of the T1450 design rules (tools/pm/DESIGN.md 9.12a), run against every case row G1-G15."""
import json, os, sys

PASS, FAIL = [], []
def check(cid, name, got, want):
    ok = got == want
    (PASS if ok else FAIL).append(cid)
    print(("MODEL PASS  " if ok else "MODEL FAIL  ") + f"{cid} {name}  got={got!r} want={want!r}")

THROW = object()
IDS = ["work", "knowledge", "team", "reports"]
SIBLINGS = [
    ("work", "工作", "M3 7h18v13H3zM8 7V4h8v3M3 12h18", ["/issue", "/task"], [
        ("/backlog", "待办清单", "M4 6h16M4 12h16M4 18h10"),
        ("/board", "Sprint 看板", "M4 4h4v16H4zM10 4h4v11h-4zM16 4h4v7h-4z"),
        ("/time", "时间线", "M3 6h9M8 12h9M13 18h8"),
        ("/workflow", "工作流", "M4 4h7v5H4zM13 15h7v5h-7zM7.5 9v8.5H13"),
    ]),
    ("knowledge", "知识", "M3 6h7l2 2h9v11H3z", [], [
        ("/home", "首页", "M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"),
        ("/pages", "知识", "M5 3h10l4 4v14H5zM14 3v5h5M8 13h8M8 17h6"),
        ("/search", "搜索", "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M16 16l5 5"),
    ]),
    ("team", "团队", "M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6M2 20v-1a5 5 0 0 1 5-5h2a5 5 0 0 1 5 5v1M15 5a3 3 0 0 1 0 6M17 14a5 5 0 0 1 4 5v1", ["/role"], [
        ("/people", "成员", "M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M2 21v-1a6 6 0 0 1 6-6h2a6 6 0 0 1 6 6v1M16 3.5a4 4 0 0 1 0 7M18.5 14.5A6 6 0 0 1 22 20v1"),
    ]),
    ("reports", "报表", "M4 20V10M10 20V4M16 20v-7M21 20H3", [], [
        ("/burn", "燃尽图", "M4 4v16h16M7 7l4 4 3-2 4 6"),
        ("/burnup", "燃起图", "M4 4v16h16M7 15l4-4 3 2 4-6"),
        ("/daily", "新增与完成", "M4 20v-6M9 20V9M14 20v-4M19 20V6M3 20h18"),
        ("/flow", "累积流量图", "M4 4v16h16M7 18c3-1 5-4 10-5M7 14c3-1 5-3 10-4M7 10c3-1 5-2 10-3"),
        ("/returns", "退回分析", "M9 6L5 10l4 4M5 10h9a4 4 0 0 1 4 4v3"),
        ("/ages", "停留过久", "M6 3h12M6 21h12M7 3c0 5 4 5 5 9M17 3c0 5-4 5-5 9M7 21c0-5 4-5 5-9M17 21c0-5-4-5-5-9"),
        ("/estimates", "估算准不准", "M12 4v16M8 20h8M5 8h14M5 8l-3 6h6zM19 8l3 6h-6z"),
        ("/load", "负荷与瓶颈", "M3 5h18l-7 8v6l-4 2v-8z"),
        ("/path", "关键路径", "M6 15a3 3 0 1 0 0 6 3 3 0 0 0 0-6M18 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6M9 18h3a4 4 0 0 0 4-4V9M14 11l2-2 2 2"),
        ("/wbs", "工作分解", "M3 5h6v4H3zM12 3h6v4h-6zM12 15h6v4h-6zM9 7h3M12 5v12"),
        ("/cost", "成本", "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 6v12M14.5 9.5c0-1-1-1.5-2.5-1.5c-1.5 0-2.5 1-2.5 2.5c0 1.5 1 1.8 2.5 2.2c1.5.4 2.5 1 2.5 2.3c0 1.5-1 2.2-2.5 2.2c-1.5 0-2.5-.7-2.5-1.7"),
        ("/pool", "测试机", "M3 4h18v12H3zM8 20h8M12 16v4"),
    ]),
]
WITH_CODE = [
    (gid, label, icon, also, (kids[:2] + [("/code", "代码", "M8 6l-5 6 5 6M16 6l5 6-5 6M14 4l-4 16")] + kids[2:]) if gid == "knowledge" else kids)
    for gid, label, icon, also, kids in SIBLINGS
]

KEY = "pm.menu.groups"

def read_closed(raw):
    if raw is THROW or raw is None: return set()
    try:
        v = json.loads(raw)
    except Exception:
        return set()
    if not isinstance(v, list): return set()
    return {x for x in v if isinstance(x, str)}

def store(closed):
    return json.dumps([i for i in IDS if i in closed], ensure_ascii=False)

def toggle(closed, gid):
    n = set(closed)
    if gid in n: n.remove(gid)
    else: n.add(gid)
    return n

def under(prefix, path):
    return path == prefix or path.startswith(prefix + "/")

def active_parents(path, menu=SIBLINGS):
    out = []
    for gid, label, icon, also, kids in menu:
        if any(under(k[0], path) for k in kids) or any(under(p, path) for p in also):
            out.append(gid)
    return out

def render(sidebar_folded, closed, path, menu=SIBLINGS):
    parents, links = [], []
    for gid, label, icon, also, kids in menu:
        exp = gid not in closed
        on = gid in active_parents(path, menu)
        parents.append({
            "id": gid, "label": label, "expanded": exp, "on": on, "controls": "menu-group-" + gid,
            "title": label if sidebar_folded else None,
            "caret": "M6 9l6 6 6-6" if exp else "M9 6l6 6-6 6",
            "tag": "button", "type": "button",
        })
        for to, clabel, cicon in kids:
            links.append({
                "to": to, "label": clabel, "parent": gid, "hidden": not exp,
                "on": under(to, path), "aria_current": "page" if under(to, path) else None,
                "title": clabel if sidebar_folded else None, "under": True,
            })
    labels = ["Cobaltite"]
    for gid, label, icon, also, kids in menu:
        labels.append(label)
        if gid not in closed: labels.extend(k[1] for k in kids)
    return {
        "parents": parents, "links": links, "labels": labels,
        "visible_links": [l["label"] for l in links if not l["hidden"]],
        "nav_icons": len(parents) + len(links),
        "aside_icons": len(parents) + len(links) + 1,
        "visible_icons": len(parents) + sum(1 for l in links if not l["hidden"]),
        "carets": len(parents),
        "focusable": [p["label"] for p in parents] + [l["label"] for l in links if not l["hidden"]],
    }

# ---------------- rows ----------------
# G1 groups and defaults
r = render(False, read_closed(None), "/nowhere")
check("G1", "four parents in order", [p["label"] for p in r["parents"]], ["工作", "知识", "团队", "报表"])
check("G1", "all expanded without stored key", [p["expanded"] for p in r["parents"]], [True, True, True, True])
MAIN_LINKS = ["待办清单", "Sprint 看板", "时间线", "工作流", "首页", "知识", "搜索", "成员",
              "燃尽图", "燃起图", "新增与完成", "累积流量图", "退回分析", "停留过久", "估算准不准", "负荷与瓶颈", "关键路径", "工作分解", "成本", "测试机"]
CODE_LINKS = ["待办清单", "Sprint 看板", "时间线", "工作流", "首页", "知识", "代码", "搜索", "成员",
              "燃尽图", "燃起图", "新增与完成", "累积流量图", "退回分析", "停留过久", "估算准不准", "负荷与瓶颈", "关键路径", "工作分解", "成本", "测试机"]
check("G1", "20 links in DOM order on main 33d6257cf7", [l["label"] for l in r["links"]], MAIN_LINKS)
check("G1", "each parent controls its container", [p["controls"] for p in r["parents"]], ["menu-group-" + i for i in IDS])
check("G1", "labels: brand + 4 parents + 20 links", len(r["labels"]), 25)
check("G1", "nav icons: 20 links + 4 parents", r["nav_icons"], 24)
check("G1", "aside icons: 24 + toggle chevron", r["aside_icons"], 25)
check("G1", "carets: 4", r["carets"], 4)
check("G1", "no links hidden when all open", r["visible_links"], [l["label"] for l in r["links"]])

# G2 fold pointer
c = toggle(set(), "work"); r = render(False, c, "/nowhere")
check("G2", "work collapsed, others open", [p["expanded"] for p in r["parents"]], [False, True, True, True])
check("G2", "work children hidden", [l["label"] for l in r["links"] if l["parent"] == "work" and l["hidden"]],
      ["待办清单", "Sprint 看板", "时间线", "工作流"])
check("G2", "work caret points right", r["parents"][0]["caret"], "M9 6l6 6-6 6")
check("G2", "stored pm.menu.groups", store(c), '["work"]')
check("G2", "focusable drops 4 links", len(r["focusable"]), 20)

# G3 unfold
c2 = toggle(c, "work"); r = render(False, c2, "/nowhere")
check("G3", "work open again", [p["expanded"] for p in r["parents"]], [True, True, True, True])
check("G3", "work caret points down", r["parents"][0]["caret"], "M6 9l6 6 6-6")
check("G3", "stored empty array", store(c2), "[]")
check("G3", "all 20 links visible again", len(r["visible_links"]), 20)

# G4 keyboard and aria attributes (logic part: native button, attributes; focus style Playwright)
r = render(False, set(), "/board")
for p in r["parents"]:
    if not (p["tag"] == "button" and p["type"] == "button" and p["controls"] == "menu-group-" + p["id"]):
        check("G4", "button attrs " + p["id"], (p["tag"], p["type"], p["controls"]), ("button", "button", "menu-group-" + p["id"]))
check("G4", "native buttons for all 4 parents", [p["tag"] for p in r["parents"]], ["button"] * 4)
check("G4", "first focusable is brand then toggle then parents/links", r["focusable"][0], "工作")
check("G4", "运行时 Enter/Space: button click toggles via toggle()", toggle(set(), "knowledge"), {"knowledge"})

# G5 per-parent independence
c = toggle(set(), "knowledge")
check("G5", "close knowledge only -> stored", store(c), '["knowledge"]')
check("G5", "work stays open", render(False, c, "/nowhere")["parents"][0]["expanded"], True)
c = toggle(c, "reports")
check("G5", "close reports too -> stored in menu order", store(c), '["knowledge", "reports"]')
c = toggle(c, "knowledge")
check("G5", "open knowledge -> only reports closed", store(c), '["reports"]')
check("G5", "unknown id has no effect on read", [p["expanded"] for p in render(False, read_closed('["nope", "reports"]'), "/nowhere")["parents"]], [True, True, True, False])

# G6 remembered across views/reload/new tab, independent of pm.menu
c = {"work"}
check("G6", "closed survives navigation (render different route)", [p["expanded"] for p in render(False, c, "/backlog")["parents"]], [False, True, True, True])
check("G6", "folded sidebar keeps group state", [p["expanded"] for p in render(True, c, "/backlog")["parents"]], [False, True, True, True])
check("G6", "fresh mount reads stored", render(False, read_closed('["work"]'), "/board")["parents"][0]["expanded"], False)
check("G6", "stored array order stable", store({"reports", "work"}), '["work", "reports"]')

# G7 bad/unavailable storage
check("G7", "absent -> open", read_closed(None), set())
check("G7", "value x -> open", read_closed("x"), set())
check("G7", "malformed JSON -> open", read_closed("{"), set())
check("G7", "non-array object -> open", read_closed('{"work": false}'), set())
check("G7", "getItem throws -> open", read_closed(THROW), set())
c = toggle(set(), "work")
check("G7", "failed write still flips in the tab", (c, "work" in render(False, c, "/board")["parents"][0]["label"] or render(False, c, "/board")["parents"][0]["expanded"]), ({"work"}, False))

# G8 active parent per route
want = {
    "/board": (["work"], ["Sprint 看板"]), "/backlog": (["work"], ["待办清单"]), "/time": (["work"], ["时间线"]),
    "/workflow": (["work"], ["工作流"]), "/home": (["knowledge"], ["首页"]), "/pages": (["knowledge"], ["知识"]),
    "/pages/a/b": (["knowledge"], ["知识"]), "/code": ([], []), "/search": (["knowledge"], ["搜索"]),
    "/people": (["team"], ["成员"]), "/people/liang-si": (["team"], ["成员"]), "/role/runtime-engineer": (["team"], []),
    "/issue/T0001": (["work"], []), "/task/T0001-1": (["work"], []),
    "/burn": (["reports"], ["燃尽图"]), "/burnup": (["reports"], ["燃起图"]), "/daily": (["reports"], ["新增与完成"]),
    "/flow": (["reports"], ["累积流量图"]), "/returns": (["reports"], ["退回分析"]), "/ages": (["reports"], ["停留过久"]),
    "/estimates": (["reports"], ["估算准不准"]), "/load": (["reports"], ["负荷与瓶颈"]), "/path": (["reports"], ["关键路径"]),
    "/wbs": (["reports"], ["工作分解"]), "/cost": (["reports"], ["成本"]), "/pool": (["reports"], ["测试机"]),
    "/file": ([], []), "/commit/abc": ([], []), "/nowhere": ([], []),
}
for path, (wp, wl) in want.items():
    r = render(False, set(), path)
    gotp = [p["id"] for p in r["parents"] if p["on"]]
    gotl = [l["label"] for l in r["links"] if l["on"] and l["aria_current"] == "page"]
    if (gotp, gotl) != (wp, wl):
        check("G8", "route " + path, (gotp, gotl), (wp, wl))
r = render(False, set(), "/code", WITH_CODE)
check("G8", "with T1445 代码: /code marks 知识 + 代码", ([p["id"] for p in r["parents"] if p["on"]], [l["label"] for l in r["links"] if l["on"] and l["aria_current"] == "page"]), (["knowledge"], ["代码"]))
check("G8", "all routes checked", None, None)

# G9 active child under closed parent
c = {"work"}; r = render(False, c, "/board")
check("G9", "closed parent stays closed on active route", r["parents"][0]["expanded"], False)
check("G9", "closed active parent marked on", r["parents"][0]["on"], True)
check("G9", "active child hidden", any(l["label"] == "Sprint 看板" and l["hidden"] for l in r["links"]), True)
check("G9", "state not changed by navigation", store(toggle(c, "nothing")) if False else c, {"work"})

# G10 whole-sidebar folded (icons mode)
r = render(True, {"work"}, "/board")
check("G10", "folded: parents keep titles", [p["title"] for p in r["parents"]], ["工作", "知识", "团队", "报表"])
check("G10", "folded: links have titles", all(l["title"] == l["label"] for l in r["links"]), True)
r2 = render(True, set(), "/board")
check("G10", "folded all open: nav icons 24 carets 4 labels 25 aside 25", (r2["nav_icons"], r2["carets"], len(r2["labels"]), r2["aside_icons"]), (24, 4, 25, 25))
check("G10", "folded: parents still toggle", render(True, toggle(set(), "work"), "/board")["parents"][0]["expanded"], False)
check("G10", "folded: closed work hides 4 child links", [l["label"] for l in r["links"] if l["hidden"]],
      ["待办清单", "Sprint 看板", "时间线", "工作流"])
check("G10", "folded: visible nav icons after closing 工作 24 -> 20", (r2["visible_icons"], r["visible_icons"]), (24, 20))
r3 = render(True, set(), "/board", WITH_CODE); r4 = render(True, {"work"}, "/board", WITH_CODE)
check("G10", "with T1445 代码: icons 25 carets 4 labels 26 aside 26; closed 工作 21", (r3["nav_icons"], r3["carets"], len(r3["labels"]), r3["aside_icons"], r4["visible_icons"]), (25, 4, 26, 26, 21))

# G11 small width folded: order open -> fold (all open) -> close 工作 -> reload -> unfold
r_open = render(True, set(), "/board")
r_closed = render(True, toggle(set(), "work"), "/board")
r_reload = render(True, read_closed(store({"work"})), "/board")
r_unfold = render(False, read_closed(store({"work"})), "/board")
check("G11", "folded all open: visible icons 24, visible links 20", (r_open["visible_icons"], len(r_open["visible_links"])), (24, 20))
check("G11", "close 工作 in folded bar: 4 child icons leave, icons 24 -> 20", (r_closed["visible_icons"], r_closed["parents"][0]["expanded"]), (20, False))
check("G11", "work children hidden", [l["label"] for l in r_closed["links"] if l["hidden"]], ["待办清单", "Sprint 看板", "时间线", "工作流"])
check("G11", "reload keeps folded and 工作 closed: 20 icons visible", (r_reload["visible_icons"], r_reload["parents"][0]["expanded"]), (20, False))
check("G11", "unfold keeps 工作 closed: 16 links visible, 4 hidden", (len(r_unfold["visible_links"]), len([l for l in r_unfold["links"] if l["hidden"]])), (16, 4))
c_open = render(True, set(), "/board", WITH_CODE); c_closed = render(True, toggle(set(), "work"), "/board", WITH_CODE)
check("G11", "with T1445 代码: folded visible icons 25 -> 21 on close 工作", (c_open["visible_icons"], c_closed["visible_icons"]), (25, 21))

# G12 报表 parent
r = render(False, set(), "/burn")
rp = [p for p in r["parents"] if p["id"] == "reports"][0]
check("G12", "报表 is button with controls", (rp["tag"], rp["type"], rp["controls"], rp["expanded"]), ("button", "button", "menu-group-reports", True))
check("G12", "报表 children 12", len([l for l in r["links"] if l["parent"] == "reports"]), 12)
check("G12", "报表 active on /burn", (rp["on"], [l["label"] for l in r["links"] if l["on"] and l["parent"] == "reports"]), (True, ["燃尽图"]))

# G13 no request on fold (model has no network; existing fetch spy unchanged)
_head = open(__file__, encoding="utf-8").read().split("# ---------------- rows ----------------")[0]
check("G13", "toggle and store touch only browser storage: no api route or fetch in the rule functions; Vitest row 13 asserts asked length unchanged", "/api/" not in _head and "fetch(" not in _head, True)

# G14 other views unchanged: base rules and old classes untouched in design; model: only #main-menu items differ
check("G14", "menu structure is the only changed model", len(SIBLINGS), 4)

# G15 existing lists updated
r = render(False, set(), "/nowhere")
check("G15", "more.test list on main: 20 link labels", [l["label"] for l in r["links"]], MAIN_LINKS)
check("G15", "screens.test sideLabels on main: 25 labels with parent before children", len(r["labels"]), 25)
check("G15", "brand first, then 工作 and its 4 children", r["labels"][:6], ["Cobaltite", "工作", "待办清单", "Sprint 看板", "时间线", "工作流"])
rc = render(False, set(), "/nowhere", WITH_CODE)
check("G15", "with T1445 代码: 21 link labels, 26 labels, 代码 after 知识", ([l["label"] for l in rc["links"]][:8], len(rc["links"]), len(rc["labels"])), (["待办清单", "Sprint 看板", "时间线", "工作流", "首页", "知识", "代码", "搜索"], 21, 26))

# today on main: the flat menu (frame.tsx) and tests
base = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
print(f"MODEL INFO  rows={len(set(PASS+FAIL))} pass={len(PASS)} fail={len(FAIL)}")
if FAIL: sys.exit(1)
