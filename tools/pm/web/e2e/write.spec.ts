import { expect, type Page, test } from "@playwright/test";

// One after the other, on the same data: what one test changed the next one finds.
test.describe.configure({ mode: "serial" });

const cell = (page: Page, issue: string, column: string) => page.getByRole("region", { name: issue }).getByRole("group", { name: column });
const card = (page: Page, id: string) => page.locator(".card", { has: page.locator(`a[href="/task/${id}"]`) });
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
  await expect(page.getByRole("option", { name: "运行时工程师乙 · 运行时工程师" })).toHaveAttribute("data-combobox-disabled", "true");
  await expect(page.getByRole("option", { name: "运行时工程师甲 · 运行时工程师" }).locator(".role-badge")).toHaveText("运行时工程师");
  await page.getByRole("option", { name: "运行时工程师甲 · 运行时工程师" }).click();
  await button(page, "开始").click();
  await expect(cell(page, "T0001", "进行中")).toContainText("运行时工程师甲");
});

// C12, C22 (DESIGN 9.15): the badge on a card, in a 交给谁 option and on a member row; in a narrow card it wraps inside the card.
test("a member carries the role badge on a card and on a member row, and a narrow card wraps it inside", async ({ page }) => {
  await page.goto("/board");
  const mine = card(page, "T0001-3");
  await expect(mine.locator(".member-name a")).toHaveText("运行时工程师甲");
  await expect(mine.locator(".role-badge")).toHaveText("运行时工程师");
  await page.setViewportSize({ width: 720, height: 1000 });
  const box = await mine.boundingBox();
  const name = await mine.locator(".member-name a").boundingBox();
  const badge = await mine.locator(".role-badge").boundingBox();
  expect(box && name && badge).toBeTruthy();
  expect(badge!.y).toBeGreaterThanOrEqual(name!.y + name!.height - 1);
  expect(badge!.x).toBeGreaterThanOrEqual(box!.x - 1);
  expect(badge!.x + badge!.width).toBeLessThanOrEqual(box!.x + box!.width + 1);
  await page.setViewportSize({ width: 1440, height: 1000 });

  await page.goto("/people");
  await expect(page.getByRole("listitem", { name: "运行时工程师甲" }).locator(".role-badge")).toHaveText("运行时工程师");
  await expect(page.getByRole("group", { name: "角色图例" }).getByRole("link", { name: "运行时工程师" }).locator(".role-badge")).toBeVisible();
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

test("受阻 from the menu of a card: with a reason and for what it waits; taken away on the page of the task", async ({ page }) => {
  await page.goto("/board");
  await page.getByRole("button", { name: "T0002-3 的菜单" }).click();
  await page.getByRole("menuitem", { name: "标记受阻" }).click();
  await button(page, "标记").click();
  await expect(dialog(page)).toBeVisible();
  await dialog(page).getByLabel("原因").fill("先定共用的表");
  await dialog(page).getByLabel("等什么").fill("T0001");
  await button(page, "标记").click();
  await expect(card(page, "T0002-3")).toContainText("受阻 等 T0001，先定共用的表");
  await expect(card(page, "T0002-4")).not.toContainText("受阻");
  await card(page, "T0002-3").getByRole("link").click();
  await page.getByRole("button", { name: "解除受阻" }).click();
  await button(page, "解除").click();
  await expect(page.getByRole("button", { name: "标记受阻" })).toBeVisible();
});

test("受阻 of an issue stands at its open tasks, and is taken away at the issue", async ({ page }) => {
  await page.goto("/issue/T0002");
  await page.getByRole("button", { name: "标记受阻" }).click();
  await dialog(page).getByLabel("原因").fill("等机器");
  await button(page, "标记").click();
  await expect(page.locator(".blocked")).toContainText("等机器");
  await page.goto("/board");
  await expect(card(page, "T0002-4")).toContainText("受阻");
  await expect(card(page, "T0002-1")).not.toContainText("受阻");
  await page.getByRole("button", { name: "T0002-4 的菜单" }).click();
  await page.getByRole("menuitem", { name: "解除受阻" }).click();
  await expect(dialog(page)).toContainText("解除受阻：T0002");
  await button(page, "解除").click();
  await expect(page.getByRole("region", { name: "T0002" })).not.toContainText("受阻");
});

test("a task which was changed meanwhile is not moved: what is there now is said, and the same can be done again", async ({ page, context }) => {
  await page.goto("/task/T0001-3");
  await page.getByRole("button", { name: "状态：进行中" }).click();
  await page.getByRole("menuitem", { name: /退回待办/ }).click();
  await dialog(page).getByLabel("原因").fill("换人");
  const other = await context.newPage();
  await other.goto("/task/T0001-3");
  await other.getByRole("button", { name: "标记受阻" }).click();
  await dialog(other).getByLabel("原因").fill("等回答");
  await button(other, "标记").click();
  await expect(other.locator(".blocked")).toContainText("等回答");
  await other.getByRole("button", { name: "解除受阻" }).click();
  await button(other, "解除").click();
  await expect(other.getByRole("button", { name: "标记受阻" })).toBeVisible();
  await button(page, "退回待办").click();
  await expect(dialog(page).getByRole("alert")).toContainText("刚才被改过");
  await expect(dialog(page).getByRole("alert")).toContainText("现在是：进行中");
  await button(page, "取消").click();
});

test("the goal of a sprint which somebody else wrote meanwhile is shown before mine goes over it", async ({ page, context }) => {
  const write = async (p: Page, words: string) => {
    await p.getByRole("region", { name: /^Sprint/ }).nth(1).getByRole("button", { name: /目标/ }).click();
    await dialog(p).getByLabel("目标").fill(words);
  };
  const other = await context.newPage();
  await page.goto("/backlog");
  await other.goto("/backlog");
  await write(page, "我的目标");
  await write(other, "别人的目标");
  await button(other, "保存").click();
  await expect(other.getByText(/目标：别人的目标/)).toBeVisible();
  await button(page, "保存").click();
  await expect(dialog(page).getByRole("alert")).toContainText("现在的目标：别人的目标");
  await button(page, "仍然保存").click();
  await expect(page.getByText(/目标：我的目标/)).toBeVisible();
});

test("what has to be confirmed is ticked first, and goes with the change", async ({ page }) => {
  await page.goto("/task/T0001-3");
  await page.getByRole("button", { name: "状态：进行中" }).click();
  await page.getByRole("menuitem", { name: /提交评审/ }).click();
  await dialog(page).getByLabel("要点").fill("做完了");
  await expect(button(page, "提交评审")).toBeDisabled();
  await dialog(page).getByLabel("整批测试都绿").check();
  await expect(button(page, "提交评审")).toBeDisabled();
  await dialog(page).getByLabel("输出读过").check();
  const sent = page.waitForRequest("**/move");
  await button(page, "提交评审").click();
  expect((await sent).postDataJSON()).toMatchObject({ transition: "submit", confirm: ["full-test-green", "output-read"] });
  await page.getByRole("button", { name: "状态：评审中" }).click();
  await page.getByRole("menuitem", { name: /退回修改/ }).click();
  await dialog(page).getByLabel("原因").fill("再看一遍");
  await button(page, "退回修改").click();
  await expect(page.getByRole("button", { name: "状态：进行中" })).toBeVisible();
});

test("a comment stands at once in the list, as the user's", async ({ page }) => {
  await page.goto("/issue/T0001");
  await page.getByRole("tab", { name: /评论/ }).click();
  await page.getByLabel("写评论").fill("手册也要改");
  await page.getByRole("button", { name: "发送" }).click();
  await expect(page.locator(".of-user")).toContainText("手册也要改");
  await expect(page.getByLabel("写评论")).toHaveValue("");
});

test("@ opens the list of the members; the arrows and Enter choose, and the comment has the name", async ({ page }) => {
  await page.goto("/issue/T0001");
  await page.getByRole("tab", { name: /评论/ }).click();
  const field = page.getByLabel("写评论");
  await field.pressSequentially("请 @runtime");
  await expect(page.getByRole("option")).toHaveCount(3);
  await field.press("ArrowDown");
  await expect(page.getByRole("option", { name: /运行时工程师乙/ })).toHaveAttribute("data-combobox-selected", "true");
  await field.press("Enter");
  await expect(field).toHaveValue("请 @运行时工程师乙 ");
  await expect(page.getByRole("option")).toHaveCount(0);
  await field.pressSequentially("看一下，@java");
  await page.getByRole("option", { name: /Java 工程师甲/ }).click();
  await field.pressSequentially("也看");
  await expect(field).toHaveValue("请 @运行时工程师乙 看一下，@Java 工程师甲 也看");
  await field.pressSequentially(" @");
  await expect(page.getByRole("option").first()).toBeVisible();
  await field.press("Escape");
  await expect(page.getByRole("option")).toHaveCount(0);
  await expect(page.getByRole("tab", { name: /评论/ })).toBeVisible();
  await field.press("Backspace");
  const sent = page.waitForRequest((r) => r.method() === "POST");
  await page.getByRole("button", { name: "发送" }).click();
  expect((await sent).postDataJSON()).toEqual({ text: "请 @runtime-b 看一下，@java-a 也看" });
  await expect(page.locator(".of-user .mention a")).toHaveText(["@运行时工程师乙", "@Java 工程师甲"]);
});

test("a member is added with an id from the name, changed, sent away and brought back, each with a reason", async ({ page }) => {
  await page.goto("/people");
  await page.getByRole("button", { name: "添加成员" }).click();
  await dialog(page).getByLabel("名字").fill("魏澜");
  await expect(dialog(page).getByLabel("编号")).toHaveValue("wei-lan");
  await dialog(page).getByRole("combobox", { name: "角色" }).click();
  await page.getByRole("option", { name: "Java 工程师" }).click();
  await dialog(page).getByLabel("原因").fill("Java 的任务在排队");
  const sent = page.waitForRequest((r) => r.method() === "POST");
  await dialog(page).getByRole("button", { name: "添加", exact: true }).click();
  expect((await sent).postDataJSON()).toEqual({ id: "wei-lan", name: "魏澜", role: "java-engineer", good_at: [], why: "Java 的任务在排队" });
  const row = page.getByRole("listitem", { name: "魏澜" });
  await expect(row).toContainText("空闲");
  await expect(dialog(page)).toHaveCount(0);

  await page.getByRole("button", { name: "改 魏澜" }).click();
  await expect(dialog(page).getByLabel("编号")).toBeDisabled();
  await dialog(page).getByRole("checkbox", { name: "Java", exact: true }).check();
  await dialog(page).getByLabel("原因").fill("做过");
  await button(page, "保存").click();
  await expect(row).toContainText("Java");

  await page.getByRole("button", { name: "离开 魏澜" }).click();
  await dialog(page).getByLabel("原因").fill("排完了");
  await dialog(page).getByRole("button", { name: "离开" }).click();
  await expect(row).toHaveCount(0);
  await page.getByRole("button", { name: /^已离开/ }).click();
  await row.getByRole("link", { name: "魏澜" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("魏澜Java 工程师");
  await expect(page.getByRole("heading", { level: 1 }).locator(".role-badge")).toHaveText("Java 工程师");
  await expect(page.locator(".history li")).toHaveCount(3);
  await page.getByRole("button", { name: "回来 魏澜" }).click();
  await dialog(page).getByLabel("原因").fill("又要用");
  await dialog(page).getByRole("button", { name: "回来" }).click();
  await expect(page.getByRole("button", { name: "离开 魏澜" })).toBeEnabled();
});

test("an id which is taken is refused in the dialog", async ({ page }) => {
  await page.goto("/people");
  await page.getByRole("button", { name: "添加成员" }).click();
  await dialog(page).getByLabel("名字").fill("某人");
  await dialog(page).getByLabel("编号").fill("java-a");
  await dialog(page).getByRole("combobox", { name: "角色" }).click();
  await page.getByRole("option", { name: "Java 工程师" }).click();
  await dialog(page).getByLabel("原因").fill("试");
  await dialog(page).getByRole("button", { name: "添加", exact: true }).click();
  await expect(dialog(page).getByRole("alert")).toContainText("已经有人用了");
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
  await next.getByRole("button", { name: "改目标" }).click();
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

test("a card which was dragged stands in its new column at once, while the lists are still being read", async ({ page }) => {
  await page.goto("/board");
  await card(page, "T0003-1").dragTo(cell(page, "T0003", "进行中"));
  await dialog(page).getByPlaceholder("选一个成员").click();
  await expect(page.getByRole("option", { name: "Java 工程师甲 · Java 工程师" }).locator(".role-badge")).toHaveText("Java 工程师");
  await page.getByRole("option", { name: "Java 工程师甲 · Java 工程师" }).click();
  let slow = 0;
  await page.route(/\/api\/(board|backlog|issues)/, async (r) => {
    slow += 1;
    await new Promise((done) => setTimeout(done, 4000));
    await r.continue().catch(() => {});
  });
  await button(page, "开始").click();
  await expect(dialog(page)).toHaveCount(0, { timeout: 1500 });
  await expect(cell(page, "T0003", "进行中")).toContainText("Java 工程师甲", { timeout: 300 });
  await expect(cell(page, "T0003", "待办")).not.toContainText("T0003-1");
  expect(slow).toBeGreaterThan(0);
  await page.unrouteAll({ behavior: "ignoreErrors" });
});

test("what the server refuses stands in the dialog, which stays open", async ({ page }) => {
  await page.goto("/task/T0001-3");
  await page.route("**/move", (r) => r.fulfill({ status: 409, json: { message: "T0001-3 was changed by pm.", details: ["Read it again."] } }));
  await page.getByRole("button", { name: "状态：进行中" }).click();
  await page.getByRole("menuitem", { name: /提交评审/ }).click();
  await dialog(page).getByLabel("要点").fill("做完了");
  await dialog(page).getByLabel("整批测试都绿").check();
  await dialog(page).getByLabel("输出读过").check();
  await button(page, "提交评审").click();
  await expect(dialog(page).getByRole("alert")).toContainText("Read it again.");
});
