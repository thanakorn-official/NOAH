import { useEffect, useLayoutEffect, useRef, type RefObject } from "react";

/** What Escape puts away, the last to come up at the end. */
const up: Array<RefObject<(() => void) | undefined>> = [];

function onEscape(event: KeyboardEvent) {
  if (event.key !== "Escape" || event.defaultPrevented || document.querySelector("dialog[open], .ui-popover[data-open]")) return;
  event.preventDefault();
  up.at(-1)?.current?.();
}

/** Escape puts away what came up last, one thing at a press. A dialog, an open menu and whatever has taken the key
 *  come before all of them. */
export function useEscape(run: (() => void) | undefined) {
  const last = useRef(run);
  last.current = run;
  const listens = run !== undefined;
  useEffect(() => {
    if (!listens) return;
    if (up.push(last) === 1) window.addEventListener("keydown", onEscape);
    return () => {
      up.splice(up.indexOf(last), 1);
      if (up.length === 0) window.removeEventListener("keydown", onEscape);
    };
  }, [listens]);
}

/** Takes the reader to something that has just come up, and back to where they were once it is gone. `of` is what it
 *  is about: when that changes, they are taken there anew. Nothing is done while it is null. */
export function useVisit(there: RefObject<HTMLElement | null>, of: unknown) {
  useLayoutEffect(() => {
    if (of === null) return;
    const element = there.current;
    const before = document.activeElement;
    element?.focus({ preventScroll: true });
    return () => { if (element?.contains(document.activeElement) && before instanceof HTMLElement && before.isConnected) before.focus({ preventScroll: true }); };
  }, [there, of]);
}
