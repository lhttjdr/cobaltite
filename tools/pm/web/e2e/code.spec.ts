import { expect, test } from "@playwright/test";
import { readdirSync, readFileSync, statSync } from "node:fs";

// One after the other, on the trial data of dev/trial.py. No WebSocket there: the language service is down.
test.describe.configure({ mode: "serial" });

const CODE_MAIN = "4ce95ca0f60a612891d089ccd7ae799bed5e26c8";
const CODE_WORK = "9a1b2c3d4e5f60718293a4b5c6d7e8f901234567";

async function openPayroll(page: import("@playwright/test").Page) {
  await page.goto("/code");
  await page.getByRole("button", { name: "展开 src" }).click();
  await page.getByRole("button", { name: "payroll.cbl", exact: true }).click();
  await expect(page.locator(".monaco-editor")).toBeVisible();
}

test("code_opens_with_tree: menu and route, place main, tree root, no editor chunk yet", async ({ page }) => {
  const requested: string[] = [];
  page.on("request", (request) => requested.push(request.url()));
  await page.goto("/code");
  await expect(page.getByRole("link", { name: "代码" })).toBeVisible();
  await expect(page.getByLabel("位置")).toHaveValue("main");
  await expect(page.getByRole("button", { name: "展开 src" })).toBeVisible();
  await expect(page.getByText("在左边选一个文件")).toBeVisible();
  expect(requested.some((url) => /\/assets\/editor-/.test(url))).toBe(false);
  await expect(page.locator(".monaco-editor")).toHaveCount(0);
});

test("bundle_is_lazy: the Monaco chunk is separate and loaded only on the first file", async ({ page }) => {
  const assets = readdirSync("dist/assets");
  const editors = assets.filter((name) => /^editor-.*\.js$/.test(name) && !name.startsWith("editor.worker"));
  expect(editors.length).toBeGreaterThan(0);
  const editor = editors.map((name) => ({ name, size: statSync(`dist/assets/${name}`).size })).sort((a, b) => b.size - a.size)[0]!;
  expect(editor.size).toBeGreaterThan(3_000_000);
  const workers = assets.filter((name) => /^editor\.worker-.*\.js$/.test(name));
  expect(workers.length).toBe(1);
  expect(assets.filter((name) => /(ts|css|html|json)\.worker-/.test(name))).toHaveLength(0);
  const entry = assets.filter((name) => /^index-.*\.js$/.test(name) && statSync(`dist/assets/${name}`).size > 100_000);
  expect(entry.length).toBeGreaterThan(0);
  for (const name of entry) expect(readFileSync(`dist/assets/${name}`, "utf8")).not.toContain("MonacoEnvironment");
  const pages = assets.filter((name) => /^page-.*\.js$/.test(name));
  expect(pages.length).toBeGreaterThan(0);
  for (const name of pages) {
    expect(statSync(`dist/assets/${name}`).size).toBeLessThan(200_000);
    expect(readFileSync(`dist/assets/${name}`, "utf8")).not.toContain("MonacoEnvironment");
  }

  const requested: string[] = [];
  page.on("request", (request) => requested.push(request.url()));
  await page.goto("/code");
  await expect(page.getByRole("button", { name: "展开 src" })).toBeVisible();
  expect(requested.filter((url) => /\/assets\/editor-/.test(url))).toHaveLength(0);
  await page.getByRole("button", { name: "展开 src" }).click();
  await page.getByRole("button", { name: "payroll.cbl", exact: true }).click();
  await expect(page.locator(".monaco-editor")).toBeVisible();
  const loaded = requested.filter((url) => new RegExp(`/assets/${editor.name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`).test(url));
  expect(loaded.length).toBe(1);
  // Another file keeps the loaded chunk: still one request (C58).
  await page.getByRole("button", { name: "cut.cbl", exact: true }).click();
  await expect(page.locator(".monaco-editor")).toBeVisible();
  await expect(page.getByText("文件太大，只显示前 2000 行（共 2500 行）；语言服务没有连接。")).toBeVisible();
  expect(requested.filter((url) => new RegExp(`/assets/${editor.name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`).test(url)).length).toBe(1);
});

test("open_cobol: address, where, read-only editor, theme follows the colour scheme", async ({ page }) => {
  await openPayroll(page);
  expect(page.url()).toContain("path=src%2Fpayroll.cbl");
  expect(page.url()).toContain("place=main");
  await expect(page.getByText("main 里的文件（磁盘上的内容）")).toBeVisible();
  const textarea = page.locator('.monaco-editor [role="textbox"]').first();
  await expect(textarea).toHaveAttribute("aria-label", "src/payroll.cbl");
  await expect(page.locator(".monaco-editor .view-lines")).toContainText("DISPLAY");
  await page.locator(".monaco-editor").click();
  await page.keyboard.type("XXX");
  await expect(page.locator(".monaco-editor .view-lines")).not.toContainText("XXX");
  await expect(page.locator(".monaco-editor")).toHaveClass(/vs\b/);
  await page.getByRole("button", { name: "换成深色" }).click();
  await expect(page.locator(".monaco-editor")).toHaveClass(/vs-dark/);
});

test("line_highlight: the given line is marked", async ({ page }) => {
  await page.goto("/code?path=src%2Fpayroll.cbl&line=5");
  await expect(page.locator(".monaco-editor")).toBeVisible();
  await expect(page.locator(".code-line-on").first()).toBeVisible();
});

test("masked_and_big: the notes and no socket", async ({ page }) => {
  await page.goto("/code?path=src%2Fmasked.cbl");
  await expect(page.getByText("文件里有不能显示的词（已遮住）；语言服务和诊断不显示。")).toBeVisible();
  await expect(page.locator(".monaco-editor")).toBeVisible();
  await page.goto("/code?path=src%2Fcut.cbl");
  await expect(page.getByText("文件太大，只显示前 2000 行（共 2500 行）；语言服务没有连接。")).toBeVisible();
});

test("switch_place: a worktree and its issue", async ({ page }) => {
  await page.goto("/code");
  await page.getByLabel("位置").selectOption("t0001");
  await expect(page).toHaveURL(/place=t0001/);
  await page.getByRole("button", { name: "展开 src" }).click();
  await page.getByRole("button", { name: "payroll.cbl", exact: true }).click();
  await expect(page.locator(".monaco-editor")).toBeVisible();
  await expect(page.getByText("工作树里的文件（磁盘上的内容）")).toBeVisible();
  await expect(page.getByRole("link", { name: "T0001" })).toBeVisible();
});

test("diff: equal commits, list, Monaco diff, unified fallback", async ({ page }) => {
  await page.goto("/code?view=diff&place=main");
  await expect(page.getByText("两个提交相同，没有差异。")).toBeVisible();
  await expect(page.getByLabel("从")).toHaveValue(CODE_MAIN);
  await expect(page.getByLabel("到")).toHaveValue(CODE_MAIN);
  await expect(page.locator("#code-refs option")).toHaveCount(2);
  await page.getByLabel("到").fill(CODE_WORK);
  await expect(page.getByRole("button", { name: /src\/payroll\.cbl/ })).toBeVisible();
  await page.getByRole("button", { name: /src\/payroll\.cbl/ }).click();
  await expect(page.locator(".monaco-diff-editor")).toBeVisible();
  await expect(page.locator(".monaco-diff-editor")).toContainText("OLD");
  await expect(page.locator(".monaco-diff-editor")).toContainText("HELLO");
  await page.getByRole("button", { name: /src\/cut\.cbl/ }).click();
  await expect(page.getByText("差异太大，只显示前 512 KB。")).toBeVisible();
  await expect(page.locator(".monaco-editor")).toBeVisible();
});

test("graph: no language service in the trial, and the banner", async ({ page }) => {
  await openPayroll(page);
  await page.getByRole("button", { name: "流程图和数据流" }).click();
  await expect(page.getByText("流程图需要语言服务列出程序（cobaltite-lsp 没有连接）。")).toBeVisible();
  await expect(page.getByText("语言服务没有连接：连接失败")).toBeVisible();
});

test("comment: a line comment on the issue page", async ({ page }) => {
  await page.goto("/code?path=src%2Fpayroll.cbl&line=5&of=T0003");
  await expect(page.locator(".monaco-editor")).toBeVisible();
  await expect(page.getByText("第 5 行")).toBeVisible();
  await page.getByRole("button", { name: "评论这一行" }).click();
  await expect(page.getByText("评论 src/payroll.cbl:5")).toBeVisible();
  const editorBox = (await page.locator(".code-editor").boundingBox())!;
  const composerBox = (await page.locator(".composer").boundingBox())!;
  expect(composerBox.y).toBeGreaterThanOrEqual(editorBox.y + editorBox.height - 1);
  await page.getByLabel("评论 src/payroll.cbl:5").fill("please check line five");
  await page.getByRole("button", { name: "发送" }).click();
  await page.getByRole("link", { name: "在 T0003 的评论里" }).click();
  await expect(page).toHaveURL(/\/issue\/T0003/);
  await page.getByRole("tab", { name: /评论 1/ }).click();
  await expect(page.locator("main")).toContainText("src/payroll.cbl:5");
  await expect(page.locator("main")).toContainText("please check line five");
});
