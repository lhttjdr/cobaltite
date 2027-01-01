#!/usr/bin/env python3
"""Writes selfcheck/T1448-matrix.tsv (the table of combinations before the page and the rows).
Dimensions: what (block / lifecycle / query / brief / dispatch / wake / prompt / catalog / screen / schema) |
where (part: core, server, cli, web, skills) | state (written/not, catalog present/absent/faulty, notice state, size) |
version (schema form 5, migrations 0003-0005 on main) | way (read / model / live today) | answer (SN rows).
Run: python3 -I gen_matrix.py <out.tsv>
"""
import sys
V = "rust 1.100.1; tools/pm suite; schema form 5 (0003-0005 on main)"
rows = []
def a(what, where, state, way, answer):
    rows.append((what, where, state, V, way, answer))

a("Public surface block: none / trailing spaces", "core surface.rs parser; work::submit; api submit", "written task, reviewed; none form", "model SN-001, SN-043; read DESIGN 18.1; code work.rs:1208-1305", "SN-001, SN-043")
a("block missing on a written task", "core surface.rs + work::submit; server submit/try", "written; section absent / wrong case / indented / only fenced", "model SN-002, SN-041, SN-042, SN-045; read requests.rs:564 write_section, work.rs submit", "SN-002, SN-041, SN-042, SN-045")
a("block: surface from catalog", "core surface.rs; requests::apply LoadSurfaces; setting surfaces", "catalog present; surface + files union; consumers derived", "model SN-003, SN-005, SN-046; read load.rs:53-60, requests.rs:35-57 keep_version", "SN-003, SN-005, SN-046")
a("block: files only / codes omitted", "core surface.rs", "catalog present or absent; files field only", "model SN-004, SN-048; read claims.rs:4 overlap", "SN-004, SN-048")
a("block: several items", "core surface.rs", "2 items; two blocks in one Result; blank line ends", "model SN-006, SN-038, SN-039, SN-040; read DESIGN 18.1", "SN-006, SN-038, SN-039, SN-040")
a("block: field normalisation", "core surface.rs", "codes case/dedupe; fronts order/case/all; dialects case/version", "model SN-007, SN-008, SN-009, SN-013, SN-026, SN-047", "SN-007, SN-008, SN-009, SN-013, SN-026, SN-047")
a("block: fronts/dialects none rules", "core surface.rs", "none+none allowed; none with value refused; all with others; none with others", "model SN-010, SN-011, SN-012, SN-015, SN-048, SN-121, SN-122", "SN-010, SN-011, SN-012, SN-015, SN-048, SN-121, SN-122")
a("block: fronts/dialects/codes faults", "core surface.rs; server submit + submit/try", "bad front, missing, empty value, all/none mixed, bad code, codes none mixed, empty element", "model SN-014, SN-016, SN-017, SN-030, SN-031, SN-032, SN-033, SN-049; live submit --try today has no such lines", "SN-014, SN-016, SN-017, SN-030, SN-031, SN-032, SN-033, SN-049")
a("block: surface id faults and catalog absent", "core surface.rs", "no catalog; surface without files; unknown surface; commas; bad id; neither surface nor files", "model SN-018..SN-023; read design/interfaces absent on main today", "SN-018, SN-019, SN-020, SN-021, SN-022, SN-023")
a("block: files faults", "core surface.rs", "absolute, .., space, >20 items, line >2000", "model SN-024, SN-025, SN-027, SN-034, SN-050", "SN-024, SN-025, SN-027, SN-034, SN-050")
a("block: structure faults", "core surface.rs", "field syntax, unknown field, twice, none+item, no item, blank, fence, bad opener", "model SN-028, SN-029, SN-035, SN-036, SN-037, SN-044, SN-050", "SN-028, SN-029, SN-035, SN-036, SN-037, SN-044, SN-050")
a("block: non-written tasks", "core work::submit", "written=false (study, design, unit, delivery): no parse, block ignored", "model SN-056, SN-057, SN-058; read templates.rs:64 written", "SN-056, SN-057, SN-058")
a("submit valid, reviewed", "core work::submit; server POST /tasks/{id}/submit", "written, reviewer present -> pending; state review", "model SN-051; read work.rs submit sets review when reviewer non-empty", "SN-051")
a("submit valid, no reviewer", "core work::submit", "reviewer empty -> accepted at submit; missing block still refused", "model SN-052, SN-070", "SN-052, SN-070")
a("submit --try lines", "server try_submit; cli would_submit", "missing / invalid / valid block; template lines first", "model SN-053, SN-054, SN-055; read server/lib.rs:1141-1166, cli main.rs:525-548", "SN-053, SN-054, SN-055")
a("block reuse between written tasks of one issue", "core surface.rs; surface_submit result_version/result_line", "same Result version and line; rewritten version; same task resubmit", "model SN-059, SN-060, SN-061; read requests.rs section version", "SN-059, SN-060, SN-061")
a("pass accepts its own pending", "core work::pass; surface::accept", "two pending tasks; reopen then pass again", "model SN-064, SN-069; read work.rs:1355-1373 pass", "SN-064, SN-069")
a("return / resubmit / drop supersede", "core work::give_back, skip, change::shift, delivery::dropped; surface::settle", "pending -> superseded; new pending; old kept superseded", "model SN-062, SN-063, SN-068; read work.rs:1376 give_back, change.rs:177 Move", "SN-062, SN-063, SN-068")
a("submit --for and commits", "core work::submit; work::of_item", "PM submits for ended user; 2 commits / none", "model SN-065, SN-066", "SN-065, SN-066")
a("refused submit writes nothing", "core store::change (transaction rollback)", "bad block: no submit, notice, state or round change", "model SN-067; read store.rs:143-187 one transaction", "SN-067")
a("query list default and states", "core surface::search; GET /api/notices; cli pm notices", "accepted default; pending; superseded; all; none", "model SN-071, SN-080, SN-084, SN-085, SN-123, SN-125; live pm notices missing today (no command)", "SN-071, SN-080, SN-084, SN-085, SN-123, SN-125")
a("query terms path/folder/glob/surface/code/AND", "core surface::search + claims::overlap; GET /api/notices; cli", "file, folder, glob, surface id, catalog paths, code lower case, case-sensitive path, two terms, no match", "model SN-072..SN-079, SN-086; read claims.rs:4-60 and its tests", "SN-072, SN-073, SN-074, SN-075, SN-076, SN-077, SN-078, SN-079, SN-086")
a("query filters and paging", "core surface::search; GET /api/notices", "task, issue, 55 notices limit 50 after, limit 0 400", "model SN-081, SN-082, SN-083, SN-124", "SN-081, SN-082, SN-083, SN-124")
a("brief attaches relevant notices at the top", "core read.rs brief + surface::relevant; cli show::brief", "match by claim; own excluded; sibling included; not accepted excluded; no claims; 25 -> 20 + 5", "model SN-087..SN-093; read read.rs:225-310, cli show.rs:881-975", "SN-087, SN-088, SN-089, SN-090, SN-091, SN-092, SN-093")
a("dispatch answer and CLI lines", "core work::dispatch Done.more; cli main.rs dispatch arm; POST /api/dispatch", "matching notice; none; reviewer duty; 22 -> 20 + 2", "model SN-094, SN-095, SN-096; read work.rs:467-593 dispatch, cli main.rs:451-456", "SN-094, SN-095, SN-096")
a("wake SURFACE line", "core wake.rs KINDS + Reader::wake; GET /api/wake; cli wake", "REVIEW/RETURNED/NOBODY with 1, 3 notices; doing task; no match; pending only; own; order", "model SN-097..SN-103; live pm wake has no SURFACE kind today; read wake.rs:212-330", "SN-097, SN-098, SN-099, SN-100, SN-101, SN-102, SN-103")
a("conductor prompt (17.5 amendment)", "conductor 17.5 prompt composition (T1443 code)", "6 matching notices -> 5 + rest; none", "model SN-104, SN-105; read DESIGN 17.5 prompt lines", "SN-104, SN-105")
a("catalog from main", "server load.rs + Request::LoadSurfaces + setting surfaces", "absent on main; loaded; faulty reload keeps old + SURFACES line; bad id; duplicates/no path", "model SN-106..SN-109; read load.rs:24-31,100-130; setting tests", "SN-106, SN-107, SN-108, SN-109")
a("issue/item answers and screen", "core screens.rs issue, read.rs item with=notices; api board Issue; web screen 9.3", "own notices all states; relevant other issues accepted; pending only; labels; hidden empty", "model SN-110, SN-111, SN-112, SN-113; read screens.rs:493-560, read.rs:102-160, board.rs api", "SN-110, SN-111, SN-112, SN-113")
a("old tasks and export", "core ledger export NO_WORK; history replay; migration", "no backfill; 6->8 NO_WORK; one change row; migration next free 0006; MIGRATIONS 3->4; TABLES 25->27", "model SN-114, SN-115, SN-116, SN-117; read core/tests/ledger.rs:1201 NO_WORK, schema.rs:8,34, migrations 0003-0005", "SN-114, SN-115, SN-116, SN-117")
a("skills and no refusal from a notice", "skills task-work + task-flow; core", "task-work no Public surface today; task-flow no notices line today; matching notice still dispatches/submits", "model SN-118, SN-119; read .claude/skills/task-work/SKILL.md, task-flow/SKILL.md; live skip cases with claims exist without refusal", "SN-118, SN-119")
a("Result shared by two tasks of one issue", "core surface.rs scan_blocks + reuse", "design text then code block; last top-level block", "model SN-120; read requests.rs write_section / append_section", "SN-120")
# combinations that cannot be
a("COBOL program run/compiled/Java/dialect directive", "product crates cobaltite-*", "not applicable", "read: DESIGN 18.8", "none: tools/pm is a Rust service tested by its own suite; no COBOL dialect, directive or version applies (DESIGN 16/17/18.8)")
a("screen edits or withdraws a notice", "web screen 9.3", "not applicable", "read: DESIGN 18.5, 9.3", "none: nothing on a screen edits a notice; a notice follows submit/pass/return only (DESIGN 18.5, 9.3)")
a("head.notices of the board", "board.rs head", "different concept, not surface_notice", "read: 7.6, 18.2", "none: head.notices are import/board warnings (7.6); surface notices are their own table and API (DESIGN 18.2)")
a("notice refuses a dispatch/submit already valid", "core work.rs", "not applicable", "model SN-119", "none: a notice never refuses (DESIGN 18.4 last paragraph; SN-119)")

out = ["# dimensions: what (block | lifecycle | query | brief | dispatch | wake | prompt | catalog | screen | schema) | where (part) | state | version | way (read / model / live today) | answer (SN rows)",
       "# run / compiled / Java / dialect / check / graph: not applicable - tools/pm is a Rust service with a TS screen; its tests are the tools/pm workspace suite and web vitest (DESIGN 18.8)",
       "what\twhere\tstate\tversion\tway\tanswer"]
for r in rows:
    out.append("\t".join(r))
open(sys.argv[1], "w").write("\n".join(out) + "\n")
# coverage check
import re
ids = set()
for r in rows:
    ids.update(re.findall(r"SN-\d+", r[5]))
print(f"{len(rows)} matrix cells, {len(ids)} SN rows referenced")
