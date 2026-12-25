import type { ComponentProps, ReactNode } from "react";
import { Close, type Closing } from "./Close";

/** A quieter line that explains what is beside it. */
export function Hint(props: Omit<ComponentProps<"p">, "className">) {
  return <p {...props} className="ui-hint" />;
}

/** What went wrong and what to do about it; read out when it appears. `close` lets the user put it away. */
export function Problem({ close, children }: { close?: Closing; children: ReactNode }) {
  return <div className="ui-problem" role="alert" data-closes={close ? "" : undefined}>{children}{close && <Close {...close} />}</div>;
}

/** Who made the program. */
export function Credit() {
  return <p className="ui-credit">© 2026 Thanakorn Ruenayu (github.com/thanakorn-official)</p>;
}

/** The keys of a hotkey. */
export function Keys({ keys }: { keys: readonly string[] }) {
  return <span className="ui-keys">{keys.map((key) => <kbd key={key}>{key}</kbd>)}</span>;
}
