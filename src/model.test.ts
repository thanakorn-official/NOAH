import { expect, test } from "vitest";
import type { Cli, Program } from "./api";
import { translator } from "./i18n";
import { actions, cliState, resetText, stance, status, windowText } from "./model";

const release = { version: "2.0.1", notes: "", url: "u", manual: false };
const program = (change: Partial<Program>): Program => ({
  id: "x", section: "toolkits", name: "X", summary: { th: "", en: "" }, android: false, soon: false,
  installed: null, running: false, latest: release, update: false, autoUpdate: true, work: null, problem: null,
  ...change,
});

test("a program not released yet is buried and offers nothing", () => {
  const soon = program({ soon: true, latest: null });
  expect([stance(soon), status(soon).key, actions(soon)]).toEqual(["buried", "state.soon", []]);
});

test("a program that is not here can be installed", () => {
  expect([stance(program({})), status(program({})).key, actions(program({}))]).toEqual(["outline", "state.get", ["install"]]);
});

test("without a signed installer NOAH only shows the way", () => {
  const manual = program({ latest: { ...release, manual: true } });
  expect([status(manual).key, actions(manual)]).toEqual(["state.page", ["link"]]);
  expect(actions({ ...manual, installed: "1.0.0", update: true })).toEqual(["link", "open"]);
});

test("an update comes before opening", () => {
  const old = program({ installed: "2.0.0", update: true, running: true });
  expect([stance(old), status(old).key, actions(old)]).toEqual(["standing", "state.update", ["update", "open"]]);
});

test("nothing can be started while it is being worked on", () => {
  const busy = program({ work: { step: "downloading", percent: 40 } });
  expect([status(busy), actions(busy)]).toEqual([{ key: "state.downloading", percent: 40 }, []]);
});

test("values are filled in, in both languages", () => {
  expect(translator("en")("update", { version: "2.0.1" })).toBe("Update to 2.0.1");
  expect(translator("th")("update", { version: "2.0.1" })).toBe("อัปเดตเป็น 2.0.1");
});

test("a command line program says what stands between it and use", () => {
  const cli = (change: Partial<Cli>) => ({ installed: true, hasAccount: true, signedIn: true, ...change }) as Cli;
  expect(cliState(cli({ installed: false }), false)).toBe("looking");
  expect(cliState(cli({ installed: false }), true)).toBe("missing");
  expect(cliState(cli({ signedIn: false }), true)).toBe("signedOut");
  expect(cliState(cli({ signedIn: null }), true)).toBe("present");
  expect(cliState(cli({ signedIn: null, hasAccount: false }), true)).toBe("ready");
  expect(cliState(cli({}), true)).toBe("ready");
  const used = (scope: string | null) => ({ usage: { plan: null, limits: [{ minutes: 300, scope, usedPercent: 100, resetsAt: null }] } });
  expect(cliState(cli(used(null)), true)).toBe("full");
  expect(cliState(cli(used("Opus")), true)).toBe("ready");
});

test("usage windows and their resets are said in words", () => {
  const t = translator("en");
  const limit = (minutes: number | null, scope: string | null = null) => ({ minutes, scope, usedPercent: 1, resetsAt: null });
  expect(windowText(limit(300), t)).toBe("5 hours");
  expect(windowText(limit(10080, "Opus"), t)).toBe("Opus 7 days");
  expect(windowText(limit(null), t)).toBe("Quota");
  const now = new Date(2026, 11, 24, 23, 0).getTime();
  expect(resetText(new Date(2026, 11, 25, 1, 50).getTime(), now, "th")).toBe("01:50");
  expect(resetText(new Date(2026, 11, 31, 3, 0).getTime(), now, "th")).toContain("31");
});
