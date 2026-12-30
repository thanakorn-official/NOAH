/** What the window shows about a program, worked out from what Rust says. */
import type { MoaiState } from "@noah/ui";
import type { Guest, Program } from "../api";
import type { Key } from "../i18n";
import { blocks } from "./notes";

/** How a program stands on its ground. One that can be had looks as good as one that is here: whether it is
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

/** What a program asks for, said in a word on its tile. Nothing when all is well or its button says it already. */
export function wants(program: Program): { key: Key; tone: "accent" | "warn" | "danger" | "plain" } | null {
  if (program.work) return null;
  if (program.problem && program.problem !== "offline") return { key: "state.problem", tone: "danger" };
  const { key } = status(program);
  if (key === "state.update") return { key, tone: "accent" };
  if (key === "state.moved") return { key, tone: "warn" };
  return key === "state.soon" || key === "state.phone" || key === "state.page" ? { key, tone: "plain" } : null;
}

/** The programs "update all" takes on, and those of them that are open and would be closed for it. */
export function outdated(programs: readonly Program[]): { all: Program[]; open: Program[] } {
  const all = programs.filter((program) => program.update && program.latest?.manual === false);
  return { all, open: all.filter((program) => program.running) };
}

/** The first thing the notes of a new version tell, for one line. */
export function headline(notes: string): string | null {
  const list = blocks(notes);
  const first = list.find((block) => block.kind === "list");
  if (first?.kind === "list") return first.items[0] ?? null;
  const text = list.find((block) => block.kind === "text");
  return text?.kind === "text" ? text.text.split("\n")[0] ?? null : null;
}

export interface News { what: "installed" | "updated" | "uninstalled"; program: Program }

/** What has been done since the last look. `begun` keeps each program as it was when work on it was first seen. What
 *  did not work is no news: the program says so itself. */
export function news(begun: Map<string, Program>, programs: readonly Program[]): News[] {
  for (const program of programs) if (program.work && !begun.has(program.id)) begun.set(program.id, program);
  const list: News[] = [];
  for (const [id, was] of [...begun]) {
    const now = programs.find((program) => program.id === id);
    if (now?.work) continue;
    begun.delete(id);
    const installed = now?.installed ?? null;
    if (installed !== was.installed) list.push({ what: installed === null ? "uninstalled" : was.installed === null ? "installed" : "updated", program: now ?? was });
  }
  return list;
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

/** The button on a program's own tile. One that is here opens, also when there is a newer version: that is said
 *  beside it, and taken from the top of the page or the program's details. */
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

export const names = (programs: readonly Program[]) => programs.map(({ name }) => name).join(", ");
export const ids = (programs: readonly Program[]) => programs.map(({ id }) => id);
