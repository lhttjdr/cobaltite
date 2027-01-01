import { Button, Checkbox, Group, Select, Textarea, TextInput } from "@mantine/core";
import { getRouteApi, Link, useLocation } from "@tanstack/react-router";
import { type ReactNode, useEffect, useState } from "react";
import { canWrite, versionOf } from "./api/change";
import type { Named } from "./api/types";
import { type Member, type MemberPage, type People, type RolePage, useMember, usePeople, useRole } from "./api/people";
import { Ask } from "./change";
import { Names } from "./links";
import { MemberName } from "./member";
import { RoleBadge, RoleLegend } from "./role-badge";
import { age, Epic, hours, IdLink, Loaded, READ_ONLY, ReadOnly, State, when, worked } from "./ui";

const STATE = { free: "空闲", working: "工作中", waiting: "等评审", retired: "已离开" } as const;
const SIGN: Record<string, string> = { LOST: "已停下，没有交付", RETURNED: "退回了，还没有告诉他", STALE: "很久没有动静", quiet: "有一阵没有动静" };
const word = (f: FormData, name: string) => String(f.get(name) ?? "").trim();

/** `lin-zhou` of 林舟. The table of the readings is large, so it is fetched when somebody is added. */
export async function idOf(name: string) {
  const { pinyin } = await import("pinyin-pro");
  const parts = pinyin(name, { toneType: "none", type: "array", surname: "head", nonZh: "consecutive", v: true });
  return parts.join("-").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
}

/** 添加 or 改. The id is proposed from the name until somebody writes in it; once stored it is fixed. */
export function MemberDialog({ data, member, role, close }: { data: Pick<People, "roles" | "epics">; member?: Member; role?: string; close: () => void }) {
  const [name, setName] = useState(member?.name ?? "");
  const [id, setId] = useState<string | null>(null);
  const [proposed, propose] = useState("");
  const [inRole, setRole] = useState<string | null>(member?.role.id ?? role ?? null);
  const [good, setGood] = useState(member?.good_at.map((e) => e.id) ?? []);
  useEffect(() => {
    if (member) return;
    let old = false;
    void idOf(name.trim()).then((p) => !old && propose(p), () => {});
    return () => {
      old = true;
    };
  }, [name, member]);
  const busy = member?.task != null;
  return (
    <Ask
      title={member ? <span className="member-name">改成员：{member.name}<RoleBadge id={member.role.id} label={member.role.label} /></span> : "添加成员"}
      action={member ? "保存" : "添加"}
      close={close}
      read={versionOf(member)}
      ready={inRole != null}
      change={(f, version) => {
        const entry = { name: name.trim(), role: inRole!, good_at: good, why: word(f, "why") };
        return member ? { what: "person_set", id: member.id, ...entry, version } : { what: "person_add", id: word(f, "id"), ...entry };
      }}
    >
      <TextInput label="名字" required value={name} onChange={(e) => setName(e.currentTarget.value)} data-autofocus />
      <TextInput
        name="id"
        label="编号"
        description={member ? "定了就不变" : "在命令里和 @ 后面用，存了以后不能改"}
        required
        disabled={!!member}
        pattern="[a-z][a-z0-9]*(-[a-z0-9]+)*"
        title="小写字母、数字和连字符，字母开头"
        value={member?.id ?? id ?? proposed}
        onChange={(e) => setId(e.currentTarget.value)}
        mt="sm"
      />
      <Select
        label="角色"
        description={busy ? `在做 ${member.task}，不能换角色` : undefined}
        required
        searchable
        disabled={busy}
        placeholder="选一个角色"
        data={data.roles.map((r) => ({ value: r.id, label: `${r.label} · ${r.agent.type}${r.agent.builtin ? "（内置）" : ""}` }))}
        value={inRole}
        onChange={setRole}
        mt="sm"
      />
      <Checkbox.Group label="擅长" description="派工时优先，可以不选" value={good} onChange={setGood} mt="sm">
        <Group gap="xs" mt={6}>{data.epics.map((e) => <Checkbox key={e.id} value={e.id} label={e.label} size="xs" />)}</Group>
      </Checkbox.Group>
      <Textarea name="why" label="原因" required autosize minRows={2} mt="sm" />
    </Ask>
  );
}

/** 离开 or 回来. */
export function LeaveDialog({ member, close }: { member: Member; close: () => void }) {
  const leaves = member.active;
  return (
    <Ask
      title={<span className="member-name">{leaves ? "离开：" : "回来："}{member.name}<RoleBadge id={member.role.id} label={member.role.label} /></span>}
      action={leaves ? "离开" : "回来"}
      close={close}
      read={versionOf(member)}
      change={(f, version) => ({ what: leaves ? "person_retire" : "person_activate", id: member.id, why: word(f, "why"), version })}
    >
      <p>{leaves ? "以后不能派工，也不能用 @ 提到。做过的事项、评审和评论都留着，名字不给别人。" : "记录接着用，可以再派工。"}</p>
      <Textarea name="why" label="原因" required autosize minRows={2} data-autofocus />
    </Ask>
  );
}

/** 改, 离开 and 回来, each with its dialog. */
function Actions({ data, member }: { data: Pick<People, "roles" | "epics">; member: Member }) {
  const [open, setOpen] = useState<"set" | "leave" | null>(null);
  const busy = member.active && member.task != null;
  const stop = busy ? `在做 ${member.task}，交出以后才能离开` : undefined;
  return (
    <span className="acts">
      {member.active && (
        <Button size="compact-xs" variant="subtle" color="gray" aria-label={`改 ${member.name}`} onClick={() => setOpen("set")}>
          改
        </Button>
      )}
      <Button size="compact-xs" variant="subtle" color="gray" disabled={stop != null} title={stop} aria-label={`${member.active ? "离开" : "回来"} ${member.name}`} onClick={() => setOpen("leave")}>
        {member.active ? "离开" : "回来"}
      </Button>
      {open === "set" && <MemberDialog data={data} member={member} close={() => setOpen(null)} />}
      {open === "leave" && <LeaveDialog member={member} close={() => setOpen(null)} />}
    </span>
  );
}

const Sign = ({ sign }: { sign: string | null }) => (sign ? <b className="returned">{SIGN[sign] ?? sign}</b> : null);

/** 空闲 2 小时, or T1207-3 实装 2 小时. */
function Doing({ member: m, now }: { member: Member; now: number }) {
  if (!m.state) return null;
  return (
    <>
      <span className={`dot ${m.state}`} />
      {m.task ? <><IdLink id={m.task} /> {m.kind?.label}</> : STATE[m.state]}
      {m.state === "waiting" && <span className="muted">等评审</span>}
      {m.since != null && <span className="muted" title={`从 ${when(m.since)} 起`}>{age(m.since, now)}</span>}
      <Sign sign={m.sign} />
    </>
  );
}

/** The roles as the list of the members has them, those without a member last. */
const inOrder = ({ people, roles }: People) => {
  const at = (r: Named) => people.findIndex((m) => m.role.id === r.id);
  return roles.toSorted((a, b) => (at(a) < 0 ? people.length : at(a)) - (at(b) < 0 ? people.length : at(b)));
};

export function PeopleView({ data }: { data: People }) {
  const [left, setLeft] = useState(false);
  const [add, setAdd] = useState<{ role?: string } | null>(null);
  const { hash } = useLocation();
  useEffect(() => {
    if (hash) document.getElementById(hash)?.scrollIntoView({ block: "center" });
  }, [hash]);
  const write = canWrite(data.head);
  const here = data.people.filter((m) => m.active);
  const gone = data.people.filter((m) => !m.active);
  const count = (s: Member["state"]) => here.filter((m) => m.state === s).length;
  const told = here.some((m) => m.state);
  const row = (m: Member) => (
    <li key={m.id} aria-label={m.name}>
      <MemberName id={m.id} className="who" />
      <span className="now"><Doing member={m} now={data.head.read_at} /></span>
      <span className="good">{m.good_at.map((e) => <Epic key={e.id} epic={e} />)}</span>
      {!m.in_file && <span className="muted">还没有写进 people.toml</span>}
      {write && <Actions data={data} member={m} />}
    </li>
  );
  const adding = (label: string, role?: string) => (
    <Button size={role ? "compact-xs" : "xs"} variant={role ? "subtle" : "default"} disabled={!write} title={write ? undefined : READ_ONLY} onClick={() => setAdd({ role })} aria-label={role ? `添加${data.roles.find((r) => r.id === role)?.label}` : undefined}>
      {label}
    </Button>
  );
  return (
    <main className="page">
      <div className="title">
        <h1>成员 {here.length}</h1>
        <ReadOnly head={data.head} />
        {gone.length > 0 && (
          <Button size="xs" variant="subtle" color="gray" aria-pressed={left} onClick={() => setLeft(!left)}>
            已离开 {gone.length}
          </Button>
        )}
        {adding("添加成员")}
      </div>
      <p className="muted">
        {told ? `工作中 ${count("working")}，等评审 ${count("waiting")}，空闲 ${count("free")}` : "台账里只有角色，没有成员的名字。谁在做什么，切换后按成员显示。"}
      </p>
      <RoleLegend roles={data.roles} />
      {left && (
        <section className="team" aria-label="已离开">
          <h2>已离开</h2>
          <ul>{gone.map(row)}</ul>
        </section>
      )}
      {inOrder(data).map((r) => {
        const members = here.filter((m) => m.role.id === r.id);
        const countOf = (s: Member["state"]) => members.filter((m) => m.state === s).length;
        const first = r.agent.description?.split("\n")[0];
        const type = `${r.agent.type}${r.agent.builtin ? "（内置）" : ""}`;
        return (
          <section key={r.id} id={r.id} className={hash === r.id ? "team named" : "team"} aria-label={r.label}>
            <h2>
              <Link to="/role/$role" params={{ role: r.id }}>{r.label}</Link>
              <span className="muted"> · {type}</span>{" "}
              {members.length > 0 && (
                <span className="muted">
                  {members.length} 人{told ? ` · 空闲 ${countOf("free")} · 工作中 ${countOf("working")} · 等评审 ${countOf("waiting")}` : ""}
                </span>
              )}
              {r.at_work.length > 0 && (
                <span className="at-work">
                  <i className="live" />
                  在做 {r.at_work.map((t) => <IdLink key={t} id={t} />)}
                </span>
              )}
              <Link to="/role/$role" params={{ role: r.id }} className="muted">看角色</Link>
            </h2>
            {first && <p className="muted">{first}</p>}
            {members.length ? (
              <ul>{members.map(row)}</ul>
            ) : (
              <p className="muted">还没有成员 {adding("添加", r.id)}</p>
            )}
          </section>
        );
      })}
      {add && <MemberDialog data={data} role={add.role} close={() => setAdd(null)} />}
    </main>
  );
}

const NOT_YET = "台账里没有成员的名字，切换后才有记录。";

function Section<T>({ title, list, none, children }: { title: string; list: T[] | null; none: string; children: (list: T[]) => ReactNode }) {
  return (
    <section>
      <h2>{title}</h2>
      {list == null ? <p className="muted">{NOT_YET}</p> : list.length ? children(list) : <p className="muted">{none}</p>}
    </section>
  );
}

export function MemberView({ data, people }: { data: MemberPage; people: People | undefined }) {
  const { member: m, record: r } = data;
  const agent = people?.roles.find((r) => r.id === m.role.id)?.agent;
  const rows: [string, ReactNode][] = [
    ["角色", <Link to="/role/$role" params={{ role: m.role.id }}>{m.role.label}</Link>],
    ["Agent 类型", agent && (
      <>
        <code>{agent.type}</code>{agent.builtin ? "（内置）" : ""} · 模型 {agent.model ?? "默认"} ·{" "}
        <Link to="/role/$role" params={{ role: m.role.id }}>看角色</Link>
      </>
    )],
    ["编号", <code>{m.id}</code>],
    ["擅长", m.good_at.length > 0 && <Group gap={4}>{m.good_at.map((e) => <Epic key={e.id} epic={e} />)}</Group>],
    ["现在", m.active ? m.state && <span className="now"><Doing member={m} now={data.head.read_at} /></span> : "已离开"],
  ];
  const own: [string, ReactNode][] = r
    ? [["任务", r.tasks], ["退回", `${r.returned} 次`], ["评审", r.reviews], ["工时", worked(r.worked_h)], ["估算", hours(r.estimate_h)], ["token", r.tokens?.toLocaleString("en-US")]]
    : [];
  const fields = (list: [string, ReactNode][]) => (
    <dl className="fields">
      {list.filter(([, v]) => v != null && v !== false && v !== "").map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}
    </dl>
  );
  return (
    <main className="page">
      <p className="crumb"><Link to="/people">成员</Link> › {m.role.label}</p>
      <div className="title">
        <h1><MemberName id={m.id} link={false} /></h1>
        <ReadOnly head={data.head} />
        {m.state && m.active && <Link to="/board" search={{ person: m.name }}>看板上的任务</Link>}
        {people && canWrite(data.head) && <Actions data={people} member={m} />}
      </div>
      {!m.in_file && <p className="stale">最近的改动还没有写进 people.toml。</p>}
      <div className="two">
        <div>
          <Section title="任务和评审" list={data.tasks} none="还没有做过任务。">
            {(list) => (
              <ul className="links">
                {list.map((t) => (
                  <li key={`${t.task} ${t.duty}`}>
                    <IdLink id={t.task} />
                    <span className="name" title={t.title}><b>{t.duty === "reviewer" ? `评审${t.kind.label}` : t.kind.label}</b> {t.title}</span>
                    <span className="muted">{when(t.at)}</span>
                    <State id={t.state} category={t.category} />
                  </li>
                ))}
              </ul>
            )}
          </Section>
          <Section title="出勤" list={data.runs} none="还没有出勤。">
            {(list) => (
              <ul className="links">
                {list.map((x) => (
                  <li key={x.id}>
                    <span className="num">{when(x.began)}</span>
                    <span className="name">{x.task && <IdLink id={x.task} />} {x.ended == null ? "还在工作" : worked((x.ended - x.began) / 3600)}</span>
                    {x.tokens != null && <span className="muted">{x.tokens.toLocaleString("en-US")} token</span>}
                    {x.usd != null && <span className="muted">{x.usd.toFixed(2)} USD</span>}
                  </li>
                ))}
              </ul>
            )}
          </Section>
          <Section title="名单的改动" list={data.changes} none="没有改动。">
            {(list) => (
              <ol className="history">
                {list.map((c, n) => (
                  <li key={n}>
                    <time>{when(c.at)}</time>
                    <div>
                      {c.by && <b><MemberName id={c.by} /> </b>}
                      {c.text}
                      {/* The reason of a change in the file is its commit, with the number before the words. */}
                      {(c.why || c.commit) && <p><Names>{c.commit ? (c.why?.startsWith(c.commit) ? c.why : `${c.commit} ${c.why ?? ""}`) : `原因：${c.why}`}</Names></p>}
                    </div>
                  </li>
                ))}
              </ol>
            )}
          </Section>
        </div>
        <aside>
          <section className="panel">
            <h2>详情</h2>
            {fields(rows)}
          </section>
          {r && (
            <section className="panel">
              <h2>记录</h2>
              {fields(own)}
            </section>
          )}
        </aside>
      </div>
    </main>
  );
}

const memberRoute = getRouteApi("/people/$id");
const roleRoute = getRouteApi("/role/$role");

export const PeoplePage = () => <Loaded query={usePeople()}>{(data) => <PeopleView data={data} />}</Loaded>;

export function RoleView({ data, people }: { data: RolePage; people: People | undefined }) {
  const mirror = data.head.mode === "mirror";
  const write = canWrite(data.head);
  const [add, setAdd] = useState(false);
  const active = data.members.filter((m) => m.active);
  const retired = data.members.filter((m) => !m.active);
  const count = (s: Member["state"]) => active.filter((m) => m.state === s).length;
  const free = data.members.filter((m) => m.state === "free");
  const rest = data.members.filter((m) => m.state !== "free");
  const row = (m: Member) => (
    <li key={m.id} aria-label={m.name}>
      <MemberName id={m.id} className="who" />
      <span className="now">
        {mirror ? (m.state === "retired" ? "已离开" : null) : <Doing member={m} now={data.head.read_at} />}
      </span>
      <span className="good">{m.good_at.map((e) => <Epic key={e.id} epic={e} />)}</span>
      {!mirror && write && people && <Actions data={people} member={m} />}
    </li>
  );
  const type = `${data.agent.type}${data.agent.builtin ? "（内置）" : ""}`;
  const tools = data.agent.tools == null ? "全部工具" : data.agent.tools.length ? data.agent.tools.join(" · ") : "无";
  const skills = data.agent.skills.length ? data.agent.skills.join(" · ") : "无";
  const canAdd = write && people != null;
  return (
    <main className="page">
      <p className="crumb"><Link to="/people">成员</Link> › {data.role.label}</p>
      <div className="title">
        <h1>{data.role.label} <span className="muted">{type}</span></h1>
        <ReadOnly head={data.head} />
        <Button size="xs" variant="default" disabled={!canAdd} title={!write ? READ_ONLY : undefined} onClick={() => setAdd(true)}>
          添加成员
        </Button>
      </div>
      <p className="muted">
        {mirror
          ? `${active.length} 人`
          : `${active.length} 人 · 空闲 ${count("free")} · 工作中 ${count("working")} · 等评审 ${count("waiting")} · 已离开 ${retired.length}`}
      </p>
      {mirror && <p className="muted">台账里只有角色，没有成员的名字。谁在做什么，切换后按成员显示。</p>}
      <section className="panel" aria-label="agent">
        {data.agent.builtin ? (
          <p>内置 {data.agent.type}，没有 agent 文件</p>
        ) : (
          <>
            <p>
              <code>.claude/agents/{data.agent.type}.md</code>{" "}
              <Link to="/file" search={{ path: data.agent.path ?? `.claude/agents/${data.agent.type}.md` }}>查看文件</Link>
            </p>
            <dl className="fields">
              <div><dt>说明</dt><dd>{data.agent.description ?? ""}</dd></div>
              <div><dt>工具</dt><dd>{tools}</dd></div>
              <div><dt>模型</dt><dd>{data.agent.model ?? "默认（文件没有写 model）"}</dd></div>
              <div><dt>技能</dt><dd>{skills}</dd></div>
            </dl>
            <p className="muted">以 main 为准，只读；要改请提交这个文件或 roles.toml</p>
          </>
        )}
      </section>
      {data.members.length === 0 ? (
        <p className="muted">还没有成员</p>
      ) : mirror ? (
        <section className="team">
          <h2>其他成员 {data.members.length}</h2>
          <ul>{data.members.map(row)}</ul>
        </section>
      ) : (
        <>
          {free.length > 0 && (
            <section className="team">
              <h2>空闲（可以派工） {free.length}</h2>
              <ul>{free.map(row)}</ul>
            </section>
          )}
          {rest.length > 0 && (
            <section className="team">
              <h2>其他成员 {rest.length}</h2>
              <ul>{rest.map(row)}</ul>
            </section>
          )}
        </>
      )}
      {add && people && <MemberDialog data={people} role={data.role.id} close={() => setAdd(false)} />}
    </main>
  );
}

/** `GET /api/roles/<role>`: the agent metadata, read-only, and the members, free first (9.8). */
export function RolePageView() {
  const { role } = roleRoute.useParams();
  const people = usePeople();
  return <Loaded query={useRole(role)}>{(data) => <RoleView data={data} people={people.data} />}</Loaded>;
}

export function MemberPageView() {
  const { id } = memberRoute.useParams();
  const people = usePeople();
  return <Loaded query={useMember(id)}>{(data) => <MemberView key={id} data={data} people={people.data} />}</Loaded>;
}
