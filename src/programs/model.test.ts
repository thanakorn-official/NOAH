import { expect, test } from "vitest";
import type { Program } from "../api";
import { translator } from "../i18n";
import { actions, alike, batch, first, headline, news, outdated, saying, stance, status, wants } from "./model";

const release = { version: "2.0.1", notes: "", url: "u", manual: false };
const program = (change: Partial<Program>): Program => ({
  id: "x", section: "toolkits", name: "X", summary: { th: "", en: "" }, short: { th: "", en: "" }, phone: false, android: false, soon: false,
  installed: null, running: false, latest: release, update: false, autoUpdate: true, tray: false, ownTray: false, movedTo: null, work: null, problem: null,
  ...change,
});

test("a program not released yet is a ghost and offers nothing", () => {
  const soon = program({ soon: true, latest: null });
  expect([stance(soon), status(soon).key, actions(soon)]).toEqual(["ghost", "state.soon", []]);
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

test("a program that became a part of another says so, and can still be opened and removed", () => {
  const moved = program({ installed: "1.3.0", running: true, latest: null, movedTo: "Cast" });
  expect([status(moved).key, actions(moved), first(moved)]).toEqual(["state.moved", ["open"], "open"]);
  expect(batch([moved]).installed).toEqual([moved]);
});

test("a tile only speaks up when the program asks for something", () => {
  const said = (change: Partial<Program>) => wants(program(change))?.key ?? null;
  expect([said({}), said({ installed: "2.0.1", running: true }), said({ installed: "2.0.1", problem: "offline" })]).toEqual([null, null, null]);
  expect([said({ installed: "2.0.0", update: true }), said({ installed: "1.3.0", latest: null, movedTo: "Cast" }), said({ installed: "2.0.0", problem: "disk" })])
    .toEqual(["state.update", "state.moved", "state.problem"]);
  expect(said({ installed: "2.0.0", problem: "disk", work: { step: "installing" } })).toBeNull();
});

test("the first line of what is new is taken from the list, or the text when there is none", () => {
  expect(headline("## 2.0\n\nHello\n\n- **Faster** start\n- More")).toBe("Faster start");
  expect(headline("Only words\nover two lines")).toBe("Only words");
  expect(headline("## Title")).toBeNull();
});

test("what was done is told once it is over, and what did not work is not", () => {
  const begun = new Map<string, Program>();
  const told = (...programs: Program[]) => news(begun, programs).map(({ what, program: { id } }) => `${id} ${what}`);
  const working = { work: { step: "installing" } } as const;
  expect(told(program({ id: "new" }), program({ id: "old", installed: "1.0.0" }), program({ id: "gone", installed: "1.0.0" }))).toEqual([]);
  expect(told(program({ id: "new", ...working }), program({ id: "old", installed: "1.0.0", ...working }), program({ id: "gone", installed: "1.0.0", ...working }), program({ id: "bad", installed: "1.0.0", ...working }))).toEqual([]);
  expect(told(program({ id: "new", installed: "2.0.1" }), program({ id: "old", installed: "2.0.1", ...working }), program({ id: "bad", installed: "1.0.0", problem: "disk" }))).toEqual(["new installed", "gone uninstalled"]);
  expect(told(program({ id: "new", installed: "2.0.1" }), program({ id: "old", installed: "2.0.1" }))).toEqual(["old updated"]);
  expect(told(program({ id: "old", installed: "2.0.1" }))).toEqual([]);
});
