#!/usr/bin/env python3
"""T1446-1 evidence: what the tip's tools/dev/tests-for.py and precheck.py at 231fd2fffd tell TODAY for one changed file (design probes on a detached worktree at the tip)."""
import os, subprocess
WT = "/tmp/t1446d4/wt"
BASE = "231fd2fffd"
PATHS = [
    "crates/cobaltite-grammars/kg/Cobol.kg",
    "crates/cobaltite-grammars/src/dialects.rs",
    "crates/cobaltite-parser/src/parser.rs",
    "crates/cobaltite-ir/src/undefined.rs",
    "crates/cobaltite-ir/src/lower.rs",
    "crates/cobaltite-ir/src/objects.rs",
    "crates/cobaltite-java/src/areas.rs",
    "crates/cobaltite-java/src/executed.rs",
    "crates/cobaltite-java/src/Cobol.java",
    "crates/cobaltite-semantics/src/source_units.rs",
    "crates/cobaltite-rules/unspecified/calls.toml",
    "crates/cobaltite-rules/src/unspecified.rs",
    "apps/cobaltite-cli/src/run.rs",
    "apps/cobaltite-cli/src/unspecified.rs",
    "docs/using/other-results.md",
    "docs/zh/using/other-results.md",
    "apps/cobaltite-cli/tests/three_ways/messages.tsv",
    "apps/cobaltite-cli/tests/three_ways/differences.tsv",
    "apps/cobaltite-cli/tests/reads/not-lowered.tsv",
    "design/cases/mf-user-functions.tsv",
    "tools/dev/tests-for.tsv",
    "design/interfaces.tsv",
    "design/interfaces.md",
    "docs/using/gui-features.md",
    "docs/using/source-units.md",
    "apps/cobaltite-cli/tests/three_ways/not_yet.tsv",
    "vendor/oracle/src/aq.rs",
    ".claude/skills/task-work/SKILL.md",
]
def insert(path, text):
    if path.endswith(".rs"):
        return "const _T1446_PROBE: u8 = 0;\n" + text
    if path.endswith(".java"):
        return "// T1446 probe\n" + text
    if path.endswith(".kg"):
        return text + "\n*. probe\n"
    if path.endswith(".toml"):
        return text + "\n# probe\n"
    if path.endswith(".md"):
        return text + "\n"
    if path.endswith(".tsv"):
        return text + "\n# probe\n"
    return text + "\n"
def git(*a, check=True):
    return subprocess.run(["git", "-C", WT, *a], capture_output=True, text=True, check=check)
def run(cmd):
    return subprocess.run(cmd, cwd=WT, capture_output=True, text=True)
base = BASE
git("reset", "--hard", base)
print("BASE", base)
for path in PATHS:
    git("reset", "--hard", base)
    full = os.path.join(WT, path)
    if not os.path.exists(full):
        print("MISSING", path); continue
    text = open(full, encoding="utf-8", errors="replace").read()
    with open(full, "w", encoding="utf-8", newline="") as f:
        f.write(insert(path, text))
    git("add", path)
    r = git("commit", "-m", "probe " + path, check=False)
    if r.returncode:
        print("COMMIT-FAIL", path, r.stderr[-200:]); continue
    t = run(["python3", "tools/dev/tests-for.py", BASE])
    c = run(["python3", "tools/dev/precheck.py", "crates", BASE])
    k = run(["python3", "tools/dev/precheck.py", "cases", BASE])
    print("\n=== " + path)
    lines = t.stdout.splitlines()
    cmds = [l for l in lines if l.startswith(("cargo ", "COBALTITE_", "python3 "))]
    print("tests-for exit", t.returncode, "| commands", len(cmds))
    for l in lines:
        if l.startswith(("cargo ", "COBALTITE_", "python3 ")) or "No rule" in l:
            print("  TF: " + l[:340])
        elif l.startswith("    # "):
            print("     why: " + l.strip()[:240])
    print("  crates:", c.stdout.strip().replace("\n", " | ")[:400])
    print("  cases:", k.stdout.strip().replace("\n", " | ")[:300])
git("reset", "--hard", base)
