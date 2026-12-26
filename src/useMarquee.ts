/** Choosing programs as files are chosen on a desktop: a click takes one, a box drawn over several takes them all,
 *  Ctrl or Shift adds to what is chosen. Ctrl+A takes all, Esc and a click on empty ground let go. */
import { useEffect, useRef, useState, type MouseEvent, type PointerEvent as ReactPointerEvent } from "react";

export interface Box { left: number; top: number; width: number; height: number }

const adds = (event: { ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }) => event.ctrlKey || event.metaKey || event.shiftKey;

/** Items carry `data-id` inside the element that `zone` is on, which also scrolls. */
export function useMarquee(ids: readonly string[], chosen: ReadonlySet<string>, choose: (next: Set<string>) => void) {
  const zone = useRef<HTMLElement>(null);
  const [drawn, setDrawn] = useState<{ box: Box; holds: ReadonlySet<string> } | null>(null);
  const dragged = useRef(false);
  const now = useRef({ ids, choose });
  now.current = { ids, choose };

  useEffect(() => {
    const keys = (event: KeyboardEvent) => {
      if (event.target instanceof Element && event.target.closest("input:not([type=checkbox]), textarea, select")) return;
      if (event.key === "Escape") now.current.choose(new Set());
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "a") {
        event.preventDefault();
        now.current.choose(new Set(now.current.ids));
      }
    };
    document.addEventListener("keydown", keys);
    return () => document.removeEventListener("keydown", keys);
  }, []);

  const start = (event: ReactPointerEvent<HTMLElement>) => {
    const target = event.target as HTMLElement;
    const ground = zone.current;
    if (event.button !== 0 || !ground || target.closest("[data-own-click]")) return;
    const view = ground.getBoundingClientRect();
    // On the scroll bar.
    if (event.clientX > view.left + ground.clientWidth) return;
    const from = { x: event.clientX, y: event.clientY + ground.scrollTop };
    const at = { x: event.clientX, y: event.clientY };
    const keep = adds(event) ? chosen : new Set<string>();
    let moved = false;
    let frame = 0;
    let next = new Set<string>();

    const draw = () => {
      const [left, right] = [Math.min(from.x, at.x), Math.max(from.x, at.x)];
      const y = from.y - ground.scrollTop;
      const [top, bottom] = [Math.min(y, at.y), Math.max(y, at.y)];
      // Drawn inside the scene, counted over all of it.
      const edge = { left: Math.max(left, view.left), right: Math.min(right, view.left + ground.clientWidth), top: Math.max(top, view.top), bottom: Math.min(bottom, view.bottom) };
      next = new Set(keep);
      for (const item of ground.querySelectorAll<HTMLElement>("[data-id]")) {
        const it = item.getBoundingClientRect();
        if (item.dataset.id && it.left < right && it.right > left && it.top < bottom && it.bottom > top) next.add(item.dataset.id);
      }
      setDrawn({ box: { left: edge.left, top: edge.top, width: Math.max(0, edge.right - edge.left), height: Math.max(0, edge.bottom - edge.top) }, holds: next });
    };
    // Held near the top or the bottom, the scene goes on scrolling.
    const roll = () => {
      const before = ground.scrollTop;
      if (at.y > view.bottom - 32) ground.scrollTop += 12;
      else if (at.y < view.top + 32) ground.scrollTop -= 12;
      if (ground.scrollTop !== before) draw();
      frame = window.requestAnimationFrame(roll);
    };
    const move = (to: PointerEvent) => {
      at.x = to.clientX;
      at.y = to.clientY;
      if (!moved && Math.hypot(at.x - from.x, at.y + ground.scrollTop - from.y) < 6) return;
      if (!moved) frame = window.requestAnimationFrame(roll);
      moved = dragged.current = true;
      draw();
    };
    const end = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
      window.cancelAnimationFrame(frame);
      setDrawn(null);
      // The click that follows a drag chooses nothing.
      if (moved) {
        now.current.choose(next);
        window.setTimeout(() => { dragged.current = false; }, 0);
      }
      else if (!target.closest("[data-id]") && !adds(event)) now.current.choose(new Set());
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
  };

  const toggle = (id: string) => {
    const next = new Set(chosen);
    if (!next.delete(id)) next.add(id);
    choose(next);
  };
  const click = (id: string, event: MouseEvent) => {
    if (dragged.current) return;
    if (adds(event)) toggle(id);
    else choose(new Set([id]));
  };

  // While the box is drawn only the stones show what it holds; the panel follows when it is let go.
  return { zone, box: drawn?.box ?? null, shown: drawn?.holds ?? chosen, start, click, toggle };
}
