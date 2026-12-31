import { Button, Group, Modal, Select, Textarea } from "@mantine/core";
import { type FormEvent, type ReactNode, useState } from "react";
import { type Change, newKey, useChange } from "./api/change";
import { useIssue, useUsers } from "./api/client";
import type { Need, Task, Transition } from "./api/types";
import { issueOf, READ_ONLY, State, useLabels } from "./ui";

export const NEED: Record<Need, string> = {
  reason: "要写原因",
  own: "自己的任务",
  other_user: "不是自己做的",
  later: "由后面任务的人退回",
  free: "没有受阻",
  before_done: "前面的任务已完成",
  parts_done: "下级事项已完成",
  carried_done: "包含的事项已完成",
  checks: "检查要通过",
  summary: "要写要点",
  for: "要写等什么",
  mirror: READ_ONLY,
};

/** Why a transition cannot be done now. */
export const STOPPED: Record<Need, string> = {
  ...NEED,
  free: "受阻",
  before_done: "前面的任务还没有完成",
  parts_done: "下级事项还没有完成",
  carried_done: "包含的事项还没有完成",
  other_user: "是自己做的",
  own: "不是自己的任务",
};

/** A dialog which sends one change: what the server says when it refuses stands in it, and it stays open. */
export function Ask({ title, action, close, change, children }: { title: string; action: string; close: () => void; change: (form: FormData) => Change; children?: ReactNode }) {
  const send = useChange(close);
  // One key for the same words: a second try after a lost answer is the same change, other words are another one.
  const [sent, setSent] = useState({ text: "", key: "" });
  const submit = (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const c = change(new FormData(e.currentTarget));
    const text = JSON.stringify(c);
    const key = text === sent.text ? sent.key : newKey();
    setSent({ text, key });
    send.mutate({ change: c, key });
  };
  return (
    <Modal opened onClose={close} title={title}>
      <form onSubmit={submit}>
        {children}
        {send.error && (
          <p className="refused" role="alert">
            {send.error.message}
          </p>
        )}
        <Group justify="flex-end" gap="xs" mt="md">
          <Button variant="default" size="xs" onClick={close}>
            取消
          </Button>
          <Button type="submit" size="xs" loading={send.isPending}>
            {action}
          </Button>
        </Group>
      </form>
    </Modal>
  );
}

const word = (f: FormData, name: string) => String(f.get(name) ?? "").trim() || undefined;

/** A transition of a task: asks for what it needs from the user. */
export function MoveDialog({ task, transition, close }: { task: Task; transition: Transition; close: () => void }) {
  const { state } = useLabels();
  const users = useUsers();
  const needs = (n: Need) => transition.needs.includes(n);
  // Who begins a task for somebody names him (4.1).
  const names = needs("own") && task.category === "todo";
  return (
    <Ask
      title={`${transition.label}：${task.id} ${task.kind.label}`}
      action={transition.label}
      close={close}
      change={(f) => ({ what: "move", task: task.id, transition: transition.id, user: word(f, "user"), why: word(f, "why"), text: word(f, "text") })}
    >
      <p>
        <State id={task.state} category={task.category} /> → {state(transition.to)}
      </p>
      {names && (
        <Select
          name="user"
          label="交给谁"
          required
          searchable
          placeholder={users.isError ? "读不到成员" : "选一个成员"}
          data={(users.data?.users ?? []).map((u) => ({ value: u.id, label: u.name, disabled: !u.free }))}
          nothingFoundMessage="没有这个成员"
        />
      )}
      {needs("summary") && <Textarea name="text" label="要点" description="做了什么，几句话" required autosize minRows={3} />}
      {needs("reason") && <Textarea name="why" label="原因" required autosize minRows={3} />}
    </Ask>
  );
}

/** A card was dropped on a column: the transition which leads there is that of the server, so the task is asked first. */
export function DropDialog({ task: id, to, column, close }: { task: string; to: string[]; column: string; close: () => void }) {
  const issue = useIssue(issueOf(id));
  const { state } = useLabels();
  const task = issue.data?.tasks.find((t) => t.id === id);
  if (!task && !issue.error) return null;
  const transition = task?.transitions.find((t) => to.includes(t.to));
  if (task && transition && !transition.refused) return <MoveDialog task={task} transition={transition} close={close} />;
  return (
    <Modal opened onClose={close} title={id}>
      <p role="alert">
        {!task ? issue.error?.message ?? `没有任务 ${id}。` : transition?.refused ? `现在不能“${transition.label}”：${STOPPED[transition.refused]}` : `工作流不允许：${state(task.state)} → ${column}`}
      </p>
      <Group justify="flex-end">
        <Button size="xs" variant="default" onClick={close}>
          关闭
        </Button>
      </Group>
    </Modal>
  );
}
