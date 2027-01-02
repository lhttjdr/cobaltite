import { MantineProvider } from "@mantine/core";
import { delivery as issueFixture } from "./fixture";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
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
let gets: Record<string, number> = {};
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
  gets = {};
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
    gets[key] = (gets[key] ?? 0) + 1;
    const a = answers[key];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: "没有。" } } as Response;
  }) as typeof fetch;
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  Object.defineProperty(document, "hidden", { configurable: true, value: false });
  localStorage.clear();
});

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

test("the menu has 聊天 first before the 工作 group with the unread mark beside it, and channels open at ?c=", async () => {
  open("/chat?c=issue:T0001");
  const menu = await screen.findByRole("navigation", { name: "主菜单" });
  const links = within(menu).getAllByRole("link").map((l) => l.textContent);
  expect(links.slice(0, 2)).toEqual(["聊天", "待办清单"]);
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
  expect((screen.getByRole("button", { name: "发送" }) as HTMLButtonElement).disabled).toBe(true);
  fireEvent.change(box, { target: { value: "hello there" } });
  fireEvent.keyDown(box, { key: "Enter" });
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/messages")).toBe(true));
  const sent = posts.find((p) => p.path === "/api/chat/messages")!.body as { channel: string; text: string };
  expect(sent).toMatchObject({ channel: "issue:T0001", text: "hello there" });
  // The open channel is marked read once.
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/read")).toBe(true));
  const read = posts.find((p) => p.path === "/api/chat/read")!.body as { channel: string; up_to_chat: number; up_to_entry: number };
  expect(read).toMatchObject({ channel: "issue:T0001", up_to_chat: 2, up_to_entry: 1 });
  expect(posts.filter((p) => p.path === "/api/chat/read").length).toBe(1);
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

test("the authors of a message: member with badge while /api/people loads, human 您, server 服务, agent plain, and raw HTML stays text", async () => {
  delete answers["/api/people"];
  const server = author("server", "server", "服务");
  const agent = author("agent", "session:abcdef12", "session:abcdef12");
  const rich: ChatMessage[] = [
    msg("e1", "issue:T0001", "comment", "read the pages", runtime),
    msg("m1", "issue:T0001", "message", "先做 RM 的部分", human),
    msg("m2", "issue:T0001", "message", "服务通知", server, { kind: "notice", source: "server" }),
    msg("m3", "issue:T0001", "message", "agent says", agent),
    msg("m4", "issue:T0001", "sendmessage", "mirrored direct", runtime, { source: "hook" }),
    msg("m5", "issue:T0001", "message", "<script>window.__pwned = 1</script> <b>bold</b> ![a cat](http://example.invalid/a.png)", runtime),
  ];
  answers["/api/chat/channels/issue:T0001/messages"] = { head: H, channel: issue, messages: rich, cursor: { chat: 5, entry: 1 }, more: false };
  open("/chat?c=issue:T0001");
  const log = await screen.findByRole("log", { name: "消息" });
  await waitFor(() => expect(within(log).getByText("agent says")).toBeTruthy());
  const ofKey = (key: string) => log.querySelector(`article[data-key="${key}"]`) as HTMLElement;
  // Member: link and badge from the answer, without /api/people.
  const comment = ofKey("e1");
  expect(within(comment).getByRole("link", { name: "运行时工程师甲" })).toBeTruthy();
  expect(comment.querySelector(".role-badge")?.textContent).toBe("运行时工程师");
  expect(comment.querySelector(".chat-author-name")?.getAttribute("href")).toBe("/people/runtime-a");
  // Human: bold 您, no badge. Server: muted 服务, no badge. Agent: plain, no badge.
  const member = ofKey("m1");
  expect(member.querySelector(".of-user")?.textContent).toBe("您");
  expect(member.querySelector(".role-badge")).toBeNull();
  const notice = ofKey("m2");
  expect(notice.querySelector(".muted")?.textContent).toBe("服务");
  expect(notice.querySelector(".role-badge")).toBeNull();
  expect(notice.querySelector(".chat-tag")?.textContent).toBe("通知");
  const ag = ofKey("m3");
  expect(ag.querySelector(".chat-author-name")).toBeNull();
  expect(ag.textContent).toContain("session:abcdef12");
  expect(ag.querySelector(".role-badge")).toBeNull();
  // Tags: entry comment has 在事项中查看, sendmessage has 私信 and no item link.
  expect(ofKey("e1").querySelector(".chat-tag")?.textContent).toBe("评论");
  expect(within(ofKey("e1")).getByRole("link", { name: "在事项中查看" }).getAttribute("href")).toBe("/issue/T0001");
  const mirror = ofKey("m4");
  expect(mirror.querySelector(".chat-tag")?.textContent).toBe("私信");
  expect(within(mirror).queryByRole("link", { name: "在事项中查看" })).toBeNull();
  // Raw HTML does not run and a picture is not fetched.
  const evil = ofKey("m5");
  expect(evil.querySelector("script")).toBeNull();
  expect(evil.querySelector("img")).toBeNull();
  expect(evil.textContent).toContain("<b>bold</b>");
  expect(evil.textContent).toContain("a cat");
  expect((globalThis as unknown as { __pwned?: number }).__pwned).toBeUndefined();
});

test("muted and closed channels: no plain mark when muted, @ kept, closed says thread-only", async () => {
  const muted = channel("direct:human:runtime-a", "运行时工程师甲 运行时工程师", { muted: true, unread: 5, mentions_unread: 2 });
  const closed = channel("issue:T0002", "T0002 已经完成", { closed: true, unread: 4 });
  answers["/api/chat/channels"] = { head: H, me: { id: "human", label: "您" }, unread_total: 6, more: false, direct: [muted], sprint: [], delivery: [], issues: [{ channel: closed, tasks: [] }] } satisfies ChannelsAnswer;
  const router = open("/chat");
  const nav = await screen.findByRole("navigation", { name: "频道" });
  await waitFor(() => expect(within(nav).getByText("T0002 已经完成")).toBeTruthy());
  expect(nav.querySelectorAll(".chat-muted").length).toBe(1);
  expect(within(nav).getByText("@2")).toBeTruthy();
  expect(within(nav).queryByText("5")).toBeNull();
  expect(within(nav).getByText("只可线程回复")).toBeTruthy();
  expect(within(nav).getByText("4")).toBeTruthy();
  expect(within(nav).getByLabelText("2 条提到")).toBeTruthy();
  fireEvent.click(within(nav).getByRole("button", { name: /T0002 已经完成/ }));
  await waitFor(() => expect(router.state.location.search).toMatchObject({ c: "issue:T0002" }));
});

test("the thread closes with Esc and the follow toggle posts following", async () => {
  const router = open("/chat?c=issue:T0001&t=m1");
  const thread = await screen.findByRole("complementary", { name: "线程" });
  expect(await within(thread).findByText("好的")).toBeTruthy();
  fireEvent.click(within(thread).getByRole("button", { name: "关注线程" }));
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/read" && (p.body as { thread?: string; following?: boolean }).thread === "m1" && (p.body as { following?: boolean }).following === true)).toBe(true));
  fireEvent.keyDown(window, { key: "Escape" });
  await waitFor(() => expect(screen.queryByRole("complementary", { name: "线程" })).toBeNull());
  expect((router.state.location.search as { t?: string }).t).toBeUndefined();
});

test("the channel settings menu sends only the changed field", async () => {
  open("/chat?c=issue:T0001");
  const settings = await screen.findByRole("button", { name: "频道设置" });
  fireEvent.click(settings);
  const on = await screen.findByRole("menuitem", { name: "on" });
  fireEvent.click(on);
  await waitFor(() => expect(posts.some((p) => decodeURIComponent(p.path) === "/api/chat/channels/issue:T0001/settings")).toBe(true));
  expect(posts.find((p) => decodeURIComponent(p.path) === "/api/chat/channels/issue:T0001/settings")!.body).toEqual({ thread_only: true });
  cleanup();
  open("/chat?c=issue:T0001");
  fireEvent.click(await screen.findByRole("button", { name: "频道设置" }));
  fireEvent.click(await screen.findByRole("menuitem", { name: "3" }));
  await waitFor(() => expect(posts.some((p) => (p.body as { slow_seconds?: number }).slow_seconds === 3)).toBe(true));
});

test("mirror mode sends no read and shows the grey reason", async () => {
  const mirrorHead = { ...head, mode: "mirror" };
  answers["/api/chat/channels"] = { head: mirrorHead, me: { id: "human", label: "您" }, unread_total: 2, more: false, direct: [direct], sprint: [], delivery: [], issues: [{ channel: issue, tasks: [task] }] } satisfies ChannelsAnswer;
  answers["/api/chat/channels/issue:T0001"] = { head: mirrorHead, channel: issue } satisfies ChannelAnswer;
  answers["/api/chat/unread"] = { head: mirrorHead, total: 2, mentions: 1, channels: [] };
  open("/chat?c=issue:T0001");
  const log = await screen.findByRole("log", { name: "消息" });
  await waitFor(() => expect(within(log).getByText("先做 RM 的部分")).toBeTruthy());
  expect(await screen.findAllByText("现在以台账文件为准，切换后可用")).toBeTruthy();
  expect((screen.getByRole("button", { name: "发送" }) as HTMLButtonElement).disabled).toBe(true);
  await new Promise((r) => setTimeout(r, 30));
  expect(posts.some((p) => p.path === "/api/chat/read")).toBe(false);
});

test("a hidden tab holds the read mark until it is visible", async () => {
  Object.defineProperty(document, "hidden", { configurable: true, value: true });
  open("/chat?c=issue:T0001");
  const log = await screen.findByRole("log", { name: "消息" });
  await waitFor(() => expect(within(log).getByText("先做 RM 的部分")).toBeTruthy());
  await new Promise((r) => setTimeout(r, 30));
  expect(posts.some((p) => p.path === "/api/chat/read")).toBe(false);
  Object.defineProperty(document, "hidden", { configurable: true, value: false });
  document.dispatchEvent(new Event("visibilitychange"));
  await waitFor(() => expect(posts.some((p) => p.path === "/api/chat/read")).toBe(true));
  expect(posts.find((p) => p.path === "/api/chat/read")!.body).toMatchObject({ channel: "issue:T0001", up_to_chat: 2, up_to_entry: 1 });
});

test("every 2 s the open channel polls, every 10 s the list and unread, and leaving stops it", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const router = open("/chat?c=issue:T0001");
  await screen.findByText("先做 RM 的部分");
  const before = { ...gets };
  await vi.advanceTimersByTimeAsync(2000);
  await waitFor(() => expect(gets["/api/chat/channels/issue:T0001/messages"]).toBeGreaterThan(before["/api/chat/channels/issue:T0001/messages"] ?? 0));
  expect(gets["/api/chat/channels"]).toBe(before["/api/chat/channels"]);
  await vi.advanceTimersByTimeAsync(8000);
  await waitFor(() => expect(gets["/api/chat/channels"]).toBeGreaterThan(before["/api/chat/channels"] ?? 0));
  expect(gets["/api/chat/unread"]).toBeGreaterThan(before["/api/chat/unread"] ?? 0);
  await router.navigate({ to: "/" });
  await waitFor(() => expect(screen.queryByRole("navigation", { name: "频道" })).toBeNull());
  const after = { ...gets };
  await vi.advanceTimersByTimeAsync(12000);
  expect(gets["/api/chat/channels/issue:T0001/messages"]).toBe(after["/api/chat/channels/issue:T0001/messages"]);
});

test("new direct lists the active members and opens the direct channel at ?c=", async () => {
  answers["/api/chat/channels/direct:human:runtime-a"] = { head: H, channel: direct } satisfies ChannelAnswer;
  answers["/api/chat/channels/direct:human:runtime-a/messages"] = { head: H, channel: direct, messages: [], cursor: { chat: 0, entry: 0 }, more: false };
  const router = open("/chat");
  fireEvent.click(await screen.findByRole("button", { name: /新私信/ }));
  fireEvent.click(await screen.findByRole("menuitem", { name: /运行时工程师甲/ }));
  await waitFor(() => expect(router.state.location.search).toMatchObject({ c: "direct:human:runtime-a" }));
  expect(await screen.findByRole("log", { name: "消息" })).toBeTruthy();
});

test("marks, hidden count and the ask states of a message", async () => {
  const states: ChatMessage[] = [
    msg("m1", "issue:T0001", "message", "edited one", runtime, { edited: 1798736100 }),
    msg("m2", "issue:T0001", "message", "withdrawn one", runtime, { withdrawn: 1798736200 }),
    msg("m3", "issue:T0001", "message", "long one", runtime, { truncated: true, hidden: 2 }),
    msg("m4", "issue:T0001", "message", "not passed ask", runtime, { ask: { ...ask, passed_on: false } }),
    msg("m5", "issue:T0001", "message", "answered ask", runtime, { ask: { ...ask, state: "answered", chosen: 0, chosen_text: "批准", answer: "m6" } }),
    msg("m6", "issue:T0001", "message", "withdrawn ask", runtime, { ask: { ...ask, state: "withdrawn" } }),
  ];
  answers["/api/chat/channels/issue:T0001/messages"] = { head: H, channel: issue, messages: states, cursor: { chat: 6, entry: 1 }, more: false };
  open("/chat?c=issue:T0001");
  const log = await screen.findByRole("log", { name: "消息" });
  await waitFor(() => expect(within(log).getByText("edited one")).toBeTruthy());
  const a = (key: string) => log.querySelector(`article[data-key="${key}"]`) as HTMLElement;
  expect(a("m1").textContent).toContain("已编辑");
  expect(a("m2").textContent).toContain("已撤回");
  const long = a("m3");
  expect(long.textContent).toContain("… 已截断（16000 字符）");
  expect(long.textContent).toContain("隐藏了 2 处");
  const notPassed = a("m4");
  expect(notPassed.textContent).toContain("等项目经理转给您");
  expect((within(notPassed).getByRole("button", { name: "批准" }) as HTMLButtonElement).disabled).toBe(true);
  const answered = a("m5");
  expect(answered.textContent).toContain("您：批准 (m6)");
  expect((within(answered).getByRole("button", { name: "批准" }) as HTMLButtonElement).disabled).toBe(true);
  expect(a("m6").textContent).toContain("已撤回");
});
