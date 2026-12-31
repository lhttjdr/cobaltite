import { Button, Tooltip } from "@mantine/core";
import { useMemo, useState } from "react";
import { canWrite, newKey, useChange } from "./api/change";
import type { Entry, Head, Issue } from "./api/types";
import { MemberName } from "./member";
import { MentionArea, useChoices, workedAt, written } from "./mention";
import { READ_ONLY, when } from "./ui";
import { Text } from "./text";

export const Entries = ({ list }: { list: Entry[] }) => (
  <ol className="history">
    {list.map((e) => (
      <li key={e.number} className={e.of_user ? "of-user" : undefined}>
        <time>{e.at != null && when(e.at)}</time>
        <div>
          {(e.of_user || e.by) && <b>{e.of_user ? "您" : <MemberName id={e.by!} />}</b>}
          <Text>{e.text}</Text>
        </div>
      </li>
    ))}
  </ol>
);

/** The talk about an issue or a task, the newest last, and a place to write. */
export function Comments({ issue, item, list }: { issue: Issue; item: string; list: Entry[] }) {
  const head: Head = issue.head;
  const { all, failed } = useChoices(useMemo(() => workedAt(issue), [issue]));
  const [text, setText] = useState("");
  const [key, setKey] = useState(newKey);
  const send = useChange(() => {
    setText("");
    setKey(newKey());
  });
  const write = canWrite(head);
  return (
    <>
      {list.length ? <Entries list={list} /> : <p className="muted">还没有评论。</p>}
      <form
        onSubmit={(e) => {
          e.preventDefault();
          if (text.trim()) send.mutate({ change: { what: "comment", item, text: written(text.trim(), all) }, key });
        }}
      >
        <MentionArea
          all={all}
          failed={failed}
          aria-label="写评论"
          placeholder={write ? "写评论，@ 提到成员" : READ_ONLY}
          disabled={!write}
          autosize
          minRows={2}
          value={text}
          onText={(t) => {
            setText(t);
            setKey(newKey());
          }}
        />
        {send.error && <p className="refused" role="alert">{send.error.message}</p>}
        <Tooltip label={READ_ONLY} disabled={write}>
          <span className="send">
            <Button type="submit" size="xs" disabled={!write || !text.trim()} loading={send.isPending}>
              发送
            </Button>
          </span>
        </Tooltip>
      </form>
    </>
  );
}
