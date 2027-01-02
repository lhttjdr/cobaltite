import { expect, test } from "@playwright/test";

// One way through the public-surface block of the issue and task pages, on the sample of trial.py only.
test("the issue page shows the notices of its tasks and the related ones, and opens a notice", async ({ page }) => {
  await page.goto("/issue/T0001");
  const block = page.locator(".notices-block", { hasText: "公共面公告" });
  await expect(block).toContainText("#1 待评审 · ir.reports · 运行、Java · MF、IBM · 1a2b3c4d5e · 张衡");
  await expect(block).toContainText("#2 已取代 · tools/pm/core/src/a.rs · 无 · 无 · 无提交 · 林书");
  await expect(block).toContainText("#2 已取代");
  await block.getByText("#1 待评审").click();
  await expect(block).toContainText("文件 crates/cobaltite-ir/src/reports.rs · 代码 UCA040 · 消费者 ir、run、java、check");
  await expect(block).toContainText("- surface: ir.reports | fronts: run, java | dialects: MF, IBM | codes: UCA040");
  const related = page.locator(".notices-block", { hasText: "相关公告" });
  await expect(related).toContainText("#3 T1447-2 已公告 · grammar.cobol · 检查、图分析 · MF、IBM · 9e041c978a · 张衡");
  await expect(page.locator(".notices-block button, .notices-block input, .notices-block textarea")).toHaveCount(0);
});

test("an issue without notices hides both blocks", async ({ page }) => {
  await page.goto("/issue/T0002");
  await expect(page.getByRole("heading", { name: "任务" })).toBeVisible();
  await expect(page.locator(".notices-block")).toHaveCount(0);
});

test("the task page lists its own notice and the related ones, and another client's pass accepts the pending one", async ({ page, context }) => {
  await page.goto("/task/T0001-2");
  const own = page.locator(".notices-block", { hasText: "公共面公告" });
  await expect(own).toContainText("#1 待评审 · ir.reports · 运行、Java · MF、IBM · 1a2b3c4d5e · 张衡");
  await expect(own).toContainText("#2 已取代");
  const related = page.locator(".notices-block", { hasText: "相关公告" });
  await expect(related).toContainText("#3 T1447-2 已公告");
  // Another client passes the task; this page sees the accepted notice when it asks again.
  const second = await context.newPage();
  await second.goto("/task/T0001-2");
  await second.getByRole("button", { name: "状态：评审中" }).click();
  await second.getByRole("menuitem", { name: /通过 → 完成/ }).click();
  await second.getByRole("dialog").getByRole("button", { name: "通过", exact: true }).click();
  await expect(second.getByRole("button", { name: "状态：完成" })).toBeVisible();
  await second.close();
  await expect(own).toContainText("#1 已公告 · ir.reports", { timeout: 15000 });
  // Leave T0001-2 in review, as the sample has it, for write.spec which drags it to 完成 with its dialog.
  await page.evaluate(async () => {
    const headers = { "Content-Type": "application/json", "X-PM-Request": "1" };
    await fetch("/api/tasks/T0001-2/move", { method: "POST", headers, body: JSON.stringify({ transition: "reopen", why: "left as the sample has it" }) });
    await fetch("/api/tasks/T0001-2/move", { method: "POST", headers, body: JSON.stringify({ transition: "submit", what: "left as the sample has it" }) });
  });
});
