/** What an AI wrote, from its Markdown. Raw HTML in it stays text, links open in the browser, and pictures are links, as
 *  loading one would tell its server that the answer was read. This is `@noah/ui/markdown` and not in the index, because
 *  it needs `react-markdown` and `remark-gfm` in the program. */
import { memo, useMemo, useRef, type ComponentProps, type ReactNode } from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import { blocks } from "./blocks";
import { CopyButton, type Icon } from "./Button";

interface Reading {
  /** The button that copies a piece of code. */
  copy: { name: string; done: string; icon: Icon; doneIcon: Icon };
  onLink: (href: string) => void;
}

function Link({ href, onLink, children }: Pick<Reading, "onLink"> & { href?: string | undefined; children?: ReactNode }) {
  return <a href={href} title={href} onClick={(event) => { event.preventDefault(); if (href) onLink(href); }}>{children}</a>;
}

function Code({ copy, children }: Pick<Reading, "copy"> & { children?: ReactNode }) {
  const pre = useRef<HTMLPreElement>(null);
  return <div className="ui-code"><pre ref={pre}>{children}</pre><CopyButton bare small kind="quiet" text={() => pre.current?.textContent ?? ""} {...copy} /></div>;
}

const PLUGINS = [remarkGfm];

const Block = memo(function Block({ text, copy, onLink }: Reading & { text: string }) {
  return (
    <ReactMarkdown
      remarkPlugins={PLUGINS}
      components={{
        a: ({ href, children }) => <Link href={href} onLink={onLink}>{children}</Link>,
        img: ({ src, alt }: ComponentProps<"img">) => <Link href={typeof src === "string" ? src : undefined} onLink={onLink}>{alt || src}</Link>,
        pre: ({ children }) => <Code copy={copy}>{children}</Code>,
        table: ({ children }) => <div className="ui-prose-table"><table>{children}</table></div>,
      }}
    >{text}</ReactMarkdown>
  );
});

/** While an answer grows only its last piece is read again, as long as `copy` and `onLink` are the same ones each time. */
export const Markdown = memo(function Markdown({ text, copy, onLink }: Reading & { text: string }) {
  const pieces = useMemo(() => blocks(text), [text]);
  return <div className="ui-prose">{pieces.map((piece, at) => <Block key={at} text={piece} copy={copy} onLink={onLink} />)}</div>;
});
