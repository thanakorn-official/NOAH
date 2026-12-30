import { monthName } from "@noah/ui";
import { expect, test } from "vitest";
import type { Report } from "../api";
import { around, baht, compared, ticks } from "./money";

test("amounts are written as people write them", () => {
  expect(baht(1_650_000, "th")).toBe("฿16,500");
  expect(baht(5050, "en")).toBe("฿50.50");
  expect(baht(123_456, "en")).toBe("฿1,235");
  expect(baht(-90_000, "en")).toBe("−฿900");
});

test("an axis has clean lines and room for the highest", () => {
  expect(ticks(30_000)).toEqual([0, 10_000, 20_000, 30_000]);
  expect(ticks(41_000)).toEqual([0, 20_000, 40_000, 60_000]);
  expect(ticks(0)).toEqual([0]);
  for (const most of [1, 7, 99, 101, 12_345, 9_999_999]) {
    const lines = ticks(most);
    expect(lines.at(-1)).toBeGreaterThanOrEqual(most);
    expect(lines.length).toBeLessThanOrEqual(5);
  }
});

test("a sum is compared only with something", () => {
  expect(compared(1100, 1000)).toEqual({ key: "money.more", percent: 10 });
  expect(compared(500, 1000)).toEqual({ key: "money.less", percent: 50 });
  expect(compared(1040, 1000)?.key).toBe("money.same");
  expect(compared(500, 0)).toBeNull();
  expect(compared(500, null)).toBeNull();
});

test("months have their names and neighbours", () => {
  expect(monthName("2026-12", "th", "long")).toBe("ธันวาคม 2569");
  expect(monthName("2026-12", "en", "short")).toBe("Dec");
  const report = { month: "2026-11", months: ["2026-11", "2026-12"].map((month) => ({ month, income: 0, spent: 0 })) } as Report;
  expect(around(report)).toEqual({ previous: null, next: "2026-12" });
});
