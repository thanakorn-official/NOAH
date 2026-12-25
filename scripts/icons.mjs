// Makes the icon files of every program from the drawings in packages/ui/src/moai.ts:
//   pnpm icons            all programs that are on this computer
//   pnpm icons deck cast  only these
import { Resvg } from "@resvg/resvg-js";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { drawMoai } from "../packages/ui/src/moai.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

/** Up to 32 pixels the thing is drawn larger, or nobody could tell what it is. */
const render = (name, size, tone) => new Resvg(drawMoai(name, { near: size <= 32, tone }), { fitTo: { mode: "width", value: size } }).render();
const png = (name, size, tone) => render(name, size, tone).asPng();

/** For Android, which cuts a round or square icon out of the middle. */
const framed = (name, size) => new Resvg(drawMoai(name).replace('viewBox="0 0 1024 1024"', 'viewBox="-470 -440 1964 1964"'), { fitTo: { mode: "width", value: size } }).render().asPng();

/** One picture of an .ico as a bitmap: what every reader of icons knows, unlike a PNG below 256 pixels. */
function bitmap(name, size) {
  const { pixels } = render(name, size);
  const mask = Math.ceil(size / 32) * 4 * size;
  const out = Buffer.alloc(40 + size * size * 4 + mask);
  out.writeUInt32LE(40, 0);
  out.writeInt32LE(size, 4);
  out.writeInt32LE(size * 2, 8);
  out.writeUInt16LE(1, 12);
  out.writeUInt16LE(32, 14);
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const from = (y * size + x) * 4;
    const to = 40 + ((size - 1 - y) * size + x) * 4;
    // The renderer gives colours already multiplied by their alpha; an icon wants them plain.
    const alpha = pixels[from + 3];
    const plain = (value) => (alpha ? Math.min(255, Math.round((value * 255) / alpha)) : 0);
    out.set([plain(pixels[from + 2]), plain(pixels[from + 1]), plain(pixels[from]), alpha], to);
  }
  return out;
}

function ico(name) {
  const pictures = [16, 20, 24, 32, 40, 48, 64, 256].map((size) => [size, size === 256 ? png(name, size) : bitmap(name, size)]);
  const head = Buffer.alloc(6 + 16 * pictures.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(pictures.length, 4);
  let at = head.length;
  pictures.forEach(([size, data], i) => {
    const entry = 6 + 16 * i;
    head.writeUInt8(size % 256, entry);
    head.writeUInt8(size % 256, entry + 1);
    head.writeUInt16LE(1, entry + 4);
    head.writeUInt16LE(32, entry + 6);
    head.writeUInt32LE(data.length, entry + 8);
    head.writeUInt32LE(at, entry + 12);
    at += data.length;
  });
  return Buffer.concat([head, ...pictures.map(([, data]) => data)]);
}

/** What a Tauri program needs. */
const tauri = (name) => ({
  "src-tauri/icons/32x32.png": () => png(name, 32),
  "src-tauri/icons/128x128.png": () => png(name, 128),
  "src-tauri/icons/128x128@2x.png": () => png(name, 256),
  "src-tauri/icons/icon.ico": () => ico(name),
});

const PROGRAMS = {
  noah: [".", { ...tauri("noah"), "src-tauri/icons/tray.png": () => png("noah", 32) }],
  chat: ["Extensions/chat", tauri("chat")],
  deck: ["Extensions/deck", {
    ...tauri("deck"),
    "web/public/icon.png": () => png("deck", 512),
    "android/res/drawable-nodpi/moai.png": () => png("deck", 384),
    "android/res/drawable-nodpi/front.png": () => framed("deck", 432),
    "android/res/mipmap-xxhdpi/icon.png": () => png("deck", 144),
  }],
  workspace: ["Extensions/workspace", tauri("workspace")],
  microphone: ["Toolkits/Microphone", {
    ...tauri("microphone"),
    "src-tauri/icons/tray-on.png": () => png("live", 32, "live"),
    "src-tauri/icons/tray-off.png": () => png("muted", 32, "cut"),
    "src-tauri/icons/tray-none.png": () => png("noah", 32),
  }],
  battery: ["Toolkits/Battery", tauri("battery")],
  multidesk: ["Toolkits/Multi-Desk", tauri("multidesk")],
  calendar: ["Toolkits/Calendar", tauri("calendar")],
  killterminal: ["Toolkits/KillTerminal", tauri("killterminal")],
  cast: ["Toolkits/CastNoah", { "crates/host/assets/icon.ico": () => ico("cast"), "crates/host/assets/icon.png": () => png("cast", 128) }],
};

const asked = process.argv.slice(2);
const unknown = asked.filter((name) => !(name in PROGRAMS));
if (unknown.length) throw new Error(`No such program: ${unknown.join(", ")}. There are ${Object.keys(PROGRAMS).join(", ")}.`);
for (const [name, [folder, files]] of Object.entries(PROGRAMS)) {
  if (asked.length && !asked.includes(name)) continue;
  if (!existsSync(join(root, folder))) { console.log(`${name}: ${folder} is not here, skipped`); continue; }
  for (const [file, make] of Object.entries(files)) {
    const path = join(root, folder, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, make());
  }
  console.log(`${name}: ${Object.keys(files).length} files`);
}
