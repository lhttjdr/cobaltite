import { ActionIcon, useComputedColorScheme, useMantineColorScheme } from "@mantine/core";
import { Link, Outlet } from "@tanstack/react-router";
import { SearchField } from "./search";

const MENU = [
  { to: "/home", label: "首页", icon: "M3 11l9-8 9 8v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" },
  { to: "/backlog", label: "待办清单", icon: "M4 6h16M4 12h16M4 18h10" },
  { to: "/board", label: "Sprint 看板", icon: "M4 4h4v16H4zM10 4h4v11h-4zM16 4h4v7h-4z" },
  { to: "/time", label: "时间线", icon: "M3 6h9M8 12h9M13 18h8" },
  { label: "报表", icon: "M4 20V10M10 20V4M16 20v-7M21 20H3" },
  { to: "/burn", label: "燃尽图" },
  { to: "/burnup", label: "燃起图" },
  { to: "/daily", label: "新增与完成" },
  { to: "/flow", label: "累积流量图" },
  { to: "/returns", label: "退回分析" },
  { to: "/ages", label: "停留过久" },
  { to: "/estimates", label: "估算准不准" },
  { to: "/load", label: "负荷与瓶颈" },
  { to: "/path", label: "关键路径" },
  { to: "/wbs", label: "工作分解" },
  { to: "/cost", label: "成本" },
  { to: "/pool", label: "测试机" },
  { to: "/people", label: "成员", icon: "M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M2 21v-1a6 6 0 0 1 6-6h2a6 6 0 0 1 6 6v1M16 3.5a4 4 0 0 1 0 7M18.5 14.5A6 6 0 0 1 22 20v1" },
  { to: "/pages", label: "知识", icon: "M5 3h10l4 4v14H5zM14 3v5h5M8 13h8M8 17h6" },
  { to: "/code", label: "代码", icon: "M8 6l-5 6 5 6M16 6l5 6-5 6M14 4l-4 16" },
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
  const { setColorScheme } = useMantineColorScheme();
  const dark = useComputedColorScheme("light") === "dark";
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
