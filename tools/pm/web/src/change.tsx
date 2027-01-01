import { Button, Checkbox, Group, Modal, Select, Textarea, TextInput } from "@mantine/core";
import { type FormEvent, type ReactNode, useState } from "react";
import { type Change, newKey, useChange, versionOf } from "./api/change";
import { ApiError, useIssue, useUsers } from "./api/client";
import type { Flag, Need, Task, Transition } from "./api/types";
import { Names } from "./links";
import { nameAndRole, RoleBadge } from "./role-badge";
import { issueOf, READ_ONLY, State, useLabels, Waits } from "./ui";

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

/**
 * A dialog which sends one change: what the server says when it refuses stands in it, and it stays open.
 * `read` is the version which the user saw when he opened it. Was the item changed since, he is told what is there now, and does it again on that.
 */
export function Ask({
  title,
  action,
  close,
  read,
  ready = true,
  change,
  children,
}: {
  title: ReactNode;
  action: string;
  close: () => void;
  read?: number;
  /** False: something in it is still to be done, and it cannot be sent. */
  ready?: boolean;
  change: (form: FormData, version: number | undefined) => Change;
  children?: ReactNode;
}) {
  const { state } = useLabels();
  const [version, setVersion] = useState(read);
  const send = useChange(close);
  // One key for the same words: a second try after a lost answer is the same change, other words are another one.
  const [sent, setSent] = useState({ text: "", key: "" });
  const current = send.error instanceof ApiError ? send.error.current : null;
  const submit = (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const c = change(new FormData(e.currentTarget), version);
    const text = JSON.stringify(c);
    const key = text === sent.text ? sent.key : newKey();
    setSent({ text, key });
    send.mutate(
      { change: c, key },
      {
        onError: (error) => {
          if (error instanceof ApiError && error.current) setVersion(error.current.version);
        },
      },
    );
  };
  return (
    <Modal opened onClose={close} title={title}>
      <form onSubmit={submit}>
        {children}
        {send.error && (
          <div className="refused" role="alert">
            {send.error.message}
            {current?.state && <p>现在是：{state(current.state)}</p>}
            {current && "goal" in current && <p>现在的目标：{current.goal ?? "没有"}</p>}
          </div>
        )}
        <Group justify="flex-end" gap="xs" mt="md">
          <Button variant="default" size="xs" onClick={close}>
            取消
          </Button>
          <Button type="submit" size="xs" disabled={!ready} loading={send.isPending}>
            {current ? `仍然${action}` : action}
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
  const team = (users.data?.users ?? []).filter((u) => u.active !== 0 && u.role != null && transition.roles.includes(u.role));
  const [ticked, setTicked] = useState<string[]>([]);
  return (
    <Ask
      title={`${transition.label}：${task.id} ${task.kind.label}`}
      action={transition.label}
      close={close}
      read={versionOf(task)}
      ready={transition.confirm.every((c) => ticked.includes(c.id))}
      change={(f, version) => ({
        what: "move",
        task: task.id,
        transition: transition.id,
        to: transition.to,
        counts: transition.counts,
        user: word(f, "user"),
        why: word(f, "why"),
        text: word(f, "text"),
        commit: word(f, "commit"),
        confirm: ticked.length ? ticked : undefined,
        version,
      })}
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
          data={team.map((u) => ({ value: u.id, label: nameAndRole(u.name, u.role_label, u.role), disabled: !u.free }))}
          renderOption={({ option }) => {
            const u = team.find((x) => x.id === option.value);
            return u ? (
              <>
                {u.name} <span className="muted">·</span> <RoleBadge id={u.role!} label={u.role_label ?? undefined} />
              </>
            ) : (
              option.label
            );
          }}
          nothingFoundMessage="没有这个成员"
        />
      )}
      {needs("summary") && <Textarea name="text" label="要点" description="做了什么，几句话" required autosize minRows={3} />}
      {transition.confirm.length > 0 && (
        <Checkbox.Group label="请确认" value={ticked} onChange={setTicked} my="sm">
          {transition.confirm.map((c) => (
            <Checkbox key={c.id} value={c.id} label={c.label} mt={6} />
          ))}
        </Checkbox.Group>
      )}
      {transition.id === "push" && <TextInput name="commit" label="提交号" description="推送的提交。不写就是 main 现在的提交" />}
      {needs("reason") && <Textarea name="why" label="原因" required autosize minRows={3} />}
      {transition.hint && <p className="hint"><Names>{transition.hint}</Names></p>}
    </Ask>
  );
}

/** 受阻: set it with its reason, or take it away. A flag of the issue is taken away at the issue, wherever it is shown. */
export function FlagDialog({ item, flag, close }: { item: string; flag: Flag | null; close: () => void }) {
  if (flag) {
    const at = flag.of_issue ? issueOf(item) : item;
    return (
      <Ask title={`解除受阻：${at}`} action="解除" close={close} change={(f) => ({ what: "unflag", item: at, why: word(f, "why") })}>
        <p><Waits flag={flag} /></p>
        <Textarea name="why" label="说明" description="可以不写" autosize minRows={2} />
      </Ask>
    );
  }
  return (
    <Ask title={`标记受阻：${item}`} action="标记" close={close} change={(f) => ({ what: "flag", item, why: word(f, "why") ?? "", for: word(f, "for") })}>
      <Textarea name="why" label="原因" required autosize minRows={2} />
      <TextInput name="for" label="等什么" description="事项编号、成员，或几个字。可以不写" mt="sm" />
    </Ask>
  );
}

/** A card was dropped on a column: the transition which leads there is that of the server, so the task is asked first. */
export function DropDialog({ task: id, to, column, close }: { task: string; to: string[]; column: string; close: () => void }) {
  const issue = useIssue(issueOf(id));
  const { state } = useLabels();
  const task = issue.data?.tasks.find((t) => t.id === id);
  const transition = task?.transitions.find((t) => to.includes(t.to));
  // Not read yet, or not since the last change.
  if (!issue.error && (!task || (!transition && issue.isFetching))) return null;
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
