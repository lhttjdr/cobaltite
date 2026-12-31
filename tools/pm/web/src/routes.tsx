import { createRootRoute, createRoute, createRouter, Link, redirect } from "@tanstack/react-router";
import { type BacklogFilter, BacklogPage } from "./backlog";
import { type BoardFilter, BoardPage } from "./board";
import { Frame } from "./frame";
import { IssuePage, TaskPage } from "./issue";
import { KnowledgePage } from "./knowledge";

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
    throw redirect({ to: "/board" });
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
const pages = createRoute({ getParentRoute: () => root, path: "/pages", component: KnowledgePage });
const page = createRoute({ getParentRoute: () => root, path: "/pages/$", component: KnowledgePage });

export const routeTree = root.addChildren([home, board, backlog, issue, task, pages, page]);
export const router = createRouter({ routeTree, scrollRestoration: true });

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}
