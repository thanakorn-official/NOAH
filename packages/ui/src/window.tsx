import { createContext, useCallback, useContext, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type ReactNode } from "react";
import { createPortal } from "react-dom";
import type { Icon } from "./Button";
import { Close, type Closing } from "./Close";
import { useEscape, useVisit } from "./focus";
import type { MarkName } from "./marks";
import { Second } from "./page";
import { Mark } from "./pictures";
import { Menu } from "./Popover";

/** Whether a media query holds, for what CSS alone cannot do. */
export function useMedia(query: string): boolean {
  const subscribe = useCallback((changed: () => void) => {
    const media = matchMedia(query);
    media.addEventListener("change", changed);
    return () => media.removeEventListener("change", changed);
  }, [query]);
  return useSyncExternalStore(subscribe, () => matchMedia(query).matches);
}

export interface Place<P extends string> {
  id: P;
  name: string;
  /** Under the sign where the window is narrow. */
  short?: string;
  icon: Icon;
  /** How many things there ask for something, and what that is in words. */
  count?: number;
  counted?: string;
  tone?: "warn";
  /** Said quietly beside the name, such as `3/12`. */
  note?: string | undefined;
}

/** Where a `Side` goes: over the edge of the window, wherever on the page it is written. */
const Edge = createContext<{ edge: HTMLElement | null; hold: (by: number) => void }>({ edge: null, hold: () => undefined });

/** As many signs as fit side by side under a thumb. */
const UNDER_THUMB = 5;
const Dots: Icon = ({ size }) => <svg viewBox="0 0 24 24" width={size} height={size} fill="currentColor" aria-hidden="true"><circle cx="5" cy="12" r="2" /><circle cx="12" cy="12" r="2" /><circle cx="19" cy="12" r="2" /></svg>;

/** The window: where one can go to the left, and the open page on its sheet. In a window as narrow as a phone the
 *  places are at the bottom, and a `Side` covers all of it. */
export function Shell<P extends string>({ brand, head, search, label, skip, more, places, foot, at, onGo, children }: {
  brand: ReactNode;
  /** Over the places: what all of them are about, such as the open project. On a phone it stands in for the brand. */
  head?: ReactNode;
  search?: { name: string; keys?: string; icon: Icon; run: () => void };
  /** What the menu is, and the link that skips it, for those who do not see it. */
  label: string; skip: string;
  /** What the sign says that holds the places a phone has no room for. Needed with more than five in all. */
  more?: string;
  places: readonly Place<P>[]; foot?: readonly Place<P>[];
  at: P; onGo: (to: P) => void;
  children: ReactNode;
}) {
  const main = useRef<HTMLElement>(null);
  const [edge, setEdge] = useState<HTMLElement | null>(null);
  const [sides, setSides] = useState(0);
  const hold = useCallback((by: number) => setSides((now) => now + by), []);
  const side = useMemo(() => ({ edge, hold }), [edge, hold]);
  const signs = useMedia("(max-width: 980px)");
  const phone = useMedia("(max-width: 640px)");
  const covered = phone && sides > 0;
  useLayoutEffect(() => { main.current?.scrollTo(0, 0); }, [at]);
  const find = (small?: boolean) => search && (
    <button type="button" className="ui-search" title={signs || small ? search.name : undefined} aria-label={search.name} onClick={search.run}>
      <search.icon size={17} aria-hidden="true" /><span>{search.name}</span>{search.keys && <kbd>{search.keys}</kbd>}
    </button>
  );
  const list = (items: readonly Place<P>[], isFoot?: boolean) => (
    <ul className={isFoot ? "ui-nav-foot" : undefined}>
      {items.map(({ id, name, short, icon: Sign, count, counted, tone, note }) => (
        <li key={id}>
          <button type="button" className="ui-nav-go" data-to={id} title={signs ? name : undefined} aria-label={count && counted ? `${name}, ${counted}` : name} aria-current={at === id ? "page" : undefined} onClick={() => onGo(id)}>
            <Sign size={19} aria-hidden="true" />
            <span>{name}</span>
            <span className="ui-nav-short">{short ?? name}</span>
            {count ? <span className="ui-count" data-tone={tone}>{count}</span> : note && <small>{note}</small>}
          </button>
        </li>
      ))}
    </ul>
  );
  const all = [...places, ...(foot ?? [])];
  const folded = phone && more !== undefined && all.length > UNDER_THUMB;
  const [near, far] = [all.slice(0, UNDER_THUMB - 1), all.slice(UNDER_THUMB - 1)];
  return (
    <div className="ui-shell">
      <a className="ui-skip" href="#ui-main" onClick={(event) => { event.preventDefault(); main.current?.focus(); }}>{skip}</a>
      <header className="ui-top" inert={covered}>{phone && head ? <div className="ui-nav-head">{head}</div> : <div className="ui-brand">{brand}</div>}{find(true)}</header>
      <nav className="ui-nav" aria-label={label} inert={covered}>
        <div className="ui-brand">{brand}</div>
        {find()}
        {!phone && head && <div className="ui-nav-head">{head}</div>}
        {folded ? <>
          {list(near)}
          <div className="ui-nav-more" data-here={far.some(({ id }) => id === at) ? "" : undefined}>
            <Menu name={more} icon={Dots} kind="quiet" side="end" face={<>{more}{far.some(({ count }) => count) && <span className="ui-count" data-tone="warn">!</span>}</>}
              items={far.map(({ id, name, icon, counted, count, note }) => ({ name, icon, hint: count ? counted : note, current: id === at, run: () => onGo(id) }))} />
          </div>
        </> : <>
          {list(places)}
          {foot && list(foot, true)}
        </>}
      </nav>
      <main ref={main} id="ui-main" className="ui-main" tabIndex={-1} inert={covered}><Edge value={side}>{children}</Edge></main>
      <div ref={setEdge} className="ui-edge" />
    </div>
  );
}

/** The window of a program that has one page: its name, and in `top` what can be done with all of it, above the sheet
 *  the page lies on. What stands beside the page has a sheet of its own, which comes below it in a narrow window. */
export function Frame({ of, name, top, at, beside, children }: {
  of: MarkName; name: string; top?: ReactNode;
  /** What is open on the sheet: something else starts at its top. */
  at?: string;
  /** `about` is what the user is doing there. Below the page it is out of sight, so the window rolls to it, and back. */
  beside?: { label: string; about?: string | null; content: ReactNode }; children: ReactNode;
}) {
  const frame = useRef<HTMLDivElement>(null);
  const main = useRef<HTMLElement>(null);
  const second = useRef<HTMLElement>(null);
  const from = useRef<number | null>(null);
  const below = useMedia("(max-width: 700px)");
  const about = beside?.about ?? null;
  useLayoutEffect(() => { main.current?.scrollTo(0, 0); }, [at]);
  useEffect(() => {
    if (!below || !frame.current) return;
    if (about !== null) {
      from.current ??= frame.current.scrollTop;
      second.current?.scrollIntoView();
    } else if (from.current !== null) {
      frame.current.scrollTo(0, from.current);
      from.current = null;
    }
  }, [below, about]);
  return (
    <div ref={frame} className="ui-frame" data-beside={beside ? "" : undefined}>
      <header className="ui-frame-top"><div className="ui-brand"><Mark of={of} size={28} /><span>{name}</span></div>{top}</header>
      <main ref={main} className="ui-main">{children}</main>
      {beside && <aside ref={second} className="ui-main ui-beside" aria-label={beside.label}><Second value>{beside.content}</Second></aside>}
    </div>
  );
}

/** More about what was picked on the page, beside it. `of` is that: when it changes, the reader is taken to the new one.
 *  It lies over the edge of the `Shell` it is in. In a wide window a page that keeps its order when it gets narrower,
 *  such as a table or a map, can make `room` for it. */
export function Side({ of, title, close, room, actions, foot, children }: {
  of: string; title: ReactNode; close: Closing; room?: boolean;
  /** Beside the title, before the X. */
  actions?: ReactNode;
  /** What is done with all of it, such as saving a form: always in view, at the bottom. */
  foot?: ReactNode; children: ReactNode;
}) {
  const { edge, hold } = useContext(Edge);
  const side = useRef<HTMLElement>(null);
  const id = useId();
  useEscape(close.run);
  useLayoutEffect(() => { hold(1); return () => hold(-1); }, [hold]);
  useLayoutEffect(() => { side.current?.scrollTo(0, 0); }, [of, edge]);
  useVisit(side, edge && of);
  if (!edge) return null;
  return createPortal(
    <aside ref={side} className="ui-side" tabIndex={-1} aria-labelledby={id} data-room={room ? "" : undefined}>
      <header className="ui-side-head"><h2 id={id}>{title}</h2>{actions && <div className="ui-actions">{actions}</div>}<Close {...close} /></header>
      <div className="ui-side-body">{children}</div>
      {foot && <footer className="ui-side-foot ui-actions">{foot}</footer>}
    </aside>,
    edge,
  );
}

/** Something to settle before anything else: a question, with its buttons in `actions`, or a short form in `children`.
 *  The X, Escape and, for a question, a press beside it put it away and nothing happens. `danger` is for what cannot
 *  be undone: Enter puts that away too. */
export function Dialog({ title, text, danger, close, actions, children }: {
  title: string; text?: ReactNode; danger?: boolean; close: Closing; actions?: ReactNode; children?: ReactNode;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const id = useId();
  // Before it leaves the page, or the focus does not go back to where it was.
  useLayoutEffect(() => {
    const element = dialog.current;
    if (element && !element.open) element.showModal();
    return () => element?.close();
  }, []);
  const shut = <Close {...close} />;
  return (
    <dialog ref={dialog} className="ui-dialog" role={danger ? "alertdialog" : undefined} aria-labelledby={id} aria-describedby={text ? `${id}-text` : undefined}
      onCancel={(event) => { event.preventDefault(); close.run(); }}
      onPointerDown={(event) => { if (!children && event.target === event.currentTarget) close.run(); }}>
      <div className="ui-dialog-in">
        {danger && shut}
        <h2 id={id}>{title}</h2>
        {text && <div id={`${id}-text`} className="ui-dialog-text">{text}</div>}
        {children}
        {actions && <div className="ui-actions">{actions}</div>}
        {!danger && shut}
      </div>
    </dialog>
  );
}

export interface Toast { id: number; text: string; tone?: "good" | "danger"; action?: { name: string; run: () => void } }

/** What to say for a moment. At most three are in view. */
export function useToasts() {
  const [toasts, setToasts] = useState<readonly Toast[]>([]);
  const last = useRef(0);
  const say = useCallback((toast: Omit<Toast, "id">) => {
    last.current += 1;
    const id = last.current;
    setToasts((all) => [...all.slice(-2), { ...toast, id }]);
  }, []);
  const drop = useCallback((id: number) => setToasts((all) => all.filter((toast) => toast.id !== id)), []);
  return { toasts, say, drop };
}

/** Said after something was done, at the bottom of the window. It stays while the mouse is on it. */
export function Toasts({ toasts, closeName, onDrop }: { toasts: readonly Toast[]; closeName: string; onDrop: (id: number) => void }) {
  return <div className="ui-toasts" role="status">{toasts.map((toast) => <ToastLine key={toast.id} toast={toast} closeName={closeName} onDrop={onDrop} />)}</div>;
}

function ToastLine({ toast, closeName, onDrop }: { toast: Toast; closeName: string; onDrop: (id: number) => void }) {
  const [held, setHeld] = useState(false);
  const { id, action, tone = "good" } = toast;
  useEffect(() => {
    if (held) return;
    const timer = setTimeout(() => onDrop(id), action || tone === "danger" ? 9000 : 5000);
    return () => clearTimeout(timer);
  }, [held, id, action, tone, onDrop]);
  const hold = { onPointerEnter: () => setHeld(true), onPointerLeave: () => setHeld(false), onFocus: () => setHeld(true), onBlur: () => setHeld(false) };
  return (
    <div className="ui-toast" data-tone={tone} {...hold}>
      <svg viewBox="0 0 20 20" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        <path d={tone === "danger" ? "M10 5v6M10 14.6v.1" : "M4 10.5l4 4 8-9"} />
      </svg>
      <span>{toast.text}</span>
      {action && <button type="button" className="ui-toast-do" onClick={() => { action.run(); onDrop(id); }}>{action.name}</button>}
      <Close name={closeName} run={() => onDrop(id)} />
    </div>
  );
}
