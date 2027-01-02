import { createRootRoute, createRoute, createRouter, Link, redirect } from "@tanstack/react-router";
import { lazy, Suspense } from "react";
import { AgesPage } from "./ages";
import { type BacklogFilter, BacklogPage } from "./backlog";
import { type BoardFilter, BoardPage } from "./board";
import { ChatPage } from "./chat";
import { CostPage } from "./cost";
import { BurnPage, BurnUpPage, DailyPage, FlowPage } from "./burn";
import { EstimatesPage } from "./estimates";
import { CommitPage, FilePage, type FileSearch } from "./file";
import { Frame } from "./frame";
import { HomePage } from "./home";
import { IssuePage, TaskPage } from "./issue";
import { KnowledgePage } from "./knowledge";
import { LoadPage } from "./load";
import { PathPage } from "./path";
import { MemberPageView, PeoplePage, RolePageView } from "./people";
import { PoolPage } from "./pool";
import { ReturnsPage } from "./returns";
import { KINDS, type SearchFilter, SearchPage } from "./search";
import { TimePage } from "./time";
import { WbsPage } from "./wbs";
import type { CodeSearch } from "./code/page";
import { WorkflowPage } from "./workflow";

const word = (v: unknown) => (typeof v === "string" || typeof v === "number" ? String(v) || undefined : undefined);

const root = createRootRoute({
  component: Frame,
  notFoundComponent: () => (
    <main className="page">
      <p>没有这一页。</p>
      <Link to="/board">打开看板</Link>
    </main>
  ),
});
const home = createRoute({
  getParentRoute: () => root,
  path: "/",
  beforeLoad: () => {
    throw redirect({ to: "/home" });
  },
});
const board = createRoute({
  getParentRoute: () => root,
  path: "/board",
  validateSearch: (s: Record<string, unknown>): BoardFilter => ({ person: word(s.person), epic: word(s.epic), kind: word(s.kind), priority: word(s.priority) }),
  component: BoardPage,
});
const backlog = createRoute({
  getParentRoute: () => root,
  path: "/backlog",
  validateSearch: (s: Record<string, unknown>): BacklogFilter => ({ q: word(s.q), epic: word(s.epic), priority: word(s.priority), state: word(s.state) }),
  component: BacklogPage,
});
const issue = createRoute({ getParentRoute: () => root, path: "/issue/$id", component: IssuePage });
const task = createRoute({ getParentRoute: () => root, path: "/task/$id", component: TaskPage });
const start = createRoute({ getParentRoute: () => root, path: "/home", component: HomePage });
const chat = createRoute({
  getParentRoute: () => root,
  path: "/chat",
  validateSearch: (s: Record<string, unknown>): { c?: string; t?: string } => ({ c: word(s.c), t: word(s.t) }),
  component: ChatPage,
});
const time = createRoute({ getParentRoute: () => root, path: "/time", validateSearch: (s: Record<string, unknown>): { view?: string } => ({ view: word(s.view) }), component: TimePage });
const cost = createRoute({ getParentRoute: () => root, path: "/cost", validateSearch: (s: Record<string, unknown>): { day?: string } => ({ day: word(s.day) }), component: CostPage });
const pool = createRoute({ getParentRoute: () => root, path: "/pool", component: PoolPage });
const people = createRoute({ getParentRoute: () => root, path: "/people", component: PeoplePage });
const member = createRoute({ getParentRoute: () => root, path: "/people/$id", component: MemberPageView });
const role = createRoute({ getParentRoute: () => root, path: "/role/$role", component: RolePageView });
const pages = createRoute({ getParentRoute: () => root, path: "/pages", component: KnowledgePage });
const search = createRoute({
  getParentRoute: () => root,
  path: "/search",
  validateSearch: (s: Record<string, unknown>): SearchFilter => ({ q: word(s.q), kind: Object.keys(KINDS).find((k) => k === s.kind) as SearchFilter["kind"] }),
  component: SearchPage,
});
const page = createRoute({ getParentRoute: () => root, path: "/pages/$", component: KnowledgePage });
const workflow = createRoute({ getParentRoute: () => root, path: "/workflow", validateSearch: (s: Record<string, unknown>): { name?: string } => ({ name: word(s.name) }), component: WorkflowPage });

const file = createRoute({
  getParentRoute: () => root,
  path: "/file",
  validateSearch: (s: Record<string, unknown>): FileSearch => ({ path: word(s.path), rev: word(s.rev), of: word(s.of), tree: word(s.tree), line: typeof s.line === "number" ? s.line : word(s.line) }),
  component: FilePage,
});
const commit = createRoute({ getParentRoute: () => root, path: "/commit/$sha", component: CommitPage });
const CodePage = lazy(() => import("./code/page").then((m) => ({ default: m.CodePage })));
const code = createRoute({
  getParentRoute: () => root,
  path: "/code",
  validateSearch: (s: Record<string, unknown>): CodeSearch => ({
    place: word(s.place), path: word(s.path), line: typeof s.line === "number" ? s.line : word(s.line), of: word(s.of), rev: word(s.rev),
    view: word(s.view), from: word(s.from), to: word(s.to),
  }),
  component: () => (
    <Suspense fallback={<main className="page"><p className="muted">正在读取</p></main>}>
      <CodePage />
    </Suspense>
  ),
});
const burn = createRoute({ getParentRoute: () => root, path: "/burn", component: BurnPage });
const burnup = createRoute({ getParentRoute: () => root, path: "/burnup", component: BurnUpPage });
const daily = createRoute({ getParentRoute: () => root, path: "/daily", component: DailyPage });
const flow = createRoute({ getParentRoute: () => root, path: "/flow", component: FlowPage });
const returned = createRoute({ getParentRoute: () => root, path: "/returns", component: ReturnsPage });
const ages = createRoute({ getParentRoute: () => root, path: "/ages", component: AgesPage });
const estimates = createRoute({ getParentRoute: () => root, path: "/estimates", component: EstimatesPage });
const load = createRoute({ getParentRoute: () => root, path: "/load", component: LoadPage });
const critical = createRoute({ getParentRoute: () => root, path: "/path", component: PathPage });
const wbs = createRoute({ getParentRoute: () => root, path: "/wbs", component: WbsPage });

export const routeTree = root.addChildren([home, chat, board, backlog, issue, task, file, commit, code, start, time, burn, burnup, daily, flow, returned, ages, estimates, load, critical, wbs, cost, pool, people, member, role, pages, page, search, workflow]);
export const router = createRouter({ routeTree, scrollRestoration: true });

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
