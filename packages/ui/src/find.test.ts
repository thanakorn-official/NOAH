import { describe, expect, it } from "vitest";
import { find, type Findable } from "./find";

const item = (kind: string, title: string, hint = ""): Findable => ({ id: `${kind}:${title}`, kind, title, hint });
const items = [item("ไปที่", "การเงิน"), item("ไปที่", "ตั้งค่า"), item("โปรแกรม", "AI Workspace", "เปิด"), item("โปรแกรม", "Chat", "คุยกับ AI"), item("ทำ", "ตรวจอัปเดต", "โปรแกรมทั้งหมด")];
const titles = (query: string) => find(items, query).map((found) => found.title);

describe("find", () => {
  it("shows everything before a word is typed", () => {
    expect(titles("  ")).toHaveLength(5);
  });

  it("keeps kinds together and puts titles that start with the word first", () => {
    expect(titles("ai")).toEqual(["AI Workspace", "Chat"]);
    expect(titles("AI คุย")).toEqual(["Chat"]);
    expect(titles("โปรแกรม")).toEqual(["ตรวจอัปเดต"]);
    expect(titles("zzz")).toEqual([]);
  });

  it("shows at most eight of a kind", () => {
    expect(find(Array.from({ length: 20 }, (_, i) => item("run", `run ${i}`)), "run")).toHaveLength(8);
  });
});
