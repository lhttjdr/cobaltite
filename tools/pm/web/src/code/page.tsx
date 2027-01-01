import { Button, useComputedColorScheme } from "@mantine/core";
import { getRouteApi, Link } from "@tanstack/react-router";
import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { useCodePlaces, useCodeTree, type Place, type TreeEntry } from "../api/code";
import { issueOf } from "../ui";
import { DiffView } from "./diff";
import { ReadView } from "./read";

const codeRoute = getRouteApi("/code");

export type CodeSearch = {
  place?: string;
  path?: string;
  line?: string | number;
  of?: string;
  rev?: string;
  view?: string;
  from?: string;
  to?: string;
};

export function defaultPlace(places: Place[] | undefined, issue: string | undefined): string {
  if (!places || places.length === 0) return "main";
  if (issue) {
    const own = places.find((p) => p.kind === "worktree" && p.issue === issue);
    if (own) return own.id;
  }
  return places.some((p) => p.id === "main") ? "main" : places[0]!.id;
}

export function placeLabel(place: Pick<Place, "id" | "label" | "issue">): string {
  if (place.id === "main") return "main";
  return place.issue ? `${place.label}（${place.issue}）` : place.label;
}

function TreeDir({
  place,
  dir,
  expanded,
  toggle,
  path,
  onOpen,
}: {
  place: string;
  dir: string;
  expanded: Set<string>;
  toggle: (path: string) => void;
  path: string;
  onOpen: (path: string) => void;
}) {
  const query = useCodeTree(place, dir);
  if (query.isLoading) return dir === "" ? <p className="muted">正在读取</p> : null;
  if (query.error) return <p role="alert">{query.error.message}</p>;
  const entries: TreeEntry[] = query.data?.entries ?? [];
  if (dir !== "" && entries.length === 0) return null;
  return (
    <ul className="tree-dir">
      {entries.map((entry) =>
        entry.kind === "dir" ? (
          <li key={entry.path}>
            <div className="tree-row">
              <button
                type="button"
                className="fold"
                aria-expanded={expanded.has(entry.path)}
                aria-label={`${expanded.has(entry.path) ? "折叠" : "展开"} ${entry.path}`}
                onClick={() => toggle(entry.path)}
              />
              <button type="button" className="tree-name" onClick={() => toggle(entry.path)}>
                {entry.name}
              </button>
            </div>
            {expanded.has(entry.path) && (
              <TreeDir place={place} dir={entry.path} expanded={expanded} toggle={toggle} path={path} onOpen={onOpen} />
            )}
          </li>
        ) : (
          <li key={entry.path}>
            <div className="tree-row">
              <span className="tree-space" />
              <button
                type="button"
                className={entry.path === path ? "tree-name file on" : "tree-name file"}
                aria-current={entry.path === path ? "true" : undefined}
                onClick={() => onOpen(entry.path)}
              >
                {entry.name}
              </button>
            </div>
          </li>
        ),
      )}
    </ul>
  );
}

export function CodePage() {
  const search = codeRoute.useSearch();
  const navigate = codeRoute.useNavigate();
  const queryClient = useQueryClient();
  const dark = useComputedColorScheme("light") === "dark";
  const placesQuery = useCodePlaces();
  const places = placesQuery.data?.places;
  const ofItem = search.of ? issueOf(search.of) : undefined;
  const placeId = search.place ?? defaultPlace(places, ofItem);
  const place = places?.find((p) => p.id === placeId);
  const [expanded, setExpanded] = useState<Set<string>>(new Set());

  function go(patch: Partial<CodeSearch>, replace = false) {
    navigate({
      to: "/code",
      replace,
      search: ((previous: CodeSearch) => {
        const next: CodeSearch = { ...previous, ...patch };
        for (const key of Object.keys(next) as (keyof CodeSearch)[]) if (next[key] === undefined) delete next[key];
        return next;
      }) as never,
    });
  }

  useEffect(() => {
    if (!places || search.place) return;
    go({ place: defaultPlace(places, ofItem) }, true);
  }, [places, search.place, ofItem]);

  useEffect(() => {
    setExpanded(new Set());
  }, [placeId]);

  useEffect(() => {
    if (!search.path) return;
    const parts = search.path.split("/");
    parts.pop();
    if (!parts.length) return;
    setExpanded((previous) => {
      let changed = false;
      const next = new Set(previous);
      let acc = "";
      for (const part of parts) {
        acc = acc ? `${acc}/${part}` : part;
        if (!next.has(acc)) {
          next.add(acc);
          changed = true;
        }
      }
      return changed ? next : previous;
    });
  }, [search.path, placeId]);

  const toggle = (path: string) =>
    setExpanded((previous) => {
      const next = new Set(previous);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });

  const main = places?.find((p) => p.id === "main");
  const here = places?.find((p) => p.id === placeId);
  const showDiff = () => {
    go({ view: "diff", from: main?.commit, to: here?.commit, path: undefined, line: undefined, rev: undefined }, true);
  };

  const fallback: Place = { id: "main", kind: "main", label: "main", root: "", branch: null, commit: "", issue: null };
  const listed = places && places.length ? places : [fallback];
  const options = listed.some((p) => p.id === placeId) ? listed : [...listed, { ...fallback, id: placeId, kind: "worktree" as const, label: placeId }];

  return (
    <main className="page code-page">
      <div className="title">
        <h1>代码</h1>
        <label className="place-pick">
          位置：
          <select
            aria-label="位置"
            value={placeId}
            onChange={(event) => {
              const next = event.target.value;
              go({ place: next, path: undefined, line: undefined, rev: undefined });
            }}
          >
            {options.map((option) => (
              <option key={option.id} value={option.id}>
                {placeLabel(option)}
              </option>
            ))}
          </select>
        </label>
        <Button size="xs" variant="subtle" onClick={() => queryClient.invalidateQueries()}>
          刷新
        </Button>
      </div>
      {place?.issue && (
        <p className="crumb">
          工作树 {place.label} · <Link to="/issue/$id" params={{ id: place.issue }}>{place.issue}</Link>
        </p>
      )}
      {placesQuery.error && (
        <p role="alert" className="stale">
          {placesQuery.error.message}
        </p>
      )}
      <div className="code-layout">
        <aside className="code-tree" aria-label="文件">
          <TreeDir place={placeId} dir="" expanded={expanded} toggle={toggle} path={search.path ?? ""} onOpen={(path) => go({ path })} />
        </aside>
        <section className="code-pane">
          {search.view === "diff" ? (
            <DiffView placeId={placeId} place={place} places={places} from={search.from} to={search.to} path={search.path} dark={dark} go={(patch) => go(patch, true)} />
          ) : (
            <ReadView
              place={place}
              placeId={placeId}
              path={search.path ?? ""}
              line={search.line}
              of={search.of}
              rev={search.rev}
              dark={dark}
              onNavigate={(patch) => navigate({ to: "/code", search: { place: patch.place, path: patch.path, line: patch.line } as never })}
              onShowDiff={showDiff}
            />
          )}
        </section>
      </div>
    </main>
  );
}
