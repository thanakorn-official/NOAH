import { X } from "./signs";

/** `name` is what the X is called for those who do not see it. */
export interface Closing { name: string; run: () => void }

/** The X in the corner of a warning or a question. */
export function Close({ name, run, focus }: Closing & { focus?: boolean | undefined }) {
  return (
    <button type="button" className="ui-close" aria-label={name} title={name} autoFocus={focus} onClick={run}>
      <X size={17} />
    </button>
  );
}
