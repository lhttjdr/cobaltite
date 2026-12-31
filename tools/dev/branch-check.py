#!/usr/bin/env python3
"""branch-check.py [--into <branch>] [--states <state>,…] [--pairs] [--compile [--machine <id>]] [<branch>…]   which branches in work will not merge

Merges each branch in work with main (or <branch>) in memory, by git merge-tree: no worktree and no branch changes. In work are the branches
which the tasks of the ledger name whose state is one of <states> (doing,running,review,merge-queue). One line for each branch which has something:

  conflict  <branch>  <file>, …            the merge stops there
  together  <branch>  <crate>, …           it merges, but both sides changed Rust of these crates: the result may not compile
  broken    <branch>  <first error>        (--compile) and it does not: cargo check of the merged tree, on a machine of the pool
  unknown   <branch>  no result: <why>     (--compile) the machine failed, not the tree: asked again the next time
  pair      <branch> <branch>  <file>, …   (--pairs) two branches in work which conflict with each other, and not with main in these files

--compile checks only the branches told as `together`, each result once: it is kept by the two commits in ~/.cobaltite/branch-check.json.
Exit 1 if there is a conflict, a broken one or a pair.
"""
import argparse
import json
import re
import subprocess
import sys
import tempfile
from itertools import combinations
from pathlib import Path

HERE = Path(__file__).resolve().parent
KEPT = Path.home() / ".cobaltite/branch-check.json"
CRATE = re.compile(r"((?:crates|apps)/[^/]+)/.*\.rs$")


def git(*args, check=True):
    return subprocess.run(["git", *args], check=check, capture_output=True, text=True, errors="replace")


def merged(ours, theirs):
    """(tree, files in conflict) of a merge which is only thought."""
    r = git("merge-tree", "--write-tree", "--name-only", "--no-messages", ours, theirs, check=False)
    if r.returncode not in (0, 1) or not r.stdout:
        raise RuntimeError(f"git merge-tree {ours} {theirs}: {r.stderr.strip()}")
    tree, *files = r.stdout.splitlines()
    return tree, [f for f in files if f]


def changed(base, tip):
    return set(git("diff", "--name-only", "--no-renames", base, tip).stdout.splitlines())


def together(ours, theirs):
    """The crates whose Rust both sides changed."""
    def crates(files):
        return {m[1].split("/")[1] for f in files if (m := CRATE.match(f))}
    return sorted(crates(ours) & crates(theirs))


def in_work(tasks, states):
    """The branches which the tasks (texts of task files) in one of the states name, each once; and those named which are not there."""
    known = set(git("for-each-ref", "--format=%(refname:short)", "refs/heads/").stdout.split())
    named = {}
    for text in tasks:
        head = dict(re.findall(r"^(\w+):[ \t]*(\S*)", text.split("\n---", 1)[0], re.M))
        if head.get("state") in states and head.get("branch"):
            named[head["branch"]] = None
    return [b for b in named if b in known], [b for b in named if b not in known]


# What a machine says of itself and not of the tree.
OF_MACHINE = re.compile(r"No space left|Cannot allocate memory|out of memory|\(signal: |Killed|pool-run: |Connection (?:closed|reset)|sccache: (?:error|caused)", re.I)
OF_TREE = re.compile(r"(^|: )error\[E\d+\]|error: could not compile|lock file .* needs to be updated|error: failed to (?:parse|load) manifest")


def first_error(output, code):
    """What cargo check says first; None if it compiles, and `no result: …` if the machine failed and not the tree."""
    if code == 0:
        return None
    lines = output.splitlines()
    own = [line for line in lines if not line.startswith("pool-run: ") or "error" in line]
    if machine := next((line for line in own if OF_MACHINE.search(line)), None):
        return f"no result: {machine.strip()}"
    if not OF_TREE.search(output):
        return f"no result: exit {code}, {lines[-1] if lines else 'no output'}"
    return next(line for line in lines if re.search(r"(^|: )error(\[|:)", line)).strip()


def compiles(tree, parents, machine):
    """The first error of cargo check of a merged tree, None if there is none."""
    commit = git("commit-tree", tree, *(x for p in parents for x in ("-p", p)), "-m", "trial merge").stdout.strip()
    # pool-run.sh gives a task folders by the name of its worktree: always the same one, so that it starts from what it built last.
    with tempfile.TemporaryDirectory(dir=Path.home() / ".cobaltite") as folder:
        place = Path(folder) / "koopa-rs-branch-check"
        git("worktree", "add", "--detach", str(place), commit)
        try:
            r = subprocess.run([HERE / "pool-run.sh", machine, place, "cargo check --locked --workspace --tests --message-format=short"], capture_output=True, text=True, errors="replace")
            return first_error(r.stdout + r.stderr, r.returncode)
        finally:
            git("worktree", "remove", "--force", str(place), check=False)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("branches", nargs="*")
    parser.add_argument("--into", default="main")
    parser.add_argument("--states", default="doing,running,review,merge-queue")
    parser.add_argument("--pairs", action="store_true")
    parser.add_argument("--compile", action="store_true")
    parser.add_argument("--machine", default="any")
    o = parser.parse_args()
    into = git("rev-parse", "--verify", f"{o.into}^{{commit}}").stdout.strip()
    branches, gone = o.branches, []
    if not branches:
        ledger = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").stdout.strip()).parent / ".claude/ledger/tasks"
        branches, gone = in_work([p.read_text(errors="replace") for p in sorted(ledger.glob("T*.md"))], o.states.split(","))
    for branch in gone:
        print(f"note: a task names the branch {branch}, which is not there")
    kept = json.loads(KEPT.read_text()) if KEPT.exists() else {}
    red, of, with_main = 0, {}, {}
    for branch in branches:
        tip = git("rev-parse", "--verify", f"{branch}^{{commit}}").stdout.strip()
        base = git("merge-base", into, tip).stdout.strip()
        if base == tip:
            continue
        of[branch] = changed(base, tip)
        tree, files = merged(into, tip)
        with_main[branch] = set(files)
        if files:
            red += 1
            print("conflict", branch, ", ".join(files), sep="\t")
            continue
        crates = together(changed(base, into), of[branch])
        if not crates:
            continue
        print("together", branch, ", ".join(crates), sep="\t", flush=True)
        if o.compile:
            key = f"{into} {tip}"
            if key not in kept:
                error = compiles(tree, (into, tip), o.machine)
                # A run which came to no result is asked again the next time.
                if not (error or "").startswith("no result"):
                    KEPT.parent.mkdir(exist_ok=True)
                    kept[key] = error
                    KEPT.write_text(json.dumps(dict(list(kept.items())[-500:]), indent=0))
            else:
                error = kept[key]
            if (error or "").startswith("no result"):
                print("unknown", branch, error, sep="\t", flush=True)
            elif error:
                red += 1
                print("broken", branch, error, sep="\t", flush=True)
    if o.pairs:
        for a, b in combinations(of, 2):
            if of[a] & of[b]:
                files = [f for f in merged(a, b)[1] if f not in with_main[a] | with_main[b]]
                if files:
                    red += 1
                    print("pair", f"{a} {b}", ", ".join(files), sep="\t")
    print(f"{len(of)} branches with commits of their own, {red} with a conflict or an error")
    sys.exit(bool(red))


if __name__ == "__main__":
    main()
