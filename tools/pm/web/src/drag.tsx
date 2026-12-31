import { draggable, dropTargetForElements } from "@atlaskit/pragmatic-drag-and-drop/element/adapter";
import { type ElementType, type ReactNode, useEffect, useRef, useState } from "react";

/** Something which can be dragged; `id` tells the place where it is dropped what came. */
export function Drag({ as: Tag = "div", kind, id, on, children, ...rest }: { as?: ElementType; kind: string; id: string; on: boolean; children: ReactNode; [prop: string]: unknown }) {
  const box = useRef<HTMLElement>(null);
  const [away, setAway] = useState(false);
  useEffect(() => {
    if (!on || !box.current) return;
    return draggable({ element: box.current, getInitialData: () => ({ kind, id }), onDragStart: () => setAway(true), onDrop: () => setAway(false) });
  }, [on, kind, id]);
  return (
    <Tag {...rest} ref={box} data-away={away || undefined} data-drag={on || undefined}>
      {children}
    </Tag>
  );
}

/** A place which takes what `takes` says yes to. */
export function Drop({ as: Tag = "div", kind, takes, drop, children, ...rest }: { as?: ElementType; kind: string; takes?: (id: string) => boolean; drop: (id: string) => void; children: ReactNode; [prop: string]: unknown }) {
  const box = useRef<HTMLElement>(null);
  const [over, setOver] = useState(false);
  const now = useRef({ takes, drop });
  now.current = { takes, drop };
  useEffect(() => {
    if (!box.current) return;
    return dropTargetForElements({
      element: box.current,
      canDrop: ({ source }) => source.data.kind === kind && (now.current.takes?.(String(source.data.id)) ?? true),
      onDragEnter: () => setOver(true),
      onDragLeave: () => setOver(false),
      onDrop: ({ source }) => {
        setOver(false);
        now.current.drop(String(source.data.id));
      },
    });
  }, [kind]);
  return (
    <Tag {...rest} ref={box} data-over={over || undefined}>
      {children}
    </Tag>
  );
}
