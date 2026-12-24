import { LOGOS } from "@noah/ui";
import { expect, test } from "vitest";
import presets from "../src-tauri/src/providers/presets.json";

test("every provider on offer has its logo", () => {
  const clis = ["claude", "codex", "gemini", "antigravity", "copilot", "opencode", "qwen", "ollama"];
  const without = [...clis, ...presets.map((preset) => preset.id)].filter((id) => !LOGOS[id]);
  expect(without).toEqual([]);
});
