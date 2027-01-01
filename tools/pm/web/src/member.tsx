import { Link } from "@tanstack/react-router";
import { useTeam } from "./api/people";
import type { Named } from "./api/types";
import { RoleBadge } from "./role-badge";

/** A member by id or name, as a link to his page with the badge of his role; the user himself is 您. A word which is no member stays as it is. */
export function MemberName({ id, at = "", className, link = true, name, role }: { id: string; at?: string; className?: string; link?: boolean; name?: string; role?: Named | null }) {
  const { data: team } = useTeam();
  const user = team?.find((u) => u.id === id) ?? team?.find((u) => u.name === id);
  if (!user && name) {
    return (
      <span className="member-name">
        {link ? <Link to="/people/$id" params={{ id }} className={className}>{at}{name}</Link> : <span className={className}>{at}{name}</span>}
        {role && <RoleBadge id={role.id} label={role.label} />}
      </span>
    );
  }
  if (!user) return at + id;
  if (user.kind === "human") return `${at}您`;
  const title = `${user.roleLabel || user.role || ""}${user.active === 0 ? "，已离开" : ""}`;
  const shown = `${at}${user.name}`;
  return (
    <span className="member-name">
      {link ? (
        <Link to="/people/$id" params={{ id: user.id }} className={className} title={title}>
          {shown}
        </Link>
      ) : (
        <span className={className} title={title}>
          {shown}
        </span>
      )}
      <RoleBadge id={user.role ?? ""} label={user.roleLabel ?? undefined} />
    </span>
  );
}

/** Who did something in the history: a member by name, else by role. Before there were members the ledger gave an agent the name of its role, which is told once. */
export function By({ by, role }: { by: string | null; role: Named | null }) {
  const { data: team } = useTeam();
  const member = by && team?.some((u) => u.id === by || u.name === by);
  if (member) return <MemberName id={by} />;
  return role?.id ? <RoleName id={role.id}>{role.label}</RoleName> : (role?.label ?? by);
}

/** Where only the role is known: the page of the role. */
export const RoleName = ({ id, children }: { id: string; children: string }) => (
  <Link to="/role/$role" params={{ role: id }} title="看这个角色的页">
    {children}
  </Link>
);
