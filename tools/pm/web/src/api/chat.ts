import { useQuery } from "@tanstack/react-query";
import { ApiError, get } from "./client";
import type { ChannelAnswer, ChannelsAnswer, InboxAnswer, MessagesAnswer, ReadChat, ThreadAnswer, UnreadAnswer } from "./types";

export const chat = {
  channels: (q?: string, all?: boolean) => get<ChannelsAnswer>(`/api/chat/channels?${new URLSearchParams({ ...(q ? { q } : {}), ...(all ? { all: "1" } : {}) })}`),
  channel: (id: string) => get<ChannelAnswer>(`/api/chat/channels/${encodeURIComponent(id)}`),
  messages: (id: string, more: { after_chat?: number; after_entry?: number; before_chat?: number; before_entry?: number; limit?: number } = {}) => {
    const p = new URLSearchParams();
    for (const [k, v] of Object.entries(more)) if (v != null) p.set(k, String(v));
    const q = p.toString();
    return get<MessagesAnswer>(`/api/chat/channels/${encodeURIComponent(id)}/messages${q ? `?${q}` : ""}`);
  },
  thread: (key: string) => get<ThreadAnswer>(`/api/chat/messages/${encodeURIComponent(key)}`),
  unread: () => get<UnreadAnswer>("/api/chat/unread"),
  inbox: (all = false) => get<InboxAnswer>(`/api/chat/inbox${all ? "?all=1" : ""}`),
};
export const useChatChannels = (q?: string, all?: boolean) => useQuery({ queryKey: ["chat-channels", q, all], queryFn: () => chat.channels(q, all), refetchInterval: 10_000, retry: false });
export const useChatUnread = () => useQuery({ queryKey: ["chat-unread"], queryFn: chat.unread, refetchInterval: 10_000, retry: false, placeholderData: (was) => was });

let keys = 0;
function newKey() {
  keys += 1;
  return `c${Date.now().toString(36)}-${keys}-${Math.random().toString(36).slice(2, 10)}`;
}
export const freshKey = newKey;

async function send<T>(method: string, path: string, body: unknown, key?: string): Promise<T> {
  let answer: Response;
  try {
    answer = await fetch(path, {
      method,
      headers: { "Content-Type": "application/json", "X-PM-Request": "1", ...(key ? { "Idempotency-Key": key } : {}) },
      body: JSON.stringify(body),
    });
  } catch {
    throw new ApiError(0, "服务没有回应，不知道有没有改。请再试一次，不会改两遍。");
  }
  const said = await answer.json().catch(() => null);
  if (!answer.ok) throw new ApiError(answer.status, [said?.message ?? `服务回答 ${answer.status}`, ...(said?.details ?? [])].join("\n"));
  return said as T;
}

export const postMessage = (body: { channel?: string; to?: string; thread?: string; text: string; ask?: { options?: string[]; recommend?: string } }, key?: string) =>
  send<{ number: number; key: string; channel: string; change: number | null }>("POST", "/api/chat/messages", body, key);
export const decideMessage = (key: string, body: { option?: number; words?: string }) =>
  send<{ key: string; number: number; change: number | null }>("POST", `/api/chat/messages/${encodeURIComponent(key)}/decide`, body);
export const readChat = (body: Partial<ReadChat>) => send<{ unread: number; marked: number; change: number | null }>("POST", "/api/chat/read", body);
export const editMessage = (key: string, body: { text: string; version: number }) => send("POST", `/api/chat/messages/${encodeURIComponent(key)}/edit`, body);
export const withdrawMessage = (key: string, body: { version: number }) => send("POST", `/api/chat/messages/${encodeURIComponent(key)}/withdraw`, body);
export const settingsOf = (channel: string, body: { thread_only?: boolean | null; slow_seconds?: number | null }) =>
  send<{ channel: string; thread_only: boolean; slow_seconds: number }>("POST", `/api/chat/channels/${encodeURIComponent(channel)}/settings`, body);

