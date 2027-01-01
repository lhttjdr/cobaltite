import { Button, Radio, Textarea, Tooltip } from "@mantine/core";
import { type ReactNode, useState } from "react";
import { canWrite, versionOf } from "./api/change";
import type { Head, Sprint } from "./api/types";
import { Ask } from "./change";
import { READ_ONLY } from "./ui";

/** A button which opens its dialog, or is grey and says why. */
function Act({ label, stop, dialog }: { label: string; stop: string | null; dialog: (close: () => void) => ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Tooltip label={stop} disabled={!stop}>
        <span>
          <Button size="xs" variant="default" disabled={stop != null} onClick={() => setOpen(true)}>
            {label}
          </Button>
        </span>
      </Tooltip>
      {open && dialog(() => setOpen(false))}
    </>
  );
}

const words = (f: FormData, name: string) => String(f.get(name) ?? "").trim();

export const GoalButton = ({ head, sprint }: { head: Head; sprint: Sprint }) => (
  <Act
    label={sprint.goal ? "改目标" : "写目标"}
    stop={canWrite(head) ? null : READ_ONLY}
    dialog={(close) => (
      <Ask title={`Sprint ${sprint.id} 的目标`} action="保存" close={close} read={versionOf(sprint)} change={(f, version) => ({ what: "goal", sprint: sprint.id, goal: words(f, "goal"), version })}>
        <Textarea name="goal" label="目标" required autosize minRows={2} defaultValue={sprint.goal ?? ""} />
      </Ask>
    )}
  />
);

export function StartSprint({ head, sprint, running }: { head: Head; sprint: Sprint; running: string | null }) {
  const stop = !canWrite(head) ? READ_ONLY : running ? `Sprint ${running} 还在进行，先结束它` : sprint.issues.length ? null : "还没有事项";
  return (
    <Act
      label="开始 Sprint"
      stop={stop}
      dialog={(close) => (
        <Ask title={`开始 Sprint ${sprint.id}`} action="开始" close={close} read={versionOf(sprint)} change={(_, version) => ({ what: "start", sprint: sprint.id, version })}>
          <p>
            {sprint.issues.length} 个事项。{sprint.goal ? `目标：${sprint.goal}` : "还没有写目标。"}
          </p>
        </Ask>
      )}
    />
  );
}

export const EndSprint = ({ head, sprint, version: read }: { head: Head; sprint: string; version: number | undefined }) => (
  <Act
    label="结束 Sprint"
    stop={canWrite(head) ? null : READ_ONLY}
    dialog={(close) => (
      <Ask title={`结束 Sprint ${sprint}`} action="结束" close={close} read={read} change={(f, version) => ({ what: "end", sprint, reached: f.get("reached") === "yes", why: words(f, "why") || undefined, version })}>
        <p>没有完成的事项回到待办，状态不变。</p>
        <Radio.Group name="reached" label="目标达到了吗？">
          <Radio value="yes" label="达到了" mt="xs" required />
          <Radio value="no" label="没有" mt="xs" required />
        </Radio.Group>
        <Textarea name="why" label="说明" autosize minRows={2} mt="sm" />
      </Ask>
    )}
  />
);

/** Where an issue can stand: a sprint, or with the id "" the backlog. */
export type Place = { id: string; label: string; sprint: Sprint | null };

/** Into a sprint, out of it, or from one to another. Once its goal stands, a running sprint asks why (4.4). */
export function MoveIssue({ issue, version: read, from, to, close }: { issue: string; version: number | undefined; from: Place; to: Place; close: () => void }) {
  const fixed = [from, to].some((p) => p.sprint?.state === "running" && p.sprint.goal);
  return (
    <Ask
      title={`${issue} 移到 ${to.label}`}
      action="移动"
      close={close}
      read={read}
      change={(f, version) => ({ what: to.sprint ? "choose" : "remove", sprint: to.sprint?.id ?? from.id, issue, why: words(f, "why") || undefined, version })}
    >
      <p>
        {from.label} → {to.label}
      </p>
      {fixed && <Textarea name="why" label="原因" description="Sprint 已经开始，目标已定" required autosize minRows={2} />}
    </Ask>
  );
}
