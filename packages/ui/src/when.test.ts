import { expect, test } from "vitest";
import { clock, day, moment, monthName } from "./when";

const at = new Date(2026, 11, 30, 16, 5).getTime();

test("times have 24 hours and the day comes before the month, in both languages", () => {
  expect([clock(at, "th"), clock(at, "en"), clock(new Date(2026, 0, 1, 0, 7).getTime(), "en")]).toEqual(["16:05", "16:05", "00:07"]);
  expect([day(at, "th"), day(at, "en")]).toEqual(["30 ธ.ค.", "30 Dec"]);
});

test("what happened today goes without the day", () => {
  expect(moment(at, at + 3_600_000, "en")).toBe("16:05");
  expect(moment(at, at + 86_400_000, "en")).toBe("30 Dec 16:05");
});

test("months are named in the language of the window", () => {
  expect([monthName("2026-12", "th", "long"), monthName("2026-12", "en", "long"), monthName("2026-12", "en", "short")]).toEqual(["ธันวาคม 2569", "December 2026", "Dec"]);
});
