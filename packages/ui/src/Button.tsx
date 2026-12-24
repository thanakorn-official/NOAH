import type { ComponentProps, ComponentType, ReactNode } from "react";

/** Any icon of lucide-react. */
export type Icon = ComponentType<{ size?: number | string; "aria-hidden"?: boolean | "true" | "false" }>;

interface ButtonProps extends ComponentProps<"button"> {
  /** "primary" for the one thing to do next, "danger" for what cannot be undone, "quiet" for what is rarely needed. */
  kind?: "plain" | "primary" | "danger" | "quiet";
  icon?: Icon | undefined;
  /** The icon turns while the button's work goes on. */
  turning?: boolean;
}

export function Button({ kind = "plain", icon: Icon, turning, children, ...rest }: ButtonProps) {
  return (
    <button type="button" {...rest} className="ui-button" data-kind={kind} data-square={children ? undefined : ""}>
      {Icon && <span style={{ display: "inline-flex" }} data-turning={turning ? "" : undefined}><Icon size={children ? 16 : 18} aria-hidden="true" /></span>}
      {children}
    </button>
  );
}

/** A button that is only an icon; its name is read out and shown on hover. */
export function IconButton({ name, ...rest }: Omit<ButtonProps, "children" | "aria-label" | "title"> & { name: string; icon: Icon }) {
  return <Button {...rest} aria-label={name} title={name} />;
}

/** Buttons side by side; `fill` spreads them over the width. */
export function Actions({ fill, children }: { fill?: boolean; children: ReactNode }) {
  return <div className="ui-actions" data-fill={fill ? "" : undefined}>{children}</div>;
}
