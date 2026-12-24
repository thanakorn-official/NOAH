// Writes latest.json, which NOAH and the updater inside each program read.
// node latest-json.mjs <owner/repo> <version> <installer.exe> <notes.md> <out.json>
import { readFileSync, writeFileSync } from "node:fs";
import { basename } from "node:path";

const [repo, version, installer, notes, out] = process.argv.slice(2);
if (!out || !/^\d+\.\d+\.\d+/.test(version)) throw new Error("usage: latest-json.mjs <owner/repo> <version> <installer.exe> <notes.md> <out.json>");
const file = encodeURIComponent(basename(installer));
writeFileSync(out, JSON.stringify({
  version,
  notes: readFileSync(notes, "utf8").trim(),
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": {
      signature: readFileSync(`${installer}.sig`, "utf8").trim(),
      url: `https://github.com/${repo}/releases/download/v${version}/${file}`,
    },
  },
}, null, 2));
