import type { ReactNode } from "react";

/** The ground settings lie on: at the side or the bottom of the window, or a piece of its own. */
export function Panel({ edge = "none", children }: { edge?: "side" | "bottom" | "none"; children: ReactNode }) {
  const Tag = edge === "side" ? "aside" : "div";
  return <Tag className="ui-panel" data-edge={edge}>{children}</Tag>;
}

/** Something for the user to decide, with its buttons in `children`. `danger` is for what cannot be undone. */
export function Ask({ title, text, danger, children }: { title?: string; text: string; danger?: boolean; children: ReactNode }) {
  return (
    <section className="ui-ask" role={danger ? "alertdialog" : undefined} aria-label={title ?? text} data-danger={danger ? "" : undefined}>
      {title && <h2>{title}</h2>}
      <p>{text}</p>
      <div className="ui-actions">{children}</div>
    </section>
  );
}
