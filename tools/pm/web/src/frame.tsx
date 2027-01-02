import { ActionIcon, useComputedColorScheme, useMantineColorScheme } from "@mantine/core";
import { Link, Outlet, useRouterState } from "@tanstack/react-router";
import { Fragment, useState } from "react";
import { useChatUnread } from "./api/chat";
import { SearchField } from "./search";

const KEY = "pm.menu";
const GROUPS_KEY = "pm.menu.groups";

type MenuLink = { to: string; label: string; icon: string };
type MenuGroup = { id: string; label: string; icon: string; also?: string[]; children: MenuLink[] };
type MenuEntry = MenuLink | MenuGroup;

const MENU: MenuEntry[] = [
  { to: "/chat", label: "聊天", icon: "M4 4h16v12H8l-4 4z" },
  {
    id: "work",
    label: "工作",
    icon: "M3 7h18v13H3zM8 7V4h8v3M3 12h18",
    also: ["/issue", "/task"],
    children: [
      { to: "/backlog", label: "待办清单", icon: "M4 6h16M4 12h16M4 18h10" },
      { to: "/board", label: "Sprint 看板", icon: "M4 4h4v16H4zM10 4h4v11h-4zM16 4h4v7h-4z" },
      { to: "/time", label: "时间线", icon: "M3 6h9M8 12h9M13 18h8" },
      { to: "/workflow", label: "工作流", icon: "M4 4h7v5H4zM13 15h7v5h-7zM7.5 9v8.5H13" },
    ],
  },
  {
    id: "knowledge",
    label: "知识",
    icon: "M3 6h7l2 2h9v11H3z",
    children: [
      { to: "/home", label: "首页", icon: "M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" },
      { to: "/pages", label: "知识", icon: "M5 3h10l4 4v14H5zM14 3v5h5M8 13h8M8 17h6" },
      { to: "/code", label: "代码", icon: "M8 6l-5 6 5 6M16 6l5 6-5 6M14 4l-4 16" },
      { to: "/search", label: "搜索", icon: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M16 16l5 5" },
    ],
  },
  {
    id: "team",
    label: "团队",
    icon: "M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6M2 20v-1a5 5 0 0 1 5-5h2a5 5 0 0 1 5 5v1M15 5a3 3 0 0 1 0 6M17 14a5 5 0 0 1 4 5v1",
    also: ["/role"],
    children: [
      { to: "/people", label: "成员", icon: "M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M2 21v-1a6 6 0 0 1 6-6h2a6 6 0 0 1 6 6v1M16 3.5a4 4 0 0 1 0 7M18.5 14.5A6 6 0 0 1 22 20v1" },
    ],
  },
  {
    id: "reports",
    label: "报表",
    icon: "M4 20V10M10 20V4M16 20v-7M21 20H3",
    children: [
      { to: "/burn", label: "燃尽图", icon: "M4 4v16h16M7 7l4 4 3-2 4 6" },
      { to: "/burnup", label: "燃起图", icon: "M4 4v16h16M7 15l4-4 3 2 4-6" },
      { to: "/daily", label: "新增与完成", icon: "M4 20v-6M9 20V9M14 20v-4M19 20V6M3 20h18" },
      { to: "/flow", label: "累积流量图", icon: "M4 4v16h16M7 18c3-1 5-4 10-5M7 14c3-1 5-3 10-4M7 10c3-1 5-2 10-3" },
      { to: "/returns", label: "退回分析", icon: "M9 6L5 10l4 4M5 10h9a4 4 0 0 1 4 4v3" },
      { to: "/ages", label: "停留过久", icon: "M6 3h12M6 21h12M7 3c0 5 4 5 5 9M17 3c0 5-4 5-5 9M7 21c0-5 4-5 5-9M17 21c0-5-4-5-5-9" },
      { to: "/estimates", label: "估算准不准", icon: "M12 4v16M8 20h8M5 8h14M5 8l-3 6h6zM19 8l3 6h-6z" },
      { to: "/load", label: "负荷与瓶颈", icon: "M3 5h18l-7 8v6l-4 2v-8z" },
      { to: "/path", label: "关键路径", icon: "M6 15a3 3 0 1 0 0 6 3 3 0 0 0 0-6M18 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6M9 18h3a4 4 0 0 0 4-4V9M14 11l2-2 2 2" },
      { to: "/wbs", label: "工作分解", icon: "M3 5h6v4H3zM12 3h6v4h-6zM12 15h6v4h-6zM9 7h3M12 5v12" },
      { to: "/cost", label: "成本", icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 6v12M14.5 9.5c0-1-1-1.5-2.5-1.5c-1.5 0-2.5 1-2.5 2.5c0 1.5 1 1.8 2.5 2.2c1.5.4 2.5 1 2.5 2.3c0 1.5-1 2.2-2.5 2.2c-1.5 0-2.5-.7-2.5-1.7" },
      { to: "/pool", label: "测试机", icon: "M3 4h18v12H3zM8 20h8M12 16v4" },
    ],
  },
];

const GROUP_IDS = MENU.filter((m): m is MenuGroup => "children" in m).map((m) => m.id);

const Icon = ({ d }: { d: string }) => (
  <svg viewBox="0 0 24 24" aria-hidden="true" className="icon">
    <path d={d} />
  </svg>
);

const SUN = "M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10M12 1v2M12 21v2M1 12h2M21 12h2M4 4l2 2M18 18l2 2M4 20l2-2M18 6l2-2";
const MOON = "M20 14A8 8 0 0 1 10 4a8 8 0 1 0 10 10";

function readFolded() {
  try {
    return localStorage.getItem(KEY) === "folded";
  } catch {
    return false;
  }
}

function readClosed(): Set<string> {
  try {
    const raw = localStorage.getItem(GROUPS_KEY);
    if (!raw) return new Set();
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return new Set();
    return new Set(parsed.filter((x): x is string => typeof x === "string"));
  } catch {
    return new Set();
  }
}

const under = (prefix: string, path: string) => path === prefix || path.startsWith(prefix + "/");

export function Frame() {
  const { setColorScheme } = useMantineColorScheme();
  const unread = useChatUnread();
  const unreadTotal = unread.data?.total ?? 0;
  const dark = useComputedColorScheme("light") === "dark";
  const path = useRouterState({ select: (s) => s.location.pathname });
  const [folded, setFolded] = useState(readFolded);
  const [closed, setClosed] = useState(readClosed);
  const flip = () => {
    const next = !folded;
    setFolded(next);
    try {
      localStorage.setItem(KEY, next ? "folded" : "open");
    } catch {
      // storage unavailable: the choice still holds for this tab
    }
  };
  const toggle = (id: string) => {
    const next = new Set(closed);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    setClosed(next);
    try {
      localStorage.setItem(GROUPS_KEY, JSON.stringify(GROUP_IDS.filter((g) => next.has(g))));
    } catch {
      // storage unavailable: the choice still holds for this tab
    }
  };
  const toggleName = folded ? "展开侧边栏" : "折叠侧边栏";
  return (
    <div className={folded ? "frame folded" : "frame"}>
      <aside>
        <div className="side-head">
          <Link to="/home" className="brand" title={folded ? "Cobaltite" : undefined}>
            <i aria-hidden="true">Co</i>
            <span className="label">Cobaltite</span>
          </Link>
          <button type="button" className="menu-toggle" aria-label={toggleName} title={toggleName} aria-controls="main-menu" aria-expanded={!folded} onClick={flip}>
            <Icon d={folded ? "M9 6l6 6-6 6" : "M15 6l-6 6 6 6"} />
          </button>
        </div>
        <nav id="main-menu" aria-label="主菜单">
          {MENU.map((m) => {
            if (!("children" in m)) {
              if (m.to === "/chat") {
                return (
                  <span key={m.to} className="menu-chat">
                    <Link to={m.to} activeProps={{ className: "on", "aria-current": "page" }} title={folded ? m.label : undefined}>
                      <Icon d={m.icon} />
                      <span className="label">{m.label}</span>
                    </Link>
                    {unreadTotal > 0 && <span className="unread" aria-label={`${unreadTotal} 条未读`}>{unreadTotal}</span>}
                  </span>
                );
              }
              return (
                <Link key={m.to} to={m.to} activeProps={{ className: "on" }} title={folded ? m.label : undefined}>
                  <Icon d={m.icon} />
                  <span className="label">{m.label}</span>
                </Link>
              );
            }
            const open = !closed.has(m.id);
            const active = m.children.some((c) => under(c.to, path)) || (m.also ?? []).some((p) => under(p, path));
            return (
              <Fragment key={m.id}>
                <button
                  type="button"
                  className={active ? "menu-parent on" : "menu-parent"}
                  aria-expanded={open}
                  aria-controls={"menu-group-" + m.id}
                  title={folded ? m.label : undefined}
                  onClick={() => toggle(m.id)}
                >
                  <Icon d={m.icon} />
                  <span className="label">{m.label}</span>
                  <svg className="caret" viewBox="0 0 24 24" aria-hidden="true">
                    <path d={open ? "M6 9l6 6 6-6" : "M9 6l6 6-6 6"} />
                  </svg>
                </button>
                <div id={"menu-group-" + m.id} className="menu-children" hidden={!open}>
                  {m.children.map((child) => (
                    <Link
                      key={child.to}
                      to={child.to}
                      className="under"
                      activeProps={{ className: "on", "aria-current": "page" }}
                      title={folded ? child.label : undefined}
                    >
                      <Icon d={child.icon} />
                      <span className="label">{child.label}</span>
                    </Link>
                  ))}
                </div>
              </Fragment>
            );
          })}
        </nav>
      </aside>
      <div className="right">
        <header>
          <SearchField />
          <ActionIcon variant="subtle" color="gray" aria-label={dark ? "换成浅色" : "换成深色"} onClick={() => setColorScheme(dark ? "light" : "dark")}>
            <Icon d={dark ? SUN : MOON} />
          </ActionIcon>
        </header>
        <Outlet />
      </div>
    </div>
  );
}
