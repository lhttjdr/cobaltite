import { Anchor } from "@mantine/core";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

/** Markdown without raw HTML. A link opens only on the web; a picture is not fetched. */
export const Text = ({ children }: { children: string }) => (
  <div className="text">
    <Markdown
      remarkPlugins={[remarkGfm]}
      components={{
        a: ({ href, children }) =>
          /^https?:/.test(href ?? "") ? (
            <Anchor href={href} target="_blank" rel="noreferrer">
              {children}
            </Anchor>
          ) : (
            <code>{children}</code>
          ),
        img: ({ alt }) => <span>{alt}</span>,
      }}
    >
      {children}
    </Markdown>
  </div>
);
