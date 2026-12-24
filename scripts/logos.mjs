// Writes packages/ui/src/logos.ts: the logo of every AI provider NOAH knows, by the id NOAH gives it.
//
//   npm pack @lobehub/icons-static-svg, unpack it, then: node scripts/logos.mjs <its icons folder> <typhoon.svg>
//
// The drawings are from Lobe Icons (MIT, github.com/lobehub/lobe-icons). Typhoon is not among them: its
// logo is the one on opentyphoon.ai. The logos themselves are trademarks of their owners.
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const [folder, typhoon] = process.argv.slice(2);
if (!typhoon) throw new Error("usage: node scripts/logos.mjs <icons folder> <typhoon.svg>");
// A logo that is one colour takes the colour of the text beside it.
const FILES = {
  claude: "claude-color", codex: "codex-color", gemini: "gemini-color", copilot: "githubcopilot", antigravity: "antigravity-color",
  opencode: "opencode", qwen: "qwen-color", ollama: "ollama", openai: "openai", anthropic: "anthropic", openrouter: "openrouter",
  groq: "groq", deepseek: "deepseek-color", xai: "grok", mistral: "mistral-color", moonshot: "moonshot", zai: "zai",
  together: "together-color", cerebras: "cerebras-color", huggingface: "huggingface-color", nvidia: "nvidia-color", lmstudio: "lmstudio",
};

function read(id, file) {
  const svg = readFileSync(file, "utf8");
  const [, attributes, inside] = svg.match(/<svg([^>]*)>([\s\S]*)<\/svg>/);
  const box = attributes.match(/viewBox="([^"]+)"/)[1];
  const filled = /fill="currentColor"/.test(attributes) || !/fill=/.test(inside);
  const body = inside.replace(/<title>.*?<\/title>/, "").replaceAll(/lobe-icons-[\w-]*?-(\d+)-_R_\d+_/g, `logo-${id}-$1`).replaceAll(/>\s+</g, "><").trim();
  if (/<script|on\w+=|href="http/i.test(body)) throw new Error(`${file} holds more than a drawing`);
  return { box, body: filled ? `<g fill="currentColor">${body}</g>` : body };
}

const logos = Object.fromEntries([...Object.entries(FILES).map(([id, name]) => [id, read(id, join(folder, `${name}.svg`))]), ["typhoon", read("typhoon", typhoon)]]);
const lines = Object.entries(logos).map(([id, { box, body }]) => `  ${id}: { box: ${JSON.stringify(box)}, body: ${JSON.stringify(body)} },`);
writeFileSync(resolve(import.meta.dirname, "..", "packages", "ui", "src", "logos.ts"), `/* Written by scripts/logos.mjs. Lobe Icons, MIT License, Copyright (c) 2023 LobeHub; Typhoon from opentyphoon.ai. */
export const LOGOS: Readonly<Record<string, { box: string; body: string }>> = {
${lines.join("\n")}
};
`);
