import { useEffect, useRef, type ReactNode } from "react";
import { Close, type Closing } from "./Close";
import { Moai } from "./pictures";
import type { Statue } from "./statues/statue";

/** The ground settings lie on: at the side or the bottom of the window, or a piece of its own. With a `title` it
 *  says what it is, and `close` puts an X beside that. */
export function Panel({ edge = "none", title, close, children }: { edge?: "side" | "bottom" | "none"; title?: string; close?: Closing; children: ReactNode }) {
  const Tag = edge === "side" ? "aside" : "div";
  return <Tag className="ui-panel" data-edge={edge}>{title && <PanelTitle title={title} close={close} />}{children}</Tag>;
}

/** The name of what lies on a panel, with the X that puts it away. */
export function PanelTitle({ title, close }: { title: string; close?: Closing | undefined }) {
  return <header className="ui-panel-title"><h2>{title}</h2>{close && <Close {...close} />}</header>;
}

/** Something for the user to decide, with its buttons in `children`. `danger` is for what cannot be undone.
 *  `close` puts an X in the corner: the question goes away and nothing happens. Where
 *  something would be lost, Enter does that too. */
export function Ask({ title, text, danger, close, children }: { title?: string; text: string; danger?: boolean; close?: Closing; children: ReactNode }) {
  return (
    <section className="ui-ask" role={danger ? "alertdialog" : undefined} aria-label={title ?? text} data-danger={danger ? "" : undefined} data-closes={close ? "" : undefined}>
      {close && <Close {...close} focus={danger} />}
      {title && <h2>{title}</h2>}
      <p>{text}</p>
      <div className="ui-actions">{children}</div>
    </section>
  );
}

/** The card beside the tray. Its window has no height of its own: `onFit` gets the height of the page, the
 *  first time and whenever it changes. `onClose` is for the Escape key. `picture` is for a statue that shows more than
 *  whose card it is. */
export function Card({ of, picture, title, text, onFit, onClose, children }: {
  of: Statue; picture?: ReactNode; title: string; text?: string | undefined;
  onFit: (height: number, first: boolean) => void; onClose: () => void; children?: ReactNode;
}) {
  const card = useRef<HTMLDivElement>(null);
  const calls = useRef({ onFit, onClose });
  calls.current = { onFit, onClose };
  useEffect(() => {
    if (!card.current) return;
    let first = true;
    const watch = new ResizeObserver(([entry]) => {
      if (!entry) return;
      calls.current.onFit(Math.ceil(entry.borderBoxSize[0]?.blockSize ?? entry.contentRect.height), first);
      first = false;
    });
    watch.observe(card.current);
    const down = (event: KeyboardEvent) => { if (event.key === "Escape") calls.current.onClose(); };
    window.addEventListener("keydown", down);
    return () => { watch.disconnect(); window.removeEventListener("keydown", down); };
  }, []);
  return (
    <div ref={card} role="main" className="ui-card" data-of={of.of}>
      <header>
        {picture ?? <Moai of={of} size={60} />}
        <div><h1>{title}</h1>{text && <p>{text}</p>}</div>
      </header>
      {children}
    </div>
  );
}
