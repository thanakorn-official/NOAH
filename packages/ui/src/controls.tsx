import { useId, useState, type ComponentProps, type InvalidEvent, type ReactNode } from "react";
import type { Icon } from "./Button";
import { Hint } from "./words";

/** `on` is null when it stands for several things that are not all alike: the first press switches all on.
 *  `bare` leaves the words out where they stand beside it already; they are still read out. */
export function Switch({ label, hint, on, bare, disabled, onChange }: {
  label: string; hint?: ReactNode; on: boolean | null; bare?: boolean; disabled?: boolean | undefined; onChange: (on: boolean) => void;
}) {
  const id = useId();
  const input = (
    <input id={id} type="checkbox" role="switch" checked={on === true} data-mixed={on === null ? "" : undefined} disabled={disabled}
      aria-label={bare ? label : undefined} aria-describedby={hint ? `${id}-hint` : undefined} onChange={(event) => onChange(event.target.checked)} />
  );
  if (bare) return <span className="ui-switch" data-bare="">{input}</span>;
  return (
    <div className="ui-switch">
      <label htmlFor={id}>{label}</label>
      {input}
      {hint && <Hint id={`${id}-hint`}>{hint}</Hint>}
    </div>
  );
}

/** One of a few, all in view. `row` puts the name to the left of them; `bare` only reads it out. */
export function Choice<V extends string>({ label, hint, value, options, row, bare, onPick }: {
  label: string; hint?: ReactNode; value: V | null; options: ReadonlyArray<readonly [V, string]>; row?: boolean; bare?: boolean; onPick: (value: V) => void;
}) {
  const id = useId();
  return (
    <div className="ui-choice" role="radiogroup" aria-label={bare ? label : undefined} aria-labelledby={bare ? undefined : id} aria-describedby={hint ? `${id}-hint` : undefined} data-row={row ? "" : undefined}>
      {!bare && <div className="ui-choice-name"><span id={id}>{label}</span>{hint && <Hint id={`${id}-hint`}>{hint}</Hint>}</div>}
      <div className="ui-choice-set">
        {options.map(([option, text]) => (
          <label key={option}>
            <input type="radio" name={`${id}-of`} checked={value === option} onChange={() => onPick(option)} />
            <span>{text}</span>
          </label>
        ))}
      </div>
    </div>
  );
}

export interface Option<V extends string> { value: V; name: string; text: string; icon?: Icon }

/** One of a few that need a word of explanation each. */
export function Options<V extends string>({ label, value, options, disabled, onPick }: {
  label: string; value: V | null; options: readonly Option<V>[]; disabled?: boolean; onPick: (value: V) => void;
}) {
  const id = useId();
  return (
    <div className="ui-options" role="radiogroup" aria-label={label}>
      {options.map(({ value: option, name, text, icon: Icon }) => (
        <label key={option}>
          {Icon && <Icon size={20} aria-hidden="true" />}
          <b id={`${id}-${option}`}>{name}</b>
          <small id={`${id}-${option}-text`}>{text}</small>
          <input type="radio" name={id} checked={value === option} disabled={disabled} aria-labelledby={`${id}-${option}`} aria-describedby={`${id}-${option}-text`} onChange={() => onPick(option)} />
        </label>
      ))}
    </div>
  );
}

/** A tick with its words. */
export function Check({ children, ...rest }: Omit<ComponentProps<"input">, "type" | "className">) {
  return <label className="ui-check"><input {...rest} type="checkbox" /><span>{children}</span></label>;
}

/** One of several that stand in rows of their own. Those with the same `name` go together. */
export function Radio({ children, ...rest }: Omit<ComponentProps<"input">, "type" | "className"> & { name: string }) {
  return <label className="ui-check"><input {...rest} type="radio" /><span>{children}</span></label>;
}

/** Fields one below the other. `onSend` gets what was filled in, by the names of the fields. A button that stands
 *  elsewhere, as among the actions of a Dialog, belongs to it with `type="submit" form={id}`. */
export function Form({ onSend, children, ...rest }: Omit<ComponentProps<"form">, "className" | "onSubmit"> & { onSend: (filled: FormData) => void }) {
  return <form {...rest} className="ui-form" onSubmit={(event) => { event.preventDefault(); onSend(new FormData(event.currentTarget)); }}>{children}</form>;
}

interface Labelled { label: string; hint?: ReactNode }

interface Needed {
  /** What to say under it when a form is sent without it. */
  needed?: string | undefined;
  /** What to say when what was typed will not do, such as a number out of its range; `needed` when that says it too. */
  wrong?: string | undefined;
}

/** What a field that has to be filled in needs: it says so itself, since the bubble of the browser speaks the language
 *  of Windows, not of the window. */
function useNeeded(id: string, { needed, wrong = needed }: Needed, hint: ReactNode) {
  const [amiss, setAmiss] = useState<string | undefined>();
  return {
    field: {
      required: needed !== undefined,
      "aria-invalid": amiss !== undefined || undefined,
      "aria-describedby": `${amiss ? `${id}-needed ` : ""}${hint ? `${id}-hint` : ""}` || undefined,
      onInput: () => setAmiss(undefined),
      onInvalid: (event: InvalidEvent<HTMLInputElement | HTMLTextAreaElement>) => {
        event.preventDefault();
        setAmiss((event.currentTarget.validity.valueMissing ? needed : wrong) ?? event.currentTarget.validationMessage);
        // One that is folded away is brought to light.
        event.currentTarget.closest("details")?.setAttribute("open", "");
        if (event.currentTarget.form?.querySelector(":is(input, select, textarea):invalid") === event.currentTarget) event.currentTarget.focus();
      },
    },
    word: amiss && <p className="ui-field-needed" id={`${id}-needed`}>{amiss}</p>,
  };
}

/** A text field with its label. `suggestions` are offered while typing; anything else may be typed too. */
export function Field({ label, hint, needed, wrong, suggestions, end, ...rest }: Omit<ComponentProps<"input">, "id" | "list" | "required" | "onInvalid" | "onInput"> & Labelled & Needed & {
  /** Plain words, or each with what it means. */
  suggestions?: ReadonlyArray<string | readonly [value: string, meaning: string]>;
  /** What goes with it, such as a button, at its right. */
  end?: ReactNode;
}) {
  const id = useId();
  const { field, word } = useNeeded(id, { needed, wrong }, hint);
  const input = <input spellCheck={false} autoComplete="off" {...rest} {...field} id={id} list={suggestions ? `${id}-list` : undefined} />;
  return (
    <div className="ui-field">
      <label htmlFor={id}>{label}</label>
      {end ? <span className="ui-field-row">{input}{end}</span> : input}
      {word}
      {suggestions && <datalist id={`${id}-list`}>{suggestions.map((one) => (typeof one === "string" ? <option key={one} value={one} /> : <option key={one[0]} value={one[0]}>{one[1]}</option>))}</datalist>}
      {hint && <Hint id={`${id}-hint`}>{hint}</Hint>}
    </div>
  );
}

/** Finds something while typing. It has no label in view: the magnifier says what it is for. */
export function SearchField({ label, value, onChange, ...rest }: Omit<ComponentProps<"input">, "type" | "className" | "value" | "onChange" | "placeholder" | "aria-label"> & { label: string; value: string; onChange: (text: string) => void }) {
  return (
    <label className="ui-find">
      <svg viewBox="0 0 20 20" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" aria-hidden="true"><path d="M13.2 13.2 17 17M14.5 9a5.5 5.5 0 1 1-11 0 5.5 5.5 0 0 1 11 0Z" /></svg>
      <input spellCheck={false} autoComplete="off" {...rest} type="search" aria-label={label} placeholder={label} value={value} onChange={(event) => onChange(event.target.value)} />
    </label>
  );
}

/** A field for more than one line. */
export function TextArea({ label, hint, needed, wrong, ...rest }: Omit<ComponentProps<"textarea">, "id" | "required" | "onInvalid" | "onInput"> & Labelled & Needed) {
  const id = useId();
  const { field, word } = useNeeded(id, { needed, wrong }, hint);
  return (
    <div className="ui-field">
      <label htmlFor={id}>{label}</label>
      <textarea spellCheck={false} {...rest} {...field} id={id} />
      {word}
      {hint && <Hint id={`${id}-hint`}>{hint}</Hint>}
    </div>
  );
}

/** One of many, or of some whose number is not known. `bare` only reads its name out, as in a toolbar. */
export function Select<V extends string>({ label, hint, value, options, bare, end, onPick, ...rest }: Omit<ComponentProps<"select">, "id" | "value" | "onChange" | "children"> & Labelled & {
  value: V;
  /** `false` after the name is for one that cannot be had now. */
  options: ReadonlyArray<readonly [value: V, name: string, had?: boolean]>;
  bare?: boolean; end?: ReactNode; onPick: (value: V) => void;
}) {
  const id = useId();
  const select = (
    <span className="ui-field-select">
      <select {...rest} id={id} value={value} aria-label={bare ? label : undefined} aria-describedby={hint ? `${id}-hint` : undefined} onChange={(event) => onPick(event.target.value as V)}>
        {options.map(([option, text, had]) => <option key={option} value={option} disabled={had === false}>{text}</option>)}
      </select>
      <svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
    </span>
  );
  return (
    <div className="ui-field" data-bare={bare ? "" : undefined}>
      {!bare && <label htmlFor={id}>{label}</label>}
      {end ? <span className="ui-field-row">{select}{end}</span> : select}
      {hint && <Hint id={`${id}-hint`}>{hint}</Hint>}
    </div>
  );
}
