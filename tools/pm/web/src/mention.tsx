import { Combobox, type ComboboxStore, Textarea, type TextareaProps, useCombobox } from "@mantine/core";
import { useEffect, useMemo, useRef, useState } from "react";
import type { User } from "./api/client";
import { useTeam } from "./api/people";
import type { Issue, Named, Task } from "./api/types";
import { MemberName, RoleName } from "./member";
import { RoleBadge } from "./role-badge";

/** Who worked at an issue: users as far as the server names them, and the roles with what they did. */
export interface Worked {
  users: Set<string>;
  roles: Map<string, { label: string; kinds: Set<string> }>;
}

export function workedAt(issue: Pick<Issue, "tasks">): Worked {
  const users = new Set<string>();
  const roles: Worked["roles"] = new Map();
  const add = (role: Named | null, task: Task) => {
    if (!role) return;
    const known = roles.get(role.id) ?? { label: role.label, kinds: new Set() };
    known.kinds.add(task.kind.label);
    roles.set(role.id, known);
  };
  for (const t of issue.tasks) {
    if (t.holder?.user) users.add(t.holder.user);
    add(t.holder && { id: t.holder.role, label: t.holder.role_label }, t);
    add(t.handed_over_by, t);
    for (const e of t.events) {
      if (e.by) users.add(e.by);
      add(e.role, t);
    }
  }
  return { users, roles };
}

/** What can be named: a member or a role. `id` is what the server gets, `name` what stands in the text. */
export interface Choice {
  id: string;
  name: string;
  roleId: string | null;
  role: string | null;
  about: string;
  sign: string | null;
  group: (typeof GROUPS)[number];
}

const GROUPS = ["做过这个事项", "成员", "角色"] as const;
const doing = (u: User) => (u.state === "free" ? "空闲" : u.state === "working" ? `在做 ${u.task}` : u.state === "waiting" ? `${u.task} 等评审` : "");

/** First who worked here, then the project manager, those of the roles which worked here, and the others, then the roles. Work without a name is told only at its role. */
export function choicesOf(users: User[], worked: Worked): Choice[] {
  const team = users.filter((u) => u.active !== 0 && u.kind !== "system");
  const here = (u: User) => worked.users.has(u.id) || worked.users.has(u.name);
  const order = [...new Set(["pm", ...worked.roles.keys(), ...team.map((u) => u.role ?? "")])];
  const rank = (u: User) => (u.kind === "human" ? order.length : order.indexOf(u.role ?? ""));
  const member = (u: User): Choice => ({
    id: u.id, name: u.name, roleId: u.role, role: u.role ? u.roleLabel || u.role : null, about: doing(u), sign: u.kind === "human" ? "您" : u.role === "pm" ? "项目经理" : null, group: here(u) ? "做过这个事项" : "成员",
  });
  const members = team.toSorted((a, b) => Number(here(b)) - Number(here(a)) || rank(a) - rank(b)).map(member);
  const roles = order.filter((r) => team.some((u) => u.role === r)).map((id): Choice => {
    const did = worked.roles.get(id);
    const label = team.find((u) => u.role === id && u.roleLabel)?.roleLabel || id;
    return { id, name: label, roleId: null, role: null, about: did ? `做过${[...did.kinds].join("、")}` : `${team.filter((u) => u.role === id).length} 人`, sign: null, group: "角色" };
  });
  const all = [...members, ...roles];
  return GROUPS.flatMap((g) => all.filter((c) => c.group === g));
}

/** By name, pinyin (`lin-zhou`, `linzhou`, `zhou`, `lz`) or role; in each group those with the name before those with the role. */
export function matching(all: Choice[], query: string): Choice[] {
  const q = query.toLowerCase();
  if (!q) return all;
  if (/\s/.test(q)) return all.filter((c) => c.name.toLowerCase().startsWith(q) && c.name.length > q.length);
  const parts = (c: Choice) => c.id.split("-");
  const named = (c: Choice) =>
    c.name.toLowerCase().includes(q) || c.id.startsWith(q) || parts(c).join("").startsWith(q) || parts(c).some((p) => p.startsWith(q)) || (c.role != null && parts(c).map((p) => p[0]).join("").startsWith(q));
  const found = [...all.filter(named), ...all.filter((c) => !named(c) && c.role?.toLowerCase().includes(q))];
  return GROUPS.flatMap((g) => found.filter((c) => c.group === g));
}

/** The word behind the @ in which the cursor stands. */
export function asked(text: string, cursor: number): { from: number; query: string } | null {
  const m = /(?:^|[^\w@.])@([^\s@，。、；：！？,;:!?]{0,20}(?: [^\s@，。、；：！？,;:!?]{0,20})?)$/.exec(text.slice(0, cursor));
  return m ? { from: cursor - m[1]!.length - 1, query: m[1]! } : null;
}

/** `@林舟` is `@lin-zhou` for the server; the longer names first, as one can begin with another. */
export function written(text: string, all: Choice[]) {
  const names = new Map(all.map((c) => [c.name, c.id]));
  const words = [...names.keys()].sort((a, b) => b.length - a.length).map((n) => n.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  return words.length ? text.replace(new RegExp(`(?<![\\w@.])@(${words.join("|")})`, "g"), (_, n: string) => `@${names.get(n)}`) : text;
}

export function useChoices(worked: Worked) {
  const team = useTeam();
  return { all: useMemo(() => choicesOf(team.data ?? [], worked), [team.data, worked]), empty: team.data ? null : team.isError ? "读不到成员" : "正在读取成员" };
}

const step = (box: ComboboxStore, key: string) => (key === "ArrowDown" ? box.selectNextOption() : box.selectPreviousOption());

/** A field in which @ opens the list of the members and roles. */
export function MentionArea({ all, empty, value, onText, onKeyDown, ...rest }: Omit<TextareaProps, "value"> & { all: Choice[]; empty: string | null; value: string; onText: (text: string) => void }) {
  const box = useCombobox();
  const field = useRef<HTMLTextAreaElement>(null);
  const [at, setAt] = useState<{ from: number; query: string } | null>(null);
  const [cursor, setCursor] = useState<number | null>(null);
  const found = at ? matching(all, at.query) : [];
  // Without the list of the members it says why; a word which nobody has is just a word.
  const open = at != null && (found.length > 0 || empty != null);
  const look = () => {
    const f = field.current;
    setAt(f && f.selectionStart === f.selectionEnd ? asked(f.value, f.selectionStart) : null);
  };
  useEffect(() => {
    if (open) box.openDropdown();
    else box.closeDropdown();
  }, [open]);
  useEffect(() => {
    if (open) box.selectFirstOption();
  }, [open, at?.query, all]);
  // The cursor goes behind the name once this stands in the field.
  useEffect(() => {
    if (cursor == null) return;
    field.current?.focus();
    field.current?.setSelectionRange(cursor, cursor);
    setCursor(null);
  }, [cursor]);
  const take = (id: string) => {
    const c = found.find((c) => c.id === id);
    if (!c || !at) return;
    const behind = value.slice(at.from + 1 + at.query.length);
    const name = `@${c.name}${behind.startsWith(" ") ? "" : " "}`;
    onText(value.slice(0, at.from) + name + behind);
    setAt(null);
    setCursor(at.from + 1 + c.name.length + 1);
  };
  const groups = [...new Set(found.map((c) => c.group))];
  return (
    <Combobox store={box} onOptionSubmit={take} position="bottom-start" width={420} withinPortal>
      <Combobox.Target withKeyboardNavigation={false}>
        <Textarea
          {...rest}
          ref={field}
          value={value}
          onChange={(e) => {
            onText(e.currentTarget.value);
            look();
          }}
          onSelect={look}
          onBlur={() => setAt(null)}
          onKeyDown={(e) => {
            // While Chinese is typed, the keys are of the input method.
            if (open && !e.nativeEvent.isComposing) {
              if (e.key === "ArrowDown" || e.key === "ArrowUp") step(box, e.key);
              else if (e.key === "Enter" || e.key === "Tab") box.clickSelectedOption();
              else if (e.key === "Escape") setAt(null);
              else { onKeyDown?.(e); return; }
              e.preventDefault();
              return;
            }
            onKeyDown?.(e);
          }}
        />
      </Combobox.Target>
      <Combobox.Dropdown onMouseDown={(e) => e.preventDefault()}>
        <Combobox.Options mah={300} style={{ overflowY: "auto" }} aria-label="成员和角色">
          {!found.length && <Combobox.Empty>{empty}</Combobox.Empty>}
          {groups.map((g) => (
            <Combobox.Group key={g} label={g}>
              {found.filter((c) => c.group === g).map((c) => (
                <Combobox.Option key={c.id} value={c.id} className="choice-row">
                  <span>
                    {c.name}
                    {c.roleId && <> <span className="muted">·</span> <RoleBadge id={c.roleId} label={c.role ?? undefined} /></>}
                    {c.sign && c.sign !== c.role && <b className="sign">{c.sign}</b>}
                  </span>
                  <span className="muted">{c.about}</span>
                </Combobox.Option>
              ))}
            </Combobox.Group>
          ))}
        </Combobox.Options>
      </Combobox.Dropdown>
    </Combobox>
  );
}

/** `@lin-zhou` in a text, by the name of the member or role; what nobody is called stays as it is. */
export function Mention({ id }: { id: string }) {
  const { data: team } = useTeam();
  if (team?.some((u) => u.id === id)) return <span className="mention"><MemberName id={id} at="@" /></span>;
  if (team?.some((u) => u.role === id)) {
    const label = team.find((u) => u.role === id && u.roleLabel)?.roleLabel || id;
    return <span className="mention"><RoleName id={id}>{`@${label}`}</RoleName></span>;
  }
  return `@${id}`;
}
