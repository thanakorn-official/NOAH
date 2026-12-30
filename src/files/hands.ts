import type { Entry } from "../api";
import type { T } from "../i18n";

const NAMES: Partial<Record<string, string>> = {
  claude: "Claude Code", codex: "Codex", gemini: "Gemini CLI", copilot: "GitHub Copilot CLI",
  antigravity: "Antigravity CLI", opencode: "OpenCode", qwen: "Qwen Code", chat: "Chat",
};
const LOOKING = new Set(["list_files", "search_files", "read_file"]);

/** `codex (LAPTOP)` is Codex, asked from the other PC. Nobody at all is the user. */
export function who(name: string, t: T): string {
  if (!name) return t("hands.you");
  const [, id = name, from = ""] = /^(\S+)( \(.*\))?$/.exec(name) ?? [];
  return (NAMES[id] ?? id) + from;
}

/** What was changed, and whatever an AI was not allowed to do. */
export const changes = (history: Entry[]) => history.filter((entry) => !LOOKING.has(entry.tool) || entry.result !== "done");

const parts = (path: string) => path.split("\\").filter(Boolean);
export const nameOf = (path: string) => parts(path).length > 1 ? parts(path).at(-1) ?? path : path;
/** Where it is, also for what lies on the drive itself. */
export const folderOf = (path: string) => {
  const above = parts(path).slice(0, -1);
  return above.length === 1 ? `${above[0]}\\` : above.join("\\");
};
