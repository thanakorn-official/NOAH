import { useId, type CSSProperties } from "react";
import { LOGOS } from "./logos";
import { drawMark, type MarkName } from "./marks";
import { drawMoai, type MoaiName, type Tone } from "./moai";

/** A ghost is not here yet; a buried one shows only its head, because it cannot be had yet. */
export type MoaiState = "whole" | "ghost" | "buried";

const drawn = new Map<string, string>();
function picture(key: string, draw: () => string): string {
  let url = drawn.get(key);
  if (!url) drawn.set(key, url = `data:image/svg+xml,${encodeURIComponent(draw())}`);
  return url;
}

/** The logo of a program: what is on its icon. NOAH's is its moai; no other has one. */
export function Mark({ of, size }: { of: MarkName; size: number }) {
  return <img className="ui-mark" src={picture(`mark ${of}`, () => drawMark(of))} width={size} height={size} alt="" draggable={false} />;
}

/** The moai of a program, with its thing. `filled` is how much of it has arrived, in percent, from the
 *  ground up; the rest is a ghost. */
export function Moai({ of, size, state = "whole", tone = "stone", filled }: {
  of: MoaiName; size: number; state?: MoaiState; tone?: Tone; filled?: number | undefined;
}) {
  const near = size <= 32;
  const url = picture(`${of} ${near} ${tone}`, () => drawMoai(of, { near, tone }));
  const image = (style?: CSSProperties) => <img src={url} alt="" draggable={false} style={style} />;
  return (
    <span className="ui-moai" data-state={filled === undefined ? state : "ghost"} style={{ width: size, height: size }} aria-hidden="true">
      {image()}
      {filled !== undefined && image({ clipPath: `inset(${100 - filled}% 0 0)` })}
    </span>
  );
}

/** A program's moai on the ground it stands on, in the colour of the program. The caller gives it its size. */
export function Stand({ of, ...moai }: Parameters<typeof Moai>[0]) {
  return <span className="ui-stand" data-of={of}><Moai of={of} {...moai} /></span>;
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
