import type { ComponentProps, ReactNode } from "react";
import type { Icon } from "./Button";
import { Close, type Closing } from "./Close";

/** A quieter line that explains what is beside it. */
export function Hint(props: Omit<ComponentProps<"p">, "className">) {
  return <p {...props} className="ui-hint" />;
}

/** What went wrong and what to do about it; read out when it appears. `close` lets the user put it away. */
export function Problem({ close, children }: { close?: Closing | undefined; children: ReactNode }) {
  return <div className="ui-problem" role="alert" data-closes={close ? "" : undefined}>{children}{close && <Close {...close} />}</div>;
}

export type StateTone = "plain" | "accent" | "good" | "warn" | "danger";

/** A state in a word or two. `dot` is for one that lasts, such as being connected; without it, for one that asks for something. */
export function Badge({ tone = "plain", dot, children }: { tone?: StateTone; dot?: boolean; children: ReactNode }) {
  return <span className="ui-badge" data-tone={tone} data-dot={dot ? "" : undefined}>{children}</span>;
}

/** Something to know, in the page, with what can be done about it in `children`. */
export function Note({ tone = "plain", icon: Icon, title, text, close, children }: {
  tone?: StateTone; icon?: Icon; title: string; text?: ReactNode; close?: Closing | undefined; children?: ReactNode;
}) {
  return (
    <div className="ui-note" data-tone={tone} data-closes={close ? "" : undefined}>
      {Icon && <Icon size={20} aria-hidden="true" />}
      <div className="ui-note-text"><strong>{title}</strong>{text}</div>
      {children && <div className="ui-actions">{children}</div>}
      {close && <Close {...close} />}
    </div>
  );
}

/** The keys of a hotkey. */
export function Keys({ keys }: { keys: readonly string[] }) {
  return <span className="ui-keys">{keys.map((key) => <kbd key={key}>{key}</kbd>)}</span>;
}
