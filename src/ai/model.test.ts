import { expect, test } from "vitest";
import type { Cli } from "../api";
import { translator } from "../i18n";
import { accountName, cliState, planName, resetText, signOutAsk, windowText } from "./model";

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

test("a plan is written with a capital, whoever names it", () => {
  expect([planName("pro"), planName("Max 5x"), planName(null)]).toEqual(["Pro", "Max 5x", null]);
});
