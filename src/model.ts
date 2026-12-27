/** What the window shows about a program, worked out from what Rust says. */
import type { MoaiState } from "@noah/ui";
import type { Cli, CliAccount, Guest, Limit, Program } from "./api";
import type { Key, Language, T } from "./i18n";

/** How a program stands on its platform. One that can be had looks as good as one that is here: whether it is
 *  shows on its button. */
export function stance(program: Program): MoaiState {
  return program.soon ? "buried" : "whole";
}

export function status(program: Program): { key: Key; percent?: number } {
  const { work } = program;
  if (work?.step === "downloading") return { key: "state.downloading", percent: work.percent };
  if (work) return { key: `state.${work.step}` };
  if (program.soon) return { key: "state.soon" };
  if (program.android) return { key: "state.phone" };
  if (program.update) return { key: "state.update" };
  if (program.movedTo) return { key: "state.moved" };
  if (program.installed) return { key: program.running ? "state.running" : "state.installed" };
  if (!program.latest) return { key: "state.unknown" };
  return { key: program.latest.manual ? "state.page" : "state.get" };
}

/** The programs "update all" takes on, and those of them that are open and would be closed for it. */
export function outdated(programs: Program[]): { all: Program[]; open: Program[] } {
  const all = programs.filter((program) => program.update && program.latest?.manual === false);
  return { all, open: all.filter((program) => program.running) };
}

/** What a program's icon would say, in one line. Many say their own name when there is nothing to tell. */
export function saying({ name, said }: Guest): string | null {
  const text = said?.split("\n").map((line) => line.trim()).filter(Boolean).join(", ");
  return text && text !== name ? text : null;
}

export type Action = "open" | "install" | "update" | "link";

/** What the user can do now, the most useful first. */
export function actions(program: Program): Action[] {
  if (program.work || program.soon) return [];
  const list: Action[] = [];
  const byNoah = program.latest !== null && !program.latest.manual;
  if (program.update) list.push(byNoah ? "update" : "link");
  if (program.installed) list.push("open");
  else if (program.latest) list.push(byNoah ? "install" : "link");
  return list;
}

/** The button on a program's own stone. One that is here opens, also when there is a newer version: that is said
 *  above it, and taken from the panel or for all at once. */
export function first(program: Program): Action | undefined {
  const can = actions(program);
  return can.includes("open") ? "open" : can[0];
}

/** What can be done with several programs at once, and with which of them. */
export function batch(programs: readonly Program[]) {
  const can = (action: Action) => programs.filter((program) => actions(program).includes(action));
  const installed = programs.filter((program) => program.installed && !program.work);
  return {
    install: can("install"),
    update: can("update"),
    open: can("open").filter((program) => !program.running),
    installed,
    inTray: installed.filter((program) => program.tray),
    /** Those NOAH has no installer for: the user gets them from a page or with the phone. */
    elsewhere: programs.filter((program) => !program.installed && !program.work && !actions(program).includes("install")),
  };
}

/** What one switch shows for several: null when they differ. */
export function alike(values: readonly boolean[]): boolean | null {
  return values.every((value) => value === values[0]) ? values[0] ?? false : null;
}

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
export function resetText(at: number, now: number, language: Language): string {
  const soon = at - now < 86_400_000;
  return new Date(at).toLocaleString(language, soon ? { hour: "2-digit", minute: "2-digit" } : { day: "numeric", month: "short" });
}
