import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { Page, Spaces } from "../api/knowledge";
import { resolve, slug } from "../markdown";
import { routeTree } from "../routes";
import { workflow } from "./fixture";

const spaces: Spaces = {
  main: "abc",
  recent: [{ path: "docs/zh/a.md", label: "甲", at: 1798728800, place: ["手册"] }],
  spaces: [
    { id: "manual", label: "手册", children: [{ label: "使用", children: [{ label: "甲", path: "docs/zh/a.md" }, { label: "乙", path: "docs/zh/using/b.md" }] }] },
    { id: "design", label: "设计", children: [{ label: "f.tsv", path: "design/cases/f.tsv" }] },
  ],
};
const text = `# 甲
## Part & \`one\`
T0001 T0001-2 T9999 FILES-001 \`T0001\` [乙](using/b.md#x) [out](../../src/a.rs) [web](https://example.com/) [bad](javascript:alert(1)) ![p](http://x/y.png)
<script>alert(1)</script> a<br>b
\`\`\`
T0001
\`\`\`
## Part & \`one\`
end`;
const page: Page = {
  id: "docs/zh/a.md", title: "甲", headline: "甲", lang: "zh", source: "git", at: 1798728800, main: "abc", change: { commit: "abc1234", at: 1798728800, subject: "words" }, dirty: false,
  place: ["手册", "使用"], about: null, text, languages: [{ lang: "en", path: "docs/a.md" }], issues: [{ id: "T0001", title: "文件名", state: "done", category: "done" }],
  pages: ["docs/zh/using/b.md"], rows: { "FILES-001": "design/cases/f.tsv" }, named: [{ path: "docs/zh/using/b.md", label: "乙", line: 3, at: 5 }], named_count: 1,
};
const table: Page = { ...page, id: "design/cases/f.tsv", title: "f.tsv", headline: "f.tsv", text: "id\tsituation\nFILES-001\t<b>x</b>\n", languages: [], place: ["设计"] };

let answers: Record<string, unknown>;
beforeEach(() => {
  Element.prototype.scrollIntoView = () => {};
  answers = { "/api/workflow": workflow, "/api/spaces": spaces, "/api/docs/docs/zh/a.md": page, "/api/docs/docs/a.md": { ...page, id: "docs/a.md", languages: [{ lang: "zh", path: "docs/zh/a.md" }] }, "/api/docs/design/cases/f.tsv": table };
  globalThis.fetch = (async (path: string) => {
    const a = answers[path.split("?")[0]!];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: "没有这一页。" } } as Response;
  }) as typeof fetch;
});
function open(path: string) {
  const router = createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [path] }) });
  render(
    <MantineProvider>
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router as never} />
      </QueryClientProvider>
    </MantineProvider>,
  );
  return router;
}

test("the names of headings and the targets of links are those of GitHub", () => {
  const seen = new Map<string, number>();
  expect(["Part & `one`", "Part & `one`", "兼容性：MF 3.0", "a_b-c"].map((t) => slug(t.replaceAll("`", ""), seen))).toEqual(["part--one", "part--one-1", "兼容性mf-30", "a_b-c"]);
  expect(resolve("docs/zh/a.md", "../using/./b.md")).toBe("docs/using/b.md");
  expect(resolve("docs/a.md", "../../x.md")).toBeNull();
});

test("a page: its place in the tree, its links, its headings", async () => {
  open("/pages/docs/zh/a.md");
  expect(await screen.findByRole("heading", { name: "甲", level: 1 })).toBeTruthy();
  expect(screen.getAllByRole("heading", { level: 1 })).toHaveLength(1);
  const body = document.querySelector<HTMLElement>(".article")!;
  const links = [...body.querySelectorAll("a")].map((a) => [a.textContent, a.getAttribute("href")]);
  expect(links).toEqual([
    ["T0001", "/issue/T0001"],
    ["T0001-2", "/task/T0001-2"],
    ["FILES-001", "/pages/design/cases/f.tsv#FILES-001"],
    ["T0001", "/issue/T0001"],
    ["乙", "/pages/docs/zh/using/b.md#x"],
    ["web", "https://example.com/"],
  ]);
  expect(body.querySelector("script, img")).toBeNull();
  const tree = screen.getByRole("navigation", { name: "页面" });
  await waitFor(() => expect(within(tree).getByRole("link", { name: "甲" }).getAttribute("aria-current")).toBe("page"));
  expect(within(tree).queryByText("f.tsv")).toBeNull();
  const contents = await screen.findByRole("navigation", { name: "目录" });
  expect([...contents.querySelectorAll("a")].map((a) => a.getAttribute("href"))).toEqual(["#part--one", "#part--one-1"]);
  expect(document.getElementById("part--one-1")).toBeTruthy();
});

test("the English doc stands at the place of the Chinese one, and leads back to it", async () => {
  open("/pages/docs/a.md");
  const tree = await screen.findByRole("navigation", { name: "页面" });
  await waitFor(() => expect(within(tree).getByRole("link", { name: "甲" }).className).toBe("on"));
  expect(screen.getByRole("link", { name: "中文" }).getAttribute("href")).toBe("/pages/docs/zh/a.md");
});

test("a table of cases has its rows with their ids, as text", async () => {
  open("/pages/design/cases/f.tsv");
  expect(await screen.findByText("<b>x</b>")).toBeTruthy();
  expect(document.getElementById("FILES-001")?.tagName).toBe("TR");
});

test("editing is not possible before the switch and says why", async () => {
  open("/pages/docs/zh/a.md");
  const button = await screen.findByRole("button", { name: "编辑" });
  expect(button.getAttribute("aria-disabled")).toBe("true");
  fireEvent.mouseEnter(button);
  expect((await screen.findByRole("tooltip")).textContent).toContain("切换之后");
});

test("without a page the last changes are shown; an unknown one says so", async () => {
  open("/pages");
  expect((await screen.findAllByRole("link", { name: "甲" })).length).toBeGreaterThan(0);
  open("/pages/docs/none.md");
  expect((await screen.findByRole("alert")).textContent).toBe("没有这一页。");
});
