import { useId, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { find, type Findable } from "./find";

export interface Found extends Findable { picture?: ReactNode; keys?: string; run: () => void }

/** Goes to or does anything by a few letters of its name. The program opens it with Ctrl+K. */
export function Finder({ items, label, nothing, onClose }: {
  items: readonly Found[];
  /** What can be typed; also the name of the field. */
  label: string;
  nothing: string;
  onClose: () => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const id = useId();
  const [query, setQuery] = useState("");
  const [at, setAt] = useState(0);
  const found = useMemo(() => find(items, query), [items, query]);
  const chosen = Math.min(at, found.length - 1);

  useLayoutEffect(() => {
    const element = dialog.current;
    if (element && !element.open) element.showModal();
    return () => element?.close();
  }, []);
  useLayoutEffect(() => { list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" }); }, [chosen, found]);

  const pick = (item: Found | undefined) => {
    if (!item) return;
    onClose();
    item.run();
  };
  const down = (event: React.KeyboardEvent) => {
    // Enter that ends a word being put together, as in Japanese, is not a choice.
    if (event.nativeEvent.isComposing) return;
    const step = event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (step && found.length) { event.preventDefault(); setAt((chosen + step + found.length) % found.length); }
    if (event.key === "Enter") { event.preventDefault(); pick(found[chosen]); }
  };

  return (
    <dialog ref={dialog} className="ui-dialog ui-finder" aria-label={label} onCancel={(event) => { event.preventDefault(); onClose(); }} onPointerDown={(event) => { if (event.target === event.currentTarget) onClose(); }}>
      <div className="ui-finder-box">
        <svg viewBox="0 0 20 20" width="19" height="19" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" aria-hidden="true"><path d="M9 3.5a5.5 5.5 0 1 0 0 11a5.5 5.5 0 0 0 0-11M13.2 13.2L17 17" /></svg>
        <input value={query} placeholder={label} aria-label={label} spellCheck={false} autoComplete="off" role="combobox" aria-expanded="true" aria-controls={`${id}-list`}
          aria-activedescendant={found[chosen] ? `${id}-${chosen}` : undefined} onChange={(event) => { setQuery(event.target.value); setAt(0); }} onKeyDown={down} />
      </div>
      {found.length === 0 ? <p role="status">{nothing}</p> : (
        <ul ref={list} id={`${id}-list`} role="listbox" aria-label={label}>
          {found.map((item, i) => [
            item.kind !== found[i - 1]?.kind && <li key={`kind ${item.kind}`} role="presentation" className="ui-finder-kind">{item.kind}</li>,
            <li key={item.id} id={`${id}-${i}`} role="option" aria-selected={i === chosen} onPointerMove={() => { if (i !== chosen) setAt(i); }} onClick={() => pick(item)}>
              {item.picture}<b>{item.title}</b>{item.hint && <small>{item.hint}</small>}{item.keys && <kbd>{item.keys}</kbd>}
            </li>,
          ])}
        </ul>
      )}
    </dialog>
  );
}
