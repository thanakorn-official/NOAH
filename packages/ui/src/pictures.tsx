import { useId, type ComponentProps, type CSSProperties, type MouseEvent, type ReactNode } from "react";
import { LOGOS } from "./logos";
import type { Statue } from "./statues/statue";

/** A ghost is not here yet. */
export type MoaiState = "whole" | "ghost";

/** A statue, which is also the logo of its program. `size` is the side of the square it stands in; with `unit` it takes
 *  its own room, at so much for one measure of it, so that several stand side by side at one scale. `filled` is how much
 *  of it has arrived, in percent, from the ground up: the rest is a ghost, or what is in `empty`. */
export function Moai({ of, size = 48, unit, state = "whole", filled, empty }: {
  of: Statue; size?: number; unit?: number | string; state?: MoaiState; filled?: number | undefined; empty?: Statue;
}) {
  const most = Math.max(of.wide, of.high);
  const scale = unit ?? size / most;
  const small = typeof scale === "number" && scale * most <= 64;
  const picture = (statue: Statue, style?: CSSProperties) => <img src={small ? statue.small : statue.large} alt="" draggable={false} style={style} />;
  return (
    <span className="ui-moai" data-state={filled !== undefined && !empty ? "ghost" : state} aria-hidden="true"
      style={{ "--unit": typeof scale === "number" ? `${scale}px` : scale, "--wide": of.wide, "--high": of.high, ...(unit === undefined ? { width: size, height: size } : {}) } as CSSProperties}>
      {picture(empty && filled !== undefined ? empty : of)}
      {filled !== undefined && picture(of, { clipPath: `inset(${100 - Math.min(100, filled) * (of.brim ?? 1)}% 0 0)` })}
    </span>
  );
}

/** The ledge a statue stands on. */
export function Ledge({ children }: { children: ReactNode }) {
  return <div className="ui-ledge">{children}</div>;
}

/** Statues side by side on one ledge, which goes on to the end of the row. Each has at least `place` pixels. */
export function Shelf({ label, place = 150, most, children }: { label?: string; place?: number; most?: number; children: ReactNode }) {
  return <ul className="ui-shelf" aria-label={label} data-most={most} style={{ "--place": `${place}px`, "--most": most } as CSSProperties}>{children}</ul>;
}

/** One place on the shelf: what stands there, under the ledge what is said about it, and below that what can be done
 *  with it. With `onPick` the statue and its words are one button, which a screen reader calls `said`. */
export function Stand({ picture, text, said, onPick, children, ...rest }: Omit<ComponentProps<"li">, "onClick"> & {
  picture: ReactNode; text: ReactNode; said?: string; onPick?: (event: MouseEvent) => void;
}) {
  const both = <><span className="ui-ledge">{picture}</span><span className="ui-stand-text">{text}</span></>;
  return (
    <li className="ui-stand" {...rest}>
      {onPick ? <button type="button" aria-label={said} onClick={onPick}>{both}</button> : <div>{both}</div>}
      {children && <div className="ui-stand-more" data-own-click="">{children}</div>}
    </li>
  );
}

export interface MeterItem { name: string; percent: number; note?: string | undefined }

/** How full each thing is, in lines that share their columns. It turns amber from 75% on and red from 90%. */
export function Meters({ items }: { items: readonly MeterItem[] }) {
  return (
    <ul className="ui-meters">
      {items.map(({ name, percent, note }) => (
        <li key={name} data-high={percent >= 75 && percent < 90 ? "" : undefined} data-full={percent >= 90 ? "" : undefined}>
          <span>{name}</span>
          <span className="ui-track" role="meter" aria-label={name} aria-valuenow={percent} aria-valuemin={0} aria-valuemax={100}><span style={{ width: `${percent}%` }} /></span>
          <b>{percent}%</b>
          {note && <small>{note}</small>}
        </li>
      ))}
    </ul>
  );
}

/** How far something has come. Without `percent` it only shows that it goes on. */
export function Progress({ text, percent }: { text: string; percent?: number | undefined }) {
  return (
    <span className="ui-progress">
      <span role="status">{text}</span>
      <span className="ui-track" role="progressbar" aria-label={text} aria-valuenow={percent} aria-valuemin={0} aria-valuemax={100} data-busy={percent === undefined ? "" : undefined}><span style={percent === undefined ? undefined : { width: `${percent}%` }} /></span>
    </span>
  );
}

/** A QR code from its dots, row by row, true for dark. */
export function QrCode({ size, dots, label }: { size: number; dots: readonly boolean[]; label: string }) {
  const path = dots.map((dark, i) => (dark ? `M${i % size} ${Math.floor(i / size)}h1v1h-1z` : "")).join("");
  // The quiet border a camera needs is part of the picture.
  return (
    <svg className="ui-qr" viewBox={`-3 -3 ${size + 6} ${size + 6}`} role="img" aria-label={label} shapeRendering="crispEdges"><path d={path} /></svg>
  );
}

/** The logo of an AI provider, by the id NOAH gives it. One it does not know, such as the user's own
 *  server, gets the first letter of its name. */
export function Logo({ of, name, size = 20 }: { of: string; name?: string | undefined; size?: number }) {
  const own = useId();
  const logo = Object.hasOwn(LOGOS, of) ? LOGOS[of] : undefined;
  if (!logo) return <span className="ui-logo" data-letter="" style={{ width: size, height: size, fontSize: size * 0.58 }} aria-hidden="true">{(name ?? of).trim().charAt(0).toUpperCase()}</span>;
  // Ids are the page's: two of the same logo would share a mask, and vanish when the first one is hidden.
  const body = logo.body.replace(/(id="|url\(#|href="#)/g, `$1${own}`);
  // The drawings are part of this package; nothing from outside ever gets here.
  return <svg className="ui-logo" width={size} height={size} viewBox={logo.box} aria-hidden="true" dangerouslySetInnerHTML={{ __html: body }} />;
}
