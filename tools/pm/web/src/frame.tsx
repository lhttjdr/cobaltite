import { ActionIcon, TextInput, useComputedColorScheme, useMantineColorScheme } from "@mantine/core";
import { Link, Outlet, useNavigate } from "@tanstack/react-router";
import { useState } from "react";

const MENU = [
  { to: "/home", label: "首页", icon: "M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" },
  { to: "/backlog", label: "待办清单", icon: "M4 6h16M4 12h16M4 18h10" },
  { to: "/board", label: "Sprint 看板", icon: "M4 4h4v16H4zM10 4h4v11h-4zM16 4h4v7h-4z" },
  { to: "/time", label: "时间线", icon: "M3 6h9M8 12h9M13 18h8" },
  { label: "报表", icon: "M4 20V10M10 20V4M16 20v-7M21 20H3" },
  { to: "/cost", label: "成本" },
  { to: "/pool", label: "测试机" },
  { to: "/pages", label: "知识", icon: "M5 3h10l4 4v14H5zM14 3v5h5M8 13h8M8 17h6" },
  { to: "/workflow", label: "工作流", icon: "M4 4h7v5H4zM13 15h7v5h-7zM7.5 9v8.5H13" },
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
          {MENU.map((m) =>
            "to" in m ? (
              <Link key={m.to} to={m.to} className={"icon" in m ? undefined : "under"} activeProps={{ className: "on" }}>
                {"icon" in m && <Icon d={m.icon} />}
                {m.label}
              </Link>
            ) : (
              <span key={m.label} className="group">
                <Icon d={m.icon} />
                {m.label}
              </span>
            ),
          )}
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
