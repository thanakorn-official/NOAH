import { createContext, useContext, useRef, type ReactNode } from "react";
import type { Icon } from "./Button";
import { Close, type Closing } from "./Close";
import { useEscape, useVisit } from "./focus";
import { Hint } from "./words";

/** Whether this is the second sheet of a `Frame`, whose page is not what the window is about. */
export const Second = createContext(false);

/** The open page: its name, what can be done with all of it to the right, and under both what it is for in a line. One that came
 *  up over another, such as the settings of a small program, has an X there; Escape does the same. The reader is taken
 *  to it, but not to one on the second sheet, which only tells more about what they are at. With `fill` what is in it
 *  takes all the height there is, like a month. A statue as its `picture` stands beside the name, on the first thing of
 *  the page. */
export function Page({ title, lead, actions, picture, narrow, fill, close, children }: {
  title: string; lead?: ReactNode; actions?: ReactNode; picture?: ReactNode; narrow?: boolean; fill?: boolean; close?: Closing; children: ReactNode;
}) {
  const second = useContext(Second);
  const Title = second ? "h2" : "h1";
  const page = useRef<HTMLDivElement>(null);
  useEscape(close?.run);
  useVisit(page, close && !second ? title : null);
  return (
    <div ref={page} className="ui-page" tabIndex={close && !second ? -1 : undefined} data-narrow={narrow ? "" : undefined} data-fill={fill ? "" : undefined}>
      <header className="ui-page-head">
        <div className="ui-page-name">
          <Title>{title}</Title>
          {actions && <div className="ui-actions">{actions}</div>}
          {close && <Close {...close} />}
        </div>
        {lead && <p className="ui-lead">{lead}</p>}
        {picture}
      </header>
      {children}
    </div>
  );
}

/** Parts of a page beside each other where there is room for two, read from left to right and then down. Put parts of about
 *  the same height next to each other; a `wide` one has a row of its own. */
export function Columns({ children }: { children: ReactNode }) {
  return <div className="ui-columns">{children}</div>;
}

/** A part of a page under its own name, with `also` said small beside that. */
export function Section({ title, also, hint, actions, wide, children }: { title: string; also?: string; hint?: ReactNode; actions?: ReactNode; wide?: boolean; children: ReactNode }) {
  return (
    <section className="ui-section" aria-label={title} data-wide={wide ? "" : undefined}>
      <header>
        <div><h2>{title}{also && <> <small>{also}</small></>}</h2>{hint && <Hint>{hint}</Hint>}</div>
        {actions && <div className="ui-actions">{actions}</div>}
      </header>
      {children}
    </section>
  );
}

/** Things of one kind in rows: `Item`s in a list, or switches and choices with `plain`. Short ones that are many can lie in a
 *  `grid`, each on a piece of its own. */
export function Box({ plain, grid, label, children }: { plain?: boolean; grid?: boolean; label?: string; children: ReactNode }) {
  return plain ? <div className="ui-box">{children}</div> : <ul className={grid ? "ui-grid" : "ui-box"} aria-label={label}>{children}</ul>;
}

/** A row: what it is about to the left, what can be done to the right. `children` come under both. */
export function Item({ picture, title, text, end, plain, children }: {
  picture?: ReactNode; title: ReactNode; text?: ReactNode; end?: ReactNode; plain?: boolean; children?: ReactNode;
}) {
  const Tag = plain ? "div" : "li";
  return (
    <Tag className="ui-item">
      {picture}
      <div className="ui-item-text"><div>{title}</div>{text && <small>{text}</small>}</div>
      {end && <div className="ui-item-end">{end}</div>}
      {children}
    </Tag>
  );
}

/** A logo or an icon at the start of a row, as wide as a statue there. `off` greys out what is not there yet. */
export function Tile({ icon: Icon, off, children }: { icon?: Icon; off?: boolean; children?: ReactNode }) {
  return <span className="ui-tile" data-off={off ? "" : undefined}>{Icon && <Icon size={20} aria-hidden="true" />}{children}</span>;
}

/** The figures of a page. */
export function Stats({ items }: { items: ReadonlyArray<{ name: string; value: ReactNode; note?: ReactNode }> }) {
  return (
    <dl className="ui-stats">
      {items.map(({ name, value, note }) => <div key={name} className="ui-stat"><dt>{name}</dt><dd>{value}</dd>{note && <dd>{note}</dd>}</div>)}
    </dl>
  );
}

/** Where something will be once it has been looked up. `label` is read out. */
export function Bones({ count = 3, label }: { count?: number; label: string }) {
  return <div className="ui-bones" role="status"><span className="ui-hidden">{label}</span>{Array.from({ length: count }, (_, i) => <i key={i} />)}</div>;
}

/** Nothing here yet: why, and what to do about it in `children`. The `title` is left out where the page says it already. */
export function Empty({ picture, title, text, children }: { picture?: ReactNode; title?: string; text?: ReactNode; children?: ReactNode }) {
  return (
    <div className="ui-empty">
      {picture}
      {title && <b>{title}</b>}
      {text && <p>{text}</p>}
      {children && <div className="ui-actions">{children}</div>}
    </div>
  );
}
