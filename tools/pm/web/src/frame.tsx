import { ActionIcon, useComputedColorScheme, useMantineColorScheme } from "@mantine/core";
import { Link, Outlet } from "@tanstack/react-router";
import { useState } from "react";
import { useChatUnread } from "./api/chat";
import { SearchField } from "./search";

const KEY = "pm.menu";

const MENU = [
  { to: "/home", label: "首页", icon: "M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z", under: false },
  { to: "/chat", label: "聊天", icon: "M4 4h16v12H8l-4 4z", under: false },
  { to: "/backlog", label: "待办清单", icon: "M4 6h16M4 12h16M4 18h10", under: false },
  { to: "/board", label: "Sprint 看板", icon: "M4 4h4v16H4zM10 4h4v11h-4zM16 4h4v7h-4z", under: false },
  { to: "/time", label: "时间线", icon: "M3 6h9M8 12h9M13 18h8", under: false },
  { label: "报表", icon: "M4 20V10M10 20V4M16 20v-7M21 20H3", under: false },
  { to: "/burn", label: "燃尽图", icon: "M4 4v16h16M7 7l4 4 3-2 4 6", under: true },
  { to: "/burnup", label: "燃起图", icon: "M4 4v16h16M7 15l4-4 3 2 4-6", under: true },
  { to: "/daily", label: "新增与完成", icon: "M4 20v-6M9 20V9M14 20v-4M19 20V6M3 20h18", under: true },
  { to: "/flow", label: "累积流量图", icon: "M4 4v16h16M7 18c3-1 5-4 10-5M7 14c3-1 5-3 10-4M7 10c3-1 5-2 10-3", under: true },
  { to: "/returns", label: "退回分析", icon: "M9 6L5 10l4 4M5 10h9a4 4 0 0 1 4 4v3", under: true },
  { to: "/ages", label: "停留过久", icon: "M6 3h12M6 21h12M7 3c0 5 4 5 5 9M17 3c0 5-4 5-5 9M7 21c0-5 4-5 5-9M17 21c0-5-4-5-5-9", under: true },
  { to: "/estimates", label: "估算准不准", icon: "M12 4v16M8 20h8M5 8h14M5 8l-3 6h6zM19 8l3 6h-6z", under: true },
  { to: "/load", label: "负荷与瓶颈", icon: "M3 5h18l-7 8v6l-4 2v-8z", under: true },
  { to: "/path", label: "关键路径", icon: "M6 15a3 3 0 1 0 0 6 3 3 0 0 0 0-6M18 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6M9 18h3a4 4 0 0 0 4-4V9M14 11l2-2 2 2", under: true },
  { to: "/wbs", label: "工作分解", icon: "M3 5h6v4H3zM12 3h6v4h-6zM12 15h6v4h-6zM9 7h3M12 5v12", under: true },
  { to: "/cost", label: "成本", icon: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 6v12M14.5 9.5c0-1-1-1.5-2.5-1.5c-1.5 0-2.5 1-2.5 2.5c0 1.5 1 1.8 2.5 2.2c1.5.4 2.5 1 2.5 2.3c0 1.5-1 2.2-2.5 2.2c-1.5 0-2.5-.7-2.5-1.7", under: true },
  { to: "/pool", label: "测试机", icon: "M3 4h18v12H3zM8 20h8M12 16v4", under: true },
  { to: "/people", label: "成员", icon: "M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M2 21v-1a6 6 0 0 1 6-6h2a6 6 0 0 1 6 6v1M16 3.5a4 4 0 0 1 0 7M18.5 14.5A6 6 0 0 1 22 20v1", under: false },
  { to: "/pages", label: "知识", icon: "M5 3h10l4 4v14H5zM14 3v5h5M8 13h8M8 17h6", under: false },
  { to: "/code", label: "代码", icon: "M8 6l-5 6 5 6M16 6l5 6-5 6M14 4l-4 16", under: false },
  { to: "/workflow", label: "工作流", icon: "M4 4h7v5H4zM13 15h7v5h-7zM7.5 9v8.5H13", under: false },
] as const;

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

export function Frame() {
  const { setColorScheme } = useMantineColorScheme();
  const unread = useChatUnread();
  const unreadTotal = unread.data?.total ?? 0;
  const dark = useComputedColorScheme("light") === "dark";
  const [folded, setFolded] = useState(readFolded);
  const flip = () => {
    const next = !folded;
    setFolded(next);
    try {
      localStorage.setItem(KEY, next ? "folded" : "open");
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
          {MENU.map((m) =>
            "to" in m ? (
              m.to === "/chat" ? (
                <span key={m.to} className="menu-chat">
                  <Link to={m.to} className={m.under ? "under" : undefined} activeProps={{ className: "on" }} title={folded ? m.label : undefined}>
                    <Icon d={m.icon} />
                    <span className="label">{m.label}</span>
                  </Link>
                  {unreadTotal > 0 && <span className="unread" aria-label={`${unreadTotal} 条未读`}>{unreadTotal}</span>}
                </span>
              ) : (
              <Link key={m.to} to={m.to} className={m.under ? "under" : undefined} activeProps={{ className: "on" }} title={folded ? m.label : undefined}>
                <Icon d={m.icon} />
                <span className="label">{m.label}</span>
              </Link>
              )
            ) : (
              <span key={m.label} className="group" title={folded ? m.label : undefined}>
                <Icon d={m.icon} />
                <span className="label">{m.label}</span>
              </span>
            ),
          )}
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
