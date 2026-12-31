import { expect, type Page, test } from "@playwright/test";

// One after the other, on the same data: what one test changed the next one finds.
test.describe.configure({ mode: "serial" });

const cell = (page: Page, issue: string, column: string) => page.getByRole("region", { name: issue }).getByRole("group", { name: column });
const card = (page: Page, id: string) => page.locator(`a.card[href="/task/${id}"]`);
const dialog = (page: Page) => page.getByRole("dialog");
const button = (page: Page, name: string) => dialog(page).getByRole("button", { name, exact: true });

test("a card is dragged where a transition leads, with its dialog", async ({ page }) => {
  await page.goto("/board");
  await card(page, "T0001-2").dragTo(cell(page, "T0001", "完成"));
  await button(page, "通过").click();
  await expect(cell(page, "T0001", "完成")).toContainText("T0001-2");
  await expect(dialog(page)).toHaveCount(0);
});

test("where no transition leads the card stays, and the words say why", async ({ page }) => {
  await page.goto("/board");
  await card(page, "T0001-3").dragTo(cell(page, "T0001", "完成"));
  await expect(dialog(page)).toContainText("工作流不允许：待办 → 完成");
  await button(page, "关闭").click();
  await expect(cell(page, "T0001", "待办")).toContainText("T0001-3");
});

test("a card cannot be dropped in the lane of another issue", async ({ page }) => {
  await page.goto("/board");
  await card(page, "T0001-3").dragTo(cell(page, "T0002", "进行中"));
  await expect(dialog(page)).toHaveCount(0);
  await expect(cell(page, "T0001", "待办")).toContainText("T0001-3");
});

test("who begins a task names a free user", async ({ page }) => {
  await page.goto("/board");
  await card(page, "T0001-3").dragTo(cell(page, "T0001", "进行中"));
  await dialog(page).getByPlaceholder("选一个成员").click();
  await expect(page.getByRole("option", { name: "运行时工程师乙" })).toHaveAttribute("data-combobox-disabled", "true");
  await page.getByRole("option", { name: "运行时工程师甲" }).click();
  await button(page, "开始").click();
  await expect(cell(page, "T0001", "进行中")).toContainText("运行时工程师甲");
});

test("the menu of a task has the same transitions; one which a rule stops is grey and says why", async ({ page }) => {
  await page.goto("/task/T0001-4");
  await page.getByRole("button", { name: "状态：待办" }).click();
  const begin = page.getByRole("menuitem", { name: /开始 → 进行中/ });
  await expect(begin).toBeDisabled();
  await expect(begin).toContainText("现在不行：前面的任务还没有完成");
});

test("a reason is asked for, and stands in the history", async ({ page }) => {
  await page.goto("/task/T0002-3");
  await page.getByRole("button", { name: "状态：进行中" }).click();
  await page.getByRole("menuitem", { name: /退回待办/ }).click();
  await button(page, "退回待办").click();
  await expect(dialog(page)).toBeVisible();
  await dialog(page).getByLabel("原因").fill("先等 T0001");
  await button(page, "退回待办").click();
  await expect(page.getByRole("button", { name: "状态：待办" })).toBeVisible();
  await expect(page.getByText("先等 T0001")).toBeVisible();
});

test("a comment stands at once in the list, as the user's", async ({ page }) => {
  await page.goto("/issue/T0001");
  await page.getByRole("tab", { name: /评论/ }).click();
  await page.getByLabel("写评论").fill("手册也要改");
  await page.getByRole("button", { name: "发送" }).click();
  await expect(page.locator(".of-user")).toContainText("手册也要改");
  await expect(page.getByLabel("写评论")).toHaveValue("");
});

test("an issue is dragged into the running sprint, whose goal stands: with a reason", async ({ page }) => {
  await page.goto("/backlog");
  const sprint = page.getByRole("region", { name: /^Sprint/ }).first();
  await page.locator('[data-issue="T0003"]').dragTo(sprint);
  await dialog(page).getByLabel("原因").fill("更急");
  await button(page, "移动").click();
  await expect(sprint).toContainText("T0003");
});

test("the next sprint: goal, an issue by the menu, no start while one runs", async ({ page }) => {
  await page.goto("/backlog");
  const next = page.getByRole("region", { name: /^Sprint/ }).nth(1);
  await next.getByRole("button", { name: "写目标" }).click();
  await dialog(page).getByLabel("目标").fill("索引文件");
  await button(page, "保存").click();
  await expect(next).toContainText("目标：索引文件");
  await page.getByRole("button", { name: "移动 T0003" }).click();
  await page.getByRole("menuitem").first().click();
  await dialog(page).getByLabel("原因").fill("明天做");
  await button(page, "移动").click();
  await expect(next).toContainText("T0003");
  await expect(next.getByRole("button", { name: "开始 Sprint" })).toBeDisabled();
});

test("a sprint is ended with its result, then the next one begins", async ({ page }) => {
  await page.goto("/board");
  await page.getByRole("button", { name: "结束 Sprint" }).click();
  await dialog(page).getByRole("radio", { name: "达到了" }).check();
  await button(page, "结束").click();
  await expect(page.getByRole("heading", { name: "Sprint 看板" })).toBeVisible();
  await page.goto("/backlog");
  await page.getByRole("button", { name: "开始 Sprint" }).click();
  await button(page, "开始").click();
  await expect(dialog(page)).toHaveCount(0);
  await page.goto("/board");
  await expect(page.getByRole("region", { name: "T0003" })).toBeVisible();
});

test("what the server refuses stands in the dialog, which stays open", async ({ page }) => {
  await page.goto("/task/T0001-3");
  await page.route("**/move", (r) => r.fulfill({ status: 409, json: { message: "T0001-3 was changed by pm.", details: ["Read it again."] } }));
  await page.getByRole("button", { name: "状态：进行中" }).click();
  await page.getByRole("menuitem", { name: /提交评审/ }).click();
  await dialog(page).getByLabel("要点").fill("做完了");
  await button(page, "提交评审").click();
  await expect(dialog(page).getByRole("alert")).toContainText("Read it again.");
});
