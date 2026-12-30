import { expect, test } from "vitest";
import { blocks } from "./blocks";

test("pieces end at blank lines, and together are the whole text", () => {
  const text = "# A\n\none\ntwo\n\n\nthree";
  expect(blocks(text)).toEqual(["# A\n\n", "one\ntwo\n\n\n", "three"]);
  expect(blocks("")).toEqual([]);
});

test("code, lists and definitions stay in one piece", () => {
  for (const whole of [
    "```rust\na\n\nb\n```",
    "````md\n```\n\nx\n````",
    "~~~\n\n```\n\n~~~",
    "```\nnot closed yet\n\nmore",
    "1. a\n\n   more of a\n\n2. b",
    "see [x]\n\nmore\n\n[x]: https://a.b",
  ]) expect(blocks(whole)).toEqual([whole]);
  expect(blocks("- a\n\nafter\n\n```\nx\n```\n\nend")).toEqual(["- a\n\n", "after\n\n", "```\nx\n```\n\n", "end"]);
});

test("a growing answer only changes its last piece", () => {
  const text = "# A\n\none\n\n- a\n- b\n\n```\nx\n\ny\n```\n\nend";
  const all = blocks(text);
  for (let end = 1; end < text.length; end++) {
    const now = blocks(text.slice(0, end));
    expect(now.slice(0, -1)).toEqual(all.slice(0, now.length - 1));
  }
});
