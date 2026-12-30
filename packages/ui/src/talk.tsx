/** The parts of a conversation with an AI that look the same wherever one is held. Its answers are read by `@noah/ui/markdown`. */
import { useCallback, useEffect, useLayoutEffect, useRef, useState, type ComponentProps } from "react";
import { IconButton, type Icon } from "./Button";

/** This near the end, the view follows an answer as it grows. */
const NEAR = 80;
/** This far from it, there is a way back. */
const FAR = 400;

/** What a conversation rolls in: itself, or in a low window the page around it. */
function rolls(from: HTMLElement | null): HTMLElement | null {
  let at = from;
  while (at && !/auto|scroll/.test(getComputedStyle(at).overflowY)) at = at.parentElement;
  return at;
}

/** Keeps the end of a conversation in view while it grows, but not while the user reads further up; a new `turn` leads
 *  to the end again. `said` is what may make it longer, always as many things. When the reader is `far` from the end,
 *  there should be a way back: `Latest`. */
export function useFollow<T extends HTMLElement>(turn: unknown, said: readonly unknown[]) {
  const talk = useRef<T>(null);
  const follow = useRef(true);
  const [far, setFar] = useState(false);
  const toEnd = useCallback(() => {
    const view = rolls(talk.current);
    if (view) view.scrollTop = view.scrollHeight;
  }, []);
  useLayoutEffect(() => { follow.current = true; }, [turn]);
  useLayoutEffect(() => { if (follow.current) toEnd(); }, [turn, toEnd, ...said]);
  useEffect(() => {
    // A page that was just opened has been put at its top meanwhile.
    toEnd();
    const rolled = (event: Event) => {
      const view = rolls(talk.current);
      if (!view || event.target !== view) return;
      const left = view.scrollHeight - view.scrollTop - view.clientHeight;
      follow.current = left < NEAR;
      setFar(left > FAR);
    };
    window.addEventListener("scroll", rolled, true);
    return () => window.removeEventListener("scroll", rolled, true);
  }, [toEnd]);
  return { talk, far, toEnd };
}

/** The way back to the end of a conversation, over its last lines. The last thing in what rolls. */
export function Latest({ name, icon, run }: { name: string; icon: Icon; run: () => void }) {
  return <div className="ui-latest"><IconButton icon={icon} name={name} onClick={run} /></div>;
}

/** What the user said, on the right. */
export function Bubble(props: Omit<ComponentProps<"p">, "className">) {
  return <p {...props} className="ui-bubble" />;
}

/** Three stones set down one after the other while the AI thinks. */
export function Thinking({ children, ...rest }: Omit<ComponentProps<"p">, "className">) {
  return <p {...rest} className="ui-thinking"><i className="ui-stone" /><i className="ui-stone" /><i className="ui-stone" /><span>{children}</span></p>;
}
