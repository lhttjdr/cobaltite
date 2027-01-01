import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { FileText, Target } from "../api/links";
import { forget } from "../api/resolve";
import { linesOf, partsOf } from "../file";
import { meant } from "../links";
import { routeTree } from "../routes";
import { delivery, workflow } from "./fixture";

const file = (path: string, more: string): Target => ({ kind: "file", to: `/file?path=${encodeURIComponent(path)}${more}`, label: path, path, line: null, last_line: null, rev: null, where: "main" });
const at = (path: string, more: string, patch: Partial<Extract<Target, { kind: "file" }>>): Target => ({ ...(file(path, more) as Extract<Target, { kind: "file" }>), ...patch });
const COMMIT = "4ce95ca0f60a612891d089ccd7ae799bed5e26c8";
const TARGETS: Record<string, Target[]> = {
  T0003: [{ kind: "issue", to: "/issue/T0003", label: "T0003", id: "T0003", title: "已做完", state: "done", category: "done" }],
  "T0001-2": [{ kind: "task", to: "/task/T0001-2", label: "T0001-2", id: "T0001-2", title: "文件名", state: "doing", category: "doing" }],
  "unit.log": [file(".claude/ledger/selfcheck/T0001-logs/unit.log", "")],
  "x.cbl": [file("x.cbl", "")],
  "src/payroll.cbl:42": [at("src/payroll.cbl", "&line=42", { line: 42 })],
  "b.pco": [at("logs/b.pco", "", { where: "log" })],
  "c.copy": [at("c.copy", "", { to: "/file?path=c.copy&tree=koopa-rs-t0001", where: "worktree" })],
  "d.cobol:9": [at("d.cobol", "&line=9&rev=0123456789", { to: "/file?path=d.cobol&rev=0123456789&of=T0001&line=9", line: 9, rev: "0123456789", where: "branch" })],
  "e.cob": [at("reference/manual/e.cob", "", { where: "reference" })],
  "interp/src/files.rs:128": [file("crates/cobaltite-interp/src/files.rs", "&line=128")],
  "lib.rs": [file("crates/a/src/lib.rs", ""), file("crates/b/src/lib.rs", "")],
  "4ce95ca0f6": [{ kind: "commit", to: `/commit/${COMMIT}`, label: "4ce95ca0f6", id: COMMIT, subject: "Guide", at: 1798728275 }],
  "FILES-1460": [{ kind: "row", to: "/pages/design/cases/files.tsv#FILES-1460", label: "FILES-1460", id: "FILES-1460", path: "design/cases/files.tsv" }],
};
const lines = Array.from({ length: 200 }, (_, n) => `line ${n + 1}`).join("\n");
const source: FileText = {
  path: "crates/cobaltite-interp/src/files.rs", where: "main", rev: null, commit: "a", size: 9, lines: 200, from: 1, to: 200, text: lines, more: false, binary: false, masked: false, page: null,
  change: { commit: COMMIT, at: 1798728275, subject: "Guide" }, note: null,
};

let asked: URL[];
let gone: boolean;
beforeEach(() => {
  asked = [];
  gone = false;
  forget();
  Element.prototype.scrollIntoView = () => {};
  const text = "See `interp/src/files.rs:128`, unit.log and lib.rs; T0003, T0001-2, FILES-1460 at 4ce95ca0f6. Also `src/payroll.cbl:42`, x.cbl, b.pco, c.copy, d.cobol:9 and e.cob, not deadbeef99. [the page](../design/gone.md)\n\n```\nT0003\n```";
  const issue = { ...delivery, id: "T0001", sections: [{ name: "Brief", version: 1, text }] };
  globalThis.fetch = (async (path: string) => {
    const url = new URL(path, "http://x");
    asked.push(url);
    const answers: Record<string, unknown> = {
      "/api/workflow": workflow,
      "/api/issues/T0001": issue,
      "/api/people": { head: { change: 1, mode: "service", read_at: 1, workflow: 1, workflow_fault: null, notices: [] }, people: [], roles: [], epics: [] },
      "/api/file": gone ? null : source,
      "/api/resolve": { words: Object.fromEntries(url.searchParams.getAll("w").map((w) => [w, TARGETS[w] ?? []])) },
    };
    const a = answers[url.pathname];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: "没有 a.md。" } } as Response;
  }) as typeof fetch;
});

function open(path: string) {
  const router = createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [path] }) });
  render(
    <MantineProvider env="test">
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router as never} />
      </QueryClientProvider>
    </MantineProvider>,
  );
}

test("what a text names is a link, also in inline code; what names nothing and fenced code stay as they are", async () => {
  open("/issue/T0001");
  const href = async (name: string) => (await screen.findByRole("link", { name })).getAttribute("href");
  expect(await href("interp/src/files.rs:128")).toBe("/file?path=crates%2Fcobaltite-interp%2Fsrc%2Ffiles.rs&line=128");
  expect(await href("unit.log")).toContain("T0001-logs");
  expect(await href("4ce95ca0f6")).toBe(`/commit/${COMMIT}`);
  expect(await href("FILES-1460")).toBe("/pages/design/cases/files.tsv#FILES-1460");
  expect(screen.getByRole("link", { name: "T0001-2", description: "文件名（进行中）" })).toBeTruthy();
  const code = async (name: string) => new URL((await href(name)) ?? "", "http://x");
  const payroll = await code("src/payroll.cbl:42");
  expect([payroll.pathname, payroll.searchParams.get("path"), payroll.searchParams.get("line"), payroll.searchParams.get("place")]).toEqual(["/code", "src/payroll.cbl", "42", "main"]);
  expect((await code("x.cbl")).pathname).toBe("/code");
  expect(((await href("b.pco")) ?? "").startsWith("/file?")).toBe(true);
  expect(((await href("e.cob")) ?? "").startsWith("/file?")).toBe(true);
  expect((await code("c.copy")).searchParams.get("place")).toBe("koopa-rs-t0001");
  const branch = await code("d.cobol:9");
  expect([branch.pathname, branch.searchParams.get("rev"), branch.searchParams.get("place"), branch.searchParams.get("of"), branch.searchParams.get("line")]).toEqual(["/code", "0123456789", null, "T0001", "9"]);
  for (const name of ["deadbeef99", "the page"]) expect(screen.queryByRole("link", { name })).toBeNull();
  expect(document.querySelector("pre a")).toBeNull();
});

test("the words of a page are asked for together, with the issue in which they stand", async () => {
  open("/issue/T0001");
  await screen.findByRole("link", { name: "unit.log" });
  const questions = asked.filter((u) => u.pathname === "/api/resolve");
  expect(questions).toHaveLength(1);
  expect(questions[0]!.searchParams.get("of")).toBe("T0001");
  expect(questions[0]!.searchParams.getAll("w")).toContain("x.cbl");
});

test("several files of one name are offered", async () => {
  open("/issue/T0001");
  fireEvent.click(await screen.findByRole("button", { name: "lib.rs" }));
  const b = await screen.findByRole("menuitem", { name: /crates\/b\/src\/lib\.rs/, hidden: true });
  expect([b.getAttribute("href"), b.textContent]).toEqual(["/file?path=crates%2Fb%2Fsrc%2Flib.rs", "crates/b/src/lib.rsmain"]);
});

test("the same file on main and in the branch of the issue: each says where it is", async () => {
  const main = file("src/x.rs", "&line=2");
  const own = { ...main, to: "/file?path=src/x.rs&rev=0123456789&line=2", rev: "0123456789", where: "branch" as const };
  TARGETS["lib.rs"] = [own, main];
  open("/issue/T0001");
  fireEvent.click(await screen.findByRole("button", { name: "lib.rs" }));
  const items = await screen.findAllByRole("menuitem", { name: /src\/x\.rs/, hidden: true });
  expect(items.map((i) => i.textContent?.replace(main.label, ""))).toEqual(["事项的分支，提交 0123456789", "main"]);
});

test("of several logs that of the issue is meant", () => {
  const logs = ["T0001", "T0002", "T00011"].map((t) => file(`.claude/ledger/selfcheck/${t}-logs/unit.log`, ""));
  expect([meant(logs, "T0001-3"), meant(logs, "T0009"), meant(logs, "")]).toEqual([[logs[0]], logs, logs]);
});

test("a file is shown with its line numbers, and the named lines are marked", async () => {
  open("/file?path=crates%2Fcobaltite-interp%2Fsrc%2Ffiles.rs&line=128-129");
  await screen.findByText("line 128");
  expect([...document.querySelectorAll(".source .on")].map((e) => e.id)).toEqual(["L128", "L129"]);
  expect(screen.getByRole("link", { name: "4ce95ca0f6" })).toBeTruthy();
  const openLink = screen.getByRole("link", { name: "在代码画面打开" }).getAttribute("href") ?? "";
  const search = new URL(openLink, "http://x");
  expect([search.pathname, search.searchParams.get("place"), search.searchParams.get("path"), search.searchParams.get("line")]).toEqual(["/code", "main", "crates/cobaltite-interp/src/files.rs", "128-129"]);
});

test("the /file head opens the code screen only for files of the repository", async () => {
  source.path = "src/x.cbl";
  source.where = "branch";
  source.rev = "0123456789";
  source.commit = "0123456789012345678901234567890123456789";
  open("/file?path=src%2Fx.cbl&of=T0001");
  const link = await screen.findByRole("link", { name: "在代码画面打开" });
  const search = new URL(link.getAttribute("href") ?? "", "http://x");
  expect([search.pathname, search.searchParams.get("path"), search.searchParams.get("of"), search.searchParams.get("rev"), search.searchParams.get("place")]).toEqual(["/code", "src/x.cbl", "T0001", "0123456789", null]);
});

test("a log or a manual has no button to the code screen", async () => {
  source.path = "logs/a.log";
  source.where = "log";
  source.rev = null;
  open("/file?path=logs%2Fa.log");
  await screen.findByText("line 1");
  expect(screen.queryByRole("link", { name: "在代码画面打开" })).toBeNull();
});

test("a file which is not there says so", async () => {
  gone = true;
  open("/file?path=a.md");
  expect((await screen.findByRole("alert", {}, { timeout: 4000 })).textContent).toBe("没有 a.md。");
});

test("lines and diffs", () => {
  expect([linesOf("120"), linesOf(7), linesOf("5-9"), linesOf("x"), linesOf(undefined)]).toEqual([[120, 120], [7, 7], [5, 9], null, null]);
  const diff = "diff --git a/a.md b/a.md\nindex 1..2\n--- a/a.md\n+++ b/a.md\n@@ -1 +1 @@\n-old\n+new\ndiff --git a/b b/b\ndeleted file mode 100644\n--- a/b\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n";
  expect([...partsOf(diff)]).toEqual([
    ["a.md", "@@ -1 +1 @@\n-old\n+new"],
    ["b", "@@ -1 +0,0 @@\n-x"],
  ]);
});
