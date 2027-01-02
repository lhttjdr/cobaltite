import { expect, type Page, test } from "@playwright/test";

const menu = (page: Page) => page.getByRole("navigation", { name: "主菜单" });

test("one way through the chat: channels, comment, post, thread, ask, refusals, issue link, new direct", async ({ page }) => {
  await page.goto("/chat?c=issue:T0001");
  await expect(menu(page).getByRole("link", { name: "聊天", exact: true })).toBeVisible();
  const nav = page.getByRole("navigation", { name: "频道" });
  await expect(nav.getByText("事项")).toBeVisible();
  await expect(nav.getByText("T0001 Threads")).toBeVisible();
  // seed entry comment, message and ask
  await expect(page.getByRole("log", { name: "消息" }).getByText("read the pages")).toBeVisible();
  await expect(page.getByRole("log", { name: "消息" }).getByRole("link", { name: "在事项中查看" })).toBeVisible();
  // post
  const box = page.getByLabel("写消息");
  await box.fill("hello from the trial");
  await box.press("Enter");
  await expect(page.getByRole("log", { name: "消息" }).getByText("hello from the trial")).toBeVisible();
  // answer an ask
  await page.getByRole("button", { name: "批准", exact: true }).click();
  await expect(page.getByText("您：批准")).toBeVisible();
  // thread
  await page.getByRole("button", { name: "回复" }).first().click();
  const thread = page.getByRole("complementary", { name: "线程" });
  await expect(thread).toBeVisible();
  await thread.getByLabel("回复线程").fill("a reply in the thread");
  await thread.getByLabel("回复线程").press("Enter");
  await expect(thread.getByText("a reply in the thread")).toBeVisible();
  await thread.getByRole("button", { name: "关闭线程" }).click();
  await expect(thread).toHaveCount(0);
  // issue link
  await page.getByRole("link", { name: "在事项中打开" }).click();
  await expect(page).toHaveURL(/\/issue\/T0001/);
  await page.goBack();
  // thread-only channel: the composer is grey with the true reason
  await page.goto("/chat?c=issue:T0002");
  await expect(page.getByLabel("写消息")).toBeDisabled();
  await expect(page.getByText("只接受线程回复：点一条消息的「回复」").first()).toBeVisible();
  // refusal: a message above 4000 characters stands in place with the words of the server
  await page.goto("/chat?c=issue:T0001");
  await page.getByLabel("写消息").fill("x".repeat(4001));
  await page.getByRole("button", { name: "发送" }).click();
  await expect(page.getByRole("alert")).toContainText("at most 4000 characters");
  // new direct
  await page.getByRole("button", { name: /新私信/ }).click();
  await page.getByRole("menuitem", { name: /Java 工程师甲/ }).click();
  await expect(page).toHaveURL(/c=direct/);
  await expect(page.getByLabel("写消息")).toBeVisible();
});

test("another client sends into a channel: the first tab shows it and the menu mark changes", async ({ page, context }) => {
  await page.goto("/chat?c=issue:T0001");
  await expect(page.getByRole("log", { name: "消息" }).getByText("read the pages")).toBeVisible();
  const second = await context.newPage();
  await second.goto("/chat?c=direct:human:runtime-a");
  await second.getByLabel("写消息").fill("from the second tab");
  await second.getByLabel("写消息").press("Enter");
  await second.getByRole("log", { name: "消息" }).getByText("from the second tab").waitFor();
  // the first tab receives the new direct message through its 2 s poll once it opens the channel
  await page.getByRole("button", { name: /运行时工程师甲 运行时工程师/ }).click();
  await expect(page.getByRole("log", { name: "消息" }).getByText("from the second tab")).toBeVisible();
  // and the menu mark follows /api/chat/unread
  await expect(menu(page).locator(".menu-chat .unread")).toBeVisible({ timeout: 15000 });
  await second.close();
});
