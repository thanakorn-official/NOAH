import { expect, test } from "vitest";
import { blocks } from "./notes";

test("headings, lists and paragraphs come out as plain text", () => {
  const notes = "Hello\nthere\n\n- **One** thing\n- [Two](https://x.example)\n\n## Start\n1. Run `it`\n";
  expect(blocks(notes)).toEqual([
    { kind: "text", text: "Hello\nthere" },
    { kind: "list", items: ["One thing", "Two"] },
    { kind: "heading", text: "Start" },
    { kind: "list", items: ["Run it"] },
  ]);
  expect(blocks("")).toEqual([]);
});
