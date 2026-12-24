import type { ReactNode } from "react";

export type StoneState = "whole" | "half" | "outline" | "buried";

/** A program or a provider as a stone. `filled` is how much of it has arrived, in percent. */
export function Stone({ state, small, busy, filled, children }: {
  state: StoneState; small?: boolean; busy?: boolean; filled?: number | undefined; children?: ReactNode;
}) {
  return (
    <span className="ui-stone" data-state={state} data-small={small ? "" : undefined} data-busy={busy ? "" : undefined} aria-hidden="true">
      {filled !== undefined && <span className="ui-fill" style={{ height: `${filled}%` }} />}
      {children}
    </span>
  );
}

export interface MeterItem { name: string; percent: number; note?: string | undefined }

/** How full each thing is, in lines that share their columns. From 90% on it warns. */
export function Meters({ items }: { items: readonly MeterItem[] }) {
  return (
    <ul className="ui-meters">
      {items.map(({ name, percent, note }) => (
        <li key={name} data-full={percent >= 90 ? "" : undefined}>
          <span>{name}</span>
          <span className="ui-track" role="meter" aria-label={name} aria-valuenow={percent} aria-valuemin={0} aria-valuemax={100}><span style={{ width: `${percent}%` }} /></span>
          <b>{percent}%</b>
          {note && <small>{note}</small>}
        </li>
      ))}
    </ul>
  );
}
