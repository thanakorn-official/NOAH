/** `name` is what the X is called for those who do not see it. */
export interface Closing { name: string; run: () => void }

/** The X in the corner of a warning or a question. */
export function Close({ name, run, focus }: Closing & { focus?: boolean | undefined }) {
  return (
    <button type="button" className="ui-close" aria-label={name} title={name} autoFocus={focus} onClick={run}>
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
    </button>
  );
}
