import { expect, test } from "vitest";
import type { Cli, Program } from "./api";
import { translator } from "./i18n";
import { accountName, actions, alike, batch, cliState, first, outdated, resetText, saying, signOutAsk, stance, status, windowText } from "./model";

const release = { version: "2.0.1", notes: "", url: "u", manual: false };
const program = (change: Partial<Program>): Program => ({
  id: "x", section: "toolkits", name: "X", summary: { th: "", en: "" }, short: { th: "", en: "" }, phone: false, android: false, soon: false,
  installed: null, running: false, latest: release, update: false, autoUpdate: true, tray: false, ownTray: false, movedTo: null, work: null, problem: null,
  ...change,
});

test("a program not released yet is buried and offers nothing", () => {
  const soon = program({ soon: true, latest: null });
  expect([stance(soon), status(soon).key, actions(soon)]).toEqual(["buried", "state.soon", []]);
});

test("a program that is not here can be installed", () => {
  expect([stance(program({})), status(program({})).key, actions(program({}))]).toEqual(["whole", "state.get", ["install"]]);
});

test("without a signed installer NOAH only shows the way", () => {
  const manual = program({ latest: { ...release, manual: true } });
  expect([status(manual).key, actions(manual)]).toEqual(["state.page", ["link"]]);
  expect(actions({ ...manual, installed: "1.0.0", update: true })).toEqual(["link", "open"]);
  // A newer version does not stand in the way of opening the one that is here.
  expect(first({ ...manual, installed: "1.0.0", update: true })).toBe("open");
  expect([first(program({})), first(program({ soon: true }))]).toEqual(["install", undefined]);
});

test("an update comes before opening", () => {
  const old = program({ installed: "2.0.0", update: true, running: true });
  expect([stance(old), status(old).key, actions(old)]).toEqual(["whole", "state.update", ["update", "open"]]);
});

test("update all takes on what NOAH can install, and knows what is open", () => {
  const old = { installed: "2.0.0", update: true };
  const programs = [program({ id: "a", ...old }), program({ id: "b", ...old, running: true }), program({ id: "c", ...old, latest: { ...release, manual: true } }), program({ id: "d", installed: "2.0.1" })];
  const { all, open } = outdated(programs);
  expect([all.map(({ id }) => id), open.map(({ id }) => id)]).toEqual([["a", "b"], ["b"]]);
});

test("several programs at once: each order takes only those it fits", () => {
  const programs = [
    program({ id: "new" }), program({ id: "old", installed: "2.0.0", update: true, running: true, tray: true }), program({ id: "here", installed: "2.0.1" }),
    program({ id: "busy", work: { step: "waiting" } }), program({ id: "soon", soon: true, latest: null }), program({ id: "page", latest: { ...release, manual: true } }),
  ];
  const can = Object.fromEntries(Object.entries(batch(programs)).map(([name, list]) => [name, list.map(({ id }) => id).join()]));
  expect(can).toEqual({ install: "new", update: "old", open: "here", installed: "old,here", inTray: "old", elsewhere: "soon,page" });
});

test("one switch for several is on, off or in between", () => {
  expect([alike([true, true]), alike([false]), alike([true, false]), alike([])]).toEqual([true, false, null, false]);
});

test("what an icon says fits in one line, and its own name says nothing", () => {
  const said = (text: string | null) => saying({ id: "battery", name: "Battery", said: text });
  expect([said("Mouse 64%\nHeadset 36%"), said("Battery"), said(null)]).toEqual(["Mouse 64%, Headset 36%", null, null]);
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

test("accounts go by their name once it is known", () => {
  const t = translator("en");
  expect(accountName({ id: null, name: null, active: true }, 0, t)).toBe("Main account");
  expect(accountName({ id: "a1", name: null, active: true }, 1, t)).toBe("Account 2");
  expect(accountName({ id: "a1", name: "me@example.com", active: true }, 1, t)).toBe("me@example.com");
});

test("signing out says what it does", () => {
  const said = (id: string, signOut: Cli["signOut"]) => signOutAsk({ id, signOut });
  expect([said("claude", "here"), said("gemini", "here"), said("copilot", "window"), said("opencode", "window")])
    .toEqual(["cli.signOutAsk", "cli.signOutKeyAsk", "cli.signOutTypeAsk", "cli.signOutWindowAsk"]);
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

test("a program that became a part of another says so, and can still be opened and removed", () => {
  const moved = program({ installed: "1.3.0", running: true, latest: null, movedTo: "Cast" });
  expect([status(moved).key, actions(moved), first(moved)]).toEqual(["state.moved", ["open"], "open"]);
  expect(batch([moved]).installed).toEqual([moved]);
});
