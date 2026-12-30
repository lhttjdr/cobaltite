#!/usr/bin/env python3
"""Measures what the programs of a file of cases show on the screen with cobc.

    measure.py CASES [NAME...] > RECORD

It needs cobc 3.2 with curses on the PATH, tmux, and Python 3, and nothing else. Each program
is executed in a tmux of its own with 25 lines of 80 columns, which is the terminal. The
format of both files is described in README.md."""

import concurrent.futures
import os
import re
import resource
import subprocess
import sys
import tempfile
import time

LINES, COLUMNS = 25, 80
PLAIN = (7, 0, frozenset())
KEYS = {
    "enter": "Enter", "tab": "Tab", "backtab": "BTab", "left": "Left", "right": "Right", "up": "Up", "down": "Down",
    "home": "Home", "end": "End", "backspace": "BSpace", "delete": "DC", "insert": "IC", "ctrlhome": "C-Home", "ctrlend": "C-End", "ctrlt": "C-t", "esc": "Escape",
    "pgup": "PPage", "pgdn": "NPage",
}


def cases(path):
    out, name, part = [], None, None
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("## "):
            out.append((line[3:].strip(), {}))
        elif line.startswith("@"):
            part, _, rest = line[1:].partition(" ")
            out[-1][1][part] = rest
        elif out and line.strip():
            out[-1][1][part] += "\n" + line
    return out


def source(c):
    text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n"
    if "special" in c:
        text += "ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n" + c["special"] + ".\n"
    text += "DATA DIVISION.\nWORKING-STORAGE SECTION.\n" + c.get("data", "") + "\n"
    if "screen" in c:
        text += "SCREEN SECTION.\n" + c["screen"] + "\n"
    return text + "PROCEDURE DIVISION.\n" + c["code"] + "\nCALL 'C$SLEEP' USING 99.\nSTOP RUN.\n"


def stages(keys):
    """What is typed before each picture: names of keys for tmux, or texts."""
    for stage in keys.split("|") if keys else []:
        out = []
        for m in re.finditer(r"\{([^}]+)\}|([^{]+)", stage.strip(" ")):
            name = (m[1] or "").lower()
            if m[2]:
                out.append(["-l", "--", m[2]])
            elif name == "space":
                out.append(["-l", " "])
            elif re.fullmatch(r"f\d+", name):
                n = int(name[1:])
                out.append(["F%d" % n if n <= 12 else "S-F%d" % (n - 12)])
            else:
                out.append([KEYS[name]])
        yield out


def look_of(codes, look):
    front, back, marks = look
    marks = set(marks)
    i = 0
    codes = [int(c or 0) for c in codes.split(";")]
    while i < len(codes):
        n = codes[i]
        if n == 0:
            (front, back), marks = PLAIN[:2], set()
        elif n in (1, 2, 4, 5, 7):
            marks.add({1: "bold", 2: "dim", 4: "underline", 5: "blink", 7: "reverse"}[n])
        elif 30 <= n <= 37:
            front = n - 30
        elif 40 <= n <= 47:
            back = n - 40
        elif 90 <= n <= 97:
            front = n - 82
        elif 100 <= n <= 107:
            back = n - 92
        elif n == 39:
            front = 7
        elif n == 49:
            back = 0
        elif n in (38, 48) and codes[i + 1] == 5:
            if n == 38:
                front = codes[i + 2]
            else:
                back = codes[i + 2]
            i += 2
        else:
            raise ValueError("SGR %d" % n)
        i += 1
    return front, back, frozenset(marks)


# The numbers of colours in COBOL for those of terminals.
COLOURS = [0, 4, 2, 6, 1, 5, 3, 7]


def picture(text, cursor):
    """The text of the lines, and then all runs which do not look as usual."""
    rows, looks = [], []
    look = PLAIN
    for y, line in enumerate(text.split("\n")[:LINES]):
        row, at = "", 0
        runs = []
        for m in re.finditer(r"\x1b\[([0-9;]*)m|([^\x1b]+)", line):
            if m[2] is None:
                look = look_of(m[1], look)
                continue
            if runs and runs[-1][2] == look:
                runs[-1][1] = at + len(m[2])
            else:
                runs.append([at, at + len(m[2]), look])
            row += m[2]
            at += len(m[2])
        rows.append(row.rstrip())
        for start, end, (f, b, marks) in runs:
            if (f, b, marks) != PLAIN:
                colour = lambda n: str(COLOURS[n % 8] + n // 8 * 8)
                looks.append("%d,%d-%d: %s on %s%s" % (y + 1, start + 1, end, colour(f), colour(b), "".join(" " + m for m in sorted(marks))))
    while rows and not rows[-1]:
        rows.pop()
    return ["cursor %s" % cursor] + ["|" + r for r in rows] + looks


class Terminal:
    def __init__(self, folder, command):
        self.socket = os.path.join(folder, "tmux")
        self.folder = folder
        options = os.path.join(folder, "conf")
        with open(options, "w") as f:
            f.write("set -g status off\nset -g escape-time 0\nset -g default-terminal tmux-256color\nset -g remain-on-exit on\n")
        self.tmux("-f", options, "new-session", "-d", "-x", str(COLUMNS), "-y", str(LINES), "cat")
        self.tmux("pipe-pane", "-O", "cat > %s/raw" % folder)
        self.tmux("respawn-pane", "-k", command)

    def tmux(self, *args):
        return subprocess.run(["tmux", "-S", self.socket, *args], capture_output=True, text=True, timeout=20, check=True).stdout

    def state(self):
        cursor = self.tmux("display-message", "-p", "#{e|+|:#{cursor_y},1},#{e|+|:#{cursor_x},1}#{?cursor_flag,, hidden}#{?pane_dead, ended,}").strip()
        return cursor, self.tmux("capture-pane", "-p", "-e", "-N")

    def settled(self, least):
        """What is there once it does not change any more."""
        time.sleep(least)
        before, since = self.state(), time.time()
        end = time.time() + 20
        while time.time() < end:
            time.sleep(0.05)
            now = self.state()
            if now != before:
                before, since = now, time.time()
            elif time.time() - since > 0.3:
                break
        return before

    def started(self):
        """Waits until the program uses the screen, or has ended."""
        end = time.time() + 30
        while time.time() < end and self.tmux("display-message", "-p", "#{alternate_on}#{pane_dead}").strip() in ("0", "00"):
            time.sleep(0.05)

    def bells(self):
        with open(self.folder + "/raw", "rb") as f:
            return f.read().count(b"\x07")

    def close(self):
        self.tmux("kill-server")


def measure(case, flags):
    name, c = case
    with tempfile.TemporaryDirectory() as folder:
        with open(folder + "/T.cob", "w", encoding="utf-8") as f:
            f.write(source(c))
        command = ["cobc", "-x", "-free", *flags, *c.get("flags", "").split(), "-o", folder + "/T", folder + "/T.cob"]
        done = subprocess.run(command, capture_output=True, text=True, timeout=120)
        out = ["## " + name]
        if done.returncode:
            errors = re.findall(r": error: (.*)", done.stderr)
            return out + ["refused: " + (errors or [done.stderr.strip()])[0]]
        # At the end it waits, as the terminal is as before when it ends.
        settings = "LC_ALL=C.UTF-8 COB_EXIT_WAIT=0 " + c.get("env", "")
        terminal = Terminal(folder, "ulimit -f 100000; cd %s; env %s timeout --foreground 60 ./T 2>errors" % (folder, settings))
        try:
            terminal.started()
            seen = 0
            for i, keys in enumerate([None, *stages(c.get("keys", ""))]):
                for k in keys or []:
                    terminal.tmux("send-keys", *k)
                wait = float(c.get("wait", "0")) if i == 1 or keys is None and "keys" not in c else 0
                cursor, text = terminal.settled(0.5 if i == 0 else 0.1 + wait)
                bells = terminal.bells()
                out.append("--- %d%s" % (i, " bell %d" % (bells - seen) if bells > seen else ""))
                seen = bells
                out += picture(text, cursor)
        finally:
            terminal.close()
        with open(folder + "/errors", "rb") as f:
            text = f.read().decode("utf-8", "replace")
        # That is how it was stopped here.
        text = text.split("\nhangup (signal)")[0].rstrip("\n")
        if text:
            out += ["---"] + [">" + l for l in text.rstrip("\n").split("\n")]
        return out


def main():
    resource.setrlimit(resource.RLIMIT_FSIZE, (1 << 30, 1 << 30))
    wanted = sys.argv[2:]
    chosen = [c for c in cases(sys.argv[1]) if not wanted or c[0] in wanted]
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        for lines in pool.map(lambda c: measure(c, os.environ.get("COBC_FLAGS", "").split()), chosen):
            print("\n".join(lines), flush=True)


if __name__ == "__main__":
    main()
