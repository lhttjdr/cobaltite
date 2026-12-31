import { Link } from "@tanstack/react-router";
import { useUsers } from "./api/client";
import type { Named } from "./api/types";
import { useLabels } from "./ui";

/** A member by id or name, as a link to his page; the user himself is 您. A word which is no member stays as it is. */
export function MemberName({ id, at = "" }: { id: string; at?: string }) {
  const { data } = useUsers();
  const { role } = useLabels();
  const user = data?.users.find((u) => u.id === id) ?? data?.users.find((u) => u.name === id);
  if (!user) return at + id;
  if (user.kind === "human") return `${at}您`;
  if (user.kind === "system" || !user.role) return at + user.name;
  return (
    <Link to="/people/$id" params={{ id: user.id }} title={`${role(user.role)}${user.active === 0 ? "，已离开" : ""}`}>
      {at}
      {user.name}
    </Link>
  );
}

/** Who did something in the history: a member by name, else by role. Before there were members the ledger gave an agent the name of its role, which is told once. */
export function By({ by, role }: { by: string | null; role: Named | null }) {
  const { data } = useUsers();
  const member = by && data?.users.some((u) => (u.id === by || u.name === by) && !u.id.includes("@"));
  if (member) return <><MemberName id={by} />{role && <span className="muted"> · {role.label}</span>}</>;
  return role?.id ? <RoleName id={role.id}>{role.label}</RoleName> : (role?.label ?? by);
}

/** Where only the role is known: its members. */
export const RoleName = ({ id, children }: { id: string; children: string }) => (
  <Link to="/people" hash={id} title="看这个角色的成员">
    {children}
  </Link>
);
