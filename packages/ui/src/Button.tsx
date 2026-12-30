import { useEffect, useState, type ComponentProps, type ComponentType, type ReactNode } from "react";

/** Any icon of lucide-react. */
export type Icon = ComponentType<{ size?: number | string; "aria-hidden"?: boolean | "true" | "false" }>;

export interface ButtonProps extends ComponentProps<"button"> {
  /** "primary" for the one thing to do next, "soft" for something new to be had, "danger" for what cannot be
   *  undone, "quiet" for what is rarely needed. */
  kind?: "plain" | "primary" | "soft" | "danger" | "quiet";
  icon?: Icon | undefined;
  /** The icon turns while the button's work goes on. */
  turning?: boolean;
  /** For rows and toolbars. */
  small?: boolean | undefined;
  /** Red words on a quiet button: the way to something that cannot be undone, not the thing itself. */
  tone?: "danger";
  /** The words of a quiet button start where the text above them does. */
  flush?: boolean;
  /** In a narrow page only the icon stays; the words are still read out, and shown on hover. */
  short?: boolean;
}

const flag = (on: boolean | undefined) => (on ? "" : undefined);

export function Button({ kind = "plain", icon: Icon, turning, small, tone, flush, short, children, ...rest }: ButtonProps) {
  return (
    <button type="button" {...rest} title={rest.title ?? (short && typeof children === "string" ? children : undefined)} className="ui-button" data-kind={kind} data-tone={tone} data-small={flag(small)} data-flush={flag(flush)} data-short={flag(short)} data-square={flag(!children)}>
      {Icon && <span className="ui-button-icon" data-turning={flag(turning)}><Icon size={children ? 16 : 18} aria-hidden="true" /></span>}
      {short ? <span>{children}</span> : children}
    </button>
  );
}

/** A button that is only an icon; its name is read out and shown on hover. */
export function IconButton({ name, ...rest }: Omit<ButtonProps, "children" | "aria-label" | "title"> & { name: string; icon: Icon }) {
  return <Button {...rest} aria-label={name} title={name} />;
}

/** Buttons side by side; `fill` spreads them over the width. */
export function Actions({ fill, children }: { fill?: boolean; children: ReactNode }) {
  return <div className="ui-actions" data-fill={flag(fill)}>{children}</div>;
}

/** Copies `text`, and says `done` in place of its name for a moment. `bare` is the icon alone. */
export function CopyButton({ text, name, done, icon, doneIcon, bare, ...rest }: Omit<ButtonProps, "children" | "onClick" | "name"> & {
  /** A function where the text is only known once it is asked for. */
  text: string | (() => string); name: string; done: string; doneIcon?: Icon; bare?: boolean;
}) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), 2000);
    return () => clearTimeout(timer);
  }, [copied]);
  return (
    <>
      <Button {...rest} icon={copied ? doneIcon ?? icon : icon} {...(bare ? { title: copied ? done : name, "aria-label": name } : {})}
        onClick={() => void navigator.clipboard.writeText(typeof text === "string" ? text : text()).then(() => setCopied(true), () => undefined)}>{!bare && (copied ? done : name)}</Button>
      <span className="ui-hidden" role="status">{copied ? done : ""}</span>
    </>
  );
}
