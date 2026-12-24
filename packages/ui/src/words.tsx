import type { ComponentProps, ReactNode } from "react";

/** A quieter line that explains what is beside it. */
export function Hint(props: Omit<ComponentProps<"p">, "className">) {
  return <p {...props} className="ui-hint" />;
}

/** What went wrong and what to do about it; read out when it appears. */
export function Problem({ children }: { children: ReactNode }) {
  return <p className="ui-problem" role="alert">{children}</p>;
}

/** The keys of a hotkey. */
export function Keys({ keys }: { keys: readonly string[] }) {
  return <span className="ui-keys">{keys.map((key) => <kbd key={key}>{key}</kbd>)}</span>;
}
