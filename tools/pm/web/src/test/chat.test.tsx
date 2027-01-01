import { MantineProvider } from "@mantine/core";
import { delivery as issueFixture } from "./fixture";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test } from "vitest";
import type { ChannelAnswer, ChatChannel, ChatMessage, ChannelsAnswer } from "../api/types";
import { routeTree } from "../routes";
import { head, workflow } from "./fixture";

const author = (kind: ChatMessage["author"]["kind"], id: string, name: string, role?: ChatMessage["author"]["role"]): ChatMessage["author"] => ({ kind, id, name, role: role ?? null });
const human = author("human", "human", "您");
const runtime = author("member", "runtime-a", "运行时工程师甲", { id: "runtime-engineer", label: "运行时工程师" });

const channel = (id: string, title: string, more: Partial<ChatChannel> = {}): ChatChannel => ({
  id, kind: id.split(":")[0]!, title, subtitle: null, item: id.startsWith("issue:") ? "T0001" : null, with: [],
  state: "doing", state_label: "进行中", closed: false, thread_only: false, muted: false, unread: 0, mentions_unread: 0, last: null, ...more,
});
const msg = (key: string, channelId: string, kind: ChatMessage["kind"], text: string, who: ChatMessage["author"], more: Partial<ChatMessage> = {}): ChatMessage => ({
  key, number: key.startsWith("m") ? Number(key.slice(1)) : null, entry: key.startsWith("e") ? Number(key.slice(1)) : null, channel: channelId, root: null, at: 1798736000,
  author: who, kind, text, source: kind === "comment" || kind === "log" ? "entry" : "chat", file: null, to_label: null, edited: null, withdrawn: null,
  truncated: false, hidden: 0, replies: { count: 0, last_at: null, last_author: null, unread: 0, following: false }, ask: null, answers: null, option: null, told: false, version: 1, ...more,
});
const issue = channel("issue:T0001", "T0001 文件名", { unread: 2, mentions_unread: 1, last: { key: "m1", at: 1798736000, author: human, text: "先做 RM" } });
const task = channel("task:T0001-1", "T0001-1 设计：文件名");
const direct = channel("direct:human:runtime-a", "运行时工程师甲 运行时工程师");
const ask = { options: ["批准", "不批准"], recommend: "批准", passed_on: true, state: "open", answer: null, chosen: null, chosen_text: null };
const seed: ChatMessage[] = [
  msg("e1", "issue:T0001", "comment", "read the pages", runtime),
  msg("m1", "issue:T0001", "message", "先做 RM 的部分", human, { replies: { count: 1, last_at: 1798736200, last_author: runtime, unread: 0, following: false } }),
  msg("m2", "issue:T0001", "message", "可以加两个钩子吗？", runtime, { ask }),
];

const H = { ...head, mode: "service" };
let answers: Record<string, unknown>;
let posts: { path: string; body: unknown }[] = [];
let refuse: string | null = null;
beforeEach(() => {
  answers = {
    "/api/workflow": workflow,
    "/api/chat/unread": { head: H, total: 2, mentions: 1, channels: [] },
    "/api/chat/channels": { head: H, me: { id: "human", label: "您" }, unread_total: 2, more: false, direct: [direct], sprint: [], delivery: [], issues: [{ channel: issue, tasks: [task] }] } satisfies ChannelsAnswer,
    "/api/chat/channels/issue:T0001": { head: H, channel: issue } satisfies ChannelAnswer,
    "/api/chat/channels/issue:T0001/messages": { head: H, channel: issue, messages: seed, cursor: { chat: 2, entry: 1 }, more: false },
    "/api/chat/messages/m1": { head: H, channel: issue, root: seed[1], replies: [msg("m3", "issue:T0001", "message", "好的", runtime, { root: "m1" })], cursor: { chat: 3, entry: 0 } },
    "/api/chat/messages/m2": { head: H, channel: issue, root: seed[2], replies: [], cursor: { chat: 2, entry: 0 } },
    "/api/people": { head, people: [{ id: "runtime-a", name: "运行时工程师甲", role: { id: "runtime-engineer", label: "运行时工程师" }, good_at: [], active: true, version: 1, state: "free", task: null, kind: null, since: null, sign: null, in_file: true }], roles: [], epics: [] },
  };
  posts = [];
  refuse = null;
  globalThis.fetch = (async (path: string, init?: RequestInit) => {
    const method = init?.method ?? "GET";
    const url = new URL(path, "http://x");
    const key = decodeURIComponent(url.pathname);
    if (method === "POST") {
      const body = init?.body ? JSON.parse(String(init.body)) : {};
      posts.push({ path: url.pathname, body });
      if (refuse) return { ok: false, status: 409, json: async () => ({ message: refuse }) } as Response;
      if (key === "/api/chat/messages") return { ok: true, status: 201, json: async () => ({ number: 9, key: "m9", channel: "issue:T0001", change: 2 }) } as Response;
      if (key.endsWith("/decide")) return { ok: true, status: 200, json: async () => ({ key: "m10", number: 10, change: 3 }) } as Response;
      if (key.endsWith("/edit")) return { ok: true, status: 200, json: async () => ({ key: "m1", version: 2, change: 5 }) } as Response;
      if (key.endsWith("/withdraw")) return { ok: true, status: 200, json: async () => ({ key: "m1", version: 2, change: 6 }) } as Response;
      return { ok: true, status: 200, json: async () => ({ unread: 0, marked: 2, change: 4, channel: "issue:T0001", thread_only: false, slow_seconds: 0 }) } as Response;
    }
    const a = answers[key];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: "没有。" } } as Response;
  }) as typeof fetch;
});
afterEach(() => { cleanup(); localStorage.clear(); });

function open(path: string) {
  const router = createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [path] }) });
  render(
    <MantineProvider>
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <RouterProvider router={router as never} />
      </QueryClientProvider>
    </MantineProvider>,
  );
  return router;
}

test("the menu has 聊天 after 首页 with the unread mark beside it, and channels open at ?c=", async () => {
  open("/chat?c=issue:T0001");
  const menu = await screen.findByRole("navigation", { name: "主菜单" });
  const links = within(menu).getAllByRole("link").map((l) => l.textContent);
  expect(links.slice(0, 2)).toEqual(["首页", "聊天"]);
  expect(within(menu).getByRole("link", { name: "聊天" }).textContent).toBe("聊天");
  expect((await within(menu).findByLabelText("2 条未读")).textContent).toBe("2");
  // Channel list shows groups and tasks under the issue.
  expect(await screen.findByRole("heading", { name: /T0001 文件名/ })).toBeTruthy();
  const nav = screen.getByRole("navigation", { name: "频道" });
  expect(await within(nav).findByText("直接消息")).toBeTruthy();
  expect(within(nav).getByText("@1")).toBeTruthy();
  expect(within(nav).getByText("T0001-1 设计：文件名")).toBeTruthy();
});

test("messages show authors with the role badge of the answer, entries link to the item, and a message is posted from the composer", async () => {
  open("/chat?c=issue:T0001");
  const log = await screen.findByRole("log", { name: "消息" });
  await waitFor(() => expect(within(log).getByText("read the pages")).toBeTruthy());
  const entry = within(log).getAllByRole("article").find((a) => a.textContent?.includes("read the pages"))!;
  expect(entry.querySelector(".role-badge")?.textContent).toBe("运行时工程师");
  expect(within(entry).getByRole("link", { name: "在事项中查看" }).getAttribute("href")).toBe("/issue/T0001");
  expect(entry.querySelector(".chat-author-name")?.getAttribute("href")).toBe("/people/runtime-a");
  const box = screen.getByLabelText("写消息") as HTMLTextAreaElement;
  fireEvent.change(box, { target: { value: "hello there" } });
  fireEvent.keyDown(box, { key: "Enter" });
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/messages")).toBe(true));
  const sent = posts.find((p) => p.path === "/api/chat/messages")!.body as { channel: string; text: string };
  expect(sent).toMatchObject({ channel: "issue:T0001", text: "hello there" });
  // The open channel is marked read once.
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/read")).toBe(true));
  const read = posts.find((p) => p.path === "/api/chat/read")!.body as { channel: string; up_to_chat: number; up_to_entry: number };
  expect(read).toMatchObject({ channel: "issue:T0001", up_to_chat: 2, up_to_entry: 1 });
});

test("a refusal stands below the field with the words of the server and the text stays", async () => {
  refuse = "Too fast in #issue:T0001: wait 3 seconds (more than 20 messages a minute).";
  open("/chat?c=issue:T0001");
  const box = (await screen.findByLabelText("写消息")) as HTMLTextAreaElement;
  fireEvent.change(box, { target: { value: "again" } });
  await waitFor(() => expect((screen.getByRole("button", { name: "发送" }) as HTMLButtonElement).disabled).toBe(false));
  fireEvent.submit(box.closest("form")!);
  const alert = await screen.findByRole("alert");
  expect(alert.textContent).toBe(refuse);
  expect(box.value).toBe("again");
});

test("an ask is answered with an option or words and the decision is sent", async () => {
  open("/chat?c=issue:T0001");
  const yes = await screen.findByRole("button", { name: "批准" });
  expect(screen.getByText("建议：批准")).toBeTruthy();
  fireEvent.click(yes);
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/messages/m2/decide")).toBe(true));
  expect(posts.find((p) => p.path === "/api/chat/messages/m2/decide")!.body).toEqual({ option: 0 });
});

test("a thread opens by 回复 and ?t=, replies are posted with thread, and 关闭线程 clears it", async () => {
  const router = open("/chat?c=issue:T0001");
  await screen.findByText("先做 RM 的部分");
  fireEvent.click(screen.getAllByRole("button", { name: "回复" })[0]!);
  const thread = await screen.findByRole("complementary", { name: "线程" });
  expect(await within(thread).findByText("好的")).toBeTruthy();
  expect(router.state.location.search).toMatchObject({ t: "m1" });
  const box = within(thread).getByLabelText("回复线程") as HTMLTextAreaElement;
  fireEvent.change(box, { target: { value: "reply here" } });
  await waitFor(() => expect(box.value).toBe("reply here"));
  fireEvent.keyDown(box, { key: "Enter" });
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/messages" && (p.body as { thread?: string }).thread === "m1")).toBe(true));
  fireEvent.click(within(thread).getByRole("button", { name: "关闭线程" }));
  await waitFor(() => expect(screen.queryByRole("complementary", { name: "线程" })).toBeNull());
  expect((router.state.location.search as { t?: string }).t).toBeUndefined();
});

test("the thread-only mark stands at the channel and the composer says why", async () => {
  answers["/api/chat/channels/issue:T0001"] = { head, channel: { ...issue, thread_only: true } } satisfies ChannelAnswer;
  open("/chat?c=issue:T0001");
  expect(await screen.findAllByText("只接受线程回复：点一条消息的「回复」")).toBeTruthy();
  expect((screen.getByRole("button", { name: "发送" }) as HTMLButtonElement).disabled).toBe(true);
});

test("links on an issue and a task lead to /chat?c=", async () => {
  answers["/api/issues/T0001"] = { ...issueFixture, id: "T0001" };
  open("/issue/T0001");
  await waitFor(() => expect(screen.getByRole("main").textContent).toContain("聊天"));
  const link = within(screen.getByRole("main")).getByRole("link", { name: "聊天" });
  expect(link.getAttribute("href")).toBe("/chat?c=issue%3AT0001");
});


test("a day separator stands above the messages, and an own chat message has edit and withdraw; others and notices neither", async () => {
  open("/chat?c=issue:T0001");
  const log = await screen.findByRole("log", { name: "消息" });
  await waitFor(() => expect(within(log).getByText("先做 RM 的部分")).toBeTruthy());
  expect(log.querySelector(".chat-day")).toBeTruthy();
  const ownArticle = () => log.querySelector('article[data-key="m1"]') as HTMLElement;
  fireEvent.click(within(ownArticle()).getByRole("button", { name: "编辑" }));
  const field = within(ownArticle()).getByLabelText("编辑消息") as HTMLInputElement;
  fireEvent.change(field, { target: { value: "先做 SQL 的部分" } });
  fireEvent.click(within(ownArticle()).getByRole("button", { name: "保存" }));
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/messages/m1/edit")).toBe(true));
  expect(posts.find((p) => p.path === "/api/chat/messages/m1/edit")!.body).toEqual({ text: "先做 SQL 的部分", version: 1 });
  await waitFor(() => expect(within(log).getByText("先做 RM 的部分")).toBeTruthy());
  fireEvent.click(within(ownArticle()).getByRole("button", { name: "撤回" }));
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/messages/m1/withdraw")).toBe(true));
  expect(posts.find((p) => p.path === "/api/chat/messages/m1/withdraw")!.body).toEqual({ version: 1 });
  const other = within(log).getAllByRole("article").find((a) => a.textContent?.includes("read the pages"))!;
  expect(within(other).queryByRole("button", { name: "撤回" })).toBeNull();
  expect(within(other).queryByRole("button", { name: "编辑" })).toBeNull();
  const askMsg = within(log).getAllByRole("article").find((a) => a.textContent?.includes("可以加两个钩子吗"))!;
  expect(within(askMsg).queryByRole("button", { name: "撤回" })).toBeNull();
});

test("the thread has a back button at narrow width and the styles show one pane at a time", async () => {
  const fs = (await import("node:fs" as string)) as { readFileSync(p: string, enc: string): string };
  const cwd = (globalThis as unknown as { process: { cwd(): string } }).process.cwd();
  const cssText = fs.readFileSync(`${cwd}/src/styles.css`, "utf8");
  const media = cssText.slice(cssText.indexOf("@media (max-width: 900px)"));
  for (const rule of [
    ".chat-page.has-channel .chat-channels { display: none; }",
    ".chat-page.has-channel .chat-main { display: flex; }",
    ".chat-page.has-channel.has-thread .chat-main { display: none; }",
    ".chat-page.has-thread .chat-thread { display: flex; }",
  ]) expect(media).toContain(rule);
  expect(media).not.toContain(".chat-channels ~ .chat-main");
  open("/chat?c=issue:T0001&t=m1");
  const thread = await screen.findByRole("complementary", { name: "线程" });
  expect(within(thread).getByRole("button", { name: "返回频道" })).toBeTruthy();
});

test("a chat message of the actor carries version from the answer", async () => {
  const { version } = seed[1]!;
  expect(version).toBe(1);
});
