import { expect, test } from "vitest";
import type { Entry } from "../api";
import { changes, folderOf, nameOf, who } from "./hands";
import { translator } from "../i18n";

const t = translator("en");
const entry = (change: Partial<Entry>): Entry => ({ id: "1", at: 0, who: "claude", pc: "DESK", tool: "read_file", path: "C:\\a\\b.txt", to: null, result: "done", can_undo: false, ...change });

test("an AI is called by its name, also from another PC", () => {
  expect([who("claude", t), who("codex (LAPTOP)", t), who("", t), who("something", t)]).toEqual(["Claude Code", "Codex (LAPTOP)", "You", "something"]);
});

test("looking is not a change, but what was refused is shown with the changes", () => {
  const list = [entry({}), entry({ id: "2", tool: "edit_file" }), entry({ id: "3", tool: "delete_path", result: "protected" }), entry({ id: "4", tool: "read_file", result: "outside" })];
  expect(changes(list).map(({ id }) => id)).toEqual(["2", "3", "4"]);
});

test("a path is taken apart", () => {
  expect([nameOf("C:\\a\\b.txt"), folderOf("C:\\a\\b.txt"), nameOf("C:\\"), folderOf("C:\\"), folderOf("C:\\a")]).toEqual(["b.txt", "C:\\a", "C:\\", "", "C:\\"]);
});
