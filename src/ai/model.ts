/** What the window shows about an AI, worked out from what Rust says. */
import { clock, day } from "@noah/ui";
import type { Cli, CliAccount, Limit } from "../api";
import { type Key, type Language, type T } from "../i18n";

/** What stands between a command line program and its use. "present" is one that cannot tell who is signed in. */
export function cliState(cli: Cli, looked: boolean): "looking" | "missing" | "signedOut" | "present" | "full" | "ready" {
  if (!cli.installed) return looked ? "missing" : "looking";
  // A limit for some models only leaves the others.
  if (cli.usage?.limits.some((limit) => limit.scope === null && limit.usedPercent >= 100)) return "full";
  if (!cli.hasAccount || cli.signedIn) return "ready";
  return cli.signedIn === false ? "signedOut" : "present";
}

export function accountName({ id, name }: CliAccount, at: number, t: T): string {
  return name ?? (id === null ? t("cli.ownAccount") : t("cli.accountNumber", { number: at + 1 }));
}

/** What signing out means differs: a command, a key that has to be typed again, or a window of the program's. */
export function signOutAsk(cli: Pick<Cli, "id" | "signOut">): Key {
  if (cli.id === "gemini") return "cli.signOutKeyAsk";
  if (cli.id === "copilot") return "cli.signOutTypeAsk";
  return cli.signOut === "window" ? "cli.signOutWindowAsk" : "cli.signOutAsk";
}

export function windowText({ minutes, scope }: Limit, t: T): string {
  const length = minutes === null ? t("usage.other")
    : minutes % 1440 === 0 ? t("usage.days", { count: minutes / 1440 })
    : t("usage.hours", { count: Math.round(minutes / 60) });
  return scope ? `${scope} ${length}` : length;
}

/** The time when it is within a day, the date after that. */
export const resetText = (at: number, now: number, language: Language) => (at - now < 86_400_000 ? clock(at, language) : day(at, language));

/** What the plan of an account is called, with a capital: the programs answer "pro" and "Pro". */
export const planName = (plan: string | null | undefined) => (plan ? plan.charAt(0).toUpperCase() + plan.slice(1) : null);
