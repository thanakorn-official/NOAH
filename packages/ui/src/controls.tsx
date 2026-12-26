import { useId, type ComponentProps, type ReactNode } from "react";
import { Hint } from "./words";

/** `on` is null when it stands for several things that are not all alike: the first press switches all on. */
export function Switch({ label, hint, on, onChange }: { label: string; hint?: string; on: boolean | null; onChange: (on: boolean) => void }) {
  const id = useId();
  return (
    <div className="ui-switch">
      <label htmlFor={id}>{label}</label>
      <input id={id} type="checkbox" role="switch" checked={on === true} data-mixed={on === null ? "" : undefined} aria-describedby={hint ? `${id}-hint` : undefined} onChange={(event) => onChange(event.target.checked)} />
      {hint && <Hint id={`${id}-hint`}>{hint}</Hint>}
    </div>
  );
}

/** One of a few, all in view. */
export function Choice<V extends string>({ label, value, options, onPick }: {
  label: string; value: V; options: ReadonlyArray<readonly [V, string]>; onPick: (value: V) => void;
}) {
  const name = useId();
  return (
    <fieldset className="ui-choice">
      <legend>{label}</legend>
      {options.map(([option, text]) => (
        <label key={option}>
          <input type="radio" name={name} checked={value === option} onChange={() => onPick(option)} />
          <span>{text}</span>
        </label>
      ))}
    </fieldset>
  );
}

/** A text field with its label. `suggestions` are offered while typing; anything else may be typed too. */
export function Field({ label, hint, suggestions, ...rest }: Omit<ComponentProps<"input">, "id" | "list"> & {
  label: string; hint?: ReactNode; suggestions?: readonly string[];
}) {
  const id = useId();
  return (
    <div className="ui-field">
      <label htmlFor={id}>{label}</label>
      <input spellCheck={false} autoComplete="off" {...rest} id={id} list={suggestions ? `${id}-list` : undefined} aria-describedby={hint ? `${id}-hint` : undefined} />
      {suggestions && <datalist id={`${id}-list`}>{suggestions.map((text) => <option key={text} value={text} />)}</datalist>}
      {hint && <Hint id={`${id}-hint`}>{hint}</Hint>}
    </div>
  );
}
