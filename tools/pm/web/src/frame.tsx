import { ActionIcon, TextInput, useComputedColorScheme, useMantineColorScheme } from "@mantine/core";
import { Link, Outlet, useNavigate } from "@tanstack/react-router";
import { useState } from "react";

const MENU = [
  { to: "/backlog", label: "待办清单", icon: "M4 6h16M4 12h16M4 18h10" },
  { to: "/board", label: "Sprint 看板", icon: "M4 4h4v16H4zM10 4h4v11h-4zM16 4h4v7h-4z" },
] as const;

const Icon = ({ d }: { d: string }) => (
  <svg viewBox="0 0 24 24" aria-hidden="true" className="icon">
    <path d={d} />
  </svg>
);

const SUN = "M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10M12 1v2M12 21v2M1 12h2M21 12h2M4 4l2 2M18 18l2 2M4 20l2-2M18 6l2-2";
const MOON = "M20 14A8 8 0 0 1 10 4a8 8 0 1 0 10 10";

export function Frame() {
  const [q, setQ] = useState("");
  const go = useNavigate();
  const { setColorScheme } = useMantineColorScheme();
  const dark = useComputedColorScheme("light") === "dark";
  const search = () => {
    const word = q.trim();
    const id = word.toUpperCase();
    if (/^[TB]\d+-\d+$/.test(id)) go({ to: "/task/$id", params: { id } });
    else if (/^[TB]\d+$/.test(id)) go({ to: "/issue/$id", params: { id } });
    else go({ to: "/backlog", search: { q: word || undefined } });
    setQ("");
  };
  return (
    <div className="frame">
      <aside>
        <div className="brand">Cobaltite</div>
        <nav aria-label="主菜单">
          {MENU.map((m) => (
            <Link key={m.to} to={m.to} activeProps={{ className: "on" }}>
              <Icon d={m.icon} />
              {m.label}
            </Link>
          ))}
        </nav>
      </aside>
      <div className="right">
        <header>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              search();
            }}
          >
            <TextInput size="xs" w={420} value={q} onChange={(e) => setQ(e.currentTarget.value)} placeholder="编号，或标题里的词" aria-label="查找事项" />
          </form>
          <ActionIcon variant="subtle" color="gray" aria-label={dark ? "换成浅色" : "换成深色"} onClick={() => setColorScheme(dark ? "light" : "dark")}>
            <Icon d={dark ? SUN : MOON} />
          </ActionIcon>
        </header>
        <Outlet />
      </div>
    </div>
  );
}
