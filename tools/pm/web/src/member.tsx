import { Link } from "@tanstack/react-router";
import { useUsers } from "./api/client";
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

/** Where only the role is known: its members. */
export const RoleName = ({ id, children }: { id: string; children: string }) => (
  <Link to="/people" hash={id} title="看这个角色的成员">
    {children}
  </Link>
);
