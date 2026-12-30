import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { Button, type ButtonProps, type Icon } from "./Button";

const GAP = 6;
/** How near the edge of the window it may come. */
const EDGE = 8;

interface PopoverProps extends Omit<ButtonProps, "children" | "onClick" | "name"> {
  /** Written on the button; with `bare` it has only its icon, and the name is read out and shown on hover. */
  name: string; bare?: boolean;
  /** What stands on the button in place of its name. */
  face?: ReactNode;
  /** The edge of the button its panel lines up with. */
  side?: "start" | "end";
  /** `close` is for what is done with it once something was picked. */
  children: ReactNode | ((close: () => void) => ReactNode);
}

/** A button with a small panel under it, over everything else. A press beside it, Escape and `close` put it away. */
export function Popover({ name, bare, face, side = "start", children, ...rest }: PopoverProps) {
  const button = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const id = useId();
  const [open, setOpen] = useState(false);
  const close = useCallback(() => panel.current?.hidePopover(), []);

  // Under the button, or over it where there is more room; never out of the window, and gone with its button.
  const place = useCallback(() => {
    if (!button.current || !panel.current) return;
    const at = button.current.getBoundingClientRect();
    if (at.bottom < 0 || at.top > window.innerHeight || at.width === 0) return close();
    const { style, offsetWidth: width, scrollHeight: height } = panel.current;
    const below = window.innerHeight - at.bottom - GAP - EDGE;
    const above = at.top - GAP - EDGE;
    const up = height > below && above > below;
    const left = side === "end" ? at.right - width : at.left;
    style.left = `${Math.max(EDGE, Math.min(left, window.innerWidth - width - EDGE))}px`;
    style.top = `${up ? Math.max(EDGE, at.top - GAP - Math.min(height, above)) : at.bottom + GAP}px`;
    style.maxHeight = `${up ? above : below}px`;
  }, [close, side]);
  useLayoutEffect(() => { if (open) place(); });
  useEffect(() => {
    if (!open) return;
    // From here the arrows go into it, and Escape gives the focus back to the button.
    if (!panel.current?.contains(document.activeElement)) panel.current?.focus({ preventScroll: true });
    const moved = (event: Event) => { if (event.target !== panel.current) place(); };
    window.addEventListener("scroll", moved, true);
    window.addEventListener("resize", place);
    return () => { window.removeEventListener("scroll", moved, true); window.removeEventListener("resize", place); };
  }, [open, place]);

  /** The arrows go from one thing to the next, as in any menu. */
  const step = (event: KeyboardEvent<HTMLDivElement>) => {
    const by = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (!by || (event.target as HTMLElement).matches("input:not([type=checkbox], [type=radio]), textarea, select")) return;
    const all = [...event.currentTarget.querySelectorAll<HTMLElement>("button:not(:disabled), input:not(:disabled)")];
    if (all.length === 0) return;
    event.preventDefault();
    const at = all.indexOf(document.activeElement as HTMLElement);
    all[at < 0 ? (by > 0 ? 0 : all.length - 1) : (at + by + all.length) % all.length]?.focus();
  };

  return (
    <>
      <Button {...rest} ref={button} popoverTarget={id} aria-expanded={open} aria-controls={id} {...(bare ? { "aria-label": name, title: name } : {})}>{face ?? (!bare && name)}</Button>
      <div ref={panel} id={id} popover="auto" tabIndex={-1} className="ui-popover" role="group" aria-label={name} data-open={open ? "" : undefined} onToggle={(event) => setOpen(event.newState === "open")} onKeyDown={step}>
        {open && (typeof children === "function" ? children(close) : children)}
      </div>
    </>
  );
}

export interface MenuItem {
  /** Needed where two may have the same name. Also `data-item` on it, for tests. */
  key?: string;
  name: string; hint?: string | undefined; icon?: Icon; picture?: ReactNode;
  /** For what cannot be undone. */
  tone?: "danger";
  /** The one that is on now. */
  current?: boolean; disabled?: boolean;
  run: () => void;
}

/** What can be done with something, behind one button. A null is a line between two kinds. */
export function Menu({ items, ...rest }: Omit<PopoverProps, "children"> & { items: ReadonlyArray<MenuItem | null> }) {
  return (
    <Popover {...rest}>
      {(close) => (
        <ul className="ui-menu">
          {items.map((item, i) => (item === null ? <li key={`line ${i}`} role="separator" /> : (
            <li key={item.key ?? item.name}>
              <button type="button" data-item={item.key} data-tone={item.tone} aria-current={item.current || undefined} disabled={item.disabled} onClick={() => { close(); item.run(); }}>
                {item.picture ?? (item.icon && <item.icon size={17} aria-hidden="true" />)}
                <span>{item.name}{item.hint && <small>{item.hint}</small>}</span>
              </button>
            </li>
          )))}
        </ul>
      )}
    </Popover>
  );
}
