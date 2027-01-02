import { Button, Menu, TextInput, Tooltip } from "@mantine/core";
import { useQuery } from "@tanstack/react-query";
import { getRouteApi, Link } from "@tanstack/react-router";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { type ChatChannel, type ChatMessage, type Named } from "./api/types";
import { chat, decideMessage, editMessage, freshKey, postMessage, readChat, settingsOf, useChatChannels, useChatUnread, withdrawMessage } from "./api/chat";
import { useTeam } from "./api/people";
import { MentionArea, useChoices, written } from "./mention";
import { RoleBadge } from "./role-badge";
import { Text } from "./text";
import { READ_ONLY, when } from "./ui";

const route = getRouteApi("/chat");
const EMPTY_WORKED = { users: new Set<string>(), roles: new Map() };

function ChannelRow({ ch, open, unread = true, onOpen }: { ch: ChatChannel; open: boolean; unread?: boolean; onOpen: () => void }) {
  const mark = ch.mentions_unread > 0 ? `@${ch.mentions_unread}` : unread && !ch.muted && ch.unread > 0 ? String(ch.unread) : "";
  return (
    <div className={open ? "chat-row on" : "chat-row"}>
      <button type="button" className="chat-open" onClick={onOpen} aria-current={open ? "true" : undefined}>
        <span className="chat-title">{ch.title}</span>
        {ch.closed && <span className="chat-closed">只可线程回复</span>}
        {ch.muted && <span className="chat-muted" title="已静音" aria-hidden="true">•</span>}
        {mark && <span className="unread" aria-label={ch.mentions_unread > 0 ? `${ch.mentions_unread} 条提到` : `${ch.unread} 条未读`} aria-hidden="false">{mark}</span>}
      </button>
      {ch.last && (
        <span className="chat-excerpt muted">
          <span aria-hidden="true">{when(ch.last.at)} {ch.last.author.name}: </span>
          {ch.last.text}
        </span>
      )}
    </div>
  );
}

function Ask({ m, onDecide }: { m: ChatMessage; onDecide: (key: string, option?: number, words?: string) => Promise<void> }) {
  const a = m.ask;
  if (!a) return null;
  const [words, setWords] = useState<string | null>(null);
  const [error, setError] = useState("");
  const disabled = !a.passed_on || a.state === "answered" || a.state === "withdrawn";
  const done = async (option?: number, text?: string) => {
    setError("");
    try { await onDecide(m.key, option, text); } catch (e) { setError(e instanceof Error ? e.message : String(e)); }
  };
  return (
    <div className="chat-ask">
      {a.state === "withdrawn" ? <p className="muted">已撤回</p> : (
        <>
          {a.options.map((o, i) => (
            <Button key={i} size="compact-xs" variant={a.chosen === i ? "filled" : "default"} disabled={disabled} onClick={() => done(i)}>
              {o}
            </Button>
          ))}
          {!disabled && <Button size="compact-xs" variant="subtle" onClick={() => setWords("")}>写一个回答</Button>}
          {a.recommend && <span className="muted">建议：{a.recommend}</span>}
          {!a.passed_on && <span className="muted">等项目经理转给您</span>}
          {a.state === "answered" && a.chosen_text && <span>您：{a.chosen_text}{a.answer ? ` (${a.answer})` : ""}</span>}
          {words != null && (
            <form onSubmit={(e) => { e.preventDefault(); if (words.trim()) done(undefined, words.trim()); }}>
              <TextInput size="xs" aria-label="回答" value={words} onChange={(e) => setWords(e.currentTarget.value)} />
              <Button size="compact-xs" type="submit">发送</Button>
            </form>
          )}
          {error && <p role="alert" className="refused">{error}</p>}
        </>
      )}
    </div>
  );
}

function Author({ m }: { m: ChatMessage }) {
  const a = m.author;
  if (a.kind === "member") {
    const role: Named | undefined = a.role ?? undefined;
    return (
      <span className="member-name">
        <Link to="/people/$id" params={{ id: a.id }} className="chat-author-name">{a.name}</Link>
        {role && <RoleBadge id={role.id} label={role.label} />}
      </span>
    );
  }
  if (a.kind === "human") return <strong className="of-user">您</strong>;
  if (a.kind === "server") return <span className="muted">服务</span>;
  return <span className="muted">{a.name}</span>;
}

const TAGS: Record<string, string> = { comment: "评论", log: "日志", report: "报告", sendmessage: "私信", decision: "决定", notice: "通知" };

function dayLabel(at: number, today = new Date()) {
  const d = new Date(at * 1000);
  const start = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const diff = Math.round((start(today) - start(d)) / 86400000);
  if (diff === 0) return "今天";
  if (diff === 1) return "昨天";
  return `${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

type MsgActions = {
  onReply?: (key: string) => void;
  onOpenThread?: (key: string) => void;
  onDecide?: (key: string, option?: number, words?: string) => Promise<void>;
  onEdit?: (m: ChatMessage, text: string) => Promise<void>;
  onWithdraw?: (m: ChatMessage) => Promise<void>;
};

function Message({ m, onReply, onOpenThread, onDecide, onEdit, onWithdraw }: { m: ChatMessage } & MsgActions) {
  const item = m.channel.startsWith("issue:") ? m.channel.slice(6) : m.channel.startsWith("task:") ? m.channel.slice(5) : null;
  const task = m.channel.startsWith("task:");
  const [editing, setEditing] = useState<string | null>(null);
  const [error, setError] = useState("");
  const own = m.kind === "message" && m.source === "chat" && m.author.kind === "human" && !m.withdrawn;
  const run = async (work: () => Promise<void>) => {
    setError("");
    try { await work(); } catch (e) { setError(e instanceof Error ? e.message : String(e)); }
  };
  return (
    <article className="chat-message" data-key={m.key}>
      <div className="chat-meta">
        <Author m={m} />
        <time title={when(m.at)}>{when(m.at).slice(6)}</time>
        {TAGS[m.kind] && <span className="chat-tag">{TAGS[m.kind]}</span>}
        {m.to_label && <span className="muted">→ {m.to_label}</span>}
        {m.edited && <span className="muted">已编辑</span>}
        {m.withdrawn && <span className="muted">已撤回</span>}
        {m.truncated && <span className="muted">… 已截断（16000 字符）</span>}
        {m.hidden > 0 && <span className="muted">隐藏了 {m.hidden} 处</span>}
      </div>
      {editing != null ? (
        <form className="chat-edit" onSubmit={(e) => { e.preventDefault(); void run(async () => { if (editing.trim()) { await onEdit?.(m, editing.trim()); setEditing(null); } }); }}>
          <TextInput size="xs" aria-label="编辑消息" value={editing} onChange={(e) => setEditing(e.currentTarget.value)} />
          <button type="button" className="link-btn" onClick={() => setEditing(null)}>取消</button>
          <button type="submit" className="link-btn">保存</button>
        </form>
      ) : (
        <div className={m.withdrawn ? "chat-text withdrawn" : "chat-text"}>
          <Text>{m.text}</Text>
        </div>
      )}
      <Ask m={m} onDecide={onDecide ?? (async () => {})} />
      {m.source === "entry" && item && (
        <Link to={task ? "/task/$id" : "/issue/$id"} params={{ id: item }}>在事项中查看</Link>
      )}
      {error && <p role="alert" className="refused">{error}</p>}
      {m.kind !== "notice" && (
        <div className="chat-actions">
          {!m.root && !m.entry && onReply && <button type="button" className="link-btn" onClick={() => onReply(m.key)}>回复</button>}
          {m.replies.count > 0 && (
            <button type="button" className="link-btn" onClick={() => onOpenThread?.(m.key)}>
              {m.replies.count} 条回复{m.replies.last_author ? ` · ${m.replies.last_author.name}` : ""}{m.replies.last_at ? ` ${when(m.replies.last_at).slice(6)}` : ""}
            </button>
          )}
          {own && onEdit && editing == null && <button type="button" className="link-btn" onClick={() => setEditing(m.text)}>编辑</button>}
          {own && onWithdraw && <button type="button" className="link-btn" onClick={() => void run(async () => { await onWithdraw?.(m); })}>撤回</button>}
        </div>
      )}
    </article>
  );
}

function Composer({ channel, thread, threadOnly, mirror, onSent }: { channel: ChatChannel; thread?: string; threadOnly?: boolean; mirror: boolean; onSent: () => void }) {
  const { all, empty } = useChoices(useMemo(() => EMPTY_WORKED, []));
  const [text, setText] = useState("");
  const [key, setKey] = useState(freshKey);
  const [error, setError] = useState("");
  const [sending, setSending] = useState(false);
  const topDisabled = !thread && threadOnly;
  const reason = mirror ? READ_ONLY : topDisabled ? "只接受线程回复：点一条消息的「回复」" : "";
  const send = async () => {
    if (!text.trim() || mirror || topDisabled || sending) return;
    setSending(true);
    setError("");
    try {
      await postMessage({ ...(thread ? { thread } : { channel: channel.id }), text: written(text.trim(), all) }, key);
      setText("");
      setKey(freshKey());
      onSent();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setSending(false);
    }
  };
  return (
    <form className="chat-composer" onSubmit={(e) => { e.preventDefault(); void send(); }}>
      <MentionArea
        all={all}
        empty={empty}
        aria-label={thread ? "回复线程" : "写消息"}
        placeholder={reason || (thread ? "回复线程，@ 提到成员" : `写消息到 #${channel.title}，@ 提到成员`)}
        disabled={mirror || topDisabled}
        autosize
        minRows={2}
        value={text}
        onText={(t) => { setText(t); setKey(freshKey()); }}
        onKeyDown={(e) => {
          if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
            e.preventDefault();
            void send();
          }
        }}
      />
      {reason && <p className="muted">{reason}</p>}
      {error && <p className="refused" role="alert">{error}</p>}
      <Tooltip label={reason} disabled={!reason}>
        <span className="send">
          <Button type="submit" size="xs" disabled={mirror || topDisabled || !text.trim() || sending} loading={sending}>发送</Button>
        </span>
      </Tooltip>
    </form>
  );
}

function ThreadPanel({ rootKey, channel, mirror, onClose, onDecide, onChanged, onEdit, onWithdraw }: { rootKey: string; channel: ChatChannel; mirror: boolean; onClose: () => void; onDecide: (key: string, option?: number, words?: string) => Promise<void>; onChanged: () => void; onEdit: (m: ChatMessage, text: string) => Promise<void>; onWithdraw: (m: ChatMessage) => Promise<void> }) {
  const q = useQuery({ queryKey: ["chat-thread", rootKey], queryFn: () => chat.thread(rootKey), refetchInterval: 2000, retry: false });
  const data = q.data;
  useEffect(() => {
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape") onClose(); };
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  }, [onClose]);
  useEffect(() => {
    if (!data || mirror || document.hidden) return;
    void readChat({ thread: rootKey }).then(() => onChanged()).catch(() => {});
  }, [data, rootKey, mirror]);
  const follow = async () => {
    if (!data) return;
    try { await readChat({ thread: rootKey, following: !data.root.replies.following }); q.refetch(); onChanged(); } catch { /* shown may stay */ }
  };
  return (
    <aside className="chat-thread" role="complementary" aria-label="线程">
      <div className="chat-thread-head">
        <button type="button" className="chat-back" onClick={onClose} aria-label="返回频道">← 频道</button>
        <h2>线程</h2>
        <button type="button" aria-label="关闭线程" onClick={onClose}>×</button>
      </div>
      {q.isLoading && <p className="muted">正在读取</p>}
      {q.error && <p role="alert" className="refused">{(q.error as Error).message}</p>}
      {data && (
        <>
          <Message m={data.root} onDecide={onDecide} onEdit={onEdit} onWithdraw={onWithdraw} />
          {data.replies.map((r) => <Message key={r.key} m={r} onDecide={onDecide} onEdit={onEdit} onWithdraw={onWithdraw} />)}
          <Button size="compact-xs" variant="default" onClick={() => void follow()}>{data.root.replies.following ? "取消关注" : "关注线程"}</Button>
          <Composer channel={channel} thread={rootKey} mirror={mirror} onSent={() => { q.refetch(); onChanged(); }} />
        </>
      )}
    </aside>
  );
}

export function ChatPage() {
  const search = route.useSearch();
  const navigate = route.useNavigate();
  const open = search.c;
  const threadKey = search.t;
  const [q, setQ] = useState("");
  const [all, setAll] = useState(false);
  const channels = useChatChannels(q.trim() || undefined, all);
  const unread = useChatUnread();
  const team = useTeam();
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const cursorRef = useRef<{ chat: number; entry: number } | null>(null);
  const [more, setMore] = useState(false);
  const [channelId, setChannelId] = useState<string | undefined>(open);
  const [newDirect, setNewDirect] = useState("");
  const [settingsError, setSettingsError] = useState("");
  const [reload, setReload] = useState(0);
  const logRef = useRef<HTMLDivElement>(null);
  const lastRead = useRef("");

  const setSearch = useCallback((c?: string, t?: string) => {
    void navigate({ to: "/chat", search: { ...(c ? { c } : {}), ...(t ? { t } : {}) } });
  }, [navigate]);

  useEffect(() => {
    if (open !== channelId) {
      setChannelId(open);
      setMessages([]);
      cursorRef.current = null;
      setMore(false);
      lastRead.current = "";
    }
  }, [open, channelId]);

  const chan = useQuery({ queryKey: ["chat-channel", open], queryFn: () => chat.channel(open!), enabled: !!open, retry: false });
  const mirror = chan.data?.head.mode === "mirror" || channels.data?.head.mode === "mirror";
  const channel = chan.data?.channel;

  useEffect(() => {
    if (!open) return;
    let alive = true;
    const load = async (after?: { after_chat: number; after_entry: number }) => {
      try {
        const a = await chat.messages(open, after ?? { limit: 50 });
        if (!alive) return;
        setMore(a.more);
        cursorRef.current = a.cursor;
        setMessages((was) => {
          if (!after) return a.messages;
          const seen = new Set(was.map((m) => m.key));
          return [...was, ...a.messages.filter((m) => !seen.has(m.key))];
        });
      } catch { /* poll error: keep what is shown */ }
    };
    setMessages([]);
    cursorRef.current = null;
    void load();
    const tick = () => {
      if (document.hidden) return;
      const c = cursorRef.current;
      if (c) void load({ after_chat: c.chat, after_entry: c.entry });
    };
    const timer = window.setInterval(tick, 2000);
    return () => { alive = false; window.clearInterval(timer); };
  }, [open, reload]);

  const markRead = useCallback(() => {
    if (!open || !channel || mirror || document.hidden || !messages.length) return;
    const chatMax = Math.max(0, ...messages.filter((m) => m.number).map((m) => m.number!));
    const entryMax = Math.max(0, ...messages.filter((m) => m.entry).map((m) => m.entry!));
    const key = `${open}:${chatMax}:${entryMax}`;
    if (lastRead.current === key) return;
    lastRead.current = key;
    void readChat({ channel: open, up_to_chat: chatMax, up_to_entry: entryMax }).then(() => unread.refetch()).catch(() => { lastRead.current = ""; });
  }, [open, channel, mirror, messages, unread]);

  useEffect(() => { markRead(); }, [markRead]);
  useEffect(() => {
    const show = () => { if (!document.hidden) markRead(); };
    document.addEventListener("visibilitychange", show);
    return () => document.removeEventListener("visibilitychange", show);
  }, [markRead]);

  useEffect(() => { const el = logRef.current; if (el && typeof el.scrollTo === "function") el.scrollTo({ top: el.scrollHeight }); }, [messages.length, open]);

  const openThread = (key: string) => setSearch(open, key);
  const closeThread = () => setSearch(open, undefined);
  const onDecide = async (key: string, option?: number, words?: string) => {
    await decideMessage(key, { ...(option != null ? { option } : {}), ...(words != null ? { words } : {}) });
    chan.refetch();
    channels.refetch();
    setReload((n) => n + 1);
  };
  const onEdit = async (m: ChatMessage, text: string) => {
    await editMessage(m.key, { text, version: m.version });
    chan.refetch();
    channels.refetch();
    setReload((n) => n + 1);
  };
  const onWithdraw = async (m: ChatMessage) => {
    await withdrawMessage(m.key, { version: m.version });
    chan.refetch();
    channels.refetch();
    setReload((n) => n + 1);
  };
  const setting = async (body: { thread_only?: boolean | null; slow_seconds?: number | null }) => {
    if (!open) return;
    setSettingsError("");
    try {
      await settingsOf(open, body);
      chan.refetch();
      channels.refetch();
    } catch (e) {
      setSettingsError(e instanceof Error ? e.message : String(e));
    }
  };
  const members = (team.data ?? []).filter((u) => u.active !== 0 && u.kind === "agent").toSorted((a, b) => Number(b.role === "pm") - Number(a.role === "pm"));
  const startDirect = (id: string) => {
    const target = `direct:${["human", id].sort().join(":")}`;
    setNewDirect("");
    setSearch(target);
  };
  const item = channel?.item;
  const itemLink = channel && item ? (channel.kind === "task" ? `/task/${item}` : channel.kind === "issue" ? `/issue/${item}` : channel.kind === "delivery" ? `/issue/${item}` : null) : null;

  return (
    <main className={`page chat-page${open ? " has-channel" : ""}${threadKey ? " has-thread" : ""}`}>
      <div className="chat-layout">
        <nav className="chat-channels" aria-label="频道">
          <h1 className="chat-heading">聊天 {unread.data && unread.data.total > 0 && <span className="unread" aria-label={`${unread.data.total} 条未读`}>{unread.data.total}</span>}</h1>
          <TextInput size="xs" placeholder="搜索频道、成员（T1444、B313、林舟）" aria-label="搜索频道" value={q} onChange={(e) => setQ(e.currentTarget.value)} rightSection={<button type="button" className="link-btn" onClick={() => setAll(!all)}>{all ? "只看热门的" : "全部"}</button>} />
          <p className="chat-group">直接消息</p>
          {channels.data?.direct.map((ch) => (
            <ChannelRow key={ch.id} ch={ch} open={open === ch.id} onOpen={() => setSearch(ch.id)} />
          ))}
          <Menu position="bottom-start" withinPortal>
            <Menu.Target>
              <Button size="compact-xs" variant="subtle">＋ 新私信</Button>
            </Menu.Target>
            <Menu.Dropdown>
              <TextInput size="xs" aria-label="找成员" placeholder="找成员" value={newDirect} onChange={(e) => setNewDirect(e.currentTarget.value)} />
              {members.filter((u) => !newDirect || u.name.includes(newDirect) || u.id.includes(newDirect)).map((u) => (
                <Menu.Item key={u.id} onClick={() => startDirect(u.id)}>{u.name}{u.roleLabel ? ` · ${u.roleLabel}` : ""}</Menu.Item>
              ))}
            </Menu.Dropdown>
          </Menu>
          {channels.data && channels.data.sprint.length > 0 && <p className="chat-group">Sprint</p>}
          {channels.data?.sprint.map((ch) => <ChannelRow key={ch.id} ch={ch} open={open === ch.id} onOpen={() => setSearch(ch.id)} />)}
          {channels.data && channels.data.delivery.length > 0 && <p className="chat-group">交付</p>}
          {channels.data?.delivery.map((ch) => <ChannelRow key={ch.id} ch={ch} open={open === ch.id} onOpen={() => setSearch(ch.id)} />)}
          {channels.data && channels.data.issues.length > 0 && <p className="chat-group">事项</p>}
          {channels.data?.issues.map((it) => (
            <div key={it.channel.id} className="chat-issue">
              <ChannelRow ch={it.channel} open={open === it.channel.id} onOpen={() => setSearch(it.channel.id)} />
              {it.tasks.map((t) => <div key={t.id} className="chat-task"><ChannelRow ch={t} open={open === t.id} onOpen={() => setSearch(t.id)} /></div>)}
            </div>
          ))}
          {channels.data?.more && <p className="muted">更多事项：在上面搜索。</p>}
        </nav>

        {open ? (
          <section className="chat-main">
            <button type="button" className="chat-back" onClick={() => setSearch(undefined)} aria-label="返回频道列表">← 频道</button>
            {chan.isLoading && <p className="muted">正在读取</p>}
            {chan.error && <p role="alert" className="refused">{(chan.error as Error).message}</p>}
            {channel && (
              <>
                <header className="chat-title-row">
                  <h2>#{channel.title}</h2>
                  {channel.state_label && <span className="muted">{channel.state_label}</span>}
                  {channel.closed && <span className="chat-closed">只可线程回复</span>}
                  {itemLink && <Link to={itemLink} aria-label="在事项中打开">↗</Link>}
                  <Menu position="bottom-end" withinPortal>
                    <Menu.Target><Button size="compact-xs" variant="default" aria-label="频道设置">设置</Button></Menu.Target>
                    <Menu.Dropdown>
                      <Menu.Label>仅线程回复</Menu.Label>
                      <Menu.Item onClick={() => void setting({ thread_only: true })}>on</Menu.Item>
                      <Menu.Item onClick={() => void setting({ thread_only: false })}>off</Menu.Item>
                      <Menu.Item onClick={() => void setting({ thread_only: null })}>default</Menu.Item>
                      <Menu.Label>慢速秒数</Menu.Label>
                      <Menu.Item onClick={() => void setting({ slow_seconds: null })}>default</Menu.Item>
                      <Menu.Item onClick={() => void setting({ slow_seconds: 3 })}>3</Menu.Item>
                    </Menu.Dropdown>
                  </Menu>
                </header>
                {settingsError && <p className="refused" role="alert">{settingsError}</p>}
                {channel.thread_only && !threadKey && <p className="muted">只接受线程回复：点一条消息的「回复」</p>}
                {mirror && <p className="muted">{READ_ONLY}</p>}
                <div className="chat-messages" role="log" aria-live="polite" aria-label="消息" ref={logRef}>
                  {more && <p className="muted">还有更多消息。</p>}
                  {messages.map((m, i) => {
                    const day = dayLabel(m.at);
                    const prev = i > 0 ? dayLabel(messages[i - 1]!.at) : null;
                    return (
                      <div key={m.key}>
                        {day !== prev && <p className="chat-day muted">{day}</p>}
                        <Message m={m} onReply={(k) => openThread(k)} onOpenThread={(k) => openThread(k)} onDecide={onDecide} onEdit={onEdit} onWithdraw={onWithdraw} />
                      </div>
                    );
                  })}
                  {!messages.length && !chan.isLoading && <p className="muted">还没有消息。</p>}
                </div>
                <Composer channel={channel} threadOnly={channel.thread_only} mirror={mirror} onSent={() => { chan.refetch(); channels.refetch(); setReload((n) => n + 1); }} />
              </>
            )}
          </section>
        ) : (
          <section className="chat-main chat-none"><p className="muted">在左边选一个频道，或开始一条新私信。</p></section>
        )}
        {open && threadKey && channel && (
          <ThreadPanel rootKey={threadKey} channel={channel} mirror={mirror} onClose={closeThread} onDecide={onDecide} onChanged={() => { channels.refetch(); chan.refetch(); }} onEdit={onEdit} onWithdraw={onWithdraw} />
        )}
      </div>
    </main>
  );
}
