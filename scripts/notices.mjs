// Writes THIRD_PARTY_NOTICES.txt of a program: the licence of every Rust crate built into it for Windows and of
// every npm package in its window, with the licence and notice files each ships. The About page shows it and the
// installer carries it. AI Workspace has a script of its own, and Cast a list
// in its installer folder.
//
//   pnpm notices                     NOAH itself
//   pnpm notices Toolkits/Battery    a program that is on this computer, with its packages installed
//
// Run it again whenever Cargo.lock or pnpm-lock.yaml changes; with --check it only says whether the file is current.

import { execFileSync, execSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const NOAH = resolve(import.meta.dirname, "..");
const ROOT = resolve(NOAH, process.argv.slice(2).find((arg) => !arg.startsWith("--")) ?? ".");
const NAME = JSON.parse(readFileSync(join(ROOT, "src-tauri", "tauri.conf.json"), "utf8")).productName;
const OUT = join(ROOT, "THIRD_PARTY_NOTICES.txt");
const TARGET = "x86_64-pc-windows-msvc";
const LICENSE_FILE = /^(licen[cs]e|copying|notice|copyright|authors)([-._].*)?$/i;

/** The license and notice files at the top of a package folder, in name order. */
function licenseFiles(folder) {
  if (!existsSync(folder)) return [];
  return readdirSync(folder)
    .filter((name) => LICENSE_FILE.test(name) && statSync(join(folder, name)).isFile())
    .sort()
    .map((name) => ({ name, text: readFileSync(join(folder, name), "utf8").replace(/\r\n/g, "\n").trim() }));
}

/** Rust crates the app is built from on Windows: normal dependencies of the app crate, followed
 * through the resolved graph. Build scripts and test-only crates are not in the program. */
function rustCrates() {
  const metadata = JSON.parse(
    execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET, "--manifest-path", join(ROOT, "src-tauri", "Cargo.toml")], {
      encoding: "utf8",
      maxBuffer: 256 * 1024 * 1024,
    }),
  );
  const packages = new Map(metadata.packages.map((pkg) => [pkg.id, pkg]));
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const workspace = new Set(metadata.workspace_members);
  const apps = metadata.packages.filter((pkg) => workspace.has(pkg.id) && pkg.targets.some((target) => target.kind.includes("bin")));
  if (apps.length === 0) throw new Error("the app crate was not found");
  const seen = new Set();
  const queue = apps.map((app) => app.id);
  while (queue.length > 0) {
    const id = queue.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dep of nodes.get(id)?.deps ?? []) {
      if (dep.dep_kinds.some((kind) => kind.kind === null)) queue.push(dep.pkg);
    }
  }
  return [...seen]
    .filter((id) => !workspace.has(id))
    .map((id) => packages.get(id))
    .map((pkg) => ({
      name: pkg.name,
      version: pkg.version,
      license: pkg.license ?? (pkg.license_file ? `see ${pkg.license_file}` : "not stated"),
      source: pkg.repository ?? "",
      files: licenseFiles(dirname(pkg.manifest_path)),
    }));
}

/** npm packages the window ships, as pnpm resolves them. */
function npmPackages() {
  // A fixed command line: pnpm is a .cmd script on Windows, which only a shell can start.
  const listed = JSON.parse(execSync("pnpm licenses list --prod --json", { cwd: ROOT, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 }));
  const result = [];
  for (const entries of Object.values(listed)) {
    for (const entry of entries) {
      entry.versions.forEach((version, index) => {
        result.push({
          name: entry.name,
          version,
          license: entry.license ?? "not stated",
          source: entry.homepage ?? "",
          files: licenseFiles(entry.paths[index] ?? entry.paths[0]),
        });
      });
    }
  }
  return result;
}

function byName(a, b) {
  return a.name.localeCompare(b.name) || a.version.localeCompare(b.version, undefined, { numeric: true });
}

/** Many packages ship the same text word for word. Each is in the file once and has a number. */
const texts = new Map();
const numberOf = (text) => texts.get(text) ?? texts.set(text, texts.size + 1).get(text);

function section(title, packages) {
  const lines = [`${"=".repeat(78)}\n${title} (${packages.length})\n${"=".repeat(78)}\n`];
  for (const pkg of packages.sort(byName)) {
    lines.push(`--- ${pkg.name} ${pkg.version}`);
    lines.push(`License: ${pkg.license}`);
    if (pkg.source) lines.push(`Source: ${pkg.source}`);
    if (pkg.files.length === 0) {
      lines.push("The package ships no license file; its license is the one named above.");
    }
    for (const file of pkg.files) {
      lines.push(`${file.name}: text ${numberOf(file.text)}`);
    }
    lines.push("");
  }
  return lines.join("\n");
}

const rust = rustCrates();
const npm = npmPackages();
const text = [
  `${NAME}: third-party notices`,
  "",
  `${NAME} includes the software listed below. Each part is used under the license named with it;`,
  "the license and notice files each package ships are at the end, under the number given after its name.",
  `${NAME} itself: © 2026 Thanakorn Ruenayu (github.com/thanakorn-official).`,
  "",
  section(`Rust crates built into ${NAME} for Windows`, rust),
  section(`npm packages in ${NAME}'s window`, npm),
  `${"=".repeat(78)}\nTexts\n${"=".repeat(78)}\n`,
  // What the lines above gave a number to.
  ...[...texts].map(([text, number]) => `--- Text ${number}\n\n${text}\n`),
].join("\n");

if (process.argv.includes("--check")) {
  const current = existsSync(OUT) ? readFileSync(OUT, "utf8") : "";
  if (current !== text) {
    console.error("THIRD_PARTY_NOTICES.txt is out of date. Run: pnpm notices");
    process.exit(1);
  }
  console.log(`THIRD_PARTY_NOTICES.txt is up to date (${rust.length} crates, ${npm.length} npm packages).`);
} else {
  writeFileSync(OUT, text);
  const missing = [...rust, ...npm].filter((pkg) => pkg.files.length === 0).map((pkg) => `${pkg.name} ${pkg.version}`);
  console.log(`wrote THIRD_PARTY_NOTICES.txt: ${rust.length} crates, ${npm.length} npm packages, ${(text.length / 1024).toFixed(0)} KiB`);
  if (missing.length > 0) console.log(`no license file shipped (${missing.length}): ${missing.join(", ")}`);
}
