/** Choosing several things as files are chosen on a desktop: a box drawn over them takes them all, Ctrl or Shift adds
 *  to what is chosen, Ctrl+A takes all, Esc and a click on empty ground let go. A click on one opens it; once some are
 *  chosen it adds that one or leaves it out. */
import { useEffect, useRef, useState, type CSSProperties, type MouseEvent, type ReactNode } from "react";
import { IconButton, type Icon } from "./Button";
import type { Closing } from "./Close";
import { useEscape } from "./focus";
import { Hint } from "./words";

const adds = (event: { ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }) => event.ctrlKey || event.metaKey || event.shiftKey;
const NOTHING: ReadonlySet<string> = new Set();

/** Items carry `data-id`, and what has a click of its own in them `data-own-click`. `ground` goes on something inside
 *  the page's <main>, which is what scrolls; `box` is drawn anywhere on the page. */
export function useMarquee({ ids, chosen, choose, onPick, onGround }: {
  ids: readonly string[]; chosen: ReadonlySet<string>; choose: (next: ReadonlySet<string>) => void;
  onPick: (id: string) => void; onGround: () => void;
}) {
  const ground = useRef<HTMLDivElement>(null);
  const [drawn, setDrawn] = useState<{ box: CSSProperties; holds: ReadonlySet<string> } | null>(null);
  const dragged = useRef(false);
  const now = useRef({ ids, chosen, choose, onGround });
  now.current = { ids, chosen, choose, onGround };
  // After whatever was opened for those that are chosen.
  useEscape(chosen.size > 0 ? () => choose(NOTHING) : undefined);

  useEffect(() => {
    const keys = (event: KeyboardEvent) => {
      if (event.defaultPrevented || document.querySelector("dialog[open], .ui-popover[data-open]")) return;
      if (event.target instanceof Element && event.target.closest("input:not([type=checkbox]), textarea, select")) return;
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "a") {
        event.preventDefault();
        now.current.choose(new Set(now.current.ids));
      }
    };
    document.addEventListener("keydown", keys);
    return () => document.removeEventListener("keydown", keys);
  }, []);

  useEffect(() => {
    const page = ground.current?.closest("main");
    if (!page) return;
    let stop = () => {};
    const start = (event: PointerEvent) => {
      const target = event.target as HTMLElement;
      const item = target.closest("[data-id]");
      if (event.button !== 0 || target.closest("[data-own-click], dialog, .ui-popover") || (!item && target.closest("button, a, label, input, summary"))) return;
      const view = page.getBoundingClientRect();
      // On the scroll bar.
      if (event.clientX > view.left + page.clientLeft + page.clientWidth) return;
      const from = { x: event.clientX, y: event.clientY + page.scrollTop };
      const at = { x: event.clientX, y: event.clientY };
      const keep = adds(event) ? now.current.chosen : NOTHING;
      let moved = false;
      let frame = 0;
      let next: ReadonlySet<string> = NOTHING;

      const draw = () => {
        const [left, right] = [Math.min(from.x, at.x), Math.max(from.x, at.x)];
        const y = from.y - page.scrollTop;
        const [top, bottom] = [Math.min(y, at.y), Math.max(y, at.y)];
        // Drawn inside the page, counted over all of it.
        const edge = { left: Math.max(left, view.left), right: Math.min(right, view.left + page.clientWidth), top: Math.max(top, view.top), bottom: Math.min(bottom, view.bottom) };
        const holds = new Set(keep);
        for (const one of page.querySelectorAll<HTMLElement>("[data-id]")) {
          const it = one.getBoundingClientRect();
          if (one.dataset.id && it.left < right && it.right > left && it.top < bottom && it.bottom > top) holds.add(one.dataset.id);
        }
        next = holds;
        setDrawn({ box: { left: edge.left, top: edge.top, width: Math.max(0, edge.right - edge.left), height: Math.max(0, edge.bottom - edge.top) }, holds });
      };
      // Held near the top or the bottom, the page goes on scrolling.
      const roll = () => {
        const before = page.scrollTop;
        if (at.y > view.bottom - 32) page.scrollTop += 12;
        else if (at.y < view.top + 32) page.scrollTop -= 12;
        if (page.scrollTop !== before) draw();
        frame = window.requestAnimationFrame(roll);
      };
      const move = (to: PointerEvent) => {
        at.x = to.clientX;
        at.y = to.clientY;
        if (!moved && Math.hypot(at.x - from.x, at.y + page.scrollTop - from.y) < 6) return;
        if (!moved) frame = window.requestAnimationFrame(roll);
        moved = dragged.current = true;
        draw();
      };
      const end = () => {
        stop();
        setDrawn(null);
        // The click that follows a drag picks nothing.
        if (moved) {
          now.current.choose(next);
          window.setTimeout(() => { dragged.current = false; }, 0);
        }
        else if (!item && !adds(event)) { now.current.choose(NOTHING); now.current.onGround(); }
      };
      stop = () => {
        window.removeEventListener("pointermove", move);
        window.removeEventListener("pointerup", end);
        window.removeEventListener("pointercancel", end);
        window.cancelAnimationFrame(frame);
      };
      window.addEventListener("pointermove", move);
      window.addEventListener("pointerup", end);
      window.addEventListener("pointercancel", end);
    };
    page.addEventListener("pointerdown", start);
    return () => { page.removeEventListener("pointerdown", start); stop(); };
  }, []);

  const toggle = (id: string) => {
    const next = new Set(chosen);
    if (!next.delete(id)) next.add(id);
    choose(next);
  };
  const click = (id: string, event: MouseEvent) => {
    if (dragged.current) return;
    if (adds(event) || chosen.size > 0) toggle(id);
    else onPick(id);
  };

  // While the box is drawn only the things in it show that they are held; the rest follows when it is let go.
  const box = drawn && <div className="ui-marquee" style={drawn.box} aria-hidden="true" />;
  return { ground, box, shown: drawn?.holds ?? chosen, click, toggle };
}

/** The tick on the picture of a thing that can be chosen with others. It stays out of the way until it matters. */
export function Pick({ name, on, onChange }: { name: string; on: boolean; onChange: () => void }) {
  return <label className="ui-check ui-pick" data-own-click="" title={name}><input type="checkbox" checked={on} aria-label={name} onChange={onChange} /></label>;
}

/** What can be done with all that is chosen, floating at the foot of the page. */
export function Several({ text, close, closeIcon, hint, children }: { text: string; close: Closing; closeIcon: Icon; hint?: ReactNode; children: ReactNode }) {
  return (
    <div className="ui-several" role="toolbar" aria-label={text} data-own-click="">
      <strong role="status">{text}</strong>
      <div className="ui-actions">{children}</div>
      <IconButton small kind="quiet" icon={closeIcon} name={close.name} onClick={close.run} />
      {hint && <Hint>{hint}</Hint>}
    </div>
  );
}
