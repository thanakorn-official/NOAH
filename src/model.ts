/** What the window shows about a program, worked out from what Rust says. */
import type { Program } from "./api";
import type { Key } from "./i18n";

/** How a program stands on its platform: whole, as an outline, or still half in the ground. */
export type Stance = "standing" | "outline" | "buried";

export function stance(program: Program): Stance {
  if (program.soon) return "buried";
  return program.installed ? "standing" : "outline";
}

export function status(program: Program): { key: Key; percent?: number } {
  const { work } = program;
  if (work?.step === "downloading") return { key: "state.downloading", percent: work.percent };
  if (work) return { key: work.step === "installing" ? "state.installing" : "state.uninstalling" };
  if (program.soon) return { key: "state.soon" };
  if (program.android) return { key: "state.phone" };
  if (program.update) return { key: "state.update" };
  if (program.installed) return { key: program.running ? "state.running" : "state.installed" };
  if (!program.latest) return { key: "state.unknown" };
  return { key: program.latest.manual ? "state.page" : "state.get" };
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
