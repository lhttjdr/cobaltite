import { Link } from "@tanstack/react-router";

/** The tone of a role: DJB2 of its id mod 8, so a role keeps its colour on every screen and a new role needs no edit. */
export function toneOf(id: string): number {
  let h = 5381;
  for (let i = 0; i < id.length; i++) h = (h * 33 + id.charCodeAt(i)) >>> 0;
  return h % 8;
}

/** The role of a member or a role entry: a coloured dot and the label as text, so colour is never the only carrier. */
export function RoleBadge({ id, label }: { id: string; label?: string }) {
  if (!id) return null;
  return (
    <span className={`role-badge tone-${toneOf(id)}`} data-role={id}>
      <i aria-hidden="true"></i>
      {label || id}
    </span>
  );
}

/** The text of an option which names a member: name · label, else name · id, else the name alone. */
export function nameAndRole(name: string, label?: string | null, id?: string | null) {
  const mark = label || id;
  return mark ? `${name} · ${mark}` : name;
}

/** All the roles once, the same badges as beside the names; a link to each role's page. */
export function RoleLegend({ roles }: { roles: { id: string; label: string }[] }) {
  const list = roles.filter((r) => r.id && r.id !== "human");
  if (!list.length) return null;
  return (
    <div className="role-legend" role="group" aria-label="角色图例">
      <span className="muted">角色图例</span>
      <div className="role-legend-list">
        {list.map((r) => (
          <Link key={r.id} to="/role/$role" params={{ role: r.id }}>
            <RoleBadge id={r.id} label={r.label} />
          </Link>
        ))}
      </div>
    </div>
  );
}
