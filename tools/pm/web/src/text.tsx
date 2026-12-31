import { Anchor } from "@mantine/core";
import Markdown, { type Components, defaultUrlTransform } from "react-markdown";
import remarkGfm from "remark-gfm";
import { markNames, Name } from "./links";

/** Made once: made anew with each drawing, an open choice of files would close. */
const PARTS: Components = {
  a: ({ href = "", children }) =>
    /^https?:/.test(href) ? (
      <Anchor href={href} target="_blank" rel="noreferrer">
        {children}
      </Anchor>
    ) : (
      <Name word={href.replace(/^name:/, "")}>{children}</Name>
    ),
  img: ({ alt }) => <span>{alt}</span>,
};

/** Markdown without raw HTML. What it names is a link; a link leads to these screens or to the web; a picture is not fetched. */
export const Text = ({ children }: { children: string }) => (
  <div className="text">
    <Markdown
      remarkPlugins={[remarkGfm]}
      rehypePlugins={[markNames as never]}
      urlTransform={(url) => (url.startsWith("name:") ? url : defaultUrlTransform(url))}
      components={PARTS}
    >
      {children}
    </Markdown>
  </div>
);
